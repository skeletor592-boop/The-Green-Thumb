//! Shades, for plants that burn in full sun: cloth over a part of the yard, and blinds at the windows.

use super::{BRASS, Draws, Family, Mount, PINE, ShelfDef, ShelfKind, WALNUT, WHITE, turned};
use crate::shape::{Look, Shape, hex, mix};
use glam::Vec3;

const CREAM: u32 = 0xe9dfc8;
const CLAY: u32 = 0xc8704a;
const CANVAS: u32 = 0xd9cdb0;
const LINEN: u32 = 0xe4d8bd;
const IRON: u32 = 0x4a4c4e;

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
    ShelfDef { id, name, about, size, family: Family::Shades, mount, price, hooks: &[], glow: None, sites: &[], tank: 0.0 }
}

static PARASOL: ShelfDef = shade("parasol", "GARDEN PARASOL", "A ROUND ROOF OF CLOTH ON ONE POLE, FOR A GROUP OF POTS", Vec3::new(2.0, 2.3, 2.0), Mount::Ground, 22);
static FRAME: ShelfDef = shade("shadeframe", "SHADE FRAME", "CLOTH ON FOUR LEGS. IT FITS OVER A RAISED BED", Vec3::new(1.9, 1.84, 1.1), Mount::Ground, 28);
static SAIL: ShelfDef = shade("shadesail", "SHADE SAIL", "A LARGE SAIL ON FOUR POSTS, FOR A WHOLE PART OF THE YARD", Vec3::new(3.2, 2.35, 2.6), Mount::Ground, 55);
static BLIND: ShelfDef = shade("blind", "WINDOW SHADE", "HANGS AT A WINDOW, FOR THE PLANTS IN FRONT OF IT", Vec3::new(1.5, 0.8, 0.085), Mount::Wall, 14);
static WIDE: ShelfDef = shade("wideblind", "WIDE WINDOW SHADE", "HANGS AT A LARGE WINDOW, FOR THE PLANTS IN FRONT OF IT", Vec3::new(2.4, 0.8, 0.085), Mount::Wall, 22);

/// How high the middle of the sail is, under its corners.
const SAGS: f32 = 0.22;
const POST: f32 = 0.045;

impl ShelfKind {
    pub(super) fn shade_def(self) -> &'static ShelfDef {
        match self {
            ShelfKind::ShadeFrame => &FRAME,
            ShelfKind::ShadeSail => &SAIL,
            ShelfKind::Blind => &BLIND,
            ShelfKind::WideBlind => &WIDE,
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
        let (x, lets) = (s.x * 0.5, match self { ShelfKind::ShadeFrame | ShelfKind::ShadeSail => 0.55, _ => 0.5 });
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
            ShelfKind::Parasol => {
                out.push((v(-0.2, 0.0, z - 0.2), v(0.2, 0.07, z + 0.2), 0x8f8a80, Look::Stone));
                out.push((v(-0.02, 0.07, z - 0.02), v(0.02, s.y - 0.06, z + 0.02), WALNUT, Look::Wood));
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
            ShelfKind::Parasol => {
                const EDGE: f32 = 1.86;
                const RIBS: usize = 8;
                of(Look::Cloth, &|c| {
                    c.lathe(v(0.0, 0.0, z), &[(0.0, s.y - 0.09), (0.5, s.y - 0.23), (x - 0.01, EDGE), (x, EDGE + 0.006), (0.5, s.y - 0.215), (0.0, s.y - 0.07)], hex(CREAM), RIBS * 4);
                    // A band around its edge.
                    c.lathe(v(0.0, 0.0, z), &[(x - 0.012, EDGE - 0.1), (x - 0.004, EDGE - 0.1), (x, EDGE + 0.006), (x - 0.012, EDGE)], hex(CLAY), RIBS * 4);
                });
                of(Look::Wood, &|w| {
                    for i in 0..RIBS {
                        let (sin, cos) = (i as f32 / RIBS as f32 * std::f32::consts::TAU).sin_cos();
                        w.tube(&[v(0.0, s.y - 0.1, z), v(cos * 0.5, s.y - 0.24, z + sin * 0.5), v(cos * (x - 0.02), EDGE - 0.008, z + sin * (x - 0.02))], 6, None, |_| 0.007, |_| hex(PINE));
                    }
                });
                of(Look::Metal, &|m| { m.ball(v(0.0, s.y - 0.045, z), 0.028, hex(BRASS), 16, 1.0); });
            }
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
