//! Smooth chance: value noise over a plane ([`value`], [`fbm`]) and through space ([`value3`]),
//! and [`smooth`], the curve under it.

use glam::Vec3;

fn hash(seed: u64, x: i32, z: i32) -> f32 {
    let mut h = seed ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (z as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h = (h ^ (h >> 31)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h ^= h >> 32;
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// From 0 to 1 with no corner at either end.
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Value noise in `[-1, 1]`, one feature per unit.
pub fn value(seed: u64, x: f32, z: f32) -> f32 {
    let (x0, z0) = (x.floor(), z.floor());
    let (u, v) = (smooth(x - x0), smooth(z - z0));
    let (xi, zi) = (x0 as i32, z0 as i32);
    let a = hash(seed, xi, zi);
    let b = hash(seed, xi + 1, zi);
    let c = hash(seed, xi, zi + 1);
    let d = hash(seed, xi + 1, zi + 1);
    let top = a + (b - a) * u;
    let bottom = c + (d - c) * u;
    (top + (bottom - top) * v) * 2.0 - 1.0
}

/// Fractal noise in roughly `[-1, 1]`.
pub fn fbm(seed: u64, x: f32, z: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 1.0, 1.0, 0.0);
    for octave in 0..octaves {
        sum += amp * value(seed.wrapping_add(octave as u64 * 1013), x * freq, z * freq);
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

/// Chance from 0 to 1 that is always the same for the same cell: for scattering what is only
/// looked at.
pub fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (z as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// Value noise in `[-1, 1]` through space, one feature per unit.
pub fn value3(p: Vec3) -> f32 {
    let base = p.floor();
    let f = p - base;
    let f = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let (x, y, z) = (base.x as i32, base.y as i32, base.z as i32);
    let at = |i: i32, j: i32, k: i32| hash3(x + i, y + j, z + k);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let face = |k: i32| lerp(lerp(at(0, 0, k), at(1, 0, k), f.x), lerp(at(0, 1, k), at(1, 1, k), f.x), f.y);
    lerp(face(0), face(1), f.z) * 2.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_and_continuous() {
        for i in 0..500 {
            let (x, z) = (i as f32 * 0.37, i as f32 * -0.21);
            let n = fbm(42, x, z, 4);
            assert!((-1.0..=1.0).contains(&n));
            assert!((n - fbm(42, x + 0.001, z, 4)).abs() < 0.02);
        }
    }
}
