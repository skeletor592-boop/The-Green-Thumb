//! Up to four people in one house. The host's house is the real one: guests see their own hands at
//! work at once, say what they did, and are told how the house is after it. Nothing here knows how
//! that travels; `net.rs` does.

use crate::{play::orders::Desk, ails::Cure, foods::Food, soils::Earth};
use crate::{
    house::{fittings::Fitting, House, Room, Site},
    light::Light,
    plants::{PotKind, Species},
    notices::News,
    play::{Mode, Moved, Night, Body, Play, Plant, Pot, Pours, Water},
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
pub const VERSION: u16 = 19;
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
    /// A remedy, and how well it was aimed, 0 to 1.
    Treat { id: u32, cure: Cure, well: f32 },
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
    /// To another house that is theirs, and everybody with them.
    Travel(Site),
    BuyHome(Site),
    /// Sprinklers for a house, and whether they are on.
    BuySprinklers(Site),
    Sprinklers(Site, bool),
    SellGoods(Species),
    /// Says yes to what somebody ordered, and sends it off.
    TakeOrder(u32),
    SendOrder(u32),
    /// A piece of a plant for the bag.
    Cut { id: u32 },
    /// A cutting into a pot or a jar.
    Stick { id: u32, species: Species, seed: u32 },
    /// What is overgrown is trimmed, with so many clean cuts.
    Trim { id: u32, clean: u8 },
    /// So many weeds are pulled out around a plant.
    Weed { id: u32, out: u8 },
    /// Its flowers are pollinated, so well, up to 3.
    Pollinate { id: u32, well: u8 },
    /// A meal is cooked of what was picked, so well, up to 5, and sold.
    Cook { what: Vec<(Species, u8)>, well: u8 },
    /// A plant is dug up, and carried from then on by a number of its own.
    Dig { id: u32, ball: u32 },
    /// It is planted in a pot, or in the earth,
    PlantIn { id: u32, to: u32 },
    PlantOut { id: u32, at: Vec3 },
    /// or goes back where it came from. (Which pot that was is only for whoever does it.)
    PutBack { id: u32, home: u32 },
}

impl Act {
    fn pot(&self) -> Option<u32> {
        match self {
            Act::Put { id, .. } | Act::Soil { id, .. } | Act::Renew { id, .. } | Act::Water { id, .. } | Act::Sow { id, .. } | Act::Feed { id, .. } | Act::Treat { id, .. } | Act::Prune { id } | Act::Lift { id } | Act::Down { id, .. } | Act::Root { id, .. } | Act::Harvest { id } | Act::Remove { id } | Act::Sell { id } | Act::RestorePlant(id, _) | Act::Cut { id } | Act::Stick { id, .. } | Act::Trim { id, .. } | Act::Weed { id, .. } | Act::Pollinate { id, .. } | Act::Dig { id, .. } | Act::PlantOut { id, .. } | Act::PlantIn { to: id, .. } | Act::PutBack { home: id, .. } => Some(*id),
            Act::RestorePot(pot) => Some(pot.id),
            _ => None,
        }
    }

    /// Whether it takes something out of the storage room or puts something in.
    fn trades(&self) -> bool {
        !matches!(self, Act::Water { .. } | Act::Prune { .. } | Act::Weed { .. } | Act::Pollinate { .. } | Act::Lift { .. } | Act::Down { .. } | Act::Lamp(..) | Act::Fitting(..) | Act::RestorePlant(..) | Act::Dig { .. } | Act::PlantIn { .. } | Act::PlantOut { .. } | Act::PutBack { .. } | Act::Travel(_))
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

/// The pots and tanks that somebody is at just now. They are told as often as where everybody is, so that a pot fills
/// while it is seen to be filled, however large the house is and however much of the rest gets lost on the way.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Busy {
    /// Which word of the host this is: each has a higher number than the one before.
    pub number: u32,
    /// For each guest's seat, the last of their own doings that is in it.
    pub acks: Vec<(u8, u32)>,
    pub pots: Vec<Pot>,
    /// Water systems, and how full each is.
    pub tanks: Vec<(u32, f32)>,
}

/// What is said of the speed while the clock stands.
const STILL: u8 = u8::MAX;

/// The house as it is, for one guest.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    /// As in [`Busy`]. What comes later than something newer is not heard.
    pub number: u32,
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
    /// The last house that everybody went to together.
    pub moved: Moved,
    /// What the weather follows from.
    pub sky: u32,
    pub desk: Desk,
}

/// What a guest says.
#[derive(Clone, Debug, PartialEq)]
pub enum Says {
    /// The token is a number of their own, to be known by when their line broke and they are back. 0: none.
    Hello { version: u16, name: String, token: u64 },
    Body(Body),
    Acts { seq: u32, acts: Vec<Act> },
    /// Something they wrote to everybody.
    Chat(String),
    /// They point at something.
    Ping(Vec3),
}

/// And what they hear.
#[derive(Clone, Debug, PartialEq)]
pub enum Hears {
    Welcome { seat: u8, host: String, world: World },
    No(String),
    World(World),
    /// Only the people and what they are at, which is said much more often: they move.
    People(Vec<Person>, Busy),
    /// Something happened in the house.
    News(News),
    /// Somebody wrote something: where they sit, their name, and what.
    Chat { seat: u8, name: String, text: String },
    /// Somebody points at something.
    Ping { seat: u8, at: Vec3 },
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

/// Somebody at work: how many things they have done, and for how long what they do is still told of.
struct AtWork {
    seat: u8,
    deeds: u8,
    left: f32,
}

/// A guest as the others see them. They turn what they carry, and the rest of it is the house's.
fn person(g: &Guest, play: &Play) -> Option<Person> {
    let body = g.body.clone()?;
    let holds = play.held_by(g.seat).map(|pot| Pot { turn: body.turn, ..pot });
    Some(Person { seat: g.seat, name: g.name.clone(), body, holds })
}

/// A pot that was heard of, with the light where it stands: that is known if it stands where it stood.
fn lit(mut pot: Pot, was: Option<&Pot>, house: &House, light: &Light) -> Pot {
    match was.filter(|was| was.at == pot.at) {
        Some(was) => (pot.light, pot.toward) = (was.light, was.toward),
        None => pot.find_light(house, light),
    }
    pot
}

/// Who is visiting.
#[derive(Default)]
pub struct Hosting {
    guests: Vec<Guest>,
    at_work: Vec<AtWork>,
    number: u32,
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
            // (`net.rs` passes on what is written and pointed at.)
            Says::Hello { .. } | Says::Chat(_) | Says::Ping(_) => {}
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

    /// Notices who is at work, a frame at a time, and counts what is said.
    pub fn watch(&mut self, play: &Play, dt: f32) {
        /// Seconds that something is told of after it was done: until the whole house has been told of too.
        const LASTS: f32 = 1.0;
        self.number = self.number.wrapping_add(1);
        let own = play.body();
        let all: Vec<(u8, &Body)> = std::iter::once((0, &own)).chain(self.guests.iter().filter_map(|g| Some((g.seat, g.body.as_ref()?)))).collect();
        self.at_work.retain(|w| all.iter().any(|a| a.0 == w.seat));
        for (seat, body) in all {
            let i = self.at_work.iter().position(|w| w.seat == seat).unwrap_or_else(|| {
                self.at_work.push(AtWork { seat, deeds: body.deeds, left: 0.0 });
                self.at_work.len() - 1
            });
            let w = &mut self.at_work[i];
            w.left = if w.deeds != body.deeds || matches!(body.pours, Pours::Water | Pours::Soil) { LASTS } else { w.left - dt };
            w.deeds = body.deeds;
        }
    }

    /// What they are at, as it is now.
    pub fn busy(&self, play: &Play) -> Busy {
        /// Metres about the place where somebody works, as far as a hose wets; and the most that is told for each.
        const ABOUT: f32 = 1.1;
        const MOST: usize = 10;
        let own = play.body();
        let mut busy = Busy { number: self.number, acks: self.guests.iter().map(|g| (g.seat, g.ack)).collect(), ..Busy::default() };
        for w in self.at_work.iter().filter(|w| w.left > 0.0) {
            let Some(body) = (if w.seat == 0 { Some(&own) } else { self.guests.iter().find(|g| g.seat == w.seat).and_then(|g| g.body.as_ref()) }) else { continue };
            let mut near: Vec<(f32, &Pot)> = play.pots.iter().map(|p| (p.at.distance(body.onto), p)).filter(|p| p.0 < ABOUT).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, pot) in near.into_iter().take(MOST) {
                if busy.pots.iter().all(|p| p.id != pot.id) {
                    busy.pots.push(pot.clone());
                }
            }
            for s in play.shelves.iter().filter(|s| s.kind.def().tank > 0.0 && s.at.distance(body.onto) < ABOUT * 2.0) {
                if busy.tanks.len() < MOST && busy.tanks.iter().all(|t| t.0 != s.id) {
                    busy.tanks.push((s.id, s.tank));
                }
            }
        }
        busy
    }

    /// The house, as one guest should hear of it.
    pub fn world(&self, seat: u8, own_name: &str, play: &Play) -> World {
        World {
            number: self.number,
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
            moved: play.moved,
            sky: play.sky,
            desk: play.desk.clone(),
        }
    }
}

/// Somebody visiting, and what they did that the house has not confirmed yet.
pub struct Visiting {
    pub seat: u8,
    seq: u32,
    waiting: Vec<Act>,
    /// What was said and may not have been heard yet, with the word it was said in.
    said: Vec<(u32, Act)>,
    /// The last word of the whole house, and the later ones of single pots and tanks.
    heard: Option<u32>,
    /// The last of this player's doings that the host is known to have heard of.
    acked: u32,
    later: HashMap<u32, u32>,
    touched: HashMap<u32, u32>,
    lamps_touched: u32,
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
        // (Or is on the way to.)
        let with_host = world.people.iter().find(|p| p.seat == 0).map_or(Site::Cabin, |p| Site::at(p.body.feet));
        play.moved = world.moved;
        play.sky = world.sky;
        play.arrive(if world.moved.number > 0 && world.night.is_none() { world.moved.to } else { with_host });
        play.visit(seat);
        // (Whoever is back before they were missed goes on where the host has heard of them.)
        let mut me = Self { seat, seq: world.ack, waiting: Vec::new(), said: Vec::new(), heard: None, acked: 0, later: HashMap::new(), touched: HashMap::new(), lamps_touched: 0, parcels_touched: 0, stock_touched: 0, carried: 0 };
        play.time = world.time;
        me.hear(world, &mut play, house, light);
        play.count_on();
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
        // (The host counts anew if it is another evening.)
        play.moved = Moved::default();
        self.said.clear();
        self.later.clear();
        (self.heard, self.acked) = (None, 0);
        let said = if self.waiting.is_empty() { u32::MAX } else { self.seq };
        self.touched.retain(|_, seq| *seq > said);
        for touched in [&mut self.lamps_touched, &mut self.parcels_touched, &mut self.stock_touched, &mut self.carried] {
            if *touched <= said {
                *touched = 0;
            }
        }
        self.hear(world, play, house, light);
        play.count_on();
    }

    /// Where the others are now, and what has become of what they are at.
    pub fn see(&mut self, people: Vec<Person>, busy: Busy, play: &mut Play, house: &House, light: &Light) {
        self.meet(people, play);
        if self.heard.is_some_and(|newest| (busy.number.wrapping_sub(newest) as i32) < 0) {
            return;
        }
        self.acks(busy.acks.iter().find(|a| a.0 == self.seat).map_or(0, |a| a.1));
        for pot in busy.pots {
            let Some(pot) = self.poured_since(&pot) else { continue };
            if play.carried.as_ref().is_some_and(|c| c.pot.id == pot.id) {
                continue;
            }
            self.later.insert(pot.id, busy.number);
            let was = play.pots.iter().position(|p| p.id == pot.id);
            let pot = lit(pot, was.map(|i| &play.pots[i]), house, light);
            match was {
                Some(i) => play.pots[i] = pot,
                None => play.pots.push(pot),
            }
        }
        for (id, tank) in busy.tanks {
            if let Some(s) = play.shelves.iter_mut().find(|s| s.id == id) {
                s.tank = (tank + self.run_since(id)).min(1.0);
                self.later.insert(id, busy.number);
            }
        }
    }

    /// The host has heard of everything up to that one.
    fn acks(&mut self, ack: u32) {
        self.acked = self.acked.max(ack);
        let acked = self.acked;
        self.touched.retain(|_, seq| *seq > acked);
        self.said.retain(|a| a.0 > acked);
    }

    /// The water this player has run into a tank that the host has not heard of yet.
    fn run_since(&self, id: u32) -> f32 {
        self.unheard().filter_map(|a| if let Act::Water { id: to, by } = a && *to == id { Some(by) } else { None }).sum()
    }

    fn meet(&self, people: Vec<Person>, play: &mut Play) {
        // What somebody has taken up is not in its old place any more.
        play.pots.retain(|p| self.touched.contains_key(&p.id) || people.iter().filter(|o| o.seat != self.seat).all(|o| o.holds.as_ref().is_none_or(|h| h.id != p.id)));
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
                Act::Buy(_) | Act::Open { .. } => self.parcels_touched = next,
                _ => {}
            }
            if matches!(act, Act::Lift { .. } | Act::Down { .. } | Act::Root { .. } | Act::Dig { .. } | Act::PlantIn { .. } | Act::PlantOut { .. } | Act::PutBack { .. }) {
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
        let acts = std::mem::take(&mut self.waiting);
        self.said.extend(acts.iter().map(|a| (self.seq, a.clone())));
        Some(Says::Acts { seq: self.seq, acts })
    }

    /// What this player did and the host has not heard of yet, the oldest first.
    fn unheard(&self) -> impl Iterator<Item = &Act> {
        self.said.iter().map(|a| &a.1).chain(&self.waiting)
    }

    /// A pot as the host knows it, with what this player has poured into it since. None if they have done something
    /// else to it, for then it is as they know it.
    fn poured_since(&self, pot: &Pot) -> Option<Pot> {
        let (id, mut pot) = (pot.id, pot.clone());
        for act in self.unheard().filter(|a| a.pot() == Some(id)) {
            match act {
                Act::Water { by, .. } => {
                    pot.pour(*by);
                }
                Act::Soil { earth, by, .. } => if let Ok(missing) = pot.takes(*earth) {
                    pot.fill(*earth, by.min(missing));
                },
                _ => return None,
            }
        }
        Some(pot)
    }

    /// Takes the house as the host says it is, except for what they do not know about yet.
    pub fn hear(&mut self, mut world: World, play: &mut Play, house: &House, light: &Light) {
        // (One that was long on its way, and is older than what was heard since.)
        if self.heard.is_some_and(|newest| (world.number.wrapping_sub(newest) as i32) < 0) || world.ack < self.acked {
            return;
        }
        self.heard = Some(world.number);
        self.later.retain(|_, number| number.wrapping_sub(world.number) as i32 > 0);
        self.acks(world.ack);
        let known = |seq: u32| seq <= world.ack;
        let mut old: HashMap<u32, Pot> = play.pots.drain(..).map(|p| (p.id, p)).collect();
        for mut pot in std::mem::take(&mut world.pots) {
            if self.touched.contains_key(&pot.id) {
                // Several people may be filling it: what the others pour is seen while one pours oneself.
                match self.poured_since(&pot).filter(|_| old.contains_key(&pot.id)) {
                    Some(now) => pot = now,
                    None => {
                        // (If it is not there any more, it has just been taken away.)
                        play.pots.extend(old.remove(&pot.id));
                        continue;
                    }
                }
            } else if self.later.contains_key(&pot.id) {
                // There has been newer word of this one.
                play.pots.extend(old.remove(&pot.id));
                continue;
            }
            let was = old.remove(&pot.id);
            play.pots.push(lit(pot, was.as_ref(), house, light));
        }
        play.pots.extend(old.into_values().filter(|p| self.touched.contains_key(&p.id) || self.later.contains_key(&p.id)));
        if known(self.lamps_touched) {
            (play.lamps, play.on) = (world.lamps, world.on);
        }
        // (While soil is poured, the rest of what there is stays as it is for everybody.)
        let only_soil = self.unheard().filter(|a| a.trades()).all(|a| matches!(a, Act::Soil { .. }));
        if known(self.stock_touched) || only_soil {
            for act in self.unheard() {
                if let Act::Soil { id, earth, by } = act && let Some(pot) = play.pots.iter().find(|p| p.id == *id) {
                    let all = world.stock.litres_of(*earth);
                    *all = (*all - by * pot.kind.litres()).max(0.0);
                }
            }
            // (It goes with the money that was paid for it.)
            (play.stock, play.bought, play.water, play.desk) = (world.stock, world.bought, world.water, world.desk);
        }
        play.sky = world.sky;
        play.set_mode(world.mode);
        play.tale.hears(world.tale.0, world.tale.1);
        let mut moved = false;
        if self.unheard().all(|a| !matches!(a, Act::PutUp(_) | Act::TakeDown { .. })) {
            for s in world.shelves.iter_mut().filter(|s| s.kind.def().tank > 0.0) {
                if self.later.contains_key(&s.id) && let Some(own) = play.shelves.iter().find(|own| own.id == s.id) {
                    s.tank = own.tank;
                } else {
                    s.tank = (s.tank + self.run_since(s.id)).min(1.0);
                }
            }
            // (How full a tank is changes nothing in where things are.)
            let same = |a: &Shelf, b: &Shelf| Shelf { tank: 0.0, ..a.clone() } == Shelf { tank: 0.0, ..b.clone() };
            moved = play.shelves.len() != world.shelves.len() || play.shelves.iter().zip(&world.shelves).any(|(a, b)| !same(a, b));
            play.shelves = world.shelves;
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
        play.moves_too(world.moved);
        if let Some(night) = world.night {
            play.sleeps_too(night);
        }
        play.still = world.speed == STILL;
        (play.speed, play.harvests) = (if play.still { play.speed } else { world.speed as usize }.min(crate::play::SPEEDS.len() - 1), world.harvests);
        if known(self.carried) {
            // Two people may have reached for the same pot: only one has it.
            let mine = world.people.iter().find(|p| p.seat == self.seat).and_then(|p| p.holds.as_ref());
            if play.carried.as_ref().is_some_and(|c| mine.is_none_or(|p| p.id != c.pot.id)) {
                play.carried = None;
                play.tell("SOMEBODY ELSE HAS THAT ONE");
            }
            // They put it down just as the line broke, and nobody heard of it: then it is in their hands still.
            if let (None, Some(pot)) = (&play.carried, mine) {
                play.carried = Some(crate::play::Carried { from: pot.at, pot: pot.clone() });
            }
        }
        self.meet(world.people, play);
    }
}
