//! Shades, for plants that burn in full sun: cloth over a part of the yard, and blinds at the windows.

use super::{BRASS, Draws, Family, Mount, PINE, ShelfDef, ShelfKind, WALNUT, WHITE, turned};
use crate::shape::{Look, Shape, hex, mix};
use glam::{Vec2, Vec3};

const CREAM: u32 = 0xe9dfc8;
const CLAY: u32 = 0xc8704a;
const CANVAS: u32 = 0xd9cdb0;
const LINEN: u32 = 0xe4d8bd;
const IRON: u32 = 0x4a4c4e;
const SKY: u32 = 0x8fb4c8;
const SAGE: u32 = 0xa9b894;

/// Plants that are kept out of the sun: those in a box, about the middle of the back of what shades them.
#[derive(Clone, Copy, Debug)]
pub struct Shade {
    pub lo: Vec3,
    pub hi: Vec3,
    /// The part of the light that still comes through.
    pub lets: f32,
}

impl Shade {
    pub(super) fn turned(self, at: Vec3, turn: u8) -> Self {
        let (lo, hi) = turned(self.lo, self.hi, at, turn);
        Self { lo, hi, ..self }
    }

    pub fn covers(&self, p: Vec3) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all()
    }
}

const fn shade(id: &'static str, name: &'static str, about: &'static str, size: Vec3, mount: Mount, price: u32) -> ShelfDef {
    ShelfDef { id, name, about, size, family: Family::Shades, mount, price, glow: None, sites: &[], tank: 0.0 }
}

static PARASOL: ShelfDef = shade("parasol", "GARDEN PARASOL", "A ROUND ROOF OF CLOTH ON ONE POLE, FOR A GROUP OF POTS", Vec3::new(2.0, 2.3, 2.0), Mount::Ground, 22);
static FRAME: ShelfDef = shade("shadeframe", "SHADE FRAME", "CLOTH ON FOUR LEGS. IT FITS OVER A RAISED BED", Vec3::new(1.9, 1.84, 1.1), Mount::Ground, 28);
static SAIL: ShelfDef = shade("shadesail", "SHADE SAIL", "A LARGE SAIL ON FOUR POSTS, FOR A WHOLE PART OF THE YARD", Vec3::new(3.2, 2.35, 2.6), Mount::Ground, 55);
static BLIND: ShelfDef = shade("blind", "WINDOW SHADE", "HANGS AT A WINDOW, FOR THE PLANTS IN FRONT OF IT", Vec3::new(1.5, 0.8, 0.085), Mount::Wall, 14);
static WIDE: ShelfDef = shade("wideblind", "WIDE WINDOW SHADE", "HANGS AT A LARGE WINDOW, FOR THE PLANTS IN FRONT OF IT", Vec3::new(2.4, 0.8, 0.085), Mount::Wall, 22);
static HOOP: ShelfDef = shade("bedhoop", "FLOWER BED SHADE", "AN ARCH OVER ONE SQUARE OR ROUND BED. LOOK AT THE BED", Vec3::new(0.96, 1.5, 0.96), Mount::Ground, 12);
static LONG_HOOP: ShelfDef = shade("longbedhoop", "LONG FLOWER BED SHADE", "AN ARCH OVER ONE LONG BED. LOOK AT THE BED", Vec3::new(1.76, 1.5, 0.96), Mount::Ground, 18);
static FLOWER: ShelfDef = shade("flowershade", "FLOWER UMBRELLA", "A LITTLE UMBRELLA ON A BENT ARM: IT STANDS BEHIND A BED AND LEANS OVER IT", Vec3::new(0.9, 1.4, 0.95), Mount::Ground, 9);
static SMALL_PARASOL: ShelfDef = shade("smallparasol", "SMALL PARASOL", "FOR TWO OR THREE POTS ON THE DECK", Vec3::new(1.2, 1.7, 1.2), Mount::Ground, 14);
static PERGOLA: ShelfDef = shade("pergola", "GARDEN PERGOLA", "WOODEN SLATS ON FOUR POSTS: SUN AND SHADE IN STRIPES", Vec3::new(2.6, 2.35, 2.2), Mount::Ground, 75);
static SMALL_BLIND: ShelfDef = shade("smallblind", "SMALL WINDOW SHADE", "FOR A NARROW WINDOW, OR A PART OF A WIDE ONE", Vec3::new(0.9, 0.7, 0.085), Mount::Wall, 9);

/// How high the middle of the sail is, under its corners.
const SAGS: f32 = 0.22;
const POST: f32 = 0.045;
/// How thick the rods of a bed shade are, and how high its arch.
const ROD: f32 = 0.018;
const ARCH: f32 = 0.42;

impl ShelfKind {
    pub(super) fn shade_def(self) -> &'static ShelfDef {
        match self {
            ShelfKind::ShadeFrame => &FRAME,
            ShelfKind::ShadeSail => &SAIL,
            ShelfKind::Blind => &BLIND,
            ShelfKind::WideBlind => &WIDE,
            ShelfKind::BedHoop => &HOOP,
            ShelfKind::LongBedHoop => &LONG_HOOP,
            ShelfKind::FlowerShade => &FLOWER,
            ShelfKind::SmallParasol => &SMALL_PARASOL,
            ShelfKind::Pergola => &PERGOLA,
            ShelfKind::SmallBlind => &SMALL_BLIND,
            _ => &PARASOL,
        }
    }

    /// What it keeps the sun from, if it is a shade.
    pub(super) fn shade(self) -> Option<Shade> {
        /// Metres into the room that a blind is of use, and how far beside it.
        const INTO: f32 = 1.7;
        const BESIDE: f32 = 0.3;
        let def = self.def();
        let s = def.size;
        if def.family != Family::Shades {
            return None;
        }
        let (x, lets) = (s.x * 0.5, match self { ShelfKind::ShadeFrame | ShelfKind::ShadeSail => 0.55, ShelfKind::Pergola => 0.65, _ => 0.5 });
        Some(if def.mount == Mount::Wall {
            Shade { lo: Vec3::new(-x - BESIDE, -2.6, 0.0), hi: Vec3::new(x + BESIDE, 0.2, INTO), lets }
        } else {
            Shade { lo: Vec3::new(-x, -0.3, 0.0), hi: Vec3::new(x, s.y, s.z), lets }
        })
    }

    /// The parts that are in the way: cloth over the head is not.
    pub(super) fn poles(self, out: &mut Vec<(Vec3, Vec3, u32, Look)>) {
        let v = Vec3::new;
        let s = self.def().size;
        let (x, z) = (s.x * 0.5, s.z * 0.5);
        match self {
            ShelfKind::Parasol | ShelfKind::SmallParasol => {
                let foot = if self == ShelfKind::Parasol { 0.2 } else { 0.13 };
                out.push((v(-foot, 0.0, z - foot), v(foot, 0.07, z + foot), 0x8f8a80, Look::Stone));
                out.push((v(-0.02, 0.07, z - 0.02), v(0.02, s.y - 0.06, z + 0.02), WALNUT, Look::Wood));
            }
            ShelfKind::BedHoop | ShelfKind::LongBedHoop => {
                // As far up as its rods are straight.
                for a in [-x, x - ROD] {
                    for b in [0.0, s.z - ROD] {
                        out.push((v(a, 0.0, b), v(a + ROD, s.y - ARCH, b + ROD), IRON, Look::Metal));
                    }
                }
            }
            ShelfKind::FlowerShade => {
                out.push((v(-0.11, 0.0, 0.0), v(0.11, 0.02, 0.05), IRON, Look::Metal));
                out.push((v(-0.009, 0.02, 0.016), v(0.009, s.y - 0.3, 0.034), IRON, Look::Metal));
            }
            ShelfKind::Pergola => {
                const BEAM: f32 = 0.1;
                for a in [-x + 0.15, x - 0.15 - POST * 2.0] {
                    for b in [0.12, s.z - 0.12 - POST * 2.0] {
                        out.push((v(a, 0.0, b), v(a + POST * 2.0, s.y - BEAM * 1.5, b + POST * 2.0), WALNUT, Look::Wood));
                    }
                }
                for b in [0.14, s.z - 0.19] {
                    out.push((v(-x, s.y - BEAM * 1.5, b), v(x, s.y - BEAM * 0.5, b + 0.05), WALNUT, Look::Wood));
                }
            }
            ShelfKind::ShadeFrame | ShelfKind::ShadeSail => {
                let (wood, high) = if self == ShelfKind::ShadeFrame { (PINE, s.y - 0.04) } else { (WALNUT, s.y) };
                for a in [-x, x - POST] {
                    for b in [0.0, s.z - POST] {
                        out.push((v(a, 0.0, b), v(a + POST, high, b + POST), wood, Look::Wood));
                    }
                }
                if self == ShelfKind::ShadeFrame {
                    for b in [0.0, s.z - POST] {
                        out.push((v(-x + POST, high - 0.045, b + 0.008), v(x - POST, high - 0.005, b + POST - 0.008), wood, Look::Wood));
                    }
                }
            }
            _ => {
                // A board on the wall, the cloth, and the bar at its lower end.
                out.push((v(-x, -0.06, 0.0), v(x, 0.0, 0.085), WHITE, Look::Paint));
                out.push((v(-x + 0.03, 0.03 - s.y, 0.05), v(x - 0.03, -0.06, 0.055), LINEN, Look::Cloth));
                out.push((v(-x + 0.025, -s.y, 0.042), v(x - 0.025, 0.03 - s.y, 0.064), PINE, Look::Wood));
            }
        }
    }

    /// The cloth, and what holds it.
    pub(super) fn cloth(self, of: Draws) {
        let v = Vec3::new;
        let s = self.def().size;
        let (x, z) = (s.x * 0.5, s.z * 0.5);
        match self {
            ShelfKind::Parasol | ShelfKind::SmallParasol => {
                const RIBS: usize = 8;
                // How steep its roof is goes with how wide it is.
                let (edge, half) = (s.y - 0.44 * x, x * 0.5);
                let (colour, band) = if self == ShelfKind::Parasol { (CREAM, CLAY) } else { (SKY, CREAM) };
                of(Look::Cloth, &|c| {
                    c.lathe(v(0.0, 0.0, z), &[(0.0, s.y - 0.09), (half, s.y - 0.09 - 0.14 * x), (x - 0.01, edge), (x, edge + 0.006), (half, s.y - 0.075 - 0.14 * x), (0.0, s.y - 0.07)], hex(colour), RIBS * 4);
                    // A band around its edge.
                    c.lathe(v(0.0, 0.0, z), &[(x - 0.012, edge - 0.1 * x), (x - 0.004, edge - 0.1 * x), (x, edge + 0.006), (x - 0.012, edge)], hex(band), RIBS * 4);
                });
                of(Look::Wood, &|w| {
                    for i in 0..RIBS {
                        let (sin, cos) = (i as f32 / RIBS as f32 * std::f32::consts::TAU).sin_cos();
                        w.tube(&[v(0.0, s.y - 0.1, z), v(cos * half, s.y - 0.1 - 0.14 * x, z + sin * half), v(cos * (x - 0.02), edge - 0.008, z + sin * (x - 0.02))], 6, None, |_| 0.007, |_| hex(PINE));
                    }
                });
                of(Look::Metal, &|m| { m.ball(v(0.0, s.y - 0.045, z), 0.028, hex(BRASS), 16, 1.0); });
            }
            ShelfKind::BedHoop | ShelfKind::LongBedHoop => {
                // An arch from the front to the back, over rods that are bent like it.
                const PIECES: usize = 16;
                let at = |i: usize, out: f32| {
                    let (sin, cos) = (i as f32 / PIECES as f32 * std::f32::consts::PI).sin_cos();
                    (s.y - ARCH + sin * (ARCH + out), z - cos * (z + out))
                };
                of(Look::Metal, &|m| {
                    let rods = if self == ShelfKind::BedHoop { 2 } else { 3 };
                    for r in 0..rods {
                        let a = mix(-x + ROD * 0.5, x - ROD * 0.5, r as f32 / (rods - 1) as f32);
                        let line: Vec<Vec3> = (0..=PIECES).map(|i| { let (y, b) = at(i, -ROD * 0.5); v(a, y, b) }).collect();
                        m.tube(&line, 8, None, |_| ROD * 0.5, |_| hex(IRON));
                    }
                    // Two rails hold the ends of the cloth.
                    for b in [ROD * 0.5, s.z - ROD * 0.5] {
                        m.tube(&[v(-x + ROD * 0.5, s.y - ARCH, b), v(x - ROD * 0.5, s.y - ARCH, b)], 8, None, |_| ROD * 0.4, |_| hex(IRON));
                    }
                });
                of(Look::Cloth, &|c| {
                    for i in 0..PIECES {
                        let ((y0, z0), (y1, z1)) = (at(i, 0.006), at(i + 1, 0.006));
                        // (Seen from both sides, and brighter from below, where the sun comes through.)
                        for (out, glow) in [(1.0, 1.0), (-1.0, 1.9)] {
                            let n = v(0.0, z1 - z0, y0 - y1).normalize_or(Vec3::Y) * out;
                            let p = [v(-x, y0, z0), v(x, y0, z0), v(x, y1, z1), v(-x, y1, z1)].map(|p| c.point(p, n, Vec2::new(p.x, p.z), Vec3::X, hex(if i % 4 < 2 { CREAM } else { SAGE }) * glow));
                            if out > 0.0 { c.quad(p[3], p[2], p[1], p[0]) } else { c.quad(p[0], p[1], p[2], p[3]) }
                        }
                    }
                });
            }
            ShelfKind::FlowerShade => {
                const RIBS: usize = 8;
                let (wide, top, from) = (0.43, s.y - 0.02, 0.5);
                of(Look::Metal, &|m| {
                    m.tube(&crate::shape::curve(&[v(0.0, s.y - 0.32, 0.025), v(0.0, s.y - 0.08, 0.06), v(0.0, s.y, 0.25), v(0.0, top, from)], 8), 8, None, |_| 0.008, |_| hex(IRON));
                });
                of(Look::Cloth, &|c| {
                    c.lathe(v(0.0, top, from), &[(0.0, -0.02), (wide * 0.5, -0.07), (wide, -0.2), (wide, -0.195), (wide * 0.5, -0.06), (0.0, -0.008)], hex(CLAY), RIBS * 4);
                    c.lathe(v(0.0, top, from), &[(wide - 0.006, -0.24), (wide, -0.24), (wide + 0.002, -0.195), (wide - 0.006, -0.2)], hex(CREAM), RIBS * 4);
                });
            }
            ShelfKind::Pergola => of(Look::Wood, &|w| {
                const SLATS: usize = 12;
                for i in 0..SLATS {
                    let a = mix(-x + 0.06, x - 0.06, i as f32 / (SLATS - 1) as f32);
                    w.block(v(a - 0.022, s.y - 0.055, 0.0), v(a + 0.022, s.y, s.z), hex(0x8a6242), 0.003, false);
                }
            }),
            ShelfKind::ShadeFrame => of(Look::Cloth, &|c| {
                sheet(c, [v(-x - 0.02, s.y - 0.012, -0.02), v(x + 0.02, s.y - 0.012, s.z + 0.02)], 0.035, CANVAS);
                // It hangs down a little in front and behind.
                for b in [-0.022, s.z + 0.016] {
                    c.block(v(-x - 0.02, s.y - 0.13, b), v(x + 0.02, s.y - 0.01, b + 0.006), hex(CANVAS), 0.002, false);
                }
            }),
            ShelfKind::ShadeSail => {
                const IN: f32 = 0.16;
                of(Look::Cloth, &|c| sheet(c, [v(-x + IN, s.y - 0.1, IN), v(x - IN, s.y - 0.1, s.z - IN)], SAGS, CREAM));
                // A rope from every corner to its post.
                of(Look::Metal, &|m| {
                    for (a, b, near) in [(-1.0, 0.0, 1.0), (1.0, 0.0, 1.0), (-1.0, s.z, -1.0), (1.0, s.z, -1.0)] {
                        let post = v(a * (x - POST * 0.5), s.y - 0.05, b + near * POST * 0.5);
                        m.tube(&[post, v(a * (x - IN), s.y - 0.098, b + near * IN)], 6, None, |_| 0.005, |_| hex(IRON));
                    }
                });
            }
            _ => {}
        }
    }
}

/// A cloth held at its four corners: its middle hangs so much lower, and so do its edges, a little.
fn sheet(s: &mut Shape, [lo, hi]: [Vec3; 2], sags: f32, colour: u32) {
    const PIECES: usize = 14;
    const THICK: f32 = 0.005;
    /// Sun comes through it, so from below it is brighter than a board would be.
    const GLOWS: f32 = 2.6;
    let hangs = |t: f32| 1.0 - (t * 2.0 - 1.0).powi(2);
    let at = |i: usize, k: usize| {
        let (a, b) = (i as f32 / PIECES as f32, k as f32 / PIECES as f32);
        Vec3::new(mix(lo.x, hi.x, a), lo.y - sags * (0.35 * (hangs(a) + hangs(b)) + 0.3 * hangs(a) * hangs(b)), mix(lo.z, hi.z, b))
    };
    let stand = s.stand;
    for over in [true, false] {
        let first = s.pos.len() as u32;
        for i in 0..=PIECES {
            for k in 0..=PIECES {
                let (i0, i1, k0, k1) = (i.saturating_sub(1), (i + 1).min(PIECES), k.saturating_sub(1), (k + 1).min(PIECES));
                let p = stand.point(at(i, k) - if over { Vec3::ZERO } else { Vec3::Y * THICK });
                let across = stand.point(at(i1, k)) - stand.point(at(i0, k));
                let up = (stand.point(at(i, k1)) - stand.point(at(i, k0))).cross(across).normalize_or(Vec3::Y);
                let side = across.normalize_or(Vec3::X);
                s.pos.push(p.to_array());
                s.nor.push(if over { up } else { -up }.to_array());
                s.uv.push([p.x, p.z]);
                s.tan.push([side.x, side.y, side.z, 1.0]);
                s.col.push((hex(colour) * if over { 1.0 } else { GLOWS }).extend(1.0).to_array());
            }
        }
        let row = PIECES as u32 + 1;
        for i in 0..PIECES as u32 {
            for k in 0..PIECES as u32 {
                let a = first + i * row + k;
                let (b, c, d) = (a + 1, a + row, a + row + 1);
                s.idx.extend(if over { [a, b, c, b, d, c] } else { [a, c, b, b, c, d] });
            }
        }
    }
}
