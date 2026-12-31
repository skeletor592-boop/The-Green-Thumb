//! What the player puts up in the house: shelves to stand pots on, hooks to hang them from, and grow
//! lights. Each is boxes along the axes, so that they are in the way, and hold pots, as the furniture
//! of the house does.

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
    CeilingHook,
    WallHook,
    Rail,
    LampStrip,
    LampStand,
    LampBar,
}

/// What it is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Family {
    Shelves,
    Hooks,
    Lights,
}

impl Family {
    pub fn name(self) -> &'static str {
        match self {
            Family::Shelves => "SHELVES",
            Family::Hooks => "HOOKS",
            Family::Lights => "GROW LIGHTS",
        }
    }

    /// Its kinds, by their places among all.
    pub fn kinds(self) -> impl Iterator<Item = usize> {
        (0..ShelfKind::ALL.len()).filter(move |i| ShelfKind::ALL[*i].def().family == self)
    }
}

/// What it is fixed to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mount {
    Floor,
    Wall,
    Ceiling,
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
    /// Where pots can be hung.
    hooks: &'static [Vec3],
    glow: Option<Glow>,
}

const OAK: u32 = 0xb98a58;
const PINE: u32 = 0xd2ab78;
const WALNUT: u32 = 0x6e4a30;
const WHITE: u32 = 0xf2eee6;
const IRON: u32 = 0x4a4c4e;
const BRASS: u32 = 0xb58d4e;

impl ShelfKind {
    /// (Their order goes over the wire. New ones go last.)
    pub const ALL: [ShelfKind; 13] = [
        ShelfKind::SmallWall, ShelfKind::LongWall, ShelfKind::Stand, ShelfKind::Bench, ShelfKind::Steps, ShelfKind::Rack, ShelfKind::Tall,
        ShelfKind::CeilingHook, ShelfKind::WallHook, ShelfKind::Rail, ShelfKind::LampStrip, ShelfKind::LampStand, ShelfKind::LampBar,
    ];

    pub fn def(self) -> &'static ShelfDef {
        const fn v(x: f32, y: f32, z: f32) -> Vec3 {
            Vec3::new(x, y, z)
        }
        match self {
            ShelfKind::SmallWall => const { &ShelfDef { id: "small", name: "SMALL WALL SHELF", about: "HANGS ON A WALL, HOLDS TWO SMALL POTS", size: v(0.6, 0.16, 0.24), family: Family::Shelves, mount: Mount::Wall, price: 8, hooks: &[], glow: None } },
            ShelfKind::LongWall => const { &ShelfDef { id: "long", name: "LONG WALL SHELF", about: "HANGS ON A WALL, HOLDS FOUR OR FIVE POTS", size: v(1.3, 0.2, 0.3), family: Family::Shelves, mount: Mount::Wall, price: 15, hooks: &[], glow: None } },
            ShelfKind::Stand => const { &ShelfDef { id: "stand", name: "PLANT STAND", about: "STANDS ANYWHERE, HOLDS ONE LARGE POT", size: v(0.42, 0.6, 0.42), family: Family::Shelves, mount: Mount::Floor, price: 12, hooks: &[], glow: None } },
            ShelfKind::Bench => const { &ShelfDef { id: "bench", name: "LOW BENCH", about: "STANDS ON THE FLOOR, GOOD UNDER A WINDOW", size: v(1.4, 0.45, 0.42), family: Family::Shelves, mount: Mount::Floor, price: 20, hooks: &[], glow: None } },
            ShelfKind::Steps => const { &ShelfDef { id: "steps", name: "PLANT STEPS", about: "THREE STEPS, LIGHT FOR EVERY POT", size: v(1.1, 0.75, 0.87), family: Family::Shelves, mount: Mount::Floor, price: 28, hooks: &[], glow: None } },
            ShelfKind::Rack => const { &ShelfDef { id: "rack", name: "STEEL RACK", about: "FOUR OPEN BOARDS ON STEEL LEGS", size: v(1.1, 1.36, 0.4), family: Family::Shelves, mount: Mount::Floor, price: 38, hooks: &[], glow: None } },
            ShelfKind::Tall => const { &ShelfDef { id: "tall", name: "TALL BOOKCASE", about: "FIVE BOARDS, AS HIGH AS YOU ARE", size: v(0.95, 1.86, 0.36), family: Family::Shelves, mount: Mount::Floor, price: 45, hooks: &[], glow: None } },
            ShelfKind::CeilingHook => const { &ShelfDef { id: "hook", name: "CEILING HOOK", about: "ONE HANGING POT, ANYWHERE UNDER A CEILING", size: v(0.07, 0.035, 0.07), family: Family::Hooks, mount: Mount::Ceiling, price: 3, hooks: &[v(0.0, 0.0, 0.035)], glow: None } },
            ShelfKind::WallHook => const { &ShelfDef { id: "bracket", name: "WALL HOOK", about: "HANGS A POT IN FRONT OF A WALL, BESIDE A WINDOW", size: v(0.06, 0.2, 0.28), family: Family::Hooks, mount: Mount::Wall, price: 5, hooks: &[v(0.0, -0.015, 0.25)], glow: None } },
            ShelfKind::Rail => const { &ShelfDef { id: "rail", name: "HANGING RAIL", about: "THREE HANGING POTS IN A ROW, FROM A CEILING", size: v(1.0, 0.035, 0.05), family: Family::Hooks, mount: Mount::Ceiling, price: 12, hooks: &[v(-0.4, 0.0, 0.025), v(0.0, 0.0, 0.025), v(0.4, 0.0, 0.025)], glow: None } },
            ShelfKind::LampStrip => const { &ShelfDef { id: "strip", name: "GROW LIGHT STRIP", about: "ON A WALL, FOR THE SHELF UNDER IT", size: v(0.7, 0.05, 0.14), family: Family::Lights, mount: Mount::Wall, price: 18, hooks: &[], glow: Some(Glow { at: v(0.0, -0.055, 0.1), reach: 1.3 }) } },
            ShelfKind::LampStand => const { &ShelfDef { id: "lamp", name: "GROW LIGHT STAND", about: "STANDS ON THE FLOOR AND SHINES DOWN BEFORE IT", size: v(0.32, 1.56, 0.62), family: Family::Lights, mount: Mount::Floor, price: 30, hooks: &[], glow: Some(Glow { at: v(0.0, 1.49, 0.4), reach: 1.9 }) } },
            ShelfKind::LampBar => const { &ShelfDef { id: "bar", name: "GROW LIGHT BAR", about: "HANGS FROM THE CEILING, OVER A WHOLE TABLE", size: v(1.1, 0.72, 0.18), family: Family::Lights, mount: Mount::Ceiling, price: 42, hooks: &[], glow: Some(Glow { at: v(0.0, -0.73, 0.09), reach: 2.4 }) } },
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
            ShelfKind::CeilingHook => {
                out.push((v(-0.03, -0.012, 0.005), v(0.03, 0.0, 0.065), BRASS, Look::Metal));
                out.push((v(-0.006, -0.034, 0.029), v(0.006, -0.012, 0.041), BRASS, Look::Metal));
            }
            ShelfKind::WallHook => {
                out.push((v(-0.022, -s.y, 0.0), v(0.022, 0.0, 0.01), IRON, Look::Metal));
                out.push((v(-0.008, -0.015, 0.01), v(0.008, 0.0, 0.27), IRON, Look::Metal));
                // A brace under the arm, in steps.
                for i in 0..5 {
                    let k = i as f32 * 0.026;
                    out.push((v(-0.006, -0.17 + k, 0.01 + k), v(0.006, -0.135 + k, 0.036 + k), IRON, Look::Metal));
                }
                out.push((v(-0.008, 0.0, 0.258), v(0.008, 0.018, 0.27), IRON, Look::Metal));
            }
            ShelfKind::Rail => {
                out.push((v(-x, -0.02, 0.01), v(x, 0.0, 0.04), WALNUT, Look::Wood));
                for hook in self.def().hooks {
                    out.push((v(hook.x - 0.006, -0.034, 0.019), v(hook.x + 0.006, -0.02, 0.031), BRASS, Look::Metal));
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
        }
        out
    }

    /// What it looks like, about the middle of its back.
    pub fn pile(self, turn: u8) -> Pile {
        let mut pile = Pile::new();
        for (lo, hi, colour, look) in self.boxes() {
            let shape = pile.entry(look).or_default();
            shape.stand = stand(Vec3::ZERO, turn);
            shape.block(lo, hi, hex(colour), 0.004, false);
        }
        pile
    }

    /// The part that shines, if there is one: lamps in rows, just under what holds them.
    pub fn shine(self, turn: u8) -> Option<Shape> {
        let glow = self.def().glow?;
        let mut shape = Shape { stand: stand(Vec3::ZERO, turn), ..Default::default() };
        let half = self.def().size.x * 0.5 - 0.03;
        const ROWS: [f32; 2] = [-0.028, 0.028];
        for z in ROWS {
            shape.block(glow.at + Vec3::new(-half, 0.002, z - 0.013), glow.at + Vec3::new(half, 0.011, z + 0.013), Vec3::ONE, 0.0, false);
        }
        Some(shape)
    }

    /// The box about all of it.
    pub fn hull(self, at: Vec3, turn: u8) -> (Vec3, Vec3) {
        let s = self.def().size;
        let (low, high) = if self.def().mount == Mount::Floor { (0.0, s.y) } else { (-s.y, 0.0) };
        turned(Vec3::new(-s.x * 0.5, low, 0.0), Vec3::new(s.x * 0.5, high, s.z), at, turn)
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

/// One that was put up.
#[derive(Clone, Debug, PartialEq)]
pub struct Shelf {
    pub id: u32,
    pub kind: ShelfKind,
    /// The middle of its back: on the floor, or level with its board on a wall.
    pub at: Vec3,
    pub turn: u8,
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

    /// Where cords of hanging pots can be fixed.
    pub fn hooks(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.kind.def().hooks.iter().map(|h| stand(self.at, self.turn).point(*h))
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
            assert_eq!(ShelfKind::by_id(kind.def().id), Some(kind));
            assert_eq!(kind.def().hooks.is_empty(), kind.def().family != Family::Hooks);
            assert_eq!(kind.shine(0).is_some(), kind.def().family == Family::Lights);
            for turn in 0..4 {
                let shelf = Shelf { id: 1, kind, at: Vec3::new(3.0, 1.0, 5.0), turn };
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
