//! Six hours of the day and the weather in them: the sky, the light and the haze.

use oz_arcade::{
    easel::Air,
    prelude::*,
    sky::{fbm, stars, step},
};

fn mix(d: Vec3, low: Vec3, high: Vec3, below: Vec3) -> Vec3 {
    if d.y >= 0.0 { low.lerp(high, d.y.powf(0.55)) } else { low.lerp(below, step(0.0, 0.3, -d.y)) }
}
fn clouds(d: Vec3, seed: u32, thick: f32) -> f32 {
    if d.y < 0.01 {
        return 0.0;
    }
    let p = Vec3::new(d.x, 0.0, d.z) / (d.y + 0.14);
    step(0.62 - thick * 0.3, 0.86 - thick * 0.2, fbm(p * Vec3::new(1.0, 1.0, 1.7), seed, 5)) * step(0.01, 0.16, d.y)
}
fn sun(d: Vec3, from: Vec3, size: f32) -> f32 {
    let k = d.dot(from.normalize()).max(0.0);
    step(1.0 - size, 1.0 - size * 0.6, k) * 14.0 + k.powf(300.0) * 1.2 + k.powf(18.0) * 0.28
}

const DAWN: Vec3 = Vec3::new(-0.55, 0.24, -0.8);
const NOON: Vec3 = Vec3::new(0.5, 0.75, 0.3);
const DUSK: Vec3 = Vec3::new(0.35, 0.16, -0.92);
const MOON: Vec3 = Vec3::new(-0.4, 0.6, -0.7);

fn dawn(d: Vec3) -> Vec3 {
    let c = mix(d, Vec3::new(1.0, 0.56, 0.34), Vec3::new(0.16, 0.26, 0.58), Vec3::new(0.42, 0.34, 0.44));
    c.lerp(Vec3::new(1.0, 0.66, 0.56), clouds(d, 3, 0.7) * 0.75) + Vec3::new(1.0, 0.7, 0.4) * sun(d, DAWN, 0.0011)
}
fn noon(d: Vec3) -> Vec3 {
    let c = mix(d, Vec3::new(0.56, 0.76, 0.96), Vec3::new(0.06, 0.24, 0.66), Vec3::new(0.40, 0.50, 0.62));
    c.lerp(Vec3::splat(1.0), clouds(d, 11, 0.6) * 0.85) + Vec3::new(1.0, 0.95, 0.8) * sun(d, NOON, 0.0007)
}
fn rain(d: Vec3) -> Vec3 {
    let c = mix(d, Vec3::new(0.30, 0.35, 0.42), Vec3::new(0.11, 0.13, 0.17), Vec3::new(0.16, 0.19, 0.23));
    c * (0.75 + fbm(Vec3::new(d.x, 0.0, d.z) / (d.y.abs() + 0.2) * 1.4, 5, 4) * 0.6)
}
fn dusk(d: Vec3) -> Vec3 {
    let c = mix(d, Vec3::new(1.0, 0.30, 0.16), Vec3::new(0.10, 0.06, 0.26), Vec3::new(0.24, 0.10, 0.20));
    c.lerp(Vec3::new(0.95, 0.24, 0.34), clouds(d, 21, 0.8) * 0.6) + Vec3::new(1.0, 0.5, 0.2) * sun(d, DUSK, 0.0026) + stars(d, 0.012) * step(0.3, 0.8, d.y) * 0.5
}
fn night(d: Vec3) -> Vec3 {
    let c = mix(d, Vec3::new(0.13, 0.09, 0.20), Vec3::new(0.008, 0.012, 0.045), Vec3::new(0.05, 0.035, 0.08));
    c + stars(d, 0.03) * step(0.08, 0.4, d.y) + Vec3::new(0.10, 0.08, 0.14) * clouds(d, 31, 0.5) * 0.5 + Vec3::new(0.95, 0.95, 1.0) * (step(0.99885, 0.99895, d.dot(MOON.normalize())) * 2.5 + d.dot(MOON.normalize()).max(0.0).powf(90.0) * 0.12)
}
fn fog(d: Vec3) -> Vec3 {
    mix(d, Vec3::new(0.62, 0.64, 0.66), Vec3::new(0.46, 0.54, 0.62), Vec3::new(0.52, 0.55, 0.58)) + Vec3::new(1.0, 0.9, 0.7) * d.dot(DAWN.normalize()).max(0.0).powf(9.0) * 0.25
}

pub const HOURS: [&str; 6] = ["DAWN", "NOON", "RAIN", "DUSK", "NIGHT", "FOG"];

pub fn air(hour: u8) -> Air {
    let v = Vec3::new;
    let (sky, sun_from, sun, lux, fill, fog, fog_far): (fn(Vec3) -> Vec3, Vec3, Vec3, f32, f32, Vec3, f32) = match hour {
        0 => (dawn, DAWN, v(1.0, 0.72, 0.46), 6_500.0, 0.8, v(0.78, 0.50, 0.42), 330.0),
        1 => (noon, NOON, v(1.0, 0.95, 0.84), 9_500.0, 0.75, v(0.50, 0.66, 0.84), 520.0),
        2 => (rain, v(0.3, 0.9, 0.2), v(0.7, 0.8, 0.95), 900.0, 1.7, v(0.19, 0.22, 0.27), 130.0),
        3 => (dusk, DUSK, v(1.0, 0.48, 0.26), 5_200.0, 1.0, v(0.46, 0.17, 0.20), 260.0),
        4 => (night, MOON, v(0.55, 0.65, 1.0), 2_400.0, 8.0, v(0.055, 0.040, 0.095), 210.0),
        _ => (fog, DAWN, v(1.0, 0.9, 0.75), 1_800.0, 0.9, v(0.54, 0.57, 0.60), 62.0),
    };
    Air { name: HOURS[hour as usize % 6].into(), sky: std::sync::Arc::new(sky), sun_from, sun, lux, fill, fog, fog_far, shadow_far: 90.0 }
}

/// How many windows are lit, and how bright.
pub fn lit(hour: u8) -> (f32, f32) {
    [(0.10, 0.8), (0.0, 0.0), (0.4, 1.0), (0.35, 1.3), (0.5, 1.7), (0.25, 0.9)][hour as usize % 6]
}
