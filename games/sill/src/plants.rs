//! Pots, soil and the plants. (The later ones are in `plants/more.rs`, `plants/wild.rs`,
//! `plants/exotic.rs` and `plants/varied.rs`.)
//! A plant is grown in code from its age: every leaf, stem and
//! flower has a birthday, so nothing pops up from one moment to the next.

mod exotic;
mod guide;
mod more;
mod newer;
mod varied;
mod wall;
mod wild;

pub use guide::Chapter;
pub use wall::Support;

use crate::soils::Mix;
use crate::shape::{Cut, Dice, Look, Shape, Stand, hex, mix, smooth};
use glam::{Quat, Vec3};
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
    Coral,
    Mint,
    Rose,
    Lilac,
    Emerald,
    Midnight,
    Cream,
    Turquoise,
    Lacquer,
    WideBowl,
    Zinc,
    Giant,
    CoralHanging,
    SnowHanging,
    SkyHanging,
    /// On a plate of its own, on a wall.
    WallTerracotta,
    WallWhite,
    WallSlate,
    WallSky,
    WallCopper,
    BigHanging,
    /// A glass of water for cuttings to get roots in.
    RootingJar,
    /// A jar with clean jelly in it, in which one piece becomes several plants.
    CultureJar,
    /// No pot at all: a place in a bed of the yard, where something grows in the ground.
    Ground,
    /// A tree that was planted out of its pot, with a ring of bare earth around it.
    Tree,
    /// A net cup in a hydroponic system: no soil, and its roots hang in water.
    Cup,
    /// A plant that was dug up, with the soil around its roots. It is only carried.
    Ball,
}

/// What roots are in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Medium {
    Soil,
    Water,
    Gel,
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
    pub const ALL: [PotKind; 37] = [PotKind::Terracotta, PotKind::LargeTerracotta, PotKind::White, PotKind::Blue, PotKind::Stone, PotKind::Hanging, PotKind::Seedling, PotKind::Bowl, PotKind::Copper, PotKind::Sage, PotKind::Tall, PotKind::Barrel, PotKind::Sunny, PotKind::DarkHanging,
        PotKind::Coral, PotKind::Mint, PotKind::Rose, PotKind::Lilac, PotKind::Emerald, PotKind::Midnight, PotKind::Cream, PotKind::Turquoise, PotKind::Lacquer, PotKind::WideBowl, PotKind::Zinc, PotKind::Giant, PotKind::CoralHanging, PotKind::SnowHanging, PotKind::SkyHanging,
        PotKind::WallTerracotta, PotKind::WallWhite, PotKind::WallSlate, PotKind::WallSky, PotKind::WallCopper, PotKind::BigHanging,
        PotKind::RootingJar, PotKind::CultureJar,
    ];
    /// Places that something grows in without a pot. They are neither bought nor carried.
    pub const ROOTED: [PotKind; 4] = [PotKind::Ground, PotKind::Tree, PotKind::Cup, PotKind::Ball];

    /// How saves and messages write it. Never change one.
    pub fn number(self) -> u8 {
        const ROOTED: u8 = 100;
        let at = |all: &[Self]| all.iter().position(|k| *k == self).map(|i| i as u8);
        at(&Self::ALL).or_else(|| at(&Self::ROOTED).map(|i| ROOTED + i)).unwrap_or(0)
    }

    /// The kind with that number.
    pub fn numbered(n: u8) -> Option<Self> {
        Self::ALL.into_iter().chain(Self::ROOTED).find(|k| k.number() == n)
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
            PotKind::Coral => &PotDef { name: "CORAL THUMB POT", radius: 0.05, height: 0.075, colour: 0xe8705a, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.0310, 0.0), (0.0330, 0.0015), (0.0470, 0.0712), (0.0470, 0.0739), (0.0455, 0.0750), (0.0430, 0.0750), (0.0415, 0.0731), (0.0300, 0.0053), (0.0, 0.0053)] },
            PotKind::Mint => &PotDef { name: "MINT CUP", radius: 0.075, height: 0.12, colour: 0x9fd4b8, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.0698, 0.0), (0.0727, 0.0024), (0.0750, 0.0072), (0.0750, 0.1152), (0.0739, 0.1188), (0.0720, 0.1200), (0.0675, 0.1200), (0.0660, 0.1176), (0.0653, 0.0084), (0.0, 0.0084)] },
            PotKind::Rose => &PotDef { name: "ROSE CYLINDER", radius: 0.09, height: 0.15, colour: 0xd89aa4, look: Look::Glaze, saucer: true, breathes: 1.0, profile: &[(0.0, 0.0), (0.0837, 0.0), (0.0873, 0.0030), (0.0900, 0.0090), (0.0900, 0.1440), (0.0886, 0.1485), (0.0864, 0.1500), (0.0810, 0.1500), (0.0792, 0.1470), (0.0783, 0.0105), (0.0, 0.0105)] },
            PotKind::Lilac => &PotDef { name: "LILAC GLAZED", radius: 0.1, height: 0.17, colour: 0x9a86c4, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.0550, 0.0), (0.0600, 0.0051), (0.0860, 0.0425), (0.1000, 0.0850), (0.0980, 0.1224), (0.0860, 0.1564), (0.0900, 0.1641), (0.0880, 0.1700), (0.0800, 0.1700), (0.0770, 0.1641), (0.0770, 0.1564), (0.0880, 0.1190), (0.0900, 0.0850), (0.0760, 0.0442), (0.0500, 0.0136), (0.0, 0.0136)] },
            PotKind::Emerald => &PotDef { name: "EMERALD GLAZED", radius: 0.115, height: 0.195, colour: 0x1f6a4c, look: Look::Glaze, saucer: true, breathes: 1.0, profile: &[(0.0, 0.0), (0.0633, 0.0), (0.0690, 0.0059), (0.0989, 0.0488), (0.1150, 0.0975), (0.1127, 0.1404), (0.0989, 0.1794), (0.1035, 0.1882), (0.1012, 0.1950), (0.0920, 0.1950), (0.0886, 0.1882), (0.0886, 0.1794), (0.1012, 0.1365), (0.1035, 0.0975), (0.0874, 0.0507), (0.0575, 0.0156), (0.0, 0.0156)] },
            PotKind::Midnight => &PotDef { name: "MIDNIGHT POT", radius: 0.125, height: 0.21, colour: 0x35405e, look: Look::Glaze, saucer: false, breathes: 0.95, profile: &[(0.0, 0.0), (0.0775, 0.0), (0.0825, 0.0042), (0.1175, 0.1995), (0.1175, 0.2068), (0.1138, 0.2100), (0.1075, 0.2100), (0.1037, 0.2047), (0.0750, 0.0147), (0.0, 0.0147)] },
            PotKind::Cream => &PotDef { name: "CREAM CYLINDER", radius: 0.14, height: 0.27, colour: 0xe8dcc0, look: Look::Glaze, saucer: false, breathes: 0.95, profile: &[(0.0, 0.0), (0.1302, 0.0), (0.1358, 0.0054), (0.1400, 0.0162), (0.1400, 0.2592), (0.1379, 0.2673), (0.1344, 0.2700), (0.1260, 0.2700), (0.1232, 0.2646), (0.1218, 0.0189), (0.0, 0.0189)] },
            PotKind::Turquoise => &PotDef { name: "TURQUOISE JAR", radius: 0.165, height: 0.26, colour: 0x2a9aa0, look: Look::Glaze, saucer: false, breathes: 0.95, profile: &[(0.0, 0.0), (0.0908, 0.0), (0.0990, 0.0078), (0.1419, 0.0650), (0.1650, 0.1300), (0.1617, 0.1872), (0.1419, 0.2392), (0.1485, 0.2509), (0.1452, 0.2600), (0.1320, 0.2600), (0.1270, 0.2509), (0.1270, 0.2392), (0.1452, 0.1820), (0.1485, 0.1300), (0.1254, 0.0676), (0.0825, 0.0208), (0.0, 0.0208)] },
            PotKind::Lacquer => &PotDef { name: "RED LACQUER JAR", radius: 0.19, height: 0.33, colour: 0xa82420, look: Look::Glaze, saucer: false, breathes: 0.9, profile: &[(0.0, 0.0), (0.1045, 0.0), (0.1140, 0.0099), (0.1634, 0.0825), (0.1900, 0.1650), (0.1862, 0.2376), (0.1634, 0.3036), (0.1710, 0.3185), (0.1672, 0.3300), (0.1520, 0.3300), (0.1463, 0.3185), (0.1463, 0.3036), (0.1672, 0.2310), (0.1710, 0.1650), (0.1444, 0.0858), (0.0950, 0.0264), (0.0, 0.0264)] },
            PotKind::WideBowl => &PotDef { name: "CONCRETE BOWL", radius: 0.21, height: 0.16, colour: 0xa8a49c, look: Look::Stone, saucer: false, breathes: 1.25, profile: &[(0.0, 0.0), (0.1092, 0.0), (0.1197, 0.0080), (0.1785, 0.0544), (0.2068, 0.1152), (0.2100, 0.1520), (0.2047, 0.1600), (0.1932, 0.1600), (0.1890, 0.1520), (0.1858, 0.1184), (0.1617, 0.0672), (0.1050, 0.0192), (0.0, 0.0192)] },
            PotKind::Zinc => &PotDef { name: "ZINC TUB", radius: 0.28, height: 0.27, colour: 0x9aa4a8, look: Look::Metal, saucer: false, breathes: 0.9, profile: &[(0.0, 0.0), (0.2520, 0.0), (0.2576, 0.0054), (0.2632, 0.0810), (0.2688, 0.0864), (0.2688, 0.0972), (0.2646, 0.1026), (0.2716, 0.2511), (0.2800, 0.2565), (0.2800, 0.2673), (0.2744, 0.2700), (0.2660, 0.2700), (0.2604, 0.2619), (0.2464, 0.0162), (0.0, 0.0162)] },
            PotKind::Giant => &PotDef { name: "GIANT TERRACOTTA", radius: 0.27, height: 0.46, colour: 0xb06440, look: Look::Terracotta, saucer: true, breathes: 1.1, profile: &[(0.0, 0.0), (0.1674, 0.0), (0.1769, 0.0101), (0.2308, 0.3496), (0.2565, 0.3519), (0.2700, 0.3680), (0.2700, 0.4485), (0.2606, 0.4600), (0.2457, 0.4600), (0.2390, 0.4485), (0.2295, 0.3496), (0.1674, 0.0345), (0.0, 0.0345)] },
            PotKind::CoralHanging => &PotDef { name: "CORAL HANGING POT", radius: 0.13, height: 0.13, colour: 0xe07a5e, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.05, 0.002), (0.09, 0.02), (0.118, 0.06), (0.13, 0.118), (0.13, 0.128), (0.125, 0.131), (0.119, 0.127), (0.108, 0.062), (0.08, 0.028), (0.0, 0.018)] },
            PotKind::SnowHanging => &PotDef { name: "WHITE HANGING POT", radius: 0.13, height: 0.13, colour: 0xf2f0ea, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.05, 0.002), (0.09, 0.02), (0.118, 0.06), (0.13, 0.118), (0.13, 0.128), (0.125, 0.131), (0.119, 0.127), (0.108, 0.062), (0.08, 0.028), (0.0, 0.018)] },
            PotKind::SkyHanging => &PotDef { name: "SKY HANGING POT", radius: 0.13, height: 0.13, colour: 0x5f94b8, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.05, 0.002), (0.09, 0.02), (0.118, 0.06), (0.13, 0.118), (0.13, 0.128), (0.125, 0.131), (0.119, 0.127), (0.108, 0.062), (0.08, 0.028), (0.0, 0.018)] },
            PotKind::WallTerracotta => &PotDef { name: "TERRACOTTA WALL POT", radius: 0.1, height: 0.16, colour: 0xb5653f, look: Look::Terracotta, saucer: false, breathes: 1.15, profile: &[(0.0, 0.0), (0.052, 0.0), (0.058, 0.006), (0.088, 0.135), (0.098, 0.137), (0.1, 0.142), (0.1, 0.156), (0.097, 0.16), (0.09, 0.16), (0.086, 0.152), (0.055, 0.014), (0.0, 0.014)] },
            PotKind::WallWhite => &PotDef { name: "WHITE WALL POT", radius: 0.1, height: 0.16, colour: 0xf2f0ea, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.052, 0.0), (0.058, 0.006), (0.088, 0.135), (0.098, 0.137), (0.1, 0.142), (0.1, 0.156), (0.097, 0.16), (0.09, 0.16), (0.086, 0.152), (0.055, 0.014), (0.0, 0.014)] },
            PotKind::WallSlate => &PotDef { name: "SLATE WALL POT", radius: 0.1, height: 0.16, colour: 0x3e4447, look: Look::Stone, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.052, 0.0), (0.058, 0.006), (0.088, 0.135), (0.098, 0.137), (0.1, 0.142), (0.1, 0.156), (0.097, 0.16), (0.09, 0.16), (0.086, 0.152), (0.055, 0.014), (0.0, 0.014)] },
            PotKind::WallSky => &PotDef { name: "SKY WALL POT", radius: 0.1, height: 0.16, colour: 0x5f94b8, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.052, 0.0), (0.058, 0.006), (0.088, 0.135), (0.098, 0.137), (0.1, 0.142), (0.1, 0.156), (0.097, 0.16), (0.09, 0.16), (0.086, 0.152), (0.055, 0.014), (0.0, 0.014)] },
            PotKind::WallCopper => &PotDef { name: "COPPER WALL POT", radius: 0.1, height: 0.16, colour: 0xc77a4a, look: Look::Metal, saucer: false, breathes: 0.9, profile: &[(0.0, 0.0), (0.052, 0.0), (0.058, 0.006), (0.088, 0.135), (0.098, 0.137), (0.1, 0.142), (0.1, 0.156), (0.097, 0.16), (0.09, 0.16), (0.086, 0.152), (0.055, 0.014), (0.0, 0.014)] },
            PotKind::BigHanging => &PotDef { name: "LARGE HANGING BOWL", radius: 0.19, height: 0.17, colour: 0xb5653f, look: Look::Terracotta, saucer: false, breathes: 1.1, profile: &[(0.0, 0.0), (0.075, 0.002), (0.13, 0.025), (0.17, 0.075), (0.188, 0.15), (0.19, 0.166), (0.183, 0.17), (0.175, 0.165), (0.158, 0.08), (0.12, 0.036), (0.0, 0.022)] },
            // (The earth of a bed keeps its water longer.)
            PotKind::Ground => &PotDef { name: "BED", radius: 0.15, height: 0.03, colour: 0x4a3427, look: Look::Soil, saucer: false, breathes: 0.6, profile: &[] },
            PotKind::Tree => &PotDef { name: "TREE", radius: 0.42, height: 0.04, colour: 0x4a3427, look: Look::Soil, saucer: false, breathes: 0.6, profile: &[] },
            PotKind::RootingJar => &PotDef { name: "ROOTING JAR", radius: 0.047, height: 0.13, colour: 0xd6ece4, look: Look::Glass, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.044, 0.0), (0.047, 0.006), (0.047, 0.08), (0.034, 0.105), (0.038, 0.13), (0.035, 0.13), (0.031, 0.105), (0.044, 0.079), (0.044, 0.008), (0.0, 0.006)] },
            PotKind::CultureJar => &PotDef { name: "CULTURE JAR", radius: 0.055, height: 0.15, colour: 0xd6ece4, look: Look::Glass, saucer: false, breathes: 0.0, profile: &[(0.0, 0.0), (0.052, 0.0), (0.055, 0.006), (0.055, 0.15), (0.052, 0.15), (0.052, 0.008), (0.0, 0.006)] },
            PotKind::Ball => &PotDef { name: "ROOT BALL", radius: 0.075, height: 0.09, colour: 0x74523a, look: Look::Soil, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.035, 0.006), (0.062, 0.03), (0.075, 0.062), (0.066, 0.085), (0.05, 0.09), (0.0, 0.088)] },
            PotKind::Cup => &PotDef { name: "NET CUP", radius: 0.036, height: 0.045, colour: 0x2c3032, look: Look::Paint, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.024, 0.0), (0.033, 0.042), (0.037, 0.043), (0.037, 0.046), (0.031, 0.046), (0.03, 0.04), (0.022, 0.004), (0.0, 0.004)] },
            PotKind::Hanging => &PotDef { name: "HANGING POT", radius: 0.13, height: 0.13, colour: 0xcfc4b0, look: Look::Glaze, saucer: false, breathes: 1.0, profile: &[(0.0, 0.0), (0.05, 0.002), (0.09, 0.02), (0.118, 0.06), (0.13, 0.118), (0.13, 0.128), (0.125, 0.131), (0.119, 0.127), (0.108, 0.062), (0.08, 0.028), (0.0, 0.018)] },
        }
    }

    /// From the foot of a hanging pot up to the ceiling.
    pub const ROPE: f32 = 0.66;
    /// From the rim of a pot on a wall to that wall.
    pub const OFF_WALL: f32 = 0.014;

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
            PotKind::Coral => 2,
            PotKind::Mint => 4,
            PotKind::Rose => 5,
            PotKind::Lilac => 6,
            PotKind::Emerald => 8,
            PotKind::Midnight => 9,
            PotKind::Cream => 12,
            PotKind::Turquoise => 15,
            PotKind::Lacquer => 18,
            PotKind::WideBowl => 14,
            PotKind::Zinc => 22,
            PotKind::Giant => 28,
            PotKind::CoralHanging => 9,
            PotKind::SnowHanging => 9,
            PotKind::SkyHanging => 10,
            PotKind::WallTerracotta => 7,
            PotKind::WallWhite => 8,
            PotKind::WallSlate => 8,
            PotKind::WallSky => 8,
            PotKind::WallCopper => 13,
            PotKind::BigHanging => 15,
            PotKind::RootingJar => 3,
            PotKind::CultureJar => 14,
            PotKind::Ground | PotKind::Tree | PotKind::Cup | PotKind::Ball => 0,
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

    /// Litres that the fullest ball of roots stands for.
    pub const MOST_IN_A_BALL: f32 = 60.0;

    /// What roots are in there.
    pub fn medium(self) -> Medium {
        match self {
            PotKind::RootingJar => Medium::Water,
            PotKind::CultureJar => Medium::Gel,
            _ => Medium::Soil,
        }
    }

    /// Whether it hangs from a ceiling, on a cord that it brings.
    pub fn hangs(self) -> bool {
        matches!(self, PotKind::BigHanging | PotKind::Hanging | PotKind::DarkHanging | PotKind::CoralHanging | PotKind::SnowHanging | PotKind::SkyHanging)
    }

    /// Whether it hangs on a wall, on a plate that it brings.
    pub fn on_wall(self) -> bool {
        matches!(self, PotKind::WallTerracotta | PotKind::WallWhite | PotKind::WallSlate | PotKind::WallSky | PotKind::WallCopper)
    }

    /// Something grows there without a pot: it cannot be carried about, and the place goes with the plant.
    pub fn rooted(self) -> bool {
        Self::ROOTED.contains(&self)
    }

    /// In the earth of the yard or of a bed, where there is room for roots.
    pub fn in_earth(self) -> bool {
        matches!(self, PotKind::Ground | PotKind::Tree)
    }

    /// How much of it is in the way of whoever walks by, as a radius.
    pub fn girth(self) -> f32 {
        const TRUNK: f32 = 0.06;
        match self {
            PotKind::Ground | PotKind::Cup | PotKind::Ball => 0.0,
            PotKind::Tree => TRUNK,
            pot => pot.def().radius,
        }
    }

    /// How high the soil stands when the pot is so full, 0 to 1.
    pub fn soil_height(self, soil: f32) -> f32 {
        /// Of a culture jar there is only jelly at the bottom.
        const JELLY: f32 = 0.2;
        if self.medium() == Medium::Gel { JELLY * self.def().height } else { mix(0.13, 0.86, soil) * self.def().height }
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
    if kind.in_earth() {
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
            rope.tube(&[Vec3::new(c * (d.radius - 0.002), d.height - 0.005, s * (d.radius - 0.002)), Vec3::new(c * 0.06, 0.36, s * 0.06), Vec3::new(0.0, 0.58, 0.0)], 6, None, |_| 0.0028, |_| hex(0x8a7a60));
        }
        pile.entry(Look::Metal).or_default().tube(&[Vec3::Y * 0.57, Vec3::Y * PotKind::ROPE], 8, None, |_| 0.003, |_| hex(0x3a3734)).lathe(Vec3::ZERO, &[(0.0, 0.652), (0.03, 0.652), (0.03, PotKind::ROPE), (0.0, PotKind::ROPE)], hex(0xf0ece4), 20);
    }
    if kind == PotKind::CultureJar {
        // Its lid, for the air is full of what would like to grow in there too.
        pile.entry(Look::Paint).or_default().lathe(Vec3::ZERO, &[(0.0, d.height - 0.004), (d.radius + 0.003, d.height - 0.004), (d.radius + 0.003, d.height + 0.014), (0.0, d.height + 0.016)], hex(0xe9e4d6), SIDES);
    }
    if kind.on_wall() {
        // A plate on the wall, and a ring that the rim rests on.
        const IRON: u32 = 0x3a3c3e;
        const RING: u32 = 40;
        let iron = pile.entry(Look::Metal).or_default();
        let (wall, rim) = (-(d.radius + PotKind::OFF_WALL), d.height - 0.03);
        iron.block(Vec3::new(-0.045, 0.01, wall), Vec3::new(0.045, d.height + 0.03, wall + 0.006), hex(IRON), 0.002, false);
        iron.block(Vec3::new(-0.012, rim - 0.012, wall + 0.004), Vec3::new(0.012, rim, 0.01 - d.radius), hex(IRON), 0.001, false);
        let round: Vec<Vec3> = (0..=RING).map(|i| { let (s, c) = (i as f32 / RING as f32 * TAU).sin_cos(); Vec3::new(c * (d.radius - 0.008), rim - 0.006, s * (d.radius - 0.008)) }).collect();
        iron.tube(&round, 6, None, |_| 0.005, |_| hex(IRON));
        for y in [0.03, d.height + 0.01] {
            iron.ball(Vec3::new(0.0, y, wall + 0.006), 0.006, hex(0x8a8c8e), 10, 0.6);
        }
    }
    pile
}

/// Crumbly soil in a pot; wet soil is dark.
pub fn soil(kind: PotKind, full: f32, wet: f32, mix_of: Mix, seed: u32) -> Shape {
    const RINGS: u32 = 9;
    const SPOKES: u32 = 30;
    let (high, dark) = (kind.soil_height(full), mix(1.0, 0.36, wet.clamp(0.0, 1.0)));
    let (wide, bend) = (kind.inside(high), turn_of(seed));
    let soils = || crate::soils::Earth::ALL.iter().zip(mix_of.soils()).map(|(e, part)| (e.def(), part));
    let brown = soils().map(|(e, part)| hex(e.colour) * part).sum::<Vec3>() * dark;
    let height = |x: f32, z: f32| {
        let q = x.hypot(z) / wide;
        // In a bed it is a small heap that runs out into the earth around it.
        let high = if kind.in_earth() { high * (1.0 - q * q) + 0.001 } else { high };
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
    const CRUMBS: usize = 20;
    const WHITE: f32 = 190.0;
    let white = (mix_of.perlite * WHITE) as usize;
    // (Of each soil as many grains as there is of it.)
    let grains = soils().flat_map(|(e, part)| std::iter::repeat_n(hex(e.grain) * dark, (e.grains as f32 * part).round() as usize));
    let colours = std::iter::repeat_n(brown, CRUMBS).chain(grains).chain(std::iter::repeat_n(hex(0xf4f2ec) * mix(1.0, dark, 0.3), white));
    for colour in colours {
        let (a, q, k) = (dice.roll() * TAU, dice.roll().sqrt() * wide * 0.9, dice.roll());
        let (x, z) = (a.cos() * q, a.sin() * q);
        s.ball(Vec3::new(x, height(x, z), z), 0.0012 + k * k * 0.0042, colour, 7, 0.7);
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
    PitcherPlant,
    VenusFlytrap,
    BatFlower,
    Anthurium,
    MothOrchid,
    BirdOfParadise,
    PassionFlower,
    StaghornFern,
    DragonFruit,
    LivingStones,
    Calathea,
    Alocasia,
    Bromeliad,
    KingProtea,
    Coffee,
    Fig,
    Cherry,
    Avocado,
    Mango,
    Magnolia,
    Kale,
    Chard,
    Cilantro,
    Eggplant,
    Cucumber,
    Marigold,
    Poppy,
    // Variegated ones, and others that came with them.
    Orange,
    Peach,
    Ginkgo,
    RubberTree,
    Camellia,
    Hibiscus,
    Croton,
    Holly,
    Oregano,
    TricolorSage,
    PineappleMint,
    Dill,
    WhiteMonstera,
    MarbleQueen,
    GlacierIvy,
    Philodendron,
    InchPlant,
    Clematis,
    ZebraGrass,
    GoldenSedge,
    BloodGrass,
    Moonshine,
    TricolorJade,
    Haworthia,
    Agave,
    Crocus,
    Lily,
    StripedCanna,
    BellPepper,
    Spinach,
    RedCabbage,
    Beet,
    Zinnia,
    Pansy,
    Cosmos,
    Coleus,
    Geranium,
    Maidenhair,
    BirdsNest,
    SilverLace,
    PinkPrincess,
    PrayerPlant,
    PolkaDot,
    TricolorHoya,
    Stromanthe,
    WhiteAlocasia,
    // Fruit trees, climbers and large ones for the beds.
    Pear,
    Pomegranate,
    Jacaranda,
    Lilac,
    Raspberry,
    Grape,
    Bougainvillea,
    Wisteria,
    GoldenBarrel,
    Iris,
    Allium,
    Corn,
    Pumpkin,
    Broccoli,
    Peony,
    Foxglove,
    PampasGrass,
    LemonBalm,
    AutumnFern,
    CorpseFlower,
}

/// How old a tree is when its pot gets too small for it. It grows no further until it is planted outside.
pub const SAPLING: f32 = 0.45;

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
    pub const ALL: [Species; 144] = [
        Species::Basil, Species::Tomato, Species::Sunflower, Species::Lavender, Species::Monstera, Species::SnakePlant, Species::Aloe, Species::Pothos,
        Species::Mint, Species::Lettuce, Species::Carrot, Species::Strawberry, Species::Chili, Species::Daisy, Species::Tulip, Species::Rose,
        Species::Fern, Species::SpiderPlant, Species::Cactus, Species::Lemon,
        Species::Olive, Species::Maple, Species::Pine, Species::Apple, Species::Palm, Species::Hydrangea, Species::Blueberry, Species::Boxwood,
        Species::Azalea, Species::Rosemary, Species::Parsley, Species::Chives, Species::Thyme, Species::Ivy, Species::MorningGlory, Species::Jasmine,
        Species::CreepingJenny, Species::Lemongrass, Species::BlueFescue, Species::FountainGrass, Species::Papyrus, Species::Bamboo, Species::Echeveria, Species::Jade,
        Species::PricklyPear, Species::StringOfPearls, Species::Daffodil, Species::Hyacinth, Species::Amaryllis, Species::Potato, Species::Caladium,
        Species::PitcherPlant, Species::VenusFlytrap, Species::BatFlower, Species::Anthurium, Species::MothOrchid, Species::BirdOfParadise, Species::PassionFlower, Species::StaghornFern,
        Species::DragonFruit, Species::LivingStones, Species::Calathea, Species::Alocasia, Species::Bromeliad, Species::KingProtea, Species::Coffee, Species::Fig,
        Species::Cherry, Species::Avocado, Species::Mango, Species::Magnolia, Species::Kale, Species::Chard, Species::Cilantro, Species::Eggplant,
        Species::Cucumber, Species::Marigold, Species::Poppy,
        Species::Orange, Species::Peach, Species::Ginkgo, Species::RubberTree, Species::Camellia, Species::Hibiscus, Species::Croton,
        Species::Holly, Species::Oregano, Species::TricolorSage, Species::PineappleMint, Species::Dill, Species::WhiteMonstera, Species::MarbleQueen,
        Species::GlacierIvy, Species::Philodendron, Species::InchPlant, Species::Clematis, Species::ZebraGrass, Species::GoldenSedge, Species::BloodGrass,
        Species::Moonshine, Species::TricolorJade, Species::Haworthia, Species::Agave, Species::Crocus, Species::Lily, Species::StripedCanna,
        Species::BellPepper, Species::Spinach, Species::RedCabbage, Species::Beet, Species::Zinnia, Species::Pansy, Species::Cosmos,
        Species::Coleus, Species::Geranium, Species::Maidenhair, Species::BirdsNest, Species::SilverLace, Species::PinkPrincess, Species::PrayerPlant,
        Species::PolkaDot, Species::TricolorHoya, Species::Stromanthe, Species::WhiteAlocasia,
        Species::Pear, Species::Pomegranate, Species::Jacaranda, Species::Lilac, Species::Raspberry, Species::Grape, Species::Bougainvillea,
        Species::Wisteria, Species::GoldenBarrel, Species::Iris, Species::Allium, Species::Corn, Species::Pumpkin, Species::Broccoli,
        Species::Peony, Species::Foxglove, Species::PampasGrass, Species::LemonBalm, Species::AutumnFern, Species::CorpseFlower,
    ];

    /// What its words say of light, from the darkest corner to the brightest place.
    pub const LIGHTS: [&'static str; 5] = ["LOW LIGHT", "ANY LIGHT", "MEDIUM LIGHT", "BRIGHT LIGHT", "FULL SUN"];

    /// How much light it likes, to put plants in order by: a place in [`Self::LIGHTS`], so that those with the
    /// same words stand together.
    pub fn sunny(self) -> usize {
        Self::LIGHTS.iter().position(|l| self.def().likes.starts_with(l)).unwrap_or(0)
    }

    pub fn def(self) -> &'static SpeciesDef {
        match self {
            Species::Basil => &SpeciesDef { id: "basil", name: "BASIL", days: 5.0, light: (0.45, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: Some(("BASIL LEAVES", 0.55)), tall: 0.3, packet: 0x4f8a2f, seed_price: 2, sells: 14, harvest_sells: 5 },
            Species::Tomato => &SpeciesDef { id: "tomato", name: "TOMATO", days: 8.0, light: (0.6, 1.0), drinks: 1.4, likes: "FULL SUN, LOTS OF WATER", harvest: Some(("TOMATOES", 0.72)), tall: 0.8, packet: 0xc23a22, seed_price: 3, sells: 24, harvest_sells: 9 },
            Species::Sunflower => &SpeciesDef { id: "sunflower", name: "SUNFLOWER", days: 7.0, light: (0.6, 1.0), drinks: 1.3, likes: "FULL SUN, LOTS OF WATER", harvest: None, tall: 1.0, packet: 0xe2a81f, seed_price: 3, sells: 20, harvest_sells: 0 },
            Species::Lavender => &SpeciesDef { id: "lavender", name: "LAVENDER", days: 8.0, light: (0.55, 1.0), drinks: 0.65, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("LAVENDER", 0.7)), tall: 0.3, packet: 0x7a66b0, seed_price: 4, sells: 26, harvest_sells: 10 },
            Species::Monstera => &SpeciesDef { id: "monstera", name: "MONSTERA", days: 10.0, light: (0.3, 0.85), drinks: 0.85, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.5, packet: 0x2c6b3a, seed_price: 9, sells: 42, harvest_sells: 0 },
            Species::SnakePlant => &SpeciesDef { id: "snake", name: "SNAKE PLANT", days: 10.0, light: (0.12, 0.95), drinks: 0.4, likes: "ANY LIGHT, LITTLE WATER", harvest: None, tall: 0.55, packet: 0x77905a, seed_price: 7, sells: 34, harvest_sells: 0 },
            Species::Aloe => &SpeciesDef { id: "aloe", name: "ALOE", days: 9.0, light: (0.45, 1.0), drinks: 0.4, likes: "BRIGHT LIGHT, LITTLE WATER", harvest: None, tall: 0.22, packet: 0x6f9c86, seed_price: 6, sells: 30, harvest_sells: 0 },
            Species::Pothos => &SpeciesDef { id: "pothos", name: "POTHOS", days: 6.0, light: (0.2, 0.85), drinks: 0.85, likes: "LOW LIGHT, SOME WATER", harvest: None, tall: 0.15, packet: 0x86a83a, seed_price: 4, sells: 20, harvest_sells: 0 },
            Species::Mint => &SpeciesDef { id: "mint", name: "MINT", days: 4.0, light: (0.3, 0.95), drinks: 1.3, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("MINT LEAVES", 0.5)), tall: 0.26, packet: 0x3f9a6a, seed_price: 2, sells: 12, harvest_sells: 4 },
            Species::Lettuce => &SpeciesDef { id: "lettuce", name: "LETTUCE", days: 4.0, light: (0.35, 0.95), drinks: 1.35, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("LETTUCE", 0.35)), tall: 0.18, packet: 0x8fbf3f, seed_price: 1, sells: 11, harvest_sells: 5 },
            Species::Carrot => &SpeciesDef { id: "carrot", name: "CARROT", days: 6.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("CARROTS", 0.12)), tall: 0.28, packet: 0xe07a24, seed_price: 2, sells: 18, harvest_sells: 11 },
            Species::Strawberry => &SpeciesDef { id: "strawberry", name: "STRAWBERRY", days: 7.0, light: (0.5, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: Some(("STRAWBERRIES", 0.7)), tall: 0.2, packet: 0xd8324a, seed_price: 4, sells: 25, harvest_sells: 10 },
            Species::Chili => &SpeciesDef { id: "chili", name: "CHILI PEPPER", days: 8.0, light: (0.6, 1.0), drinks: 1.1, likes: "FULL SUN, SOME WATER", harvest: Some(("CHILI PEPPERS", 0.72)), tall: 0.45, packet: 0xa81e1e, seed_price: 4, sells: 27, harvest_sells: 10 },
            Species::Daisy => &SpeciesDef { id: "daisy", name: "DAISY", days: 5.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("A BUNCH OF DAISIES", 0.62)), tall: 0.3, packet: 0xe8c84a, seed_price: 2, sells: 15, harvest_sells: 6 },
            Species::Tulip => &SpeciesDef { id: "tulip", name: "TULIP", days: 6.0, light: (0.45, 1.0), drinks: 0.95, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.38, packet: 0xd85a8a, seed_price: 4, sells: 20, harvest_sells: 0 },
            Species::Rose => &SpeciesDef { id: "rose", name: "ROSE", days: 11.0, light: (0.55, 1.0), drinks: 1.15, likes: "FULL SUN, SOME WATER", harvest: Some(("ROSES", 0.68)), tall: 0.5, packet: 0xb01e3e, seed_price: 9, sells: 46, harvest_sells: 16 },
            Species::Fern => &SpeciesDef { id: "fern", name: "FERN", days: 7.0, light: (0.18, 0.75), drinks: 1.35, likes: "LOW LIGHT, DAMP SOIL", harvest: None, tall: 0.32, packet: 0x3f7a34, seed_price: 5, sells: 25, harvest_sells: 0 },
            Species::SpiderPlant => &SpeciesDef { id: "spider", name: "SPIDER PLANT", days: 6.0, light: (0.2, 0.9), drinks: 0.8, likes: "ANY LIGHT, SOME WATER", harvest: None, tall: 0.25, packet: 0xa6c46a, seed_price: 4, sells: 20, harvest_sells: 0 },
            Species::Cactus => &SpeciesDef { id: "cactus", name: "CACTUS", days: 12.0, light: (0.55, 1.0), drinks: 0.25, likes: "FULL SUN, HARDLY ANY WATER", harvest: None, tall: 0.2, packet: 0x5a8a5a, seed_price: 8, sells: 44, harvest_sells: 0 },
            Species::Lemon => &SpeciesDef { id: "lemon", name: "LEMON TREE", days: 14.0, light: (0.6, 1.0), drinks: 1.1, likes: "FULL SUN, SOME WATER", harvest: Some(("LEMONS", 0.74)), tall: 0.75, packet: 0xe6d23a, seed_price: 14, sells: 70, harvest_sells: 18 },
            Species::Olive => &SpeciesDef { id: "olive", name: "OLIVE TREE", days: 13.0, light: (0.6, 1.0), drinks: 0.55, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("OLIVES", 0.72)), tall: 0.75, packet: 0x7f8f5a, seed_price: 13, sells: 62, harvest_sells: 16 },
            Species::Maple => &SpeciesDef { id: "maple", name: "JAPANESE MAPLE", days: 13.0, light: (0.35, 0.9), drinks: 1.1, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.75, packet: 0xb0352a, seed_price: 14, sells: 66, harvest_sells: 0 },
            Species::Pine => &SpeciesDef { id: "pine", name: "DWARF PINE", days: 14.0, light: (0.55, 1.0), drinks: 0.7, likes: "FULL SUN, SOME WATER", harvest: None, tall: 0.65, packet: 0x2f6040, seed_price: 12, sells: 64, harvest_sells: 0 },
            Species::Apple => &SpeciesDef { id: "apple", name: "APPLE TREE", days: 13.0, light: (0.6, 1.0), drinks: 1.15, likes: "FULL SUN, SOME WATER", harvest: Some(("APPLES", 0.72)), tall: 0.78, packet: 0xc3202a, seed_price: 13, sells: 66, harvest_sells: 17 },
            Species::Palm => &SpeciesDef { id: "palm", name: "PARLOR PALM", days: 10.0, light: (0.2, 0.8), drinks: 0.95, likes: "LOW LIGHT, SOME WATER", harvest: None, tall: 0.5, packet: 0x3a7a30, seed_price: 9, sells: 42, harvest_sells: 0 },
            Species::Hydrangea => &SpeciesDef { id: "hydrangea", name: "HYDRANGEA", days: 9.0, light: (0.35, 0.9), drinks: 1.5, likes: "MEDIUM LIGHT, LOTS OF WATER", harvest: Some(("HYDRANGEAS", 0.66)), tall: 0.42, packet: 0x7f8fd8, seed_price: 7, sells: 36, harvest_sells: 13 },
            Species::Blueberry => &SpeciesDef { id: "blueberry", name: "BLUEBERRY", days: 9.0, light: (0.55, 1.0), drinks: 1.25, likes: "FULL SUN, DAMP SOIL", harvest: Some(("BLUEBERRIES", 0.7)), tall: 0.45, packet: 0x3d4f94, seed_price: 6, sells: 34, harvest_sells: 12 },
            Species::Boxwood => &SpeciesDef { id: "boxwood", name: "BOXWOOD", days: 10.0, light: (0.3, 1.0), drinks: 0.8, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.3, packet: 0x3f7a34, seed_price: 7, sells: 38, harvest_sells: 0 },
            Species::Azalea => &SpeciesDef { id: "azalea", name: "AZALEA", days: 8.0, light: (0.3, 0.85), drinks: 1.2, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.38, packet: 0xe0488a, seed_price: 6, sells: 32, harvest_sells: 0 },
            Species::Rosemary => &SpeciesDef { id: "rosemary", name: "ROSEMARY", days: 7.0, light: (0.55, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("ROSEMARY", 0.62)), tall: 0.3, packet: 0x5f8a6a, seed_price: 3, sells: 21, harvest_sells: 8 },
            Species::Parsley => &SpeciesDef { id: "parsley", name: "PARSLEY", days: 5.0, light: (0.35, 0.95), drinks: 1.2, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("PARSLEY", 0.5)), tall: 0.22, packet: 0x4f9a34, seed_price: 2, sells: 13, harvest_sells: 5 },
            Species::Chives => &SpeciesDef { id: "chives", name: "CHIVES", days: 5.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("CHIVES", 0.45)), tall: 0.28, packet: 0xa06ac4, seed_price: 2, sells: 14, harvest_sells: 5 },
            Species::Thyme => &SpeciesDef { id: "thyme", name: "THYME", days: 6.0, light: (0.55, 1.0), drinks: 0.55, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("THYME", 0.55)), tall: 0.14, packet: 0x8a9a6c, seed_price: 3, sells: 18, harvest_sells: 7 },
            Species::Ivy => &SpeciesDef { id: "ivy", name: "IVY", days: 6.0, light: (0.15, 0.8), drinks: 0.9, likes: "LOW LIGHT, SOME WATER", harvest: None, tall: 0.15, packet: 0x2f6a38, seed_price: 4, sells: 20, harvest_sells: 0 },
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
            Species::Caladium => &SpeciesDef { id: "caladium", name: "CALADIUM", days: 7.0, light: (0.2, 0.75), drinks: 1.25, likes: "LOW LIGHT, DAMP SOIL", harvest: None, tall: 0.25, packet: 0xe08a9c, seed_price: 5, sells: 26, harvest_sells: 0 },
            Species::PitcherPlant => &SpeciesDef { id: "pitcher", name: "PITCHER PLANT", days: 11.0, light: (0.4, 0.85), drinks: 1.5, likes: "BRIGHT LIGHT, ALWAYS DAMP", harvest: None, tall: 0.25, packet: 0xa8433a, seed_price: 15, sells: 78, harvest_sells: 0 },
            Species::VenusFlytrap => &SpeciesDef { id: "flytrap", name: "VENUS FLYTRAP", days: 9.0, light: (0.55, 1.0), drinks: 1.55, likes: "FULL SUN, ALWAYS WET", harvest: None, tall: 0.13, packet: 0xc8304a, seed_price: 10, sells: 52, harvest_sells: 0 },
            Species::BatFlower => &SpeciesDef { id: "bat", name: "BLACK BAT FLOWER", days: 11.0, light: (0.2, 0.65), drinks: 1.15, likes: "LOW LIGHT, SOME WATER", harvest: None, tall: 0.36, packet: 0x3a2238, seed_price: 16, sells: 84, harvest_sells: 0 },
            Species::Anthurium => &SpeciesDef { id: "anthurium", name: "ANTHURIUM", days: 9.0, light: (0.35, 0.85), drinks: 0.95, likes: "MEDIUM LIGHT, SOME WATER", harvest: Some(("ANTHURIUMS", 0.66)), tall: 0.3, packet: 0xd81e2c, seed_price: 9, sells: 46, harvest_sells: 15 },
            Species::MothOrchid => &SpeciesDef { id: "orchid", name: "MOTH ORCHID", days: 12.0, light: (0.3, 0.75), drinks: 0.6, likes: "MEDIUM LIGHT, LET IT DRY OUT", harvest: None, tall: 0.4, packet: 0xe088c0, seed_price: 16, sells: 86, harvest_sells: 0 },
            Species::BirdOfParadise => &SpeciesDef { id: "paradise", name: "BIRD OF PARADISE", days: 13.0, light: (0.55, 1.0), drinks: 1.1, likes: "FULL SUN, SOME WATER", harvest: Some(("PARADISE FLOWERS", 0.68)), tall: 0.66, packet: 0xf28a16, seed_price: 15, sells: 80, harvest_sells: 21 },
            Species::PassionFlower => &SpeciesDef { id: "passion", name: "PASSION FLOWER", days: 10.0, light: (0.55, 1.0), drinks: 1.25, likes: "FULL SUN, DAMP SOIL", harvest: Some(("PASSION FRUIT", 0.7)), tall: 0.72, packet: 0x5a4ac8, seed_price: 11, sells: 56, harvest_sells: 18 },
            Species::StaghornFern => &SpeciesDef { id: "staghorn", name: "STAGHORN FERN", days: 10.0, light: (0.25, 0.75), drinks: 1.1, likes: "LOW LIGHT, SOME WATER", harvest: None, tall: 0.28, packet: 0x6f9f5a, seed_price: 10, sells: 52, harvest_sells: 0 },
            Species::DragonFruit => &SpeciesDef { id: "dragon", name: "DRAGON FRUIT", days: 13.0, light: (0.6, 1.0), drinks: 0.45, likes: "FULL SUN, LITTLE WATER", harvest: Some(("DRAGON FRUIT", 0.72)), tall: 0.48, packet: 0xe02a74, seed_price: 14, sells: 72, harvest_sells: 22 },
            Species::LivingStones => &SpeciesDef { id: "lithops", name: "LIVING STONES", days: 12.0, light: (0.55, 1.0), drinks: 0.25, likes: "FULL SUN, HARDLY ANY WATER", harvest: None, tall: 0.06, packet: 0x8f7a60, seed_price: 10, sells: 54, harvest_sells: 0 },
            Species::Calathea => &SpeciesDef { id: "calathea", name: "CALATHEA", days: 9.0, light: (0.18, 0.65), drinks: 1.3, likes: "LOW LIGHT, DAMP SOIL", harvest: None, tall: 0.3, packet: 0x2f6a3c, seed_price: 9, sells: 46, harvest_sells: 0 },
            Species::Alocasia => &SpeciesDef { id: "alocasia", name: "ALOCASIA", days: 10.0, light: (0.35, 0.8), drinks: 1.15, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.42, packet: 0x1d3f2e, seed_price: 11, sells: 58, harvest_sells: 0 },
            Species::Bromeliad => &SpeciesDef { id: "bromeliad", name: "BROMELIAD", days: 10.0, light: (0.3, 0.85), drinks: 0.8, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.3, packet: 0xe4283a, seed_price: 9, sells: 48, harvest_sells: 0 },
            Species::KingProtea => &SpeciesDef { id: "protea", name: "KING PROTEA", days: 13.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("PROTEAS", 0.66)), tall: 0.42, packet: 0xd8486e, seed_price: 15, sells: 78, harvest_sells: 24 },
            Species::Coffee => &SpeciesDef { id: "coffee", name: "COFFEE PLANT", days: 12.0, light: (0.35, 0.85), drinks: 1.15, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("COFFEE CHERRIES", 0.7)), tall: 0.52, packet: 0xa02a24, seed_price: 11, sells: 58, harvest_sells: 17 },
            Species::Fig => &SpeciesDef { id: "fig", name: "FIG TREE", days: 13.0, light: (0.6, 1.0), drinks: 0.75, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("FIGS", 0.72)), tall: 0.76, packet: 0x5a3552, seed_price: 14, sells: 74, harvest_sells: 20 },
            Species::Cherry => &SpeciesDef { id: "cherry", name: "CHERRY TREE", days: 14.0, light: (0.55, 1.0), drinks: 1.1, likes: "FULL SUN, SOME WATER", harvest: Some(("CHERRIES", 0.5)), tall: 0.8, packet: 0xf0a8be, seed_price: 16, sells: 84, harvest_sells: 21 },
            Species::Avocado => &SpeciesDef { id: "avocado", name: "AVOCADO TREE", days: 14.0, light: (0.55, 1.0), drinks: 1.2, likes: "FULL SUN, DAMP SOIL", harvest: Some(("AVOCADOS", 0.72)), tall: 0.78, packet: 0x4a6a2c, seed_price: 15, sells: 80, harvest_sells: 22 },
            Species::Mango => &SpeciesDef { id: "mango", name: "MANGO TREE", days: 15.0, light: (0.6, 1.0), drinks: 1.1, likes: "FULL SUN, SOME WATER", harvest: Some(("MANGOS", 0.72)), tall: 0.78, packet: 0xe8862a, seed_price: 17, sells: 90, harvest_sells: 24 },
            Species::Magnolia => &SpeciesDef { id: "magnolia", name: "MAGNOLIA", days: 14.0, light: (0.4, 0.95), drinks: 1.05, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.78, packet: 0xd878a4, seed_price: 15, sells: 82, harvest_sells: 0 },
            Species::Kale => &SpeciesDef { id: "kale", name: "KALE", days: 5.0, light: (0.4, 1.0), drinks: 1.2, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("KALE", 0.4)), tall: 0.24, packet: 0x3f6f54, seed_price: 2, sells: 14, harvest_sells: 7 },
            Species::Chard => &SpeciesDef { id: "chard", name: "RAINBOW CHARD", days: 5.0, light: (0.4, 1.0), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("CHARD", 0.42)), tall: 0.27, packet: 0xe8a028, seed_price: 2, sells: 15, harvest_sells: 7 },
            Species::Cilantro => &SpeciesDef { id: "cilantro", name: "CILANTRO", days: 4.0, light: (0.4, 0.95), drinks: 1.2, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("CILANTRO", 0.45)), tall: 0.24, packet: 0x6fb040, seed_price: 2, sells: 12, harvest_sells: 5 },
            Species::Eggplant => &SpeciesDef { id: "eggplant", name: "EGGPLANT", days: 8.0, light: (0.6, 1.0), drinks: 1.3, likes: "FULL SUN, LOTS OF WATER", harvest: Some(("EGGPLANTS", 0.7)), tall: 0.46, packet: 0x4a2456, seed_price: 4, sells: 27, harvest_sells: 10 },
            Species::Cucumber => &SpeciesDef { id: "cucumber", name: "CUCUMBER", days: 7.0, light: (0.55, 1.0), drinks: 1.55, likes: "FULL SUN, LOTS OF WATER", harvest: Some(("CUCUMBERS", 0.68)), tall: 0.7, packet: 0x3f7a30, seed_price: 3, sells: 22, harvest_sells: 8 },
            Species::Marigold => &SpeciesDef { id: "marigold", name: "MARIGOLD", days: 5.0, light: (0.5, 1.0), drinks: 0.95, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("MARIGOLDS", 0.6)), tall: 0.28, packet: 0xf28a14, seed_price: 2, sells: 16, harvest_sells: 6 },
            Species::Poppy => &SpeciesDef { id: "poppy", name: "POPPY", days: 5.0, light: (0.5, 1.0), drinks: 0.85, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.36, packet: 0xe02a1c, seed_price: 2, sells: 15, harvest_sells: 0 },
            Species::Orange => &SpeciesDef { id: "orange", name: "ORANGE TREE", days: 14.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: Some(("ORANGES", 0.74)), tall: 0.78, packet: 0xf08a1c, seed_price: 15, sells: 80, harvest_sells: 22 },
            Species::Peach => &SpeciesDef { id: "peach", name: "PEACH TREE", days: 13.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: Some(("PEACHES", 0.72)), tall: 0.78, packet: 0xf09a5a, seed_price: 14, sells: 76, harvest_sells: 20 },
            Species::Ginkgo => &SpeciesDef { id: "ginkgo", name: "GINKGO", days: 14.0, light: (0.35, 0.95), drinks: 1.0, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.8, packet: 0xf2c42c, seed_price: 15, sells: 84, harvest_sells: 0 },
            Species::RubberTree => &SpeciesDef { id: "rubber", name: "VARIEGATED RUBBER TREE", days: 11.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.68, packet: 0xe6e2b8, seed_price: 13, sells: 64, harvest_sells: 0 },
            Species::Camellia => &SpeciesDef { id: "camellia", name: "CAMELLIA", days: 10.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.44, packet: 0xe0587e, seed_price: 9, sells: 46, harvest_sells: 0 },
            Species::Hibiscus => &SpeciesDef { id: "hibiscus", name: "HIBISCUS", days: 9.0, light: (0.6, 1.0), drinks: 1.5, likes: "FULL SUN, LOTS OF WATER", harvest: Some(("HIBISCUS FLOWERS", 0.7)), tall: 0.48, packet: 0xf0543a, seed_price: 8, sells: 42, harvest_sells: 11 },
            Species::Croton => &SpeciesDef { id: "croton", name: "CROTON", days: 9.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.44, packet: 0xf09a2a, seed_price: 7, sells: 38, harvest_sells: 0 },
            Species::Holly => &SpeciesDef { id: "holly", name: "VARIEGATED HOLLY", days: 11.0, light: (0.35, 0.95), drinks: 1.0, likes: "MEDIUM LIGHT, SOME WATER", harvest: Some(("HOLLY BERRIES", 0.72)), tall: 0.48, packet: 0xd01a20, seed_price: 9, sells: 48, harvest_sells: 12 },
            Species::Oregano => &SpeciesDef { id: "oregano", name: "OREGANO", days: 5.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("OREGANO", 0.55)), tall: 0.18, packet: 0x86b466, seed_price: 2, sells: 14, harvest_sells: 6 },
            Species::TricolorSage => &SpeciesDef { id: "sage", name: "TRICOLOR SAGE", days: 7.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("SAGE", 0.6)), tall: 0.22, packet: 0xe0a0b4, seed_price: 4, sells: 24, harvest_sells: 8 },
            Species::PineappleMint => &SpeciesDef { id: "pinemint", name: "PINEAPPLE MINT", days: 5.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("PINEAPPLE MINT", 0.5)), tall: 0.22, packet: 0xdfeecb, seed_price: 3, sells: 18, harvest_sells: 7 },
            Species::Dill => &SpeciesDef { id: "dill", name: "DILL", days: 5.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("DILL", 0.45)), tall: 0.36, packet: 0xe2cc38, seed_price: 2, sells: 14, harvest_sells: 6 },
            Species::WhiteMonstera => &SpeciesDef { id: "monsteraalbo", name: "VARIEGATED MONSTERA", days: 13.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.5, packet: 0xe4ecd2, seed_price: 30, sells: 150, harvest_sells: 0 },
            Species::MarbleQueen => &SpeciesDef { id: "marble", name: "MARBLE QUEEN POTHOS", days: 7.0, light: (0.35, 0.95), drinks: 1.0, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.15, packet: 0xe2ebc8, seed_price: 6, sells: 32, harvest_sells: 0 },
            Species::GlacierIvy => &SpeciesDef { id: "glacier", name: "GLACIER IVY", days: 7.0, light: (0.35, 0.95), drinks: 1.0, likes: "MEDIUM LIGHT, SOME WATER", harvest: None, tall: 0.15, packet: 0xbcd0c0, seed_price: 5, sells: 26, harvest_sells: 0 },
            Species::Philodendron => &SpeciesDef { id: "philodendron", name: "HEARTLEAF PHILODENDRON", days: 6.0, light: (0.2, 0.8), drinks: 1.0, likes: "LOW LIGHT, SOME WATER", harvest: None, tall: 0.15, packet: 0x2f7030, seed_price: 4, sells: 22, harvest_sells: 0 },
            Species::InchPlant => &SpeciesDef { id: "inch", name: "SILVER INCH PLANT", days: 5.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.14, packet: 0x8a5a9a, seed_price: 4, sells: 21, harvest_sells: 0 },
            Species::Clematis => &SpeciesDef { id: "clematis", name: "CLEMATIS", days: 9.0, light: (0.45, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: None, tall: 0.72, packet: 0x7a4ac0, seed_price: 8, sells: 42, harvest_sells: 0 },
            Species::ZebraGrass => &SpeciesDef { id: "zebragrass", name: "ZEBRA GRASS", days: 7.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: None, tall: 0.5, packet: 0xe6dc7a, seed_price: 6, sells: 30, harvest_sells: 0 },
            Species::GoldenSedge => &SpeciesDef { id: "sedge", name: "GOLDEN SEDGE", days: 5.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.2, packet: 0xf0e070, seed_price: 4, sells: 21, harvest_sells: 0 },
            Species::BloodGrass => &SpeciesDef { id: "bloodgrass", name: "JAPANESE BLOOD GRASS", days: 6.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: None, tall: 0.34, packet: 0xb8142c, seed_price: 5, sells: 25, harvest_sells: 0 },
            Species::Moonshine => &SpeciesDef { id: "moonshine", name: "MOONSHINE SNAKE PLANT", days: 10.0, light: (0.15, 0.95), drinks: 0.4, likes: "ANY LIGHT, LITTLE WATER", harvest: None, tall: 0.42, packet: 0xb4cdb8, seed_price: 8, sells: 42, harvest_sells: 0 },
            Species::TricolorJade => &SpeciesDef { id: "jadetricolor", name: "TRICOLOR JADE", days: 11.0, light: (0.45, 1.0), drinks: 0.4, likes: "BRIGHT LIGHT, LITTLE WATER", harvest: None, tall: 0.33, packet: 0xe8c0a8, seed_price: 9, sells: 46, harvest_sells: 0 },
            Species::Haworthia => &SpeciesDef { id: "haworthia", name: "ZEBRA HAWORTHIA", days: 9.0, light: (0.35, 0.95), drinks: 0.4, likes: "MEDIUM LIGHT, LITTLE WATER", harvest: None, tall: 0.1, packet: 0x3a5a3a, seed_price: 5, sells: 28, harvest_sells: 0 },
            Species::Agave => &SpeciesDef { id: "agave", name: "VARIEGATED AGAVE", days: 12.0, light: (0.6, 1.0), drinks: 0.25, likes: "FULL SUN, HARDLY ANY WATER", harvest: None, tall: 0.2, packet: 0xf0dc78, seed_price: 9, sells: 48, harvest_sells: 0 },
            Species::Crocus => &SpeciesDef { id: "crocus", name: "CROCUS", days: 5.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.12, packet: 0x7a4ac8, seed_price: 3, sells: 16, harvest_sells: 0 },
            Species::Lily => &SpeciesDef { id: "lily", name: "STARGAZER LILY", days: 8.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("LILIES", 0.6)), tall: 0.48, packet: 0xe86a98, seed_price: 7, sells: 36, harvest_sells: 11 },
            Species::StripedCanna => &SpeciesDef { id: "canna", name: "STRIPED CANNA", days: 8.0, light: (0.6, 1.0), drinks: 1.5, likes: "FULL SUN, LOTS OF WATER", harvest: None, tall: 0.52, packet: 0xf2762a, seed_price: 7, sells: 36, harvest_sells: 0 },
            Species::BellPepper => &SpeciesDef { id: "pepper", name: "BELL PEPPER", days: 8.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: Some(("BELL PEPPERS", 0.72)), tall: 0.48, packet: 0xf2c01e, seed_price: 3, sells: 26, harvest_sells: 10 },
            Species::Spinach => &SpeciesDef { id: "spinach", name: "SPINACH", days: 4.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: Some(("SPINACH", 0.38)), tall: 0.13, packet: 0x1f5f2a, seed_price: 2, sells: 13, harvest_sells: 6 },
            Species::RedCabbage => &SpeciesDef { id: "cabbage", name: "RED CABBAGE", days: 7.0, light: (0.45, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: Some(("RED CABBAGE", 0.14)), tall: 0.16, packet: 0x7a3270, seed_price: 2, sells: 24, harvest_sells: 14 },
            Species::Beet => &SpeciesDef { id: "beet", name: "BEETROOT", days: 6.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("BEETS", 0.12)), tall: 0.22, packet: 0x7a1a3a, seed_price: 2, sells: 19, harvest_sells: 11 },
            Species::Zinnia => &SpeciesDef { id: "zinnia", name: "ZINNIA", days: 5.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: Some(("ZINNIAS", 0.6)), tall: 0.34, packet: 0xf0508a, seed_price: 2, sells: 17, harvest_sells: 7 },
            Species::Pansy => &SpeciesDef { id: "pansy", name: "PANSY", days: 4.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.16, packet: 0x5a2ab0, seed_price: 2, sells: 13, harvest_sells: 0 },
            Species::Cosmos => &SpeciesDef { id: "cosmos", name: "COSMOS", days: 5.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("COSMOS FLOWERS", 0.6)), tall: 0.42, packet: 0xe86aa8, seed_price: 2, sells: 17, harvest_sells: 7 },
            Species::Coleus => &SpeciesDef { id: "coleus", name: "COLEUS", days: 5.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.27, packet: 0xb01a3e, seed_price: 4, sells: 22, harvest_sells: 0 },
            Species::Geranium => &SpeciesDef { id: "geranium", name: "VARIEGATED GERANIUM", days: 7.0, light: (0.45, 1.0), drinks: 0.6, likes: "BRIGHT LIGHT, LET IT DRY OUT", harvest: Some(("GERANIUMS", 0.64)), tall: 0.28, packet: 0xe0283a, seed_price: 5, sells: 28, harvest_sells: 9 },
            Species::Maidenhair => &SpeciesDef { id: "maidenhair", name: "MAIDENHAIR FERN", days: 7.0, light: (0.2, 0.8), drinks: 1.5, likes: "LOW LIGHT, ALWAYS DAMP", harvest: None, tall: 0.24, packet: 0x86c05a, seed_price: 6, sells: 31, harvest_sells: 0 },
            Species::BirdsNest => &SpeciesDef { id: "birdsnest", name: "BIRD'S NEST FERN", days: 8.0, light: (0.2, 0.8), drinks: 1.25, likes: "LOW LIGHT, DAMP SOIL", harvest: None, tall: 0.27, packet: 0xa4d45a, seed_price: 6, sells: 32, harvest_sells: 0 },
            Species::SilverLace => &SpeciesDef { id: "silverlace", name: "SILVER LACE FERN", days: 7.0, light: (0.2, 0.8), drinks: 1.25, likes: "LOW LIGHT, DAMP SOIL", harvest: None, tall: 0.24, packet: 0xe6eee0, seed_price: 6, sells: 32, harvest_sells: 0 },
            Species::PinkPrincess => &SpeciesDef { id: "pinkprincess", name: "PINK PRINCESS", days: 12.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: None, tall: 0.3, packet: 0xf09ab8, seed_price: 24, sells: 122, harvest_sells: 0 },
            Species::PrayerPlant => &SpeciesDef { id: "prayer", name: "PRAYER PLANT", days: 7.0, light: (0.2, 0.8), drinks: 1.25, likes: "LOW LIGHT, DAMP SOIL", harvest: None, tall: 0.18, packet: 0xe0344a, seed_price: 6, sells: 32, harvest_sells: 0 },
            Species::PolkaDot => &SpeciesDef { id: "polkadot", name: "POLKA DOT PLANT", days: 5.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.2, packet: 0xf0a0b8, seed_price: 4, sells: 22, harvest_sells: 0 },
            Species::TricolorHoya => &SpeciesDef { id: "hoya", name: "TRICOLOR HOYA", days: 10.0, light: (0.45, 1.0), drinks: 0.4, likes: "BRIGHT LIGHT, LITTLE WATER", harvest: None, tall: 0.16, packet: 0xf0b0b8, seed_price: 11, sells: 58, harvest_sells: 0 },
            Species::Stromanthe => &SpeciesDef { id: "stromanthe", name: "STROMANTHE TRIOSTAR", days: 9.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.33, packet: 0xa02a4e, seed_price: 12, sells: 62, harvest_sells: 0 },
            Species::WhiteAlocasia => &SpeciesDef { id: "alocasiaalbo", name: "VARIEGATED ALOCASIA", days: 12.0, light: (0.45, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: None, tall: 0.4, packet: 0xe8f0dc, seed_price: 26, sells: 132, harvest_sells: 0 },
            Species::Pear => &SpeciesDef { id: "pear", name: "PEAR TREE", days: 13.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: Some(("PEARS", 0.7)), tall: 0.84, packet: 0xe6d04a, seed_price: 11, sells: 62, harvest_sells: 15 },
            Species::Pomegranate => &SpeciesDef { id: "pomegranate", name: "POMEGRANATE", days: 12.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("POMEGRANATES", 0.7)), tall: 0.72, packet: 0xc0242e, seed_price: 13, sells: 70, harvest_sells: 18 },
            Species::Jacaranda => &SpeciesDef { id: "jacaranda", name: "JACARANDA", days: 14.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: None, tall: 0.88, packet: 0x7a66d0, seed_price: 14, sells: 82, harvest_sells: 0 },
            Species::Lilac => &SpeciesDef { id: "lilac", name: "LILAC", days: 9.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: Some(("LILAC", 0.66)), tall: 0.5, packet: 0xa878d0, seed_price: 7, sells: 38, harvest_sells: 11 },
            Species::Raspberry => &SpeciesDef { id: "raspberry", name: "RASPBERRY", days: 7.0, light: (0.45, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: Some(("RASPBERRIES", 0.66)), tall: 0.46, packet: 0xd81e4a, seed_price: 5, sells: 30, harvest_sells: 11 },
            Species::Grape => &SpeciesDef { id: "grape", name: "GRAPE VINE", days: 10.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("GRAPES", 0.72)), tall: 0.78, packet: 0x4a2458, seed_price: 9, sells: 50, harvest_sells: 16 },
            Species::Bougainvillea => &SpeciesDef { id: "bougainvillea", name: "BOUGAINVILLEA", days: 9.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: None, tall: 0.74, packet: 0xd41e84, seed_price: 8, sells: 44, harvest_sells: 0 },
            Species::Wisteria => &SpeciesDef { id: "wisteria", name: "WISTERIA", days: 12.0, light: (0.6, 1.0), drinks: 1.0, likes: "FULL SUN, SOME WATER", harvest: None, tall: 0.8, packet: 0x9a82d8, seed_price: 12, sells: 66, harvest_sells: 0 },
            Species::GoldenBarrel => &SpeciesDef { id: "goldenbarrel", name: "GOLDEN BARREL CACTUS", days: 13.0, light: (0.6, 1.0), drinks: 0.25, likes: "FULL SUN, HARDLY ANY WATER", harvest: None, tall: 0.15, packet: 0xf0c84a, seed_price: 10, sells: 54, harvest_sells: 0 },
            Species::Iris => &SpeciesDef { id: "iris", name: "BEARDED IRIS", days: 6.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: Some(("IRISES", 0.62)), tall: 0.36, packet: 0x6a4ac0, seed_price: 4, sells: 24, harvest_sells: 9 },
            Species::Allium => &SpeciesDef { id: "allium", name: "GIANT ALLIUM", days: 6.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: None, tall: 0.42, packet: 0xa05ac8, seed_price: 5, sells: 28, harvest_sells: 0 },
            Species::Corn => &SpeciesDef { id: "corn", name: "SWEET CORN", days: 7.0, light: (0.6, 1.0), drinks: 1.5, likes: "FULL SUN, LOTS OF WATER", harvest: Some(("CORN", 0.3)), tall: 0.76, packet: 0xf6cc3a, seed_price: 2, sells: 24, harvest_sells: 12 },
            Species::Pumpkin => &SpeciesDef { id: "pumpkin", name: "PUMPKIN", days: 9.0, light: (0.6, 1.0), drinks: 1.5, likes: "FULL SUN, LOTS OF WATER", harvest: Some(("PUMPKINS", 0.5)), tall: 0.24, packet: 0xee7a1c, seed_price: 3, sells: 36, harvest_sells: 20 },
            Species::Broccoli => &SpeciesDef { id: "broccoli", name: "BROCCOLI", days: 6.0, light: (0.45, 1.0), drinks: 1.25, likes: "BRIGHT LIGHT, DAMP SOIL", harvest: Some(("BROCCOLI", 0.4)), tall: 0.24, packet: 0x2f6a3a, seed_price: 2, sells: 20, harvest_sells: 11 },
            Species::Peony => &SpeciesDef { id: "peony", name: "PEONY", days: 9.0, light: (0.45, 1.0), drinks: 1.0, likes: "BRIGHT LIGHT, SOME WATER", harvest: Some(("PEONIES", 0.64)), tall: 0.34, packet: 0xe86a98, seed_price: 8, sells: 42, harvest_sells: 13 },
            Species::Foxglove => &SpeciesDef { id: "foxglove", name: "FOXGLOVE", days: 7.0, light: (0.35, 0.95), drinks: 1.25, likes: "MEDIUM LIGHT, DAMP SOIL", harvest: None, tall: 0.52, packet: 0xc858a8, seed_price: 4, sells: 26, harvest_sells: 0 },
            Species::PampasGrass => &SpeciesDef { id: "pampas", name: "PAMPAS GRASS", days: 8.0, light: (0.6, 1.0), drinks: 0.6, likes: "FULL SUN, LET IT DRY OUT", harvest: None, tall: 0.64, packet: 0xfbf6e8, seed_price: 6, sells: 34, harvest_sells: 0 },
            Species::LemonBalm => &SpeciesDef { id: "lemonbalm", name: "LEMON BALM", days: 5.0, light: (0.35, 0.95), drinks: 1.0, likes: "MEDIUM LIGHT, SOME WATER", harvest: Some(("LEMON BALM", 0.5)), tall: 0.22, packet: 0xa4d058, seed_price: 2, sells: 14, harvest_sells: 5 },
            Species::AutumnFern => &SpeciesDef { id: "autumnfern", name: "AUTUMN FERN", days: 7.0, light: (0.2, 0.8), drinks: 1.25, likes: "LOW LIGHT, DAMP SOIL", harvest: None, tall: 0.25, packet: 0xe0803a, seed_price: 6, sells: 33, harvest_sells: 0 },
            Species::CorpseFlower => &SpeciesDef { id: "corpseflower", name: "CORPSE FLOWER", days: 16.0, light: (0.35, 0.95), drinks: 1.5, likes: "MEDIUM LIGHT, ALWAYS DAMP", harvest: None, tall: 0.56, packet: 0x6a1230, seed_price: 30, sells: 160, harvest_sells: 0 },
        }
    }

    pub fn by_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.def().id == id)
    }

    /// Whether it is a tree that is too large for a pot once it is a [sapling](SAPLING). (A parlor palm and a rubber tree stay small.)
    pub fn is_tree(self) -> bool {
        !matches!(self, Species::Palm | Species::RubberTree) && self.entry().chapter == Chapter::Trees
    }

    /// Whether it does well with its roots in water instead of soil: herbs, greens and some small fruit.
    pub fn likes_water(self) -> bool {
        match self {
            Species::Carrot | Species::Beet | Species::Corn | Species::Pumpkin | Species::Thyme | Species::Rosemary | Species::Oregano | Species::TricolorSage => false,
            Species::Strawberry | Species::Chili | Species::Lemongrass | Species::Papyrus | Species::Marigold | Species::Caladium => true,
            other => matches!(other.entry().chapter, Chapter::Herbs | Chapter::Vegetables),
        }
    }

    /// How many times larger than in a pot it is out in the open ground, at an age.
    pub fn spreads(self, kind: PotKind, age: f32) -> f32 {
        /// Those that are dressed from the ground up only grow larger; the others have a trunk under them as well.
        const GROWN: f32 = 3.2;
        const DRESSED: f32 = 5.2;
        mix(1.0, if self == Species::Pine { DRESSED } else { GROWN }, self.planted_out(kind, age))
    }

    /// How far a tree in the open ground is from a sapling to a whole one, 0 to 1. Nothing for all else.
    fn planted_out(self, kind: PotKind, age: f32) -> f32 {
        if kind.in_earth() && self.is_tree() { smooth((age - SAPLING) / (1.0 - SAPLING)) } else { 0.0 }
    }

    /// How high the trunk under the crown of a tree in the open ground is, at an age, in metres.
    pub fn trunk(self, kind: PotKind, age: f32) -> f32 {
        const WHOLE: f32 = 1.35;
        if self == Species::Pine { 0.0 } else { WHOLE * self.planted_out(kind, age) }
    }

    /// Whether it grows over the rim and down, rather than up.
    pub fn trails(self) -> bool {
        matches!(self, Species::Pothos | Species::Ivy | Species::CreepingJenny | Species::StringOfPearls
            | Species::MarbleQueen | Species::GlacierIvy | Species::Philodendron | Species::InchPlant | Species::TricolorHoya)
    }

    /// What it is doing at an age.
    pub fn stage(self, age: f32) -> &'static str {
        match (self, age) {
            (_, a) if a < 0.012 => "SEED, JUST SOWN",
            (_, a) if a < 0.05 => "SPROUTING",
            (_, a) if a < 0.15 => "SEEDLING",
            (tree, a) if tree.is_tree() && (SAPLING..0.62).contains(&a) => "SAPLING",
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
            (Species::PassionFlower | Species::DragonFruit | Species::Coffee | Species::Fig | Species::Cherry | Species::Avocado | Species::Mango | Species::Eggplant | Species::Cucumber, a) if a >= 1.0 => "RIPE FRUIT",
            (Species::PassionFlower | Species::DragonFruit | Species::Coffee | Species::Fig | Species::Cherry | Species::Avocado | Species::Mango | Species::Eggplant | Species::Cucumber, a) if a > 0.86 => "FRUIT RIPENING",
            (Species::Kale | Species::Chard | Species::Cilantro, a) if a >= 1.0 => "READY TO PICK",
            (Species::BatFlower | Species::Anthurium | Species::MothOrchid | Species::BirdOfParadise | Species::LivingStones | Species::Bromeliad | Species::KingProtea | Species::Magnolia | Species::Marigold | Species::Poppy, a) if a >= 1.0 => "IN FULL BLOOM",
            (Species::BatFlower | Species::Anthurium | Species::MothOrchid | Species::BirdOfParadise | Species::PassionFlower | Species::KingProtea | Species::Cherry | Species::Magnolia | Species::Marigold | Species::Poppy | Species::Eggplant | Species::Cucumber, a) if a > 0.74 => "FLOWERING",
            (Species::Orange | Species::Peach | Species::Holly | Species::BellPepper, a) if a >= 1.0 => "RIPE FRUIT",
            (Species::Orange | Species::Peach | Species::Holly | Species::BellPepper, a) if a > 0.86 => "FRUIT RIPENING",
            (Species::Spinach | Species::RedCabbage | Species::Beet | Species::Dill, a) if a >= 1.0 => "READY TO PICK",
            (Species::Camellia | Species::Hibiscus | Species::Clematis | Species::Crocus | Species::Lily | Species::StripedCanna | Species::Zinnia | Species::Pansy | Species::Cosmos | Species::Geranium, a) if a >= 1.0 => "IN FULL BLOOM",
            (Species::Camellia | Species::Hibiscus | Species::Clematis | Species::Crocus | Species::Lily | Species::StripedCanna | Species::Zinnia | Species::Pansy | Species::Cosmos | Species::Geranium, a) if a > 0.74 => "FLOWERING",
            (Species::Pear | Species::Pomegranate | Species::Raspberry | Species::Grape | Species::Pumpkin, a) if a >= 1.0 => "RIPE FRUIT",
            (Species::Pear | Species::Pomegranate | Species::Raspberry | Species::Grape | Species::Pumpkin, a) if a > 0.86 => "FRUIT RIPENING",
            (Species::Corn | Species::Broccoli | Species::LemonBalm, a) if a >= 1.0 => "READY TO PICK",
            (Species::Jacaranda | Species::Lilac | Species::Bougainvillea | Species::Wisteria | Species::GoldenBarrel | Species::Iris | Species::Allium | Species::Peony | Species::Foxglove | Species::PampasGrass | Species::CorpseFlower, a) if a >= 1.0 => "IN FULL BLOOM",
            (Species::Jacaranda | Species::Lilac | Species::Bougainvillea | Species::Wisteria | Species::GoldenBarrel | Species::Iris | Species::Allium | Species::Peony | Species::Foxglove | Species::PampasGrass | Species::CorpseFlower | Species::Pear | Species::Pomegranate | Species::Raspberry | Species::Grape | Species::Pumpkin, a) if a > 0.74 => "FLOWERING",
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
    /// How many times its usual size it is, as trees in the open ground are.
    pub spread: f32,
    /// How high the trunk under its crown is, if it is such a tree.
    pub trunk: f32,
    /// How untidy it has become, 0 to 1.
    pub over: f32,
    /// How brown, 0 to 1.
    pub brown: f32,
    /// What it can climb up.
    pub on: Option<Support>,
}

/// Which way round something with a number is turned, in radians. Numbers go up to thousands of millions, for what
/// guests sow: as an `f32` such a one has no room left for the angles between leaves that are added to it.
fn turn_of(seed: u32) -> f32 {
    (seed as f64 % std::f64::consts::TAU) as f32
}

impl State<'_> {
    /// Which way round this plant stands.
    fn turn(&self) -> f32 {
        turn_of(self.seed)
    }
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
        let (w, age, thin, seed) = (self.s.wilt, self.s.age, 1.0 - self.s.leggy * 0.3, self.s.turn());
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
        let (w, thin, seed) = (self.s.wilt, 1.0 - self.s.leggy * 0.3, self.s.turn());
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
        let (w, thin, seed, tall) = (self.s.wilt, 1.0 - self.s.leggy * 0.3, self.s.turn(), self.tall());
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
        let (w, thin, seed, tall) = (self.s.wilt, 1.0 - self.s.leggy * 0.3, self.s.turn(), self.tall());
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
        let (w, seed) = (self.s.wilt, self.s.turn());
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
        let (w, seed) = (self.s.wilt, self.s.turn());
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
        let (w, seed, tall, rim, wide) = (self.s.wilt, self.s.turn(), self.tall(), self.s.rim, self.s.wide);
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
    plant(&State { species, age: 1.0, seed: 5, wilt: 0.0, leggy: 0.0, dead: false, soil: high, rim: kind.def().height, wide: kind.inside(high), toward: Vec3::Z, ground: &ground, spread: 1.0, trunk: 0.0, over: 0.0, brown: 0.0, on: None })
}

/// The plant about the foot of its pot.
pub fn plant(s: &State) -> Pile {
    /// Before that nobody sees it.
    const SHOWS: f32 = 0.3;
    let mut pile = whole(s);
    wall::up(s, &mut pile);
    if s.over > SHOWS && !s.dead {
        crate::young::looks::untidy(&mut pile, (s.over - SHOWS) / (1.0 - SHOWS), s.seed, s.soil);
    }
    if s.brown > 0.0 && !s.dead {
        parch(&mut pile, s.brown);
    }
    pile
}

/// Lets leaves and flowers go brown, in blotches first and then all of them.
fn parch(pile: &mut Pile, brown: f32) {
    /// Blotches to a metre, and how much sooner some of it goes than the rest.
    const FINE: f32 = 34.0;
    const APART: f32 = 0.55;
    /// Something of the green is always left: quite brown is what is dead.
    const MOST: f32 = 0.9;
    let (straw, bark) = (hex(0xa8834a), hex(0x6b4524));
    for (look, shape) in pile.iter_mut() {
        let part = match look {
            Look::Leaf | Look::Petal => 1.0,
            Look::Stem => 0.5,
            _ => continue,
        };
        for (p, c) in shape.pos.iter().zip(&mut shape.col) {
            let q = Vec3::from_array(*p) * FINE;
            let late = (oz_core::noise::fbm(7, q.x + q.y * 0.7, q.z - q.y * 0.6, 2) * 0.5 + 0.5).clamp(0.0, 1.0) * APART;
            let gone = smooth(((brown * (1.0 + APART) - late) / (1.0 - APART * 0.5)).clamp(0.0, 1.0)) * part * MOST;
            let now = Vec3::new(c[0], c[1], c[2]);
            // (As light as it was, so that what lies in the shade stays there.)
            let to = now.lerp(straw.lerp(bark, brown), gone);
            (c[0], c[1], c[2]) = (to.x, to.y, to.z);
        }
    }
}

fn whole(s: &State) -> Pile {
    if s.trunk <= 0.0 {
        return bare(s);
    }
    // A whole tree: a trunk, and boughs that each bear as much as one in a pot does.
    /// One goes straight up, the rest lean out around it, so far.
    const BOUGHS: usize = 4;
    const LEANS: f32 = 0.62;
    const WHOLE: f32 = 1.35;
    let part = s.trunk / WHOLE;
    let bark = hex(0x6b5340);
    let mut all = Pile::new();
    let foot = Vec3::Y * s.soil;
    let sway = Vec3::new(s.turn().cos(), 0.0, s.turn().sin()) * 0.05 * part;
    let way = [foot, foot + Vec3::Y * s.trunk * 0.5 + sway, foot + Vec3::Y * s.trunk];
    all.entry(Look::Stem).or_default().tube(&crate::shape::curve(&way, 6), 12, None, |t| (0.062 - 0.02 * t + 0.03 * (1.0 - t).powi(6)) * (0.25 + 0.75 * part), |_| bark);
    for i in 0..BOUGHS {
        let yaw = s.turn() + i as f32 * TAU / (BOUGHS - 1) as f32;
        let (lean, size) = if i == 0 { (0.0, s.spread) } else { (LEANS * part, s.spread * 0.86 * smooth(part * 1.6)) };
        let turn = Quat::from_axis_angle(Vec3::new(yaw.cos(), 0.0, yaw.sin()), lean);
        // (The lower ones begin a little under the top, inside the trunk.)
        let at = foot + Vec3::Y * (s.trunk - if i == 0 { 0.04 } else { 0.1 + 0.05 * i as f32 } * part);
        let bough = bare(&State { seed: s.seed.wrapping_add(i as u32 * 101), soil: 0.0, rim: 0.0, spread: 1.0, trunk: 0.0, ..*s });
        for (look, mut shape) in bough {
            for (p, n) in shape.pos.iter_mut().zip(&mut shape.nor) {
                *p = (at + turn * Vec3::from_array(*p) * size).to_array();
                *n = (turn * Vec3::from_array(*n)).to_array();
            }
            for t in &mut shape.tan {
                let along = turn * Vec3::new(t[0], t[1], t[2]);
                *t = [along.x, along.y, along.z, t[3]];
            }
            all.entry(look).or_default().join(shape);
        }
    }
    all
}

/// The same without a trunk of its own.
fn bare(s: &State) -> Pile {
    let mut g = Grower { s, leaves: Shape::default(), stems: Shape::default(), petals: Shape::default(), fruit: Shape::default(), dice: Dice::new(s.seed.wrapping_mul(7919).wrapping_add(13)) };
    if !matches!(s.species, Species::SnakePlant | Species::Aloe | Species::Cactus | Species::Echeveria | Species::PricklyPear | Species::LivingStones | Species::Moonshine | Species::Haworthia | Species::Agave) && !matches!(s.species.entry().chapter, Chapter::Bulbs | Chapter::Grasses) {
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
        Species::PitcherPlant => g.pitcher_plant(),
        Species::VenusFlytrap => g.venus_flytrap(),
        Species::BatFlower => g.bat_flower(),
        Species::Anthurium => g.anthurium(),
        Species::MothOrchid => g.moth_orchid(),
        Species::BirdOfParadise => g.bird_of_paradise(),
        Species::PassionFlower => g.passion_flower(),
        Species::StaghornFern => g.staghorn_fern(),
        Species::DragonFruit => g.dragon_fruit(),
        Species::LivingStones => g.living_stones(),
        Species::Calathea => g.calathea(),
        Species::Alocasia => g.alocasia(),
        Species::Bromeliad => g.bromeliad(),
        Species::KingProtea => g.king_protea(),
        Species::Coffee => g.coffee(),
        Species::Fig => g.fig(),
        Species::Cherry => g.cherry(),
        Species::Avocado => g.avocado(),
        Species::Mango => g.mango(),
        Species::Magnolia => g.magnolia(),
        Species::Kale => g.kale(),
        Species::Chard => g.chard(),
        Species::Cilantro => g.cilantro(),
        Species::Eggplant => g.eggplant(),
        Species::Cucumber => g.cucumber(),
        Species::Marigold => g.marigold(),
        Species::Poppy => g.poppy(),
        Species::Orange => g.orange(),
        Species::Peach => g.peach(),
        Species::Ginkgo => g.ginkgo(),
        Species::RubberTree => g.rubber_tree(),
        Species::Camellia => g.camellia(),
        Species::Hibiscus => g.hibiscus(),
        Species::Croton => g.croton(),
        Species::Holly => g.holly(),
        Species::Oregano => g.oregano(),
        Species::TricolorSage => g.tricolor_sage(),
        Species::PineappleMint => g.pineapple_mint(),
        Species::Dill => g.dill(),
        Species::WhiteMonstera => g.white_monstera(),
        Species::MarbleQueen => g.marble_queen(),
        Species::GlacierIvy => g.glacier_ivy(),
        Species::Philodendron => g.philodendron(),
        Species::InchPlant => g.inch_plant(),
        Species::Clematis => g.clematis(),
        Species::ZebraGrass => g.zebra_grass(),
        Species::GoldenSedge => g.golden_sedge(),
        Species::BloodGrass => g.blood_grass(),
        Species::Moonshine => g.moonshine(),
        Species::TricolorJade => g.tricolor_jade(),
        Species::Haworthia => g.haworthia(),
        Species::Agave => g.agave(),
        Species::Crocus => g.crocus(),
        Species::Lily => g.lily(),
        Species::StripedCanna => g.striped_canna(),
        Species::BellPepper => g.bell_pepper(),
        Species::Spinach => g.spinach(),
        Species::RedCabbage => g.red_cabbage(),
        Species::Beet => g.beet(),
        Species::Zinnia => g.zinnia(),
        Species::Pansy => g.pansy(),
        Species::Cosmos => g.cosmos(),
        Species::Coleus => g.coleus(),
        Species::Geranium => g.geranium(),
        Species::Maidenhair => g.maidenhair(),
        Species::BirdsNest => g.birds_nest(),
        Species::SilverLace => g.silver_lace(),
        Species::PinkPrincess => g.pink_princess(),
        Species::PrayerPlant => g.prayer_plant(),
        Species::PolkaDot => g.polka_dot(),
        Species::TricolorHoya => g.tricolor_hoya(),
        Species::Stromanthe => g.stromanthe(),
        Species::WhiteAlocasia => g.white_alocasia(),
        Species::Pear => g.pear(),
        Species::Pomegranate => g.pomegranate(),
        Species::Jacaranda => g.jacaranda(),
        Species::Lilac => g.lilac(),
        Species::Raspberry => g.raspberry(),
        Species::Grape => g.grape(),
        Species::Bougainvillea => g.bougainvillea(),
        Species::Wisteria => g.wisteria(),
        Species::GoldenBarrel => g.golden_barrel(),
        Species::Iris => g.iris(),
        Species::Allium => g.allium(),
        Species::Corn => g.corn(),
        Species::Pumpkin => g.pumpkin(),
        Species::Broccoli => g.broccoli(),
        Species::Peony => g.peony(),
        Species::Foxglove => g.foxglove(),
        Species::PampasGrass => g.pampas_grass(),
        Species::LemonBalm => g.lemon_balm(),
        Species::AutumnFern => g.autumn_fern(),
        Species::CorpseFlower => g.corpse_flower(),
    }
    // Everything leans to the light; fat leaves hardly.
    let give = match s.species {
        trailing if trailing.trails() => 0.0,
        // What winds up a cane stays at it.
        Species::MorningGlory | Species::Jasmine | Species::PassionFlower | Species::Cucumber | Species::DragonFruit | Species::Clematis | Species::Grape | Species::Bougainvillea | Species::Wisteria => 0.0,
        Species::Echeveria | Species::PricklyPear | Species::Jade | Species::Boxwood | Species::Bamboo | Species::Pine | Species::LivingStones | Species::VenusFlytrap | Species::Bromeliad | Species::Kale | Species::TricolorJade | Species::Haworthia | Species::Agave | Species::Moonshine | Species::RedCabbage | Species::GoldenBarrel | Species::Broccoli | Species::CorpseFlower => 0.05,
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
            *p = [p[0] * s.spread, s.soil + (p[1] - s.soil) * s.spread, p[2] * s.spread];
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
        State { over: 0.0, brown: 0.0, on: None, species, age, seed: 5, wilt: 0.0, leggy: 0.0, dead: false, soil: 0.13, rim: 0.15, wide: 0.08, toward: Vec3::X, ground: &|_| 0.0, spread: 1.0, trunk: 0.0 }
    }

    #[test]
    fn all_plants_say_how_much_light_they_like() {
        for s in Species::ALL {
            assert!(Species::LIGHTS.iter().any(|l| s.def().likes.starts_with(l)), "{}", s.def().likes);
        }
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

    /// How far the leaves of a plant all go one way: 0 if they are all about it, 1 if they are in one heap.
    fn one_sided(s: &State) -> f32 {
        let pile = plant(s);
        let level: Vec<Vec3> = pile.values().flat_map(|x| &x.pos).map(|p| Vec3::new(p[0], 0.0, p[2])).collect();
        level.iter().sum::<Vec3>().length() / level.iter().map(|p| p.length()).sum::<f32>().max(1e-6)
    }

    /// What a friend sows has a number in the thousands of millions: its leaves once lay in one heap.
    #[test]
    fn leaves_go_all_round_whatever_the_number_of_a_plant() {
        let most = |species, age, seeds: &[u32]| seeds.iter().map(|seed| one_sided(&State { seed: *seed, ..state(species, age) })).fold(0.0, f32::max);
        let mut odd = Vec::new();
        for species in Species::ALL {
            for age in [0.3, 0.6, 1.0] {
                let small = most(species, age, &[1, 5, 977, 1954, 2931, 3908, 4885, 5862]);
                let large = most(species, age, &[20_000_001, 300_000_007, 1_500_000_011, 2_900_000_003, 4_100_000_009, u32::MAX]);
                if large > small + 0.2 {
                    odd.push(format!("{} AT {age}: {small:.2} {large:.2}", species.def().name));
                }
            }
        }
        assert!(odd.is_empty(), "{} {odd:#?}", odd.len());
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

    /// What a plant weighs in memory: there may be any number of them.
    #[test]
    fn plants_do_not_weigh_too_much() {
        let mut all: Vec<(usize, usize, &str)> = Species::ALL.into_iter().map(|s| {
            let pile = plant(&state(s, 1.0));
            (pile.values().map(|x| x.pos.len()).sum(), pile.values().map(|x| x.idx.len()).sum(), s.def().name)
        }).collect();
        all.sort_unstable();
        let mean = all.iter().map(|x| x.0).sum::<usize>() / all.len();
        println!("points: {mean} on average, {:?} at most", &all[all.len() - 12..]);
        println!("median {:?}; a pot {}", all[all.len() / 2], pot(PotKind::Terracotta).values().map(|x| x.pos.len()).sum::<usize>());
        assert!(mean < 40_000);
    }
}
