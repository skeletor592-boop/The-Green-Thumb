//! What the player puts up in the house and the yard: shelves to stand pots on, hooks to hang
//! them from (`shelves/hooks.rs`), grow lights, shades (`shelves/shades.rs`), raised beds (`shelves/beds.rs`) and hydroponics (`shelves/hydro.rs`),
//! the greenhouse (`shelves/glass.rs`) and shelves for the yard (`shelves/outdoors.rs`). Each is boxes along the axes, so that they are in the way, and hold pots, as the furniture
//! of the house does.

mod beds;
mod glass;
mod hooks;
mod hydro;
mod outdoors;
mod shades;

pub use beds::{Bed, Make, Rise, Span};
pub use shades::Shade;

use crate::{house::Solid, plants::Pile, shape::{Look, Shape, Stand, hex}};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ShelfKind {
    SmallWall,
    LongWall,
    Stand,
    Bench,
    Steps,
    Rack,
    Tall,
    LampStrip,
    LampStand,
    LampBar,
    Ledge,
    Cubes,
    PlantWall,
    SideTable,
    TallStand,
    Console,
    Ladder,
    Trolley,
    Clip,
    Halo,
    Pendant,
    LitShelf,
    Panel,
    Tripod,
    WaterGarden,
    WaterTub,
    WaterTower,
    Channels,
    Parasol,
    ShadeFrame,
    ShadeSail,
    Blind,
    WideBlind,
    SideSteps,
    LongSideSteps,
    WallSteps,
    Corner,
    Pyramid,
    GardenTable,
    BedHoop,
    LongBedHoop,
    FlowerShade,
    SmallParasol,
    Pergola,
    SmallBlind,
    CeilingHook,
    WallHook,
    Rail,
    LongArm,
    Twin,
    LongRail,
    Lattice,
    Tree,
    /// For the yard.
    CedarStairs,
    PottingBench,
    GardenIron,
    GardenBench,
    BlockShelf,
    /// The greenhouse, piece by piece.
    GlassBay,
    GlassSide,
    GlassOpen,
    GlassEnd,
    GlassDoor,
    GlassBench,
    /// Where cuttings root, warm and moist.
    Propagator,
    /// A raised bed.
    Bed(Bed),
}

/// What it is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Family {
    Shelves,
    Hooks,
    Lights,
    /// Raised beds, to sow in.
    Beds,
    /// Hydroponics: plants without soil.
    Hydro,
    /// Against too much sun.
    Shades,
    /// The greenhouse, and what belongs in it.
    Glass,
}

impl Family {
    pub fn name(self) -> &'static str {
        match self {
            Family::Shelves => "SHELVES",
            Family::Hooks => "HOOKS",
            Family::Lights => "GROW LIGHTS",
            Family::Beds => "RAISED BEDS",
            Family::Hydro => "HYDROPONICS",
            Family::Shades => "SHADES",
            Family::Glass => "GREENHOUSE",
        }
    }
}

/// What it is fixed to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mount {
    Floor,
    Wall,
    Ceiling,
    /// The floor, or the ground outside.
    Ground,
}

/// Light for plants: where it comes from, and how far down it reaches, in metres.
#[derive(Clone, Copy, Debug)]
pub struct Glow {
    pub at: Vec3,
    pub reach: f32,
}

impl Glow {
    /// The hours a timer keeps it on.
    pub const ON: std::ops::Range<f32> = 6.0..22.0;

    /// How much of its light gets to a place, 0 to 1.
    pub fn on(&self, p: Vec3) -> f32 {
        const STRONG: f32 = 0.95;
        if p.y > self.at.y { 0.0 } else { STRONG * (1.0 - (p.distance(self.at) / self.reach).powi(2)).max(0.0) }
    }
}

/// All there is to know of a kind of shelf.
pub struct ShelfDef {
    /// In a save. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub family: Family,
    pub mount: Mount,
    /// Across, up and forward, in metres. On a wall or a ceiling it reaches down so far.
    pub size: Vec3,
    pub price: u32,
    glow: Option<Glow>,
    /// Where its net cups are, each about the middle of its foot, and how many litres its tank holds.
    sites: &'static [Vec3],
    pub tank: f32,
}

const OAK: u32 = 0xb98a58;
const PINE: u32 = 0xd2ab78;
const WALNUT: u32 = 0x6e4a30;
const WHITE: u32 = 0xf2eee6;
const IRON: u32 = 0x4a4c4e;
const BRASS: u32 = 0xb58d4e;
const SAGE: u32 = 0x8fa58a;

impl ShelfKind {
    /// (Their order goes over the wire. New ones go last.)
    const PLAIN: [ShelfKind; 65] = [
        ShelfKind::SmallWall, ShelfKind::LongWall, ShelfKind::Stand, ShelfKind::Bench, ShelfKind::Steps, ShelfKind::Rack, ShelfKind::Tall,
        ShelfKind::LampStrip, ShelfKind::LampStand, ShelfKind::LampBar,
        ShelfKind::Ledge, ShelfKind::Cubes, ShelfKind::PlantWall, ShelfKind::SideTable, ShelfKind::TallStand, ShelfKind::Console, ShelfKind::Ladder, ShelfKind::Trolley,
        ShelfKind::Clip, ShelfKind::Halo, ShelfKind::Pendant,
        ShelfKind::LitShelf, ShelfKind::Panel, ShelfKind::Tripod, ShelfKind::WaterGarden, ShelfKind::WaterTub, ShelfKind::WaterTower, ShelfKind::Channels,
        ShelfKind::Parasol, ShelfKind::ShadeFrame, ShelfKind::ShadeSail, ShelfKind::Blind, ShelfKind::WideBlind,
        ShelfKind::SideSteps, ShelfKind::LongSideSteps, ShelfKind::WallSteps, ShelfKind::Corner, ShelfKind::Pyramid, ShelfKind::GardenTable, ShelfKind::BedHoop, ShelfKind::LongBedHoop, ShelfKind::FlowerShade, ShelfKind::SmallParasol, ShelfKind::Pergola, ShelfKind::SmallBlind,
        ShelfKind::CeilingHook, ShelfKind::WallHook, ShelfKind::Rail, ShelfKind::LongArm, ShelfKind::Twin, ShelfKind::LongRail, ShelfKind::Lattice, ShelfKind::Tree,
        ShelfKind::CedarStairs, ShelfKind::PottingBench, ShelfKind::GardenIron, ShelfKind::GardenBench, ShelfKind::BlockShelf,
        ShelfKind::GlassBay, ShelfKind::GlassSide, ShelfKind::GlassOpen, ShelfKind::GlassEnd, ShelfKind::GlassDoor, ShelfKind::GlassBench, ShelfKind::Propagator,
    ];
    /// All of them, and every raised bed after that.
    pub const ALL: [ShelfKind; 97] = {
        let mut all = [ShelfKind::SmallWall; 97];
        let mut i = 0;
        while i < all.len() {
            all[i] = if i < Self::PLAIN.len() { Self::PLAIN[i] } else { ShelfKind::Bed(Bed::ALL[i - Self::PLAIN.len()]) };
            i += 1;
        }
        all
    };

    pub fn def(self) -> &'static ShelfDef {
        const fn v(x: f32, y: f32, z: f32) -> Vec3 {
            Vec3::new(x, y, z)
        }
        match self {
            ShelfKind::SmallWall => const { &ShelfDef { id: "small", name: "SMALL WALL SHELF", about: "HANGS ON A WALL, HOLDS TWO SMALL POTS", size: v(0.6, 0.16, 0.24), family: Family::Shelves, mount: Mount::Wall, price: 8, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::LongWall => const { &ShelfDef { id: "long", name: "LONG WALL SHELF", about: "HANGS ON A WALL, HOLDS FOUR OR FIVE POTS", size: v(1.3, 0.2, 0.3), family: Family::Shelves, mount: Mount::Wall, price: 15, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Stand => const { &ShelfDef { id: "stand", name: "PLANT STAND", about: "STANDS ANYWHERE, HOLDS ONE LARGE POT", size: v(0.42, 0.6, 0.42), family: Family::Shelves, mount: Mount::Floor, price: 12, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Bench => const { &ShelfDef { id: "bench", name: "LOW BENCH", about: "STANDS ON THE FLOOR, GOOD UNDER A WINDOW", size: v(1.4, 0.45, 0.42), family: Family::Shelves, mount: Mount::Floor, price: 20, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Steps => const { &ShelfDef { id: "steps", name: "PLANT STEPS", about: "THREE STEPS, LIGHT FOR EVERY POT", size: v(1.1, 0.75, 0.87), family: Family::Shelves, mount: Mount::Floor, price: 28, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Rack => const { &ShelfDef { id: "rack", name: "STEEL RACK", about: "FOUR OPEN BOARDS ON STEEL LEGS", size: v(1.1, 1.36, 0.4), family: Family::Shelves, mount: Mount::Floor, price: 38, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Tall => const { &ShelfDef { id: "tall", name: "TALL BOOKCASE", about: "FIVE BOARDS, AS HIGH AS YOU ARE", size: v(0.95, 1.86, 0.36), family: Family::Shelves, mount: Mount::Floor, price: 45, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::LampStrip => const { &ShelfDef { id: "strip", name: "GROW LIGHT STRIP", about: "ON A WALL, FOR THE SHELF UNDER IT", size: v(0.7, 0.05, 0.14), family: Family::Lights, mount: Mount::Wall, price: 18, glow: Some(Glow { at: v(0.0, -0.055, 0.1), reach: 1.3 }), sites: &[], tank: 0.0 } },
            ShelfKind::LampStand => const { &ShelfDef { id: "lamp", name: "GROW LIGHT STAND", about: "STANDS ON THE FLOOR AND SHINES DOWN BEFORE IT", size: v(0.32, 1.56, 0.62), family: Family::Lights, mount: Mount::Floor, price: 30, glow: Some(Glow { at: v(0.0, 1.49, 0.4), reach: 1.9 }), sites: &[], tank: 0.0 } },
            ShelfKind::SideSteps => const { &ShelfDef { id: "sidesteps", name: "STAIR SHELF", about: "STEPS THAT GO DOWN TO ONE SIDE, WITH ROOM FOR POTS INSIDE AS WELL", size: v(1.08, 0.84, 0.34), family: Family::Shelves, mount: Mount::Floor, price: 34, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::LongSideSteps => const { &ShelfDef { id: "longsidesteps", name: "SIDEWAYS STEPS", about: "FOUR WIDE STEPS DOWN TO ONE SIDE: EVERY PLANT GETS ITS LIGHT", size: v(1.68, 0.96, 0.4), family: Family::Shelves, mount: Mount::Floor, price: 42, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::WallSteps => const { &ShelfDef { id: "wallsteps", name: "WALL STEPS", about: "THREE SHORT BOARDS THAT GO DOWN A WALL LIKE STAIRS", size: v(1.2, 0.86, 0.22), family: Family::Shelves, mount: Mount::Wall, price: 24, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Corner => const { &ShelfDef { id: "corner", name: "CORNER SHELF", about: "THREE BOARDS THAT FILL A CORNER. TURN IT TO FIT", size: v(0.7, 1.16, 0.7), family: Family::Shelves, mount: Mount::Floor, price: 33, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Pyramid => const { &ShelfDef { id: "pyramid", name: "PLANT PYRAMID", about: "THREE SQUARE TIERS, TO BE WALKED AROUND. ALSO FOR THE YARD", size: v(1.2, 0.84, 1.2), family: Family::Shelves, mount: Mount::Ground, price: 46, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::GardenTable => const { &ShelfDef { id: "gardentable", name: "GARDEN TABLE", about: "A STURDY TABLE OF SLATS WITH A BOARD BELOW, ALSO FOR THE YARD", size: v(1.6, 0.78, 0.7), family: Family::Shelves, mount: Mount::Ground, price: 36, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::CeilingHook => const { &ShelfDef { id: "hook", name: "CEILING HOOK", about: "ONE HANGING POT, ANYWHERE UNDER A CEILING", size: v(0.07, 0.035, 0.07), family: Family::Hooks, mount: Mount::Ceiling, price: 3, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::WallHook => const { &ShelfDef { id: "bracket", name: "WALL HOOK", about: "HANGS A POT IN FRONT OF A WALL, BESIDE A WINDOW", size: v(0.06, 0.2, 0.28), family: Family::Hooks, mount: Mount::Wall, price: 5, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Rail => const { &ShelfDef { id: "rail", name: "HANGING RAIL", about: "THREE HANGING POTS IN A ROW, FROM A CEILING", size: v(1.0, 0.035, 0.05), family: Family::Hooks, mount: Mount::Ceiling, price: 12, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::LongArm => const { &ShelfDef { id: "longarm", name: "LONG WALL ARM", about: "HOLDS A POT WELL OUT FROM THE WALL, FOR WIDE PLANTS", size: v(0.06, 0.34, 0.46), family: Family::Hooks, mount: Mount::Wall, price: 8, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Twin => const { &ShelfDef { id: "twin", name: "TWIN WALL HOOK", about: "TWO HANGING POTS SIDE BY SIDE ON A WALL", size: v(0.62, 0.12, 0.27), family: Family::Hooks, mount: Mount::Wall, price: 11, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::LongRail => const { &ShelfDef { id: "longrail", name: "LONG HANGING RAIL", about: "FIVE HANGING POTS IN A ROW, FROM A CEILING", size: v(1.56, 0.06, 0.06), family: Family::Hooks, mount: Mount::Ceiling, price: 20, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Lattice => const { &ShelfDef { id: "lattice", name: "HANGING LATTICE", about: "FOUR HANGING POTS IN A SQUARE, FROM A CEILING", size: v(0.9, 0.05, 0.9), family: Family::Hooks, mount: Mount::Ceiling, price: 24, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Tree => const { &ShelfDef { id: "coatstand", name: "HANGING STAND", about: "STANDS ON THE FLOOR WITH TWO HANGING POTS: NO CEILING NEEDED", size: v(0.86, 1.95, 0.4), family: Family::Hooks, mount: Mount::Floor, price: 26, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Bed(bed) => bed.def(),
            ShelfKind::Parasol | ShelfKind::ShadeFrame | ShelfKind::ShadeSail | ShelfKind::Blind | ShelfKind::WideBlind | ShelfKind::BedHoop | ShelfKind::LongBedHoop | ShelfKind::FlowerShade | ShelfKind::SmallParasol | ShelfKind::Pergola | ShelfKind::SmallBlind => self.shade_def(),
            ShelfKind::CedarStairs | ShelfKind::PottingBench | ShelfKind::GardenIron | ShelfKind::GardenBench | ShelfKind::BlockShelf => self.yard_def(),
            ShelfKind::GlassBay | ShelfKind::GlassSide | ShelfKind::GlassOpen | ShelfKind::GlassEnd | ShelfKind::GlassDoor | ShelfKind::GlassBench | ShelfKind::Propagator => self.glass_def(),
            ShelfKind::LampBar => const { &ShelfDef { id: "bar", name: "GROW LIGHT BAR", about: "HANGS FROM THE CEILING, OVER A WHOLE TABLE", size: v(1.1, 0.72, 0.18), family: Family::Lights, mount: Mount::Ceiling, price: 42, glow: Some(Glow { at: v(0.0, -0.73, 0.09), reach: 2.4 }), sites: &[], tank: 0.0 } },
            ShelfKind::Ledge => const { &ShelfDef { id: "ledge", name: "FLOATING LEDGE", about: "A WHITE BOARD WITH NOTHING UNDER IT, FOR THREE SMALL POTS", size: v(0.9, 0.05, 0.2), family: Family::Shelves, mount: Mount::Wall, price: 11, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Cubes => const { &ShelfDef { id: "cubes", name: "CUBE SHELF", about: "TWO OPEN BOXES ON A WALL: POTS STAND IN THEM AND ON TOP", size: v(0.8, 0.4, 0.26), family: Family::Shelves, mount: Mount::Wall, price: 22, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::PlantWall => const { &ShelfDef { id: "plantwall", name: "PLANT WALL", about: "THREE LONG BOARDS, ONE OVER THE OTHER, ON ONE WALL", size: v(1.3, 1.1, 0.24), family: Family::Shelves, mount: Mount::Wall, price: 40, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::SideTable => const { &ShelfDef { id: "sidetable", name: "SIDE TABLE", about: "A SMALL WHITE TABLE WITH A BOARD UNDERNEATH", size: v(0.5, 0.55, 0.5), family: Family::Shelves, mount: Mount::Floor, price: 18, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::TallStand => const { &ShelfDef { id: "tallstand", name: "TALL PLANT STAND", about: "LIFTS ONE POT UP TO THE WINDOW, GOOD FOR TRAILING PLANTS", size: v(0.34, 0.95, 0.34), family: Family::Shelves, mount: Mount::Floor, price: 17, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Console => const { &ShelfDef { id: "console", name: "WINDOW TABLE", about: "LONG AND NARROW, AS HIGH AS A WINDOW SILL", size: v(1.5, 0.78, 0.32), family: Family::Shelves, mount: Mount::Floor, price: 30, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Ladder => const { &ShelfDef { id: "ladder", name: "LADDER SHELF", about: "FOUR BOARDS, EACH DEEPER THAN THE ONE OVER IT", size: v(0.7, 1.62, 0.48), family: Family::Shelves, mount: Mount::Floor, price: 36, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Trolley => const { &ShelfDef { id: "trolley", name: "PLANT TROLLEY", about: "THREE STEEL TRAYS ON WHEELS", size: v(0.7, 0.86, 0.4), family: Family::Shelves, mount: Mount::Floor, price: 32, glow: None, sites: &[], tank: 0.0 } },
            ShelfKind::Clip => const { &ShelfDef { id: "clip", name: "CLIP LAMP", about: "A LITTLE HEAD ON A BENT NECK, FOR ONE PLANT BY A WALL", size: v(0.14, 0.2, 0.34), family: Family::Lights, mount: Mount::Wall, price: 12, glow: Some(Glow { at: v(0.0, -0.2, 0.28), reach: 0.95 }), sites: &[], tank: 0.0 } },
            ShelfKind::Halo => const { &ShelfDef { id: "halo", name: "HALO LAMP", about: "A RING OF LIGHT ON A THIN POLE, FOR ONE POT ON THE FLOOR", size: v(0.3, 1.05, 0.34), family: Family::Lights, mount: Mount::Floor, price: 20, glow: Some(Glow { at: v(0.0, 1.0, 0.19), reach: 1.1 }), sites: &[], tank: 0.0 } },
            ShelfKind::Pendant => const { &ShelfDef { id: "pendant", name: "PENDANT GROW LAMP", about: "A SHADE ON A CORD WITH A FULL SPECTRUM BULB", size: v(0.3, 0.75, 0.3), family: Family::Lights, mount: Mount::Ceiling, price: 27, glow: Some(Glow { at: v(0.0, -0.74, 0.15), reach: 1.8 }), sites: &[], tank: 0.0 } },
            ShelfKind::LitShelf => const { &ShelfDef { id: "litshelf", name: "LIGHTED WALL SHELF", about: "A SHELF THAT BRINGS ITS OWN LAMP, FOR THE DARKEST WALL", size: v(0.9, 0.56, 0.26), family: Family::Lights, mount: Mount::Wall, price: 34, glow: Some(Glow { at: v(0.0, -0.045, 0.13), reach: 1.2 }), sites: &[], tank: 0.0 } },
            ShelfKind::Panel => const { &ShelfDef { id: "panel", name: "LED PANEL", about: "A FLAT SQUARE FULL OF DIODES: STRONG, OVER A GROUP OF PLANTS", size: v(0.62, 0.66, 0.62), family: Family::Lights, mount: Mount::Ceiling, price: 58, glow: Some(Glow { at: v(0.0, -0.67, 0.31), reach: 2.7 }), sites: &[], tank: 0.0 } },
            ShelfKind::Tripod => const { &ShelfDef { id: "tripod", name: "TRIPOD GROW LIGHT", about: "THREE HEADS ON ONE POLE, FOR A WHOLE CORNER", size: v(0.8, 1.72, 0.6), family: Family::Lights, mount: Mount::Floor, price: 64, glow: Some(Glow { at: v(0.0, 1.6, 0.38), reach: 2.5 }), sites: &[], tank: 0.0 } },
            ShelfKind::WaterGarden => const { &ShelfDef { id: "garden", name: "INDOOR WATER GARDEN", about: "SIX PLANTS WITHOUT SOIL, AND A LAMP OVER THEM. FITS IN ANY ROOM", size: v(0.72, 1.5, 0.42), family: Family::Hydro, mount: Mount::Floor, price: 70, glow: Some(Glow { at: v(0.0, 1.42, 0.22), reach: 1.15 }), sites: &[v(-0.23, 0.885, 0.13), v(0.0, 0.885, 0.13), v(0.23, 0.885, 0.13), v(-0.23, 0.885, 0.31), v(0.0, 0.885, 0.31), v(0.23, 0.885, 0.31)], tank: 12.0 } },
            ShelfKind::WaterTub => const { &ShelfDef { id: "tub", name: "DEEP WATER TUB", about: "SIX PLANTS FLOAT OVER ONE TUB WITH AN AIR PUMP", size: v(1.0, 0.42, 0.56), family: Family::Hydro, mount: Mount::Ground, price: 48, glow: None, sites: &[v(-0.32, 0.385, 0.15), v(0.0, 0.385, 0.15), v(0.32, 0.385, 0.15), v(-0.32, 0.385, 0.41), v(0.0, 0.385, 0.41), v(0.32, 0.385, 0.41)], tank: 30.0 } },
            ShelfKind::WaterTower => const { &ShelfDef { id: "tower", name: "WATER TOWER", about: "SIXTEEN PLANTS AROUND ONE POLE. WATER RUNS DOWN INSIDE", size: v(0.5, 1.58, 0.5), family: Family::Hydro, mount: Mount::Ground, price: 95, glow: None, sites: &[v(0.0, 0.45, 0.375), v(0.125, 0.45, 0.25), v(0.0, 0.45, 0.125), v(-0.125, 0.45, 0.25), v(0.0, 0.75, 0.375), v(0.125, 0.75, 0.25), v(0.0, 0.75, 0.125), v(-0.125, 0.75, 0.25), v(0.0, 1.05, 0.375), v(0.125, 1.05, 0.25), v(0.0, 1.05, 0.125), v(-0.125, 1.05, 0.25), v(0.0, 1.35, 0.375), v(0.125, 1.35, 0.25), v(0.0, 1.35, 0.125), v(-0.125, 1.35, 0.25)], tank: 22.0 } },
            ShelfKind::Channels => const { &ShelfDef { id: "channels", name: "WATER CHANNELS", about: "FIFTEEN PLANTS IN THREE GUTTERS WITH A THIN STREAM OF WATER", size: v(1.34, 1.2, 0.62), family: Family::Hydro, mount: Mount::Ground, price: 110, glow: None, sites: &[v(-0.48, 0.415, 0.47), v(-0.24, 0.415, 0.47), v(0.0, 0.415, 0.47), v(0.24, 0.415, 0.47), v(0.48, 0.415, 0.47), v(-0.48, 0.765, 0.285), v(-0.24, 0.765, 0.285), v(0.0, 0.765, 0.285), v(0.24, 0.765, 0.285), v(0.48, 0.765, 0.285), v(-0.48, 1.115, 0.1), v(-0.24, 1.115, 0.1), v(0.0, 1.115, 0.1), v(0.24, 1.115, 0.1), v(0.48, 1.115, 0.1)], tank: 40.0 } },
        }
    }

    pub fn by_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.def().id == id)
    }

    /// The boxes it is made of, about the middle of its back: `z` is forward. For one on a wall
    /// `y = 0` is the top of its board, and for one on a ceiling, the ceiling.
    fn boxes(self) -> Vec<(Vec3, Vec3, u32, Look)> {
        let v = Vec3::new;
        let s = self.def().size;
        let x = s.x * 0.5;
        let mut out = Vec::new();
        match self {
            ShelfKind::SmallWall | ShelfKind::LongWall => {
                let wood = if self == ShelfKind::SmallWall { PINE } else { WALNUT };
                out.push((v(-x, -0.032, 0.0), v(x, 0.0, s.z), wood, Look::Wood));
                for side in [-1.0, 1.0] {
                    let at = side * (x - 0.1);
                    out.push((v(at - 0.012, -s.y, 0.0), v(at + 0.012, -0.032, 0.022), IRON, Look::Metal));
                    out.push((v(at - 0.012, -0.05, 0.022), v(at + 0.012, -0.032, s.z - 0.04), IRON, Look::Metal));
                }
            }
            ShelfKind::Stand | ShelfKind::Bench => {
                let wood = if self == ShelfKind::Stand { WALNUT } else { OAK };
                out.push((v(-x, s.y - 0.035, 0.0), v(x, s.y, s.z), wood, Look::Wood));
                for a in [-x + 0.02, x - 0.06] {
                    for b in [0.02, s.z - 0.06] {
                        out.push((v(a, 0.0, b), v(a + 0.04, s.y - 0.035, b + 0.04), wood, Look::Wood));
                    }
                }
                for b in [0.03, s.z - 0.05] {
                    out.push((v(-x + 0.05, s.y - 0.09, b), v(x - 0.05, s.y - 0.035, b + 0.02), wood, Look::Wood));
                }
            }
            ShelfKind::Steps => {
                const STEPS: usize = 3;
                for i in 0..STEPS {
                    let (deep, high) = (s.z / STEPS as f32, s.y * (STEPS - i) as f32 / STEPS as f32);
                    let near = i as f32 * deep;
                    out.push((v(-x, high - 0.03, near), v(x, high, near + deep - 0.005), WHITE, Look::Paint));
                    for side in [-x + 0.03, x - 0.07] {
                        out.push((v(side, 0.0, near + 0.02), v(side + 0.04, high - 0.03, near + 0.06), WHITE, Look::Paint));
                    }
                }
            }
            ShelfKind::Rack => {
                for i in 0..4 {
                    let y = 0.1 + i as f32 * 0.42;
                    out.push((v(-x + 0.026, y - 0.024, 0.01), v(x - 0.026, y, s.z - 0.01), PINE, Look::Wood));
                }
                for a in [-x, x - 0.025] {
                    for b in [0.0, s.z - 0.025] {
                        out.push((v(a, 0.0, b), v(a + 0.025, s.y + 0.04, b + 0.025), IRON, Look::Metal));
                    }
                }
            }
            ShelfKind::Tall => {
                for a in [-x, x - 0.026] {
                    out.push((v(a, 0.0, 0.0), v(a + 0.026, s.y, s.z), OAK, Look::Wood));
                }
                for i in 0..5 {
                    let y = 0.08 + i as f32 * 0.445;
                    out.push((v(-x + 0.026, y - 0.026, 0.0), v(x - 0.026, y, s.z), OAK, Look::Wood));
                }
            }
            ShelfKind::LampStrip => {
                out.push((v(-x, -0.03, 0.0), v(x, 0.0, 0.03), WHITE, Look::Paint));
                out.push((v(-x, -0.045, 0.03), v(x, -0.015, s.z), WHITE, Look::Paint));
            }
            ShelfKind::LampStand => {
                out.push((v(-x, 0.0, 0.0), v(x, 0.018, 0.3), IRON, Look::Metal));
                out.push((v(-0.011, 0.018, 0.03), v(0.011, 1.53, 0.052), IRON, Look::Metal));
                out.push((v(-0.011, 1.51, 0.052), v(0.011, 1.53, 0.3), IRON, Look::Metal));
                out.push((v(-x, 1.5, 0.2), v(x, 1.53, s.z), WHITE, Look::Paint));
            }
            ShelfKind::LampBar => {
                out.push((v(-x, -s.y, 0.0), v(x, 0.05 - s.y, s.z), WHITE, Look::Paint));
                for side in [-x + 0.08, x - 0.08] {
                    out.push((v(side - 0.003, 0.05 - s.y, s.z * 0.5 - 0.003), v(side + 0.003, 0.0, s.z * 0.5 + 0.003), IRON, Look::Metal));
                }
            }
            ShelfKind::Ledge => out.push((v(-x, -s.y, 0.0), v(x, 0.0, s.z), WHITE, Look::Paint)),
            ShelfKind::Cubes => {
                const T: f32 = 0.02;
                for side in [-x, 0.005] {
                    let to = side + x - 0.005;
                    out.push((v(side, -T, 0.0), v(to, 0.0, s.z), OAK, Look::Wood));
                    out.push((v(side, -s.y, 0.0), v(to, T - s.y, s.z), OAK, Look::Wood));
                    for wall in [side, to - T] {
                        out.push((v(wall, T - s.y, 0.0), v(wall + T, -T, s.z), OAK, Look::Wood));
                    }
                }
            }
            ShelfKind::PlantWall => {
                for side in [-x + 0.12, x - 0.15] {
                    out.push((v(side, -s.y, 0.0), v(side + 0.03, 0.0, 0.018), IRON, Look::Metal));
                }
                for i in 0..3 {
                    let y = -(i as f32) * 0.52;
                    out.push((v(-x, y - 0.025, 0.018), v(x, y, s.z), WALNUT, Look::Wood));
                    for side in [-x + 0.12, x - 0.15] {
                        out.push((v(side + 0.008, y - 0.045, 0.018), v(side + 0.022, y - 0.025, s.z - 0.03), IRON, Look::Metal));
                    }
                }
            }
            ShelfKind::SideTable => {
                for (y, edge) in [(s.y, 0.0), (0.2, 0.03)] {
                    out.push((v(-x + edge, y - 0.022, edge), v(x - edge, y, s.z - edge), WHITE, Look::Paint));
                }
                legs(&mut out, s, 0.03, s.y - 0.022, (BRASS, Look::Metal));
            }
            ShelfKind::TallStand => {
                out.push((v(-x, s.y - 0.028, 0.0), v(x, s.y, s.z), OAK, Look::Wood));
                out.push((v(-x + 0.04, 0.28, 0.04), v(x - 0.04, 0.3, s.z - 0.04), OAK, Look::Wood));
                legs(&mut out, s, 0.028, s.y - 0.028, (OAK, Look::Wood));
            }
            ShelfKind::Console => {
                out.push((v(-x, s.y - 0.035, 0.0), v(x, s.y, s.z), PINE, Look::Wood));
                out.push((v(-x + 0.05, 0.2, 0.03), v(x - 0.05, 0.225, s.z - 0.03), PINE, Look::Wood));
                legs(&mut out, s, 0.035, s.y - 0.035, (IRON, Look::Metal));
            }
            ShelfKind::Ladder => {
                const BOARDS: usize = 4;
                for i in 0..BOARDS {
                    let k = i as f32 / (BOARDS - 1) as f32;
                    out.push((v(-x + 0.03, 0.2 + k * 1.3, 0.0), v(x - 0.03, 0.225 + k * 1.3, s.z - 0.02 - k * 0.24), OAK, Look::Wood));
                }
                // Its rails lean back, in steps too small to be seen as such.
                const PIECES: usize = 18;
                for i in 0..PIECES {
                    let (k, high) = (i as f32 / PIECES as f32, s.y / PIECES as f32);
                    let z = s.z - 0.035 - k * 0.27;
                    for side in [-x, x - 0.03] {
                        out.push((v(side, i as f32 * high, z), v(side + 0.03, (i + 1) as f32 * high, z + 0.035), WALNUT, Look::Wood));
                    }
                }
            }
            ShelfKind::Trolley => {
                for y in [0.14, 0.46, 0.78] {
                    out.push((v(-x + 0.02, y - 0.015, 0.02), v(x - 0.02, y, s.z - 0.02), SAGE, Look::Paint));
                    for z in [0.005, s.z - 0.02] {
                        out.push((v(-x + 0.02, y - 0.015, z), v(x - 0.02, y + 0.03, z + 0.015), SAGE, Look::Paint));
                    }
                }
                for a in [-x, x - 0.022] {
                    for b in [0.0, s.z - 0.022] {
                        out.push((v(a, 0.05, b), v(a + 0.022, s.y, b + 0.022), SAGE, Look::Metal));
                        out.push((v(a + 0.002, 0.0, b - 0.008), v(a + 0.02, 0.05, b + 0.03), IRON, Look::Paint));
                    }
                }
            }
            ShelfKind::Clip => out.push((v(-0.03, -0.07, 0.0), v(0.03, 0.0, 0.03), IRON, Look::Paint)),
            ShelfKind::Halo => {
                out.push((v(-0.1, 0.0, 0.0), v(0.1, 0.016, 0.2), WHITE, Look::Paint));
                out.push((v(-0.008, 0.016, 0.02), v(0.008, 1.02, 0.036), WHITE, Look::Metal));
                out.push((v(-0.008, 1.004, 0.036), v(0.008, 1.02, 0.07), WHITE, Look::Metal));
            }
            ShelfKind::Pendant => {
                out.push((v(-0.04, -0.02, 0.11), v(0.04, 0.0, 0.19), BRASS, Look::Metal));
                out.push((v(-0.003, -0.55, 0.147), v(0.003, -0.02, 0.153), IRON, Look::Paint));
            }
            ShelfKind::LitShelf => {
                out.push((v(-x, -0.04, 0.0), v(x, 0.0, s.z), WALNUT, Look::Wood));
                out.push((v(-x, -s.y, 0.0), v(x, 0.03 - s.y, s.z), WALNUT, Look::Wood));
                for side in [-x, x - 0.02] {
                    out.push((v(side, 0.03 - s.y, 0.0), v(side + 0.02, -0.04, 0.04), WALNUT, Look::Wood));
                }
            }
            ShelfKind::Panel => {
                out.push((v(-x, -s.y, 0.0), v(x, 0.035 - s.y, s.z), IRON, Look::Metal));
                for side in [-x + 0.05, x - 0.05] {
                    for z in [0.05, s.z - 0.05] {
                        out.push((v(side - 0.002, 0.035 - s.y, z - 0.002), v(side + 0.002, 0.0, z + 0.002), 0xb8bcc0, Look::Metal));
                    }
                }
            }
            ShelfKind::Tripod => {
                out.push((v(-0.012, 0.35, 0.288), v(0.012, 1.68, 0.312), IRON, Look::Metal));
                out.push((v(-0.36, 1.655, 0.29), v(0.36, 1.675, 0.31), IRON, Look::Metal));
            }
            ShelfKind::WaterGarden | ShelfKind::WaterTub | ShelfKind::WaterTower | ShelfKind::Channels => self.tanks(&mut out),
            ShelfKind::SideSteps | ShelfKind::LongSideSteps => {
                const T: f32 = 0.024;
                // Cubes under every step of the one; wide steps with open sides under the other.
                let (steps, colour, look) = if self == ShelfKind::SideSteps { (3, OAK, Look::Wood) } else { (4, WHITE, Look::Paint) };
                let (wide, rise) = ((s.x - T) / steps as f32, s.y / steps as f32);
                for i in 0..steps {
                    let (from, high) = (-x + i as f32 * wide, s.y - i as f32 * rise);
                    out.push((v(from, 0.0, 0.0), v(from + T, high, s.z), colour, look));
                    out.push((v(from + T, high - T, 0.0), v(from + wide, high, s.z), colour, look));
                    for k in 1..steps - i {
                        // (The long one is open inside, but for its lowest board.)
                        if self == ShelfKind::SideSteps || k == 1 {
                            out.push((v(from + T, k as f32 * rise - T, 0.0), v(from + wide, k as f32 * rise, s.z), colour, look));
                        }
                    }
                }
                out.push((v(x - T, 0.0, 0.0), v(x, rise - T, s.z), colour, look));
                out.push((v(x - T, rise - T, 0.0), v(x, rise, s.z), colour, look));
            }
            ShelfKind::WallSteps => {
                const STEPS: usize = 3;
                const DOWN: f32 = 0.36;
                for i in 0..STEPS {
                    let (from, y) = (-x + i as f32 * s.x / STEPS as f32, -(i as f32) * DOWN);
                    let to = from + s.x / STEPS as f32;
                    out.push((v(from, y - 0.028, 0.0), v(to, y, s.z), WALNUT, Look::Wood));
                    let at = (from + to) * 0.5;
                    out.push((v(at - 0.012, y - 0.14, 0.0), v(at + 0.012, y - 0.028, 0.02), IRON, Look::Metal));
                    out.push((v(at - 0.012, y - 0.046, 0.02), v(at + 0.012, y - 0.028, s.z - 0.04), IRON, Look::Metal));
                }
            }
            ShelfKind::Corner => {
                /// How deep a board is on both walls.
                const DEEP: f32 = 0.34;
                const T: f32 = 0.026;
                for y in [0.12, 0.62, s.y] {
                    out.push((v(-x, y - T, 0.0), v(x, y, DEEP), PINE, Look::Wood));
                    out.push((v(-x, y - T, DEEP), v(DEEP - x, y, s.z), PINE, Look::Wood));
                }
                for (a, b) in [(-x, 0.0), (x - T, 0.0), (x - T, DEEP - T), (-x, s.z - T), (DEEP - x - T, s.z - T)] {
                    out.push((v(a, 0.0, b), v(a + T, s.y - T, b + T), PINE, Look::Wood));
                }
            }
            ShelfKind::Pyramid => {
                const TIERS: usize = 3;
                const T: f32 = 0.03;
                let middle = s.z * 0.5;
                for i in 0..TIERS {
                    let (half, high) = (x * (TIERS - i) as f32 / TIERS as f32, s.y * (i + 1) as f32 / TIERS as f32);
                    out.push((v(-half, high - T, middle - half), v(half, high, middle + half), OAK, Look::Wood));
                    for (a, b) in [(-half, -half), (half - 0.05, -half), (-half, half - 0.05), (half - 0.05, half - 0.05)] {
                        out.push((v(a - 0.02 * a.signum(), high - s.y / TIERS as f32, middle + b), v(a + 0.05, high - T, middle + b + 0.05), WALNUT, Look::Wood));
                    }
                }
            }
            ShelfKind::GardenTable => {
                const SLATS: usize = 5;
                let wide = s.z / SLATS as f32;
                for i in 0..SLATS {
                    out.push((v(-x, s.y - 0.035, i as f32 * wide), v(x, s.y, (i + 1) as f32 * wide - 0.005), PINE, Look::Wood));
                }
                out.push((v(-x + 0.06, 0.2, 0.06), v(x - 0.06, 0.23, s.z - 0.06), PINE, Look::Wood));
                for b in [0.03, s.z - 0.06] {
                    out.push((v(-x + 0.07, s.y - 0.11, b), v(x - 0.07, s.y - 0.035, b + 0.03), WALNUT, Look::Wood));
                }
                legs(&mut out, s, 0.06, s.y - 0.035, (WALNUT, Look::Wood));
            }
            ShelfKind::CeilingHook | ShelfKind::WallHook | ShelfKind::Rail | ShelfKind::LongArm | ShelfKind::Twin | ShelfKind::LongRail | ShelfKind::Lattice | ShelfKind::Tree => self.hook_boxes(&mut out),
            ShelfKind::Bed(bed) => bed.boxes(&mut out),
            ShelfKind::Parasol | ShelfKind::ShadeFrame | ShelfKind::ShadeSail | ShelfKind::Blind | ShelfKind::WideBlind | ShelfKind::BedHoop | ShelfKind::LongBedHoop | ShelfKind::FlowerShade | ShelfKind::SmallParasol | ShelfKind::Pergola | ShelfKind::SmallBlind => self.poles(&mut out),
            ShelfKind::CedarStairs | ShelfKind::PottingBench | ShelfKind::GardenIron | ShelfKind::GardenBench | ShelfKind::BlockShelf => self.yard_boxes(&mut out),
            ShelfKind::GlassBay | ShelfKind::GlassSide | ShelfKind::GlassOpen | ShelfKind::GlassEnd | ShelfKind::GlassDoor | ShelfKind::GlassBench | ShelfKind::Propagator => self.panes(&mut out),
        }
        out
    }

    /// What it looks like, about the middle of its back.
    pub fn pile(self, turn: u8) -> Pile {
        let mut pile = Pile::new();
        // (A round bed is not drawn as the boxes that are in the way.)
        let boxes = if matches!(self, ShelfKind::Bed(bed) if bed.round()) { Vec::new() } else { self.boxes() };
        for (lo, hi, colour, look) in boxes {
            let shape = pile.entry(look).or_default();
            shape.stand = stand(Vec3::ZERO, turn);
            shape.block(lo, hi, hex(colour), 0.004, false);
        }
        self.adorn(&mut pile, stand(Vec3::ZERO, turn));
        pile.retain(|_, s| !s.is_empty());
        pile
    }

    /// The part that shines, if there is one: lamps in rows, just under what holds them.
    pub fn shine(self, turn: u8) -> Option<Shape> {
        let glow = self.def().glow?;
        let mut shape = Shape { stand: stand(Vec3::ZERO, turn), ..Default::default() };
        let half = self.def().size.x * 0.5 - 0.03;
        const ROUND: usize = 28;
        match self {
            // A disc of light for a bulb, a ring, and heads on a pole.
            ShelfKind::Clip | ShelfKind::Pendant => {
                let r = if self == ShelfKind::Clip { 0.04 } else { 0.05 };
                shape.ball(glow.at + Vec3::Y * 0.012, r, Vec3::ONE, ROUND, 0.4);
                return Some(shape);
            }
            ShelfKind::Halo => {
                shape.lathe(glow.at, &[(0.11, 0.004), (0.11, 0.001), (0.135, 0.001), (0.135, 0.004)], Vec3::ONE, ROUND);
                return Some(shape);
            }
            ShelfKind::Tripod => {
                for head in HEADS {
                    shape.block(head + Vec3::new(-0.022, -0.03, -0.09), head + Vec3::new(0.022, -0.022, 0.09), Vec3::ONE, 0.0, false);
                }
                return Some(shape);
            }
            ShelfKind::Panel => {
                const DIODES: usize = 8;
                for i in 0..DIODES * DIODES {
                    let at = |n: usize| (n as f32 - (DIODES - 1) as f32 * 0.5) * 0.068;
                    let p = glow.at + Vec3::new(at(i % DIODES), 0.0, at(i / DIODES));
                    shape.block(p + Vec3::new(-0.012, 0.002, -0.012), p + Vec3::new(0.012, 0.011, 0.012), Vec3::ONE, 0.0, false);
                }
                return Some(shape);
            }
            _ => {}
        }
        const ROWS: [f32; 2] = [-0.028, 0.028];
        for z in ROWS {
            shape.block(glow.at + Vec3::new(-half, 0.002, z - 0.013), glow.at + Vec3::new(half, 0.011, z + 0.013), Vec3::ONE, 0.0, false);
        }
        Some(shape)
    }

    /// What is round or bent, or too small to be in anybody's way.
    fn adorn(self, pile: &mut Pile, stand: Stand) {
        let v = Vec3::new;
        let mut of = |look: Look, draw: &dyn Fn(&mut Shape)| {
            let shape = pile.entry(look).or_default();
            shape.stand = stand;
            draw(shape);
            shape.stand = Stand::HERE;
        };
        match self {
            ShelfKind::Clip => of(Look::Metal, &|s| {
                s.tube(&crate::shape::curve(&[v(0.0, -0.02, 0.03), v(0.0, 0.0, 0.12), v(0.0, -0.04, 0.24), v(0.0, -0.13, 0.28)], 8), 10, None, |_| 0.006, |_| hex(IRON));
                s.lathe(v(0.0, -0.19, 0.28), &[(0.05, 0.0), (0.052, 0.002), (0.046, 0.035), (0.018, 0.062), (0.0, 0.064)], hex(IRON), 24);
            }),
            ShelfKind::Halo => of(Look::Paint, &|s| { s.lathe(v(0.0, 1.004, 0.19), &[(0.1, 0.0), (0.145, 0.0), (0.147, 0.012), (0.1, 0.012), (0.1, 0.0)], hex(WHITE), 32); }),
            ShelfKind::Pendant => of(Look::Metal, &|s| { s.lathe(v(0.0, -0.75, 0.15), &[(0.15, 0.0), (0.147, 0.002), (0.12, 0.09), (0.05, 0.16), (0.018, 0.2), (0.0, 0.2), (0.014, 0.195), (0.046, 0.155), (0.115, 0.088), (0.143, 0.0), (0.15, 0.0)], hex(0x2f4a40), 32); }),
            ShelfKind::Tripod => of(Look::Metal, &|s| {
                for a in [0.6_f32, 2.7, 4.7] {
                    s.tube(&[v(0.0, 0.5, 0.3), v(a.cos() * 0.14, 0.25, 0.3 + a.sin() * 0.14), v(a.cos() * 0.27, 0.008, 0.3 + a.sin() * 0.27)], 8, None, |_| 0.008, |_| hex(IRON));
                }
                for head in HEADS {
                    s.tube(&[v(head.x, 1.665, 0.3), v(head.x, 1.66, 0.33), head], 8, None, |_| 0.006, |_| hex(IRON));
                    s.block(head + v(-0.03, -0.022, -0.1), head + v(0.03, 0.004, 0.1), hex(WHITE), 0.004, false);
                }
            }),
            ShelfKind::WaterGarden | ShelfKind::WaterTub | ShelfKind::WaterTower | ShelfKind::Channels => self.plumbing(&mut of),
            ShelfKind::LongArm => of(Look::Metal, &|s| { s.tube(&crate::shape::curve(&[v(0.0, -0.31, 0.012), v(0.0, -0.18, 0.14), v(0.0, -0.05, 0.22), v(0.0, -0.012, 0.36)], 6), 8, None, |_| 0.006, |_| hex(BRASS)); }),
            ShelfKind::Bed(bed) => bed.adorn(&mut of),
            ShelfKind::Parasol | ShelfKind::ShadeFrame | ShelfKind::ShadeSail | ShelfKind::BedHoop | ShelfKind::LongBedHoop | ShelfKind::FlowerShade | ShelfKind::SmallParasol | ShelfKind::Pergola => self.cloth(&mut of),
            ShelfKind::CedarStairs | ShelfKind::PottingBench | ShelfKind::GardenIron | ShelfKind::GardenBench | ShelfKind::BlockShelf => self.ironwork(&mut of),
            ShelfKind::GlassBay | ShelfKind::GlassSide | ShelfKind::GlassOpen | ShelfKind::GlassEnd | ShelfKind::GlassDoor | ShelfKind::GlassBench | ShelfKind::Propagator => self.glazing(&mut of),
            _ => {}
        }
    }

    /// The box about all of it.
    /// Whether it can be turned by hand. What hangs on a wall or before a window faces the room.
    pub fn turns(self) -> bool {
        self.def().mount != Mount::Wall
    }

    /// Whether it is round, seen from above.
    pub fn is_round(self) -> bool {
        matches!(self, ShelfKind::Bed(bed) if bed.round())
    }

    pub fn hull(self, at: Vec3, turn: u8) -> (Vec3, Vec3) {
        let s = self.def().size;
        let (low, high) = if matches!(self.def().mount, Mount::Floor | Mount::Ground) { (0.0, s.y) } else { (-s.y, 0.0) };
        turned(Vec3::new(-s.x * 0.5, low, 0.0), Vec3::new(s.x * 0.5, high, s.z), at, turn)
    }
}

/// Draws something more with a look.
type Draws<'a> = &'a mut dyn FnMut(Look, &dyn Fn(&mut Shape));

/// The three heads of a tripod, where each hangs.
const HEADS: [Vec3; 3] = [Vec3::new(-0.34, 1.62, 0.38), Vec3::new(0.0, 1.62, 0.42), Vec3::new(0.34, 1.62, 0.38)];

/// Four legs under the corners of something.
fn legs(out: &mut Vec<(Vec3, Vec3, u32, Look)>, size: Vec3, thick: f32, high: f32, (colour, look): (u32, Look)) {
    for a in [-size.x * 0.5 + 0.01, size.x * 0.5 - 0.01 - thick] {
        for b in [0.01, size.z - 0.01 - thick] {
            out.push((Vec3::new(a, 0.0, b), Vec3::new(a + thick, high, b + thick), colour, look));
        }
    }
}

/// Turned by quarters about the vertical: 0 looks south, 1 east, 2 north, 3 west.
fn stand(at: Vec3, turn: u8) -> Stand {
    let round = |v: Vec3| v.round();
    let s = Stand::turned(at, turn as f32 * FRAC_PI_2, 0.0);
    // (Exactly along the axes.)
    Stand { x: round(s.x), y: round(s.y), z: round(s.z), at }
}

/// Which way a shelf that is turned so looks.
pub fn front(turn: u8) -> Vec3 {
    stand(Vec3::ZERO, turn).z
}

/// The turn that looks most nearly that way.
pub fn turn_to(way: Vec3) -> u8 {
    (0..4).max_by(|a, b| front(*a).dot(way).total_cmp(&front(*b).dot(way))).unwrap_or(0)
}

fn turned(lo: Vec3, hi: Vec3, at: Vec3, turn: u8) -> (Vec3, Vec3) {
    let s = stand(at, turn);
    let (a, b) = (s.point(lo), s.point(hi));
    (a.min(b), a.max(b))
}

/// The soil in a bed, from corner to corner.
#[derive(Clone, Copy, Debug)]
pub struct Soil {
    pub lo: Vec3,
    pub hi: Vec3,
    pub round: bool,
}

impl Soil {
    /// How far it is from a place on it to the nearest side.
    pub fn to_side(self, at: Vec3) -> f32 {
        let (middle, half) = ((self.lo + self.hi) * 0.5, (self.hi - self.lo) * 0.5);
        let off = (at - middle).with_y(0.0).abs();
        if self.round { half.x - off.length() } else { (half.x - off.x).min(half.z - off.z) }
    }

    /// Whether so much around a place on it is all soil.
    pub fn holds(&self, at: Vec3, around: f32) -> bool {
        let (middle, half) = ((self.lo + self.hi) * 0.5, (self.hi - self.lo) * 0.5);
        let off = (at - middle).with_y(0.0).abs();
        let level = (at.y - self.hi.y).abs() < 0.05;
        level && if self.round { off.length() < half.x - around } else { off.x < half.x - around && off.z < half.z - around }
    }
}

/// One that was put up.
#[derive(Clone, Debug, PartialEq)]
pub struct Shelf {
    pub id: u32,
    pub kind: ShelfKind,
    /// The middle of its back: on the floor, or level with its board on a wall.
    pub at: Vec3,
    pub turn: u8,
    /// How full its tank is, 0 to 1, if it has one.
    pub tank: f32,
}

impl Shelf {
    pub fn solids(&self) -> impl Iterator<Item = Solid> + '_ {
        self.kind.boxes().into_iter().map(|(lo, hi, colour, _)| {
            let (lo, hi) = turned(lo, hi, self.at, self.turn);
            Solid { lo, hi, colour: hex(colour), flat: false, shades: false }
        })
    }

    pub fn hull(&self) -> (Vec3, Vec3) {
        self.kind.hull(self.at, self.turn)
    }

    /// Where the net cups of a hydroponic system are.
    pub fn sites(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.kind.def().sites.iter().map(|h| stand(self.at, self.turn).point(*h))
    }

    /// Where cords of hanging pots can be fixed.
    pub fn hooks(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.kind.hooks().iter().map(|h| stand(self.at, self.turn).point(*h))
    }

    /// The soil of a raised bed.
    pub fn soil(&self) -> Option<Soil> {
        let ShelfKind::Bed(bed) = self.kind else { return None };
        let (lo, hi) = bed.soil();
        let (lo, hi) = turned(lo, hi, self.at, self.turn);
        Some(Soil { lo, hi, round: bed.round() })
    }

    /// The plants that it keeps out of the sun.
    pub fn shade(&self) -> Option<Shade> {
        self.kind.shade().map(|s| s.turned(self.at, self.turn))
    }

    pub fn glow(&self) -> Option<Glow> {
        self.kind.def().glow.map(|g| Glow { at: stand(self.at, self.turn).point(g.at), ..g })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shelf_keeps_within_its_size_however_it_is_turned() {
        for kind in ShelfKind::ALL {
            assert_eq!(kind.hooks().is_empty(), kind.def().family != Family::Hooks);
            assert_eq!(ShelfKind::by_id(kind.def().id), Some(kind));
            assert!(kind.def().family != Family::Lights || kind.shine(0).is_some());
            assert_eq!(!kind.def().sites.is_empty(), kind.def().family == Family::Hydro);
            assert_eq!(kind.def().tank > 0.0, kind.def().family == Family::Hydro);
            assert_eq!(matches!(kind, ShelfKind::Bed(_)), kind.def().family == Family::Beds);
            for turn in 0..4 {
                let shelf = Shelf { id: 1, kind, at: Vec3::new(3.0, 1.0, 5.0), turn, tank: 0.0 };
                let (lo, hi) = shelf.hull();
                assert_eq!(turn_to(front(turn)), turn);
                for s in shelf.solids() {
                    assert!(s.lo.cmplt(s.hi).all(), "{kind:?}");
                    assert!(s.lo.cmpge(lo - 0.05).all() && s.hi.cmple(hi + 0.05).all(), "{kind:?} {turn}: {s:?} outside {lo} {hi}");
                }
                assert!(kind.pile(turn).values().all(|s| !s.is_empty()));
            }
        }
    }
}
