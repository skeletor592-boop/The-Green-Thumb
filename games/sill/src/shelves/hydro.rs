//! Hydroponic systems: a tank, a pump, and net cups that plants stand in without soil.

use super::{Draws, IRON, ShelfKind, WHITE};
use crate::shape::{Look, hex};
use glam::Vec3;

const TANK: u32 = 0x3a4448;
const WATER: u32 = 0x3f8fa8;

impl ShelfKind {
    /// The parts that are in the way.
    pub(super) fn tanks(self, out: &mut Vec<(Vec3, Vec3, u32, Look)>) {
        let v = Vec3::new;
        let s = self.def().size;
        let x = s.x * 0.5;
        match self {
            ShelfKind::WaterGarden => {
                out.push((v(-x + 0.03, 0.0, 0.03), v(x - 0.03, 0.06, s.z - 0.04), IRON, Look::Paint));
                out.push((v(-x, 0.06, 0.0), v(x, 0.78, s.z), WHITE, Look::Paint));
                out.push((v(-x, 0.78, 0.0), v(x, 0.92, s.z), TANK, Look::Paint));
                for side in [-x, x - 0.025] {
                    out.push((v(side, 0.92, 0.0), v(side + 0.025, 1.46, 0.03), WHITE, Look::Paint));
                }
                out.push((v(-x, 1.44, 0.0), v(x, s.y, 0.38), WHITE, Look::Paint));
            }
            ShelfKind::WaterTub => {
                out.push((v(-x + 0.015, 0.0, 0.015), v(x - 0.015, 0.39, s.z - 0.015), TANK, Look::Paint));
                out.push((v(-x, 0.39, 0.0), v(x, s.y, s.z), WHITE, Look::Paint));
            }
            ShelfKind::WaterTower => {
                let z = s.z * 0.5;
                out.push((v(-x, 0.0, 0.0), v(x, 0.28, s.z), TANK, Look::Paint));
                out.push((v(-0.075, 0.28, z - 0.075), v(0.075, 1.55, z + 0.075), WHITE, Look::Paint));
                // A lip under each cup.
                for at in self.def().sites {
                    out.push((*at + v(-0.045, -0.02, -0.045), *at + v(0.045, 0.0, 0.045), WHITE, Look::Paint));
                }
            }
            ShelfKind::Channels => {
                out.push((v(-0.32, 0.0, 0.12), v(0.32, 0.27, 0.5), TANK, Look::Paint));
                for (high, z) in [(0.45, 0.47), (0.8, 0.285), (1.15, 0.1)] {
                    out.push((v(-x + 0.03, high - 0.075, z - 0.05), v(x - 0.03, high, z + 0.05), WHITE, Look::Paint));
                    for side in [-x, x - 0.03] {
                        out.push((v(side, 0.0, z - 0.015), v(side + 0.03, high, z + 0.015), IRON, Look::Metal));
                    }
                }
                for side in [-x, x - 0.03] {
                    out.push((v(side, 0.0, 0.0), v(side + 0.03, 0.03, s.z), IRON, Look::Metal));
                }
            }
            _ => {}
        }
    }

    /// Rings about the cups, hoses, and a window that shows there is water.
    pub(super) fn plumbing(self, of: Draws) {
        let v = Vec3::new;
        let s = self.def().size;
        let x = s.x * 0.5;
        of(Look::Paint, &|shape| {
            for at in self.def().sites {
                shape.lathe(*at, &[(0.0, 0.0365), (0.039, 0.0365), (0.046, 0.0365), (0.046, 0.034), (0.046, 0.0)], hex(0x22282a), 20);
            }
        });
        let window = match self {
            ShelfKind::WaterGarden => (v(-0.16, 0.82, s.z), v(0.16, 0.885, s.z + 0.003)),
            ShelfKind::WaterTub => (v(-0.03, 0.06, s.z - 0.015), v(0.03, 0.34, s.z - 0.01)),
            ShelfKind::WaterTower => (v(-0.025, 0.04, s.z), v(0.025, 0.24, s.z + 0.004)),
            _ => (v(-0.02, 0.04, 0.5), v(0.02, 0.23, 0.504)),
        };
        of(Look::Glaze, &|shape| { shape.block(window.0, window.1, hex(WATER), 0.001, false); });
        of(Look::Stem, &|shape| {
            let hose = |points: &[Vec3]| crate::shape::curve(points, 6);
            match self {
                ShelfKind::WaterTub => {
                    shape.tube(&hose(&[v(x - 0.12, 0.42, 0.28), v(x - 0.1, 0.5, 0.28), v(x, 0.44, 0.28), v(x + 0.02, 0.2, 0.28), v(x + 0.02, 0.05, 0.28)]), 8, None, |_| 0.006, |_| hex(0xb8d4d8));
                }
                ShelfKind::Channels => {
                    shape.tube(&hose(&[v(0.25, 0.27, 0.2), v(0.45, 0.4, 0.1), v(x - 0.04, 0.8, 0.03), v(x - 0.05, 1.12, 0.06)]), 8, None, |_| 0.009, |_| hex(0x2e3436));
                    shape.tube(&hose(&[v(0.05 - x, 1.1, 0.12), v(0.0 - x, 1.0, 0.18), v(0.05 - x, 0.78, 0.26)]), 8, None, |_| 0.009, |_| hex(0x2e3436));
                    shape.tube(&hose(&[v(x - 0.05, 0.75, 0.31), v(x, 0.64, 0.38), v(x - 0.05, 0.43, 0.45)]), 8, None, |_| 0.009, |_| hex(0x2e3436));
                    shape.tube(&hose(&[v(0.05 - x, 0.4, 0.45), v(-0.5, 0.3, 0.4), v(-0.3, 0.27, 0.34)]), 8, None, |_| 0.009, |_| hex(0x2e3436));
                }
                _ => {}
            }
        });
        if self == ShelfKind::WaterTower {
            of(Look::Paint, &|shape| { shape.lathe(v(0.0, 1.55, s.z * 0.5), &[(0.085, 0.0), (0.085, 0.015), (0.05, 0.028), (0.0, 0.03)], hex(WHITE), 24); });
        }
    }
}
