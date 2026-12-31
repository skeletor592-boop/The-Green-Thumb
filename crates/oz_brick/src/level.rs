//! What a level is made of. Machines drive towards +x; y is up; one unit is one stud.

use crate::{build::Build, part::{Family, PartDef}};
use glam::{Quat, Vec3, vec3};
use std::borrow::Cow;

/// What is played in a level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Sport {
    /// From the mat to the flag.
    #[default]
    Cross,
    /// Break the others.
    Battle,
    /// Round and round a track.
    Laps,
    /// Most gold studs.
    Gold,
    /// Longest on the hill.
    Hill,
    /// Last one on the table.
    Sumo,
    /// Two teams and a ball.
    Football,
}

/// A racetrack: a line that ends where it begins, a point every [`Road::STEP`] studs. The first
/// is on the finishing line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Road {
    pub line: Vec<Vec3>,
    pub wide: f32,
    pub laps: u8,
}

impl Road {
    pub const STEP: f32 = 2.0;

    fn index(&self, i: i32) -> usize {
        i.rem_euclid(self.line.len().max(1) as i32) as usize
    }
    /// Any number is a place on the road: it goes round.
    pub fn at(&self, i: i32) -> Vec3 {
        self.line.get(self.index(i)).copied().unwrap_or_default()
    }
    /// The way on, level with the ground.
    pub fn way(&self, i: i32) -> Vec3 {
        let d = self.at(i + 1) - self.at(i - 1);
        vec3(d.x, 0.0, d.z).normalize_or(Vec3::X)
    }
    pub fn length(&self) -> f32 {
        self.line.len() as f32 * Self::STEP
    }
}

/// Speeds up whoever drives over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boost {
    pub at: Vec3,
    pub way: Vec3,
}

/// Where a level takes place: sets the scenery, light and music.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Place {
    Bedroom,
    Kitchen,
    Garage,
    LivingRoom,
    Mall,
    Backyard,
    Playground,
    Workshop,
    Bathroom,
    Classroom,
    Beach,
    Winter,
    Site,
    Museum,
    Party,
    Attic,
    Moon,
    Lake,
    FrontYard,
    Floor,
}

impl Place {
    pub const ALL: [Place; 20] = [Place::Bedroom, Place::Kitchen, Place::Garage, Place::LivingRoom, Place::Mall, Place::Backyard, Place::Playground, Place::Workshop, Place::Bathroom, Place::Classroom, Place::Beach, Place::Winter, Place::Site, Place::Museum, Place::Party, Place::Attic, Place::Moon, Place::Lake, Place::FrontYard, Place::Floor];
    pub fn name(self) -> &'static str {
        match self {
            Place::Bedroom => "Bedroom Desks",
            Place::Kitchen => "Kitchen Counter",
            Place::Garage => "Garage",
            Place::LivingRoom => "Living Room",
            Place::Mall => "Mall After Hours",
            Place::Backyard => "Backyard",
            Place::Playground => "Playground",
            Place::Workshop => "Night Workshop",
            Place::Bathroom => "Bathroom",
            Place::Classroom => "Classroom",
            Place::Beach => "Beach",
            Place::Winter => "Snow Day",
            Place::Site => "Building Site",
            Place::Museum => "Museum at Night",
            Place::Party => "Birthday Table",
            Place::Attic => "Haunted Attic",
            Place::Moon => "Moon Diorama",
            Place::Lake => "The Lake",
            Place::FrontYard => "Front Yard",
            Place::Floor => "Living-Room Floor",
        }
    }
}

/// What a surface is, for grip, looks and sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Ground {
    Wood,
    Carpet,
    Tile,
    Metal,
    Concrete,
    Grass,
    Dirt,
    /// Wet, waxed or frozen.
    Slippery,
    Fabric,
    Paper,
    Rubber,
    Plaster,
    Plastic,
    Glass,
    Sand,
    Brick,
    Stone,
    /// Throws back what lands on it.
    Jelly,
}

impl Ground {
    pub const ALL: [Ground; 18] = [Ground::Wood, Ground::Carpet, Ground::Tile, Ground::Metal, Ground::Concrete, Ground::Grass, Ground::Dirt, Ground::Slippery, Ground::Fabric, Ground::Paper, Ground::Rubber, Ground::Plaster, Ground::Plastic, Ground::Glass, Ground::Sand, Ground::Brick, Ground::Stone, Ground::Jelly];

    pub fn name(self) -> &'static str {
        match self {
            Ground::Slippery => "Ice",
            Ground::Wood => "Wood", Ground::Carpet => "Carpet", Ground::Tile => "Tile", Ground::Metal => "Metal", Ground::Concrete => "Concrete", Ground::Grass => "Grass", Ground::Dirt => "Dirt",
            Ground::Fabric => "Cloth", Ground::Paper => "Card", Ground::Rubber => "Rubber", Ground::Plaster => "Plaster", Ground::Plastic => "Plastic", Ground::Glass => "Glass", Ground::Sand => "Sand",
            Ground::Brick => "Brick", Ground::Stone => "Stone", Ground::Jelly => "Jelly (bouncy)",
        }
    }
}

impl Ground {
    /// Multiplied with the friction of what touches it.
    pub fn friction(self) -> f32 {
        match self {
            Ground::Wood | Ground::Plaster | Ground::Paper | Ground::Plastic => 0.8,
            Ground::Carpet | Ground::Fabric => 1.05,
            Ground::Tile | Ground::Metal => 0.7,
            Ground::Glass => 0.6,
            Ground::Concrete | Ground::Brick | Ground::Stone => 0.95,
            Ground::Grass => 0.75,
            Ground::Dirt => 0.7,
            Ground::Sand => 0.65,
            Ground::Slippery => 0.2,
            Ground::Rubber => 1.2,
            Ground::Jelly => 0.9,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Box,
    /// Upright; diameter = size.x, height = size.y.
    Drum,
    Ball,
    /// Full height at +x, nothing at -x: something to drive up.
    Ramp,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub at: Vec3,
    pub size: Vec3,
    pub rot: Quat,
    pub form: Form,
    pub ground: Ground,
    pub colour: u32,
    /// Scenery only: nothing touches it.
    pub ghost: bool,
    /// A conveyor: carries what stands on it along x (studs a second).
    pub flow: f32,
    /// Polished: things slide along it whatever it is made of.
    pub slick: bool,
}

impl Block {
    /// A box given by its lowest and highest corners.
    pub fn span(lo: Vec3, hi: Vec3, ground: Ground, colour: u32) -> Self {
        Self { at: (lo + hi) * 0.5, size: hi - lo, rot: Quat::IDENTITY, form: Form::Box, ground, colour, ghost: false, flow: 0.0, slick: false }
    }

    pub fn turned(mut self, rot: Quat) -> Self {
        self.rot = rot;
        self
    }

    pub fn form(mut self, form: Form) -> Self {
        self.form = form;
        self
    }

    pub fn flowing(mut self, speed: f32) -> Self {
        self.flow = speed;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.ghost = true;
        self
    }
}

/// A loose thing.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub block: Block,
    pub density: f32,
    /// Has to reach the flag as well.
    pub cargo: bool,
}

/// A pin holding a prop to another prop, or to the world.
#[derive(Clone, Copy, Debug)]
pub struct Pin {
    pub a: Option<usize>,
    pub b: usize,
    pub at: Vec3,
    pub axis: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct Mover {
    pub block: Block,
    /// How far it goes from where it starts.
    pub by: Vec3,
    /// Seconds one way.
    pub time: f32,
    /// Moves while this button is down; None = back and forth for ever.
    pub button: Option<usize>,
    /// Turns about its middle as well (radians a second).
    pub spin: Vec3,
    /// Hangs from a point this far from its middle and swings there, `time` seconds to and fro;
    /// `spin` is then how far it swings either way. Zero = does not hang.
    pub swing: Vec3,
}

/// A place to start again from after falling off. The machine is put down with its middle here,
/// so there has to be room for one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Check {
    /// On the surface, in the middle of the way.
    pub at: Vec3,
    /// How wide the arch is that has to be driven through.
    pub wide: f32,
}

impl Check {
    pub fn holds(&self, p: Vec3) -> bool {
        let d = p - self.at;
        (-2.0..12.0).contains(&d.x) && d.z.abs() < self.wide * 0.5 && (-2.0..24.0).contains(&d.y)
    }
}

/// Moving air. Things in it are carried along at up to this speed.
#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub zone: Zone,
    pub blow: Vec3,
}

/// A plate that is on while something heavy enough stands on it.
#[derive(Clone, Copy, Debug)]
pub struct Button {
    /// Middle of the top of the plate.
    pub at: Vec3,
    pub size: f32,
    /// Stays on once pressed.
    pub latch: bool,
    /// Which way it faces: up from the floor, down from a ceiling, sideways out of a wall.
    pub way: Vec3,
    /// A target: only a shot switches it.
    pub shot: bool,
    /// Counts for nothing unless that one is on at the same time.
    pub with: Option<usize>,
}

impl Button {
    /// An ordinary plate in the floor.
    pub const PLATE: Self = Self { at: Vec3::ZERO, size: 7.0, latch: true, way: Vec3::Y, shot: false, with: None };

    /// Whether something at `p` presses it.
    pub fn holds(&self, p: Vec3) -> bool {
        let d = p - self.at;
        let up = d.dot(self.way);
        let aside = (d - self.way * up).abs().max_element();
        aside < self.size * 0.5 + 0.3 && up > -0.5 && up < if self.way.y > 0.9 { 4.0 } else { 1.7 }
    }
}

/// What may not be used, or not so much of it: the rules of a puzzle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limit {
    pub families: &'static [Family],
    pub parts: &'static [&'static str],
    /// This many parts at most; 0 = as many as you like.
    pub most: usize,
    /// The rule in words.
    pub say: &'static str,
}

impl Limit {
    pub fn allows(&self, d: &PartDef) -> bool {
        !self.families.contains(&d.family) && !self.parts.contains(&d.id)
    }

    /// Why a machine may not start here.
    pub fn refuses(&self, build: &Build) -> Option<String> {
        if let Some(p) = build.parts.iter().find(|p| !self.allows(p.def())) { return Some(format!("{} Take off: {}.", self.say, p.def().name)) }
        (self.most > 0 && build.parts.len() > self.most).then(|| format!("At most {} parts here, and this has {}.", self.most, build.parts.len()))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub lo: Vec3,
    pub hi: Vec3,
}

impl Zone {
    pub fn new(lo: [f32; 3], hi: [f32; 3]) -> Self {
        Self { lo: Vec3::from_array(lo), hi: Vec3::from_array(hi) }
    }
    pub fn holds(&self, p: Vec3) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all()
    }
}

#[derive(Clone, Debug)]
pub struct Level {
    pub name: Cow<'static, str>,
    pub place: Place,
    pub blurb: Cow<'static, str>,
    /// Shown after a few failures.
    pub tip: Cow<'static, str>,
    pub blocks: Vec<Block>,
    pub props: Vec<Prop>,
    pub pins: Vec<Pin>,
    pub movers: Vec<Mover>,
    pub buttons: Vec<Button>,
    pub water: Vec<Zone>,
    pub winds: Vec<Wind>,
    /// In the order they come.
    pub checks: Vec<Check>,
    /// Gold studs to pick up on the way. Nobody has to.
    pub coins: Vec<Vec3>,
    /// Where another room begins, and which; before the first it is `place`.
    pub rooms: Vec<(f32, Place)>,
    /// Compared with an ordinary room.
    pub gravity: f32,
    /// Middle of the starting mat, on its surface.
    pub start: Vec3,
    pub goal: Zone,
    /// Fall below this and the run is over.
    pub floor: f32,
    /// Second star: this many parts or fewer.
    pub par_parts: usize,
    /// Third star: this fast or faster.
    pub par_time: f32,
    /// Largest machine that may start (studs).
    pub room: Vec3,
    /// How far from the middle machines start that do not go from here to there; 0 = they do.
    pub ring: f32,
    pub sport: Sport,
    pub road: Road,
    pub boosts: Vec<Boost>,
    /// Football: where the ball has to go for the first and for the second team to be scored on.
    pub nets: Vec<Zone>,
    /// How far from the middle still counts as on the hill.
    pub hill: f32,
    /// Seconds a contest takes.
    pub bell: f32,
    pub limit: Limit,
    /// Blocks that hang from above: no legs under them.
    pub hung: Vec<usize>,
}

impl Level {
    pub fn new(name: impl Into<Cow<'static, str>>, place: Place, blurb: impl Into<Cow<'static, str>>, tip: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(), place, blurb: blurb.into(), tip: tip.into(), winds: Vec::new(), checks: Vec::new(), coins: Vec::new(), rooms: Vec::new(), gravity: 1.0,
            blocks: Vec::new(), props: Vec::new(), pins: Vec::new(), movers: Vec::new(), buttons: Vec::new(), water: Vec::new(),
            start: Vec3::ZERO, goal: Zone { lo: Vec3::ZERO, hi: Vec3::ZERO }, floor: -20.0, par_parts: 30, par_time: 20.0, room: vec3(32.0, 24.0, 24.0), ring: 0.0,
            sport: Sport::Cross, road: Road::default(), boosts: Vec::new(), nets: Vec::new(), hill: 0.0, bell: 90.0, limit: Limit::default(), hung: Vec::new(),
        }
    }

    /// From the starting mat to the flag, in studs.
    pub fn length(&self) -> f32 {
        self.goal.lo.x - self.start.x
    }

    pub fn stars(&self, time: f32, parts: usize) -> u8 {
        1 + (parts <= self.par_parts) as u8 + (time <= self.par_time) as u8
    }
}
