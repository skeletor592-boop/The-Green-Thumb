//! What hanging pots can be hung from: hooks in the ceiling and on the walls, rails, and a stand with two arms.

use super::{BRASS, IRON, OAK, ShelfKind, WALNUT};
use crate::shape::Look;
use glam::{Vec3, vec3 as v};

impl ShelfKind {
    /// Where cords of hanging pots can be fixed.
    pub fn hooks(self) -> &'static [Vec3] {
        match self {
            ShelfKind::CeilingHook => const { &[v(0.0, 0.0, 0.035)] },
            ShelfKind::WallHook => const { &[v(0.0, -0.015, 0.25)] },
            ShelfKind::Rail => const { &[v(-0.4, 0.0, 0.025), v(0.0, 0.0, 0.025), v(0.4, 0.0, 0.025)] },
            ShelfKind::LongArm => const { &[v(0.0, -0.015, 0.43)] },
            ShelfKind::Twin => const { &[v(-0.28, -0.015, 0.24), v(0.28, -0.015, 0.24)] },
            ShelfKind::LongRail => const { &[v(-0.68, -0.015, 0.03), v(-0.34, -0.015, 0.03), v(0.0, -0.015, 0.03), v(0.34, -0.015, 0.03), v(0.68, -0.015, 0.03)] },
            ShelfKind::Lattice => const { &[v(-0.3, -0.015, 0.15), v(0.3, -0.015, 0.15), v(-0.3, -0.015, 0.75), v(0.3, -0.015, 0.75)] },
            ShelfKind::Tree => const { &[v(-0.36, 1.87, 0.2), v(0.36, 1.87, 0.2)] },
            _ => &[],
        }
    }

    /// The boxes one is made of, and that are in the way.
    pub(super) fn hook_boxes(self, out: &mut Vec<(Vec3, Vec3, u32, Look)>) {
        let s = self.def().size;
        let x = s.x * 0.5;
        match self {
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
                for hook in self.hooks() {
                    out.push((v(hook.x - 0.006, -0.034, 0.019), v(hook.x + 0.006, -0.02, 0.031), BRASS, Look::Metal));
                }
            }
            ShelfKind::LongArm => {
                out.push((v(-0.024, -s.y, 0.0), v(0.024, 0.0, 0.012), BRASS, Look::Metal));
                out.push((v(-0.008, -0.015, 0.012), v(0.008, 0.0, 0.45), BRASS, Look::Metal));
                out.push((v(-0.008, 0.0, 0.438), v(0.008, 0.018, 0.45), BRASS, Look::Metal));
            }
            ShelfKind::Twin => {
                out.push((v(-x, -0.06, 0.0), v(x, 0.0, 0.016), WALNUT, Look::Wood));
                for hook in self.hooks() {
                    out.push((v(hook.x - 0.007, -0.015, 0.016), v(hook.x + 0.007, 0.0, 0.26), IRON, Look::Metal));
                    out.push((v(hook.x - 0.007, 0.0, 0.248), v(hook.x + 0.007, 0.018, 0.26), IRON, Look::Metal));
                }
            }
            ShelfKind::LongRail => {
                out.push((v(-x, -0.04, 0.0), v(x, 0.0, s.z), BRASS, Look::Metal));
                for hook in self.hooks() {
                    out.push((v(hook.x - 0.007, -s.y, 0.023), v(hook.x + 0.007, -0.04, 0.037), IRON, Look::Metal));
                }
            }
            ShelfKind::Lattice => {
                for i in 0..4 {
                    let a = -x + i as f32 * 0.29;
                    out.push((v(a, -0.02, 0.0), v(a + 0.03, 0.0, s.z), OAK, Look::Wood));
                    out.push((v(-x, -0.038, a + x), v(x, -0.02, a + x + 0.03), OAK, Look::Wood));
                }
                for hook in self.hooks() {
                    out.push((v(hook.x - 0.006, -0.05, hook.z - 0.006), v(hook.x + 0.006, -0.02, hook.z + 0.006), BRASS, Look::Metal));
                }
            }
            ShelfKind::Tree => {
                out.push((v(-0.2, 0.0, 0.0), v(0.2, 0.03, s.z), WALNUT, Look::Wood));
                out.push((v(-0.016, 0.03, 0.184), v(0.016, s.y, 0.216), WALNUT, Look::Wood));
                out.push((v(-x, 1.89, 0.186), v(x, 1.914, 0.214), WALNUT, Look::Wood));
                for hook in self.hooks() {
                    out.push((v(hook.x - 0.006, 1.866, 0.194), v(hook.x + 0.006, 1.89, 0.206), BRASS, Look::Metal));
                }
            }
            _ => {}
        }
    }
}
