//! What is said between the host and the guests, as bytes. Small, and never trusted when read.

use super::{Act, Busy, Hears, Person, Says, World};
use crate::young::{Stage, Young};
use crate::{play::orders::{Desk, Order, Wants}, 
    ails::{self, Ail, Cure, Guard, Sick},
    foods::{Fed, Food, MOST_DAYS},
    house::{fittings::Fitting, Room, Site},
    notices::{Kind, News},
    outfit::{Outfit, Part},
    plants::{PotKind, Species},
    play::{Mode, Moved, Night, Tally, BRIMFUL, Body, Deed, Plant, Pot, Pours, Sprinklers, Tool, Water},
    shelves::{Shelf, ShelfKind},
    soils::{Earth, Mix, SOILS},
    stock::{CLEARED, DOORSTEP_HOLDS, Item, List, Parcel, Stock},
};
use std::f32::consts::TAU;
use glam::Vec3;

/// Millimetres, which is what places are rounded to everywhere.
const FINE: f32 = 1000.0;
/// In place of a fertilizer.
const NONE: u8 = 255;

/// Rounds a place the way it will be written: seen from the corner of the house it is by, for two bytes do
/// not reach from one house to the other.
pub fn rounded(at: Vec3) -> Vec3 {
    let corner = Site::at(at).origin();
    ((at - corner) * FINE).round() / FINE + corner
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
        let site = Site::at(p);
        self.u8(place(&Site::ALL, &site));
        for x in (p - site.origin()).to_array() {
            self.u16((x * FINE).round().clamp(-32_768.0, 32_767.0) as i16 as u16);
        }
        self
    }
    fn text(&mut self, s: &str) -> &mut Self {
        let s: String = s.chars().take(crate::notices::LETTERS).collect();
        self.u8(s.len().min(255) as u8);
        self.0.extend(s.bytes().take(255));
        self
    }
    fn plant(&mut self, p: &Plant) -> &mut Self {
        self.u8(place(&Species::ALL, &p.species)).u16((p.age * 65_535.0).round() as u16).share(p.health, 1.0).share(p.leggy, 1.0).u32(p.seed).u8(p.dead as u8);
        match p.sick {
            None => self.u8(NONE),
            Some(s) => self.u8(place(&Ail::ALL, &s.ail)).share(s.much, 1.0),
        };
        match p.guard {
            None => self.u8(NONE),
            Some(g) => self.u8(place(&Cure::ALL, &g.cure)).share(g.left, ails::MOST_DAYS),
        };
        match p.young {
            None => self.u8(NONE),
            Some(y) => self.u8(place(&Stage::ALL, &y.stage)).share(y.far, 1.0).u8(y.left),
        };
        self.share(p.over, 1.0).share(p.weeds, 1.0).u8(p.pollen)
    }
    fn pot(&mut self, p: &Pot) -> &mut Self {
        self.u32(p.id).u8(p.kind.number()).at(p.at).share(p.turn, TAU).share(p.soil, 1.0);
        for part in p.mix.soils() {
            self.share(part, 1.0);
        }
        self.share(p.mix.perlite, 1.0).share(p.wet, BRIMFUL);
        match p.fed {
            None => self.u8(NONE),
            Some(fed) => self.u8(place(&Food::ALL, &fed.food)).share(fed.left, MOST_DAYS),
        };
        self.u8(p.plant.is_some() as u8);
        if let Some(plant) = &p.plant {
            self.plant(plant);
        }
        self
    }
    fn body(&mut self, b: &Body) -> &mut Self {
        self.at(b.feet).f32(b.yaw).f32(b.pitch).u8(b.crouched as u8).u8(place(&Tool::ALL, &b.tool)).u8(place(&Pours::ALL, &b.pours));
        self.u8(b.kind).share(b.can, 1.0).u8(b.typing as u8 | (b.sits as u8) << 1).u8(place(&Deed::ALL, &b.deed)).u8(b.deeds).at(b.onto).share(b.turn, TAU);
        for part in Part::ALL {
            self.u8(b.outfit.which(part) as u8);
        }
        self
    }
    fn item(&mut self, item: Item) -> &mut Self {
        self.u16(Item::known().position(|i| i == item).unwrap_or(0) as u16)
    }
    fn list(&mut self, list: &List) -> &mut Self {
        self.u8(list.len().min(255) as u8);
        for (item, n) in list.iter().take(255) {
            self.item(*item).u8(*n);
        }
        self
    }
    fn shelf(&mut self, s: &Shelf) -> &mut Self {
        self.u32(s.id).u8(place(&ShelfKind::ALL, &s.kind)).at(s.at).u8(s.turn).share(s.tank, 1.0)
    }
    fn parcel(&mut self, p: &Parcel) -> &mut Self {
        const NOT_YET: u8 = 255;
        self.u32(p.id).f32(p.due).u8(p.slot.unwrap_or(NOT_YET)).u8(p.open.is_some() as u8).share(p.open.unwrap_or(0.0), CLEARED).list(&p.holds)
    }
    fn stock(&mut self, s: &Stock) -> &mut Self {
        self.u32(s.money);
        for x in s.soils {
            self.f32(x);
        }
        for n in s.seeds.iter().chain(&s.cans).chain(&s.pots).chain(&s.shelves).chain(&s.foods).chain(&s.cures).chain(&s.cuttings).chain(&s.goods) {
            self.u16(*n);
        }
        self
    }
    fn world(&mut self, w: &World) -> &mut Self {
        self.u32(w.number).u32(w.ack).f32(w.time).u8(w.speed).u32(w.harvests).u8(place(&Site::ALL, &w.bought)).f32(w.water.meter);
        for s in w.water.sprinklers {
            self.u8(s as u8);
        }
        self.u32(w.lamps.iter().fold(0, |bits, r| bits | 1 << place(&Room::ALL, r)));
        self.u16(w.on.iter().fold(0, |bits, x| bits | 1 << place(&Fitting::ALL, x))).u8(place(&Mode::ALL, &w.mode)).u8(w.tale.0).u32(w.tale.1);
        self.u32(w.pots.len() as u32);
        for p in &w.pots {
            self.pot(p);
        }
        self.u32(w.shelves.len() as u32);
        for s in &w.shelves {
            self.shelf(s);
        }
        self.u8(w.parcels.len() as u8);
        for p in &w.parcels {
            self.parcel(p);
        }
        self.u32(w.moved.number).u8(place(&Site::ALL, &w.moved.to)).u32(w.sky);
        self.u32(w.desk.fame).u32(w.desk.sent).u32(w.desk.came).f32(w.desk.next).u8(w.desk.orders.len() as u8);
        for o in &w.desk.orders {
            self.u32(o.id).u8(o.who).u8(place(&Species::ALL, &o.species)).u8(place(&Wants::ALL, &o.wants)).u8(o.many).u32(o.pays).f32(o.until).u8(o.taken as u8);
        }
        self.stock(&w.stock).people(&w.people).u8(w.night.is_some() as u8);
        if let Some(n) = &w.night {
            self.u32(n.number).u8(n.who).at(n.at).f32(n.gone).u8(n.tally.is_some() as u8);
            if let Some(t) = n.tally {
                self.f32(t.since).u32(t.harvests).u32(t.sown).u32(t.grown).u32(t.died).u32(t.earned).u32(t.spent).f32(t.litres);
            }
        }
        self
    }
    fn busy(&mut self, b: &Busy) -> &mut Self {
        self.u32(b.number).u8(b.acks.len() as u8);
        for (seat, ack) in &b.acks {
            self.u8(*seat).u32(*ack);
        }
        self.u8(b.pots.len().min(255) as u8);
        for p in b.pots.iter().take(255) {
            self.pot(p);
        }
        self.u8(b.tanks.len().min(255) as u8);
        for (id, tank) in b.tanks.iter().take(255) {
            self.u32(*id).share(*tank, 1.0);
        }
        self
    }
    fn people(&mut self, all: &[Person]) -> &mut Self {
        self.u8(all.len() as u8);
        for p in all {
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
        let corner = self.one(&Site::ALL)?.origin();
        let mut x = || self.u16().map(|x| x as i16 as f32 / FINE);
        Some(Vec3::new(x()?, x()?, x()?) + corner)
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
        let sick = match self.u8()? {
            NONE => None,
            n => Sick { ail: Ail::ALL.get(n as usize).copied()?, much: self.share(1.0)? }.sane(),
        };
        let guard = match self.u8()? {
            NONE => None,
            n => Guard { cure: Cure::ALL.get(n as usize).copied()?, left: self.share(ails::MOST_DAYS)? }.sane(),
        };
        let mut plant = Plant::told_of(species, age, health, leggy, seed, dead);
        (plant.sick, plant.guard) = (sick, guard);
        plant.young = match self.u8()? {
            NONE => None,
            n => Young { stage: Stage::ALL.get(n as usize).copied()?, far: self.share(1.0)?, left: self.u8()? }.sane(),
        };
        plant.over = self.share(1.0)?;
        plant.weeds = self.share(1.0)?;
        plant.pollen = self.u8()?.min(3);
        Some(plant)
    }
    fn mix(&mut self) -> Option<Mix> {
        let mut soils = [0.0; SOILS];
        for part in &mut soils {
            *part = self.share(1.0)?;
        }
        Some(Mix::with(soils, self.share(1.0)?))
    }
    fn pot(&mut self) -> Option<Pot> {
        let (id, kind, at, turn, soil, mix, wet) = (self.u32()?, PotKind::numbered(self.u8()?)?, self.at()?, self.share(TAU)?, self.share(1.0)?, self.mix()?, self.share(BRIMFUL)?);
        let fed = match self.u8()? {
            NONE => None,
            food => Fed { food: Food::ALL.get(food as usize).copied()?, left: self.share(MOST_DAYS)? }.sane(),
        };
        let plant = if self.yes()? { Some(self.plant()?) } else { None };
        Some(Pot { id, kind, at, turn, soil, mix, wet, plant, fed, light: 0.0, toward: Vec3::Z })
    }
    fn body(&mut self) -> Option<Body> {
        let (feet, yaw, pitch, crouched, tool, pours) = (self.at()?, self.f32()?, self.f32()?.clamp(-1.6, 1.6), self.yes()?, self.one(&Tool::ALL)?, self.one(&Pours::ALL)?);
        let (kind, can, sits) = (self.u8()?, self.share(1.0)?, self.u8()?);
        Some(Body { feet, yaw, pitch, crouched, tool, kind, pours, can, typing: sits & 1 != 0, sits: sits & 2 != 0, deed: self.one(&Deed::ALL)?, deeds: self.u8()?, onto: self.at()?, turn: self.share(TAU)?, outfit: self.outfit()? })
    }
    fn outfit(&mut self) -> Option<Outfit> {
        let mut outfit = Outfit::default();
        for part in Part::ALL {
            outfit = outfit.with(part, self.u8()? as usize)?;
        }
        Some(outfit)
    }
    fn item(&mut self) -> Option<Item> {
        Item::known().nth(self.u16()? as usize)
    }
    fn list(&mut self) -> Option<List> {
        (0..self.u8()?).map(|_| Some((self.item()?, self.u8()?))).collect()
    }
    fn shelf(&mut self) -> Option<Shelf> {
        Some(Shelf { id: self.u32()?, kind: self.one(&ShelfKind::ALL)?, at: self.at()?, turn: self.u8()? % 4, tank: self.share(1.0)? })
    }
    fn parcel(&mut self) -> Option<Parcel> {
        let (id, due, slot) = (self.u32()?, self.f32()?, Some(self.u8()?).filter(|s| (*s as usize) < DOORSTEP_HOLDS));
        let (is_open, since) = (self.yes()?, self.share(CLEARED)?);
        Some(Parcel { id, due, slot, open: is_open.then_some(since), holds: self.list()? })
    }
    fn stock(&mut self) -> Option<Stock> {
        let mut s = Stock { money: self.u32()?, ..Stock::EMPTY };
        for x in &mut s.soils {
            *x = self.f32()?;
        }
        for n in s.seeds.iter_mut().chain(&mut s.cans).chain(&mut s.pots).chain(&mut s.shelves).chain(&mut s.foods).chain(&mut s.cures).chain(&mut s.cuttings).chain(&mut s.goods) {
            *n = self.u16()?;
        }
        Some(s.sane())
    }
    fn world(&mut self) -> Option<World> {
        let number = self.u32()?;
        let (ack, time, speed, harvests, bought) = (self.u32()?, self.f32()?, self.u8()?, self.u32()?, self.one(&Site::ALL)?);
        let water = Water { meter: self.f32()?, sprinklers: [self.one(&Sprinklers::ALL)?, self.one(&Sprinklers::ALL)?, self.one(&Sprinklers::ALL)?], used: 0.0 };
        let bits = self.u32()?;
        let lamps = Room::ALL.into_iter().enumerate().filter(|(i, _)| bits >> i & 1 == 1).map(|(_, r)| r).collect();
        let bits = self.u16()?;
        let on = Fitting::ALL.into_iter().enumerate().filter(|(i, _)| bits >> i & 1 == 1).map(|(_, x)| x).collect();
        let (mode, tale) = (self.one(&Mode::ALL)?, (self.u8()?, self.u32()?));
        let pots = (0..self.u32()?).map(|_| self.pot()).collect::<Option<_>>()?;
        let shelves = (0..self.u32()?).map(|_| self.shelf()).collect::<Option<_>>()?;
        let parcels = (0..self.u8()?).map(|_| self.parcel()).collect::<Option<_>>()?;
        let moved = Moved { number: self.u32()?, to: self.one(&Site::ALL)? };
        let sky = self.u32()?;
        let mut desk = Desk { fame: self.u32()?, sent: self.u32()?, came: self.u32()?, next: self.f32()?, orders: Vec::new() };
        for _ in 0..self.u8()? {
            desk.orders.push(Order { id: self.u32()?, who: self.u8()?, species: self.one(&Species::ALL)?, wants: self.one(&Wants::ALL)?, many: self.u8()?, pays: self.u32()?, until: self.f32()?, taken: self.yes()? });
        }
        let stock = self.stock()?;
        let people = self.people()?;
        let night = if self.yes()? { Some(self.night()?) } else { None };
        Some(World { number, ack, time, speed, lamps, on, mode, tale, bought, water, harvests, pots, shelves, parcels, stock, people, night, moved, sky, desk })
    }
    fn night(&mut self) -> Option<Night> {
        let (number, who, at, gone) = (self.u32()?, self.u8()?, self.at()?, self.f32()?.max(0.0));
        let tally = if self.yes()? {
            Some(Tally { since: self.f32()?, harvests: self.u32()?, sown: self.u32()?, grown: self.u32()?, died: self.u32()?, earned: self.u32()?, spent: self.u32()?, litres: self.f32()? })
        } else {
            None
        };
        Some(Night { number, who, at, gone, tally })
    }
    fn busy(&mut self) -> Option<Busy> {
        let number = self.u32()?;
        let acks = (0..self.u8()?).map(|_| Some((self.u8()?, self.u32()?))).collect::<Option<_>>()?;
        let pots = (0..self.u8()?).map(|_| self.pot()).collect::<Option<_>>()?;
        let tanks = (0..self.u8()?).map(|_| Some((self.u32()?, self.share(1.0)?))).collect::<Option<_>>()?;
        Some(Busy { number, acks, pots, tanks })
    }
    fn people(&mut self) -> Option<Vec<Person>> {
        (0..self.u8()?).map(|_| {
            let (seat, name, body) = (self.u8()?, self.text()?, self.body()?);
            Some(Person { seat, name, body, holds: if self.yes()? { Some(self.pot()?) } else { None } })
        }).collect()
    }
    fn act(&mut self) -> Option<Act> {
        Some(match self.u8()? {
            0 => Act::Put { id: self.u32()?, kind: PotKind::numbered(self.u8()?)?, at: self.at()?, turn: self.share(TAU)? },
            1 => Act::Soil { id: self.u32()?, earth: self.one(&Earth::ALL)?, by: self.f32()? },
            2 => Act::Water { id: self.u32()?, by: self.f32()? },
            3 => Act::Sow { id: self.u32()?, species: self.one(&Species::ALL)?, seed: self.u32()? },
            4 => Act::Lift { id: self.u32()? },
            5 => Act::Down { id: self.u32()?, at: self.at()?, turn: self.share(TAU)? },
            6 => Act::Harvest { id: self.u32()? },
            7 => Act::Remove { id: self.u32()? },
            8 => Act::RestorePot(self.pot()?),
            9 => Act::RestorePlant(self.u32()?, self.plant()?),
            25 => Act::Fitting(self.one(&Fitting::ALL)?, self.yes()?),
            10 => Act::Lamp(self.one(&Room::ALL)?, self.yes()?),
            11 => Act::PutUp(self.shelf()?),
            12 => Act::TakeDown { id: self.u32()? },
            13 => Act::Buy(self.list()?),
            14 => Act::Open { id: self.u32()? },
            15 => Act::Sell { id: self.u32()? },
            16 => Act::SellGoods(self.one(&Species::ALL)?),
            17 => Act::Feed { id: self.u32()?, food: self.one(&Food::ALL)? },
            18 => Act::Treat { id: self.u32()?, cure: self.one(&Cure::ALL)?, well: self.share(1.0)? },
            19 => Act::Prune { id: self.u32()? },
            20 => Act::BuyHome(self.one(&Site::ALL)?),
            38 => Act::TakeOrder(self.u32()?),
            39 => Act::SendOrder(self.u32()?),
            37 => Act::Travel(self.one(&Site::ALL)?),
            21 => Act::BuySprinklers(self.one(&Site::ALL)?),
            22 => Act::Sprinklers(self.one(&Site::ALL)?, self.yes()?),
            23 => Act::Root { id: self.u32()?, at: self.at()? },
            26 => Act::Renew { id: self.u32()?, earth: self.one(&Earth::ALL)? },
            27 => Act::Cut { id: self.u32()? },
            28 => Act::Stick { id: self.u32()?, species: self.one(&Species::ALL)?, seed: self.u32()? },
            34 => Act::Weed { id: self.u32()?, out: self.u8()? },
            35 => Act::Pollinate { id: self.u32()?, well: self.u8()? },
            36 => Act::Cook { well: self.u8()?, what: (0..self.u8()?).map(|_| Some((self.one(&Species::ALL)?, self.u8()?))).collect::<Option<_>>()? },
            29 => Act::Trim { id: self.u32()?, clean: self.u8()? },
            30 => Act::Dig { id: self.u32()?, ball: self.u32()? },
            31 => Act::PlantIn { id: self.u32()?, to: self.u32()? },
            32 => Act::PlantOut { id: self.u32()?, at: self.at()? },
            33 => Act::PutBack { id: self.u32()?, home: self.u32()? },
            24 => Act::Sleep { at: self.at()? },
            _ => return None,
        })
    }
}

impl Says {
    pub fn write(&self) -> Vec<u8> {
        let mut p = Pen::default();
        match self {
            Says::Hello { version, name, token } => p.u8(0).u16(*version).text(name).u32(*token as u32).u32((*token >> 32) as u32),
            Says::Body(body) => p.u8(1).body(body),
            Says::Chat(text) => p.u8(3).text(text),
            Says::Ping(at) => p.u8(4).at(*at),
            Says::Acts { seq, acts } => {
                p.u8(2).u32(*seq).u16(acts.len() as u16);
                for act in acts {
                    match act {
                        Act::Put { id, kind, at, turn } => p.u8(0).u32(*id).u8(kind.number()).at(*at).share(*turn, TAU),
                        Act::Soil { id, earth, by } => p.u8(1).u32(*id).u8(place(&Earth::ALL, earth)).f32(*by),
                        Act::Renew { id, earth } => p.u8(26).u32(*id).u8(place(&Earth::ALL, earth)),
                        Act::Water { id, by } => p.u8(2).u32(*id).f32(*by),
                        Act::Sow { id, species, seed } => p.u8(3).u32(*id).u8(place(&Species::ALL, species)).u32(*seed),
                        Act::Lift { id } => p.u8(4).u32(*id),
                        Act::Down { id, at, turn } => p.u8(5).u32(*id).at(*at).share(*turn, TAU),
                        Act::Sleep { at } => p.u8(24).at(*at),
                        Act::Root { id, at } => p.u8(23).u32(*id).at(*at),
                        Act::Harvest { id } => p.u8(6).u32(*id),
                        Act::Remove { id } => p.u8(7).u32(*id),
                        Act::RestorePot(pot) => p.u8(8).pot(pot),
                        Act::RestorePlant(id, plant) => p.u8(9).u32(*id).plant(plant),
                        Act::Fitting(what, on) => p.u8(25).u8(place(&Fitting::ALL, what)).u8(*on as u8),
                        Act::Lamp(room, on) => p.u8(10).u8(place(&Room::ALL, room)).u8(*on as u8),
                        Act::PutUp(shelf) => p.u8(11).shelf(shelf),
                        Act::TakeDown { id } => p.u8(12).u32(*id),
                        Act::Buy(list) => p.u8(13).list(list),
                        Act::Open { id } => p.u8(14).u32(*id),
                        Act::Sell { id } => p.u8(15).u32(*id),
                        Act::Feed { id, food } => p.u8(17).u32(*id).u8(place(&Food::ALL, food)),
                        Act::Treat { id, cure, well } => p.u8(18).u32(*id).u8(place(&Cure::ALL, cure)).share(*well, 1.0),
                        Act::Cut { id } => p.u8(27).u32(*id),
                        Act::Stick { id, species, seed } => p.u8(28).u32(*id).u8(place(&Species::ALL, species)).u32(*seed),
                        Act::Weed { id, out } => p.u8(34).u32(*id).u8(*out),
                        Act::Pollinate { id, well } => p.u8(35).u32(*id).u8(*well),
                        Act::Cook { what, well } => {
                            p.u8(36).u8(*well).u8(what.len() as u8);
                            for (species, n) in what {
                                p.u8(place(&Species::ALL, species)).u8(*n);
                            }
                            &mut p
                        }
                        Act::Trim { id, clean } => p.u8(29).u32(*id).u8(*clean),
                        Act::Dig { id, ball } => p.u8(30).u32(*id).u32(*ball),
                        Act::PlantIn { id, to } => p.u8(31).u32(*id).u32(*to),
                        Act::PlantOut { id, at } => p.u8(32).u32(*id).at(*at),
                        Act::PutBack { id, home } => p.u8(33).u32(*id).u32(*home),
                        Act::Prune { id } => p.u8(19).u32(*id),
                        Act::BuyHome(site) => p.u8(20).u8(place(&Site::ALL, site)),
                        Act::TakeOrder(id) => p.u8(38).u32(*id),
                        Act::SendOrder(id) => p.u8(39).u32(*id),
                        Act::Travel(site) => p.u8(37).u8(place(&Site::ALL, site)),
                        Act::BuySprinklers(site) => p.u8(21).u8(place(&Site::ALL, site)),
                        Act::Sprinklers(site, on) => p.u8(22).u8(place(&Site::ALL, site)).u8(*on as u8),
                        Act::SellGoods(species) => p.u8(16).u8(place(&Species::ALL, species)),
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
            // (Older ones have no token.)
            0 => Says::Hello { version: r.u16()?, name: r.text()?, token: r.u32().unwrap_or(0) as u64 | (r.u32().unwrap_or(0) as u64) << 32 },
            1 => Says::Body(r.body()?),
            2 => Says::Acts { seq: r.u32()?, acts: (0..r.u16()?).map(|_| r.act()).collect::<Option<_>>()? },
            3 => Says::Chat(r.text()?),
            4 => Says::Ping(r.at()?),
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
            Hears::News(News { kind, text, about }) => p.u8(3).u8(place(&Kind::ALL, kind)).text(text).u8(about.is_some() as u8).u32(about.unwrap_or(0)),
            Hears::Chat { seat, name, text } => p.u8(5).u8(*seat).text(name).text(text),
            Hears::Ping { seat, at } => p.u8(6).u8(*seat).at(*at),
            Hears::People(people, busy) => p.u8(4).people(people).busy(busy),
        };
        p.0
    }

    pub fn read(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader(bytes);
        Some(match r.u8()? {
            0 => Hears::Welcome { seat: r.u8()?, host: r.text()?, world: r.world()? },
            1 => Hears::No(r.text()?),
            2 => Hears::World(r.world()?),
            3 => {
                let (kind, text, has, plant) = (r.one(&Kind::ALL)?, r.text()?, r.yes()?, r.u32()?);
                Hears::News(News { kind, text, about: has.then_some(plant) })
            }
            4 => Hears::People(r.people()?, r.busy()?),
            5 => Hears::Chat { seat: r.u8()?, name: r.text()?, text: r.text()? },
            6 => Hears::Ping { seat: r.u8()?, at: r.at()? },
            _ => return None,
        })
    }
}
