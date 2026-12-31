//! Skies and what they are made of: noise, stars, cube maps to look at and the light they cast.
//! A game says what is seen in a direction ([`sky_maps`]); everything else follows.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
};
use std::f32::consts::PI;

pub fn color(v: Vec3) -> Color {
    Color::linear_rgb(v.x, v.y, v.z)
}

// ---- Noise --------------------------------------------------------------------------------

pub fn hash(p: IVec3, seed: u32) -> f32 {
    let mut h = seed ^ (p.x as u32).wrapping_mul(0x8da6_b343) ^ (p.y as u32).wrapping_mul(0xd816_3841) ^ (p.z as u32).wrapping_mul(0xcb1a_b31f);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

pub fn noise(p: Vec3, seed: u32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let f = f * f * (3.0 - 2.0 * f);
    let i = cell.as_ivec3();
    let at = |x, y, z| hash(i.wrapping_add(IVec3::new(x, y, z)), seed);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let layer = |z| mix(mix(at(0, 0, z), at(1, 0, z), f.x), mix(at(0, 1, z), at(1, 1, z), f.x), f.y);
    mix(layer(0), layer(1), f.z)
}

pub fn fbm(mut p: Vec3, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut size, mut total) = (0.0, 0.5, 0.0);
    for i in 0..octaves {
        sum += noise(p, seed + i) * size;
        total += size;
        size *= 0.5;
        p = p * 2.03 + 7.1;
    }
    sum / total
}

pub fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn stars(d: Vec3, density: f32) -> Vec3 {
    let mut out = Vec3::ZERO;
    for (scale, bright) in [(70.0, 1.0), (130.0, 0.45)] {
        let p = d * scale;
        let cell = p.floor().as_ivec3();
        let h = hash(cell, 5);
        if h > 1.0 - density {
            let centre = cell.as_vec3() + 0.5 + (Vec3::new(hash(cell, 6), hash(cell, 7), hash(cell, 8)) - 0.5) * 0.5;
            let k = 1.0 - (p - centre).length() * 2.6;
            if k > 0.0 {
                let tint = Vec3::new(0.8, 0.9, 1.0).lerp(Vec3::new(1.0, 0.85, 0.7), hash(cell, 9));
                out += tint * k * k * bright * (0.4 + 3.0 * hash(cell, 10).powi(3));
            }
        }
    }
    out
}

// ---- Cubemaps -----------------------------------------------------------------------------

fn face_dir(face: usize, u: f32, v: f32) -> Vec3 {
    match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    }
    .normalize()
}

fn half_float(f: f32) -> u16 {
    let bits = f.clamp(0.0, 60_000.0).to_bits();
    let exp = (bits >> 23) as i32 - 112;
    if exp <= 0 { 0 } else { ((exp as u32) << 10 | (bits >> 13 & 0x3ff)) as u16 }
}

fn cube_face(size: usize, face: usize, at: &(dyn Fn(Vec3) -> Vec3 + Sync)) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let f = |n: usize| 2.0 * (n as f32 + 0.5) / size as f32 - 1.0;
            out.push(at(face_dir(face, f(x), f(y))));
        }
    }
    out
}

/// All six faces, worked out side by side.
pub fn cube(size: usize, at: &(dyn Fn(Vec3) -> Vec3 + Sync)) -> Vec<Vec<Vec3>> {
    std::thread::scope(|scope| {
        let faces: Vec<_> = (0..6).map(|face| scope.spawn(move || cube_face(size, face, at))).collect();
        faces.into_iter().map(|f| f.join().unwrap_or_default()).collect()
    })
}

pub fn look_up(cube: &[Vec<Vec3>], size: usize, d: Vec3) -> Vec3 {
    let a = d.abs();
    let (face, u, v) = if a.x >= a.y && a.x >= a.z {
        if d.x > 0.0 { (0, -d.z / a.x, -d.y / a.x) } else { (1, d.z / a.x, -d.y / a.x) }
    } else if a.y >= a.z {
        if d.y > 0.0 { (2, d.x / a.y, d.z / a.y) } else { (3, d.x / a.y, -d.z / a.y) }
    } else if d.z > 0.0 {
        (4, d.x / a.z, -d.y / a.z)
    } else {
        (5, -d.x / a.z, -d.y / a.z)
    };
    let n = |t: f32| (((t + 1.0) * 0.5 * size as f32) as usize).min(size - 1);
    cube[face][n(v) * size + n(u)]
}

/// `levels[mip][face]`.
fn cube_image(size: usize, levels: &[Vec<Vec<Vec3>>]) -> Image {
    let mut data = Vec::new();
    for face in 0..6 {
        for level in levels {
            for c in &level[face] {
                for n in [c.x, c.y, c.z, 1.0] {
                    data.extend(half_float(n).to_le_bytes());
                }
            }
        }
    }
    let mut image = Image::new_uninit(Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: 6 }, TextureDimension::D2, TextureFormat::Rgba16Float, RenderAssetUsages::RENDER_WORLD);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels.len() as u32;
    image.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    image.sampler = ImageSampler::linear();
    image
}

/// The blurred light arriving around `d` within a lobe of this roughness.
fn blurred(source: &[Vec<Vec3>], size: usize, d: Vec3, rough: f32, samples: u32) -> Vec3 {
    let (side, up) = d.any_orthonormal_pair();
    let mut sum = Vec3::ZERO;
    let a = (rough * rough).max(1e-3);
    for i in 0..samples {
        let u = (i as f32 + 0.5) / samples as f32;
        let phi = i as f32 * 2.399_963;
        // GGX, mirrored about d: close enough to what the lookup expects.
        let cos = ((1.0 - u) / (1.0 + (a * a - 1.0) * u)).sqrt();
        let angle = (2.0 * cos.acos()).min(PI * 0.5);
        let dir = d * angle.cos() + (side * phi.cos() + up * phi.sin()) * angle.sin();
        // (Capped: a sun-sized speck would sparkle.)
        sum += look_up(source, size, dir).min(Vec3::splat(6.0));
    }
    sum / samples as f32
}

pub struct SkyMaps {
    pub sky: Image,
    pub specular: Image,
    pub diffuse: Image,
}

/// The sky to look at, and the light it casts, sharp to blurred.
pub fn sky_maps(sky: &(dyn Fn(Vec3) -> Vec3 + Sync), size: usize) -> SkyMaps {
    // (Cube pictures are left-handed: what lies ahead is kept on the far side of them.)
    let sky = &|d: Vec3| sky(d * Vec3::new(1.0, 1.0, -1.0));
    let shown = cube(size, sky);
    const BASE: usize = 128;
    let base = cube(BASE, sky);
    let small = cube(32, &|d| blurred(&base, BASE, d, 0.2, 24));
    let mips = 8;
    let mut levels = vec![base];
    for mip in 1..mips {
        let rough = mip as f32 / (mips - 1) as f32;
        let from = if rough < 0.5 { &levels[0] } else { &small };
        let from_size = if rough < 0.5 { BASE } else { 32 };
        let level = cube(BASE >> mip, &|d| blurred(from, from_size, d, rough, 96));
        levels.push(level);
    }
    let diffuse = cube(8, &|d| {
        let (side, up) = d.any_orthonormal_pair();
        (0..256)
            .map(|i| {
                let (u, phi) = ((i as f32 + 0.5) / 256.0, i as f32 * 2.399_963);
                let r = u.sqrt();
                look_up(&small, 32, d * (1.0 - u).sqrt() + (side * phi.cos() + up * phi.sin()) * r).min(Vec3::splat(4.0))
            })
            .sum::<Vec3>()
            / 256.0
    });
    SkyMaps { sky: cube_image(size, &[shown]), specular: cube_image(BASE, &levels), diffuse: cube_image(8, &[diffuse]) }
}

/// Makes smaller and smaller copies, so far-off tiles do not shimmer.
pub fn with_mips(mut pixels: Vec<u8>, size: usize, format: TextureFormat) -> Image {
    let mut data = pixels.clone();
    let (mut s, mut mips) = (size, 1);
    while s > 1 {
        let half = s / 2;
        let mut next = Vec::with_capacity(half * half * 4);
        for y in 0..half {
            for x in 0..half {
                for c in 0..4 {
                    let at = |dx: usize, dy: usize| pixels[((y * 2 + dy) * s + x * 2 + dx) * 4 + c] as u32;
                    next.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8);
                }
            }
        }
        data.extend(&next);
        pixels = next;
        s = half;
        mips += 1;
    }
    let mut image = Image::new_uninit(Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: 1 }, TextureDimension::D2, format, RenderAssetUsages::RENDER_WORLD);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = mips;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cubemaps_look_the_right_way() {
        let c = cube(16, &|d| d);
        for d in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z, Vec3::new(0.3, -0.5, 0.8).normalize()] {
            assert!(look_up(&c, 16, d).dot(d) > 0.97, "{d}");
        }
        assert_eq!(half_float(1.0), 0x3c00);
        assert_eq!(half_float(0.0), 0);
    }
}
