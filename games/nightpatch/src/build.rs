//! What each thing in the catalogue looks like, made of soft boxes, turned pieces and tubes.
//! The front is +Z. Floor things stand on their origin, ceiling things hang from it, wall
//! things have it in their middle.

use crate::{
    ink::{hash, hex},
    more,
    shape::*,
    loud,
    things::{CELL, DECK_CELL, Item, ROW, UNIT, UNIT_WIDE, What},
};
use bevy::prelude::*;
use oz_rack::face::ROWS;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const BLACK: u32 = 0x131418;
pub const STEEL: u32 = 0xaab0b8;
pub const BRASS: u32 = 0xc9a25a;

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn turn(axis: Vec3, a: f32) -> Transform {
    Transform::from_rotation(Quat::from_axis_angle(axis, a))
}
pub fn at(p: Vec3) -> Transform {
    Transform::from_translation(p)
}

/// Where a module hangs in a rack: the middle of its panel, facing +Z. `x` is in half cells.
pub fn in_rack(rack: &Item, row: u8, x: f32, wide: f32) -> Transform {
    let What::Rack { rows, cells, foot, lean } = rack.what else { return Transform::IDENTITY };
    let up = (rows.saturating_sub(row + 1) as f32 + 0.5) * ROW + 0.03;
    lean_of(foot, lean, rack.size[2]) * at(v((x * 0.5 + wide * 0.5 - cells as f32 * 0.5) * CELL, up, 0.0))
}

/// Where a unit hangs in a wide rack: the middle of its front, `row` units from the top.
pub fn in_bay(bay: &Item, row: u8, high: u8) -> Transform {
    let What::Bay { units, foot, lean } = bay.what else { return Transform::IDENTITY };
    lean_of(foot, lean, bay.size[2]) * at(v(0.0, (units as f32 - row as f32 - high as f32 * 0.5) * UNIT + 0.035, 0.004))
}

fn lean_of(foot: f32, lean: f32, depth: f32) -> Transform {
    at(v(0.0, foot, depth * 0.5 - 0.05)) * turn(Vec3::X, -lean)
}

/// Where a thing's own panel is: its middle, facing +Z of this place.
pub fn panel_of(item: &Item, w: f32, h: f32) -> Transform {
    let flat = turn(Vec3::X, -FRAC_PI_2);
    let [_, high, deep] = item.size;
    let _ = w;
    if let Some(p) = loud::panel(item, h) {
        return p;
    }
    match item.key {
        // Round the back, where cables belong.
        "monitor" | "tower" | "subwoofer" => at(v(0.0, (h * 0.5 * DECK_CELL + 0.05).min(high * 0.6), -deep * 0.5 - 0.002)) * turn(Vec3::Y, PI),
        "amp" => at(v(0.0, high - h * DECK_CELL * 0.5 - 0.03, deep * 0.5 + 0.004)),
        "piano" => at(v(0.0, 0.745, deep * 0.5 - h * DECK_CELL * 0.5 + 0.03)) * flat,
        "marimba" => at(v(0.0, 0.83, 0.04)) * flat,
        "drumkit" => at(v(-0.72, 0.78, 0.45)) * turn(Vec3::Y, PI) * turn(Vec3::X, -1.1),
        "chimes" => at(v(0.0, -0.05, 0.055)),
        "wallbox" => at(v(0.0, 0.0, 0.034)),
        "tv" => at(v(0.5, 0.25, deep * 0.5 + 0.006)),
        "wallscreen" => at(v(item.size[0] * 0.5 - 0.22, -high * 0.5 + 0.1, 0.058)),
        "oldtv" => at(v(0.215, 0.31, 0.218)),
        "spot" => at(v(0.0, -0.13, 0.067)),
        "laser" => at(v(0.0, 0.13, -0.102)) * turn(Vec3::Y, PI),
        "tubes" => at(v(0.0, 0.11, 0.13)) * turn(Vec3::X, -0.5),
        "organ" => at(v(0.0, 0.745, 0.05)) * turn(Vec3::X, -FRAC_PI_2 + 0.04),
        "radio" => at(v(0.062, high * 0.5, deep * 0.5 + 0.005)),
        "bowls" => at(v(0.0, 0.057, 0.0)) * flat,
        "keys" | "stage" | "poly" | "strings" => at(v(0.0, 0.082, 0.0)) * turn(Vec3::X, -FRAC_PI_2 + 0.03),
        // The rest lean toward you.
        _ => at(v(0.0, high * 0.5 + h * DECK_CELL * 0.5 * 0.19_f32.sin() + 0.028, 0.0)) * turn(Vec3::X, -FRAC_PI_2 + 0.19),
    }
}

/// Drums you can hit besides the pads: number, middle, radius. They face up and at the drummer.
pub const DRUMKIT: [(u8, Vec3, f32); 8] = [
    (0, Vec3::new(0.0, 0.32, -0.05), 0.29),
    (1, Vec3::new(-0.34, 0.66, 0.28), 0.18),
    (2, Vec3::new(-0.62, 0.92, 0.12), 0.18),
    (3, Vec3::new(-0.62, 0.99, 0.12), 0.17),
    (4, Vec3::new(0.42, 0.56, 0.3), 0.21),
    (5, Vec3::new(-0.14, 0.88, -0.02), 0.15),
    (6, Vec3::new(-0.5, 1.22, -0.36), 0.24),
    (7, Vec3::new(0.52, 1.12, -0.3), 0.25),
];

/// Where its light comes from.
pub fn lamp_at(item: &Item) -> Vec3 {
    match item.key {
        "lamp_floor" => v(0.0, 1.52, 0.0),
        "lamp_desk" => v(0.0, 0.36, 0.12),
        "lamp_paper" => v(0.0, -0.5, 0.0),
        "lamp_pendant" => v(0.0, -0.82, 0.0),
        "lamp_tube" => v(0.12, 0.8, 0.12),
        "disco" => v(0.0, -0.55, 0.0),
        "lamp_arc" => v(0.4, 1.4, 0.0),
        "lamp_tree" => v(0.0, 1.2, 0.0),
        "lamp_mushroom" => v(0.0, 0.42, 0.0),
        "lanterns" => v(0.0, -0.5, 0.0),
        "lamp_star" => v(0.0, 0.35, 0.0),
        "vending" => v(0.0, 1.2, 0.7),
        "popcorn" => v(0.0, 1.2, 0.0),
        "fireplace" => v(0.0, 0.4, 0.35),
        "fishtank" => v(0.0, 0.4, 0.3),
        _ if item.on == crate::things::On::Wall => v(0.0, 0.0, 0.22),
        _ => v(0.0, item.size[1] * 0.6, 0.12),
    }
}

pub fn legs(s: &mut Shape, w: f32, d: f32, h: f32, r: f32, splay: f32, finish: Finish, color: Vec3) {
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        s.stick(finish, v(x * (w * 0.5 + splay), 0.0, z * (d * 0.5 + splay)), v(x * w * 0.5, h, z * d * 0.5), r, color);
    }
}

pub fn pot(s: &mut Shape, r: f32, h: f32, color: Vec3) {
    s.lathe(Satin, Vec3::ZERO, &[(0.0, 0.0), (r * 0.72, 0.0), (r * 0.8, 0.01), (r, h * 0.92), (r, h), (r * 0.9, h), (r * 0.88, h * 0.86)], 28, 0.0, color);
    s.lathe(Matte, Vec3::ZERO, &[(r * 0.89, h * 0.87), (0.0, h * 0.89)], 20, 0.0, hex(0x2a1c14));
}

/// A bent glass tube with light in it, on little stand-offs.
pub fn neon(s: &mut Shape, points: &[Vec3], r: f32, glow: Vec3) {
    s.tube(Glow, points, |_| r, 8, glow);
    for p in points.iter().step_by((points.len() / 4).max(1)) {
        s.stick(Metal, v(p.x, p.y, 0.0), *p, 0.004, hex(STEEL));
    }
}

pub fn arc(mid: Vec3, r: f32, from: f32, to: f32, n: usize) -> Vec<Vec3> {
    (0..=n).map(|k| { let a = from + (to - from) * k as f32 / n as f32; mid + v(a.cos() * r, a.sin() * r, 0.0) }).collect()
}

/// `c` the thing's colour, `g` the colour it shines.
pub fn build(item: &Item, c: Vec3, g: Vec3) -> Shape {
    let mut out = Shape::default();
    let s = &mut out;
    let [w, h, d] = item.size;
    let black = hex(BLACK);
    let steel = hex(STEEL);
    let brass = hex(BRASS);
    if more::build(s, item, c, g) || loud::build(s, item, c) {
        return out;
    }
    match (item.key, item.what) {
        (_, What::Bay { units, foot, lean }) => {
            let high = units as f32 * UNIT + 0.07;
            let deep = d - 0.1;
            let road = item.key == "bay_road";
            let finish = if road { Satin } else { Wood };
            s.with(lean_of(foot, lean, d), |s| {
                for x in [-1.0, 1.0] {
                    s.slab(finish, v(x * (UNIT_WIDE * 0.5 + 0.026), high * 0.5, -deep * 0.5 + 0.02), v(0.034, high + 0.02, deep + 0.02), 0.006, c * 1.15 + 0.004);
                    // The rail everything is screwed to, and its holes.
                    s.slab(Metal, v(x * (UNIT_WIDE * 0.5 - 0.011), high * 0.5, -0.008), v(0.022, high - 0.05, 0.012), 0.001, hex(0x2a2c31));
                    for k in 0..units as usize * 3 {
                        let y = 0.035 + (k as f32 + 0.5) * UNIT / 3.0;
                        s.slab(Matte, v(x * (UNIT_WIDE * 0.5 - 0.011), y, -0.0015), v(0.007, 0.007, 0.0012), 0.0, hex(0x030304));
                    }
                }
                for y in [0.016, high - 0.016] {
                    s.slab(finish, v(0.0, y, -deep * 0.5 + 0.018), v(UNIT_WIDE + 0.04, 0.032, deep + 0.012), 0.005, c * 1.15 + 0.004);
                }
                // (Open at the back: that is where the plugs are.)
                for y in [0.05, high - 0.05] { s.slab(Metal, v(0.0, y, -deep + 0.035), v(UNIT_WIDE, 0.03, 0.012), 0.001, hex(0x2a2c31)); }
                // (A warm line at the very top, so the gear is seen in the dark.)
                s.slab(Glow, v(0.0, high - 0.034, 0.006), v(UNIT_WIDE * 0.96, 0.003, 0.003), 0.0, hex(0xffa860) * 0.6);
                if road {
                    for x in [-1.0, 1.0] { for y in [0.02, high - 0.02] { for z in [0.01, -deep + 0.04] {
                        s.ball(Metal, v(x * (UNIT_WIDE * 0.5 + 0.036), y, z), v(0.05, 0.05, 0.05), steel);
                    } } }
                    for x in [-1.0, 1.0] {
                        s.slab(Metal, v(x * (UNIT_WIDE * 0.5 + 0.044), high * 0.6, -deep * 0.5), v(0.008, 0.09, 0.17), 0.003, steel * 0.7);
                        s.tube(Satin, &[v(x * 0.408, high * 0.6 - 0.02, -deep * 0.5 - 0.055), v(x * 0.424, high * 0.6 - 0.02, -deep * 0.5 - 0.05), v(x * 0.424, high * 0.6 - 0.02, -deep * 0.5 + 0.05), v(x * 0.408, high * 0.6 - 0.02, -deep * 0.5 + 0.055)], |_| 0.008, 7, black);
                    }
                }
            });
            if foot > 0.3 {
                for x in [-1.0, 1.0] {
                    s.slab(Wood, v(x * (UNIT_WIDE * 0.5 + 0.026), foot * 0.5 + 0.02, -0.02), v(0.034, foot + 0.06, d * 0.84), 0.006, c * 1.15);
                }
                s.slab(Wood, v(0.0, foot * 0.55, -d * 0.3), v(UNIT_WIDE, foot * 0.7, 0.02), 0.003, c * 0.7);
            } else if foot > 0.1 {
                for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let p = v(x * (w * 0.5 - 0.06), 0.045, z * (d * 0.5 - 0.09));
                    s.ball(Satin, p, v(0.03, 0.09, 0.09), black);
                    s.slab(Metal, p + Vec3::Y * 0.045, v(0.05, 0.05, 0.06), 0.006, steel * 0.6);
                }
            } else {
                s.slab(Wood, v(0.0, foot * 0.5, d * 0.5 - 0.17), v(UNIT_WIDE * 0.96, foot + 0.02, 0.22), 0.004, c * 0.8);
            }
        }
        (_, What::Rack { rows, cells, foot, lean }) => {
            let high = rows as f32 * ROW + 0.06;
            let wide = cells as f32 * CELL;
            let back = (d - 0.12).clamp(0.12, 0.3);
            s.with(lean_of(foot, lean, d), |s| {
                // Cheeks, top and bottom, and a dark box behind.
                for x in [-1.0, 1.0] {
                    s.slab(Wood, v(x * (wide * 0.5 + 0.016), high * 0.5, -back * 0.5 + 0.025), v(0.03, high + 0.03, back + 0.05), 0.006, c * 1.2);
                }
                for y in [0.0, high] {
                    s.slab(Wood, v(0.0, y, -back * 0.5 + 0.02), v(wide + 0.06, 0.024, back + 0.04), 0.005, c * 1.2);
                }
                s.slab(Matte, v(0.0, high * 0.5, -back), v(wide, high, 0.014), 0.0, hex(0x0a0a0c));
                for r in 0..rows {
                    let y = r as f32 * ROW + 0.03;
                    for y in [y - 0.004, y + ROW + 0.004] {
                        s.slab(Metal, v(0.0, y, -0.012), v(wide, 0.012, 0.02), 0.002, steel * 0.8);
                    }
                    // A line of light under each row to see the knobs by.
                    s.slab(Glow, v(0.0, y - 0.004, -0.0005), v(wide * 0.98, 0.0022, 0.002), 0.0, hex(0xffa860) * 0.22);
                }
            });
            if foot > 0.3 {
                let x = wide * 0.5 - 0.12;
                for x in [-x, x] {
                    s.stick(Metal, v(x, 0.0, d * 0.5 - 0.04), v(x, foot + 0.01, d * 0.5 - 0.1), 0.016, black);
                    s.stick(Metal, v(x, 0.0, -d * 0.5), v(x, foot + 0.01, -d * 0.5 + 0.14), 0.016, black);
                    s.stick(Metal, v(x, foot * 0.35, d * 0.5 - 0.06), v(x, foot * 0.35, -d * 0.5 + 0.05), 0.01, black);
                }
                s.stick(Metal, v(-x, foot * 0.35, 0.0), v(x, foot * 0.35, 0.0), 0.01, black);
            } else if foot > 0.1 {
                s.slab(Wood, v(0.0, foot * 0.5, 0.0), v(wide * 0.94, foot, d * 0.7), 0.006, c * 0.6);
            } else {
                s.slab(Wood, v(0.0, foot * 0.5, d * 0.5 - 0.16), v(wide * 0.96, foot + 0.02, 0.2), 0.004, c * 0.8);
            }
        }
        ("desk_mid" | "desk_big" | "desk_corner", _) => {
            s.slab(Wood, v(0.0, h - 0.02, 0.0), v(w, 0.04, d), 0.008, c * 1.25);
            for x in [-1.0, 1.0] {
                let x = x * (w * 0.5 - 0.1);
                s.slab(Metal, v(x, 0.02, 0.0), v(0.06, 0.03, d * 0.9), 0.008, black);
                s.slab(Metal, v(x, h * 0.5, -0.05), v(0.06, h - 0.06, 0.09), 0.01, black);
                s.slab(Metal, v(x, h - 0.055, 0.0), v(0.05, 0.03, d * 0.85), 0.006, black);
            }
            s.slab(Matte, v(0.0, h - 0.2, -d * 0.42), v(w - 0.3, 0.26, 0.016), 0.004, c * 0.6);
            if item.key == "desk_big" {
                // A shelf at the back for loudspeakers, and light under it.
                s.slab(Wood, v(0.0, h + 0.13, -d * 0.36), v(w * 0.98, 0.026, d * 0.26), 0.006, c * 1.25);
                for x in [-0.46, -0.16, 0.16, 0.46] {
                    s.slab(Wood, v(x * w, h + 0.06, -d * 0.36), v(0.022, 0.12, d * 0.24), 0.004, c);
                }
                s.slab(Glow, v(0.0, h + 0.114, -d * 0.24), v(w * 0.92, 0.005, 0.008), 0.0, hex(0xffa860) * 0.5);
            }
        }
        ("stand_keys", _) => {
            for (a, b) in [(-1.0, 1.0), (1.0, -1.0)] {
                s.stick(Metal, v(a * 0.44, 0.03, 0.0), v(b * 0.44, h - 0.03, 0.0), 0.017, c * 0.7 + 0.01);
            }
            for (y, l) in [(0.02, 0.44), (h - 0.02, 0.4)] {
                for x in [-0.46, 0.46] {
                    s.slab(Satin, v(x, y, 0.0), v(0.04, 0.034, l), 0.012, black);
                }
            }
            s.rod(Metal, v(0.0, h * 0.5 - 0.03, 0.0), 0.03, 0.06, steel);
        }
        ("table_low", _) => {
            s.slab(Wood, v(0.0, h - 0.02, 0.0), v(w, 0.04, d), 0.016, c * 1.3);
            s.slab(Wood, v(0.0, h * 0.42, 0.0), v(w * 0.8, 0.02, d * 0.7), 0.008, c);
            legs(s, w * 0.78, d * 0.66, h - 0.03, 0.018, 0.05, Wood, c);
        }
        ("table_round", _) => {
            s.lathe(Satin, v(0.0, h - 0.03, 0.0), &[(0.0, 0.0), (0.23, 0.0), (0.25, 0.012), (0.25, 0.03), (0.0, 0.03)], 40, 0.0, c);
            s.lathe(Metal, Vec3::ZERO, &[(0.0, 0.0), (0.16, 0.0), (0.16, 0.012), (0.03, 0.03), (0.016, 0.06), (0.016, h - 0.03)], 28, 0.0, brass);
        }
        ("shelf_tall" | "shelf_records", _) => {
            let tall = item.key == "shelf_tall";
            let (rows, cols) = if tall { (5, 1) } else { (2, 3) };
            for x in 0..=cols {
                s.slab(Wood, v((x as f32 / cols as f32 - 0.5) * (w - 0.03), h * 0.5, 0.0), v(0.026, h, d), 0.004, c * 1.15);
            }
            for y in 0..=rows {
                s.slab(Wood, v(0.0, 0.014 + (h - 0.028) * y as f32 / rows as f32, 0.0), v(w, 0.026, d), 0.004, c * 1.15);
            }
            s.slab(Wood, v(0.0, h * 0.5, -d * 0.5 + 0.006), v(w - 0.02, h - 0.02, 0.01), 0.0, c * 0.6);
            for row in 0..rows {
                for col in 0..cols {
                    let (cw, ch) = ((w - 0.06) / cols as f32, (h - 0.05) / rows as f32);
                    let x0 = -w * 0.5 + 0.04 + col as f32 * (w - 0.03) / cols as f32;
                    let y0 = 0.028 + row as f32 * (h - 0.028) / rows as f32;
                    let mut x = x0;
                    let mut k = row * 37 + col * 91;
                    while x < x0 + cw - 0.05 {
                        k += 1;
                        let r = hash(k, 5);
                        let (t, high) = if tall { (0.018 + r * 0.03, ch * (0.55 + 0.3 * hash(k, 6))) } else { (0.006 + r * 0.006, ch * 0.84) };
                        if hash(k / 7, 9) < 0.18 && tall {
                            x += 0.06;
                            continue;
                        }
                        let col = [0x8a3b2e, 0x2e4f6e, 0xd8c9a4, 0x3c5a3c, 0x6d4a7a, 0xc98a34, 0x24262c, 0xb6b2a6][(hash(k, 7) * 7.99) as usize];
                        s.slab(Matte, v(x + t * 0.5, y0 + high * 0.5, 0.02 + (hash(k, 8) - 0.5) * 0.02), v(t * 0.94, high, if tall { 0.2 } else { 0.31 }), 0.002, hex(col));
                        x += t + 0.0015;
                    }
                }
            }
        }
        ("stand_speaker", _) => {
            s.slab(Metal, v(0.0, 0.012, 0.0), v(w, 0.024, d), 0.008, c);
            s.rod(Metal, v(0.0, 0.02, 0.0), 0.035, h - 0.03, c * 1.3 + 0.01);
            s.slab(Metal, v(0.0, h - 0.01, 0.0), v(0.26, 0.02, 0.26), 0.008, c);
        }
        ("crate", _) => {
            for y in [0.07, 0.2, 0.33] {
                for (p, size) in [(v(0.0, y, d * 0.5 - 0.01), v(w, 0.09, 0.016)), (v(0.0, y, -d * 0.5 + 0.01), v(w, 0.09, 0.016)), (v(w * 0.5 - 0.01, y, 0.0), v(0.016, 0.09, d)), (v(-w * 0.5 + 0.01, y, 0.0), v(0.016, 0.09, d))] {
                    s.slab(Wood, p, size, 0.003, c * (1.0 + hash((y * 99.0) as i32, 3) * 0.3));
                }
            }
            s.slab(Wood, v(0.0, h - 0.012, 0.0), v(w, 0.02, d), 0.003, c * 1.2);
        }
        ("chair", _) => {
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU + 0.3;
                let p = v(a.cos() * 0.28, 0.05, a.sin() * 0.28);
                s.stick(Metal, v(0.0, 0.1, 0.0), p, 0.014, black);
                s.ball(Satin, p.with_y(0.026), v(0.05, 0.05, 0.05), black);
            }
            s.rod(Metal, v(0.0, 0.09, 0.0), 0.024, 0.33, steel);
            s.slab(Cloth, v(0.0, 0.45, 0.0), v(0.5, 0.08, 0.5), 0.035, c);
            s.stick(Metal, v(0.0, 0.42, -0.2), v(0.0, 0.72, -0.27), 0.018, black);
            s.with(at(v(0.0, 0.83, -0.24)) * turn(Vec3::X, -0.12), |s| {
                s.slab(Cloth, Vec3::ZERO, v(0.44, 0.52, 0.07), 0.034, c);
                s.slab(Satin, v(0.0, 0.0, -0.036), v(0.36, 0.42, 0.02), 0.01, black);
            });
            for x in [-0.28, 0.28] {
                s.slab(Satin, v(x, 0.66, -0.02), v(0.055, 0.03, 0.26), 0.012, black);
                s.stick(Metal, v(x * 0.85, 0.42, -0.03), v(x, 0.65, -0.03), 0.012, black);
            }
        }
        ("stool", _) => {
            s.lathe(Cloth, v(0.0, h - 0.07, 0.0), &[(0.0, 0.0), (0.17, 0.0), (0.185, 0.025), (0.17, 0.06), (0.0, 0.07)], 30, 0.0, c);
            for k in 0..4 {
                let a = k as f32 / 4.0 * TAU + 0.78;
                s.stick(Metal, v(a.cos() * 0.18, 0.0, a.sin() * 0.18), v(a.cos() * 0.1, h - 0.06, a.sin() * 0.1), 0.012, steel);
            }
            s.tube(Metal, &arc(Vec3::ZERO, 0.155, 0.0, TAU, 24).into_iter().map(|p| v(p.x, 0.16, p.y)).collect::<Vec<_>>(), |_| 0.008, 8, steel);
        }
        ("bench", _) => {
            s.slab(Cloth, v(0.0, h - 0.045, 0.0), v(w, 0.08, d), 0.03, c);
            s.slab(Satin, v(0.0, h - 0.1, 0.0), v(w * 0.96, 0.04, d * 0.92), 0.004, black);
            legs(s, w * 0.86, d * 0.72, h - 0.1, 0.018, 0.0, Satin, black);
        }
        ("sofa" | "armchair", _) => {
            let arms = 0.17;
            s.slab(Cloth, v(0.0, 0.2, 0.0), v(w - 0.02, 0.2, d - 0.06), 0.04, c * 0.85);
            let n = if w > 1.5 { 2 } else { 1 };
            let each = (w - arms * 2.0) / n as f32;
            for k in 0..n {
                let x = (k as f32 - (n - 1) as f32 * 0.5) * each;
                s.slab(Cloth, v(x, 0.35, 0.07), v(each - 0.012, 0.16, d - 0.26), 0.06, c);
                s.with(at(v(x, 0.6, -d * 0.5 + 0.24)) * turn(Vec3::X, -0.2), |s| { s.slab(Cloth, Vec3::ZERO, v(each - 0.02, 0.42, 0.17), 0.075, c * 1.04); });
            }
            s.slab(Cloth, v(0.0, 0.46, -d * 0.5 + 0.09), v(w - 0.04, 0.6, 0.16), 0.06, c * 0.9);
            for x in [-1.0, 1.0] {
                s.slab(Cloth, v(x * (w * 0.5 - arms * 0.5), 0.36, 0.0), v(arms, 0.46, d - 0.04), 0.06, c * 0.94);
            }
            legs(s, w - 0.24, d - 0.24, 0.12, 0.02, 0.015, Wood, hex(0x5b3a26));
            if n == 2 {
                s.with(at(v(-0.6, 0.53, 0.02)) * Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.35, -0.5, 0.1)), |s| { s.slab(Cloth, Vec3::ZERO, v(0.42, 0.4, 0.13), 0.062, hex(0xd9a02f)); });
                s.with(at(v(0.66, 0.53, 0.0)) * Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, -0.3, -0.45, -0.12)), |s| { s.slab(Cloth, Vec3::ZERO, v(0.38, 0.36, 0.12), 0.058, hex(0xe9dfc8)); });
            }
        }
        ("beanbag", _) => {
            s.lathe(Cloth, Vec3::ZERO, &[(0.0, 0.0), (0.36, 0.0), (0.46, 0.08), (0.475, 0.18), (0.42, 0.3), (0.3, 0.37), (0.12, 0.35), (0.0, 0.33)], 30, 0.0, c);
            s.with(at(v(0.0, 0.34, -0.22)) * turn(Vec3::X, -0.4), |s| { s.ball(Cloth, Vec3::ZERO, v(0.66, 0.56, 0.4), c * 1.05); });
        }
        ("rug_round", _) => {
            for (k, r) in [1.2, 1.12, 0.92, 0.84, 0.6, 0.5, 0.26].into_iter().enumerate() {
                let tone = if k % 2 == 0 { c } else { hex(0xe9dfc8) * 0.8 };
                s.lathe(Cloth, v(0.0, k as f32 * 0.0012, 0.0), &[(r, 0.0), (r - 0.008, 0.009), (0.0, 0.009)], 56, 0.0, tone);
            }
        }
        ("rug_long" | "rug_plain", _) => {
            s.slab(Cloth, v(0.0, 0.006, 0.0), v(w, 0.012, d), 0.004, c);
            if item.key == "rug_long" {
                for k in -4..=4i32 {
                    let x = k as f32 * w / 9.4;
                    let tone = [0xe9dfc8, 0x26366b, 0xd9a02f][(k.unsigned_abs() % 3) as usize];
                    s.slab(Cloth, v(x, 0.0125, 0.0), v(if k % 2 == 0 { 0.09 } else { 0.03 }, 0.004, d * 0.98), 0.001, hex(tone) * 0.8);
                    for z in -3..=3 {
                        s.with(at(v(x + w / 19.0, 0.0125, z as f32 * d / 7.4)) * turn(Vec3::Y, 0.785), |s| { s.slab(Cloth, Vec3::ZERO, v(0.09, 0.004, 0.09), 0.001, hex(0xe9dfc8) * 0.75); });
                    }
                }
                for x in [-1.0, 1.0] {
                    for k in 0..40 {
                        s.slab(Cloth, v(x * (w * 0.5 + 0.03), 0.004, (k as f32 / 39.0 - 0.5) * d * 0.98), v(0.07, 0.005, 0.01), 0.0, hex(0xe9dfc8) * 0.8);
                    }
                }
            } else {
                s.slab(Cloth, v(0.0, 0.0125, 0.0), v(w - 0.24, 0.003, d - 0.24), 0.001, c * 1.35 + 0.01);
            }
        }
        ("lamp_floor", _) => {
            s.lathe(Metal, Vec3::ZERO, &[(0.0, 0.0), (0.15, 0.0), (0.15, 0.014), (0.02, 0.03), (0.011, 0.05), (0.011, 1.42)], 28, 0.0, black);
            s.lathe(Glow, v(0.0, 1.36, 0.0), &[(0.2, 0.0), (0.14, 0.32)], 32, 0.0, g * 0.34);
            s.lathe(Glow, v(0.0, 1.36, 0.0), &[(0.138, 0.32), (0.198, 0.0)], 32, 0.0, g * 0.6);
            s.ball(Glow, v(0.0, 1.5, 0.0), v(0.08, 0.1, 0.08), g * 1.5);
        }
        ("lamp_desk", _) => {
            s.lathe(Metal, Vec3::ZERO, &[(0.0, 0.0), (0.08, 0.0), (0.08, 0.015), (0.012, 0.03)], 24, 0.0, black);
            s.stick(Metal, v(0.0, 0.02, 0.0), v(0.0, 0.26, -0.1), 0.007, black).stick(Metal, v(0.0, 0.26, -0.1), v(0.0, 0.44, 0.08), 0.007, black);
            s.with(at(v(0.0, 0.42, 0.11)) * turn(Vec3::X, 0.35), |s| {
                s.lathe(Metal, v(0.0, -0.06, 0.0), &[(0.075, 0.0), (0.04, 0.09), (0.015, 0.11), (0.0, 0.11)], 24, 0.0, black);
                s.lathe(Glow, v(0.0, -0.055, 0.0), &[(0.0, 0.03), (0.068, 0.0)], 20, 0.0, g * 1.2);
            });
        }
        ("lamp_paper", _) => {
            s.stick(Matte, v(0.0, -0.3, 0.0), Vec3::ZERO, 0.004, black);
            let outline: Vec<(f32, f32)> = (0..=22).map(|k| { let a = k as f32 / 22.0 * PI; ((a.sin() * 0.25).max(0.05) * if k % 2 == 0 { 1.0 } else { 0.975 }, -0.52 - a.cos() * 0.22) }).collect();
            s.lathe(Glow, Vec3::ZERO, &outline, 32, 0.0, g * 0.4);
        }
        ("lamp_pendant", _) => {
            s.stick(Matte, v(0.0, -0.62, 0.0), Vec3::ZERO, 0.004, black);
            s.lathe(Metal, v(0.0, -0.86, 0.0), &[(0.18, 0.0), (0.165, 0.08), (0.09, 0.19), (0.03, 0.23), (0.02, 0.26), (0.0, 0.26)], 32, 0.0, c);
            s.lathe(Glow, v(0.0, -0.855, 0.0), &[(0.0, 0.07), (0.155, 0.045), (0.172, 0.0)], 28, 0.0, g * 0.5);
            s.ball(Glow, v(0.0, -0.8, 0.0), v(0.08, 0.08, 0.08), g * 1.4);
        }
        ("lamp_tube", _) => {
            s.lathe(Metal, Vec3::ZERO, &[(0.0, 0.0), (0.05, 0.0), (0.05, 0.04), (0.026, 0.05)], 20, 0.0, black);
            s.rod(Glow, v(0.0, 0.045, 0.0), 0.022, h - 0.08, g);
            s.rod(Metal, v(0.0, h - 0.04, 0.0), 0.026, 0.04, black);
        }
        ("lamp_bar", _) => {
            s.slab(Metal, v(0.0, 0.0, 0.015), v(w, 0.04, 0.03), 0.006, black);
            s.slab(Glow, v(0.0, 0.0, 0.034), v(w - 0.03, 0.022, 0.014), 0.005, g);
        }
        ("lamp_ring", _) => neon(s, &arc(v(0.0, 0.0, 0.045), 0.42, 0.0, TAU, 48), 0.012, g),
        ("neon_wave", _) => {
            let pts: Vec<Vec3> = (0..=60).map(|k| { let x = k as f32 / 60.0; v((x - 0.5) * w, (x * TAU * 2.5).sin() * 0.21 * (x * PI).sin(), 0.045) }).collect();
            neon(s, &pts, 0.011, g);
        }
        ("neon_note", _) => {
            for x in [-0.24, 0.16] {
                let head: Vec<Vec3> = (0..=20).map(|k| { let a = k as f32 / 20.0 * TAU; v(x + a.cos() * 0.1 + a.sin() * 0.03, -0.24 + a.sin() * 0.07 + a.cos() * 0.03, 0.045) }).collect();
                neon(s, &head, 0.01, g);
            }
            neon(s, &[v(-0.14, -0.22, 0.045), v(-0.14, 0.24, 0.045), v(-0.138, 0.25, 0.045), v(0.26, 0.32, 0.045), v(0.262, 0.31, 0.045), v(0.262, -0.18, 0.045)], 0.01, g);
            neon(s, &[v(-0.14, 0.15, 0.045), v(0.26, 0.22, 0.045)], 0.01, g);
        }
        ("neon_moon", _) => {
            let mut pts = arc(v(0.0, 0.0, 0.045), 0.32, 0.9, TAU - 0.9, 34);
            pts.extend(arc(v(0.17, 0.0, 0.045), 0.253, TAU - 1.49, 1.49, 26).into_iter().rev().rev());
            neon(s, &pts, 0.011, g);
            for (x, y, r) in [(0.2, 0.14, 0.05), (0.1, -0.12, 0.032)] {
                let star: Vec<Vec3> = (0..=8).map(|k| { let a = k as f32 / 8.0 * TAU; let r = if k % 2 == 0 { r } else { r * 0.35 }; v(x + a.cos() * r, y + a.sin() * r, 0.045) }).collect();
                neon(s, &star, 0.005, Vec3::splat(0.8) * g.max_element());
            }
        }
        ("neon_live", _) => {
            s.slab(Satin, v(0.0, 0.0, 0.025), v(w, h, 0.05), 0.012, black);
            let words = "ON AIR";
            let unit = 0.026;
            let mut x = -crate::ink::text_width(words) * unit * 0.5;
            for ch in words.chars() {
                for path in oz_core::strokes::paths(ch).into_iter().flatten() {
                    let pts: Vec<Vec3> = path.iter().map(|p| v(x + p.x * unit, (p.y - 3.0) * unit, 0.062)).collect();
                    s.tube(Glow, &pts, |_| 0.0065, 7, g);
                }
                x += (oz_core::strokes::width(ch) + 1.7) * unit;
            }
        }
        ("fairy", _) => {
            let line: Vec<Vec3> = (0..=48).map(|k| { let x = k as f32 / 48.0; v((x - 0.5) * w, 0.14 - (x * PI * 3.0).sin().abs() * 0.2, 0.03) }).collect();
            s.tube(Matte, &line, |_| 0.003, 5, black);
            for (k, p) in line.iter().enumerate().step_by(3) {
                let tone = if k % 6 == 0 { g } else { g * 0.6 + Vec3::splat(0.3) };
                s.ball(Glow, *p - Vec3::Y * 0.02, v(0.022, 0.034, 0.022), tone);
            }
        }
        ("lamp_salt", _) => {
            s.slab(Wood, v(0.0, 0.015, 0.0), v(0.15, 0.03, 0.15), 0.006, hex(0x5b3a26));
            s.lathe(Glow, v(0.0, 0.03, 0.0), &[(0.0, 0.0), (0.07, 0.0), (0.078, 0.06), (0.055, 0.13), (0.06, 0.15), (0.025, 0.2), (0.0, 0.205)], 8, 0.0, g * 0.45);
        }
        ("lamp_lava", _) => {
            s.lathe(Metal, Vec3::ZERO, &[(0.0, 0.0), (0.07, 0.0), (0.045, 0.1), (0.05, 0.12)], 24, 0.0, steel);
            s.lathe(Glass, v(0.0, 0.12, 0.0), &[(0.05, 0.0), (0.058, 0.06), (0.028, 0.28)], 24, 0.0, Vec3::ONE);
            s.lathe(Glow, v(0.0, 0.12, 0.0), &[(0.046, 0.002), (0.052, 0.06), (0.025, 0.275), (0.0, 0.275)], 20, 0.0, g * 0.13);
            for (y, r, x) in [(0.17, 0.034, 0.0), (0.24, 0.022, 0.008), (0.31, 0.017, -0.006), (0.37, 0.011, 0.002)] {
                s.ball(Glow, v(x, y, 0.0), v(r * 2.2, r * 2.7, r * 2.2), g);
            }
            s.lathe(Metal, v(0.0, 0.395, 0.0), &[(0.034, 0.0), (0.018, 0.06), (0.0, 0.06)], 20, 0.0, steel);
        }
        ("disco", _) => {
            s.stick(Metal, v(0.0, -0.3, 0.0), Vec3::ZERO, 0.004, steel);
            const N: i32 = 13;
            for y in 0..N {
                let a0 = y as f32 / N as f32 * PI;
                let mid = a0 + PI / N as f32 * 0.5;
                let around = ((mid.sin() * 26.0) as i32).max(4);
                for k in 0..around {
                    let b = (k as f32 + 0.5) / around as f32 * TAU;
                    let n = v(mid.sin() * b.cos(), mid.cos(), mid.sin() * b.sin());
                    let size = 0.47 * PI / N as f32 * 0.5;
                    s.with(at(v(0.0, -0.54, 0.0) + n * 0.24).with_rotation(Quat::from_rotation_arc(Vec3::Z, n)), |s| { s.slab(Metal, Vec3::ZERO, v(size * 0.93, size * 0.93, 0.006), 0.001, hex(0xe8ecf2) * (0.8 + 0.4 * hash(k, y))); });
                }
            }
        }
        ("plant_palm", _) => {
            pot(s, 0.19, 0.32, c);
            for k in 0..3 {
                let a = k as f32 * 2.1;
                let top = v(a.cos() * 0.1, 0.8 + k as f32 * 0.22, a.sin() * 0.1);
                s.tube(Wood, &[v(a.cos() * 0.04, 0.26, a.sin() * 0.04), top * v(0.6, 0.55, 0.6), top], |t| 0.02 - t * 0.008, 7, hex(0x6b4a30));
                for j in 0..9 {
                    let b = j as f32 / 9.0 * TAU + a;
                    let rise = 0.5 + 0.7 * hash(j, k);
                    s.leaf(top, v(b.cos(), rise, b.sin()), 0.55 + 0.25 * hash(j, k + 9), 0.09, 1.7, hex(0x3f7a3a) * (0.8 + 0.5 * hash(j + 3, k)));
                }
            }
        }
        ("plant_split", _) => {
            pot(s, 0.2, 0.3, c);
            for k in 0..13 {
                let a = k as f32 * 2.4;
                let far = 0.12 + 0.24 * hash(k, 1);
                let top = v(a.cos() * far, 0.42 + 0.6 * hash(k, 2), a.sin() * far);
                s.tube(Satin, &[v(a.cos() * 0.03, 0.27, a.sin() * 0.03), top * v(0.5, 0.75, 0.5), top], |_| 0.006, 6, hex(0x4a7a3a));
                s.leaf(top, v(a.cos(), 0.35, a.sin()), 0.34, 0.3, 1.1, hex(0x2c6b3a) * (0.8 + 0.5 * hash(k, 3)));
            }
        }
        ("plant_snake", _) => {
            pot(s, 0.12, 0.18, c);
            for k in 0..11 {
                let a = k as f32 * 2.4;
                let r = 0.02 + 0.05 * hash(k, 1);
                s.leaf(v(a.cos() * r, 0.15, a.sin() * r), v(a.cos() * 0.15, 1.0, a.sin() * 0.15), 0.38 + 0.26 * hash(k, 2), 0.065, 0.05, hex(if k % 3 == 0 { 0x9aa84a } else { 0x3b6b45 }));
            }
        }
        ("plant_fern", _) => {
            pot(s, 0.12, 0.16, c);
            for k in 0..26 {
                let a = k as f32 * 2.4;
                s.leaf(v(0.0, 0.14, 0.0), v(a.cos(), 0.7 + 1.2 * hash(k, 1), a.sin()), 0.22 + 0.14 * hash(k, 2), 0.05, 2.2, hex(0x4f8f42) * (0.7 + 0.6 * hash(k, 3)));
            }
        }
        ("plant_cactus", _) => {
            pot(s, 0.08, 0.1, c);
            let green = hex(0x4d7a4a);
            for (foot, r, high) in [(v(0.0, 0.09, 0.0), 0.045, 0.3), (v(0.07, 0.2, 0.0), 0.022, 0.12), (v(-0.065, 0.16, 0.01), 0.02, 0.13)] {
                s.lathe(Matte, foot, &[(r * 0.8, 0.0), (r, high * 0.3), (r * 0.95, high * 0.8), (r * 0.5, high * 0.97), (0.0, high)], 24, 0.14, green);
            }
            s.ball(Satin, v(0.0, 0.395, 0.0), v(0.03, 0.025, 0.03), hex(0xff5f8a));
        }
        ("plant_hang", _) => {
            for k in 0..3 {
                let a = k as f32 * TAU / 3.0;
                s.stick(Matte, v(a.cos() * 0.11, -0.4, a.sin() * 0.11), Vec3::ZERO, 0.003, hex(0xd8c9a4));
            }
            s.with(at(v(0.0, -0.52, 0.0)), |s| pot(s, 0.12, 0.13, c));
            for k in 0..14 {
                let a = k as f32 * 2.4;
                let long = 0.15 + 0.4 * hash(k, 1);
                let out = v(a.cos(), 0.0, a.sin());
                for j in 0..(long * 22.0) as i32 {
                    let p = out * (0.11 + 0.05 * (j as f32 * 0.3).min(1.0)) + v(0.0, -0.4 - j as f32 * 0.045, 0.0);
                    s.leaf(p, out + v(hash(j, k) - 0.5, -0.4, hash(k, j) - 0.5), 0.06, 0.045, 0.6, hex(0x4f8a45) * (0.7 + 0.6 * hash(j, k + 5)));
                }
            }
        }
        ("plant_bonsai", _) => {
            s.slab(Gloss, v(0.0, 0.035, 0.0), v(0.32, 0.06, 0.22), 0.012, c);
            s.tube(Wood, &[v(-0.04, 0.05, 0.0), v(0.02, 0.13, 0.01), v(-0.03, 0.2, 0.0), v(0.05, 0.28, 0.0)], |t| 0.02 - 0.012 * t, 8, hex(0x5b3a26));
            for (x, y, r) in [(0.06, 0.31, 0.1), (-0.09, 0.24, 0.075), (0.13, 0.22, 0.06)] {
                for k in 0..26 {
                    let a = k as f32 * 2.4;
                    let e = hash(k, 2) * 1.4 - 0.1;
                    let n = v(a.cos() * e.cos(), e.sin() * 0.55, a.sin() * e.cos());
                    s.ball(Matte, v(x, y, 0.0) + n * r, Vec3::splat(0.05), hex(0x3f7040) * (0.7 + 0.6 * hash(k, 4)));
                }
            }
        }
        ("foam", _) => {
            for y in 0..6 {
                for x in 0..6 {
                    let p = v((x as f32 - 2.5) * 0.15, (y as f32 - 2.5) * 0.15, 0.0);
                    let t = 0.074;
                    let top = p + Vec3::Z * 0.078;
                    let q = [v(-t, -t, 0.02), v(t, -t, 0.02), v(t, t, 0.02), v(-t, t, 0.02)].map(|o| p + o);
                    for k in 0..4 {
                        s.tri(Matte, [q[k], q[(k + 1) % 4], top], c);
                    }
                }
            }
            s.slab(Matte, v(0.0, 0.0, 0.01), v(w, h, 0.02), 0.0, c * 0.8);
        }
        ("panel_wood", _) => {
            for y in 0..10 {
                for x in 0..13 {
                    let z = 0.02 + ((x * x + y * y * 3) % 13) as f32 / 13.0 * 0.1;
                    s.slab(Wood, v((x as f32 - 6.0) * w / 13.0, (y as f32 - 4.5) * h / 10.0, z * 0.5), v(w / 13.0, h / 10.0, z), 0.002, c * (0.85 + 0.4 * hash(x, y)));
                }
            }
        }
        ("panel_cloth", _) => {
            s.slab(Wood, v(0.0, 0.0, 0.03), v(w, h, 0.06), 0.004, hex(0x5b3a26));
            s.slab(Cloth, v(0.0, 0.0, 0.045), v(w - 0.05, h - 0.05, 0.05), 0.012, c);
        }
        ("trap", _) => {
            s.lathe(Cloth, Vec3::ZERO, &[(0.0, 0.0), (0.21, 0.0), (0.215, 0.01), (0.215, h - 0.01), (0.21, h), (0.0, h)], 30, 0.0, c);
            for y in [0.06, h - 0.06] {
                s.lathe(Wood, v(0.0, y - 0.03, 0.0), &[(0.222, 0.0), (0.222, 0.05)], 30, 0.0, hex(0x8a5a36));
            }
        }
        ("curtain", _) => {
            s.stick(Metal, v(-w * 0.5 - 0.06, h * 0.5, 0.07), v(w * 0.5 + 0.06, h * 0.5, 0.07), 0.011, brass);
            const N: usize = 80;
            for k in 0..N {
                let p = |k: usize| { let x = k as f32 / N as f32; v((x - 0.5) * w, 0.0, 0.07 + (x * TAU * 11.0).sin() * 0.034) };
                let (a, b) = (p(k), p(k + 1));
                let shade = c * (0.75 + 0.35 * ((k as f32 / N as f32) * TAU * 11.0).sin());
                let (lo, hi) = (Vec3::NEG_Y * (h * 0.5 - 0.02), Vec3::Y * (h * 0.5 - 0.005));
                s.quad(Cloth, [a + lo, b + lo, b + hi, a + hi], shade).quad(Cloth, [b + lo, a + lo, a + hi, b + hi], shade * 0.7);
            }
        }
        ("poster_sun" | "poster_wave" | "poster_robot", _) => {
            s.slab(Wood, v(0.0, 0.0, 0.008), v(w, h, 0.016), 0.003, black);
            // (The picture itself is put on by whoever stands it up.)
        }
        ("records", _) => {
            for k in 0..3 {
                let x = (k as f32 - 1.0) * 0.41;
                s.slab(Satin, v(x, 0.0, 0.01), v(0.38, 0.38, 0.02), 0.004, black);
                s.slab(Matte, v(x, 0.0, 0.0206), v(0.35, 0.35, 0.002), 0.0, hex([0xe9dfc8, 0x26366b, 0xa8452f][k]) * 0.6);
                s.with(at(v(x, 0.0, 0.022)) * turn(Vec3::X, FRAC_PI_2), |s| {
                    s.lathe(Metal, Vec3::ZERO, &[(0.155, 0.0), (0.155, 0.003), (0.05, 0.004)], 48, 0.012, [brass, hex(0xd4d8de), brass][k]);
                    s.lathe(Satin, Vec3::ZERO, &[(0.05, 0.005), (0.0, 0.005)], 24, 0.0, hex([0xa8452f, 0xd9a02f, 0x1f7a78][k]));
                });
            }
        }
        ("guitars", _) => {
            for (k, tone) in [c, hex(0xe9dfc8), hex(0x1f7a78)].into_iter().enumerate() {
                let x = (k as f32 - 1.0) * 0.36;
                s.slab(Metal, v(x, 0.46, 0.03), v(0.05, 0.05, 0.06), 0.008, black);
                s.with(at(v(x, 0.0, 0.07)), |s| {
                    for (y, r) in [(-0.36, 0.15), (-0.17, 0.115)] {
                        s.with(at(v(0.0, y, 0.0)) * turn(Vec3::X, FRAC_PI_2), |s| { s.lathe(Gloss, v(0.0, -0.022, 0.0), &[(0.0, 0.0), (r * 0.96, 0.0), (r, 0.008), (r, 0.036), (r * 0.96, 0.044), (0.0, 0.044)], 30, 0.0, tone); });
                    }
                    s.slab(Gloss, v(0.0, -0.27, 0.0), v(0.19, 0.2, 0.043), 0.01, tone);
                    s.slab(Wood, v(0.0, 0.16, 0.022), v(0.042, 0.56, 0.02), 0.006, hex(0x6b4630));
                    s.slab(Gloss, v(0.0, 0.49, 0.02), v(0.06, 0.14, 0.016), 0.006, tone * 0.6);
                    for f in 0..12 {
                        s.slab(Metal, v(0.0, -0.08 + f as f32 * 0.042, 0.033), v(0.042, 0.002, 0.002), 0.0, steel);
                    }
                    for y in [-0.24, -0.33] {
                        s.slab(Satin, v(0.0, y, 0.026), v(0.075, 0.028, 0.01), 0.004, black);
                    }
                    for n in 0..6 {
                        s.stick(Metal, v((n as f32 - 2.5) * 0.0062, -0.4, 0.036), v((n as f32 - 2.5) * 0.0055, 0.44, 0.034), 0.0007, steel);
                    }
                });
            }
        }
        ("wallclock", _) => {
            s.with(turn(Vec3::X, FRAC_PI_2), |s| {
                s.lathe(Metal, Vec3::ZERO, &[(0.18, 0.0), (0.18, 0.03), (0.165, 0.036), (0.16, 0.022)], 40, 0.0, black);
                s.lathe(Matte, Vec3::ZERO, &[(0.162, 0.022), (0.0, 0.022)], 32, 0.0, c);
            });
            for k in 0..12 {
                let a = k as f32 / 12.0 * TAU;
                s.with(turn(Vec3::Z, a), |s| { s.slab(Matte, v(0.0, 0.135, 0.023), v(0.006, 0.026, 0.002), 0.0, black); });
            }
        }
        ("divider", _) => {
            s.slab(Glass, v(0.0, h * 0.5, 0.0), v(w - 0.08, h - 0.1, 0.012), 0.0, Vec3::ONE);
            for x in [-1.0, 0.0, 1.0] {
                s.slab(Metal, v(x * (w * 0.5 - 0.02), h * 0.5, 0.0), v(0.03, h, 0.04), 0.004, c);
            }
            for y in [0.02, h * 0.33, h * 0.67, h - 0.02] {
                s.slab(Metal, v(0.0, y, 0.0), v(w, 0.026, 0.04), 0.004, c);
            }
        }
        ("coffee", _) => {
            s.slab(Gloss, v(0.0, 0.2, -0.06), v(w, 0.38, 0.22), 0.02, c);
            s.slab(Gloss, v(0.0, 0.33, 0.06), v(w, 0.13, 0.22), 0.02, c);
            s.slab(Metal, v(0.0, 0.02, 0.06), v(w, 0.04, 0.24), 0.008, steel);
            for x in [-0.07, 0.07] {
                s.rod(Metal, v(x, 0.235, 0.09), 0.026, 0.035, steel);
                s.stick(Satin, v(x, 0.25, 0.11), v(x, 0.24, 0.2), 0.011, black);
            }
            s.lathe(Satin, v(0.07, 0.04, 0.09), &[(0.0, 0.0), (0.024, 0.0), (0.034, 0.055), (0.031, 0.055)], 20, 0.0, hex(0xe9dfc8));
            for x in [-0.1, -0.05, 0.0] {
                s.ball(Glow, v(x, 0.34, 0.172), v(0.016, 0.016, 0.008), hex(0x9cff3d) * 0.5);
            }
        }
        ("fridge", _) => {
            s.slab(Gloss, v(0.0, h * 0.5 + 0.02, 0.0), v(w, h - 0.04, d), 0.05, c);
            s.slab(Matte, v(0.0, h * 0.5 + 0.02, d * 0.5 - 0.035), v(w + 0.002, h - 0.03, 0.006), 0.0, black);
            s.stick(Metal, v(w * 0.36, h * 0.55, d * 0.5 + 0.02), v(w * 0.36, h * 0.82, d * 0.5 + 0.02), 0.01, steel);
            for (x, y, t) in [(-0.1, 0.62, 0xd9a02f), (0.02, 0.55, 0xff5f8a), (-0.12, 0.44, 0x7fb2d9)] {
                s.slab(Matte, v(x, y, d * 0.5 + 0.004), v(0.05, 0.05, 0.006), 0.002, hex(t));
            }
        }
        ("arcade" | "arcade_duo", _) => {
            for x in [-1.0, 1.0] {
                let x = x * (w * 0.5 - 0.012);
                for (y, z, sy, sz) in [(0.45, 0.0, 0.9, 0.74), (1.1, -0.1, 0.5, 0.54), (1.53, -0.04, 0.44, 0.62)] {
                    s.slab(Satin, v(x, y, z), v(0.024, sy, sz), 0.006, c);
                }
                s.slab(Glow, v(x, 0.9, 0.0), v(0.027, 1.6, 0.012), 0.003, hex(0xff4dc4) * 0.5);
            }
            s.slab(Satin, v(0.0, 0.42, -0.02), v(w - 0.05, 0.84, 0.66), 0.004, black);
            s.with(at(v(0.0, 0.9, 0.2)) * turn(Vec3::X, 0.18), |s| {
                s.slab(Satin, Vec3::ZERO, v(w - 0.05, 0.05, 0.32), 0.008, hex(0x25272e));
                // One stick and three buttons for each of two players.
                let wide = w * 0.25;
                for (mid, ball) in [(-wide, 0x2fe6ff), (wide, 0xff9a3a)] {
                    let x = mid - wide * 0.45;
                    s.stick(Metal, v(x, 0.02, 0.02), v(x, 0.09, 0.02), 0.006, steel).ball(Gloss, v(x, 0.1, 0.02), Vec3::splat(0.04), hex(ball));
                    for (k, t) in [0xffe04a, 0xff4d3d, 0x67e84f].into_iter().enumerate() {
                        s.rod(Glow, v(mid + wide * (0.12 + k as f32 * 0.3), 0.024, 0.03 - (k % 2) as f32 * 0.035), 0.016, 0.014, hex(t) * 0.5);
                    }
                }
            });
            s.slab(Satin, v(0.0, 1.2, -0.2), v(w - 0.05, 0.62, 0.3), 0.004, black);
            s.slab(Satin, v(0.0, 1.62, 0.02), v(w - 0.05, 0.22, 0.48), 0.006, black);
            s.slab(Glow, v(0.0, 1.62, 0.262), v(w - 0.09, 0.17, 0.01), 0.002, hex(0x3f6bff) * 0.12);
        }
        ("fishtank", _) => {
            s.slab(Wood, v(0.0, 0.02, 0.0), v(w, 0.04, d), 0.005, black);
            s.slab(Matte, v(0.0, 0.065, 0.0), v(w - 0.03, 0.05, d - 0.03), 0.01, hex(0xc9a46c));
            s.slab(Glass, v(0.0, 0.25, 0.0), v(w - 0.01, 0.42, d - 0.01), 0.0, Vec3::new(0.4, 0.85, 1.0));
            s.slab(Satin, v(0.0, 0.475, 0.0), v(w, 0.05, d), 0.006, black);
            s.slab(Glow, v(0.0, 0.448, 0.0), v(w - 0.1, 0.006, d - 0.12), 0.0, hex(0x9fe8ff) * 0.8);
            for k in 0..7 {
                let x = (hash(k, 1) - 0.5) * (w - 0.2);
                for j in 0..3 {
                    s.leaf(v(x, 0.08, (hash(k, 2) - 0.5) * 0.2), v(hash(j, k) - 0.5, 2.4, hash(k, j) - 0.5), 0.12 + 0.18 * hash(k, 3), 0.025, 0.1, hex(if k % 2 == 0 { 0x3fa05a } else { 0xa04a5a }));
                }
            }
            s.ball(Matte, v(0.22, 0.1, 0.0), v(0.17, 0.12, 0.13), hex(0x6a6f78));
        }
        ("cat", _) => {
            let glow = hex(0x9df7e4);
            s.slab(Satin, v(0.0, 0.17, 0.0), v(0.15, 0.13, 0.27), 0.05, c);
            for (x, z) in [(-0.05, 0.1), (0.05, 0.1), (-0.05, -0.1), (0.05, -0.1)] {
                s.slab(Satin, v(x, 0.055, z), v(0.038, 0.11, 0.045), 0.012, c * 0.7);
            }
            s.slab(Satin, v(0.0, 0.285, 0.15), v(0.17, 0.13, 0.12), 0.025, c);
            s.slab(Gloss, v(0.0, 0.285, 0.209), v(0.135, 0.095, 0.006), 0.002, hex(0x0c1a20));
            for x in [-0.035, 0.035] {
                s.slab(Glow, v(x, 0.292, 0.2135), v(0.018, 0.028, 0.003), 0.0, glow);
                s.tri(Satin, [v(x * 1.8 - 0.028, 0.345, 0.15), v(x * 1.8 + 0.028, 0.345, 0.15), v(x * 2.0, 0.4, 0.145)], c);
                s.tri(Satin, [v(x * 1.8 + 0.028, 0.345, 0.146), v(x * 1.8 - 0.028, 0.345, 0.146), v(x * 2.0, 0.4, 0.145)], c * 0.6);
            }
            s.tube(Satin, &[v(0.0, 0.2, -0.13), v(0.02, 0.27, -0.2), v(0.0, 0.34, -0.19), v(-0.02, 0.37, -0.22)], |t| 0.013 - t * 0.005, 7, c * 0.8);
        }
        ("globe", _) => {
            s.lathe(Wood, Vec3::ZERO, &[(0.0, 0.0), (0.07, 0.0), (0.065, 0.04), (0.05, 0.05)], 24, 0.0, hex(0x5b3a26));
            s.ball(Glass, v(0.0, 0.115, 0.0), Vec3::splat(0.15), Vec3::ONE);
            s.lathe(Matte, v(0.0, 0.05, 0.0), &[(0.055, 0.0), (0.05, 0.016), (0.0, 0.026)], 20, 0.0, Vec3::splat(0.85));
            s.lathe(Matte, v(0.0, 0.07, 0.0), &[(0.026, 0.0), (0.0, 0.07)], 8, 0.0, hex(0x2c6b3a));
        }
        ("mug", _) => {
            s.lathe(Gloss, Vec3::ZERO, &[(0.0, 0.0), (0.036, 0.0), (0.04, 0.005), (0.04, 0.09), (0.036, 0.09), (0.035, 0.075)], 24, 0.0, c);
            s.lathe(Gloss, v(0.0, 0.074, 0.0), &[(0.036, 0.0), (0.0, 0.0)], 20, 0.0, hex(0x2a150c));
            s.tube(Gloss, &arc(Vec3::ZERO, 0.026, -FRAC_PI_2, FRAC_PI_2, 10).into_iter().map(|p| v(0.036 + p.x, 0.046 + p.y, 0.0)).collect::<Vec<_>>(), |_| 0.006, 8, c);
        }
        ("books", _) => {
            for (k, t) in [0x26366b, 0xa8452f, 0xe9dfc8, 0x1f7a78, 0xd9a02f].into_iter().enumerate() {
                s.with(at(v(0.0, 0.02 + k as f32 * 0.039, 0.0)) * turn(Vec3::Y, hash(k as i32, 1) * 0.7 - 0.35), |s| {
                    s.slab(Matte, Vec3::ZERO, v(0.24 - k as f32 * 0.012, 0.037, 0.17), 0.004, hex(t));
                    s.slab(Matte, v(0.006, 0.0, 0.004), v(0.236 - k as f32 * 0.012, 0.028, 0.17), 0.0, hex(0xe9e2d0));
                });
            }
        }
        ("fan", _) => {
            s.lathe(Metal, Vec3::ZERO, &[(0.0, 0.0), (0.11, 0.0), (0.11, 0.02), (0.02, 0.035), (0.013, 0.18)], 28, 0.0, c);
            s.with(at(v(0.0, 0.31, 0.0)), |s| {
                for (z, r) in [(-0.05, 0.14), (0.0, 0.17), (0.05, 0.14), (0.065, 0.06)] {
                    s.tube(Metal, &arc(v(0.0, 0.0, z), r, 0.0, TAU, 36), |_| 0.003, 6, c);
                }
                for k in 0..18 {
                    let a = k as f32 / 18.0 * TAU;
                    let o = v(a.cos(), a.sin(), 0.0);
                    s.tube(Metal, &[o * 0.02 + Vec3::Z * 0.07, o * 0.14 + Vec3::Z * 0.052, o * 0.17, o * 0.14 - Vec3::Z * 0.05, o * 0.03 - Vec3::Z * 0.07], |_| 0.0017, 5, c);
                }
                s.with(turn(Vec3::X, FRAC_PI_2), |s| { s.rod(Metal, v(0.0, -0.13, 0.0), 0.045, 0.1, c * 0.8); });
            });
        }
        ("fireplace", _) => {
            for x in [-1.0, 1.0] {
                for y in 0..8 {
                    let k = hash(y, x as i32);
                    s.slab(Matte, v(x * (w * 0.5 - 0.17), 0.065 + y as f32 * 0.125, 0.0), v(0.32 + k * 0.02, 0.117, d - 0.02), 0.012, c * (0.7 + 0.6 * k));
                }
            }
            s.slab(Matte, v(0.0, 0.9, 0.0), v(w - 0.02, 0.2, d - 0.02), 0.01, c * 0.9);
            s.slab(Matte, v(0.0, 0.4, -d * 0.4), v(w - 0.4, 0.8, 0.06), 0.0, hex(0x0a0807));
            s.slab(Matte, v(0.0, 0.03, 0.03), v(w + 0.04, 0.06, d + 0.05), 0.008, hex(0x2a2c33));
            s.slab(Wood, v(0.0, h - 0.04, 0.02), v(w + 0.12, 0.08, d + 0.06), 0.012, hex(0x5b3a26));
            for (x, a) in [(-0.12f32, 0.3f32), (0.13, -0.25), (0.0, 0.05)] {
                s.with(at(v(x, 0.12 + a.abs() * 0.12, 0.0)) * turn(Vec3::Y, a), |s| { s.stick(Wood, v(-0.26, 0.0, 0.0), v(0.26, 0.0, 0.0), 0.045, hex(0x3a2417)); });
            }
        }
        ("dice", _) => {
            s.slab(Gloss, v(0.0, 0.15, 0.0), v(w, h, d), 0.045, c);
            let dot = |s: &mut Shape, n: Vec3, p: Vec3| { s.with(at(v(0.0, 0.15, 0.0) + n * 0.1495 + p).with_rotation(Quat::from_rotation_arc(Vec3::Y, n)), |s| { s.lathe(Gloss, Vec3::ZERO, &[(0.027, 0.0), (0.022, 0.003), (0.0, 0.003)], 16, 0.0, hex(0xf6f0e2)); }); };
            for (a, b) in [(-1.0, -1.0), (1.0, 1.0), (0.0, 0.0), (1.0, -1.0), (-1.0, 1.0)] {
                dot(s, Vec3::Z, v(a * 0.07, b * 0.07, 0.0));
            }
            for (a, b) in [(-1.0, -1.0), (1.0, 1.0), (0.0, 0.0)] {
                dot(s, Vec3::X, v(0.0, a * 0.07, b * 0.07));
            }
            for a in [-1.0, 0.0, 1.0] {
                for b in [-1.0, 1.0] {
                    dot(s, Vec3::Y, v(a * 0.07, 0.0, b * 0.07));
                }
            }
        }
        ("monitor" | "tower" | "subwoofer", _) => {
            s.slab(Wood, v(0.0, h * 0.5, 0.0), v(w, h, d), 0.012, c * 1.1 + 0.006);
            s.slab(Satin, v(0.0, h * 0.5, d * 0.5 - 0.002), v(w - 0.024, h - 0.024, 0.012), 0.006, hex(0x17181c));
            let cones: &[(f32, f32)] = match item.key {
                "monitor" => &[(0.15, 0.088), (0.32, 0.03)],
                "tower" => &[(0.32, 0.17), (0.72, 0.17), (1.02, 0.07), (1.2, 0.035)],
                _ => &[(0.26, 0.2)],
            };
            for (y, r) in cones {
                s.with(at(v(0.0, *y, d * 0.5 + 0.004)) * turn(Vec3::X, FRAC_PI_2), |s| {
                    let r = *r;
                    s.lathe(Metal, Vec3::ZERO, &[(r * 1.12, 0.0), (r * 1.12, 0.004), (r * 1.02, 0.007), (r, 0.0)], 40, 0.0, steel * 0.7);
                    s.lathe(Satin, Vec3::ZERO, &[(r, 0.001), (r * 0.93, 0.008), (r * 0.86, 0.001)], 36, 0.0, hex(0x0c0c0e));
                    s.lathe(Matte, Vec3::ZERO, &[(r * 0.87, 0.001), (r * 0.34, -r * 0.24)], 36, 0.0, if r > 0.05 { hex(0xc79a3f) } else { hex(0x2a2c33) });
                    s.lathe(Satin, Vec3::ZERO, &[(r * 0.36, -r * 0.24), (r * 0.27, -r * 0.1), (0.0, -r * 0.04)], 24, 0.0, hex(0x101014));
                });
            }
            s.ball(Glow, v(w * 0.5 - 0.03, 0.03, d * 0.5 + 0.004), v(0.008, 0.008, 0.006), hex(0x3f8dff));
        }
        ("amp", _) => {
            s.slab(Matte, v(0.0, h * 0.5, 0.0), v(w, h, d), 0.02, c * 0.8);
            s.slab(Cloth, v(0.0, (h - 0.16) * 0.5 + 0.02, d * 0.5 + 0.001), v(w - 0.05, h - 0.19, 0.008), 0.004, hex(0x8a6a42));
            for x in [-1.0, 1.0] {
                for y in [0.02, h - 0.02] {
                    s.slab(Metal, v(x * (w * 0.5 - 0.016), y, d * 0.5 - 0.016), v(0.036, 0.036, 0.036), 0.012, brass);
                }
            }
            s.tube(Satin, &[v(-0.12, h - 0.004, 0.0), v(-0.1, h + 0.022, 0.0), v(0.1, h + 0.022, 0.0), v(0.12, h - 0.004, 0.0)], |_| 0.009, 8, black);
            for k in 0..3 {
                s.rod(Glow, v(-0.12 + k as f32 * 0.12, h - 0.14, d * 0.5 - 0.06), 0.012, 0.04, hex(0xff8a3a) * 0.5);
            }
        }
        ("piano", _) => {
            let (keys, y) = (0.27, 0.735);
            s.slab(Gloss, v(0.0, h * 0.5 + 0.02, -0.12), v(w, h - 0.06, d - 0.3), 0.012, c * 0.9);
            s.slab(Gloss, v(0.0, h - 0.012, -0.11), v(w + 0.03, 0.028, d - 0.26), 0.01, c * 0.9);
            s.slab(Gloss, v(0.0, y - 0.05, d * 0.5 - keys * 0.5 + 0.02), v(w, 0.09, keys + 0.03), 0.012, c * 0.9);
            for x in [-1.0, 1.0] {
                let x = x * (w * 0.5 - 0.02);
                s.slab(Gloss, v(x, y + 0.02, d * 0.5 - keys * 0.5 + 0.02), v(0.045, 0.1, keys + 0.03), 0.012, c * 0.9);
                s.slab(Gloss, v(x, y * 0.5 - 0.05, d * 0.5 - 0.03), v(0.05, y - 0.1, 0.055), 0.01, c * 0.9);
                s.slab(Gloss, v(x, 0.02, 0.06), v(0.055, 0.04, d - 0.1), 0.012, c * 0.9);
            }
            s.with(at(v(0.0, 0.98, 0.045)) * turn(Vec3::X, -0.16), |s| {
                s.slab(Gloss, Vec3::ZERO, v(0.66, 0.22, 0.012), 0.004, c);
                s.slab(Matte, v(-0.09, 0.0, 0.01), v(0.16, 0.2, 0.004), 0.0, hex(0xf3eee2)).slab(Matte, v(0.08, 0.0, 0.01), v(0.16, 0.2, 0.004), 0.0, hex(0xf3eee2));
            });
            for x in [-0.09, 0.0, 0.09] {
                s.slab(Metal, v(x, 0.05, 0.1), v(0.035, 0.014, 0.12), 0.006, brass);
            }
            s.rod(Glass, v(w * 0.36, h, -0.1), 0.03, 0.09, Vec3::ONE);
        }
        ("marimba", _) => {
            let y = 0.8;
            for z in [-0.2, 0.22] {
                s.slab(Wood, v(0.0, y - 0.02, z), v(w, 0.05, 0.03), 0.006, c * 1.2);
            }
            for x in [-1.0, 1.0] {
                s.slab(Wood, v(x * (w * 0.5 - 0.02), y - 0.02, 0.0), v(0.03, 0.06, 0.48), 0.006, c * 1.2);
                for z in [-0.2, 0.2] {
                    s.stick(Metal, v(x * (w * 0.5 - 0.03), 0.0, z * 1.15), v(x * (w * 0.5 - 0.03), y - 0.03, z), 0.014, steel);
                }
            }
            for k in 0..22 {
                let t = k as f32 / 21.0;
                let r = 0.0145;
                let long = 0.6 - 0.45 * t;
                s.rod(Metal, v((t - 0.5) * (w - 0.18), y - 0.05 - long, 0.12), r, long, brass);
            }
        }
        ("drumkit", _) => {
            let shell = |s: &mut Shape, mid: Vec3, r: f32, deep: f32, tilt: Quat, c: Vec3| {
                s.with(at(mid).with_rotation(tilt), |s| {
                    s.lathe(Gloss, v(0.0, -deep, 0.0), &[(0.0, 0.0), (r, 0.0), (r, deep - 0.012)], 36, 0.0, c);
                    s.lathe(Metal, v(0.0, -0.018, 0.0), &[(r + 0.004, 0.0), (r + 0.008, 0.02), (r - 0.004, 0.022), (r - 0.006, 0.014)], 36, 0.0, hex(0xd8dbe0));
                    s.lathe(Matte, Vec3::ZERO, &[(r, -0.005), (0.0, -0.003)], 32, 0.0, hex(0xefe9dc));
                    for k in 0..8 {
                        let a = k as f32 / 8.0 * TAU;
                        s.stick(Metal, v(a.cos() * (r + 0.008), -deep * 0.6, a.sin() * (r + 0.008)), v(a.cos() * (r + 0.008), 0.0, a.sin() * (r + 0.008)), 0.004, steel);
                    }
                });
            };
            let toward = |a: f32| Quat::from_rotation_x(a);
            shell(s, DRUMKIT[0].1 + v(0.0, 0.0, 0.2), 0.29, 0.42, toward(FRAC_PI_2), c);
            s.with(at(v(0.0, 0.32, -0.225)) * turn(Vec3::X, -FRAC_PI_2), |s| { s.lathe(Matte, Vec3::ZERO, &[(0.285, 0.0), (0.0, 0.004)], 32, 0.0, black); s.lathe(Metal, Vec3::ZERO, &[(0.3, -0.01), (0.3, 0.01), (0.28, 0.012)], 36, 0.0, steel); });
            shell(s, DRUMKIT[1].1, 0.18, 0.13, toward(0.12), hex(0xb9bec6));
            shell(s, DRUMKIT[4].1, 0.21, 0.36, toward(0.05), c);
            shell(s, DRUMKIT[5].1, 0.15, 0.2, toward(0.35), c);
            shell(s, v(0.2, 0.88, -0.02), 0.16, 0.22, toward(0.35), c);
            for (n, r) in [(2, 0.18), (6, 0.24), (7, 0.25)] {
                let p = DRUMKIT[n].1;
                s.with(at(p).with_rotation(toward(if n == 2 { 0.0 } else { 0.25 })), |s| {
                    s.lathe(Metal, Vec3::ZERO, &[(r, 0.0), (r * 0.3, 0.018), (r * 0.2, 0.034), (0.0, 0.04)], 40, 0.0, hex(0xe0b04a));
                    s.lathe(Metal, Vec3::ZERO, &[(0.0, 0.032), (r * 0.3, 0.012), (r, -0.002)], 40, 0.0, hex(0xb98a30));
                    if n == 2 {
                        s.lathe(Metal, v(0.0, 0.03, 0.0), &[(0.0, -0.01), (r, 0.0), (r * 0.3, 0.02), (0.0, 0.04)], 40, 0.0, hex(0xe0b04a));
                    }
                });
                s.stick(Metal, v(p.x, 0.0, p.z - 0.05), v(p.x, p.y, p.z), 0.009, steel);
                for k in 0..3 {
                    let a = k as f32 / 3.0 * TAU + 0.5;
                    s.stick(Metal, v(p.x, 0.24, p.z - 0.04), v(p.x + a.cos() * 0.22, 0.0, p.z - 0.05 + a.sin() * 0.22), 0.007, steel);
                }
            }
            for k in 0..3 {
                let a = k as f32 / 3.0 * TAU;
                s.stick(Metal, v(-0.34, 0.3, 0.28), v(-0.34 + a.cos() * 0.2, 0.0, 0.28 + a.sin() * 0.2), 0.008, steel);
                s.stick(Metal, v(-0.34, 0.3, 0.28), v(-0.34 + a.cos() * 0.13, 0.52, 0.28 + a.sin() * 0.13), 0.007, steel);
                let p = v(0.42 + a.cos() * 0.215, 0.0, 0.3 + a.sin() * 0.215);
                s.stick(Metal, p, p.with_y(0.4), 0.007, steel);
            }
            s.stick(Metal, v(-0.72, 0.0, 0.45), v(-0.72, 0.76, 0.46), 0.012, black);
            s.slab(Metal, v(-0.72, 0.012, 0.45), v(0.24, 0.02, 0.24), 0.006, black);
        }
        ("chimes", _) => {
            s.stick(Metal, v(0.0, -0.2, 0.0), Vec3::ZERO, 0.004, steel);
            s.slab(Metal, v(0.0, -0.05, 0.0), v(0.1, 0.11, 0.1), 0.008, black);
            s.lathe(Wood, v(0.0, -0.22, 0.0), &[(0.0, 0.0), (0.11, 0.0), (0.11, 0.02), (0.0, 0.02)], 28, 0.0, c);
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU;
                let long = 0.22 + k as f32 * 0.045;
                s.stick(Matte, v(a.cos() * 0.085, -0.28, a.sin() * 0.085), v(a.cos() * 0.085, -0.22, a.sin() * 0.085), 0.0015, black);
                s.rod(Metal, v(a.cos() * 0.085, -0.28 - long, a.sin() * 0.085), 0.011, long, brass);
            }
        }
        ("wallbox", _) => {
            s.slab(Metal, v(0.0, 0.0, 0.015), v(w + 0.02, h + 0.02, 0.034), 0.008, black);
        }
        ("keys" | "stage" | "poly" | "strings", _) => {
            s.slab(Satin, v(0.0, 0.045, 0.0), v(w, 0.066, d), 0.014, c);
            s.slab(Satin, v(0.0, 0.055, -d * 0.5 + 0.02), v(w * 0.98, 0.07, 0.03), 0.01, c * 0.8);
            for x in [-1.0, 1.0] {
                s.slab(Wood, v(x * (w * 0.5 + 0.008), 0.05, 0.0), v(0.024, 0.09, d + 0.012), 0.006, hex(0x7a4a2c));
                for z in [-0.4, 0.4] {
                    s.rod(Satin, v(x * w * 0.42, 0.0, z * d), 0.014, 0.014, black);
                }
            }
        }
        (_, What::Gear(_)) => {
            more::wedge(s, item, c);
        }
        _ => {
            s.slab(Satin, v(0.0, h * 0.5, 0.0), v(w, h, d), 0.02, c);
        }
    }
    let _ = (ROWS, brass);
    out
}

/// The parts that move by themselves: fan blades, clock hands, fish and flames are entities of
/// their own. What there is of them, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Spin(Vec3, f32),
    Hand(f32),
    Swim(f32),
    Flame(f32),
    Rise(f32),
    /// Round and round on rails.
    Round(f32),
}

pub fn moving(item: &Item, c: Vec3, g: Vec3) -> Vec<(Shape, Transform, Motion)> {
    let mut all = Vec::new();
    let mut add = |place: Transform, motion: Motion, f: &dyn Fn(&mut Shape)| {
        let mut s = Shape::default();
        f(&mut s);
        all.push((s, place, motion));
    };
    match item.key {
        "fan" => add(at(v(0.0, 0.31, 0.0)), Motion::Spin(Vec3::Z, 22.0), &|s| {
            for k in 0..4 {
                s.with(turn(Vec3::Z, k as f32 * FRAC_PI_2), |s| { s.with(at(v(0.08, 0.0, 0.0)) * turn(Vec3::X, 0.5), |s| { s.slab(Satin, Vec3::ZERO, v(0.12, 0.075, 0.004), 0.001, c); }); });
            }
        }),
        "wallclock" => {
            for (long, per, r) in [(0.075, 43_200.0, 0.007), (0.115, 3600.0, 0.005), (0.125, 60.0, 0.002)] {
                add(at(v(0.0, 0.0, 0.026 + long * 0.03)), Motion::Hand(per), &|s| { s.slab(Satin, v(0.0, long * 0.4, 0.0), v(r * 2.0, long, 0.002), 0.0, if per < 100.0 { hex(0xff3040) } else { hex(BLACK) }); });
            }
        }
        "fishtank" => {
            for k in 0..5 {
                let tone = hex([0xff8a3a, 0xffe04a, 0x5b9dff, 0xff5fc0, 0xff8a3a][k]);
                add(at(v(0.0, 0.18 + k as f32 * 0.045, (k as f32 - 2.0) * 0.045)), Motion::Swim(k as f32), &|s| {
                    s.ball(Satin, Vec3::ZERO, v(0.055, 0.03, 0.014), tone);
                    s.tri(Satin, [v(-0.024, 0.0, 0.0), v(-0.05, 0.016, 0.0), v(-0.05, -0.016, 0.0)], tone * 0.7).tri(Satin, [v(-0.024, 0.0, 0.0), v(-0.05, -0.016, 0.0), v(-0.05, 0.016, 0.0)], tone * 0.7);
                });
            }
        }
        "fireplace" => {
            for k in 0..7 {
                let tone = if k % 2 == 0 { g } else { hex(0xff5a1a) };
                add(at(v((k as f32 - 3.0) * 0.085, 0.16, 0.02 * (k % 3) as f32)), Motion::Flame(k as f32), &|s| { s.lathe(Glow, Vec3::ZERO, &[(0.0, 0.0), (0.045, 0.03), (0.05, 0.08), (0.028, 0.18), (0.0, 0.29)], 9, 0.0, tone * 0.9); });
            }
        }
        "train" => for k in 0..4 {
            let tone = [c, hex(0x3f6bff) * 0.7, hex(0xd9a02f), hex(0x2f8a4a)][k];
            add(Transform::IDENTITY, Motion::Round(k as f32 * 0.24), &|s| {
                s.with(at(v(0.42, 0.045, 0.0)), |s| {
                    s.slab(Gloss, v(0.0, 0.0, 0.0), v(0.055, 0.035, 0.085), 0.005, tone);
                    for (x, z) in [(-0.024, -0.025), (0.024, -0.025), (-0.024, 0.025), (0.024, 0.025)] { s.ball(Metal, v(x, -0.018, z), v(0.008, 0.024, 0.024), hex(BLACK)); }
                    if k == 0 { s.slab(Gloss, v(0.0, 0.035, 0.02), v(0.05, 0.04, 0.035), 0.004, tone).rod(Metal, v(0.0, 0.016, -0.026), 0.009, 0.04, hex(BRASS)).ball(Glow, v(0.0, 0.004, -0.045), Vec3::splat(0.013), hex(0xfff1c0)); }
                });
            });
        },
        "disco" => add(Transform::IDENTITY, Motion::Spin(Vec3::Y, 0.5), &|_| {}),
        "longloop" | "amp_spin" => all.extend(loud::turning(item).into_iter().map(|(s, p, k)| (s, p, Motion::Spin(if item.key == "longloop" { Vec3::Z } else { Vec3::Y }, k)))),
        "lamp_lava" => {
            for k in 0..3 {
                add(at(v(0.0, 0.16, 0.0)), Motion::Rise(k as f32), &|s| { s.ball(Glow, Vec3::ZERO, v(0.036, 0.044, 0.036), g); });
            }
        }
        _ => {}
    }
    all
}
