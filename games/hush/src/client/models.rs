//! What everything looks like, as painted blocks: weapons, furniture, and bodies on joints.

use crate::data::foes::Missile;
use crate::sim::map::Prop;
use bevy::math::Vec3;
use oz_core::model::{BlockModel as M, Paint as P};
use std::f32::consts::TAU;

pub fn shot(missile: Missile) -> M {
    match missile {
        Missile::Arrow => M::new().segment(P::Wood, [0.0, 0.0, 0.35], [0.0, 0.0, -0.35], 0.022).cone(P::Iron, [0.0, 0.0, -0.40], [0.05, 0.12, 0.05]).rotated([-90.0, 0.0, 0.0]).cube(P::Cream, [0.0, 0.0, 0.30], [0.09, 0.008, 0.12]).cube(P::Cream, [0.0, 0.0, 0.30], [0.008, 0.09, 0.12]),
        Missile::Wisp => M::new().shard(P::Aether, [0.0, 0.0, 0.0], [0.11, 0.11, 0.13]).shard(P::White, [0.0, 0.0, 0.0], [0.13, 0.05, 0.05]).shard(P::Aether, [0.0, 0.0, 0.20], [0.05, 0.05, 0.12]),
        Missile::Spark => M::new().shard(P::Spark, [0.0, 0.0, 0.0], [0.09, 0.09, 0.16]),
        Missile::Coal => M::new().shard(P::Red, [0.0, 0.0, 0.0], [0.15, 0.15, 0.17]).shard(P::Glow, [0.0, 0.0, -0.04], [0.13, 0.13, 0.13]).shard(P::Spark, [0.0, 0.0, -0.08], [0.08, 0.08, 0.10]).shard(P::Glow, [0.0, 0.0, 0.24], [0.07, 0.07, 0.16]),
        Missile::Note => M::new().shard(P::Glow, [-0.05, -0.06, 0.0], [0.09, 0.07, 0.07]).cube(P::Glow, [0.03, 0.08, 0.0], [0.03, 0.30, 0.03]).cube(P::Glow, [0.09, 0.20, 0.0], [0.13, 0.05, 0.03]),
        Missile::Salt => M::new().shard(P::White, [0.0, 0.0, 0.0], [0.07, 0.07, 0.20]).shard(P::Bone, [0.05, 0.04, 0.08], [0.04, 0.04, 0.10]),
        Missile::Dust => M::new().shard(P::Violet, [0.0, 0.0, 0.0], [0.12, 0.10, 0.12]).shard(P::Purple, [0.09, 0.05, 0.06], [0.08, 0.08, 0.08]).shard(P::Purple, [-0.08, -0.04, 0.07], [0.09, 0.07, 0.09]),
    }
}

fn chest_base() -> M {
    M::new().cube(P::Wood, [0.0, 0.23, 0.0], [0.82, 0.42, 0.52]).cube(P::Iron, [-0.30, 0.23, 0.0], [0.07, 0.44, 0.55]).cube(P::Iron, [0.30, 0.23, 0.0], [0.07, 0.44, 0.55]).cube(P::Iron, [0.0, 0.03, 0.0], [0.86, 0.05, 0.56])
}
/// Hinged at the back edge.
fn chest_lid() -> M {
    M::new().cube(P::Wood, [0.0, 0.07, -0.27], [0.84, 0.13, 0.54]).cube(P::Wood, [0.0, 0.17, -0.27], [0.80, 0.09, 0.38]).cube(P::Iron, [-0.30, 0.10, -0.27], [0.075, 0.25, 0.57]).cube(P::Iron, [0.30, 0.10, -0.27], [0.075, 0.25, 0.57]).cube(P::Gold, [0.0, 0.02, -0.55], [0.12, 0.16, 0.05])
}

/// Something that stands about: what stays, and what moves when it is used, about a joint.
#[derive(Default)]
pub struct Thing {
    pub model: M,
    pub moving: Option<(Vec3, M)>,
}

pub fn prop(prop: Prop, town: bool) -> Thing {
    let still = |model: M| Thing { model, moving: None };
    let m = M::new();
    match prop {
        Prop::Chest { rich } => {
            let base = if rich { chest_base().cube(P::Gold, [0.0, 0.40, 0.0], [0.86, 0.04, 0.56]).cube(P::Gold, [0.0, 0.23, -0.275], [0.16, 0.16, 0.02]) } else { chest_base() };
            Thing { model: base, moving: Some((Vec3::new(0.0, 0.44, 0.27), chest_lid())) }
        }
        Prop::Urn => still(m.cylinder(P::Rust, [0.0, 0.06, 0.0], [0.22, 0.12, 0.22]).shard(P::Rust, [0.0, 0.28, 0.0], [0.22, 0.24, 0.22]).cylinder(P::Rust, [0.0, 0.52, 0.0], [0.18, 0.10, 0.18]).cylinder(P::Concrete, [0.0, 0.58, 0.0], [0.26, 0.04, 0.26]).cylinder(P::Concrete, [0.0, 0.30, 0.0], [0.44, 0.04, 0.44])),
        Prop::Barrel => still(m.cylinder(P::Wood, [0.0, 0.42, 0.0], [0.62, 0.84, 0.62]).cylinder(P::Iron, [0.0, 0.20, 0.0], [0.65, 0.05, 0.65]).cylinder(P::Iron, [0.0, 0.64, 0.0], [0.65, 0.05, 0.65]).cylinder(P::Planks, [0.0, 0.845, 0.0], [0.54, 0.02, 0.54])),
        Prop::Lever => Thing { model: m.cube(P::Slate, [0.0, 0.40, 0.0], [0.42, 0.80, 0.30]).cube(P::Iron, [0.0, 0.82, 0.0], [0.34, 0.06, 0.24]), moving: Some((Vec3::new(0.0, 0.84, 0.0), M::new().segment(P::Iron, [0.0, 0.0, 0.0], [0.0, 0.62, -0.30], 0.055).shard(P::Red, [0.0, 0.66, -0.32], [0.08, 0.08, 0.08]))) },
        Prop::Bell(_) | Prop::Heartbell => {
            let k = if prop == Prop::Heartbell { 2.1 } else { 1.0 };
            let frame = m.cube(P::Wood, [-0.55, 0.9, 0.0], [0.12, 1.8, 0.14]).cube(P::Wood, [0.55, 0.9, 0.0], [0.12, 1.8, 0.14]).cube(P::Wood, [0.0, 1.80, 0.0], [1.4, 0.14, 0.18]).segment(P::Wood, [-0.55, 1.4, 0.0], [-0.20, 1.76, 0.0], 0.07).segment(P::Wood, [0.55, 1.4, 0.0], [0.20, 1.76, 0.0], 0.07).cube(P::Slate, [0.0, 0.05, 0.0], [1.5, 0.10, 0.8]);
            let bell = M::new().cylinder(P::Copper, [0.0, -0.08, 0.0], [0.10, 0.16, 0.10]).cone(P::Gold, [0.0, -0.36, 0.0], [0.56, 0.62, 0.56]).cylinder(P::Gold, [0.0, -0.62, 0.0], [0.58, 0.12, 0.58]).cylinder(P::Copper, [0.0, -0.69, 0.0], [0.66, 0.05, 0.66]).shard(P::Iron, [0.0, -0.76, 0.0], [0.07, 0.09, 0.07]);
            Thing { model: frame.scaled(k), moving: Some((Vec3::new(0.0, 1.74 * k, 0.0), bell.scaled(k))) }
        }
        Prop::Spring => {
            let mut b = m.cylinder(P::Slate, [0.0, 0.22, 0.0], [1.44, 0.44, 1.44]).cylinder(P::Aether, [0.0, 0.445, 0.0], [1.18, 0.02, 1.18]);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                b = b.cube(P::Rock, [a.cos() * 0.68, 0.48, a.sin() * 0.68], [0.34, 0.12, 0.22]).rotated([0.0, 90.0 - a.to_degrees(), 0.0]);
            }
            still(b.cube(P::Rock, [0.0, 0.85, 0.52], [0.30, 0.8, 0.22]).cube(P::Aether, [0.0, 0.80, 0.38], [0.06, 0.70, 0.03]))
        }
        Prop::Tablet(..) => still(m.cube(P::Rock, [0.0, 0.10, 0.0], [0.90, 0.20, 0.50]).cube(P::Slate, [0.0, 0.92, 0.04], [0.74, 1.50, 0.16]).cylinder(P::Slate, [0.0, 1.66, 0.04], [0.74, 0.16, 0.50]).rotated([90.0, 0.0, 0.0]).cube(P::Bone, [0.0, 1.34, -0.045], [0.46, 0.03, 0.02]).cube(P::Bone, [0.0, 1.20, -0.045], [0.52, 0.03, 0.02]).cube(P::Bone, [-0.04, 1.06, -0.045], [0.44, 0.03, 0.02]).cube(P::Bone, [0.0, 0.92, -0.045], [0.52, 0.03, 0.02]).cube(P::Bone, [-0.10, 0.78, -0.045], [0.32, 0.03, 0.02])),
        // Whoever draws what drops draws this.
        Prop::Left(_) | Prop::Portal => still(m),
        Prop::Event(_) => {
            // Someone has set candles round it.
            let mut e = m.cylinder(P::Carpet, [0.0, 0.02, 0.0], [1.9, 0.03, 1.9]).cube(P::Wood, [0.0, 0.30, 0.15], [0.50, 0.06, 0.50]).cube(P::Wood, [0.0, 0.66, 0.38], [0.50, 0.70, 0.06]);
            for i in 0..4 {
                let (x, z) = ([-0.2, 0.2][i % 2], [-0.05, 0.35][i / 2]);
                e = e.cube(P::Wood, [x, 0.15, z], [0.06, 0.30, 0.06]);
            }
            for i in 0..5 {
                let a = i as f32 / 5.0 * TAU + 0.6;
                let h = 0.14 + (i * 7 % 3) as f32 * 0.07;
                e = e.cylinder(P::Cream, [a.cos() * 0.8, h / 2.0, a.sin() * 0.8], [0.09, h, 0.09]).cone(P::Glow, [a.cos() * 0.8, h + 0.06, a.sin() * 0.8], [0.04, 0.12, 0.04]);
            }
            still(e)
        }
        Prop::Snare(_) => {
            let mut s = m.cube(P::Iron, [0.0, 0.012, 0.0], [1.0, 0.02, 1.0]);
            for i in 0..9 {
                s = s.cube(P::Dark, [(i % 3) as f32 * 0.3 - 0.3, 0.02, (i / 3) as f32 * 0.3 - 0.3], [0.09, 0.02, 0.09]);
            }
            still(s)
        }
        Prop::Lamp if town => still(m.cylinder(P::Iron, [0.0, 0.10, 0.0], [0.30, 0.20, 0.30]).cylinder(P::Iron, [0.0, 1.5, 0.0], [0.09, 2.8, 0.09]).segment(P::Iron, [0.0, 2.8, 0.0], [0.42, 2.95, 0.0], 0.05).cube(P::Iron, [0.42, 2.84, 0.0], [0.24, 0.05, 0.24]).cube(P::Glow, [0.42, 2.66, 0.0], [0.17, 0.28, 0.17]).cube(P::Iron, [0.42, 2.50, 0.0], [0.24, 0.04, 0.24])),
        Prop::Lamp => still(m.cylinder(P::Iron, [0.0, 0.03, 0.0], [0.46, 0.06, 0.46]).cylinder(P::Iron, [0.0, 0.62, 0.0], [0.06, 1.2, 0.06]).cone(P::Iron, [0.0, 1.22, 0.0], [0.34, 0.16, 0.34]).rotated([180.0, 0.0, 0.0]).cone(P::Glow, [0.0, 1.44, 0.0], [0.20, 0.36, 0.20]).cone(P::Spark, [0.0, 1.38, 0.0], [0.11, 0.22, 0.11])),
        Prop::Bed | Prop::SmallBed => {
            let long = if prop == Prop::Bed { 1.9 } else { 1.3 };
            still(m.cube(P::Wood, [0.0, 0.22, 0.0], [0.94, 0.14, long]).cube(P::Cream, [0.0, 0.36, 0.0], [0.88, 0.16, long - 0.08]).cube(if prop == Prop::Bed { P::Navy } else { P::Red }, [0.0, 0.42, long * 0.14], [0.92, 0.10, long * 0.66]).cube(P::White, [0.0, 0.48, -long * 0.36], [0.56, 0.10, 0.28]).cube(P::Wood, [0.0, 0.52, -long / 2.0], [1.0, 0.90, 0.07]).cube(P::Wood, [0.0, 0.36, long / 2.0], [1.0, 0.56, 0.07])
                .cube(P::Wood, [0.78, 0.28, -long * 0.36], [0.34, 0.56, 0.34]).cube(P::Glow, [0.78, 0.68, -long * 0.36], [0.10, 0.16, 0.10]).cone(P::Copper, [0.78, 0.80, -long * 0.36], [0.20, 0.10, 0.20]))
        }
        Prop::Grave => still(m.cube(P::Rock, [0.0, 0.42, 0.0], [0.56, 0.84, 0.14]).cylinder(P::Rock, [0.0, 0.84, 0.0], [0.56, 0.14, 0.40]).rotated([90.0, 0.0, 0.0]).cube(P::Slate, [0.0, 0.05, -0.04], [0.76, 0.10, 0.34]).cube(P::Dark, [0.0, 0.66, -0.075], [0.05, 0.26, 0.01]).cube(P::Dark, [0.0, 0.70, -0.075], [0.18, 0.05, 0.01])),
        Prop::Key => still(m.cylinder(P::Gold, [0.0, 0.92, 0.0], [0.20, 0.04, 0.20]).rotated([90.0, 0.0, 0.0]).cylinder(P::Dark, [0.0, 0.92, 0.0], [0.10, 0.05, 0.10]).rotated([90.0, 0.0, 0.0]).cube(P::Gold, [0.0, 0.68, 0.0], [0.045, 0.32, 0.04]).cube(P::Gold, [0.06, 0.56, 0.0], [0.10, 0.04, 0.04]).cube(P::Gold, [0.05, 0.64, 0.0], [0.07, 0.04, 0.04])),
        Prop::Quest(_) => still(m.cube(P::Wood, [0.0, 0.30, 0.0], [0.56, 0.60, 0.44]).cube(P::Carpet, [0.0, 0.61, 0.0], [0.62, 0.03, 0.50]).shard(P::Glow, [0.0, 0.86, 0.0], [0.09, 0.12, 0.09])),
        Prop::Well => {
            let mut w = m.cylinder(P::Screen, [0.0, 0.80, 0.0], [2.5, 0.02, 2.5]).cylinder(P::Slate, [0.0, 0.10, 0.0], [3.6, 0.20, 3.6]);
            for i in 0..14 {
                let a = i as f32 / 14.0 * TAU;
                for (y, off) in [(0.36, 0.0), (0.66, 0.22), (0.92, 0.0)] {
                    let a = a + off;
                    w = w.cube(if (i + (y * 10.0) as usize).is_multiple_of(3) { P::Slate } else { P::Rock }, [a.cos() * 1.40, y, a.sin() * 1.40], [0.64, 0.29, 0.34]).rotated([0.0, 90.0 - a.to_degrees(), 0.0]);
                }
            }
            w = w.cube(P::Wood, [-1.45, 1.7, 0.0], [0.20, 2.2, 0.20]).cube(P::Wood, [1.45, 1.7, 0.0], [0.20, 2.2, 0.20]).cylinder(P::Wood, [0.0, 2.3, 0.0], [0.22, 2.9, 0.22]).rotated([0.0, 0.0, 90.0]).cylinder(P::Concrete, [0.0, 2.3, 0.0], [0.36, 1.0, 0.36]).rotated([0.0, 0.0, 90.0]).segment(P::Concrete, [0.0, 2.2, -0.15], [0.0, 0.6, -0.15], 0.05);
            still(w.cube(P::Slate, [0.0, 3.05, -0.62], [3.6, 0.10, 1.5]).rotated([28.0, 0.0, 0.0]).cube(P::Slate, [0.0, 3.05, 0.62], [3.6, 0.10, 1.5]).rotated([-28.0, 0.0, 0.0]))
        }
        // Sculpted: see [`super::relics`].
        Prop::Casket(_) | Prop::Chime(_) | Prop::Taper | Prop::Hand | Prop::Mouth(_) | Prop::Watcher | Prop::Leaf(_) | Prop::Brazier | Prop::Down | Prop::Up | Prop::Aside(_) => still(m),
        Prop::Hatch => still(m.cube(P::Wood, [0.0, 0.06, 0.0], [1.5, 0.12, 1.5]).cube(P::Iron, [0.0, 0.13, -0.4], [1.4, 0.03, 0.12]).cube(P::Iron, [0.0, 0.13, 0.4], [1.4, 0.03, 0.12]).cylinder(P::Iron, [0.45, 0.15, 0.0], [0.22, 0.04, 0.22])),
        Prop::Stall => {
            let mut s = m.cube(P::Planks, [0.0, 0.86, 0.0], [1.8, 0.08, 0.90]).cube(P::Wood, [0.0, 0.42, 0.40], [1.7, 0.80, 0.05]);
            for (x, z) in [(-0.85, -0.4), (0.85, -0.4), (-0.85, 0.4), (0.85, 0.4)] {
                s = s.cube(P::Wood, [x, 1.15, z], [0.08, 2.3, 0.08]);
            }
            for i in 0..6 {
                s = s.cube(if i % 2 == 0 { P::Carpet } else { P::Cream }, [-0.80 + i as f32 * 0.32, 2.34, 0.0], [0.32, 0.05, 1.3]).rotated([10.0, 0.0, 0.0]);
            }
            still(s.shard(P::Coral, [-0.5, 0.98, 0.0], [0.09, 0.08, 0.09]).shard(P::Mustard, [-0.3, 0.98, 0.1], [0.09, 0.08, 0.09]).cube(P::Wood, [0.35, 0.98, 0.0], [0.42, 0.16, 0.34]))
        }
        Prop::Board => still(m.cube(P::Wood, [-0.55, 0.9, 0.0], [0.09, 1.8, 0.09]).cube(P::Wood, [0.55, 0.9, 0.0], [0.09, 1.8, 0.09]).cube(P::Planks, [0.0, 1.25, 0.0], [1.2, 0.80, 0.06]).cube(P::Cream, [-0.28, 1.34, -0.04], [0.30, 0.38, 0.01]).rotated([0.0, 0.0, 4.0]).cube(P::Cream, [0.10, 1.22, -0.04], [0.26, 0.34, 0.01]).rotated([0.0, 0.0, -5.0]).cube(P::Cream, [0.40, 1.38, -0.04], [0.22, 0.26, 0.01]).cube(P::Wood, [0.0, 1.76, -0.06], [1.4, 0.08, 0.30])),
        Prop::Bones => still(m.shard(P::Bone, [0.12, 0.10, 0.0], [0.11, 0.11, 0.12]).cube(P::Dark, [0.09, 0.11, -0.10], [0.05, 0.04, 0.03]).segment(P::Bone, [-0.3, 0.03, 0.1], [0.05, 0.05, 0.28], 0.045).segment(P::Bone, [-0.2, 0.03, -0.25], [-0.36, 0.05, 0.08], 0.04).segment(P::Bone, [-0.05, 0.03, 0.05], [-0.22, 0.16, -0.05], 0.03).segment(P::Bone, [0.3, 0.03, 0.2], [0.34, 0.03, -0.2], 0.04)),
        Prop::Person(_) => Thing::default(),
    }
}
