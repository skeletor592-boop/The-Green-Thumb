//! Raised beds: modules of two sizes, four heights and two makes that are set side by side, and round ones of
//! two sizes for trees and shrubs.

use super::{Draws, Family, Mount, ShelfDef};
use crate::shape::{Dice, Look, Stand, hex};
use glam::Vec3;

/// What its walls are of.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Make {
    Timber,
    Stone,
}

/// How large it is: one module or two, or round.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Span {
    Square,
    Long,
    Round,
    WideRound,
}

/// How high it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Rise {
    Low,
    Knee,
    Hip,
    Waist,
}

/// One kind of raised bed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Bed {
    pub make: Make,
    pub span: Span,
    pub rise: Rise,
}

const MAKES: [Make; 2] = [Make::Timber, Make::Stone];
const SPANS: [Span; 4] = [Span::Square, Span::Long, Span::Round, Span::WideRound];
const RISES: [Rise; 4] = [Rise::Low, Rise::Knee, Rise::Hip, Rise::Waist];
const SOIL: u32 = 0x4a3427;
/// How far under its rim the soil is, in metres.
const UNDER_RIM: f32 = 0.04;

const fn bed(id: &'static str, name: &'static str, about: &'static str, size: Vec3, price: u32) -> ShelfDef {
    ShelfDef { id, name, about, size, family: Family::Beds, mount: Mount::Ground, price, glow: None, sites: &[], tank: 0.0 }
}

/// In the order of [`Bed::ALL`].
static DEFS: [ShelfDef; 32] = [
    bed("bed-timber-square-low", "TIMBER SQUARE, ANKLE HIGH", "ANKLE HIGH: A NEAT EDGE FOR FLOWERS. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.25, 0.8), 9),
    bed("bed-timber-square-knee", "TIMBER SQUARE, KNEE HIGH", "KNEE HIGH: DEEP SOIL FOR VEGETABLES. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.45, 0.8), 13),
    bed("bed-timber-square-hip", "TIMBER SQUARE, HIP HIGH", "HIP HIGH: HARDLY ANY BENDING. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.7, 0.8), 18),
    bed("bed-timber-square-waist", "TIMBER SQUARE, WAIST HIGH", "WAIST HIGH: GARDEN STANDING UP. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.95, 0.8), 24),
    bed("bed-timber-long-low", "TIMBER BED, ANKLE HIGH", "ANKLE HIGH: A NEAT EDGE FOR FLOWERS. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.25, 0.8), 14),
    bed("bed-timber-long-knee", "TIMBER BED, KNEE HIGH", "KNEE HIGH: DEEP SOIL FOR VEGETABLES. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.45, 0.8), 20),
    bed("bed-timber-long-hip", "TIMBER BED, HIP HIGH", "HIP HIGH: HARDLY ANY BENDING. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.7, 0.8), 28),
    bed("bed-timber-long-waist", "TIMBER BED, WAIST HIGH", "WAIST HIGH: GARDEN STANDING UP. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.95, 0.8), 36),
    bed("bed-timber-round-low", "ROUND TIMBER BED, ANKLE HIGH", "A RING FOR A TREE OR A SHRUB.", Vec3::new(0.9, 0.25, 0.9), 11),
    bed("bed-timber-round-knee", "ROUND TIMBER BED, KNEE HIGH", "DEEP SOIL FOR A TREE OR A SHRUB.", Vec3::new(0.9, 0.45, 0.9), 16),
    bed("bed-timber-round-hip", "ROUND TIMBER BED, HIP HIGH", "A SHRUB IN IT STANDS AT EYE LEVEL.", Vec3::new(0.9, 0.7, 0.9), 22),
    bed("bed-timber-round-waist", "ROUND TIMBER BED, WAIST HIGH", "WAIST HIGH AND ROUND: REACH IT FROM EVERY SIDE.", Vec3::new(0.9, 0.95, 0.9), 30),
    bed("bed-timber-wide-low", "WIDE ROUND TIMBER BED, ANKLE HIGH", "A RING FOR A TREE OR A SHRUB.", Vec3::new(1.5, 0.25, 1.5), 20),
    bed("bed-timber-wide-knee", "WIDE ROUND TIMBER BED, KNEE HIGH", "DEEP SOIL FOR A TREE OR A SHRUB.", Vec3::new(1.5, 0.45, 1.5), 29),
    bed("bed-timber-wide-hip", "WIDE ROUND TIMBER BED, HIP HIGH", "A SHRUB IN IT STANDS AT EYE LEVEL.", Vec3::new(1.5, 0.7, 1.5), 40),
    bed("bed-timber-wide-waist", "WIDE ROUND TIMBER BED, WAIST HIGH", "WAIST HIGH AND ROUND: REACH IT FROM EVERY SIDE.", Vec3::new(1.5, 0.95, 1.5), 52),
    bed("bed-stone-square-low", "STONE SQUARE, ANKLE HIGH", "ANKLE HIGH: A NEAT EDGE FOR FLOWERS. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.25, 0.8), 14),
    bed("bed-stone-square-knee", "STONE SQUARE, KNEE HIGH", "KNEE HIGH: DEEP SOIL FOR VEGETABLES. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.45, 0.8), 21),
    bed("bed-stone-square-hip", "STONE SQUARE, HIP HIGH", "HIP HIGH: HARDLY ANY BENDING. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.7, 0.8), 29),
    bed("bed-stone-square-waist", "STONE SQUARE, WAIST HIGH", "WAIST HIGH: GARDEN STANDING UP. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.95, 0.8), 38),
    bed("bed-stone-long-low", "STONE BED, ANKLE HIGH", "ANKLE HIGH: A NEAT EDGE FOR FLOWERS. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.25, 0.8), 22),
    bed("bed-stone-long-knee", "STONE BED, KNEE HIGH", "KNEE HIGH: DEEP SOIL FOR VEGETABLES. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.45, 0.8), 32),
    bed("bed-stone-long-hip", "STONE BED, HIP HIGH", "HIP HIGH: HARDLY ANY BENDING. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.7, 0.8), 45),
    bed("bed-stone-long-waist", "STONE BED, WAIST HIGH", "WAIST HIGH: GARDEN STANDING UP. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.95, 0.8), 58),
    bed("bed-stone-round-low", "ROUND STONE BED, ANKLE HIGH", "A RING FOR A TREE OR A SHRUB.", Vec3::new(0.9, 0.25, 0.9), 17),
    bed("bed-stone-round-knee", "ROUND STONE BED, KNEE HIGH", "DEEP SOIL FOR A TREE OR A SHRUB.", Vec3::new(0.9, 0.45, 0.9), 25),
    bed("bed-stone-round-hip", "ROUND STONE BED, HIP HIGH", "A SHRUB IN IT STANDS AT EYE LEVEL.", Vec3::new(0.9, 0.7, 0.9), 35),
    bed("bed-stone-round-waist", "ROUND STONE BED, WAIST HIGH", "WAIST HIGH AND ROUND: REACH IT FROM EVERY SIDE.", Vec3::new(0.9, 0.95, 0.9), 46),
    bed("bed-stone-wide-low", "WIDE ROUND STONE BED, ANKLE HIGH", "A RING FOR A TREE OR A SHRUB.", Vec3::new(1.5, 0.25, 1.5), 31),
    bed("bed-stone-wide-knee", "WIDE ROUND STONE BED, KNEE HIGH", "DEEP SOIL FOR A TREE OR A SHRUB.", Vec3::new(1.5, 0.45, 1.5), 45),
    bed("bed-stone-wide-hip", "WIDE ROUND STONE BED, HIP HIGH", "A SHRUB IN IT STANDS AT EYE LEVEL.", Vec3::new(1.5, 0.7, 1.5), 62),
    bed("bed-stone-wide-waist", "WIDE ROUND STONE BED, WAIST HIGH", "WAIST HIGH AND ROUND: REACH IT FROM EVERY SIDE.", Vec3::new(1.5, 0.95, 1.5), 80),
];

impl Bed {
    /// By make, then size, then height.
    pub const ALL: [Bed; 32] = {
        let mut all = [Bed { make: Make::Timber, span: Span::Square, rise: Rise::Low }; 32];
        let mut i = 0;
        while i < all.len() {
            all[i] = Bed { make: MAKES[i / 16], span: SPANS[i / 4 % 4], rise: RISES[i % 4] };
            i += 1;
        }
        all
    };

    pub(super) fn def(self) -> &'static ShelfDef {
        &DEFS[self.make as usize * 16 + self.span as usize * 4 + self.rise as usize]
    }

    pub fn round(self) -> bool {
        matches!(self.span, Span::Round | Span::WideRound)
    }

    /// What its walls look like.
    fn walls(self) -> (u32, Look) {
        match self.make {
            Make::Timber => (0xa9784a, Look::Wood),
            Make::Stone => (0xa39c90, Look::Stone),
        }
    }

    /// How thick its walls are.
    fn wall(self) -> f32 {
        match self.make {
            Make::Timber => 0.035,
            Make::Stone => 0.07,
        }
    }

    /// The soil in it, from corner to corner, about the middle of its back.
    pub(super) fn soil(self) -> (Vec3, Vec3) {
        let (s, wall) = (self.def().size, self.wall());
        (Vec3::new(-s.x * 0.5 + wall, 0.0, wall), Vec3::new(s.x * 0.5 - wall, s.y - UNDER_RIM, s.z - wall))
    }

    pub(super) fn boxes(self, out: &mut Vec<(Vec3, Vec3, u32, Look)>) {
        let v = Vec3::new;
        let (s, wall) = (self.def().size, self.wall());
        let x = s.x * 0.5;
        let (colour, look) = self.walls();
        let (lo, hi) = self.soil();
        if self.round() {
            // In slices: of each the soil, and the wall on both sides of it.
            const SLICES: usize = 8;
            for i in 0..SLICES {
                let at = |i: usize| (i as f32 / SLICES as f32 * 2.0 - 1.0) * x;
                let (from, to) = (at(i), at(i + 1));
                let deep = |r: f32| (r * r - ((from + to) * 0.5).powi(2)).max(0.0).sqrt();
                let (out_to, in_to) = (deep(x), deep(x - wall));
                if in_to > 0.0 {
                    out.push((v(from, 0.0, x - in_to), v(to, hi.y, x + in_to), SOIL, Look::Soil));
                }
                for (a, b) in [(-out_to, -in_to), (in_to, out_to)] {
                    out.push((v(from, 0.0, x + a), v(to, s.y, x + b), colour, look));
                }
            }
            return;
        }
        out.push((lo, hi, SOIL, Look::Soil));
        for (from, to) in [(0.0, wall), (s.z - wall, s.z)] {
            out.push((v(-x, 0.0, from), v(x, s.y, to), colour, look));
        }
        for (from, to) in [(-x, wall - x), (x - wall, x)] {
            out.push((v(from, 0.0, wall), v(to, s.y, s.z - wall), colour, look));
        }
    }

    /// The gaps between its boards or stones, its posts, and crumbs on the soil.
    pub(super) fn adorn(self, of: Draws) {
        /// How far a line stands out from its wall, so as not to flicker with it.
        const PROUD: f32 = 0.0012;
        let v = Vec3::new;
        let s = self.def().size;
        let x = s.x * 0.5;
        if self.round() {
            return self.ring(of);
        }
        let (course, dark) = match self.make {
            Make::Timber => (0.145, 0x5e4026),
            Make::Stone => (0.11, 0x6e685f),
        };
        let courses = (s.y / course).round().max(1.0) as usize;
        let each = s.y / courses as f32;
        of(Look::Paint, &|shape| {
            const LINE: f32 = 0.003;
            for i in 1..courses {
                let y = i as f32 * each;
                shape.block(v(-x - PROUD, y - LINE, -PROUD), v(x + PROUD, y + LINE, s.z + PROUD), hex(dark), 0.0, false);
            }
            if self.make == Make::Stone {
                // Every other row begins with half a stone.
                const STONE: f32 = 0.27;
                for i in 0..courses {
                    let (from, to) = (i as f32 * each, (i + 1) as f32 * each);
                    let first = if i % 2 == 0 { STONE } else { STONE * 0.5 };
                    for (long, along) in [(s.x, true), (s.z, false)] {
                        let many = ((long - first) / STONE).ceil() as usize;
                        for n in 0..many {
                            let at = first + n as f32 * STONE;
                            let (lo, hi) = if along { (v(at - x - LINE, from, -PROUD), v(at - x + LINE, to, s.z + PROUD)) } else { (v(-x - PROUD, from, at - LINE), v(x + PROUD, to, at + LINE)) };
                            // (Only as deep as the walls: not across the soil.)
                            let under = to.min(s.y - UNDER_RIM - 0.006);
                            if under > from {
                                shape.block(lo, hi.with_y(under), hex(dark), 0.0, false);
                            }
                        }
                    }
                }
            }
        });
        if self.make == Make::Timber {
            of(Look::Wood, &|shape| {
                const POST: f32 = 0.05;
                for a in [-x - 0.004, x + 0.004 - POST] {
                    for b in [-0.004, s.z + 0.004 - POST] {
                        shape.block(v(a, 0.0, b), v(a + POST, s.y + 0.008, b + POST), hex(0x8a5f38), 0.004, false);
                    }
                }
            });
        }
        let (lo, hi) = self.soil();
        of(Look::Soil, &|shape| {
            const CRUMBS: usize = 70;
            let mut dice = Dice::new(self.def().price + 3);
            for _ in 0..CRUMBS {
                let at = v(lo.x + dice.roll() * (hi.x - lo.x), hi.y, lo.z + dice.roll() * (hi.z - lo.z));
                shape.ball(at, 0.004 + dice.roll() * 0.011, hex(0x3c2a1e), 7, 0.6);
            }
        });
    }

    /// All of a round one: staves in two hoops of iron, or stones in courses, and the soil in them.
    fn ring(self, of: Draws) {
        let s = self.def().size;
        let (r, wall, middle) = (s.x * 0.5, self.wall(), Vec3::new(0.0, 0.0, s.z * 0.5));
        let (colour, look) = self.walls();
        // (How long and how high one stone or stave is.)
        let (long, high) = match self.make {
            Make::Timber => (0.085, s.y),
            Make::Stone => (0.24, s.y / (s.y / 0.115).round().max(1.0)),
        };
        let many = (std::f32::consts::TAU * r / long).round() as usize;
        of(look, &|shape| {
            let stand = shape.stand;
            let mut dice = Dice::new(self.def().price);
            for course in 0..(s.y / high).round() as usize {
                for i in 0..many {
                    let turn = (i as f32 + if course % 2 == 1 { 0.5 } else { 0.0 }) / many as f32 * std::f32::consts::TAU;
                    shape.stand = stand.and(&Stand::turned(middle, turn, 0.0));
                    let half = (r * (std::f32::consts::PI / many as f32).tan()) - 0.001;
                    let shade = 0.9 + dice.roll() * 0.18;
                    let (from, to) = (course as f32 * high, (course + 1) as f32 * high);
                    let round = if self.make == Make::Stone { 0.008 } else { 0.004 };
                    shape.block(Vec3::new(-half, from, r - wall), Vec3::new(half, to, r - 0.002), hex(colour) * shade, round, false);
                }
            }
            shape.stand = stand;
        });
        if self.make == Make::Timber {
            of(Look::Metal, &|shape| {
                const HOOP: f32 = 0.028;
                for y in [s.y * 0.22, s.y * 0.78] {
                    shape.lathe(middle, &[(r - 0.004, y - HOOP * 0.5), (r + 0.003, y - HOOP * 0.5), (r + 0.003, y + HOOP * 0.5), (r - 0.004, y + HOOP * 0.5)], hex(0x3c3a38), many);
                }
            });
        }
        let top = s.y - UNDER_RIM;
        of(Look::Soil, &|shape| {
            const CRUMBS: f32 = 90.0;
            shape.lathe(middle, &[(r - wall, top), (r * 0.5, top + 0.004), (0.0, top + 0.006)], hex(SOIL), 40);
            let mut dice = Dice::new(self.def().price + 3);
            for _ in 0..(CRUMBS * s.x) as usize {
                let (a, far) = (dice.roll() * std::f32::consts::TAU, dice.roll().sqrt() * (r - wall));
                shape.ball(middle + Vec3::new(a.cos() * far, top, a.sin() * far), 0.004 + dice.roll() * 0.011, hex(0x3c2a1e), 7, 0.6);
            }
        });
    }
}
