//! The rules, without a picture: walking about, pots, soil, seeds, water, and how plants fare.
//! [`Play::step`] takes what the player means to do and moves everything on.

use crate::{
    coop::{Act, Person, SEAT_SHIFT, rounded},
    house::{HIGH, House, Room, Solid, cast, enters},
    light::Light,
    plants::{PotKind, Species},
    shape::{mix, smooth},
};
use glam::{Vec2, Vec3};

/// Seconds a day takes at the usual speed.
pub const DAY: f32 = 240.0;
/// How many times faster time can go.
pub const SPEEDS: [f32; 3] = [1.0, 6.0, 30.0];
/// Pots there may be, so that weak machines keep up.
const MOST_POTS: usize = 70;
/// How far an arm reaches, in metres.
const REACH: f32 = 3.2;
/// Soil a seed needs, as a part of a full pot.
const SOIL_FOR_SEED: f32 = 0.55;
/// Under this soil is dry, and a plant begins to hang.
pub const DRY: f32 = 0.13;
/// Over this it is a swamp.
pub const SWAMP: f32 = 1.08;
/// The most water a pot takes.
const BRIMFUL: f32 = 1.3;
/// The hour a night's sleep ends.
const MORNING: f32 = 7.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Pots,
    Soil,
    Seeds,
    Water,
    Hands,
}

impl Tool {
    pub const ALL: [Tool; 5] = [Tool::Pots, Tool::Soil, Tool::Seeds, Tool::Water, Tool::Hands];

    pub fn name(self) -> &'static str {
        match self {
            Tool::Pots => "POTS",
            Tool::Soil => "SOIL",
            Tool::Seeds => "SEEDS",
            Tool::Water => "WATER",
            Tool::Hands => "HANDS",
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
    /// The player knows that it is dry, or that it is grown.
    told_dry: bool,
    told_grown: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pot {
    /// Stays the same while it is carried about, so that the picture can follow it.
    pub id: u32,
    pub kind: PotKind,
    pub at: Vec3,
    /// 0 empty, 1 full.
    pub soil: f32,
    /// 0 dust, 1 all it can hold; more than that stands in it.
    pub wet: f32,
    pub plant: Option<Plant>,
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
    pub tool: Option<Tool>,
    /// The next tool (1) or the one before (-1).
    pub tool_by: i32,
    /// The next kind of pot or seed.
    pub kind_by: i32,
    pub harvest: bool,
    pub remove: bool,
    pub undo: bool,
    pub lamp: bool,
    pub faster: bool,
    pub sleep: bool,
}

/// Something that happened, for the ears.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heard {
    /// A pot set down, or taken away.
    Thud,
    Lift,
    /// Another tool or kind.
    Choose,
    Sow,
    Harvest,
    Lamp,
    Refuse,
    Step(Floor),
}

/// What is walked on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Floor {
    Boards,
    Tiles,
    Rug,
}

impl Floor {
    fn at(p: Vec3, house: &House) -> Self {
        // (The sills of the doors are flat as well, but narrow.)
        const WIDE: f32 = 1.0;
        let rug = |s: &Solid| s.flat && (s.hi - s.lo).x.min((s.hi - s.lo).z) > WIDE && p.x > s.lo.x && p.x < s.hi.x && p.z > s.lo.z && p.z < s.hi.z;
        match Room::at(p) {
            _ if house.solids.iter().any(rug) => Floor::Rug,
            Some(Room::Bathroom | Room::Sunroom) => Floor::Tiles,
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

/// Where somebody is and what they are at, for others to see.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub crouched: bool,
    pub tool: Tool,
    pub pours: Pours,
}

/// Where a pot in the hand would go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ghost {
    pub kind: PotKind,
    pub at: Vec3,
    pub fits: bool,
}

enum Undo {
    Pot(Pot),
    Plant(u32, Plant),
}

/// Carried about, and where it was picked up.
pub struct Carried {
    pub pot: Pot,
    from: Vec3,
}

pub struct Play {
    pub pots: Vec<Pot>,
    pub carried: Option<Carried>,
    /// Days since the beginning, which was day 1.
    pub time: f32,
    pub speed: usize,
    pub can: f32,
    pub lamps: Vec<Room>,
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// Where the eye is while a film is shown, rather than over the feet.
    pub lens: Option<Vec3>,
    crouched: f32,
    going: Vec2,
    paces: f32,
    pub tool: Tool,
    pub pot_kind: usize,
    pub seed_kind: usize,
    /// The pot looked at.
    pub aim: Option<u32>,
    pub ghost: Option<Ghost>,
    pub pours: Pours,
    /// What to do next, for the bottom of the screen.
    pub hint: String,
    /// The last news, and for how many seconds it stays.
    pub news: (String, f32),
    pub heard: Vec<Heard>,
    /// Plants picked, for good.
    pub harvests: u32,
    undo: Option<Undo>,
    next_id: u32,
    /// What was done to the house in this step, for whoever else is in it.
    pub acts: Vec<Act>,
    /// Said to everybody.
    pub spread: Vec<String>,
    pub others: Vec<Person>,
    /// Pots that guests carry about: whose seat, the pot, and where it stood.
    lifted: Vec<(u8, Pot, Vec3)>,
    /// In somebody else's house, where time and growing are the host's business.
    guest: bool,
}

fn wrap(i: usize, by: i32, many: usize) -> usize {
    (i as i32 + by).rem_euclid(many as i32) as usize
}

impl Plant {
    /// What can be picked now, and how old it is after that.
    fn ripe(&self) -> Option<(&'static str, f32)> {
        self.species.def().harvest.filter(|_| !self.dead && self.age >= 1.0)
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
        (smooth((DRY - self.wet) / DRY) * limp).max((1.0 - p.health) * 0.75).clamp(0.0, 1.0)
    }

    /// In a word, how it is doing.
    pub fn mood(&self) -> &'static str {
        match &self.plant {
            None if self.soil < SOIL_FOR_SEED => "NEEDS SOIL",
            None => "READY FOR A SEED",
            Some(p) if p.dead => "DEAD",
            Some(p) if p.health < 0.6 && self.wet > SWAMP => "TOO MUCH WATER",
            Some(p) if p.health < 0.6 => "SUFFERING",
            Some(_) if self.wet < DRY => "THIRSTY",
            Some(p) if p.age > 0.03 && self.light < p.species.def().light.0 * 0.8 => "WANTS MORE LIGHT",
            Some(_) => "HAPPY",
        }
    }
}

/// Plants that drink less than this store water, and mind drought little and wet feet a lot.
const TOUGH: f32 = 0.5;

impl Play {
    pub fn new(house: &House, light: &Light) -> Self {
        let mut p = Self {
            pots: Vec::new(), carried: None, time: 1.0 + 9.5 / 24.0, speed: 0, can: 1.0, lamps: Vec::new(),
            feet: Vec3::new(8.6, 0.0, 1.9), yaw: -2.6, pitch: -0.28, lens: None, crouched: 0.0, going: Vec2::ZERO, paces: 0.0,
            tool: Tool::Pots, pot_kind: 0, seed_kind: 0, aim: None, ghost: None, pours: Pours::Nothing, hint: String::new(), news: (String::new(), 0.0), heard: Vec::new(), harvests: 0, undo: None, next_id: 1, acts: Vec::new(), spread: Vec::new(), others: Vec::new(), lifted: Vec::new(), guest: false,
        };
        // Somebody lived here before: two plants that are used to being forgotten, and an empty pot.
        for (kind, at, species, age, seed) in [
            (PotKind::Hanging, Vec3::new(5.35, HIGH - PotKind::ROPE, 8.9), Some(Species::Pothos), 0.7, 4),
            (PotKind::Stone, Vec3::new(0.42, 0.0, 4.62), Some(Species::SnakePlant), 0.85, 9),
            (PotKind::Terracotta, Vec3::new(9.0, 0.86, 3.2), None, 0.0, 0),
        ] {
            let mut pot = p.fresh(kind, at);
            if let Some(species) = species {
                (pot.soil, pot.wet, pot.plant) = (1.0, 0.8, Some(Plant::new(species, age, seed)));
            }
            p.stand(pot, house, light);
        }
        p
    }

    pub(crate) fn fresh(&mut self, kind: PotKind, at: Vec3) -> Pot {
        self.next_id += 1;
        Pot { id: self.next_id, kind, at, soil: 0.0, wet: 0.0, plant: None, light: 0.0, toward: Vec3::Z }
    }

    /// Puts a pot down for good, and finds out how bright it is there.
    pub(crate) fn stand(&mut self, mut pot: Pot, house: &House, light: &Light) {
        pot.at = rounded(pot.at);
        pot.find_light(house, light);
        self.pots.push(pot);
    }

    /// Becomes somebody at a seat of another house.
    pub fn visit(&mut self, seat: u8) {
        (self.guest, self.next_id) = (true, (seat as u32) << SEAT_SHIFT);
        // Not all in one spot.
        self.feet.x += seat as f32 * 0.7;
    }

    pub fn body(&self) -> Body {
        Body { feet: self.feet, yaw: self.yaw, pitch: self.pitch, crouched: self.crouched > 0.5, tool: if self.carried.is_some() { Tool::Hands } else { self.tool }, pours: self.pours }
    }

    /// What somebody at another seat carries.
    pub fn held_by(&self, seat: u8) -> Option<Pot> {
        self.lifted.iter().find(|l| l.0 == seat).map(|l| l.1.clone())
    }

    /// Whoever carried it has gone: it stands where it stood.
    pub fn put_back(&mut self, seat: u8, house: &House, light: &Light) {
        while let Some(i) = self.lifted.iter().position(|l| l.0 == seat) {
            let (_, mut pot, from) = self.lifted.remove(i);
            pot.at = self.home_for(pot.kind, from, house);
            self.stand(pot, house, light);
        }
    }

    /// Somebody at another seat did something. What cannot be is left undone, and they will hear
    /// how the house really is.
    pub fn done_by(&mut self, seat: u8, act: Act, house: &House, light: &Light) {
        // A step or two apart, two people may see a place a little differently.
        const NEAR: f32 = 0.1;
        let there = |p: &Self, id: u32| p.pots.iter().position(|x| x.id == id);
        let taken = |p: &Self, id: u32| there(p, id).is_some() || p.lifted.iter().any(|l| l.1.id == id) || p.carried.as_ref().is_some_and(|c| c.pot.id == id);
        let part = |x: f32| if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 };
        match act {
            Act::Put { id, kind, at } => {
                if id >> SEAT_SHIFT == seat as u32 && !taken(self, id) && self.pots.len() < MOST_POTS && let Some(at) = self.fits(kind, at, house).ok().filter(|to| to.distance(at) < NEAR) {
                    self.stand(Pot { id, kind, at, soil: 0.0, wet: 0.0, plant: None, light: 0.0, toward: Vec3::Z }, house, light);
                }
            }
            Act::Soil { id, by } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id && p.plant.is_none()) {
                    p.soil = (p.soil + part(by)).min(1.0);
                }
            }
            Act::Water { id, by } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id) {
                    p.wet = (p.wet + part(by)).min(BRIMFUL);
                }
            }
            Act::Sow { id, species, seed } => {
                // (Soil is told in round numbers.)
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id && p.plant.is_none() && p.soil > SOIL_FOR_SEED - 0.02) {
                    p.plant = Some(Plant::new(species, 0.0, seed));
                }
            }
            Act::Lift { id } => {
                if let Some(i) = there(self, id).filter(|_| self.held_by(seat).is_none()) {
                    let pot = self.pots.remove(i);
                    self.lifted.push((seat, pot.clone(), pot.at));
                }
            }
            Act::Down { id, at } => {
                if let Some(i) = self.lifted.iter().position(|l| l.0 == seat && l.1.id == id) {
                    let (_, mut pot, from) = self.lifted.remove(i);
                    pot.at = self.fits(pot.kind, at, house).ok().filter(|to| to.distance(at) < NEAR).unwrap_or_else(|| self.home_for(pot.kind, from, house));
                    self.stand(pot, house, light);
                }
            }
            Act::Harvest { id } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id).and_then(|p| p.plant.as_mut()) && let Some((_, back)) = p.ripe() {
                    (p.age, p.told_grown) = (back, false);
                    self.harvests += 1;
                }
            }
            Act::Remove { id } => {
                if let Some(i) = there(self, id) && self.pots[i].plant.take().is_none() {
                    self.pots.remove(i);
                }
            }
            Act::RestorePot(pot) => {
                if !taken(self, pot.id) && self.pots.len() < MOST_POTS && let Some(at) = self.fits(pot.kind, pot.at, house).ok().filter(|to| to.distance(pot.at) < NEAR) {
                    self.stand(Pot { at, soil: part(pot.soil), wet: pot.wet.clamp(0.0, BRIMFUL), ..pot }, house, light);
                }
            }
            Act::RestorePlant(id, plant) => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id && p.plant.is_none()) {
                    p.plant = Some(plant);
                }
            }
            Act::Lamp(room, on) => {
                self.lamps.retain(|r| *r != room);
                if on && room.lamp().is_some() {
                    self.lamps.push(room);
                }
            }
        }
    }

    pub fn hour(&self) -> f32 {
        self.time.fract() * 24.0
    }

    pub fn eye(&self) -> Vec3 {
        if let Some(lens) = self.lens {
            return lens;
        }
        self.feet + Vec3::Y * (1.62 - self.crouched * 0.85 + (self.paces * 15.0).sin() * 0.012 * (self.going.length() / 2.0).min(1.0))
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

    /// Light where it stands, with the lamps for plants in the sunroom.
    pub fn light_on(&self, p: &Pot) -> f32 {
        if self.lamps.contains(&Room::Sunroom) && Room::at(p.at) == Some(Room::Sunroom) { p.light.max((p.light + 0.25).min(1.0)) } else { p.light }
    }

    pub fn tell(&mut self, news: impl Into<String>) {
        const SECONDS: f32 = 4.5;
        self.news = (news.into(), SECONDS);
    }

    /// Lets `days` go by for everything that grows.
    pub fn grow(&mut self, days: f32) {
        let (hour, mut told) = (self.hour(), Vec::new());
        let lights: Vec<f32> = self.pots.iter().map(|p| self.light_on(p)).collect();
        for (pot, light) in self.pots.iter_mut().zip(lights) {
            let def = pot.kind.def();
            let thirst = pot.plant.as_ref().filter(|p| !p.dead).map_or(0.4, |p| p.species.def().drinks * (0.45 + 0.55 * p.age));
            // Small pots dry sooner.
            let small = (0.12 / def.radius).powf(0.4);
            pot.wet = (pot.wet - days * 0.3 * thirst * (0.55 + light * 0.75) * small * def.breathes).max(0.0);
            if pot.wet > 1.0 {
                pot.wet -= (pot.wet - 1.0) * (days * 0.9).min(1.0);
            }
            let (wet, place) = (pot.wet, Room::at(pot.at).map_or("HOUSE", Room::name));
            let Some(p) = pot.plant.as_mut().filter(|p| !p.dead) else { continue };
            let s = p.species.def();
            let tough = s.drinks < TOUGH;
            let change = if wet < 0.07 { if tough { -0.12 } else { -0.42 } } else if wet > SWAMP { if tough { -0.35 } else { -0.18 } } else { 0.4 };
            p.health = (p.health + days * change).clamp(0.0, 1.0);
            if p.health <= 0.0 {
                p.dead = true;
                told.push((false, format!("THE {} IN THE {place} HAS DIED", s.name)));
                continue;
            }
            // Seeds need no light. Later there can be too little, and for some too much.
            let least = s.light.0;
            let fit = if p.age < 0.05 { 1.0 } else { smooth((light - least * 0.35) / (least * 0.75)) * if light > s.light.1 { 0.8 } else { 1.0 } };
            let sun = if hour > 6.0 && hour < 18.2 { 1.75 } else { 0.12 };
            let grown = days / s.days * sun * (0.12 + 0.88 * fit) * smooth((wet - 0.04) / 0.14) * if p.health > 0.4 { 1.0 } else { 0.3 };
            p.age = (p.age + grown).min(1.0);
            if p.age > 0.05 {
                p.leggy += (((least - light) * 2.4).clamp(0.0, 1.0) - p.leggy) * (grown * 2.5).min(1.0);
            }
            if wet < DRY && !p.told_dry {
                p.told_dry = true;
                told.push((true, format!("THE {} IN THE {place} NEEDS WATER", s.name)));
            }
            p.told_dry &= wet < 0.3;
            if p.age >= 1.0 && !p.told_grown {
                p.told_grown = true;
                told.push((false, format!("THE {} IN THE {place} IS GROWN: {}", s.name, p.species.stage(1.0))));
            }
        }
        for (slow, news) in told {
            // Nothing dies of thirst while time flies.
            if slow {
                self.speed = 0;
            }
            self.spread.push(news.clone());
            self.tell(news);
        }
    }

    /// Sleeps until the next morning.
    fn sleep(&mut self) {
        let to = (self.time - MORNING / 24.0).floor() + 1.0 + MORNING / 24.0;
        const NAPS: usize = 60;
        let each = (to - self.time) / NAPS as f32;
        for _ in 0..NAPS {
            self.time += each;
            self.grow(each);
        }
        self.speed = 0;
        self.tell(format!("GOOD MORNING. DAY {}", self.time.floor()));
    }

    fn walk(&mut self, w: &Wish, house: &House, dt: f32) {
        const BODY: f32 = 0.23;
        /// What is lower can be stepped over.
        const STEP: f32 = 0.2;
        /// What is higher can be passed under.
        const HEAD: f32 = 1.7;
        self.yaw = (self.yaw - w.turn.x).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch - w.turn.y).clamp(-1.5, 1.5);
        self.crouched += (w.crouch as u8 as f32 - self.crouched) * (1.0 - (-10.0 * dt).exp());
        let speed = if w.hurry { 3.7 } else { 2.1 } * if w.crouch { 0.5 } else { 1.0 };
        let (sin, cos) = self.yaw.sin_cos();
        let push = w.walk.clamp_length_max(1.0) * speed;
        let want = Vec2::new(-sin * push.y + cos * push.x, -cos * push.y - sin * push.x);
        self.going += (want - self.going) * (1.0 - (-11.0 * dt).exp());
        let mut at = Vec2::new(self.feet.x, self.feet.z) + self.going * dt;
        for _ in 0..3 {
            for s in house.solids.iter().filter(|s| s.hi.y > STEP && s.lo.y < HEAD) {
                at = push_out(at, BODY, s.lo, s.hi).unwrap_or(at);
            }
        }
        // Large pots on the floor are in the way as well.
        for p in self.pots.iter().filter(|p| p.at.y < STEP && p.kind.def().radius > 0.12) {
            let (from, least) = (Vec2::new(p.at.x, p.at.z), p.kind.def().radius + BODY - 0.06);
            let off = at - from;
            if off.length() < least {
                at = from + off.normalize_or(Vec2::X) * least;
            }
        }
        at = at.clamp(Vec2::splat(0.35), Vec2::new(12.65, 13.05));
        let gone = at.distance(Vec2::new(self.feet.x, self.feet.z));
        let before = (self.paces * 2.4).floor();
        self.paces += gone * 0.55;
        if (self.paces * 2.4).floor() != before {
            self.heard.push(Heard::Step(Floor::at(Vec3::new(at.x, 0.0, at.y), house)));
        }
        self.feet = Vec3::new(at.x, 0.0, at.y);
    }

    /// Where a pot of a kind would stand if it were put where the player looks, or why not.
    fn spot(&self, kind: PotKind, house: &House) -> Result<Vec3, &'static str> {
        let Some(hit) = cast(&house.solids, self.eye(), self.ahead(), REACH + 0.2) else { return Err("LOOK AT A SURFACE NEARBY") };
        if kind.hangs() {
            return if hit.normal.y < -0.5 && hit.at.y > 2.4 { Ok(hit.at - Vec3::Y * PotKind::ROPE) } else { Err("LOOK UP AND HANG IT FROM THE CEILING") };
        }
        if hit.normal.y > 0.5 {
            return Ok(hit.at);
        }
        if hit.normal.y < -0.5 {
            return Err("LOOK AT SOMETHING IT CAN STAND ON");
        }
        // Against a wall: at the foot of it.
        let out = hit.at + hit.normal * (kind.def().radius + 0.02);
        cast(&house.solids, out, Vec3::NEG_Y, 3.0).map(|h| h.at).ok_or("LOOK AT A SURFACE NEARBY")
    }

    /// Moves a pot off whatever it touches, if it can stand there at all.
    pub fn fits(&self, kind: PotKind, at: Vec3, house: &House) -> Result<Vec3, &'static str> {
        const CLEAR: f32 = 0.004;
        let d = kind.def();
        let (r, high) = (d.radius + CLEAR, if kind.hangs() { PotKind::ROPE - 0.04 } else { d.height });
        let mut q = Vec2::new(at.x, at.z);
        let mut touches = true;
        for _ in 0..6 {
            touches = false;
            for s in house.solids.iter().filter(|s| !s.flat && s.lo.y < at.y + high && s.hi.y > at.y + 0.012) {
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
        let at = Vec3::new(q.x, at.y, q.y);
        for p in &self.pots {
            let o = p.kind.def();
            let near = Vec2::new(p.at.x, p.at.z).distance(q) < (o.radius + d.radius) * 0.97;
            if near && at.y < p.at.y + o.height && p.at.y < at.y + d.height {
                return Err("TOO CLOSE TO ANOTHER POT");
            }
        }
        if !kind.hangs() && cast(&house.solids, at + Vec3::Y * 0.05, Vec3::NEG_Y, 0.09).is_none() {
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
            let to = if kind.hangs() { Some(near.with_y(at.y)) } else { cast(&house.solids, near.with_y(at.y.max(0.0) + 0.6), Vec3::NEG_Y, 3.0).filter(|h| h.normal == Vec3::Y).map(|h| h.at) };
            if let Some(Ok(to)) = to.map(|to| self.fits(kind, to, house)) {
                return to;
            }
        }
        at
    }

    /// The pot the player looks at, or its plant.
    fn look_for(&self, house: &House) -> Option<u32> {
        let (eye, way) = (self.eye(), self.ahead());
        let mut best = cast(&house.solids, eye, way, REACH).map_or(REACH, |h| h.far + 0.12);
        let mut found = None;
        for p in &self.pots {
            // A little larger than it is, to be easy to point at.
            const EASY: f32 = 0.025;
            let d = p.kind.def();
            let tall = p.plant.as_ref().map_or(0.0, |x| x.species.def().tall * x.age);
            for (r, low, high) in [(d.radius + EASY, -EASY, d.height + if p.kind.hangs() { 0.1 } else { EASY }), (d.radius * 0.75, d.height, d.height + 0.02 + tall)] {
                if let Some((far, _)) = enters(eye, way, best, p.at + Vec3::new(-r, low, -r), p.at + Vec3::new(r, high, r)) {
                    (best, found) = (far, Some(p.id));
                }
            }
        }
        found
    }

    fn at_tap(&self, house: &House) -> bool {
        house.taps.iter().any(|(lo, hi)| enters(self.eye(), self.ahead(), 2.4, *lo, *hi).is_some())
    }

    pub fn step(&mut self, w: &Wish, house: &House, light: &Light, dt: f32) {
        self.heard.clear();
        self.acts.clear();
        self.spread.clear();
        self.news.1 = (self.news.1 - dt).max(0.0);
        self.walk(w, house, dt);
        let days = dt / DAY * SPEEDS[self.speed];
        self.time += days;
        if !self.guest {
            self.grow(days);
        }
        self.choose(w);
        self.pours = Pours::Nothing;
        self.ghost = None;
        self.aim = if self.carried.is_some() { None } else { self.look_for(house) };
        if self.carried.is_some() || self.tool == Tool::Pots {
            self.put_down(w, house, light);
        } else {
            self.tend(w, house, dt);
        }
        self.look_after(w, house, light);
    }

    fn choose(&mut self, w: &Wish) {
        if w.tool.is_some() || w.tool_by != 0 {
            if self.carried.is_some() {
                self.tell("PUT THE POT DOWN FIRST");
            } else {
                let now = Tool::ALL.iter().position(|t| *t == self.tool).unwrap_or(0);
                self.tool = w.tool.unwrap_or(Tool::ALL[wrap(now, w.tool_by, Tool::ALL.len())]);
                self.heard.push(Heard::Choose);
            }
        }
        if w.kind_by != 0 && self.carried.is_none() {
            match self.tool {
                Tool::Pots => self.pot_kind = wrap(self.pot_kind, w.kind_by, PotKind::ALL.len()),
                Tool::Seeds => self.seed_kind = wrap(self.seed_kind, w.kind_by, Species::ALL.len()),
                _ => return,
            }
            self.heard.push(Heard::Choose);
        }
        if (w.faster || w.sleep) && self.guest {
            return self.tell("ONLY THE HOST CAN CHANGE THE TIME");
        }
        if w.faster {
            self.speed = (self.speed + 1) % SPEEDS.len();
            self.tell(if self.speed == 0 { "TIME RUNS AS USUAL".to_string() } else { format!("TIME RUNS {} TIMES FASTER", SPEEDS[self.speed]) });
        }
        if w.sleep {
            self.sleep();
        }
        if w.lamp {
            match Room::at(self.feet).filter(|r| r.lamp().is_some()) {
                None => self.tell("THERE IS NO LAMP OUT HERE"),
                Some(room) => {
                    if self.lamps.contains(&room) { self.lamps.retain(|r| *r != room) } else { self.lamps.push(room) }
                    self.acts.push(Act::Lamp(room, self.lamps.contains(&room)));
                    self.heard.push(Heard::Lamp);
                }
            }
        }
    }

    /// A new pot, or the one that is carried.
    fn put_down(&mut self, w: &Wish, house: &House, light: &Light) {
        let kind = self.carried.as_ref().map_or(PotKind::ALL[self.pot_kind], |c| c.pot.kind);
        let place = self.spot(kind, house).map(|at| (at, self.fits(kind, at, house)));
        let fits = match place {
            Err(why) => {
                self.hint = why.into();
                None
            }
            Ok((at, Err(why))) => {
                self.ghost = Some(Ghost { kind, at, fits: false });
                self.hint = why.into();
                None
            }
            Ok((_, Ok(at))) => {
                self.ghost = Some(Ghost { kind, at, fits: true });
                self.hint = if self.carried.is_some() { "PUT IT DOWN HERE".into() } else { format!("PUT THE {} HERE", kind.def().name) };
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
                self.acts.push(Act::Down { id: c.pot.id, at: rounded(at) });
                Pot { at, ..c.pot }
            }
            None if self.pots.len() >= MOST_POTS => return self.tell("THE HOUSE IS FULL OF POTS"),
            None => {
                let pot = self.fresh(kind, at);
                self.acts.push(Act::Put { id: pot.id, kind, at: rounded(at) });
                pot
            }
        };
        self.stand(pot, house, light);
        self.heard.push(Heard::Thud);
    }

    /// Soil, seeds, water, and picking up.
    fn tend(&mut self, w: &Wish, house: &House, dt: f32) {
        let tap = self.tool == Tool::Water && self.aim.is_none() && self.at_tap(house);
        if tap {
            self.hint = if self.can >= 1.0 { "THE CAN IS FULL" } else { "HOLD TO FILL THE CAN" }.into();
            if w.using && self.can < 1.0 {
                self.can = (self.can + dt * 0.55).min(1.0);
                self.pours = Pours::Tap;
            }
            return;
        }
        let species = Species::ALL[self.seed_kind];
        let Some(i) = self.pots.iter().position(|p| Some(p.id) == self.aim) else {
            self.hint = match self.tool {
                Tool::Soil => "AIM AT A POT TO FILL IT".into(),
                Tool::Seeds => format!("AIM AT A POT OF SOIL TO SOW {}", species.def().name),
                Tool::Water if self.can <= 0.0 => "THE CAN IS EMPTY: FILL IT AT A SINK".into(),
                Tool::Water => "AIM AT A POT TO WATER IT".into(),
                _ => "AIM AT A POT TO PICK IT UP".into(),
            };
            return;
        };
        let seed = self.next_id.wrapping_mul(977) + (self.time * 1000.0) as u32 % 9973;
        let pot = &mut self.pots[i];
        // The larger, the longer it takes.
        let size = 0.1 / pot.kind.def().radius;
        match self.tool {
            Tool::Soil if pot.plant.is_some() => self.hint = "SOMETHING GROWS IN IT ALREADY".into(),
            Tool::Soil if pot.soil >= 1.0 => self.hint = "FULL: READY FOR A SEED".into(),
            Tool::Soil => {
                self.hint = "HOLD TO ADD SOIL".into();
                if w.using {
                    let by = dt * 0.75 * size.powf(0.6);
                    pot.soil = (pot.soil + by).min(1.0);
                    self.acts.push(Act::Soil { id: pot.id, by });
                    self.pours = Pours::Soil;
                }
            }
            Tool::Seeds if pot.plant.is_some() => self.hint = "SOMETHING GROWS IN IT ALREADY".into(),
            Tool::Seeds if pot.soil < SOIL_FOR_SEED => self.hint = "IT NEEDS MORE SOIL FIRST".into(),
            Tool::Seeds => {
                self.hint = format!("SOW {}", species.def().name);
                if w.used {
                    pot.plant = Some(Plant::new(species, 0.0, seed));
                    self.acts.push(Act::Sow { id: pot.id, species, seed });
                    let dry = pot.wet < 0.2;
                    self.next_id += 1;
                    self.heard.push(Heard::Sow);
                    self.tell(format!("{} SOWN{}", species.def().name, if dry { ". WATER IT TO WAKE IT UP" } else { "" }));
                }
            }
            Tool::Water if self.can <= 0.0 => self.hint = "THE CAN IS EMPTY: FILL IT AT A SINK".into(),
            Tool::Water if pot.soil < 0.1 => self.hint = "IT NEEDS SOIL FIRST".into(),
            Tool::Water => {
                self.hint = if pot.wet > 1.0 { "SOAKED: THAT IS PLENTY" } else { "HOLD TO WATER" }.into();
                if w.using {
                    let by = dt * 0.42 * size.powf(0.7);
                    pot.wet = (pot.wet + by).min(BRIMFUL);
                    self.acts.push(Act::Water { id: pot.id, by });
                    self.can = (self.can - dt * 0.085).max(0.0);
                    self.pours = Pours::Water;
                }
            }
            _ => {
                self.hint = "PICK IT UP".into();
                if w.used {
                    let pot = self.pots.remove(i);
                    self.acts.push(Act::Lift { id: pot.id });
                    self.carried = Some(Carried { from: pot.at, pot });
                    self.aim = None;
                    self.heard.push(Heard::Lift);
                }
            }
        }
    }

    /// Picking, clearing away, and thinking better of it.
    fn look_after(&mut self, w: &Wish, house: &House, light: &Light) {
        if let Some(i) = self.pots.iter().position(|p| Some(p.id) == self.aim) {
            let pot = &mut self.pots[i];
            if let Some(p) = pot.plant.as_mut() {
                let ripe = p.ripe();
                if let Some((what, _)) = ripe {
                    self.hint = format!("{} READY TO HARVEST", what);
                }
                if p.dead {
                    self.hint = "DEAD: CLEAR IT AWAY".into();
                }
                if w.harvest {
                    match ripe {
                        Some((what, back)) => {
                            (p.age, p.told_grown) = (back, false);
                            self.acts.push(Act::Harvest { id: pot.id });
                            self.harvests += 1;
                            self.heard.push(Heard::Harvest);
                            self.tell(format!("{what} PICKED"));
                        }
                        None => self.tell("NOTHING TO PICK YET"),
                    }
                    return;
                }
            }
            if w.remove {
                self.heard.push(Heard::Thud);
                self.acts.push(Act::Remove { id: self.pots[i].id });
                match self.pots[i].plant.take() {
                    Some(p) => self.undo = Some(Undo::Plant(self.pots[i].id, p)),
                    None => self.undo = Some(Undo::Pot(self.pots.remove(i))),
                }
                self.tell("CLEARED AWAY");
                return;
            }
        }
        if !w.undo {
            return;
        }
        match self.undo.take() {
            None => {}
            Some(Undo::Pot(pot)) => match self.fits(pot.kind, pot.at, house) {
                Ok(_) => {
                    self.acts.push(Act::RestorePot(pot.clone()));
                    self.stand(pot, house, light);
                }
                Err(_) => self.tell("SOMETHING STANDS THERE NOW"),
            },
            Some(Undo::Plant(id, plant)) => match self.pots.iter_mut().find(|p| p.id == id) {
                Some(p) if p.plant.is_none() => {
                    self.acts.push(Act::RestorePlant(id, plant.clone()));
                    p.plant = Some(plant);
                }
                _ => self.tell("THAT POT IS IN USE"),
            },
        }
    }

    /// Everything worth keeping, as text.
    pub fn save(&self) -> String {
        let mut out = format!("version=1\ntime={}\ncan={}\nharvests={}\nat={},{},{},{}\n", self.time, self.can, self.harvests, self.feet.x, self.feet.z, self.yaw, self.pitch);
        for r in &self.lamps {
            out += &format!("lamp={}\n", Room::ALL.iter().position(|x| x == r).unwrap_or(0));
        }
        // What is carried goes back to where it was.
        let carried = self.carried.as_ref().map(|c| Pot { at: c.from, ..c.pot.clone() });
        let lifted: Vec<Pot> = self.lifted.iter().map(|(_, pot, from)| Pot { at: *from, ..pot.clone() }).collect();
        for p in self.pots.iter().chain(&carried).chain(&lifted) {
            let kind = PotKind::ALL.iter().position(|k| *k == p.kind).unwrap_or(0);
            out += &format!("pot={kind},{},{},{},{},{}", p.at.x, p.at.y, p.at.z, p.soil, p.wet);
            if let Some(x) = &p.plant {
                out += &format!(",{},{},{},{},{},{}", x.species.def().id, x.age, x.health, x.leggy, x.seed, x.dead as u8);
            }
            out.push('\n');
        }
        out
    }

    /// Reads that again. What is odd in it is left out.
    pub fn load(text: &str, house: &House, light: &Light) -> Option<Self> {
        let mut lines = text.lines().filter_map(|l| l.split_once('='));
        if lines.next() != Some(("version", "1")) {
            return None;
        }
        let mut p = Self::new(house, light);
        p.pots.clear();
        let number = |s: &str| s.parse::<f32>().ok().filter(|x| x.is_finite());
        for (key, value) in lines {
            let parts: Vec<&str> = value.split(',').collect();
            let all: Vec<f32> = parts.iter().map_while(|s| number(s)).collect();
            match (key, all.as_slice()) {
                ("time", [t]) => p.time = t.max(1.0),
                ("can", [c]) => p.can = c.clamp(0.0, 1.0),
                ("harvests", [n]) => p.harvests = *n as u32,
                ("at", [x, z, yaw, pitch]) => (p.feet, p.yaw, p.pitch) = (Vec3::new(x.clamp(0.35, 12.65), 0.0, z.clamp(0.35, 13.05)), *yaw, pitch.clamp(-1.5, 1.5)),
                ("lamp", [n]) => p.lamps.extend(Room::ALL.get(*n as usize).filter(|r| r.lamp().is_some())),
                ("pot", [kind, x, y, z, soil, wet]) if p.pots.len() < MOST_POTS => {
                    let Some(kind) = PotKind::ALL.get(*kind as usize) else { continue };
                    let mut pot = p.fresh(*kind, Vec3::new(*x, *y, *z));
                    (pot.soil, pot.wet) = (soil.clamp(0.0, 1.0), wet.clamp(0.0, BRIMFUL));
                    if let [_, _, _, _, _, _, id, age, health, leggy, seed, dead] = parts.as_slice() {
                        let whole = |s: &str| number(s).map(|x| x.clamp(0.0, 1.0));
                        if let (Some(species), Some(age), Some(health), Some(leggy), Ok(seed)) = (Species::by_id(id), whole(age), whole(health), whole(leggy), seed.parse()) {
                            pot.plant = Some(Plant { health, leggy, dead: *dead == "1", ..Plant::new(species, age, seed) });
                        }
                    }
                    // The furniture may have been moved since.
                    pot.at = p.home_for(pot.kind, pot.at, house);
                    p.stand(pot, house, light);
                }
                _ => {}
            }
        }
        Some(p)
    }
}

impl Plant {
    /// One of which there is word from elsewhere.
    pub(crate) fn told_of(species: Species, age: f32, health: f32, leggy: f32, seed: u32, dead: bool) -> Self {
        Self { health, leggy, dead, ..Self::new(species, age, seed) }
    }

    pub(crate) fn new(species: Species, age: f32, seed: u32) -> Self {
        // (It has just been said that a new seed is dry.)
        Self { species, age, health: 1.0, leggy: 0.0, seed, dead: false, told_dry: age == 0.0, told_grown: age >= 1.0 }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    fn world() -> &'static (House, Light) {
        static WORLD: OnceLock<(House, Light)> = OnceLock::new();
        WORLD.get_or_init(|| { let h = House::new(); let l = Light::bake(&h); (h, l) })
    }

    fn look_at(p: &mut Play, at: Vec3) {
        let d = (at - p.eye()).normalize();
        (p.yaw, p.pitch) = ((-d.x).atan2(-d.z), d.y.asin());
    }

    fn go(p: &mut Play, w: Wish, frames: usize) {
        let (h, l) = world();
        for i in 0..frames {
            p.step(&Wish { used: w.used && i == 0, ..w }, h, l, 1.0 / 60.0);
        }
    }

    fn with(tool: Tool) -> Wish {
        Wish { tool: Some(tool), ..Default::default() }
    }
    const HOLD: Wish = Wish { using: true, used: true, turn: Vec2::ZERO, walk: Vec2::ZERO, hurry: false, crouch: false, tool: None, tool_by: 0, kind_by: 0, harvest: false, remove: false, undo: false, lamp: false, faster: false, sleep: false };

    #[test]
    fn from_an_empty_table_to_ripe_tomatoes() {
        let (h, l) = world();
        let mut p = Play::new(h, l);
        let spot = Vec3::new(8.7, 0.86, 3.2);
        p.feet = Vec3::new(8.8, 0.0, 2.1);
        look_at(&mut p, spot);
        go(&mut p, with(Tool::Pots), 1);
        assert!(p.ghost.is_some_and(|g| g.fits), "{}", p.hint);
        go(&mut p, HOLD, 1);
        let id = p.pots.last().expect("a pot").id;
        assert_eq!(p.pots.len(), 4);
        // Soil first, then a seed: not the other way round.
        go(&mut p, Wish { tool: Some(Tool::Seeds), kind_by: 1, ..Default::default() }, 1);
        look_at(&mut p, spot + Vec3::Y * 0.1);
        go(&mut p, HOLD, 1);
        assert!(p.pot(id).expect("it").plant.is_none() && p.aim == Some(id), "{}", p.hint);
        go(&mut p, with(Tool::Soil), 1);
        go(&mut p, HOLD, 120);
        assert_eq!(p.pot(id).expect("it").soil, 1.0);
        go(&mut p, with(Tool::Seeds), 1);
        p.seed_kind = 1;
        go(&mut p, HOLD, 1);
        assert_eq!(p.pot(id).expect("it").plant.as_ref().expect("sown").species, Species::Tomato);
        go(&mut p, with(Tool::Water), 1);
        go(&mut p, HOLD, 90);
        assert!(p.pot(id).expect("it").wet > 0.5 && p.can < 1.0);
        for hour in 0..24 * 13 {
            p.time += 1.0 / 24.0;
            p.grow(1.0 / 24.0);
            let pot = p.pots.iter_mut().find(|x| x.id == id).expect("it");
            if hour % 12 == 0 && pot.wet < 0.4 { pot.wet = 0.9 }
        }
        let plant = p.pot(id).expect("it").plant.clone().expect("alive");
        assert!(plant.age >= 1.0 && plant.health > 0.9 && !plant.dead, "{plant:?} in light {}", p.pot(id).expect("it").light);
        go(&mut p, Wish { harvest: true, ..Default::default() }, 1);
        assert_eq!((p.harvests, p.pot(id).expect("it").plant.as_ref().map(|x| x.age < 0.8)), (1, Some(true)));
    }

    #[test]
    fn a_forgotten_plant_wilts_and_dies_and_a_dark_one_is_drawn_out() {
        let (h, l) = world();
        let mut p = Play::new(h, l);
        for (at, wet) in [(Vec3::new(10.0, 0.75, 6.6), 0.3), (Vec3::new(3.0, 0.0, 3.6), 0.9)] {
            let mut pot = p.fresh(PotKind::White, at);
            (pot.soil, pot.wet, pot.plant) = (1.0, wet, Some(Plant::new(Species::Basil, 0.2, 1)));
            p.stand(pot, h, l);
        }
        for _ in 0..24 * 3 { p.grow(1.0 / 24.0); p.pots[4].wet = 0.7 }
        assert!(p.pots[3].wilt() > 0.6);
        for _ in 0..24 * 4 { p.time += 1.0 / 24.0; p.grow(1.0 / 24.0); p.pots[4].wet = 0.7 }
        assert!(p.pots[3].plant.as_ref().is_some_and(|x| x.dead), "{:?}", p.pots[3]);
        let dark = p.pots[4].plant.as_ref().expect("alive");
        assert!(!dark.dead && dark.leggy > 0.1 && dark.age < 0.9, "{dark:?} {}", p.pots[4].light);
    }

    #[test]
    fn pots_are_carried_with_all_that_is_in_them() {
        let (h, l) = world();
        let mut p = Play::new(h, l);
        p.feet = Vec3::new(1.2, 0.0, 4.86);
        look_at(&mut p, Vec3::new(0.42, 0.25, 4.62));
        go(&mut p, with(Tool::Hands), 1);
        go(&mut p, HOLD, 1);
        assert!(p.carried.is_some() && p.pots.len() == 2, "{}", p.hint);
        // Saved in the hand, it goes back to where it was.
        let back = Play::load(&p.save(), h, l).expect("a save");
        assert!(back.pots.iter().any(|x| x.at == Vec3::new(0.42, 0.0, 4.62) && x.plant.is_some()));
        look_at(&mut p, Vec3::new(2.9, 0.0, 4.86));
        go(&mut p, Wish::default(), 1);
        go(&mut p, HOLD, 1);
        assert!(p.carried.is_none() && p.pots.len() == 3 && p.pots[2].plant.is_some(), "{}", p.hint);
    }

    #[test]
    fn pots_from_before_the_furniture_moved_find_a_place() {
        let (h, l) = world();
        // In the middle of the sofa, where a table is no more, and in a doorway.
        let old = "version=1\npot=0,2,0,5.6,1,0.5\npot=2,3.3,0.4,7,1,0.5\npot=4,4,0,4,1,0.5";
        let p = Play::load(old, h, l).expect("a save");
        assert_eq!(p.pots.len(), 3);
        for (i, pot) in p.pots.iter().enumerate() {
            let rest = Play { pots: p.pots.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| x.clone()).collect(), ..Play::new(h, l) };
            assert!(rest.fits(pot.kind, pot.at, h).is_ok_and(|to| to.distance(pot.at) < 0.05), "{pot:?}");
        }
        assert!(p.fits(PotKind::Stone, Vec3::new(4.0, 0.0, 4.3), h).is_err_and(|why| why.contains("DOORWAY")));
    }

    #[test]
    fn a_save_comes_back_as_it_was() {
        let (h, l) = world();
        let mut p = Play::new(h, l);
        p.lamps.push(Room::Kitchen);
        p.time = 5.25;
        let q = Play::load(&p.save(), h, l).expect("a save");
        assert_eq!((q.time, &q.lamps, q.pots.len()), (5.25, &p.lamps, p.pots.len()));
        assert!(q.pots.iter().zip(&p.pots).all(|(a, b)| (a.kind, a.at, a.soil, &a.plant.as_ref().map(|x| (x.species, x.age, x.seed))) == (b.kind, b.at, b.soil, &b.plant.as_ref().map(|x| (x.species, x.age, x.seed)))));
        assert!(Play::load("nonsense", h, l).is_none());
        assert!(Play::load("version=1\npot=99,NaN\npot=1,2\nlamp=77", h, l).is_some_and(|p| p.pots.is_empty()));
    }

    #[test]
    fn nobody_walks_through_walls() {
        let (h, l) = world();
        let mut p = Play::new(h, l);
        let mut turn = crate::shape::Dice::new(8);
        for i in 0..60 * 90 {
            let w = Wish { walk: Vec2::Y, hurry: true, turn: if i % 40 == 0 { Vec2::new(turn.roll() * 3.0 - 1.5, 0.0) } else { Vec2::ZERO }, ..Default::default() };
            p.step(&w, h, l, 1.0 / 60.0);
            let inside = h.solids.iter().any(|s| s.hi.y > 0.2 && s.lo.y < 1.7 && p.feet.x > s.lo.x && p.feet.x < s.hi.x && p.feet.z > s.lo.z && p.feet.z < s.hi.z);
            assert!(!inside, "{:?}", p.feet);
        }
    }

    #[test]
    fn pots_go_only_where_they_can_stand() {
        let (h, l) = world();
        let p = Play::new(h, l);
        assert!(p.fits(PotKind::White, Vec3::new(10.0, 0.75, 6.7), h).is_ok());
        assert!(p.fits(PotKind::White, Vec3::new(10.0, 1.4, 6.7), h).is_err(), "in the air");
        assert!(p.fits(PotKind::Terracotta, Vec3::new(9.0, 0.86, 3.2), h).is_err(), "where one stands");
        // Too near a wall it moves off it.
        let at = p.fits(PotKind::White, Vec3::new(0.2, 0.6, 7.0), h).expect("the cabinet");
        assert!(at.x > 0.2);
        // Every window sill holds a small pot.
        for at in [Vec3::new(0.24, 0.905, 2.0), Vec3::new(2.5, 0.905, 0.24), Vec3::new(10.0, 0.755, 0.24), Vec3::new(12.78, 0.755, 2.0), Vec3::new(1.6, 0.755, 9.78)] {
            assert!(p.fits(PotKind::Terracotta, at, h).is_ok(), "{at:?}");
        }
    }

    #[test]
    fn steps_sound_like_the_floor() {
        let house = House::new();
        for (x, z, floor) in [(2.0, 7.0, Floor::Rug), (5.5, 5.0, Floor::Boards), (6.5, 3.0, Floor::Tiles), (10.0, 2.5, Floor::Tiles), (6.0, 12.0, Floor::Boards)] {
            assert_eq!(Floor::at(Vec3::new(x, 0.0, z), &house), floor, "{x} {z}");
        }
    }
}
