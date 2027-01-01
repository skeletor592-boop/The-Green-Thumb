//! Up to four people in one house. The host's house is the real one: guests see their own hands at
//! work at once, say what they did, and are told how the house is after it. Nothing here knows how
//! that travels; `net.rs` does.

use crate::{ails::Cure, foods::Food, soils::Earth};
use crate::{
    house::{fittings::Fitting, House, Room, Site},
    light::Light,
    plants::{PotKind, Species},
    notices::Kind,
    play::{Mode, Night, Body, Play, Plant, Pot, Water},
    shelves::Shelf,
    stock::{List, Parcel, Stock},
};
use glam::Vec3;
use std::collections::HashMap;

#[cfg(test)]
mod tests;
mod wire;

pub use wire::rounded;

/// Both sides must speak the same. Raise it whenever a message changes.
pub const VERSION: u16 = 13;
/// With the host.
pub const MOST_PEOPLE: usize = 4;
/// Letters of a name.
pub const NAME: usize = 16;
/// Whose pot it was first is in the upper part of its number, so that no two people make the same.
pub const SEAT_SHIFT: u32 = 24;

/// Something done to the house.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Put { id: u32, kind: PotKind, at: Vec3, turn: f32 },
    Soil { id: u32, earth: Earth, by: f32 },
    /// Other soil for a pot that is too wet.
    Renew { id: u32, earth: Earth },
    /// Into a pot, or into the tank of a water system.
    Water { id: u32, by: f32 },
    Sow { id: u32, species: Species, seed: u32 },
    /// Fertilizer.
    Feed { id: u32, food: Food },
    /// A remedy.
    Treat { id: u32, cure: Cure },
    /// The sick leaves picked off.
    Prune { id: u32 },
    Lift { id: u32 },
    Down { id: u32, at: Vec3, turn: f32 },
    /// A tree that is carried goes into the earth, and its pot back to the storage room.
    Root { id: u32, at: Vec3 },
    /// Goes to bed, standing there; and so does everybody.
    Sleep { at: Vec3 },
    Harvest { id: u32 },
    /// The plant, or the pot if there is none in it.
    Remove { id: u32 },
    RestorePot(Pot),
    RestorePlant(u32, Plant),
    Lamp(Room, bool),
    /// Something else that is turned on or off.
    Fitting(Fitting, bool),
    PutUp(Shelf),
    TakeDown { id: u32 },
    Buy(List),
    /// A parcel.
    Open { id: u32 },
    /// The plant in a pot.
    Sell { id: u32 },
    /// The house with the garden.
    BuyHome(Site),
    /// Sprinklers for a house, and whether they are on.
    BuySprinklers(Site),
    Sprinklers(Site, bool),
    SellGoods(Species),
}

impl Act {
    fn pot(&self) -> Option<u32> {
        match self {
            Act::Put { id, .. } | Act::Soil { id, .. } | Act::Renew { id, .. } | Act::Water { id, .. } | Act::Sow { id, .. } | Act::Feed { id, .. } | Act::Treat { id, .. } | Act::Prune { id } | Act::Lift { id } | Act::Down { id, .. } | Act::Root { id, .. } | Act::Harvest { id } | Act::Remove { id } | Act::Sell { id } | Act::RestorePlant(id, _) => Some(*id),
            Act::RestorePot(pot) => Some(pot.id),
            _ => None,
        }
    }

    /// Whether it takes something out of the storage room or puts something in.
    fn trades(&self) -> bool {
        !matches!(self, Act::Water { .. } | Act::Prune { .. } | Act::Lift { .. } | Act::Down { .. } | Act::Lamp(..) | Act::Fitting(..) | Act::RestorePlant(..))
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

/// What is said of the speed while the clock stands.
const STILL: u8 = u8::MAX;

/// The house as it is, for one guest.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    /// The last of the guest's own doings that is in it.
    pub ack: u32,
    pub time: f32,
    /// How fast the clock runs, or [`STILL`].
    pub speed: u8,
    pub lamps: Vec<Room>,
    pub on: Vec<Fitting>,
    pub mode: Mode,
    /// How far the story is: goals that are reached, and how much of the next one is done.
    pub tale: (u8, u32),
    /// The house with the garden has been bought.
    pub bought: Site,
    pub water: Water,
    pub harvests: u32,
    pub pots: Vec<Pot>,
    pub shelves: Vec<Shelf>,
    pub parcels: Vec<Parcel>,
    pub stock: Stock,
    pub people: Vec<Person>,
    /// While everybody sleeps.
    pub night: Option<Night>,
}

/// What a guest says.
#[derive(Clone, Debug, PartialEq)]
pub enum Says {
    /// The token is a number of their own, to be known by when their line broke and they are back. 0: none.
    Hello { version: u16, name: String, token: u64 },
    Body(Body),
    Acts { seq: u32, acts: Vec<Act> },
}

/// And what they hear.
#[derive(Clone, Debug, PartialEq)]
pub enum Hears {
    Welcome { seat: u8, host: String, world: World },
    No(String),
    World(World),
    /// Only the people, which is said much more often: they move.
    People(Vec<Person>),
    /// Something happened in the house.
    News(Kind, String),
}

/// A name that can be written with our letters.
pub fn name_of(text: &str) -> String {
    let name = crate::files::tidy(text, NAME);
    if name.is_empty() { "GARDENER".into() } else { name }
}

struct Guest {
    seat: u8,
    name: String,
    token: u64,
    body: Option<Body>,
    ack: u32,
}

/// A guest as the others see them. They turn what they carry, and the rest of it is the house's.
fn person(g: &Guest, play: &Play) -> Option<Person> {
    let body = g.body.clone()?;
    let holds = play.held_by(g.seat).map(|pot| Pot { turn: body.turn, ..pot });
    Some(Person { seat: g.seat, name: g.name.clone(), body, holds })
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
    pub fn admit(&mut self, version: u16, name: &str, token: u64) -> Result<u8, &'static str> {
        if version != VERSION {
            return Err("YOUR TWO GAMES ARE NOT THE SAME VERSION");
        }
        let seat = (1..MOST_PEOPLE as u8).find(|s| self.guests.iter().all(|g| g.seat != *s)).ok_or("THE HOUSE IS FULL: FOUR PEOPLE IS THE MOST")?;
        self.guests.push(Guest { seat, name: name_of(name), token, body: None, ack: 0 });
        Ok(seat)
    }

    /// The seat of somebody who is back before they were missed.
    pub fn known(&self, version: u16, token: u64) -> Option<u8> {
        self.guests.iter().find(|g| version == VERSION && token != 0 && g.token == token).map(|g| g.seat)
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
        play.others = self.guests.iter().filter_map(|g| person(g, play)).collect();
    }

    /// Everybody in the house, the host first. With the guests: what they hold, as far as the house knows.
    pub fn people(&self, own_name: &str, play: &Play) -> Vec<Person> {
        let host = Person { seat: 0, name: name_of(own_name), body: play.body(), holds: play.carried.as_ref().map(|c| c.pot.clone()) };
        std::iter::once(host).chain(self.guests.iter().filter_map(|g| person(g, play))).collect()
    }

    /// The house, as one guest should hear of it.
    pub fn world(&self, seat: u8, own_name: &str, play: &Play) -> World {
        World {
            ack: self.guests.iter().find(|g| g.seat == seat).map_or(0, |g| g.ack),
            time: play.time,
            speed: if play.still { STILL } else { play.speed as u8 },
            lamps: play.lamps.clone(),
            on: play.on.clone(),
            mode: play.mode,
            tale: (play.tale.step, play.tale.have),
            bought: play.bought,
            water: play.water,
            harvests: play.harvests,
            pots: play.pots.clone(),
            shelves: play.shelves.clone(),
            parcels: play.parcels.clone(),
            stock: play.stock.clone(),
            people: self.people(own_name, play),
            night: play.night,
        }
    }
}

/// Somebody visiting, and what they did that the house has not confirmed yet.
pub struct Visiting {
    pub seat: u8,
    seq: u32,
    waiting: Vec<Act>,
    touched: HashMap<u32, u32>,
    lamps_touched: u32,
    shelves_touched: u32,
    parcels_touched: u32,
    stock_touched: u32,
    /// Carrying was begun or ended with this one.
    carried: u32,
}

impl Visiting {
    /// Into the house they were let in to.
    pub fn enter(seat: u8, world: World, house: &House, light: &Light) -> (Self, Play) {
        let mut play = Play::bare();
        // To whichever house the host is in.
        play.arrive(world.people.iter().find(|p| p.seat == 0).map_or(Site::Cabin, |p| Site::at(p.body.feet)));
        play.visit(seat);
        let mut me = Self { seat, seq: 0, waiting: Vec::new(), touched: HashMap::new(), lamps_touched: 0, shelves_touched: 0, parcels_touched: 0, stock_touched: 0, carried: 0 };
        play.time = world.time;
        me.hear(world, &mut play, house, light);
        (me, play)
    }

    /// Let in again after the line broke. What was said last may never have arrived, so all of it is taken as
    /// the host tells it; what was not said yet will be.
    pub fn again(&mut self, seat: u8, world: World, play: &mut Play, house: &House, light: &Light) {
        if seat != self.seat {
            // (What is put up or set out is numbered by the seat.)
            self.waiting.clear();
            play.sit(seat);
            self.seat = seat;
        }
        let said = if self.waiting.is_empty() { u32::MAX } else { self.seq };
        self.touched.retain(|_, seq| *seq > said);
        for touched in [&mut self.lamps_touched, &mut self.shelves_touched, &mut self.parcels_touched, &mut self.stock_touched, &mut self.carried] {
            if *touched <= said {
                *touched = 0;
            }
        }
        self.hear(world, play, house, light);
    }

    /// Where the others are now.
    pub fn see(&self, people: Vec<Person>, play: &mut Play) {
        play.others = people.into_iter().filter(|p| p.seat != self.seat).collect();
    }

    /// Remembers what the player did in this step.
    pub fn did(&mut self, play: &mut Play) {
        for act in std::mem::take(&mut play.acts) {
            let next = self.seq + 1;
            if let Some(id) = act.pot() {
                self.touched.insert(id, next);
            }
            if act.trades() {
                self.stock_touched = next;
            }
            match act {
                Act::Lamp(..) | Act::Fitting(..) => self.lamps_touched = next,
                Act::PutUp(_) | Act::TakeDown { .. } => self.shelves_touched = next,
                Act::Water { id, .. } if play.shelves.iter().any(|s| s.id == id) => self.shelves_touched = next,
                Act::Buy(_) | Act::Open { .. } => self.parcels_touched = next,
                _ => {}
            }
            if matches!(act, Act::Lift { .. } | Act::Down { .. } | Act::Root { .. }) {
                self.carried = next;
            }
            // A can held over a pot is one long pour, not sixty a second.
            match (self.waiting.last_mut(), &act) {
                (Some(Act::Soil { id: a, earth: of, by }), Act::Soil { id: b, earth, by: more }) if a == b && of == earth => *by += more,
                // (A hose is held over several.)
                (Some(Act::Water { .. }), Act::Water { id, by: more }) => {
                    let same = self.waiting.iter_mut().rev().map_while(|a| if let Act::Water { id, by } = a { Some((id, by)) } else { None }).find(|a| a.0 == id);
                    match same {
                        Some((_, by)) => *by += more,
                        None => self.waiting.push(act),
                    }
                }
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
    pub fn hear(&mut self, mut world: World, play: &mut Play, house: &House, light: &Light) {
        let known = |seq: u32| seq <= world.ack;
        self.touched.retain(|_, seq| *seq > world.ack);
        let mut old: HashMap<u32, Pot> = play.pots.drain(..).map(|p| (p.id, p)).collect();
        for mut pot in std::mem::take(&mut world.pots) {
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
            (play.lamps, play.on) = (world.lamps, world.on);
        }
        if known(self.stock_touched) {
            // (It goes with the money that was paid for it.)
            (play.stock, play.bought, play.water) = (world.stock, world.bought, world.water);
        }
        play.set_mode(world.mode);
        play.tale.hears(world.tale.0, world.tale.1);
        let mut moved = false;
        if known(self.shelves_touched) && play.shelves != world.shelves {
            (play.shelves, moved) = (world.shelves, true);
        }
        if known(self.parcels_touched) && play.parcels != world.parcels {
            // How long one has been open is counted here as well, more finely.
            for p in &mut world.parcels {
                if let (Some(open), Some(Some(was))) = (&mut p.open, play.parcels.iter().find(|w| w.id == p.id).map(|w| w.open)) {
                    *open = open.max(was);
                }
            }
            if world.parcels.iter().any(|p| p.slot.is_some() && play.parcels.iter().any(|w| w.id == p.id && w.slot.is_none())) {
                play.heard_from_afar.push(crate::play::Heard::Bell);
            }
            (play.parcels, moved) = (world.parcels, true);
        }
        if moved {
            play.rebuild();
        }
        // Between two words of it the clock goes on by itself; it is only set when it is off.
        const OFF: f32 = 0.0005;
        if (play.time - world.time).abs() > OFF * crate::play::SPEEDS[play.speed.min(2)] {
            play.time = world.time;
        }
        if let Some(night) = world.night {
            play.sleeps_too(night);
        }
        play.still = world.speed == STILL;
        (play.speed, play.harvests) = (if play.still { play.speed } else { world.speed as usize }.min(crate::play::SPEEDS.len() - 1), world.harvests);
        if known(self.carried) {
            // Two people may have reached for the same pot: only one has it.
            let mine = world.people.iter().find(|p| p.seat == self.seat).and_then(|p| p.holds.as_ref()).map(|p| p.id);
            if play.carried.as_ref().is_some_and(|c| mine != Some(c.pot.id)) {
                play.carried = None;
                play.tell("SOMEBODY ELSE HAS THAT ONE");
            }
        }
        self.see(world.people, play);
    }
}
