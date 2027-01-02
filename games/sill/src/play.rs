//! The rules, without a picture: walking about, pots, soil, seeds, water, and how plants fare.
//! [`Play::step`] takes what the player means to do and moves everything on.

use crate::{ails::{self, Cure, Guard, Sick}, cans::CanKind, foods::{Fed, Food}, notices::{Kind, News, Notices}, outfit::Outfit, soils::{Earth, MOST_PERLITE, Mix}};
use crate::{
    bar::{BOXES, Bar},
    coop::{Act, Person, rounded},
    house::{fittings::{self, Fitting}, CABIN, HIGH, Hit, House, LOW, Room, Seat, Site, Solid, Tap, called, cast, enters},
    light::Light,
    plants::{Medium, PotKind, SAPLING, Species},
    shape::{mix, smooth},
    shelves::{Glow, Shelf, ShelfKind},
    stock::{Item, List, Parcel, Stock},
    young::{HARSH, Stage, Young},
};
use glam::{Vec2, Vec3};
pub use story::{Mode, STORY, goals};
use story::{Done, Tale};

mod garden;
mod chores;
mod guests;
mod hydro;
mod keep;
mod bee;
mod hunt;
pub mod marks;
mod swat;
mod wipe;
mod night;
mod rest;
mod tasks;
mod shelving;
mod sky;
pub mod story;
pub mod orders;
mod trade;
mod water;
mod young;

pub use water::{LITRES_A_DOLLAR, Sprinklers, Water};

pub use bee::{FLOWER, Flight, WEB};
pub use chores::{COOKS, Chore, FIELD, PESTS, PUFF, ROUNDS, SHOOTS, Work};
use chores::Chance;
pub use hunt::{BUGS, Hunt, PUFF as HUNT_PUFF};
pub use swat::{CARD, SOIL, Swat};
pub use wipe::{ACROSS, CLOTH, DOWN, Wipe};
pub use marks::Mark;
pub use night::{Night, Tally};
pub use trade::PARCEL;
#[cfg(test)]
pub(crate) mod stress;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod young_tests;

/// Minutes in a day, and seconds a day takes at the usual speed: one for every minute.
pub const MINUTES: f32 = 24.0 * 60.0;
pub const DAY: f32 = MINUTES;
/// How many times faster time can go.
pub const SPEEDS: [f32; 3] = [1.0, 6.0, 30.0];
/// How fast time goes, as a sign: one chevron as usual, and one more for each step up.
pub fn chevrons(speed: usize) -> String {
    ">".repeat(speed + 1)
}

/// How far an arm reaches, in metres.
const REACH: f32 = 3.2;
/// Soil a seed needs, as a part of a full pot.
pub const SOIL_FOR_SEED: f32 = 0.55;
/// How much of the can a tap fills in a second.
const FILLS: f32 = 0.38;
/// And how much of the first can is poured out in one.
const EMPTIES: f32 = 0.085;
/// Under this soil is dry, and a plant begins to hang.
pub const DRY: f32 = 0.13;
/// Over this it is a swamp.
pub const SWAMP: f32 = 1.08;
/// The most water a pot takes.
pub const BRIMFUL: f32 = 1.3;
/// Nobody gets nearer than that to the outermost walls: `x` and `z`, in metres.
const MARGIN: f32 = 0.35;
/// How much room somebody takes, from their middle.
const BODY: f32 = 0.23;
/// What is lower can be stepped over.
const STEP: f32 = 0.2;
/// What is higher can be passed under.
const HEAD: f32 = 1.7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Pots,
    Soil,
    Seeds,
    Water,
    Hands,
    Shelves,
    /// Fertilizer.
    Food,
    /// Remedies against bugs and diseases.
    Care,
    /// The shovel and the shears.
    Gear,
    /// Pieces of plants.
    Cuttings,
}

impl Tool {
    pub const ALL: [Tool; 10] = [Tool::Pots, Tool::Soil, Tool::Seeds, Tool::Water, Tool::Hands, Tool::Shelves, Tool::Food, Tool::Care, Tool::Gear, Tool::Cuttings];

    pub fn name(self) -> &'static str {
        match self {
            Tool::Pots => "POTS",
            Tool::Soil => "SOIL",
            Tool::Seeds => "SEEDS",
            Tool::Water => "WATER",
            Tool::Hands => "HANDS",
            Tool::Shelves => "SHELVES",
            Tool::Food => "FERTILIZER",
            Tool::Care => "REMEDIES",
            Tool::Gear => "TOOLS",
            Tool::Cuttings => "CUTTINGS",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plant {
    pub species: Species,
    /// 0 just sown, 1 fully grown.
    pub age: f32,
    pub health: f32,
    pub leggy: f32,
    pub seed: u32,
    pub dead: bool,
    /// The bugs or the illness it has, and the remedy it was given.
    pub sick: Option<Sick>,
    pub guard: Option<Guard>,
    /// What it has to do before it grows, if it is a cutting or came out of a culture jar.
    pub young: Option<Young>,
    /// How untidy it has become since it was grown or trimmed, 0 to 1.
    pub over: f32,
    /// How many weeds there are around it, 0 to 1, if it grows in a bed.
    pub weeds: f32,
    /// How well its flowers were pollinated, up to 3, since it was last picked.
    pub pollen: u8,
    /// The player knows that it is dry, or that it is grown.
    told_dry: bool,
    told_grown: bool,
    /// And that it stands in the wrong light.
    told_light: bool,
    /// And that it is overgrown.
    told_over: bool,
}

/// The wrong light for a plant, and how wrong, up to 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Amiss {
    TooDark(f32),
    TooBright(f32),
}

impl Amiss {
    /// What it costs of a plant's health in a day: a little if it is only just amiss, and in a dark corner or in the
    /// open sun, for one that wants shade, it dies within four days or so.
    fn hurts(self) -> f32 {
        const AT_LEAST: f32 = 0.06;
        let (Amiss::TooDark(far) | Amiss::TooBright(far)) = self;
        AT_LEAST + 0.2 * far
    }

    /// What it dies of.
    fn called(self) -> &'static str {
        match self {
            Amiss::TooDark(_) => "TOO LITTLE LIGHT",
            Amiss::TooBright(_) => "TOO MUCH SUN",
        }
    }
}

impl Plant {
    /// What is wrong with so much light for it, if anything is.
    pub fn amiss(&self, light: f32) -> Option<Amiss> {
        /// A seed needs no light yet.
        const LOOKS_FOR_LIGHT: f32 = 0.05;
        /// It is content with a little less than it likes.
        const ENOUGH: f32 = 0.8;
        /// So much more than it likes is as bad as it gets.
        const GLARE: f32 = 0.25;
        let (least, most) = self.species.def().light;
        let least = least * ENOUGH;
        if self.age <= LOOKS_FOR_LIGHT {
            None
        } else if light < least {
            Some(Amiss::TooDark((1.0 - light / least).clamp(0.0, 1.0)))
        } else if light > most {
            Some(Amiss::TooBright(((light - most) / GLARE).min(1.0)))
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pot {
    /// Stays the same while it is carried about, so that the picture can follow it.
    pub id: u32,
    pub kind: PotKind,
    pub at: Vec3,
    /// Radians it was turned about the vertical.
    pub turn: f32,
    /// 0 empty, 1 full.
    pub soil: f32,
    /// What that is.
    pub mix: Mix,
    /// 0 dust, 1 all it can hold; more than that stands in it.
    pub wet: f32,
    pub plant: Option<Plant>,
    /// The fertilizer in it.
    pub fed: Option<Fed>,
    /// How bright it is where it stands, and which way the light comes from.
    pub light: f32,
    pub toward: Vec3,
}

/// What the player means to do this frame, whatever device they hold.
#[derive(Clone, Copy, Default, Debug)]
pub struct Wish {
    /// Radians to turn: right and down.
    pub turn: Vec2,
    /// Right and forward, at most one long.
    pub walk: Vec2,
    pub hurry: bool,
    pub crouch: bool,
    /// The main button: held, and pressed just now.
    pub using: bool,
    pub used: bool,
    /// Hops, if they stand on something.
    pub jump: bool,
    pub pick: Option<Pick>,
    /// A box to go to, and something to put in one.
    pub to_box: Option<usize>,
    pub keep: Option<(usize, Pick)>,
    /// The next kind of pot or seed (1), or the one before (-1).
    pub kind_by: i32,
    /// What is put down lines up in rows, and turns by eighths. Without that it goes just where one looks.
    pub snap: bool,
    /// What is about to be put down turns once.
    pub rotate: bool,
    pub harvest: bool,
    pub remove: bool,
    pub undo: bool,
    pub lamp: bool,
    pub faster: bool,
}

/// Something taken from the bag: a tool, and which kind of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pick {
    pub tool: Tool,
    pub kind: Option<usize>,
}

/// Something that happened, for the ears.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heard {
    /// Something came up at the side of the screen.
    Notice(Kind),
    /// A friend wrote something.
    Chat,
    /// Somebody points at something.
    Ping,
    /// A rake drawn through earth.
    Rake,
    /// A pot set down, or taken away.
    Thud,
    Lift,
    /// Another tool or kind.
    Choose,
    Sow,
    /// A remedy.
    Spray,
    Harvest,
    /// Shears.
    Snip,
    /// Something in a hot pan.
    Sizzle,
    /// The wings of a bee.
    Buzz,
    /// A cloth on a leaf.
    Wipe,
    Lamp,
    /// A fire is lit, and put out.
    Light,
    PutOut,
    Refuse,
    /// The doorbell: a parcel has come.
    Bell,
    /// A parcel torn open.
    Open,
    /// Somebody sits down on the office chair, or gets up.
    Sit,
    /// Money came in, or went.
    Till,
    Step(Floor),
}

/// What is walked on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Floor {
    Boards,
    Tiles,
    Rug,
    Grass,
}

impl Floor {
    fn at(p: Vec3, house: &House) -> Self {
        // (The sills of the doors are flat as well, but narrow.)
        const WIDE: f32 = 1.0;
        let rug = |s: &Solid| s.flat && (s.hi - s.lo).x.min((s.hi - s.lo).z) > WIDE && p.x > s.lo.x && p.x < s.hi.x && p.z > s.lo.z && p.z < s.hi.z;
        if !House::indoors(p) {
            return if house.paved(p) { Floor::Tiles } else { Floor::Grass };
        }
        match Room::at(p) {
            _ if house.solids.iter().any(rug) => Floor::Rug,
            Some(Room::Bathroom | Room::Sunroom | Room::Hall | Room::Porch) => Floor::Tiles,
            _ => Floor::Boards,
        }
    }
}

/// What is being poured just now.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Pours {
    #[default]
    Nothing,
    Water,
    Soil,
    /// From a tap into the can.
    Tap,
}

impl Pours {
    pub const ALL: [Pours; 4] = [Pours::Nothing, Pours::Water, Pours::Soil, Pours::Tap];
}

/// Something done in a moment, for others to see.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Deed {
    #[default]
    Nothing,
    /// Set something down, or put it up.
    Set,
    Lift,
    Sow,
    Harvest,
    Clear,
    Lamp,
    Open,
    Spray,
    Snip,
    Rake,
}

impl Deed {
    /// (What goes over the wire counts on it: new ones come last.)
    pub const ALL: [Deed; 11] = [Deed::Nothing, Deed::Set, Deed::Lift, Deed::Sow, Deed::Harvest, Deed::Clear, Deed::Lamp, Deed::Open, Deed::Spray, Deed::Snip, Deed::Rake];
    /// Seconds a hand takes to reach out and come back.
    pub const TAKES: f32 = 0.7;

    /// Seconds from one stroke of the rake to the next.
    pub const RAKES: f32 = 0.5;

    /// How far out the rake is in a stroke, 0 to 1 and back: one goes over into the next.
    pub fn strokes(since: f32) -> f32 {
        (std::f32::consts::PI * (since / Self::RAKES).clamp(0.0, 1.0)).sin()
    }

    /// How far out the hand is, so long after it began: 0 to 1 and back.
    pub fn reach(since: f32) -> f32 {
        let t = (since / Self::TAKES).clamp(0.0, 1.0);
        // Out quickly, and back at leisure.
        if t < 0.35 { smooth(t / 0.35) } else { 1.0 - smooth((t - 0.35) / 0.65) }
    }

    /// When a spray bottle puffs, in seconds after it was used: twice.
    pub const PUFFS: [f32; 2] = [0.16, 0.42];
    /// How long the mist comes out of it each time.
    pub const PUFF_LASTS: f32 = 0.13;

    /// How far a spray bottle is held out: until both puffs are done.
    pub fn aims(since: f32) -> f32 {
        const FIRST: f32 = Deed::PUFFS[0];
        const DONE: f32 = Deed::PUFFS[1] + 0.24;
        const BACK: f32 = 0.35;
        smooth(since / FIRST) * (1.0 - smooth((since - DONE) / BACK))
    }

    /// How far its trigger is pulled, 0 to 1.
    pub fn squeezes(since: f32) -> f32 {
        const PULL: f32 = 0.07;
        const LET_GO: f32 = 0.14;
        Self::PUFFS.iter().map(|at| smooth((since - at + PULL) / PULL) * (1.0 - smooth((since - at - 0.04) / LET_GO))).fold(0.0, f32::max)
    }

    /// Whether mist comes out of it just then.
    pub fn puffs(since: f32) -> bool {
        Self::PUFFS.iter().any(|at| (*at..at + Self::PUFF_LASTS).contains(&since))
    }

    pub fn heard(self) -> Option<Heard> {
        Some(match self {
            Deed::Nothing => return None,
            Deed::Set | Deed::Clear => Heard::Thud,
            Deed::Lift => Heard::Lift,
            Deed::Sow => Heard::Sow,
            Deed::Spray => Heard::Spray,
            Deed::Harvest => Heard::Harvest,
            Deed::Lamp => Heard::Lamp,
            Deed::Open => Heard::Open,
            Deed::Snip => Heard::Snip,
            Deed::Rake => Heard::Rake,
        })
    }
}

/// Where somebody is and what they are at, for others to see.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub crouched: bool,
    pub tool: Tool,
    /// Which seeds, soil, can or fertilizer are in the hand, by their place among all.
    pub kind: u8,
    pub pours: Pours,
    /// How full their can is.
    pub can: f32,
    /// They sit at the computer, or on something in the yard.
    pub typing: bool,
    pub sits: bool,
    /// The last thing they did, and how many they have done: when that changes, it is a new one.
    pub deed: Deed,
    pub deeds: u8,
    /// Where they poured last, or did something.
    pub onto: Vec3,
    /// How the pot they carry is turned.
    pub turn: f32,
    pub outfit: Outfit,
}

/// Something in the house that is used by looking at it, whatever is in the hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thing {
    Computer,
    Storage,
    Parcel(u32),
    Bed,
    /// A stove, a fire or something else that is turned on and off.
    Fitting(Fitting),
    /// Something to sit on in a yard, by its place among those of the house.
    Seat(usize),
}

/// Where a shelf in the hand would go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShelfGhost {
    pub kind: ShelfKind,
    pub at: Vec3,
    pub turn: u8,
    pub fits: bool,
}

/// Where a pot in the hand would go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ghost {
    pub kind: PotKind,
    pub at: Vec3,
    /// Radians it is turned about the vertical.
    pub turn: f32,
    pub fits: bool,
}

enum Undo {
    Pot(Pot),
    Plant(u32, Plant),
}

/// Carried about, and where it was picked up.
pub struct Carried {
    pub pot: Pot,
    pub from: Vec3,
}

/// Everybody in a house goes to another together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Moved {
    /// How often that has been since the game was started: with a higher number than one knows, it is a new one.
    pub number: u32,
    pub to: Site,
}

pub struct Play {
    /// What its save file is called; empty if it has no name.
    pub name: String,
    pub pots: Vec<Pot>,
    pub carried: Option<Carried>,
    /// Days since the beginning, which was day 1.
    pub time: f32,
    pub speed: usize,
    /// The clock stands, and nothing grows or dries, while people may walk about.
    pub still: bool,
    pub can: f32,
    pub lamps: Vec<Room>,
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// Where the eye is while a film is shown, rather than over the feet.
    pub lens: Option<Vec3>,
    crouched: f32,
    going: Vec2,
    /// Metres a second they go up, or down, while they jump. None while they stand on something.
    rises: Option<f32>,
    /// The pot that gets fresh soil just now, and how far that is, 0 to 1.
    renews: Option<(u32, f32)>,
    /// Where the eye was, and which way it looked, before it went close to a plant for a small game.
    near: Option<(Option<Vec3>, f32, f32)>,
    /// Seconds until the rake can be drawn through the weeds again.
    rakes: f32,
    /// Soil is being mixed into a pot that is full, for as long as the button is held.
    mixes: bool,
    paces: f32,
    pub bar: Bar,
    pub tool: Tool,
    pub pot_kind: usize,
    pub seed_kind: usize,
    pub soil_kind: usize,
    pub can_kind: usize,
    pub food_kind: usize,
    pub cure_kind: usize,
    pub gear_kind: usize,
    pub cutting_kind: usize,
    /// The small game that goes on, and whether this player wants them. (A setting.)
    pub chore: Option<Chore>,
    pub games: bool,
    /// How full each can is that is not in the hand; `can` is the one that is.
    pub(crate) cans: [f32; CanKind::ALL.len()],
    /// The pot looked at.
    pub aim: Option<u32>,
    pub ghost: Option<Ghost>,
    pub pours: Pours,
    /// What to do next, for the bottom of the screen.
    pub hint: String,
    /// The last news, and for how many seconds it stays.
    pub news: (String, f32),
    /// What happened in the house meanwhile.
    pub notices: Notices,
    /// Whether any of it comes up at the side of the screen, and may slow time down. (A setting.)
    pub warned: bool,
    /// What is pointed out to this player just now.
    pub marks: Vec<Mark>,
    /// What this player wants amounts told in. (A setting, not a part of the house.)
    pub units: crate::units::Units,
    pub clock: crate::units::Clock,
    /// It was said already that time stands still until they sleep.
    told_late: bool,
    pub heard: Vec<Heard>,
    /// Plants picked, for good.
    pub harvests: u32,
    undo: Option<Undo>,
    next_id: u32,
    /// What was done to the house in this step, for whoever else is in it.
    pub acts: Vec<Act>,
    /// Said to everybody.
    pub spread: Vec<News>,
    /// What the player looks like. It comes with the player, not with the house.
    pub outfit: Outfit,
    pub others: Vec<Person>,
    /// Heard in this step from elsewhere, by way of the network.
    pub heard_from_afar: Vec<Heard>,
    /// What lies in the storage room, and what was ordered.
    pub stock: Stock,
    pub parcels: Vec<Parcel>,
    pub shelves: Vec<Shelf>,
    pub shelf_kind: usize,
    /// What shelves and parcels are in the way of, and whose number each box has.
    pub(crate) built: Vec<(u32, Solid)>,
    pub shelf_ghost: Option<ShelfGhost>,
    /// How a new pot is turned, in radians.
    pub(crate) pot_turn: f32,
    /// Which kind of shelf was turned by hand, and by how many quarters.
    pub(crate) shelf_turn: (usize, u8),
    /// The shelf looked at, and whatever else can be used.
    pub aim_shelf: Option<u32>,
    pub thing: Option<Thing>,
    /// The computer or the storage was used in this step.
    pub called: Option<Thing>,
    /// They sit at the computer.
    pub typing: bool,
    pub deed: Deed,
    pub deeds: u8,
    /// Seconds since the last deed.
    pub since_deed: f32,
    pub onto: Vec3,
    /// Days that have gone by but are too short to be added to `time`, and those in which nothing
    /// has grown yet.
    owed: f32,
    ungrown: f32,
    /// Pots that guests carry about: whose seat, the pot, and where it stood.
    lifted: Vec<(u8, Pot, Vec3)>,
    /// In somebody else's house, where time and growing are the host's business.
    guest: bool,
    /// The night everybody sleeps through just now, and how many there were.
    pub night: Option<Night>,
    nights: u32,
    /// What was done since the last one, and what money, harvests and water there were when it was last counted.
    pub tally: Tally,
    counted: Option<(u32, u32, f32)>,
    /// Whose chair it is at the table: 0 is the host's.
    pub seat: u8,
    /// The house with the garden has been bought.
    pub bought: Site,
    /// How it is played, how far the story is, and all that was ever done.
    pub mode: Mode,
    pub tale: Tale,
    pub done: Done,
    /// What is on in the houses besides the lamps, and how full the bath is, 0 to 1.
    pub on: Vec<Fitting>,
    pub bath: f32,
    pub water: Water,
    /// The last morning that has been, by its day.
    dawn: Option<i32>,
    /// Whether it was evening or night when that was last looked at.
    evening: Option<bool>,
    /// Where they sit, and how far down they are, 0 to 1.
    pub sitting: Option<Seat>,
    sunk: f32,
    /// Where they are going, and for how many seconds.
    trip: Option<(Site, f32)>,
    /// The last time that everybody went to another house together, and to which.
    pub moved: Moved,
    /// What the weather follows from (`weather.rs`). With 0 it is always clear.
    pub sky: u32,
    /// What people order from the shop.
    pub desk: orders::Desk,
    /// Orders that somebody was reminded of.
    reminded: Vec<u32>,
    /// The last bad weather that people were told of, for each house.
    foretold: [i32; 3],
    /// Whether the picture of the house one comes to is still being made: it stays dark for as long.
    pub settles: bool,
}

fn wrap(i: usize, by: i32, many: usize) -> usize {
    (i as i32 + by).rem_euclid(many as i32) as usize
}

impl Plant {
    /// What can be picked now, and how old it is after that.
    fn ripe(&self) -> Option<(&'static str, f32)> {
        self.species.def().harvest.filter(|_| !self.dead && self.age >= 1.0)
    }

    /// Picks off the worst leaves. False if that would not help.
    pub(crate) fn prune(&mut self) -> bool {
        let Some(sick) = self.sick.filter(|s| s.can_pick() && !self.dead) else { return false };
        self.sick = sick.picked();
        // (Nobody picks a plant to death.)
        const LEAST: f32 = 0.05;
        self.health = (self.health - ails::PICKING_COSTS).max(LEAST.min(self.health));
        true
    }
}

impl Pot {
    /// Finds out how bright it is where it stands.
    pub fn find_light(&mut self, house: &House, light: &Light) {
        let top = self.at + Vec3::Y * (self.kind.def().height + 0.12);
        (self.light, self.toward) = (light.daily(house, top), light.toward(top));
    }

    /// How far its plant hangs, 0 to 1.
    pub fn wilt(&self) -> f32 {
        let Some(p) = &self.plant else { return 0.0 };
        if p.dead {
            return 1.0;
        }
        let limp = if p.species.def().drinks < TOUGH { 0.35 } else { 0.85 };
        (smooth((DRY - self.wet) / DRY) * limp).max((1.0 - p.health) * 0.75).max(p.sick.map_or(0.0, |s| s.much * if s.ail == ails::Ail::RootRot { 0.7 } else { 0.2 })).clamp(0.0, 1.0)
    }

    /// How brown the plant in it is, 0 to 1: more the drier it is, and the less healthy.
    pub fn brown(&self) -> f32 {
        /// So wet, and nothing of it is brown yet.
        const BEGINS: f32 = DRY * 1.25;
        /// Dry through and through, and with no health left.
        const PARCHED: f32 = 0.7;
        const SPENT: f32 = 1.0;
        let Some(p) = self.plant.as_ref().filter(|p| !p.dead) else { return 0.0 };
        let dry = ((BEGINS - self.wet) / BEGINS).clamp(0.0, 1.0) * if p.species.def().drinks < TOUGH { 0.5 } else { 1.0 };
        (dry * PARCHED).max(smooth(1.0 - p.health) * SPENT)
    }

    /// Kilograms: of the pot, the soil and the water in it, and of the plant.
    pub fn weighs(&self) -> f32 {
        /// Of a pot for each litre that it holds, of a litre of soil, of the water in one that is soaked, and of a metre
        /// of plant.
        const CLAY: f32 = 0.25;
        const SOIL: f32 = 0.7;
        const SOAKED: f32 = 0.6;
        const GREEN: f32 = 2.0;
        let plant = self.plant.as_ref().map_or(0.0, |x| x.species.def().tall * x.age * GREEN);
        self.kind.litres() * (CLAY + self.soil * (SOIL + SOAKED * self.wet.min(1.0))) + plant
    }

    /// How fast somebody is who carries it, as a part of how fast they are with free hands.
    pub fn slows(&self) -> f32 {
        /// With so many kilograms one is half as fast, and nothing makes anybody slower than that part.
        const HALVES: f32 = 30.0;
        const SLOWEST: f32 = 0.3;
        (HALVES / (HALVES + self.weighs())).max(SLOWEST)
    }

    /// How much of a soil it still takes, as a part of a full pot, or why it takes none. One that is full takes
    /// another soil for a part of what is in it.
    pub fn takes(&self, earth: Earth) -> Result<f32, String> {
        if self.plant.is_some() {
            return Err("SOMETHING GROWS IN IT ALREADY".into());
        }
        if self.kind.medium() != Medium::Soil {
            return Err("CUTTINGS GO INTO IT WITHOUT SOIL".into());
        }
        if earth == Earth::Perlite {
            return if self.soil < 0.1 { Err("SOIL GOES IN FIRST, THEN PERLITE".into()) } else if self.mix.perlite >= MOST_PERLITE { Err("THAT IS ENOUGH PERLITE".into()) } else { Ok(MOST_PERLITE - self.mix.perlite) };
        }
        let other = 1.0 - self.mix.share(earth);
        if self.soil < 1.0 {
            Ok(1.0 - self.soil)
        } else if other > Mix::SOME {
            Ok(other)
        } else {
            Err(format!("FULL OF {}: READY FOR A SEED", self.mix.name()))
        }
    }

    /// Whether there is so much water in its soil that it is better to put in other soil. (Water systems have none.)
    pub fn soggy(&self) -> bool {
        /// How wet it still is where roots rot.
        const ROTS: f32 = 0.5;
        let rots = self.plant.as_ref().is_some_and(|p| p.sick.is_some_and(|s| s.ail == ails::Ail::RootRot));
        self.kind != PotKind::Cup && self.kind.medium() == Medium::Soil && self.soil >= SOIL_FOR_SEED && (self.wet > SWAMP || rots && self.wet > ROTS) && !self.plant.as_ref().is_some_and(|p| p.dead)
    }

    /// Litres that it takes to put in other soil.
    pub fn renews(&self) -> f32 {
        self.kind.litres() * self.soil
    }

    /// Takes the wet soil out and puts in other. What grows in it stays, and what was in the soil goes with it.
    pub(crate) fn renew(&mut self, earth: Earth) {
        /// Moist enough to go on growing in.
        const MOIST: f32 = 0.45;
        (self.mix, self.wet, self.fed) = (Mix::of(earth, 0.0), MOIST, None);
    }

    /// Puts that much in, if it [takes](Self::takes) it.
    pub(crate) fn fill(&mut self, earth: Earth, by: f32) {
        if earth == Earth::Perlite {
            self.mix.perlite = (self.mix.perlite + by).min(MOST_PERLITE);
        } else {
            // On top of what is there; or, in a full pot, for a part of it.
            let (had, share) = (self.soil, self.mix.share(earth));
            self.mix.raise(earth, if had < 1.0 { (share * had + by) / (had + by).max(f32::EPSILON) } else { share + by });
        }
        self.soil = (self.soil + by).min(1.0);
    }

    /// Whether it can be given fertilizer, or why not. (More at once would only burn the roots.)
    pub fn takes_food(&self, food: Food) -> Result<(), String> {
        let roots = self.plant.as_ref().is_some_and(|p| p.young.is_some_and(|y| y.stage == Stage::Cutting && !y.ready()));
        match (&self.plant, self.fed) {
            (None, _) => Err("SOW SOMETHING FIRST: FERTILIZER IS FOR PLANTS".into()),
            (Some(p), _) if p.dead => Err("DEAD: CLEAR IT AWAY".into()),
            _ if self.kind.medium() == Medium::Gel => Err("THERE IS FOOD IN THE JELLY ALREADY".into()),
            _ if food == Food::Rooting && !roots => Err("ONLY CUTTINGS NEED IT: IT IS FOR THEIR ROOTS".into()),
            _ if food != Food::Rooting && roots => Err("IT HAS NO ROOTS TO EAT WITH YET".into()),
            (_, Some(fed)) => Err(format!("IT HAS {} FOR ANOTHER {}", fed.food.def().name, days(fed.left))),
            _ => Ok(()),
        }
    }

    /// How much of all it can hold a can pours into it in a second. The larger, the longer it takes.
    pub(crate) fn drinks_in(&self) -> f32 {
        0.42 * (0.1 / self.kind.def().radius).powf(0.7)
    }

    /// Whether a remedy is of use to it, or why not. (It can also be given before anything comes.)
    pub fn takes_cure(&self, cure: Cure) -> Result<(), String> {
        let name = cure.def().name;
        match &self.plant {
            None => Err("NOTHING GROWS IN IT".into()),
            Some(p) if p.dead => Err("DEAD: CLEAR IT AWAY".into()),
            Some(p) => match (p.sick, p.guard) {
                (_, Some(g)) if g.cure == cure => Err(format!("IT HAS {name} FOR ANOTHER {}", days(g.left))),
                (Some(s), _) if !cure.helps(s.ail) => Err(format!("{name} {} NOT HELP AGAINST {}", if name.ends_with('S') { "DO" } else { "DOES" }, s.ail.def().name)),
                // (What works already is not taken away for something else.)
                (Some(s), Some(g)) if g.cure.helps(s.ail) => Err(format!("{} IS AT WORK ALREADY", g.cure.def().name)),
                _ => Ok(()),
            },
        }
    }

    /// How many harvests are picked at once.
    pub(crate) fn picks(&self) -> u16 {
        self.fed.map_or(1, |f| f.food.def().picks) + self.plant.as_ref().map_or(0, Plant::more_fruit)
    }

    /// In a word, how it is doing in the light that it has there.
    pub fn mood(&self, light: f32) -> &'static str {
        match &self.plant {
            None if self.kind.medium() == Medium::Water && self.wet < DRY => "NEEDS WATER",
            None if self.kind.medium() != Medium::Soil => "READY FOR A CUTTING",
            None if self.soil < SOIL_FOR_SEED => "NEEDS SOIL",
            None => "READY FOR A SEED",
            Some(p) if p.dead => "DEAD",
            Some(Plant { sick: Some(s), .. }) => s.ail.def().name,
            Some(_) if self.wet > SWAMP => "TOO MUCH WATER",
            Some(_) if self.wet < DRY => "THIRSTY",
            Some(p) => match p.amiss(light) {
                Some(Amiss::TooBright(_)) => "WANTS SHADE",
                Some(Amiss::TooDark(_)) => "WANTS MORE LIGHT",
                None if p.health < 0.6 => "SUFFERING",
                None if p.young.is_some_and(Young::ready) => "READY TO BE POTTED",
                None if p.young.is_some() => match p.young.map(|y| y.stage) { Some(Stage::Cutting) => "GETTING ROOTS", Some(Stage::Soft) => "HARDENING OFF", _ => "MULTIPLYING" },
                None if p.untidy() => "OVERGROWN",
                None if p.weedy() => "FULL OF WEEDS",
                None if self.outgrown() => "WANTS TO BE PLANTED OUTSIDE",
                None => "HAPPY",
            },
        }
    }

    /// Everything that is wrong with what grows in it, and what helps, the worst first. `light` is what it
    /// has where it stands.
    pub fn troubles(&self, light: f32) -> Vec<String> {
        let Some(p) = self.plant.as_ref().filter(|p| !p.dead) else { return Vec::new() };
        let mut all = Vec::new();
        if let Some(sick) = p.sick {
            let (name, at_work) = (sick.ail.def().name, p.guard.filter(|g| g.cure.helps(sick.ail)));
            all.push(match (at_work, sick.ail.cures().next()) {
                (Some(g), _) => format!("{name}: {} AT WORK", g.cure.def().name),
                (_, Some(cure)) => format!("{name}: USE {}", cure.def().name),
                _ => name.into(),
            });
        }
        let amiss = p.amiss(light);
        let simple = [
            (self.wet < DRY, "TOO DRY: WATER IT"),
            (self.wet > SWAMP, if self.kind == PotKind::Cup { "TOO WET: LET IT DRY" } else { "TOO WET: GIVE IT FRESH SOIL" }),
            (matches!(amiss, Some(Amiss::TooDark(_))), "TOO DARK: GIVE IT MORE LIGHT"),
            (matches!(amiss, Some(Amiss::TooBright(_))), "TOO BRIGHT: PUT IT UNDER A SHADE"),
            (p.young.is_some_and(|y| y.stage == Stage::Soft) && light > HARSH, "SOFT LEAVES: KEEP IT OUT OF THE SUN"),
            (p.untidy(), "OVERGROWN: TRIM IT WITH THE SHEARS"),
            (p.weedy(), "WEEDS: TAKE THE RAKE"),
            (self.outgrown(), "TOO LARGE FOR A POT: PLANT IT OUTSIDE"),
        ];
        all.extend(simple.into_iter().filter(|x| x.0).map(|x| x.1.to_string()));
        if all.is_empty() && p.health < 0.6 {
            all.push("WEAK, BUT GETTING BETTER".into());
        }
        all
    }
}

/// How far from the stones around a bed something can be sown.
const BESIDE_STONES: f32 = 0.1;
/// How moist the earth of a bed is before anybody waters it.
pub(crate) const FRESH_EARTH: f32 = 0.15;
/// Metres between the places that things snap to.
const GRID: f32 = 0.1;

fn snapped(x: f32) -> f32 {
    (x / GRID).round() * GRID
}

/// The next way round for a pot: to the next eighth, or by a little.
fn turned(turn: f32, by: i32, snap: bool) -> f32 {
    use std::f32::consts::TAU;
    const NOTCH: f32 = TAU / 24.0;
    const EIGHTH: f32 = TAU / 8.0;
    let to = if snap { ((turn / EIGHTH).round() + by as f32) * EIGHTH } else { turn + NOTCH * by as f32 };
    to.rem_euclid(TAU)
}

/// Metres that something may be moved off what it touches, where it is to stand just where one looks.
const SLACK: f32 = 0.02;

/// Why there is no room for something between two corners.
fn no_room(lo: Vec3, hi: Vec3, house: &House) -> &'static str {
    /// What is as high as that is a wall.
    const WALL: f32 = 1.5;
    let wall = house.solids.iter().any(|s| !s.flat && s.hi.y - s.lo.y > WALL && lo.cmplt(s.hi).all() && hi.cmpgt(s.lo).all());
    if wall { "IT WOULD GO INTO THE WALL" } else { "NO ROOM HERE" }
}

/// Plants that drink less than this store water, and mind drought little and wet feet a lot.
const TOUGH: f32 = 0.5;
/// How much lower the eyes are of whoever sits on a log than of whoever stands.
const SITS_LOWER: f32 = 0.56;

impl Play {
    /// The house with the garden, where nothing stands.
    pub fn bare() -> Self {
        Self {
            name: String::new(),
            pots: Vec::new(), carried: None, time: 1.0 + 9.5 / 24.0, speed: 0, still: false, can: 1.0, lamps: Vec::new(),
            feet: Vec3::new(8.6, 0.0, 1.9), yaw: -2.6, pitch: -0.28, lens: None, crouched: 0.0, rises: None, mixes: false, going: Vec2::ZERO, paces: 0.0,
            units: Default::default(), outfit: Outfit::default(), clock: Default::default(), told_late: false, bar: Bar::starter(), tool: Tool::Pots, pot_kind: 0, seed_kind: 0, soil_kind: 0, can_kind: 0, food_kind: 0, cure_kind: 0, gear_kind: 0, cutting_kind: 0, chore: None, games: false, cans: [0.0; CanKind::ALL.len()], aim: None, ghost: None, pours: Pours::Nothing, hint: String::new(), news: (String::new(), 0.0), notices: Notices::default(), warned: true, marks: Vec::new(), renews: None, near: None, rakes: 0.0, heard: Vec::new(), harvests: 0, undo: None, next_id: 1, acts: Vec::new(), spread: Vec::new(), others: Vec::new(), heard_from_afar: Vec::new(),
            stock: Stock::starter(), parcels: Vec::new(), shelves: Vec::new(), shelf_kind: 0, built: Vec::new(), shelf_ghost: None, pot_turn: 0.0, shelf_turn: (0, 0), aim_shelf: None, thing: None, called: None, typing: false,
            deed: Deed::Nothing, deeds: 0, since_deed: Deed::TAKES, onto: Vec3::ZERO, owed: 0.0, ungrown: 0.0, lifted: Vec::new(), guest: false, night: None, nights: 0, tally: Tally::default(), mode: Mode::Free, tale: Tale::default(), done: Done::default(), on: Vec::new(), bath: 0.0, counted: None, seat: 0, bought: Site::House, trip: None, moved: Moved::default(), sky: 0, foretold: [0; 3], desk: orders::Desk::default(), reminded: Vec::new(), settles: false, water: Water::default(), dawn: None, evening: None, sitting: None, sunk: 0.0,
        }
    }

    /// The cabin, as it is found by whoever begins.
    pub fn new(house: &House, light: &Light) -> Self {
        let mut p = Self { bought: Site::Cabin, ..Self::bare() };
        p.arrive(Site::Cabin);
        p.lay_gardens(house);
        p.move_in(house, light, [
            (PotKind::Hanging, CABIN + Vec3::new(1.0, HIGH - PotKind::ROPE, 4.95), Some(Species::Pothos), 0.7, 4),
            (PotKind::Stone, CABIN + Vec3::new(0.5, 0.0, 1.85), Some(Species::SnakePlant), 0.85, 9),
            (PotKind::Terracotta, CABIN + Vec3::new(1.45, 0.8, 5.5), None, 0.0, 0),
        ]);
        p
    }

    /// The house with the garden, for whoever has bought it.
    pub fn garden_house(house: &House, light: &Light) -> Self {
        let mut p = Self::bare();
        p.lay_gardens(house);
        p.move_in(house, light, [
            (PotKind::Hanging, Vec3::new(5.35, HIGH - PotKind::ROPE, 8.9), Some(Species::Pothos), 0.7, 4),
            (PotKind::Stone, Vec3::new(0.42, 0.0, 4.62), Some(Species::SnakePlant), 0.85, 9),
            (PotKind::Terracotta, Vec3::new(9.0, 0.86, 3.2), None, 0.0, 0),
        ]);
        p
    }

    /// Somebody lived here before: two plants that are used to being forgotten, and an empty pot.
    fn move_in(&mut self, house: &House, light: &Light, left: [(PotKind, Vec3, Option<Species>, f32, u32); 3]) {
        for (kind, at, species, age, seed) in left {
            let mut pot = self.fresh(kind, at);
            if let Some(species) = species {
                (pot.soil, pot.wet, pot.plant) = (1.0, 0.8, Some(Plant::new(species, age, seed)));
            }
            self.stand(pot, house, light);
        }
    }

    pub(crate) fn fresh(&mut self, kind: PotKind, at: Vec3) -> Pot {
        self.next_id += 1;
        let (soil, wet) = Pot::begins(kind);
        Pot { id: self.next_id, kind, at, turn: 0.0, soil, mix: Mix::default(), wet, plant: None, fed: None, light: 0.0, toward: Vec3::Z }
    }

    /// Puts a pot down for good, and finds out how bright it is there.
    pub(crate) fn stand(&mut self, mut pot: Pot, house: &House, light: &Light) {
        pot.at = rounded(pot.at);
        if let Some(out) = self.wall_of(pot.kind, pot.at, house) {
            pot.turn = out.x.atan2(out.z).rem_euclid(std::f32::consts::TAU);
        }
        pot.find_light(house, light);
        self.pots.push(pot);
    }

    pub fn hour(&self) -> f32 {
        self.time.fract() * 24.0
    }

    /// The same, with what was too little to be added yet: this goes on with every frame, also late in a game.
    pub fn fine_hour(&self) -> f32 {
        (self.time.fract() + self.owed).fract() * 24.0
    }

    pub fn eye(&self) -> Vec3 {
        if let Some(lens) = self.lens {
            return lens;
        }
        self.feet + Vec3::Y * (1.62 - self.crouched * 0.85 - smooth(self.sunk) * SITS_LOWER + (self.paces * 15.0).sin() * 0.012 * (self.going.length() / 2.0).min(1.0) * self.rises.is_none() as u8 as f32)
    }

    pub fn ahead(&self) -> Vec3 {
        let ((ys, yc), (ps, pc)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        Vec3::new(-ys * pc, ps, -yc * pc)
    }

    pub fn pot(&self, id: u32) -> Option<&Pot> {
        self.pots.iter().find(|p| p.id == id)
    }

    pub fn aimed(&self) -> Option<&Pot> {
        self.aim.and_then(|id| self.pot(id))
    }

    /// Light where it stands over the day, with the lamps of the sunroom and grow lights.
    pub fn light_on(&self, p: &Pot) -> f32 {
        let own = if self.lamps.contains(&Room::Sunroom) && Room::at(p.at) == Some(Room::Sunroom) { p.light.max((p.light + 0.25).min(1.0)) } else { p.light };
        // (Cloth keeps out the sun, and not the lamps.)
        let own = own - p.light * (1.0 - self.shade_on(p));
        // What a grow light adds counts for as much as the sun that is missing.
        own + (1.0 - own) * self.grow_light(p)
    }

    /// The part of its sunlight that the shades leave a pot, 0 to 1.
    fn shade_on(&self, p: &Pot) -> f32 {
        let leaves = p.at + Vec3::Y * p.kind.def().height;
        self.shelves.iter().filter_map(Shelf::shade).filter(|s| s.covers(leaves)).map(|s| s.lets).fold(1.0, f32::min)
    }

    /// How much light the grow lights give a pot while they are on, 0 to 1.
    fn grow_light(&self, p: &Pot) -> f32 {
        let leaves = p.at + Vec3::Y * p.kind.def().height;
        self.shelves.iter().filter_map(Shelf::glow).map(|g| g.on(leaves)).fold(0.0, f32::max)
    }

    /// How much sooner a pot dries because of a fire that burns near it: 1 as ever, up to
    /// [`AT_A_FIRE`](Self::AT_A_FIRE) right beside one.
    pub fn fire_dries(&self, p: &Pot) -> f32 {
        /// Metres from a fire that its warmth reaches, and how near it is as hot as it gets.
        const WARMS: f32 = 2.6;
        const HOT: f32 = 0.9;
        let near = |x: &&Fitting| x.warms() && x.site() == Site::at(p.at) && House::indoors(x.at()) == House::indoors(p.at);
        self.on.iter().filter(near).map(|x| mix(1.0, Self::AT_A_FIRE, smooth((WARMS - x.at().distance(p.at)) / (WARMS - HOT)))).fold(1.0, f32::max)
    }

    /// Three times as fast.
    pub const AT_A_FIRE: f32 = 3.0;

    /// Everything that is wrong with what grows in a pot where it stands, and that a fire dries it.
    pub fn wrong_with(&self, p: &Pot) -> Vec<String> {
        /// From there on it is worth a word.
        const TELLS: f32 = 1.2;
        let mut all = p.troubles(self.light_on(p));
        if self.fire_dries(p) > TELLS && p.kind != PotKind::Cup && p.plant.as_ref().is_some_and(|x| !x.dead) {
            all.push("NEAR A FIRE: IT DRIES OUT FASTER".into());
        }
        all.extend(self.weathers(p).map(String::from));
        if self.is_cramped(p) {
            all.push("TOO CLOSE TO THE SIDE OF THE BED: NO ROOM TO GROW".into());
        }
        all
    }

    /// What a ray meets first, of the house and of what was put up in it.
    pub fn cast(&self, house: &House, from: Vec3, way: Vec3, most: f32) -> Option<Hit> {
        let own = cast(&house.solids, from, way, most);
        let left = own.map_or(most, |h| h.far);
        // (Only the first so many of `which` are the house's.)
        let mut best = own;
        let mut far = left;
        for (i, (_, s)) in self.built.iter().enumerate() {
            if let Some((t, k)) = enters(from, way, far, s.lo, s.hi) {
                let mut normal = Vec3::ZERO;
                normal[k] = -way[k].signum();
                far = t;
                best = Some(Hit { far: t, at: from + way * t, normal, which: house.solids.len() + i });
            }
        }
        best
    }

    fn solids<'a>(&'a self, house: &'a House) -> impl Iterator<Item = &'a Solid> {
        house.solids.iter().chain(self.built.iter().map(|b| &b.1))
    }

    /// Something was done there, for everybody to see.
    fn does(&mut self, deed: Deed, onto: Vec3) {
        (self.deed, self.deeds, self.since_deed, self.onto) = (deed, self.deeds.wrapping_add(1), 0.0, onto);
    }

    pub fn tell(&mut self, news: impl Into<String>) {
        const SECONDS: f32 = 4.5;
        self.news = (news.into(), SECONDS);
    }

    /// Notes something that happened by itself, for everybody in the house.
    pub fn note(&mut self, kind: Kind, text: impl Into<String>) {
        self.announce(News::of(kind, text));
    }

    /// The same of something that may have happened to a plant.
    pub(crate) fn announce(&mut self, news: News) {
        self.noted(&news);
        self.spread.push(news);
    }

    /// The same, for this player alone.
    pub fn noted(&mut self, news: &News) {
        self.notices.add(news, self.time);
        self.heard_from_afar.push(Heard::Notice(news.kind));
    }

    /// Gives a pot fertilizer. Where one only creates, what grows in it is grown up at once.
    pub(crate) fn feed(&mut self, id: u32, food: Food) {
        self.done.fed += 1;
        let creates = self.creative();
        let most = self.pot(id).map_or(1.0, |p| self.grows_to(p));
        let Some(pot) = self.pots.iter_mut().find(|p| p.id == id) else { return };
        let medium = pot.kind.medium();
        match pot.plant.as_mut().filter(|p| creates && !p.dead) {
            Some(p) if food == Food::Rooting => p.young = p.young.map(|y| Young { far: 1.0, ..y }).filter(|_| medium != Medium::Soil),
            Some(p) => p.age = p.age.max(most),
            None => pot.fed = Some(Fed::new(food)),
        }
    }

    /// Gives a plant a remedy. Some of them go to its neighbours as well.
    pub(crate) fn treat(&mut self, id: u32, cure: Cure) {
        let Some(at) = self.pot(id).map(|p| p.at) else { return };
        self.done.treated += 1;
        for pot in self.pots.iter_mut().filter(|p| p.id == id || p.at.distance(at) < cure.def().reach && p.takes_cure(cure).is_ok()) {
            if let Some(p) = &mut pot.plant {
                p.guard = Some(Guard::new(cure));
            }
        }
    }

    /// Lets bugs and diseases come to plants, and go from one to another. (By the clock, so that it is
    /// the same however time goes by.)
    fn catch(&mut self, days: f32, told: &mut Vec<News>) {
        let look = (self.time * ails::LOOKS).floor();
        if self.time < ails::FIRST_DAY || look <= ((self.time - days) * ails::LOOKS).floor() {
            return;
        }
        let look = look as u32;
        let from: Vec<(Vec3, Sick, u32)> = self.pots.iter().filter_map(|p| { let x = p.plant.as_ref()?; Some((p.at, x.sick.filter(|_| !x.dead)?, x.seed)) }).collect();
        let lights: Vec<f32> = self.pots.iter().map(|p| self.light_on(p)).collect();
        for (pot, light) in self.pots.iter_mut().zip(lights) {
            let (at, id, airy, wet) = (pot.at, pot.id, pot.mix.airy(), pot.wet);
            let Some(p) = pot.plant.as_mut().filter(|p| !p.dead && p.sick.is_none() && p.young.is_none() && p.age > ails::YOUNGEST) else { continue };
            let open = |ail| p.guard.is_none_or(|g| !g.cure.helps(ail));
            let seed = p.seed.wrapping_add(id.wrapping_mul(7));
            let near = from.iter().find(|(a, s, other)| a.distance(at) < ails::REACHES && open(s.ail) && ails::spreads(*s, seed ^ other, look)).map(|x| x.1.ail);
            let place = ails::Place { wet, light, health: p.health, airy };
            if let Some(ail) = near.or_else(|| ails::comes(p.species.def(), &place, p.guard, seed, look)) {
                p.sick = Some(Sick::new(ail));
                told.push(News::on(p.seed, Kind::Sick, format!("{} ON THE {} IN THE {}. LOOK AT IT TO SEE WHAT HELPS", ail.def().name, p.species.def().name, called(at))));
            }
        }
    }

    /// Lets `days` go by for everything that grows.
    pub fn grow(&mut self, days: f32) {
        let (hour, mut told) = (self.hour(), Vec::<News>::new());
        self.dawns();
        self.forecast();
        self.run_desk();
        let creates = self.creative();
        if !creates {
            self.catch(days, &mut told);
        }
        let lights: Vec<(f32, f32)> = self.pots.iter().map(|p| (self.light_on(p), self.grow_light(p))).collect();
        // Those with their roots in water, and in whose: only as long as there is some.
        let tanks: Vec<Option<usize>> = self.pots.iter().map(|p| if p.kind == PotKind::Cup { self.system_at(p.at).filter(|i| self.shelves[*i].tank > 0.0) } else { None }).collect();
        let mut drunk = vec![0.0; self.shelves.len()];
        let skies: Vec<sky::Feels> = self.pots.iter().map(|p| self.feels(p)).collect();
        let about: Vec<(f32, bool, f32)> = self.pots.iter().map(|p| (self.fire_dries(p), self.is_moist(p), self.grows_to(p))).collect();
        /// In a greenhouse plants grow faster, and dry more slowly.
        const GLASS_GROWS: f32 = 1.25;
        const GLASS_DRIES: f32 = 0.7;
        for ((((pot, (light, lamp)), tank), (warm, moist, room)), sky) in self.pots.iter_mut().zip(lights).zip(tanks).zip(about).zip(skies) {
            let (warm, grows) = if moist { (warm * GLASS_DRIES, GLASS_GROWS) } else { (warm * sky.dries, sky.grows) };
            let def = pot.kind.def();
            let thirst = pot.plant.as_ref().filter(|p| !p.dead).map_or(0.4, |p| p.species.def().drinks * (0.45 + 0.55 * p.age));
            // Small pots dry sooner.
            let small = (0.12 / def.radius).powf(0.4);
            let food = pot.fed.map(|f| f.food.def());
            pot.fed = pot.fed.and_then(|f| f.after(days));
            let was_wet = pot.wet;
            pot.wet = (pot.wet - days * 0.3 * thirst * (0.55 + light * 0.75) * small * def.breathes * pot.mix.dries() * warm * food.map_or(1.0, |f| f.dries)).max(0.0);
            pot.wet = sky.rain_on(pot.wet, days);
            /// What goes out of a jar in a day.
            const JAR_DRIES: f32 = 0.12;
            match pot.kind.medium() {
                Medium::Soil => {}
                Medium::Water => pot.wet = (was_wet - days * JAR_DRIES).max(0.0),
                Medium::Gel => pot.wet = 1.0,
            }
            let cradle = pot.cradle(moist, light);
            let sealed = pot.kind.medium() == Medium::Gel;
            if let Some(tank) = tank {
                pot.wet = hydro::FLOATS;
                drunk[tank] += days * hydro::DRINKS * thirst;
            }
            let has_room = pot.has_room();
            let open = pot.open_ground();
            if pot.wet > 1.0 {
                pot.wet -= (pot.wet - 1.0) * (days * 0.9 * (1.0 + 2.0 * pot.mix.airy())).min(1.0);
            }
            let (wet, mix_of, place) = (pot.wet, pot.mix, called(pot.at));
            let Some(p) = pot.plant.as_mut().filter(|p| !p.dead) else { continue };
            let s = p.species.def();
            let tough = s.drinks < TOUGH;
            let change = if wet < 0.07 { if tough { -0.12 } else { -0.42 } } else if wet > SWAMP { (if tough { -0.35 } else { -0.18 }) * (1.0 - mix_of.airy()) } else { 0.4 };
            // What is sick does not get well by itself.
            let change = p.sick.map_or(change, |s| change.min(0.0) - s.hurts());
            // Nor what stands in the wrong light.
            let amiss = p.amiss(light).filter(|_| !sealed);
            let change = amiss.map_or(change, |a| change.min(0.0) - a.hurts());
            let change = p.young.map_or(change, |y| if y.hurts(cradle) > 0.0 { change.min(0.0) - y.hurts(cradle) } else { change });
            let change = if creates { change.max(0.0) } else { change };
            let had = p.sick;
            p.sick = p.sick.and_then(|s| s.after(days, p.guard, wet));
            p.guard = p.guard.and_then(|g| g.after(days));
            if let (Some(had), None) = (had, p.sick) {
                told.push(News::on(p.seed, Kind::Well, format!("THE {} IN THE {place} IS RID OF {}", s.name, had.ail.def().name)));
            }
            p.health = (p.health + days * (change + food.map_or(0.0, |f| f.heals))).clamp(0.0, 1.0);
            if !creates {
                p.health = sky.harm(p.health, days);
            }
            if p.health <= 0.0 {
                p.dead = true;
                told.push(News::on(p.seed, Kind::Dead, format!("THE {} IN THE {place} HAS DIED{}", s.name, p.sick.take().map(|s| s.ail.def().name).or(amiss.filter(|_| (DRY..=SWAMP).contains(&wet)).map(Amiss::called)).map_or(String::new(), |of| format!(" OF {of}")))));
                continue;
            }
            // Seeds need no light. Later there can be too little, and for some too much.
            let least = s.light.0;
            let fit = if p.age < 0.05 { 1.0 } else { smooth((light - least * 0.35) / (least * 0.75)) * if light > s.light.1 { 0.8 } else { 1.0 } };
            /// Growth by day and by night, as parts of what it is over a whole day.
            const BY_DAY: f32 = 1.75;
            const BY_NIGHT: f32 = 0.12;
            // Under a grow light the day is as long as its timer says.
            let sun = if hour > 6.0 && hour < 18.2 { BY_DAY } else if Glow::ON.contains(&hour) { mix(BY_NIGHT, BY_DAY, lamp) } else { BY_NIGHT };
            let grown = if p.young.is_some() { 0.0 } else { grows } * days / s.days * sun * mix_of.feeds() * food.map_or(1.0, |f| f.feeds) * (0.12 + 0.88 * fit) * smooth((wet - 0.04) / 0.14) * p.sick.map_or(1.0, Sick::slows) * if p.health > 0.4 { 1.0 } else { 0.3 } * if tank.is_some() { hydro::HURRIES } else { 1.0 } * p.crowded();
            // A pot is too small for a whole tree, and so is a place at the side of a bed. (Those that were grown
            // there before that was so stay.)
            let potted = p.species.is_tree() && !has_room;
            let most = p.age.max(room);
            p.age = (p.age + grown).min(most);
            if p.species.is_tree() && has_room && p.age < 1.0 {
                p.told_grown = false;
            }
            if potted && p.age >= SAPLING && !p.told_grown {
                p.told_grown = true;
                told.push(News::on(p.seed, Kind::Grown, format!("THE {} IN THE {place} IS A SAPLING: CARRY IT OUT AND PLANT IT IN THE YARD", s.name)));
            }
            if p.age > 0.05 {
                p.leggy += (((least - light) * 2.4).clamp(0.0, 1.0) - p.leggy) * (grown * 2.5).min(1.0);
            }
            if wet < DRY && !p.told_dry && !creates {
                p.told_dry = true;
                told.push(News::on(p.seed, Kind::Thirst, format!("THE {} IN THE {place} NEEDS WATER", s.name)));
            }
            p.told_dry &= wet < 0.3;
            if let Some(amiss) = amiss && !p.told_light && !creates {
                p.told_light = true;
                let (wrong, help) = match amiss {
                    Amiss::TooDark(_) => ("LITTLE LIGHT", "MOVE IT TO A WINDOW OR UNDER A GROW LIGHT"),
                    Amiss::TooBright(_) => ("MUCH SUN", "PUT IT IN THE SHADE"),
                };
                told.push(News::on(p.seed, Kind::Light, format!("THE {} IN THE {place} GETS TOO {wrong}: {help}", s.name)));
            }
            p.told_light &= amiss.is_some();
            if p.age >= 1.0 && !p.told_grown {
                p.told_grown = true;
                told.push(News::on(p.seed, Kind::Grown, format!("THE {} IN THE {place} IS GROWN: {}", s.name, p.species.stage(1.0))));
            }
            if p.crowds(days, open && !creates) {
                told.push(News::on(p.seed, Kind::Weeds, format!("WEEDS GROW AROUND THE {} IN THE {place}: TAKE THE RAKE", s.name)));
            }
            // Whatever nobody trims gets untidy.
            const UNTIDY_AFTER: f32 = 6.0;
            if p.age >= 1.0 && p.species.gets_untidy() {
                p.over = (p.over + days / UNTIDY_AFTER * fit).min(1.0);
                if p.untidy() && !p.told_over {
                    p.told_over = true;
                    told.push(News::on(p.seed, Kind::Overgrown, format!("THE {} IN THE {place} IS OVERGROWN: TRIM IT WITH THE SHEARS", s.name)));
                }
            }
            told.extend(pot.bring_up(days, cradle));
        }
        self.drain(&drunk, days);
        for news in told {
            // Nothing dies of thirst while time flies.
            if news.kind.urgent() {
                self.slow_down();
            }
            self.counts(news.kind);
            self.announce(news);
        }
    }

    /// Lets time go at its own pace again, because something cannot wait. (Not for somebody who does not want to be
    /// told of anything: they would only wonder why.)
    fn slow_down(&mut self) {
        if self.warned {
            self.speed = 0;
        }
    }

    /// Nothing is seen of what is around: they sleep, or are on the way.
    pub fn asleep(&self) -> bool {
        self.night.is_some() || self.trip.is_some()
    }

    /// How dark it is before the eyes of somebody who goes to sleep, 0 to 1.
    pub fn dark(&self) -> f32 {
        /// It is as dark for a while on the way to the other house.
        const LEAVES: f32 = trade::TRIP * 0.4;
        let trip = self.trip.map_or(0.0, |(_, t)| smooth((t / LEAVES).min((trade::TRIP - t) / LEAVES)));
        self.dark_of_night().max(trip)
    }

    /// Begins to jump, and goes on with it. Gives how high over what is below they are, or none if they stand.
    fn hop(&mut self, w: &Wish, house: &House, ground: f32, dt: f32) -> Option<f32> {
        /// Metres a second they leave the ground with, and how much slower they get in each second: about 45 cm high.
        const LEAPS: f32 = 3.2;
        const PULL: f32 = 11.5;
        /// That much is left between the eyes and a ceiling.
        const UNDER: f32 = 0.2;
        if self.rises.is_none() && w.jump {
            self.rises = Some(LEAPS);
            self.heard.push(Heard::Step(Floor::at(self.feet, house)));
        }
        let speed = self.rises? - PULL * dt;
        let up = speed * dt;
        let room = self.cast(house, self.eye(), Vec3::Y, UNDER + up.max(0.0)).is_none();
        // (Whoever bumps their head comes down again.)
        let speed = if room { speed } else { speed.min(0.0) };
        let y = self.feet.y + speed * dt;
        if y <= ground && speed <= 0.0 {
            self.rises = None;
            self.heard.push(Heard::Step(Floor::at(self.feet, house)));
            return None;
        }
        self.rises = Some(speed);
        Some((y - ground).max(0.0))
    }

    fn walk(&mut self, w: &Wish, house: &House, dt: f32) {
        self.yaw = (self.yaw - w.turn.x).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch - w.turn.y).clamp(-1.5, 1.5);
        self.crouched += (w.crouch as u8 as f32 - self.crouched) * (1.0 - (-10.0 * dt).exp());
        let was_up = self.rises.is_some();
        let speed = if w.hurry { 3.7 } else { 2.1 } * if w.crouch { 0.5 } else { 1.0 } * self.carried.as_ref().map_or(1.0, |c| c.pot.slows());
        let (sin, cos) = self.yaw.sin_cos();
        let push = w.walk.clamp_length_max(1.0) * speed;
        let want = Vec2::new(-sin * push.y + cos * push.x, -cos * push.y - sin * push.x);
        self.going += (want - self.going) * (1.0 - (-11.0 * dt).exp());
        let mut at = Vec2::new(self.feet.x, self.feet.z) + self.going * dt;
        // Whoever jumps is stopped by the same things as somebody who walks: nobody comes down inside a table.
        let low = if self.rises.is_some() { house.ground(self.feet).min(self.feet.y) } else { self.feet.y };
        for _ in 0..3 {
            for s in self.solids(house).filter(|s| s.hi.y > low + STEP && s.lo.y < low + HEAD) {
                at = push_out(at, BODY, s.lo, s.hi).unwrap_or(at);
            }
        }
        // Large pots on the floor are in the way as well.
        for p in self.pots.iter().filter(|p| p.at.y < low + STEP && p.at.y > low - STEP && (p.kind.girth() > 0.12 || p.kind == PotKind::Tree)) {
            let (from, least) = (Vec2::new(p.at.x, p.at.z), p.kind.girth() + BODY - 0.06);
            let off = at - from;
            if off.length() < least {
                at = from + off.normalize_or(Vec2::X) * least;
            }
        }
        at = self.site().within(at, MARGIN);
        let gone = at.distance(Vec2::new(self.feet.x, self.feet.z));
        let before = (self.paces * 2.4).floor();
        self.paces += gone * 0.55;
        if (self.paces * 2.4).floor() != before && self.rises.is_none() {
            self.heard.push(Heard::Step(Floor::at(Vec3::new(at.x, 0.0, at.y), house)));
        }
        // Up and down a step, not in a jerk.
        const RISES: f32 = 1.3;
        let ground = house.ground(Vec3::new(at.x, 0.0, at.y));
        let y = match self.hop(w, house, ground, dt) {
            Some(up) => ground + up,
            // (From a jump they have come down all the way.)
            None if was_up => ground,
            None => self.feet.y + (ground - self.feet.y).clamp(-RISES * dt, RISES * dt),
        };
        self.feet = Vec3::new(at.x, y, at.y);
    }

    /// A place on the ground of the yard, as high as that is there: grass, mulch or stone.
    fn level(at: Vec3, house: &House) -> Vec3 {
        /// Metres from the lawn to the highest stone, and a little. Whatever is higher is a board that stands there.
        const UNEVEN: f32 = 0.06;
        let ground = house.ground(at);
        if at.y < -0.01 && at.y < ground + UNEVEN { at.with_y(ground) } else { at }
    }

    /// Something is about to be put down, and can be turned. (Not while something else is looked at that could
    /// be taken away, and there is no room for what is in the hand.)
    pub fn places(&self) -> bool {
        let aims = self.aim.is_some() || self.aim_shelf.is_some();
        self.carried.is_some() || match self.tool {
            Tool::Pots => self.ghost.is_some_and(|g| g.fits || !aims),
            Tool::Shelves => self.shelf_ghost.is_some_and(|g| g.kind.turns() && (g.fits || !aims)),
            _ => false,
        }
    }

    /// Where something in a place would stand. What snaps is moved off whatever it touches; without that it
    /// stands there, or not at all.
    fn stands(&self, kind: PotKind, at: Vec3, snap: bool, house: &House) -> Result<Vec3, &'static str> {
        let to = self.fits(kind, at, house)?;
        if snap || to.with_y(0.0).distance(at.with_y(0.0)) < SLACK {
            return Ok(to);
        }
        let (r, high) = (kind.def().radius, kind.def().height);
        Err(no_room(at - Vec3::new(r, 0.0, r), at + Vec3::new(r, high, r), house))
    }

    /// Where a pot of a kind would stand if it were put where the player looks, or why not. One that snaps
    /// goes to the foot of a wall that is looked at.
    fn spot(&self, kind: PotKind, snap: bool, house: &House) -> Result<Vec3, &'static str> {
        if kind.hangs() || kind.on_wall() {
            return self.hanging_spot(kind, house);
        }
        let Some(hit) = self.cast(house, self.eye(), self.ahead(), REACH + 0.2) else { return Err("LOOK AT A SURFACE NEARBY") };
        if hit.normal.y > 0.5 {
            return Ok(Self::level(hit.at, house));
        }
        if hit.normal.y < -0.5 {
            return Err("LOOK AT SOMETHING IT CAN STAND ON");
        }
        if !snap {
            return Err("LOOK AT WHAT IT SHOULD STAND ON");
        }
        // Against a wall: at the foot of it.
        let out = hit.at + hit.normal * (kind.def().radius + 0.02);
        self.cast(house, out, Vec3::NEG_Y, 3.0).map(|h| Self::level(h.at, house)).ok_or("LOOK AT A SURFACE NEARBY")
    }

    /// The ceiling over a hanging pot, where its cord is fixed.
    fn ceiling(at: Vec3, house: &House) -> Option<Vec3> {
        /// Above and under the end of its cord.
        const ABOUT: f32 = 0.06;
        let end = at + Vec3::Y * PotKind::ROPE;
        crate::house::cast(&house.solids, end - Vec3::Y * ABOUT, Vec3::Y, ABOUT * 2.0).map(|h| h.at)
    }

    /// Which way out of the wall is that a pot for walls hangs on. None for other pots, and where there is no wall.
    fn wall_of(&self, kind: PotKind, at: Vec3, house: &House) -> Option<Vec3> {
        if !kind.on_wall() {
            return None;
        }
        let d = kind.def();
        [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].into_iter().find(|out| {
            let along = Vec3::new(out.z, 0.0, out.x) * d.radius * 0.5;
            // Its plate is as wide as that, and as high as the pot.
            [along + Vec3::Y * 0.02, along + Vec3::Y * d.height, -along + Vec3::Y * 0.02, -along + Vec3::Y * d.height].into_iter()
                .all(|by| crate::house::cast(&house.solids, at + by, -*out, d.radius + PotKind::OFF_WALL + 0.02).is_some())
        })
    }

    /// Where a pot would hang: from the ceiling, or on the wall, that is looked at.
    fn hanging_spot(&self, kind: PotKind, house: &House) -> Result<Vec3, &'static str> {
        /// How high over the floor or the ground a pot can hang on a wall.
        const HEIGHTS: std::ops::RangeInclusive<f32> = 0.3..=2.1;
        /// Lower than that nothing hangs over one's way.
        const OVERHEAD: f32 = 2.2;
        // (Only from the house itself: what was put up can be taken down.)
        let hit = self.cast(house, self.eye(), self.ahead(), REACH + 0.6).filter(|h| h.which < house.solids.len());
        if kind.hangs() {
            // A hook is the better place, if one is near.
            if let Some(at) = self.hook_spot(house) {
                return Ok(at);
            }
            let hit = hit.filter(|h| h.normal.y < -0.5 && h.at.y > OVERHEAD).ok_or("LOOK AT A FREE HOOK, OR UP AT THE CEILING")?;
            return Ok(hit.at - Vec3::Y * PotKind::ROPE);
        }
        let hit = hit.filter(|h| h.normal.y.abs() < 0.5).ok_or("LOOK AT A WALL TO HANG IT ON")?;
        let d = kind.def();
        let floor = if House::indoors(hit.at + hit.normal * d.radius) { 0.0 } else { LOW };
        let y = (hit.at.y - d.height * 0.5).clamp(floor + HEIGHTS.start(), floor + HEIGHTS.end());
        Ok((hit.at + hit.normal * (d.radius + PotKind::OFF_WALL)).with_y(y))
    }

    /// A hanging pot from a save: on its hook, or else with its cord at the ceiling over it. Where there is neither,
    /// it stands in a pot without a cord.
    pub(super) fn hung_up(&self, pot: Pot, house: &House) -> Pot {
        const HIGHEST: f32 = 1.6;
        if self.on_hook(pot.at) {
            return pot;
        }
        match crate::house::cast(&house.solids, pot.at + Vec3::Y * pot.kind.def().height, Vec3::Y, HIGHEST) {
            Some(h) if h.normal.y < -0.5 && h.at.y > pot.at.y + PotKind::ROPE - 0.1 => Pot { at: h.at - Vec3::Y * PotKind::ROPE, ..pot },
            _ => {
                let down = self.cast(house, pot.at, Vec3::NEG_Y, 3.0).map_or(pot.at.with_y(house.ground(pot.at)), |h| h.at);
                Pot { at: down, kind: PotKind::Blue, ..pot }
            }
        }
    }

    /// The place nearest to `at` that lies on the rows of what it would stand on. They are counted
    /// from its middle, so that pots stand in the middle of a narrow board and as far from both ends.
    fn in_row(&self, kind: PotKind, at: Vec3, house: &House) -> Vec3 {
        if kind.hangs() {
            // (A hook is a place of its own.)
            if self.on_hook(at) {
                return at;
            }
            return Vec3::new(snapped(at.x), at.y, snapped(at.z));
        }
        if let Some(out) = self.wall_of(kind, at, house) {
            // Along the wall, and at the same heights.
            return if out.x.abs() > 0.5 { Vec3::new(at.x, snapped(at.y), snapped(at.z)) } else { Vec3::new(snapped(at.x), snapped(at.y), at.z) };
        }
        let bed = self.soil_at(at, 0.0);
        let (lo, hi) = if let Some(soil) = bed {
            (soil.lo, soil.hi)
        } else {
            let Some(hit) = self.cast(house, at + Vec3::Y * 0.05, Vec3::NEG_Y, 0.1) else { return at };
            let Some(s) = self.solids(house).nth(hit.which) else { return at };
            (s.lo, s.hi)
        };
        let (middle, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        if kind == PotKind::Tree && bed.is_some_and(|b| b.round) {
            // What round beds are for.
            return middle.with_y(at.y);
        }
        let on = |x: f32, middle: f32, half: f32| {
            let most = ((half - kind.def().radius) / GRID).floor().max(0.0) * GRID;
            middle + (snapped(x - middle)).clamp(-most, most)
        };
        Vec3::new(on(at.x, middle.x, half.x), at.y, on(at.z, middle.z, half.z))
    }

    /// Moves a pot off whatever it touches, if it can stand there at all.
    pub fn fits(&self, kind: PotKind, at: Vec3, house: &House) -> Result<Vec3, &'static str> {
        const CLEAR: f32 = 0.004;
        /// From walls and fences a tree stays further away than from the boards of its bed.
        const CROWN: f32 = 0.45;
        const TRUNK: f32 = 0.1;
        if kind == PotKind::Cup {
            return self.cup_fits(at);
        }
        if !kind.hangs() && house.on_fence(at, kind.on_wall(), kind.def().radius) {
            return Err("NOTHING STANDS ON THE FENCE");
        }
        let d = kind.def();
        let (r, high) = (d.radius + CLEAR, if kind.hangs() { PotKind::ROPE - 0.04 } else { d.height });
        let mut q = Vec2::new(at.x, at.z);
        let mut touches = true;
        for _ in 0..6 {
            touches = false;
            for (i, s) in self.solids(house).enumerate().filter(|(_, s)| !s.flat && s.lo.y < at.y + high && s.hi.y > at.y + 0.012) {
                let r = if kind != PotKind::Tree { r } else if i < house.solids.len() { CROWN } else { TRUNK };
                if let Some(free) = push_out(q, r, s.lo, s.hi) {
                    (q, touches) = (free, true);
                }
            }
            if !touches {
                break;
            }
        }
        // Pushed further than that it would be somewhere else.
        if touches || q.distance(Vec2::new(at.x, at.z)) > 0.5 {
            return Err("NO ROOM HERE");
        }
        if at.y < 0.2 && house.doorways.iter().any(|w| w.blocked_by(q, r)) {
            return Err("KEEP THE DOORWAY CLEAR");
        }
        let at = Self::level(Vec3::new(q.x, at.y, q.y), house);
        self.earth_fits(kind, at, house)?;
        for p in &self.pots {
            let o = p.kind.def();
            let near = Vec2::new(p.at.x, p.at.z).distance(q) < (o.radius + d.radius) * 0.97;
            if near && at.y < p.at.y + o.height && p.at.y < at.y + d.height {
                return Err(if p.kind.rooted() { "TOO CLOSE TO ANOTHER PLANT" } else { "TOO CLOSE TO ANOTHER POT" });
            }
        }
        if kind.hangs() && !self.on_hook(at) && Self::ceiling(at, house).is_none() {
            return Err("THERE IS NO HOOK OR CEILING OVER IT");
        }
        if kind.on_wall() && self.wall_of(kind, at, house).is_none() {
            return Err("THERE IS NO WALL BEHIND ALL OF IT");
        }
        if !kind.hangs() && !kind.on_wall() && self.cast(house, at + Vec3::Y * 0.05, Vec3::NEG_Y, if at.y < -0.01 && at.y == house.ground(at) { 0.2 } else { 0.09 }).is_none() {
            return Err("IT WOULD FALL");
        }
        Ok(at)
    }

    /// Where a pot from a save can stand: where it was, or as near to that as there is room.
    fn home_for(&self, kind: PotKind, at: Vec3, house: &House) -> Vec3 {
        const RINGS: usize = 24;
        const APART: f32 = 0.15;
        if self.fits(kind, at, house).is_ok_and(|to| to.distance(at) < 0.05) {
            return at;
        }
        for i in 0..RINGS * 16 {
            let (ring, a) = ((i / 16) as f32 * APART, (i % 16) as f32 * std::f32::consts::TAU / 16.0);
            let near = Vec3::new(at.x + a.cos() * ring, 0.0, at.z + a.sin() * ring);
            if Room::at(near) != Room::at(at) {
                continue;
            }
            // From the ceiling, or on whatever is there: a table as gladly as the floor.
            let to = if kind.hangs() || kind.on_wall() { Some(near.with_y(at.y)) } else { self.cast(house, near.with_y(at.y.max(0.0) + 0.6), Vec3::NEG_Y, 3.0).filter(|h| h.normal == Vec3::Y).map(|h| h.at) };
            if let Some(Ok(to)) = to.map(|to| self.fits(kind, to, house)) {
                return to;
            }
        }
        at
    }

    /// Whether hands reach a pot or what grows in it. (With the hose in them one aims much further.)
    pub(crate) fn at_hand(&self, p: &Pot) -> bool {
        let d = p.kind.def();
        let tall = p.plant.as_ref().map_or(0.0, |x| x.species.trunk(p.kind, x.age) + x.species.def().tall * x.age * x.species.spreads(p.kind, x.age));
        let eye = self.eye();
        let near = p.at.with_y(eye.y.clamp(p.at.y, p.at.y + d.height + tall));
        !self.hosing() || eye.distance(near) < REACH + d.radius
    }

    /// The pot the player looks at, or its plant.
    fn look_for(&self, house: &House) -> Option<u32> {
        let (eye, way) = (self.eye(), self.ahead());
        let reach = self.aims();
        let mut best = self.cast(house, eye, way, reach).map_or(reach, |h| h.far + 0.12);
        let mut found = None;
        for p in &self.pots {
            // A little larger than it is, to be easy to point at.
            const EASY: f32 = 0.025;
            let d = p.kind.def();
            let tall = p.plant.as_ref().map_or(0.0, |x| x.species.trunk(p.kind, x.age) + x.species.def().tall * x.age * x.species.spreads(p.kind, x.age));
            let crown = if p.kind == PotKind::Tree { 0.5 } else { 0.75 };
            for (r, low, high) in [(d.radius + EASY, -EASY, d.height + if p.kind.hangs() { 0.1 } else { EASY }), (d.radius * crown, d.height, d.height + 0.02 + tall)] {
                if let Some((far, _)) = enters(eye, way, best, p.at + Vec3::new(-r, low, -r), p.at + Vec3::new(r, high, r)) {
                    (best, found) = (far, Some(p.id));
                }
            }
        }
        found
    }

    /// The tap that is looked at from close by.
    pub fn at_tap<'a>(&self, house: &'a House) -> Option<&'a Tap> {
        house.taps.iter().find(|t| enters(self.eye(), self.ahead(), 2.4, t.lo, t.hi).is_some())
    }

    pub fn step(&mut self, w: &Wish, house: &House, light: &Light, dt: f32) {
        self.heard.clear();
        self.heard.append(&mut self.heard_from_afar);
        // (A guest's go to the host after every step. Some were done before it, on the computer: they must not get lost.)
        if !self.guest {
            self.acts.clear();
        }
        self.spread.clear();
        self.news.1 = (self.news.1 - dt).max(0.0);
        let nothing = Wish::default();
        // (What ends a game or puts a plant back is not done to the pot as well.)
        let busy = self.chore.is_some() || self.has_dug();
        let w = if self.dream(w, house, dt) || self.go_on(house, light, dt) { &nothing } else { w };
        if !self.guest {
            self.count();
        }
        // (Whoever is at work on a plant stands still, and looks at that.)
        let goes = if self.chore.is_some() { &nothing } else { w };
        if !self.stays_seated(goes, dt) {
            self.walk(goes, house, dt);
        }
        self.pass(dt);
        self.deliver(dt);
        self.pass_marks(dt);
        if self.chore.is_none() && let Some(was) = self.near.take() {
            (self.lens, self.yaw, self.pitch) = was;
        }
        if self.chore.is_none() {
            self.clear_boxes();
            self.choose(w);
        }
        if self.hosing() && self.site().covers(self.feet) {
            self.hang_up();
        }
        self.pours = Pours::Nothing;
        (self.ghost, self.shelf_ghost, self.called) = (None, None, None);
        self.since_deed += dt;
        self.thing = if self.carried.is_some() || self.chore.is_some() { None } else { self.look_for_thing(house) };
        // (A pot that somebody stood on the bed or the stove can be taken from there.)
        if matches!(self.thing, Some(Thing::Bed | Thing::Fitting(_) | Thing::Seat(_))) && self.look_for(house).is_some() {
            self.thing = None;
        }
        self.aim = if self.carried.is_some() || self.thing.is_some() { None } else { self.look_for(house) };
        self.aim_shelf = if self.carried.is_some() || self.thing.is_some() || self.aim.is_some() { None } else { self.look_for_shelf(house) };
        if self.chore.is_some() {
            self.work(w, house, dt);
        } else if let Some(Thing::Seat(i)) = self.thing {
            self.take_seat(i, w, house);
        } else if let Some(thing) = self.thing {
            self.use_thing(thing, w);
        } else if self.carried.is_none() && self.tool == Tool::Shelves {
            self.put_up(w, house);
        } else if self.carried.is_none() && self.tool == Tool::Hands && self.aim_shelf.is_some() {
            self.hint = match self.shelves.iter().find(|s| Some(s.id) == self.aim_shelf) {
                Some(s) if s.kind.def().tank > 0.0 => format!("TAKE THE {} DOWN. ITS TANK IS {:.0}% FULL", s.kind.def().name, s.tank * 100.0),
                Some(s) => format!("TAKE THE {} DOWN", s.kind.def().name),
                None => "TAKE THE SHELF DOWN".into(),
            };
            if w.used {
                self.take_down(house);
            }
        } else if self.has_dug() {
            self.replant(w, house, light);
        } else if self.carried.is_none() && matches!(self.tool, Tool::Gear | Tool::Cuttings) {
            self.propagate(w, house, dt);
        } else if self.carried.is_some() || self.tool == Tool::Pots {
            self.put_down(w, house, light);
        } else {
            self.tend(w, house, light, dt);
        }
        if self.chore.is_none() && !self.has_dug() && !busy {
            self.look_after(w, house, light);
        }
        let fills = if self.on.contains(&Fitting::Bath) { dt } else { -dt };
        self.bath = (self.bath + fills / fittings::FILLS).clamp(0.0, 1.0);
        if !self.guest {
            self.tell_story();
        }
    }

    /// Lets the clock go on, and what grows with it.
    fn pass(&mut self, dt: f32) {
        // (Nor does it go on while the account of the night is read.)
        if self.still || self.night.is_some() || self.stays_up() {
            return;
        }
        // A frame is so small a part of a day that it would be lost in the rounding of a late one:
        // what could not be added is added with the next.
        self.owed += dt / DAY * SPEEDS[self.speed];
        let before = self.time;
        self.time = (self.time + self.owed).min(self.curfew());
        let gone = self.time - before;
        self.owed -= gone;
        if self.guest {
            return;
        }
        // Growth too would be lost if it came in such crumbs. Once a minute of the house will do.
        const OFTEN: f32 = 1.0 / MINUTES;
        self.ungrown += gone;
        self.dusk();
        if self.ungrown >= OFTEN {
            let days = std::mem::take(&mut self.ungrown);
            self.grow(days);
        }
    }

    fn choose(&mut self, w: &Wish) {
        if let Some(pick) = w.pick {
            if self.carried.is_some() {
                self.tell("PUT THE POT DOWN FIRST");
            } else {
                self.take(pick);
            }
        }
        if let Some((to, pick)) = w.keep.filter(|_| self.carried.is_none()) {
            self.keep(to, pick);
        }
        if let Some(to) = w.to_box {
            if self.carried.is_some() {
                self.tell("PUT THE POT DOWN FIRST");
            } else {
                self.press_box(to);
            }
        }
        let by = if w.rotate { 1 } else { w.kind_by };
        if let Some(c) = self.carried.as_mut().filter(|_| by != 0) {
            c.pot.turn = turned(c.pot.turn, by, w.snap);
            self.heard.push(Heard::Choose);
        } else if w.rotate {
            match self.tool {
                Tool::Pots => self.pot_turn = turned(self.pot_turn, 1, w.snap),
                Tool::Shelves => self.shelf_turn = (self.shelf_kind, (self.quarters() + 1) % 4),
                _ => return,
            }
            self.heard.push(Heard::Choose);
        } else if w.kind_by != 0 {
            self.go_to_box(wrap(self.bar.at, w.kind_by, BOXES));
        }
        if w.faster && self.guest {
            return self.tell("ONLY THE HOST CAN CHANGE THE TIME");
        }
        if w.faster && self.up_all_night() {
            return self.tell("SLEEP FIRST: TIME STANDS STILL");
        }
        if w.faster {
            self.speed = (self.speed + 1) % SPEEDS.len();
            self.tell(chevrons(self.speed));
        }
        if w.lamp {
            match Room::at(self.feet).filter(|r| r.lamp().is_some()) {
                None => self.tell("THERE IS NO LAMP OUT HERE"),
                Some(room) => {
                    if self.lamps.contains(&room) { self.lamps.retain(|r| *r != room) } else { self.lamps.push(room) }
                    self.acts.push(Act::Lamp(room, self.lamps.contains(&room)));
                    self.heard.push(Heard::Lamp);
                    self.does(Deed::Lamp, room.lamp().unwrap_or(self.feet));
                }
            }
        }
    }

    /// A new pot, or the one that is carried.
    fn put_down(&mut self, w: &Wish, house: &House, light: &Light) {
        if self.plant_out(w, house, light) {
            return;
        }
        let kind = self.carried.as_ref().map_or(PotKind::ALL[self.pot_kind], |c| c.pot.kind);
        if self.carried.is_none() && self.stock.count(Item::Pot(kind)) == 0 {
            self.hint = format!("NO {} LEFT: ORDER ONE ON THE COMPUTER", kind.def().name);
            if w.used {
                self.heard.push(Heard::Refuse);
            }
            return;
        }
        let place = self.spot(kind, w.snap, house).map(|at| if w.snap { self.in_row(kind, at, house) } else { at }).map(|at| (at, self.stands(kind, at, w.snap, house)));
        let turn = self.carried.as_ref().map_or(self.pot_turn, |c| c.pot.turn);
        // (On a wall it looks into the room.)
        let turn = place.ok().and_then(|(at, to)| self.wall_of(kind, to.unwrap_or(at), house)).map_or(turn, |out| out.x.atan2(out.z));
        let hangs = kind.hangs() || kind.on_wall();
        let fits = match place {
            Err(why) => {
                self.hint = why.into();
                None
            }
            Ok((at, Err(why))) => {
                self.ghost = Some(Ghost { kind, at, turn, fits: false });
                self.hint = why.into();
                None
            }
            Ok((_, Ok(at))) => {
                self.ghost = Some(Ghost { kind, at, turn, fits: true });
                self.hint = if self.carried.is_some() { if hangs { "HANG IT HERE" } else { "PUT IT DOWN HERE" }.into() } else { format!("{} THE {} HERE", if hangs { "HANG" } else { "PUT" }, kind.def().name) };
                self.aim = None;
                Some(at)
            }
        };
        if !w.used {
            return;
        }
        let Some(at) = fits else { return self.heard.push(Heard::Refuse) };
        let pot = match self.carried.take() {
            Some(c) => {
                self.acts.push(Act::Down { id: c.pot.id, at: rounded(at), turn: c.pot.turn });
                Pot { at, ..c.pot }
            }
            None => {
                self.stock.take(Item::Pot(kind));
                let pot = Pot { turn, ..self.fresh(kind, at) };
                self.acts.push(Act::Put { id: pot.id, kind, at: rounded(at), turn });
                pot
            }
        };
        self.stand(pot, house, light);
        self.heard.push(Heard::Thud);
        self.does(Deed::Set, at);
    }

    /// Seeds go straight into the beds of the yard. False if none is looked at.
    fn sow_in_bed(&mut self, species: Species, w: &Wish, house: &House, light: &Light) -> bool {
        let kind = PotKind::Ground;
        let Some(at) = self.cast(house, self.eye(), self.ahead(), REACH + 0.4).filter(|h| h.normal.y > 0.5).map(|h| Self::level(h.at, house)).filter(|at| self.bedded(*at, 0.0)) else { return false };
        let at = if w.snap { self.in_row(kind, at, house) } else { at };
        let name = species.def().name;
        let seeds = self.stock.count(Item::Seeds(species));
        let place = if seeds == 0 { Err(format!("NO {name} SEEDS LEFT: ORDER SOME ON THE COMPUTER")) } else { self.stands(kind, at, w.snap, house).map_err(String::from) };
        self.ghost = Some(Ghost { kind, at: *place.as_ref().unwrap_or(&at), turn: 0.0, fits: place.is_ok() });
        self.hint = match &place {
            Ok(_) => format!("SOW {name} HERE{}", self.stock.left(Item::Seeds(species))),
            Err(why) => why.clone(),
        };
        if !w.used {
            return true;
        }
        let Ok(at) = place else {
            self.heard.push(Heard::Refuse);
            return true;
        };
        self.sow_at(kind, species, at, FRESH_EARTH, house, light);
        self.tell(format!("{name} SOWN. WATER IT TO WAKE IT UP"));
        true
    }

    /// Soil, seeds, water, and picking up.
    fn tend(&mut self, w: &Wish, house: &House, light: &Light, dt: f32) {
        let (earth, can, food) = (Earth::ALL[self.soil_kind], CanKind::ALL[self.can_kind], Food::ALL[self.food_kind]);
        let cure = Cure::ALL[self.cure_kind];
        let none_of = |name: &str| format!("NO {name} LEFT: ORDER SOME ON THE COMPUTER");
        if self.tool == Tool::Water && self.stock.count(Item::Can(can)) == 0 {
            self.hint = format!("THERE IS NO {}: ORDER ONE ON THE COMPUTER", can.def().name);
            return;
        }
        if self.hosing() {
            if self.aim.is_none() && self.at_tap(house).is_some_and(|t| t.hose.is_some()) {
                self.hint = "HANG THE HOSE UP".into();
                if w.used {
                    self.hang_up();
                }
                return;
            }
            return self.hose(w, house, dt);
        }
        if self.tool == Tool::Hands && self.aim.is_none() && self.at_tap(house).is_some_and(|t| t.hose.is_some()) {
            if !self.has_hose() {
                self.hint = "A GARDEN HOSE FITS HERE: ORDER ONE ON THE COMPUTER".into();
                return;
            }
            self.hint = "TAKE THE HOSE".into();
            if w.used {
                self.take(Pick { tool: Tool::Water, kind: CanKind::ALL.iter().position(|k| *k == CanKind::Hose) });
            }
            return;
        }
        if self.tool == Tool::Water && self.fill_tank(w, can.def().pours, Some(can.def().holds), dt) {
            return;
        }
        let tap = self.at_tap(house).copied().filter(|_| self.tool == Tool::Water && self.aim.is_none());
        if let Some(tap) = tap {
            self.hint = if self.can >= 1.0 { "THE CAN IS FULL" } else if tap.hose.is_some() && self.has_hose() { "HOLD TO FILL THE CAN WITH THE HOSE" } else { "HOLD TO FILL THE CAN" }.into();
            if w.using && self.can < 1.0 {
                self.can = (self.can + dt * FILLS / can.def().holds).min(1.0);
                (self.pours, self.onto) = (Pours::Tap, tap.stand);
            }
            return;
        }
        let species = Species::ALL[self.seed_kind];
        // (Beside a plant in a water system is as good as at the system itself.)
        if self.tool == Tool::Seeds && self.aimed().is_some_and(|p| p.kind == PotKind::Cup) && self.sow_in_water(species, w, house, light) {
            return;
        }
        let Some(i) = self.pots.iter().position(|p| Some(p.id) == self.aim) else {
            if self.tool == Tool::Seeds && (self.sow_in_water(species, w, house, light) || self.sow_in_bed(species, w, house, light)) {
                return;
            }
            self.hint = match self.tool {
                Tool::Soil if self.stock.litres(earth) <= 0.0 => format!("NO {} LEFT: ORDER A BAG ON THE COMPUTER", earth.def().name),
                Tool::Soil if earth == Earth::Perlite => "AIM AT A POT OF SOIL TO MIX IT IN".into(),
                Tool::Soil => "AIM AT A POT TO FILL IT".into(),
                Tool::Seeds => format!("AIM AT A POT OF SOIL OR A BED TO SOW {}", species.def().name),
                Tool::Water if self.can <= 0.0 => "THE CAN IS EMPTY: FILL IT AT A TAP".into(),
                Tool::Water => "AIM AT A PLANT TO WATER IT".into(),
                Tool::Food if self.stock.count(Item::Food(food)) == 0 => none_of(food.def().name),
                Tool::Food => "AIM AT A PLANT TO FEED IT".into(),
                Tool::Care if self.stock.count(Item::Cure(cure)) == 0 => none_of(cure.def().name),
                Tool::Care => "AIM AT A PLANT TO TREAT IT".into(),
                _ => "AIM AT A POT OR A SHELF TO TAKE IT".into(),
            };
            return;
        };
        let (seeds, creates) = (self.stock.count(Item::Seeds(species)), self.creative());
        let litres = self.pots[i].kind.litres();
        let seed = self.next_id.wrapping_mul(977) + (self.time * 1000.0) as u32 % 9973;
        let pot = &mut self.pots[i];
        // The larger, the longer it takes.
        let size = 0.1 / pot.kind.def().radius;
        match self.tool {
            Tool::Soil | Tool::Seeds if pot.kind.medium() != Medium::Soil => self.hint = if pot.plant.is_some() { "SOMETHING GROWS IN IT ALREADY" } else { "IT IS FOR CUTTINGS: TAKE ONE WITH THE SHEARS" }.into(),
            Tool::Water if pot.kind.medium() == Medium::Gel => self.hint = "THERE IS WATER IN THE JELLY ALREADY".into(),
            Tool::Soil if pot.kind == PotKind::Cup => self.hint = "IT GROWS WITHOUT SOIL".into(),
            Tool::Food if pot.kind == PotKind::Cup => self.hint = "FOOD IS IN THE WATER ALREADY".into(),
            Tool::Soil if earth != Earth::Perlite && pot.soggy() => {
                let (left, needs) = (self.stock.litres(earth), pot.renews());
                if left < needs {
                    self.hint = format!("TOO WET. FRESH SOIL FOR IT TAKES {}: THERE IS {} OF {}", self.units.soil(needs), if left > 0.0 { self.units.soil(left) } else { "NONE".into() }, earth.def().name);
                    return;
                }
                /// Seconds it takes for a pot as small as can be, and more for each litre.
                const LEAST: f32 = 1.4;
                const A_LITRE: f32 = 0.35;
                /// The longest that anybody has to wait.
                const MOST: f32 = 5.0;
                let (id, at) = (pot.id, pot.at);
                let far = self.renews.filter(|r| r.0 == id && w.using).map_or(0.0, |r| r.1);
                // (It begins with a press: whoever has just filled another one does not go on to this.)
                let goes = w.used || w.using && self.renews.is_some_and(|r| r.0 == id);
                let far = if goes { far + dt / (LEAST + A_LITRE * needs).min(MOST) } else { 0.0 };
                self.hint = if goes { format!("PUTTING IN FRESH {}: {:.0}%", earth.def().name, far.min(1.0) * 100.0) } else { format!("TOO WET: HOLD TO PUT IN FRESH {} ({})", earth.def().name, self.units.soil(needs)) };
                self.renews = goes.then_some((id, far));
                if goes {
                    (self.pours, self.onto) = (Pours::Soil, at);
                }
                if far >= 1.0 {
                    self.renews = None;
                    pot.renew(earth);
                    let all = self.stock.litres_of(earth);
                    *all = (*all - needs).max(0.0);
                    self.acts.push(Act::Renew { id, earth });
                    self.heard.push(Heard::Sow);
                    self.does(Deed::Sow, at);
                    self.tell("FRESH SOIL: THE WET ONE IS GONE");
                }
            }
            Tool::Soil => {
                // (Whoever fills a pot does not go on to mix it with what was there before, until they press again.)
                let full = pot.soil >= 1.0 && earth != Earth::Perlite;
                self.mixes = if w.used { full } else { self.mixes && w.using };
                let left = self.stock.litres(earth);
                let missing = match pot.takes(earth) {
                    _ if left <= 0.0 => Err(format!("NO {} LEFT: ORDER A BAG ON THE COMPUTER", earth.def().name)),
                    other => other,
                };
                match missing {
                    Err(why) => self.hint = why,
                    Ok(missing) => {
                        self.hint = format!("HOLD TO {} {}{}", if full || earth == Earth::Perlite { "MIX IN" } else { "ADD" }, earth.def().name, if creates { String::new() } else { format!(". {} LEFT", self.units.soil(left)) });
                        if w.using && (!full || self.mixes) {
                            // No more than is missing, and no more than there is.
                            let by = (dt * 0.75 * size.powf(0.6)).min(missing).min(left / litres);
                            let all = self.stock.litres_of(earth);
                            *all = (*all - by * litres).max(0.0);
                            pot.fill(earth, by);
                            self.acts.push(Act::Soil { id: pot.id, earth, by });
                            (self.pours, self.onto) = (Pours::Soil, pot.at);
                        }
                    }
                }
            }
            Tool::Seeds if pot.plant.is_some() => self.hint = "SOMETHING GROWS IN IT ALREADY".into(),
            Tool::Seeds if pot.soil < SOIL_FOR_SEED => self.hint = "IT NEEDS MORE SOIL FIRST".into(),
            Tool::Seeds if seeds == 0 => self.hint = format!("NO {} SEEDS LEFT: ORDER SOME ON THE COMPUTER", species.def().name),
            Tool::Seeds => {
                self.hint = format!("SOW {}{}", species.def().name, self.stock.left(Item::Seeds(species)));
                if w.used {
                    pot.plant = Some(Plant::new(species, 0.0, seed));
                    self.acts.push(Act::Sow { id: pot.id, species, seed });
                    let (dry, at) = (pot.wet < 0.2, pot.at);
                    self.sown();
                    self.stock.take(Item::Seeds(species));
                    self.does(Deed::Sow, at);
                    self.next_id += 1;
                    self.heard.push(Heard::Sow);
                    self.tell(format!("{} SOWN{}", species.def().name, if dry { ". WATER IT TO WAKE IT UP" } else { "" }));
                }
            }
            Tool::Water if self.can <= 0.0 => self.hint = "THE CAN IS EMPTY: FILL IT AT A TAP".into(),
            Tool::Water if pot.soil < 0.1 => self.hint = "IT NEEDS SOIL FIRST".into(),
            Tool::Water => {
                self.hint = if pot.wet > 1.0 { "SOAKED: THAT IS PLENTY" } else { "HOLD TO WATER" }.into();
                if w.using {
                    let by = dt * pot.drinks_in() * can.def().pours;
                    self.water.run(pot.pour(by));
                    let (id, at) = (pot.id, pot.at);
                    self.acts.push(Act::Water { id, by });
                    self.can = (self.can - dt * EMPTIES * can.def().pours / can.def().holds).max(0.0);
                    (self.pours, self.onto) = (Pours::Water, at);
                    // A wide rose reaches what stands around it. Nothing is drowned by that.
                    const LEVEL: f32 = 0.3;
                    for p in self.pots.iter_mut().filter(|p| p.id != id && p.soil >= 0.1 && p.wet < 0.9 && p.at.distance(at) < can.def().wide && (p.at.y - at.y).abs() < LEVEL) {
                        self.water.run(p.pour(by));
                        self.acts.push(Act::Water { id: p.id, by });
                    }
                }
            }
            Tool::Food => match pot.takes_food(food) {
                Err(why) => self.hint = why,
                Ok(()) if self.stock.count(Item::Food(food)) == 0 => self.hint = none_of(food.def().name),
                Ok(()) => {
                    self.hint = format!("{} {}{}", if creates { "LET IT GROW UP WITH" } else { "GIVE IT" }, food.def().name, self.stock.left(Item::Food(food)));
                    if w.used {
                        let (id, at) = (pot.id, pot.at);
                        self.feed(id, food);
                        self.stock.take(Item::Food(food));
                        self.acts.push(Act::Feed { id, food });
                        self.does(Deed::Sow, at);
                        self.heard.push(Heard::Sow);
                        self.tell(food.def().about);
                    }
                }
            },
            Tool::Care => match pot.takes_cure(cure) {
                Err(why) => self.hint = why,
                Ok(()) if self.stock.count(Item::Cure(cure)) == 0 => self.hint = none_of(cure.def().name),
                Ok(()) => {
                    let name = cure.def().name;
                    self.hint = format!("GIVE IT {name}{}", self.stock.left(Item::Cure(cure)));
                    let id = pot.id;
                    if w.used && !self.begin_treat(id, cure, house) {
                        let pot = &self.pots[i];
                        let at = pot.at;
                        let sick = pot.plant.as_ref().and_then(|p| p.sick);
                        self.stock.take(Item::Cure(cure));
                        self.treat(id, cure);
                        self.acts.push(Act::Treat { id, cure, well: 0.0 });
                        self.does(if cure.sprays() { Deed::Spray } else { Deed::Sow }, at);
                        self.heard.push(if cure.sprays() { Heard::Spray } else { Heard::Sow });
                        self.tell(sick.map_or(format!("PROTECTED FOR {}", days(cure.def().days)), |s| format!("THE {} WILL SOON BE GONE", s.ail.def().name)));
                    }
                }
            },
            _ if self.tool == Tool::Hands && pot.plant.as_ref().is_some_and(Plant::weedy) => self.hint = "FULL OF WEEDS: TAKE THE RAKE".into(),
            _ if pot.kind.rooted() => self.hint = match pot.kind {
                PotKind::Tree => "IT HAS TAKEN ROOT HERE",
                PotKind::Cup => "ITS ROOTS ARE IN WATER",
                _ => "IT GROWS IN THE BED",
            }.into(),
            _ => {
                self.hint = "PICK IT UP".into();
                if w.used {
                    let pot = self.pots.remove(i);
                    self.acts.push(Act::Lift { id: pot.id });
                    self.does(Deed::Lift, pot.at);
                    self.carried = Some(Carried { from: pot.at, pot });
                    self.aim = None;
                    self.heard.push(Heard::Lift);
                }
            }
        }
    }

    /// Picking, clearing away, and thinking better of it.
    fn look_after(&mut self, w: &Wish, house: &House, light: &Light) {
        // (Water flies further than hands reach.)
        let aim = self.aimed().filter(|p| self.at_hand(p)).map(|p| p.id);
        if w.harvest && self.chore.is_none() && aim.is_some_and(|id| self.begin_pollen(id)) {
            return;
        }
        if let Some(i) = self.pots.iter().position(|p| Some(p.id) == aim) {
            let pot = &mut self.pots[i];
            let picks = pot.picks();
            // Whoever holds what it needs is told of that first.
            let heals = self.tool == Tool::Care && pot.takes_cure(Cure::ALL[self.cure_kind]).is_ok() || self.tool == Tool::Soil && pot.soggy() || matches!(self.tool, Tool::Gear | Tool::Cuttings);
            if let Some(p) = pot.plant.as_mut() {
                let ripe = p.ripe();
                if let Some((what, _)) = ripe.filter(|_| !heals) {
                    self.hint = format!("{} READY TO HARVEST", what);
                }
                if p.dead {
                    self.hint = "DEAD: CLEAR IT AWAY".into();
                }
                if w.harvest {
                    match ripe {
                        Some((what, back)) => {
                            p.picked(back);
                            self.acts.push(Act::Harvest { id: pot.id });
                            let (species, at) = (p.species, pot.at);
                            self.harvests += 1;
                            self.stock.picked(species, picks);
                            self.heard.push(Heard::Harvest);
                            self.does(Deed::Harvest, at);
                            self.tell(format!("{}{what} PICKED. SELL THEM ON THE COMPUTER", if picks > 1 { format!("{picks} X ") } else { String::new() }));
                        }
                        None if p.prune() => {
                            let (at, left) = (pot.at, p.sick);
                            self.acts.push(Act::Prune { id: pot.id });
                            self.heard.push(Heard::Harvest);
                            self.does(Deed::Harvest, at);
                            self.tell(left.map_or("ALL SICK LEAVES ARE GONE".into(), |s| format!("THE WORST LEAVES ARE GONE. THERE IS STILL SOME {}", s.ail.def().name)));
                        }
                        None => self.tell("NOTHING TO PICK YET"),
                    }
                    return;
                }
            }
            if w.remove {
                self.heard.push(Heard::Thud);
                self.acts.push(Act::Remove { id: self.pots[i].id });
                self.does(Deed::Clear, self.pots[i].at);
                if self.pots[i].kind.rooted() {
                    // The place goes with what grew there.
                    self.undo = Some(Undo::Pot(self.pots.remove(i)));
                    return self.tell("CLEARED AWAY");
                }
                match self.pots[i].plant.take() {
                    Some(p) => {
                        self.undo = Some(Undo::Plant(self.pots[i].id, p));
                        self.tell("CLEARED AWAY");
                    }
                    None => {
                        let pot = self.pots.remove(i);
                        self.stock.add(Item::Pot(pot.kind), 1);
                        self.undo = Some(Undo::Pot(pot));
                        self.tell("BACK TO THE STORAGE ROOM");
                    }
                }
                return;
            }
        } else if w.remove && self.aim_shelf.is_some() {
            return self.take_down(house);
        }
        if !w.undo {
            return;
        }
        /// Metres from where it stood within which it stands there again.
        const SAME_PLACE: f32 = 0.05;
        match self.undo.take() {
            None => {}
            Some(Undo::Pot(pot)) => match self.fits(pot.kind, pot.at, house) {
                Ok(to) if to.distance(pot.at) < SAME_PLACE && self.stock.take(Item::Pot(pot.kind)) => {
                    self.acts.push(Act::RestorePot(pot.clone()));
                    self.stand(pot, house, light);
                }
                _ => {
                    // It can be tried again once there is room.
                    self.undo = Some(Undo::Pot(pot));
                    self.tell("SOMETHING STANDS THERE NOW");
                }
            },
            Some(Undo::Plant(id, plant)) => match self.pots.iter_mut().find(|p| p.id == id) {
                Some(p) if p.plant.is_none() => {
                    self.acts.push(Act::RestorePlant(id, plant.clone()));
                    p.plant = Some(plant);
                }
                _ => {
                    self.undo = Some(Undo::Plant(id, plant));
                    self.tell("THAT POT IS IN USE");
                }
            },
        }
    }

}

impl Plant {
    /// One of which there is word from elsewhere.
    pub(crate) fn told_of(species: Species, age: f32, health: f32, leggy: f32, seed: u32, dead: bool) -> Self {
        Self { health, leggy, dead, ..Self::new(species, age, seed) }
    }

    pub(crate) fn new(species: Species, age: f32, seed: u32) -> Self {
        // (It has just been said that a new seed is dry.)
        Self { species, age, health: 1.0, leggy: 0.0, seed, dead: false, sick: None, guard: None, told_dry: age == 0.0, told_grown: age >= 1.0 || species.is_tree() && age >= SAPLING, told_light: false, young: None, over: 0.0, told_over: false, weeds: 0.0, pollen: 0 }
    }

    /// What was ripe is picked, and with it goes what made it untidy.
    pub(crate) fn picked(&mut self, back: f32) {
        (self.age, self.told_grown, self.over, self.told_over, self.pollen) = (back, false, 0.0, false, 0);
    }
}

/// The nearest place where a circle is clear of a box, seen from above; none if it is clear already.
fn push_out(at: Vec2, r: f32, lo: Vec3, hi: Vec3) -> Option<Vec2> {
    let near = at.clamp(Vec2::new(lo.x, lo.z), Vec2::new(hi.x, hi.z));
    let off = at - near;
    let far = off.length();
    if far >= r {
        return None;
    }
    if far > 1e-5 {
        return Some(near + off / far * (r + 1e-4));
    }
    // In the middle of it: out by the nearest side.
    let sides = [(at.x - lo.x, Vec2::NEG_X), (hi.x - at.x, Vec2::X), (at.y - lo.z, Vec2::NEG_Y), (hi.z - at.y, Vec2::Y)];
    let (deep, way) = sides.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))?;
    Some(at + way * (deep + r + 1e-4))
}

/// So many days, begun ones too.
fn days(left: f32) -> String {
    let n = left.ceil().max(1.0);
    format!("{n:.0} DAY{}", if n == 1.0 { "" } else { "S" })
}

/// A word for how bright it is.
pub fn bright(light: f32) -> &'static str {
    match light {
        l if l < 0.2 => "VERY DIM",
        l if l < 0.38 => "LOW",
        l if l < 0.55 => "MEDIUM",
        l if l < 0.75 => "BRIGHT",
        _ => "FULL SUN",
    }
}

/// A word for how wet the soil is.
pub fn damp(wet: f32) -> &'static str {
    match wet {
        w if w < DRY => "DRY",
        w if w < 0.4 => "DRYING OUT",
        w if w < 0.85 => "MOIST",
        w if w <= SWAMP => "WET",
        _ => "SWAMPED",
    }
}

/// How bright the picture should be for an eye here, 0 dark to 1 out of doors.
pub fn seen(light: &Light, eye: Vec3, ahead: Vec3) -> f32 {
    let level = light.falls(eye, ahead).dot(Vec3::new(0.3, 0.55, 0.15));
    mix(level, light.falls(eye, Vec3::Y).dot(Vec3::new(0.3, 0.55, 0.15)), 0.4)
}
