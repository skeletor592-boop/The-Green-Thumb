//! Ten skies: their colors and light, what hangs in them, and what goes by below and beside.

use oz_arcade::{
    easel::{Air, Surface, around},
    prelude::*,
    sky::{fbm, noise, stars, step},
};
use oz_core::rng::Rng;
use std::f32::consts::{PI, TAU};

/// A color as written in a palette, as light.
const fn hex(h: u32) -> [u8; 3] {
    [(h >> 16) as u8, (h >> 8) as u8, h as u8]
}
fn lin(c: [u8; 3]) -> Vec3 {
    Vec3::from(c.map(|b| (b as f32 / 255.0).powf(2.2)))
}

/// From its darkest to its brightest, then its second color, dark and light.
const PAINTS: [[[u8; 3]; 8]; 10] = [
    [hex(0x070f14), hex(0x0e2228), hex(0x16363f), hex(0x1e484e), hex(0x316260), hex(0xa76f45), hex(0x8a4a86), hex(0xe08cc0)],
    [hex(0x1c1621), hex(0x3b2838), hex(0x5e3f55), hex(0x744757), hex(0x82524b), hex(0xb18162), hex(0x54709c), hex(0xa4c4e4)],
    [hex(0x0a0913), hex(0x191321), hex(0x291f33), hex(0x452d3d), hex(0x5e3b42), hex(0xa06d49), hex(0x4f8a6c), hex(0xa6dca4)],
    [hex(0x120c16), hex(0x291721), hex(0x432430), hex(0x5c342d), hex(0x72472e), hex(0x986e45), hex(0x6058a0), hex(0xb0a4ea)],
    [hex(0x061016), hex(0x0c2429), hex(0x133b40), hex(0x1b4e4b), hex(0x376954), hex(0x7b925d), hex(0x99487c), hex(0xea94ae)],
    [hex(0x0a1221), hex(0x152336), hex(0x213651), hex(0x2b4766), hex(0x3d5871), hex(0x6f9199), hex(0xa05a50), hex(0xecac84)],
    [hex(0x120d17), hex(0x221621), hex(0x352230), hex(0x562c2b), hex(0x793822), hex(0xac7133), hex(0x5080a0), hex(0xa8dcec)],
    [hex(0x0a0813), hex(0x160f21), hex(0x231733), hex(0x2f1f41), hex(0x483257), hex(0x765472), hex(0x94803e), hex(0xe6d288)],
    [hex(0x060c14), hex(0x0b1723), hex(0x112535), hex(0x1a3644), hex(0x294752), hex(0x4b8386), hex(0x9a5074), hex(0xeca0ac)],
    [hex(0x1b0b16), hex(0x321521), hex(0x4e2131), hex(0x68242e), hex(0x7e3124), hex(0xab6132), hex(0x5a6ea4), hex(0xb4c8f0)],
];

pub fn paint(sky: usize, n: usize) -> Vec3 {
    lin(PAINTS[sky % 10][n])
}

#[derive(Clone, Copy)]
enum Body {
    /// A great world: where, how wide (as a share of the view), and whether it wears rings.
    World(Vec3, f32, bool),
    Moon(Vec3, f32),
    Star(Vec3, f32),
}

const BODIES: [Body; 10] = [
    Body::World(Vec3::new(0.62, 0.02, -0.78), 0.42, false),
    Body::World(Vec3::new(-0.55, 0.30, -0.78), 0.26, true),
    Body::Moon(Vec3::new(0.50, 0.36, -0.78), 0.13),
    Body::Star(Vec3::new(-0.62, 0.22, -0.75), 0.022),
    Body::World(Vec3::new(-0.45, -0.18, -0.87), 0.50, false),
    Body::Moon(Vec3::new(-0.52, 0.34, -0.78), 0.17),
    Body::Star(Vec3::new(0.46, 0.16, -0.87), 0.05),
    Body::World(Vec3::new(0.48, 0.26, -0.84), 0.20, true),
    Body::Moon(Vec3::new(0.66, 0.40, -0.64), 0.09),
    Body::Star(Vec3::new(0.0, 0.10, -1.0), 0.24),
];
/// Where the light comes from, and its strength.
const SUNS: [(Vec3, f32); 10] = [
    (Vec3::new(-0.7, 0.55, 0.45), 5_500.0),
    (Vec3::new(0.65, 0.45, -0.3), 7_500.0),
    (Vec3::new(0.50, 0.55, 0.55), 9_000.0),
    (Vec3::new(-0.62, 0.45, 0.2), 6_500.0),
    (Vec3::new(0.5, 0.7, 0.3), 5_000.0),
    (Vec3::new(-0.5, 0.6, 0.2), 7_500.0),
    (Vec3::new(0.5, 0.5, 0.3), 5_500.0),
    (Vec3::new(0.45, 0.55, 0.6), 6_500.0),
    (Vec3::new(0.6, 0.6, 0.35), 5_500.0),
    (Vec3::new(0.15, 0.55, 0.3), 8_000.0),
];

fn sky<const N: usize>(d: Vec3) -> Vec3 {
    let p = |n| paint(N, n);
    let up = d.y;
    // The glow lies low, over the way ahead.
    let glow = (-up.abs() * 3.4).exp();
    let mut c = p(1) * 0.6 + p(3) * 1.3 * glow + p(4) * 1.3 * glow * step(0.1, 1.0, -d.z);
    // Clouds of gas, folded in on themselves.
    let q = d * 2.1 + Vec3::splat(N as f32 * 3.7);
    let fold = Vec3::new(fbm(q, 3, 4), fbm(q + 5.2, 4, 4), fbm(q + 9.1, 5, 4)) - 0.5;
    let gas = fbm(q + fold * 2.2, 7, 6);
    let veil = step(0.46, 0.80, gas);
    let thread = (1.0 - ((fbm(q * 1.6 + fold * 3.0, 9, 5) - 0.5).abs() * 13.0).min(1.0)).powi(2) * step(0.40, 0.65, gas);
    c += (p(3) * 0.9 + p(5) * 0.35) * veil * 1.3 + p(6) * thread * 0.8 + p(7) * thread * veil * 0.45;
    let mut open = 1.0 - veil * 0.7;
    match BODIES[N] {
        Body::World(at, wide, rings) => {
            let at = at.normalize();
            let (sun, _) = SUNS[N];
            let sun = (sun + Vec3::Z * 0.4).normalize();
            let off = d.dot(at);
            let r = (1.0 - off * off).max(0.0).sqrt() / wide;
            let mut behind = 1.0;
            if rings {
                let axis = Vec3::new(0.35, 0.86, 0.36).normalize();
                // Where the look meets the plane of the rings.
                let k = at.dot(axis) / d.dot(axis);
                let hit = d * k - at;
                let far = hit.length() / wide;
                if k > 0.0 && (1.35..2.5).contains(&far) && !(r < 1.0 && k > off) {
                    let band = 0.35 + 0.65 * noise(Vec3::new(far * 26.0, 0.0, 0.0), 3) * step(1.35, 1.5, far) * step(2.5, 2.3, far);
                    c = c.lerp((p(5) * 0.8 + p(7) * 0.35) * band, 0.75);
                    behind = 0.3;
                }
            }
            if r < 1.0 && off > 0.0 && behind == 1.0 {
                let right = Vec3::Y.cross(at).normalize();
                let above = at.cross(right);
                let n = (right * d.dot(right) + above * d.dot(above)) / wide - at * (1.0 - r * r).sqrt();
                let lit = n.dot(sun).max(0.0);
                let tilt = n.y + n.x * 0.25;
                let band = fbm(Vec3::new(n.x * 0.8, tilt * 7.0, n.z * 0.8) + (fbm(n * 5.0, 21, 4) - 0.5) * 1.3, 17, 5);
                let ground = p(3).lerp(p(5) * 1.2, step(0.3, 0.7, band)) + p(7) * step(0.62, 0.8, band) * 0.35;
                c = ground * (lit * 4.2 + 0.05) + p(7) * (r.powf(9.0) * (0.15 + lit)) * 0.8;
            } else if (1.0..1.25).contains(&r) && off > 0.0 {
                c += p(7) * (1.0 - (r - 1.0) / 0.25).powi(3) * 0.22;
            }
            if r < 1.0 && off > 0.0 {
                open = 0.0;
            }
        }
        Body::Moon(at, wide) => {
            let at = at.normalize();
            let off = d.dot(at);
            let r = (1.0 - off * off).max(0.0).sqrt() / wide;
            if r < 1.0 && off > 0.0 {
                let right = Vec3::Y.cross(at).normalize();
                let above = at.cross(right);
                let n = (right * d.dot(right) + above * d.dot(above)) / wide - at * (1.0 - r * r).sqrt();
                let lit = (n.dot(Vec3::new(-0.6, 0.4, 0.6).normalize()) + (fbm(n * 9.0, 5, 4) - 0.5) * 0.35).max(0.0);
                c = (p(5) * 0.6 + p(7) * 0.5) * (0.5 + fbm(n * 3.0, 2, 5)) * (lit * 2.6 + 0.10) + p(1) * 0.4;
                open = 0.0;
            } else if off > 0.0 {
                c += p(7) * (-(r - 1.0) * 5.0).exp() * 0.12;
            }
        }
        Body::Star(at, wide) => {
            let at = at.normalize();
            let r = (1.0 - d.dot(at).max(0.0).powi(2)).sqrt() / wide;
            let warm = p(5) + Vec3::new(0.9, 0.45, 0.16);
            if r < 1.0 && d.dot(at) > 0.0 {
                let boil = fbm(d * 26.0 / (wide * 4.0).max(0.4), 13, 5);
                c = warm.lerp(Vec3::new(1.0, 0.86, 0.6), step(0.35, 0.75, boil)) * (2.2 + boil * 3.0) * (1.0 - r.powi(6) * 0.5);
                open = 0.0;
            } else if d.dot(at) > 0.0 {
                // Its breath, in rays.
                let side = d - at * d.dot(at);
                let ray = 0.6 + 0.7 * fbm(side.normalize_or_zero() * 4.0, 8, 4);
                c += warm * ((-(r - 1.0) * 3.0).exp() * 1.6 + (-(r - 1.0) * 0.55).exp() * 0.35 * ray);
            }
        }
    }
    if N == 5 {
        // Curtains of light over the ice.
        let w = d.x * 5.0 + (d.z * 3.0).sin() + fbm(d * 3.0, 31, 3) * 3.0;
        let k = (1.0 - (w.sin() * 1.6).abs()).max(0.0) * step(0.05, 0.25, up) * step(0.8, 0.35, up);
        c += Vec3::new(0.12, 0.5, 0.34) * k * (0.35 + 0.65 * noise(Vec3::new(d.x * 60.0, 0.0, d.z * 60.0), 6)) * 0.55;
    }
    c + stars(d, 0.035) * open.max(0.0) * 1.2
}

const LOOKS: [fn(Vec3) -> Vec3; 10] = [sky::<0>, sky::<1>, sky::<2>, sky::<3>, sky::<4>, sky::<5>, sky::<6>, sky::<7>, sky::<8>, sky::<9>];
const FAR: [f32; 10] = [420.0, 360.0, 380.0, 340.0, 300.0, 420.0, 280.0, 270.0, 360.0, 420.0];

pub fn air(n: usize) -> Air {
    let n = n % 10;
    let (from, lux) = SUNS[n];
    let warm = (paint(n, 5) * 0.6 + paint(n, 7) * 0.4) * 1.0 + 0.55;
    Air { name: crate::book::SKIES[n].name.into(), sky: std::sync::Arc::new(LOOKS[n]), sun_from: from, sun: warm / warm.max_element(), lux, fill: [3.0, 1.6, 4.6, 2.6, 2.8, 2.2, 3.0, 5.0, 3.0, 1.5][n], fog: paint(n, 3) * 0.95 + paint(n, 4) * 0.55, fog_far: FAR[n], shadow_far: 70.0 }
}

// ---- What goes by ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub enum Lane {
    /// Beside the way: from so far out to so far, and how high.
    Side(f32, f32, f32, f32),
    /// Laid end to end below (or above).
    Floor(f32),
    /// Around the box: you fly through it.
    Round,
}

pub struct Passing {
    pub shape: &'static str,
    pub count: u32,
    pub lane: Lane,
    /// Smallest and largest.
    pub size: (f32, f32),
    /// How it may turn: about the way up only, or any way.
    pub loose: bool,
    /// Metres between one and the next.
    pub gap: f32,
}

const fn by(shape: &'static str, count: u32, lane: Lane, size: (f32, f32), loose: bool, gap: f32) -> Passing {
    Passing { shape, count, lane, size, loose, gap }
}

pub const PASSING: [&[Passing]; 10] = [
    &[by("lift", 8, Lane::Side(44.0, 120.0, -30.0, -30.0), (0.8, 1.5), false, 56.0), by("roofs", 6, Lane::Floor(-46.0), (1.0, 1.0), false, 80.0), by("arch", 2, Lane::Round, (1.0, 1.0), false, 230.0), by("traffic", 8, Lane::Side(34.0, 80.0, -24.0, 26.0), (0.7, 1.3), false, 52.0)],
    &[by("cloud", 26, Lane::Side(24.0, 150.0, -52.0, -26.0), (0.8, 2.0), false, 17.0), by("float", 7, Lane::Side(40.0, 110.0, -20.0, 22.0), (0.8, 1.6), false, 64.0), by("cloud", 8, Lane::Side(60.0, 170.0, 10.0, 60.0), (0.5, 1.2), false, 56.0)],
    &[by("hulk", 7, Lane::Side(42.0, 115.0, -34.0, 30.0), (0.7, 1.7), true, 62.0), by("chip", 34, Lane::Side(24.0, 70.0, -30.0, 30.0), (0.5, 2.0), true, 12.0), by("ribs", 2, Lane::Round, (1.0, 1.0), false, 210.0)],
    &[by("rock0", 16, Lane::Side(32.0, 110.0, -45.0, 40.0), (3.0, 14.0), true, 27.0), by("rock1", 34, Lane::Side(24.0, 80.0, -34.0, 34.0), (0.6, 3.4), true, 12.0), by("rock2", 10, Lane::Side(60.0, 160.0, -80.0, -40.0), (14.0, 30.0), true, 44.0)],
    &[by("stem", 12, Lane::Side(66.0, 130.0, -40.0, -40.0), (0.8, 1.7), false, 36.0), by("pod", 26, Lane::Side(29.0, 85.0, -30.0, 32.0), (0.6, 2.4), true, 16.0), by("root", 3, Lane::Round, (1.0, 1.0), false, 150.0)],
    &[by("ice", 6, Lane::Floor(-34.0), (1.0, 1.0), false, 80.0), by("crag", 18, Lane::Side(38.0, 150.0, -36.0, -36.0), (0.6, 2.1), false, 25.0), by("chunk", 14, Lane::Side(25.0, 80.0, -20.0, 30.0), (0.6, 2.4), true, 30.0)],
    &[by("works", 6, Lane::Floor(-32.0), (1.0, 1.0), false, 80.0), by("stack", 12, Lane::Side(36.0, 110.0, -33.0, -33.0), (0.8, 1.5), false, 38.0), by("gantry", 3, Lane::Round, (1.0, 1.0), false, 150.0)],
    &[by("water", 6, Lane::Floor(-26.0), (1.0, 1.0), false, 80.0), by("hulk", 6, Lane::Side(44.0, 110.0, -30.0, -16.0), (0.8, 1.6), true, 70.0), by("mast", 12, Lane::Side(28.0, 80.0, -27.0, -27.0), (0.8, 1.5), false, 34.0)],
    &[by("keep", 6, Lane::Floor(-30.0), (1.0, 1.0), false, 80.0), by("spire", 12, Lane::Side(38.0, 110.0, -32.0, -32.0), (0.8, 1.7), false, 36.0), by("arch", 3, Lane::Round, (1.0, 1.0), false, 150.0)],
    &[by("array", 10, Lane::Side(36.0, 110.0, -36.0, 36.0), (0.8, 1.7), true, 44.0), by("jet", 7, Lane::Side(40.0, 130.0, -60.0, -60.0), (0.7, 1.6), false, 62.0), by("cinder", 40, Lane::Side(23.0, 90.0, -34.0, 34.0), (0.4, 1.8), true, 11.0), by("ribs", 2, Lane::Round, (1.0, 1.0), false, 230.0)],
];

/// A lump of stone, one across.
fn lump(s: &mut Sculpt, seed: u32, rough: f32, ink: Vec3) {
    let Ok(mesh) = Sphere::new(1.0).mesh().ico(5) else { return };
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
    let at: Vec<Vec3> = at
        .iter()
        .map(|p| {
            let p = Vec3::from(*p);
            let dent = (fbm(p * 1.1 + seed as f32 * 7.0, seed, 3) - 0.5) * 1.3 + (fbm(p * 3.4, seed + 9, 3) - 0.5) * 0.35;
            // A few great craters.
            let hole: f32 = (0..4).map(|i| { let c = Vec3::new(noise(Vec3::splat(i as f32 + 0.5), seed) - 0.5, noise(Vec3::splat(i as f32 + 7.5), seed) - 0.5, noise(Vec3::splat(i as f32 + 17.5), seed) - 0.5).normalize_or(Vec3::Y); step(0.80, 0.94, p.dot(c)) * 0.14 }).sum();
            p * (1.0 + dent * rough - hole) * Vec3::new(1.0, 0.78, 0.9)
        })
        .collect();
    let mut mesh = mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at.iter().map(|p| p.to_array()).collect::<Vec<_>>());
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    s.of(Surface::Concrete).add(mesh, Transform::IDENTITY, ink);
}

/// Lit windows on the side of something, `across` by `up` of them.
fn windows(s: &mut Sculpt, at: Vec3, right: Vec3, across: usize, up: usize, gap: Vec2, ink: Vec3, rng: &mut Rng) {
    let out = right.cross(Vec3::Y).abs();
    s.glow(1.6);
    for x in 0..across {
        for y in 0..up {
            if rng.chance(0.45) {
                let p = at + right * (x as f32 - (across as f32 - 1.0) * 0.5) * gap.x + Vec3::Y * y as f32 * gap.y;
                s.block(p, right.abs() * gap.x * 0.45 + Vec3::Y * gap.y * 0.35 + out * 0.12, ink * rng.range(0.4, 1.0));
            }
        }
    }
    s.plain();
}

/// Everything that goes by in this sky.
pub fn shapes(easel: &mut Easel, sky: usize) {
    let p = |n| paint(sky, n);
    let (dark, mid, light, warm, odd) = (p(2) * 3.0 + 0.035, p(3) * 2.8 + 0.05, p(4) * 2.4 + 0.07, p(5), p(7));
    let done: std::cell::RefCell<Vec<&str>> = default();
    for pass in PASSING[sky % 10] {
        if done.borrow().contains(&pass.shape) {
            continue;
        }
        done.borrow_mut().push(pass.shape);
        let mut s = Sculpt::new();
        let mut rng = Rng::new(sky as u64 * 31 + pass.shape.len() as u64);
        match pass.shape {
            "lift" => {
                // A lift to orbit: a tower of struts with cars climbing it, out of sight above.
                s.of(Surface::Panel).rod(Vec3::ZERO, Vec3::Y * 26.0, 9.0, 5.0, dark).rod(Vec3::Y * 26.0, Vec3::Y * 150.0, 2.4, 1.6, mid);
                for i in 0..6 {
                    let y = 26.0 + i as f32 * 20.0;
                    s.of(Surface::Panel).rod(Vec3::Y * y, Vec3::Y * (y + 2.2), 5.6, 5.6, light);
                    s.glow(2.0).ring(Vec3::Y * (y + 1.1), Vec3::Y, 5.7, 0.16, if i % 2 == 0 { odd } else { warm }).plain();
                    for (_, a) in around(4) {
                        s.of(Surface::Grime).rod(Vec3::Y * y + a * 5.0, Vec3::Y * (y + 20.0) + a * 5.0, 0.28, 0.28, mid);
                    }
                }
                windows(&mut s, Vec3::new(0.0, 4.0, 8.3), Vec3::X, 6, 7, Vec2::new(1.9, 2.6), warm, &mut rng);
                s.glow(3.0).block(Vec3::new(3.0, 60.0, 0.0), Vec3::new(1.6, 3.0, 1.6), warm);
            }
            "roofs" | "works" | "keep" => {
                // Decks and roofs, 80 metres of them, broken up so that speed can be seen.
                let slag = pass.shape == "works";
                s.of(if slag { Surface::Grime } else { Surface::Panel });
                for x in -6..=6 {
                    for z in 0..5 {
                        let h = rng.range(0.0, 1.0f32).powi(3) * if x == 0 { 3.0 } else { 15.0 };
                        let at = Vec3::new(x as f32 * 22.0, h - 12.0, z as f32 * 16.0 - 32.0);
                        s.block(at, Vec3::new(rng.range(12.0, 21.5), 24.0, rng.range(9.0, 15.8)), dark * rng.range(0.6, 1.5));
                    }
                }
                s.glow(1.5);
                for x in -6..=6 {
                    let x = x as f32 * 22.0 + 11.0;
                    if slag {
                        s.block(Vec3::new(x, -1.0, 0.0), Vec3::new(3.0, 0.4, 80.0), Vec3::new(1.6, 0.42, 0.06));
                    } else {
                        for z in 0..10 {
                            s.block(Vec3::new(x, 0.4, z as f32 * 8.0 - 36.0), Vec3::new(0.5, 0.3, 3.0), if x.abs() < 12.0 { odd } else { warm * 0.7 });
                        }
                    }
                }
            }
            "arch" | "gantry" => {
                let (w, h) = (31.0, 21.0);
                s.of(Surface::Panel);
                for x in [-w - 3.0, w + 3.0] {
                    s.block(Vec3::new(x, -20.0, 0.0), Vec3::new(6.0, 90.0, 5.0), mid);
                }
                s.block(Vec3::new(0.0, h + 3.0, 0.0), Vec3::new(w * 2.0 + 12.0, 6.0, 5.0), mid);
                s.of(Surface::Grime).block(Vec3::new(0.0, h + 7.0, 0.0), Vec3::new(w * 1.4, 3.0, 8.0), dark);
                s.glow(2.2);
                let ink = if pass.shape == "gantry" { Vec3::new(1.0, 0.4, 0.08) } else { odd };
                for x in [-w - 0.1, w + 0.1] {
                    s.block(Vec3::new(x, 0.0, 2.6), Vec3::new(0.5, h * 2.0, 0.3), ink);
                }
                s.block(Vec3::new(0.0, h - 0.1, 2.6), Vec3::new(w * 2.0, 0.5, 0.3), ink);
                for i in -5..=5 {
                    s.block(Vec3::new(i as f32 * 5.6, h + 3.0, 2.6), Vec3::new(2.2, 0.5, 0.2), warm);
                }
            }
            "traffic" => {
                s.of(Surface::Panel).block(Vec3::ZERO, Vec3::new(4.0, 3.0, 16.0), mid).block(Vec3::new(0.0, 2.2, 5.0), Vec3::new(2.4, 1.6, 4.0), light);
                s.glow(3.0).block(Vec3::new(0.0, 0.0, -8.1), Vec3::new(3.0, 1.0, 0.2), warm).block(Vec3::new(0.0, 0.2, 8.1), Vec3::new(3.0, 0.4, 0.2), odd);
            }
            "cloud" => {
                for i in 0..26 {
                    let a = i as f32 * 2.4;
                    let r = (i as f32).sqrt() * 3.9;
                    let k = (1.15 - i as f32 / 40.0) * rng.range(0.85, 1.1);
                    s.ball(Vec3::new(a.cos() * r * 1.4, -1.5 + rng.range(-1.0, 1.0), a.sin() * r), Vec3::new(9.5, 3.4, 8.5) * k, (p(5) * 0.75 + p(7) * 0.3 + 0.16).lerp(p(3), i as f32 / 60.0));
                }
            }
            "float" => {
                // A station hung from balloons.
                s.of(Surface::Panel).rod(Vec3::Y * -1.5, Vec3::Y * 1.5, 7.0, 8.5, mid).rod(Vec3::Y * -7.0, Vec3::Y * -1.5, 1.0, 5.0, dark);
                for (_, a) in around(3) {
                    s.of(Surface::Fabric).ball(a * 7.0 + Vec3::Y * 15.0, Vec3::new(5.0, 6.4, 5.0), warm * 1.1);
                    s.of(Surface::Grime).rod(a * 6.0 + Vec3::Y * 1.5, a * 7.0 + Vec3::Y * 9.0, 0.16, 0.16, dark);
                }
                s.glow(2.2).ring(Vec3::Y * 0.4, Vec3::Y, 8.4, 0.18, odd);
                windows(&mut s, Vec3::new(0.0, -0.4, 7.8), Vec3::X, 5, 1, Vec2::new(1.6, 1.0), warm, &mut rng);
            }
            "hulk" => {
                // A dead ship: plates over ribs, broken off at one end.
                s.of(Surface::Corroded).rod(Vec3::new(0.0, 0.0, -26.0), Vec3::new(0.0, 0.0, -8.0), 3.0, 8.0, mid).rod(Vec3::new(0.0, 0.0, -8.0), Vec3::new(0.0, 0.0, 9.0), 8.0, 7.4, mid);
                for i in 0..5 {
                    let z = 11.0 + i as f32 * 4.5;
                    s.ring(Vec3::new(0.0, 0.0, z), Vec3::Z, 7.2 - i as f32 * 0.7, 0.5, light);
                }
                for x in [-3.5f32, 0.5, 4.0] {
                    s.rod(Vec3::new(x, -5.0, 8.0), Vec3::new(x * 0.8, -4.0, rng.range(18.0, 30.0)), 0.5, 0.4, dark);
                }
                s.block(Vec3::new(0.0, 9.0, -6.0), Vec3::new(3.0, 6.0, 9.0), mid).block(Vec3::new(9.0, -1.0, -4.0), Vec3::new(10.0, 0.9, 7.0), light);
                s.glow(1.4).block(Vec3::new(0.0, 10.5, -10.6), Vec3::new(2.0, 0.6, 0.2), odd).block(Vec3::new(4.0, 2.0, 9.2), Vec3::new(1.2, 1.2, 0.3), warm);
            }
            "chip" => {
                s.of(Surface::Corroded).block_at(Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, 0.3, 0.5, 0.0)), Vec3::new(3.4, 0.3, 2.2), light).block(Vec3::new(0.8, 0.5, 0.0), Vec3::new(0.4, 1.4, 1.2), mid).rod(Vec3::new(-2.0, 0.0, 0.0), Vec3::new(1.5, 0.9, 1.0), 0.14, 0.14, dark);
            }
            "ribs" => {
                for i in 0..5 {
                    let z = i as f32 * 9.0 - 18.0;
                    s.of(Surface::Corroded).ring(Vec3::new(0.0, 0.0, z), Vec3::Z, 33.0 - (i % 2) as f32 * 1.5, 1.3, mid);
                }
                for (_, a) in around(7) {
                    let q = Vec3::new(a.x, a.z, 0.0) * 33.5;
                    s.rod(q + Vec3::Z * -22.0, q + Vec3::Z * rng.range(6.0, 24.0), 0.7, 0.7, dark);
                }
                s.glow(1.6);
                for (i, a) in around(9) {
                    s.ball(Vec3::new(a.x, a.z, 0.0) * 31.6 + Vec3::Z * (i * 5.0).sin() * 9.0, Vec3::splat(0.4), warm);
                }
            }
            "rock0" | "rock1" | "rock2" | "chunk" => {
                let ice = pass.shape == "chunk";
                lump(&mut s, pass.shape.as_bytes()[4] as u32, if ice { 0.5 } else { 0.75 }, if ice { p(5) * 1.4 + 0.1 } else { mid + warm * 0.35 });
            }
            "stem" => {
                // It grows up and over, with lit pods hanging from it.
                let mut at = Vec3::ZERO;
                let mut way = Vec3::new(0.15, 1.0, 0.0);
                for i in 0..13 {
                    let next = at + way.normalize() * 7.0;
                    s.of(Surface::Foliage).rod(at, next, 3.2 - i as f32 * 0.21, 3.0 - i as f32 * 0.21, light).ball(next, Vec3::splat(3.0 - i as f32 * 0.21), light);
                    if i > 4 {
                        let d = next + Vec3::new(rng.range(-3.0, 3.0), -5.0, rng.range(-3.0, 3.0));
                        s.rod(next, d, 0.15, 0.1, mid).ball(d + Vec3::Y * 0.5, Vec3::new(0.95, 1.1, 0.95), light).glow(0.9).ball(d, Vec3::new(0.85, 1.2, 0.85), odd).plain();
                    }
                    at = next;
                    way += Vec3::new(-0.13, -0.09, rng.range(-0.12, 0.12));
                }
                for (a, d) in around(6) {
                    s.plate(&[at, at + d * 5.0 + Vec3::Y * 1.5, at + d * 8.0 + Vec3::Y * (a.sin() - 1.0), at + Vec3::new((a + 0.7).sin(), 0.2, (a + 0.7).cos()) * 5.0], warm);
                }
            }
            "pod" => {
                s.of(Surface::Foliage).ball(Vec3::ZERO, Vec3::new(1.0, 1.3, 1.0), light);
                for (_, a) in around(5) {
                    s.rod(a * 0.9, a * 2.2 + Vec3::Y * 1.4, 0.12, 0.03, warm);
                }
                // Lit from within, behind its ribs.
                s.glow(0.55).ball(Vec3::Y * -0.1, Vec3::new(1.02, 1.2, 1.02), odd);
                for (_, a) in around(9) {
                    let (from, mid, to) = (Vec3::Y * 1.3, a * 1.08 - Vec3::Y * 0.1, Vec3::Y * -1.45);
                    s.of(Surface::Foliage).rod(from, mid, 0.09, 0.14, light).rod(mid, to, 0.14, 0.06, light);
                }
                s.glow(1.6).ball(Vec3::Y * -1.4, Vec3::splat(0.22), odd);
            }
            "root" => {
                for i in 0..3 {
                    s.of(Surface::Foliage).ring(Vec3::new(rng.range(-3.0, 3.0), rng.range(-2.0, 2.0), i as f32 * 6.0), Vec3::new(rng.range(-0.3, 0.3), rng.range(-0.3, 0.3), 1.0), 34.0 + i as f32, 1.6, mid + light * 0.3);
                }
                s.glow(1.7);
                for (i, a) in around(16) {
                    s.ball(Vec3::new(a.x, a.z, 0.0) * 31.8 + Vec3::Z * (i * 3.0).sin() * 5.0, Vec3::splat(0.55), odd);
                }
            }
            "ice" => {
                let mut quilt = |x0: f32, z0: f32, w: f32, d: f32| {
                    let h = |x: f32, z: f32| fbm(Vec3::new(x * 0.03, 0.0, (z.rem_euclid(80.0) / 80.0 * TAU).sin() * 1.3), 4, 4) * 11.0 - 8.0;
                    let c = [Vec3::new(x0, h(x0, z0), z0), Vec3::new(x0, h(x0, z0 + d), z0 + d), Vec3::new(x0 + w, h(x0 + w, z0 + d), z0 + d), Vec3::new(x0 + w, h(x0 + w, z0), z0)];
                    let ink = (p(5) * 0.9 + 0.07) * (0.75 + 0.5 * noise(Vec3::new(x0, 0.0, z0) * 0.09, 2));
                    s.plate(&c[..3], ink).plate(&[c[0], c[2], c[3]], ink * 0.93);
                };
                for x in -14..14 {
                    for z in 0..8 {
                        quilt(x as f32 * 11.0, z as f32 * 10.0 - 40.0, 11.0, 10.0);
                    }
                }
            }
            "crag" => {
                for (x, z, r, h, l) in [(0.0, 0.0, 10.0, 42.0, 0.15), (9.0, 4.0, 7.0, 26.0, 0.3), (-8.0, 5.0, 6.5, 20.0, -0.2), (3.0, -8.0, 6.0, 30.0, 0.05)] {
                    // A broken peak: rings of corners, each a little off, with snow on what looks up.
                    let ring = |k: usize| -> Vec<Vec3> {
                        let up = [0.0f32, 0.3, 0.55, 0.8, 1.0][k];
                        (0..7).map(|i| { let a = (i as f32 + (k % 2) as f32 * 0.5) / 7.0 * TAU; let far = r * (1.0 - up).powf(0.8) * (0.7 + 0.6 * noise(Vec3::new(a * 2.0, up * 9.0, x), 5)); Vec3::new(x + a.cos() * far + l * h * up, h * up - 3.0 + noise(Vec3::new(a * 3.0, k as f32, z), 8) * 3.0 * (up > 0.0 && up < 1.0) as u8 as f32, z + a.sin() * far) }).collect()
                    };
                    for k in 0..4 {
                        let (low, high) = (ring(k), ring(k + 1));
                        for i in 0..7 {
                            let j = (i + 1) % 7;
                            let (rock, snow) = (p(4) * 1.3 + p(3) * 0.5, p(5) * 1.3 + 0.18);
                            let far = if k % 2 == 0 { [[low[i], high[i], low[j]], [low[j], high[i], high[j]]] } else { [[low[i], high[i], high[j]], [low[i], high[j], low[j]]] };
                            for t in far {
                                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y);
                                s.of(Surface::Plain).plate(&t, if k == 3 || n.y > 0.34 { snow } else { rock * (0.8 + 0.4 * noise(t[0], 3)) });
                            }
                        }
                    }
                }
                s.glow(0.8).gem(Vec3::new(6.0, 5.0, 9.0), Vec3::new(1.4, 5.0, 1.4), Vec3::new(0.35, 0.8, 1.0)).gem(Vec3::new(8.0, 3.0, 9.5), Vec3::new(1.0, 3.4, 1.0), Vec3::new(0.35, 0.8, 1.0));
            }
            "stack" => {
                s.of(Surface::Brick).rod(Vec3::ZERO, Vec3::Y * 46.0, 6.5, 4.0, mid).of(Surface::Grime).rod(Vec3::Y * 44.0, Vec3::Y * 48.0, 5.0, 5.0, dark);
                s.block(Vec3::new(10.0, 9.0, 0.0), Vec3::new(14.0, 18.0, 16.0), dark).rod(Vec3::new(4.0, 14.0, 5.0), Vec3::new(4.0, 40.0, 5.0), 0.8, 0.8, light);
                s.glow(2.6).ring(Vec3::Y * 48.0, Vec3::Y, 4.4, 0.4, Vec3::new(1.0, 0.36, 0.06)).ball(Vec3::Y * 47.6, Vec3::new(3.8, 0.8, 3.8), Vec3::new(1.0, 0.45, 0.08));
                windows(&mut s, Vec3::new(10.0, 4.0, 8.1), Vec3::X, 5, 5, Vec2::new(2.4, 2.8), Vec3::new(1.0, 0.45, 0.12), &mut rng);
            }
            "water" => {
                s.block(Vec3::Y * -0.6, Vec3::new(330.0, 1.0, 80.0), p(1) * 0.7);
                for _ in 0..70 {
                    let at = Vec3::new(rng.range(-130.0, 130.0), 0.0, rng.range(-40.0, 40.0));
                    s.block(at, Vec3::new(rng.range(2.0, 12.0), 0.06, 0.25), p(4) * rng.range(0.5, 1.2));
                }
            }
            "mast" => {
                s.of(Surface::Planks).rod(Vec3::ZERO, Vec3::Y * 24.0, 0.7, 0.35, light).rod(Vec3::new(-5.0, 17.0, 0.0), Vec3::new(5.0, 18.5, 0.0), 0.3, 0.3, light);
                for (x, y) in [(-4.6, 14.6), (4.6, 16.0), (0.0, 22.0)] {
                    s.glow(2.4).ball(Vec3::new(x, y, 0.8), Vec3::new(0.7, 0.9, 0.7), odd);
                }
            }
            "spire" => {
                s.of(Surface::Panel).block(Vec3::Y * 12.0, Vec3::new(16.0, 24.0, 16.0), dark).block(Vec3::Y * 34.0, Vec3::new(10.0, 24.0, 10.0), mid).rod(Vec3::Y * 46.0, Vec3::Y * 76.0, 3.6, 0.4, light);
                for y in [24.0, 46.0] {
                    s.block(Vec3::Y * y, Vec3::new(17.0 - y * 0.12, 1.6, 17.0 - y * 0.12), light);
                }
                windows(&mut s, Vec3::new(0.0, 4.0, 8.1), Vec3::X, 7, 7, Vec2::new(2.0, 2.7), odd, &mut rng);
                windows(&mut s, Vec3::new(0.0, 26.0, 5.1), Vec3::X, 4, 6, Vec2::new(2.0, 2.7), warm, &mut rng);
                s.glow(3.0).ball(Vec3::Y * 76.0, Vec3::splat(0.8), Vec3::new(1.0, 0.25, 0.2));
            }
            "array" => {
                s.of(Surface::Grime).rod(Vec3::X * -14.0, Vec3::X * 14.0, 0.5, 0.5, dark);
                for i in -3..=3 {
                    if i != 0 {
                        s.of(Surface::Panel).block(Vec3::new(i as f32 * 4.1, 0.0, 0.0), Vec3::new(3.7, 15.0, 0.25), p(6) * 0.6);
                        s.glow(0.7).block(Vec3::new(i as f32 * 4.1, 0.0, 0.0), Vec3::new(0.14, 15.0, 0.3), warm).block(Vec3::new(i as f32 * 4.1, 0.0, 0.0), Vec3::new(3.7, 0.14, 0.3), warm);
                    }
                }
                s.of(Surface::Panel).rod(Vec3::Z * -3.0, Vec3::Z * 3.0, 2.2, 2.2, mid);
            }
            "jet" => {
                for i in 0..4 {
                    let k = 1.0 - i as f32 * 0.22;
                    s.plain().rod(Vec3::ZERO, Vec3::Y * 130.0 * (0.6 + i as f32 * 0.13), 5.5 * k, 0.6 * k, Vec3::ONE);
                }
            }
            _ => {
                lump(&mut s, 3, 0.7, dark);
                s.glow(1.4).ball(Vec3::ZERO, Vec3::new(0.86, 0.68, 0.78), Vec3::new(1.0, 0.3, 0.05));
            }
        }
        easel.shape(format!("{}{sky}", pass.shape), s);
    }
}

/// Puts up what goes by at this moment; `gone` is how many metres have been flown.
pub fn pass(easel: &mut Easel, sky: usize, gone: f32, thin: f32) {
    let sky = sky % 10;
    for (k, p) in PASSING[sky].iter().enumerate() {
        let name = format!("{}{sky}", p.shape);
        let round = p.count as f32 * p.gap;
        let count = if matches!(p.lane, Lane::Side(..)) { ((p.count as f32 * thin) as u32).max(3) } else { p.count };
        for i in 0..count {
            let along = i as f32 * p.gap + gone;
            let turn = (along / round).floor();
            let z = along - turn * round - round + 40.0;
            // Another one each time round.
            let mut rng = Rng::new((i as u64 + 1) * 7919 + (turn as i64 as u64).wrapping_mul(104_729) + k as u64 * 31);
            rng.next_u64();
            let size = rng.range(p.size.0, p.size.1);
            let at = match p.lane {
                Lane::Side(near, far, low, high) => {
                    let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
                    let k = rng.unit();
                    Transform::from_xyz(side * (near + (far - near) * k * k + size), rng.range(low, high + 0.01), z)
                }
                Lane::Floor(y) => Transform::from_xyz(0.0, y, z),
                Lane::Round => Transform::from_xyz(0.0, 0.0, z),
            };
            let turned = if !matches!(p.lane, Lane::Side(..)) {
                Quat::IDENTITY
            } else if p.loose {
                Quat::from_euler(EulerRot::YXZ, rng.unit() * TAU, rng.unit() * TAU, rng.unit() * TAU) * Quat::from_rotation_y(gone * 0.004 * rng.range(-1.0, 1.0))
            } else {
                // What grows leans in over the way.
                Quat::from_rotation_y(if p.shape == "stem" { if at.translation.x > 0.0 { 0.0 } else { PI } } else { (rng.below(4) as f32) * PI * 0.5 * (p.shape != "traffic") as u8 as f32 })
            };
            easel.put_light(&name, at.with_rotation(turned).with_scale(Vec3::splat(size)), if p.shape == "jet" { Paint::Haze(Vec3::new(0.75, 0.30, 0.09)) } else { Paint::Own });
        }
    }
}
