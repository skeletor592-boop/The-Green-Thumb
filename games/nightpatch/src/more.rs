//! What the rest of the catalogue looks like: the machines that stand by themselves, screens and
//! stage lights, and most of what makes a studio somebody's own.

use crate::{
    build::{BLACK, BRASS, STEEL, arc, at, legs, neon, pot, turn, v},
    ink::{hash, hex},
    shape::*,
    things::Item,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How much a pinball table slopes toward the player.
const PINBALL_TILT: f32 = 0.11;

/// Where things are that `show` puts a living picture on: its middle facing +Z, wide and high.
pub fn screen_of(item: &Item) -> Option<(Transform, Vec2)> {
    let [w, h, d] = item.size;
    Some(match item.key {
        "tv" => (at(v(0.0, 0.99, 0.034)), Vec2::new(1.42, 0.8)),
        "wallscreen" => (at(v(0.0, 0.11, d * 0.5 + 0.012)), Vec2::new(w - 0.06, h - 0.27)),
        // (Where it lands on the wall is worked out in `show::throw`.)
        "projector" => (at(v(0.0, 0.7, -2.0)), Vec2::new(1.6, 0.9)),
        "oldtv" => (at(v(-0.16, 0.285, 0.232)), Vec2::new(0.4, 0.31)),
        "arcade" => (at(v(0.0, 1.21, 0.012)) * turn(Vec3::X, -0.22), Vec2::new(0.54, 0.432)),
        "arcade_duo" => (at(v(0.0, 1.22, 0.012)) * turn(Vec3::X, -0.22), Vec2::new(0.7, 0.56)),
        "arcade_table" => (at(v(0.0, h + 0.001, 0.0)) * turn(Vec3::X, -FRAC_PI_2), Vec2::new(0.55, 0.44)),
        "pinball" => (at(v(0.0, 0.915, 0.13)) * turn(Vec3::X, -FRAC_PI_2 + PINBALL_TILT), Vec2::new(0.54, 1.026)),
        "dancefloor" => (at(v(0.0, h + 0.001, 0.0)) * turn(Vec3::X, -FRAC_PI_2), Vec2::new(w - 0.08, d - 0.08)),
        "clock_beat" => (at(v(0.0, 0.0, d * 0.5 + 0.026)), Vec2::new(w - 0.05, h - 0.05)),
        "whiteboard" => (at(v(0.0, 0.0, d + 0.001)), Vec2::new(w - 0.06, h - 0.06)),
        "stand_music" => (at(v(0.0, 1.13, 0.02)) * turn(Vec3::X, -0.4), Vec2::new(0.42, 0.3)),
        "tape" => (at(v(0.0, 0.0119, -0.0145)) * turn(Vec3::X, -FRAC_PI_2), Vec2::new(0.086, 0.019)),
        "computer" => (at(v(-0.18, 0.345, -0.055)) * turn(Vec3::X, -0.06), Vec2::new(0.64, 0.4)),
        "games_table" => (at(v(0.0, h + 0.001, 0.0)) * turn(Vec3::X, -FRAC_PI_2), Vec2::splat(w - 0.08)),
        "dartboard" => (at(v(0.0, 0.0, d + 0.001)), Vec2::new(w - 0.04, h - 0.04)),
        "laptop" => (at(v(0.0, 0.125, -0.112)) * turn(Vec3::X, -0.22), Vec2::new(0.31, 0.195)),
        _ => return None,
    })
}

fn wheel(s: &mut Shape, p: Vec3, r: f32) {
    s.with(at(p) * turn(Vec3::Z, FRAC_PI_2), |s| {
        s.lathe(Satin, v(0.0, -r * 0.4, 0.0), &[(0.0, 0.0), (r, 0.0), (r, r * 0.8), (0.0, r * 0.8)], 18, 0.0, hex(0x202126));
    });
}

fn star(mid: Vec3, r: f32, inner: f32) -> Vec<Vec3> {
    (0..=10).map(|k| { let a = FRAC_PI_2 + k as f32 / 10.0 * TAU; let r = if k % 2 == 0 { r } else { r * inner }; mid + v(a.cos() * r, a.sin() * r, 0.0) }).collect()
}

/// A guitar standing up, its body round the origin, the front to +Z.
fn guitar(s: &mut Shape, c: Vec3, big: f32) {
    let body = |s: &mut Shape, z: f32, k: f32, tone: Vec3, f: Finish| {
        for (y, r) in [(-0.09, 0.17), (0.02, 0.115), (0.12, 0.13)] {
            s.with(at(v(0.0, y * big, z)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(f, Vec3::ZERO, &[(0.0, 0.0), (r * big * k, 0.0), (r * big * k + 0.004, 0.012), (r * big * k, 0.02), (0.0, 0.02)], 36, 0.0, tone); });
        }
    };
    let deep = 0.045 * big;
    for k in 0..4 {
        body(s, -deep + k as f32 * deep * 0.4, 1.0, c * 0.55, Gloss);
    }
    body(s, 0.012, 0.97, c, Gloss);
    s.with(at(v(0.0, 0.03 * big, 0.033)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Matte, Vec3::ZERO, &[(0.045 * big, 0.0), (0.0, 0.0)], 26, 0.0, hex(0x0d0b0a)); });
    s.slab(Wood, v(0.0, 0.47 * big, 0.036), v(0.05, 0.6 * big, 0.022), 0.006, hex(0x3b2418));
    s.slab(Gloss, v(0.0, 0.83 * big, 0.026), v(0.07, 0.15 * big, 0.018), 0.008, c * 0.5);
    s.slab(Wood, v(0.0, -0.13 * big, 0.038), v(0.13 * big, 0.022, 0.014), 0.004, hex(0x2a1a12));
    for k in 0..6 {
        let x = (k as f32 - 2.5) * 0.0068;
        s.stick(Metal, v(x * 1.3, -0.13 * big, 0.048), v(x, 0.77 * big, 0.05), 0.0008, hex(0xe9dfc8));
        let side = if k < 3 { -1.0 } else { 1.0 };
        s.rod(Metal, v(side * 0.045, (0.78 + (k % 3) as f32 * 0.04) * big, 0.026), 0.007, 0.014, hex(STEEL));
    }
}

fn crank(s: &mut Shape, from: Vec3, color: Vec3) {
    s.stick(Metal, from, from + v(0.05, 0.0, 0.0), 0.005, hex(STEEL)).stick(Metal, from + v(0.05, 0.0, 0.0), from + v(0.05, 0.04, 0.0), 0.005, hex(STEEL)).ball(Gloss, from + v(0.065, 0.045, 0.0), Vec3::splat(0.022), color);
}

/// Draws it, if it is one of these.
pub fn build(s: &mut Shape, item: &Item, c: Vec3, g: Vec3) -> bool {
    let [w, h, d] = item.size;
    let (black, steel, brass, white) = (hex(BLACK), hex(STEEL), hex(BRASS), hex(0xefe9dc));
    match item.key {
        "arcade_table" => {
            s.slab(Wood, v(0.0, h - 0.13, 0.0), v(w, 0.24, d - 0.16), 0.02, c);
            s.slab(Satin, v(0.0, h - 0.012, 0.0), v(w + 0.02, 0.022, d - 0.14), 0.01, black);
            s.slab(Glow, v(0.0, h - 0.035, 0.0), v(w + 0.006, 0.008, d - 0.154), 0.0, hex(0x35d6d0) * 0.5);
            s.slab(Metal, v(0.0, 0.23, 0.0), v(0.12, 0.46, 0.12), 0.01, black).slab(Metal, v(0.0, 0.015, 0.0), v(0.62, 0.03, 0.5), 0.012, black);
            // A stick and two buttons at each long side.
            for (z, back) in [(1.0, 0.0), (-1.0, PI)] {
                let _ = z;
                s.with(turn(Vec3::Y, back) * at(v(0.0, h - 0.1, d * 0.5 - 0.055)), |s| {
                    s.slab(Satin, Vec3::ZERO, v(0.44, 0.04, 0.13), 0.01, black);
                    s.stick(Metal, v(-0.12, 0.02, 0.01), v(-0.12, 0.07, 0.01), 0.005, steel).ball(Gloss, v(-0.12, 0.08, 0.01), Vec3::splat(0.032), hex(if back > 0.0 { 0xff9a3a } else { 0x2fe6ff }));
                    for k in 0..2 { s.rod(Glow, v(0.06 + k as f32 * 0.06, 0.024, 0.01), 0.018, 0.012, hex([0xffe04a, 0xff4d3d][k]) * 0.5); }
                });
            }
        }
        "pinball" => {
            for (x, z, tall) in [(-1.0, 1.0, 0.62), (1.0, 1.0, 0.62), (-1.0, -1.0, 0.72), (1.0, -1.0, 0.72)] {
                s.slab(Metal, v(x * (w * 0.5 - 0.045), tall * 0.5, z * (d * 0.5 - 0.09) - 0.02), v(0.05, tall, 0.05), 0.006, steel);
            }
            s.with(at(v(0.0, 0.78, 0.08)) * turn(Vec3::X, PINBALL_TILT), |s| {
                s.slab(Satin, v(0.0, 0.0, 0.0), v(w - 0.03, 0.24, d - 0.22), 0.01, c);
                for x in [-1.0, 1.0] {
                    s.slab(Metal, v(x * (w * 0.5 - 0.03), 0.145, 0.0), v(0.035, 0.05, d - 0.2), 0.008, steel);
                    s.rod(Glow, v(x * (w * 0.5 - 0.012), 0.05, d * 0.5 - 0.24), 0.018, 0.02, hex(0xff4d3d) * 0.5);
                    s.slab(Glow, v(x * (w * 0.5 - 0.0145), -0.03, 0.0), v(0.002, 0.012, d - 0.4), 0.0, hex(0xb07bff) * 0.6);
                }
                s.slab(Metal, v(0.0, 0.135, d * 0.5 - 0.115), v(w - 0.02, 0.06, 0.05), 0.012, steel);
                s.with(at(v(w * 0.5 - 0.1, 0.02, d * 0.5 - 0.1)) * turn(Vec3::X, FRAC_PI_2), |s| { s.rod(Metal, v(0.0, 0.03, 0.0), 0.008, 0.07, steel); s.ball(Gloss, v(0.0, 0.075, 0.0), Vec3::splat(0.032), black); });
            });
            s.slab(Satin, v(0.0, 1.33, -d * 0.5 + 0.13), v(w, 0.66, 0.2), 0.012, c).slab(Satin, v(0.0, 1.0, -d * 0.5 + 0.13), v(w - 0.14, 0.12, 0.16), 0.006, black);
            s.slab(Glow, v(0.0, 1.33, -d * 0.5 + 0.231), v(w - 0.05, 0.6, 0.002), 0.0, hex(0xffb84a) * 0.35);
        }
        "games_table" => {
            s.slab(Wood, v(0.0, h - 0.025, 0.0), v(w, 0.05, d), 0.014, c * 1.2);
            s.slab(Wood, v(0.0, h - 0.09, 0.0), v(w - 0.1, 0.08, d - 0.1), 0.006, c);
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                s.stick(Wood, v(x * (w * 0.5 - 0.08), 0.0, z * (d * 0.5 - 0.08)), v(x * (w * 0.5 - 0.11), h - 0.06, z * (d * 0.5 - 0.11)), 0.026, c);
                s.slab(Metal, v(x * (w * 0.5 - 0.016), h - 0.025, z * (d * 0.5 - 0.016)), v(0.036, 0.054, 0.036), 0.006, brass);
            }
        }
        "dartboard" => {
            s.slab(Wood, v(0.0, 0.0, d * 0.5), v(w, h, d), 0.012, hex(0x5a3a26));
            for x in [-1.0, 1.0] { s.slab(Metal, v(x * (w * 0.5 - 0.02), h * 0.5 - 0.02, d), v(0.05, 0.05, 0.01), 0.003, brass); }
        }
        // ---- Machines ----
        "tv" => {
            s.slab(Wood, v(0.0, 0.25, 0.0), v(w, 0.36, d), 0.012, c * 1.2);
            legs(s, w - 0.2, d - 0.14, 0.08, 0.013, 0.01, Metal, black);
            for x in [-0.5, 0.02] { s.slab(Satin, v(x, 0.25, d * 0.5 + 0.001), v(0.46, 0.3, 0.006), 0.003, black); }
            s.slab(Matte, v(0.5, 0.25, d * 0.5), v(0.32, 0.21, 0.004), 0.002, black);
            for x in [-0.5, 0.02] { for k in 0..9 { s.slab(Satin, v(x - 0.2 + k as f32 * 0.05, 0.25, d * 0.5 + 0.006), v(0.012, 0.27, 0.008), 0.002, c * 0.8); } }
            s.slab(Metal, v(0.0, 0.445, 0.0), v(0.5, 0.012, 0.2), 0.004, black).slab(Metal, v(0.0, 0.5, -0.01), v(0.08, 0.12, 0.03), 0.004, black);
            s.slab(Satin, v(0.0, 0.99, 0.0), v(1.47, 0.85, 0.04), 0.008, black);
            s.slab(Satin, v(0.0, 0.92, -0.035), v(0.8, 0.45, 0.04), 0.01, black);
        }
        "wallscreen" => {
            s.slab(Metal, v(0.0, 0.11, d * 0.5 - 0.01), v(w, h - 0.21, 0.04), 0.006, black);
            s.slab(Metal, v(w * 0.5 - 0.22, -h * 0.5 + 0.1, 0.03), v(0.34, 0.22, 0.05), 0.006, black);
            s.stick(Metal, v(w * 0.5 - 0.22, -h * 0.5 + 0.2, 0.02), v(w * 0.5 - 0.22, -h * 0.5 + 0.3, 0.02), 0.02, black);
        }
        "projector" => {
            s.slab(Satin, v(0.0, 0.05, 0.0), v(w, 0.075, d), 0.014, hex(0xd9dce2));
            s.slab(Satin, v(0.0, 0.085, -0.02), v(w - 0.03, 0.03, d - 0.07), 0.01, hex(0xd9dce2));
            s.with(at(v(-w * 0.24, 0.055, -d * 0.5)) * turn(Vec3::X, -FRAC_PI_2), |s| {
                s.lathe(Metal, Vec3::ZERO, &[(0.038, 0.0), (0.038, 0.022), (0.03, 0.022), (0.027, 0.006), (0.0, 0.006)], 32, 0.0, black);
                s.lathe(Glow, v(0.0, 0.008, 0.0), &[(0.022, 0.0), (0.015, 0.006), (0.0, 0.009)], 28, 0.0, hex(0xcfe2ff) * 1.6);
            });
            for k in 0..8 { s.slab(Matte, v(w * 0.2 + (k as f32 - 3.5) * 0.013, 0.05, -d * 0.5 - 0.0005), v(0.006, 0.045, 0.002), 0.0, black); }
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (0.0, 1.0)] { s.rod(Satin, v(x * (w * 0.5 - 0.04), 0.006, z * (d * 0.5 - 0.04)), 0.012, 0.012, black); }
        }
        "oldtv" => {
            s.slab(Wood, v(0.0, 0.29, -0.0), v(w, 0.42, 0.42), 0.03, c * 1.2);
            s.slab(Satin, v(-0.16, 0.285, 0.21), v(0.45, 0.36, 0.03), 0.03, black);
            s.slab(Metal, v(0.215, 0.29, 0.212), v(0.32, 0.36, 0.006), 0.004, black);
            for k in 0..7 { s.slab(Matte, v(0.215, 0.14 + k as f32 * 0.009, 0.216), v(0.26, 0.004, 0.004), 0.0, steel * 0.4); }
            s.stick(Metal, v(0.0, 0.5, -0.05), v(-0.24, 0.8, -0.07), 0.004, steel).stick(Metal, v(0.0, 0.5, -0.05), v(0.2, 0.84, -0.07), 0.004, steel);
            legs(s, w - 0.16, 0.24, 0.08, 0.012, 0.02, Wood, c);
        }
        "spot" => {
            s.slab(Metal, v(0.0, -0.06, 0.0), v(0.21, 0.12, 0.1), 0.006, black).slab(Metal, v(0.0, -0.13, 0.055), v(0.21, 0.21, 0.02), 0.004, black);
            for x in [-1.0, 1.0] { s.slab(Metal, v(x * 0.135, -0.36, 0.0), v(0.012, 0.24, 0.05), 0.003, black); }
            s.slab(Metal, v(0.0, -0.245, 0.0), v(0.28, 0.012, 0.05), 0.003, black);
            s.with(at(v(0.0, -0.42, 0.0)) * turn(Vec3::X, spot_tilt()), |s| {
                s.lathe(Satin, v(0.0, -0.14, 0.0), &[(0.0, 0.0), (0.07, 0.0), (0.09, 0.03), (0.1, 0.2), (0.12, 0.24), (0.11, 0.25), (0.095, 0.22), (0.0, 0.215)], 30, 0.0, c * 0.6);
                for k in 0..4 { s.lathe(Metal, v(0.0, -0.1 + k as f32 * 0.03, 0.0), &[(0.09, 0.0), (0.105, 0.004), (0.09, 0.008)], 30, 0.0, black); }
            });
        }
        "laser" => {
            s.slab(Satin, v(0.0, 0.13, 0.0), v(0.28, 0.15, 0.2), 0.012, c * 0.7);
            s.slab(Gloss, v(0.0, 0.15, 0.1), v(0.2, 0.05, 0.01), 0.004, black);
            s.tube(Metal, &[v(-0.17, 0.02, 0.0), v(-0.17, 0.12, 0.0)], |_| 0.008, 8, black).tube(Metal, &[v(0.17, 0.02, 0.0), v(0.17, 0.12, 0.0)], |_| 0.008, 8, black);
            s.slab(Metal, v(0.0, 0.012, 0.0), v(0.36, 0.02, 0.14), 0.006, black);
        }
        "tubes" => {
            s.slab(Metal, v(0.0, 0.03, 0.0), v(w, 0.06, 0.24), 0.01, black);
            s.with(at(v(0.0, 0.11, 0.13)) * turn(Vec3::X, -0.5), |s| { s.slab(Metal, Vec3::NEG_Z * 0.012, v(0.22, 0.21, 0.02), 0.005, black); });
            for k in 0..5 {
                let x = (k as f32 - 2.0) * w * 0.21;
                s.rod(Metal, v(x, 0.05, 0.0), 0.034, 0.05, steel).rod(Metal, v(x, h - 0.03, 0.0), 0.03, 0.03, steel);
            }
        }
        "organ" => {
            for x in [-1.0, 1.0] { s.slab(Wood, v(x * (w * 0.5 - 0.02), 0.46, 0.0), v(0.045, 0.92, d), 0.014, c * 1.2); }
            s.slab(Wood, v(0.0, 0.69, 0.03), v(w - 0.06, 0.09, d - 0.08), 0.01, c * 1.2);
            s.slab(Wood, v(0.0, 0.84, -d * 0.5 + 0.05), v(w - 0.04, 0.2, 0.07), 0.01, c * 1.2);
            s.slab(Wood, v(0.0, 0.945, -d * 0.5 + 0.1), v(w + 0.02, 0.024, 0.22), 0.008, c * 1.3);
            s.slab(Cloth, v(0.0, 0.36, -d * 0.5 + 0.06), v(w - 0.08, 0.54, 0.05), 0.005, hex(0x6b5636));
            s.slab(Metal, v(0.0, 0.07, 0.16), v(0.7, 0.03, 0.24), 0.006, black);
            for k in 0..9 { s.slab(Wood, v((k as f32 - 4.0) * 0.07, 0.1, 0.16), v(0.036, 0.03, 0.24), 0.005, if [1, 3, 6, 8].contains(&k) { black } else { hex(0xb98a57) }); }
        }
        "radio" => {
            s.slab(Wood, v(0.0, h * 0.5, 0.0), v(w, h, d), 0.028, c * 1.2);
            s.slab(Cloth, v(-0.11, h * 0.5, d * 0.5), v(0.13, h - 0.05, 0.008), 0.012, hex(0xcdb68c));
            s.slab(Satin, v(0.062, h * 0.5, d * 0.5), v(0.21, h - 0.012, 0.006), 0.006, black);
            s.tube(Metal, &[v(-0.14, h, -0.02), v(-0.13, h + 0.03, -0.02), v(0.13, h + 0.03, -0.02), v(0.14, h, -0.02)], |_| 0.006, 8, brass);
            s.stick(Metal, v(0.13, h, -0.04), v(0.24, h + 0.3, -0.05), 0.0022, steel);
        }
        "bowls" => {
            s.slab(Wood, v(0.0, 0.03, 0.0), v(w, 0.04, d), 0.012, c * 1.2);
            s.slab(Cloth, v(0.0, 0.052, 0.0), v(w - 0.02, 0.006, d - 0.02), 0.002, hex(0x6a3a78));
            for (k, r) in [0.062, 0.05, 0.042, 0.034].into_iter().enumerate() {
                s.lathe(Metal, v(-w * 0.5 - 0.1 - (k % 2) as f32 * 0.1, 0.0, (k as f32 - 1.5) * 0.09), &[(0.0, 0.0), (r * 0.6, 0.004), (r, r * 0.7), (r * 1.03, r * 1.2), (r * 0.98, r * 1.2), (r * 0.9, r * 0.6), (0.0, 0.01)], 36, 0.0, brass);
            }
        }
        // ---- Desks and stands ----
        "desk_stand" => {
            s.slab(Wood, v(0.0, h - 0.016, 0.0), v(w, 0.032, d), 0.008, c);
            for x in [-1.0, 1.0] { s.slab(Metal, v(x * w * 0.38, h * 0.5, 0.0), v(0.06, h - 0.04, 0.09), 0.008, black).slab(Metal, v(x * w * 0.38, 0.015, 0.0), v(0.07, 0.03, d * 0.9), 0.008, black); }
            s.slab(Metal, v(0.0, h - 0.06, 0.0), v(w * 0.76, 0.05, 0.05), 0.004, black);
        }
        "bar" => {
            s.slab(Wood, v(0.0, h - 0.025, 0.0), v(w, 0.05, d), 0.014, c * 1.2);
            s.slab(Satin, v(0.0, h * 0.5 - 0.03, -0.04), v(w - 0.08, h - 0.07, d - 0.14), 0.01, black);
            for k in 0..14 { s.slab(Wood, v((k as f32 - 6.5) * (w - 0.1) / 14.0, h * 0.5 - 0.02, d * 0.5 - 0.1), v((w - 0.1) / 14.0 - 0.012, h - 0.1, 0.02), 0.004, c * (0.8 + 0.3 * hash(k, 8))); }
            s.tube(Metal, &[v(-w * 0.45, 0.18, d * 0.5), v(w * 0.45, 0.18, d * 0.5)], |_| 0.016, 12, brass);
            s.slab(Glow, v(0.0, h - 0.058, d * 0.5 - 0.06), v(w - 0.14, 0.006, 0.008), 0.0, hex(0xff8a3a) * 0.7);
        }
        "pedestal" => { s.slab(Satin, v(0.0, h * 0.5, 0.0), v(w - 0.06, h - 0.06, d - 0.06), 0.006, c).slab(Satin, v(0.0, 0.03, 0.0), v(w, 0.06, d), 0.006, c).slab(Satin, v(0.0, h - 0.02, 0.0), v(w, 0.04, d), 0.006, c); }
        "cart" => {
            for y in [0.16, 0.46, h - 0.015] { s.slab(if y > 0.6 { Wood } else { Metal }, v(0.0, y, 0.0), v(w, 0.028, d), 0.006, if y > 0.6 { hex(0xb98a57) } else { c }); }
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { s.stick(Metal, v(x * (w * 0.5 - 0.02), 0.09, z * (d * 0.5 - 0.02)), v(x * (w * 0.5 - 0.02), h - 0.02, z * (d * 0.5 - 0.02)), 0.011, c); wheel(s, v(x * (w * 0.5 - 0.02), 0.045, z * (d * 0.5 - 0.02)), 0.045); }
        }
        "shelf_cube" => {
            for k in 0..4 { let a = (k as f32 - 1.5) * (w - 0.03) / 3.0; s.slab(Wood, v(a, h * 0.5, 0.0), v(0.03, h, d), 0.004, c).slab(Wood, v(0.0, h * 0.5 + (k as f32 - 1.5) * (h - 0.03) / 3.0, 0.0), v(w, 0.03, d), 0.004, c); }
            s.slab(Matte, v(0.0, h * 0.5, -d * 0.5 + 0.01), v(w - 0.02, h - 0.02, 0.01), 0.0, c * 0.4);
            for k in 0..9 {
                let mid = v((k % 3 - 1) as f32 * (w - 0.03) / 3.0, h * 0.5 + (k / 3 - 1) as f32 * (h - 0.03) / 3.0 - 0.17, 0.0);
                match k {
                    0 | 5 => for j in 0..16 { s.slab(Satin, mid + v(-0.16 + j as f32 * 0.0205, 0.155, 0.0), v(0.016, 0.31, 0.3), 0.001, hex(crate::things::COLORS[(j * 5 + k as usize * 3) % 14].1)); },
                    1 | 8 => { s.slab(Cloth, mid + v(0.0, 0.14, 0.02), v(0.33, 0.28, 0.28), 0.02, hex([0xb98a57, 0x4d6b3a][(k / 8) as usize])); }
                    3 => { s.with(at(mid), |s| pot(s, 0.08, 0.13, white)); for j in 0..9 { let a = j as f32 * 2.4; s.leaf(mid + v(0.0, 0.12, 0.0), v(a.cos(), 1.6, a.sin()), 0.16, 0.03, 0.5, hex(0x3fa05a)); } }
                    4 => { s.ball(Gloss, mid + v(0.0, 0.12, 0.05), Vec3::splat(0.2), hex(0xd9a02f)).rod(Metal, mid, 0.05, 0.02, steel); }
                    _ => for j in 0..5 { s.slab(Satin, mid + v(0.0, 0.02 + j as f32 * 0.036, 0.0), v(0.24 - j as f32 * 0.015, 0.032, 0.2), 0.003, hex(crate::things::COLORS[(j * 3 + k as usize) % 14].1)); },
                }
            }
        }
        "cases" => {
            for (y, k) in [(0.24, 1.0), (0.7, 0.9)] {
                let (w, hh, d) = (w * k, 0.42, d * k);
                s.slab(Satin, v(0.0, y, 0.0), v(w, hh, d), 0.006, c * 0.5);
                for x in [-1.0, 1.0] { for z in [-1.0, 1.0] { s.slab(Metal, v(x * w * 0.5, y, z * d * 0.5), v(0.024, hh + 0.01, 0.024), 0.004, steel); } for yy in [-1.0, 1.0] { s.slab(Metal, v(0.0, y + yy * hh * 0.5, x * d * 0.5), v(w, 0.02, 0.02), 0.003, steel).slab(Metal, v(x * w * 0.5, y + yy * hh * 0.5, 0.0), v(0.02, 0.02, d), 0.003, steel); } }
                for x in [-0.25, 0.25] { s.slab(Metal, v(x * w, y + 0.06, d * 0.5 + 0.004), v(0.09, 0.1, 0.008), 0.003, steel * 0.8); }
                s.slab(Metal, v(0.0, y - 0.05, d * 0.5 + 0.004), v(0.16, 0.07, 0.008), 0.003, black);
            }
        }
        "stand_mic" => {
            for k in 0..3 { let a = k as f32 / 3.0 * TAU + 0.5; s.stick(Metal, v(0.0, 0.16, 0.0), v(a.cos() * 0.24, 0.01, a.sin() * 0.24), 0.008, black); }
            s.stick(Metal, v(0.0, 0.08, 0.0), v(0.0, 1.35, 0.0), 0.009, black).stick(Metal, v(0.0, 1.35, -0.1), v(0.0, 1.5, 0.2), 0.007, black).ball(Metal, v(0.0, 1.37, 0.0), Vec3::splat(0.04), black);
            s.with(at(v(0.0, 1.5, 0.22)), |s| {
                s.rod(Metal, v(0.0, -0.1, 0.0), 0.026, 0.1, c).lathe(Metal, Vec3::ZERO, &[(0.027, 0.0), (0.03, 0.02), (0.03, 0.07), (0.018, 0.092), (0.0, 0.095)], 26, 0.03, steel);
                s.tube(Metal, &arc(v(0.0, 0.02, 0.07), 0.07, 0.0, TAU, 30), |_| 0.003, 6, black).with(at(v(0.0, 0.02, 0.07)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Cloth, Vec3::ZERO, &[(0.068, 0.0), (0.0, 0.0)], 26, 0.0, black); s.lathe(Cloth, Vec3::ZERO, &[(0.0, -0.001), (0.068, -0.001)], 26, 0.0, black); });
            });
        }
        "stand_music" => {
            for k in 0..3 { let a = k as f32 / 3.0 * TAU + 0.5; s.stick(Metal, v(0.0, 0.2, 0.0), v(a.cos() * 0.22, 0.01, a.sin() * 0.22), 0.007, c); }
            s.stick(Metal, v(0.0, 0.1, 0.0), v(0.0, 1.1, -0.01), 0.009, c);
            s.with(at(v(0.0, 1.13, 0.02)) * turn(Vec3::X, -0.4), |s| { s.slab(Metal, Vec3::NEG_Z * 0.008, v(0.5, 0.36, 0.008), 0.004, c).slab(Metal, v(0.0, -0.18, 0.02), v(0.5, 0.008, 0.05), 0.002, c); });
        }
        "stand_guitar" | "stand_acoustic" => {
            for x in [-1.0, 1.0] { s.stick(Metal, v(0.0, 0.62, -0.13), v(x * 0.16, 0.01, 0.1), 0.007, black); }
            s.stick(Metal, v(0.0, 0.62, -0.13), v(0.0, 0.01, -0.18), 0.007, black).stick(Metal, v(-0.1, 0.16, 0.0), v(-0.1, 0.16, 0.1), 0.007, black).stick(Metal, v(0.1, 0.16, 0.0), v(0.1, 0.16, 0.1), 0.007, black).stick(Metal, v(-0.14, 0.16, 0.0), v(0.14, 0.16, 0.0), 0.007, black);
            s.with(at(v(0.0, 0.42, 0.03)) * turn(Vec3::X, -0.16), |s| guitar(s, c, if item.key == "stand_guitar" { 0.78 } else { 0.95 }));
        }
        "bass_big" => {
            s.stick(Metal, v(0.0, 0.0, 0.05), v(0.0, 0.14, 0.05), 0.006, steel);
            s.with(at(v(0.0, 0.62, 0.02)) * turn(Vec3::X, -0.1), |s| {
                for (y, r) in [(-0.26, 0.31), (-0.05, 0.2), (0.18, 0.23)] { for (z, k, t) in [(-0.1, 0.96, 0.6), (-0.05, 0.99, 0.6), (0.0, 0.99, 0.6), (0.045, 1.0, 1.0)] { s.with(at(v(0.0, y, z)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Gloss, Vec3::ZERO, &[(0.0, 0.0), (r * k, 0.0), (r * k, 0.05), (r * 0.9 * k, 0.058), (0.0, 0.062)], 40, 0.0, c * t); }); } }
                s.slab(Wood, v(0.0, 0.52, 0.14), v(0.05, 0.86, 0.03), 0.008, black).slab(Wood, v(0.0, 1.02, 0.11), v(0.06, 0.22, 0.05), 0.012, c * 0.6).ball(Wood, v(0.0, 1.15, 0.12), v(0.08, 0.08, 0.08), c * 0.6);
                s.slab(Wood, v(0.0, -0.08, 0.15), v(0.14, 0.1, 0.012), 0.004, hex(0xb98a57));
                for k in 0..4 { let x = (k as f32 - 1.5) * 0.016; s.stick(Metal, v(x * 1.8, -0.36, 0.14), v(x * 1.8, -0.05, 0.17), 0.0015, steel).stick(Metal, v(x * 1.8, -0.05, 0.17), v(x, 0.94, 0.16), 0.0015, steel); }
                for x in [-0.13, 0.13] { s.tube(Matte, &[v(x, 0.06, 0.106), v(x * 0.8, 0.02, 0.107), v(x, -0.05, 0.107), v(x * 1.2, -0.12, 0.107), v(x, -0.16, 0.106)], |_| 0.006, 6, black); }
            });
        }
        // ---- Seats and floors ----
        "bar_stool" => { s.lathe(Cloth, v(0.0, h - 0.07, 0.0), &[(0.0, 0.0), (0.17, 0.0), (0.185, 0.03), (0.17, 0.065), (0.0, 0.072)], 32, 0.0, c); legs(s, 0.2, 0.2, h - 0.07, 0.011, 0.07, Metal, black); s.tube(Metal, &(0..=30).map(|k| { let a = k as f32 / 30.0 * TAU; v(a.cos() * 0.19, 0.25, a.sin() * 0.19) }).collect::<Vec<_>>(), |_| 0.008, 8, black); }
        "cushion" => { s.slab(Cloth, v(0.0, h * 0.5, 0.0), v(w, h, d), 0.07, c).slab(Cloth, v(0.0, h * 0.5, 0.0), v(w * 0.96, 0.03, d * 1.01), 0.012, c * 0.7); }
        "pouf" => { s.lathe(Cloth, Vec3::ZERO, &[(0.0, 0.0), (0.2, 0.0), (0.27, 0.08), (0.285, 0.2), (0.26, 0.34), (0.18, 0.4), (0.03, 0.41), (0.0, 0.4)], 36, 0.06, c); }
        "throne" => {
            s.slab(Cloth, v(0.0, 0.3, 0.04), v(0.62, 0.26, 0.66), 0.06, c).slab(Cloth, v(0.0, 0.84, -0.3), v(0.66, 0.96, 0.18), 0.08, c);
            for x in [-1.0, 1.0] { s.slab(Wood, v(x * 0.38, 0.38, 0.02), v(0.09, 0.56, 0.72), 0.03, hex(0x4a2c1c)).ball(Metal, v(x * 0.34, 1.34, -0.3), Vec3::splat(0.07), brass).ball(Metal, v(x * 0.38, 0.68, 0.36), Vec3::splat(0.07), brass); for z in [-0.28, 0.32] { s.stick(Wood, v(x * 0.32, 0.0, z), v(x * 0.32, 0.2, z), 0.03, hex(0x4a2c1c)); } }
            for x in [-0.16, 0.0, 0.16] { for y in [0.62, 0.84, 1.06] { s.ball(Metal, v(x, y, -0.208), Vec3::splat(0.022), brass); } }
        }
        "rug_star" => { let pts = star(v(0.0, 0.0, 0.0), w * 0.5, 0.5); for (k, tone) in [(1.0, c), (0.8, white * 0.85), (0.68, c)] { for q in pts.windows(2) { let f = |p: Vec3| v(p.x * k, 0.01 + (1.0 - k) * 0.01, p.y * k); s.tri(Cloth, [v(0.0, 0.012 + (1.0 - k) * 0.01, 0.0), f(q[1]), f(q[0])], tone); s.tri(Cloth, [v(0.0, 0.012 + (1.0 - k) * 0.01, 0.0), f(q[0]), f(q[1])], tone); } } }
        "rug_check" => { s.slab(Cloth, v(0.0, 0.005, 0.0), v(w, 0.01, d), 0.003, black); for x in 0..8 { for z in 0..6 { if (x + z) % 2 == 0 { s.slab(Cloth, v((x as f32 - 3.5) * w / 8.2, 0.0115, (z as f32 - 2.5) * d / 6.2), v(w / 8.3, 0.004, d / 6.3), 0.001, c); } } } }
        "dancefloor" => { s.slab(Metal, v(0.0, h * 0.5, 0.0), v(w, h - 0.002, d), 0.008, black); }
        // ---- Lights ----
        "candles" => {
            s.lathe(Metal, Vec3::ZERO, &[(0.0, 0.0), (0.13, 0.0), (0.14, 0.012), (0.125, 0.008), (0.0, 0.006)], 30, 0.0, brass);
            for (x, z, r, high) in [(-0.05, 0.02, 0.032, 0.13), (0.05, 0.035, 0.026, 0.08), (0.02, -0.05, 0.036, 0.18)] { s.rod(Satin, v(x, 0.006, z), r, high, white).rod(Matte, v(x, high, z), 0.002, 0.018, black); s.lathe(Glow, v(x, high + 0.014, z), &[(0.0, 0.0), (0.007, 0.012), (0.0, 0.036)], 10, 0.0, g * 1.2); }
        }
        "lamp_mushroom" => { s.lathe(Glow, Vec3::ZERO, &[(0.0, 0.0), (0.06, 0.0), (0.045, 0.06), (0.04, 0.2), (0.0, 0.2)], 26, 0.0, g * 0.35); s.lathe(Glow, v(0.0, 0.17, 0.0), &[(0.0, 0.03), (0.13, 0.0), (0.15, 0.02), (0.13, 0.08), (0.08, 0.125), (0.0, 0.14)], 34, 0.0, g * 0.8); for k in 0..7 { let a = k as f32 * 2.4; let r = 0.03 + k as f32 * 0.013; s.ball(Glow, v(a.cos() * r, 0.31 - r * r * 4.2, a.sin() * r), v(0.03, 0.012, 0.03), Vec3::splat(1.2)); } }
        "lamp_arc" => {
            s.slab(Satin, v(-0.5, 0.04, 0.0), v(0.3, 0.08, 0.3), 0.012, white);
            let bow: Vec<Vec3> = (0..=24).map(|k| { let a = PI - k as f32 / 24.0 * 2.5; v(-0.02 + a.cos() * 0.52 - 0.0, 1.2 + a.sin() * 0.74, 0.0) }).collect();
            s.stick(Metal, v(-0.5, 0.06, 0.0), v(-0.54, 1.22, 0.0), 0.011, brass).tube(Metal, &bow, |_| 0.009, 10, brass);
            s.with(at(v(0.4, 1.5, 0.0)), |s| { s.lathe(Metal, Vec3::ZERO, &[(0.17, 0.0), (0.15, 0.08), (0.07, 0.15), (0.02, 0.17), (0.0, 0.17)], 32, 0.0, brass); s.lathe(Glow, v(0.0, 0.01, 0.0), &[(0.0, 0.0), (0.05, 0.015), (0.06, 0.05), (0.0, 0.08)], 22, 0.0, g); });
        }
        "lamp_tree" => {
            s.lathe(Satin, Vec3::ZERO, &[(0.0, 0.0), (0.16, 0.0), (0.15, 0.03), (0.0, 0.04)], 28, 0.0, black);
            fn limb(s: &mut Shape, from: Vec3, dir: Vec3, long: f32, deep: u32, seed: i32, g: Vec3) {
                let to = from + dir * long;
                s.stick(Wood, from, to, 0.004 + deep as f32 * 0.004, hex(0x3a2a22));
                if deep == 0 { s.ball(Glow, to, Vec3::splat(0.026), g); return }
                for k in 0..3 { let a = hash(seed, k) * TAU; let d = (dir + v(a.cos() * 0.75, 0.15, a.sin() * 0.75)).normalize(); limb(s, to, d, long * 0.72, deep - 1, seed * 7 + k + 1, g); }
            }
            limb(s, v(0.0, 0.03, 0.0), Vec3::Y, 0.48, 4, 3, g);
        }
        "lanterns" => {
            let line = |k: f32| v((k - 0.5) * w, -0.05 - 0.2 * (1.0 - (2.0 * k - 1.0).powi(2)), 0.0);
            s.tube(Matte, &(0..=20).map(|k| line(k as f32 / 20.0)).collect::<Vec<_>>(), |_| 0.003, 5, black);
            for k in 0..5 { let p = line((k as f32 + 0.5) / 5.0); let t = [g, g.lerp(hex(0xff4dc4), 0.5), g.lerp(hex(0x2fe6ff), 0.5)][k % 3]; s.stick(Matte, p, p - Vec3::Y * 0.06, 0.002, black).lathe(Glow, p - Vec3::Y * 0.24, &[(0.0, 0.0), (0.04, 0.0), (0.09, 0.05), (0.1, 0.09), (0.09, 0.13), (0.04, 0.18), (0.0, 0.18)], 22, 0.05, t * 0.8); }
        }
        "neon_heart" => { let pts: Vec<Vec3> = (0..=48).map(|k| { let a = k as f32 / 48.0 * TAU; v(a.sin().powi(3) * 0.36, 0.022 * (13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) + 0.04, 0.045) }).collect(); neon(s, &pts, 0.012, g); neon(s, &pts.iter().map(|p| v(p.x * 0.8, p.y * 0.8, p.z)).collect::<Vec<_>>(), 0.006, g * 0.6); }
        "neon_star" => { neon(s, &star(v(0.0, 0.0, 0.045), w * 0.5, 0.42), 0.012, g); for k in 0..3 { neon(s, &star(v(-0.34 + k as f32 * 0.3, if k == 1 { -0.42 } else { 0.32 }, 0.045), 0.06, 0.42), 0.005, Vec3::splat(g.max_element() * 0.8)); } }
        "neon_planet" => { neon(s, &arc(v(0.0, 0.0, 0.045), 0.24, 0.0, TAU, 40), 0.012, g); let ring: Vec<Vec3> = (0..=40).map(|k| { let a = -0.35 + k as f32 / 40.0 * (PI + 0.7) + PI; let (x, y) = (a.cos() * 0.44, a.sin() * 0.1); v(x * 0.94 - y * 0.34, x * 0.34 + y * 0.94, 0.06) }).collect(); neon(s, &ring, 0.009, hex(0xffa21f) * 0.9); }
        "neon_bolt" => { let p: Vec<Vec3> = [(0.06, 0.46), (-0.2, -0.02), (-0.01, -0.02), (-0.1, -0.46), (0.22, 0.1), (0.02, 0.1), (0.06, 0.46)].map(|(x, y)| v(x, y, 0.045)).into(); neon(s, &p, 0.012, g); }
        "neon_tape" => {
            let r = |w: f32, h: f32, y: f32| -> Vec<Vec3> { [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(a, b)| v(a * w, y + b * h, 0.045)).into() };
            neon(s, &r(0.44, 0.27, 0.0), 0.011, g); neon(s, &r(0.26, 0.08, 0.02), 0.007, hex(0xff4dc4) * 0.8);
            for x in [-0.16, 0.16] { neon(s, &arc(v(x, 0.02, 0.045), 0.045, 0.0, TAU, 18), 0.006, g); }
            neon(s, &[v(-0.28, -0.27, 0.045), v(-0.22, -0.16, 0.045), v(0.22, -0.16, 0.045), v(0.28, -0.27, 0.045)], 0.007, g);
        }
        "lamp_traffic" => { s.rod(Metal, v(0.0, 0.0, 0.0), 0.14, 0.03, black).rod(Metal, Vec3::ZERO, 0.025, 0.7, black).slab(Satin, v(0.0, 1.0, 0.0), v(0.24, 0.66, 0.18), 0.03, hex(0x22242a)); for (k, t) in [0x3dff5a, 0xffa21f, 0xff3040].into_iter().enumerate() { let y = 0.8 + k as f32 * 0.2; s.with(at(v(0.0, y, 0.09)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Glow, Vec3::ZERO, &[(0.075, 0.0), (0.06, 0.016), (0.0, 0.022)], 26, 0.0, hex(t) * if k == 0 { 1.0 } else { 0.25 }); }); s.tube(Satin, &arc(v(0.0, y, 0.12), 0.082, 0.1, PI - 0.1, 16), |_| 0.012, 6, black); } }
        "lamp_star" => { s.lathe(Satin, Vec3::ZERO, &[(0.0, 0.0), (0.08, 0.0), (0.085, 0.02), (0.06, 0.05), (0.0, 0.05)], 28, 0.0, c * 0.5); s.ball(Gloss, v(0.0, 0.13, 0.0), Vec3::splat(0.17), black); for k in 0..40 { let a = k as f32 * 2.4; let y = k as f32 / 40.0; let r = (1.0 - y * y).sqrt(); s.ball(Glow, v(a.cos() * r * 0.084, 0.13 + y * 0.084, a.sin() * r * 0.084), Vec3::splat(0.007), g * 1.2); } }
        // ---- Plants ----
        "plant_tree" => {
            s.with(Transform::IDENTITY, |s| pot(s, 0.24, 0.36, white));
            s.tube(Wood, &[v(0.0, 0.3, 0.0), v(0.04, 0.7, 0.02), v(-0.02, 1.1, 0.0), v(0.03, 1.5, -0.02)], |t| 0.03 - 0.012 * t, 10, hex(0x6b5442));
            for k in 0..11 { let a = k as f32 * 2.4; let y = 1.0 + k as f32 * 0.1; let tip = v(a.cos() * (0.42 - k as f32 * 0.018), y + 0.24, a.sin() * (0.42 - k as f32 * 0.018)); s.stick(Wood, v(0.0, y, 0.0), tip, 0.007, hex(0x6b5442)); for j in 0..9 { let b = j as f32 * 0.8 + k as f32; let p = v(0.0, y, 0.0).lerp(tip, 0.35 + j as f32 * 0.08); s.leaf(p, v(b.cos() + a.cos() * 0.5, 0.5, b.sin() + a.sin() * 0.5), 0.17, 0.085, 0.45, hex(if j % 2 == 0 { 0x2f6b3c } else { 0x3f8a4a })); } }
        }
        "plant_bamboo" => { s.slab(Satin, v(0.0, 0.14, 0.0), v(w, 0.28, 0.3), 0.012, black).slab(Matte, v(0.0, 0.275, 0.0), v(w - 0.04, 0.02, 0.26), 0.0, hex(0x2a1c14)); for k in 0..11 { let (x, z) = ((k as f32 - 5.0) * w * 0.085, (hash(k, 1) - 0.5) * 0.16); let high = 1.4 + hash(k, 2) * 0.6; let lean = (hash(k, 3) - 0.5) * 0.12; s.stick(Gloss, v(x, 0.26, z), v(x + lean, high, z), 0.013, hex(0x7f9a45)); for j in 1..8 { let t = j as f32 / 8.0; let p = v(x + lean * t, 0.26 + (high - 0.26) * t, z); s.rod(Gloss, p, 0.0155, 0.008, hex(0x5d7a35)); if j > 3 { for q in 0..3 { let a = (k * 3 + j * 5 + q * 2) as f32; s.leaf(p, v(a.cos(), 0.35, a.sin()), 0.2, 0.022, 0.6, hex(0x5f9a45)); } } } } }
        "plant_flowers" | "plant_sun" => { let sun = item.key == "plant_sun"; s.lathe(Gloss, Vec3::ZERO, &[(0.0, 0.0), (w * 0.2, 0.0), (w * 0.27, h * 0.14), (w * 0.2, h * 0.32), (w * 0.12, h * 0.38), (w * 0.15, h * 0.42), (w * 0.12, h * 0.4), (0.0, h * 0.3)], 32, 0.0, c); for k in 0..if sun { 5 } else { 9 } { let a = k as f32 * 2.4; let r = 0.1 + 0.28 * hash(k, 4); let tip = v(a.cos() * w * r, h * (0.72 + 0.25 * hash(k, 5)), a.sin() * w * r); s.stick(Satin, v(0.0, h * 0.36, 0.0), tip, w * 0.012, hex(0x4a7a3a)); let out = (tip - v(0.0, h * 0.3, 0.0)).normalize(); let side = out.any_orthonormal_vector(); let up = out.cross(side); let tone = if sun { hex(0xffc02a) } else { hex([0xff6a8a, 0xfff1df, 0xc78aff, 0xffa21f][k as usize % 4]) }; let n = if sun { 14 } else { 7 }; for j in 0..n { let b = j as f32 / n as f32 * TAU; s.leaf(tip, side * b.cos() + up * b.sin() + out * 0.35, w * if sun { 0.17 } else { 0.13 }, w * 0.055, 0.2, tone); } s.ball(Matte, tip + out * 0.005, Vec3::splat(w * if sun { 0.13 } else { 0.05 }), if sun { hex(0x4a2c14) } else { hex(0xffd24a) }); } }
        "plant_succulents" => { s.slab(Wood, v(0.0, 0.035, 0.0), v(w, 0.07, d), 0.006, c).slab(Matte, v(0.0, 0.069, 0.0), v(w - 0.02, 0.008, d - 0.02), 0.0, hex(0x8a7a64)); for k in 0..4 { let x = (k as f32 - 1.5) * w * 0.23; let tone = hex([0x6fae7a, 0x9a7ab0, 0x7fb2a0, 0x8aa84a][k]); for ring in 0..4 { for j in 0..8 { let a = (j as f32 + ring as f32 * 0.5) / 8.0 * TAU; s.leaf(v(x, 0.07, 0.0), v(a.cos(), 0.35 + ring as f32 * 0.7, a.sin()), 0.042 - ring as f32 * 0.006, 0.018, -0.2, tone * (0.8 + ring as f32 * 0.12)); } } } }
        "plant_wall" => { s.slab(Wood, v(0.0, 0.0, 0.03), v(w, h, 0.05), 0.008, c); for k in 0..150 { let p = v((hash(k, 1) - 0.5) * (w - 0.1), (hash(k, 2) - 0.5) * (h - 0.1), 0.05); let r = 0.05 + 0.08 * hash(k, 3); s.ball(Matte, p, v(r, r, 0.07), hex([0x4d7a3a, 0x6a9a45, 0x3a6040, 0x86a84a][k as usize % 4]) * (0.8 + 0.4 * hash(k, 5))); } for k in 0..26 { let a = k as f32; s.leaf(v((hash(k, 7) - 0.5) * w * 0.8, (hash(k, 8) - 0.5) * h * 0.8, 0.07), v(a.cos(), 0.2, 0.8), 0.18, 0.04, 0.8, hex(0x3f8a4a)); } }
        // ---- Walls ----
        "whiteboard" => { s.slab(Metal, v(0.0, 0.0, d * 0.5), v(w, h, d), 0.006, steel).slab(Metal, v(0.0, -h * 0.5, 0.05), v(w * 0.5, 0.012, 0.07), 0.003, steel); for (k, t) in [0xff3040, 0x3f6bff, 0x1a1b20].into_iter().enumerate() { let x = -0.2 + k as f32 * 0.15; s.stick(Satin, v(x, -h * 0.5 + 0.014, 0.06), v(x + 0.11, -h * 0.5 + 0.014, 0.06), 0.008, hex(t)); } }
        "clock_beat" => { s.slab(Satin, v(0.0, 0.0, d * 0.5), v(w, h, d), 0.014, black); }
        "pegboard" => {
            s.slab(Wood, v(0.0, 0.0, 0.012), v(w, h, 0.02), 0.004, c);
            for x in 0..18 { for y in 0..11 { s.slab(Matte, v((x as f32 - 8.5) * w / 18.5, (y as f32 - 5.0) * h / 11.5, 0.0225), v(0.007, 0.007, 0.001), 0.0, c * 0.2); } }
            for k in 0..7 { let x = (k as f32 - 3.0) * w * 0.132; let tone = hex(crate::panel::CABLES[k * 5 % 10]); s.stick(Metal, v(x, h * 0.34, 0.02), v(x, h * 0.36, 0.075), 0.004, steel); for j in 0..4 { let r = 0.045 + j as f32 * 0.005; let long = 0.16 + 0.05 * hash(k as i32, 6); let z = 0.04 + j as f32 * 0.008; let loop_: Vec<Vec3> = (0..=22).map(|q| { let a = q as f32 / 22.0 * TAU; v(x + a.cos() * r, h * 0.34 - long + a.sin() * long, z) }).collect(); s.tube(Satin, &loop_, |_| 0.0042, 6, tone * 0.8); } }
        }
        "skateboards" => { for k in 0..3 { let x = (k as f32 - 1.0) * w * 0.32; let tone = [c, hex(0x2fe6ff) * 0.5, hex(0xd9a02f)][k]; s.with(at(v(x, 0.0, 0.05)), |s| { let deck: Vec<Vec3> = (0..=12).map(|q| { let t = q as f32 / 12.0 * 2.0 - 1.0; v(0.0, t * h * 0.47, t.abs().powi(6) * 0.05) }).collect(); for q in deck.windows(2) { let mid = (q[0] + q[1]) * 0.5; let end = (mid.y / (h * 0.5)).abs(); let wide = 0.2 * (1.0 - end.powi(8) * 0.6); s.with(Transform::from_translation(mid).with_rotation(Quat::from_rotation_arc(Vec3::Y, (q[1] - q[0]).normalize())), |s| { s.slab(Satin, Vec3::ZERO, v(wide, q[0].distance(q[1]) * 1.04, 0.012), 0.002, tone * (0.7 + 0.5 * end)); }); } for y in [-0.24, 0.24] { s.stick(Metal, v(-0.09, y, 0.035), v(0.09, y, 0.035), 0.006, steel); for x in [-0.085, 0.085] { wheel(s, v(x, y, 0.038), 0.025); } } }); } }
        "flag" => { s.stick(Wood, v(-w * 0.53, h * 0.5, 0.03), v(w * 0.53, h * 0.5, 0.03), 0.01, hex(0x7a4a2c)); let n = 26; for k in 0..n { let f = |k: i32| { let x = (k as f32 / n as f32 - 0.5) * w; (x, 0.03 + (k as f32 * 0.8).sin() * 0.008) }; let (a, b) = (f(k), f(k + 1)); for (q, tone) in [c, white * 0.85, hex(0xd9a02f), c * 0.6].into_iter().enumerate() { let (top, low) = (h * (0.5 - q as f32 * 0.25), h * (0.25 - q as f32 * 0.25)); s.quad(Cloth, [v(a.0, low, a.1), v(b.0, low, b.1), v(b.0, top, b.1), v(a.0, top, a.1)], tone); } } }
        "coats" => { s.slab(Wood, v(0.0, h * 0.42, 0.015), v(w, 0.1, 0.03), 0.006, hex(0xb98a57)); for k in 0..5 { let x = (k as f32 - 2.0) * w * 0.21; s.stick(Metal, v(x, h * 0.42, 0.03), v(x, h * 0.45, 0.09), 0.007, brass); } s.with(at(v(-w * 0.21, 0.0, 0.08)), |s| { s.slab(Cloth, v(0.0, -0.08, 0.0), v(0.34, h * 0.78, 0.09), 0.035, c); for x in [-1.0, 1.0] { s.stick(Cloth, v(x * 0.15, 0.2, 0.0), v(x * 0.21, -0.22, 0.02), 0.045, c * 0.9); } }); s.with(at(v(w * 0.21, 0.12, 0.09)), |s| { s.lathe(Cloth, v(0.0, 0.0, 0.0), &[(0.17, 0.0), (0.18, 0.01), (0.1, 0.03), (0.095, 0.1), (0.05, 0.12), (0.0, 0.12)], 30, 0.0, hex(0x6b5636)); }); }
        // ---- Hanging out ----
        "vending" => {
            s.slab(Satin, v(0.0, h * 0.5 + 0.03, -0.02), v(w, h - 0.06, d - 0.06), 0.02, c);
            s.slab(Glow, v(-0.12, 1.12, d * 0.5 - 0.055), v(0.6, 1.2, 0.012), 0.004, g * 0.28);
            for row in 0..5 { let y = 0.62 + row as f32 * 0.23; s.slab(Metal, v(-0.12, y - 0.015, d * 0.5 - 0.03), v(0.58, 0.012, 0.05), 0.002, steel); for k in 0..6 { let tone = hex([0xff4d3d, 0x2fe6ff, 0xffe04a, 0x67e84f, 0xff5fc8, 0xffa51f, 0x5a6bff][(row * 3 + k * 2) as usize % 7]); s.rod(Gloss, v(-0.355 + k as f32 * 0.094, y - 0.008, d * 0.5 - 0.03), 0.031, 0.125, tone * 0.8); } }
            s.slab(Satin, v(w * 0.5 - 0.14, 1.12, d * 0.5 - 0.045), v(0.2, 1.2, 0.02), 0.005, black).slab(Glow, v(w * 0.5 - 0.14, 1.5, d * 0.5 - 0.033), v(0.13, 0.05, 0.004), 0.0, hex(0x3dffb0) * 0.8);
            for k in 0..9 { s.slab(Glow, v(w * 0.5 - 0.18 + (k % 3) as f32 * 0.04, 1.36 - (k / 3) as f32 * 0.045, d * 0.5 - 0.033), v(0.026, 0.028, 0.006), 0.002, white * 0.35); }
            s.slab(Matte, v(-0.12, 0.27, d * 0.5 - 0.048), v(0.52, 0.18, 0.02), 0.006, black).slab(Glow, v(0.0, h - 0.08, d * 0.5 - 0.048), v(w - 0.08, 0.12, 0.012), 0.004, g * 0.8);
        }
        "popcorn" => {
            s.slab(Satin, v(0.0, 0.52, 0.0), v(w - 0.06, 0.62, d - 0.06), 0.01, c); for x in [-1.0, 1.0] { s.with(at(v(x * (w * 0.5), 0.2, 0.0)) * turn(Vec3::Z, FRAC_PI_2), |s| { s.lathe(Metal, v(0.0, -0.015, 0.0), &[(0.17, 0.0), (0.2, 0.0), (0.2, 0.03), (0.17, 0.03)], 34, 0.0, brass); for k in 0..5 { let a = k as f32 / 5.0 * PI; s.stick(Metal, v(a.cos() * 0.18, 0.0, a.sin() * 0.18), v(-a.cos() * 0.18, 0.0, -a.sin() * 0.18), 0.006, brass); } }); }
            s.slab(Glass, v(0.0, 1.13, 0.0), v(w - 0.08, 0.56, d - 0.08), 0.0, white).slab(Glow, v(0.0, 1.38, 0.0), v(w - 0.2, 0.02, d - 0.2), 0.0, g * 0.7);
            for k in 0..150 { let p = v((hash(k, 1) - 0.5) * (w - 0.16), 0.87 + hash(k, 3) * 0.13 * (1.0 - (hash(k, 1) - 0.5).abs()), (hash(k, 2) - 0.5) * (d - 0.16)); s.ball(Matte, p, Vec3::splat(0.03 + 0.012 * hash(k, 4)), hex(0xfff0b8)); }
            s.lathe(Metal, v(0.0, 1.14, 0.0), &[(0.0, 0.0), (0.09, 0.0), (0.1, 0.1), (0.09, 0.11), (0.0, 0.11)], 26, 0.0, steel).stick(Metal, v(0.0, 1.24, 0.0), v(0.0, 1.4, 0.0), 0.006, steel);
            for k in 0..8 { let x = (k as f32 - 3.5) * w / 8.0; s.slab(Cloth, v(x, 1.48, 0.0), v(w / 8.0, 0.12, d + 0.06), 0.012, if k % 2 == 0 { c } else { white }); } s.slab(Satin, v(0.0, 1.55, 0.0), v(w * 0.7, 0.05, d * 0.7), 0.01, c);
        }
        "water" => { s.slab(Satin, v(0.0, 0.48, 0.0), v(w, 0.96, d), 0.02, white).slab(Satin, v(0.0, 0.76, d * 0.5), v(w - 0.08, 0.24, 0.02), 0.008, black); for (x, t) in [(-0.06, 0x3f6bff), (0.06, 0xff3040)] { s.stick(Metal, v(x, 0.8, d * 0.5), v(x, 0.78, d * 0.5 + 0.06), 0.01, steel).ball(Gloss, v(x, 0.82, d * 0.5 + 0.02), Vec3::splat(0.025), hex(t)); } s.lathe(Glass, v(0.0, 0.96, 0.0), &[(0.05, 0.0), (0.06, 0.03), (0.13, 0.09), (0.135, 0.34), (0.12, 0.39), (0.0, 0.4)], 30, 0.02, hex(0x6fb8ff)); }
        "football" => { s.slab(Wood, v(0.0, 0.78, 0.0), v(w - 0.1, 0.24, d), 0.012, c).slab(Matte, v(0.0, 0.905, 0.0), v(w - 0.2, 0.004, d - 0.1), 0.0, hex(0x2f8a4a)); for z in [-1.0, 1.0] { s.slab(Wood, v(0.0, 0.93, z * (d * 0.5 - 0.02)), v(w - 0.1, 0.07, 0.04), 0.008, c); } legs(s, w - 0.3, d - 0.16, 0.68, 0.03, 0.03, Wood, black); for k in 0..6 { let x = (k as f32 - 2.5) * (w - 0.3) / 6.0; let side = if k % 2 == 0 { 1.0 } else { -1.0 }; s.stick(Metal, v(x, 0.96, -side * d * 0.55), v(x, 0.96, side * d * 0.68), 0.007, steel).stick(Satin, v(x, 0.96, side * d * 0.6), v(x, 0.96, side * d * 0.7), 0.015, black); for j in 0..3 { let z = (j as f32 - 1.0) * d * 0.26; s.slab(Gloss, v(x, 0.945, z), v(0.018, 0.075, 0.028), 0.006, hex(if side > 0.0 { 0xff4d3d } else { 0x35b6ff })).ball(Gloss, v(x, 0.995, z), Vec3::splat(0.026), hex(0xe9c8a0)); } } s.ball(Gloss, v(0.05, 0.92, 0.06), Vec3::splat(0.026), white); }
        "pool" => { s.slab(Wood, v(0.0, 0.7, 0.0), v(w, 0.16, d), 0.03, hex(0x5b3a26)).slab(Cloth, v(0.0, 0.781, 0.0), v(w - 0.18, 0.006, d - 0.18), 0.0, c); for z in [-1.0, 1.0] { s.slab(Wood, v(0.0, 0.8, z * (d * 0.5 - 0.05)), v(w, 0.045, 0.1), 0.014, hex(0x5b3a26)); s.slab(Wood, v(z * (w * 0.5 - 0.05), 0.8, 0.0), v(0.1, 0.045, d), 0.014, hex(0x5b3a26)); } legs(s, w - 0.3, d - 0.3, 0.64, 0.055, 0.0, Wood, hex(0x4a2c1c)); for (x, z) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] { s.rod(Matte, v(x * (w * 0.5 - 0.1), 0.79, z * (d * 0.5 - 0.1)), 0.048, 0.035, black); } let mut n = 0; for row in 0..5 { for k in 0..=row { let p = v(0.35 + row as f32 * 0.05, 0.812, (k as f32 - row as f32 * 0.5) * 0.057); s.ball(Gloss, p, Vec3::splat(0.056), hex([0xffd24a, 0x3f6bff, 0xff3040, 0x6a3a78, 0xffa21f, 0x2f8a4a, 0xa8452f, 0x1a1b20][n % 8])); n += 1; } } s.ball(Gloss, v(-0.5, 0.812, 0.06), Vec3::splat(0.056), white); s.stick(Wood, v(-0.9, 0.84, 0.25), v(0.3, 0.83, 0.42), 0.009, hex(0xd9b27a)); }
        "telescope" => { for k in 0..3 { let a = k as f32 / 3.0 * TAU + 0.5; s.stick(Wood, v(0.0, 1.05, 0.0), v(a.cos() * 0.36, 0.0, a.sin() * 0.36), 0.014, hex(0x7a4a2c)); } s.with(at(v(0.0, 1.14, 0.0)) * turn(Vec3::X, 1.1), |s| { s.rod(Gloss, v(0.0, -0.3, 0.0), 0.045, 0.75, c).rod(Metal, v(0.0, 0.42, 0.0), 0.056, 0.12, brass).rod(Metal, v(0.0, -0.4, 0.0), 0.024, 0.12, brass); }); s.ball(Metal, v(0.0, 1.07, 0.0), Vec3::splat(0.07), brass); }
        "gong" => { for x in [-1.0, 1.0] { s.slab(Wood, v(x * w * 0.46, h * 0.5, 0.0), v(0.05, h, 0.06), 0.012, c).slab(Wood, v(x * w * 0.46, 0.025, 0.0), v(0.07, 0.05, d), 0.012, c); } s.slab(Wood, v(0.0, h - 0.03, 0.0), v(w * 1.04, 0.06, 0.06), 0.014, c); for x in [-0.16, 0.16] { s.stick(Matte, v(x, h - 0.05, 0.0), v(x * 1.1, h - 0.26, 0.0), 0.005, black); } s.with(at(v(0.0, h * 0.5, -0.02)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Metal, Vec3::ZERO, &[(0.0, -0.02), (w * 0.36, -0.02), (w * 0.38, 0.0), (w * 0.36, 0.03), (w * 0.28, 0.02), (w * 0.12, 0.026), (w * 0.09, 0.05), (0.0, 0.055)], 48, 0.0, hex(0xd0a040)); }); s.stick(Wood, v(w * 0.4, 0.5, 0.06), v(w * 0.46, 0.14, 0.05), 0.009, hex(0x7a4a2c)).ball(Cloth, v(w * 0.395, 0.52, 0.06), Vec3::splat(0.07), hex(0xe9dfc8)); }
        "train" => { let r = 0.42; for k in 0..36 { let a = k as f32 / 36.0 * TAU; s.with(at(v(a.cos() * r, 0.006, a.sin() * r)) * turn(Vec3::Y, -a), |s| { s.slab(Wood, Vec3::ZERO, v(0.09, 0.01, 0.02), 0.002, hex(0x6b4a30)); }); } for q in [r - 0.024, r + 0.024] { s.tube(Metal, &(0..=48).map(|k| { let a = k as f32 / 48.0 * TAU; v(a.cos() * q, 0.015, a.sin() * q) }).collect::<Vec<_>>(), |_| 0.004, 6, steel); } s.ball(Matte, v(0.05, 0.0, 0.03), v(0.36, 0.2, 0.3), hex(0x4d7a3a)); for (x, z) in [(-0.12, -0.12), (0.18, -0.1), (-0.16, 0.12)] { s.stick(Wood, v(x, 0.0, z), v(x, 0.08, z), 0.007, hex(0x5b3a26)).lathe(Matte, v(x, 0.06, z), &[(0.05, 0.0), (0.0, 0.13)], 12, 0.0, hex(0x2f6b3c)); } }
        "trophy" => { s.slab(Wood, v(0.0, 0.03, 0.0), v(0.13, 0.06, 0.13), 0.006, black).lathe(Metal, v(0.0, 0.06, 0.0), &[(0.0, 0.0), (0.045, 0.0), (0.012, 0.03), (0.012, 0.08), (0.05, 0.11), (0.07, 0.2), (0.075, 0.22), (0.065, 0.21), (0.0, 0.12)], 34, 0.0, hex(0xe0b04a)); for x in [-1.0, 1.0] { s.tube(Metal, &(0..=12).map(|k| { let a = -1.3 + k as f32 / 12.0 * 2.6; v(x * (0.06 + a.cos() * 0.045), 0.215 + a.sin() * 0.05, 0.0) }).collect::<Vec<_>>(), |_| 0.005, 7, hex(0xe0b04a)); } }
        "gnome" => { s.lathe(Satin, Vec3::ZERO, &[(0.0, 0.0), (0.07, 0.0), (0.08, 0.05), (0.06, 0.15), (0.0, 0.17)], 26, 0.0, hex(0x3f6bff) * 0.7).ball(Satin, v(0.0, 0.19, 0.01), Vec3::splat(0.09), hex(0xe9c8a0)).lathe(Matte, v(0.0, 0.2, 0.0), &[(0.055, 0.0), (0.045, 0.04), (0.01, 0.15), (0.0, 0.16)], 24, 0.0, c).ball(Matte, v(0.0, 0.15, 0.04), v(0.09, 0.11, 0.05), white).ball(Satin, v(0.0, 0.19, 0.055), Vec3::splat(0.02), hex(0xd88a72)); for x in [-1.0, 1.0] { s.ball(Gloss, v(x * 0.02, 0.205, 0.05), Vec3::splat(0.009), black).slab(Satin, v(x * 0.035, 0.012, 0.05), v(0.045, 0.026, 0.07), 0.01, black).stick(Satin, v(x * 0.06, 0.13, 0.0), v(x * 0.03, 0.08, 0.07), 0.016, hex(0x3f6bff) * 0.7); } }
        "ball" => {
            s.ball(Satin, v(0.0, 0.11, 0.0), Vec3::splat(0.22), c);
            for turn in [Quat::IDENTITY, Quat::from_rotation_y(FRAC_PI_2), Quat::from_rotation_x(FRAC_PI_2)] {
                let ring: Vec<Vec3> = (0..=28).map(|k| { let a = k as f32 / 28.0 * TAU; v(0.0, 0.11, 0.0) + turn * v(a.cos(), a.sin(), 0.0) * 0.109 }).collect();
                s.tube(Matte, &ring, |_| 0.003, 5, c * 0.15);
            }
        }
        "hoop" => {
            let (mid, r) = crate::tumble::RIM;
            s.slab(Gloss, v(0.0, 0.025, 0.015), v(0.7, 0.45, 0.02), 0.006, c);
            for (a, b) in [(v(0.0, 0.03, 0.026), v(0.26, 0.012, 0.002)), (v(0.0, -0.13, 0.026), v(0.26, 0.012, 0.002)), (v(-0.125, -0.05, 0.026), v(0.012, 0.17, 0.002)), (v(0.125, -0.05, 0.026), v(0.012, 0.17, 0.002))] { s.slab(Matte, a, b, 0.0, hex(0xff5a2a)); }
            s.slab(Metal, v(0.0, mid.y, 0.06), v(0.1, 0.03, 0.09), 0.004, hex(0xff5a2a) * 0.7);
            let ring = |k: f32, y: f32| (0..=28).map(|n| { let a = n as f32 / 28.0 * TAU; mid + v(a.cos() * k, y, a.sin() * k) }).collect::<Vec<_>>();
            s.tube(Satin, &ring(r, 0.0), |_| 0.009, 8, hex(0xff5a2a));
            for q in 0..14 {
                let a = q as f32 / 14.0 * TAU;
                for d in [-0.35, 0.35] { s.tube(Matte, &[mid + v(a.cos() * r, 0.0, a.sin() * r), mid + v((a + d).cos() * r * 0.78, -0.1, (a + d).sin() * r * 0.78), mid + v((a + d * 0.2).cos() * r * 0.62, -0.2, (a + d * 0.2).sin() * r * 0.62)], |_| 0.0022, 4, Vec3::splat(0.85)); }
            }
        }
        "rubber_duck" => { let y = hex(0xffd21f); s.ball(Gloss, v(0.0, 0.045, 0.0), v(0.1, 0.075, 0.13), y).ball(Gloss, v(0.0, 0.11, 0.035), Vec3::splat(0.075), y).slab(Gloss, v(0.0, 0.103, 0.078), v(0.035, 0.012, 0.03), 0.005, hex(0xff7a1f)).leaf(v(0.0, 0.055, -0.05), v(0.0, 0.8, -1.0), 0.05, 0.04, -0.2, y); for x in [-1.0, 1.0] { s.ball(Gloss, v(x * 0.024, 0.122, 0.063), Vec3::splat(0.011), black).ball(Gloss, v(x * 0.045, 0.055, -0.005), v(0.02, 0.045, 0.075), y * 0.9); } }
        "laptop" => { s.slab(Metal, v(0.0, 0.009, 0.0), v(0.33, 0.016, 0.23), 0.005, c).slab(Satin, v(0.0, 0.0175, -0.02), v(0.29, 0.002, 0.11), 0.0, black).slab(Metal, v(0.0, 0.0178, 0.075), v(0.1, 0.002, 0.06), 0.001, c * 0.8); for x in 0..13 { for z in 0..4 { s.slab(Satin, v((x as f32 - 6.0) * 0.0215, 0.02, -0.06 + z as f32 * 0.025), v(0.018, 0.003, 0.02), 0.001, hex(0x2a2c33)); } } s.with(at(v(0.0, 0.125, -0.117)) * turn(Vec3::X, -0.22), |s| { s.slab(Metal, Vec3::ZERO, v(0.33, 0.22, 0.007), 0.003, c); }); }
        "pizza" => { s.slab(Matte, v(0.0, 0.02, 0.0), v(w, 0.04, w), 0.003, hex(0xc9a877)).with(at(v(0.0, 0.04, -w * 0.5)) * turn(Vec3::X, -1.9), |s| { s.slab(Matte, v(0.0, 0.0, w * 0.5), v(w, 0.012, w), 0.003, hex(0xd2b184)); }); s.lathe(Matte, v(0.0, 0.041, 0.0), &[(w * 0.43, 0.0), (w * 0.44, 0.012), (w * 0.4, 0.016), (w * 0.38, 0.008), (0.0, 0.009)], 34, 0.0, hex(0xe0a850)); for k in 0..14 { let a = k as f32 * 2.4; let r = (k as f32 / 14.0).sqrt() * w * 0.34; s.rod(Satin, v(a.cos() * r, 0.05, a.sin() * r), 0.022, 0.004, hex(0xb8321f)); } }
        "boxes" => { for (x, y, z, k, a) in [(0.0, 0.0, 0.0, 0.5, 0.1), (0.04, 0.4, -0.02, 0.42, -0.25), (0.42, 0.0, 0.1, 0.38, 0.4)] { s.with(at(v(x - 0.12, y + k * 0.4, z)) * turn(Vec3::Y, a), |s| { s.slab(Matte, Vec3::ZERO, v(k, k * 0.8, k * 0.85), 0.004, hex(0xb98a57)).slab(Satin, v(0.0, k * 0.4, 0.0), v(0.05, 0.003, k * 0.86), 0.0, hex(0xd9c49a)); }); } }
        "tripod" => { for k in 0..3 { let a = k as f32 / 3.0 * TAU + 0.5; s.stick(Metal, v(0.0, 1.15, 0.0), v(a.cos() * 0.36, 0.0, a.sin() * 0.36), 0.011, black); } s.stick(Metal, v(0.0, 0.8, 0.0), v(0.0, 1.32, 0.0), 0.012, steel).slab(Satin, v(0.0, 1.39, 0.0), v(0.17, 0.12, 0.09), 0.012, c).slab(Satin, v(0.0, 1.465, 0.0), v(0.07, 0.04, 0.07), 0.008, c).with(at(v(0.0, 1.39, 0.04)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Gloss, Vec3::ZERO, &[(0.045, 0.0), (0.045, 0.07), (0.05, 0.08), (0.04, 0.085), (0.034, 0.06), (0.0, 0.055)], 30, 0.0, black); }).slab(Glow, v(0.06, 1.44, 0.046), v(0.012, 0.012, 0.004), 0.0, hex(0xff3040)); }
        "chess" => { s.slab(Wood, v(0.0, 0.015, 0.0), v(w, 0.03, w), 0.004, hex(0x4a2c1c)); for x in 0..8 { for z in 0..8 { let (px, pz) = ((x as f32 - 3.5) * w * 0.115, (z as f32 - 3.5) * w * 0.115); s.slab(Satin, v(px, 0.031, pz), v(w * 0.113, 0.003, w * 0.113), 0.0, hex(if (x + z) % 2 == 0 { 0xe9dfc8 } else { 0x5b3a26 })); let gone = hash(x * 9 + z, 3) < 0.25; if !(2..6).contains(&z) && !gone { let tall = if z == 0 || z == 7 { 0.03 + 0.022 * hash(x, 8) } else { 0.022 }; s.lathe(Satin, v(px, 0.032, pz), &[(0.0, 0.0), (0.011, 0.0), (0.005, tall * 0.4), (0.004, tall * 0.7), (0.008, tall * 0.85), (0.0, tall * 1.1)], 14, 0.0, if z < 4 { hex(0x2a1c14) } else { hex(0xf4ead0) }); } } } }
        "tea" => { s.lathe(Wood, Vec3::ZERO, &[(0.0, 0.0), (0.16, 0.0), (0.17, 0.02), (0.155, 0.012), (0.0, 0.012)], 34, 0.0, hex(0x7a4a2c)).with(at(v(-0.04, 0.012, -0.02)), |s| { s.lathe(Gloss, Vec3::ZERO, &[(0.0, 0.0), (0.045, 0.0), (0.066, 0.04), (0.055, 0.085), (0.03, 0.095), (0.012, 0.1), (0.012, 0.112), (0.0, 0.114)], 32, 0.0, c).tube(Gloss, &[v(0.055, 0.035, 0.0), v(0.09, 0.05, 0.0), v(0.105, 0.09, 0.0)], |t| 0.013 - 0.006 * t, 10, c).tube(Gloss, &arc(v(-0.062, 0.052, 0.0), 0.034, 1.2, TAU - 1.2, 16), |_| 0.006, 8, c); }); for (x, z) in [(0.09, 0.06), (0.02, 0.105), (0.1, -0.06)] { s.lathe(Gloss, v(x, 0.012, z), &[(0.0, 0.0), (0.014, 0.0), (0.026, 0.03), (0.024, 0.03), (0.0, 0.02)], 22, 0.0, c); } }
        "skateboard" => { s.slab(Satin, v(0.0, 0.095, 0.0), v(0.2, 0.012, 0.56), 0.004, c); for z in [-1.0, 1.0] { s.with(at(v(0.0, 0.113, z * 0.335)) * turn(Vec3::X, -z * 0.35), |s| { s.slab(Satin, Vec3::ZERO, v(0.19, 0.012, 0.13), 0.005, c); }); s.stick(Metal, v(-0.09, 0.04, z * 0.22), v(0.09, 0.04, z * 0.22), 0.007, steel).slab(Metal, v(0.0, 0.07, z * 0.22), v(0.05, 0.04, 0.06), 0.005, steel); for x in [-0.085, 0.085] { wheel(s, v(x, 0.032, z * 0.22), 0.032); } } s.slab(Matte, v(0.0, 0.1015, 0.0), v(0.185, 0.001, 0.55), 0.0, black); }
        "bear" => { let f = c; s.ball(Cloth, v(0.0, 0.14, 0.0), v(0.24, 0.26, 0.2), f).ball(Cloth, v(0.0, 0.32, 0.02), v(0.2, 0.19, 0.18), f).ball(Cloth, v(0.0, 0.3, 0.105), v(0.09, 0.07, 0.06), f.lerp(white, 0.5)).ball(Gloss, v(0.0, 0.315, 0.135), v(0.028, 0.02, 0.016), black).ball(Cloth, v(0.0, 0.14, 0.07), v(0.15, 0.17, 0.09), f.lerp(white, 0.4)); for x in [-1.0, 1.0] { s.ball(Cloth, v(x * 0.075, 0.405, 0.01), v(0.07, 0.07, 0.04), f).ball(Gloss, v(x * 0.04, 0.345, 0.102), Vec3::splat(0.018), black).ball(Cloth, v(x * 0.13, 0.19, 0.05), v(0.075, 0.15, 0.08), f).ball(Cloth, v(x * 0.08, 0.045, 0.12), v(0.09, 0.09, 0.17), f).ball(Cloth, v(x * 0.08, 0.05, 0.2), v(0.06, 0.06, 0.02), f.lerp(white, 0.5)); } }
        "musicbox" => return { wedge(s, item, c); let [w, _, _] = item.size; crank(s, v(w * 0.5, 0.05, 0.0), hex(0xe9dfc8)); true },
        _ => return false,
    }
    true
}

/// How far a stage light nods down from looking straight down.
pub fn spot_tilt() -> f32 {
    PI - 0.75
}

/// A box for a panel that leans toward you, with wooden ends.
pub fn wedge(s: &mut Shape, item: &Item, c: Vec3) {
    let black = hex(BLACK);
    let [w, h, d] = [item.size[0] - 0.02, item.size[1], item.size[2] - 0.02];
    let lean = 0.19f32;
    let half = d * 0.5 * lean.sin();
    s.with(at(v(0.0, h * 0.5 + half, 0.0)) * turn(Vec3::X, lean), |s| {
        s.slab(Satin, Vec3::ZERO, v(w, 0.052, d), 0.008, c);
        for x in [-1.0, 1.0] {
            s.slab(Wood, v(x * (w * 0.5 + 0.007), 0.004, 0.0), v(0.016, 0.068, d + 0.012), 0.005, hex(0x7a4a2c));
        }
    });
    s.slab(Matte, v(0.0, 0.03 + half * 0.5, -d * 0.34), v(w * 0.94, 0.05 + half, d * 0.24), 0.006, black);
    s.slab(Matte, v(0.0, 0.012, d * 0.3), v(w * 0.94, 0.02, 0.05), 0.004, black);
}
