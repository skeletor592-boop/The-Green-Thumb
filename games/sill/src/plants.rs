//! Pots, soil and the plants. (The later twelve of them are in `plants/more.rs`.)
//! A plant is grown in code from its age: every leaf, stem and
//! flower has a birthday, so nothing pops up from one moment to the next.

mod guide;
mod more;
mod wild;

pub use guide::Chapter;

use crate::soils::Mix;
use crate::shape::{Cut, Dice, Look, Shape, Stand, hex, mix, smooth};
use glam::Vec3;
use std::{
    collections::BTreeMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
};

/// What leaves follow one another by, round a stem.
const GOLDEN: f32 = 2.399_96;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum PotKind {
    Terracotta,
    LargeTerracotta,
    White,
    Blue,
    Stone,
    Hanging,
    Seedling,
    Bowl,
    Copper,
    Sage,
    Tall,
    Barrel,
    Sunny,
    DarkHanging,
    /// No pot at all: a place in a bed of the yard, where something grows in the ground.
    Ground,
}

/// All there is to know of a kind of pot.
pub struct PotDef {
    pub name: &'static str,
    pub radius: f32,
    pub height: f32,
    colour: u32,
    look: Look,
    profile: &'static [(f32, f32)],
    saucer: bool,
    /// How fast its walls let soil dry.
    pub breathes: f32,
}

impl PotKind {
    /// All that can be bought.
    pub const ALL: [PotKind; 14] = [PotKind::Terracotta, PotKind::LargeTerracotta, PotKind::White, PotKind::Blue, PotKind::Stone, PotKind::Hanging, PotKind::Seedling, PotKind::Bowl, PotKind::Copper, PotKind::Sage, PotKind::Tall, PotKind::Barrel, PotKind::Sunny, PotKind::DarkHanging];

    /// How saves and messages write it. Never change one.
    pub fn number(self) -> u8 {
        const GROUND: u8 = 100;
        Self::ALL.iter().position(|k| *k == self).map_or(GROUND, |i| i as u8)
    }

    /// The kind with that number.
    pub fn numbered(n: u8) -> Option<Self> {
        Self::ALL.into_iter().chain([PotKind::Ground]).find(|k| k.number() == n)
    }

    pub fn def(self) -> &'static PotDef {
        match self {
            PotKind::Terracotta => &PotDef { name: "TERRACOTTA POT", radius: 0.085, height: 0.15, colour: 0xb5653f, look: Look::Terracotta, saucer: true, breathes: 1.15, profile: &[(0.0, 0.0), (0.055, 0.0), (0.058, 0.004), (0.074, 0.112), (0.084, 0.113), (0.088, 0.118), (0.089, 0.147), (0.086, 0.15), (0.08, 0.15), (0.077, 0.146), (0.07, 0.112), (0.054, 0.012), (0.0, 0.012)] },
            PotKind::LargeTerracotta => &PotDef { name: "LARGE TERRACOTTA", radius: 0.15, height: 0.27, colour: 0xae6240, look: Look::Terracotta, saucer: true, breathes: 1.15, profile: &[(0.0, 0.0), (0.098, 0.0), (0.104, 0.006), (0.134, 0.205), (0.148, 0.207), (0.154, 0.214), (0.156, 0.264), (0.151, 0.27), (0.142, 0.27), (0.138, 0.264), (0.127, 0.2), (0.096, 0.016), (0.0, 0.016)] },
            PotKind::White => &PotDef { name: "WHITE CERAMIC", radius: 0.105, height: 0.18, colour: 0xefeae0, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.07, 0.0), (0.078, 0.006), (0.096, 0.05), (0.105, 0.105), (0.104, 0.165), (0.102, 0.178), (0.097, 0.18), (0.093, 0.176), (0.093, 0.105), (0.084, 0.05), (0.066, 0.012), (0.0, 0.012)] },
            PotKind::Blue => &PotDef { name: "BLUE GLAZED", radius: 0.13, height: 0.2, colour: 0x274f78, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.068, 0.0), (0.075, 0.01), (0.072, 0.02), (0.105, 0.06), (0.125, 0.11), (0.128, 0.15), (0.122, 0.183), (0.13, 0.194), (0.128, 0.2), (0.118, 0.2), (0.112, 0.19), (0.116, 0.15), (0.112, 0.11), (0.092, 0.062), (0.06, 0.03), (0.0, 0.03)] },
            PotKind::Stone => &PotDef { name: "STONE PLANTER", radius: 0.19, height: 0.34, colour: 0x8f8c86, look: Look::Stone, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.145, 0.0), (0.152, 0.008), (0.186, 0.325), (0.184, 0.338), (0.178, 0.342), (0.166, 0.342), (0.16, 0.336), (0.13, 0.03), (0.0, 0.03)] },
            PotKind::Seedling => &PotDef { name: "SEEDLING POT", radius: 0.058, height: 0.095, colour: 0xc06d45, look: Look::Terracotta, saucer: true, breathes: 1.15, profile: &[(0.0, 0.0), (0.038, 0.0), (0.04, 0.003), (0.05, 0.068), (0.057, 0.069), (0.06, 0.073), (0.061, 0.092), (0.058, 0.095), (0.054, 0.095), (0.052, 0.092), (0.047, 0.068), (0.036, 0.009), (0.0, 0.009)] },
            // (Low and wide: what it holds dries quickly, as cactus and aloe like it.)
            PotKind::Bowl => &PotDef { name: "SUCCULENT BOWL", radius: 0.13, height: 0.095, colour: 0x9a8f80, look: Look::Stone, saucer: false, breathes: 1.35, profile: &[(0.0, 0.0), (0.07, 0.0), (0.076, 0.006), (0.11, 0.032), (0.128, 0.068), (0.13, 0.09), (0.127, 0.095), (0.12, 0.095), (0.117, 0.09), (0.115, 0.07), (0.1, 0.04), (0.066, 0.014), (0.0, 0.014)] },
            PotKind::Copper => &PotDef { name: "COPPER POT", radius: 0.1, height: 0.15, colour: 0xc77a4a, look: Look::Metal, saucer: false, breathes: 0.9, profile: &[(0.0, 0.0), (0.075, 0.0), (0.082, 0.006), (0.092, 0.05), (0.093, 0.1), (0.09, 0.138), (0.1, 0.144), (0.1, 0.15), (0.088, 0.15), (0.086, 0.138), (0.088, 0.1), (0.087, 0.05), (0.074, 0.01), (0.0, 0.01)] },
            PotKind::Sage => &PotDef { name: "SAGE GLAZED", radius: 0.11, height: 0.19, colour: 0x7f9a80, look: Look::Glaze, saucer: true, breathes: 1.0, profile: &[(0.0, 0.0), (0.072, 0.0), (0.076, 0.006), (0.082, 0.05), (0.079, 0.056), (0.086, 0.062), (0.093, 0.112), (0.09, 0.118), (0.097, 0.124), (0.106, 0.182), (0.104, 0.19), (0.097, 0.19), (0.094, 0.184), (0.084, 0.118), (0.068, 0.014), (0.0, 0.014)] },
            PotKind::Tall => &PotDef { name: "TALL PLANTER", radius: 0.14, height: 0.44, colour: 0x3e4447, look: Look::Stone, saucer: false, breathes: 0.9, profile: &[(0.0, 0.0), (0.09, 0.0), (0.096, 0.008), (0.138, 0.425), (0.137, 0.436), (0.132, 0.44), (0.122, 0.44), (0.118, 0.434), (0.08, 0.03), (0.0, 0.03)] },
            PotKind::Barrel => &PotDef { name: "HALF BARREL", radius: 0.24, height: 0.31, colour: 0x8a5a34, look: Look::Wood, saucer: false, breathes: 0.9, profile: &[(0.0, 0.0), (0.185, 0.0), (0.192, 0.006), (0.206, 0.06), (0.211, 0.062), (0.216, 0.092), (0.212, 0.095), (0.226, 0.205), (0.231, 0.207), (0.234, 0.237), (0.229, 0.24), (0.236, 0.304), (0.233, 0.31), (0.215, 0.31), (0.21, 0.304), (0.17, 0.03), (0.0, 0.03)] },
            PotKind::Sunny => &PotDef { name: "SUNNY YELLOW", radius: 0.1, height: 0.16, colour: 0xe0a92e, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.07, 0.0), (0.077, 0.006), (0.1, 0.148), (0.099, 0.157), (0.095, 0.16), (0.09, 0.16), (0.087, 0.155), (0.067, 0.012), (0.0, 0.012)] },
            PotKind::DarkHanging => &PotDef { name: "DARK HANGING POT", radius: 0.13, height: 0.13, colour: 0x2f4a48, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.05, 0.002), (0.09, 0.02), (0.118, 0.06), (0.13, 0.118), (0.13, 0.128), (0.125, 0.131), (0.119, 0.127), (0.108, 0.062), (0.08, 0.028), (0.0, 0.018)] },
            // (The earth of a bed keeps its water longer.)
            PotKind::Ground => &PotDef { name: "BED", radius: 0.15, height: 0.03, colour: 0x4a3427, look: Look::Soil, saucer: false, breathes: 0.6, profile: &[] },
            PotKind::Hanging => &PotDef { name: "HANGING POT", radius: 0.13, height: 0.13, colour: 0xcfc4b0, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.05, 0.002), (0.09, 0.02), (0.118, 0.06), (0.13, 0.118), (0.13, 0.128), (0.125, 0.131), (0.119, 0.127), (0.108, 0.062), (0.08, 0.028), (0.0, 0.018)] },
        }
    }

    /// From the foot of a hanging pot up to its hook.
    pub const ROPE: f32 = 0.66;

    /// What a new one costs, in dollars.
    pub fn price(self) -> u32 {
        match self {
            PotKind::Terracotta => 3,
            PotKind::LargeTerracotta => 7,
            PotKind::White => 5,
            PotKind::Blue => 8,
            PotKind::Stone => 12,
            PotKind::Hanging => 9,
            PotKind::Seedling => 2,
            PotKind::Bowl => 6,
            PotKind::Copper => 11,
            PotKind::Sage => 7,
            PotKind::Tall => 16,
            PotKind::Barrel => 20,
            PotKind::Sunny => 6,
            PotKind::DarkHanging => 9,
            PotKind::Ground => 0,
        }
    }

    /// Litres of soil that fill it.
    pub fn litres(self) -> f32 {
        /// It is narrower at the foot, and not filled to the rim.
        const FILLED: f32 = 0.65;
        const LITRES_IN_A_CUBIC_METRE: f32 = 1000.0;
        let d = self.def();
        PI * d.radius * d.radius * d.height * FILLED * LITRES_IN_A_CUBIC_METRE
    }

    pub fn hangs(self) -> bool {
        matches!(self, PotKind::Hanging | PotKind::DarkHanging)
    }

    /// How high the soil stands when the pot is so full, 0 to 1.
    pub fn soil_height(self, soil: f32) -> f32 {
        mix(0.13, 0.86, soil) * self.def().height
    }

    /// How wide it is inside, at a height.
    pub fn inside(self, high: f32) -> f32 {
        let d = self.def();
        // The inside is the second half of the profile, from the rim down.
        d.profile.windows(2).rev().find(|w| w[1].1 <= high && high <= w[0].1 && w[0].1 > w[1].1).map_or(d.radius * 0.88, |w| mix(w[1].0, w[0].0, (high - w[1].1) / (w[0].1 - w[1].1)))
    }
}

/// Meshes by what they are covered with.
pub type Pile = BTreeMap<Look, Shape>;

pub fn pot(kind: PotKind) -> Pile {
    const SIDES: usize = 44;
    let d = kind.def();
    let mut pile = Pile::new();
    if kind == PotKind::Ground {
        return pile;
    }
    let body = pile.entry(d.look).or_default();
    body.lathe(Vec3::ZERO, d.profile, hex(d.colour), SIDES);
    if d.saucer {
        let r = d.radius * 0.98;
        body.lathe(Vec3::ZERO, &[(0.0, 0.0), (r * 0.86, 0.0), (r, 0.022), (r * 0.97, 0.025), (r * 0.84, 0.006), (0.0, 0.006)], hex(d.colour), SIDES);
    }
    if kind.hangs() {
        let rope = pile.entry(Look::Stem).or_default();
        for i in 0..3 {
            let (s, c) = (i as f32 * TAU / 3.0).sin_cos();
            rope.tube(&[Vec3::new(c * 0.128, 0.125, s * 0.128), Vec3::new(c * 0.06, 0.36, s * 0.06), Vec3::new(0.0, 0.58, 0.0)], 6, None, |_| 0.0028, |_| hex(0x8a7a60));
        }
        pile.entry(Look::Metal).or_default().tube(&[Vec3::Y * 0.57, Vec3::Y * PotKind::ROPE], 8, None, |_| 0.003, |_| hex(0x3a3734)).lathe(Vec3::ZERO, &[(0.0, 0.652), (0.03, 0.652), (0.03, PotKind::ROPE), (0.0, PotKind::ROPE)], hex(0xf0ece4), 20);
    }
    pile
}

/// Crumbly soil in a pot; wet soil is dark.
pub fn soil(kind: PotKind, full: f32, wet: f32, mix_of: Mix, seed: u32) -> Shape {
    const RINGS: u32 = 9;
    const SPOKES: u32 = 30;
    let (high, dark) = (kind.soil_height(full), mix(1.0, 0.36, wet.clamp(0.0, 1.0)));
    let (wide, bend) = (kind.inside(high), seed as f32);
    let earth = mix_of.earth.def();
    let brown = hex(earth.colour) * dark;
    let height = |x: f32, z: f32| {
        let q = x.hypot(z) / wide;
        // In a bed it is a small heap that runs out into the earth around it.
        let high = if kind == PotKind::Ground { high * (1.0 - q * q) + 0.001 } else { high };
        high + (1.0 - q * q) * 0.006 + ((x * 190.0 + bend).sin() * (z * 170.0 + bend * 2.0).sin() + (x * 410.0).sin() * (z * 380.0 + bend).sin()) * 0.0016 * (1.0 - q * 0.4)
    };
    let mut s = Shape::default();
    s.point(Vec3::new(0.0, height(0.0, 0.0), 0.0), Vec3::Y, glam::Vec2::ZERO, Vec3::X, brown);
    for i in 1..=RINGS {
        for j in 0..SPOKES {
            const STEP: f32 = 0.003;
            let (sin, cos) = (j as f32 / SPOKES as f32 * TAU).sin_cos();
            let (x, z) = (cos * wide * i as f32 / RINGS as f32, sin * wide * i as f32 / RINGS as f32);
            let n = Vec3::new(height(x - STEP, z) - height(x + STEP, z), 2.0 * STEP, height(x, z - STEP) - height(x, z + STEP));
            s.point(Vec3::new(x, height(x, z), z), n, glam::Vec2::new(x, z), Vec3::X, brown);
        }
    }
    for j in 0..SPOKES {
        let next = (j + 1) % SPOKES;
        s.tri(0, 1 + j, 1 + next);
        for i in 0..RINGS - 1 {
            let row = 1 + i * SPOKES;
            s.quad(row + j, row + next, row + SPOKES + next, row + SPOKES + j);
        }
    }
    let mut dice = Dice::new(seed + 5);
    // Crumbs of its own, its grains, and white ones of perlite.
    const CRUMBS: u32 = 20;
    const WHITE: f32 = 190.0;
    let white = (mix_of.perlite * WHITE) as u32;
    for i in 0..CRUMBS + earth.grains + white {
        let (a, q, k) = (dice.roll() * TAU, dice.roll().sqrt() * wide * 0.9, dice.roll());
        let (x, z) = (a.cos() * q, a.sin() * q);
        s.ball(Vec3::new(x, height(x, z), z), 0.0012 + k * k * 0.0042, if i < CRUMBS { brown } else if i < CRUMBS + earth.grains { hex(earth.grain) * dark } else { hex(0xf4f2ec) * mix(1.0, dark, 0.3) }, 7, 0.7);
    }
    s
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Species {
    Basil,
    Tomato,
    Sunflower,
    Lavender,
    Monstera,
    SnakePlant,
    Aloe,
    Pothos,
    Mint,
    Lettuce,
    Carrot,
    Strawberry,
    Chili,
    Daisy,
    Tulip,
    Rose,
    Fern,
    SpiderPlant,
    Cactus,
    Lemon,
    Olive,
    Maple,
    Pine,
    Apple,
    Palm,
    Hydrangea,
    Blueberry,
    Boxwood,
    Azalea,
    Rosemary,
    Parsley,
    Chives,
    Thyme,
    Ivy,
    MorningGlory,
    Jasmine,
    CreepingJenny,
    Lemongrass,
    BlueFescue,
    FountainGrass,
    Papyrus,
    Bamboo,
    Echeveria,
    Jade,
    PricklyPear,
    StringOfPearls,
    Daffodil,
    Hyacinth,
    Amaryllis,
    Potato,
    Caladium,
}

/// What a plant wants, and what it gives.
pub struct SpeciesDef {
    /// In a save. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    /// Days from seed to full size where everything is right.
    pub days: f32,
    /// The least and the most light it likes, 0 dark to 1 full sun.
    pub light: (f32, f32),
    /// How thirsty it is; 1 is usual.
    pub drinks: f32,
    pub likes: &'static str,
    /// What can be picked, and how old the plant is again after that.
    pub harvest: Option<(&'static str, f32)>,
    /// About how tall it gets, for pointing at it.
    pub tall: f32,
    pub packet: u32,
    /// Dollars: for a packet of seed, for the grown plant, and for one harvest.
    pub seed_price: u32,
    pub sells: u32,
    pub harvest_sells: u32,
}

impl Species {
    /// (Their order goes over the wire. New ones go last.)
    pub const ALL: [Species; 51] = [
        Species::Basil, Species::Tomato, Species::Sunflower, Species::Lavender, Species::Monstera, Species::SnakePlant, Species::Aloe, Species::Pothos,
        Species::Mint, Species::Lettuce, Species::Carrot, Species::Strawberry, Species::Chili, Species::Daisy, Species::Tulip, Species::Rose,
        Species::Fern, Species::SpiderPlant, Species::Cactus, Species::Lemon,
        Species::Olive, Species::Maple, Species::Pine, Species::Apple, Species::Palm, Species::Hydrangea, Species::Blueberry, Species::Boxwood,
        Species::Azalea, Species::Rosemary, Species::Parsley, Species::Chives, Species::Thyme, Species::Ivy, Species::MorningGlory, Species::Jasmine,
        Species::CreepingJenny, Species::Lemongrass, Species::BlueFescue, Species::FountainGrass, Species::Papyrus, Species::Bamboo, Species::Echeveria, Species::Jade,
        Species::PricklyPear, Species::StringOfPearls, Species::Daffodil, Species::Hyacinth, Species::Amaryllis, Species::Potato, Species::Caladium,
    ];

    pub fn def(self) -> &'static SpeciesDef {
        match self {
            Species::Basil => &SpeciesDef { id: "basil", name: "BASIL", days: 5.0, light: (0.45, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: Some(("BASIL LEAVES", 0.55)), tall: 0.3, packet: 0x4f8a2f, seed_price: 2, sells: 14, harvest_sells: 5 },
            Species::Tomato => &SpeciesDef { id: "tomato", name: "TOMATO", days: 8.0, light: (0.6, 1.0), drinks: 1.4, likes: "FULL SUN, LOTS OF WATER", harvest: Some(("TOMATOES", 0.72)), tall: 0.8, packet: 0xc23a22, seed_price: 3, sells: 24, harvest_sells: 9 },
            Species::Sunflower => &SpeciesDef { id: "sunflower", name: "SUNFLOWER", days: 7.0, light: (0.6, 1.0), drinks: 1.3, likes: "FULL SUN, LOTS OF WATER", harvest: None, tall: 1.0, packet: 0xe2a81f, seed_price: 3, sells: 20, harvest_sells: 0 },
            Species::Lavender => &SpeciesDef { id: "lavender", name: "LAVENDER", days: 8.0, light: (0.55, 1.0), drinks: 0.65, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("LAVENDER", 0.7)), tall: 0.3, packet: 0x7a66b0, seed_price: 4, sells: 26, harvest_sells: 10 },
            Species::Monstera => &SpeciesDef { id: "monstera", name: "MONSTERA", days: 10.0, light: (0.3, 0.85), drinks: 0.85, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.5, packet: 0x2c6b3a, seed_price: 9, sells: 42, harvest_sells: 0 },
            Species::SnakePlant => &SpeciesDef { id: "snake", name: "SNAKE PLANT", days: 10.0, light: (0.12, 0.95), drinks: 0.4, likes: "ANY LIGHT, LITTLE WATER", harvest: None, tall: 0.55, packet: 0x77905a, seed_price: 7, sells: 34, harvest_sells: 0 },
            Species::Aloe => &SpeciesDef { id: "aloe", name: "ALOE", days: 9.0, light: (0.45, 1.0), drinks: 0.4, likes: "BRIGHT LIGHT, LITTLE WATER", harvest: None, tall: 0.22, packet: 0x6f9c86, seed_price: 6, sells: 30, harvest_sells: 0 },
            Species::Pothos => &SpeciesDef { id: "pothos", name: "POTHOS", days: 6.0, light: (0.2, 0.85), drinks: 0.85, likes: "LOW LIGHT WILL DO, SOME WATER", harvest: None, tall: 0.15, packet: 0x86a83a, seed_price: 4, sells: 20, harvest_sells: 0 },
            Species::Mint => &SpeciesDef { id: "mint", name: "MINT", days: 4.0, light: (0.3, 0.95), drinks: 1.3, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("MINT LEAVES", 0.5)), tall: 0.26, packet: 0x3f9a6a, seed_price: 2, sells: 12, harvest_sells: 4 },
            Species::Lettuce => &SpeciesDef { id: "lettuce", name: "LETTUCE", days: 4.0, light: (0.35, 0.95), drinks: 1.35, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("LETTUCE", 0.35)), tall: 0.18, packet: 0x8fbf3f, seed_price: 1, sells: 11, harvest_sells: 5 },
            Species::Carrot => &SpeciesDef { id: "carrot", name: "CARROT", days: 6.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("CARROTS", 0.12)), tall: 0.28, packet: 0xe07a24, seed_price: 2, sells: 18, harvest_sells: 11 },
            Species::Strawberry => &SpeciesDef { id: "strawberry", name: "STRAWBERRY", days: 7.0, light: (0.5, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: Some(("STRAWBERRIES", 0.7)), tall: 0.2, packet: 0xd8324a, seed_price: 4, sells: 25, harvest_sells: 10 },
            Species::Chili => &SpeciesDef { id: "chili", name: "CHILI PEPPER", days: 8.0, light: (0.6, 1.0), drinks: 1.1, likes: "FULL SUN, SOME WATER", harvest: Some(("CHILI PEPPERS", 0.72)), tall: 0.45, packet: 0xa81e1e, seed_price: 4, sells: 27, harvest_sells: 10 },
            Species::Daisy => &SpeciesDef { id: "daisy", name: "DAISY", days: 5.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("A BUNCH OF DAISIES", 0.62)), tall: 0.3, packet: 0xe8c84a, seed_price: 2, sells: 15, harvest_sells: 6 },
            Species::Tulip => &SpeciesDef { id: "tulip", name: "TULIP", days: 6.0, light: (0.45, 1.0), drinks: 0.95, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.38, packet: 0xd85a8a, seed_price: 4, sells: 20, harvest_sells: 0 },
            Species::Rose => &SpeciesDef { id: "rose", name: "ROSE", days: 11.0, light: (0.55, 1.0), drinks: 1.15, likes: "FULL SUN, SOME WATER", harvest: Some(("ROSES", 0.68)), tall: 0.5, packet: 0xb01e3e, seed_price: 9, sells: 46, harvest_sells: 16 },
            Species::Fern => &SpeciesDef { id: "fern", name: "FERN", days: 7.0, light: (0.18, 0.75), drinks: 1.35, likes: "LOW LIGHT WILL DO, DAMP SOIL", harvest: None, tall: 0.32, packet: 0x3f7a34, seed_price: 5, sells: 25, harvest_sells: 0 },
            Species::SpiderPlant => &SpeciesDef { id: "spider", name: "SPIDER PLANT", days: 6.0, light: (0.2, 0.9), drinks: 0.8, likes: "ANY LIGHT, SOME WATER", harvest: None, tall: 0.25, packet: 0xa6c46a, seed_price: 4, sells: 20, harvest_sells: 0 },
            Species::Cactus => &SpeciesDef { id: "cactus", name: "CACTUS", days: 12.0, light: (0.55, 1.0), drinks: 0.25, likes: "FULL SUN, HARDLY ANY WATER", harvest: None, tall: 0.2, packet: 0x5a8a5a, seed_price: 8, sells: 44, harvest_sells: 0 },
            Species::Lemon => &SpeciesDef { id: "lemon", name: "LEMON TREE", days: 14.0, light: (0.6, 1.0), drinks: 1.1, likes: "FULL SUN, SOME WATER", harvest: Some(("LEMONS", 0.74)), tall: 0.75, packet: 0xe6d23a, seed_price: 14, sells: 70, harvest_sells: 18 },
            Species::Olive => &SpeciesDef { id: "olive", name: "OLIVE TREE", days: 13.0, light: (0.6, 1.0), drinks: 0.55, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("OLIVES", 0.72)), tall: 0.75, packet: 0x7f8f5a, seed_price: 13, sells: 62, harvest_sells: 16 },
            Species::Maple => &SpeciesDef { id: "maple", name: "JAPANESE MAPLE", days: 13.0, light: (0.35, 0.9), drinks: 1.1, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.75, packet: 0xb0352a, seed_price: 14, sells: 66, harvest_sells: 0 },
            Species::Pine => &SpeciesDef { id: "pine", name: "DWARF PINE", days: 14.0, light: (0.55, 1.0), drinks: 0.7, likes: "FULL SUN, SOME WATER", harvest: None, tall: 0.65, packet: 0x2f6040, seed_price: 12, sells: 64, harvest_sells: 0 },
            Species::Apple => &SpeciesDef { id: "apple", name: "APPLE TREE", days: 13.0, light: (0.6, 1.0), drinks: 1.15, likes: "FULL SUN, SOME WATER", harvest: Some(("APPLES", 0.72)), tall: 0.78, packet: 0xc3202a, seed_price: 13, sells: 66, harvest_sells: 17 },
            Species::Palm => &SpeciesDef { id: "palm", name: "PARLOR PALM", days: 10.0, light: (0.2, 0.8), drinks: 0.95, likes: "LOW LIGHT WILL DO, SOME WATER", harvest: None, tall: 0.5, packet: 0x3a7a30, seed_price: 9, sells: 42, harvest_sells: 0 },
            Species::Hydrangea => &SpeciesDef { id: "hydrangea", name: "HYDRANGEA", days: 9.0, light: (0.35, 0.9), drinks: 1.5, likes: "MEDIUM LIGHT, LOTS OF WATER", harvest: Some(("HYDRANGEAS", 0.66)), tall: 0.42, packet: 0x7f8fd8, seed_price: 7, sells: 36, harvest_sells: 13 },
            Species::Blueberry => &SpeciesDef { id: "blueberry", name: "BLUEBERRY", days: 9.0, light: (0.55, 1.0), drinks: 1.25, likes: "FULL SUN, DAMP SOIL", harvest: Some(("BLUEBERRIES", 0.7)), tall: 0.45, packet: 0x3d4f94, seed_price: 6, sells: 34, harvest_sells: 12 },
            Species::Boxwood => &SpeciesDef { id: "boxwood", name: "BOXWOOD", days: 10.0, light: (0.3, 1.0), drinks: 0.8, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.3, packet: 0x3f7a34, seed_price: 7, sells: 38, harvest_sells: 0 },
            Species::Azalea => &SpeciesDef { id: "azalea", name: "AZALEA", days: 8.0, light: (0.3, 0.85), drinks: 1.2, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.38, packet: 0xe0488a, seed_price: 6, sells: 32, harvest_sells: 0 },
            Species::Rosemary => &SpeciesDef { id: "rosemary", name: "ROSEMARY", days: 7.0, light: (0.55, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("ROSEMARY", 0.62)), tall: 0.3, packet: 0x5f8a6a, seed_price: 3, sells: 21, harvest_sells: 8 },
            Species::Parsley => &SpeciesDef { id: "parsley", name: "PARSLEY", days: 5.0, light: (0.35, 0.95), drinks: 1.2, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("PARSLEY", 0.5)), tall: 0.22, packet: 0x4f9a34, seed_price: 2, sells: 13, harvest_sells: 5 },
            Species::Chives => &SpeciesDef { id: "chives", name: "CHIVES", days: 5.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("CHIVES", 0.45)), tall: 0.28, packet: 0xa06ac4, seed_price: 2, sells: 14, harvest_sells: 5 },
            Species::Thyme => &SpeciesDef { id: "thyme", name: "THYME", days: 6.0, light: (0.55, 1.0), drinks: 0.55, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("THYME", 0.55)), tall: 0.14, packet: 0x8a9a6c, seed_price: 3, sells: 18, harvest_sells: 7 },
            Species::Ivy => &SpeciesDef { id: "ivy", name: "IVY", days: 6.0, light: (0.15, 0.8), drinks: 0.9, likes: "LOW LIGHT WILL DO, SOME WATER", harvest: None, tall: 0.15, packet: 0x2f6a38, seed_price: 4, sells: 20, harvest_sells: 0 },
            Species::MorningGlory => &SpeciesDef { id: "glory", name: "MORNING GLORY", days: 6.0, light: (0.55, 1.0), drinks: 1.2, likes: "FULL SUN, DAMP SOIL", harvest: None, tall: 0.72, packet: 0x4a62d8, seed_price: 3, sells: 19, harvest_sells: 0 },
            Species::Jasmine => &SpeciesDef { id: "jasmine", name: "JASMINE", days: 9.0, light: (0.5, 1.0), drinks: 1.1, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("JASMINE FLOWERS", 0.68)), tall: 0.66, packet: 0xe8dfa8, seed_price: 7, sells: 37, harvest_sells: 13 },
            Species::CreepingJenny => &SpeciesDef { id: "jenny", name: "CREEPING JENNY", days: 5.0, light: (0.3, 0.95), drinks: 1.4, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.12, packet: 0xc2d84a, seed_price: 3, sells: 16, harvest_sells: 0 },
            Species::Lemongrass => &SpeciesDef { id: "lemongrass", name: "LEMONGRASS", days: 6.0, light: (0.55, 1.0), drinks: 1.25, likes: "FULL SUN, DAMP SOIL", harvest: Some(("LEMONGRASS", 0.5)), tall: 0.45, packet: 0xa8c060, seed_price: 3, sells: 19, harvest_sells: 7 },
            Species::BlueFescue => &SpeciesDef { id: "fescue", name: "BLUE FESCUE", days: 5.0, light: (0.5, 1.0), drinks: 0.6, likes: "BRIGHT LIGHT, LET IT DRY OUT", harvest: None, tall: 0.18, packet: 0x7f9fae, seed_price: 3, sells: 17, harvest_sells: 0 },
            Species::FountainGrass => &SpeciesDef { id: "fountain", name: "FOUNTAIN GRASS", days: 7.0, light: (0.55, 1.0), drinks: 0.85, likes: "FULL SUN, SOME WATER", harvest: None, tall: 0.42, packet: 0xb8788a, seed_price: 4, sells: 23, harvest_sells: 0 },
            Species::Papyrus => &SpeciesDef { id: "papyrus", name: "PAPYRUS", days: 7.0, light: (0.5, 1.0), drinks: 1.6, likes: "BRIGHT LIGHT, LOTS OF WATER", harvest: None, tall: 0.62, packet: 0x6fa040, seed_price: 5, sells: 27, harvest_sells: 0 },
            Species::Bamboo => &SpeciesDef { id: "bamboo", name: "BAMBOO", days: 9.0, light: (0.35, 0.95), drinks: 1.3, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.8, packet: 0x9ab04a, seed_price: 8, sells: 40, harvest_sells: 0 },
            Species::Echeveria => &SpeciesDef { id: "echeveria", name: "ECHEVERIA", days: 8.0, light: (0.5, 1.0), drinks: 0.35, likes: "BRIGHT LIGHT, LITTLE WATER", harvest: None, tall: 0.1, packet: 0x9dbfb4, seed_price: 5, sells: 27, harvest_sells: 0 },
            Species::Jade => &SpeciesDef { id: "jade", name: "JADE PLANT", days: 11.0, light: (0.45, 1.0), drinks: 0.35, likes: "BRIGHT LIGHT, LITTLE WATER", harvest: None, tall: 0.34, packet: 0x4f8f46, seed_price: 7, sells: 38, harvest_sells: 0 },
            Species::PricklyPear => &SpeciesDef { id: "pricklypear", name: "PRICKLY PEAR", days: 12.0, light: (0.6, 1.0), drinks: 0.25, likes: "FULL SUN, HARDLY ANY WATER", harvest: Some(("PRICKLY PEARS", 0.72)), tall: 0.35, packet: 0xc42a58, seed_price: 8, sells: 45, harvest_sells: 14 },
            Species::StringOfPearls => &SpeciesDef { id: "pearls", name: "STRING OF PEARLS", days: 8.0, light: (0.45, 0.95), drinks: 0.4, likes: "BRIGHT LIGHT, LITTLE WATER", harvest: None, tall: 0.1, packet: 0x7ab05a, seed_price: 6, sells: 31, harvest_sells: 0 },
            Species::Daffodil => &SpeciesDef { id: "daffodil", name: "DAFFODIL", days: 6.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("DAFFODILS", 0.55)), tall: 0.3, packet: 0xf6d838, seed_price: 3, sells: 18, harvest_sells: 7 },
            Species::Hyacinth => &SpeciesDef { id: "hyacinth", name: "HYACINTH", days: 6.0, light: (0.45, 1.0), drinks: 0.95, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.24, packet: 0x6a5cc8, seed_price: 4, sells: 21, harvest_sells: 0 },
            Species::Amaryllis => &SpeciesDef { id: "amaryllis", name: "AMARYLLIS", days: 8.0, light: (0.45, 1.0), drinks: 0.8, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.45, packet: 0xc81e28, seed_price: 7, sells: 35, harvest_sells: 0 },
            Species::Potato => &SpeciesDef { id: "potato", name: "POTATO", days: 7.0, light: (0.5, 1.0), drinks: 1.2, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: Some(("POTATOES", 0.12)), tall: 0.32, packet: 0xb88a50, seed_price: 2, sells: 20, harvest_sells: 13 },
            Species::Caladium => &SpeciesDef { id: "caladium", name: "CALADIUM", days: 7.0, light: (0.2, 0.75), drinks: 1.25, likes: "LOW LIGHT WILL DO, DAMP SOIL", harvest: None, tall: 0.25, packet: 0xe08a9c, seed_price: 5, sells: 26, harvest_sells: 0 },
        }
    }

    pub fn by_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.def().id == id)
    }

    /// Whether it grows over the rim and down, rather than up.
    pub fn trails(self) -> bool {
        matches!(self, Species::Pothos | Species::Ivy | Species::CreepingJenny | Species::StringOfPearls)
    }

    /// What it is doing at an age.
    pub fn stage(self, age: f32) -> &'static str {
        match (self, age) {
            (_, a) if a < 0.012 => "SEED, JUST SOWN",
            (_, a) if a < 0.05 => "SPROUTING",
            (_, a) if a < 0.15 => "SEEDLING",
            (_, a) if a < 0.5 => "YOUNG PLANT",
            (Species::Tomato | Species::Strawberry | Species::Chili | Species::Lemon | Species::Olive | Species::Apple | Species::Blueberry | Species::PricklyPear, a) if a >= 1.0 => "RIPE FRUIT",
            (Species::Tomato | Species::Strawberry | Species::Chili | Species::Lemon | Species::Olive | Species::Apple | Species::Blueberry | Species::PricklyPear, a) if a > 0.8 => "FRUIT RIPENING",
            (Species::Tomato, _) => "FLOWERING",
            (Species::Strawberry | Species::Chili | Species::Lemon | Species::Olive | Species::Apple | Species::Blueberry | Species::PricklyPear, a) if a > 0.62 => "FLOWERING",
            (Species::Lettuce | Species::Carrot | Species::Potato, a) if a >= 1.0 => "READY TO PICK",
            (Species::Tulip | Species::Rose | Species::Daisy | Species::Hydrangea | Species::Azalea | Species::MorningGlory | Species::Jasmine | Species::Chives | Species::Daffodil | Species::Hyacinth | Species::Amaryllis | Species::FountainGrass, a) if a > 0.66 && a < 1.0 => "IN BUD",
            (Species::Sunflower | Species::Lavender | Species::Tulip | Species::Rose | Species::Daisy | Species::Cactus | Species::Hydrangea | Species::Azalea | Species::MorningGlory | Species::Jasmine | Species::Chives | Species::Daffodil | Species::Hyacinth | Species::Amaryllis | Species::FountainGrass, a) if a >= 1.0 => "IN FULL BLOOM",
            (Species::Sunflower, a) if a > 0.76 => "OPENING",
            (Species::Sunflower, a) if a > 0.56 => "IN BUD",
            (Species::Lavender, a) if a > 0.64 => "FLOWERING",
            (_, a) if a >= 1.0 => "FULLY GROWN",
            _ => "GROWING WELL",
        }
    }
}

/// How a plant looks just now.
pub struct State<'a> {
    pub species: Species,
    pub age: f32,
    pub seed: u32,
    /// 0 fresh, 1 hanging limp.
    pub wilt: f32,
    /// How far it has been drawn out by too little light, 0 to 1.
    pub leggy: f32,
    pub dead: bool,
    /// The height of the soil and the rim, and the radius inside, about the foot of the pot.
    pub soil: f32,
    pub rim: f32,
    pub wide: f32,
    /// Which way most light comes from, level.
    pub toward: Vec3,
    /// How high whatever is under a point stands, for what trails over the rim.
    pub ground: &'a dyn Fn(Vec3) -> f32,
}

mod cuts {
    use super::{Cut, PI, mix};

    fn oval(t: f32) -> f32 {
        (PI * t.powf(0.78)).sin().max(0.0).powf(0.85)
    }
    fn heart(t: f32) -> f32 {
        if t < 0.12 { mix(0.35, 1.0, (t / 0.12).sqrt()) } else { (1.0 - (t - 0.12) / 0.88).max(0.0).powf(0.62) * (1.0 + 0.12 * ((t - 0.12) * 3.0).sin()) }
    }
    fn lance(t: f32) -> f32 {
        (PI * t.powf(0.6)).sin().max(0.0).powf(0.9)
    }
    fn blade(t: f32) -> f32 {
        (0.55 + t * 1.6).min(1.0) * (1.0 - t.powi(5)).max(0.0).powf(0.7)
    }
    fn petal(t: f32) -> f32 {
        (PI * (0.06 + 0.94 * t.powf(1.15)).min(1.0)).sin().max(0.0).powf(0.7)
    }
    fn toothed(t: f32) -> f32 {
        (PI * t.powf(0.72)).sin().max(0.0).powf(0.8) * (0.82 + 0.18 * (t * 38.0).cos())
    }
    /// A monstera's: a heart with slits almost to the middle.
    fn split(t: f32) -> f32 {
        let whole = if t < 0.1 { mix(0.5, 1.0, (t / 0.1).sqrt()) } else { (1.0 - (t - 0.1) / 0.9).max(0.0).sqrt() };
        whole * if t > 0.16 && t < 0.9 && (t * 7.3).fract() < 0.2 { 0.32 } else { 1.0 }
    }
    fn thorn(t: f32) -> f32 {
        1.0 - t
    }

    pub fn of(outline: fn(f32) -> f32, droop: f32, fold: f32, pieces: usize) -> Cut {
        Cut { droop, fold, pieces, ..Cut::new(outline) }
    }
    pub const OVAL: fn(f32) -> f32 = oval;
    pub const HEART: fn(f32) -> f32 = heart;
    pub const LANCE: fn(f32) -> f32 = lance;
    pub const BLADE: fn(f32) -> f32 = blade;
    pub const PETAL: fn(f32) -> f32 = petal;
    pub const TOOTHED: fn(f32) -> f32 = toothed;
    pub const SPLIT: fn(f32) -> f32 = split;
    pub const THORN: fn(f32) -> f32 = thorn;
}

/// A bending line from `o`, `yaw` round and `pitch` up.
fn curve(o: Vec3, yaw: f32, pitch: f32, long: f32, bend: f32, n: usize) -> Vec<Vec3> {
    let mut points = vec![o];
    for i in 1..=n {
        let (sin, cos) = (pitch - bend * (i as f32 / n as f32).powf(1.3)).sin_cos();
        let last = points[i - 1];
        points.push(last + Vec3::new(yaw.cos() * cos, sin, yaw.sin() * cos) * (long / n as f32));
    }
    points
}

fn along(line: &[Vec3], t: f32) -> Vec3 {
    let x = t.clamp(0.0, 1.0) * (line.len() - 1) as f32;
    let i = (x as usize).min(line.len() - 2);
    line[i].lerp(line[i + 1], x - i as f32)
}

struct Grower<'a> {
    s: &'a State<'a>,
    leaves: Shape,
    stems: Shape,
    petals: Shape,
    fruit: Shape,
    dice: Dice,
}

impl Grower<'_> {
    /// How far something is that began at an age and takes so long.
    fn since(&self, began: f32, takes: f32) -> f32 {
        smooth((self.s.age - began) / takes)
    }

    fn tint(&self, c: Vec3) -> Vec3 {
        let pale = c.lerp(hex(0xa9a63e), (self.s.leggy * 0.45 + self.s.wilt * 0.3).min(1.0));
        if self.s.dead { pale.lerp(hex(0x6b4e2c), 0.88) } else { pale }
    }

    fn flower(&self, c: Vec3) -> Vec3 {
        if self.s.dead { c.lerp(hex(0x7a5a34), 0.9) } else { c }
    }

    fn leaf(&mut self, foot: Vec3, yaw: f32, pitch: f32, long: f32, wide: f32, cut: Cut, from: Vec3, to: Vec3) {
        let (w, from, to) = (self.s.wilt, self.tint(from), self.tint(to));
        let cut = Cut { droop: cut.droop + w * 1.25, fold: cut.fold + w * 0.45, ..cut };
        self.leaves.leaf(foot, yaw, pitch - w * 0.75, long, wide, cut, |t, _| from.lerp(to, t));
    }

    fn stem(&mut self, line: &[Vec3], sides: usize, radius: impl Fn(f32) -> f32, colour: Vec3) {
        let c = self.tint(colour);
        self.stems.tube(line, sides, None, radius, |_| c);
    }

    fn at(&self, x: f32, down: f32, z: f32) -> Vec3 {
        Vec3::new(x, self.s.soil - down, z)
    }

    /// The first two leaves, which wither once there are proper ones.
    fn sprout(&mut self) {
        let (up, left) = (self.since(0.012, 0.07), 1.0 - self.since(0.3, 0.2));
        if up <= 0.0 || left <= 0.01 {
            return;
        }
        let yaw = self.dice.roll() * TAU;
        let line = curve(self.at(0.0, 0.002, 0.0), yaw, 1.45, 0.032 * up * (1.0 + self.s.leggy * 0.8), 0.15, 4);
        if self.s.age < 0.3 {
            self.stem(&line, 6, |_| 0.0014, FRESH.colour());
        }
        if up > 0.25 {
            for half in [0.0, PI] {
                self.leaf(line[4], yaw + half, 0.45, 0.02 * up * left, 0.0062 * up * left, cuts::of(cuts::OVAL, 0.3, 0.15, 5), FRESH.colour(), FRESH.colour());
            }
        }
    }

    fn basil_branch(&mut self, foot: Vec3, yaw: f32, pitch: f32, long: f32, began: f32, size: f32, pairs: usize) -> Vec<Vec3> {
        let (w, age, thin) = (self.s.wilt, self.s.age, 1.0 - self.s.leggy * 0.3);
        let line = curve(foot, yaw, pitch - w * 0.5, long, 0.12 + w * 0.6, 8);
        self.stem(&line, 7, |t| (0.0034 - 0.0019 * t) * size * (0.4 + 0.6 * age), STEM.colour().lerp(hex(0x7a6a46), age * 0.35));
        for i in 1..=pairs {
            let t = i as f32 / pairs as f32;
            let grown = self.since(began + t * 0.5, 0.3);
            if grown < 0.02 {
                continue;
            }
            for half in [0.0, PI] {
                let turn = yaw + i as f32 * FRAC_PI_2 + half;
                let top = if i == pairs { 0.62 } else { 1.0 };
                let l = (0.05 + 0.036 * (t * 2.6).sin()) * grown * size * top * (0.85 + self.dice.roll() * 0.3) * thin;
                let stalk = curve(along(&line, t), turn, 0.7, 0.012 * grown * size, 0.1, 3);
                self.stem(&stalk, 5, |_| 0.0009, FRESH.colour());
                let (turn, pitch) = (turn + (self.dice.roll() - 0.5) * 0.35, if i == pairs { 0.92 } else { 0.42 });
                self.leaf(stalk[3], turn, pitch, l, l * 0.37, Cut { wave: 0.07, ..cuts::of(cuts::OVAL, 0.85, 0.32, 8) }, MID.colour().lerp(FRESH.colour(), 0.3 + 0.5 * t), MID.colour());
            }
        }
        line
    }

    fn basil(&mut self) {
        let long = 0.27 * self.tall() * self.since(0.06, 0.9) + 0.012 * self.since(0.02, 0.1) + 0.002;
        let turn = self.dice.roll() * TAU;
        let main = self.basil_branch(self.at(0.0, 0.004, 0.0), turn, 1.52, long, 0.05, 1.0, 7);
        for i in 1..6 {
            let k = i as f32;
            let grown = self.since(0.26 + k * 0.06, 0.5);
            if grown > 0.03 {
                for half in [0.0, PI] {
                    self.basil_branch(along(&main, k / 7.0), k * FRAC_PI_2 + half + 0.3, 0.95, long * 0.66 * grown * (1.0 - k * 0.09), 0.36 + k * 0.05, 0.82, 4);
                }
            }
        }
    }

    fn tall(&self) -> f32 {
        1.0 + self.s.leggy * 0.45
    }

    fn tomato(&mut self) {
        let (w, age, thin, seed) = (self.s.wilt, self.s.age, 1.0 - self.s.leggy * 0.3, self.s.seed as f32);
        let long = 0.82 * self.tall() * self.since(0.05, 0.85) + 0.01 * self.since(0.012, 0.05) + 0.002;
        let turn = self.dice.roll() * TAU;
        let line = curve(self.at(0.0, 0.005, 0.0), turn, 1.54 - w * 0.12, long, 0.1, 14);
        self.stem(&line, 8, |t| (0.0062 - 0.0036 * t) * (0.3 + 0.7 * age), hex(0x6f9145));
        if age > 0.3 {
            // Somebody has given it a cane to lean on.
            let up = self.since(0.3, 0.1);
            self.stems.tube(&[self.at(0.018, 0.03, 0.012), self.at(0.022, -0.88 * up, 0.012)], 8, None, |_| 0.0045, |_| hex(0xb99a5e));
        }
        for i in 1..=11 {
            let t = i as f32 / 11.0;
            let grown = self.since(0.04 + t * 0.55, 0.28);
            if grown < 0.03 {
                continue;
            }
            let (yaw, l) = (i as f32 * GOLDEN + seed, (0.13 + 0.1 * (t * 2.7).sin()) * grown * (0.85 + self.dice.roll() * 0.3));
            let stalk = curve(along(&line, (t * 0.98).max(0.06)), yaw, 0.75 - w * 0.7, l, 1.0 + w * 0.7, 8);
            self.stem(&stalk, 6, |u| 0.0021 * (1.0 - u * 0.6) * grown, STEM.colour());
            let cut = Cut { wave: 0.12, ..cuts::of(cuts::TOOTHED, 0.7, 0.3, 12) };
            for j in 0..3 {
                let k = j as f32;
                let u = 0.3 + k * 0.21;
                for side in [-1.0, 1.0] {
                    self.leaf(along(&stalk, u), yaw + side * (1.15 - k * 0.12), 0.15 - u * 0.5, l * (0.46 - 0.05 * k) * thin, l * 0.135, cut, MID.colour(), DEEP.colour());
                }
            }
            self.leaf(along(&stalk, 0.93), yaw, -0.35, l * 0.52 * thin, l * 0.17, cut, MID.colour(), DEEP.colour());
        }
        for k in 0..4 {
            let q = k as f32;
            let grown = self.since(0.5 + q * 0.07, 0.1);
            if grown < 0.02 {
                continue;
            }
            let yaw = q * 2.1 + seed + 1.0;
            let truss = curve(along(&line, 0.36 + q * 0.16), yaw, 0.35, 0.085 * grown, 1.4, 7);
            self.stem(&truss, 6, |_| 0.0015, STEM.colour());
            for j in 0..4 {
                let (n, side) = (j as f32, if j % 2 == 0 { -1.0 } else { 1.0 });
                let foot = along(&truss, 0.45 + n * 0.18);
                let end = foot + Vec3::new(-yaw.sin() * side * 0.013, -0.012, yaw.cos() * side * 0.013);
                self.stem(&[foot, foot.lerp(end, 0.6), end], 5, |_| 0.001, STEM.colour());
                let (swollen, ripe) = (self.since(0.66 + q * 0.05 + n * 0.02, 0.2), self.since(0.82 + q * 0.03 + n * 0.012, 0.13));
                if swollen < 0.12 {
                    let yellow = self.flower(hex(0xf0cf2c));
                    for m in 0..5 {
                        self.petals.leaf(end, m as f32 * TAU / 5.0, 0.5, 0.011 * grown, 0.0032, cuts::of(cuts::PETAL, 1.0, 0.25, 4), |_, _| yellow);
                    }
                } else {
                    let r = 0.0045 + 0.0165 * swollen;
                    let c = self.flower(hex(0x86a642).lerp(hex(0xc92a12), ripe));
                    self.fruit.ball(end - Vec3::Y * r * 0.9, r, c, 16, 0.88);
                    for m in 0..5 {
                        self.leaf(end - Vec3::Y * r * 0.08, m as f32 * TAU / 5.0 + n, 0.1, r * 0.85, r * 0.16, cuts::of(cuts::LANCE, 0.5, 0.25, 4), MID.colour(), MID.colour());
                    }
                }
            }
        }
    }

    fn sunflower(&mut self) {
        let (w, thin, seed) = (self.s.wilt, 1.0 - self.s.leggy * 0.3, self.s.seed as f32);
        let toward = self.s.toward;
        let long = 1.02 * self.tall() * self.since(0.05, 0.72) + 0.012 * self.since(0.012, 0.05) + 0.002;
        let line = curve(self.at(0.0, 0.006, 0.0), toward.z.atan2(toward.x), 1.56 - w * 0.15, long, 0.1 + 0.32 * self.since(0.72, 0.25) + w * 0.7, 16);
        let stout = 0.22 + 0.78 * self.since(0.05, 0.8);
        self.stem(&line, 10, |t| (0.0085 - 0.0035 * t) * stout, hex(0x7c9a4e));
        for i in 1..=11 {
            let t = i as f32 / 11.0;
            let grown = self.since(0.04 + t * 0.48, 0.26);
            if grown < 0.03 {
                continue;
            }
            let (yaw, l) = (i as f32 * GOLDEN + seed, (0.085 + 0.105 * (0.35 + t * 2.35).sin()) * grown * (0.9 + self.dice.roll() * 0.2));
            let stalk = curve(along(&line, 0.05 + t * 0.84), yaw, 0.8 - w * 0.5, l * 0.5, 0.5, 5);
            self.stem(&stalk, 6, |_| 0.0026 * grown, STEM.colour());
            self.leaf(stalk[5], yaw, 0.28, l * thin, l * 0.38, Cut { wave: 0.05, ..cuts::of(cuts::HEART, 0.9, 0.16, 12) }, MID.colour(), MID.colour());
        }
        let (bud, open) = (self.since(0.55, 0.2), self.since(0.74, 0.2));
        if bud < 0.02 {
            return;
        }
        let top = line[line.len() - 1];
        let up = (top - line[line.len() - 2]).normalize_or(Vec3::Y);
        let head = Stand::along(top, up * (1.0 - open * 0.55) + toward * (open * 0.95) - Vec3::Y * (w * 0.8));
        for s in [&mut self.stems, &mut self.leaves, &mut self.petals] {
            s.stand = head;
        }
        let r = 0.012 + 0.021 * bud + 0.017 * open;
        let (green, dark, gold) = (self.flower(MID.colour()), self.flower(hex(0x4b2f14)), self.flower(hex(0xb77c1c)));
        self.stems.lathe(Vec3::ZERO, &[(0.0, -0.012), (r * 0.6, -0.01), (r, 0.002), (r * 0.98, 0.008), (r * 0.6, 0.013), (0.0, 0.012)], green, 28);
        for k in 0..22 {
            let a = k as f32 * TAU / 22.0;
            self.leaves.leaf(Vec3::new(a.cos(), 0.0, a.sin()) * r * 0.8, a, mix(1.35, -0.1, open) + (k % 2) as f32 * 0.2, r * 1.15, r * 0.24, cuts::of(cuts::LANCE, -0.4, 0.25, 4), |_, _| green);
        }
        for k in 0..190 {
            let q = (k as f32 / 190.0).sqrt();
            let at = Vec3::new((k as f32 * GOLDEN).cos() * q, 0.0, (k as f32 * GOLDEN).sin() * q) * r * 0.97;
            let high = 0.0135 + 0.0035 * (q * 2.8).sin() * if q > 0.5 { 1.0 } else { 0.6 };
            self.petals.block(at + Vec3::new(-0.0011, 0.008, -0.0011), at + Vec3::new(0.0011, high, 0.0011), dark.lerp(gold, smooth((q - 0.45) * 2.2)), 0.0, false);
        }
        if open > 0.02 {
            let (deep, light) = (self.flower(hex(0xeb9a08)), self.flower(hex(0xf8c21c)));
            for k in 0..42 {
                let ring = (k / 21) as f32;
                let a = (k % 21) as f32 * TAU / 21.0 + ring * 0.15 + (self.dice.roll() - 0.5) * 0.1;
                let pitch = mix(1.5, 0.1 + ring * 0.24, open) + (self.dice.roll() - 0.5) * 0.2 - w * 0.4;
                let (long, droop) = (0.062 * open * (0.86 + self.dice.roll() * 0.24), self.dice.roll() * 0.5 - 0.1 + w);
                self.petals.leaf(Vec3::new(a.cos() * r * 0.93, 0.004 + ring * 0.002, a.sin() * r * 0.93), a, pitch, long, 0.0105, cuts::of(cuts::PETAL, droop, 0.35, 7), |t, _| deep.lerp(light, t));
            }
        }
        for s in [&mut self.stems, &mut self.leaves, &mut self.petals] {
            s.stand = Stand::HERE;
        }
    }

    fn lavender(&mut self) {
        const STEMS: usize = 48;
        let (w, thin, seed, tall) = (self.s.wilt, 1.0 - self.s.leggy * 0.3, self.s.seed as f32, self.tall());
        for i in 0..STEMS {
            let k = i as f32 / STEMS as f32;
            let grown = self.since(0.05 + k * 0.42, 0.5);
            let (a, b) = (self.dice.roll(), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let (yaw, out) = (i as f32 * GOLDEN + seed, k.sqrt());
            let foot = self.at(yaw.cos() * out * 0.034, 0.003, yaw.sin() * out * 0.034);
            let line = curve(foot, yaw, 1.53 - out * 0.62 - w * 0.3, (0.22 + 0.09 * a) * grown * tall * (1.0 - 0.2 * out), 0.1 + w * 0.8 + b * 0.12, 7);
            self.stem(&line, 5, |_| 0.0012, hex(0x8c9c74));
            for j in 0..6 {
                let n = j as f32;
                let (t, big) = (0.1 + n * 0.105, self.since(0.06 + k * 0.4 + n * 0.03, 0.3));
                if big > 0.05 {
                    for half in [0.0, PI] {
                        self.leaf(along(&line, t), yaw + n * FRAC_PI_2 + half, 0.95, 0.052 * big * (1.0 - t * 0.35) * thin, 0.0026, cuts::of(cuts::LANCE, 0.5, 0.4, 5), hex(0x83996f), hex(0x92a884));
                    }
                }
            }
            let bloom = self.since(0.62 + (i % 6) as f32 * 0.035, 0.18);
            if bloom > 0.03 && i % 5 != 4 {
                for j in 0..8 {
                    let n = j as f32;
                    let shade = hex(0x7b62c0).lerp(hex(0x5a3f9c), self.dice.roll());
                    let (at, c) = (along(&line, 0.72 + n * 0.04), self.flower(shade));
                    for m in 0..5 {
                        let x = m as f32 * TAU / 5.0 + n * 0.6;
                        self.petals.leaf(at + Vec3::new(x.cos(), 0.0, x.sin()) * 0.0012, x, 0.85, 0.0105 * bloom * (1.0 - n * 0.05), 0.0032 * bloom, cuts::of(cuts::PETAL, 0.4, 0.4, 2), |_, _| c);
                    }
                }
            }
        }
    }

    fn monstera(&mut self) {
        let (w, thin, seed, tall) = (self.s.wilt, 1.0 - self.s.leggy * 0.3, self.s.seed as f32, self.tall());
        for i in 0..10 {
            let k = i as f32;
            let grown = self.since(0.05 + k * 0.082, 0.24);
            if grown < 0.02 {
                continue;
            }
            // Later leaves are larger, and only those are split.
            let (size, yaw) = (0.42 + 0.58 * k / 9.0, k * GOLDEN + seed);
            let foot = self.at(yaw.cos() * 0.012, 0.004, yaw.sin() * 0.012);
            let stalk = curve(foot, yaw, 1.32 - (1.0 - k / 10.0) * 0.32 - w * 0.3, (0.13 + 0.33 * size) * grown * tall, 0.42 + w * 0.7, 9);
            self.stem(&stalk, 8, |t| 0.0042 * size * (1.0 - 0.4 * t) * (0.4 + 0.6 * grown), hex(0x567f3b));
            let (l, old) = ((0.07 + 0.2 * size) * smooth(grown * 1.15 - 0.1) * thin, smooth(grown * 1.6 - 0.6));
            let (turn, pitch, roll) = (yaw + (self.dice.roll() - 0.5) * 0.5, (self.dice.roll() - 0.5) * 0.3 - 0.12, (self.dice.roll() - 0.5) * 0.35);
            let (outline, wide, pieces) = if i >= 3 { (cuts::SPLIT, 0.47, 44) } else { (cuts::HEART, 0.4, 12) };
            self.leaf(stalk[9], turn, pitch, l, l * wide, Cut { sweep: 0.13, roll, ..cuts::of(outline, 0.85, 0.13, pieces) }, hex(0x7dac45).lerp(hex(0x1f5a2b), old), hex(0x86b34b).lerp(hex(0x276531), old));
        }
    }

    fn snake_plant(&mut self) {
        let (w, seed) = (self.s.wilt, self.s.seed as f32);
        for i in 0..11 {
            let k = i as f32;
            let grown = self.since(0.015 + k * 0.075, 0.32);
            let r = [0; 5].map(|_| self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let (yaw, out) = (k * GOLDEN + seed, 0.008 + 0.028 * (k / 11.0).sqrt());
            let (dark, light, edge) = (self.tint(hex(0x274a30)), self.tint(hex(0x8aa27a)), self.tint(hex(0xc9bf62)));
            let cut = Cut { roll: (r[4] - 0.5) * 1.2, ..cuts::of(cuts::BLADE, 0.1 + r[3] * 0.12 + w * 0.4, 0.34, 26) };
            let foot = self.at(yaw.cos() * out, 0.004, yaw.sin() * out);
            self.stems.leaf(foot, yaw, 1.5 - 0.09 * r[1] - w * 0.12, (0.32 + 0.36 * r[0]) * grown * (1.0 - 0.03 * k), 0.027 + 0.008 * r[2], cut, |t, s| {
                if s.abs() > 0.9 { edge } else { dark.lerp(light, smooth((t * 46.0 + s * 2.0 + (t * 19.0 + k).sin() * 1.6).sin() * 0.7 + 0.35) * 0.75) }
            });
        }
    }

    fn aloe(&mut self) {
        let (w, seed) = (self.s.wilt, self.s.seed as f32);
        for i in 0..17 {
            let k = i as f32;
            let grown = self.since(0.015 + k * 0.05, 0.34);
            let r = self.dice.roll();
            if grown < 0.02 {
                continue;
            }
            // The oldest are outermost, and lie lowest.
            let (old, yaw) = (1.0 - k / 17.0, k * GOLDEN + seed);
            let line = curve(self.at(yaw.cos() * 0.007, 0.003, yaw.sin() * 0.007), yaw, 1.42 - old * 0.92 - w * 0.35, (0.16 + 0.095 * old) * grown * (0.9 + r * 0.2), w * 0.6 - 0.28, 9);
            let thick = move |t: f32| 0.0185 * (0.55 + 0.45 * old) * grown.sqrt() * (1.0 - t).max(0.0).powf(0.75);
            let (from, to) = (self.tint(hex(0x6d9a80)), self.tint(hex(0x8db592).lerp(hex(0xb07c5a), 0.25 * (1.0 - self.s.leggy))));
            self.fruit.tube(&line, 10, Some(0.62), |t| thick(t) * (1.0 - w * 0.35) + 0.0003, |t| from.lerp(to, t * t));
            if grown > 0.4 {
                let c = self.tint(hex(0xe3dcb4));
                for j in 1..9 {
                    let t = j as f32 / 10.0;
                    for side in [-1.0, 1.0] {
                        let at = along(&line, t) + Vec3::new(-yaw.sin(), 0.0, yaw.cos()) * (side * thick(t) * 0.95);
                        self.stems.leaf(at, yaw + side * 1.2, 0.3, 0.0036, 0.0007, cuts::of(cuts::THORN, 0.0, 0.0, 1), |_, _| c);
                    }
                }
            }
        }
    }

    /// One vine, by its number: from the middle to the rim, over it and down until something is in the
    /// way. Gives it, and how long it is; `reach` metres at most.
    fn vine(&mut self, v: usize, reach: f32) -> Option<(Vec<Vec3>, f32)> {
        const STEP: f32 = 0.024;
        /// Clear of whatever it lies on.
        const CLEAR: f32 = 0.007;
        let (w, seed, tall, rim, wide) = (self.s.wilt, self.s.seed as f32, self.tall(), self.s.rim, self.s.wide);
        let k = v as f32;
        let grown = self.since(0.05 + k * 0.05, 0.9 - k * 0.05);
        let reach = reach * (0.64 + 0.36 * self.dice.roll());
        if grown < 0.01 {
            return None;
        }
        let long = reach * tall * grown;
        let n = ((long / STEP).ceil() as usize).max(2);
        let step = long / n as f32;
        let (mut yaw, mut pitch) = (k * GOLDEN + seed, 1.25 - w * 0.3);
        let mut line = vec![self.at(yaw.cos() * 0.012, 0.003, yaw.sin() * 0.012)];
        for i in 1..=n {
            let last = line[i - 1];
            let out = last.x.hypot(last.z);
            pitch = if out < wide * 0.98 { mix(pitch, 0.2, 0.3) } else { mix(pitch, -1.46, 0.34) };
            yaw += (i as f32 * 0.7 + k).sin() * 0.09;
            let level = Vec3::new(yaw.cos(), 0.0, yaw.sin());
            let mut next = last + (level * pitch.cos() + Vec3::Y * pitch.sin()) * step;
            if out < wide * 1.12 {
                next.y = next.y.max(rim + CLEAR);
            }
            let floor = (self.s.ground)(last) + CLEAR;
            if next.y < floor {
                next = last + level * step;
                next.y = floor;
            }
            line.push(next);
        }
        Some((line, long))
    }

    /// Something every `apart` steps of a vine: where, which way out, how steep, and how old it is
    /// there, 0 to 1.
    fn along_vine(&mut self, line: &[Vec3], long: f32, apart: f32, mut put: impl FnMut(&mut Self, Vec3, f32, f32, f32)) {
        let n = line.len() - 1;
        let mut at = 1.0;
        while at < n as f32 {
            let i = at as usize;
            at += apart;
            let old = ((long * (1.0 - i as f32 / n as f32)) / 0.16).clamp(0.0, 1.0);
            if old < 0.03 {
                continue;
            }
            let way = line[(i + 1).min(n)] - line[i];
            let turn = way.z.atan2(way.x) + if i.is_multiple_of(2) { -1.1 } else { 1.1 } * (0.7 + self.dice.roll() * 0.5);
            let pitch = if line[i].y < self.s.rim { -0.45 } else { -0.1 };
            put(self, line[i], turn, pitch, old);
        }
    }

    /// Vines with large leaves, marked with cream.
    fn pothos(&mut self) {
        let (w, thin, rim) = (self.s.wilt, 1.0 - self.s.leggy * 0.3, self.s.rim);
        for v in 0..6 {
            let Some((line, long)) = self.vine(v, 0.97) else { continue };
            let n = line.len() - 1;
            self.stem(&line, 6, |t| 0.0021 - 0.0009 * t, hex(0x7e9b48));
            let mut at = 1.0;
            while at < n as f32 {
                let i = at as usize;
                at += 1.7;
                let old = ((long * (1.0 - i as f32 / n as f32)) / 0.16).clamp(0.0, 1.0);
                let l = (0.07 + 0.024 * self.dice.roll()) * old.powf(0.6) * thin;
                if l < 0.006 {
                    continue;
                }
                let way = line[(i + 1).min(n)] - line[i];
                let turn = way.z.atan2(way.x) + if i.is_multiple_of(2) { -1.1 } else { 1.1 } * (0.7 + self.dice.roll() * 0.5);
                let stalk = curve(line[i], turn, 0.75, 0.026 * old, 0.6, 4);
                self.stem(&stalk, 5, |_| 0.0011, STEM.colour());
                let (green, cream) = (self.tint(hex(0x8dbb42).lerp(hex(0x3f7a2e), smooth(old))), self.tint(hex(0xd9d98a)));
                let marks = self.dice.roll() * 9.0;
                let cut = Cut { sweep: -0.05, ..cuts::of(cuts::HEART, 0.75 + w * 1.25, 0.2 + w * 0.45, 9) };
                let pitch = if line[i].y < rim { -0.45 } else { -0.1 } - w * 0.75;
                self.leaves.leaf(stalk[4], turn, pitch, l, l * 0.4, cut, |t, s| green.lerp(cream, smooth(((t * 8.0 + marks).sin() * (s * 4.0 + marks * 2.0).sin() - 0.45) * 3.0) * 0.55));
            }
        }
    }
}

/// The greens most plants share.
#[derive(Clone, Copy)]
struct Green(u32);
const FRESH: Green = Green(0x6fa53a);
const MID: Green = Green(0x4c8a2c);
const DEEP: Green = Green(0x2a5f2b);
const STEM: Green = Green(0x7d9a4a);

impl Green {
    fn colour(self) -> Vec3 {
        hex(self.0)
    }
}

/// One that is grown and well, in the usual pot, as pictures show it.
pub fn sample(species: Species) -> Pile {
    let kind = PotKind::Terracotta;
    let high = kind.soil_height(1.0);
    let ground = |_: Vec3| -1.0;
    plant(&State { species, age: 1.0, seed: 5, wilt: 0.0, leggy: 0.0, dead: false, soil: high, rim: kind.def().height, wide: kind.inside(high), toward: Vec3::Z, ground: &ground })
}

/// The plant about the foot of its pot.
pub fn plant(s: &State) -> Pile {
    let mut g = Grower { s, leaves: Shape::default(), stems: Shape::default(), petals: Shape::default(), fruit: Shape::default(), dice: Dice::new(s.seed.wrapping_mul(7919).wrapping_add(13)) };
    if !matches!(s.species, Species::SnakePlant | Species::Aloe | Species::Cactus | Species::Echeveria | Species::PricklyPear) && !matches!(s.species.entry().chapter, Chapter::Bulbs | Chapter::Grasses) {
        g.sprout();
    }
    match s.species {
        Species::Basil => g.basil(),
        Species::Tomato => g.tomato(),
        Species::Sunflower => g.sunflower(),
        Species::Lavender => g.lavender(),
        Species::Monstera => g.monstera(),
        Species::SnakePlant => g.snake_plant(),
        Species::Aloe => g.aloe(),
        Species::Pothos => g.pothos(),
        Species::Mint => g.mint(),
        Species::Lettuce => g.lettuce(),
        Species::Carrot => g.carrot(),
        Species::Strawberry => g.strawberry(),
        Species::Chili => g.chili(),
        Species::Daisy => g.daisy(),
        Species::Tulip => g.tulip(),
        Species::Rose => g.rose(),
        Species::Fern => g.fern(),
        Species::SpiderPlant => g.spider_plant(),
        Species::Cactus => g.cactus(),
        Species::Lemon => g.lemon(),
        Species::Olive => g.olive(),
        Species::Maple => g.maple(),
        Species::Pine => g.pine(),
        Species::Apple => g.apple(),
        Species::Palm => g.palm(),
        Species::Hydrangea => g.hydrangea(),
        Species::Blueberry => g.blueberry(),
        Species::Boxwood => g.boxwood(),
        Species::Azalea => g.azalea(),
        Species::Rosemary => g.rosemary(),
        Species::Parsley => g.parsley(),
        Species::Chives => g.chives(),
        Species::Thyme => g.thyme(),
        Species::Ivy => g.ivy(),
        Species::MorningGlory => g.morning_glory(),
        Species::Jasmine => g.jasmine(),
        Species::CreepingJenny => g.creeping_jenny(),
        Species::Lemongrass => g.lemongrass(),
        Species::BlueFescue => g.blue_fescue(),
        Species::FountainGrass => g.fountain_grass(),
        Species::Papyrus => g.papyrus(),
        Species::Bamboo => g.bamboo(),
        Species::Echeveria => g.echeveria(),
        Species::Jade => g.jade(),
        Species::PricklyPear => g.prickly_pear(),
        Species::StringOfPearls => g.string_of_pearls(),
        Species::Daffodil => g.daffodil(),
        Species::Hyacinth => g.hyacinth(),
        Species::Amaryllis => g.amaryllis(),
        Species::Potato => g.potato(),
        Species::Caladium => g.caladium(),
    }
    // Everything leans to the light; fat leaves hardly.
    let give = match s.species {
        trailing if trailing.trails() => 0.0,
        // What winds up a cane stays at it.
        Species::MorningGlory | Species::Jasmine => 0.0,
        Species::Echeveria | Species::PricklyPear | Species::Jade | Species::Boxwood | Species::Bamboo | Species::Pine => 0.05,
        Species::SnakePlant | Species::Aloe | Species::Cactus | Species::Carrot | Species::Lettuce => 0.05,
        _ => 0.2,
    } * (0.4 + s.leggy * 1.4) * g.since(0.03, 0.4);
    let mut pile = Pile::new();
    for (look, mut shape) in [(Look::Leaf, g.leaves), (Look::Stem, g.stems), (Look::Petal, g.petals), (Look::Fruit, g.fruit)] {
        for p in &mut shape.pos {
            let up = (p[1] - s.soil).max(0.0);
            let lean = give * up * up / (up + 0.25);
            p[0] += s.toward.x * lean;
            p[2] += s.toward.z * lean;
        }
        if !shape.is_empty() {
            pile.insert(look, shape);
        }
    }
    pile
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(species: Species, age: f32) -> State<'static> {
        State { species, age, seed: 5, wilt: 0.0, leggy: 0.0, dead: false, soil: 0.13, rim: 0.15, wide: 0.08, toward: Vec3::X, ground: &|_| 0.0 }
    }

    #[test]
    fn every_plant_is_sound_at_every_age() {
        for species in Species::ALL {
            for i in 0..=40 {
                for (wilt, leggy, dead) in [(0.0, 0.0, false), (1.0, 1.0, true)] {
                    for (look, s) in plant(&State { wilt, leggy, dead, ..state(species, i as f32 / 40.0) }) {
                        assert!(s.pos.iter().flatten().all(|x| x.is_finite() && x.abs() < 2.5), "{species:?} {look:?} at {i}");
                        assert!(s.nor.iter().all(|n| (Vec3::from_array(*n).length() - 1.0).abs() < 0.01));
                        assert!(s.tan.iter().zip(&s.nor).all(|(t, n)| Vec3::new(t[0], t[1], t[2]).dot(Vec3::from_array(*n)).abs() < 0.01));
                        assert!(s.idx.iter().all(|i| (*i as usize) < s.pos.len()));
                    }
                }
            }
        }
    }

    #[test]
    fn they_begin_as_nothing_and_get_taller() {
        for species in Species::ALL {
            let seed = plant(&state(species, 0.0));
            assert!(seed.values().flat_map(|s| &s.pos).all(|p| p[1] < 0.13), "{species:?} shows before it has sprouted");
            // (A vine goes sideways instead.)
            let size = |age| plant(&state(species, age)).values().flat_map(|s| &s.pos).map(|p| if species.trails() { p[0].hypot(p[2]) } else { p[1] - 0.13 }).fold(0.0, f32::max);
            assert!(size(0.15) > 0.005 && size(0.5) > size(0.15) && size(1.0) >= size(0.5), "{species:?}: {} {} {}", size(0.15), size(0.5), size(1.0));
        }
    }

    #[test]
    fn soil_stays_in_its_pot() {
        for kind in PotKind::ALL {
            for full in [0.05, 0.5, 1.0] {
                let s = soil(kind, full, 0.5, Mix::default(), 3);
                assert!(s.pos.iter().all(|p| p[0].hypot(p[2]) <= kind.def().radius && p[1] < kind.def().height));
            }
            assert!(pot(kind).values().all(|s| !s.is_empty()));
        }
    }
}
