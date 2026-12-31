//! What amplifiers, guitars, tape machines, cassettes and the big mixing desk look like. The
//! front is +Z, as in `build`.

use crate::{
    build::{BLACK, BRASS, STEEL, at, legs, turn, v},
    ink::{hash, hex},
    shape::*,
    things::{DECK_CELL, Item},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

type Body = ([f32; 3], Option<f32>, u8, f32);

/// Width, height and depth; the top others can stand on; its colour; how soft it is.
pub fn size(key: &str, w: f32, h: f32) -> Option<Body> {
    let floor = |size: [f32; 3], color: u8| Some((size, Some(size[1]), color, 0.0));
    match key {
        "amp_clean" => floor([0.74, 0.58, 0.28], 0),
        "amp_tweed" => floor([0.54, 0.54, 0.25], 5),
        "amp_stack" => floor([0.76, 1.76, 0.36], 0),
        "amp_night" => floor([0.74, 1.06, 0.36], 0),
        "amp_bass" => floor([0.68, 1.42, 0.4], 1),
        "amp_small" => floor([0.38, 0.38, 0.2], 9),
        "amp_cold" => floor([0.76, 0.58, 0.28], 1),
        "amp_spin" => floor([0.72, 1.04, 0.5], 4),
        "guitar" => Some(([0.46, 1.16, 0.4], None, 9, 0.0)),
        "bassguitar" => Some(([0.46, 1.3, 0.4], None, 4, 0.0)),
        "boombox" => Some(([0.76, 0.3, 0.2], None, 9, 0.0)),
        "computer" => Some(([1.08, 0.58, 0.44], None, 0, 0.0)),
        "console" => Some(([w + 0.2, 0.98, h + 0.2], None, 4, 0.0)),
        "tapedelay" => Some(([w + 0.06, 0.14, h + 0.04], None, 11, 0.0)),
        "longloop" => Some(([w + 0.02, 0.5, h + 0.18], None, 2, 0.0)),
        _ => None,
    }
}

/// The box round these is mostly air.
pub fn airy(key: &str) -> bool {
    matches!(key, "computer" | "guitar" | "bassguitar" | "longloop" | "console")
}

/// Where the panel is: its middle, facing +Z of this place.
pub fn panel(item: &Item, h: f32) -> Option<Transform> {
    let [_, high, deep] = item.size;
    let half = h * DECK_CELL * 0.5;
    let front = |down: f32| at(v(0.0, high - half - down, deep * 0.5 + 0.004));
    Some(match item.key {
        "boombox" => front(0.02),
        "amp_clean" | "amp_tweed" | "amp_small" | "amp_cold" => front(0.022),
        // (Heads stand on their cabinets; the panel is in the lower half of the head.)
        "amp_stack" | "amp_night" | "amp_bass" => front(0.1),
        "amp_spin" => front(0.03),
        "guitar" | "bassguitar" => at(v(0.0, 0.4, 0.075)) * turn(Vec3::X, -0.22),
        "computer" => at(v(0.365, 0.045 + half * 0.19_f32.sin() + 0.028, 0.03)) * turn(Vec3::X, -FRAC_PI_2 + 0.19),
        "console" => at(v(0.0, 0.865, 0.02)) * turn(Vec3::X, -FRAC_PI_2 + 0.17),
        "tapedelay" => at(v(0.0, high * 0.5 + half * 0.19_f32.sin() + 0.076, 0.0)) * turn(Vec3::X, -FRAC_PI_2 + 0.19),
        "longloop" => at(v(0.0, 0.09 + half * 0.19_f32.sin(), 0.08)) * turn(Vec3::X, -FRAC_PI_2 + 0.19),
        _ => return None,
    })
}

/// A loudspeaker behind cloth or not: `r` its radius.
fn cone(s: &mut Shape, p: Vec3, r: f32, tone: u32) {
    s.with(at(p) * turn(Vec3::X, FRAC_PI_2), |s| {
        s.lathe(Metal, Vec3::ZERO, &[(r * 1.1, 0.0), (r * 1.1, 0.004), (r * 1.01, 0.006), (r, 0.0)], 36, 0.0, hex(STEEL) * 0.5);
        s.lathe(Satin, Vec3::ZERO, &[(r, 0.001), (r * 0.93, 0.006), (r * 0.87, 0.001)], 32, 0.0, hex(0x0c0c0e));
        s.lathe(Matte, Vec3::ZERO, &[(r * 0.88, 0.001), (r * 0.3, -r * 0.2)], 32, 0.0, hex(tone));
        s.lathe(Metal, Vec3::ZERO, &[(r * 0.32, -r * 0.2), (r * 0.24, -r * 0.08), (0.0, -r * 0.03)], 22, 0.0, hex(STEEL) * 0.6);
    });
}

/// A box in vinyl with metal corners and cloth in front, from `y0` to `y1`, `top` left free.
#[allow(clippy::too_many_arguments)]
fn cabinet(s: &mut Shape, w: f32, d: f32, y0: f32, y1: f32, top: f32, c: Vec3, cloth: Vec3, metal: Vec3) {
    let (mid, high) = ((y0 + y1) * 0.5, y1 - y0);
    s.slab(Matte, v(0.0, mid, 0.0), v(w, high, d), 0.016, c);
    let (cy, ch) = ((y0 + y1 - top) * 0.5, high - top - 0.05);
    s.slab(Metal, v(0.0, cy, d * 0.5 + 0.0005), v(w - 0.034, ch + 0.012, 0.006), 0.003, metal * 0.7);
    s.slab(Cloth, v(0.0, cy, d * 0.5 + 0.003), v(w - 0.046, ch, 0.006), 0.003, cloth);
    for x in [-1.0, 1.0] {
        for y in [y0 + 0.017, y1 - 0.017] {
            s.slab(Metal, v(x * (w * 0.5 - 0.013), y, d * 0.5 - 0.012), v(0.036, 0.04, 0.036), 0.012, metal);
        }
    }
}

fn grip(s: &mut Shape, y: f32) {
    s.tube(Satin, &[v(-0.12, y - 0.004, 0.0), v(-0.1, y + 0.02, 0.0), v(0.1, y + 0.02, 0.0), v(0.12, y - 0.004, 0.0)], |_| 0.009, 8, hex(BLACK));
}

fn feet(s: &mut Shape, w: f32, d: f32) {
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        s.rod(Satin, v(x * (w * 0.5 - 0.06), -0.0, z * (d * 0.5 - 0.05)), 0.018, 0.016, hex(BLACK));
    }
}

/// A row of glowing valves behind a grille.
fn valves(s: &mut Shape, n: usize, y: f32, z: f32, w: f32, tone: u32) {
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 * 0.5) * w / n as f32;
        s.rod(Glow, v(x, y - 0.02, z), 0.007, 0.034, hex(tone) * 0.75);
        s.rod(Glass, v(x, y - 0.026, z), 0.015, 0.052, Vec3::ONE);
    }
}

pub fn build(s: &mut Shape, item: &Item, c: Vec3) -> bool {
    let [w, h, d] = item.size;
    let (black, steel, brass) = (hex(BLACK), hex(STEEL), hex(BRASS));
    let strip = 3.4 * DECK_CELL + 0.04;
    match item.key {
        "computer" => {
            // A flat screen on a foot.
            s.with(at(v(-0.18, 0.345, -0.075)) * turn(Vec3::X, -0.06), |s| {
                s.slab(Satin, v(0.0, 0.0, 0.0), v(0.67, 0.43, 0.03), 0.008, c);
                s.slab(Satin, v(0.0, 0.0, -0.022), v(0.4, 0.26, 0.03), 0.01, c * 0.7);
                s.slab(Glow, v(0.3, -0.208, 0.0155), v(0.012, 0.003, 0.001), 0.0, hex(0x3dffb0) * 0.8);
            });
            s.slab(Metal, v(-0.18, 0.09, -0.115), v(0.05, 0.18, 0.018), 0.004, steel * 0.6).slab(Metal, v(-0.18, 0.006, -0.09), v(0.24, 0.012, 0.17), 0.005, steel * 0.6);
            // Keys, a mouse and its mat.
            s.slab(Satin, v(-0.22, 0.011, 0.13), v(0.42, 0.018, 0.14), 0.006, hex(0x1c1e24));
            for row in 0..5 {
                let wide = row == 4;
                for k in 0..if wide { 7 } else { 14 } {
                    let (x, w) = if wide { (-0.395 + k as f32 * 0.029 + if k > 3 { 0.18 } else if k == 3 { 0.09 } else { 0.0 }, if k == 3 { 0.18 } else { 0.026 }) } else { (-0.411 + k as f32 * 0.0286 + (row % 3) as f32 * 0.003, 0.0255) };
                    let tone = if (row, k) == (0, 0) { hex(0xff6a4a) } else { hex(0xd9dce4) * if (k + row) % 7 == 0 { 0.6 } else { 0.85 } };
                    s.slab(Satin, v(x, 0.023, 0.078 + row as f32 * 0.026), v(w, 0.007, 0.0225), 0.002, tone);
                }
            }
            s.slab(Cloth, v(0.095, 0.002, 0.13), v(0.17, 0.003, 0.17), 0.002, hex(0x2a2440));
            s.ball(Gloss, v(0.095, 0.008, 0.13), v(0.028, 0.024, 0.048), hex(0xe6e8ee));
            s.slab(Satin, v(0.095, 0.0305, 0.105), v(0.006, 0.006, 0.014), 0.002, black);
            // The box of jacks beside it, and its lead.
            s.with(at(v(0.365, 0.045, 0.03)), |s| { s.slab(Satin, v(0.0, 0.0, 0.0), v(0.32, 0.09, 0.31), 0.008, c * 1.3); });
            s.with(at(v(0.365, 0.045 + 0.148 * 0.19_f32.sin() + 0.012, 0.03)) * turn(Vec3::X, 0.19), |s| { s.slab(Satin, v(0.0, 0.0, 0.0), v(0.32, 0.03, 0.31), 0.006, c * 1.3); });
            s.tube(Satin, &[v(0.3, 0.05, -0.125), v(0.24, 0.02, -0.18), v(0.0, 0.01, -0.19), v(-0.14, 0.12, -0.13)], |_| 0.004, 8, black);
        }
        "amp_clean" => {
            feet(s, w, d);
            cabinet(s, w, d, 0.012, h, strip, c, hex(0xa9adb2) * 0.75, steel);
            s.slab(Metal, v(0.0, h - strip * 0.5 + 0.002, d * 0.5), v(w - 0.03, strip - 0.02, 0.005), 0.002, hex(0x8d929a) * 0.5);
            // (Its name in a script nobody can read.)
            s.tube(Metal, &[v(-0.31, h - strip - 0.045, d * 0.5 + 0.009), v(-0.29, h - strip - 0.03, d * 0.5 + 0.009), v(-0.28, h - strip - 0.055, d * 0.5 + 0.009), v(-0.25, h - strip - 0.04, d * 0.5 + 0.009), v(-0.2, h - strip - 0.044, d * 0.5 + 0.009)], |_| 0.0024, 6, steel);
            grip(s, h);
        }
        "amp_tweed" => {
            feet(s, w, d);
            cabinet(s, w, d, 0.012, h, strip, c * 1.05, hex(0x4a3020), brass);
            // Diagonal threads.
            for k in 0..22 {
                let x = (k as f32 / 21.0 - 0.5) * (w - 0.02);
                s.stick(Matte, v(x, h + 0.0004, -d * 0.48), v((x + 0.06).min(w * 0.49), h + 0.0004, d * 0.46), 0.0012, c * 0.6);
            }
            s.slab(Satin, v(0.0, h - strip * 0.5 + 0.002, d * 0.5), v(w - 0.03, strip - 0.02, 0.005), 0.002, hex(0x5a3a22));
            grip(s, h);
        }
        "amp_stack" => {
            // Two cabinets, the upper one leaning back, and a head on top.
            for (y0, y1) in [(0.012, 0.735), (0.742, 1.462)] {
                cabinet(s, w, d, y0, y1, 0.0, c, hex(0x16161a), brass);
                for (x, y) in [(-0.17, 0.2), (0.17, 0.2), (-0.17, 0.52), (0.17, 0.52)] {
                    s.with(at(v(x, y0 + y, d * 0.5 + 0.0056)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Cloth, Vec3::ZERO, &[(0.15, 0.0), (0.147, 0.0022), (0.142, 0.0)], 40, 0.0, hex(0x26262c)); });
                }
                s.slab(Metal, v(0.0, y1 - 0.05, d * 0.5 + 0.008), v(0.15, 0.028, 0.004), 0.002, brass);
            }
            head(s, w, h, d * 0.8, 1.468, c, brass, hex(0xc9a25a) * 0.5);
            valves(s, 6, h - 0.05, d * 0.32, 0.5, 0xff7a2a);
        }
        "amp_night" => {
            cabinet(s, w, d, 0.012, 0.74, 0.0, hex(0x0e0e11), hex(0x1c1c22), steel * 0.6);
            // A steel grille you could stand on.
            for k in -9..=9 {
                let x = k as f32 * 0.034;
                s.stick(Metal, v(x - 0.05, 0.05, d * 0.5 + 0.009), v(x + 0.05, 0.7, d * 0.5 + 0.009), 0.0022, hex(0x5a5e68));
                s.stick(Metal, v(x + 0.05, 0.05, d * 0.5 + 0.011), v(x - 0.05, 0.7, d * 0.5 + 0.011), 0.0022, hex(0x5a5e68));
            }
            head(s, w, h, d * 0.8, 0.747, c, steel * 0.5, hex(0x24262c));
            valves(s, 8, h - 0.05, d * 0.3, 0.56, 0xa04dff);
        }
        "amp_bass" => {
            cabinet(s, w, d, 0.05, 1.1, 0.0, c * 0.7, hex(0x3a3d46), steel);
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { s.ball(Satin, v(x * (w * 0.5 - 0.05), 0.03, z * (d * 0.5 - 0.06)), v(0.03, 0.06, 0.06), black) ; }
            for row in 0..4 { for x in [-0.15, 0.15] {
                cone(s, v(x, 0.19 + row as f32 * 0.255, d * 0.5 + 0.007), 0.108, 0xb9bec6);
            } }
            head(s, w, h, d * 0.86, 1.108, c * 0.7, steel, hex(0x2f7f9a) * 0.4);
            s.slab(Glow, v(0.0, h - 0.045, d * 0.43 + 0.012), v(w * 0.6, 0.006, 0.002), 0.0, hex(0x3fc8ff) * 0.6);
        }
        "amp_small" => {
            feet(s, w, d);
            cabinet(s, w, d, 0.01, h, strip, c, hex(0x17171a), brass);
            cone(s, v(0.0, (h - strip) * 0.5, d * 0.5 + 0.007), 0.088, 0x2a2622);
            s.slab(Satin, v(0.0, h - strip * 0.5 + 0.002, d * 0.5), v(w - 0.024, strip - 0.02, 0.005), 0.002, black);
            grip(s, h);
        }
        "amp_cold" => {
            feet(s, w, d);
            cabinet(s, w, d, 0.012, h, strip, c * 0.8, hex(0x23262c), steel * 0.8);
            s.slab(Metal, v(0.0, h - strip * 0.5 + 0.002, d * 0.5), v(w - 0.03, strip - 0.02, 0.005), 0.002, hex(0x20232a));
            s.slab(Glow, v(0.0, h - strip - 0.006, d * 0.5 + 0.008), v(w - 0.07, 0.004, 0.002), 0.0, hex(0x4aa0ff) * 0.7);
            grip(s, h);
        }
        "amp_spin" => {
            s.slab(Wood, v(0.0, h * 0.5 + 0.02, -0.004), v(w, h - 0.05, d - 0.02), 0.01, c * 1.25);
            for y in [0.045, h - 0.012] { s.slab(Wood, v(0.0, y, 0.0), v(w + 0.024, 0.03, d + 0.016), 0.008, c * 1.4); }
            legs(s, w * 0.9, d * 0.82, 0.05, 0.02, 0.0, Wood, c);
            // Slats, with the dark behind them, and the drum below.
            for (y, high) in [(0.72, 0.24), (0.27, 0.3)] {
                s.slab(Matte, v(0.0, y, d * 0.5 - 0.013), v(w - 0.14, high, 0.004), 0.0, hex(0x060404));
                let n = (high / 0.03) as usize;
                for k in 0..n {
                    let y = y - high * 0.5 + (k as f32 + 0.5) * high / n as f32;
                    s.with(at(v(0.0, y, d * 0.5 - 0.006)) * turn(Vec3::X, 0.6), |s| { s.slab(Wood, Vec3::ZERO, v(w - 0.14, 0.017, 0.004), 0.001, c * 1.5); });
                }
            }
            s.slab(Glow, v(0.0, 0.72, d * 0.5 - 0.0105), v(w * 0.5, 0.012, 0.001), 0.0, hex(0xff9a3a) * 0.3);
        }
        "guitar" | "bassguitar" => axe(s, item, c),
        "boombox" => {
            s.slab(Satin, v(0.0, h * 0.5, 0.0), v(w, h, d), 0.02, c);
            for x in [-0.272, 0.272] {
                cone(s, v(x, 0.12, d * 0.5 + 0.004), 0.085, 0x17181c);
                cone(s, v(x, 0.248, d * 0.5 + 0.004), 0.026, 0xb9bec6);
            }
            s.slab(Metal, v(0.0, 0.038, d * 0.5 + 0.001), v(0.3, 0.028, 0.006), 0.003, steel);
            s.tube(Metal, &[v(-0.34, h - 0.02, 0.0), v(-0.33, h + 0.07, 0.0), v(-0.28, h + 0.09, 0.0), v(0.28, h + 0.09, 0.0), v(0.33, h + 0.07, 0.0), v(0.34, h - 0.02, 0.0)], |_| 0.011, 9, steel);
            s.stick(Metal, v(0.3, h, -0.06), v(0.36, h + 0.34, -0.08), 0.0022, steel);
        }
        "console" => console(s, item, c),
        "tapedelay" => {
            // A case with a lid that came off long ago.
            s.with(at(v(0.0, h * 0.5 + d * 0.5 * 0.19f32.sin() + 0.02, 0.0)) * turn(Vec3::X, 0.19), |s| {
                s.slab(Matte, Vec3::ZERO, v(w, 0.09, d), 0.012, c * 0.8);
                s.slab(Metal, v(0.0, 0.028, 0.0), v(w + 0.004, 0.006, d + 0.004), 0.002, steel);
                for x in [-1.0, 1.0] { for z in [-1.0, 1.0] { s.slab(Metal, v(x * (w * 0.5 - 0.014), 0.0, z * (d * 0.5 - 0.014)), v(0.038, 0.094, 0.038), 0.01, steel); } }
            });
            s.slab(Matte, v(0.0, 0.035, -d * 0.3), v(w * 0.94, 0.07, d * 0.3), 0.006, black);
            s.slab(Matte, v(0.0, 0.012, d * 0.36), v(w * 0.9, 0.024, 0.05), 0.004, black);
        }
        "longloop" => {
            s.with(at(v(0.0, 0.05 + d * 0.4 * 0.19f32.sin(), 0.08)) * turn(Vec3::X, 0.19), |s| { s.slab(Satin, Vec3::ZERO, v(w, 0.05, d - 0.16), 0.008, c * 0.5); });
            s.slab(Matte, v(0.0, 0.03, -0.02), v(w * 0.94, 0.06, d * 0.5), 0.004, black);
            // A board behind with the two big reels on it.
            s.slab(Wood, v(0.0, h * 0.5 + 0.02, -d * 0.5 + 0.06), v(w, h - 0.04, 0.05), 0.008, hex(0x5b3a26) * 1.2);
            let z = -d * 0.5 + 0.093;
            s.tube(Satin, &[v(-0.105, h - 0.31, z + 0.004), v(-0.06, 0.13, z + 0.004), v(0.06, 0.13, z + 0.004), v(0.105, h - 0.31, z + 0.004)], |_| 0.002, 6, hex(0x3a2418));
        }
        "tape" => cassette(s, c),
        "tape_case" => {
            s.slab(Wood, v(0.0, h * 0.5, -0.004), v(w, h, d - 0.008), 0.006, c * 1.2);
            for row in 0..5 {
                for col in 0..3 {
                    let p = v((col as f32 - 1.0) * 0.114, 0.026 + row as f32 * 0.046, d * 0.5 - 0.004);
                    s.slab(Matte, p + Vec3::Z * -0.003, v(0.108, 0.04, 0.004), 0.0, hex(0x070605));
                    // Two in each, their labels out.
                    for k in 0..2 {
                        let n = row * 6 + col * 2 + k;
                        if hash(n, 4) < 0.14 { continue }
                        let tone = [0xd8453a, 0xf0a63a, 0x2f8f8a, 0xe9dfc8, 0x5a6bff, 0xd88a92, 0x24262c][(hash(n, 8) * 6.99) as usize];
                        s.slab(Satin, p + v(0.0, -0.0095 + k as f32 * 0.0185, 0.001), v(0.1, 0.0155, 0.01), 0.0015, hex(0x1a1b20));
                        s.slab(Matte, p + v(-0.012, -0.0095 + k as f32 * 0.0185, 0.0065), v(0.066, 0.01, 0.001), 0.0, hex(tone));
                    }
                }
            }
        }
        _ => return false,
    }
    true
}

/// The amplifier itself on top of its cabinet.
#[allow(clippy::too_many_arguments)]
fn head(s: &mut Shape, w: f32, h: f32, d: f32, y: f32, c: Vec3, metal: Vec3, plate: Vec3) {
    let front = d * 0.5;
    s.slab(Matte, v(0.0, (y + h) * 0.5, 0.0), v(w, h - y, d), 0.016, c);
    s.slab(Metal, v(0.0, h - 0.1 - 1.7 * DECK_CELL, front + 0.012), v(w - 0.05, 3.4 * DECK_CELL + 0.012, 0.024), 0.003, plate);
    s.slab(Matte, v(0.0, h - 0.052, front + 0.002), v(w - 0.06, 0.07, 0.006), 0.002, hex(0x050506));
    for x in [-1.0, 1.0] {
        for y in [y + 0.016, h - 0.016] { s.slab(Metal, v(x * (w * 0.5 - 0.013), y, front - 0.012), v(0.036, 0.036, 0.036), 0.012, metal); }
    }
    grip(s, h);
}

/// A guitar on a stand; its pads are where the strings are struck.
fn axe(s: &mut Shape, item: &Item, c: Vec3) {
    let bass = item.key == "bassguitar";
    let (black, steel) = (hex(BLACK), hex(STEEL));
    let tall = item.size[1];
    // The stand.
    for x in [-0.17, 0.17] {
        s.stick(Metal, v(x, 0.01, 0.17), v(x * 0.35, 0.46, -0.05), 0.009, black);
        s.stick(Metal, v(x * 0.62, 0.15, 0.1), v(x * 0.62, 0.15, 0.16), 0.008, black);
    }
    s.stick(Metal, v(0.0, 0.01, -0.2), v(0.0, 0.6, -0.04), 0.009, black);
    s.with(at(v(0.0, 0.4, 0.05)) * turn(Vec3::X, -0.22), |s| {
        let mut round = |x: f32, y: f32, r: f32, z: f32, thick: f32, tone: Vec3, f: Finish| {
            s.with(at(v(x, y, z)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(f, Vec3::ZERO, &[(0.0, 0.0), (r - 0.006, 0.0), (r, 0.006), (r, thick - 0.006), (r - 0.006, thick), (0.0, thick)], 48, 0.0, tone); });
        };
        for (x, y, r) in [(-0.055, -0.1, 0.17), (0.055, -0.1, 0.17), (-0.05, 0.06, 0.13), (0.05, 0.06, 0.13), (-0.1, 0.15, 0.07), (0.1, 0.12, 0.066), (0.0, -0.02, 0.17)] {
            round(x, y, r, -0.03, 0.045, c * 1.1, Gloss);
        }
        // Neck and head.
        let long = tall - 0.52;
        s.slab(Wood, v(0.0, 0.2 + long * 0.5, 0.012), v(if bass { 0.05 } else { 0.046 }, long, 0.026), 0.008, hex(0x8a5a34));
        s.slab(Wood, v(0.0, 0.2 + long * 0.5, 0.027), v(if bass { 0.05 } else { 0.046 }, long, 0.006), 0.001, hex(0x2a1710));
        for k in 0..18 {
            let y = 0.2 + long * (1.0 - 0.945f32.powi(k + 1)) * 1.4;
            let y = 0.2 + long - (y - 0.2);
            if y < 0.22 { break }
            s.slab(Metal, v(0.0, y, 0.0305), v(0.046, 0.0022, 0.002), 0.0, steel);
            if [2, 4, 6, 8].contains(&k) { s.slab(Gloss, v(0.0, y - 0.012, 0.0302), v(0.008, 0.008, 0.001), 0.003, hex(0xf2eee2)); }
        }
        let top = 0.2 + long;
        s.with(at(v(0.01, top + 0.07, 0.01)) * turn(Vec3::Z, -0.08), |s| { s.slab(Gloss, Vec3::ZERO, v(0.085, 0.17, 0.018), 0.008, c * 1.1); });
        let n = if bass { 4 } else { 6 };
        for k in 0..n {
            let t = k as f32 / (n - 1) as f32;
            s.rod(Metal, v(-0.042, top + 0.012 + t * 0.12, 0.018), 0.005, 0.01, steel);
            s.ball(Metal, v(-0.058, top + 0.02 + t * 0.12, 0.012), v(0.022, 0.012, 0.008), steel);
            let x = (t - 0.5) * 0.034;
            s.stick(Metal, v(x, 0.205, 0.034), v(x, top + 0.02, 0.033), if bass { 0.0013 } else { 0.0007 }, hex(0xd8dbe0));
        }
    });
}

fn console(s: &mut Shape, item: &Item, c: Vec3) {
    let [w, h, d] = item.size;
    let (black, steel) = (hex(BLACK), hex(STEEL));
    s.with(at(v(0.0, 0.86, 0.02)) * turn(Vec3::X, 0.17), |s| {
        s.slab(Metal, v(0.0, -0.05, 0.0), v(w - 0.09, 0.09, d - 0.16), 0.006, hex(0x2b2e36));
        // A soft rail to lean the arms on.
        s.slab(Cloth, v(0.0, -0.026, d * 0.5 - 0.05), v(w - 0.09, 0.062, 0.085), 0.028, hex(0x14110f));
        // The line of light over the channels.
        s.slab(Metal, v(0.0, 0.026, -d * 0.5 + 0.075), v(w - 0.09, 0.06, 0.028), 0.006, hex(0x1b1d22));
        s.slab(Glow, v(0.0, 0.044, -d * 0.5 + 0.0905), v(w - 0.14, 0.004, 0.002), 0.0, hex(0xffb066) * 0.8);
    });
    for x in [-1.0, 1.0] {
        let x = x * (w * 0.5 - 0.024);
        s.with(at(v(x, 0.84, 0.02)) * turn(Vec3::X, 0.17), |s| { s.slab(Wood, Vec3::ZERO, v(0.042, 0.19, d - 0.04), 0.012, c * 1.3); });
        s.slab(Wood, v(x * 0.94, 0.38, -0.03), v(0.036, 0.76, d * 0.62), 0.008, c * 1.1);
        s.slab(Metal, v(x * 0.94, 0.014, 0.0), v(0.06, 0.028, d * 0.94), 0.01, black);
    }
    s.slab(Matte, v(0.0, 0.52, -d * 0.24), v(w * 0.86, 0.4, 0.018), 0.003, hex(0x101114));
    s.stick(Metal, v(-w * 0.42, 0.16, 0.08), v(w * 0.42, 0.16, 0.08), 0.014, steel * 0.6);
    let _ = h;
}

fn cassette(s: &mut Shape, c: Vec3) {
    // Lying down: across is x, the side with the tape in it faces +z.
    s.slab(Gloss, v(0.0, 0.0055, 0.0), v(0.104, 0.0105, 0.066), 0.003, hex(0x1b1c22));
    s.slab(Gloss, v(0.0, 0.0062, 0.0275), v(0.07, 0.0118, 0.012), 0.002, hex(0x1b1c22));
    s.slab(Matte, v(0.0, 0.0111, -0.004), v(0.094, 0.0012, 0.044), 0.002, c);
    s.slab(Gloss, v(0.0, 0.0117, 0.0075), v(0.056, 0.0012, 0.014), 0.003, hex(0x08080a));
    for x in [-0.021, 0.021] {
        s.lathe(Satin, v(x, 0.0122, 0.0075), &[(0.0065, 0.0), (0.0065, 0.0006), (0.0042, 0.0006)], 18, 0.0, hex(0xe9e6de));
    }
    for (x, z) in [(-0.047, -0.028), (0.047, -0.028), (-0.047, 0.028), (0.047, 0.028)] {
        s.lathe(Metal, v(x, 0.0107, z), &[(0.0022, 0.0), (0.0, 0.0005)], 8, 0.0, hex(STEEL));
    }
}

/// The big reels, and the horn in its cabinet.
pub fn turning(item: &Item) -> Vec<(Shape, Transform, f32)> {
    let [_, h, d] = item.size;
    match item.key {
        "longloop" => [-0.105f32, 0.105].into_iter().map(|x| {
            let mut s = Shape::default();
            s.with(turn(Vec3::X, FRAC_PI_2), |s| {
                s.lathe(Satin, Vec3::ZERO, &[(0.0, 0.0), (0.066, 0.0), (0.066, 0.008), (0.0, 0.008)], 40, 0.0, hex(0x3a2418));
                s.lathe(Metal, Vec3::ZERO, &[(0.098, 0.009), (0.098, 0.011), (0.09, 0.011), (0.09, 0.009)], 44, 0.0, hex(STEEL));
                s.lathe(Metal, Vec3::ZERO, &[(0.024, 0.008), (0.022, 0.018), (0.0, 0.018)], 20, 0.0, hex(STEEL));
            });
            for k in 0..3 { s.with(turn(Vec3::Z, k as f32 / 3.0 * TAU), |s| { s.slab(Metal, v(0.0, 0.058, 0.01), v(0.024, 0.074, 0.002), 0.0, hex(STEEL)); }); }
            (s, at(v(x, h - 0.13, -d * 0.5 + 0.088)), -0.7)
        }).collect(),
        "amp_spin" => {
            let mut s = Shape::default();
            for a in [0.0, PI] { s.with(turn(Vec3::Y, a), |s| { s.with(turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Satin, v(0.0, 0.02, 0.0), &[(0.02, 0.0), (0.03, 0.08), (0.075, 0.16)], 20, 0.0, hex(0xc9a25a)); }); }); }
            vec![(s, at(v(0.0, 0.72, 0.03)), 5.0)]
        }
        _ => vec![],
    }
}
