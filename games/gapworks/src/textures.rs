//! Tileable surface textures, painted in code: what the brick rooms are covered with.
//! Rougher ones (brick, stone, sand) come from the engine's own set.

use bevy::{asset::RenderAssetUsages, image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor}, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use oz_brick::level::Ground;
use oz_core::texture::{SIZE, Surface, downsample, generate};

const N: usize = 256;

fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xff_ffff) as f32 / 0x100_0000 as f32
}

/// Value noise with `px` by `py` cells across the tile; wraps.
fn noise(u: f32, v: f32, px: i32, py: i32, s: u32) -> f32 {
    let (x, y) = (u * px as f32, v * py as f32);
    let (xf, yf) = (x.floor(), y.floor());
    let (a, b) = (x - xf, y - yf);
    let (a, b) = (a * a * (3.0 - 2.0 * a), b * b * (3.0 - 2.0 * b));
    let at = |i: i32, j: i32| hash((xf as i32 + i).rem_euclid(px), (yf as i32 + j).rem_euclid(py), s);
    let (top, low) = (at(0, 0) + (at(1, 0) - at(0, 0)) * a, at(0, 1) + (at(1, 1) - at(0, 1)) * a);
    top + (low - top) * b
}

fn fbm(u: f32, v: f32, px: i32, py: i32, s: u32) -> f32 {
    (0..4).map(|o| noise(u, v, px << o, py << o, s + o as u32) * 0.5_f32.powi(o + 1)).sum::<f32>() / 0.9375
}

/// (brightness multiplier, height, roughness).
fn texel(g: Ground, u: f32, v: f32) -> (f32, f32, f32) {
    match g {
        Ground::Wood => {
            // Four boards, grain running along u.
            let board = (v * 4.0).floor();
            let edge = ((v * 4.0).fract() - 0.5).abs() * 2.0;
            let gap = ((edge - 0.965) / 0.035).clamp(0.0, 1.0);
            let wave = fbm(u, v, 2, 8, 3 + board as u32) * 5.0;
            let ring = ((v * 4.0 * 5.0 + wave) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let fine = noise(u, v, 6, 128, 9);
            let c = 0.92 + 0.1 * (hash(board as i32, 1, 4) - 0.5) + 0.13 * (ring - 0.5) + 0.12 * (fine - 0.5);
            (c * (1.0 - gap * 0.65), 0.35 * fine + 0.2 * ring - gap * 2.0, 0.42 + 0.15 * fine)
        }
        Ground::Carpet | Ground::Fabric => {
            let weave = if g == Ground::Fabric { ((u * 48.0 * std::f32::consts::TAU).sin() * (v * 48.0 * std::f32::consts::TAU).sin()) * 0.5 + 0.5 } else { noise(u, v, 100, 100, 5) };
            let big = fbm(u, v, 4, 4, 6);
            (0.72 + 0.4 * weave + 0.16 * (big - 0.5), weave * 1.6, 0.98)
        }
        Ground::Tile => {
            let (a, b) = (((u * 3.0).fract() - 0.5).abs() * 2.0, ((v * 3.0).fract() - 0.5).abs() * 2.0);
            let grout = ((a.max(b) - 0.95) / 0.03).clamp(0.0, 1.0);
            let vary = hash((u * 3.0) as i32, (v * 3.0) as i32, 7) - 0.5;
            let vein = (1.0 - (fbm(u, v, 5, 5, 8) - 0.5).abs() * 9.0).clamp(0.0, 1.0) * 0.07;
            ((1.0 + vary * 0.06 - vein) * (1.0 - grout * 0.35), -grout * 2.4, 0.14 + grout * 0.7)
        }
        Ground::Metal => {
            let brush = noise(u, v, 4, 200, 11) * 0.6 + noise(u, v, 9, 90, 12) * 0.4;
            let smudge = fbm(u, v, 3, 3, 13);
            (0.9 + 0.16 * (brush - 0.5), brush * 0.3, 0.26 + 0.16 * smudge)
        }
        Ground::Concrete | Ground::Plaster => {
            let big = fbm(u, v, 4, 4, 15);
            let grit = noise(u, v, 110, 110, 16);
            let pit = ((noise(u, v, 40, 40, 17) - 0.86) * 7.0).clamp(0.0, 1.0);
            let k = if g == Ground::Plaster { 0.4 } else { 1.0 };
            (1.0 + k * (0.24 * (big - 0.5) + 0.14 * (grit - 0.5) - pit * 0.25), k * (grit * 0.8 - pit * 1.5), 0.86)
        }
        Ground::Grass | Ground::Dirt => {
            let blade = noise(u, v, 90, 30, 18) * 0.5 + noise(u, v, 34, 100, 19) * 0.5;
            let patch = fbm(u, v, 5, 5, 20);
            (0.62 + 0.55 * blade + 0.3 * (patch - 0.5), blade * 2.4, 0.95)
        }
        Ground::Slippery => {
            let w = fbm(u, v, 4, 4, 21);
            (0.95 + 0.12 * (w - 0.5), w * 1.2, 0.04 + 0.06 * w)
        }
        Ground::Paper => {
            let f = noise(u, v, 120, 120, 22);
            (0.98 + 0.06 * (f - 0.5), f * 0.25, 0.8)
        }
        Ground::Rubber => {
            let s = noise(u, v, 80, 80, 24);
            let fleck = ((noise(u, v, 60, 60, 25) - 0.8) * 5.0).clamp(0.0, 1.0);
            (0.9 + 0.2 * (s - 0.5) + fleck * 0.35, s * 0.9, 0.9)
        }
        _ => (1.0, 0.0, if g == Ground::Glass { 0.05 } else { 0.3 }),
    }
}

/// Studs one tile covers.
pub fn tile(g: Ground) -> f32 {
    match g {
        Ground::Wood => 14.0,
        Ground::Carpet => 7.0,
        Ground::Fabric => 6.0,
        Ground::Tile => 18.0,
        Ground::Metal => 12.0,
        Ground::Concrete | Ground::Plaster => 20.0,
        Ground::Grass | Ground::Dirt => 12.0,
        Ground::Sand => 20.0,
        Ground::Brick => 12.0,
        Ground::Stone => 16.0,
        _ => 10.0,
    }
}

pub struct Maps {
    pub colour: Image,
    pub normal: Image,
    /// Green = roughness, blue = metal.
    pub rough: Image,
}

fn image(mut level: Vec<[u8; 4]>, mut size: usize, normals: bool) -> Image {
    let full = size as u32;
    let mut data: Vec<u8> = level.iter().flatten().copied().collect();
    let mut mips = 1;
    while size > 1 {
        level = downsample(&level, size, normals);
        size /= 2;
        mips += 1;
        data.extend(level.iter().flatten());
    }
    let mut image = Image::new_uninit(Extent3d { width: full, height: full, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Rgba8Unorm, RenderAssetUsages::default());
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = mips;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, address_mode_w: ImageAddressMode::Repeat,
        // Software renderers turn the odd bump into a black dot with sharper filtering.
        mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, anisotropy_clamp: if normals { 1 } else { 8 }, ..default()
    });
    image
}

/// The maps store brightness halved, so 255/128 on the material's colour restores it.
pub const BOOST: f32 = 255.0 / 128.0;

pub fn paint(g: Ground) -> Maps {
    let engine = match g {
        Ground::Brick => Some(Surface::Brick),
        Ground::Stone => Some(Surface::Stone),
        Ground::Sand => Some(Surface::Sand),
        _ => None,
    };
    if let Some(surface) = engine {
        let m = generate(surface);
        let rough = m.detail.iter().map(|d| [255, 235 - d[3] / 3, 0, 255]).collect();
        // The engine's sand is made for dunes; at this size its ripples would be trenches.
        let deep = if g == Ground::Sand { 0.22 } else { 0.7 };
        let normal = m.normal.iter().map(|n| { let v = (Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32) / 127.5 - 1.0) * Vec3::new(deep, deep, 1.0); let v = (v.normalize() * 0.5 + 0.5) * 255.0; [v.x as u8, v.y as u8, v.z as u8, n[3]] }).collect();
        let colour = m.detail.iter().map(|d| [d[0], d[1], d[2], 255]).collect();
        return Maps { colour: image(colour, SIZE, false), normal: image(normal, SIZE, true), rough: image(rough, SIZE, false) };
    }
    let t: Vec<(f32, f32, f32)> = (0..N * N).map(|i| texel(g, ((i % N) as f32 + 0.5) / N as f32, ((i / N) as f32 + 0.5) / N as f32)).collect();
    let b = |f: f32| (f * 255.0).round().clamp(0.0, 255.0) as u8;
    let h = |x: usize, y: usize| t[(y % N) * N + x % N].1;
    let mut normal = Vec::with_capacity(N * N);
    for y in 0..N {
        for x in 0..N {
            let n = Vec3::new(h(x + N - 1, y) - h(x + 1, y), h(x, y + N - 1) - h(x, y + 1), 2.2).normalize() * 0.5 + 0.5;
            normal.push([b(n.x), b(n.y), b(n.z), 255]);
        }
    }
    let metal = if g == Ground::Metal { 230 } else { 0 };
    Maps {
        colour: image(t.iter().map(|t| { let c = b(t.0 * 0.5); [c, c, c, 255] }).collect(), N, false),
        normal: image(normal, N, true),
        rough: image(t.iter().map(|t| [255, b(t.2), metal, 255]).collect(), N, false),
    }
}

fn rgb9e5(c: Vec3) -> u32 {
    let c = c.clamp(Vec3::ZERO, Vec3::splat(65000.0));
    let m = c.max_element().max(1e-9);
    let mut e = (m.log2().floor() as i32).max(-16) + 1;
    let mut d = 2.0_f32.powi(e - 9);
    if (m / d + 0.5).floor() as i32 == 512 {
        e += 1;
        d *= 2.0;
    }
    let q = |v: f32| ((v / d + 0.5) as u32).min(511);
    q(c.x) | q(c.y) << 9 | q(c.z) << 18 | ((e + 15) as u32) << 27
}

/// A soft studio around everything, for reflections and fill light: sky above, floor below,
/// and lamps that spread out as surfaces get rougher. Returns (diffuse, specular) cubemaps.
pub fn studio(sky: Vec3, side: Vec3, ground: Vec3, lamps: &[(Vec3, Vec3, f32)]) -> (Image, Image) {
    let look = |d: Vec3, rough: f32| {
        let soft = 0.12 + rough * 0.9;
        let t = (d.y / soft).clamp(-1.0, 1.0);
        let mut c = if t > 0.0 { side.lerp(sky, t) } else { side.lerp(ground, -t) };
        for (dir, colour, size) in lamps {
            let w = (size * size + rough * rough * 0.9).sqrt();
            let near = d.dot(dir.normalize()).clamp(-1.0, 1.0).acos() / w;
            c += *colour * (-near * near * near * near.min(4.0)).exp() * (size * size / (w * w)).max(0.02);
        }
        c
    };
    let cube = |size: usize, mips: usize, rough: &dyn Fn(usize) -> f32| {
        let mut data = Vec::new();
        // One face at a time, each with all its mips.
        for face in 0..6 {
            for m in 0..mips {
                let n = (size >> m).max(1);
                for y in 0..n {
                    for x in 0..n {
                        let (a, b) = ((x as f32 + 0.5) / n as f32 * 2.0 - 1.0, (y as f32 + 0.5) / n as f32 * 2.0 - 1.0);
                        let d = match face {
                            0 => Vec3::new(1.0, -b, -a),
                            1 => Vec3::new(-1.0, -b, a),
                            2 => Vec3::new(a, 1.0, b),
                            3 => Vec3::new(a, -1.0, -b),
                            4 => Vec3::new(a, -b, 1.0),
                            _ => Vec3::new(-a, -b, -1.0),
                        };
                        data.extend(rgb9e5(look(d.normalize(), rough(m))).to_le_bytes());
                    }
                }
            }
        }
        let mut image = Image::new_uninit(Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: 6 }, TextureDimension::D2, TextureFormat::Rgb9e5Ufloat, RenderAssetUsages::default());
        image.data = Some(data);
        image.texture_descriptor.mip_level_count = mips as u32;
        image.texture_view_descriptor = Some(bevy::render::render_resource::TextureViewDescriptor { dimension: Some(bevy::render::render_resource::TextureViewDimension::Cube), ..default() });
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
        image
    };
    (cube(8, 1, &|_| 1.0), cube(128, 8, &|m| m as f32 / 7.0))
}
