//! Shelves made for the yard: of cedar, iron and stone, that stand on the grass as well as on the deck.

use super::{Draws, Family, Mount, ShelfDef, ShelfKind, legs};
use crate::shape::{Look, curve, hex};
use glam::Vec3;

const CEDAR: u32 = 0xa9744a;
const DARK_CEDAR: u32 = 0x855736;
const IRON: u32 = 0x33383a;
const BLOCK: u32 = 0xa9a59c;
const PLANK: u32 = 0xc0935f;

const fn shelf(id: &'static str, name: &'static str, about: &'static str, size: Vec3, price: u32) -> ShelfDef {
    ShelfDef { id, name, about, size, family: Family::Shelves, mount: Mount::Ground, price, glow: None, sites: &[], tank: 0.0 }
}

static STAIRS: ShelfDef = shelf("cedarstairs", "CEDAR GARDEN STAIRS", "FOR THE YARD: THREE WIDE STEPS OF CEDAR, SO THAT EVERY POT GETS SUN", Vec3::new(1.6, 0.9, 1.05), 44);
static POTTING: ShelfDef = shelf("pottingbench", "POTTING BENCH", "FOR THE YARD: A HIGH WORKTOP, A BOARD BELOW, AND A NARROW ONE OVER IT", Vec3::new(1.5, 1.36, 0.62), 58);
static IRONWORK: ShelfDef = shelf("gardeniron", "IRON GARDEN SHELF", "FOR THE YARD: FOUR SHELVES OF BLACK IRON BARS. RAIN FALLS RIGHT THROUGH", Vec3::new(1.0, 1.52, 0.38), 52);
static LOW: ShelfDef = shelf("gardenbench", "LONG GARDEN BENCH", "FOR THE YARD: LOW AND LONG, FOR A WHOLE ROW OF POTS ALONG THE FENCE", Vec3::new(2.4, 0.46, 0.42), 34);
static BLOCKS: ShelfDef = shelf("blockshelf", "BLOCK AND PLANK SHELF", "FOR THE YARD: THREE PLANKS ON STONE BLOCKS. NOTHING BLOWS IT OVER", Vec3::new(1.8, 0.86, 0.34), 30);

/// How thick boards are, and bars.
const BOARD: f32 = 0.03;
const BAR: f32 = 0.014;

impl ShelfKind {
    pub(super) fn yard_def(self) -> &'static ShelfDef {
        match self {
            ShelfKind::PottingBench => &POTTING,
            ShelfKind::GardenIron => &IRONWORK,
            ShelfKind::GardenBench => &LOW,
            ShelfKind::BlockShelf => &BLOCKS,
            _ => &STAIRS,
        }
    }

    pub(super) fn yard_boxes(self, out: &mut Vec<(Vec3, Vec3, u32, Look)>) {
        let v = Vec3::new;
        let s = self.def().size;
        let x = s.x * 0.5;
        // Slats side by side, with room for water to run off between them.
        let slats = |out: &mut Vec<(Vec3, Vec3, u32, Look)>, [a, b]: [f32; 2], y: f32, [near, far]: [f32; 2], many: usize| {
            let wide = (far - near) / many as f32;
            for i in 0..many {
                let z = near + i as f32 * wide;
                out.push((v(a, y - BOARD, z), v(b, y, z + wide - 0.01), CEDAR, Look::Wood));
            }
        };
        match self {
            ShelfKind::PottingBench => {
                const TOP: f32 = 0.86;
                slats(out, [-x, x], TOP, [0.0, s.z], 5);
                slats(out, [-x + 0.06, x - 0.06], 0.26, [0.05, s.z - 0.05], 4);
                legs(out, Vec3::new(s.x, TOP, s.z), 0.06, TOP - BOARD, (DARK_CEDAR, Look::Wood));
                for b in [0.02, s.z - 0.05] {
                    out.push((v(-x + 0.07, TOP - 0.11, b), v(x - 0.07, TOP - BOARD, b + 0.03), DARK_CEDAR, Look::Wood));
                }
                // The back, and the narrow shelf that it carries.
                for a in [-x, x - 0.05] {
                    out.push((v(a, TOP, 0.0), v(a + 0.05, s.y - BOARD, 0.05), DARK_CEDAR, Look::Wood));
                    out.push((v(a + 0.01, s.y - 0.08, 0.05), v(a + 0.04, s.y - BOARD, 0.18), DARK_CEDAR, Look::Wood));
                }
                out.push((v(-x + 0.05, TOP + 0.05, 0.01), v(x - 0.05, TOP + 0.17, 0.028), CEDAR, Look::Wood));
                out.push((v(-x, s.y - BOARD, 0.0), v(x, s.y, 0.2), CEDAR, Look::Wood));
            }
            ShelfKind::GardenIron => {
                const SHELVES: usize = 4;
                for i in 0..SHELVES {
                    let y = 0.14 + i as f32 * 0.42;
                    out.push((v(-x + BAR, y - 0.01, BAR), v(x - BAR, y, s.z - BAR), IRON, Look::Metal));
                }
                for a in [-x, x - BAR * 1.5] {
                    for b in [0.0, s.z - BAR * 1.5] {
                        out.push((v(a, 0.0, b), v(a + BAR * 1.5, s.y, b + BAR * 1.5), IRON, Look::Metal));
                    }
                }
            }
            ShelfKind::GardenBench => {
                slats(out, [-x, x], s.y, [0.0, s.z], 4);
                for a in [-x + 0.14, -0.04, x - 0.22] {
                    for b in [0.03, s.z - 0.1] {
                        out.push((v(a, 0.0, b), v(a + 0.08, s.y - BOARD, b + 0.07), DARK_CEDAR, Look::Wood));
                    }
                    out.push((v(a + 0.01, s.y - 0.1, 0.1), v(a + 0.07, s.y - BOARD, s.z - 0.1), DARK_CEDAR, Look::Wood));
                }
            }
            ShelfKind::BlockShelf => {
                const PLANKS: usize = 3;
                const THICK: f32 = 0.04;
                let rise = s.y / PLANKS as f32;
                for i in 0..PLANKS {
                    let y = (i + 1) as f32 * rise;
                    out.push((v(-x, y - THICK, 0.0), v(x, y, s.z), PLANK, Look::Wood));
                    for a in [-x + 0.06, -0.1, x - 0.26] {
                        out.push((v(a, y - rise, 0.03), v(a + 0.2, y - THICK, s.z - 0.03), BLOCK, Look::Stone));
                    }
                }
            }
            _ => {
                const STEPS: usize = 3;
                let deep = s.z / STEPS as f32;
                for i in 0..STEPS {
                    let (high, near) = (s.y * (STEPS - i) as f32 / STEPS as f32, i as f32 * deep);
                    slats(out, [-x, x], high, [near, near + deep], 3);
                    for a in [-x + 0.05, -0.025, x - 0.1] {
                        out.push((v(a, 0.0, near + 0.03), v(a + 0.05, high - BOARD, near + 0.08), DARK_CEDAR, Look::Wood));
                    }
                }
            }
        }
    }

    /// Bars, and scrolls of iron at the sides.
    pub(super) fn ironwork(self, of: Draws) {
        if self != ShelfKind::GardenIron {
            return;
        }
        let v = Vec3::new;
        let s = self.def().size;
        let x = s.x * 0.5;
        of(Look::Metal, &|m| {
            for side in [-1.0, 1.0] {
                let a = side * (x - BAR * 0.7);
                for y in [0.26, 0.68, 1.1] {
                    let z = s.z * 0.5;
                    let bend = [v(a, y, 0.02), v(a, y + 0.12, z - 0.06), v(a, y + 0.2, z), v(a, y + 0.12, z + 0.06), v(a, y, s.z - 0.02)];
                    m.tube(&curve(&bend, 6), 6, None, |_| BAR * 0.35, |_| hex(IRON));
                }
                for z in [BAR * 0.7, s.z - BAR * 0.7] {
                    m.ball(v(a, s.y + 0.012, z), 0.02, hex(IRON), 12, 1.0);
                }
            }
        });
    }
}
