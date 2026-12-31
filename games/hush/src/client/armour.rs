//! Suits of armour, sculpted: every shape a piece of a suit can have, by the words
//! [`crate::data::suits`] has for them. A piece is given the colours of its suit and put on
//! the part of the body it belongs to.

use super::{
    beings::{Mouth, WRIST, bell, ex, hood, skull, zed},
    steel::{BONE, IRON, LEATHER, ROPE, VOID},
};
use crate::data::gear::{Quality, Slot};
use crate::data::suits::{Belt, Boots, Chest, Cloak, Dye, Gloves, Helm, Legs, Mask, Shoulders, Suit};
use bevy::prelude::*;
use oz_engine::sculpt::{Clay, Fall, Shape, Stain, v};
use std::{
    f32::consts::{FRAC_PI_2, PI, TAU},
    sync::OnceLock,
};

/// What a piece is made in.
#[derive(Clone, Copy)]
pub struct Inks {
    pub metal: Stain,
    pub cloth: Stain,
    pub edge: Stain,
    pub glow: Option<u32>,
}

/// The edges of a thing with a name of its own.
const GILT: Stain = Stain(0xc0_90_38, 0.08);

fn blend(a: u32, b: u32, k: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |all, shift| {
        let part = |hex: u32| (hex >> shift & 0xff) as f32;
        all | ((part(a) + (part(b) - part(a)) * k) as u32) << shift
    })
}

impl Inks {
    /// The colours of a suit, by the state it is in: rubbish has rusted all one colour and
    /// gone out; the best is clean, picked out bright, and burns. A thing with a name has gold
    /// on it. Dye only takes on cloth.
    pub fn of(suit: Suit, quality: Quality, dye: Option<u32>) -> Self {
        const RUST: u32 = 0x4c_2c_1a;
        const MUD: u32 = 0x3a_32_26;
        let f = suit.facts();
        let (rot, filth, shine) = match quality {
            Quality::Wretched => (0.62, 0.26, 0.55),
            Quality::Worn => (0.22, 0.12, 0.85),
            Quality::Fine => (0.0, 0.0, 1.0),
            Quality::Dread | Quality::Named => (0.0, -0.12, 1.35),
        };
        let stain = |d: Dye, to: u32| Stain(blend(d.hex, to, rot), (d.filth + filth).clamp(0.02, 0.9));
        let cloth = Dye { hex: dye.unwrap_or(f.cloth.hex), ..f.cloth };
        Self {
            metal: stain(f.metal, RUST), cloth: stain(cloth, MUD), edge: if quality == Quality::Named { GILT } else { stain(f.edge, RUST).dim(shine) },
            glow: f.glow.filter(|_| quality >= Quality::Fine),
        }
    }

    fn lit(&self, s: &mut Shape, at: Vec3, size: f32) {
        if let Some(hex) = self.glow {
            s.ember(at, size, hex);
        }
    }

    /// A crack with whatever burns inside showing through it.
    fn crack(&self, s: &mut Shape, path: &[Vec3]) {
        let Some(hex) = self.glow else { return };
        let last = path.len() - 1;
        let line: Vec<_> = path.iter().enumerate().map(|(i, p)| (*p, if i == 0 || i == last { 0.0016 } else { 0.0062 })).collect();
        let mut t = Shape::default();
        t.tube(&line, 4, VOID);
        s.join(&t.alight(hex), Transform::IDENTITY);
    }
}

/// A door's worth of it.
const PINE: Stain = Stain(0x6a_4c_30, 0.46);

/// The middle of the head, from the top of the neck.
const CROWN: Vec3 = v(0.0, 0.152, 0.018);
const SIDES: [f32; 2] = [-1.0, 1.0];

/// The top of one shoulder.
fn shoulder(x: f32) -> Vec3 {
    v(x * 0.205, 1.425, 0.004)
}

fn spike(s: &mut Shape, at: Vec3, way: Vec3, long: f32, thick: f32, ink: Stain) {
    let way = way.normalize();
    s.tube(&[(at - way * thick, thick), (at + way * long * 0.45, thick * 0.62), (at + way * long, 0.0006)], 6, ink);
}

/// A horn or an antler: thick at the root, through these places, to a point.
fn horn(s: &mut Shape, path: &[Vec3], thick: f32, ink: Stain) {
    let last = (path.len() - 1) as f32;
    let line: Vec<_> = path.iter().enumerate().map(|(i, p)| (*p, (thick * (1.0 - i as f32 / last).powf(0.7)).max(0.0008))).collect();
    s.tube(&line, 7, ink);
    for (i, (p, r)) in line.iter().enumerate().take(line.len() - 1) {
        // Ridges, closer together toward the root.
        let next = line[i + 1];
        for k in 0..2 {
            let t = k as f32 * 0.45 + 0.1;
            s.tube(&[(p.lerp(next.0, t), r + (next.1 - r) * t + 0.0016), (p.lerp(next.0, t + 0.12), r + (next.1 - r) * (t + 0.12) + 0.0016)], 7, ink.dim(0.7));
        }
    }
}

fn ring(at: Vec3, w: f32, d: f32, r: f32) -> Vec<(Vec3, f32)> {
    (0..=18).map(|i| { let a = i as f32 / 18.0 * TAU; (at + v(a.sin() * w, 0.0, a.cos() * d), r) }).collect()
}

fn feather(s: &mut Shape, root: Vec3, tip: Vec3, across: Vec3, ink: Stain) {
    let wide = across.normalize() * root.distance(tip) * 0.13;
    let (low, high) = (root.lerp(tip, 0.22), root.lerp(tip, 0.72));
    s.sheet(&[root, root, root], &[low - wide * 0.7, low, low + wide * 0.7], ink.dim(0.8));
    s.sheet(&[low - wide * 0.7, low, low + wide * 0.7], &[high - wide, high, high + wide], ink);
    s.sheet(&[high - wide, high, high + wide], &[tip, tip, tip], ink.dim(1.1));
    s.tube(&[(root, 0.0032), (tip, 0.0008)], 3, ink.dim(1.5));
}

/// One skull, sculpted once, about as large as a head and with its middle at nought.
fn bare_skull() -> &'static Shape {
    static ONE: OnceLock<Shape> = OnceLock::new();
    ONE.get_or_init(|| skull(BONE, Mouth::Shut).moved(Transform::from_translation(-v(0.0, 0.11, -0.01))))
}

fn head_on(s: &mut Shape, at: Vec3, size: f32, turn: Quat, i: &Inks) {
    let by = Transform::from_translation(at).with_rotation(turn).with_scale(Vec3::splat(size));
    s.join(&bare_skull().moved(by), Transform::IDENTITY);
    for x in SIDES {
        i.lit(s, by.transform_point(v(x * 0.029, -0.006, -0.082)), 0.010 * size);
    }
}

/// A small thing with teeth all round, flat to whatever it is on. `out`: which way it faces.
fn cog(s: &mut Shape, at: Vec3, size: f32, out: Quat, ink: Stain, edge: Stain) {
    let to = |p: Vec3| at + out * p;
    let rim: Vec<_> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; (to(v(a.cos() * size, a.sin() * size, 0.0)), size * 0.13) }).collect();
    s.tube(&rim, 5, ink);
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        let way = v(a.cos(), a.sin(), 0.0);
        s.tube(&[(to(way * size), size * 0.12), (to(way * size * 1.30), size * 0.09)], 4, edge);
        if i % 2 == 0 {
            s.tube(&[(to(Vec3::ZERO), size * 0.08), (to(way * size), size * 0.07)], 4, ink.dim(1.2));
        }
    }
    s.tube(&[(to(v(0.0, 0.0, size * 0.10)), size * 0.24), (to(v(0.0, 0.0, -size * 0.22)), size * 0.18)], 7, edge);
}

fn candle(s: &mut Shape, at: Vec3, tall: f32, i: &Inks) {
    const WAX: Stain = Stain(0xb8_a8_84, 0.20);
    s.tube(&[(at - Vec3::Y * 0.02, 0.0150), (at + Vec3::Y * tall * 0.6, 0.0125), (at + Vec3::Y * tall, 0.0115)], 7, WAX);
    s.tube(&[(at + v(0.012, tall * 0.8, 0.004), 0.0045), (at + v(0.015, tall * 0.1, 0.005), 0.0062)], 4, WAX);
    if i.glow.is_some() {
        s.flame(at + Vec3::Y * (tall + 0.004), 0.040);
    }
}

/// Splinters of something clear.
fn splinters(s: &mut Shape, at: Vec3, way: Vec3, long: f32, many: usize, ink: Stain) {
    for k in 0..many {
        let a = k as f32 * 2.4 + at.x * 9.0;
        let out = (way.normalize() + v(a.cos() * 0.5, 0.15, a.sin() * 0.5)).normalize();
        let l = long * (1.0 - k as f32 / many as f32 * 0.6);
        s.tube(&[(at - out * 0.01, l * 0.11), (at + out * l * 0.6, l * 0.13), (at + out * l, 0.0006)], 4, ink);
    }
}

/// Fur: tufts lying one over the other, from places on something and out along it.
fn fur(s: &mut Shape, at: &[Vec3], fall: Vec3, long: f32, ink: Stain) {
    for (n, p) in at.iter().enumerate() {
        for k in 0..3 {
            let h = ((n * 3 + k) as f32 * 0.618).fract();
            let out = (v(p.x, 0.0, p.z).normalize_or(Vec3::Z) * 0.55 + fall + v((h - 0.5) * 0.8, 0.0, (h * 7.0).fract() * 0.5 - 0.25)).normalize();
            let l = long * (0.7 + h * 0.6);
            s.tube(&[(*p, 0.020), (*p + out * l * 0.55, 0.014), (*p + out * l + fall * l * 0.3, 0.0008)], 4, ink.dim(0.75 + h * 0.6));
        }
    }
}

// ---- the head ------------------------------------------------------------------------------

/// Nothing of the face is to be seen under it, so nothing is put on the face either.
pub fn hides_face(helm: Helm) -> bool {
    matches!(helm, Helm::Slit | Helm::Sack | Helm::Bell | Helm::Cage)
}

/// A close cap of metal down to the brow, open at the face.
fn shell(c: &mut Clay, grow: f32, ink: Stain) {
    c.ball(CROWN + v(0.0, 0.004, 0.002), v(0.0735, 0.0850, 0.0925) + Vec3::splat(grow), ink);
    c.soft(0.002);
    c.slab(v(0.0, 0.056, -0.066), v(0.058, 0.084, 0.110), 0.012, Quat::IDENTITY, VOID).cut();
    c.slab(v(0.0, -0.020, 0.050), v(0.2, 0.058, 0.2), 0.010, Quat::IDENTITY, VOID).cut();
    c.soft(0.006);
}

/// Rays or wings are about the head, not on it; everything else sits on `head`.
pub fn helm(head: Shape, helm: Helm, i: &Inks) -> Shape {
    let mut s = head;
    let mut c = Clay::new(0.006, 0.0022);
    match helm {
        Helm::Kettle => {
            c.lathe(v(0.0, 0.160, 0.018), &[(0.0, 0.152), (0.008, 0.148), (0.022, 0.096), (0.060, 0.090), (0.100, 0.064), (0.122, 0.012)], 1.08, i.metal);
            c.fire(0.0085, &mut s);
            s.tube(&ring(v(0.0, 0.160, 0.018), 0.152, 0.164, 0.0050), 5, i.edge);
            s.tube(&[(v(0.0, 0.190, -0.092), 0.006), (v(0.0, 0.286, 0.010), 0.007), (v(0.0, 0.196, 0.118), 0.006)], 5, i.edge);
            // Mail, down to the shoulders.
            for k in 0..9 {
                let y = 0.140 - k as f32 * 0.021;
                let w = 0.088 + k as f32 * 0.0045;
                let turn: Vec<_> = (0..=14).map(|n| { let a = (n as f32 / 14.0 - 0.5) * TAU * 0.74; (v(a.sin() * w, y, 0.016 + a.cos() * w * 1.12), 0.0105) }).collect();
                s.tube(&turn, 5, IRON.dim(if k % 2 == 0 { 1.1 } else { 0.8 }));
            }
        }
        Helm::Slit => {
            c.lathe(v(0.0, -0.020, 0.006), &[(0.0, 0.116), (0.05, 0.106), (0.16, 0.108), (0.235, 0.100), (0.285, 0.058), (0.300, 0.004)], 1.16, i.metal);
            c.bone(v(0.0, 0.262, -0.080), v(0.0, 0.000, -0.136), 0.012, 0.016, i.metal.dim(1.15));
            c.soft(0.002);
            c.slab(v(0.0, 0.140, -0.120), v(0.070, 0.0075, 0.060), 0.003, Quat::IDENTITY, VOID).cut();
            for x in SIDES {
                for n in 0..6 {
                    let (a, b) = (n % 2, n / 2);
                    c.ball(v(x * (0.030 + a as f32 * 0.020), 0.100 - b as f32 * 0.026, -0.126), v(0.0045, 0.0085, 0.030), VOID).cut();
                }
            }
            c.fire(0.0078, &mut s);
            s.tube(&ring(v(0.0, -0.014, 0.006), 0.117, 0.136, 0.0080), 5, i.edge);
            s.tube(&ring(v(0.0, 0.214, 0.006), 0.104, 0.121, 0.0062), 5, i.edge);
            for x in SIDES {
                s.tube(&[(v(x * 0.012, 0.160, -0.137), 0.0055), (v(x * 0.090, 0.158, -0.076), 0.0055)], 5, i.edge);
                i.lit(&mut s, v(x * 0.032, 0.140, -0.098), 0.0085);
            }
        }
        Helm::Brim => {
            c.lathe(v(0.0, 0.176, 0.018), &[(-0.012, 0.232), (0.000, 0.214), (0.016, 0.104), (0.040, 0.092), (0.110, 0.082), (0.170, 0.060), (0.182, 0.020)], 1.05, i.cloth);
            c.slab(v(0.03, 0.352, 0.02), v(0.10, 0.020, 0.030), 0.02, zed(0.35), VOID).cut();
            c.fire(0.0095, &mut s);
            s.tube(&ring(v(0.0, 0.206, 0.018), 0.100, 0.106, 0.0110), 5, LEATHER.dim(0.6));
            s.tube(&[(v(-0.020, 0.196, -0.094), 0.0045), (v(0.020, 0.196, -0.094), 0.0045), (v(0.020, 0.224, -0.092), 0.0045), (v(-0.020, 0.224, -0.092), 0.0045), (v(-0.020, 0.196, -0.094), 0.0045)], 4, i.edge);
            feather(&mut s, v(0.094, 0.210, 0.030), v(0.165, 0.420, 0.090), Vec3::Z, i.edge.dim(0.6));
            s.tube(&ring(v(0.0, 0.164, 0.018), 0.230, 0.241, 0.0055), 4, i.cloth.dim(0.6));
        }
        Helm::Fishjaw => {
            // It looks out from between the teeth of something.
            c.egg(v(0.0, 0.190, 0.000), v(0.104, 0.080, 0.160), ex(-0.20), i.metal).egg(v(0.0, 0.012, -0.016), v(0.098, 0.036, 0.122), ex(0.14), i.metal.dim(0.9));
            c.soft(0.004);
            c.ball(v(0.0, 0.092, -0.080), v(0.074, 0.070, 0.120), VOID).cut();
            c.fire(0.0088, &mut s);
            for n in 0..11 {
                let a = (n as f32 / 10.0 - 0.5) * 2.5;
                let at = v(a.sin() * 0.082, 0.150, -0.036 - a.cos() * 0.100);
                spike(&mut s, at, v(0.0, -1.0, 0.12), 0.034 + (n % 3) as f32 * 0.010, 0.0062, BONE);
                spike(&mut s, at + v(0.0, -0.118, 0.012), v(0.0, 1.0, 0.10), 0.026 + ((n + 1) % 3) as f32 * 0.008, 0.0055, BONE);
            }
            for x in SIDES {
                s.eye(v(x * 0.088, 0.218, -0.074), 0.020, Stain(0xc8_c4_90, 0.1), VOID, i.glow.unwrap_or(0));
                let (a, b) = (v(x * 0.096, 0.190, 0.030), v(x * 0.100, 0.060, 0.040));
                let out: Vec<Vec3> = (0..5).map(|n| { let t = n as f32 / 4.0; a.lerp(b, t) + v(x * (0.090 - t * 0.03), 0.030 - t * 0.05, 0.070 - (n % 2) as f32 * 0.035) }).collect();
                s.sheet(&(0..5).map(|n| a.lerp(b, n as f32 / 4.0)).collect::<Vec<_>>(), &out, i.edge.dim(0.8));
            }
            for n in 0..6 {
                let t = n as f32 / 5.0;
                spike(&mut s, v(0.0, 0.262 - t * t * 0.11, -0.070 + t * 0.215), v(0.0, 1.0 - t * 0.5, 0.35 + t), 0.085 - (t - 0.3).abs() * 0.06, 0.010, i.edge);
            }
        }
        Helm::Cage => {
            c.lathe(v(0.0, 0.252, 0.010), &[(0.0, 0.124), (0.014, 0.120), (0.040, 0.070), (0.060, 0.030), (0.090, 0.018), (0.100, 0.002)], 1.0, i.metal);
            c.lathe(v(0.0, -0.020, 0.010), &[(0.0, 0.128), (0.022, 0.116)], 1.0, i.metal);
            c.ball(v(0.0, 0.110, 0.012), v(0.082, 0.120, 0.098), i.cloth.dim(0.5));
            c.fire(0.0088, &mut s);
            for n in 0..14 {
                let a = n as f32 / 14.0 * TAU;
                let at = |y: f32, r: f32| v(a.sin() * r, y, 0.010 + a.cos() * r);
                s.tube(&[(at(0.000, 0.116), 0.0044), (at(0.130, 0.124), 0.0040), (at(0.256, 0.118), 0.0044)], 4, i.edge);
            }
            s.tube(&ring(v(0.0, 0.130, 0.010), 0.124, 0.124, 0.0050), 4, i.metal.dim(1.3));
            // The dial of it is where a face would be.
            dial(&mut s, v(0.0, 0.120, -0.092), 0.066, i);
            cog(&mut s, v(0.0, 0.362, 0.010), 0.030, Quat::IDENTITY, i.metal, i.edge);
        }
        Helm::Antlers => {
            s = over(hood(i.cloth, 0.55), &s.moved(Transform::from_translation(v(0.0, 0.0, -0.016)).with_scale(Vec3::splat(0.95))));
            // The skull of it lies along the top of the head.
            c.ball(v(0.0, 0.268, 0.030), v(0.058, 0.050, 0.078), i.metal).bone(v(0.0, 0.262, -0.030), v(0.0, 0.196, -0.186), 0.038, 0.021, i.metal);
            c.soft(0.004);
            for x in SIDES {
                c.ball(v(x * 0.040, 0.262, -0.036), v(0.020, 0.018, 0.022), VOID).cut();
                c.ball(v(x * 0.010, 0.204, -0.196), v(0.007, 0.010, 0.022), VOID).cut();
            }
            c.fire(0.0080, &mut s);
            for x in SIDES {
                i.lit(&mut s, v(x * 0.040, 0.262, -0.040), 0.010);
                let beam = [v(x * 0.036, 0.300, 0.040), v(x * 0.110, 0.380, 0.075), v(x * 0.205, 0.470, 0.060), v(x * 0.250, 0.580, 0.010), v(x * 0.225, 0.690, -0.040)];
                horn(&mut s, &beam, 0.018, i.edge);
                for (at, way, long) in [(beam[1], v(x * 0.1, 0.9, -0.9), 0.120), (beam[2], v(x * 0.9, 0.7, -0.4), 0.130), (beam[2], v(x * -0.1, 1.0, 0.2), 0.110), (beam[3], v(x * 0.9, 0.8, 0.1), 0.110)] {
                    spike(&mut s, at, way, long, 0.0098, i.edge);
                }
            }
        }
        Helm::Horned => {
            shell(&mut c, 0.016, i.metal);
            c.bone(v(0.0, 0.176, -0.094), v(0.0, 0.082, -0.124), 0.013, 0.007, i.metal.dim(1.2));
            for x in SIDES {
                c.egg(v(x * 0.074, 0.058, -0.040), v(0.014, 0.060, 0.044), zed(x * 0.12), i.metal);
                c.bone(v(x * 0.012, 0.166, -0.104), v(x * 0.078, 0.190, -0.056), 0.012, 0.010, i.metal.dim(1.2));
            }
            c.fire(0.0082, &mut s);
            for x in SIDES {
                horn(&mut s, &[v(x * 0.074, 0.212, 0.004), v(x * 0.142, 0.226, 0.000), v(x * 0.206, 0.282, -0.030), v(x * 0.216, 0.372, -0.074), v(x * 0.172, 0.452, -0.110)], 0.030, i.edge);
                s.tube(&[(v(x * 0.070, 0.210, 0.004), 0.036), (v(x * 0.090, 0.214, 0.004), 0.034)], 9, i.metal.dim(1.3));
                i.crack(&mut s, &[v(x * 0.030, 0.246, -0.052), v(x * 0.048, 0.222, -0.076), v(x * 0.034, 0.196, -0.098)]);
            }
            for n in 0..5 {
                spike(&mut s, v(0.0, 0.252 - (n as f32 - 1.5).powi(2) * 0.006, -0.050 + n as f32 * 0.034), v(0.0, 1.0, 0.25), 0.038, 0.009, i.metal.dim(1.2));
            }
        }
        Helm::Hood => {
            s = over(hood(i.cloth, 0.75), &s.moved(Transform::from_translation(v(0.0, 0.0, -0.018)).with_scale(Vec3::splat(0.95))));
            // A band across the brow, with small things hung from it.
            let band: Vec<_> = (0..=12).map(|n| { let a = (n as f32 / 12.0 - 0.5) * 2.6; (v(a.sin() * 0.106, 0.206 + a.cos() * 0.026, 0.006 - a.cos() * 0.118), 0.0052) }).collect();
            for p in band.iter().step_by(2) {
                s.tube(&[(p.0, 0.0022), (p.0 - Vec3::Y * 0.020, 0.0022), (p.0 - Vec3::Y * 0.030, 0.0060), (p.0 - Vec3::Y * 0.040, 0.0010)], 4, i.edge);
            }
            s.tube(&band, 5, i.edge);
            for x in SIDES {
                s.rag(&[v(x * 0.100, 0.040, -0.020), v(x * 0.112, 0.040, 0.040)], v(x * 0.02, -0.34, -0.02), 0.35, i.cloth.dim(0.8));
            }
        }
        Helm::Halo => {
            shell(&mut c, 0.012, i.metal);
            c.fire(0.0085, &mut s);
            s.tube(&ring(v(0.0, 0.178, 0.018), 0.090, 0.108, 0.0072), 5, i.edge);
            let at = v(0.0, 0.176, 0.118);
            for (r, thick) in [(0.120, 0.0062), (0.150, 0.0038)] {
                let round: Vec<_> = (0..=26).map(|n| { let a = n as f32 / 26.0 * TAU; (at + v(a.sin() * r, a.cos() * r, 0.0), thick) }).collect();
                s.tube(&round, 5, i.edge);
            }
            for n in 0..24 {
                let a = n as f32 / 24.0 * TAU;
                let way = v(a.sin(), a.cos(), 0.0);
                if way.y > -0.72 {
                    spike(&mut s, at + way * 0.150, way, if n % 3 == 0 { 0.150 } else if n % 3 == 1 { 0.060 } else { 0.090 }, 0.0068, i.edge);
                }
            }
            for n in 0..7 {
                let a = (n as f32 / 6.0 - 0.5) * 2.6;
                i.lit(&mut s, at + v(a.sin() * 0.135, a.cos() * 0.135, -0.006), 0.0075);
            }
            s.tube(&[(v(0.0, 0.150, 0.100), 0.010), (at, 0.010)], 5, i.metal);
        }
        Helm::Noose => {
            s = over(hood(i.cloth.dim(0.8), 0.45), &s.moved(Transform::from_translation(v(0.0, 0.0, -0.018)).with_scale(Vec3::splat(0.95))));
            for k in 0..6 {
                let y = 0.012 - k as f32 * 0.020;
                let turn: Vec<_> = ring(v(0.0, y, 0.008), 0.112 + k as f32 * 0.006, 0.108 + k as f32 * 0.005, 0.0135).into_iter().enumerate().map(|(n, (p, r))| (p + v(0.0, (n as f32 * 0.7 + k as f32 * 2.0).sin() * 0.006, 0.0), r)).collect();
                s.tube(&turn, 6, i.edge.dim(0.8 + (k % 3) as f32 * 0.18));
            }
            // The knot, under one ear, and what was cut.
            for k in 0..8 {
                let at = v(0.128, 0.030 + k as f32 * 0.019, 0.012);
                s.tube(&ring(at, 0.026, 0.026, 0.0098), 5, i.edge.dim(0.8 + (k % 2) as f32 * 0.3));
            }
            s.tube(&[(v(0.128, 0.170, 0.012), 0.013), (v(0.142, 0.290, 0.030), 0.013), (v(0.120, 0.390, 0.050), 0.012)], 6, i.edge);
            for n in 0..6 {
                let a = n as f32 * 1.05;
                s.tube(&[(v(0.120, 0.385, 0.050), 0.0040), (v(0.120 + a.cos() * 0.030, 0.445, 0.050 + a.sin() * 0.030), 0.0008)], 3, i.edge.dim(1.2));
            }
        }
        Helm::Crown => {
            shell(&mut c, 0.017, i.metal);
            c.bone(v(0.0, 0.176, -0.096), v(0.0, 0.072, -0.122), 0.012, 0.005, i.metal.dim(1.3));
            for x in SIDES {
                c.egg(v(x * 0.074, 0.056, -0.036), v(0.013, 0.066, 0.050), zed(x * 0.10), i.metal);
            }
            c.fire(0.0082, &mut s);
            s.tube(&ring(v(0.0, 0.196, 0.018), 0.092, 0.112, 0.0085), 5, i.edge);
            // Nine points, the tallest over the brow.
            const POINTS: usize = 9;
            for n in 0..POINTS {
                let a = n as f32 / POINTS as f32 * TAU;
                let tall = 0.150 + 0.115 * (0.5 + 0.5 * a.cos());
                let root = v(a.sin() * 0.092, 0.198, 0.018 - a.cos() * 0.112);
                let mut t = Clay::new(0.003, 0.001);
                let tip = root + v(a.sin() * 0.030, tall, -a.cos() * 0.034);
                t.bone(root, root.lerp(tip, 0.55), 0.013, 0.010, i.metal).bone(root.lerp(tip, 0.55), tip, 0.010, 0.0016, i.metal.dim(1.4));
                t.fire(0.0085, &mut s);
                if n % 3 == 0 {
                    i.lit(&mut s, root.lerp(tip, 0.10) + v(a.sin() * 0.014, 0.0, -a.cos() * 0.014), 0.0090);
                }
            }
        }
        Helm::HornedSkull => {
            shell(&mut c, 0.014, i.metal.dim(0.6));
            c.fire(0.0085, &mut s);
            head_on(&mut s, v(0.0, 0.246, -0.052), 0.74, ex(-0.30), i);
            for x in SIDES {
                // A ram's, all the way round.
                let curl: Vec<Vec3> = (0..=9).map(|n| { let t = n as f32 / 9.0; let a = -0.9 + t * 5.2; let r = 0.090 * (1.0 - t * 0.48); v(x * (0.080 + t * 0.110), 0.196 - a.sin() * -r, 0.040 + (1.0 - a.cos()) * r * 0.5 - a.cos() * r * 0.6) }).collect();
                horn(&mut s, &curl, 0.031, i.edge);
            }
            for n in 0..7 {
                let a = (n as f32 / 6.0 - 0.5) * 2.2;
                spike(&mut s, v(a.sin() * 0.088, 0.214, 0.030 + a.cos() * 0.088), v(a.sin(), 0.9, a.cos()), 0.075, 0.0085, i.edge);
            }
        }
        Helm::Sack => {
            c.egg(v(0.0, 0.130, 0.004), v(0.102, 0.150, 0.122), Quat::IDENTITY, i.edge).lathe(v(0.0, -0.050, 0.004), &[(0.0, 0.118), (0.040, 0.082), (0.070, 0.090)], 1.0, i.edge);
            for (at, r) in [(v(0.072, 0.262, 0.020), 0.036), (v(-0.060, 0.272, 0.024), 0.030)] {
                c.ball(at, Vec3::splat(r), i.edge.dim(0.9));
            }
            c.soft(0.004);
            c.egg(v(0.034, 0.140, -0.112), v(0.017, 0.013, 0.030), zed(0.3), VOID).cut().egg(v(-0.034, 0.144, -0.112), v(0.012, 0.016, 0.030), zed(-0.2), VOID).cut();
            c.fire(0.0092, &mut s);
            for k in 0..3 {
                s.tube(&ring(v(0.0, -0.008 - k as f32 * 0.012, 0.004), 0.090, 0.090, 0.0078), 5, ROPE);
            }
            // A mouth, drawn on with something that has run.
            const RED: Stain = Stain(0x68_0a_08, 0.1);
            for n in 0..9 {
                let x = (n as f32 / 8.0 - 0.5) * 0.120;
                let z = -0.112 + x * x * 7.0;
                let y = 0.062 + x * x * 5.0;
                s.tube(&[(v(x, y + 0.012, z), 0.0036), (v(x + 0.003, y - 0.014 - (n % 3) as f32 * 0.016, z + 0.004), 0.0022)], 4, RED);
            }
            s.tube(&[(v(-0.066, 0.092, -0.086), 0.0028), (v(0.0, 0.060, -0.117), 0.0034), (v(0.066, 0.092, -0.086), 0.0028)], 4, RED);
        }
        Helm::Crow => {
            s = over(hood(i.cloth, 0.5), &s.moved(Transform::from_translation(v(0.0, 0.0, -0.016)).with_scale(Vec3::splat(0.95))));
            c.ball(v(0.0, 0.270, 0.010), v(0.062, 0.054, 0.086), i.edge.dim(0.6)).bone(v(0.0, 0.262, -0.060), v(0.0, 0.226, -0.150), 0.030, 0.019, VOID.dim(1.5)).bone(v(0.0, 0.226, -0.150), v(0.0, 0.176, -0.226), 0.019, 0.003, VOID.dim(1.5));
            c.fire(0.0085, &mut s);
            for x in SIDES {
                i.lit(&mut s, v(x * 0.046, 0.280, -0.048), 0.0100);
            }
            for n in 0..30 {
                let (row, a) = (n / 10, (n % 10) as f32 / 9.0 * 4.0 - 2.0);
                let y = 0.250 - row as f32 * 0.085;
                let (w, d) = (0.082 + row as f32 * 0.024, 0.100 + row as f32 * 0.020);
                let root = v(a.sin() * w, y, 0.020 + a.cos() * d);
                feather(&mut s, root, root + v(a.sin() * 0.055, -0.060, 0.030 + a.cos() * 0.080), v(a.cos(), 0.0, -a.sin()), i.cloth.dim(0.8 + (n % 3) as f32 * 0.3));
            }
        }
        Helm::Bell => {
            c.lathe(v(0.0, -0.040, 0.006), &[(0.0, 0.168), (0.030, 0.150), (0.110, 0.124), (0.230, 0.110), (0.290, 0.086), (0.320, 0.040), (0.330, 0.004)], 1.04, i.metal);
            c.soft(0.002);
            c.slab(v(0.0, 0.136, -0.120), v(0.076, 0.0085, 0.060), 0.003, Quat::IDENTITY, VOID).cut().slab(v(0.0, 0.060, -0.130), v(0.0065, 0.060, 0.060), 0.003, Quat::IDENTITY, VOID).cut();
            c.fire(0.0085, &mut s);
            for (y, r) in [(-0.030, 0.164), (0.088, 0.128), (0.196, 0.114)] {
                s.tube(&ring(v(0.0, y, 0.006), r, r * 1.04, 0.0072), 5, i.edge);
            }
            let hang: Vec<_> = (0..=10).map(|n| { let a = n as f32 / 10.0 * PI; (v(a.cos() * 0.042, 0.280 + a.sin() * 0.070, 0.006), 0.012) }).collect();
            s.tube(&hang, 6, i.edge);
            for x in SIDES {
                i.lit(&mut s, v(x * 0.034, 0.136, -0.098), 0.0095);
            }
        }
        Helm::Rag => {
            c.ball(CROWN + v(0.0, 0.006, 0.004), v(0.092, 0.092, 0.112), i.cloth);
            c.soft(0.002);
            c.slab(v(0.0, 0.056, -0.066), v(0.090, 0.092, 0.110), 0.012, Quat::IDENTITY, VOID).cut();
            c.fire(0.0092, &mut s);
            for k in 0..4 {
                let turn: Vec<_> = ring(v(0.0, 0.164 + k as f32 * 0.016, 0.018), 0.094 - k as f32 * 0.004, 0.114 - k as f32 * 0.005, 0.0115).into_iter().enumerate().map(|(n, (p, r))| (p + v(0.0, (n as f32 * 0.6 + k as f32 * 1.7).sin() * 0.007, 0.0), r)).collect();
                s.tube(&turn, 5, i.cloth.dim(0.8 + (k % 2) as f32 * 0.35));
            }
            s.rag(&[v(0.040, 0.168, 0.124), v(-0.010, 0.160, 0.132), v(-0.050, 0.166, 0.120)], v(0.0, -0.26, 0.05), 0.6, i.cloth.dim(1.2));
        }
        Helm::Pot => {
            // It still has its handle, and something of the soup.
            c.lathe(v(0.0, 0.156, 0.018), &[(0.0, 0.110), (0.012, 0.106), (0.100, 0.104), (0.118, 0.092), (0.124, 0.010)], 1.10, i.metal);
            c.soft(0.012);
            c.ball(v(0.100, 0.236, -0.050), v(0.030, 0.034, 0.034), i.metal.dim(0.7)).cut();
            c.fire(0.0088, &mut s);
            s.tube(&ring(v(0.0, 0.158, 0.018), 0.112, 0.123, 0.0068), 5, i.edge);
            for x in SIDES {
                s.tube(&[(v(x * 0.104, 0.238, -0.012), 0.0070), (v(x * 0.150, 0.236, 0.000), 0.0070), (v(x * 0.150, 0.234, 0.040), 0.0070), (v(x * 0.104, 0.232, 0.050), 0.0070)], 5, i.edge);
                s.tube(&[(v(x * 0.096, 0.160, 0.0), 0.006), (v(x * 0.076, 0.080, -0.020), 0.006), (v(0.0, 0.000, -0.054), 0.006)], 4, ROPE);
            }
            const SOUP: Stain = Stain(0x5c_4c_20, 0.2);
            s.tube(&[(v(-0.052, 0.190, -0.086), 0.0095), (v(-0.054, 0.160, -0.098), 0.0065), (v(-0.055, 0.128, -0.094), 0.0010)], 5, SOUP);
        }
        Helm::Winged => {
            shell(&mut c, 0.016, i.metal);
            for x in SIDES {
                c.egg(v(x * 0.070, 0.050, -0.042), v(0.017, 0.074, 0.052), zed(x * 0.10), i.metal);
            }
            c.bone(v(0.0, 0.176, -0.096), v(0.0, 0.070, -0.124), 0.012, 0.006, i.metal.dim(1.2));
            c.fire(0.0082, &mut s);
            s.tube(&ring(v(0.0, 0.180, 0.018), 0.092, 0.111, 0.0068), 5, i.edge);
            for x in SIDES {
                // Blades, set like the feathers of a wing.
                for n in 0..6 {
                    let t = n as f32 / 5.0;
                    let root = v(x * 0.086, 0.170 + t * 0.040, -0.026 + t * 0.050);
                    let tip = v(x * (0.150 + (1.0 - t) * 0.045), 0.262 + t * 0.240, 0.060 + t * 0.120);
                    feather(&mut s, root, tip, v(0.0, 0.5, -1.0), if n % 2 == 0 { i.metal.dim(1.3) } else { i.edge });
                }
                cog(&mut s, v(x * 0.098, 0.176, -0.012), 0.017, Quat::from_rotation_y(x * FRAC_PI_2), i.metal, i.edge);
            }
            let crest: Vec<Vec3> = (0..8).map(|n| { let a = n as f32 / 7.0 * 2.7 - 0.9; v(0.0, 0.152 + a.cos() * 0.104, 0.018 + a.sin() * 0.112) }).collect();
            let top: Vec<Vec3> = crest.iter().enumerate().map(|(n, p)| *p + (*p - CROWN).normalize() * (0.070 + (n % 2) as f32 * 0.018)).collect();
            s.sheet(&crest, &top, i.cloth);
        }
    }
    s
}

fn over(mut a: Shape, b: &Shape) -> Shape {
    a.join(b, Transform::IDENTITY);
    a
}

/// The face of a clock, looking the way one does.
fn dial(s: &mut Shape, at: Vec3, size: f32, i: &Inks) {
    const ENAMEL: Stain = Stain(0xc0_b4_94, 0.24);
    let mut c = Clay::new(0.004, 0.0012);
    c.egg(at, v(size, size, size * 0.24), Quat::IDENTITY, ENAMEL);
    c.fire(0.0085, s);
    let round: Vec<_> = (0..=24).map(|n| { let a = n as f32 / 24.0 * TAU; (at + v(a.sin() * size, a.cos() * size, -0.004), size * 0.10) }).collect();
    s.tube(&round, 5, i.edge);
    let front = -size * 0.25;
    for n in 0..12 {
        let a = n as f32 / 12.0 * TAU;
        let way = v(a.sin(), a.cos(), 0.0);
        s.tube(&[(at + way * size * 0.86 + v(0.0, 0.0, front * 0.55), size * 0.030), (at + way * size * 0.70 + v(0.0, 0.0, front * 0.80), size * 0.030)], 4, VOID);
    }
    // Three minutes to.
    for (a, long, thick) in [(-0.05f32, 0.50f32, 0.060f32), (-0.32, 0.78, 0.040)] {
        s.tube(&[(at + v(0.0, 0.0, front - 0.004), size * thick), (at + v(a.sin() * size * long, a.cos() * size * long, front * 0.9 - 0.003), size * 0.012)], 4, VOID);
    }
    i.lit(s, at + v(0.0, 0.0, front - 0.006), size * 0.11);
}

pub fn mask(s: &mut Shape, mask: Mask, i: &Inks) {
    let mut c = Clay::new(0.006, 0.0018);
    match mask {
        Mask::Jaw => {
            c.ball(v(0.0, 0.040, -0.040), v(0.076, 0.060, 0.082), i.metal).lathe(v(0.0, -0.060, 0.006), &[(0.0, 0.104), (0.040, 0.086)], 1.0, i.metal.dim(0.9)).bone(v(0.0, 0.070, -0.118), v(0.0, -0.006, -0.112), 0.010, 0.014, i.metal.dim(1.2));
            c.soft(0.003);
            c.slab(v(0.0, 0.130, -0.060), v(0.2, 0.044, 0.2), 0.004, Quat::IDENTITY, VOID).cut();
            c.fire(0.0080, s);
            for n in 0..8 {
                let x = (n as f32 - 3.5) * 0.0135;
                let z = -0.121 + x * x * 8.0;
                s.tube(&[(v(x, 0.062, z), 0.0044), (v(x, 0.022, z - 0.003), 0.0012)], 4, i.edge);
            }
            s.tube(&(0..=10).map(|n| { let a = (n as f32 / 10.0 - 0.5) * 2.9; (v(a.sin() * 0.080, 0.084, -0.036 - a.cos() * 0.086), 0.0048) }).collect::<Vec<_>>(), 5, i.edge);
        }
        Mask::Grille => {
            for n in 0..9 {
                let a = (n as f32 / 8.0 - 0.5) * 2.4;
                let at = |y: f32, out: f32| v(a.sin() * (0.080 + out), y, -0.026 - a.cos() * (0.094 + out));
                s.tube(&[(at(0.168, 0.0), 0.0050), (at(0.090, 0.012), 0.0046), (at(0.008, 0.0), 0.0050)], 5, i.metal.dim(1.1));
            }
            for y in [0.168f32, 0.128, 0.008] {
                s.tube(&(0..=10).map(|n| { let a = (n as f32 / 10.0 - 0.5) * 2.7; (v(a.sin() * 0.084, y, -0.026 - a.cos() * 0.100), 0.0058) }).collect::<Vec<_>>(), 5, if y > 0.15 { i.edge } else { i.metal });
            }
        }
        Mask::Beak => {
            c.ball(v(0.0, 0.092, -0.040), v(0.077, 0.082, 0.076), i.cloth.dim(1.3)).bone(v(0.0, 0.084, -0.090), v(0.0, 0.050, -0.190), 0.038, 0.022, i.cloth.dim(1.3)).bone(v(0.0, 0.050, -0.190), v(0.0, -0.006, -0.268), 0.022, 0.004, i.cloth.dim(1.1));
            c.soft(0.004);
            for x in SIDES {
                c.ball(v(x * 0.036, 0.116, -0.112), Vec3::splat(0.021), VOID).cut();
            }
            c.fire(0.0082, s);
            for x in SIDES {
                let at = v(x * 0.038, 0.116, -0.108);
                let turn = Quat::from_rotation_y(x * -0.35);
                s.tube(&(0..=14).map(|n| { let a = n as f32 / 14.0 * TAU; (at + turn * v(a.sin() * 0.022, a.cos() * 0.022, 0.0), 0.0052) }).collect::<Vec<_>>(), 5, i.edge);
                i.lit(s, at, 0.0110);
            }
            for n in 0..6 {
                let t = n as f32 / 5.0;
                s.rivet(v(0.0, 0.112 - t * 0.060, -0.126 - t * 0.070), i.edge);
            }
            s.tube(&[(v(-0.080, 0.110, -0.010), 0.006), (v(-0.088, 0.120, 0.060), 0.006)], 4, LEATHER).tube(&[(v(0.080, 0.110, -0.010), 0.006), (v(0.088, 0.120, 0.060), 0.006)], 4, LEATHER);
        }
        Mask::Dial => dial(s, v(0.0, 0.094, -0.098), 0.080, i),
        Mask::Skull => {
            let front = bare_skull().moved(Transform::from_translation(v(0.0, 0.105, -0.028)).with_scale(v(1.12, 1.10, 1.02)));
            s.join(&front, Transform::IDENTITY);
            for x in SIDES {
                i.lit(s, v(x * 0.033, 0.098, -0.108), 0.0085);
            }
        }
        Mask::Veil => {
            let line = |r: f32, y: f32| (0..=8).map(|n| { let a = (n as f32 / 8.0 - 0.5) * 2.7; v(a.sin() * r, y + a.cos() * 0.010, -0.020 - a.cos() * r * 1.10) }).collect::<Vec<_>>();
            s.rag(&line(0.092, 0.186), v(0.0, -0.31, -0.020), 0.30, i.cloth.dim(1.5));
            s.tube(&line(0.095, 0.188).into_iter().map(|p| (p, 0.0062)).collect::<Vec<_>>(), 5, i.edge);
            // Tears, of something heavier than water.
            for x in SIDES {
                s.tube(&[(v(x * 0.034, 0.112, -0.122), 0.0042), (v(x * 0.036, 0.070, -0.126), 0.0024), (v(x * 0.036, 0.046, -0.126), 0.0058), (v(x * 0.036, 0.036, -0.126), 0.0008)], 5, i.edge);
            }
        }
        Mask::Porcelain => {
            const GLAZE: Stain = Stain(0xc8_c0_ae, 0.12);
            c.egg(v(0.0, 0.090, -0.052), v(0.074, 0.098, 0.062), Quat::IDENTITY, GLAZE).bone(v(0.0, 0.112, -0.110), v(0.0, 0.080, -0.122), 0.007, 0.010, GLAZE);
            c.egg(v(0.0, 0.050, -0.110), v(0.017, 0.006, 0.010), Quat::IDENTITY, Stain(0x7c_20_20, 0.1));
            c.soft(0.002);
            for x in SIDES {
                c.egg(v(x * 0.030, 0.110, -0.114), v(0.017, 0.0072, 0.024), zed(x * -0.16), VOID).cut();
            }
            c.fire(0.0072, s);
            // Broken once, and mended with gold.
            for path in [[v(0.030, 0.186, -0.062), v(0.040, 0.150, -0.100), v(0.026, 0.128, -0.114)], [v(0.026, 0.128, -0.114), v(0.052, 0.080, -0.098), v(0.048, 0.030, -0.084)], [v(0.052, 0.080, -0.098), v(0.066, 0.086, -0.078), v(0.072, 0.094, -0.060)]] {
                s.tube(&path.map(|p| (p + v(0.0, 0.0, -0.003), 0.0024)), 4, i.edge);
            }
            for x in SIDES {
                i.lit(s, v(x * 0.030, 0.108, -0.096), 0.0070);
            }
        }
        Mask::Stitched => {
            const HIDE: Stain = Stain(0x7c_5c_40, 0.44);
            c.egg(v(0.0, 0.088, -0.044), v(0.077, 0.100, 0.068), Quat::IDENTITY, HIDE).bone(v(0.0, 0.110, -0.108), v(0.0, 0.080, -0.118), 0.008, 0.012, HIDE);
            c.soft(0.003);
            c.egg(v(0.031, 0.114, -0.110), v(0.013, 0.010, 0.024), Quat::IDENTITY, VOID).cut();
            c.slab(v(0.0, 0.045, -0.114), v(0.052, 0.0035, 0.030), 0.002, Quat::IDENTITY, VOID).cut();
            c.fire(0.0078, s);
            // The smile goes a good deal further than a smile does.
            for n in 0..12 {
                let x = (n as f32 / 11.0 - 0.5) * 0.134;
                let (y, z) = (0.042 + x * x * 6.0, -0.115 + x * x * 9.0);
                s.tube(&[(v(x - 0.004, y + 0.014, z), 0.0024), (v(x, y, z - 0.005), 0.0030), (v(x + 0.004, y - 0.014, z), 0.0024)], 4, VOID);
            }
            for (a, b) in [(v(-0.044, 0.126, -0.100), v(-0.018, 0.100, -0.114)), (v(-0.018, 0.126, -0.112), v(-0.044, 0.100, -0.102))] {
                s.tube(&[(a, 0.0032), (b, 0.0032)], 4, VOID);
            }
            for n in 0..6 {
                let y = 0.180 - n as f32 * 0.012;
                s.tube(&[(v(-0.010, y, -0.092 - n as f32 * 0.004), 0.0020), (v(0.012, y - 0.004, -0.092 - n as f32 * 0.004), 0.0020)], 4, ROPE);
            }
        }
        Mask::Lamps => {
            c.egg(v(0.0, 0.086, -0.044), v(0.077, 0.100, 0.066), Quat::IDENTITY, i.metal).bone(v(0.0, 0.170, -0.090), v(0.0, -0.004, -0.098), 0.008, 0.012, i.metal.dim(1.3));
            c.soft(0.003);
            for x in SIDES {
                c.egg(v(x * 0.034, 0.112, -0.110), v(0.026, 0.0080, 0.026), zed(x * 0.42), VOID).cut();
                c.slab(v(x * 0.030, 0.030, -0.098), v(0.0040, 0.024, 0.030), 0.002, zed(x * 0.25), VOID).cut().slab(v(x * 0.050, 0.034, -0.086), v(0.0036, 0.018, 0.030), 0.002, zed(x * 0.30), VOID).cut();
            }
            c.fire(0.0074, s);
            for x in SIDES {
                i.lit(s, v(x * 0.026, 0.110, -0.098), 0.0082);
                i.lit(s, v(x * 0.042, 0.117, -0.090), 0.0062);
            }
        }
    }
}

// ---- the trunk -----------------------------------------------------------------------------

/// A plate that lies over one shoulder, turned as shoulders are.
fn cap_plate(s: &mut Shape, x: f32, grow: f32, ink: Stain) {
    let mut c = Clay::new(0.006, 0.0022);
    c.egg(shoulder(x) + v(x * 0.020, 0.008, 0.0), v(0.082, 0.056, 0.092) + Vec3::splat(grow), zed(-x * 0.55), ink);
    c.slab(shoulder(x) + v(x * 0.060, -0.110, 0.0), v(0.16, 0.070, 0.16), 0.01, zed(-x * 0.55), VOID).cut();
    c.fire(0.0118, s);
}

fn lames(s: &mut Shape, x: f32, many: usize, i: &Inks) {
    for k in 0..many {
        let k = k as f32;
        let mut p = Clay::new(0.005, 0.0020);
        p.egg(shoulder(x) + v(x * (0.004 + k * 0.024), 0.014 - k * 0.042, 0.0), v(0.084 - k * 0.005, 0.040, 0.096 - k * 0.007), zed(-x * (0.42 + k * 0.24)), i.metal.dim(1.1 - k * 0.12));
        p.fire(0.0118, s);
        let edge: Vec<_> = (0..=8).map(|n| { let a = (n as f32 / 8.0 - 0.5) * 2.8; (shoulder(x) + v(x * (0.052 + k * 0.022 + a.cos() * 0.032), -0.024 - k * 0.042, -a.sin() * (0.092 - k * 0.007)), 0.0052) }).collect();
        s.tube(&edge, 5, i.edge);
    }
}

/// Shoulders are where one looks to see how much trouble somebody is, so they are made larger
/// than any smith would.
pub fn shoulders(s: &mut Shape, kind: Shoulders, i: &Inks) {
    const LARGER: f32 = 1.24;
    let mut both = Shape::default();
    shoulders_as_worn(&mut both, kind, i);
    // Out from the neck, not up into the face.
    s.join(&both.moved(Transform::from_translation(v(0.0, 1.40 * (1.0 - LARGER), 0.0)).with_scale(v(LARGER, LARGER, LARGER * 1.02))), Transform::IDENTITY);
}

fn shoulders_as_worn(s: &mut Shape, kind: Shoulders, i: &Inks) {
    for x in SIDES {
        let at = shoulder(x);
        match kind {
            Shoulders::Lames => {
                lames(s, x, 4, i);
                // A round of plate over the armpit, with the town's bell on it.
                let mut c = Clay::new(0.003, 0.001);
                c.egg(v(x * 0.150, 1.350, -0.158), v(0.040, 0.040, 0.012), Quat::from_rotation_y(x * -0.3), i.edge.dim(0.55));
                c.fire(0.0088, s);
            }
            Shoulders::Slabs => {
                // Somebody's headstone, one to a side.
                lames(s, x, 2, i);
                let turn = Quat::from_rotation_y(x * 0.10) * zed(-x * 0.42);
                let mid = at + v(x * 0.050, 0.075, 0.004);
                let mut c = Clay::new(0.008, 0.0050);
                const STONE: Stain = Stain(0x5c_60_60, 0.44);
                c.slab(mid, v(0.022, 0.092, 0.074), 0.006, turn, STONE).egg(mid + turn * v(0.0, 0.090, 0.0), v(0.024, 0.060, 0.076), turn, STONE);
                c.soft(0.001);
                for n in 0..3 {
                    c.slab(mid + turn * v(x * 0.024, 0.050 - n as f32 * 0.028, 0.0), v(0.007, 0.0045, 0.042 - n as f32 * 0.009), 0.001, turn, VOID).cut();
                }
                c.fire(0.0100, s);
                s.tube(&[(mid + turn * v(x * -0.024, 0.0, -0.070), 0.007), (mid + turn * v(x * 0.026, -0.020, -0.078), 0.007), (mid + turn * v(x * 0.026, -0.020, 0.078), 0.007)], 5, i.edge);
            }
            Shoulders::Capelet => {
                if x > 0.0 {
                    for (drop, ink) in [(0.300, 1.0), (0.190, 1.35)] {
                        let top: Vec<Vec3> = (0..=12).map(|n| { let a = (n as f32 / 12.0 - 0.5) * TAU * 0.86; v(a.sin() * 0.158, 1.452 - a.sin().powi(2) * 0.022, 0.008 + a.cos() * 0.130) }).collect();
                        let foot: Vec<Vec3> = top.iter().enumerate().map(|(n, p)| v(p.x * 1.70, p.y - drop + (n % 2) as f32 * 0.030, p.z * 1.50)).collect();
                        s.sheet(&top, &foot, i.cloth.dim(ink));
                    }
                }
                s.tube(&[(v(x * 0.060, 1.450, -0.128), 0.012), (v(x * 0.060, 1.448, -0.142), 0.010)], 7, i.edge);
            }
            Shoulders::Scales => {
                cap_plate(s, x, 0.004, i.metal);
                for row in 0..4 {
                    for n in 0..7 {
                        let a = (n as f32 / 6.0 - 0.5) * 2.5 + (row % 2) as f32 * 0.18;
                        let r = row as f32;
                        let p = at + v(x * (0.030 + r * 0.028 + a.cos() * 0.028), 0.052 - r * 0.038, -a.sin() * (0.080 + r * 0.004));
                        s.sheet(&[p + v(0.0, 0.0, 0.018), p, p - v(0.0, 0.0, 0.018)], &[p + v(x * 0.012, -0.030, 0.010), p + v(x * 0.018, -0.046, 0.0), p + v(x * 0.012, -0.030, -0.010)], if (n + row) % 3 == 0 { i.edge.dim(0.8) } else { i.metal.dim(0.9 + (n % 2) as f32 * 0.4) });
                    }
                }
                // A fin.
                let root: Vec<Vec3> = (0..6).map(|n| at + v(x * 0.020, 0.056 - (n as f32 - 2.5).abs() * 0.006, -0.070 + n as f32 * 0.030)).collect();
                let tips: Vec<Vec3> = root.iter().enumerate().map(|(n, p)| *p + v(x * 0.070, 0.130 - (n as f32 - 2.0).abs() * 0.018 - (n % 2) as f32 * 0.030, 0.040)).collect();
                s.sheet(&root, &tips, i.edge.dim(0.7));
                for (a, b) in root.iter().zip(&tips) {
                    spike(s, *a, *b - *a, a.distance(*b) * 1.12, 0.0060, i.edge);
                }
            }
            Shoulders::Cogs => {
                cap_plate(s, x, 0.0, i.metal);
                let out = Quat::from_rotation_z(-x * 0.55) * Quat::from_rotation_x(FRAC_PI_2);
                cog(s, at + v(x * 0.030, 0.068, 0.0), 0.076, out, i.metal, i.edge);
                cog(s, at + v(x * 0.088, 0.006, -0.066), 0.040, Quat::from_rotation_y(x * -0.5), i.edge, i.metal);
                cog(s, at + v(x * 0.092, 0.000, 0.060), 0.032, Quat::from_rotation_y(x * 0.6), i.metal, i.edge);
                i.lit(s, at + v(x * 0.040, 0.086, 0.0), 0.012);
            }
            Shoulders::Fur => {
                cap_plate(s, x, 0.000, i.cloth.dim(0.7));
                let from: Vec<Vec3> = (0..26).map(|n| { let (row, k) = (n / 9, n % 9); let a = (k as f32 / 8.0 - 0.5) * 3.0; at + v(x * (-0.030 + row as f32 * 0.040 + a.cos() * 0.020), 0.052 - row as f32 * 0.022, -a.sin() * 0.098) }).collect();
                fur(s, &from, v(x * 0.35, -0.75, 0.0), 0.105, i.cloth);
                // Something's paw, still holding on.
                for n in 0..4 {
                    let p = at + v(x * (-0.062 + n as f32 * 0.022), -0.062, -0.122);
                    s.tube(&[(p + v(0.0, 0.052, 0.020), 0.014), (p, 0.012)], 5, i.cloth.dim(0.6));
                    spike(s, p, v(0.0, -1.0, -0.4), 0.036, 0.0062, i.edge);
                }
            }
            Shoulders::Cracked => {
                for k in 0..3 {
                    cap_plate(s, x, 0.016 - k as f32 * 0.003, i.metal.dim(1.0 + k as f32 * 0.1));
                    if k == 0 { break; }
                }
                let mut c = Clay::new(0.003, 0.006);
                for (n, (p, r)) in [(v(0.020, 0.062, -0.040), 0.048), (v(0.070, 0.036, 0.016), 0.054), (v(0.012, 0.064, 0.050), 0.044), (v(0.090, -0.006, -0.056), 0.040), (v(0.098, -0.016, 0.054), 0.036)].into_iter().enumerate() {
                    c.slab(at + v(x * p.x, p.y, p.z), v(r, r * 0.55, r * 0.8), 0.006, Quat::from_euler(EulerRot::XYZ, n as f32 * 0.4 - 0.6, n as f32 * 0.9, -x * 0.5), i.metal.dim(1.0 + (n % 2) as f32 * 0.3));
                }
                c.fire(0.0115, s);
                for (a, b, d) in [(v(0.004, 0.086, -0.004), v(0.046, 0.078, -0.012), v(0.090, 0.044, -0.022)), (v(0.046, 0.078, -0.012), v(0.050, 0.074, 0.034), v(0.030, 0.062, 0.082)), (v(0.054, 0.040, -0.078), v(0.074, 0.030, -0.066), v(0.112, -0.004, -0.030))] {
                    i.crack(s, &[a, b, d].map(|p| at + v(x * p.x, p.y + 0.010, p.z)));
                }
                spike(s, at + v(x * 0.050, 0.070, 0.0), v(x * 0.8, 1.0, 0.1), 0.150, 0.020, i.metal.dim(1.4));
                spike(s, at + v(x * 0.086, 0.030, 0.030), v(x * 1.0, 0.55, 0.3), 0.110, 0.016, i.metal.dim(1.4));
            }
            Shoulders::Candles => {
                cap_plate(s, x, -0.006, i.cloth.dim(1.4));
                for (n, (px, pz, tall)) in [(0.000, -0.044, 0.085), (0.034, 0.000, 0.120), (0.002, 0.040, 0.070), (0.066, -0.034, 0.055), (0.068, 0.036, 0.076)].into_iter().enumerate() {
                    candle(s, at + v(x * px, 0.054 - px * 0.45, pz), tall, i);
                    if n == 1 {
                        s.tube(&ring(at + v(x * px, 0.044, pz), 0.028, 0.028, 0.0045), 4, i.edge);
                    }
                }
                s.rag(&[at + v(x * 0.080, 0.010, -0.080), at + v(x * 0.104, 0.004, 0.0), at + v(x * 0.080, 0.010, 0.080)], v(x * 0.03, -0.26, 0.0), 0.4, i.cloth);
            }
            Shoulders::Splinters => {
                cap_plate(s, x, 0.002, i.metal);
                const SALT: Stain = Stain(0xd0_d0_cc, 0.04);
                splinters(s, at + v(x * 0.030, 0.060, -0.030), v(x * 0.7, 1.0, -0.2), 0.170, 5, SALT);
                splinters(s, at + v(x * 0.060, 0.040, 0.040), v(x * 1.0, 0.8, 0.5), 0.130, 4, SALT.dim(0.85));
                splinters(s, at + v(x * -0.010, 0.060, 0.050), v(x * 0.2, 1.0, 0.6), 0.110, 3, SALT);
                i.lit(s, at + v(x * 0.040, 0.082, 0.0), 0.012);
            }
            Shoulders::Coils => {
                for k in 0..6 {
                    let k = k as f32;
                    let turn = zed(-x * (0.45 + k * 0.17));
                    let mid = at + v(x * (-0.028 + k * 0.026), 0.034 - k * 0.026, 0.0);
                    let round: Vec<_> = (0..=14).map(|n| { let a = n as f32 / 14.0 * TAU; (mid + turn * v(0.0, a.cos() * 0.060, a.sin() * 0.088), 0.0155) }).collect();
                    s.tube(&round, 6, i.edge.dim(0.75 + (k as usize % 3) as f32 * 0.2));
                }
                s.tube(&[(at + v(x * 0.060, -0.040, -0.090), 0.012), (at + v(x * 0.066, -0.180, -0.098), 0.011), (at + v(x * 0.060, -0.250, -0.090), 0.017), (at + v(x * 0.060, -0.290, -0.090), 0.004)], 6, i.edge);
            }
            Shoulders::Spikes => {
                lames(s, x, 3, i);
                for (p, way, long) in [(v(0.020, 0.052, 0.000), v(0.55, 1.0, 0.0), 0.270), (v(0.052, 0.036, -0.040), v(0.9, 0.9, -0.3), 0.180), (v(0.052, 0.036, 0.044), v(0.9, 0.9, 0.4), 0.190), (v(0.086, -0.004, 0.000), v(1.0, 0.40, 0.0), 0.150)] {
                    spike(s, at + v(x * p.x, p.y, p.z), v(x * way.x, way.y, way.z), long, 0.021, i.metal.dim(1.5));
                }
                i.lit(s, at + v(x * 0.020, 0.034, -0.090), 0.012);
            }
            Shoulders::Skulls => {
                lames(s, x, 2, i);
                head_on(s, at + v(x * 0.044, 0.074, -0.030), 0.92, Quat::from_rotation_y(x * -0.55) * ex(-0.12), i);
                for n in 0..5 {
                    let a = (n as f32 / 4.0 - 0.5) * 2.0;
                    spike(s, at + v(x * 0.070, 0.040, 0.030) + v(x * a.cos() * 0.030, 0.0, a.sin() * 0.070), v(x * (0.4 + a.cos() * 0.6), 0.9, a.sin() * 0.8 + 0.3), 0.110, 0.011, i.edge);
                }
            }
            Shoulders::Hooks => {
                cap_plate(s, x, -0.004, LEATHER);
                s.tube(&[(at + v(x * -0.040, 0.040, -0.090), 0.011), (at + v(x * 0.050, 0.054, -0.030), 0.012), (at + v(x * -0.040, 0.046, 0.090), 0.011)], 5, LEATHER.dim(0.6));
                for n in 0..3 {
                    let p = at + v(x * (0.030 + n as f32 * 0.024), 0.050 - n as f32 * 0.020, -0.052 + n as f32 * 0.050);
                    let hook: Vec<_> = (0..=9).map(|k| { let a = k as f32 / 9.0 * 4.1; (p + v(x * (0.040 - a.cos() * 0.040 + 0.012 * a), 0.062 + a.sin() * 0.052, 0.0), 0.0085 * (1.0 - k as f32 / 9.5)) }).collect();
                    s.tube(&[(p, 0.0085), (p + v(0.0, 0.066, 0.0), 0.0085)], 5, i.metal.dim(1.3)).tube(&hook, 5, i.metal.dim(1.5));
                }
                s.chain(at + v(x * 0.070, 0.0, -0.070), at + v(x * -0.080, -0.090, -0.150), 0.05, IRON);
            }
            Shoulders::Feathers => {
                for n in 0..34 {
                    let (row, k) = (n / 9, n % 9);
                    let a = (k as f32 / 8.0 - 0.5) * 3.3;
                    let r = row as f32;
                    let root = at + v(x * (-0.050 + r * 0.040 + a.cos() * 0.024), 0.054 - r * 0.026, -a.sin() * 0.096);
                    let tip = root + v(x * (0.090 + a.cos() * 0.080), -0.050 - r * 0.050 + a.cos() * 0.060, -a.sin() * 0.090 + 0.030);
                    feather(s, root, tip, v(0.0, 0.2, 1.0), if (n * 5) % 7 == 0 { i.edge } else { i.cloth.dim(0.8 + (n % 3) as f32 * 0.35) });
                }
            }
            Shoulders::Bells => {
                lames(s, x, 2, i);
                let big = bell(0.130, i.metal);
                s.join(&big, Transform::from_translation(at + v(x * 0.062, 0.130, 0.0)).with_rotation(zed(x * 0.42)));
                let small = bell(0.055, i.edge);
                for (n, z) in [-0.070f32, 0.0, 0.070].into_iter().enumerate() {
                    let p = at + v(x * (0.112 - (n % 2) as f32 * -0.010), -0.052, z);
                    s.chain(p, p - Vec3::Y * 0.030, 0.0, IRON);
                    s.join(&small, Transform::from_translation(p - Vec3::Y * 0.028));
                }
            }
            Shoulders::Rags => {
                for k in 0..3 {
                    let r = k as f32 * 0.012;
                    s.rag(&[at + v(x * -0.080, 0.036, -0.120 - r), at + v(x * 0.030, 0.052 + r, -0.070), at + v(x * 0.076 + x * r, 0.020, 0.0), at + v(x * 0.030, 0.052 + r, 0.074), at + v(x * -0.080, 0.036, 0.120 + r)], v(x * 0.04, -0.30 + k as f32 * 0.075, 0.0), 0.75, i.cloth.dim(0.8 + k as f32 * 0.3));
                }
            }
            Shoulders::Planks => {
                for k in 0..3 {
                    let k = k as f32;
                    let mut c = Clay::new(0.004, 0.0046);
                    let turn = zed(-x * (0.35 + k * 0.30)) * Quat::from_rotation_y(x * (k - 1.0) * 0.16);
                    c.slab(at + v(x * (0.014 + k * 0.034), 0.050 - k * 0.046, 0.0), v(0.056, 0.011, 0.104 - k * 0.012), 0.003, turn, PINE.dim(0.8 + k * 0.2));
                    c.fire(0.0108, s);
                    for z in SIDES {
                        s.tube(&[(at + v(x * (0.014 + k * 0.034), 0.058 - k * 0.046, z * 0.070), 0.0075), (at + v(x * (0.018 + k * 0.034), 0.070 - k * 0.046, z * 0.070), 0.0060)], 5, i.edge);
                    }
                }
                s.tube(&[(at + v(x * -0.060, 0.030, -0.060), 0.009), (at + v(x * 0.060, 0.070, -0.040), 0.009), (at + v(x * -0.060, 0.030, 0.070), 0.009)], 5, ROPE);
            }
            Shoulders::Wings => {
                lames(s, x, 3, i);
                for n in 0..7 {
                    let t = n as f32 / 6.0;
                    let root = at + v(x * (0.030 + t * 0.020), 0.050 - t * 0.016, 0.050 - t * 0.090);
                    let tip = at + v(x * (0.130 + t * 0.110), 0.235 - t * 0.150, 0.170 - t * 0.130);
                    feather(s, root, tip, v(0.0, 0.6, -1.0), if n % 2 == 0 { i.metal.dim(1.25) } else { i.edge });
                }
            }
        }
    }
}

/// A breastplate with a keel to it, and what goes under it to the hips.
fn cuirass(s: &mut Shape, i: &Inks, keel: f32) {
    let mut c = Clay::new(0.012, 0.0026);
    c.lathe(v(0.0, 1.08, -0.006), &[(0.0, 0.150), (0.05, 0.152), (0.14, 0.186), (0.24, 0.206), (0.31, 0.192), (0.36, 0.150)], 0.84, i.metal);
    c.bone(v(0.0, 1.405, -0.140 - keel * 0.3), v(0.0, 1.210, -0.166 - keel), 0.014, 0.018, i.metal.dim(1.15)).bone(v(0.0, 1.210, -0.166 - keel), v(0.0, 1.085, -0.132), 0.018, 0.012, i.metal.dim(1.15));
    for x in SIDES {
        c.egg(v(x * 0.078, 1.315, -0.108), v(0.084, 0.066, 0.056), zed(x * 0.22), i.metal);
    }
    for k in 0..3 {
        c.lathe(v(0.0, 1.052 - k as f32 * 0.046, 0.0), &[(0.0, 0.164 + k as f32 * 0.012), (0.040, 0.150 + k as f32 * 0.010)], 0.84, i.metal.dim(0.86 + k as f32 * 0.08));
    }
    c.fire(0.0122, s);
    s.tube(&ring(v(0.0, 1.092, -0.002), 0.158, 0.134, 0.0068), 5, i.edge);
    // A roll at the neck, and down the edges by the arms.
    s.tube(&(0..=12).map(|n| { let a = (n as f32 / 12.0 - 0.5) * 3.0; (v(a.sin() * 0.118, 1.440 - a.cos() * 0.030, -0.030 - a.cos() * 0.098), 0.0085) }).collect::<Vec<_>>(), 6, i.edge);
    for x in SIDES {
        s.tube(&[(v(x * 0.128, 1.424, -0.116), 0.0065), (v(x * 0.166, 1.330, -0.120), 0.0065), (v(x * 0.182, 1.220, -0.076), 0.0065)], 5, i.edge);
    }
}

pub fn chest(s: &mut Shape, kind: Chest, i: &Inks) {
    let mut c = Clay::new(0.010, 0.0028);
    match kind {
        Chest::Tabard => {
            c.robe(v(0.0, 0.70, 0.0), &[(0.0, 0.206), (0.28, 0.160), (0.44, 0.176), (0.62, 0.206), (0.72, 0.150)], 0.82, 0.02, 14.0, Stain(0x44_48_52, 0.30));
            c.fire(0.0128, s);
            for n in 0..9 {
                let y = 0.74 + n as f32 * 0.030;
                s.tube(&ring(v(0.0, y, 0.0), 0.212 - n as f32 * 0.0045, 0.176 - n as f32 * 0.004, 0.0060), 5, IRON.dim(1.1 + (n % 2) as f32 * 0.4));
            }
            for z in SIDES {
                let line = |y: f32, w: f32, d: f32| (0..=4).map(|n| v((n as f32 / 4.0 - 0.5) * -2.0 * w * z, y, z * d)).collect::<Vec<_>>();
                s.sheet(&line(1.430, 0.110, 0.130), &line(1.100, 0.105, 0.166), i.cloth);
                s.sheet(&line(1.100, 0.105, 0.166), &line(0.600, 0.130, 0.214), i.cloth.dim(0.9));
            }
            s.join(&bell(0.092, i.edge), Transform::from_xyz(0.0, 1.316, -0.146).with_scale(v(1.0, 1.0, 0.45)));
            for x in SIDES {
                s.tube(&[(v(x * 0.108, 1.430, -0.138), 0.0050), (v(x * 0.104, 1.100, -0.174), 0.0050), (v(x * 0.130, 0.602, -0.220), 0.0050)], 4, i.edge);
            }
        }
        Chest::Cuirass => {
            cuirass(s, i, 0.014);
            for k in 0..4 {
                let y = 1.350 - k as f32 * 0.062;
                for x in SIDES {
                    s.tube(&[(v(x * 0.020, y, -0.172), 0.0042), (v(x * 0.100, y + 0.036, -0.154), 0.0040), (v(x * 0.150, y + 0.030, -0.120), 0.0020)], 4, i.edge.dim(0.8));
                }
            }
            i.lit(s, v(0.0, 1.356, -0.176), 0.014);
        }
        Chest::Longcoat => {
            c.robe(v(0.0, 0.44, 0.0), &[(0.0, 0.250), (0.30, 0.196), (0.54, 0.154), (0.72, 0.176), (0.88, 0.202), (0.98, 0.150)], 0.80, 0.05, 8.0, i.cloth);
            c.slab(v(0.0, 0.66, -0.20), v(0.026, 0.26, 0.09), 0.01, zed(0.04), VOID).cut();
            c.fire(0.0150, s);
            for x in SIDES {
                // Wide lapels, and a collar that stands up to the ears.
                s.sheet(&[v(x * 0.030, 1.430, -0.150), v(x * 0.018, 1.310, -0.176), v(x * 0.014, 1.180, -0.166)], &[v(x * 0.112, 1.440, -0.128), v(x * 0.108, 1.336, -0.162), v(x * 0.020, 1.180, -0.168)], i.cloth.dim(1.45));
                s.sheet(&[v(x * 0.104, 1.440, -0.080), v(x * 0.120, 1.450, 0.010), v(x * 0.070, 1.452, 0.102)], &[v(x * 0.128, 1.560, -0.076), v(x * 0.142, 1.590, 0.016), v(x * 0.078, 1.590, 0.122)], i.cloth.dim(1.3));
                for n in 0..4 {
                    s.rivet(v(x * 0.052, 1.160 - n as f32 * 0.056, -0.148), i.edge);
                }
            }
            s.tube(&[(v(0.150, 1.400, -0.100), 0.013), (v(-0.010, 1.220, -0.184), 0.014), (v(-0.166, 1.060, -0.084), 0.013)], 5, LEATHER.dim(0.7));
            for n in 0..4 {
                // Small bottles, all of them corked.
                let p = v(0.110, 1.352, -0.146).lerp(v(-0.090, 1.150, -0.166), n as f32 / 3.0);
                s.tube(&[(p + v(0.0, 0.020, -0.012), 0.0050), (p + v(0.0, 0.006, -0.012), 0.0100), (p + v(0.0, -0.028, -0.012), 0.0100)], 6, Stain(0x4c_5c_30, 0.1));
                i.lit(s, p + v(0.0, -0.012, -0.022), 0.0058);
            }
        }
        Chest::Scales => {
            c.lathe(v(0.0, 0.98, -0.004), &[(0.0, 0.170), (0.12, 0.158), (0.28, 0.196), (0.40, 0.188), (0.45, 0.150)], 0.82, i.metal.dim(0.6));
            c.fire(0.0130, s);
            for row in 0..10 {
                let y = 1.400 - row as f32 * 0.044;
                let w = 0.176 + ((1.0 - (y - 1.26).abs() / 0.30).max(0.0)) * 0.028;
                for n in 0..20 {
                    let a = (n as f32 + (row % 2) as f32 * 0.5) / 20.0 * TAU;
                    let at = |t: f32, y: f32, out: f32| v((a + t).sin() * (w + out), y, (a + t).cos() * (w + out) * 0.82);
                    s.sheet(&[at(-0.15, y, 0.0), at(0.0, y, 0.002), at(0.15, y, 0.0)], &[at(-0.09, y - 0.040, 0.010), at(0.0, y - 0.058, 0.015), at(0.09, y - 0.040, 0.010)], if (n * 7 + row * 3) % 11 == 0 { i.edge } else { i.metal.dim(0.85 + ((n + row) % 3) as f32 * 0.28) });
                }
            }
            // Things have settled on it.
            for (x, y) in [(0.092f32, 1.330f32), (0.108, 1.300), (-0.070, 1.170), (-0.092, 1.190), (0.030, 1.090)] {
                s.tube(&[(v(x, y, -0.178 + x.abs() * 0.3), 0.017), (v(x, y, -0.200 + x.abs() * 0.3), 0.008)], 7, BONE.dim(0.7));
            }
            i.lit(s, v(0.0, 1.292, -0.196), 0.013);
        }
        Chest::Clockwork => {
            cuirass(s, i, 0.0);
            let mut hole = Clay::new(0.002, 0.001);
            hole.ball(v(0.0, 1.262, -0.156), v(0.074, 0.074, 0.030), VOID.dim(1.0));
            hole.fire(0.0098, s);
            for (x, y, size) in [(0.018f32, 1.284f32, 0.036f32), (-0.034, 1.246, 0.028), (0.026, 1.222, 0.024)] {
                cog(s, v(x, y, -0.190), size, Quat::IDENTITY, i.metal.dim(1.2), i.edge);
            }
            s.tube(&(0..=20).map(|n| { let a = n as f32 / 20.0 * TAU; (v(a.sin() * 0.076, 1.262 + a.cos() * 0.076, -0.180), 0.0082) }).collect::<Vec<_>>(), 6, i.edge);
            i.lit(s, v(-0.004, 1.262, -0.186), 0.018);
            for x in SIDES {
                s.tube(&[(v(x * 0.082, 1.262, -0.172), 0.0085), (v(x * 0.140, 1.200, -0.140), 0.0085), (v(x * 0.156, 1.080, -0.100), 0.0085)], 6, i.edge);
            }
        }
        Chest::Furs => {
            c.lathe(v(0.0, 0.92, -0.004), &[(0.0, 0.184), (0.18, 0.158), (0.34, 0.196), (0.46, 0.186), (0.51, 0.150)], 0.82, i.cloth);
            c.fire(0.0140, s);
            let collar: Vec<Vec3> = (0..22).map(|n| { let a = n as f32 / 22.0 * TAU; v(a.sin() * 0.156, 1.420 - a.cos() * -0.012, a.cos() * 0.128) }).collect();
            fur(s, &collar, v(0.0, -0.85, 0.0), 0.110, i.cloth.dim(1.3));
            let hem: Vec<Vec3> = (0..20).map(|n| { let a = n as f32 / 20.0 * TAU; v(a.sin() * 0.180, 0.950, a.cos() * 0.150) }).collect();
            fur(s, &hem, v(0.0, -1.0, 0.0), 0.120, i.cloth);
            for n in 0..5 {
                let y = 1.300 - n as f32 * 0.060;
                s.tube(&[(v(-0.066, y, -0.166), 0.0085), (v(0.0, y - 0.012, -0.188), 0.0095), (v(0.066, y, -0.166), 0.0085)], 6, i.edge);
            }
            let teeth: Vec<Vec3> = (0..9).map(|n| { let a = (n as f32 / 8.0 - 0.5) * 2.0; v(a.sin() * 0.120, 1.330 + a.sin().powi(2) * 0.090, -0.110 - a.cos() * 0.080) }).collect();
            for p in &teeth {
                spike(s, *p, v(0.0, -1.0, -0.15), 0.042, 0.0075, BONE);
            }
        }
        Chest::Cracked => {
            cuirass(s, i, 0.006);
            for path in [
                [v(0.012, 1.402, -0.150), v(0.046, 1.340, -0.176), v(0.020, 1.284, -0.190)], [v(0.020, 1.284, -0.190), v(0.052, 1.230, -0.180), v(0.030, 1.150, -0.164)], [v(0.020, 1.284, -0.190), v(-0.036, 1.262, -0.186), v(-0.084, 1.292, -0.168)],
                [v(-0.036, 1.262, -0.186), v(-0.050, 1.200, -0.172), v(-0.030, 1.120, -0.152)], [v(0.052, 1.230, -0.180), v(0.100, 1.236, -0.158), v(0.142, 1.200, -0.116)], [v(-0.084, 1.292, -0.168), v(-0.112, 1.340, -0.150), v(-0.136, 1.352, -0.126)],
            ] {
                i.crack(s, &path);
            }
            i.lit(s, v(0.020, 1.282, -0.192), 0.026);
        }
        Chest::Robe => {
            c.robe(v(0.0, 0.10, 0.0), &[(0.0, 0.320), (0.40, 0.244), (0.84, 0.156), (0.98, 0.156), (1.18, 0.196), (1.32, 0.150)], 0.80, 0.09, 9.0, i.cloth);
            c.fire(0.0170, s);
            // A stole down the front, worked in thread.
            for x in SIDES {
                let line = |y: f32, z: f32| [v(x * 0.024, y, z), v(x * 0.066, y, z + 0.010)];
                for (a, b) in [((1.420, -0.144), (1.180, -0.172)), ((1.180, -0.172), (0.900, -0.150)), ((0.900, -0.150), (0.420, -0.232))] {
                    s.sheet(&line(a.0, a.1), &line(b.0, b.1), i.edge.dim(0.75));
                }
                for n in 0..7 {
                    let t = n as f32 / 6.0;
                    let (y, z) = (1.360 - t * 0.420, -0.166 - (1.0 - (t - 0.4).abs() * 2.0).max(0.0) * 0.014);
                    s.tube(&[(v(x * 0.045, y + 0.012, z), 0.0034), (v(x * 0.045, y - 0.012, z), 0.0034)], 4, VOID).tube(&[(v(x * 0.036, y + 0.002, z), 0.0030), (v(x * 0.054, y + 0.002, z), 0.0030)], 4, VOID);
                }
            }
            s.tube(&ring(v(0.0, 0.962, 0.0), 0.158, 0.130, 0.0140), 6, i.edge.dim(0.6));
            s.join(&bell(0.048, i.edge), Transform::from_xyz(0.0, 1.262, -0.184));
        }
        Chest::Bound => {
            c.lathe(v(0.0, 0.96, -0.004), &[(0.0, 0.166), (0.14, 0.154), (0.30, 0.190), (0.42, 0.182), (0.47, 0.150)], 0.82, i.cloth.dim(0.8));
            c.fire(0.0135, s);
            for n in 0..11 {
                let y = 0.985 + n as f32 * 0.036;
                let w = 0.166 + ((n as f32 - 2.0) / 9.0 * PI).sin().max(0.0) * 0.040;
                let turn: Vec<_> = ring(v(0.0, y, 0.0), w, w * 0.84, 0.0118).into_iter().enumerate().map(|(k, (p, r))| (p + v(0.0, (k as f32 * 0.7 + n as f32 * 1.9).sin() * 0.010, 0.0), r)).collect();
                s.tube(&turn, 5, i.edge.dim(0.75 + (n % 3) as f32 * 0.2));
            }
            for x in SIDES {
                s.tube(&[(v(x * 0.156, 1.420, -0.080), 0.015), (v(x * -0.010, 1.240, -0.194), 0.015), (v(x * -0.168, 1.060, -0.090), 0.015)], 6, i.edge.dim(1.15));
            }
            s.tube(&ring(v(0.0, 1.240, -0.200), 0.026, 0.014, 0.0150), 6, i.edge);
        }
        Chest::Spiked => {
            cuirass(s, i, 0.022);
            for n in 0..5 {
                let y = 1.384 - n as f32 * 0.062;
                spike(s, v(0.0, y, -0.170 - (n as f32 * 0.7).sin() * 0.014), v(0.0, 0.25, -1.0), 0.052 - n as f32 * 0.004, 0.0105, i.metal.dim(1.6));
            }
            for x in SIDES {
                for n in 0..3 {
                    let at = v(x * (0.128 - n as f32 * 0.010), 1.370 - n as f32 * 0.090, -0.130);
                    s.tube(&[(at, 0.0070), (at + v(x * -0.080, -0.036, -0.044), 0.0060), (at + v(x * -0.112, -0.070, -0.042), 0.0012)], 5, i.edge);
                }
            }
            i.lit(s, v(0.0, 1.300, -0.202), 0.018);
            i.lit(s, v(0.028, 1.262, -0.194), 0.008);
            i.lit(s, v(-0.028, 1.262, -0.194), 0.008);
        }
        Chest::Ribs => {
            c.lathe(v(0.0, 0.98, 0.0), &[(0.0, 0.158), (0.12, 0.146), (0.28, 0.178), (0.40, 0.172), (0.45, 0.146)], 0.80, i.cloth.dim(0.5));
            c.fire(0.0135, s);
            for n in 0..7 {
                let y = 1.390 - n as f32 * 0.050;
                let w = 0.196 - (n as f32 - 1.5).powi(2) * 0.0024;
                for x in SIDES {
                    let rib: Vec<_> = (0..=9).map(|k| { let a = PI * 0.96 - k as f32 / 9.0 * PI * 0.90; (v(x * a.sin() * w, y - k as f32 * -0.004 - (k as f32 / 9.0).powi(2) * 0.030, -(-a.cos() * w * 0.88)), 0.0118 - k as f32 * 0.0003) }).collect();
                    s.tube(&rib, 6, i.metal.dim(0.9 + (n % 2) as f32 * 0.2));
                }
            }
            for n in 0..7 {
                let y = 1.392 - n as f32 * 0.034;
                s.tube(&[(v(0.0, y, -0.172 - (n as f32 * 0.5).sin() * 0.006), 0.020), (v(0.0, y - 0.026, -0.174), 0.017)], 6, i.metal);
            }
            // Whatever it is that is kept in there.
            i.lit(s, v(0.034, 1.282, -0.150), 0.034);
            for n in 0..6 {
                let y = 1.110 - n as f32 * 0.030;
                s.tube(&[(v(-0.016, y, -0.136), 0.014), (v(0.016, y, -0.136), 0.014)], 6, i.metal.dim(0.8));
            }
        }
        Chest::Sacking => {
            c.robe(v(0.0, 0.66, 0.0), &[(0.0, 0.216), (0.32, 0.164), (0.48, 0.176), (0.66, 0.206), (0.76, 0.150)], 0.82, 0.05, 6.0, i.cloth);
            c.soft(0.004);
            c.egg(v(0.070, 0.980, -0.160), v(0.034, 0.050, 0.060), Quat::IDENTITY, VOID).cut();
            c.fire(0.0145, s);
            // Patches, by three different hands.
            for (at, turn, ink) in [(v(-0.070, 1.260, -0.166), 0.2f32, 1.6f32), (v(0.084, 1.170, -0.150), -0.3, 0.6), (v(-0.040, 0.900, -0.158), 0.1, 1.3)] {
                let across = |p: Vec3| at + zed(turn) * p + v(0.0, 0.0, (at.x + p.x).abs() * 0.24 - at.x.abs() * 0.24);
                s.sheet(&[across(v(0.040, 0.044, -0.010)), across(v(-0.040, 0.044, -0.010))], &[across(v(0.040, -0.044, -0.010)), across(v(-0.040, -0.044, -0.010))], i.cloth.dim(ink));
                for n in 0..5 {
                    let p = v(-0.036 + n as f32 * 0.018, 0.044, -0.013);
                    s.tube(&[(across(p - v(0.0, 0.009, 0.0)), 0.0024), (across(p + v(0.003, 0.009, 0.0)), 0.0024)], 4, ROPE);
                }
            }
        }
        Chest::Planks => {
            c.lathe(v(0.0, 0.98, -0.004), &[(0.0, 0.166), (0.12, 0.154), (0.28, 0.190), (0.40, 0.182), (0.45, 0.148)], 0.80, i.cloth);
            c.fire(0.0138, s);
            let mut p = Clay::new(0.003, 0.0050);
            for (n, x) in [-0.108f32, -0.036, 0.036, 0.108].into_iter().enumerate() {
                p.slab(v(x, 1.196 + (n as f32 * 1.9).sin() * 0.018, -0.182 + x * x * 2.2), v(0.033, 0.196 - (n % 2) as f32 * 0.026, 0.011), 0.003, Quat::from_rotation_y(x * 2.4) * zed((n as f32 * 2.3).sin() * 0.030), PINE.dim(0.7 + (n % 3) as f32 * 0.22));
            }
            for y in [1.300f32, 1.100] {
                p.slab(v(0.0, y, -0.200), v(0.146, 0.021, 0.008), 0.003, zed(if y > 1.2 { 0.05 } else { -0.03 }), PINE.dim(0.6));
            }
            p.fire(0.0112, s);
            for y in [1.300f32, 1.100] {
                for x in [-0.108f32, -0.036, 0.036, 0.108] {
                    s.rivet(v(x, y, -0.210), i.edge);
                }
            }
            // It still has its handle, too.
            s.tube(&(0..=12).map(|n| { let a = n as f32 / 12.0 * TAU; (v(0.092 + a.sin() * 0.022, 1.188 + a.cos() * 0.022, -0.206), 0.0062) }).collect::<Vec<_>>(), 5, i.metal.dim(1.4));
            for x in SIDES {
                s.tube(&[(v(x * 0.104, 1.384, -0.150), 0.013), (v(x * 0.110, 1.466, -0.010), 0.013), (v(x * 0.090, 1.380, 0.136), 0.013)], 6, ROPE);
            }
        }
        Chest::Apron => {
            c.lathe(v(0.0, 0.98, -0.004), &[(0.0, 0.168), (0.12, 0.156), (0.28, 0.194), (0.40, 0.186), (0.45, 0.150)], 0.82, LEATHER.dim(0.7));
            c.fire(0.0135, s);
            let line = |y: f32, w: f32, d: f32| (0..=6).map(|n| { let a = (n as f32 / 6.0 - 0.5) * 2.0; v(-a * w, y, d + a * a * 0.060) }).collect::<Vec<_>>();
            let rows = [(1.400, 0.090, -0.158), (1.240, 0.120, -0.182), (1.000, 0.166, -0.168), (0.720, 0.190, -0.200), (0.440, 0.196, -0.224)];
            for w in rows.windows(2) {
                s.sheet(&line(w[0].0, w[0].1, w[0].2), &line(w[1].0, w[1].1, w[1].2), i.cloth);
            }
            const WET: Stain = Stain(0x54_06_06, 0.0);
            for (x, y, long) in [(0.040f32, 1.200f32, 0.220f32), (-0.060, 1.080, 0.300), (0.090, 0.960, 0.180), (-0.020, 0.860, 0.260), (0.020, 1.320, 0.120)] {
                let z = if y > 1.1 { -0.186 } else { -0.182 };
                s.tube(&[(v(x, y, z), 0.016), (v(x + 0.004, y - long * 0.4, z - 0.010), 0.0085), (v(x, y - long, z - 0.020), 0.0020)], 5, WET);
            }
            s.tube(&line(1.402, 0.094, -0.160).into_iter().map(|p| (p, 0.0085)).collect::<Vec<_>>(), 5, i.edge);
            for x in SIDES {
                s.tube(&[(v(x * 0.090, 1.396, -0.106), 0.010), (v(x * 0.086, 1.470, -0.010), 0.010), (v(x * -0.060, 1.400, 0.132), 0.010)], 5, LEATHER.dim(0.8));
                s.tube(&(0..=8).map(|n| { let a = n as f32 / 8.0 * TAU; (v(x * 0.082 + a.cos() * 0.013, 1.384 + a.sin() * 0.013, -0.156), 0.0034) }).collect::<Vec<_>>(), 4, i.metal.dim(1.4));
            }
        }
    }
}

/// The line a cloak hangs from: round the back of the shoulders, wider or narrower.
fn yoke(wide: f32, high: f32) -> Vec<Vec3> {
    (0..=14).map(|n| { let a = (n as f32 / 14.0 - 0.5) * PI * 1.06; v(a.sin() * wide, high - a.sin().powi(2) * 0.036, 0.030 + a.cos() * 0.128) }).collect()
}

pub fn cloak(s: &mut Shape, kind: Cloak, i: &Inks) {
    const HIGH: f32 = 1.462;
    /// How much wider one is at the foot, for each metre it falls.
    const FLARE: f32 = 0.95;
    /// How far a long one falls.
    const LONG: f32 = 1.32;
    for x in SIDES {
        // Whatever holds it, at the collar bones.
        s.tube(&[(v(x * 0.128, 1.436, -0.092), 0.019), (v(x * 0.128, 1.434, -0.112), 0.014)], 8, i.edge);
    }
    s.chain(v(0.126, 1.430, -0.112), v(-0.126, 1.430, -0.112), 0.045, i.edge);
    match kind {
        Cloak::Half => {
            s.mantle(&yoke(0.176, HIGH), Fall { drop: 0.66, back: 0.15, flare: FLARE, tear: 0.12 }, i.cloth);
            s.mantle(&yoke(0.180, HIGH + 0.004), Fall { drop: 0.20, back: 0.10, flare: FLARE, tear: 0.08 }, i.cloth.dim(1.35));
        }
        Cloak::Torn => {
            s.mantle(&yoke(0.180, HIGH), Fall { drop: 1.22, back: 0.22, flare: FLARE, tear: 0.55 }, i.cloth);
            s.mantle(&yoke(0.184, HIGH + 0.005), Fall { drop: 0.52, back: 0.17, flare: FLARE, tear: 0.75 }, i.cloth.dim(1.3));
        }
        Cloak::Weed => {
            s.mantle(&yoke(0.172, HIGH), Fall { drop: 0.98, back: 0.17, flare: FLARE, tear: 0.45 }, i.cloth);
            for (n, p) in yoke(0.178, HIGH + 0.006).into_iter().enumerate() {
                let long = 0.55 + (n as f32 * 2.4).sin().abs() * 0.60;
                let out = v(p.x * 0.5, 0.0, 0.10);
                s.tube(&[(p, 0.0100), (p + out * 0.5 + v(0.010, -long * 0.35, 0.03), 0.0130), (p + out + v(-0.012, -long * 0.7, 0.04), 0.0095), (p + out * 1.2 - Vec3::Y * long, 0.0012)], 5, if n % 3 == 0 { i.edge.dim(0.6) } else { i.cloth.dim(1.4) });
                if n % 4 == 0 {
                    i.lit(s, p + out * 0.9 - Vec3::Y * long * 0.62, 0.0085);
                }
            }
        }
        Cloak::Fur => {
            s.mantle(&yoke(0.180, HIGH), Fall { drop: 1.02, back: 0.18, flare: FLARE, tear: 0.35 }, i.cloth.dim(0.9));
            for row in 0..5 {
                let down = row as f32 * 0.075;
                let from: Vec<Vec3> = yoke(0.186 + down * 0.35, HIGH - down).into_iter().map(|p| p + v(0.0, 0.0, 0.006 + down * 0.24)).collect();
                fur(s, &from, v(0.0, -0.95, 0.10), 0.110, i.cloth.dim(if row % 2 == 0 { 1.3 } else { 1.0 }));
            }
        }
        Cloak::Long => {
            let top = yoke(0.186, HIGH);
            s.mantle(&top, Fall { drop: LONG, back: 0.26, flare: FLARE, tear: 0.05 }, i.cloth);
            let rim: Vec<Vec3> = top.iter().map(|p| *p + v(p.x * 0.05, 0.004, 0.004)).collect();
            s.mantle(&rim, Fall { drop: 0.30, back: 0.115, flare: FLARE, tear: 0.0 }, i.cloth.dim(1.4));
            s.tube(&rim.iter().map(|p| (*p, 0.0110)).collect::<Vec<_>>(), 6, i.edge);
            // A collar that stands.
            let foot: Vec<Vec3> = (0..=10).map(|n| { let a = (n as f32 / 10.0 - 0.5) * 3.6; v(a.sin() * 0.130, 1.452, 0.014 + a.cos() * 0.108) }).collect();
            let high: Vec<Vec3> = foot.iter().enumerate().map(|(n, p)| v(p.x * 1.42, p.y + 0.165 - (n as f32 - 5.0).abs() * 0.008, p.z * 1.42 + 0.030)).collect();
            s.sheet(&foot, &high, i.cloth.dim(1.2));
            s.tube(&high.iter().map(|p| (*p, 0.0058)).collect::<Vec<_>>(), 5, i.edge);
        }
        Cloak::Train => {
            s.mantle(&yoke(0.180, HIGH), Fall { drop: 1.36, back: 0.42, flare: FLARE, tear: 0.16 }, i.cloth);
            for k in 0..3 {
                s.mantle(&yoke(0.186 + k as f32 * 0.004, HIGH + 0.004 * k as f32), Fall { drop: 0.96 - k as f32 * 0.26, back: 0.30 - k as f32 * 0.05, flare: FLARE, tear: 0.30 }, i.cloth.dim(1.3 + k as f32 * 0.25));
            }
        }
        Cloak::Chains => {
            s.mantle(&yoke(0.176, HIGH), Fall { drop: 0.82, back: 0.16, flare: FLARE, tear: 0.5 }, i.cloth.dim(0.8));
            for (n, p) in yoke(0.184, HIGH + 0.004).into_iter().enumerate().step_by(2) {
                let long = 0.60 + (n as f32 * 1.7).sin() * 0.24;
                let end = p + v(p.x * 0.35, -long, 0.150);
                s.chain(p, end, -0.02, i.metal.dim(1.3));
                spike(s, end, v(0.0, -1.0, 0.0), 0.060, 0.011, i.edge);
            }
        }
        Cloak::Feathers => {
            s.mantle(&yoke(0.176, HIGH), Fall { drop: 1.02, back: 0.17, flare: FLARE, tear: 0.3 }, i.cloth.dim(0.7));
            const ROWS: usize = 8;
            for row in 0..ROWS {
                let down = row as f32 * 0.128;
                let line = yoke(0.184 + down * 0.10, HIGH - down);
                for (n, p) in line.iter().enumerate() {
                    if (n + row) % 2 == 1 {
                        continue;
                    }
                    let out = v(p.x, 0.0, 0.10).normalize();
                    let root = *p + v(0.0, 0.0, 0.010 + down * 0.17);
                    let ink = if (n * 3 + row * 5) % 13 == 0 { i.edge } else { i.cloth.dim(0.9 + ((n + row * 2) % 3) as f32 * 0.35) };
                    feather(s, root, root + out * (0.075 + row as f32 * 0.004) - Vec3::Y * (0.215 + row as f32 * 0.010), v(out.z, 0.0, -out.x), ink);
                }
            }
        }
    }
}

/// Where something hangs from the belt, so far round from the front.
fn on_belt(a: f32) -> Vec3 {
    v(a.sin() * 0.172, 0.950, -a.cos() * 0.142)
}

pub fn belt(s: &mut Shape, kind: Belt, i: &Inks) {
    if kind != Belt::Rope {
        s.tube(&ring(v(0.0, 0.965, 0.002), 0.168, 0.140, 0.0200), 6, LEATHER.dim(0.7));
        let mut c = Clay::new(0.004, 0.0014);
        c.egg(v(0.0, 0.965, -0.160), v(0.040, 0.034, 0.012), Quat::IDENTITY, i.edge);
        c.fire(0.0088, s);
    }
    let hang = |s: &mut Shape, a: f32, long: f32| { let p = on_belt(a); s.chain(p, p - Vec3::Y * long, 0.0, IRON); p - Vec3::Y * long };
    match kind {
        Belt::Pouches => for a in [-1.0f32, -0.55, 0.62, 1.05, 1.9] {
            let mut c = Clay::new(0.008, 0.002);
            let p = on_belt(a) - v(0.0, 0.040, 0.0);
            let turn = Quat::from_rotation_y(-a);
            c.slab(p, v(0.032, 0.036, 0.020), 0.012, turn, LEATHER.dim(1.2)).slab(p + v(0.0, 0.020, 0.0), v(0.034, 0.016, 0.024), 0.008, turn, LEATHER.dim(0.8));
            c.fire(0.0100, s);
            s.rivet(p + turn * v(0.0, 0.010, -0.026), i.edge);
        },
        Belt::Keys => for (n, a) in [-1.15f32, -0.85, -0.55, 0.60, 0.90, 1.20].into_iter().enumerate() {
            let end = hang(s, a, 0.050 + (n % 3) as f32 * 0.028);
            let r = 0.019;
            s.tube(&(0..=10).map(|k| { let t = k as f32 / 10.0 * TAU; (end + v(t.sin() * r, -r + t.cos() * r, 0.0), 0.0050) }).collect::<Vec<_>>(), 5, i.edge);
            s.tube(&[(end - Vec3::Y * r * 2.0, 0.0055), (end - Vec3::Y * 0.135, 0.0055)], 5, i.edge);
            for k in 0..2 {
                let at = end - Vec3::Y * (0.128 - k as f32 * 0.018);
                s.tube(&[(at, 0.0050), (at + v(0.024, 0.0, 0.0), 0.0050)], 4, i.edge);
            }
        },
        Belt::Tails => for n in 0..9 {
            let a = (n as f32 / 8.0 - 0.5) * 3.6;
            let p = on_belt(a);
            let curl = (n as f32 * 1.7).sin() * 0.040;
            s.tube(&[(p, 0.0095), (p + v(curl * 0.4, -0.100, 0.0), 0.0080), (p + v(curl, -0.190, 0.0), 0.0055), (p + v(curl * 1.8, -0.260 - (n % 3) as f32 * 0.03, 0.0), 0.0008)], 5, Stain(0x8c_60_54, 0.36).dim(0.8 + (n % 3) as f32 * 0.2));
        },
        Belt::Shells => for n in 0..9 {
            let a = (n as f32 / 8.0 - 0.5) * 3.2;
            let p = on_belt(a) - Vec3::Y * 0.030;
            for k in 0..3 {
                let r = 0.022 - k as f32 * 0.006;
                s.tube(&ring(p - Vec3::Y * k as f32 * 0.010, r, r, 0.0085), 5, BONE.dim(0.7 + ((n + k) % 3) as f32 * 0.2));
            }
        },
        Belt::Cogs => for (n, a) in [-1.1f32, -0.60, 0.0, 0.60, 1.1].into_iter().enumerate() {
            cog(s, on_belt(a) + v(0.0, -0.014, 0.0) - v(-a.sin(), 0.0, a.cos()) * 0.014, 0.030 + (n % 2) as f32 * 0.010, Quat::from_rotation_y(-a), i.metal, i.edge);
        },
        Belt::Skulls => for (n, a) in [-0.95f32, -0.35, 0.35, 0.95].into_iter().enumerate() {
            let out = v(a.sin(), 0.0, -a.cos());
            head_on(s, on_belt(a) + out * 0.020 - Vec3::Y * (0.040 + (n % 2) as f32 * 0.020), 0.46, Quat::from_rotation_y(-a), i);
        },
        Belt::Embers => for n in 0..7 {
            let a = (n as f32 / 6.0 - 0.5) * 2.8;
            let p = on_belt(a) + v(a.sin(), 0.0, -a.cos()) * 0.012;
            let mut c = Clay::new(0.002, 0.004);
            c.slab(p, v(0.022, 0.026, 0.016), 0.004, Quat::from_euler(EulerRot::XYZ, n as f32, a, 0.4), i.metal.dim(1.3));
            c.fire(0.0098, s);
            i.lit(s, p + v(a.sin(), 0.0, -a.cos()) * 0.014, 0.0100);
        },
        Belt::Candles => for (n, a) in [-1.2f32, -0.95, -0.70, 0.72, 0.98, 1.22].into_iter().enumerate() {
            candle(s, on_belt(a) + v(a.sin(), 0.0, -a.cos()) * 0.018 - Vec3::Y * 0.020, 0.062 + (n % 3) as f32 * 0.016, i);
        },
        Belt::Rope => {
            for k in 0..4 {
                let turn: Vec<_> = ring(v(0.0, 0.990 - k as f32 * 0.026, 0.002), 0.172, 0.144, 0.0140).into_iter().enumerate().map(|(n, (p, r))| (p + v(0.0, (n as f32 + k as f32).sin() * 0.005, 0.0), r)).collect();
                s.tube(&turn, 6, i.edge.dim(0.8 + (k % 2) as f32 * 0.3));
            }
            for (a, long) in [(-0.30f32, 0.46f32), (-0.12, 0.34)] {
                let p = on_belt(a) - Vec3::Y * 0.020 + v(0.0, 0.0, -0.020);
                s.tube(&[(p, 0.013), (p - Vec3::Y * long * 0.5, 0.012), (p - Vec3::Y * long * 0.52, 0.021), (p - Vec3::Y * long * 0.60, 0.021), (p - Vec3::Y * long * 0.62, 0.012), (p - Vec3::Y * long, 0.012), (p - Vec3::Y * (long + 0.05), 0.002)], 6, i.edge);
            }
        }
        Belt::Chains => {
            for (a, b, sag) in [(-1.3f32, 0.2f32, 0.090f32), (-0.2, 1.3, 0.120), (-0.9, 0.9, 0.190), (1.8, 4.4, 0.100)] {
                s.chain(on_belt(a) + v(a.sin(), 0.0, -a.cos()) * 0.024, on_belt(b) + v(b.sin(), 0.0, -b.cos()) * 0.024, sag, i.edge);
            }
            i.lit(s, v(0.0, 0.965, -0.174), 0.012);
        }
        Belt::Hooks => for (n, a) in [-1.1f32, -0.60, 0.60, 1.1].into_iter().enumerate() {
            let p = hang(s, a, 0.050);
            if n % 2 == 0 {
                s.tube(&(0..=9).map(|k| { let t = k as f32 / 9.0 * 4.0; (p + v(0.026 - t.cos() * 0.026, -0.060 - t.sin() * 0.036, 0.0), 0.0072 * (1.0 - k as f32 / 10.0)) }).collect::<Vec<_>>(), 5, i.metal.dim(1.5)).tube(&[(p, 0.0070), (p - Vec3::Y * 0.060, 0.0070)], 5, i.metal.dim(1.5));
            } else {
                // A cleaver.
                s.sheet(&[p - v(0.004, 0.0, 0.0), p + v(0.056, 0.0, 0.0)], &[p + v(-0.004, -0.130, 0.0), p + v(0.062, -0.120, 0.0)], i.metal.dim(1.6));
                s.tube(&[(p - v(0.0, 0.128, 0.0), 0.010), (p - v(0.0, 0.200, 0.0), 0.012)], 6, LEATHER);
            }
        },
        Belt::Bells => {
            let one = bell(0.058, i.edge);
            for n in 0..9 {
                let a = (n as f32 / 8.0 - 0.5) * 3.4;
                let p = hang(s, a, 0.022 + (n % 3) as f32 * 0.018);
                s.join(&one, Transform::from_translation(p));
            }
        }
    }
}

/// What hangs over the hips. The rest of what is on the legs moves with them ([`leg`]).
pub fn hips(s: &mut Shape, kind: Legs, i: &Inks) {
    match kind {
        Legs::Tassets | Legs::Spiked => for x in SIDES {
            for k in 0..4 {
                let k = k as f32;
                let y = 0.900 - k * 0.052;
                let mut c = Clay::new(0.004, 0.0020);
                c.egg(v(x * (0.112 + k * 0.007), y, -0.112 - k * 0.010), v(0.074, 0.040, 0.020), Quat::from_rotation_y(x * -0.55) * zed(x * 0.06), i.metal.dim(1.1 - k * 0.08));
                c.fire(0.0112, s);
                let edge = |t: f32| v(x * (0.042 + k * 0.004 + t * 0.130), y - 0.030, -0.150 - k * 0.010 + t * t * 0.074);
                s.tube(&[(edge(0.0), 0.0050), (edge(0.5), 0.0050), (edge(1.0), 0.0050)], 5, i.edge);
            }
            if kind == Legs::Spiked {
                spike(s, v(x * 0.176, 0.890, -0.050), v(x, 0.35, -0.2), 0.110, 0.015, i.metal.dim(1.6));
                spike(s, v(x * 0.186, 0.810, -0.060), v(x, 0.20, -0.2), 0.090, 0.013, i.metal.dim(1.6));
            }
        },
        Legs::Mail => {
            for n in 0..7 {
                s.tube(&ring(v(0.0, 0.900 - n as f32 * 0.032, 0.002), 0.180 + n as f32 * 0.005, 0.152 + n as f32 * 0.005, 0.0140), 5, IRON.dim(if n % 2 == 0 { 1.2 } else { 0.8 }));
            }
        }
        Legs::Skirts => {
            s.skirt(v(0.0, 0.940, 0.002), 0.176, 0.146, v(0.0, -0.74, 0.0), 0.120, 0.18, i.cloth);
            s.skirt(v(0.0, 0.944, 0.002), 0.182, 0.152, v(0.0, -0.46, 0.0), 0.110, 0.35, i.cloth.dim(1.4));
        }
        Legs::Fur => {
            let from: Vec<Vec3> = (0..24).map(|n| { let a = n as f32 / 24.0 * TAU; v(a.sin() * 0.176, 0.930, a.cos() * 0.146) }).collect();
            fur(s, &from, v(0.0, -1.0, 0.0), 0.170, i.cloth);
        }
        Legs::Bones => for x in SIDES {
            for n in 0..3 {
                let a = x * (0.45 + n as f32 * 0.42);
                let p = on_belt(a) + v(a.sin(), 0.0, -a.cos()) * 0.012;
                s.tube(&[(p, 0.0160), (p - Vec3::Y * 0.024, 0.0095), (p - Vec3::Y * 0.170, 0.0090), (p - Vec3::Y * 0.196, 0.0170)], 6, i.metal.dim(0.9 + (n % 2) as f32 * 0.2));
            }
        },
        Legs::Trousers => {}
    }
}

// ---- arms and legs -------------------------------------------------------------------------

const ELBOW: Vec3 = v(0.0, -0.31, 0.055);
const KNEE: Vec3 = v(0.0, -0.42, -0.040);
const ANKLE: Vec3 = v(0.0, -0.80, 0.018);

pub fn glove(arm: &mut Shape, kind: Gloves, i: &Inks) {
    let along = |t: f32| ELBOW.lerp(WRIST, t);
    let (hide, back) = match kind {
        Gloves::Wraps => (i.cloth.dim(1.2), i.edge),
        Gloves::Fur => (i.cloth, i.edge),
        Gloves::Bones => (i.cloth.dim(0.6), i.metal),
        _ => (i.metal, i.edge),
    };
    let mut c = Clay::new(0.007, 0.0020);
    c.bone(along(0.14), along(0.92), 0.050, 0.041, hide).ball(WRIST + v(0.0, -0.040, -0.026), v(0.042, 0.041, 0.032), hide);
    if matches!(kind, Gloves::Plate | Gloves::Claws) {
        c.ball(ELBOW + v(0.0, 0.0, 0.014), v(0.050, 0.052, 0.050), i.metal.dim(1.15)).bone(along(0.12) + v(0.0, 0.0, 0.040), along(0.88) + v(0.0, 0.0, 0.030), 0.011, 0.008, i.metal.dim(1.25));
    }
    c.fire(0.0112, arm);
    let knuckle = |n: usize| WRIST + v((n as f32 - 1.5) * 0.019, -0.066, -0.052);
    match kind {
        Gloves::Plate | Gloves::Claws => {
            arm.tube(&[(along(0.02), 0.072), (along(0.10), 0.063), (along(0.26), 0.053)], 9, i.metal.dim(1.1)).tube(&[(along(0.00), 0.074), (along(0.05), 0.072)], 9, i.edge);
            spike(arm, ELBOW + v(0.0, 0.004, 0.050), v(0.0, 0.35, 1.0), if kind == Gloves::Claws { 0.130 } else { 0.060 }, 0.016, i.metal.dim(1.4));
            for n in 0..4 {
                if kind == Gloves::Claws {
                    arm.tube(&[(knuckle(n) + v(0.0, 0.020, 0.010), 0.0095), (knuckle(n) + v(0.0, -0.016, -0.030), 0.0075), (knuckle(n) + v(0.0, -0.070, -0.052), 0.0006)], 5, i.metal.dim(1.6));
                } else {
                    spike(arm, knuckle(n), v(0.0, -0.35, -1.0), 0.024, 0.0100, i.edge);
                }
            }
            i.lit(arm, along(0.5) + v(0.048, 0.0, 0.0), 0.010);
        }
        Gloves::Wraps => for n in 0..9 {
            let p = along(0.10 + n as f32 * 0.095);
            arm.tube(&[(p + v(0.0, 0.004 * (n % 2) as f32, 0.0), 0.0545 - n as f32 * 0.0014), (p + v(0.0, -0.014, -0.008), 0.0545 - n as f32 * 0.0014)], 8, hide.dim(0.75 + (n % 3) as f32 * 0.3));
        },
        Gloves::Fur => {
            let from: Vec<Vec3> = (0..14).map(|n| { let a = n as f32 / 14.0 * TAU; along(0.08) + v(a.sin() * 0.050, 0.0, a.cos() * 0.050) }).collect();
            fur(arm, &from, v(0.0, -0.8, -0.2), 0.090, i.cloth.dim(1.2));
            for n in 0..4 {
                spike(arm, knuckle(n), v(0.0, -0.8, -1.0), 0.052, 0.0080, back);
            }
        }
        Gloves::Bones => {
            for n in 0..2 {
                let x = n as f32 * 0.050 - 0.025;
                arm.tube(&[(along(0.02) + v(x, 0.0, -0.034), 0.019), (along(0.14) + v(x * 0.8, 0.0, -0.040), 0.0115), (along(0.84) + v(x * 0.8, 0.0, -0.036), 0.0105), (along(0.95) + v(x, 0.0, -0.032), 0.017)], 6, back);
            }
            for n in 0..4 {
                arm.tube(&[(knuckle(n) + v(0.0, 0.050, 0.014), 0.0060), (knuckle(n), 0.0095), (knuckle(n) + v(0.0, -0.030, -0.030), 0.0058)], 5, back.dim(1.1));
            }
            i.lit(arm, along(0.5) + v(0.0, 0.0, -0.046), 0.012);
        }
    }
}

pub fn leg(leg: &mut Shape, kind: Legs, i: &Inks) {
    let thigh = |t: f32| v(0.0, -0.05, -0.004).lerp(KNEE, t);
    match kind {
        Legs::Tassets | Legs::Spiked => {
            let mut c = Clay::new(0.008, 0.0024);
            c.bone(thigh(0.25), thigh(0.90), 0.083, 0.060, i.metal).bone(thigh(0.20) + v(0.0, 0.0, -0.070), thigh(0.95) + v(0.0, 0.0, -0.050), 0.012, 0.009, i.metal.dim(1.2));
            c.fire(0.0128, leg);
            leg.tube(&[(thigh(0.22), 0.088), (thigh(0.28), 0.086)], 10, i.edge);
            if kind == Legs::Spiked {
                for n in 0..3 {
                    spike(leg, thigh(0.35 + n as f32 * 0.22) + v(0.0, 0.0, -0.066), v(0.0, 0.35, -1.0), 0.056, 0.0110, i.metal.dim(1.6));
                }
            }
        }
        Legs::Mail => for n in 0..9 {
            let p = thigh(0.12 + n as f32 * 0.095);
            leg.tube(&[(p, 0.085 - n as f32 * 0.0034), (p - Vec3::Y * 0.022, 0.085 - n as f32 * 0.0034)], 10, IRON.dim(if n % 2 == 0 { 1.2 } else { 0.8 }));
        },
        Legs::Trousers => {
            let mut c = Clay::new(0.018, 0.0040);
            c.bone(thigh(0.0), thigh(0.95), 0.084, 0.060, i.cloth);
            c.fire(0.0138, leg);
            for t in [0.40f32, 0.52] {
                leg.tube(&[(thigh(t), 0.0795 - t * 0.012), (thigh(t + 0.05), 0.0790 - t * 0.012)], 9, LEATHER.dim(0.7));
            }
        }
        Legs::Skirts => {}
        Legs::Fur => {
            let from: Vec<Vec3> = (0..30).map(|n| { let a = n as f32 / 10.0 * TAU + (n / 10) as f32 * 0.3; let p = thigh(0.12 + (n / 10) as f32 * 0.30); p + v(a.sin() * 0.070, 0.0, a.cos() * 0.070) }).collect();
            fur(leg, &from, v(0.0, -1.0, 0.0), 0.120, i.cloth);
        }
        Legs::Bones => for x in SIDES {
            leg.tube(&[(thigh(0.05) + v(x * 0.040, 0.0, -0.060), 0.027), (thigh(0.20) + v(x * 0.034, 0.0, -0.066), 0.0150), (thigh(0.80) + v(x * 0.028, 0.0, -0.052), 0.0140), (thigh(0.95) + v(x * 0.032, 0.0, -0.046), 0.025)], 7, i.metal.dim(1.0 + x * 0.08));
        },
    }
}

pub fn boot(leg: &mut Shape, kind: Boots, i: &Inks) {
    let along = |t: f32| KNEE.lerp(ANKLE, t);
    let (toe, heel) = (v(0.0, -0.846, -0.108), v(0.0, -0.832, 0.032));
    let hard = matches!(kind, Boots::Sabatons | Boots::Spiked);
    let hide = match kind {
        Boots::Sabatons | Boots::Spiked => i.metal,
        Boots::High => LEATHER.dim(0.8),
        Boots::Fur | Boots::Wraps => i.cloth.dim(1.1),
        Boots::Bones => i.cloth.dim(0.6),
    };
    let mut c = Clay::new(0.009, 0.0024);
    c.bone(along(0.16), ANKLE, 0.058, 0.047, hide).bone(heel, toe, 0.046, 0.037, hide);
    if hard {
        c.ball(KNEE + v(0.0, 0.0, -0.012), v(0.060, 0.064, 0.060), i.metal.dim(1.15)).bone(KNEE + v(0.0, 0.020, -0.062), along(0.92) + v(0.0, 0.0, -0.044), 0.012, 0.008, i.metal.dim(1.25));
        // Longer in the toe than any foot is.
        c.bone(toe, toe + v(0.0, 0.006, -0.082), 0.030, 0.006, i.metal.dim(1.1));
    }
    c.slab(v(0.0, -0.876, -0.035), v(0.047, 0.008, 0.115), 0.006, Quat::IDENTITY, LEATHER.dim(0.6));
    c.fire(0.0126, leg);
    match kind {
        Boots::Sabatons | Boots::Spiked => {
            leg.tube(&[(along(0.10), 0.066), (along(0.18), 0.063)], 9, i.edge);
            for n in 0..4 {
                let p = heel.lerp(toe, 0.30 + n as f32 * 0.22) + Vec3::Y * 0.016;
                leg.tube(&[(p + v(-0.044, -0.020, 0.0), 0.0056), (p + v(0.0, 0.024, 0.0), 0.0060), (p + v(0.044, -0.020, 0.0), 0.0056)], 5, i.edge);
            }
            if kind == Boots::Spiked {
                spike(leg, KNEE + v(0.0, 0.010, -0.066), v(0.0, 0.55, -1.0), 0.120, 0.019, i.metal.dim(1.6));
                for n in 0..2 {
                    spike(leg, along(0.42 + n as f32 * 0.24) + v(0.0, 0.0, -0.058), v(0.0, 0.40, -1.0), 0.050, 0.0100, i.metal.dim(1.6));
                }
                i.lit(leg, KNEE + v(0.0, -0.030, -0.074), 0.010);
            }
        }
        Boots::High => {
            leg.tube(&[(along(0.02), 0.074), (along(0.12), 0.070), (along(0.22), 0.062)], 10, LEATHER.dim(1.2));
            for n in 0..4 {
                let p = along(0.32 + n as f32 * 0.17);
                leg.tube(&[(p, 0.0610 - n as f32 * 0.0022), (p - Vec3::Y * 0.014, 0.0610 - n as f32 * 0.0022)], 8, LEATHER.dim(0.5));
                leg.rivet(p + v(0.018, -0.006, -0.060), i.edge);
            }
        }
        Boots::Fur => {
            let from: Vec<Vec3> = (0..20).map(|n| { let a = n as f32 / 10.0 * TAU; along(0.10 + (n / 10) as f32 * 0.36) + v(a.sin() * 0.052, 0.0, a.cos() * 0.052) }).collect();
            fur(leg, &from, v(0.0, -1.0, 0.0), 0.130, i.cloth);
            for x in SIDES {
                spike(leg, toe + v(x * 0.018, 0.0, 0.0), v(x * 0.1, -0.25, -1.0), 0.060, 0.018, i.edge.dim(0.6));
            }
        }
        Boots::Wraps => for n in 0..10 {
            let p = along(0.14 + n as f32 * 0.085);
            leg.tube(&[(p, 0.0620 - n as f32 * 0.0014), (p - v(0.0, 0.016, -0.002), 0.0620 - n as f32 * 0.0014)], 8, hide.dim(0.75 + (n % 3) as f32 * 0.25));
        },
        Boots::Bones => {
            for x in SIDES {
                leg.tube(&[(along(0.02) + v(x * 0.030, 0.0, -0.046), 0.022), (along(0.14) + v(x * 0.024, 0.0, -0.052), 0.0120), (along(0.88) + v(x * 0.020, 0.0, -0.042), 0.0110), (along(0.98) + v(x * 0.026, 0.0, -0.036), 0.018)], 6, i.metal);
            }
            for n in 0..4 {
                let x = (n as f32 - 1.5) * 0.019;
                leg.tube(&[(heel + v(x, 0.038, -0.050), 0.0080), (toe + v(x, 0.028, 0.0), 0.0100), (toe + v(x * 1.3, -0.004, -0.046), 0.0060)], 5, i.metal.dim(1.1));
            }
            let mut c = Clay::new(0.006, 0.002);
            c.ball(KNEE + v(0.0, 0.0, -0.030), v(0.048, 0.054, 0.034), i.metal.dim(1.1));
            c.fire(0.0110, leg);
        }
    }
}

/// How the glove looks from inside one's own head: on the hand and the fore-arm that hold the
/// weapon, from `a`, the wrist, back to `b`. `m`: which hand it is, 1 or -1.
pub fn cuff(s: &mut Shape, kind: Gloves, i: &Inks, m: f32) {
    let hide = match kind {
        Gloves::Plate | Gloves::Claws => i.metal,
        Gloves::Bones => i.cloth.dim(0.6),
        _ => i.cloth.dim(1.2),
    };
    s.paint(|p, _| if p.z < 0.05 && p.x * m > -0.012 { (hide, 0.94) } else { (hide, 0.0) });
    let (a, b) = (v(m * 0.018, -0.024, 0.055), v(m * 0.050, -0.105, 0.24));
    let mut c = Clay::new(0.006, 0.0014);
    c.bone(a.lerp(b, 0.10), b, 0.034, 0.047, hide);
    c.fire(0.0085, s);
    match kind {
        Gloves::Plate | Gloves::Claws => {
            for n in 0..4 {
                let z = -0.036 + n as f32 * 0.024;
                s.tube(&[(v(m * 0.036, 0.020, z), 0.0150), (v(m * 0.010, 0.044, z - 0.002), 0.0140), (v(m * -0.012, 0.041, z - 0.002), 0.0100)], 6, i.metal.dim(1.0 + (n % 2) as f32 * 0.3));
                if kind == Gloves::Claws {
                    spike(s, v(m * (0.030 - n as f32 * 0.014), 0.046, -0.044), v(0.0, 0.35, -1.0), 0.060, 0.0075, i.metal.dim(1.6));
                }
            }
            for n in 0..3 {
                spike(s, a.lerp(b, 0.30 + n as f32 * 0.26) + v(m * 0.014, 0.036 + n as f32 * 0.003, 0.0), v(m * 0.25, 1.0, 0.15), if kind == Gloves::Claws { 0.046 } else { 0.018 }, 0.0085, i.edge);
            }
        }
        Gloves::Wraps => for n in 0..9 {
            let p = a.lerp(b, 0.10 + n as f32 * 0.10);
            s.tube(&[(p, 0.0375 + n as f32 * 0.0014), (p + v(m * 0.003, -0.006, 0.012), 0.0375 + n as f32 * 0.0014)], 9, hide.dim(0.75 + (n % 3) as f32 * 0.3));
        },
        Gloves::Fur => {
            let from: Vec<Vec3> = (0..12).map(|n| { let t = n as f32 / 12.0 * TAU; b.lerp(a, 0.15) + v(t.sin() * 0.044, t.cos() * 0.044, 0.0) }).collect();
            for (n, p) in from.iter().enumerate() {
                let out = (*p - b.lerp(a, 0.15)).normalize();
                s.tube(&[(*p, 0.013), (*p + out * 0.022 + v(0.0, 0.0, -0.045 - (n % 3) as f32 * 0.012), 0.0008)], 4, i.cloth.dim(0.9 + (n % 3) as f32 * 0.35));
            }
        }
        Gloves::Bones => for k in 0..2 {
            let x = m * (0.020 - k as f32 * 0.028);
            s.tube(&[(a + v(x, 0.030, -0.004), 0.0120), (a.lerp(b, 0.18) + v(x, 0.036, 0.0), 0.0078), (a.lerp(b, 0.85) + v(x, 0.042, 0.0), 0.0085), (b + v(x, 0.042, 0.0), 0.0140)], 6, i.metal);
        },
    }
    s.tube(&[(b.lerp(a, 0.05), 0.053), (b + v(m * 0.004, -0.008, 0.018), 0.060)], 10, i.edge);
    i.lit(s, a.lerp(b, 0.45) + v(m * 0.010, 0.043, 0.0), 0.0065);
}

/// A piece as it lies on the ground, about as large as a pack and with its foot at nought.
pub fn lying(suit: Suit, slot: Slot, quality: Quality) -> Shape {
    let (i, k) = (Inks::of(suit, quality, None), &suit.facts().shapes);
    let mut s = Shape::default();
    match slot {
        Slot::Cap => s = helm(s, k.helm, &i),
        Slot::Mask => mask(&mut s, k.mask, &i),
        Slot::Shoulders => shoulders(&mut s, k.shoulders, &i),
        Slot::Coat | Slot::Shield => chest(&mut s, k.chest, &i),
        Slot::Cloak => cloak(&mut s, k.cloak, &i),
        Slot::Gloves => glove(&mut s, k.gloves, &i),
        Slot::Belt => belt(&mut s, k.belt, &i),
        Slot::Legs => {
            hips(&mut s, k.legs, &i);
            leg(&mut s, k.legs, &i);
        }
        Slot::Boots => boot(&mut s, k.boots, &i),
    }
    // Whatever size it is worn at, it is to be seen on the floor and not to be tripped over.
    const ACROSS: f32 = 0.55;
    let (low, high) = s.corners().iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), (p, _)| (a.min(*p), b.max(*p)));
    let k = ACROSS / (high - low).max_element().max(0.01);
    let middle = (low + high) * 0.5;
    s.moved(Transform::from_translation(-v(middle.x, low.y, middle.z) * k).with_scale(Vec3::splat(k)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far from the middle of the body anything on it may stand out, in metres.
    const NOT_FARTHER: f32 = 2.0;

    #[test]
    fn every_piece_of_every_suit_is_a_shape() {
        for suit in Suit::ALL {
            let (i, k) = (Inks::of(suit, Quality::Dread, None), &suit.facts().shapes);
            let all: [(&str, fn(&mut Shape, &crate::data::suits::Shapes, &Inks)); 9] = [
                ("helm", |s, k, i| *s = helm(std::mem::take(s), k.helm, i)), ("mask", |s, k, i| mask(s, k.mask, i)), ("shoulders", |s, k, i| shoulders(s, k.shoulders, i)), ("chest", |s, k, i| chest(s, k.chest, i)),
                ("cloak", |s, k, i| cloak(s, k.cloak, i)), ("gloves", |s, k, i| glove(s, k.gloves, i)), ("belt", |s, k, i| belt(s, k.belt, i)), ("boots", |s, k, i| boot(s, k.boots, i)), ("cuff", |s, k, i| cuff(s, k.gloves, i, 1.0)),
            ];
            for (what, make) in all {
                let mut s = Shape::default();
                make(&mut s, k, &i);
                assert!(s.corners().len() > 50 && s.corners().iter().all(|(p, _)| p.is_finite() && p.length() < NOT_FARTHER), "{} {what}", suit.facts().name);
            }
        }
    }
}
