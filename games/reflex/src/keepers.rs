//! What the eighteen keepers look like: a body, and limbs that move by themselves. All of them
//! are about three metres tall and look towards -Z.

use oz_arcade::easel::{Sculpt, Surface, around};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// How the limbs of one move.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Limbs {
    None,
    /// Two, beating like wings.
    Wings,
    /// So many, going round at this distance, height and speed.
    Orbit(u8, f32, f32, f32),
    /// Hangs from above and swings.
    Swing,
    /// Turns about its own middle, facing you.
    Wheel(f32),
}

pub struct Shape {
    pub color: Vec3,
    pub limbs: Limbs,
    pub body: Sculpt,
    pub limb: Sculpt,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const DARK: Vec3 = Vec3::new(0.035, 0.04, 0.055);

fn eyes(s: &mut Sculpt, y: f32, z: f32, apart: f32, size: f32, color: Vec3) {
    s.glow(5.0);
    for x in [-apart, apart] {
        s.ball(v(x, y, z), v(size, size * 1.3, size * 0.6), color);
    }
    s.plain();
}

pub fn shape(k: u8) -> Shape {
    let (mut b, mut l) = (Sculpt::new(), Sculpt::new());
    let (color, limbs) = match k % 18 {
        // MOTHLAMP: a furred body round a lamp, and two great dusty wings.
        0 => {
            let c = v(1.0, 0.62, 0.22);
            b.rod(v(0.0, -1.3, 0.2), v(0.0, 0.2, 0.0), 0.12, 0.42, v(0.3, 0.2, 0.12)).ball(v(0.0, 0.35, 0.0), v(0.5, 0.45, 0.45), v(0.42, 0.3, 0.18)).ball(v(0.0, 0.9, -0.1), v(0.34, 0.32, 0.32), v(0.3, 0.2, 0.12));
            b.both(|s| { s.rod(v(0.12, 1.1, -0.2), v(0.55, 1.75, -0.5), 0.03, 0.015, v(0.5, 0.36, 0.2)); });
            for i in 0..5 {
                b.ring(v(0.0, -0.9 + i as f32 * 0.22, 0.15), Vec3::Y, 0.18 + i as f32 * 0.05, 0.05, v(0.5, 0.36, 0.2));
            }
            b.glow(5.0).ball(v(0.0, 0.3, -0.38), v(0.2, 0.24, 0.14), c);
            eyes(&mut b, 0.95, -0.38, 0.16, 0.09, c);
            l.plate(&[v(0.2, 0.4, 0.0), v(1.0, 1.5, 0.1), v(2.4, 1.7, 0.2), v(2.5, 0.7, 0.2), v(1.3, 0.0, 0.1)], v(0.34, 0.24, 0.15));
            l.plate(&[v(0.2, 0.2, 0.05), v(1.3, 0.0, 0.1), v(1.8, -0.9, 0.2), v(1.0, -1.4, 0.2), v(0.3, -0.5, 0.1)], v(0.26, 0.17, 0.11));
            l.glow(2.2).ring(v(1.75, 1.05, 0.08), Vec3::Z, 0.3, 0.045, c).ball(v(1.75, 1.05, 0.05), v(0.12, 0.12, 0.04), c).ring(v(1.15, -0.65, 0.08), Vec3::Z, 0.17, 0.03, c);
            for i in 0..5 {
                let t = i as f32 / 4.0;
                l.rod(v(0.25, 0.35 - t * 0.2, 0.06), v(2.3, 1.6 - t * 1.3, 0.16), 0.015, 0.008, c * 0.5);
            }
            (c, Limbs::Wings)
        }
        // BRASS BELL: a great bell with a face, and its clapper.
        1 => {
            let c = v(1.0, 0.72, 0.3);
            let brass = v(0.55, 0.36, 0.12);
            for (y0, y1, r0, r1) in [(-1.1, -0.8, 1.45, 1.2), (-0.8, 0.2, 1.2, 0.85), (0.2, 0.9, 0.85, 0.7), (0.9, 1.25, 0.7, 0.25)] {
                b.rod(v(0.0, y0, 0.0), v(0.0, y1, 0.0), r0, r1, brass);
            }
            for (y, r) in [(-1.1, 1.45), (-0.78, 1.22), (0.2, 0.87), (0.85, 0.73)] {
                b.ring(v(0.0, y, 0.0), Vec3::Y, r, 0.07, brass * 1.5);
            }
            b.ring(v(0.0, 1.5, 0.0), Vec3::Z, 0.25, 0.07, brass * 1.3).block(v(0.0, 1.8, 0.0), v(2.4, 0.18, 0.25), v(0.12, 0.08, 0.05));
            b.glow(3.0).block(v(0.0, -0.3, -1.06), v(0.7, 0.07, 0.1), c);
            eyes(&mut b, 0.15, -0.9, 0.3, 0.13, c);
            l.rod(v(0.0, -0.2, 0.0), v(0.0, -1.7, 0.0), 0.06, 0.06, v(0.2, 0.15, 0.1)).ball(v(0.0, -1.8, 0.0), Vec3::splat(0.3), brass * 1.4);
            (c, Limbs::Swing)
        }
        // CINDER WICK: a candle alight at both ends.
        2 => {
            let c = v(1.0, 0.42, 0.12);
            let wax = v(0.72, 0.6, 0.45);
            b.rod(v(0.0, -1.1, 0.0), v(0.0, 1.1, 0.0), 0.5, 0.42, wax);
            for (i, at) in around(9) {
                let long = 0.3 + (i * 7.3).sin().abs() * 0.8;
                b.rod(v(0.0, 1.1, 0.0) + at * 0.42, v(0.0, 1.1 - long, 0.0) + at * 0.5, 0.09, 0.05, wax * 1.1).ball(v(0.0, 1.1 - long, 0.0) + at * 0.5, Vec3::splat(0.08), wax * 1.1);
            }
            b.glow(6.0).ball(v(0.0, 1.55, 0.0), v(0.2, 0.42, 0.2), c).ball(v(0.0, -1.5, 0.0), v(0.18, 0.38, 0.18), c).glow(2.0).block(v(0.0, -0.2, -0.47), v(0.35, 0.06, 0.05), c);
            eyes(&mut b, 0.2, -0.45, 0.17, 0.09, c);
            l.glow(4.0).gem(Vec3::ZERO, v(0.09, 0.16, 0.09), c);
            (c, Limbs::Orbit(5, 1.0, 0.0, 1.4))
        }
        // RIMEHART: a stag's head of ice.
        3 => {
            let c = v(0.35, 0.75, 1.0);
            let ice = v(0.5, 0.68, 0.8);
            b.gem(v(0.0, 0.1, 0.0), v(0.55, 0.75, 0.6), ice).gem(v(0.0, -0.45, -0.5), v(0.28, 0.35, 0.6), ice * 0.8).gem(v(0.0, -1.0, 0.3), v(0.75, 0.8, 0.5), ice * 0.5);
            b.both(|s| {
                let mut from = v(0.25, 0.6, 0.0);
                for (i, to) in [v(0.75, 1.2, 0.1), v(1.0, 1.9, -0.05), v(1.55, 2.3, -0.2)].into_iter().enumerate() {
                    s.rod(from, to, 0.1 - i as f32 * 0.025, 0.07 - i as f32 * 0.025, ice * 1.2);
                    s.rod(to, to + v(-0.25 + i as f32 * 0.2, 0.6, -0.35), 0.06, 0.01, ice * 1.3);
                    from = to;
                }
                s.gem(v(0.5, 0.35, 0.1), v(0.25, 0.1, 0.12), ice);
            });
            b.glow(3.0).gem(v(0.0, 0.45, -0.52), v(0.09, 0.2, 0.09), c);
            eyes(&mut b, 0.12, -0.42, 0.28, 0.08, c);
            l.gem(Vec3::ZERO, v(0.12, 0.45, 0.12), ice).glow(1.5).gem(Vec3::ZERO, v(0.05, 0.5, 0.05), c);
            (c, Limbs::Orbit(6, 1.7, -0.2, -0.5))
        }
        // THE FACET: a great cut stone inside a cage of mirrors.
        4 => {
            let c = v(0.8, 0.35, 1.0);
            b.gem(Vec3::ZERO, v(0.8, 1.3, 0.8), v(0.4, 0.28, 0.55));
            b.at = Transform::from_rotation(Quat::from_rotation_y(0.78));
            b.gem(Vec3::ZERO, v(0.7, 1.0, 0.7), v(0.5, 0.36, 0.66));
            b.at = Transform::IDENTITY;
            b.glow(2.5).ring(Vec3::ZERO, v(0.3, 1.0, 0.2), 1.25, 0.025, c).ring(Vec3::ZERO, v(-0.8, 0.6, 0.0), 1.35, 0.025, c).gem(v(0.0, 0.1, -0.72), v(0.3, 0.12, 0.15), v(1.0, 1.0, 1.0));
            b.plain();
            l.of(Surface::Panel).block(Vec3::ZERO, v(0.7, 0.95, 0.05), v(0.6, 0.62, 0.7)).glow(2.0);
            l.block(v(0.0, 0.5, 0.0), v(0.74, 0.03, 0.07), c).block(v(0.0, -0.5, 0.0), v(0.74, 0.03, 0.07), c);
            (c, Limbs::Orbit(5, 1.9, 0.1, 0.6))
        }
        // UNDERTOW: a jellied hood over long arms.
        5 => {
            let c = v(0.1, 0.85, 0.8);
            b.ball(v(0.0, 0.5, 0.0), v(1.15, 0.85, 1.15), v(0.05, 0.22, 0.26)).ring(v(0.0, 0.2, 0.0), Vec3::Y, 1.08, 0.13, v(0.08, 0.34, 0.36));
            for (i, at) in around(9) {
                let mut p = at * 0.85 + v(0.0, 0.1, 0.0);
                for j in 0..4 {
                    let q = p + v((i * 3.0 + j as f32).sin() * 0.18, -0.45, (i * 2.0 + j as f32 * 1.3).cos() * 0.18);
                    b.rod(p, q, 0.11 - j as f32 * 0.02, 0.09 - j as f32 * 0.022, v(0.06, 0.26, 0.3));
                    p = q;
                }
                b.glow(3.0).ball(p, Vec3::splat(0.05), c).plain();
            }
            b.glow(2.0).ring(v(0.0, 0.95, 0.0), Vec3::Y, 0.75, 0.03, c).ring(v(0.0, 1.2, 0.0), Vec3::Y, 0.4, 0.03, c);
            eyes(&mut b, 0.45, -1.08, 0.35, 0.15, c);
            l.glow(1.8).ball(Vec3::ZERO, Vec3::splat(0.09), c);
            (c, Limbs::Orbit(7, 1.7, -0.6, 0.9))
        }
        // PENDULARCH: a clock that walks, its hands and its pendulum.
        6 => {
            let c = v(0.95, 0.85, 0.55);
            b.of(Surface::Planks).block(v(0.0, 0.0, 0.1), v(1.3, 2.6, 0.7), v(0.3, 0.17, 0.09)).plain();
            b.block(v(0.0, 1.4, 0.1), v(1.6, 0.2, 0.9), v(0.4, 0.25, 0.12)).block(v(0.0, -1.35, 0.1), v(1.6, 0.2, 0.9), v(0.4, 0.25, 0.12)).plate(&[v(-0.8, 1.5, -0.2), v(0.8, 1.5, -0.2), v(0.0, 2.15, -0.2)], v(0.36, 0.2, 0.1));
            b.rod(v(0.0, 0.75, -0.2), v(0.0, 0.75, -0.32), 0.58, 0.58, v(0.75, 0.7, 0.55)).ring(v(0.0, 0.75, -0.32), Vec3::Z, 0.58, 0.06, v(0.7, 0.5, 0.2));
            for (_, at) in around(12) {
                b.block(v(at.x * 0.48, 0.75 + at.z * 0.48, -0.34), v(0.04, 0.09, 0.03), DARK);
            }
            eyes(&mut b, 0.85, -0.35, 0.2, 0.08, c);
            b.block(v(0.0, -0.55, -0.27), v(0.75, 1.2, 0.05), v(0.02, 0.02, 0.03));
            l.rod(v(0.0, 0.0, -0.34), v(0.0, -1.0, -0.34), 0.025, 0.025, v(0.7, 0.5, 0.2)).glow(1.6).rod(v(0.0, -1.0, -0.3), v(0.0, -1.0, -0.38), 0.2, 0.2, v(1.0, 0.7, 0.25));
            (c, Limbs::Swing)
        }
        // THE VANE: a weathercock over four blades.
        7 => {
            let c = v(0.55, 0.9, 0.75);
            let copper = v(0.16, 0.4, 0.34);
            b.rod(v(0.0, -1.7, 0.0), v(0.0, 0.6, 0.0), 0.1, 0.06, v(0.2, 0.22, 0.24)).ball(v(0.0, 0.85, 0.05), v(0.28, 0.42, 0.55), copper).ball(v(0.0, 1.35, -0.4), v(0.18, 0.24, 0.22), copper * 1.2).rod(v(0.0, 1.32, -0.6), v(0.0, 1.27, -0.9), 0.08, 0.01, v(0.8, 0.6, 0.2));
            for i in 0..4 {
                b.plate(&[v(0.0, 0.8, 0.4), v(0.0, 1.0 + i as f32 * 0.3, 1.0), v(0.0, 1.25 + i as f32 * 0.32, 1.2 - i as f32 * 0.1)], copper * (0.8 + i as f32 * 0.2));
            }
            b.plate(&[v(0.0, 1.5, -0.2), v(0.0, 1.85, -0.35), v(0.0, 1.6, -0.5)], v(0.7, 0.15, 0.1));
            b.both(|s| { s.glow(5.0).ball(v(0.17, 1.4, -0.45), Vec3::splat(0.06), c).plain(); });
            for i in 0..4 {
                l.at = Transform::from_rotation(Quat::from_rotation_z(i as f32 * TAU / 4.0));
                l.plate(&[v(0.1, 0.0, 0.0), v(0.35, 1.7, 0.12), v(0.75, 1.6, -0.12), v(0.3, 0.1, -0.05)], copper).glow(1.6).rod(v(0.35, 1.7, 0.12), v(0.75, 1.6, -0.12), 0.025, 0.025, c).plain();
            }
            (c, Limbs::Wheel(2.4))
        }
        // TWIN ECLIPSE: a black sun in its corona.
        8 => {
            let c = v(1.0, 0.55, 0.15);
            b.ball(Vec3::ZERO, Vec3::splat(1.05), v(0.008, 0.008, 0.012));
            b.glow(4.0).ring(v(0.0, 0.0, 0.1), Vec3::Z, 1.12, 0.05, c);
            for (i, at) in around(18) {
                let long = 0.25 + (i * 5.1).sin().abs() * 0.5;
                let d = v(at.x, at.z, 0.12);
                b.glow(2.5).rod(d * 1.15, v(at.x, at.z, 0.12) * (1.2 + long), 0.05, 0.005, c);
            }
            b.glow(3.0).ball(v(0.0, 0.0, -1.02), v(0.42, 0.12, 0.06), c).glow(0.0).plain().ball(v(0.0, 0.0, -1.07), v(0.09, 0.13, 0.04), DARK);
            (c, Limbs::None)
        }
        // SILKMOTHER: eight legs and too many eyes.
        9 => {
            let c = v(0.9, 0.9, 1.0);
            b.ball(v(0.0, 0.3, 0.7), v(0.85, 0.75, 1.0), v(0.13, 0.11, 0.17)).ball(v(0.0, 0.1, -0.35), v(0.5, 0.4, 0.5), v(0.18, 0.15, 0.22));
            for i in 0..4 {
                b.glow(1.2).ring(v(0.0, 0.3, 0.3 + i as f32 * 0.28), Vec3::Z, 0.72 - i as f32 * 0.09, 0.02, c).plain();
            }
            b.both(|s| {
                for i in 0..4 {
                    let z = -0.6 + i as f32 * 0.35;
                    let knee = v(1.3, 1.1 - (i as f32 - 1.5).abs() * 0.2, z * 2.0);
                    s.rod(v(0.35, 0.1, z), knee, 0.09, 0.06, v(0.16, 0.14, 0.2)).rod(knee, v(2.0, -1.5, z * 3.0), 0.06, 0.015, v(0.22, 0.19, 0.28));
                }
                s.rod(v(0.15, -0.1, -0.75), v(0.1, -0.45, -0.85), 0.06, 0.01, v(0.8, 0.8, 0.85));
            });
            eyes(&mut b, 0.25, -0.78, 0.14, 0.1, c);
            eyes(&mut b, 0.4, -0.68, 0.3, 0.06, c);
            eyes(&mut b, 0.45, -0.62, 0.1, 0.05, c);
            (c, Limbs::None)
        }
        // THE CHOIR: a singing head (it has three).
        10 => {
            let c = v(0.75, 0.8, 1.0);
            let stone = v(0.5, 0.5, 0.56);
            b.of(Surface::Stone).ball(v(0.0, 0.4, 0.0), v(0.62, 0.8, 0.62), stone).rod(v(0.0, -1.4, 0.0), v(0.0, -0.2, 0.0), 0.75, 0.32, stone * 0.7).plain();
            b.block(v(0.0, 0.72, -0.56), v(0.8, 0.1, 0.18), stone * 0.8).block(v(0.0, 0.42, -0.64), v(0.12, 0.34, 0.16), stone).ball(v(0.0, -0.02, -0.52), v(0.2, 0.27, 0.12), DARK);
            b.glow(2.0).ball(v(0.0, -0.02, -0.56), v(0.13, 0.19, 0.1), c).glow(1.8).ring(v(0.0, 1.35, 0.0), Vec3::Y, 0.55, 0.035, c);
            eyes(&mut b, 0.56, -0.56, 0.24, 0.08, c);
            (c, Limbs::None)
        }
        // MARIONETTE: a jointed doll on strings.
        11 => {
            let c = v(1.0, 0.3, 0.35);
            let wood = v(0.62, 0.42, 0.26);
            b.ball(v(0.0, 1.0, 0.0), v(0.38, 0.45, 0.38), wood * 1.3).rod(v(0.0, -0.25, 0.0), v(0.0, 0.55, 0.0), 0.25, 0.42, v(0.5, 0.06, 0.09)).rod(v(0.0, 1.35, 0.0), v(0.1, 2.0, 0.1), 0.38, 0.02, v(0.5, 0.06, 0.09));
            b.glow(2.5).ball(v(0.1, 2.0, 0.1), Vec3::splat(0.09), c).plain();
            b.both(|s| {
                s.ball(v(0.48, 0.45, 0.0), Vec3::splat(0.13), wood).rod(v(0.5, 0.42, 0.0), v(0.95, 0.75, -0.1), 0.08, 0.07, wood).ball(v(0.95, 0.75, -0.1), Vec3::splat(0.1), wood).rod(v(0.95, 0.75, -0.1), v(1.1, 1.35, -0.3), 0.07, 0.05, wood);
                s.rod(v(0.18, -0.3, 0.0), v(0.3, -0.95, -0.1), 0.1, 0.08, wood).ball(v(0.3, -0.95, -0.1), Vec3::splat(0.1), wood).rod(v(0.3, -0.95, -0.1), v(0.28, -1.6, 0.05), 0.08, 0.06, wood).block(v(0.28, -1.64, -0.06), v(0.16, 0.1, 0.34), DARK);
                s.glow(0.7).rod(v(1.1, 1.35, -0.3), v(0.7, 7.0, 0.0), 0.008, 0.008, Vec3::ONE).rod(v(0.3, -0.95, -0.1), v(0.3, 7.0, 0.0), 0.008, 0.008, Vec3::ONE).plain();
            });
            b.block(v(0.0, 0.82, -0.36), v(0.2, 0.03, 0.05), DARK);
            eyes(&mut b, 1.05, -0.34, 0.14, 0.07, c);
            (c, Limbs::None)
        }
        // HOLLOW CROWN: a crown over nothing, on a cloak.
        12 => {
            let c = v(1.0, 0.8, 0.25);
            let gold = v(0.7, 0.45, 0.1);
            b.ring(v(0.0, 1.1, 0.0), Vec3::Y, 0.6, 0.1, gold);
            for (_, at) in around(8) {
                b.gem(v(0.0, 1.5, 0.0) + at * 0.6, v(0.12, 0.45, 0.12), gold * 1.2).glow(3.0).ball(v(0.0, 1.98, 0.0) + at * 0.6, Vec3::splat(0.06), c).ball(v(0.0, 1.1, 0.0) + at * 0.7, Vec3::splat(0.06), v(1.0, 0.15, 0.2)).plain();
            }
            for (i, at) in around(14) {
                let w = 0.9 + (i * 4.0).sin() * 0.12;
                b.rod(v(0.0, 0.45, 0.1) + at * 0.42, v(0.0, -1.6, 0.2) + at * w * 1.15, 0.16, 0.26, v(0.24, 0.03, 0.07));
            }
            b.ring(v(0.0, 0.48, 0.1), Vec3::Y, 0.48, 0.14, v(0.7, 0.68, 0.62));
            eyes(&mut b, 0.88, -0.35, 0.19, 0.1, c);
            l.glow(0.9).rod(v(0.0, -0.7, 0.0), v(0.0, 0.7, 0.0), 0.03, 0.03, gold).glow(3.0).gem(v(0.0, 0.85, 0.0), v(0.13, 0.2, 0.13), c);
            (c, Limbs::Orbit(2, 1.3, 0.3, 0.35))
        }
        // THE SCRIBE: a robe with a quill, and pages.
        13 => {
            let c = v(0.35, 0.5, 1.0);
            let robe = v(0.07, 0.09, 0.2);
            b.rod(v(0.0, -1.6, 0.0), v(0.0, 0.6, 0.0), 0.85, 0.35, robe).ball(v(0.0, 0.85, 0.05), v(0.42, 0.5, 0.45), robe * 1.3).ball(v(0.0, 0.82, -0.2), v(0.28, 0.36, 0.25), v(0.005, 0.005, 0.01));
            b.rod(v(0.35, 0.3, -0.1), v(0.85, 0.1, -0.6), 0.14, 0.1, robe * 1.4).rod(v(0.85, -0.15, -0.6), v(1.1, 1.3, -0.5), 0.015, 0.03, v(0.8, 0.8, 0.75)).plate(&[v(0.95, 0.35, -0.57), v(0.85, 1.4, -0.5), v(1.25, 1.75, -0.48), v(1.3, 1.0, -0.5)], v(0.75, 0.78, 0.9));
            b.glow(3.0).ball(v(0.84, -0.18, -0.6), Vec3::splat(0.05), c);
            eyes(&mut b, 0.88, -0.42, 0.13, 0.07, c);
            l.block(Vec3::ZERO, v(0.42, 0.56, 0.02), v(0.8, 0.77, 0.66)).glow(1.0);
            for i in 0..5 {
                l.block(v(-0.03, 0.18 - i as f32 * 0.09, -0.015), v(0.28 - (i % 2) as f32 * 0.07, 0.02, 0.01), c * 0.7);
            }
            (c, Limbs::Orbit(7, 1.6, 0.0, 0.8))
        }
        // LODESTONE: a rock held together by its own pull.
        14 => {
            let c = v(1.0, 0.25, 0.2);
            b.of(Surface::Stone).gem(Vec3::ZERO, v(0.75, 0.9, 0.7), v(0.2, 0.2, 0.24));
            b.at = Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, 0.5, 0.9, 0.3));
            b.gem(Vec3::ZERO, v(0.85, 0.7, 0.75), v(0.26, 0.26, 0.3)).plain();
            b.at = Transform::IDENTITY;
            b.block(v(0.0, 0.75, 0.0), v(0.7, 0.35, 0.6), v(0.6, 0.08, 0.06)).block(v(0.0, -0.75, 0.0), v(0.7, 0.35, 0.6), v(0.5, 0.52, 0.58));
            eyes(&mut b, 0.1, -0.62, 0.25, 0.11, c);
            l.of(Surface::Stone).gem(Vec3::ZERO, v(0.25, 0.2, 0.28), v(0.24, 0.24, 0.28));
            (c, Limbs::Orbit(9, 1.5, 0.0, 0.7))
        }
        // THE HOURLESS: an hourglass whose sand runs up.
        15 => {
            let c = v(0.6, 1.0, 0.55);
            let frame = v(0.32, 0.2, 0.1);
            for y in [-1.4, 1.4] {
                b.rod(v(0.0, y - 0.09, 0.0), v(0.0, y + 0.09, 0.0), 1.0, 1.0, frame).ring(v(0.0, y, 0.0), Vec3::Y, 1.0, 0.09, frame * 1.6);
            }
            for (_, at) in around(4) {
                b.rod(v(0.0, -1.35, 0.0) + at * 0.86, v(0.0, 1.35, 0.0) + at * 0.86, 0.06, 0.06, frame * 1.4);
            }
            b.rod(v(0.0, -1.3, 0.0), v(0.0, 0.0, 0.0), 0.68, 0.07, v(0.16, 0.24, 0.2)).rod(v(0.0, 0.0, 0.0), v(0.0, 1.3, 0.0), 0.07, 0.68, v(0.16, 0.24, 0.2));
            b.glow(1.3).rod(v(0.0, 0.7, 0.0), v(0.0, 1.3, 0.0), 0.42, 0.72, c).rod(v(0.0, -1.3, 0.0), v(0.0, -1.0, 0.0), 0.72, 0.56, c);
            eyes(&mut b, 0.45, -0.38, 0.13, 0.08, v(0.9, 1.0, 0.8));
            l.glow(3.0).ball(Vec3::ZERO, Vec3::splat(0.045), c);
            (c, Limbs::Orbit(12, 1.3, 0.0, -1.6))
        }
        // THE UNWARDEN: one like you, with a mirror of their own.
        16 => {
            let c = v(0.7, 0.85, 1.0);
            let steel = v(0.4, 0.44, 0.52);
            b.of(Surface::Panel).rod(v(0.0, -0.4, 0.0), v(0.0, 0.6, 0.0), 0.32, 0.52, steel).ball(v(0.0, 1.05, 0.0), v(0.32, 0.4, 0.34), steel * 1.2).plain();
            b.both(|s| {
                s.ball(v(0.6, 0.6, 0.0), v(0.26, 0.2, 0.26), steel * 1.1).rod(v(0.62, 0.5, 0.0), v(0.75, -0.2, -0.2), 0.11, 0.09, steel * 0.7).rod(v(0.2, -0.4, 0.0), v(0.25, -1.65, 0.0), 0.17, 0.1, steel * 0.7);
            });
            b.plate(&[v(-0.55, 0.65, 0.3), v(0.55, 0.65, 0.3), v(0.8, -1.5, 0.6), v(-0.8, -1.5, 0.6)], v(0.12, 0.02, 0.05));
            b.glow(4.0).block(v(0.0, 1.08, -0.32), v(0.42, 0.055, 0.06), c).glow(2.0).ring(v(-0.75, -0.1, -0.55), Vec3::Z, 0.55, 0.05, c).plain().rod(v(-0.75, -0.1, -0.52), v(-0.75, -0.1, -0.58), 0.52, 0.52, v(0.6, 0.7, 0.8));
            b.glow(1.5).rod(v(0.75, -0.2, -0.2), v(0.85, 0.5, -1.8), 0.035, 0.01, c);
            (c, Limbs::None)
        }
        // THE FIRST FLAME.
        _ => {
            let c = v(1.0, 0.5, 0.14);
            for (i, (y, r, h)) in [(-0.6, 0.95, 0.95), (0.1, 0.8, 1.05), (0.9, 0.55, 0.95), (1.7, 0.28, 0.7)].into_iter().enumerate() {
                b.glow(0.9 + i as f32 * 0.7).ball(v((i as f32 * 1.7).sin() * 0.12, y, 0.0), v(r, h, r), c.lerp(v(1.0, 0.85, 0.5), i as f32 * 0.22));
            }
            b.glow(5.0).ball(v(0.0, 0.0, -0.5), v(0.35, 0.5, 0.35), v(1.0, 0.9, 0.7)).plain();
            b.both(|s| { s.ball(v(0.3, 0.45, -0.76), v(0.13, 0.2, 0.1), DARK); });
            b.ring(v(0.0, -1.4, 0.0), Vec3::Y, 0.8, 0.14, v(0.3, 0.2, 0.1)).rod(v(0.0, -1.75, 0.0), v(0.0, -1.4, 0.0), 0.5, 0.8, v(0.24, 0.15, 0.08));
            l.glow(2.2).ball(Vec3::ZERO, v(0.13, 0.34, 0.13), c);
            (c, Limbs::Orbit(8, 1.3, 0.2, 1.1))
        }
    };
    Shape { color, limbs, body: b, limb: l }
}
