//! Raised beds: modules of two sizes, four heights and two makes that are set side by side, and sown in
//! like the beds of the yard.

use super::{Draws, Family, Mount, ShelfDef};
use crate::shape::{Dice, Look, hex};
use glam::Vec3;

/// What its walls are of.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Make {
    Timber,
    Stone,
}

/// How long it is: one module, or two.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Span {
    Square,
    Long,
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
const SPANS: [Span; 2] = [Span::Square, Span::Long];
const RISES: [Rise; 4] = [Rise::Low, Rise::Knee, Rise::Hip, Rise::Waist];
/// How far under its rim the soil is, in metres.
const UNDER_RIM: f32 = 0.04;

const fn bed(id: &'static str, name: &'static str, about: &'static str, size: Vec3, price: u32) -> ShelfDef {
    ShelfDef { id, name, about, size, family: Family::Beds, mount: Mount::Ground, price, hooks: &[], glow: None, sites: &[], tank: 0.0 }
}

/// In the order of [`Bed::ALL`].
static DEFS: [ShelfDef; 16] = [
    bed("bed-timber-square-low", "TIMBER SQUARE, ANKLE HIGH", "ANKLE HIGH: A NEAT EDGE FOR FLOWERS. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.25, 0.8), 9),
    bed("bed-timber-square-knee", "TIMBER SQUARE, KNEE HIGH", "KNEE HIGH: DEEP SOIL FOR VEGETABLES. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.45, 0.8), 13),
    bed("bed-timber-square-hip", "TIMBER SQUARE, HIP HIGH", "HIP HIGH: HARDLY ANY BENDING. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.7, 0.8), 18),
    bed("bed-timber-square-waist", "TIMBER SQUARE, WAIST HIGH", "WAIST HIGH: GARDEN STANDING UP. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.95, 0.8), 24),
    bed("bed-timber-long-low", "TIMBER BED, ANKLE HIGH", "ANKLE HIGH: A NEAT EDGE FOR FLOWERS. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.25, 0.8), 14),
    bed("bed-timber-long-knee", "TIMBER BED, KNEE HIGH", "KNEE HIGH: DEEP SOIL FOR VEGETABLES. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.45, 0.8), 20),
    bed("bed-timber-long-hip", "TIMBER BED, HIP HIGH", "HIP HIGH: HARDLY ANY BENDING. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.7, 0.8), 28),
    bed("bed-timber-long-waist", "TIMBER BED, WAIST HIGH", "WAIST HIGH: GARDEN STANDING UP. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.95, 0.8), 36),
    bed("bed-stone-square-low", "STONE SQUARE, ANKLE HIGH", "ANKLE HIGH: A NEAT EDGE FOR FLOWERS. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.25, 0.8), 14),
    bed("bed-stone-square-knee", "STONE SQUARE, KNEE HIGH", "KNEE HIGH: DEEP SOIL FOR VEGETABLES. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.45, 0.8), 21),
    bed("bed-stone-square-hip", "STONE SQUARE, HIP HIGH", "HIP HIGH: HARDLY ANY BENDING. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.7, 0.8), 29),
    bed("bed-stone-square-waist", "STONE SQUARE, WAIST HIGH", "WAIST HIGH: GARDEN STANDING UP. BEDS CLICK TOGETHER", Vec3::new(0.8, 0.95, 0.8), 38),
    bed("bed-stone-long-low", "STONE BED, ANKLE HIGH", "ANKLE HIGH: A NEAT EDGE FOR FLOWERS. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.25, 0.8), 22),
    bed("bed-stone-long-knee", "STONE BED, KNEE HIGH", "KNEE HIGH: DEEP SOIL FOR VEGETABLES. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.45, 0.8), 32),
    bed("bed-stone-long-hip", "STONE BED, HIP HIGH", "HIP HIGH: HARDLY ANY BENDING. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.7, 0.8), 45),
    bed("bed-stone-long-waist", "STONE BED, WAIST HIGH", "WAIST HIGH: GARDEN STANDING UP. BEDS CLICK TOGETHER", Vec3::new(1.6, 0.95, 0.8), 58),
];

impl Bed {
    /// By make, then size, then height.
    pub const ALL: [Bed; 16] = {
        let mut all = [Bed { make: Make::Timber, span: Span::Square, rise: Rise::Low }; 16];
        let mut i = 0;
        while i < all.len() {
            all[i] = Bed { make: MAKES[i / 8], span: SPANS[i / 4 % 2], rise: RISES[i % 4] };
            i += 1;
        }
        all
    };

    pub(super) fn def(self) -> &'static ShelfDef {
        &DEFS[self.make as usize * 8 + self.span as usize * 4 + self.rise as usize]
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
        const SOIL: u32 = 0x4a3427;
        let v = Vec3::new;
        let (s, wall) = (self.def().size, self.wall());
        let x = s.x * 0.5;
        let (colour, look) = match self.make {
            Make::Timber => (0xa9784a, Look::Wood),
            Make::Stone => (0xa39c90, Look::Stone),
        };
        let (lo, hi) = self.soil();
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
}
