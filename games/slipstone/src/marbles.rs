//! The marbles you can win, and what they are made of. Skins are painted in code onto a sphere;
//! the glass ones have something inside.

use crate::{
    geometry::Patch,
    level::Skin,
    look::{self, fbm, noise},
    save::{Profile, Settings},
    stage::{Kit, put, size},
};
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, prelude::*, render::render_resource::{Face, TextureFormat}};
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
};

/// What it takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Need {
    Free,
    Medals(u32),
    Golds(u32),
    Platinums(u32),
    Relics(u32),
    /// Every level of this world finished.
    World(u8),
    Marathons(u32),
    Falls(u32),
    /// Kilometres rolled.
    Far(u32),
    Wins(u32),
    /// Levels of your own that you have beaten.
    Built(u32),
    /// Every medal there is, platinum.
    Everything,
}

impl Need {
    pub fn met(self, p: &Profile) -> bool {
        let (have, want) = self.progress(p);
        have >= want
    }

    /// (have, want)
    pub fn progress(self, p: &Profile) -> (u32, u32) {
        let t = p.tally();
        match self {
            Need::Free => (1, 1),
            Need::Medals(n) => (t.medals, n),
            Need::Golds(n) => (t.golds, n),
            Need::Platinums(n) => (t.platinums, n),
            Need::Relics(n) => (t.relics, n),
            Need::World(w) => (t.worlds[w as usize], crate::campaign::LEVELS_PER_WORLD as u32),
            Need::Marathons(n) => (p.marathons.iter().filter(|m| **m > 0).count() as u32, n),
            Need::Falls(n) => (p.falls, n),
            Need::Far(n) => ((p.metres / 1000.0) as u32, n),
            Need::Wins(n) => (p.wins, n),
            Need::Built(n) => (p.built, n),
            Need::Everything => (t.platinums, crate::campaign::all().len() as u32),
        }
    }

    pub fn text(self) -> String {
        match self {
            Need::Free => "YOURS FROM THE START".into(),
            Need::Medals(n) => format!("EARN {n} MEDALS"),
            Need::Golds(n) => format!("EARN GOLD ON {n} LEVELS"),
            Need::Platinums(n) => format!("EARN PLATINUM ON {n} LEVELS"),
            Need::Relics(1) => "FIND A HIDDEN RELIC".into(),
            Need::Relics(n) => format!("FIND {n} HIDDEN RELICS"),
            Need::World(w) => format!("FINISH EVERY LEVEL OF {}", crate::campaign::WORLDS[w as usize].name),
            Need::Marathons(1) => "FINISH A MARATHON".into(),
            Need::Marathons(n) => format!("FINISH THE MARATHON OF {n} WORLDS"),
            Need::Falls(n) => format!("FALL OFF {n} TIMES"),
            Need::Far(n) => format!("ROLL {n} KILOMETERS"),
            Need::Wins(1) => "WIN A RACE AGAINST A FRIEND".into(),
            Need::Wins(n) => format!("WIN {n} RACES AGAINST FRIENDS"),
            Need::Built(1) => "BUILD A LEVEL AND BEAT IT".into(),
            Need::Built(n) => format!("BUILD AND BEAT {n} LEVELS"),
            Need::Everything => "PLATINUM ON EVERY LEVEL".into(),
        }
    }
}

pub struct Design {
    pub name: &'static str,
    pub need: Need,
    /// The color it glows, trails sparks and shows up as on the map.
    pub color: Vec3,
    /// How much light it throws (0 = none).
    pub light: f32,
}

const fn d(name: &'static str, need: Need, color: [f32; 3], light: f32) -> Design {
    Design { name, need, color: Vec3::new(color[0], color[1], color[2]), light }
}

pub const DESIGNS: [Design; 32] = [
    d("CAT'S EYE", Need::Free, [0.25, 0.60, 1.0], 0.0),
    d("SWIRL", Need::Free, [1.0, 0.25, 0.25], 0.0),
    d("STEELIE", Need::Free, [0.8, 0.85, 0.95], 0.0),
    d("BEACH BALL", Need::Medals(3), [1.0, 0.8, 0.2], 0.0),
    d("JADE", Need::Medals(6), [0.2, 0.9, 0.5], 0.0),
    d("HAZARD", Need::Falls(25), [1.0, 0.8, 0.05], 0.0),
    d("EIGHT BALL", Need::Medals(10), [0.7, 0.7, 0.8], 0.0),
    d("TERRA", Need::World(0), [0.3, 0.6, 1.0], 0.0),
    d("WATERMELON", Need::Relics(1), [0.3, 0.9, 0.3], 0.0),
    d("TIGER'S EYE", Need::Medals(16), [1.0, 0.6, 0.15], 0.0),
    d("GRID RUNNER", Need::World(1), [0.05, 0.9, 1.0], 1.0),
    d("PIXEL PAL", Need::Built(1), [1.0, 0.85, 0.1], 0.0),
    d("FROSTBITE", Need::World(2), [0.6, 0.9, 1.0], 0.3),
    d("CARRARA", Need::Medals(24), [1.0, 0.85, 0.5], 0.0),
    d("EYEBALL", Need::Relics(5), [0.9, 0.2, 0.2], 0.0),
    d("DISCO", Need::Wins(1), [0.9, 0.7, 1.0], 0.0),
    d("MAGMA", Need::World(3), [1.0, 0.35, 0.05], 1.2),
    d("CIRCUIT", Need::Marathons(1), [0.2, 1.0, 0.5], 0.5),
    d("SOAP BUBBLE", Need::Medals(34), [0.9, 0.7, 1.0], 0.0),
    d("CLOCKWORK", Need::Relics(10), [1.0, 0.7, 0.3], 0.0),
    d("GALAXY", Need::World(4), [0.7, 0.4, 1.0], 0.5),
    d("PUMPKIN", Need::Falls(200), [1.0, 0.5, 0.05], 0.9),
    d("RINGED GIANT", Need::Far(42), [0.9, 0.7, 0.45], 0.0),
    d("OPAL", Need::Medals(48), [0.7, 0.9, 1.0], 0.2),
    d("GOLD", Need::Golds(12), [1.0, 0.72, 0.2], 0.0),
    d("PLASMA", Need::Relics(18), [0.8, 0.4, 1.0], 1.3),
    d("RAINBOW", Need::Medals(70), [1.0, 1.0, 1.0], 0.4),
    d("HOLOGRAM", Need::Marathons(3), [0.2, 0.9, 1.0], 0.8),
    d("PLATINUM", Need::Platinums(10), [0.85, 0.95, 1.0], 0.2),
    d("LITTLE SUN", Need::Medals(110), [1.0, 0.75, 0.3], 2.0),
    d("BLACK HOLE", Need::Relics(35), [1.0, 0.55, 0.2], 0.8),
    d("PRISM", Need::Everything, [1.0, 1.0, 1.0], 1.0),
];

pub struct TrailDesign {
    pub name: &'static str,
    pub need: Need,
}

const fn t(name: &'static str, need: Need) -> TrailDesign {
    TrailDesign { name, need }
}

pub const TRAILS: [TrailDesign; 12] = [
    t("NONE", Need::Free),
    t("RIBBON", Need::Free),
    t("EMBERS", Need::Medals(5)),
    t("FROST", Need::Medals(12)),
    t("NEON", Need::Golds(3)),
    t("BUBBLES", Need::Relics(3)),
    t("CONFETTI", Need::Wins(3)),
    t("LEAVES", Need::Relics(8)),
    t("STARDUST", Need::Medals(40)),
    t("LIGHTNING", Need::Golds(20)),
    t("RAINBOW", Need::Medals(80)),
    t("COMET", Need::Platinums(20)),
];

fn hue(h: f32) -> Vec3 {
    let f = |n: f32| (0.5 + 0.5 * ((h + n) * TAU).cos()).powf(1.4);
    Vec3::new(f(0.0), f(0.667), f(0.333))
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One spot of a marble's surface.
#[derive(Clone, Copy)]
struct Spot {
    color: Vec3,
    rough: f32,
    metal: f32,
    glow: Vec3,
}

/// `p`: the spot as a direction from the middle; `u`, `v`: round and down it.
fn spot(design: usize, p: Vec3, u: f32, v: f32) -> Spot {
    let c = Vec3::new;
    let plain = |color: Vec3| Spot { color, rough: 0.12, metal: 0.0, glow: Vec3::ZERO };
    // Distance (as an angle) from the nearest pole-to-pole line of n.
    let meridian = |n: f32| ((u * n).fract() - 0.5).abs() / n * TAU * (v * PI).sin();
    match design {
        0 => {
            // A cat's eye, but solid enough to follow at speed: hot vanes in bright blue glass.
            let k = (u * 4.0 + 0.35 * (v * PI).cos() + 0.03 * fbm(p * 3.0, 2, 3)).fract();
            let vane = ease(0.0, 0.05, k) * ease(0.46, 0.41, k);
            let core = ease(0.10, 0.15, k) * ease(0.36, 0.31, k);
            let hot = c(1.0, 0.92, 0.75).lerp(c(1.0, 0.33, 0.02), core);
            let color = c(0.02, 0.20, 0.95).lerp(hot, vane);
            Spot { color, rough: 0.08, metal: 0.0, glow: color * 0.30 }
        }
        1 => {
            // Toothpaste: bands wound round and stirred.
            let k = (u + p.y * 0.55 + 0.13 * fbm(p * 2.0, 3, 4)) * 3.0;
            let t = k.fract();
            plain(match (k.floor() as i32).rem_euclid(3) {
                0 => c(0.85, 0.05, 0.05),
                1 => c(0.92, 0.90, 0.86),
                _ => c(0.06, 0.16, 0.70),
            }.lerp(c(0.92, 0.90, 0.86), ease(0.88, 1.0, t)))
        }
        2 => Spot { color: Vec3::splat(0.86) * (1.0 - 0.10 * ease(0.60, 0.75, fbm(p * 5.0, 6, 4))), rough: 0.06 + 0.05 * fbm(p * 9.0, 5, 3), metal: 1.0, glow: Vec3::ZERO },
        3 => {
            let i = (u * 6.0) as usize % 6;
            let cap = p.y.abs() > 0.955;
            let color = if cap { Vec3::splat(0.95) } else { [c(0.95, 0.12, 0.10), Vec3::splat(0.95), c(0.05, 0.30, 0.90), Vec3::splat(0.95), c(1.0, 0.72, 0.03), Vec3::splat(0.95)][i] };
            Spot { rough: 0.35, ..plain(color * if meridian(6.0) < 0.012 { 0.75 } else { 1.0 }) }
        }
        4 => {
            let n = fbm(p * 2.2 + fbm(p * 1.4, 8, 3) * 1.8, 7, 5);
            let vein = ease(0.045, 0.0, (n - 0.5).abs());
            plain(c(0.01, 0.20, 0.09).lerp(c(0.12, 0.62, 0.32), ease(0.3, 0.72, n)).lerp(c(0.55, 0.92, 0.65), vein * 0.6))
        }
        5 => {
            let k = ((u * 8.0 + p.y * 2.6).fract() < 0.5) as i32;
            Spot { rough: 0.4, ..plain(if k == 0 { c(1.0, 0.68, 0.0) } else { Vec3::splat(0.015) }) }
        }
        6 => {
            let face = p.dot(Vec3::Z).max(p.dot(Vec3::NEG_Z));
            let q = if p.z > 0.0 { Vec2::new(p.x, p.y) } else { Vec2::new(-p.x, p.y) };
            let ring = |at: Vec2, r: f32| ((q - at).length() - r).abs() < 0.045;
            let eight = face > 0.8 && (ring(Vec2::new(0.0, 0.10), 0.085) || ring(Vec2::new(0.0, -0.105), 0.105));
            plain(if face > 0.90 && !eight { Vec3::splat(0.93) } else { Vec3::splat(0.008) })
        }
        7 => {
            let land = fbm(p * 1.9 + 11.0, 12, 6);
            let cloud = ease(0.52, 0.70, fbm(p * 2.6 + Vec3::Y * 9.0, 13, 5));
            let ice = ease(0.80, 0.90, p.y.abs() + 0.12 * land);
            let ground = c(0.05, 0.30, 0.05).lerp(c(0.50, 0.36, 0.16), ease(0.54, 0.68, land)).lerp(c(0.02, 0.16, 0.03), ease(0.4, 0.8, fbm(p * 6.0, 15, 3)));
            let wet = land < 0.51;
            let base = if wet { c(0.005, 0.045, 0.22).lerp(c(0.02, 0.22, 0.42), ease(0.42, 0.51, land)) } else { ground };
            Spot { color: base.lerp(Vec3::splat(0.92), ice.max(cloud * 0.9)), rough: if wet && cloud < 0.3 { 0.12 } else { 0.7 }, metal: 0.0, glow: Vec3::ZERO }
        }
        8 => {
            let k = meridian(9.0) + 0.16 * (fbm(p * 5.0, 17, 4) - 0.5);
            plain(c(0.01, 0.13, 0.02).lerp(c(0.22, 0.56, 0.10), ease(0.05, 0.13, k)))
        }
        9 => {
            let n = fbm(Vec3::new(p.x * 1.2, p.y * 5.0, p.z * 1.2) + fbm(p * 1.6, 19, 3) * 1.8, 18, 5);
            let sheen = (n * 21.0).sin() * 0.5 + 0.5;
            Spot { color: c(0.10, 0.03, 0.005).lerp(c(0.92, 0.50, 0.08), sheen.powi(2) * ease(0.25, 0.7, n)), rough: 0.15, metal: 0.35, glow: Vec3::ZERO }
        }
        10 => {
            let line = meridian(12.0).min(((v * 9.0).fract() - 0.5).abs() / 9.0 * PI);
            let k = ease(0.030, 0.012, line);
            Spot { color: Vec3::splat(0.012), rough: 0.10, metal: 0.6, glow: c(0.03, 0.85, 1.0) * k * 6.0 }
        }
        11 => {
            // A friendly face, sixteen pixels across.
            let q = (Vec2::new(p.x, p.y) * 9.0).floor();
            let front = p.z.abs() > 0.4;
            let dark = front && matches!((q.x as i32, q.y as i32), (-3, 2) | (-3, 3) | (2, 2) | (2, 3) | (-4, -2) | (3, -2) | (-3, -3) | (2, -3) | (-2..=1, -4));
            Spot { rough: 0.5, ..plain(if dark { Vec3::splat(0.02) } else { c(1.0, 0.72, 0.04) * if (q.x as i32 + q.y as i32) % 2 == 0 { 1.0 } else { 0.92 } }) }
        }
        12 => {
            let crack = ease(0.05, 0.0, (fbm(p * 3.0, 21, 4) - 0.5).abs());
            Spot { color: c(0.55, 0.80, 0.95), rough: 0.08 + 0.4 * crack, metal: 0.0, glow: c(0.25, 0.6, 0.9) * crack * 0.5 }
        }
        13 => {
            let n = fbm(p * 1.7 + fbm(p * 2.3, 24, 5) * 1.6, 23, 5);
            let vein = ease(0.030, 0.004, (n - 0.5).abs());
            let grey = ease(0.12, 0.0, (fbm(p * 2.4 + 5.0, 25, 5) - 0.5).abs()) * 0.35;
            Spot { color: (Vec3::splat(0.90) * (1.0 - grey)).lerp(c(1.0, 0.66, 0.20), vein), rough: 0.08 + 0.1 * vein, metal: vein, glow: Vec3::ZERO }
        }
        14 => {
            let a = p.dot(Vec3::Z).clamp(-1.0, 1.0).acos();
            let round = p.y.atan2(p.x);
            let color = if a < 0.20 {
                Vec3::splat(0.004)
            } else if a < 0.52 {
                c(0.02, 0.22, 0.42).lerp(c(0.20, 0.65, 0.75), fbm(Vec3::new(round.cos() * 9.0, round.sin() * 9.0, a * 1.5), 27, 3)) * if a > 0.48 { 0.3 } else { 1.0 }
            } else {
                let vein = ease(0.05, 0.0, (fbm(p * 3.2, 28, 5) - 0.5).abs()) * ease(0.6, 2.4, a);
                c(0.92, 0.88, 0.84).lerp(c(0.75, 0.05, 0.04), vein * 0.85)
            };
            plain(color)
        }
        15 => {
            let (rows, row) = (18.0, (v * 18.0).floor());
            let around = ((((row + 0.5) / rows) * PI).sin() * 36.0).round().max(4.0);
            let (fu, fv) = ((u * around).fract(), (v * rows).fract());
            let gap = fu.min(1.0 - fu).min(fv).min(1.0 - fv) < 0.07;
            let tint = noise(Vec3::new((u * around).floor() + 0.5, row + 0.5, 0.5) * 3.3, 29);
            Spot { color: if gap { Vec3::splat(0.03) } else { Vec3::splat(0.75).lerp(hue(tint * 3.0), 0.35) * (0.6 + 0.4 * tint) }, rough: if gap { 0.7 } else { 0.03 + 0.12 * tint }, metal: 1.0, glow: Vec3::ZERO }
        }
        16 => {
            let n = fbm(p * 2.4, 31, 5);
            let crack = ease(0.075, 0.0, (n - 0.5).abs());
            Spot { color: c(0.03, 0.02, 0.02) * (0.6 + fbm(p * 9.0, 32, 3)), rough: 0.85, metal: 0.0, glow: c(1.0, 0.24, 0.02) * crack.powi(2) * 7.0 + c(0.25, 0.02, 0.0) * ease(0.2, 0.0, (n - 0.5).abs()) }
        }
        17 => {
            // Traces between pads on a grid that follows the ball.
            let (rows, cols) = (14.0, 28.0);
            let (gu, gv) = (u * cols, v * rows);
            let cell = Vec3::new(gu.floor() + 0.5, gv.floor() + 0.5, 0.5);
            let k = noise(cell * 5.7, 33);
            let (fu, fv) = (gu.fract() - 0.5, gv.fract() - 0.5);
            let on = if k < 0.35 { fu.abs() < 0.07 } else if k < 0.7 { fv.abs() < 0.07 } else if k < 0.85 { (fu - fv).abs() < 0.10 } else { Vec2::new(fu, fv).length() < 0.24 };
            let live = noise(cell * 1.1 + 40.0, 34) > 0.52;
            Spot { color: if on { c(0.9, 0.62, 0.2) } else { c(0.005, 0.06, 0.025) }, rough: 0.3, metal: on as i32 as f32, glow: if on && live { c(0.1, 1.0, 0.4) * 3.0 } else { Vec3::ZERO } }
        }
        18 | 23 | 27 | 31 => {
            // Films: the color runs with thickness.
            let n = fbm(p * 1.6 + fbm(p * 2.0, 36, 3) * 1.2, 35, 4);
            match design {
                23 => {
                    let flake = noise(p * 11.0, 37);
                    let k = ease(0.50, 0.80, flake);
                    Spot { color: Vec3::splat(0.78).lerp(hue(n * 4.0 + flake), 0.55), rough: 0.08, metal: 0.1, glow: hue(n * 5.0 + flake * 2.0) * k * 0.7 }
                }
                27 => {
                    let line = if (v * 60.0).fract() < 0.35 { 1.0 } else { 0.15 };
                    let grid = ease(0.035, 0.01, meridian(10.0));
                    Spot { color: Vec3::ZERO, rough: 0.2, metal: 0.0, glow: c(0.05, 0.75, 1.0) * (line * 0.6 + grid * 2.5) }
                }
                31 => Spot { color: hue(n * 3.0 + p.y), rough: 0.02, metal: 1.0, glow: hue(n * 3.0 + p.y + 0.1) * ease(0.62, 0.72, fbm(p * 4.0, 38, 4)) * 4.0 },
                _ => Spot { color: hue(n * 4.0 + p.y * 0.7), rough: 0.02, metal: 0.0, glow: hue(n * 4.0 + p.y * 0.7) * 0.25 },
            }
        }
        20 => {
            let d = Vec2::new(p.x, p.z);
            let arm = ((p.z.atan2(p.x) * 2.0 + d.length() * 7.0).sin() * 0.5 + 0.5) * ease(1.0, 0.1, p.y.abs() * 1.6);
            let dust = fbm(p * 3.0, 41, 5);
            let star = noise(p * 34.0, 42);
            let glow = c(0.45, 0.12, 0.75).lerp(c(0.15, 0.35, 0.95), dust) * arm * dust * 1.7 + c(1.0, 0.75, 0.5) * ease(0.35, 0.0, d.length()) * 1.4 + Vec3::splat(5.0) * ease(0.86, 0.95, star);
            Spot { color: c(0.01, 0.005, 0.03), rough: 0.05, metal: 0.0, glow }
        }
        21 => {
            let rib = meridian(9.0);
            let q = Vec2::new(p.x, p.y);
            let tri = |at: Vec2, s: f32, up: f32| {
                let r = (q - at) / s;
                let y = r.y * up;
                y > -0.5 && y < 1.0 - r.x.abs() * 1.7
            };
            let mouth = q.y < -0.13 && q.y > -0.46 + 0.35 * q.x * q.x && q.x.abs() < 0.55 && !((q.x * 5.0).fract().abs() < 0.35 && q.y > -0.24);
            let cut = p.z > 0.25 && (tri(Vec2::new(-0.30, 0.18), 0.19, 1.0) || tri(Vec2::new(0.30, 0.18), 0.19, 1.0) || tri(Vec2::new(0.0, 0.0), 0.10, 1.0) || mouth);
            Spot { color: c(0.90, 0.28, 0.01) * (0.45 + 0.55 * ease(0.0, 0.12, rib)), rough: 0.45, metal: 0.0, glow: if cut { c(1.0, 0.62, 0.08) * 6.0 } else { Vec3::ZERO } }
        }
        22 => {
            let k = fbm(Vec3::new(p.x * 0.4, p.y * 8.0 + 0.5 * fbm(p * 3.0, 44, 3), p.z * 0.4), 43, 4);
            Spot { rough: 0.5, ..plain(c(0.45, 0.25, 0.12).lerp(c(0.95, 0.80, 0.55), ease(0.25, 0.75, k))) }
        }
        24 => Spot { color: c(1.0, 0.66, 0.22), rough: 0.10 + 0.10 * fbm(p * 7.0, 45, 3), metal: 1.0, glow: Vec3::ZERO },
        26 => Spot { rough: 0.1, glow: hue(u + p.y * 0.5) * 0.5, ..plain(hue(u + p.y * 0.5)) },
        28 => {
            let ring = ease(0.02, 0.008, (((v * 8.0).fract()) - 0.5).abs() / 8.0 * PI);
            Spot { color: c(0.88, 0.93, 1.0), rough: 0.04 + 0.35 * ring, metal: 1.0, glow: c(0.4, 0.8, 1.0) * ring * 1.6 }
        }
        29 => {
            let n = fbm(p * 3.0 + fbm(p * 5.0, 47, 3), 46, 5);
            Spot { color: c(1.0, 0.5, 0.1), rough: 1.0, metal: 0.0, glow: c(1.0, 0.24, 0.02).lerp(c(1.0, 0.82, 0.35), ease(0.35, 0.65, n)) * (2.0 + 7.0 * ease(0.4, 0.7, n)) }
        }
        30 => Spot { color: Vec3::ZERO, rough: 1.0, metal: 0.0, glow: Vec3::ZERO },
        _ => plain(Vec3::splat(0.8)),
    }
}

fn sphere(radius: f32) -> Mesh {
    let mut p = Patch::new(Skin::Trim);
    const N: usize = 48;
    const M: usize = 32;
    for j in 0..=M {
        for i in 0..=N {
            let (u, v) = (i as f32 / N as f32, j as f32 / M as f32);
            let d = direction(u, v);
            p.positions.push(d * radius);
            p.normals.push(d);
            p.uvs.push(Vec2::new(u, v));
        }
    }
    let w = N as u32 + 1;
    for j in 0..M as u32 {
        for i in 0..N as u32 {
            let a = j * w + i;
            if j > 0 {
                p.indices.extend([a, a + w, a + 1]);
            }
            if j + 1 < M as u32 {
                p.indices.extend([a + 1, a + w, a + w + 1]);
            }
        }
    }
    p.mesh()
}

fn direction(u: f32, v: f32) -> Vec3 {
    let (a, b) = (u * TAU, v * PI);
    Vec3::new(a.cos() * b.sin(), b.cos(), -a.sin() * b.sin())
}

#[derive(Resource, Default)]
pub struct Wardrobe {
    skins: HashMap<usize, Handle<StandardMaterial>>,
    ball: Handle<Mesh>,
    shell: Handle<Mesh>,
    glass: HashMap<u32, Handle<StandardMaterial>>,
}

pub fn open(mut wardrobe: ResMut<Wardrobe>, mut meshes: ResMut<Assets<Mesh>>) {
    wardrobe.ball = meshes.add(sphere(0.5));
    wardrobe.shell = meshes.add(sphere(0.499));
}

/// Turns by itself inside a marble or round it.
#[derive(Component)]
pub struct Whirl(pub Vec3, pub f32);

pub struct Tailor<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub wardrobe: &'a mut Wardrobe,
    pub kit: &'a mut Kit,
    pub materials: &'a mut Assets<StandardMaterial>,
    pub images: &'a mut Assets<Image>,
}

impl Tailor<'_, '_, '_> {
    fn skin(&mut self, design: usize) -> Handle<StandardMaterial> {
        let (materials, images) = (&mut *self.materials, &mut *self.images);
        self.wardrobe
            .skins
            .entry(design)
            .or_insert_with(|| {
                const N: usize = 512;
                let rows: Vec<Vec<Spot>> = std::thread::scope(|scope| {
                    let hands: Vec<_> = (0..4).map(|k| scope.spawn(move || (k * N / 4..(k + 1) * N / 4).map(|y| (0..N).map(|x| {
                        let (u, v) = ((x as f32 + 0.5) / N as f32, (y as f32 + 0.5) / N as f32);
                        spot(design, direction(u, v), u, v)
                    }).collect()).collect::<Vec<Vec<Spot>>>())).collect();
                    hands.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
                });
                let peak = rows.iter().flatten().map(|s| s.glow.max_element()).fold(0.0, f32::max);
                let (mut color, mut rough, mut glow) = (Vec::new(), Vec::new(), Vec::new());
                let byte = |f: f32| (f.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                let srgb = |f: f32| byte(if f <= 0.003_130_8 { f * 12.92 } else { 1.055 * f.powf(1.0 / 2.4) - 0.055 });
                for s in rows.iter().flatten() {
                    color.extend([srgb(s.color.x), srgb(s.color.y), srgb(s.color.z), 255]);
                    rough.extend([255, byte(s.rough), byte(s.metal), 255]);
                    let g = s.glow / peak.max(0.001);
                    glow.extend([srgb(g.x), srgb(g.y), srgb(g.z), 255]);
                }
                let shiny = !matches!(design, 16 | 29 | 30 | 11);
                let film = matches!(design, 18 | 27);
                materials.add(StandardMaterial {
                    base_color: Color::WHITE.with_alpha(if film { 0.28 } else { 1.0 }),
                    base_color_texture: Some(images.add(look::with_mips(color, N, TextureFormat::Rgba8UnormSrgb))),
                    metallic: 1.0,
                    perceptual_roughness: 1.0,
                    metallic_roughness_texture: Some(images.add(look::with_mips(rough, N, TextureFormat::Rgba8Unorm))),
                    emissive: LinearRgba::rgb(peak, peak, peak),
                    emissive_texture: (peak > 0.0).then(|| images.add(look::with_mips(glow, N, TextureFormat::Rgba8UnormSrgb))),
                    clearcoat: if shiny { 1.0 } else { 0.0 },
                    clearcoat_perceptual_roughness: 0.03,
                    alpha_mode: if film { AlphaMode::Blend } else { AlphaMode::Opaque },
                    ..default()
                })
            })
            .clone()
    }

    fn glass(&mut self, tint: Vec3, alpha: f32) -> Handle<StandardMaterial> {
        let key = (tint.x * 99.0) as u32 * 1_000_000 + (tint.y * 99.0) as u32 * 10_000 + (tint.z * 99.0) as u32 * 100 + (alpha * 99.0) as u32;
        let materials = &mut *self.materials;
        self.wardrobe
            .glass
            .entry(key)
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::linear_rgba(tint.x, tint.y, tint.z, alpha),
                    perceptual_roughness: 0.03,
                    reflectance: 0.9,
                    clearcoat: 1.0,
                    clearcoat_perceptual_roughness: 0.02,
                    alpha_mode: AlphaMode::Blend,
                    ..default()
                })
            })
            .clone()
    }

    /// Puts a marble's looks under `body`. `layers`: who sees it.
    pub fn dress(&mut self, body: Entity, design: usize, layers: &RenderLayers) {
        let design = design.min(DESIGNS.len() - 1);
        self.commands.entity(body).despawn_related::<Children>();
        let info = &DESIGNS[design];
        let (ball, shell) = (self.wardrobe.ball.clone(), self.wardrobe.shell.clone());
        let mut parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Transform, bool, Option<Whirl>)> = Vec::new();
        let flat = Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2));
        match design {
            12 => {
                let core = self.kit.glow(self.materials, Vec3::new(0.45, 0.85, 1.0), 1.5);
                for i in 0..7 {
                    let turned = Quat::from_rotation_y(i as f32 * 2.4) * Quat::from_rotation_z(i as f32 * 1.1);
                    parts.push((self.kit.cone.clone(), core.clone(), Transform::from_rotation(turned) * put(0.0, 0.15, 0.0) * size(0.13, 0.34, 0.13), false, None));
                }
                parts.push((shell, self.glass(Vec3::new(0.65, 0.88, 1.0), 0.30), Transform::default(), true, None));
            }
            19 => {
                let brass = self.kit.paint(self.materials, Vec3::new(0.95, 0.58, 0.20), 1.0, 0.28);
                let steel = self.kit.paint(self.materials, Vec3::new(0.75, 0.76, 0.80), 1.0, 0.25);
                for (i, (at, r, m, s)) in [(Vec3::new(0.0, 0.0, 0.10), 0.26, &brass, 1.0), (Vec3::new(0.19, 0.17, 0.0), 0.15, &steel, -1.7), (Vec3::new(-0.20, 0.12, -0.02), 0.13, &brass, -2.0), (Vec3::new(0.02, -0.22, -0.08), 0.18, &steel, -1.4)].into_iter().enumerate() {
                    let whirl = Whirl(Vec3::Z, s);
                    parts.push((self.kit.torus.clone(), m.clone(), Transform::from_translation(at) * flat * size(r * 0.8, r * 1.4, r * 0.8), false, None));
                    for k in 0..4 {
                        parts.push((self.kit.cube.clone(), m.clone(), Transform::from_translation(at) * Transform::from_rotation(Quat::from_rotation_z(k as f32 * PI / 4.0 + i as f32)) * size(r * 2.0, r * 0.17, 0.035), false, Some(Whirl(whirl.0, whirl.1))));
                    }
                }
                parts.push((shell, self.glass(Vec3::new(1.0, 0.93, 0.80), 0.12), Transform::default(), true, None));
            }
            25 => {
                let (core, bolt) = (self.kit.glow(self.materials, Vec3::new(1.0, 0.6, 1.0), 9.0), self.kit.glow(self.materials, Vec3::new(0.65, 0.35, 1.0), 9.0));
                parts.push((self.kit.ball.clone(), core, size(0.16, 0.16, 0.16), true, None));
                for i in 0..9 {
                    let turned = Quat::from_rotation_y(i as f32 * 2.4) * Quat::from_rotation_z(i as f32 * 0.9);
                    parts.push((self.kit.cone.clone(), bolt.clone(), Transform::from_rotation(turned) * put(0.0, 0.23, 0.0) * size(0.035, 0.46, 0.035), true, Some(Whirl(Vec3::new((i as f32).sin(), 1.0, (i as f32).cos()).normalize(), 1.0 + i as f32 * 0.4))));
                }
                parts.push((shell, self.glass(Vec3::new(0.80, 0.70, 1.0), 0.14), Transform::default(), true, None));
            }
            18 => {
                parts.push((ball, self.skin(design), Transform::default(), true, None));
                parts.push((shell, self.glass(Vec3::ONE, 0.05), Transform::default(), true, None));
            }
            22 => {
                parts.push((ball, self.skin(design), size(0.72, 0.72, 0.72), false, None));
                let ring = self.kit.paint(self.materials, Vec3::new(0.85, 0.68, 0.45), 0.2, 0.5);
                for r in [0.42, 0.47] {
                    parts.push((self.kit.thin_torus.clone(), ring.clone(), Transform::from_rotation(Quat::from_rotation_x(0.3)) * size(r, r * 0.4, r), false, None));
                }
                parts.push((shell, self.glass(Vec3::ONE, 0.06), Transform::default(), true, None));
            }
            30 => {
                parts.push((ball, self.skin(design), size(0.70, 0.70, 0.70), false, None));
                for (r, c, s) in [(0.40, Vec3::new(1.0, 0.75, 0.35), 9.0), (0.445, Vec3::new(1.0, 0.42, 0.10), 6.0), (0.485, Vec3::new(0.8, 0.2, 0.05), 3.0)] {
                    let m = self.kit.glow(self.materials, c, s);
                    parts.push((self.kit.thin_torus.clone(), m, size(r, r * 0.25, r), true, Some(Whirl(Vec3::Y, 2.0))));
                }
                parts.push((shell, self.glass(Vec3::new(0.5, 0.4, 0.6), 0.08), Transform::default(), true, None));
            }
            _ => parts.push((ball, self.skin(design), Transform::default(), false, None)),
        }
        for (mesh, material, at, ghostly, whirl) in parts {
            let mut e = self.commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), at, layers.clone(), ChildOf(body)));
            if ghostly {
                e.insert(NotShadowCaster);
            }
            if let Some(whirl) = whirl {
                e.insert(whirl);
            }
        }
        // Glass still throws a shadow.
        if matches!(design, 12 | 18 | 19 | 25 | 22 | 30) {
            // (On a layer no camera looks at, but lights do.)
            let clear = self.kit.paint(self.materials, Vec3::ONE, 0.0, 0.5);
            self.commands.entity(body).with_child((Mesh3d(self.kit.rough_ball.clone()), MeshMaterial3d(clear), Transform::from_scale(Vec3::splat(0.86)), RenderLayers::layer(5)));
        }
        // Outlined twice, light then dark, so it stands out from any floor. (How thick is a setting.)
        for (thick, c) in [(0.09, Vec3::splat(0.95)), (0.15, Vec3::splat(0.012))] {
            let line = self.kit.cached_public(self.materials, &format!("outline {thick}"), || StandardMaterial { base_color: look::color(c), unlit: true, fog_enabled: false, cull_mode: Some(Face::Front), ..default() });
            let mesh = self.wardrobe.shell.clone();
            self.commands.entity(body).with_child((Outline(thick), Mesh3d(mesh), MeshMaterial3d(line), Transform::from_scale(Vec3::ZERO), NotShadowCaster, layers.clone()));
        }
        // Every marble lights its own way a little.
        let light = info.light.max(0.35);
        self.commands.entity(body).with_child((OwnLight, PointLight { color: look::color(info.color.lerp(Vec3::ONE, 0.4)), intensity: light * 60_000.0, range: 9.0, radius: 0.4, ..default() }, Transform::default(), crate::stage::all_layers()));
    }

    /// The see-through marble of a recorded run.
    pub fn ghost(&mut self, body: Entity, color: Vec3, layers: &RenderLayers) {
        let veil = self.kit.veil(self.materials, color, 0.22);
        let ball = self.wardrobe.ball.clone();
        self.commands.entity(body).with_child((Mesh3d(ball), MeshMaterial3d(veil), Transform::default(), NotShadowCaster, layers.clone()));
        let ring = self.kit.veil(self.materials, color, 0.9);
        let torus = self.kit.thin_torus.clone();
        self.commands.entity(body).with_child((Mesh3d(torus), MeshMaterial3d(ring), Transform::from_scale(Vec3::splat(0.5)), NotShadowCaster, layers.clone()));
    }
}

/// A line round a marble, this thick at full strength.
#[derive(Component)]
pub struct Outline(f32);

#[derive(Component)]
pub struct OwnLight;

/// How marbles stand out is up to the player.
pub fn stand_out(settings: Res<Settings>, mut lines: Query<(Ref<Outline>, &mut Transform, &mut Visibility), Without<OwnLight>>, mut lights: Query<(Ref<OwnLight>, &mut Visibility), Without<Outline>>) {
    let seen = |on| if on { Visibility::Inherited } else { Visibility::Hidden };
    for (line, mut at, mut see) in &mut lines {
        if settings.is_changed() || line.is_added() {
            at.scale = Vec3::splat(1.0 + line.0 * settings.outline);
            *see = seen(settings.outline > 0.01);
        }
    }
    for (light, mut see) in &mut lights {
        if settings.is_changed() || light.is_added() {
            *see = seen(settings.marble_light);
        }
    }
}

pub fn whirl(time: Res<Time>, mut things: Query<(&Whirl, &mut Transform)>) {
    for (w, mut at) in &mut things {
        let turn = Quat::from_axis_angle(w.0, w.1 * time.delta_secs());
        at.rotation = turn * at.rotation;
        at.translation = turn * at.translation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_design_paints_and_can_be_won() {
        for design in 0..DESIGNS.len() {
            for i in 0..200 {
                let (u, v) = (i as f32 * 0.377 % 1.0, i as f32 * 0.713 % 1.0);
                let s = spot(design, direction(u, v), u, v);
                assert!(s.color.is_finite() && s.glow.is_finite() && s.rough.is_finite(), "{}", DESIGNS[design].name);
            }
        }
        let levels = crate::campaign::all().len() as u32;
        let relics = crate::campaign::all().iter().filter(|e| e.level.has(crate::level::Kind::Relic)).count() as u32;
        for need in DESIGNS.iter().map(|d| d.need).chain(TRAILS.iter().map(|t| t.need)) {
            match need {
                Need::Medals(n) => assert!(n <= levels * 4),
                Need::Golds(n) | Need::Platinums(n) => assert!(n <= levels),
                Need::Relics(n) => assert!(n <= relics, "{n} relics of {relics}"),
                _ => {}
            }
        }
    }
}
