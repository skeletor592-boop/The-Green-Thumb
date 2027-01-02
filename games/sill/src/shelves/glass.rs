//! The greenhouse, in pieces that click together: bays of glass one behind the other, as many as one
//! likes, a wall or a door at each end, and what stands in it. Pieces with fewer glass sides make it wider.

use super::{Draws, Family, Mount, ShelfDef, ShelfKind, turned};
use crate::shape::{Look, Shape, hex};
use glam::{Vec2, Vec3};

const WHITE: u32 = 0xeef0ea;
const CEDAR: u32 = 0xa9744a;
const STEEL: u32 = 0x8a9196;
const TRAY: u32 = 0x2f3a36;
const MAT: u32 = 0xc4552f;
/// What the panes are tinted with.
const PANE: u32 = 0xd6ece4;

/// How wide every piece is, how long a bay, and how high it is at its sides and in its middle. (Somebody who walks
/// through stays under the sides' height.)
const WIDE: f32 = 2.4;
const LONG: f32 = 1.2;
const EAVES: f32 = 1.92;
const RIDGE: f32 = 2.55;
/// How thick the frame and a pane are, and how high the boards under the panes.
const FRAME: f32 = 0.05;
const THIN: f32 = 0.012;
const SKIRT: f32 = 0.3;
/// How deep an end is, and how wide its doorway.
const END: f32 = 0.05;
const DOORWAY: f32 = 1.1;
/// The propagator: how high its tray stands, and how high its lid reaches over that.
const TRAY_HIGH: f32 = 0.62;
const LID: f32 = 0.42;

const fn piece(id: &'static str, name: &'static str, about: &'static str, size: Vec3, price: u32) -> ShelfDef {
    ShelfDef { id, name, about, size, family: Family::Glass, mount: Mount::Ground, price, glow: None, sites: &[], tank: 0.0 }
}

static BAY: ShelfDef = piece("glassbay", "GREENHOUSE BAY", "ONE PIECE OF A GREENHOUSE, GLASS ON BOTH SIDES. PUT MORE BEHIND IT TO MAKE IT LONGER", Vec3::new(WIDE, RIDGE, LONG), 60);
static SIDE: ShelfDef = piece("glassside", "GREENHOUSE SIDE BAY", "GLASS ON ONE SIDE ONLY. TWO OF THEM SIDE BY SIDE ARE TWICE AS WIDE", Vec3::new(WIDE, RIDGE, LONG), 52);
static OPEN: ShelfDef = piece("glassopen", "GREENHOUSE MIDDLE BAY", "ONLY POSTS AND A ROOF, TO GO BETWEEN TWO SIDE BAYS", Vec3::new(WIDE, RIDGE, LONG), 44);
static WALL: ShelfDef = piece("glassend", "GREENHOUSE END WALL", "CLOSES ONE END OF A GREENHOUSE", Vec3::new(WIDE, RIDGE, END), 30);
static DOOR: ShelfDef = piece("glassdoor", "GREENHOUSE END WITH DOOR", "AN END WITH A WAY IN", Vec3::new(WIDE, RIDGE, END), 38);
static BENCH: ShelfDef = piece("glassbench", "GREENHOUSE BENCH", "SLATS FOR POTS, AND AS MANY ON THE BOARD BELOW. TWO ROWS FIT IN A BAY", Vec3::new(1.2, 0.78, 0.6), 26);
static WARM: ShelfDef = piece("propagator", "HEATED PROPAGATOR", "WARM BELOW AND MOIST UNDER ITS LID: CUTTINGS ROOT TWICE AS FAST ON IT. ALSO FOR INDOORS", Vec3::new(0.96, TRAY_HIGH + LID, 0.5), 48);

impl ShelfKind {
    pub(super) fn glass_def(self) -> &'static ShelfDef {
        match self {
            ShelfKind::GlassSide => &SIDE,
            ShelfKind::GlassOpen => &OPEN,
            ShelfKind::GlassEnd => &WALL,
            ShelfKind::GlassDoor => &DOOR,
            ShelfKind::GlassBench => &BENCH,
            ShelfKind::Propagator => &WARM,
            _ => &BAY,
        }
    }

    /// Whether it has a roof of glass.
    pub fn is_bay(self) -> bool {
        matches!(self, ShelfKind::GlassBay | ShelfKind::GlassSide | ShelfKind::GlassOpen)
    }

    /// Whether it is a part of the greenhouse itself, which is stood about things rather than beside them.
    pub fn is_glass(self) -> bool {
        self.is_bay() || matches!(self, ShelfKind::GlassEnd | ShelfKind::GlassDoor)
    }

    /// What is warm and moist around it, from corner to corner.
    pub(super) fn humid(self) -> Option<(Vec3, Vec3)> {
        let s = self.def().size;
        let x = s.x * 0.5;
        if self.is_bay() {
            Some((Vec3::new(-x, -0.3, 0.0), Vec3::new(x, s.y, s.z)))
        } else if self == ShelfKind::Propagator {
            Some((Vec3::new(-x, TRAY_HIGH - 0.05, 0.0), Vec3::new(x, TRAY_HIGH + LID, s.z)))
        } else {
            None
        }
    }

    /// The parts that are in the way: posts, boards and panes. The roof is over everybody's head.
    pub(super) fn panes(self, out: &mut Vec<(Vec3, Vec3, u32, Look)>) {
        let v = Vec3::new;
        let s = self.def().size;
        let x = s.x * 0.5;
        // A wall of glass over boards, in a frame: from one corner to the other along the wall.
        let mut wall = |lo: Vec2, hi: Vec2| {
            let (a, b) = (v(lo.x, 0.0, lo.y), v(hi.x, 0.0, hi.y));
            let middle = (a + b) * 0.5;
            let half = (b - a) * 0.5;
            let thin = |t: f32| if half.x > half.z { v(half.x, 0.0, t) } else { v(t, 0.0, half.z) };
            out.push((middle - thin(FRAME * 0.3), (middle + thin(FRAME * 0.3)).with_y(SKIRT), CEDAR, Look::Wood));
            out.push(((middle - thin(THIN * 0.5)).with_y(SKIRT), (middle + thin(THIN * 0.5)).with_y(EAVES - FRAME), PANE, Look::Glass));
        };
        match self {
            ShelfKind::GlassBay | ShelfKind::GlassSide | ShelfKind::GlassOpen => {
                if self != ShelfKind::GlassOpen {
                    wall(Vec2::new(-x, FRAME), Vec2::new(FRAME - x, s.z - FRAME));
                }
                if self == ShelfKind::GlassBay {
                    wall(Vec2::new(x - FRAME, FRAME), Vec2::new(x, s.z - FRAME));
                }
                for a in [-x, x - FRAME] {
                    for b in [0.0, s.z - FRAME] {
                        out.push((v(a, 0.0, b), v(a + FRAME, EAVES, b + FRAME), WHITE, Look::Paint));
                    }
                    out.push((v(a, EAVES - FRAME, FRAME), v(a + FRAME, EAVES, s.z - FRAME), WHITE, Look::Paint));
                }
            }
            ShelfKind::GlassEnd => {
                wall(Vec2::new(FRAME - x, 0.0), Vec2::new(-FRAME * 0.5, s.z));
                wall(Vec2::new(FRAME * 0.5, 0.0), Vec2::new(x - FRAME, s.z));
                for a in [-x, -FRAME * 0.5, x - FRAME] {
                    out.push((v(a, 0.0, 0.0), v(a + FRAME, EAVES, s.z), WHITE, Look::Paint));
                }
            }
            ShelfKind::GlassDoor => {
                let door = DOORWAY * 0.5;
                wall(Vec2::new(FRAME - x, 0.0), Vec2::new(-door - FRAME, s.z));
                wall(Vec2::new(door + FRAME, 0.0), Vec2::new(x - FRAME, s.z));
                for a in [-x, -door - FRAME, door, x - FRAME] {
                    out.push((v(a, 0.0, 0.0), v(a + FRAME, EAVES, s.z), WHITE, Look::Paint));
                }
            }
            ShelfKind::GlassBench => {
                const SLATS: usize = 6;
                let wide = s.z / SLATS as f32;
                for (y, rim) in [(s.y, 0.0), (0.28, 0.05)] {
                    for i in 0..SLATS {
                        out.push((v(-x + rim, y - 0.025, i as f32 * wide), v(x - rim, y, (i + 1) as f32 * wide - 0.012), CEDAR, Look::Wood));
                    }
                }
                super::legs(out, s, 0.035, s.y - 0.025, (STEEL, Look::Metal));
                for b in [0.012, s.z - 0.042] {
                    out.push((v(-x + 0.045, s.y - 0.06, b), v(x - 0.045, s.y - 0.025, b + 0.03), STEEL, Look::Metal));
                }
            }
            _ => {
                // A tray on legs, with a mat in it that is warm.
                out.push((v(-x, TRAY_HIGH - 0.05, 0.0), v(x, TRAY_HIGH - 0.006, s.z), TRAY, Look::Paint));
                out.push((v(-x + 0.03, TRAY_HIGH - 0.006, 0.03), v(x - 0.03, TRAY_HIGH, s.z - 0.03), MAT, Look::Cloth));
                super::legs(out, s, 0.03, TRAY_HIGH - 0.05, (STEEL, Look::Metal));
                out.push((v(-x + 0.04, 0.18, 0.03), v(x - 0.04, 0.2, s.z - 0.03), CEDAR, Look::Wood));
                // The box with the switch.
                out.push((v(x - 0.16, TRAY_HIGH - 0.13, s.z - 0.06), v(x - 0.06, TRAY_HIGH - 0.05, s.z - 0.01), WHITE, Look::Paint));
            }
        }
    }

    /// Everything over one's head, and the lid of the propagator.
    pub(super) fn glazing(self, of: Draws) {
        let v = Vec3::new;
        let s = self.def().size;
        let x = s.x * 0.5;
        match self {
            ShelfKind::GlassBay | ShelfKind::GlassSide | ShelfKind::GlassOpen => {
                let (rise, run) = (RIDGE - 0.03 - EAVES, x);
                of(Look::Paint, &|w| {
                    w.block(v(-FRAME * 0.5, RIDGE - 0.07, 0.0), v(FRAME * 0.5, RIDGE, s.z), hex(WHITE), 0.004, false);
                    for side in [-1.0, 1.0] {
                        for z in [FRAME * 0.5, s.z * 0.5, s.z - FRAME * 0.5] {
                            let thick = if z == s.z * 0.5 { 0.014 } else { 0.022 };
                            w.tube(&[v(side * (run - 0.02), EAVES - 0.01, z), v(side * 0.02, EAVES + rise - 0.03, z)], 4, None, |_| thick, |_| hex(WHITE));
                        }
                    }
                });
                of(Look::Glass, &|g| {
                    for side in [-1.0, 1.0] {
                        pane(g, [v(side * (run + 0.02), EAVES + 0.012, 0.0), v(side * (run + 0.02), EAVES + 0.012, s.z), v(0.0, EAVES + rise + 0.012, s.z), v(0.0, EAVES + rise + 0.012, 0.0)]);
                    }
                });
            }
            ShelfKind::GlassEnd | ShelfKind::GlassDoor => {
                let z = s.z * 0.5;
                of(Look::Paint, &|w| {
                    w.block(v(-x, EAVES - FRAME, 0.0), v(x, EAVES, s.z), hex(WHITE), 0.004, false);
                    for side in [-1.0, 1.0] {
                        w.tube(&[v(side * (x - 0.02), EAVES, z), v(0.0, RIDGE - 0.05, z)], 4, None, |_| 0.03, |_| hex(WHITE));
                    }
                    w.block(v(-FRAME * 0.4, EAVES, 0.01), v(FRAME * 0.4, RIDGE - 0.05, s.z - 0.01), hex(WHITE), 0.004, false);
                });
                of(Look::Glass, &|g| {
                    for side in [-1.0, 1.0] {
                        pane(g, [v(side * (x - 0.03), EAVES, z), v(0.0, EAVES, z), v(0.0, RIDGE - 0.05, z), v(0.0, RIDGE - 0.05, z)]);
                    }
                });
            }
            ShelfKind::Propagator => {
                // A lid like a small barn, open in front so that the hand gets in.
                let (y, wall, top) = (TRAY_HIGH, TRAY_HIGH + LID * 0.6, TRAY_HIGH + LID);
                let z = [0.012, s.z * 0.5, s.z - 0.012];
                let x = x - 0.012;
                of(Look::Glass, &|g| {
                    pane(g, [v(-x, y, z[0]), v(x, y, z[0]), v(x, wall, z[0]), v(-x, wall, z[0])]);
                    pane(g, [v(-x, wall, z[0]), v(x, wall, z[0]), v(x, top, z[1]), v(-x, top, z[1])]);
                    pane(g, [v(-x, top, z[1]), v(x, top, z[1]), v(x, wall, z[2]), v(-x, wall, z[2])]);
                    for a in [-x, x] {
                        pane(g, [v(a, y, z[0]), v(a, y, z[2]), v(a, wall, z[2]), v(a, wall, z[0])]);
                        pane(g, [v(a, wall, z[0]), v(a, wall, z[2]), v(a, top, z[1]), v(a, top, z[1])]);
                    }
                });
                of(Look::Paint, &|w| {
                    for a in [-x, x] {
                        for (from, to) in [(v(a, y, z[0]), v(a, wall, z[0])), (v(a, y, z[2]), v(a, wall, z[2])), (v(a, wall, z[0]), v(a, top, z[1])), (v(a, top, z[1]), v(a, wall, z[2]))] {
                            w.tube(&[from, to], 6, None, |_| 0.008, |_| hex(WHITE));
                        }
                    }
                    for (h, z) in [(wall, z[0]), (top, z[1]), (wall, z[2])] {
                        w.tube(&[v(-x, h, z), v(x, h, z)], 6, None, |_| 0.008, |_| hex(WHITE));
                    }
                });
            }
            _ => {}
        }
    }
}

/// One pane, from corner to corner. (What it is made of is seen from both sides.)
fn pane(s: &mut Shape, corners: [Vec3; 4]) {
    let out = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or(Vec3::Y);
    let along = (corners[1] - corners[0]).normalize_or(Vec3::X);
    let up = out.cross(along);
    let p = corners.map(|p| s.point(p, out, Vec2::new(p.dot(along), p.dot(up)), along, hex(PANE)));
    s.quad(p[0], p[1], p[2], p[3]);
}

impl super::Shelf {
    /// Whether a place is warm and moist because of it: in a greenhouse, or under the lid of a propagator.
    pub fn keeps_moist(&self, p: Vec3) -> bool {
        self.kind.humid().is_some_and(|(lo, hi)| {
            let (lo, hi) = turned(lo, hi, self.at, self.turn);
            p.cmpge(lo).all() && p.cmple(hi).all()
        })
    }
}
