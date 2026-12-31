//! What is said between the host and the guests, as bytes. Small, and never trusted when read.

use super::{Act, Hears, Person, Says, World};
use crate::{house::Room, plants::{PotKind, Species}, play::{BRIMFUL, Body, Plant, Pot, Pours, Tool}};
use glam::Vec3;

/// Millimetres, which is what places are rounded to everywhere.
const FINE: f32 = 1000.0;

/// Rounds a place the way it will be written.
pub fn rounded(at: Vec3) -> Vec3 {
    let r = |x: f32| (x * FINE).round() / FINE;
    Vec3::new(r(at.x), r(at.y), r(at.z))
}

#[derive(Default)]
struct Pen(Vec<u8>);

impl Pen {
    fn u8(&mut self, x: u8) -> &mut Self {
        self.0.push(x);
        self
    }
    fn u16(&mut self, x: u16) -> &mut Self {
        self.0.extend(x.to_le_bytes());
        self
    }
    fn u32(&mut self, x: u32) -> &mut Self {
        self.0.extend(x.to_le_bytes());
        self
    }
    fn f32(&mut self, x: f32) -> &mut Self {
        self.0.extend(x.to_le_bytes());
        self
    }
    /// 0 to `most`, in one byte.
    fn share(&mut self, x: f32, most: f32) -> &mut Self {
        self.u8((x / most * 255.0).round().clamp(0.0, 255.0) as u8)
    }
    fn at(&mut self, p: Vec3) -> &mut Self {
        for x in p.to_array() {
            self.u16((x * FINE).round().clamp(-32_768.0, 32_767.0) as i16 as u16);
        }
        self
    }
    fn text(&mut self, s: &str) -> &mut Self {
        let s: String = s.chars().take(80).collect();
        self.u8(s.len().min(255) as u8);
        self.0.extend(s.bytes().take(255));
        self
    }
    fn plant(&mut self, p: &Plant) -> &mut Self {
        self.u8(place(&Species::ALL, &p.species)).u16((p.age * 65_535.0).round() as u16).share(p.health, 1.0).share(p.leggy, 1.0).u32(p.seed).u8(p.dead as u8)
    }
    fn pot(&mut self, p: &Pot) -> &mut Self {
        self.u32(p.id).u8(place(&PotKind::ALL, &p.kind)).at(p.at).share(p.soil, 1.0).share(p.wet, BRIMFUL).u8(p.plant.is_some() as u8);
        if let Some(plant) = &p.plant {
            self.plant(plant);
        }
        self
    }
    fn body(&mut self, b: &Body) -> &mut Self {
        self.at(b.feet).f32(b.yaw).f32(b.pitch).u8(b.crouched as u8).u8(place(&Tool::ALL, &b.tool)).u8(place(&Pours::ALL, &b.pours))
    }
    fn world(&mut self, w: &World) -> &mut Self {
        self.u32(w.ack).f32(w.time).u8(w.speed).u32(w.harvests).u8(w.lamps.iter().fold(0, |bits, r| bits | 1 << place(&Room::ALL, r)));
        self.u8(w.pots.len() as u8);
        for p in &w.pots {
            self.pot(p);
        }
        self.u8(w.people.len() as u8);
        for p in &w.people {
            self.u8(p.seat).text(&p.name).body(&p.body).u8(p.holds.is_some() as u8);
            if let Some(pot) = &p.holds {
                self.pot(pot);
            }
        }
        self
    }
}

fn place<T: PartialEq>(all: &[T], one: &T) -> u8 {
    all.iter().position(|x| x == one).unwrap_or(0) as u8
}

/// Reads what a [`Pen`] wrote. Everything comes from outside: whatever is odd ends the reading.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (now, rest) = self.0.split_at_checked(N)?;
        self.0 = rest;
        now.try_into().ok()
    }
    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }
    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    fn f32(&mut self) -> Option<f32> {
        self.take().map(f32::from_le_bytes).filter(|x| x.is_finite())
    }
    fn yes(&mut self) -> Option<bool> {
        self.u8().map(|x| x != 0)
    }
    fn share(&mut self, most: f32) -> Option<f32> {
        self.u8().map(|x| x as f32 / 255.0 * most)
    }
    fn at(&mut self) -> Option<Vec3> {
        let mut x = || self.u16().map(|x| x as i16 as f32 / FINE);
        Some(Vec3::new(x()?, x()?, x()?))
    }
    fn text(&mut self) -> Option<String> {
        let n = self.u8()? as usize;
        let (now, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(String::from_utf8_lossy(now).chars().filter(|c| !c.is_control()).collect())
    }
    fn one<T: Copy>(&mut self, all: &[T]) -> Option<T> {
        all.get(self.u8()? as usize).copied()
    }
    fn plant(&mut self) -> Option<Plant> {
        let (species, age, health, leggy, seed, dead) = (self.one(&Species::ALL)?, self.u16()? as f32 / 65_535.0, self.share(1.0)?, self.share(1.0)?, self.u32()?, self.yes()?);
        Some(Plant::told_of(species, age, health, leggy, seed, dead))
    }
    fn pot(&mut self) -> Option<Pot> {
        let (id, kind, at, soil, wet) = (self.u32()?, self.one(&PotKind::ALL)?, self.at()?, self.share(1.0)?, self.share(BRIMFUL)?);
        let plant = if self.yes()? { Some(self.plant()?) } else { None };
        Some(Pot { id, kind, at, soil, wet, plant, light: 0.0, toward: Vec3::Z })
    }
    fn body(&mut self) -> Option<Body> {
        Some(Body { feet: self.at()?, yaw: self.f32()?, pitch: self.f32()?.clamp(-1.6, 1.6), crouched: self.yes()?, tool: self.one(&Tool::ALL)?, pours: self.one(&Pours::ALL)? })
    }
    fn world(&mut self) -> Option<World> {
        let (ack, time, speed, harvests, bits) = (self.u32()?, self.f32()?, self.u8()?, self.u32()?, self.u8()?);
        let lamps = Room::ALL.into_iter().enumerate().filter(|(i, _)| bits >> i & 1 == 1).map(|(_, r)| r).collect();
        let pots = (0..self.u8()?).map(|_| self.pot()).collect::<Option<_>>()?;
        let people = (0..self.u8()?).map(|_| {
            let (seat, name, body) = (self.u8()?, self.text()?, self.body()?);
            Some(Person { seat, name, body, holds: if self.yes()? { Some(self.pot()?) } else { None } })
        }).collect::<Option<_>>()?;
        Some(World { ack, time, speed, lamps, harvests, pots, people })
    }
    fn act(&mut self) -> Option<Act> {
        Some(match self.u8()? {
            0 => Act::Put { id: self.u32()?, kind: self.one(&PotKind::ALL)?, at: self.at()? },
            1 => Act::Soil { id: self.u32()?, by: self.f32()? },
            2 => Act::Water { id: self.u32()?, by: self.f32()? },
            3 => Act::Sow { id: self.u32()?, species: self.one(&Species::ALL)?, seed: self.u32()? },
            4 => Act::Lift { id: self.u32()? },
            5 => Act::Down { id: self.u32()?, at: self.at()? },
            6 => Act::Harvest { id: self.u32()? },
            7 => Act::Remove { id: self.u32()? },
            8 => Act::RestorePot(self.pot()?),
            9 => Act::RestorePlant(self.u32()?, self.plant()?),
            10 => Act::Lamp(self.one(&Room::ALL)?, self.yes()?),
            _ => return None,
        })
    }
}

impl Says {
    pub fn write(&self) -> Vec<u8> {
        let mut p = Pen::default();
        match self {
            Says::Hello { version, name } => p.u8(0).u16(*version).text(name),
            Says::Body(body) => p.u8(1).body(body),
            Says::Acts { seq, acts } => {
                p.u8(2).u32(*seq).u16(acts.len() as u16);
                for act in acts {
                    match act {
                        Act::Put { id, kind, at } => p.u8(0).u32(*id).u8(place(&PotKind::ALL, kind)).at(*at),
                        Act::Soil { id, by } => p.u8(1).u32(*id).f32(*by),
                        Act::Water { id, by } => p.u8(2).u32(*id).f32(*by),
                        Act::Sow { id, species, seed } => p.u8(3).u32(*id).u8(place(&Species::ALL, species)).u32(*seed),
                        Act::Lift { id } => p.u8(4).u32(*id),
                        Act::Down { id, at } => p.u8(5).u32(*id).at(*at),
                        Act::Harvest { id } => p.u8(6).u32(*id),
                        Act::Remove { id } => p.u8(7).u32(*id),
                        Act::RestorePot(pot) => p.u8(8).pot(pot),
                        Act::RestorePlant(id, plant) => p.u8(9).u32(*id).plant(plant),
                        Act::Lamp(room, on) => p.u8(10).u8(place(&Room::ALL, room)).u8(*on as u8),
                    };
                }
                &mut p
            }
        };
        p.0
    }

    pub fn read(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader(bytes);
        Some(match r.u8()? {
            // The version comes first and is never moved, so that two builds can tell each other apart.
            0 => Says::Hello { version: r.u16()?, name: r.text()? },
            1 => Says::Body(r.body()?),
            2 => Says::Acts { seq: r.u32()?, acts: (0..r.u16()?).map(|_| r.act()).collect::<Option<_>>()? },
            _ => return None,
        })
    }
}

impl Hears {
    pub fn write(&self) -> Vec<u8> {
        let mut p = Pen::default();
        match self {
            Hears::Welcome { seat, host, world } => p.u8(0).u8(*seat).text(host).world(world),
            Hears::No(why) => p.u8(1).text(why),
            Hears::World(world) => p.u8(2).world(world),
            Hears::News(news) => p.u8(3).text(news),
        };
        p.0
    }

    pub fn read(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader(bytes);
        Some(match r.u8()? {
            0 => Hears::Welcome { seat: r.u8()?, host: r.text()?, world: r.world()? },
            1 => Hears::No(r.text()?),
            2 => Hears::World(r.world()?),
            3 => Hears::News(r.text()?),
            _ => return None,
        })
    }
}
