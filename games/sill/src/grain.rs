//! What things are made of: a tileable texture for every [`Look`], painted in code, and the sky
//! that shiny things mirror.

use crate::shape::Look;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
};
use oz_core::texture::downsample;
use std::f32::consts::TAU;

fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xff_ffff) as f32 / 0x100_0000 as f32
}

/// Value noise with `px` by `py` cells across the tile; it wraps.
fn noise(u: f32, v: f32, px: i32, py: i32, s: u32) -> f32 {
    let (x, y) = (u * px as f32, v * py as f32);
    let (a, b) = (x - x.floor(), y - y.floor());
    let (a, b) = (crate::shape::smooth(a), crate::shape::smooth(b));
    let at = |i: i32, j: i32| hash((x.floor() as i32 + i).rem_euclid(px), (y.floor() as i32 + j).rem_euclid(py), s);
    let (top, low) = (at(0, 0) + (at(1, 0) - at(0, 0)) * a, at(0, 1) + (at(1, 1) - at(0, 1)) * a);
    top + (low - top) * b
}

fn clouds(u: f32, v: f32, px: i32, py: i32, s: u32) -> f32 {
    (0..4).map(|o| noise(u, v, px << o, py << o, s + o as u32) * 0.5_f32.powi(o + 1)).sum::<f32>() / 0.9375
}

fn step(from: f32, to: f32, x: f32) -> f32 {
    crate::shape::smooth((x - from) / (to - from))
}

/// One point of a texture.
struct Speck {
    /// What the paint is multiplied by. Up to 2.
    shade: Vec3,
    /// In thousandths of the tile.
    height: f32,
    rough: f32,
}

fn grain(u: f32, v: f32, seed: u32) -> (f32, f32) {
    let rings = ((v * 9.0 + clouds(u, v, 2, 6, seed) * 5.0) * TAU).sin() * 0.5 + 0.5;
    (rings, noise(u, v, 8, 160, seed + 9))
}

/// Boards across the tile of [`Look::Boards`].
const BOARDS: i32 = 16;

fn speck(look: Look, u: f32, v: f32) -> Speck {
    let plain = |shade: f32, height: f32, rough: f32| Speck { shade: Vec3::splat(shade), height, rough };
    match look {
        Look::Paint => plain(0.98 + 0.04 * clouds(u, v, 5, 5, 1), 0.15 * noise(u, v, 60, 60, 2), 0.45),
        Look::Glass => plain(1.0, 0.0, 0.06),
        Look::Glaze => plain(0.93 + 0.12 * clouds(u, v, 4, 4, 3), 0.5 * clouds(u, v, 4, 4, 4), 0.14),
        Look::Boards => {
            let board = (v * BOARDS as f32).floor() as i32;
            // Each is cut somewhere else, and comes from another tree.
            let cut = (u + hash(board, 1, 5)).fract();
            let half = (cut * 2.0) as i32;
            let tone = hash(board, half, 6);
            let across = ((v * BOARDS as f32).fract() - 0.5).abs() * 2.0;
            let ends = ((cut * 2.0).fract() - 0.5).abs() * 2.0;
            let gap = step(0.955, 0.985, across).max(step(0.9965, 0.9985, ends));
            let (rings, fine) = grain(u, (v + tone * 0.37).fract(), 7 + board as u32 * 3 + half as u32);
            plain((0.78 + 0.34 * tone + 0.16 * (rings - 0.5) + 0.16 * (fine - 0.5)) * (1.0 - gap * 0.62), 0.12 * rings + 0.16 * fine - gap * 1.6, 0.34 + 0.12 * fine + gap * 0.4)
        }
        Look::Wood => {
            let (rings, fine) = grain(u, v, 40);
            plain(0.96 + 0.2 * (rings - 0.5) + 0.2 * (fine - 0.5), 0.25 * rings + 0.3 * fine, 0.42 + 0.14 * fine)
        }
        Look::Plaster => plain(0.97 + 0.05 * clouds(u, v, 3, 3, 11), 0.8 * clouds(u, v, 24, 24, 12) + 0.25 * noise(u, v, 170, 170, 13), 0.9),
        Look::Terracotta => {
            let (big, fine) = (clouds(u, v, 4, 4, 14), clouds(u, v, 18, 18, 15));
            // Where water went through the wall it leaves a white bloom.
            let bloom = step(0.56, 0.78, big) * 0.35;
            Speck { shade: Vec3::splat(0.78 + 0.32 * fine + 0.12 * big).lerp(Vec3::new(1.15, 1.7, 2.0), bloom), height: 1.4 * noise(u, v, 90, 90, 16) + 0.4 * (v * 44.0 * TAU).sin(), rough: 0.86 }
        }
        Look::Soil => {
            let (crumbs, fine) = (clouds(u, v, 14, 14, 17), noise(u, v, 120, 120, 18));
            plain(0.45 + 1.0 * crumbs + 0.2 * (fine - 0.5), 7.0 * crumbs + 2.0 * fine, 0.95)
        }
        Look::Leaf => {
            // Veins: one along the middle, others from it to the edge.
            let off = (v - 0.5).abs() * 2.0;
            let middle = 1.0 - step(0.0, 0.09, off);
            let side = (1.0 - step(0.0, 0.13, (((u - off * 0.32) * 8.0).fract() - 0.5).abs())) * (1.0 - step(0.6, 1.0, off));
            let vein = (middle * (1.0 - 0.6 * u)).max(side * 0.36);
            Speck { shade: Vec3::splat(0.88 + 0.24 * clouds(u, v, 6, 6, 19)) + Vec3::new(0.62, 0.55, 0.5) * vein, height: -3.0 * vein + 0.9 * noise(u, v, 40, 40, 20), rough: 0.44 }
        }
        Look::Stem => plain(0.86 + 0.28 * clouds(u, v, 6, 6, 21), 0.6 * noise(u, v, 30, 30, 22), 0.62),
        Look::Petal => plain(0.86 + 0.26 * noise(u, v, 2, 34, 23), 1.0 * noise(u, v, 2, 34, 23), 0.7),
        Look::Cloth => {
            let weave = (u * 64.0 * TAU).sin() * (v * 64.0 * TAU).sin() * 0.5 + 0.5;
            plain(0.82 + 0.22 * weave + 0.18 * (clouds(u, v, 3, 3, 24) - 0.5), weave * 0.9, 0.96)
        }
        Look::Rug => {
            let pile = noise(u, v, 230, 160, 25);
            let edge = ((u - 0.5).abs().max((v - 0.5).abs()) * 2.0, (u * 6.0 - 3.0, v * 4.0 - 2.0));
            let diamond = (edge.1.0.fract().rem_euclid(1.0) - 0.5).abs() + (edge.1.1.fract().rem_euclid(1.0) - 0.5).abs();
            let (red, sand, wine) = (Vec3::new(0.2, 0.045, 0.03), Vec3::new(0.42, 0.31, 0.17), Vec3::new(0.085, 0.015, 0.015));
            let c = if (0.86..0.93).contains(&edge.0) { sand } else if edge.0 < 0.86 && diamond < 0.16 { wine } else if edge.0 < 0.86 && (diamond - 0.5).abs() < 0.025 { sand } else { red };
            Speck { shade: c * (0.75 + 0.5 * pile), height: pile * 2.2, rough: 1.0 }
        }
        Look::Metal => plain(0.92 + 0.14 * (noise(u, v, 4, 200, 26) - 0.5), 0.2 * noise(u, v, 4, 200, 26), 0.28),
        Look::Tiles => {
            const ROWS: f32 = 4.0;
            let (a, b) = (((u * ROWS).fract() - 0.5).abs() * 2.0, ((v * ROWS).fract() - 0.5).abs() * 2.0);
            let grout = step(0.965, 0.985, a.max(b));
            let own = hash((u * ROWS) as i32, (v * ROWS) as i32, 27);
            plain((0.94 + 0.12 * own + 0.06 * (clouds(u, v, 9, 9, 28) - 0.5)) * (1.0 - grout * 0.4), -grout * 1.4, 0.18 + 0.1 * own + grout * 0.6)
        }
        Look::Grass => {
            let blade = noise(u, v, 90, 30, 29) * 0.5 + noise(u, v, 34, 100, 30) * 0.5;
            plain(0.55 + 0.6 * blade + 0.35 * (clouds(u, v, 5, 5, 31) - 0.5), blade * 3.0, 0.96)
        }
        Look::Stone => {
            let (big, grit) = (clouds(u, v, 4, 4, 32), noise(u, v, 80, 80, 33));
            let pit = step(0.78, 0.9, noise(u, v, 30, 30, 34));
            plain(0.84 + 0.24 * big + 0.16 * grit - 0.3 * pit, 0.9 * grit - 2.2 * pit, 0.86)
        }
        Look::Fruit => plain(0.94 + 0.12 * clouds(u, v, 4, 4, 35), 0.2 * clouds(u, v, 6, 6, 36), 0.24),
    }
}

/// Metres one tile covers, along u and v. Leaves and petals are measured from 0 to 1 themselves.
fn tile(look: Look) -> Vec2 {
    match look {
        Look::Boards => Vec2::splat(BOARDS as f32 * 0.14),
        Look::Wood => Vec2::new(1.1, 0.42),
        Look::Tiles => Vec2::splat(1.2),
        Look::Plaster => Vec2::splat(1.6),
        Look::Grass => Vec2::splat(2.6),
        Look::Terracotta | Look::Glaze | Look::Soil | Look::Fruit | Look::Stem => Vec2::splat(0.22),
        Look::Stone => Vec2::splat(0.5),
        Look::Cloth => Vec2::splat(0.24),
        Look::Leaf | Look::Petal => Vec2::ONE,
        // The whole rug is one picture: see `offset`.
        Look::Rug => Vec2::new(3.1, 2.2),
        Look::Paint | Look::Metal | Look::Glass => Vec2::splat(0.6),
    }
}

fn offset(look: Look) -> Vec2 {
    if look == Look::Rug { Vec2::new(0.7, 6.1) } else { Vec2::ZERO }
}

fn side(look: Look) -> usize {
    match look {
        Look::Boards | Look::Rug => 1024,
        Look::Paint | Look::Metal | Look::Petal | Look::Stem | Look::Fruit | Look::Glaze => 256,
        // (The same all over.)
        Look::Glass => 4,
        _ => 512,
    }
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
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: if normals { 1 } else { 8 },
        ..default()
    });
    image
}

/// Colours are kept halved, so that a texture can brighten too; this puts them back.
const BOOST: f32 = 255.0 / 128.0;

/// The material for a look. Its colour comes from the points of the mesh.
pub fn material(look: Look, images: &mut Assets<Image>) -> StandardMaterial {
    let n = side(look);
    let specks: Vec<Speck> = (0..n * n).map(|i| speck(look, ((i % n) as f32 + 0.5) / n as f32, ((i / n) as f32 + 0.5) / n as f32)).collect();
    let byte = |f: f32| (f * 255.0).round().clamp(0.0, 255.0) as u8;
    let high = |x: usize, y: usize| specks[(y % n) * n + x % n].height;
    // How steep a slope is that rises by one height from one point to the next.
    let steep = 0.0022 * n as f32;
    let normal = (0..n * n).map(|i| {
        let (x, y) = (i % n, i / n);
        let v = Vec3::new((high(x + n - 1, y) - high(x + 1, y)) * steep, (high(x, y + n - 1) - high(x, y + 1)) * steep, 2.0).normalize() * 0.5 + 0.5;
        [byte(v.x), byte(v.y), byte(v.z), 255]
    }).collect();
    let metal = if look == Look::Metal { 230 } else { 0 };
    let colour = specks.iter().map(|s| [byte(s.shade.x * 0.5), byte(s.shade.y * 0.5), byte(s.shade.z * 0.5), 255]).collect();
    let rough = specks.iter().map(|s| [255, byte(s.rough), metal, 255]).collect();
    let thin = matches!(look, Look::Leaf | Look::Petal | Look::Stem | Look::Glass);
    /// How much of a pane is seen, and how much is seen through it.
    const PANE: f32 = 0.16;
    let (alpha, alpha_mode) = if look == Look::Glass { (PANE, AlphaMode::Blend) } else { (1.0, AlphaMode::Opaque) };
    let dull = matches!(look, Look::Cloth | Look::Rug | Look::Soil | Look::Grass | Look::Plaster | Look::Terracotta);
    StandardMaterial {
        base_color: Color::linear_rgba(BOOST, BOOST, BOOST, alpha),
        alpha_mode,
        base_color_texture: Some(images.add(image(colour, n, false))),
        normal_map_texture: Some(images.add(image(normal, n, true))),
        metallic_roughness_texture: Some(images.add(image(rough, n, false))),
        perceptual_roughness: 1.0,
        metallic: 1.0,
        reflectance: if dull { 0.2 } else { 0.5 },
        uv_transform: Affine2::from_scale(Vec2::ONE / tile(look)) * Affine2::from_translation(-offset(look)),
        double_sided: thin,
        cull_mode: if thin { None } else { StandardMaterial::default().cull_mode },
        ..default()
    }
}

/// Light packed the way the graphics card likes it.
fn packed(c: Vec3) -> u32 {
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

/// A soft day all round, for fill light and for what shines: (for dull things, for shiny ones).
pub fn surroundings() -> (Image, Image) {
    let look = |d: Vec3, rough: f32| {
        const SKY: Vec3 = Vec3::new(0.72, 0.9, 1.15);
        const SIDE: Vec3 = Vec3::new(0.95, 0.96, 0.94);
        const GROUND: Vec3 = Vec3::new(0.5, 0.44, 0.36);
        let t = (d.y / (0.12 + rough * 0.9)).clamp(-1.0, 1.0);
        if t > 0.0 { SIDE.lerp(SKY, t) } else { SIDE.lerp(GROUND, -t) }
    };
    let cube = |size: usize, mips: usize| {
        let mut data = Vec::new();
        for face in 0..6 {
            for m in 0..mips {
                let n = (size >> m).max(1);
                let rough = if mips > 1 { m as f32 / (mips - 1) as f32 } else { 1.0 };
                for i in 0..n * n {
                    let at = |k: usize| (k as f32 + 0.5) / n as f32 * 2.0 - 1.0;
                    let (a, b) = (at(i % n), at(i / n));
                    let d = match face {
                        0 => Vec3::new(1.0, -b, -a),
                        1 => Vec3::new(-1.0, -b, a),
                        2 => Vec3::new(a, 1.0, b),
                        3 => Vec3::new(a, -1.0, -b),
                        4 => Vec3::new(a, -b, 1.0),
                        _ => Vec3::new(-a, -b, -1.0),
                    };
                    data.extend(packed(look(d.normalize(), rough)).to_le_bytes());
                }
            }
        }
        let mut image = Image::new_uninit(Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: 6 }, TextureDimension::D2, TextureFormat::Rgb9e5Ufloat, RenderAssetUsages::default());
        image.data = Some(data);
        image.texture_descriptor.mip_level_count = mips as u32;
        image.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
        image
    };
    (cube(8, 1), cube(64, 7))
}

/// Clouds and blue for the inside of the dome: a colour for each point of it, 0 to 1 up.
pub fn dome(way: Vec3) -> Vec3 {
    const ZENITH: Vec3 = Vec3::new(0.13, 0.32, 0.86);
    const HORIZON: Vec3 = Vec3::new(0.66, 0.82, 0.98);
    let up = way.y.max(0.0);
    let blue = HORIZON.lerp(ZENITH, up.powf(0.55));
    let (u, v) = (way.x / (up + 0.25) * 0.11 + 0.5, way.z / (up + 0.25) * 0.11 + 0.5);
    let cloud = step(0.5, 0.72, clouds(u.rem_euclid(1.0), v.rem_euclid(1.0), 5, 5, 50)) * step(0.02, 0.2, up);
    blue.lerp(Vec3::new(1.0, 1.0, 1.02), cloud * 0.8)
}
