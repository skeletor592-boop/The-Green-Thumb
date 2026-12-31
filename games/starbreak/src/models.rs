//! Every ship there is. Yours look along -Z; theirs look back at you, along +Z.

use crate::book::Hull;
use oz_arcade::{
    easel::{Surface, around},
    prelude::*,
};
use std::f32::consts::{PI, TAU};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
const WHITE: Vec3 = v(0.72, 0.76, 0.82);
const PALE: Vec3 = v(0.46, 0.50, 0.57);
const STEEL: Vec3 = v(0.22, 0.24, 0.29);
const DARK: Vec3 = v(0.06, 0.065, 0.085);
const HOT: Vec3 = v(1.0, 0.10, 0.08);
const AMBER: Vec3 = v(1.0, 0.45, 0.1);
/// Their plating: what the light of each sky colors.
const SHELL: Vec3 = v(0.44, 0.34, 0.38);
const BONE: Vec3 = v(0.60, 0.52, 0.50);

fn make(f: impl Fn(&mut Sculpt)) -> Sculpt {
    let mut s = Sculpt::new();
    f(&mut s);
    s
}

pub fn shapes(easel: &mut Easel) {
    yours(easel);
    for h in Hull::ALL {
        easel.shape(h.nature().name, make(|s| foe(s, h)));
    }
    for n in 0..10 {
        easel.shape(format!("boss{n}"), make(|s| boss(s, n)));
    }
    // What they fight with: a gun on a mount, whole and broken; the heart and its lids.
    easel.shape("gun", make(|s| {
        s.of(Surface::Panel).ball(Vec3::ZERO, v(2.1, 2.0, 1.8), SHELL).rod(v(0.0, 0.0, -2.0), v(0.0, 0.0, 0.4), 1.5, 2.3, STEEL);
        s.of(Surface::Grime).rod(v(0.0, 0.0, 1.0), v(0.0, 0.0, 4.0), 0.95, 0.75, DARK);
        s.both(|s| { s.of(Surface::Panel).block(v(1.9, 0.0, 0.6), v(0.6, 1.5, 3.4), BONE); });
        s.glow(2.6).ring(v(0.0, 0.0, 4.0), Vec3::Z, 0.74, 0.17, HOT).ball(v(0.0, 0.0, 3.7), v(0.55, 0.55, 0.3), AMBER).block(v(0.0, 1.95, 0.6), v(1.4, 0.16, 0.7), HOT);
    }));
    easel.shape("stump", make(|s| {
        s.of(Surface::Grime).ball(Vec3::ZERO, v(1.9, 1.6, 1.4), DARK).rod(v(0.0, 0.0, -2.0), v(0.0, 0.0, 0.2), 1.5, 2.2, DARK).rod(v(0.3, 0.2, 0.4), v(1.4, 1.0, 1.9), 0.3, 0.2, DARK).rod(v(-0.5, -0.3, 0.4), v(-0.9, -1.4, 1.6), 0.25, 0.15, DARK);
        s.glow(1.5).ball(v(0.2, 0.1, 0.9), v(0.7, 0.5, 0.5), v(1.0, 0.25, 0.04));
    }));
    easel.shape("heart", make(|s| {
        s.glow(3.2).ball(Vec3::ZERO, Vec3::splat(1.9), v(1.0, 0.36, 0.12));
        s.glow(1.2);
        for (_, a) in around(6) {
            s.ring(Vec3::ZERO, a, 2.2, 0.07, AMBER);
        }
    }));
    easel.shape("lid", make(|s| {
        s.of(Surface::Panel);
        for i in 0..5 {
            let a = (i as f32 - 2.0) * 0.5;
            s.block_at(Transform::from_xyz(a.sin() * 2.7, a.cos() * 2.7 - 1.2, 0.9).with_rotation(Quat::from_rotation_z(-a)), v(1.5, 2.6, 2.4), if i % 2 == 0 { SHELL } else { BONE });
        }
        s.glow(2.0).block(v(0.0, 0.15, 2.2), v(4.4, 0.14, 0.2), HOT);
    }));
    easel.shape("cradle", make(|s| {
        s.of(Surface::Grime).ring(Vec3::Z * -0.6, Vec3::Z, 3.2, 0.7, STEEL).of(Surface::Panel);
        for (_, a) in around(8) {
            s.block_at(Transform::from_translation(v(a.x, a.z, -0.1) * 3.6).with_rotation(Quat::from_rotation_z(-a.x.atan2(a.z))), v(1.0, 1.0, 2.0), SHELL);
        }
    }));
    // The bolt they fire, and a gate.
    easel.shape("bolt", make(|s| { s.glow(5.0).ball(Vec3::ZERO, Vec3::splat(0.20), v(1.0, 0.72, 0.66)); }));
    easel.shape("gate", make(|s| {
        s.of(Surface::Panel).ring(Vec3::ZERO, Vec3::Z, 3.9, 0.28, v(0.5, 0.42, 0.24));
        for (_, a) in around(6) {
            s.block_at(Transform::from_translation(v(a.x, a.z, 0.0) * 4.1).with_rotation(Quat::from_rotation_z(-a.x.atan2(a.z))), v(1.3, 0.7, 1.0), v(0.6, 0.5, 0.28));
        }
        s.glow(2.6).ring(Vec3::ZERO, Vec3::Z, 3.55, 0.09, v(1.0, 0.78, 0.28));
    }));
    easel.shape("pod", make(|s| {
        s.of(Surface::Panel).ball(Vec3::ZERO, v(0.75, 0.75, 1.0), WHITE).rod(v(0.0, 0.0, 0.6), v(0.0, 0.0, 1.3), 0.5, 0.35, STEEL);
        s.glow(3.0).ball(v(0.0, 0.35, -0.55), v(0.35, 0.3, 0.3), v(0.4, 0.9, 1.0));
    }));
    easel.shape("drone", make(|s| {
        s.of(Surface::Panel).ball(Vec3::ZERO, v(0.32, 0.24, 0.6), WHITE).both(|s| { s.plate(&[v(0.2, 0.0, 0.3), v(0.9, 0.1, 0.45), v(0.2, 0.0, -0.3)], PALE); });
        s.glow(3.0).ball(v(0.0, 0.0, 0.6), v(0.14, 0.14, 0.14), v(0.4, 0.85, 1.0));
    }));
}

/// The four hulls, each in two parts: its plating, and the trim that wears the pilot's color.
fn yours(easel: &mut Easel) {
    let glass = v(0.02, 0.05, 0.08);
    // LARK: a slim arrow with swept wings.
    easel.shape("ship0", make(|s| {
        s.of(Surface::Panel).rod(v(0.0, 0.0, -0.4), v(0.0, -0.05, -2.3), 0.42, 0.06, WHITE).rod(v(0.0, 0.0, -0.4), v(0.0, 0.02, 1.2), 0.42, 0.34, PALE);
        s.plain().ball(v(0.0, 0.26, -0.45), v(0.24, 0.22, 0.62), glass);
        s.both(|s| {
            s.of(Surface::Panel).plate(&[v(0.3, 0.0, -0.7), v(2.2, -0.12, 0.85), v(2.2, -0.12, 1.2), v(0.3, 0.02, 0.9)], WHITE).plate(&[v(0.3, 0.06, -0.3), v(1.3, 0.0, 0.62), v(0.3, 0.08, 0.7)], PALE);
            s.of(Surface::Grime).rod(v(0.55, 0.0, -0.9), v(0.55, 0.0, 0.2), 0.07, 0.1, DARK).rod(v(0.42, 0.02, 0.2), v(0.42, 0.02, 1.45), 0.24, 0.2, STEEL);
            s.of(Surface::Panel).plate(&[v(0.42, 0.18, 0.6), v(0.72, 0.85, 1.35), v(0.72, 0.85, 1.6), v(0.42, 0.18, 1.3)], PALE);
        });
    }));
    easel.shape("trim0", make(|s| {
        s.both(|s| {
            s.plate(&[v(1.55, -0.045, 0.40), v(2.24, -0.09, 0.92), v(2.24, -0.09, 1.24), v(1.55, -0.045, 1.08)], Vec3::ONE).block(v(0.42, 0.24, 0.65), v(0.1, 0.05, 1.1), Vec3::ONE);
            s.glow(1.4).ball(v(2.22, -0.1, 1.05), v(0.06, 0.06, 0.2), Vec3::ONE).plain();
        });
        s.block(v(0.0, 0.05, -1.5), v(0.34, 0.24, 0.3), Vec3::ONE);
    }));
    // HERON: long wings forward, a wide ring behind.
    easel.shape("ship1", make(|s| {
        s.of(Surface::Panel).rod(v(0.0, 0.0, -0.2), v(0.0, 0.05, -2.6), 0.36, 0.05, WHITE).rod(v(0.0, 0.0, -0.2), v(0.0, 0.0, 1.1), 0.36, 0.28, PALE);
        s.plain().ball(v(0.0, 0.24, -0.6), v(0.2, 0.2, 0.55), glass);
        s.of(Surface::Grime).ring(v(0.0, 0.05, 0.9), Vec3::Z, 0.95, 0.09, STEEL);
        s.both(|s| {
            s.of(Surface::Panel).plate(&[v(0.25, 0.0, 0.3), v(2.7, 0.35, -0.75), v(2.75, 0.35, -0.5), v(0.25, 0.02, 1.0)], WHITE);
            s.of(Surface::Grime).rod(v(0.9, 0.12, -0.6), v(0.9, 0.1, 0.5), 0.06, 0.1, DARK).rod(v(0.3, -0.12, 0.3), v(0.3, -0.12, 1.4), 0.2, 0.17, STEEL);
        });
    }));
    easel.shape("trim1", make(|s| {
        s.both(|s| { s.plate(&[v(1.7, 0.26, -0.29), v(2.74, 0.4, -0.75), v(2.79, 0.4, -0.46), v(1.7, 0.26, 0.18)], Vec3::ONE); });
        s.glow(1.3).ring(v(0.0, 0.05, 0.86), Vec3::Z, 0.95, 0.045, Vec3::ONE).plain().block(v(0.0, 0.18, 0.3), v(0.12, 0.28, 0.9), Vec3::ONE);
    }));
    // ANVIL: a slab with a ram.
    easel.shape("ship2", make(|s| {
        s.of(Surface::Tread).block(v(0.0, 0.0, 0.1), v(1.5, 0.62, 2.2), PALE).of(Surface::Panel).block(v(0.0, 0.36, 0.35), v(0.9, 0.4, 1.3), WHITE);
        s.of(Surface::Grime).plate(&[v(-0.95, -0.32, -1.0), v(0.95, -0.32, -1.0), v(0.0, -0.1, -2.2)], STEEL).plate(&[v(-0.95, 0.32, -1.0), v(0.95, 0.32, -1.0), v(0.0, -0.05, -2.2)], STEEL).plate(&[v(-0.95, -0.32, -1.0), v(-0.95, 0.32, -1.0), v(0.0, -0.08, -2.2)], STEEL).plate(&[v(0.95, -0.32, -1.0), v(0.95, 0.32, -1.0), v(0.0, -0.08, -2.2)], STEEL);
        s.plain().ball(v(0.0, 0.52, -0.25), v(0.28, 0.2, 0.4), glass);
        s.both(|s| {
            s.of(Surface::Panel).block(v(1.25, 0.0, 0.45), v(1.0, 0.24, 1.3), WHITE).block(v(1.85, 0.0, 0.2), v(0.28, 0.75, 2.0), PALE);
            s.of(Surface::Grime).rod(v(1.1, 0.0, -1.1), v(1.1, 0.0, 0.0), 0.11, 0.13, DARK).rod(v(0.45, 0.0, 1.1), v(0.45, 0.0, 1.6), 0.3, 0.34, DARK);
        });
    }));
    easel.shape("trim2", make(|s| {
        s.both(|s| { s.block(v(1.86, 0.0, 0.2), v(0.30, 0.2, 2.04), Vec3::ONE).block(v(1.25, 0.13, 0.6), v(0.9, 0.03, 0.3), Vec3::ONE); });
        s.block(v(0.0, 0.57, 0.6), v(0.3, 0.04, 0.8), Vec3::ONE).glow(1.3).block(v(0.0, -0.08, -2.12), v(0.3, 0.06, 0.2), Vec3::ONE);
    }));
    // WRAITH: a crescent with nothing in the middle but a splinter.
    easel.shape("ship3", make(|s| {
        s.of(Surface::Panel).rod(v(0.0, 0.0, 0.6), v(0.0, 0.0, -2.0), 0.3, 0.03, STEEL);
        s.plain().ball(v(0.0, 0.16, -0.3), v(0.17, 0.16, 0.5), v(0.05, 0.02, 0.08));
        s.both(|s| {
            s.of(Surface::Grime).plate(&[v(0.12, 0.0, -0.1), v(1.4, 0.1, -0.5), v(2.3, 0.0, 1.4), v(1.3, 0.05, 0.6), v(0.12, 0.02, 0.8)], v(0.12, 0.12, 0.17)).plate(&[v(0.12, 0.07, 0.0), v(1.2, 0.16, -0.25), v(1.2, 0.12, 0.35), v(0.12, 0.09, 0.6)], STEEL).plate(&[v(0.5, -0.02, 0.5), v(0.9, -0.7, 1.3), v(0.5, -0.02, 0.9)], STEEL);
        });
    }));
    easel.shape("trim3", make(|s| {
        s.both(|s| { s.glow(1.5).rod(v(1.4, 0.1, -0.5), v(2.3, 0.0, 1.4), 0.035, 0.02, Vec3::ONE).rod(v(0.3, 0.08, -0.16), v(1.4, 0.12, -0.5), 0.02, 0.035, Vec3::ONE).plain(); });
        s.glow(1.4).block(v(0.0, 0.13, 0.35), v(0.06, 0.05, 0.5), Vec3::ONE);
    }));
}

fn foe(s: &mut Sculpt, h: Hull) {
    match h {
        Hull::Kite => {
            s.of(Surface::Panel).ball(Vec3::ZERO, v(0.4, 0.34, 0.9), BONE);
            s.both(|s| {
                s.plate(&[v(0.1, 0.0, 1.0), v(1.9, 0.15, -0.2), v(0.2, 0.0, -1.1)], SHELL).plate(&[v(0.15, 0.0, -0.9), v(0.75, 0.75, -1.7), v(0.15, 0.0, -1.3)], BONE);
                s.glow(2.2).ball(v(1.85, 0.15, -0.2), Vec3::splat(0.11), HOT).of(Surface::Panel);
            });
            s.glow(3.0).ball(v(0.0, 0.05, 0.85), v(0.18, 0.18, 0.12), HOT);
        }
        Hull::Wasp => {
            s.of(Surface::Panel).ball(v(0.0, 0.0, 0.5), v(0.42, 0.42, 0.6), BONE).rod(v(0.0, 0.0, 0.2), v(0.0, 0.0, -1.7), 0.4, 0.05, SHELL);
            for i in 0..3 {
                s.ring(v(0.0, 0.0, -0.3 - i as f32 * 0.35), Vec3::Z, 0.36 - i as f32 * 0.08, 0.06, AMBER * 0.7);
            }
            s.both(|s| { s.plate(&[v(0.2, 0.1, 0.4), v(1.5, 1.0, -0.3), v(1.6, 0.8, -0.7), v(0.2, 0.1, -0.2)], SHELL).plate(&[v(0.2, -0.1, 0.4), v(1.5, -0.8, -0.3), v(1.5, -0.7, -0.6), v(0.2, -0.1, -0.2)], SHELL); });
            s.glow(3.0).both(|s| { s.ball(v(0.2, 0.14, 0.98), Vec3::splat(0.12), HOT); });
        }
        Hull::Gunship => {
            s.of(Surface::Tread).block(v(0.0, 0.2, -0.5), v(2.6, 1.7, 4.4), SHELL).of(Surface::Panel).block(v(0.0, 1.3, -1.0), v(1.5, 0.8, 2.2), BONE);
            s.both(|s| {
                s.of(Surface::Panel).block(v(2.2, 0.0, -0.6), v(1.6, 0.4, 2.6), BONE).block(v(3.1, 0.0, -0.3), v(0.5, 1.6, 3.4), SHELL);
                s.of(Surface::Grime).rod(v(2.2, -0.2, 0.4), v(2.2, -0.2, 2.4), 0.3, 0.24, DARK).glow(2.8).ring(v(2.2, -0.2, 2.4), Vec3::Z, 0.24, 0.07, HOT);
            });
            s.of(Surface::Grime).rod(v(0.0, -0.4, 1.4), v(0.0, -0.4, 2.9), 0.36, 0.28, DARK).glow(2.8).ring(v(0.0, -0.4, 2.9), Vec3::Z, 0.28, 0.08, HOT).block(v(0.0, 1.35, 0.15), v(1.1, 0.2, 0.1), HOT);
        }
        Hull::Mine => {
            s.of(Surface::Corroded).ball(Vec3::ZERO, Vec3::splat(1.0), SHELL);
            for y in [-0.7f32, 0.0, 0.7] {
                for (_, a) in around(if y == 0.0 { 8 } else { 5 }) {
                    let d = (a * (1.0 - y.abs() * 0.5) + Vec3::Y * y).normalize();
                    s.of(Surface::Grime).rod(d * 0.9, d * 1.75, 0.16, 0.03, BONE);
                }
            }
            s.glow(2.4).ring(Vec3::ZERO, Vec3::Y, 1.0, 0.07, HOT).ring(Vec3::ZERO, Vec3::X, 1.0, 0.07, HOT);
        }
        Hull::Railship => {
            s.of(Surface::Panel).block(v(0.0, 0.0, -1.8), v(1.8, 1.6, 3.4), SHELL).rod(v(0.0, 0.0, -3.4), v(0.0, 0.0, -4.4), 1.0, 0.7, STEEL);
            for x in [-0.55, 0.55] {
                s.of(Surface::Grime).block(v(x, 0.0, 2.2), v(0.34, 0.7, 6.0), DARK).glow(1.8).block(v(x * 0.62, 0.0, 2.2), v(0.06, 0.24, 5.8), v(1.0, 0.2, 0.3));
            }
            for i in 0..4 {
                s.of(Surface::Panel).ring(v(0.0, 0.0, i as f32 * 1.4), Vec3::Z, 0.95, 0.12, BONE);
            }
            s.both(|s| { s.of(Surface::Panel).plate(&[v(0.8, 0.0, -0.6), v(3.0, 0.9, -2.6), v(3.0, 0.9, -3.6), v(0.8, 0.0, -3.0)], BONE).plate(&[v(0.8, 0.0, -0.8), v(2.2, -1.0, -2.8), v(0.8, 0.0, -2.8)], SHELL); });
        }
        Hull::Hornet => {
            s.of(Surface::Panel).rod(v(0.0, 0.0, -0.9), v(0.0, 0.0, 1.4), 0.36, 0.02, BONE);
            for (_, a) in around(3) {
                let d = v(a.x, a.z, 0.0);
                s.plate(&[d * 0.2 + v(0.0, 0.0, 0.5), d * 1.2 + v(0.0, 0.0, -1.2), d * 0.2 + v(0.0, 0.0, -0.8)], SHELL);
            }
            s.glow(2.8).ball(v(0.0, 0.0, 1.25), v(0.12, 0.12, 0.3), HOT).ball(v(0.0, 0.0, -0.95), v(0.3, 0.3, 0.2), AMBER);
        }
        Hull::Bulwark => {
            // A great plate, and the ship behind it.
            for (_, a) in around(6) {
                s.of(Surface::Panel).block_at(Transform::from_translation(v(a.x, a.z, 0.0) * 1.35 + Vec3::Z * 1.0).with_rotation(Quat::from_rotation_z(-a.x.atan2(a.z))), v(1.6, 1.4, 0.5), BONE);
            }
            s.of(Surface::Tread).ball(Vec3::Z * 0.95, v(0.9, 0.9, 0.5), SHELL).of(Surface::Panel).rod(v(0.0, 0.0, 0.6), v(0.0, 0.0, -2.6), 0.9, 0.6, SHELL);
            s.glow(2.6).ring(Vec3::Z * 1.3, Vec3::Z, 0.72, 0.08, HOT).ball(Vec3::Z * 1.38, v(0.3, 0.3, 0.12), HOT);
        }
        Hull::Raider => {
            s.of(Surface::Panel).rod(v(0.0, 0.0, -1.2), v(0.0, 0.0, 1.5), 0.42, 0.1, BONE).ball(v(0.0, 0.2, 0.1), v(0.24, 0.26, 0.5), DARK);
            s.both(|s| {
                s.plate(&[v(0.25, 0.0, -0.9), v(2.1, 0.0, 0.9), v(2.1, 0.0, 1.5), v(0.3, 0.0, 0.2)], SHELL).plate(&[v(0.3, 0.1, -1.0), v(0.5, 1.0, -1.6), v(0.3, 0.1, -0.3)], BONE);
                s.glow(2.6).ball(v(2.1, 0.0, 1.4), v(0.09, 0.09, 0.25), HOT).ball(v(0.3, 0.0, -1.25), v(0.18, 0.18, 0.14), AMBER).of(Surface::Panel);
            });
        }
        Hull::Diver => {
            s.of(Surface::Panel).rod(v(0.0, 1.3, 0.0), v(0.0, -1.5, 0.0), 0.05, 0.4, BONE).ball(v(0.0, -0.5, 0.25), v(0.4, 0.55, 0.45), SHELL);
            for (_, a) in around(4) {
                s.plate(&[a * 0.25 + Vec3::Y * 0.3, a * 1.35 - Vec3::Y * 1.3, a * 0.3 - Vec3::Y * 1.3], SHELL);
            }
            s.glow(2.8).ball(v(0.0, -0.45, 0.66), v(0.2, 0.2, 0.1), HOT).ball(v(0.0, -1.55, 0.0), v(0.3, 0.14, 0.3), AMBER);
        }
        Hull::Talon => {
            s.of(Surface::Panel).ball(v(0.0, 0.0, -0.4), v(0.6, 0.5, 1.1), BONE);
            s.both(|s| {
                s.of(Surface::Panel).rod(v(0.3, 0.1, -0.4), v(1.5, 0.4, -0.2), 0.24, 0.18, SHELL).rod(v(1.5, 0.4, -0.2), v(1.45, -0.05, 1.5), 0.26, 0.05, SHELL).plate(&[v(1.5, 0.5, -0.4), v(1.9, 1.3, -1.4), v(1.4, 0.4, -1.1)], BONE);
                s.glow(2.8).ball(v(1.44, -0.05, 1.5), v(0.12, 0.12, 0.2), HOT).block(v(0.26, 0.16, 0.6), v(0.2, 0.08, 0.1), HOT);
            });
        }
        Hull::Skater => {
            s.of(Surface::Panel).ball(Vec3::ZERO, v(0.7, 0.24, 0.7), BONE);
            s.both(|s| {
                let mut at = v(0.4, 0.0, 0.2);
                for i in 0..6 {
                    let a = i as f32 * 0.24;
                    let next = v(0.4 + a.sin() * 2.1, 0.0, 0.5 - (1.0 - a.cos()) * 2.3);
                    s.plate(&[at + Vec3::Z * 0.35, next + Vec3::Z * 0.3, next - Vec3::Z * (0.4 - i as f32 * 0.05), at - Vec3::Z * 0.45], if i % 2 == 0 { SHELL } else { BONE });
                    at = next;
                }
                s.glow(2.4).ball(at, Vec3::splat(0.12), HOT).of(Surface::Panel);
            });
            s.glow(2.8).ring(Vec3::Y * 0.1, Vec3::Y, 0.5, 0.05, HOT).ball(v(0.0, 0.0, 0.66), v(0.22, 0.12, 0.12), HOT);
        }
        Hull::Pulsar => {
            for (_, a) in around(6) {
                let d = v(a.x, a.z, 0.0);
                s.of(Surface::Panel).rod(d * 0.5, d * 2.1, 0.26, 0.14, SHELL).ball(d * 1.2, v(0.3, 0.3, 0.3), BONE).glow(2.8).ball(d * 2.2 + Vec3::Z * 0.1, Vec3::splat(0.2), HOT);
            }
            s.of(Surface::Panel).ring(Vec3::ZERO, Vec3::Z, 1.2, 0.11, BONE).glow(3.0).ball(Vec3::Z * 0.2, v(0.6, 0.6, 0.45), v(1.0, 0.24, 0.3));
        }
    }
}

/// A row of small lights along something.
fn lights(s: &mut Sculpt, from: Vec3, to: Vec3, n: usize, ink: Vec3) {
    s.glow(2.0);
    for i in 0..n {
        s.ball(from.lerp(to, i as f32 / (n - 1).max(1) as f32), Vec3::splat(0.17), ink);
    }
    s.plain();
}

/// The hulls of the ten. Guns and hearts are put on where [`crate::book::BOSSES`] says.
fn boss(s: &mut Sculpt, n: usize) {
    let lamp = v(1.0, 0.55, 0.25);
    match n {
        0 => {
            // FORTRESS: a keep that flies: a drum, two bastions, a ram.
            s.of(Surface::Concrete).rod(v(0.0, 1.0, -9.0), v(0.0, 1.0, 3.5), 8.0, 6.0, SHELL).of(Surface::Panel);
            for i in 0..4 {
                s.ring(v(0.0, 1.0, -7.0 + i as f32 * 3.0), Vec3::Z, 7.9 - i as f32 * 0.5, 0.5, BONE);
            }
            s.both(|s| {
                s.of(Surface::Panel).block(v(8.5, 3.0, -3.0), v(6.0, 3.0, 6.0), SHELL).of(Surface::Concrete).rod(v(12.0, -3.0, -3.0), v(12.0, 9.0, -3.0), 3.2, 3.2, SHELL);
                for (_, a) in around(6) {
                    s.block(v(12.0, 9.8, -3.0) + a * 2.6, v(1.3, 1.8, 1.3), BONE);
                }
                s.glow(1.8).block(v(12.0, 6.5, 0.25), v(0.6, 1.8, 0.2), lamp).block(v(12.0, -0.5, 0.25), v(0.6, 1.8, 0.2), lamp);
            });
            s.of(Surface::Panel).block(v(0.0, -6.0, -1.0), v(6.0, 5.0, 9.0), SHELL).block(v(0.0, 9.0, -4.0), v(4.0, 6.0, 5.0), BONE);
            s.of(Surface::Tread).plate(&[v(-4.0, -4.0, 3.0), v(4.0, -4.0, 3.0), v(0.0, -3.0, 9.0)], STEEL).plate(&[v(-4.0, -2.0, 3.0), v(4.0, -2.0, 3.0), v(0.0, -3.0, 9.0)], STEEL);
            lights(s, v(-3.0, 11.0, -1.4), v(3.0, 11.0, -1.4), 5, HOT);
        }
        1 => {
            // DREADNOUGHT: seen from its bow: a long hull, stacked decks, a searchlight.
            s.of(Surface::Panel).rod(v(0.0, -1.0, -26.0), v(0.0, -1.0, 2.0), 7.0, 5.0, SHELL).plate(&[v(-5.0, -1.0, 2.0), v(0.0, 4.0, 2.0), v(0.0, -2.0, 9.0)], BONE).plate(&[v(5.0, -1.0, 2.0), v(0.0, 4.0, 2.0), v(0.0, -2.0, 9.0)], BONE).plate(&[v(-5.0, -1.0, 2.0), v(0.0, -6.0, 2.0), v(0.0, -2.0, 9.0)], SHELL).plate(&[v(5.0, -1.0, 2.0), v(0.0, -6.0, 2.0), v(0.0, -2.0, 9.0)], SHELL);
            for i in 0..4 {
                s.of(Surface::Panel).block(v(0.0, 5.0 + i as f32 * 2.0, -8.0 - i as f32), v(9.0 - i as f32 * 1.9, 2.0, 11.0 - i as f32 * 2.0), if i % 2 == 0 { BONE } else { SHELL });
                lights(s, v(-3.4 + i as f32 * 0.7, 5.2 + i as f32 * 2.0, -2.3), v(3.4 - i as f32 * 0.7, 5.2 + i as f32 * 2.0, -2.3), 6 - i, lamp);
            }
            s.of(Surface::Grime).rod(v(0.0, 12.0, -10.0), v(0.0, 19.0, -11.0), 0.4, 0.15, DARK);
            s.both(|s| { s.of(Surface::Panel).block(v(6.5, 0.5, -1.0), v(4.0, 12.5, 6.0), SHELL).block(v(11.0, 0.5, -5.0), v(6.0, 1.2, 9.0), BONE); });
            s.glow(3.2).ball(v(0.0, -4.4, 5.0), v(1.3, 1.3, 0.8), v(1.0, 0.85, 0.6));
        }
        2 => {
            // ORRERY: rings within rings.
            s.of(Surface::Panel).ball(v(0.0, 0.0, -1.0), Vec3::splat(4.2), SHELL);
            s.of(Surface::Grime).ring(Vec3::ZERO, Vec3::Z, 11.0, 0.45, BONE).ring(v(0.0, 0.0, -1.0), v(0.3, 1.0, 0.0), 7.4, 0.35, BONE).ring(v(0.0, 0.0, -1.0), v(1.0, -0.2, 0.2), 8.4, 0.35, SHELL);
            for (_, a) in around(12) {
                let d = v(a.x, a.z, 0.0);
                s.of(Surface::Panel).block_at(Transform::from_translation(d * 11.0).with_rotation(Quat::from_rotation_z(-a.x.atan2(a.z))), v(1.2, 0.8, 1.2), SHELL).glow(2.0).ball(d * 11.0 + Vec3::Z * 0.7, Vec3::splat(0.2), lamp);
            }
            for (_, a) in around(4) {
                let d = v(a.x + a.z, a.z - a.x, 0.0) * std::f32::consts::FRAC_1_SQRT_2;
                s.of(Surface::Grime).rod(d * 4.0, d * 11.0, 0.3, 0.3, STEEL);
            }
        }
        3 => {
            // PIKE: one long spear, and vanes.
            s.of(Surface::Panel).rod(v(0.0, 0.0, -18.0), v(0.0, 0.0, 6.0), 3.6, 2.6, SHELL).rod(v(0.0, 0.0, 6.0), v(0.0, 0.0, 9.0), 2.6, 3.4, BONE);
            for i in 0..5 {
                s.ring(v(0.0, 0.0, -14.0 + i as f32 * 4.0), Vec3::Z, 3.6, 0.4, BONE);
            }
            s.both(|s| {
                s.of(Surface::Panel).plate(&[v(2.0, 1.0, 2.0), v(13.0, 5.5, -8.0), v(13.0, 5.5, -11.0), v(2.0, 1.0, -10.0)], SHELL).plate(&[v(2.0, -1.0, 4.0), v(7.5, -6.5, -3.0), v(7.5, -6.5, -6.0), v(2.0, -1.0, -6.0)], BONE);
                s.of(Surface::Grime).rod(v(9.0, 3.5, 0.0), v(8.5, 3.3, -8.0), 0.9, 0.7, STEEL).rod(v(5.5, -4.0, 3.0), v(5.0, -3.8, -5.0), 0.9, 0.7, STEEL);
                lights(s, v(4.0, 2.3, 0.4), v(12.0, 5.4, -6.8), 6, HOT);
            });
            s.of(Surface::Panel).plate(&[v(0.0, 2.5, 2.0), v(0.0, 11.0, -12.0), v(0.0, 11.0, -15.0), v(0.0, 2.5, -10.0)], BONE);
            for (_, a) in around(3) {
                s.of(Surface::Grime).rod(v(a.x, a.z, 0.0) * 3.0 + Vec3::Z * 8.0, v(a.x, a.z, 0.0) * 1.6 + Vec3::Z * 15.0, 0.5, 0.05, STEEL);
            }
        }
        4 => {
            // LOOM: a frame with threads of light across it.
            s.both(|s| {
                s.of(Surface::Panel).block(v(13.0, 0.0, -2.0), v(3.0, 21.0, 4.0), SHELL);
                for i in 0..6 {
                    s.block(v(11.3, -7.5 + i as f32 * 3.0, -1.4), v(1.0, 0.8, 3.0), BONE);
                }
            });
            s.of(Surface::Panel).block(v(0.0, 10.0, -2.0), v(28.0, 2.6, 4.0), SHELL).block(v(0.0, -10.0, -2.0), v(28.0, 2.6, 4.0), SHELL);
            s.glow(1.5);
            for i in -8..=8 {
                if i != 0 {
                    let x = i as f32 * 1.25;
                    s.rod(v(x, -9.0, -2.0), v(x * 0.3, 0.0, -1.5), 0.045, 0.045, lamp).rod(v(x * 0.3, 0.0, -1.5), v(x, 9.0, -2.0), 0.045, 0.045, lamp);
                }
            }
            s.of(Surface::Panel).ball(v(0.0, 0.0, -2.0), v(4.4, 4.4, 3.4), SHELL);
            for y in [-5.2f32, 5.2] {
                s.of(Surface::Grime).rod(v(-11.6, y, -1.2), v(11.6, y, -1.2), 0.4, 0.4, STEEL);
            }
        }
        5 => {
            // HARRIER: a wide bird of prey, wings bent.
            s.of(Surface::Panel).rod(v(0.0, 0.0, -14.0), v(0.0, 0.5, 5.0), 2.2, 3.4, SHELL).plate(&[v(-2.6, 3.0, 4.0), v(2.6, 3.0, 4.0), v(0.0, -1.0, 12.0)], BONE).plate(&[v(-2.6, -2.0, 4.0), v(2.6, -2.0, 4.0), v(0.0, -1.0, 12.0)], SHELL);
            s.both(|s| {
                s.of(Surface::Panel).plate(&[v(2.0, 1.0, 3.0), v(9.0, 3.5, 2.0), v(9.0, 3.5, -5.0), v(2.0, 1.0, -7.0)], BONE).plate(&[v(9.0, 3.5, 2.0), v(20.0, -1.0, -7.0), v(20.5, -1.4, -9.5), v(9.0, 3.5, -5.0)], SHELL);
                for i in 0..5 {
                    let x = 10.0 + i as f32 * 2.1;
                    s.plate(&[v(x, 3.0 - i as f32 * 0.8, -4.0 - i as f32 * 0.7), v(x + 2.0, 2.2 - i as f32 * 0.8, -5.0 - i as f32 * 0.8), v(x + 3.0, 1.4 - i as f32 * 0.8, -12.0 - i as f32 * 0.4)], BONE);
                }
                s.of(Surface::Grime).rod(v(4.5, -0.8, -8.0), v(4.5, -0.4, 1.0), 1.5, 1.2, STEEL).glow(2.6).ball(v(4.5, -0.8, -8.2), v(1.2, 1.2, 0.5), AMBER);
                lights(s, v(3.0, 1.5, 3.0), v(19.0, -0.6, -6.6), 9, HOT);
                s.glow(3.0).block(v(1.2, 2.0, 7.4), v(1.0, 0.24, 0.5), HOT).of(Surface::Panel).plate(&[v(0.6, 1.0, -10.0), v(4.0, 7.5, -16.0), v(3.4, 7.0, -17.5), v(0.6, 1.0, -14.0)], SHELL);
            });
        }
        6 => {
            // GYRE: a wheel of blades.
            s.of(Surface::Panel).ring(Vec3::ZERO, Vec3::Z, 12.0, 1.2, SHELL).ring(Vec3::Z * -1.0, Vec3::Z, 7.4, 0.7, BONE);
            for (a, d) in around(12) {
                let r = v(d.x, d.z, 0.0);
                let t = v(r.y, -r.x, 0.0);
                s.of(Surface::Panel).plate(&[r * 12.6, r * 13.0 + t * 3.0, r * 17.0 + t * 4.5 + Vec3::Z * -2.0], if (a * 6.0 / PI) as i32 % 2 == 0 { BONE } else { SHELL });
                s.of(Surface::Grime).rod(r * 4.0, r * 11.4 + t * 1.2, 0.35, 0.5, STEEL);
                s.glow(2.2).ball(r * 12.0 + Vec3::Z * 1.25, Vec3::splat(0.28), HOT);
            }
            s.of(Surface::Panel).ball(v(0.0, 0.0, -1.0), v(4.6, 4.6, 3.6), SHELL);
        }
        7 => {
            // ECLIPSE: a dark disc with a burning edge.
            s.of(Surface::Grime).ball(v(0.0, 0.0, -2.0), v(9.0, 9.0, 3.0), v(0.05, 0.045, 0.07));
            s.glow(2.4).ring(v(0.0, 0.0, -2.2), Vec3::Z, 9.4, 0.22, v(1.0, 0.72, 0.32)).glow(1.0).ring(v(0.0, 0.0, -2.8), Vec3::Z, 10.2, 0.12, AMBER);
            for (a, d) in around(20) {
                let r = v(d.x, d.z, 0.0);
                s.glow(1.0).rod(r * 9.9 + Vec3::Z * -2.6, r * (12.0 + 3.0 * (a * 5.0).sin().abs()) + Vec3::Z * -4.0, 0.16, 0.02, v(1.0, 0.6, 0.25));
            }
            s.both(|s| {
                for (y, x) in [(2.0, 14.0), (9.0, 11.0), (-7.0, 10.0)] {
                    s.of(Surface::Panel).rod(v(x * 0.55, y * 0.6, -2.6), v(x, y, -1.4), 1.0, 0.7, SHELL);
                }
                s.of(Surface::Panel).block_at(Transform::from_xyz(4.6, 0.0, 0.7).with_rotation(Quat::from_rotation_y(0.25)), v(1.0, 9.0, 0.7), SHELL);
            });
        }
        8 => {
            // IMPERATOR: a crowned head on a throne of plates.
            s.of(Surface::Panel).block(v(0.0, 1.0, -5.0), v(12.0, 13.0, 10.0), SHELL).block(v(0.0, 8.0, -4.0), v(9.0, 4.0, 9.0), BONE);
            for i in -3..=3 {
                let h = 5.5 - (i as f32).abs() * 0.9;
                s.of(Surface::Panel).rod(v(i as f32 * 1.7, 10.0, 0.0), v(i as f32 * 2.1, 10.0 + h, -0.6), 0.8, 0.05, v(0.55, 0.42, 0.18)).glow(2.6).ball(v(i as f32 * 1.7, 10.2, 0.8), Vec3::splat(0.32), HOT);
            }
            s.both(|s| {
                s.glow(3.2).block_at(Transform::from_xyz(3.1, 6.6, 0.4).with_rotation(Quat::from_rotation_z(0.25)), v(2.4, 0.6, 0.6), HOT);
                s.of(Surface::Panel).block_at(Transform::from_xyz(9.5, 4.0, -4.0).with_rotation(Quat::from_rotation_z(-0.22)), v(8.0, 4.0, 6.0), BONE).block_at(Transform::from_xyz(13.5, 1.5, -5.0).with_rotation(Quat::from_rotation_z(-0.4)), v(5.0, 7.0, 5.0), SHELL);
                s.of(Surface::Grime).block(v(5.5, -6.0, -1.0), v(5.0, 5.0, 8.0), STEEL);
                lights(s, v(6.5, 6.4, -0.8), v(13.5, 5.0, -1.6), 6, lamp);
                s.of(Surface::Panel).plate(&[v(12.0, 5.0, -7.0), v(20.0, 15.0, -11.0), v(17.0, 2.0, -9.0)], SHELL);
            });
            s.of(Surface::Tread).block(v(0.0, -5.6, 0.0), v(6.0, 3.6, 7.0), SHELL);
        }
        _ => {
            // HELIOS: a sun held in four great arms.
            s.glow(1.6).ball(v(0.0, 0.0, -2.5), Vec3::splat(5.0), v(1.0, 0.42, 0.1));
            for i in 0..3 {
                s.of(Surface::Grime).ring(v(0.0, 0.0, -2.5), Quat::from_rotation_z(i as f32 * TAU / 6.0) * v(1.0, 0.0, 0.35), 5.6, 0.35, STEEL);
            }
            for (_, d) in around(4) {
                let r = v(d.x, d.z, 0.0);
                let t = v(r.y, -r.x, 0.0);
                s.of(Surface::Panel).rod(r * 5.0 + Vec3::Z * -2.0, r * 9.0 + Vec3::Z * 0.2, 1.3, 1.7, SHELL).plate(&[r * 8.0 + t * 1.6, r * 17.0 + t * 0.6 + Vec3::Z * -6.0, r * 8.0 - t * 1.6], BONE);
                for k in [-1.0, 1.0] {
                    s.of(Surface::Panel).plate(&[r * 6.0 + t * k * 1.5, r * 10.0 + t * k * 6.0 + Vec3::Z * -3.0, r * 7.0 + t * k * 7.4 + Vec3::Z * -4.0, r * 4.6 + t * k * 3.4 + Vec3::Z * -1.5], SHELL);
                    s.glow(1.8).rod(r * 7.0 + t * k * 1.7 + Vec3::Z * 0.1, r * 16.0 + t * k * 0.7 + Vec3::Z * -5.4, 0.12, 0.05, v(1.0, 0.7, 0.3));
                }
            }
            s.of(Surface::Panel).ring(v(0.0, 0.0, -3.0), Vec3::Z, 13.4, 0.5, BONE).glow(1.8).ring(v(0.0, 0.0, -2.6), Vec3::Z, 13.4, 0.16, v(1.0, 0.6, 0.2));
        }
    }
}
