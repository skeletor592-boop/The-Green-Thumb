//! Up to four people in one house. The host's house is the real one: guests see their own hands at
//! work at once, say what they did, and are told how the house is after it. Nothing here knows how
//! that travels; `net.rs` does.

use crate::{
    house::{House, Room},
    light::Light,
    plants::{PotKind, Species},
    play::{Body, Play, Plant, Pot, Pours, Tool},
};
use glam::Vec3;
use std::collections::HashMap;

/// Both sides must speak the same. Raise it whenever a message changes.
pub const VERSION: u16 = 1;
/// With the host.
pub const MOST_PEOPLE: usize = 4;
/// Letters of a name.
pub const NAME: usize = 16;
/// Whose pot it was first is in the upper part of its number, so that no two people make the same.
pub const SEAT_SHIFT: u32 = 24;

/// Something done to the house.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Put { id: u32, kind: PotKind, at: Vec3 },
    Soil { id: u32, by: f32 },
    Water { id: u32, by: f32 },
    Sow { id: u32, species: Species, seed: u32 },
    Lift { id: u32 },
    Down { id: u32, at: Vec3 },
    Harvest { id: u32 },
    /// The plant, or the pot if there is none in it.
    Remove { id: u32 },
    RestorePot(Pot),
    RestorePlant(u32, Plant),
    Lamp(Room, bool),
}

impl Act {
    fn pot(&self) -> Option<u32> {
        match self {
            Act::Put { id, .. } | Act::Soil { id, .. } | Act::Water { id, .. } | Act::Sow { id, .. } | Act::Lift { id } | Act::Down { id, .. } | Act::Harvest { id } | Act::Remove { id } | Act::RestorePlant(id, _) => Some(*id),
            Act::RestorePot(pot) => Some(pot.id),
            Act::Lamp(..) => None,
        }
    }
}

/// Somebody else in the house.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    pub seat: u8,
    pub name: String,
    pub body: Body,
    pub holds: Option<Pot>,
}

/// The house as it is, for one guest.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    /// The last of the guest's own doings that is in it.
    pub ack: u32,
    pub time: f32,
    pub speed: u8,
    pub lamps: Vec<Room>,
    pub harvests: u32,
    pub pots: Vec<Pot>,
    pub people: Vec<Person>,
}

/// What a guest says.
#[derive(Clone, Debug, PartialEq)]
pub enum Says {
    Hello { version: u16, name: String },
    Body(Body),
    Acts { seq: u32, acts: Vec<Act> },
}

/// And what they hear.
#[derive(Clone, Debug, PartialEq)]
pub enum Hears {
    Welcome { seat: u8, host: String, world: World },
    No(String),
    World(World),
    News(String),
}

/// A name that can be written with our letters.
pub fn name_of(text: &str) -> String {
    let name: String = text.trim().chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(NAME).collect::<String>().to_ascii_uppercase();
    if name.trim().is_empty() { "GARDENER".into() } else { name }
}

// ------------------------------------------------------------------ how it is written down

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
        self.u32(p.id).u8(place(&PotKind::ALL, &p.kind)).at(p.at).share(p.soil, 1.0).share(p.wet, WETTEST).u8(p.plant.is_some() as u8);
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

/// The most water there can be in a pot, for writing it in a byte.
const WETTEST: f32 = 1.3;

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
        let (id, kind, at, soil, wet) = (self.u32()?, self.one(&PotKind::ALL)?, self.at()?, self.share(1.0)?, self.share(WETTEST)?);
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

// ------------------------------------------------------------------ the host's side

struct Guest {
    seat: u8,
    name: String,
    body: Option<Body>,
    ack: u32,
}

/// Who is visiting.
#[derive(Default)]
pub struct Hosting {
    guests: Vec<Guest>,
}

impl Hosting {
    pub fn many(&self) -> usize {
        self.guests.len() + 1
    }

    /// Lets somebody in, if there is room, and says which seat is theirs.
    pub fn admit(&mut self, version: u16, name: &str) -> Result<u8, &'static str> {
        if version != VERSION {
            return Err("YOUR TWO GAMES ARE NOT THE SAME VERSION");
        }
        let seat = (1..MOST_PEOPLE as u8).find(|s| self.guests.iter().all(|g| g.seat != *s)).ok_or("THE HOUSE IS FULL: FOUR PEOPLE IS THE MOST")?;
        self.guests.push(Guest { seat, name: name_of(name), body: None, ack: 0 });
        Ok(seat)
    }

    /// They have gone. What they carried goes back to where it stood.
    pub fn part(&mut self, seat: u8, play: &mut Play, house: &House, light: &Light) -> Option<String> {
        let i = self.guests.iter().position(|g| g.seat == seat)?;
        play.put_back(seat, house, light);
        let name = self.guests.remove(i).name;
        self.show(play);
        Some(name)
    }

    pub fn name(&self, seat: u8) -> &str {
        self.guests.iter().find(|g| g.seat == seat).map_or("", |g| &g.name)
    }

    pub fn hear(&mut self, seat: u8, says: Says, play: &mut Play, house: &House, light: &Light) {
        let Some(guest) = self.guests.iter_mut().find(|g| g.seat == seat) else { return };
        match says {
            Says::Hello { .. } => {}
            Says::Body(body) => guest.body = Some(body),
            Says::Acts { seq, acts } => {
                guest.ack = seq;
                for act in acts {
                    play.done_by(seat, act, house, light);
                }
            }
        }
    }

    /// Puts the guests where the host can see them.
    pub fn show(&self, play: &mut Play) {
        play.others = self.guests.iter().filter_map(|g| Some(Person { seat: g.seat, name: g.name.clone(), body: g.body.clone()?, holds: play.held_by(g.seat) })).collect();
    }

    /// The house, as one guest should hear of it.
    pub fn world(&self, seat: u8, own_name: &str, play: &Play) -> World {
        let host = Person { seat: 0, name: name_of(own_name), body: play.body(), holds: play.carried.as_ref().map(|c| c.pot.clone()) };
        World {
            ack: self.guests.iter().find(|g| g.seat == seat).map_or(0, |g| g.ack),
            time: play.time,
            speed: play.speed as u8,
            lamps: play.lamps.clone(),
            harvests: play.harvests,
            pots: play.pots.clone(),
            // With the guest: what they hold, as far as the house knows.
            people: std::iter::once(host).chain(self.guests.iter().filter_map(|g| Some(Person { seat: g.seat, name: g.name.clone(), body: g.body.clone()?, holds: play.held_by(g.seat) }))).collect(),
        }
    }
}

// ------------------------------------------------------------------ the guest's side

/// Somebody visiting, and what they did that the house has not confirmed yet.
pub struct Visiting {
    pub seat: u8,
    seq: u32,
    waiting: Vec<Act>,
    touched: HashMap<u32, u32>,
    lamps_touched: u32,
    /// Carrying was begun or ended with this one.
    carried: u32,
}

impl Visiting {
    /// Into the house they were let in to.
    pub fn enter(seat: u8, world: World, house: &House, light: &Light) -> (Self, Play) {
        let mut play = Play::new(house, light);
        play.pots.clear();
        play.visit(seat);
        let mut me = Self { seat, seq: 0, waiting: Vec::new(), touched: HashMap::new(), lamps_touched: 0, carried: 0 };
        play.time = world.time;
        me.hear(world, &mut play, house, light);
        (me, play)
    }

    /// Remembers what the player did in this step.
    pub fn did(&mut self, play: &mut Play) {
        for act in std::mem::take(&mut play.acts) {
            let next = self.seq + 1;
            match act.pot() {
                Some(id) => drop(self.touched.insert(id, next)),
                None => self.lamps_touched = next,
            }
            if matches!(act, Act::Lift { .. } | Act::Down { .. }) {
                self.carried = next;
            }
            // A can held over a pot is one long pour, not sixty a second.
            match (self.waiting.last_mut(), &act) {
                (Some(Act::Soil { id: a, by }), Act::Soil { id: b, by: more }) | (Some(Act::Water { id: a, by }), Act::Water { id: b, by: more }) if a == b => *by += more,
                _ => self.waiting.push(act),
            }
        }
    }

    /// What there is to say of it, a few times a second.
    pub fn say(&mut self) -> Option<Says> {
        if self.waiting.is_empty() {
            return None;
        }
        self.seq += 1;
        Some(Says::Acts { seq: self.seq, acts: std::mem::take(&mut self.waiting) })
    }

    /// Takes the house as the host says it is, except for what they do not know about yet.
    pub fn hear(&mut self, world: World, play: &mut Play, house: &House, light: &Light) {
        let known = |seq: u32| seq <= world.ack;
        self.touched.retain(|_, seq| *seq > world.ack);
        let mut old: HashMap<u32, Pot> = play.pots.drain(..).map(|p| (p.id, p)).collect();
        for mut pot in world.pots {
            if self.touched.contains_key(&pot.id) {
                // (If it is not there any more, it has just been taken away.)
                play.pots.extend(old.remove(&pot.id));
                continue;
            }
            match old.remove(&pot.id).filter(|was| was.at == pot.at) {
                Some(was) => (pot.light, pot.toward) = (was.light, was.toward),
                None => pot.find_light(house, light),
            }
            play.pots.push(pot);
        }
        play.pots.extend(old.into_values().filter(|p| self.touched.contains_key(&p.id)));
        if known(self.lamps_touched) {
            play.lamps = world.lamps;
        }
        // Between two words of it the clock goes on by itself; it is only set when it is off.
        const OFF: f32 = 0.0015;
        if (play.time - world.time).abs() > OFF * crate::play::SPEEDS[play.speed.min(2)] {
            play.time = world.time;
        }
        (play.speed, play.harvests) = ((world.speed as usize).min(crate::play::SPEEDS.len() - 1), world.harvests);
        if known(self.carried) {
            // Two people may have reached for the same pot: only one has it.
            let mine = world.people.iter().find(|p| p.seat == self.seat).and_then(|p| p.holds.as_ref()).map(|p| p.id);
            if play.carried.as_ref().is_some_and(|c| mine != Some(c.pot.id)) {
                play.carried = None;
                play.tell("SOMEBODY ELSE HAS THAT ONE");
            }
        }
        play.others = world.people.into_iter().filter(|p| p.seat != self.seat).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{play::Wish, shape::Dice};
    use std::collections::VecDeque;

    const FRAME: f32 = 1.0 / 60.0;

    /// A host and guests, with every word on its way for a while.
    struct Table {
        house: House,
        light: Light,
        host: Play,
        hosting: Hosting,
        guests: Vec<(Visiting, Play)>,
        up: VecDeque<(u32, u8, Vec<u8>)>,
        down: VecDeque<(u32, u8, Vec<u8>)>,
        now: u32,
    }

    /// Frames a word takes, a tenth of a second.
    const AWAY: u32 = 6;

    impl Table {
        fn new(many: usize) -> Self {
            let house = House::new();
            let light = Light::bake(&house);
            let host = Play::new(&house, &light);
            let mut t = Self { house, light, host, hosting: Hosting::default(), guests: Vec::new(), up: VecDeque::new(), down: VecDeque::new(), now: 0 };
            for i in 0..many {
                let seat = t.hosting.admit(VERSION, &format!("guest {i}")).expect("room");
                let world = t.hosting.world(seat, "host", &t.host);
                let said = Hears::read(&Hears::Welcome { seat, host: "HOST".into(), world }.write()).expect("readable");
                let Hears::Welcome { seat, world, .. } = said else { panic!() };
                t.guests.push(Visiting::enter(seat, world, &t.house, &t.light));
            }
            t
        }

        fn frame(&mut self, host: Wish, wishes: &[Wish]) {
            self.now += 1;
            while self.up.front().is_some_and(|m| m.0 <= self.now) {
                let (_, seat, bytes) = self.up.pop_front().expect("one");
                self.hosting.hear(seat, Says::read(&bytes).expect("readable"), &mut self.host, &self.house, &self.light);
            }
            self.host.step(&host, &self.house, &self.light, FRAME);
            self.hosting.show(&mut self.host);
            while self.down.front().is_some_and(|m| m.0 <= self.now) {
                let (_, seat, bytes) = self.down.pop_front().expect("one");
                let Some(Hears::World(world)) = Hears::read(&bytes) else { panic!() };
                if let Some((me, play)) = self.guests.iter_mut().find(|g| g.0.seat == seat) {
                    me.hear(world, play, &self.house, &self.light);
                }
            }
            for ((me, play), w) in self.guests.iter_mut().zip(wishes) {
                play.step(w, &self.house, &self.light, FRAME);
                me.did(play);
                if self.now % 4 == 0 {
                    self.up.push_back((self.now + AWAY, me.seat, Says::Body(play.body()).write()));
                    self.up.extend(me.say().map(|s| (self.now + AWAY, me.seat, s.write())));
                }
            }
            if self.now % 6 == 0 {
                for (me, _) in &self.guests {
                    self.down.push_back((self.now + AWAY, me.seat, Hears::World(self.hosting.world(me.seat, "host", &self.host)).write()));
                }
            }
        }

        fn wait(&mut self, frames: usize) {
            let idle = vec![Wish::default(); self.guests.len()];
            for _ in 0..frames {
                self.frame(Wish::default(), &idle);
            }
        }

        /// One guest does something, and the others stand about.
        fn does(&mut self, who: usize, w: Wish, frames: usize) {
            for i in 0..frames {
                let mut all = vec![Wish::default(); self.guests.len()];
                all[who] = Wish { used: w.used && i == 0, ..w };
                self.frame(Wish::default(), &all);
            }
        }

        fn same(&self) {
            for (_, play) in &self.guests {
                assert_eq!(play.pots.len(), self.host.pots.len());
                for (a, b) in play.pots.iter().zip(&self.host.pots) {
                    assert_eq!((a.id, a.kind, a.at, a.light), (b.id, b.kind, b.at, b.light));
                    assert!((a.soil - b.soil).abs() < 0.01 && (a.wet - b.wet).abs() < 0.02, "{a:?} {b:?}");
                    assert_eq!(a.plant.as_ref().map(|p| (p.species, p.seed, p.dead)), b.plant.as_ref().map(|p| (p.species, p.seed, p.dead)));
                }
                assert_eq!(Room::ALL.map(|r| play.lamps.contains(&r)), Room::ALL.map(|r| self.host.lamps.contains(&r)));
                // (Word of it is a moment old, and the clock may be running fast.)
                assert!((play.time - self.host.time).abs() < 0.005 * crate::play::SPEEDS[self.host.speed]);
            }
        }
    }

    fn look(p: &mut Play, from: Vec3, at: Vec3) {
        p.feet = from;
        let d = (at - p.eye()).normalize();
        (p.yaw, p.pitch) = ((-d.x).atan2(-d.z), d.y.asin());
    }

    fn with(tool: Tool) -> Wish {
        Wish { tool: Some(tool), ..Default::default() }
    }

    fn hold() -> Wish {
        Wish { using: true, used: true, ..Default::default() }
    }

    #[test]
    fn a_guest_grows_a_plant_in_the_hosts_house() {
        let mut t = Table::new(2);
        let spot = Vec3::new(10.6, 0.62, 0.5);
        look(&mut t.guests[0].1, Vec3::new(10.5, 0.0, 1.5), spot);
        t.does(0, with(Tool::Pots), 1);
        t.does(0, hold(), 1);
        assert_eq!((t.guests[0].1.pots.len(), t.host.pots.len()), (4, 3), "their own hand is quicker than the word of it");
        t.wait(30);
        assert_eq!(t.host.pots.len(), 4);
        t.same();
        look(&mut t.guests[0].1, Vec3::new(10.5, 0.0, 1.5), spot + Vec3::Y * 0.08);
        t.does(0, with(Tool::Soil), 1);
        t.does(0, hold(), 110);
        t.does(0, with(Tool::Seeds), 1);
        t.does(0, hold(), 1);
        t.does(0, with(Tool::Water), 1);
        t.does(0, hold(), 80);
        t.wait(40);
        t.same();
        let pot = t.host.pots.last().expect("it");
        assert!(pot.soil == 1.0 && pot.wet > 0.4 && pot.plant.is_some(), "{pot:?}");
        // The other guest sees it, and who did it.
        assert!(t.guests[1].1.pots.iter().any(|p| p.id == pot.id && p.plant.is_some()));
        assert_eq!(t.guests[1].1.others.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["HOST", "GUEST 0"]);
        t.does(1, Wish { lamp: true, ..Default::default() }, 1);
        t.wait(30);
        assert_eq!(t.host.lamps.len(), 1);
        t.same();
    }

    #[test]
    fn only_one_of_two_gets_the_pot() {
        let mut t = Table::new(2);
        for (_, play) in &mut t.guests {
            look(play, Vec3::new(1.2, 0.0, 4.86), Vec3::new(0.42, 0.25, 4.62));
        }
        t.frame(Wish::default(), &[with(Tool::Hands); 2]);
        t.frame(Wish::default(), &[hold(); 2]);
        assert!(t.guests.iter().all(|g| g.1.carried.is_some()), "both think so at first");
        t.wait(40);
        let have: Vec<bool> = t.guests.iter().map(|g| g.1.carried.is_some()).collect();
        assert_eq!(have.iter().filter(|h| **h).count(), 1, "{have:?}");
        assert_eq!(t.host.pots.len(), 2);
        assert_eq!(t.host.others.iter().filter(|p| p.holds.is_some()).count(), 1);
        t.same();
        // Whoever carries it off and leaves does not take it along; and it is in a save of the time.
        assert_eq!(t.host.save().lines().filter(|l| l.starts_with("pot=")).count(), 3);
        for seat in [1, 2] {
            t.hosting.part(seat, &mut t.host, &t.house, &t.light);
        }
        assert_eq!((t.host.pots.len(), t.host.others.len(), t.hosting.many()), (3, 0, 1));
    }

    #[test]
    fn four_people_making_a_mess_still_agree() {
        let mut t = Table::new(3);
        let mut d = Dice::new(12);
        let mut any = move || {
            let mut w = Wish { turn: glam::Vec2::new(d.roll() * 0.24 - 0.12, d.roll() * 0.1 - 0.05), walk: glam::Vec2::Y, using: d.roll() > 0.4, used: d.roll() > 0.9, ..Default::default() };
            if d.roll() > 0.96 {
                w.tool = Some(Tool::ALL[(d.roll() * 5.0) as usize % 5]);
                w.kind_by = 1;
            }
            (w.remove, w.undo, w.harvest, w.lamp, w.faster) = (d.roll() > 0.995, d.roll() > 0.99, d.roll() > 0.99, d.roll() > 0.997, d.roll() > 0.999);
            w
        };
        for _ in 0..60 * 60 * 3 {
            t.frame(any(), &[any(), any(), any()]);
        }
        t.wait(60);
        t.same();
        assert!(t.host.pots.len() > 5);
        let mut ids: Vec<u32> = t.host.pots.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), t.host.pots.len());
    }

    #[test]
    fn the_house_has_four_seats_and_one_version() {
        let mut h = Hosting::default();
        assert!(h.admit(VERSION + 1, "x").is_err());
        assert_eq!([0; 3].map(|_| h.admit(VERSION, " ").ok()), [Some(1), Some(2), Some(3)]);
        assert!(h.admit(VERSION, "one too many").is_err());
        assert_eq!(h.name(2), "GARDENER");
    }

    #[test]
    fn nonsense_from_outside_does_no_harm() {
        let mut d = Dice::new(99);
        let t = Table::new(1);
        let whole = Hears::World(t.hosting.world(1, "host", &t.host)).write();
        let acts = Says::Acts { seq: 1, acts: vec![Act::Put { id: 5, kind: PotKind::Blue, at: Vec3::ONE }, Act::RestorePot(t.host.pots[0].clone()), Act::Lamp(Room::Kitchen, true)] }.write();
        let (house, light) = (&t.house, &t.light);
        let mut play = Play::new(house, light);
        for i in 0..60_000 {
            let mut bytes = if i % 2 == 0 { whole.clone() } else { acts.clone() };
            for _ in 0..1 + (d.roll() * 6.0) as usize {
                let at = (d.roll() * bytes.len() as f32) as usize % bytes.len();
                bytes[at] = (d.roll() * 256.0) as u8;
            }
            bytes.truncate((d.roll() * 1.3 * bytes.len() as f32) as usize);
            Hears::read(&bytes);
            if let Some(Says::Acts { acts, .. }) = Says::read(&bytes) {
                for act in acts {
                    play.done_by(1, act, house, light);
                }
            }
        }
        assert!(play.pots.len() < 80 && play.pots.iter().all(|p| p.at.is_finite() && p.soil <= 1.0 && p.wet <= 1.31));
        play.step(&Wish::default(), house, light, FRAME);
    }
}
