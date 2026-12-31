//! Everyone and everything that walks: sculpted, in six pieces that move about their joints.
//!
//! What they have in common is what was done to them. Mouths are sewn, wired, packed or simply
//! not there; nobody down here was meant to be heard. Faces look toward -z.

use super::{
    heads::{self, Beard, Cut, Look},
    steel::{self, BONE, BRONZE, GORE, HAFT, IRON, LEATHER, ROPE, RUST, STEEL, VOID, WRAP},
};
use crate::{data::{arms::{Element, Weapon}, foes::Kind, gear::{Slot, What}, looks::{Knob, Looks}, story::Who}, sim::wardrobe::Dressed};
use oz_core::body::Body;
use bevy::prelude::*;
use std::{collections::HashMap, f32::consts::{FRAC_PI_2, PI, TAU}, sync::{Arc, LazyLock, Mutex}};
use oz_engine::sculpt::{Clay, Shape, Stain, v};

use oz_engine::rig::{LEFT, LEG_L, LEG_R, Limb, RIGHT, Rig, TRUNK};

mod aside;

/// Round the iris of a thing that should not have eyes.
const EYE_WHITE: Stain = Stain(0x80_72_5c, 0.3);
const OLD: Stain = Stain(0x5c_4e_3c, 0.55);
const CORPSE: Stain = Stain(0x6e_65_58, 0.44);
const GREY: Stain = Stain(0x54_52_4c, 0.48);
const DROWNED: Stain = Stain(0x47_52_4b, 0.46);
const BURNT: Stain = Stain(0x1e_18_16, 0.45);
const BLACK: Stain = Stain(0x18_16_1c, 0.30);
const ASH: Stain = Stain(0x34_31_37, 0.42);
const SHROUD: Stain = Stain(0x4c_44_3a, 0.56);
const LINEN: Stain = Stain(0x74_6c_5e, 0.50);
const VERDIGRIS: Stain = Stain(0x30_40_38, 0.44);
const SALT: Stain = Stain(0x86_84_80, 0.36);
const STONE: Stain = Stain(0x4a_4a_50, 0.44);
const BARK: Stain = Stain(0x2b_22_1b, 0.44);
const WAX: Stain = Stain(0x7c_70_54, 0.36);
const STRAW: Stain = Stain(0x64_50_2c, 0.50);
const HAIR: Stain = Stain(0x10_0e_0f, 0.3);
const WEED: Stain = Stain(0x1a_26_1e, 0.4);
pub const DRIED: Stain = Stain(0x44_14_12, 0.46);
const GUM: Stain = Stain(0x40_18_18, 0.5);

const COLD: u32 = 0x7a_a4_b0;
const DULL: u32 = 0x8c_1c_12;
const HOT: u32 = 0xe0_70_20;

pub(super) fn zed(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}
pub(super) fn ex(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
fn limb(at: Vec3, shape: Shape) -> Limb {
    Limb { at, shape }
}

// ---- heads, with the top of the neck at nought ---------------------------------------------

/// How a mouth has been dealt with.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mouth {
    Shut,
    Sewn,
    Wired,
    Open(f32),
}

pub(super) fn skull(bone: Stain, mouth: Mouth) -> Shape {
    skull_at(bone, mouth, 0.0085)
}

// Repeated trophies need fewer triangles than a face seen up close.
fn skull_at(bone: Stain, mouth: Mouth, grain: f32) -> Shape {
    let s = &mut Shape::default();
    let open = if let Mouth::Open(o) = mouth { o } else { 0.0 };
    let mut c = Clay::new(0.018, 0.0016);
    c.ball(v(0.0, 0.150, 0.018), v(0.076, 0.086, 0.098), bone).ball(v(0.0, 0.092, -0.050), v(0.053, 0.062, 0.046), bone);
    c.bone(v(-0.046, 0.128, -0.070), v(0.046, 0.128, -0.070), 0.017, 0.017, bone);
    for x in [-1.0f32, 1.0] {
        c.bone(v(x * 0.050, 0.086, -0.060), v(x * 0.068, 0.094, -0.004), 0.013, 0.009, bone);
    }
    c.slab(v(0.0, 0.050, -0.070), v(0.028, 0.018, 0.020), 0.010, Quat::IDENTITY, bone);
    c.soft(0.006);
    for x in [-1.0f32, 1.0] {
        c.egg(v(x * 0.029, 0.104, -0.096), v(0.021, 0.019, 0.034), zed(x * -0.3), VOID).cut();
        c.ball(v(x * 0.074, 0.112, -0.030), v(0.016, 0.026, 0.026), bone.dim(0.4)).cut();
        c.egg(v(x * 0.006, 0.072, -0.106), v(0.006, 0.014, 0.022), zed(x * 0.25), VOID).cut();
    }
    c.fire(grain, s);
    // The jaw hangs by itself.
    let mut jaw = Clay::new(0.010, 0.0014);
    for x in [-1.0f32, 1.0] {
        jaw.bone(v(x * 0.056, 0.074, -0.010), v(x * 0.047, 0.020 - open * 0.6, -0.022), 0.011, 0.012, bone).bone(v(x * 0.047, 0.020 - open * 0.6, -0.022), v(x * 0.014, 0.008 - open, -0.082), 0.013, 0.014, bone);
    }
    jaw.fire(grain, s);
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 0.0078;
        let z = -0.092 + x * x * 7.0;
        if i != 4 {
            s.tube(&[(v(x, 0.051, z + 0.012), 0.0042), (v(x, 0.022, z - 0.001), 0.0030)], 4, bone.dim(1.1));
        }
        if i != 1 {
            s.tube(&[(v(x * 0.9, 0.008 - open, z + 0.012), 0.0036), (v(x * 0.9, 0.032 - open, z), 0.0028)], 4, bone);
        }
    }
    if mouth == Mouth::Wired {
        wired(s, 0.026, 0.040, -0.098);
    }
    std::mem::take(s)
}

/// Wire wound through a jaw and twisted off.
fn wired(s: &mut Shape, y: f32, wide: f32, z: f32) {
    for i in 0..5 {
        let x = (i as f32 - 2.0) * wide * 0.42;
        s.tube(&[(v(x - 0.006, y + 0.026, z + x * x * 7.0), 0.0026), (v(x + 0.006, y - 0.026, z + x * x * 7.0), 0.0026)], 4, IRON.dim(1.3));
    }
    s.tube(&[(v(-wide, y, z + wide * wide * 6.0), 0.0028), (v(0.0, y - 0.003, z - 0.005), 0.0028), (v(wide, y, z + wide * wide * 6.0), 0.0028)], 4, RUST);
}

/// Thread through the lips.
fn sewn(s: &mut Shape, y: f32, wide: f32, z: f32, many: i32) {
    for i in 0..many {
        let t = (i as f32 + 0.5) / many as f32 * 2.0 - 1.0;
        let x = t * wide;
        let tilt = if i % 2 == 0 { 0.004 } else { -0.003 };
        let back = t * t * wide * 0.55;
        s.tube(&[(v(x - tilt, y + 0.013, z + back + 0.004), 0.0022), (v(x, y, z + back - 0.004), 0.0028), (v(x + tilt, y - 0.013, z + back + 0.004), 0.0022)], 4, VOID);
    }
}

/// A face with the life gone out of it. `gone`: how far it has sunk.
fn face(skin: Stain, mouth: Mouth, gone: f32) -> Shape {
    face_of(skin, mouth, gone, 0.0085)
}

/// The same, in larger or smaller grains: those there are many of need no pores.
fn face_of(skin: Stain, mouth: Mouth, gone: f32, grain: f32) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.022, 0.0011 + gone * 0.0012);
    c.ball(v(0.0, 0.150, 0.014), v(0.074, 0.088, 0.094), skin).ball(v(0.0, 0.078, -0.036), v(0.051, 0.078, 0.052), skin);
    c.bone(v(-0.040, 0.130, -0.070), v(0.040, 0.130, -0.070), 0.014, 0.014, skin).bone(v(0.0, 0.118, -0.082), v(0.0, 0.084, -0.106), 0.008, 0.012, skin);
    for x in [-1.0f32, 1.0] {
        c.bone(v(x * 0.044, 0.092, -0.056), v(x * 0.066, 0.100, 0.0), 0.014, 0.010, skin).ball(v(x * 0.076, 0.104, 0.012), v(0.009, 0.026, 0.017), skin);
    }
    c.ball(v(0.0, 0.014, -0.062), v(0.026, 0.018, 0.022), skin);
    c.bone(v(0.0, -0.03, 0.012), v(0.0, 0.06, 0.006), 0.044, 0.046, skin);
    c.soft(0.012);
    for x in [-1.0f32, 1.0] {
        c.ball(v(x * 0.030, 0.110, -0.092), v(0.019, 0.012 + gone * 0.004, 0.022 + gone * 0.008), skin.dim(0.30 - gone * 0.2)).cut();
        c.ball(v(x * 0.060, 0.054, -0.050), v(0.020, 0.032, 0.024) * (0.4 + gone * 0.7), skin.dim(0.6)).cut();
    }
    match mouth {
        Mouth::Open(o) => {
            c.ball(v(0.0, 0.040 - o * 0.4, -0.092), v(0.021 + o * 0.12, 0.012 + o * 0.62, 0.040), VOID).cut();
        }
        _ => {
            c.soft(0.006);
            c.bone(v(-0.022, 0.044, -0.094), v(0.022, 0.044, -0.094), 0.0042, 0.0042, VOID).cut();
        }
    }
    c.fire(grain, s);
    match mouth {
        Mouth::Sewn => sewn(s, 0.044, 0.030, -0.092, 7),
        Mouth::Wired => wired(s, 0.044, 0.030, -0.096),
        Mouth::Open(o) if gone > 0.4 => {
            for i in 0..6 {
                let x = (i as f32 - 2.5) * (0.008 + o * 0.035);
                s.tube(&[(v(x, 0.050 + o * 0.20, -0.086 + x * x * 6.0), 0.0040), (v(x, 0.034 + o * 0.12, -0.088 + x * x * 6.0), 0.0012)], 4, BONE);
                s.tube(&[(v(x, 0.030 - o * 0.95, -0.080 + x * x * 6.0), 0.0036), (v(x, 0.044 - o * 0.85, -0.084 + x * x * 6.0), 0.0012)], 4, BONE);
            }
        }
        _ => {}
    }
    std::mem::take(s)
}

/// Eyes that still take the light, for the living.
fn eyes(s: &mut Shape) {
    let mut c = Clay::new(0.001, 0.0);
    for x in [-1.0f32, 1.0] {
        c.ball(v(x * 0.029, 0.109, -0.077), v(0.0120, 0.0078, 0.010), Stain(0x6e_66_5c, 0.2)).ball(v(x * 0.028, 0.109, -0.086), v(0.0050, 0.0055, 0.003), VOID);
    }
    c.fire(0.0045, s);
    for x in [-1.0f32, 1.0] {
        s.tube(&[(v(x * 0.012, 0.127, -0.092), 0.0036), (v(x * 0.030, 0.133, -0.087), 0.0042), (v(x * 0.048, 0.127, -0.072), 0.0026)], 4, HAIR);
    }
}

/// Hair in strings: how long, and how much of it falls over the face.
fn hair(s: &mut Shape, long: f32, over: f32, ink: Stain) {
    let mut c = Clay::new(0.02, 0.004);
    c.ball(v(0.0, 0.168, 0.024), v(0.081, 0.078, 0.097), ink).ball(v(0.0, 0.10, 0.070), v(0.066, 0.080, 0.046), ink);
    c.fire(0.013, s);
    let many = 26;
    for i in 0..many {
        let a = i as f32 / many as f32 * TAU;
        // Straight ahead is -z.
        let front = (-a.sin()).max(0.0);
        if front > 0.55 && over < 0.2 {
            continue;
        }
        let l = if front > 0.35 { long * over } else { long } * (0.75 + 0.35 * (i as f32 * 2.4).sin().abs());
        let p = v(a.cos() * 0.074, 0.185, 0.020 + a.sin() * 0.088);
        let q = v(a.cos() * 0.094, 0.10, 0.012 + a.sin() * 0.112);
        s.tube(&[(p, 0.012), (q, 0.012), (q + v(a.cos() * 0.012, -l * 0.5, a.sin() * 0.012), 0.009), (q + v((i as f32).sin() * 0.02, -l, 0.012), 0.002)], 4, ink);
    }
}

/// A cowl, with nothing to be seen in it unless something is put there.
pub(super) fn hood(cloth: Stain, deep: f32) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.020, 0.0022);
    c.egg(v(0.0, 0.145, 0.020), v(0.112, 0.140, 0.135), ex(0.25), cloth).ball(v(0.0, 0.235, 0.060), v(0.050, 0.055, 0.080), cloth);
    c.lathe(v(0.0, -0.12, 0.012), &[(0.0, 0.205), (0.05, 0.165), (0.12, 0.110), (0.18, 0.090)], 0.85, cloth);
    c.soft(0.010);
    c.egg(v(0.0, 0.112, -0.060 - (1.0 - deep) * 0.02), v(0.080, 0.112, 0.120), ex(0.10), VOID).cut();
    c.fire(0.0115, s);
    // The hem of it, heavier than the rest.
    let within = |p: Vec3, at: Vec3, r: Vec3, tip: f32| (ex(-tip) * (p - at) / r).length() < 1.0;
    let cloth_at = |p: Vec3| {
        let low = p.y + 0.12;
        let wide = [(0.0, 0.205), (0.05, 0.165), (0.12, 0.110), (0.18, 0.090)].windows(2).find(|w| low >= w[0].0 && low < w[1].0).map_or(0.0, |w: &[(f32, f32)]| w[0].1 + (w[1].1 - w[0].1) * (low - w[0].0) / (w[1].0 - w[0].0));
        within(p, v(0.0, 0.145, 0.020), v(0.112, 0.140, 0.135), 0.25) || p.x.hypot((p.z - 0.012) / 0.85) < wide
    };
    // Where the opening has been cut, found by feeling along it.
    let edge = |a: f32| {
        let mut last = v(a.cos() * 0.06, 0.112 + a.sin() * 0.08, -0.08);
        for r in 20..75 {
            let (x, y) = (a.cos() * r as f32 * 0.002, 0.112 + a.sin() * r as f32 * 0.002);
            let Some(z) = (0..150).map(|k| -0.20 + k as f32 * 0.002).find(|z| cloth_at(v(x, y, *z))) else { return last };
            last = v(x, y, z);
            if !within(last, v(0.0, 0.112, -0.060 - (1.0 - deep) * 0.02), v(0.080, 0.112, 0.120), 0.10) {
                return last;
            }
        }
        last
    };
    let rim: Vec<_> = (0..=22).map(|i| (edge(i as f32 / 22.0 * TAU * 0.80 - FRAC_PI_2 + TAU * 0.10), 0.0085)).collect();
    s.tube(&rim, 5, cloth.dim(1.15));
    std::mem::take(s)
}

/// A shut helm: a slit to see by, and dark behind it.
fn helm(metal: Stain, crest: bool) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.010, 0.0022);
    c.lathe(v(0.0, -0.02, 0.0), &[(0.0, 0.088), (0.06, 0.092), (0.14, 0.098), (0.20, 0.090), (0.26, 0.055), (0.285, 0.010)], 1.16, metal);
    // Drawn to an edge down the front.
    c.bone(v(0.0, 0.17, -0.088), v(0.0, 0.05, -0.128), 0.016, 0.018, metal).bone(v(0.0, 0.05, -0.128), v(0.0, -0.03, -0.085), 0.018, 0.012, metal);
    c.bone(v(-0.085, 0.150, -0.070), v(0.0, 0.150, -0.122), 0.011, 0.012, metal).bone(v(0.0, 0.150, -0.122), v(0.085, 0.150, -0.070), 0.012, 0.011, metal);
    c.soft(0.003);
    for x in [-1.0f32, 1.0] {
        c.slab(v(x * 0.046, 0.126, -0.105), v(0.034, 0.0065, 0.040), 0.003, Quat::from_rotation_y(x * -0.55) * zed(x * 0.10), VOID).cut();
        for i in 0..3 {
            c.ball(v(x * (0.030 + i as f32 * 0.016), 0.054 - i as f32 * 0.004, -0.112 + i as f32 * 0.012), v(0.0045, 0.010, 0.030), VOID).cut();
        }
    }
    c.fire(0.0088, s);
    if crest {
        for i in 0..7 {
            let t = i as f32 / 6.0;
            s.rag(&[v(0.0, 0.265 - t * t * 0.05, -0.05 + t * 0.12), v(0.0, 0.262 - t * t * 0.05, -0.02 + t * 0.12)], v(0.0, -0.10 - t * 0.26, 0.11 + t * 0.05), 0.5, DRIED.dim(0.8));
        }
    }
    std::mem::take(s)
}

/// Sacking pulled over a head and tied off.
fn sack(cloth: Stain) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.018, 0.0035);
    c.ball(v(0.0, 0.135, 0.0), v(0.088, 0.108, 0.098), cloth).lathe(v(0.0, -0.06, 0.0), &[(0.0, 0.088), (0.035, 0.050), (0.09, 0.075)], 1.0, cloth).ball(v(0.035, 0.235, 0.02), v(0.030, 0.035, 0.030), cloth);
    c.soft(0.012);
    // Somebody breathes in, and it goes in with them.
    c.ball(v(0.0, 0.075, -0.108), v(0.032, 0.022, 0.026), cloth.dim(0.35)).cut();
    for x in [-1.0f32, 1.0] {
        c.ball(v(x * 0.034, 0.142, -0.108), v(0.024, 0.017, 0.022), cloth.dim(0.45)).cut();
    }
    c.fire(0.0095, s);
    for i in 0..3 {
        noose(s, -0.026 + i as f32 * 0.013, 0.060);
    }
    std::mem::take(s)
}

fn noose(s: &mut Shape, y: f32, r: f32) {
    let ring: Vec<_> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; (v(a.cos() * r, y + a.sin() * 0.008, a.sin() * r), 0.0095) }).collect();
    s.tube(&ring, 5, ROPE);
}

// ---- trunks, stood on the floor ------------------------------------------------------------

/// Hips, spine, ribs. `lean` is how far the chest hangs forward.
fn bones(bone: Stain, lean: f32) -> Shape {
    let s = &mut Shape::default();
    let back = |t: f32| v(0.0, 0.93 + t * 0.60, 0.055 + (t * PI).sin() * 0.035 - lean * t * t);
    let mut c = Clay::new(0.010, 0.002);
    for i in 0..13 {
        let t = i as f32 / 12.0;
        c.ball(back(t), v(0.026, 0.0185, 0.026) * (1.15 - t * 0.3), bone).bone(back(t), back(t) + v(0.0, -0.016, 0.050), 0.011, 0.006, bone);
    }
    for x in [-1.0f32, 1.0] {
        c.egg(v(x * 0.085, 0.945, 0.020), v(0.078, 0.080, 0.028), Quat::from_euler(EulerRot::YXZ, x * 0.75, -0.2, 0.0), bone);
        c.bone(v(x * 0.095, 0.89, -0.01), v(x * 0.012, 0.865, -0.055), 0.020, 0.014, bone);
        c.ball(v(x * 0.105, 0.880, 0.005), Vec3::splat(0.034), bone);
        // Shoulder blade and collar bone.
        c.egg(back(0.80) + v(x * 0.100, 0.0, 0.040), v(0.050, 0.080, 0.012), zed(x * 0.3), bone);
        c.bone(back(0.95) + v(x * 0.015, 0.010, -0.105), back(0.95) + v(x * 0.185, 0.015, -0.045), 0.011, 0.012, bone);
    }
    c.fire(0.0125, s);
    let front = |t: f32| back(t) + v(0.0, -0.05, -0.185);
    s.tube(&[(front(0.92), 0.017), (front(0.70), 0.013), (front(0.58), 0.007)], 6, bone);
    for i in 0..8 {
        let t = 0.94 - i as f32 * 0.066;
        let w = 0.105 + (i as f32 * 0.42).sin() * 0.055;
        for x in [-1.0f32, 1.0] {
            // One or two of them have been broken off.
            let broken = (i == 5 && x > 0.0) || (i == 3 && x < 0.0);
            let a = back(t);
            let side = a + v(x * w * 1.42, -0.030, -0.070);
            let end = if i < 6 { front(t.max(0.60)) + v(x * 0.012, -0.012, 0.004) } else { a + v(x * w * 0.75, -0.075, -0.165) };
            let path: Vec<_> = (0..=8).take(if broken { 5 } else { 9 }).map(|k| {
                let q = k as f32 / 8.0;
                (a * (1.0 - q) * (1.0 - q) + side * 2.0 * q * (1.0 - q) + end * q * q, 0.0088 - q * 0.002)
            }).collect();
            s.tube(&path, 5, bone.dim(if i % 3 == 0 { 0.8 } else { 1.0 }));
        }
    }
    std::mem::take(s)
}

/// A bare trunk: ribs under the skin, nothing under the ribs. `fat` below nought starves it.
fn torso(skin: Stain, fat: f32, lean: f32) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.050, 0.0028);
    let z = -lean;
    c.egg(v(0.0, 1.300, 0.010 + z * 0.75), v(0.158 + fat * 0.03, 0.185, 0.115 + fat * 0.03), ex(lean * 1.2), skin);
    c.ball(v(0.0, 1.05, 0.020 + z * 0.25), v(0.105 + fat * 0.10, 0.130, 0.078 + fat * 0.10), skin).ball(v(0.0, 0.915, 0.012), v(0.140 + fat * 0.02, 0.080, 0.098), skin);
    for x in [-1.0f32, 1.0] {
        c.bone(v(x * 0.02, 1.475, 0.018 + z), v(x * 0.172, 1.400, 0.008 + z), 0.036, 0.040, skin);
    }
    c.bone(v(0.0, 1.44, 0.015 + z), v(0.0, 1.55, -0.010 + z), 0.052, 0.042, skin);
    c.soft(0.014);
    if fat < 0.4 {
        for i in 0..6 {
            let y = 1.385 - i as f32 * 0.046;
            let w = 0.146 - (i as f32 - 2.0).powi(2) * 0.0030;
            for x in [-1.0f32, 1.0] {
                c.bone(v(x * w, y + 0.016, 0.02 + z * 0.8), v(x * w * 0.68, y - 0.012, -0.085 + z * 0.78), 0.0125, 0.0115, skin);
                c.bone(v(x * w * 0.68, y - 0.012, -0.085 + z * 0.78), v(x * 0.020, y - 0.006, -0.100 + z * 0.78), 0.0115, 0.009, skin);
            }
        }
        for x in [-1.0f32, 1.0] {
            c.bone(v(x * 0.018, 1.462, -0.050 + z), v(x * 0.165, 1.472, -0.012 + z), 0.0115, 0.0125, skin);
            c.bone(v(x * 0.120, 0.955, -0.040), v(x * 0.060, 0.900, -0.075), 0.018, 0.012, skin);
        }
    }
    for i in 0..9 {
        let t = i as f32 / 8.0;
        c.ball(v(0.0, 0.96 + t * 0.52, 0.102 + (t * PI).sin() * 0.022 + z * t), v(0.013, 0.016, 0.020), skin);
    }
    c.fire(0.0155, s);
    std::mem::take(s)
}

/// A coat worn by somebody: how far it falls, and how torn it is.
fn coat(cloth: Stain, long: f32, tear: f32, lean: f32) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.040, 0.0035);
    let z = -lean;
    c.egg(v(0.0, 1.290, 0.005 + z * 0.75), v(0.185, 0.205, 0.138), ex(lean * 1.2), cloth).ball(v(0.0, 1.06, 0.012 + z * 0.25), v(0.148, 0.150, 0.112), cloth);
    for x in [-1.0f32, 1.0] {
        c.bone(v(x * 0.02, 1.475, 0.018 + z), v(x * 0.178, 1.395, 0.008 + z), 0.050, 0.050, cloth);
    }
    c.robe(v(0.0, 0.93 - long * 0.62, 0.008), &[(0.0, 0.200), (long * 0.62, 0.150), (long * 0.62 + 0.06, 0.142)], 0.76, 0.085, 7.0, cloth);
    c.soft(0.012);
    // Open down the front, dark inside.
    c.slab(v(0.012, 0.93 - long * 0.36, -0.17), v(0.016, long * 0.36, 0.09), 0.01, zed(0.05), VOID).cut();
    c.lathe(v(0.0, 1.44, 0.005 + z), &[(0.0, 0.100), (0.05, 0.085), (0.085, 0.092)], 0.95, cloth).lathe(v(0.0, 1.47, -0.004 + z), &[(0.0, 0.068), (0.07, 0.076)], 0.95, VOID).cut();
    c.fire(0.0165, s);
    s.skirt(v(0.0, 0.95 - long * 0.55, 0.008), 0.185, 0.145, v(0.0, -long * 0.46, 0.0), 0.025, tear, cloth.dim(0.9));
    // A belt, and what is hung on it.
    let ring: Vec<_> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; (v(a.cos() * 0.155, 0.965 + a.sin() * 0.008, 0.012 + a.sin() * 0.122), 0.014) }).collect();
    s.tube(&ring, 5, LEATHER);
    s.tube(&[(v(-0.025, 0.965, -0.118), 0.018), (v(0.025, 0.965, -0.118), 0.018)], 4, IRON);
    std::mem::take(s)
}

/// What people put on over a coat when it has rained for a year: a cape of whatever there
/// was, a scarf wound twice, straps, and pockets with somebody's whole life in them.
fn wraps(s: &mut Shape, who: Who, cloth: Stain) {
    let n = who as i32;
    let r = |k: i32| ((n * 37 + k * 101) as f32 * 0.6180).fract();
    let ring = |y: f32, w: f32, d: f32, from: f32, to: f32, many: i32| -> Vec<Vec3> {
        (0..=many).map(|i| {
            let a = (from + (to - from) * i as f32 / many as f32) * TAU;
            v(a.sin() * w, y - (a.sin().abs()).powi(2) * 0.055, 0.0 + a.cos() * d)
        }).collect()
    };
    // The cape goes round the back and does not quite meet in front.
    let dark = cloth.dim(0.72);
    let long = 0.30 + r(1) * 0.26;
    for (i, (from, to)) in [(-0.46f32, -0.22f32), (-0.24, 0.02), (-0.02, 0.24), (0.22, 0.46)].into_iter().enumerate() {
        let a = (from + to) / 2.0 * TAU;
        // Over the shoulder, and then down.
        let ink = dark.dim(0.85 + 0.15 * (i % 2) as f32);
        let (top, edge) = (ring(1.500, 0.085, 0.080, from, to, 16), ring(1.400, 0.292, 0.180, from, to, 16));
        s.sheet(&top, &edge, ink);
        s.rag(&edge, v(a.sin() * 0.03, -long, a.cos() * 0.02), 0.34, ink);
        s.rag(&ring(1.462, 0.205, 0.138, from, to, 8), v(a.sin() * 0.100, -long * 0.40, a.cos() * 0.05), 0.40, cloth.dim(0.95));
    }
    // A scarf, wound and tucked.
    let wool = [Stain(0x4a_22_1e, 0.5), Stain(0x3a_3c_2c, 0.5), Stain(0x4e_44_34, 0.5), Stain(0x28_30_38, 0.5)][n as usize % 4];
    for (y, w, tip) in [(1.478f32, 0.083f32, 0.014f32), (1.506, 0.074, -0.012), (1.530, 0.066, 0.008)] {
        let coil: Vec<_> = (0..=14).map(|i| {
            let a = i as f32 / 14.0 * TAU;
            (v(a.sin() * w, y + a.cos() * tip + (a * 3.0).sin() * 0.003, -0.004 + a.cos() * w * 0.92), 0.021 + (a * 2.0 + y * 40.0).sin() * 0.004)
        }).collect();
        s.tube(&coil, 6, wool);
    }
    s.rag(&[v(0.080, 1.470, -0.090), v(0.020, 1.475, -0.106)], v(0.015, -0.30 - r(2) * 0.12, -0.055), 0.45, wool.dim(0.9));
    // A strap over one shoulder, down to a bag.
    let side = if r(3) < 0.5 { 1.0 } else { -1.0 };
    let strap: Vec<_> = (0..=8).map(|i| {
        let t = i as f32 / 8.0;
        (v(side * (-0.125 + 0.285 * t), 1.440 - 0.50 * t, -0.105 - (t * PI).sin() * 0.052), 0.013)
    }).collect();
    s.tube(&strap, 5, LEATHER);
    let mut c = Clay::new(0.010, 0.004);
    c.slab(v(side * 0.195, 0.860, -0.045), v(0.030, 0.075, 0.070), 0.022, zed(side * 0.12), LEATHER.dim(0.9));
    c.slab(v(side * 0.208, 0.905, -0.045), v(0.028, 0.032, 0.074), 0.012, zed(side * 0.16), LEATHER.dim(0.7));
    // The coat buttons across; two of the buttons are not the same.
    for i in 0..4 {
        c.ball(v(0.045, 1.33 - i as f32 * 0.085, -0.142 + i as f32 * 0.004), v(0.009, 0.009, 0.006), if i == 2 { BONE.dim(0.7) } else { IRON });
    }
    c.fire(0.010, s);
    s.tube(&[(v(0.018, 1.43, -0.108), 0.009), (v(0.022, 1.25, -0.142), 0.010), (v(0.016, 1.02, -0.112), 0.009)], 4, cloth.dim(0.55));
    // Patches, sewn on by people who could not sew.
    for i in 0..3 {
        let a = r(10 + i) * TAU;
        let at = v(a.sin() * 0.185, 0.62 + r(14 + i) * 0.22, a.cos() * 0.150);
        let across = v(a.cos(), 0.0, -a.sin()) * 0.045;
        s.rag(&[at - across, at + across], v(0.0, -0.085, 0.0), 0.12, [wool, WRAP, ASH][i as usize].dim(0.8));
    }
}

/// Plate over mail over nothing in particular.
fn plate(metal: Stain, cloth: Stain) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.012, 0.0032);
    c.lathe(v(0.0, 1.10, 0.0), &[(0.0, 0.142), (0.06, 0.155), (0.20, 0.200), (0.32, 0.190), (0.40, 0.100)], 0.80, metal);
    c.bone(v(0.0, 1.40, -0.130), v(0.0, 1.13, -0.128), 0.016, 0.020, metal);
    for i in 0..3 {
        let y = 1.085 - i as f32 * 0.050;
        c.lathe(v(0.0, y - 0.03, 0.0), &[(0.0, 0.158 + i as f32 * 0.012), (0.045, 0.142 + i as f32 * 0.010)], 0.82, metal.dim(0.9));
    }
    c.lathe(v(0.0, 1.46, 0.0), &[(0.0, 0.105), (0.05, 0.080), (0.075, 0.086)], 1.0, metal).lathe(v(0.0, 1.49, 0.0), &[(0.0, 0.058), (0.06, 0.070)], 1.0, VOID).cut();
    c.soft(0.004);
    // Where a blade went in, once.
    c.slab(v(0.070, 1.26, -0.150), v(0.030, 0.006, 0.06), 0.002, zed(0.7), VOID).cut();
    c.fire(0.0135, s);
    // Mail below, and what is left of the colours over it.
    let mut m = Clay::new(0.01, 0.006);
    m.robe(v(0.0, 0.70, 0.0), &[(0.0, 0.182), (0.25, 0.150)], 0.80, 0.05, 8.0, IRON.dim(0.75));
    m.fire(0.016, s);
    s.rag(&[v(-0.10, 0.955, -0.130), v(0.0, 0.955, -0.145), v(0.10, 0.955, -0.130)], v(0.0, -0.46, -0.02), 0.6, cloth);
    s.rag(&[v(0.15, 1.42, 0.10), v(0.0, 1.45, 0.14), v(-0.15, 1.42, 0.10)], v(0.0, -0.98, 0.10), 0.5, cloth.dim(0.8));
    s.rag(&[v(-0.13, 0.95, 0.09), v(0.0, 0.95, 0.13), v(0.13, 0.95, 0.09)], v(0.0, -0.42, 0.02), 0.5, cloth.dim(0.7));
    std::mem::take(s)
}

/// Robes to the floor, drawn 2.1 m tall.
fn robes(cloth: Stain, tear: f32) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.030, 0.0035);
    c.robe(v(0.0, 0.14, 0.0), &[(0.0, 0.330), (0.30, 0.255), (0.75, 0.175), (1.05, 0.165), (1.30, 0.185)], 0.78, 0.13, 8.0, cloth);
    c.egg(v(0.0, 1.50, -0.005), v(0.180, 0.170, 0.125), ex(0.1), cloth).bone(v(0.0, 1.655, -0.02), v(0.185, 1.560, -0.02), 0.050, 0.050, cloth).bone(v(0.0, 1.655, -0.02), v(-0.185, 1.560, -0.02), 0.050, 0.050, cloth);
    c.fire(0.019, s);
    s.skirt(v(0.0, 0.42, 0.0), 0.290, 0.225, v(0.0, -0.40, 0.0), 0.070, tear, cloth.dim(0.85));
    s.skirt(v(0.0, 1.57, -0.01), 0.190, 0.140, v(0.0, -0.40, 0.0), 0.080, tear * 0.8, cloth.dim(0.75));
    std::mem::take(s)
}

// ---- arms and legs, hung from nought -------------------------------------------------------

pub(super) const WRIST: Vec3 = v(0.0, -0.575, -0.130);

/// Four fingers and a thumb about `at`, each so long, spread or shut.
fn hand(s: &mut Shape, at: Vec3, long: f32, skin: Stain, shut: bool, claw: Stain) {
    let mut c = Clay::new(0.012, 0.0012);
    let way = v(0.0, -0.90, -0.42).normalize();
    c.egg(at + way * 0.035, v(0.034, 0.045, 0.018), ex(-0.45), skin).bone(at - way * 0.05, at, 0.020, 0.022, skin);
    let mut tips = Vec::new();
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.017;
        let a = at + way * 0.068 + v(x, 0.0, 0.0);
        let (b, e) = if shut {
            (a + v(0.0, -0.012, -0.030), a + v(0.0, 0.026, -0.036))
        } else {
            (a + way * long * 0.45 + v(x * 0.9, 0.0, -long * 0.10), a + way * long * 0.80 + v(x * 1.3, 0.0, -long * 0.42))
        };
        c.bone(a, b, 0.0098, 0.0082, skin).ball(b, Vec3::splat(0.0100), skin).bone(b, e, 0.0080, 0.0055, skin);
        tips.push((b, e));
    }
    c.bone(at + v(0.026, -0.01, -0.010), at + v(0.044, -0.045, -0.040), 0.011, 0.008, skin);
    c.fire(0.0095, s);
    if !shut && long > 0.075 {
        for (b, e) in tips {
            let way = (e - b).normalize();
            s.tube(&[(e - way * 0.01, 0.0056), (e + way * long * 0.35 + v(0.0, -0.008, 0.0), 0.0008)], 4, claw);
        }
    }
}

fn bone_forearm(bone: Stain) -> Shape {
    let s = &mut Shape::default();
    let elbow = v(0.0, -0.31, 0.055);
    s.tube(&[(v(0.0, 0.0, 0.0), 0.026), (v(0.0, -0.05, 0.008), 0.0155), (v(0.0, -0.25, 0.045), 0.0135), (elbow, 0.024)], 6, bone);
    for x in [-1.0f32, 1.0] {
        s.tube(&[(elbow + v(x * 0.010, 0.0, 0.0), 0.0125), (elbow.lerp(WRIST, 0.5) + v(x * 0.016, 0.0, 0.0), 0.0085), (WRIST + v(x * 0.010, 0.0, 0.0), 0.0115)], 5, bone);
    }
    s.tube(&[(WRIST + v(0.0, 0.018, 0.011), 0.014), (WRIST, 0.022), (WRIST - Vec3::Y * 0.009, 0.016)], 7, bone);
    std::mem::take(s)
}

fn bone_arm(bone: Stain, long: f32) -> Shape {
    let s = &mut bone_forearm(bone);
    let way = v(0.0, -0.86, -0.50).normalize();
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.015;
        let a = WRIST + way * 0.012 + v(x, 0.0, 0.0);
        let b = a + way * 0.066 + v(x * 0.5, 0.0, 0.0);
        let e = b + way * long * 0.5 + v(x * 0.4, 0.0, -0.022);
        s.tube(&[(a, 0.0068), (b, 0.0080), (b.lerp(e, 0.5), 0.0058), (e, 0.0066), (e + v(0.0, -long * 0.32, -0.012), 0.0014)], 4, bone);
    }
    std::mem::take(s)
}

/// An arm of flesh, or of cloth to the wrist.
fn arm(skin: Stain, sleeve: Option<Stain>, thick: f32, fingers: f32, shut: bool) -> Shape {
    let mut limb = arm_to_wrist(skin, sleeve, thick);
    hand(&mut limb, WRIST, fingers, skin, shut, BONE.dim(0.55));
    limb
}

fn arm_to_wrist(skin: Stain, sleeve: Option<Stain>, thick: f32) -> Shape {
    let s = &mut Shape::default();
    let elbow = v(0.0, -0.31, 0.055);
    let mut c = Clay::new(0.022, 0.0022);
    let up = sleeve.unwrap_or(skin);
    c.ball(v(0.0, -0.01, 0.0), v(0.056, 0.064, 0.056) * thick, up).bone(v(0.0, -0.05, 0.004), elbow, 0.040 * thick, 0.031 * thick, up).ball(elbow, Vec3::splat(0.034 * thick), up);
    if sleeve.is_none() {
        c.ball(v(0.0, -0.15, -0.012), v(0.036, 0.070, 0.036) * thick, up);
    }
    c.bone(elbow, WRIST + v(0.0, 0.02, 0.005), 0.034 * thick, if sleeve.is_some() { 0.036 } else { 0.0205 * thick }, up);
    c.fire(0.0135, s);
    if let Some(cloth) = sleeve {
        let ring = |r: f32| (0..=5).map(|i| { let a = i as f32 / 5.0 * TAU; WRIST + v(a.cos() * r, 0.035 + a.sin() * r * 0.4, a.sin() * r) }).collect::<Vec<_>>();
        s.rag(&ring(0.036), v(0.0, -0.075, -0.012), 0.6, cloth.dim(0.8));
    }
    std::mem::take(s)
}

/// A long hanging sleeve, and too many joints of finger under it.
fn wide_sleeve(cloth: Stain, skin: Stain, fingers: f32) -> Shape {
    let s = &mut Shape::default();
    let elbow = v(0.0, -0.33, 0.045);
    let mut c = Clay::new(0.020, 0.003);
    c.bone(Vec3::ZERO, elbow, 0.060, 0.056, cloth).bone(elbow, WRIST, 0.056, 0.066, cloth);
    c.soft(0.01).bone(WRIST + v(0.0, 0.05, 0.02), WRIST + v(0.0, -0.10, -0.04), 0.030, 0.062, VOID).cut();
    c.fire(0.0145, s);
    s.rag(&[WRIST + v(-0.055, 0.02, 0.0), WRIST + v(0.0, 0.03, 0.060), WRIST + v(0.055, 0.02, 0.0)], v(0.0, -0.34, 0.03), 0.6, cloth.dim(0.8));
    s.rag(&[elbow + v(-0.05, 0.0, 0.03), elbow + v(0.05, 0.0, 0.03)], v(0.0, -0.36, 0.05), 0.6, cloth.dim(0.65));
    hand(s, WRIST + v(0.0, -0.01, -0.01), fingers, skin, false, BONE.dim(0.5));
    std::mem::take(s)
}

fn plate_arm(metal: Stain) -> Shape {
    let mut arm=plate_sleeve(metal);
    hand(&mut arm, WRIST + v(0.0, 0.004, 0.0), 0.05, IRON, true, IRON);
    arm
}

fn plate_sleeve(metal: Stain) -> Shape {
    let s = &mut Shape::default();
    let elbow = v(0.0, -0.31, 0.050);
    let mut c = Clay::new(0.007, 0.0026);
    c.bone(Vec3::ZERO, elbow, 0.048, 0.044, IRON.dim(0.6)).bone(elbow, WRIST, 0.045, 0.036, metal);
    // Lames over the shoulder, each under the last.
    for i in 0..3 {
        let k = i as f32;
        c.egg(v(0.0, 0.040 - k * 0.045, 0.0), v(0.090 - k * 0.010, 0.050, 0.090 - k * 0.008), Quat::IDENTITY, metal.dim(1.0 - k * 0.12));
    }
    c.ball(elbow + v(0.0, 0.0, 0.012), v(0.052, 0.046, 0.050), metal).bone(elbow + v(0.0, 0.0, 0.03), elbow + v(0.0, 0.01, 0.085), 0.018, 0.006, metal);
    c.turned(WRIST + v(0.0, 0.055, 0.022), ex(-0.45), &[(-0.03, 0.040), (0.05, 0.056)], 1.0, metal);
    c.fire(0.0125, s);
    std::mem::take(s)
}

fn bone_leg(bone: Stain) -> Shape {
    let s = &mut Shape::default();
    let knee = v(0.0, -0.42, -0.045);
    s.tube(&[(v(0.0, 0.01, 0.0), 0.030), (v(0.0, -0.06, -0.008), 0.0185), (v(0.0, -0.34, -0.038), 0.0165), (knee, 0.030)], 6, bone);
    s.tube(&[(knee + v(0.0, 0.0, -0.022), 0.017), (knee + v(0.0, -0.02, -0.024), 0.012)], 6, bone);
    s.tube(&[(knee, 0.026), (v(0.0, -0.50, -0.030), 0.0145), (v(0.0, -0.78, 0.015), 0.0120), (v(0.0, -0.835, 0.018), 0.021)], 6, bone);
    s.tube(&[(knee + v(0.018, -0.02, 0.012), 0.008), (v(0.016, -0.80, 0.022), 0.007)], 4, bone);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.017;
        s.tube(&[(v(x * 0.5, -0.845, 0.0), 0.011), (v(x, -0.866, -0.070), 0.0078), (v(x * 1.2, -0.872, -0.125), 0.0062)], 4, bone);
    }
    s.tube(&[(v(0.0, -0.845, 0.02), 0.017), (v(0.0, -0.862, 0.048), 0.014)], 5, bone);
    std::mem::take(s)
}

fn leg(skin: Stain, cloth: Option<Stain>, thick: f32) -> Shape {
    let s = &mut Shape::default();
    let knee = v(0.0, -0.42, -0.040);
    let up = cloth.unwrap_or(skin);
    let mut c = Clay::new(0.024, 0.0024);
    c.bone(v(0.0, 0.02, 0.0), knee, 0.068 * thick, 0.040 * thick, up).ball(knee, Vec3::splat(0.042 * thick), up).bone(knee, v(0.0, -0.80, 0.018), 0.037 * thick, 0.025 * thick, up);
    if cloth.is_none() {
        c.ball(v(0.0, -0.54, 0.018), v(0.034, 0.085, 0.036) * thick, up);
    }
    let foot = if cloth.is_some() { LEATHER } else { skin };
    c.bone(v(0.0, -0.835, 0.028), v(0.0, -0.850, -0.105), 0.033, 0.026, foot);
    c.fire(0.0145, s);
    if cloth.is_some() {
        // Boots with rags wound over them.
        for i in 0..3 {
            let y = -0.66 - i as f32 * 0.055;
            s.tube(&[(v(0.0, y, 0.004 + i as f32 * 0.004), 0.040 * thick), (v(0.0, y - 0.03, 0.008 + i as f32 * 0.004), 0.041 * thick)], 7, LEATHER.dim(if i == 1 { 0.7 } else { 1.0 }));
        }
    }
    std::mem::take(s)
}

fn plate_leg(metal: Stain) -> Shape {
    let s = &mut Shape::default();
    let knee = v(0.0, -0.42, -0.035);
    let mut c = Clay::new(0.008, 0.0028);
    c.bone(v(0.0, 0.0, 0.0), knee, 0.074, 0.056, IRON.dim(0.6)).egg(v(0.0, -0.18, -0.022), v(0.074, 0.165, 0.066), ex(0.08), metal);
    c.ball(knee + v(0.0, 0.0, -0.014), v(0.058, 0.056, 0.056), metal).bone(knee + v(0.0, 0.0, -0.05), knee + v(0.0, 0.02, -0.085), 0.018, 0.006, metal);
    c.bone(knee, v(0.0, -0.80, 0.012), 0.054, 0.043, metal);
    c.bone(v(0.0, -0.835, 0.030), v(0.0, -0.848, -0.080), 0.046, 0.038, metal).bone(v(0.0, -0.848, -0.080), v(0.0, -0.858, -0.150), 0.036, 0.012, metal);
    c.fire(0.0145, s);
    std::mem::take(s)
}

// ---- putting them together -----------------------------------------------------------------

/// Puts something in a fist: turned down a little, as a tired arm would hold it.
fn give(arm: &mut Shape, thing: &Shape, tip: f32) {
    arm.join(&thing.carried(), Transform::from_translation(WRIST + v(0.0, -0.075, -0.045)).with_rotation(ex(tip)));
}

struct Man {
    trunk: Shape,
    head: Shape,
    arms: [Shape; 2],
    legs: [Shape; 2],
    /// Half across the shoulders, how high they are, and how far forward they hang.
    wide: f32,
    high: f32,
    lean: f32,
}

impl Man {
    fn new(trunk: Shape, head: Shape, arm: Shape, leg: Shape) -> Self {
        Self { trunk, head, arms: [arm.moved(Transform::from_scale(v(-1.0, 1.0, 1.0))), arm], legs: [leg.moved(Transform::from_scale(v(-1.0, 1.0, 1.0))), leg], wide: 0.205, high: 1.395, lean: 0.0 }
    }
    fn lean(mut self, lean: f32) -> Self {
        self.lean = lean;
        self
    }
    fn wide(mut self, wide: f32) -> Self {
        self.wide = wide;
        self
    }
    fn arm(mut self, w: Weapon) -> Self {
        give(&mut self.arms[1], &steel::weapon(w), -0.35);
        self
    }
    fn shield(self) -> Self {
        self.shield_like(&steel::shield())
    }
    fn shield_like(mut self, shield: &Shape) -> Self {
        let turn = Quat::from_rotation_y(0.35) * ex(0.35);
        self.arms[0].join(&shield.clone().carried(), Transform::from_translation(WRIST + v(-0.02, 0.05, -0.075)).with_rotation(turn));
        self
    }
    fn parts(self) -> [Limb; 6] {
        let z = -self.lean;
        let [l, r] = self.arms;
        let [a, b] = self.legs;
        [
            limb(Vec3::ZERO, self.trunk), limb(v(0.0, 1.530, -0.012 + z * 1.12), self.head), limb(v(-self.wide, self.high, 0.005 + z), l), limb(v(self.wide, self.high, 0.005 + z), r),
            limb(v(-0.095, 0.875, 0.0), a), limb(v(0.095, 0.875, 0.0), b),
        ]
    }
}

struct Robed {
    trunk: Shape,
    head: Shape,
    arms: [Shape; 2],
}

impl Robed {
    fn new(trunk: Shape, head: Shape, arm: Shape) -> Self {
        Self { trunk, head, arms: [arm.moved(Transform::from_scale(v(-1.0, 1.0, 1.0))), arm] }
    }
    fn parts(self) -> [Limb; 6] {
        let [l, r] = self.arms;
        [limb(Vec3::ZERO, self.trunk), limb(v(0.0, 1.725, -0.055), self.head), limb(v(-0.205, 1.555, -0.02), l), limb(v(0.205, 1.555, -0.02), r), Limb::default(), Limb::default()]
    }
}

/// A shape with more put on it.
fn with(mut s: Shape, f: impl FnOnce(&mut Shape)) -> Shape {
    f(&mut s);
    s
}
fn over(mut a: Shape, b: &Shape) -> Shape {
    a.join(b, Transform::IDENTITY);
    a
}
fn sized(s: &Shape, k: f32, at: Vec3) -> Shape {
    s.moved(Transform::from_translation(at).with_scale(Vec3::splat(k)))
}
/// Two small lights far back in the dark of a face.
fn stare(s: &mut Shape, y: f32, z: f32, apart: f32, size: f32, hex: u32) {
    for x in [-1.0f32, 1.0] {
        s.ember(v(x * apart, y, z), size, hex);
    }
}
/// A bell, mouth down, from the top of it at nought.
pub fn bell(tall: f32, metal: Stain) -> Shape {
    let s = &mut Shape::default();
    let k = tall;
    let mut c = Clay::new(0.008 * k * 3.0, 0.0024);
    c.lathe(v(0.0, -k, 0.0), &[(0.0, k * 0.52), (k * 0.10, k * 0.44), (k * 0.45, k * 0.33), (k * 0.80, k * 0.27), (k * 0.96, k * 0.14), (k, k * 0.03)], 1.0, metal);
    c.lathe(v(0.0, -k * 1.1, 0.0), &[(0.0, k * 0.50), (k * 0.20, k * 0.38), (k * 0.80, k * 0.20)], 1.0, VOID).cut();
    c.soft(0.002);
    for y in [0.18f32, 0.72] {
        c.lathe(v(0.0, -k + k * y, 0.0), &[(-0.004 * k * 4.0, k * (0.44 - y * 0.18)), (0.004 * k * 4.0, k * (0.44 - y * 0.18))], 1.0, metal.dim(1.3));
    }
    c.slab(v(k * 0.10, -k * 0.72, -k * 0.40), v(k * 0.012, k * 0.24, k * 0.2), 0.001, zed(0.35), VOID).cut();
    c.fire(k * 0.040, s);
    std::mem::take(s)
}
pub fn candle(s: &mut Shape, at: Vec3, tall: f32, lit: bool) {
    s.tube(&[(at, 0.017), (at + Vec3::Y * tall * 0.5, 0.013), (at + Vec3::Y * tall, 0.012)], 6, WAX);
    s.tube(&[(at + v(0.012, tall * 0.8, 0.004), 0.004), (at + v(0.017, tall * 0.2, 0.006), 0.006)], 4, WAX.dim(1.1));
    if lit {
        s.flame(at + Vec3::Y * tall, 0.050);
    }
}
/// Cracks with something hot behind them.
fn cracks(s: &mut Shape, at: Vec3, r: Vec3, many: i32, thick: f32) {
    for i in 0..many {
        let a = i as f32 * 2.399;
        let y = ((i as f32 + 0.5) / many as f32) * 2.0 - 1.0;
        let mut p = v(a.cos() * (1.0 - y * y).sqrt(), y, a.sin() * (1.0 - y * y).sqrt());
        for k in 0..4 {
            let q = (p + v((i as f32 * 3.1 + k as f32).sin(), (i as f32 * 1.7 + k as f32 * 2.0).cos(), (i as f32 + k as f32 * 1.3).sin()) * 0.17).normalize();
            let (g, h) = (at + p * r, at + q * r);
            let n = (g - at).cross(h - g).normalize_or(Vec3::Y) * thick * (1.0 - k as f32 * 0.2);
            for size in [n, -n] {
                s.ember((g + h) * 0.5 + size * 0.3, thick * (1.1 - k as f32 * 0.2), if (i + k) % 3 == 0 { HOT } else { DULL });
            }
            p = q;
        }
    }
}

// ---- those on other than two legs ----------------------------------------------------------

struct Hide {
    skin: Stain,
    bone: Stain,
    ribs: bool,
    head: Shape,
}

/// Starved, on four legs, drawn 1.1 m tall.
fn beast(h: Hide, more: impl FnOnce(&mut Shape)) -> [Limb; 6] {
    let mut t = Shape::default();
    let mut c = Clay::new(0.045, 0.004);
    c.egg(v(0.0, 0.76, -0.24), v(0.130, 0.175, 0.225), ex(0.15), h.skin).ball(v(0.0, 0.79, 0.12), v(0.075, 0.080, 0.22), h.skin).egg(v(0.0, 0.76, 0.37), v(0.105, 0.120, 0.130), ex(-0.3), h.skin);
    c.bone(v(0.0, 0.86, -0.36), v(0.0, 0.93, -0.52), 0.085, 0.062, h.skin);
    c.soft(0.012);
    for i in 0..13 {
        let z = -0.44 + i as f32 * 0.075;
        let y = 0.935 - (z * 1.6).powi(2) * 0.05 - if z > 0.25 { (z - 0.25) * 0.25 } else { 0.0 };
        c.bone(v(0.0, y - 0.03, z), v(0.0, y + 0.022, z + 0.022), 0.017, 0.007, h.bone);
    }
    for i in 0..6 {
        let z = -0.35 + i as f32 * 0.066;
        for x in [-1.0f32, 1.0] {
            c.bone(v(x * 0.095, 0.86, z), v(x * 0.128, 0.72, z - 0.012), 0.0125, 0.0125, h.skin).bone(v(x * 0.128, 0.72, z - 0.012), v(x * 0.050, 0.605, z - 0.03), 0.012, 0.009, h.skin);
        }
    }
    if h.ribs {
        c.soft(0.01).ball(v(0.10, 0.68, -0.10), v(0.070, 0.075, 0.10), GORE.dim(0.5)).cut();
    }
    for x in [-1.0f32, 1.0] {
        c.soft(0.03).ball(v(x * 0.105, 0.74, -0.32), v(0.050, 0.110, 0.070), h.skin).ball(v(x * 0.095, 0.74, 0.38), v(0.052, 0.115, 0.080), h.skin);
    }
    c.fire(0.0165, &mut t);
    t.tube(&[(v(0.0, 0.80, 0.47), 0.026), (v(0.0, 0.72, 0.60), 0.016), (v(0.02, 0.58, 0.68), 0.011), (v(0.0, 0.46, 0.70), 0.003)], 5, h.skin);
    more(&mut t);
    let fore = |back: bool| {
        let mut s = Shape::default();
        let mut c = Clay::new(0.016, 0.003);
        let (knee, heel) = if back { (v(0.0, -0.24, -0.075), v(0.0, -0.44, 0.085)) } else { (v(0.0, -0.28, 0.030), v(0.0, -0.50, -0.010)) };
        c.bone(v(0.0, 0.04, 0.0), knee, if back { 0.058 } else { 0.044 }, 0.027, h.skin).bone(knee, heel, 0.027, 0.018, h.skin).bone(heel, v(0.0, -0.615, -0.005), 0.018, 0.019, h.skin).ball(v(0.0, -0.628, -0.030), v(0.034, 0.020, 0.046), h.skin);
        c.fire(0.0135, &mut s);
        for i in 0..4 {
            let x = (i as f32 - 1.5) * 0.017;
            s.tube(&[(v(x, -0.628, -0.062), 0.0085), (v(x * 1.2, -0.632, -0.092), 0.0065), (v(x * 1.3, -0.648, -0.120), 0.001)], 4, h.bone.dim(0.6));
        }
        s
    };
    [limb(Vec3::ZERO, t), limb(v(0.0, 0.92, -0.53), h.head), limb(v(-0.115, 0.65, -0.33), fore(false)), limb(v(0.115, 0.65, -0.33), fore(false)), limb(v(-0.105, 0.65, 0.39), fore(true)), limb(v(0.105, 0.65, 0.39), fore(true))]
}

/// The skull of a dog, with as much skin left on it as there is.
fn hound(skin: Stain, bone: Stain, long: f32, tied: bool) -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.018, 0.0022);
    c.ball(v(0.0, 0.030, -0.030), v(0.072, 0.066, 0.085), skin).bone(v(0.0, 0.0, 0.05), v(0.0, 0.02, -0.03), 0.060, 0.060, skin);
    c.bone(v(0.0, 0.030, -0.09), v(0.0, 0.006, -0.13 - long), 0.045, 0.026, bone).bone(v(-0.05, 0.052, -0.075), v(0.05, 0.052, -0.075), 0.016, 0.016, bone);
    c.soft(0.006);
    for x in [-1.0f32, 1.0] {
        c.egg(v(x * 0.045, 0.036, -0.104), v(0.018, 0.013, 0.022), zed(x * 0.5), VOID).cut();
        c.ball(v(x * 0.010, 0.014, -0.150 - long), v(0.007, 0.009, 0.014), VOID).cut();
    }
    c.fire(0.0095, s);
    let drop = if tied { 0.030 } else { 0.062 };
    let mut j = Clay::new(0.012, 0.0018);
    for x in [-1.0f32, 1.0] {
        j.bone(v(x * 0.050, 0.004, -0.04), v(x * 0.013, -drop, -0.115 - long), 0.017, 0.011, bone);
    }
    j.fire(0.0100, s);
    for i in 0..7 {
        let z = -0.075 - long * (i as f32 / 6.0) - i as f32 * 0.006;
        let w = 0.036 - i as f32 * 0.0036;
        let big = if i == 5 { 0.034 } else { 0.019 };
        for x in [-1.0f32, 1.0] {
            s.tube(&[(v(x * w, -0.006, z), 0.0052), (v(x * w, -0.006 - big, z - 0.004), 0.0006)], 4, BONE.dim(1.05));
            s.tube(&[(v(x * w * 0.8, -drop * (0.35 + i as f32 * 0.11), z + 0.004), 0.0046), (v(x * w * 0.85, -drop * (0.35 + i as f32 * 0.11) + 0.018, z), 0.0006)], 4, BONE);
        }
    }
    for x in [-1.0f32, 1.0] {
        s.rag(&[v(x * 0.040, 0.082, -0.020), v(x * 0.066, 0.060, 0.012)], v(x * 0.030, 0.055, 0.065), 0.4, skin.dim(0.8));
    }
    if tied {
        for i in 0..3 {
            let z = -0.120 - i as f32 * long * 0.34;
            let ring: Vec<_> = (0..=8).map(|k| { let a = k as f32 / 8.0 * TAU; (v(a.cos() * (0.050 - i as f32 * 0.007), -0.010 + a.sin() * 0.044, z), 0.0065) }).collect();
            s.tube(&ring, 4, if i == 1 { LEATHER } else { IRON });
        }
    }
    std::mem::take(s)
}

/// Wings of rotted stuff on something that used to be able to scream. Drawn 1.6 m up.
fn moth(skin: Stain, wing: Stain, nurse: bool) -> [Limb; 6] {
    let mut t = Shape::default();
    let mut c = Clay::new(0.030, 0.005);
    c.ball(v(0.0, 1.31, 0.0), v(0.090, 0.110, 0.085), skin).egg(v(0.0, 1.10, 0.055), v(0.070, 0.190, 0.070), ex(-0.25), skin).bone(v(0.0, 0.96, 0.09), v(0.0, 0.78, 0.02), 0.045, 0.012, skin);
    for i in 0..5 {
        c.soft(0.008).lathe(v(0.0, 1.18 - i as f32 * 0.062, 0.045 + i as f32 * 0.010), &[(0.0, 0.073 - i as f32 * 0.005), (0.014, 0.078 - i as f32 * 0.005)], 1.0, skin.dim(0.7));
    }
    c.fire(0.0145, &mut t);
    for i in 0..6 {
        let x = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let y = 1.30 - (i / 2) as f32 * 0.09;
        t.bow(v(x * 0.05, y, -0.05), v(x * 0.20, y - 0.02, -0.16), v(x * 0.09, y - 0.26, -0.20), 0.010, 0.003, skin.dim(0.6));
    }
    t.skirt(v(0.0, 1.42, 0.0), 0.085, 0.080, v(0.0, -0.17, 0.0), 0.05, 0.6, SHROUD.dim(1.1));
    if nurse {
        t.skirt(v(0.0, 1.10, 0.04), 0.095, 0.090, v(0.0, -0.80, 0.05), 0.13, 0.6, LINEN.dim(0.75));
        t.rag(&[v(-0.07, 1.30, -0.085), v(0.07, 1.30, -0.085)], v(0.0, -0.42, -0.07), 0.5, DRIED);
    }
    let mut h = sized(&skull(BONE, Mouth::Open(0.035)), 0.82, v(0.0, -0.03, 0.0));
    for x in [-1.0f32, 1.0] {
        h.bow(v(x * 0.02, 0.14, -0.05), v(x * 0.07, 0.30, -0.12), v(x * 0.17, 0.27, -0.10), 0.006, 0.0015, skin.dim(0.7));
    }
    if nurse {
        // A veil, and it is never lifted.
        h.rag(&[v(-0.09, 0.17, 0.0), v(-0.06, 0.185, -0.095), v(0.06, 0.185, -0.095), v(0.09, 0.17, 0.0)], v(0.0, -0.36, -0.015), 0.5, LINEN.dim(0.8));
        h.rag(&[v(0.10, 0.20, -0.03), v(0.07, 0.20, 0.09), v(-0.07, 0.20, 0.09), v(-0.10, 0.20, -0.03)], v(0.0, -0.46, 0.06), 0.5, LINEN.dim(0.6));
    }
    if !nurse {
        for x in [-1.0f32,1.0] {
            for i in 0..13 {
                let f = i as f32/12.0;
                let root = v(x*(0.024+0.144*f),0.144+0.142*f,-0.079);
                h.tube(&[(root,0.007),(root+v(x*0.063,0.009,-0.016),0.001)],4,ROPE.dim(1.7));
                h.tube(&[(root,0.006),(root+v(-x*0.006,0.064,-0.011),0.001)],4,ROPE.dim(1.4));
                t.tube(&[(v(0.0,1.32,0.0),0.031),(v(x*(0.32-0.17*f),1.403-0.217*f,-0.093),0.001)],5,BONE.dim(1.3-f*0.7));
            }
            h.tube(&[(v(0.022*x,0.14,-0.079),0.007),(v(0.17*x,0.287,-0.079),0.003)],5,ROPE);
        }
    }
    let pane = |m: f32| {
        if !nurse { return mourning_wing(m); }
        let mut s = Shape::default();
        // Three fingers of bone, and skin between them.
        let ends = [v(m * 0.72, 0.30, 0.02), v(m * 0.80, 0.02, 0.06), v(m * 0.56, -0.34, 0.10)];
        for e in ends {
            s.tube(&[(Vec3::ZERO, 0.014), (e * 0.55 + v(0.0, 0.05, 0.0), 0.009), (e, 0.002)], 4, BONE.dim(0.6));
        }
        for w in [(ends[0], ends[1]), (ends[1], ends[2])] {
            let top: Vec<_> = (0..=5).map(|i| (w.0 * 0.55 + v(0.0, 0.05, 0.0)).lerp(w.0, i as f32 / 5.0) * (i as f32 / 5.0).max(0.12)).collect();
            let fall = (w.1 - w.0) * 0.92;
            s.rag(&top, fall, 0.35, wing);
        }
        s.rag(&[v(m * 0.03, 0.0, 0.0), v(m * 0.24, -0.12, 0.04), v(m * 0.46, -0.27, 0.09)], v(m * 0.03, -0.34, 0.05), 0.6, wing.dim(0.8));
        s
    };
    [limb(Vec3::ZERO, t), limb(v(0.0, 1.43, -0.035), h), limb(v(-0.05, 1.36, 0.035), pane(-1.0)), limb(v(0.05, 1.36, 0.035), pane(1.0)), Limb::default(), Limb::default()]
}

/// Broad and low, on too many legs, drawn 1.4 m across. `shell` is what it lives under.
// Pleats share their edge with the braid so that the trim follows every fold.
fn folds(s: &mut Shape, at: Vec3, neck: Vec3, hem: Vec3, dye: Stain, trim: Stain) {
    let mut top = Vec::new();
    let mut foot = Vec::new();
    for i in 0..=48 {
        let a = TAU * i as f32 / 48.0;
        let d = v(a.sin(), 0.0, -a.cos());
        let pleat = (12.0 * a).cos();
        let point = (4.0 * a).cos().abs();
        top.push(at + d * neck);
        foot.push(at + d * hem * (1.0 + 0.052 * pleat)
            - Vec3::Y * (hem.y + neck.y * (point + 0.2 * pleat)));
    }
    s.sheet(&top, &foot, dye);
    s.tube(&foot.iter().map(|&p| (p, 0.006)).collect::<Vec<_>>(), 4, trim);
}

fn mourning_wing(side: f32) -> Shape {
    let mut s = Shape::default();
    let ochre = Stain(0xab_65_31, 0.23);
    let ivory = Stain(0xd2_b2_80, 0.24);
    let silk = Stain(0x47_27_24, 0.38);
    let p = |x: f32, y: f32| v(side * x, y, 0.11 * x - 0.09 * y);
    let mut ridge = Vec::new();
    let mut torn = Vec::new();
    for i in 0..=64 {
        let t = i as f32 / 64.0;
        let x = 0.013 + 0.795 * t;
        let y = 0.49 * x - 1.53 * (x - 0.59).max(0.0);
        let drop = 0.13 + 0.51 * (PI * t).sin() + 0.043 * (t * 33.0).sin()
            + 0.055 * (t * 123.0).cos() + if i % 5 == 1 { 0.08 } else { 0.0 };
        ridge.push(p(x, y));
        torn.push(p(x, -drop));
    }
    s.sheet(&ridge, &torn, silk);
    for i in [9, 19, 34, 46, 59] {
        let end = torn[i];
        let elbow = p(end.x.abs() * 0.78, -0.125 - 0.075 * (i as f32).sin());
        let fork = elbow.lerp(end, 0.48) + v(0.034*side, 0.0, -0.004);
        s.tube(&[(p(0.10, -0.04), 0.009), (elbow, 0.008), (fork,0.005),(end, 0.001)], 4, ochre.dim(0.86));
        for j in [i-5,i+4] {
            s.tube(&[(fork, 0.005), (torn[j], 0.001)], 3, ochre.dim(0.77));
        }
    }
    for j in 0..2 {
        let a = p(0.03, -0.012);
        let b = p(0.59, 0.29 - j as f32 * 0.27);
        let c = p(0.84, -0.035 - j as f32 * 0.29);
        s.tube(&[(a, 0.022), (b, 0.016), (c, 0.002)], 6, BONE.dim(1.28));
        s.tube(&[(b, 0.020), (b.lerp(c, 0.12), 0.017)], 6, ivory);
    }
    // A funeral cross inside the pale diamond on each wing.
    let mark = |x, y| p(x, y) - Vec3::Z * 0.012;
    for sign in [-1.0, 1.0] {
        let line: Vec<_> = (0..=24).map(|i| {
            let t = i as f32 / 12.0 - 1.0;
            (mark(0.445 + t * 0.224, 0.055 + t * 0.041 + sign * (1.0 - t.abs()) * 0.156), if i % 3 == 0 { 0.024 } else { 0.011 })
        }).collect();
        s.tube(&line, 4, ivory);
        for i in (2..23).step_by(2) {
            let a = line[i].0;
            s.tube(&[(a, 0.009), (a + v(side * 0.009, sign * 0.043, 0.0), 0.001)], 4, ivory);
        }
    }
    s.tube(&[(mark(0.445,-0.032),0.003),(mark(0.445,0.077),0.008),(mark(0.445,0.14),0.002)],4,ivory);
    s.tube(&[(mark(0.393,0.077),0.003),(mark(0.497,0.077),0.005)],4,ivory);
    s
}

// A fitted coat opens into two panels at the knees. Its folds start at the belt.
fn skirt_panels(s: &mut Shape, cloth: Stain, drop: f32) {
    for side in [-1.0f32, 1.] {
        let panel = |u: f32, t: f32| {
            let k = 1. - t;
            let a = side * (0.025 + u * (PI - 0.025) + 0.27 * k * k * (1. - u));
            let flute = (9. * a + side * k).sin() * 0.011 * k;
            let hem = drop + 0.13 * u + 0.024 * (a * 5.).sin() + 0.032 * side;
            v(a.sin() * (0.164 + 0.072 * k + flute), 0.986 - k * hem, -a.cos() * (0.149 + 0.043 * k + flute) + 0.026 * u * k)
        };
        s.patch(26, 7, |u, t| {
            let f = if side < 0. { 1. - u } else { u };
            (panel(f, t), cloth.dim(1.29 + 0.16 * (f * 24.).cos()))
        });
        for u in [0., 0.39] {
            let seam: Vec<_> = (0..=10).map(|i| (panel(u, i as f32 / 10.), if u == 0. { 0.007 } else { 0.003 })).collect();
            s.tube(&seam, 5, LEATHER);
        }
        let hem: Vec<_> = (0..=26).map(|i| (panel(i as f32 / 26., 0.), 0.005)).collect();
        s.tube(&hem, 4, LEATHER);
    }
}

fn road_gear(trunk: &mut Shape, cloth: Stain, mark: Stain) {
    let hide = Stain(0x53_34_24, 0.29);
    let brass = Stain(0xb2_85_50, 0.21);
    skirt_panels(trunk, cloth, 0.375);
    // Broad folds stack at the collarbone and drop over the left shoulder.
    trunk.patch(48, 15, |u, t| {
        let a = TAU * u;
        let k = 1. - t;
        let fold = (k * 16. + a.sin() * 1.9).sin();
        let r = 0.087 + k * 0.095 + 0.012 * fold;
        (
            v(
                a.sin() * r * 1.38,
                1.534 - k * (0.162 + 0.049 * a.cos() - 0.064 * a.sin()) + 0.009 * (2. * a).sin(),
                -r * a.cos() - 0.016,
            ),
            mark.dim(0.68 + 0.19 * fold + 0.13 * t),
        )
    });
    let ribbon = |d: f32, t: f32| {
        let p = v(-0.119 - d * 0.491, 1.45 + 0.058 * (7. * d).sin() - d * 0.172, 0.065 + d * 0.26);
        p + v(0.057 * t, -(1. - t) * (0.122 + 0.018 * (22. * d).sin() + 0.018 * (t * 7.).cos()), 0.028 * (d * 8. + t * 4.).sin())
    };
    for back in [false, true] {
        trunk.patch(28, 7, |u, t| {
            let d = if back { u } else { 1. - u };
            (ribbon(d, t), mark.dim(if back { 0.54 } else { 0.76 + 0.14 * (t * 10. + d * 7.).sin() }))
        });
    }
    let trim: Vec<_> = (0..=28).map(|i| (ribbon(i as f32 / 28., 0.09), 0.0027)).collect();
    trunk.tube(&trim, 4, brass);
    // Flat leather baldric with a stitched edge. The ends disappear under the belt and cowl.
    let strap = |t: f32, u: f32| {
        let x = -0.147 + t * 0.294 + u * 0.022;
        v(x, 0.97 + 0.44 * t - u * 0.016, -0.155 - 0.028 * (t * PI).sin() + 0.041 * (2. * t - 1.).powi(2))
    };
    trunk.patch(4, 16, |u, t| (strap(t, u * 2. - 1.), hide.dim(1.08)));
    for side in [-1., 1.] {
        let edge: Vec<_> = (0..=16).map(|j| (strap(j as f32 / 16., side), 0.004)).collect();
        trunk.tube(&edge, 4, hide);
        for i in 0..15 {
            let t = i as f32 / 16.;
            trunk.tube(&[(strap(t, side * 0.78), 0.0016), (strap(t + 0.026, side * 0.78), 0.0016)], 3, brass);
        }
    }
    trunk.patch(40, 3, |u, t| {
        let a = u * TAU;
        (v(0.179 * a.sin(), 0.943 + t * 0.066 - 0.023 * a.sin(), -0.16 * a.cos()), hide)
    });
    let mut kit = Clay::new(0.006, 0.001);
    for i in 0..2 {
        let x = 0.092 + i as f32 * 0.073;
        let z = -0.158 + 0.048 * i as f32;
        kit.slab(v(x, 0.914, z), v(0.038, 0.061, 0.031), 0.009, Quat::IDENTITY, hide);
        kit.slab(v(x, 0.944, z - 0.028), v(0.041, 0.026, 0.009), 0.006, Quat::IDENTITY, hide.dim(1.32));
        trunk.rivet(v(x, 0.935, z - 0.036), brass);
    }
    kit.fire(0.011, trunk);
    let buckle = [(-0.037, -0.024), (0.037, -0.024), (0.037, 0.024), (-0.037, 0.024), (-0.037, -0.024)];
    trunk.tube(&buckle.map(|(x, y)| (v(x, 0.976 + y, -0.163), 0.006)), 6, brass);
    trunk.tube(&[(v(-0.036, 0.976, -0.164), 0.005), (v(0.012, 0.976, -0.167), 0.004)], 6, brass);
    // Pinch the cowl under a brooch.
    let pin = v(0.139, 1.417, -0.166);
    trunk.tube(&[(pin + Vec3::Z * 0.077, 0.031), (pin, 0.039), (pin - Vec3::Z * 0.012, 0.029)], 10, brass);
    trunk.tube(&[(pin, 0.027), (pin - Vec3::Z * 0.017, 0.022)], 8, IRON);
    trunk.rivet(pin - Vec3::Z * 0.016, brass);
}

fn riding_boot(s: &mut Shape, hide: Stain, side: f32) {
    // A flared cuff, calf and narrow ankle above a sole with a separate heel.
    s.tube(
        &[(v(0., -0.493, -0.027), 0.063), (v(0., -0.56, -0.009), 0.068), (v(0., -0.749, 0.012), 0.042), (v(0., -0.806, 0.008), 0.052)],
        12,
        hide,
    );
    for (y, z, r) in [(-0.493, -0.027, 0.073), (-0.714, 0.011, 0.052), (-0.772, 0.011, 0.053)] {
        let p = v(0., y, z);
        s.tube(&[(p, r), (p - Vec3::Y * 0.031, r - 0.003)], 11, hide.dim(1.48));
        s.rivet(p + v(side * r * 0.62, -0.015, -r * 0.75), BRONZE.dim(1.65));
    }
    let shoe = |u: f32, t: f32| {
        let a = u * TAU;
        let toe = (-a.cos()).max(0.);
        let top = 0.112 - 0.068 * toe;
        let radius = 0.93 + 0.11 * (PI * t).sin() - 0.12 * t;
        v(side * 0.02 * toe + a.sin() * 0.054 * radius, -0.873 + top * t, -0.04 + a.cos() * 0.105 * radius - 0.02 * toe + 0.024 * t)
    };
    s.patch(24, 6, |u, t| (shoe(1. - u, t), if t < 0.19 { LEATHER.dim(0.64) } else { hide }));
    let edge: Vec<_> = (0..=24).map(|j| (shoe(j as f32 / 24., 0.18), 0.004)).collect();
    s.tube(&edge, 5, hide.dim(1.38));
    for top in [false, true] {
        let center = v(0., if top { -0.787 } else { -0.873 }, 0.);
        s.patch(24, 3, |u, t| {
            let p = if top { shoe(1. - u, 1.) } else { shoe(u, 0.) };
            (p.lerp(center, t), if top { hide } else { LEATHER })
        });
    }
}

// Keep the fist and its held item together when the wrist turns.
// The bow grip runs vertically, while sword hilts run down the blade axis.
fn grasp(arm: &mut Shape, mut item: Shape, skin: Stain, left: bool, tilt: f32, vertical: bool) {
    let turn = if vertical { -FRAC_PI_2 } else { 0.0 };
    let mut fist = Shape::default();
    // Fill the gap between the curled fingers and the narrower delver grips.
    fist.tube(&[(v(0.0, 0.0, -0.046), 0.026), (v(0.0, 0.0, 0.046), 0.026)], 8, LEATHER);
    clasp_at(&mut fist, tilt + turn, skin, 0.0075);
    let mirror = if left { -1.0 } else { 1.0 };
    item.join(&fist, Transform::from_scale(v(mirror, 1.0, 1.0)).with_rotation(ex(turn)));
    give(arm, &item, tilt);
}

fn travelling_limbs(arm: &mut Shape, leg: &mut Shape, cloth: Stain, trousers: Stain, thick: f32) {
    // Give the upper arm and thigh weight above the narrow elbow and knee.
    let mut sleeve = Clay::new(0.028, 0.001);
    sleeve.bone(v(0.0, -0.015, 0.0), v(0.0, -0.15, 0.006), 0.076 * thick, 0.058 * thick, cloth);
    sleeve.bone(v(0.0, -0.15, 0.006), v(0.0, -0.31, 0.055), 0.058 * thick, 0.044 * thick, cloth);
    sleeve.fire(0.018, arm);
    let mut pants = Clay::new(0.025, 0.002);
    let knee = v(0.0, -0.42, -0.04);
    pants.bone(Vec3::ZERO, knee, 0.083 * thick, 0.055 * thick, trousers);
    pants.bone(knee, v(0.0, -0.62, 0.006), 0.054 * thick, 0.052 * thick, trousers);
    pants.fire(0.02, leg);
}

fn road_limbs(m: &mut Man) {
    let hide = Stain(0x59_36_27,0.32);
    let brass = Stain(0xb9_86_4a,0.22);
    for arm in &mut m.arms {
        arm.tube(&[(v(0.0,-0.32,0.046),0.061),(WRIST,0.043)],8,hide);
        for i in 0..7 {
            let a = v(0.0,-0.31,0.055).lerp(WRIST,0.12 + 0.125 * i as f32);
            arm.tube(&[(a,0.068 - 0.003*i as f32),(a+v(0.0,-0.024,-0.016),0.065 - 0.003*i as f32)],8,if i < 3 {WRAP.dim(1.9)} else {LEATHER});
        }
    }
    for i in 0..3 {
        let t = i as f32;
        folds(&mut m.arms[1],v(0.0,0.078 - t*0.052,0.0),v(0.056,0.021,0.054),v(0.117-t*0.009,0.076,0.111-t*0.01),hide.dim(1.35-t*0.22),brass);
    }
    for (i,leg) in m.legs.iter_mut().enumerate() {
        riding_boot(leg,hide.dim(0.74),if i==0{-1.}else{1.});
    }
}

// Sculpt the fingers around the local Z axis of a staff before it is rotated into the wrist.
fn clasp(shaft: &mut Shape, tilt: f32, skin: Stain) {
    clasp_at(shaft, tilt, skin, 0.0045);
}

fn clasp_at(shaft: &mut Shape, tilt: f32, skin: Stain, grain: f32) {
    let wrist = ex(-tilt) * v(0.0,0.075,0.045);
    let mut palm = Clay::new(0.006,0.001);
    palm.ball(wrist,Vec3::splat(0.021),skin);
    palm.bone(wrist,v(0.002,0.055,0.0),0.017,0.018,skin);
    for i in 0..4 {
        let z = (i as f32-1.5)*0.025;
        let base = v(0.034,0.04,z);
        palm.bone(wrist,base,0.009,0.012,skin);
        palm.bone(v(-0.016,0.049,z),base,0.011,0.013,skin);
        let path = [base,v(0.044,0.012,z),v(0.038,-0.022,z),
            v(0.011,-0.042,z+0.003),v(-0.019,-0.038,z+0.006),v(-0.034,-0.014,z)];
        for (j,pair) in path.windows(2).enumerate() {
            let radius = if j<3 {0.011} else {0.009};
            palm.bone(pair[0],pair[1],radius,radius*0.87,skin);
            palm.ball(pair[0],Vec3::splat(radius*1.13),skin);
        }
    }
    palm.bone(wrist,v(-0.042,0.038,-0.034),0.014,0.016,skin);
    palm.bone(v(-0.042,0.038,-0.034),v(-0.051,-0.026,-0.034),0.016,0.014,skin);
    palm.bone(v(-0.051,-0.026,-0.034),v(-0.005,-0.054,-0.009),0.014,0.009,skin);
    palm.fire(grain,shaft);
}

fn crab(skin: Stain, shell: Shape, claws: Option<Stain>) -> [Limb; 6] {
    let leg = |m: f32| {
        let mut s = Shape::default();
        for i in 0..4 {
            let z = -0.24 + i as f32 * 0.17;
            let k = 1.0 - (i as f32 - 1.5).abs() * 0.10;
            s.tube(&[(v(0.0, 0.0, z), 0.034), (v(m * 0.26 * k, 0.17, z * 1.35), 0.026), (v(m * 0.33 * k, 0.15, z * 1.45), 0.029), (v(m * 0.50 * k, -0.22, z * 1.9), 0.014), (v(m * 0.54 * k, -0.44, z * 2.0), 0.002)], 6, skin);
        }
        s
    };
    let claw = |m: f32| {
        let mut s = Shape::default();
        let c = claws.unwrap_or(skin);
        s.tube(&[(v(0.0, 0.0, 0.0), 0.050), (v(m * 0.20, 0.05, -0.12), 0.040), (v(m * 0.22, 0.02, -0.24), 0.045)], 6, skin);
        let mut k = Clay::new(0.03, 0.006);
        k.egg(v(m * 0.20, 0.03, -0.36), v(0.085, 0.115, 0.15), Quat::from_rotation_y(m * 0.2), c).bone(v(m * 0.20, 0.10, -0.44), v(m * 0.10, 0.055, -0.68), 0.045, 0.008, c).bone(v(m * 0.22, -0.03, -0.44), v(m * 0.12, 0.0, -0.64), 0.035, 0.007, c);
        k.fire(0.018, &mut s);
        for i in 0..4 {
            let z = -0.49 - i as f32 * 0.040;
            s.tube(&[(v(m * (0.18 - i as f32 * 0.018), 0.065, z), 0.010), (v(m * (0.18 - i as f32 * 0.018), 0.030, z), 0.002)], 4, BONE);
        }
        s
    };
    let arms = if claws.is_some() { [claw(-1.0), claw(1.0)] } else { [Shape::default(), Shape::default()] };
    let [l, r] = arms;
    [limb(Vec3::ZERO, shell), Limb::default(), limb(v(-0.40, 0.54, -0.28), l), limb(v(0.40, 0.54, -0.28), r), limb(v(-0.30, 0.44, 0.02), leg(-1.0)), limb(v(0.30, 0.44, 0.02), leg(1.0))]
}

/// A shape cut out of the dark: mostly edges.
fn hole(tall: bool) -> [Limb; 6] {
    let ink = Stain(0x08_07_0b, 0.4);
    let mut t = Shape::default();
    let mut c = Clay::new(0.05, 0.009);
    c.egg(v(0.0, 1.12, 0.0), v(0.120, 0.170, 0.080), ex(0.2), ink).bone(v(0.0, 1.0, 0.02), v(0.0, 0.62, 0.05), 0.060, 0.034, ink).bone(v(-0.15, 1.24, -0.02), v(0.15, 1.24, -0.02), 0.032, 0.032, ink);
    c.soft(0.01).ball(v(0.0, 1.02, -0.06), v(0.060, 0.120, 0.08), VOID).cut();
    c.fire(0.0165, &mut t);
    for i in 0..5 {
        for x in [-1.0f32, 1.0] {
            let y = 1.20 - i as f32 * 0.055;
            t.bow(v(x * 0.03, y, 0.06), v(x * 0.17, y, 0.0), v(x * 0.03, y - 0.05, -0.10), 0.007, 0.003, STONE.dim(0.55));
        }
    }
    t.skirt(v(0.0, 0.95, 0.03), 0.085, 0.070, v(0.0, -0.92, 0.10), 0.12, 0.8, ink);
    t.skirt(v(0.0, 1.27, 0.0), 0.150, 0.090, v(0.0, -0.80, 0.12), 0.10, 0.9, ink);
    let mut h = Shape::default();
    let mut c = Clay::new(0.02, 0.004);
    c.egg(v(0.0, 0.10, 0.0), v(0.072, 0.120, 0.085), ex(0.15), ink);
    // There is no face, only the place one was taken from.
    c.soft(0.012).egg(v(0.0, 0.085, -0.080), v(0.044, 0.085, 0.050), Quat::IDENTITY, VOID).cut();
    c.fire(0.0110, &mut h);
    if tall {
        for i in 0..9 {
            let a = PI * (0.08 + i as f32 / 8.0 * 0.84);
            h.tube(&[(v(a.cos() * 0.09, 0.12 + a.sin() * 0.08, 0.01), 0.011), (v(a.cos() * 0.26, 0.12 + a.sin() * 0.34, 0.03), 0.001)], 4, ink);
        }
    } else {
        stare(&mut h, 0.112, -0.052, 0.019, 0.0042, 0xb0_b8_c4);
    }
    let mut a = Shape::default();
    a.tube(&[(Vec3::ZERO, 0.030), (v(0.0, -0.34, 0.06), 0.017), (v(0.0, -0.66, -0.12), 0.013)], 6, ink);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.020;
        a.tube(&[(v(x * 0.6, -0.66, -0.12), 0.008), (v(x * 1.6, -0.80, -0.17), 0.006), (v(x * 2.0, -0.96, -0.24), 0.0008)], 4, ink);
    }
    [limb(Vec3::ZERO, t), limb(v(0.0, 1.31, -0.04), h), limb(v(-0.17, 1.24, -0.01), a.clone()), limb(v(0.17, 1.24, -0.01), a), Limb::default(), Limb::default()]
}

/// Small enough to have been carried. Drawn 1.2 m.
fn child(skin: Stain, gown: Stain, head: Shape, tear: f32) -> [Limb; 6] {
    let mut t = Shape::default();
    let mut c = Clay::new(0.030, 0.0025);
    c.robe(v(0.0, 0.26, 0.0), &[(0.0, 0.170), (0.30, 0.115), (0.52, 0.100)], 0.78, 0.10, 7.0, gown).ball(v(0.0, 0.80, 0.0), v(0.108, 0.105, 0.078), gown).bone(v(0.0, 0.86, 0.0), v(0.0, 0.95, -0.005), 0.030, 0.026, skin);
    c.fire(0.0145, &mut t);
    t.skirt(v(0.0, 0.40, 0.0), 0.145, 0.115, v(0.0, -0.20, 0.0), 0.03, tear, gown.dim(0.85));
    let mut a = Shape::default();
    let mut c = Clay::new(0.014, 0.0015);
    c.bone(Vec3::ZERO, v(0.0, -0.20, 0.020), 0.034, 0.030, gown).bone(v(0.0, -0.20, 0.020), v(0.0, -0.34, -0.055), 0.024, 0.014, skin).ball(v(0.0, -0.375, -0.075), v(0.016, 0.024, 0.012), skin);
    c.fire(0.0100, &mut a);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.008;
        a.tube(&[(v(x, -0.39, -0.080), 0.0050), (v(x * 1.3, -0.43, -0.095), 0.0028)], 4, skin);
    }
    let mut l = Shape::default();
    let mut c = Clay::new(0.012, 0.0015);
    c.bone(Vec3::ZERO, v(0.0, -0.15, -0.012), 0.034, 0.024, skin).bone(v(0.0, -0.15, -0.012), v(0.0, -0.285, 0.008), 0.024, 0.016, skin).bone(v(0.0, -0.302, 0.012), v(0.0, -0.308, -0.045), 0.016, 0.013, skin);
    c.fire(0.0100, &mut l);
    [limb(Vec3::ZERO, t), limb(v(0.0, 0.935, -0.005), head), limb(v(-0.115, 0.855, 0.0), a.clone()), limb(v(0.115, 0.855, 0.0), a), limb(v(-0.050, 0.315, 0.0), l.clone()), limb(v(0.050, 0.315, 0.0), l)]
}

// ---- each of them --------------------------------------------------------------------------

mod regalia;

fn anatomy(kind: Kind) -> [Limb; 6] {
    use Mouth::{Open, Sewn, Shut, Wired};
    let mut parts = match kind {
        Kind::Handful => {
            // Nobody knows whose they were. They have learned to go about together.
            let mut t = Shape::default();
            let mut c = Clay::new(0.05, 0.006);
            c.ball(v(0.0, 0.58, 0.04), v(0.25, 0.20, 0.27), CORPSE.dim(0.7));
            for i in 0..9 {
                let a = i as f32 * 2.399;
                c.bone(v(a.cos() * 0.20, 0.50 + (i % 3) as f32 * 0.09, 0.04 + a.sin() * 0.22), v((a + 1.5).cos() * 0.19, 0.62 + (i % 2) as f32 * 0.08, 0.04 + (a + 1.5).sin() * 0.20), 0.052, 0.040, if i % 3 == 0 { DROWNED } else { CORPSE });
            }
            c.fire(0.0175, &mut t);
            // The ones on top are only looking for something to hold.
            for i in 0..9 {
                let a = i as f32 * 2.399 + 0.4;
                let r = 0.05 + i as f32 * 0.020;
                let one = arm(if i % 4 == 1 { GREY } else { CORPSE }, None, 0.86, 0.085, false);
                let turn = Quat::from_rotation_y(-a) * zed(-0.25 - r * 2.4) * ex(PI);
                t.join(&one, Transform::from_xyz(a.cos() * r, 0.62, 0.04 + a.sin() * r).with_rotation(turn).with_scale(Vec3::splat(0.62 + (i % 3) as f32 * 0.10)));
            }
            // In the palm at the front there is an eye.
            t.join(&arm(CORPSE, None, 1.0, 0.09, false), Transform::from_xyz(0.0, 0.56, -0.10).with_rotation(ex(2.35)).with_scale(Vec3::splat(0.8)));
            t.ember(v(0.0, 0.80, -0.50), 0.020, COLD);
            t.skirt(v(0.0, 0.56, 0.04), 0.26, 0.28, v(0.0, -0.16, 0.0), 0.05, 0.9, SHROUD.dim(0.7));
            let side = |m: f32| with(Shape::default(), |s| {
                for i in 0..4 {
                    let z = -0.24 + i as f32 * 0.17;
                    let one = arm(if i % 2 == 0 { CORPSE } else { GREY }, None, 0.95, 0.10, false);
                    s.join(&one, Transform::from_xyz(0.0, 0.05, z).with_rotation(Quat::from_rotation_y(m * (0.5 - i as f32 * 0.65)) * zed(m * 0.78)).with_scale(v(0.86, 0.86, 0.86)));
                }
            });
            [limb(Vec3::ZERO, t), Limb::default(), Limb::default(), Limb::default(), limb(v(-0.18, 0.44, 0.02), side(-1.0)), limb(v(0.18, 0.44, 0.02), side(1.0))]
        }
        Kind::Veil => {
            // A nightgown, and the water it drowned in. It still has her in it.
            let gown = Stain(0x4c_5a_58, 0.34);
            let mut t = Shape::default();
            let mut c = Clay::new(0.03, 0.004);
            c.lathe(v(0.0, 1.20, 0.0), &[(0.0, 0.300), (0.05, 0.290), (0.18, 0.235), (0.30, 0.140), (0.36, 0.040)], 0.95, gown).lathe(v(0.0, 1.16, 0.0), &[(0.0, 0.275), (0.20, 0.200), (0.30, 0.090)], 0.95, VOID).cut();
            c.soft(0.015).ball(v(0.0, 1.31, -0.24), v(0.125, 0.125, 0.16), VOID).cut();
            c.fire(0.0155, &mut t);
            t.join(&face(DROWNED.dim(1.25), Open(0.055), 0.6), Transform::from_xyz(0.0, 1.20, -0.155).with_rotation(ex(0.05)));
            t.skirt(v(0.0, 1.24, 0.0), 0.300, 0.285, v(0.0, -0.34, 0.0), 0.10, 0.9, gown);
            t.skirt(v(0.0, 1.38, 0.0), 0.225, 0.215, v(0.0, -0.22, 0.0), 0.10, 0.7, gown.dim(0.75));
            for i in 0..18 {
                let a = i as f32 * 2.399;
                let r = 0.05 + (i % 6) as f32 * 0.036;
                let long = 0.55 + ((i * 7) % 5) as f32 * 0.11;
                let p = |k: f32| v(a.cos() * r * (1.0 + k * 0.5) + (k * 5.0 + a).sin() * 0.035, 1.22 - long * k, a.sin() * r * (1.0 + k * 0.5) + (k * 4.0 + a).cos() * 0.035);
                let path: Vec<_> = (0..=6).map(|k| { let k = k as f32 / 6.0; (p(k), 0.011 * (1.0 - k) + 0.0015) }).collect();
                t.tube(&path, 4, if i % 3 == 0 { WEED } else { HAIR });
            }
            t.join(&arm(DROWNED, None, 0.8, 0.10, false), Transform::from_xyz(-0.09, 1.16, 0.02).with_scale(Vec3::splat(0.85)));
            t.join(&arm(DROWNED, None, 0.8, 0.10, false), Transform::from_xyz(0.09, 1.14, 0.0).with_scale(v(-0.85, 0.85, 0.85)));
            stare(&mut t, 1.312, -0.235, 0.030, 0.0055, COLD);
            let fin = |m: f32| with(Shape::default(), |s| {
                for i in 0..3 {
                    s.tube(&[(Vec3::ZERO, 0.010), (v(m * 0.17, -0.02 - i as f32 * 0.07, 0.04), 0.007), (v(m * (0.34 - i as f32 * 0.04), -0.20 - i as f32 * 0.15, 0.10), 0.0012)], 4, WEED);
                }
                s.rag(&[v(m * 0.02, 0.0, 0.0), v(m * 0.17, -0.02, 0.04), v(m * 0.32, -0.18, 0.10)], v(m * -0.05, -0.30, 0.05), 0.8, gown.dim(0.8));
            });
            [limb(Vec3::ZERO, t), Limb::default(), limb(v(-0.24, 1.26, 0.0), fin(-1.0)), limb(v(0.24, 1.26, 0.0), fin(1.0)), Limb::default(), Limb::default()]
        }
        Kind::LateGuest => {
            // A long clock with somebody shut in it. The legs came through the bottom.
            let oak = Stain(0x32_20_16, 0.40);
            let mut t = Shape::default();
            let mut c = Clay::new(0.006, 0.0025);
            c.slab(v(0.0, 1.12, 0.0), v(0.195, 0.34, 0.135), 0.014, Quat::IDENTITY, oak).slab(v(0.0, 0.79, 0.0), v(0.225, 0.055, 0.165), 0.012, Quat::IDENTITY, oak.dim(0.8)).slab(v(0.0, 1.45, 0.0), v(0.225, 0.030, 0.165), 0.010, Quat::IDENTITY, oak.dim(1.25));
            c.soft(0.004).slab(v(0.0, 1.13, -0.13), v(0.125, 0.255, 0.085), 0.012, Quat::IDENTITY, VOID).cut();
            c.fire(0.0165, &mut t);
            // Through the glass: ribs, and a pendulum made of the wrong thing.
            for i in 0..5 {
                let y = 1.32 - i as f32 * 0.062;
                for x in [-1.0f32, 1.0] {
                    t.bow(v(x * 0.012, y, -0.060), v(x * 0.130, y - 0.012, -0.10), v(x * 0.030, y - 0.040, -0.140), 0.0085, 0.006, OLD);
                }
            }
            t.tube(&[(v(0.0, 1.36, -0.09), 0.006), (v(0.012, 0.99, -0.11), 0.006)], 4, BRONZE);
            t.join(&skull(OLD, Shut), Transform::from_xyz(0.014, 0.885, -0.10).with_scale(Vec3::splat(0.55)));
            for x in [-1.0f32, 1.0] {
                t.tube(&[(v(x * 0.135, 0.875, -0.140), 0.010), (v(x * 0.135, 1.385, -0.140), 0.010)], 5, BRONZE);
                t.tube(&[(v(x * 0.205, 0.83, -0.145), 0.016), (v(x * 0.205, 1.43, -0.145), 0.013)], 6, oak.dim(1.3));
            }
            t.rag(&[v(-0.15, 0.75, -0.13), v(0.0, 0.75, -0.15), v(0.15, 0.75, -0.13)], v(0.0, -0.24, 0.0), 0.8, SHROUD.dim(0.7));
            let head = with(Shape::default(), |s| {
                let mut c = Clay::new(0.006, 0.002);
                c.slab(v(0.0, 0.115, 0.0), v(0.170, 0.165, 0.110), 0.02, Quat::IDENTITY, oak).ball(v(0.0, 0.285, 0.0), v(0.110, 0.075, 0.085), oak.dim(1.2));
                c.soft(0.004).egg(v(0.0, 0.125, -0.118), v(0.130, 0.130, 0.030), Quat::IDENTITY, VOID).cut();
                c.fire(0.0125, s);
                let mut c = Clay::new(0.004, 0.0015);
                c.egg(v(0.0, 0.125, -0.100), v(0.124, 0.124, 0.014), Quat::IDENTITY, BONE.dim(0.62));
                c.fire(0.0110, s);
                for i in 0..12 {
                    let a = i as f32 / 12.0 * TAU;
                    let p = v(a.sin() * 0.100, 0.125 + a.cos() * 0.100, -0.118);
                    s.tube(&[(p, 0.0055), (p + v(a.sin() * 0.014, a.cos() * 0.014, 0.004), 0.0045)], 4, IRON);
                }
                // Nine minutes to. Both hands are fingers.
                s.tube(&[(v(0.0, 0.125, -0.121), 0.0085), (v(-0.036, 0.158, -0.125), 0.0075), (v(-0.070, 0.190, -0.121), 0.002)], 5, CORPSE);
                s.tube(&[(v(0.0, 0.125, -0.123), 0.0075), (v(0.004, 0.165, -0.127), 0.0070), (v(-0.002, 0.196, -0.122), 0.002)], 5, CORPSE);
                stare(s, 0.150, -0.119, 0.046, 0.0060, DULL);
                sewn(s, 0.065, 0.040, -0.119, 7);
            });
            Man::new(t, head, arm(CORPSE, None, 0.92, 0.10, false), leg(CORPSE, None, 0.92)).wide(0.225).parts()
        }
        Kind::NotADeer => {
            // From far off, at dusk, you would say it was a deer. Then it stood up.
            let fell = Stain(0x36_2a_20, 0.50);
            let t = with(torso(fell, -0.1, 0.22), |s| {
                for i in 0..14 {
                    let k = i as f32 / 13.0;
                    let at = v(0.0, 0.98 + k * 0.50, 0.125 - 0.22 * k + (k * PI).sin() * 0.02);
                    for x in [-1.0f32, 1.0] {
                        s.tube(&[(at + v(x * 0.015, 0.0, 0.0), 0.007), (at + v(x * 0.045, -0.05, 0.050), 0.001)], 3, fell.dim(0.6));
                    }
                }
                s.rag(&[v(-0.10, 0.99, 0.10), v(0.0, 1.0, 0.13), v(0.10, 0.99, 0.10)], v(0.0, -0.40, 0.05), 0.9, fell.dim(0.7));
                s.skirt(v(0.0, 0.93, 0.0), 0.142, 0.110, v(0.0, -0.22, 0.02), 0.03, 0.9, fell.dim(0.6));
                s.rag(&[v(-0.05, 1.43, -0.30), v(0.05, 1.43, -0.30)], v(0.0, -0.30, 0.03), 0.8, DRIED);
            });
            let head = with(hound(fell, OLD, 0.15, false).moved(Transform::from_xyz(0.0, 0.05, 0.0).with_rotation(ex(-0.35))), |s| {
                // Its eyes are at the front. A deer's are not.
                for x in [-1.0f32, 1.0] {
                    s.ember(v(x * 0.034, 0.105, -0.108), 0.0062, 0xc8_b8_90);
                    s.tube(&[(v(x * 0.035, 0.115, 0.0), 0.017), (v(x * 0.10, 0.26, 0.05), 0.013), (v(x * 0.24, 0.40, 0.02), 0.010), (v(x * 0.27, 0.58, -0.06), 0.0015)], 6, BONE.dim(0.55));
                    for (k, y, z) in [(0.13f32, 0.30f32, -0.10f32), (0.21, 0.375, -0.14), (0.245, 0.45, 0.13)] {
                        s.tube(&[(v(x * k, y, 0.04), 0.009), (v(x * (k + 0.05), y + 0.13, z), 0.001)], 5, BONE.dim(0.6));
                    }
                }
                // Somebody has hung things in them.
                s.tube(&[(v(0.18, 0.34, 0.03), 0.004), (v(0.18, 0.20, 0.03), 0.004)], 3, ROPE);
                s.join(&bell(0.05, BRONZE), Transform::from_xyz(0.18, 0.20, 0.03));
                s.rag(&[v(-0.16, 0.33, 0.03), v(-0.20, 0.36, 0.03)], v(0.02, -0.24, 0.0), 0.7, SHROUD);
            });
            let a = arm(fell, None, 0.92, 0.13, false).moved(Transform::from_scale(v(1.0, 1.24, 1.24)));
            Man::new(t, head, a, leg(fell, None, 0.95)).lean(0.22).parts()
        }
        Kind::PouringTick => {
            let clay = Stain(0x30_24_1f, 0.52);
            let mut t = Shape::default();
            let mut c = Clay::new(0.04, 0.008);
            // It has been drinking from the crucible, and it is nearly full.
            c.ball(v(0.0, 0.66, 0.16), v(0.40, 0.34, 0.44), clay).ball(v(0.0, 0.52, -0.30), v(0.17, 0.12, 0.17), BURNT);
            c.soft(0.02);
            for i in 0..6 {
                let a = i as f32 / 6.0 * PI - FRAC_PI_2;
                c.bone(v(a.sin() * 0.14, 0.99 - a.sin().abs() * 0.06, -0.12), v(a.sin() * 0.38, 0.72 - a.sin().abs() * 0.10, 0.48), 0.020, 0.012, clay.dim(1.3));
            }
            c.soft(0.012).egg(v(0.0, 0.50, -0.47), v(0.060, 0.045, 0.08), Quat::IDENTITY, VOID).cut();
            c.fire(0.0215, &mut t);
            cracks(&mut t, v(0.0, 0.66, 0.16), v(0.405, 0.345, 0.445), 13, 0.020);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                t.tube(&[(v(a.cos() * 0.055, 0.50 + a.sin() * 0.042, -0.45), 0.012), (v(a.cos() * 0.022, 0.50 + a.sin() * 0.016, -0.53), 0.001)], 4, IRON);
            }
            t.ember(v(0.0, 0.50, -0.42), 0.030, HOT);
            stare(&mut t, 0.60, -0.42, 0.075, 0.012, HOT);
            // Drips.
            for i in 0..5 {
                let x = -0.20 + i as f32 * 0.10;
                t.tube(&[(v(x, 0.38, 0.10 + (i % 2) as f32 * 0.12), 0.018), (v(x, 0.27 - (i % 3) as f32 * 0.05, 0.10 + (i % 2) as f32 * 0.12), 0.003)], 5, BURNT);
            }
            crab(BURNT.dim(1.2), t, None)
        }
        Kind::LongAunt => {
            // She has had to fold herself up to come indoors.
            let silk = Stain(0x24_1e_2a, 0.36);
            let head = with(face(Stain(0x80_78_6c, 0.36), Sewn, 1.0), |s| {
                hair(s, 0.04, 0.0, Stain(0x4e_4a_48, 0.4));
                let mut c = Clay::new(0.012, 0.002);
                c.ball(v(0.0, 0.265, 0.050), v(0.060, 0.055, 0.060), Stain(0x4e_4a_48, 0.4)).lathe(v(0.0, 0.205, 0.0), &[(0.0, 0.150), (0.010, 0.150), (0.022, 0.080), (0.045, 0.070)], 0.9, silk);
                c.fire(0.0120, s);
                s.tube(&[(v(-0.12, 0.30, 0.07), 0.0035), (v(0.13, 0.25, 0.04), 0.0035)], 4, IRON);
                // A little net veil, for best.
                s.rag(&[v(-0.075, 0.205, -0.085), v(0.0, 0.205, -0.115), v(0.075, 0.205, -0.085)], v(0.0, -0.085, -0.012), 0.2, silk.dim(0.8));
                stare(s, 0.108, -0.096, 0.030, 0.0045, 0xb0_a8_90);
            });
            let t = with(robes(silk, 0.4), |s| {
                let mut c = Clay::new(0.012, 0.002);
                c.lathe(v(0.0, 1.60, -0.02), &[(0.0, 0.115), (0.04, 0.075), (0.12, 0.066)], 1.0, LINEN.dim(0.8));
                c.fire(0.0125, s);
                for i in 0..9 {
                    let a = PI + (i as f32 - 4.0) * 0.30;
                    let p = v(a.sin() * 0.115, 1.545 - (i as f32 - 4.0).abs() * -0.012 - 0.04, a.cos() * 0.130 - 0.02);
                    s.join(&with(Shape::default(), |s| { s.tube(&[(v(0.0, 0.012, 0.0), 0.009), (v(0.0, -0.014, 0.0), 0.007)], 5, BONE); }), Transform::from_translation(p));
                }
                s.rag(&[v(0.19, 1.60, -0.03), v(0.12, 1.63, 0.10), v(-0.12, 1.63, 0.10), v(-0.19, 1.60, -0.03)], v(0.0, -0.66, 0.05), 0.5, Stain(0x3a_28_26, 0.5));
            });
            // Far too much arm.
            let a = wide_sleeve(silk, Stain(0x7a_72_66, 0.36), 0.20).moved(Transform::from_scale(v(0.92, 1.42, 1.20)));
            Robed::new(t, head, a).parts()
        }
        Kind::Organist => {
            // He was asked to play until somebody told him to stop.
            let t = with(torso(SALT, 0.3, 0.16), |s| {
                s.skirt(v(0.0, 1.02, 0.0), 0.165, 0.130, v(0.0, -0.62, 0.0), 0.04, 0.7, BLACK);
                for i in 0..9 {
                    let k = i as f32 - 4.0;
                    let tall = 0.46 + (4.0 - k.abs()) * 0.125 + (i % 2) as f32 * 0.05;
                    let base = v(k * 0.052, 1.02 + k.abs() * 0.030, 0.155 - k.abs() * 0.010);
                    let up = v(k * 0.040, 1.0, 0.16).normalize();
                    let r = 0.0275 - (k.abs()) * 0.0014;
                    s.tube(&[(base, 0.008), (base + up * 0.07, r), (base + up * tall, r), (base + up * (tall + 0.012), r * 1.18), (base + up * (tall - 0.02), r * 0.72)], 8, if i % 2 == 0 { STEEL.dim(0.75) } else { BRONZE.dim(0.8) });
                    let lip = base + up * 0.12 - v(0.0, 0.0, r);
                    s.tube(&[(lip - v(0.012, 0.0, 0.0), 0.005), (lip + v(0.012, 0.0, 0.0), 0.005)], 4, VOID);
                }
                for i in 0..3 {
                    let y = 1.12 + i as f32 * 0.13;
                    s.tube(&[(v(-0.21, y, 0.135), 0.013), (v(0.0, y, 0.185), 0.013), (v(0.21, y, 0.135), 0.013)], 5, IRON);
                }
                // The bellows are where the lungs were.
                for i in 0..4 {
                    let y = 1.02 + i as f32 * 0.036;
                    s.tube(&[(v(-0.10, y, -0.10), 0.017), (v(0.0, y, -0.125), 0.017), (v(0.10, y, -0.10), 0.017)], 5, LEATHER);
                }
            });
            let head = with(face(SALT, Open(0.062), 0.8), |s| {
                hair(s, 0.10, 0.3, Stain(0x5e_5c_5a, 0.4));
                s.tube(&[(v(0.0, 0.030, -0.085), 0.013), (v(0.0, -0.02, -0.115), 0.012), (v(0.0, -0.12, -0.105), 0.014)], 6, BRONZE);
            });
            let a = arm(SALT, Some(BLACK), 0.95, 0.15, false).moved(Transform::from_scale(v(1.0, 1.08, 1.08)));
            Man::new(t, head, a, leg(SALT, Some(BLACK), 1.0)).lean(0.16).parts()
        }
        Kind::Spinster => {
            // Eight ropes, and a ringer who let go of none of them.
            let mut t = Shape::default();
            let mut c = Clay::new(0.03, 0.005);
            c.egg(v(0.0, 0.72, 0.22), v(0.24, 0.24, 0.32), ex(-0.25), ROPE.dim(0.75)).ball(v(0.0, 0.62, -0.12), v(0.155, 0.12, 0.17), ROPE.dim(0.6));
            c.fire(0.0190, &mut t);
            for i in 0..11 {
                let k = i as f32 / 10.0;
                let z = -0.06 + k * 0.54;
                let r = 0.245 * (1.0 - ((z - 0.22) / 0.36).powi(2)).max(0.05).sqrt();
                let ring: Vec<_> = (0..=14).map(|j| { let a = j as f32 / 14.0 * TAU; (v(a.cos() * r * 1.03, 0.72 + (z - 0.22) * 0.25 + a.sin() * r, z + a.sin() * 0.05), 0.0135) }).collect();
                t.tube(&ring, 4, if i % 3 == 1 { ROPE.dim(0.7) } else { ROPE });
            }
            // Bound up in the middle of it, and still trying to say so.
            t.join(&face(CORPSE, Wired, 0.9), Transform::from_xyz(0.0, 0.80, -0.34).with_rotation(ex(-0.25) * zed(PI)).with_scale(Vec3::splat(1.15)));
            t.join(&with(Shape::default(), |s| hair(s, 0.42, 0.2, HAIR)), Transform::from_xyz(0.0, 0.62, -0.30).with_scale(Vec3::splat(1.1)));
            for x in [-1.0f32, 1.0] {
                for (k, y) in [(0.055f32, 0.66f32), (0.105, 0.70), (0.030, 0.735)] {
                    t.ember(v(x * k, y - 0.045, -0.375), 0.0075, DULL);
                }
                t.join(&arm(CORPSE, None, 0.72, 0.10, false), Transform::from_xyz(x * 0.10, 0.60, -0.20).with_rotation(ex(0.95) * zed(x * 0.25)).with_scale(v(x * 0.7, 0.7, 0.7)));
            }
            t.join(&bell(0.17, VERDIGRIS), Transform::from_xyz(0.0, 0.56, 0.46));
            crab(ROPE.dim(0.7), t, None)
        }
        Kind::Everyone => {
            // All of them, and they are cold, and there is only the one coat.
            let ink = Stain(0x10_0e_15, 0.4);
            let t = with(robes(ink, 0.9), |s| {
                for i in 0..13 {
                    let a = i as f32 * 2.399;
                    let y = 0.42 + i as f32 * 0.088;
                    let (w, d) = if y < 0.9 { (0.225, 0.180) } else { (0.170, 0.135) };
                    let turn = Quat::from_rotation_y(PI + FRAC_PI_2 - a);
                    let mouth = [Open(0.050), Sewn, Open(0.030), Shut][i % 4];
                    let k = 0.74 + (i % 3) as f32 * 0.13;
                    s.join(&face_of(if i % 2 == 0 { GREY.dim(0.8) } else { CORPSE.dim(0.62) }, mouth, 0.7, 0.0140), Transform::from_xyz(a.cos() * (w - 0.055), y, a.sin() * (d - 0.055)).with_rotation(turn * ex(-0.10) * zed((i as f32 * 1.7).sin() * 0.45)).with_scale(Vec3::splat(k)));
                }
                for i in 0..5 {
                    let a = i as f32 * 1.26 + 0.3;
                    s.join(&arm(GREY.dim(0.7), None, 0.7, 0.10, false), Transform::from_xyz(a.cos() * 0.15, 0.72 + (i % 3) as f32 * 0.24, a.sin() * 0.12).with_rotation(Quat::from_rotation_y(-a - FRAC_PI_2) * ex(1.0)).with_scale(Vec3::splat(0.66)));
                }
            });
            let head = with(Shape::default(), |s| {
                for (x, y, z, yaw, k) in [(-0.062f32, 0.0f32, -0.01f32, 0.45f32, 0.92f32), (0.066, 0.015, 0.0, -0.5, 0.88), (0.0, 0.11, 0.01, 0.0, 0.95), (0.0, 0.0, 0.06, PI, 0.9)] {
                    s.join(&face_of(GREY.dim(0.75), if y > 0.1 { Open(0.06) } else { Sewn }, 0.8, 0.0115), Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::splat(k)));
                }
                s.ember(v(-0.030, 0.216, -0.080), 0.0045, 0xb0_b8_c4);
                s.ember(v(0.030, 0.216, -0.080), 0.0045, 0xb0_b8_c4);
                s.skirt(v(0.0, 0.05, 0.02), 0.13, 0.12, v(0.0, -0.20, 0.0), 0.05, 0.7, ink);
            });
            Robed::new(t, head, wide_sleeve(ink, GREY.dim(0.8), 0.15)).parts()
        }
        Kind::UnmadeBed => {
            // Somebody small slept here. Something large has been keeping it warm.
            let (wood, sheet) = (Stain(0x2e_1f_17, 0.42), LINEN.dim(0.72));
            let mut t = Shape::default();
            let mut c = Clay::new(0.010, 0.004);
            c.slab(v(0.0, 0.50, 0.02), v(0.36, 0.055, 0.60), 0.02, Quat::IDENTITY, wood).slab(v(0.0, 0.74, 0.62), v(0.38, 0.30, 0.028), 0.015, ex(-0.06), wood).slab(v(0.0, 0.58, -0.58), v(0.38, 0.13, 0.026), 0.015, Quat::IDENTITY, wood);
            c.fire(0.0230, &mut t);
            let mut c = Clay::new(0.05, 0.010);
            c.slab(v(0.0, 0.62, 0.03), v(0.31, 0.055, 0.54), 0.05, Quat::IDENTITY, sheet).ball(v(0.02, 0.74, 0.46), v(0.22, 0.075, 0.12), LINEN.dim(0.9)).ball(v(-0.03, 0.71, 0.06), v(0.15, 0.10, 0.28), sheet);
            // The split down the middle of it goes all the way in.
            c.soft(0.02).egg(v(0.0, 0.72, -0.28), v(0.20, 0.12, 0.24), Quat::IDENTITY, GUM).cut();
            c.fire(0.0210, &mut t);
            for i in 0..13 {
                let a = i as f32 / 12.0 * PI;
                for (far, up) in [(1.0f32, 1.0f32), (-1.0, 1.0)] {
                    let p = v(a.cos() * 0.185, 0.675, -0.28 + far * a.sin() * 0.215);
                    t.tube(&[(p, 0.0135), (p + v(-a.cos() * 0.045, 0.050 * up + (i % 3) as f32 * 0.012, -far * a.sin() * 0.055), 0.001)], 4, BONE);
                }
            }
            t.ember(v(0.0, 0.62, -0.26), 0.016, DULL);
            for (x, z) in [(-0.36f32, 0.62f32), (0.36, 0.62), (-0.36, -0.58), (0.36, -0.58)] {
                let top = if z > 0.0 { 1.10 } else { 0.76 };
                t.tube(&[(v(x, 0.40, z), 0.028), (v(x, top, z), 0.024), (v(x, top + 0.035, z), 0.036), (v(x, top + 0.075, z), 0.006)], 6, wood.dim(1.3));
            }
            for x in [-1.0f32, 1.0] {
                t.rag(&[v(x * 0.33, 0.66, -0.50), v(x * 0.36, 0.67, -0.10), v(x * 0.35, 0.67, 0.35)], v(x * 0.05, -0.40, 0.0), 0.7, sheet.dim(0.9));
            }
            t.rag(&[v(-0.25, 0.66, -0.60), v(0.0, 0.67, -0.62), v(0.25, 0.66, -0.60)], v(0.0, -0.44, -0.04), 0.6, DRIED.dim(0.8));
            let side = |m: f32| with(Shape::default(), |s| {
                for i in 0..4 {
                    let z = -0.24 + i as f32 * 0.17;
                    s.join(&arm(CORPSE.dim(0.85), None, 0.9, 0.11, false), Transform::from_xyz(0.0, 0.05, z * 1.5).with_rotation(Quat::from_rotation_y(m * (0.4 - i as f32 * 0.5)) * zed(m * 0.62)).with_scale(Vec3::splat(0.82)));
                }
            });
            [limb(Vec3::ZERO, t), Limb::default(), Limb::default(), Limb::default(), limb(v(-0.26, 0.44, 0.02), side(-1.0)), limb(v(0.26, 0.44, 0.02), side(1.0))]
        }
        Kind::Piggyback => {
            // One of them walks. The other one says where.
            let rag = Stain(0x3c_34_2c, 0.5);
            let t = with(coat(rag, 0.34, 0.8, 0.20), |s| {
                let small = child(Stain(0x78_70_66, 0.36), LINEN.dim(0.65), Shape::default(), 0.8);
                s.join(&small[TRUNK].shape, Transform::from_xyz(0.02, 0.76, 0.12).with_rotation(ex(-0.30)));
                let grin = with(face(Stain(0x7c_74_6a, 0.34), Open(0.075), 0.3), |s| {
                    hair(s, 0.07, 0.0, HAIR);
                    stare(s, 0.108, -0.092, 0.029, 0.0060, 0xc8_b8_90);
                });
                s.join(&grin, Transform::from_xyz(0.055, 1.685, -0.075).with_rotation(ex(-0.20) * zed(-0.35)));
                for x in [-1.0f32, 1.0] {
                    // Its arms go round his neck, and its legs go round his waist.
                    s.tube(&[(v(x * 0.11, 1.60, 0.06), 0.026), (v(x * 0.19, 1.50, -0.12), 0.021), (v(x * 0.06, 1.41, -0.28), 0.016), (v(x * -0.03, 1.40, -0.29), 0.012)], 6, Stain(0x70_68_5e, 0.38));
                    s.tube(&[(v(x * 0.09, 1.14, 0.14), 0.032), (v(x * 0.21, 1.08, -0.02), 0.026), (v(x * 0.08, 1.00, -0.19), 0.018), (v(x * -0.02, 0.98, -0.20), 0.014)], 6, Stain(0x70_68_5e, 0.38));
                }
            });
            let head = with(sack(SHROUD.dim(0.85)).moved(Transform::from_rotation(ex(-0.40))), |_| ());
            Man::new(t, head, arm(CORPSE, Some(rag), 1.05, 0.08, false), leg(CORPSE, Some(ASH), 1.05)).lean(0.20).arm(Weapon::Axe).parts()
        }
        Kind::Straw => {
            let t = with(coat(Stain(0x4e_42_2e, 0.5), 0.30, 0.6, 0.0), |s| {
                for i in 0..22 {
                    let a = i as f32 * 2.4;
                    let y = if i % 2 == 0 { 0.86 } else { 1.46 };
                    s.tube(&[(v(a.cos() * 0.11, y, a.sin() * 0.09), 0.006), (v(a.cos() * 0.22, y - 0.16, a.sin() * 0.18), 0.002)], 3, STRAW);
                }
                s.tube(&[(v(0.0, 0.0, 0.10), 0.034), (v(0.0, 1.6, 0.10), 0.030)], 6, HAFT);
            });
            let a = with(arm(STRAW, Some(Stain(0x4e_42_2e, 0.5)), 1.0, 0.07, false), |_| {});
            Man::new(t, sack(Stain(0x66_56_3c, 0.5)), a, leg(STRAW, Some(SHROUD), 0.9)).parts()
        }
        Kind::Rattlebone => {
            let t = with(bones(OLD, 0.10), |s| {
                s.rag(&[v(-0.19, 1.45, -0.09), v(-0.16, 1.48, 0.02), v(-0.04, 1.47, 0.09)], v(-0.02, -0.52, 0.02), 0.8, SHROUD);
                s.skirt(v(0.0, 0.955, 0.0), 0.125, 0.085, v(0.0, -0.44, 0.02), 0.04, 0.9, SHROUD.dim(0.8));
            });
            Man::new(t, skull(OLD, Wired), bone_arm(OLD, 0.06), bone_leg(OLD)).lean(0.10).arm(Weapon::Sword).parts()
        }
        Kind::BoneArcher => {
            let t = with(bones(BONE.dim(0.75), 0.08), |s| {
                s.skirt(v(0.0, 1.50, -0.05), 0.17, 0.115, v(0.0, -0.36, 0.0), 0.05, 0.8, ASH);
                s.skirt(v(0.0, 0.955, 0.0), 0.125, 0.085, v(0.0, -0.50, 0.02), 0.05, 0.9, ASH.dim(0.8));
                for i in 0..5 {
                    s.tube(&[(v(0.10 + i as f32 * 0.012, 1.10, 0.13), 0.004), (v(0.17 + i as f32 * 0.016, 1.62 + (i % 2) as f32 * 0.03, 0.15), 0.004)], 3, HAFT);
                }
                s.tube(&[(v(0.09, 1.02, 0.13), 0.040), (v(0.15, 1.44, 0.14), 0.046)], 7, LEATHER);
            });
            let head = over(hood(ASH, 0.8), &sized(&skull(BONE.dim(0.8), Wired), 0.95, v(0.0, 0.0, -0.015)));
            let mut m = Man::new(t, head, bone_arm(BONE.dim(0.75), 0.06), bone_leg(BONE.dim(0.75))).lean(0.08);
            let bow = steel::weapon(Weapon::Bow);
            give(&mut m.arms[0], &bow, -0.6);
            m.parts()
        }
        Kind::GraveMoth => moth(Stain(0x2c_26_24, 0.4), Stain(0x3e_36_30, 0.5), false),
        Kind::Ghoul => {
            // Nothing over the eyes but skin.
            let head = with(face(CORPSE, Open(0.052), 1.0), |s| {
                let mut c = Clay::new(0.01, 0.001);
                for x in [-1.0f32, 1.0] {
                    c.ball(v(x * 0.029, 0.110, -0.076), v(0.018, 0.013, 0.010), CORPSE.dim(0.8));
                }
                c.fire(0.008, s);
                for i in 0..7 {
                    let a = i as f32 * 0.9;
                    s.tube(&[(v(a.cos() * 0.05, 0.20, 0.03 + a.sin() * 0.05), 0.004), (v(a.cos() * 0.10, 0.06, 0.05 + a.sin() * 0.09), 0.001)], 3, HAIR);
                }
            });
            let t = with(torso(CORPSE, -0.2, 0.24), |s| { s.skirt(v(0.0, 0.93, 0.0), 0.142, 0.105, v(0.0, -0.30, 0.02), 0.03, 0.9, SHROUD.dim(0.7)); });
            let a = arm(CORPSE, None, 0.88, 0.125, false).moved(Transform::from_scale(v(1.0, 1.16, 1.16)));
            Man::new(t, head, a, leg(CORPSE, None, 0.86)).lean(0.24).parts()
        }
        Kind::Drownling => {
            let head = with(face(DROWNED, Open(0.040), 0.75), |s| hair(s, 0.36, 0.55, WEED));
            let t = with(torso(DROWNED, 0.75, 0.12), |s| {
                s.skirt(v(0.0, 1.30, -0.05), 0.185, 0.135, v(0.0, -0.62, 0.0), 0.0, 0.9, Stain(0x26_2c_2a, 0.5));
                s.skirt(v(0.0, 0.94, 0.0), 0.165, 0.135, v(0.0, -0.52, 0.0), 0.02, 0.8, Stain(0x22_28_27, 0.5));
                for i in 0..9 {
                    let a = i as f32 * 1.9;
                    s.tube(&[(v(a.cos() * 0.17, 1.44, -0.06 + a.sin() * 0.12), 0.011), (v(a.cos() * 0.20, 1.18, -0.06 + a.sin() * 0.16), 0.009), (v(a.cos() * 0.19, 0.92, -0.04 + a.sin() * 0.17), 0.002)], 4, WEED);
                }
            });
            Man::new(t, head, arm(DROWNED, None, 1.12, 0.07, false), leg(DROWNED, Some(Stain(0x20_26_26, 0.5)), 1.1)).lean(0.12).parts()
        }
        Kind::EelWisp => {
            let ink = Stain(0x30_38_38, 0.36);
            let mut t = Shape::default();
            let path: Vec<_> = (0..=16).map(|i| {
                let t = i as f32 / 16.0;
                (v((t * 6.0).sin() * 0.06 * t, 1.34 - t * 1.05, -0.12 + (t * 4.4).sin() * 0.16), 0.078 * (1.0 - t).powf(0.7) + 0.004)
            }).collect();
            t.tube(&path, 9, ink);
            for w in path.windows(2).step_by(1) {
                t.rag(&[w[0].0 + v(0.0, 0.0, w[0].1 * 0.8), w[1].0 + v(0.0, 0.0, w[1].1 * 0.8)], v(0.0, 0.02, 0.085), 0.5, ink.dim(0.7));
            }
            // A round mouth, and rings of teeth going down it.
            let mut c = Clay::new(0.02, 0.004);
            c.egg(v(0.0, 1.38, -0.17), v(0.095, 0.095, 0.10), Quat::IDENTITY, ink).soft(0.012).ball(v(0.0, 1.38, -0.27), v(0.072, 0.072, 0.10), GUM).cut();
            c.fire(0.0115, &mut t);
            for ring in 0..3 {
                for i in 0..11 {
                    let a = (i as f32 + ring as f32 * 0.5) / 11.0 * TAU;
                    let r = 0.074 - ring as f32 * 0.017;
                    let z = -0.262 + ring as f32 * 0.028;
                    t.tube(&[(v(a.cos() * r, 1.38 + a.sin() * r, z), 0.0060), (v(a.cos() * r * 0.62, 1.38 + a.sin() * r * 0.62, z - 0.012), 0.0008)], 4, BONE);
                }
            }
            t.ember(v(0.0, 1.38, -0.195), 0.020, COLD);
            let fin = |m: f32| with(Shape::default(), |s| {
                for i in 0..4 {
                    s.tube(&[(Vec3::ZERO, 0.008), (v(m * (0.40 - i as f32 * 0.06), 0.14 - i as f32 * 0.13, 0.10 + i as f32 * 0.03), 0.0015)], 4, ink);
                }
                s.rag(&[v(m * 0.04, 0.02, 0.01), v(m * 0.20, 0.07, 0.05), v(m * 0.38, 0.13, 0.10)], v(m * -0.06, -0.32, 0.08), 0.6, ink.dim(0.8));
            });
            [limb(Vec3::ZERO, t), Limb::default(), limb(v(-0.06, 1.20, 0.0), fin(-1.0)), limb(v(0.06, 1.20, 0.0), fin(1.0)), Limb::default(), Limb::default()]
        }
        Kind::Shellguard | Kind::Miremaw => {
            let maw = kind == Kind::Miremaw;
            let ink = if maw { Stain(0x2b_30_29, 0.45) } else { Stain(0x3c_38_36, 0.45) };
            let mut t = Shape::default();
            let mut c = Clay::new(0.04, 0.010);
            c.ball(v(0.0, 0.68, 0.06), v(0.47, 0.34, 0.44), ink).ball(v(0.0, 0.46, 0.0), v(0.36, 0.13, 0.36), ink.dim(0.7));
            for i in 0..11 {
                let a = i as f32 * 2.399;
                let r = 0.28 * ((i as f32 + 0.6) / 11.0).sqrt();
                c.soft(0.015).ball(v(a.cos() * r * 1.4, 0.98 - r * r * 1.7, 0.06 + a.sin() * r * 1.2), Vec3::splat(0.050 + (i % 3) as f32 * 0.016), if i % 2 == 0 { BONE.dim(0.6) } else { ink });
            }
            if maw {
                c.soft(0.03).egg(v(0.0, 0.60, -0.42), v(0.30, 0.17, 0.30), Quat::IDENTITY, GUM).cut();
            }
            c.fire(0.026, &mut t);
            // It wears whoever it has found: skulls set into the shell like stones in a wall.
            for (x, y, z, yaw, tip, k) in [(-0.24f32, 0.80f32, -0.26f32, 0.5f32, 0.5f32, 1.0f32), (0.27, 0.76, -0.22, -0.7, 0.4, 0.95), (0.02, 0.93, -0.20, 0.05, 0.85, 1.05), (-0.36, 0.72, 0.10, 1.5, 0.3, 0.9), (0.34, 0.76, 0.16, -1.7, 0.4, 1.0)] {
                t.join(&skull(OLD, Open(0.03)), Transform::from_xyz(x, y - 0.06, z).with_rotation(Quat::from_rotation_y(yaw) * ex(tip)).with_scale(Vec3::splat(k)));
            }
            if maw {
                for i in 0..15 {
                    let a = PI * (i as f32 + 0.5) / 15.0;
                    let (x, z) = (a.cos() * 0.27, -0.44 - a.sin() * 0.10);
                    t.tube(&[(v(x, 0.735, z + 0.05), 0.016), (v(x * 0.95, 0.60 + (i % 3) as f32 * 0.02, z), 0.001)], 4, BONE);
                    t.tube(&[(v(x, 0.465, z + 0.05), 0.015), (v(x * 0.95, 0.58 - (i % 2) as f32 * 0.03, z), 0.001)], 4, BONE);
                }
                stare(&mut t, 0.86, -0.36, 0.17, 0.018, DULL);
            } else {
                // A face, under the lip of it.
                t.join(&face(DROWNED, Sewn, 0.8), Transform::from_xyz(0.0, 0.42, -0.36).with_rotation(ex(0.15)));
            }
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                t.tube(&[(v(a.cos() * 0.44, 0.60, 0.06 + a.sin() * 0.42), 0.014), (v(a.cos() * 0.47, 0.36, 0.06 + a.sin() * 0.45), 0.003)], 4, WEED);
            }
            crab(ink.dim(0.8), t, Some(ink))
        }
        Kind::LampEater => {
            // All throat: whatever goes in stays lit for a while.
            let head = with(hood(BLACK, 1.0), |s| {
                let mut c = Clay::new(0.015, 0.002);
                c.egg(v(0.0, 0.075, -0.045), v(0.066, 0.120, 0.060), Quat::IDENTITY, GREY).soft(0.010).egg(v(0.0, 0.055, -0.098), v(0.044, 0.094, 0.066), Quat::IDENTITY, VOID).cut();
                c.fire(0.0088, s);
                for i in 0..16 {
                    let a = i as f32 / 16.0 * TAU;
                    let p = v(a.cos() * 0.046, 0.055 + a.sin() * 0.094, -0.094);
                    s.tube(&[(p, 0.0055), (v(a.cos() * 0.020, 0.055 + a.sin() * 0.055, -0.104), 0.0008)], 4, BONE);
                }
                s.ember(v(0.0, 0.045, -0.050), 0.013, HOT);
            });
            Robed::new(robes(BLACK, 0.9), head, wide_sleeve(BLACK, GREY, 0.13)).parts()
        }
        Kind::CogHound => {
            let iron = Stain(0x34_2f_2c, 0.48);
            beast(Hide { skin: iron, bone: RUST, ribs: true, head: with(hound(iron, IRON, 0.10, true), |s| stare(s, 0.036, -0.092, 0.045, 0.0055, DULL)) }, |s| {
                for i in 0..5 {
                    let z = -0.36 + i as f32 * 0.17;
                    for x in [-1.0f32, 1.0] {
                        s.bow(v(x * 0.02, 0.96, z), v(x * 0.24, 0.90, z), v(x * 0.10, 0.60, z - 0.02), 0.010, 0.008, IRON);
                    }
                }
                // The wheel it is wound by, still turning over.
                for i in 0..10 {
                    let a = i as f32 / 10.0 * TAU;
                    let p = v(0.10, 0.68 + a.sin() * 0.055, -0.10 + a.cos() * 0.055);
                    s.tube(&[(v(0.10, 0.68, -0.10), 0.010), (p, 0.011), (p + v(0.0, a.sin() * 0.02, a.cos() * 0.02), 0.006)], 4, BRONZE);
                }
                s.chain(v(0.0, 0.93, -0.45), v(0.0, 0.62, -0.30), 0.10, IRON);
            })
        }
        Kind::BrassSentry => {
            let metal = Stain(0x4a_3c_26, 0.52);
            let head = with(helm(metal, false), |s| {
                // Hands stopped at the hour it was made for.
                s.tube(&[(v(0.0, 0.215, -0.085), 0.010), (v(0.0, 0.340, -0.050), 0.004)], 4, IRON);
                s.tube(&[(v(0.0, 0.215, -0.085), 0.008), (v(0.085, 0.275, -0.060), 0.003)], 4, IRON);
            });
            let t = with(plate(metal, ASH), |s| {
                let mut c = Clay::new(0.004, 0.001);
                c.ball(v(0.0, 1.285, -0.158), v(0.066, 0.066, 0.016), VERDIGRIS).ball(v(0.0, 1.285, -0.178), v(0.052, 0.052, 0.014), VOID).cut();
                c.fire(0.010, s);
                for i in 0..12 {
                    let a = i as f32 / 12.0 * TAU;
                    s.tube(&[(v(a.cos() * 0.052, 1.285 + a.sin() * 0.052, -0.172), 0.0035), (v(a.cos() * 0.041, 1.285 + a.sin() * 0.041, -0.170), 0.0035)], 4, BONE.dim(0.8));
                }
            });
            Man::new(t, head, plate_arm(metal), plate_leg(metal)).wide(0.235).arm(Weapon::Mace).shield().parts()
        }
        Kind::SparkMite => {
            let ink = Stain(0x2a_24_22, 0.42);
            let mut t = Shape::default();
            let mut c = Clay::new(0.03, 0.007);
            c.egg(v(0.0, 0.62, 0.16), v(0.27, 0.25, 0.36), ex(-0.15), ink).ball(v(0.0, 0.52, -0.22), v(0.15, 0.12, 0.17), ink);
            for i in 0..5 {
                let z = 0.0 + i as f32 * 0.085;
                c.soft(0.010).bone(v(-0.15, 0.80 - (z - 0.17).abs() * 0.4, z), v(0.15, 0.80 - (z - 0.17).abs() * 0.4, z), 0.030, 0.030, ink);
            }
            c.fire(0.022, &mut t);
            for x in [-1.0f32, 1.0] {
                t.bow(v(x * 0.05, 0.48, -0.36), v(x * 0.16, 0.44, -0.50), v(x * 0.02, 0.38, -0.60), 0.020, 0.002, BONE.dim(0.7));
                t.bow(v(x * 0.04, 0.62, -0.32), v(x * 0.14, 0.86, -0.42), v(x * 0.30, 0.80, -0.62), 0.008, 0.002, ink);
            }
            cracks(&mut t, v(0.0, 0.64, 0.16), v(0.275, 0.255, 0.365), 7, 0.011);
            crab(ink, t, None)
        }
        Kind::Chimer => {
            let head = with(Shape::default(), |s| {
                s.join(&face(LINEN, Sewn, 0.9), Transform::from_scale(Vec3::splat(0.9)));
                // A cage of little bells, driven in like a crown.
                for i in 0..9 {
                    let a = i as f32 / 9.0 * TAU;
                    let p = v(a.cos() * 0.095, 0.235, 0.015 + a.sin() * 0.115);
                    s.tube(&[(v(a.cos() * 0.066, 0.17, 0.015 + a.sin() * 0.08), 0.007), (p, 0.006), (p * v(1.45, 1.0, 1.45) + v(0.0, 0.05, 0.0), 0.005)], 4, IRON);
                    s.join(&bell(0.062, BRONZE), Transform::from_translation(p * v(1.45, 1.0, 1.45) + v(0.0, 0.035, 0.0)));
                }
            });
            let mut r = Robed::new(robes(Stain(0x3a_30_2c, 0.5), 0.8), head, wide_sleeve(Stain(0x3a_30_2c, 0.5), LINEN.dim(0.8), 0.09));
            for (i, m) in [(0usize, -1.0f32), (1, 1.0)] {
                r.arms[i].chain(WRIST + v(0.0, -0.05, -0.03), WRIST + v(m * 0.02, -0.26, -0.03), 0.0, IRON);
                r.arms[i].join(&bell(0.15, BRONZE), Transform::from_translation(WRIST + v(m * 0.02, -0.25, -0.03)));
            }
            r.parts()
        }
        Kind::Bramblewolf => beast(Hide { skin: BARK, bone: Stain(0x3c_30_24, 0.4), ribs: true, head: with(hound(BARK, OLD, 0.13, false), |s| stare(s, 0.036, -0.092, 0.045, 0.006, 0x9a_6a_20)) }, |s| {
            for i in 0..34 {
                let a = i as f32 * 2.399;
                let z = -0.46 + (i as f32 / 34.0) * 0.95;
                let side = v(a.cos() * 0.6, 0.75 + a.sin().abs() * 0.4, 0.0).normalize();
                let p = v(0.0, 0.80, z) + side * v(0.12, 0.125, 0.1);
                s.tube(&[(p, 0.010), (p + side * 0.07 + v(0.0, 0.0, 0.03), 0.006), (p + side * (0.12 + 0.05 * a.sin()) + v(0.0, 0.0, 0.085), 0.0008)], 4, BARK.dim(0.8));
            }
            for i in 0..3 {
                let z = -0.34 + i as f32 * 0.28;
                let ring: Vec<_> = (0..=10).map(|k| { let a = k as f32 / 10.0 * TAU; (v(a.cos() * 0.145, 0.77 + a.sin() * 0.165, z + a.cos() * 0.07), 0.010) }).collect();
                s.tube(&ring, 4, HAFT);
            }
        }),
        Kind::DustNurse => moth(Stain(0x3a_34_36, 0.4), Stain(0x4a_42_46, 0.5), true),
        Kind::OwlKnight => {
            let feather = Stain(0x3a_32_2a, 0.46);
            let head = with(Shape::default(), |s| {
                let mut c = Clay::new(0.016, 0.0022);
                c.ball(v(0.0, 0.135, 0.010), v(0.100, 0.115, 0.105), feather);
                for x in [-1.0f32, 1.0] {
                    c.egg(v(x * 0.044, 0.130, -0.074), v(0.052, 0.062, 0.022), Quat::from_rotation_y(x * -0.35), OLD);
                }
                c.bone(v(0.0, 0.128, -0.095), v(0.0, 0.070, -0.132), 0.014, 0.005, IRON);
                c.soft(0.005);
                for x in [-1.0f32, 1.0] {
                    c.ball(v(x * 0.043, 0.132, -0.106), v(0.023, 0.024, 0.040), VOID).cut();
                }
                c.fire(0.0092, s);
                for x in [-1.0f32, 1.0] {
                    s.rag(&[v(x * 0.055, 0.215, -0.045), v(x * 0.095, 0.180, 0.0)], v(x * 0.055, 0.135, 0.02), 0.6, feather);
                }
                for i in 0..14 {
                    let a = i as f32 / 14.0 * TAU;
                    s.rag(&[v(a.cos() * 0.085, 0.06, 0.012 + a.sin() * 0.092), v((a + 0.4).cos() * 0.085, 0.06, 0.012 + (a + 0.4).sin() * 0.092)], v(a.cos() * 0.055, -0.14, a.sin() * 0.055), 0.5, feather.dim(0.8 + 0.3 * (i % 2) as f32));
                }
            });
            let t = with(plate(IRON, feather), |s| {
                for row in 0..3 {
                    for i in 0..13 {
                        let a = PI * (i as f32 / 12.0) * 1.3 - 0.47;
                        let y = 1.48 - row as f32 * 0.24;
                        let r = 0.19 + row as f32 * 0.025;
                        s.rag(&[v(a.cos() * r, y, a.sin() * r * 0.8), v((a + 0.22).cos() * r, y, (a + 0.22).sin() * r * 0.8)], v(a.cos() * 0.07, -0.42, a.sin() * 0.09), 0.4, feather.dim(0.65 + 0.2 * ((i + row) % 3) as f32));
                    }
                }
            });
            Man::new(t, head, plate_arm(IRON), plate_leg(IRON)).wide(0.225).arm(Weapon::Greatblade).parts()
        }
        Kind::Rootsnare => {
            let mut t = Shape::default();
            let mut c = Clay::new(0.06, 0.012);
            c.ball(v(0.0, 0.52, 0.0), v(0.36, 0.34, 0.33), BARK).bone(v(0.0, 0.7, 0.02), v(0.05, 1.12, 0.05), 0.20, 0.09, BARK).bone(v(0.05, 1.12, 0.05), v(-0.06, 1.38, 0.02), 0.09, 0.04, BARK);
            c.soft(0.02).ball(v(0.0, 0.70, -0.31), v(0.13, 0.17, 0.12), VOID).cut();
            c.fire(0.025, &mut t);
            for i in 0..16 {
                let a = i as f32 * 2.399;
                let (r, h) = (0.26 + (i % 4) as f32 * 0.03, 0.5 + (i % 5) as f32 * 0.16);
                let p = v(a.cos() * r * 0.6, h, a.sin() * r * 0.6);
                t.bow(p, p + v(a.cos() * 0.30, 0.22, a.sin() * 0.30), p + v(a.cos() * 0.40, 0.05 - (i % 3) as f32 * 0.16, a.sin() * 0.42), 0.028, 0.003, BARK.dim(0.8 + (i % 3) as f32 * 0.15));
            }
            // It keeps one of them where it can be seen.
            t.join(&face(CORPSE, Open(0.05), 1.0), Transform::from_xyz(0.02, 0.62, -0.20).with_rotation(ex(-0.2) * zed(0.3)));
            for i in 0..5 {
                let x = -0.11 + i as f32 * 0.055;
                t.tube(&[(v(x, 0.88, -0.29), 0.013), (v(x * 1.2 + 0.01, 0.70, -0.35), 0.010), (v(x, 0.52, -0.32), 0.013)], 5, BARK);
            }
            let mut p = crab(BARK, t, None);
            for (i, m) in [(LEFT, -1.0f32), (RIGHT, 1.0)] {
                let mut s = Shape::default();
                s.tube(&[(v(0.0, 0.0, 0.0), 0.055), (v(m * 0.18, 0.20, -0.12), 0.042), (v(m * 0.16, 0.12, -0.42), 0.030), (v(m * 0.06, -0.04, -0.62), 0.016)], 6, BARK);
                for k in 0..4 {
                    s.tube(&[(v(m * 0.08, 0.0, -0.58), 0.014), (v(m * (0.02 + k as f32 * 0.05), -0.08 + k as f32 * 0.04, -0.74), 0.008), (v(m * (0.0 + k as f32 * 0.045), -0.18 + k as f32 * 0.03, -0.84), 0.001)], 4, BARK.dim(0.8));
                }
                p[i].shape = s;
            }
            p
        }
        Kind::SlagHulk | Kind::Bellfounder => {
            let lord = kind == Kind::Bellfounder;
            let coal = Stain(0x24_1e_1c, 0.45);
            let mut t = Shape::default();
            let mut c = Clay::new(0.05, 0.010);
            c.egg(v(0.0, 1.26, 0.0), v(0.300, 0.270, 0.215), ex(0.25), coal).ball(v(0.0, 0.98, 0.0), v(0.210, 0.180, 0.170), coal).ball(v(0.0, 0.86, 0.0), v(0.190, 0.090, 0.140), coal);
            for x in [-1.0f32, 1.0] {
                c.ball(v(x * 0.26, 1.44, 0.02), v(0.130, 0.115, 0.125), coal);
            }
            c.soft(0.016).slab(v(0.02, 1.20, -0.215), v(0.085, 0.120, 0.07), 0.02, zed(0.2), Stain(0x30_0a_04, 0.3)).cut();
            c.fire(0.0215, &mut t);
            cracks(&mut t, v(0.0, 1.26, 0.0), v(0.300, 0.270, 0.218), 15, 0.012);
            for i in 0..9 {
                t.ember(v(-0.04 + (i % 3) as f32 * 0.045, 1.13 + (i / 3) as f32 * 0.065, -0.150), 0.022 - (i % 2) as f32 * 0.006, if i % 2 == 0 { HOT } else { 0xf0_a8_48 });
            }
            t.chain(v(-0.26, 1.50, -0.12), v(0.22, 1.02, -0.17), 0.03, IRON).chain(v(0.24, 1.50, -0.12), v(-0.20, 1.02, -0.17), 0.03, IRON);
            t.rag(&[v(-0.16, 0.90, -0.14), v(0.16, 0.90, -0.14)], v(0.0, -0.52, -0.01), 0.4, LEATHER);
            t.rag(&[v(0.18, 0.92, 0.10), v(-0.18, 0.92, 0.10)], v(0.0, -0.42, 0.04), 0.5, LEATHER.dim(0.8));
            // An iron mask, riveted on hot.
            let h = with(helm(if lord { IRON } else { RUST }, false), |s| {
                stare(s, 0.127, -0.108, 0.042, 0.009, HOT);
                for i in 0..5 {
                    s.tube(&[(v((i as f32 - 2.0) * 0.017, 0.055, -0.120 + (i as f32 - 2.0).abs() * 0.006), 0.0055), (v((i as f32 - 2.0) * 0.017, 0.0, -0.105 + (i as f32 - 2.0).abs() * 0.006), 0.0055)], 4, IRON);
                }
            });
            let mut a = Shape::default();
            let elbow = v(0.0, -0.31, 0.05);
            let mut c = Clay::new(0.04, 0.009);
            c.bone(Vec3::ZERO, elbow, 0.085, 0.066, coal).bone(elbow, WRIST, 0.075, 0.088, coal).ball(WRIST + v(0.0, -0.06, -0.02), v(0.085, 0.090, 0.080), coal);
            c.fire(0.0185, &mut a);
            cracks(&mut a, v(0.0, -0.45, -0.03), v(0.080, 0.13, 0.082), 5, 0.009);
            let mut m = Man::new(t, h.moved(Transform::from_xyz(0.0, -0.06, -0.10)), a, {
                let mut l = Shape::default();
                let mut c = Clay::new(0.04, 0.009);
                c.bone(Vec3::ZERO, v(0.0, -0.42, -0.03), 0.098, 0.074, coal).bone(v(0.0, -0.42, -0.03), v(0.0, -0.80, 0.02), 0.074, 0.070, coal).slab(v(0.0, -0.835, -0.03), v(0.075, 0.035, 0.125), 0.02, Quat::IDENTITY, coal);
                c.fire(0.0195, &mut l);
                l
            }).wide(0.340);
            if lord {
                let mut hammer = Shape::default();
                hammer.tube(&[(v(0.0, 0.0, 0.25), 0.022), (v(0.0, 0.0, -0.78), 0.022)], 7, HAFT);
                let mut c = Clay::new(0.015, 0.005);
                c.slab(v(0.0, 0.0, -0.80), v(0.085, 0.165, 0.090), 0.02, Quat::IDENTITY, IRON);
                c.fire(0.018, &mut hammer);
                regalia::hold(&mut m.arms[1], hammer, -0.35, coal, false);
                // A bell he never finished, worn for a shoulder.
                m.arms[0].join(&bell(0.40, VERDIGRIS), Transform::from_xyz(-0.02, 0.22, 0.0).with_rotation(zed(0.35)));
            }
            m.parts()
        }
        Kind::CinderImp => {
            let head = with(face(BURNT, Open(0.034), 1.0), |s| {
                for x in [-1.0f32, 1.0] {
                    s.bow(v(x * 0.045, 0.200, -0.02), v(x * 0.120, 0.290, -0.02), v(x * 0.085, 0.390, 0.06), 0.017, 0.002, BURNT.dim(1.3));
                }
                stare(s, 0.110, -0.080, 0.029, 0.0070, HOT);
                s.ember(v(0.0, 0.028, -0.066), 0.010, DULL);
            });
            let t = with(torso(BURNT, -0.35, 0.20), |s| cracks(s, v(0.0, 1.28, -0.145), v(0.150, 0.175, 0.112), 8, 0.007));
            Man::new(t, head, arm(BURNT, None, 0.78, 0.11, false), leg(BURNT, None, 0.76)).lean(0.20).parts()
        }
        Kind::BellowsMan => {
            // Hide sewn over a bellows, a pipe where the tongue was.
            let hide = Stain(0x46_30_26, 0.46);
            let mut t = torso(hide, 2.2, 0.0);
            for i in 0..4 {
                let y = 0.92 + i as f32 * 0.075;
                let r = 0.255 - (i as f32 - 1.3).powi(2) * 0.018;
                let ring: Vec<_> = (0..=14).map(|k| { let a = k as f32 / 14.0 * TAU; (v(a.cos() * r * 1.22, y, 0.015 + a.sin() * r * 1.10), 0.013) }).collect();
                t.tube(&ring, 5, LEATHER.dim(0.8));
            }
            for i in 0..12 {
                let y = 0.90 + i as f32 * 0.043;
                let z = -0.255 + ((y - 1.06) * 2.6).powi(2) * 0.10;
                t.tube(&[(v(-0.026, y + 0.008, z), 0.0050), (v(0.026, y - 0.008, z), 0.0050)], 4, HAIR);
            }
            let head = with(face(hide, Open(0.018), 0.5), |s| {
                s.tube(&[(v(0.0, 0.040, -0.075), 0.022), (v(0.0, 0.030, -0.150), 0.020), (v(0.0, -0.02, -0.215), 0.025), (v(0.0, -0.035, -0.245), 0.032)], 8, IRON);
                s.ember(v(0.0, -0.036, -0.238), 0.015, HOT);
                let ring: Vec<_> = (0..=10).map(|k| { let a = k as f32 / 10.0 * TAU; (v(a.cos() * 0.082, 0.112 + a.sin() * 0.014, a.sin() * 0.104 - 0.002), 0.0135) }).collect();
                s.tube(&ring, 5, LEATHER);
            });
            Man::new(t, head, arm(hide, None, 1.2, 0.06, true), leg(hide, Some(LEATHER), 1.15)).wide(0.235).arm(Weapon::Hooks).parts()
        }
        Kind::Mouldling => {
            // Two halves of a man, cast and never quite closed.
            let iron = Stain(0x3c_38_36, 0.42);
            let seam = |s: &mut Shape, a: Vec3, b: Vec3, r: f32| { s.tube(&[(a, r), ((a + b) * 0.5 + v(0.006, 0.0, 0.0), r * 1.3), (b, r)], 4, VOID); };
            let mut t = torso(iron, 0.55, 0.0);
            seam(&mut t, v(0.0, 1.50, -0.070), v(0.0, 1.20, -0.132), 0.009);
            seam(&mut t, v(0.0, 1.20, -0.132), v(0.0, 0.88, -0.100), 0.009);
            for i in 0..6 {
                t.rivet(v(if i % 2 == 0 { 0.03 } else { -0.03 }, 1.42 - i as f32 * 0.085, -0.115), IRON);
            }
            let head = with(Shape::default(), |s| {
                let mut c = Clay::new(0.02, 0.0018);
                c.ball(v(0.0, 0.130, 0.0), v(0.080, 0.112, 0.096), iron).bone(v(0.0, -0.03, 0.01), v(0.0, 0.07, 0.0), 0.046, 0.046, iron);
                c.soft(0.012).ball(v(-0.030, 0.128, -0.100), v(0.018, 0.012, 0.018), VOID).cut().ball(v(0.030, 0.128, -0.100), v(0.018, 0.012, 0.018), VOID).cut();
                c.soft(0.002).slab(v(0.0, 0.13, -0.06), v(0.0045, 0.15, 0.09), 0.001, zed(0.04), VOID).cut();
                c.fire(0.0088, s);
            });
            Man::new(t, head, arm(iron, None, 1.12, 0.06, false), leg(iron, None, 1.12)).parts()
        }
        Kind::Sleepwalker => {
            let gown = Stain(0x68_62_56, 0.54);
            let t = with(Shape::default(), |s| {
                let mut c = Clay::new(0.035, 0.0035);
                c.robe(v(0.0, 0.34, 0.0), &[(0.0, 0.215), (0.40, 0.165), (0.85, 0.165), (1.02, 0.175)], 0.74, 0.12, 8.0, gown).bone(v(0.0, 1.475, 0.0), v(0.172, 1.395, 0.0), 0.046, 0.050, gown).bone(v(0.0, 1.475, 0.0), v(-0.172, 1.395, 0.0), 0.046, 0.050, gown).bone(v(0.0, 1.44, 0.0), v(0.0, 1.56, -0.01), 0.044, 0.040, CORPSE);
                c.fire(0.0165, s);
                s.skirt(v(0.0, 0.46, 0.0), 0.195, 0.145, v(0.0, -0.24, 0.0), 0.03, 0.7, gown.dim(0.8));
                s.rag(&[v(-0.06, 1.38, -0.130), v(0.05, 1.38, -0.132)], v(0.0, -0.52, -0.02), 0.6, DRIED);
            });
            let head = with(face(CORPSE, Sewn, 0.7), |s| {
                hair(s, 0.20, 0.0, Stain(0x2a_24_20, 0.4));
                // Bound, so as not to see where it is going.
                for i in 0..3 {
                    let y = 0.098 + i as f32 * 0.014;
                    let ring: Vec<_> = (0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; (v(a.cos() * 0.084, y + a.cos() * 0.006, a.sin() * 0.106 - 0.004), 0.0115) }).collect();
                    s.tube(&ring, 5, LINEN);
                }
            });
            Man::new(t, head, arm(CORPSE, Some(gown), 0.95, 0.075, false), leg(CORPSE, None, 0.9)).parts()
        }
        Kind::Neighbour => {
            // Everything about them is right except that there is nobody there.
            let head = with(Shape::default(), |s| {
                let mut c = Clay::new(0.022, 0.0010);
                c.ball(v(0.0, 0.140, 0.008), v(0.075, 0.098, 0.092), CORPSE).ball(v(0.0, 0.070, -0.035), v(0.050, 0.070, 0.050), CORPSE).bone(v(0.0, -0.03, 0.012), v(0.0, 0.06, 0.006), 0.044, 0.046, CORPSE);
                c.soft(0.02).ball(v(0.0, 0.112, -0.115), v(0.052, 0.012, 0.022), CORPSE.dim(0.5)).cut();
                c.fire(0.0088, s);
                hair(s, 0.10, 0.0, Stain(0x24_1c_18, 0.4));
                sewn(s, 0.045, 0.034, -0.088, 9);
            });
            Man::new(coat(Stain(0x3a_36_30, 0.5), 0.42, 0.4, 0.04), head, arm(CORPSE, Some(Stain(0x3a_36_30, 0.5)), 1.0, 0.06, true), leg(CORPSE, Some(ASH), 1.0)).lean(0.04).arm(Weapon::Axe).parts()
        }
        Kind::Taxman => {
            let head = with(Shape::default(), |s| {
                // A mask with a very small mouth.
                let mut c = Clay::new(0.016, 0.0012);
                c.egg(v(0.0, 0.092, -0.050), v(0.062, 0.115, 0.050), Quat::IDENTITY, Stain(0x7e_78_6a, 0.34)).ball(v(0.0, 0.12, 0.02), v(0.080, 0.100, 0.085), BLACK);
                c.bone(v(0.0, 0.115, -0.098), v(0.0, 0.020, -0.180), 0.014, 0.004, Stain(0x7e_78_6a, 0.34));
                c.soft(0.004);
                for x in [-1.0f32, 1.0] {
                    c.egg(v(x * 0.028, 0.122, -0.100), v(0.016, 0.0065, 0.03), zed(x * -0.4), VOID).cut();
                }
                c.fire(0.0085, s);
                let mut c = Clay::new(0.010, 0.002);
                c.lathe(v(0.0, 0.185, 0.005), &[(0.0, 0.215), (0.012, 0.205), (0.022, 0.095), (0.17, 0.082), (0.18, 0.070)], 1.0, BLACK);
                c.fire(0.0125, s);
                s.tube(&[(v(-0.04, -0.03, 0.05), 0.010), (v(0.05, 0.02, 0.09), 0.010)], 4, IRON);
            });
            let t = with(robes(BLACK, 0.5), |s| {
                let mut c = Clay::new(0.010, 0.002);
                c.lathe(v(0.0, 1.62, -0.02), &[(0.0, 0.115), (0.12, 0.125), (0.19, 0.150)], 0.95, BLACK).lathe(v(0.0, 1.66, -0.04), &[(0.0, 0.090), (0.18, 0.135)], 0.95, VOID).cut();
                c.fire(0.0135, s);
                for i in 0..6 {
                    let a = 3.6 + i as f32 * 0.42;
                    let p = v(a.cos() * 0.185, 1.02, a.sin() * 0.150);
                    s.chain(p, p - Vec3::Y * (0.10 + 0.03 * (i % 3) as f32), 0.0, IRON);
                    s.tube(&[(p - Vec3::Y * 0.12, 0.030), (p - Vec3::Y * 0.17, 0.034), (p - Vec3::Y * 0.20, 0.012)], 6, LEATHER);
                }
            });
            Robed::new(t, head, wide_sleeve(BLACK, GREY, 0.16)).parts()
        }
        Kind::Lamplighter => {
            // The lamp is where the head was. It is not out.
            let head = with(Shape::default(), |s| {
                let mut c = Clay::new(0.006, 0.0022);
                c.lathe(v(0.0, -0.05, 0.0), &[(0.0, 0.040), (0.05, 0.036), (0.06, 0.080), (0.085, 0.084)], 1.0, IRON).lathe(v(0.0, 0.235, 0.0), &[(0.0, 0.108), (0.02, 0.092), (0.08, 0.040), (0.11, 0.012)], 1.0, IRON);
                c.fire(0.0110, s);
                for i in 0..6 {
                    let a = i as f32 / 6.0 * TAU + 0.26;
                    s.tube(&[(v(a.cos() * 0.074, 0.03, a.sin() * 0.074), 0.0075), (v(a.cos() * 0.094, 0.14, a.sin() * 0.094), 0.0065), (v(a.cos() * 0.088, 0.245, a.sin() * 0.088), 0.0075)], 5, IRON);
                }
                s.join(&skull(BURNT, Open(0.03)), Transform::from_xyz(0.0, 0.040, 0.0).with_scale(Vec3::splat(0.66)));
                s.ember(v(0.0, 0.135, 0.0), 0.034, HOT);
                stare(s, 0.108, -0.055, 0.019, 0.010, 0xf4_b0_50);
            });
            let mut m = Man::new(coat(BLACK, 0.62, 0.6, 0.05), head, arm(GREY, Some(BLACK), 1.0, 0.06, true), leg(GREY, Some(BLACK), 0.95)).lean(0.05);
            let mut pole = Shape::default();
            pole.tube(&[(v(0.0, 0.0, 0.75), 0.013), (v(0.0, 0.0, -1.15), 0.014)], 6, HAFT);
            pole.bow(v(0.0, 0.0, -1.10), v(0.0, 0.05, -1.36), v(0.0, -0.13, -1.30), 0.012, 0.003, IRON);
            pole.flame(v(0.0, 0.01, -1.22), 0.12);
            give(&mut m.arms[1], &pole, 0.25);
            m.parts()
        }
        Kind::SaltNun => {
            let head = with(hood(Stain(0x2c_2b_30, 0.4), 0.9), |s| {
                s.join(&face(SALT, Sewn, 1.0), Transform::from_xyz(0.0, 0.0, -0.012).with_scale(Vec3::splat(0.92)));
                for i in 0..14 {
                    let a = i as f32 * 2.4;
                    let p = v(a.cos() * 0.10, 0.02 + (i as f32 / 14.0) * 0.22, a.sin() * 0.11 + 0.02);
                    s.tube(&[(p, 0.013), (p * v(1.35, 1.05, 1.35), 0.002)], 4, SALT);
                }
            });
            let t = with(robes(Stain(0x2c_2b_30, 0.4), 0.7), |s| {
                for i in 0..46 {
                    let a = i as f32 * 2.399;
                    let y = 0.05 + (i as f32 / 46.0).powf(1.7) * 1.55;
                    let r = 0.32 - y * 0.10;
                    let p = v(a.cos() * r, y, a.sin() * r * 0.8);
                    s.tube(&[(p * v(0.8, 1.0, 0.8), 0.020), (p * v(1.18, 1.0, 1.18) + v(0.0, 0.035, 0.0), 0.003)], 4, SALT.dim(0.8 + (i % 3) as f32 * 0.15));
                }
                s.rag(&[v(-0.10, 1.62, -0.140), v(0.10, 1.62, -0.140)], v(0.0, -0.80, -0.06), 0.4, SALT.dim(0.7));
            });
            Robed::new(t, head, wide_sleeve(Stain(0x2c_2b_30, 0.4), SALT, 0.10)).parts()
        }
        Kind::Hymnal => {
            // Bound in the congregation.
            let hide = Stain(0x54_3a_2e, 0.46);
            let mut t = Shape::default();
            t.tube(&[(v(0.0, 1.45, 0.04), 0.030), (v(0.0, 0.95, 0.04), 0.030)], 7, hide);
            t.join(&face(hide, Open(0.03), 0.9), Transform::from_xyz(0.0, 1.10, 0.02).with_scale(Vec3::splat(0.95)));
            for i in 0..11 {
                let x = (i as f32 - 5.0) * 0.026;
                t.tube(&[(v(x * 0.4, 0.96, 0.03), 0.011), (v(x, 0.72, 0.04 + (i as f32).sin() * 0.05), 0.008), (v(x * 1.5, 0.40 + (i % 3) as f32 * 0.08, 0.05), 0.001)], 4, GORE);
            }
            t.chain(v(-0.05, 1.42, 0.05), v(0.05, 0.98, 0.05), 0.0, IRON);
            let cover = |m: f32| with(Shape::default(), |s| {
                let mut c = Clay::new(0.008, 0.003);
                c.slab(v(m * 0.20, 0.0, 0.02), v(0.19, 0.27, 0.014), 0.010, Quat::from_rotation_y(m * 0.12), hide);
                c.fire(0.0135, s);
                for i in 0..5 {
                    let z = -0.008 - i as f32 * 0.012;
                    s.rag(&[v(m * 0.015, 0.24, z), v(m * (0.36 - i as f32 * 0.02), 0.24 - i as f32 * 0.01, z - 0.02 - i as f32 * 0.012)], v(m * 0.01, -0.48, 0.0), 0.35, LINEN.dim(0.9 - i as f32 * 0.08));
                }
                for (x, y) in [(0.36f32, 0.24f32), (0.36, -0.24)] {
                    s.tube(&[(v(m * x, y, 0.045), 0.020), (v(m * x, y, 0.0), 0.022)], 5, IRON);
                }
            });
            [limb(Vec3::ZERO, t), Limb::default(), limb(v(-0.025, 1.20, 0.0), cover(-1.0)), limb(v(0.025, 1.20, 0.0), cover(1.0)), Limb::default(), Limb::default()]
        }
        Kind::Choirling => {
            let head = with(sized(&face(Stain(0x78_70_66, 0.36), Open(0.050), 0.85), 0.96, Vec3::ZERO), |s| hair(s, 0.05, 0.0, HAIR));
            let mut p = child(Stain(0x70_68_5e, 0.38), LINEN.dim(0.85), head, 0.6);
            let mut c = Clay::new(0.004, 0.002);
            c.lathe(v(0.0, 0.875, 0.0), &[(0.0, 0.090), (0.02, 0.085)], 0.9, DRIED.dim(0.7));
            c.fire(0.010, &mut p[TRUNK].shape);
            p[TRUNK].shape.rag(&[v(-0.04, 0.88, -0.075), v(0.04, 0.88, -0.075)], v(0.0, -0.44, -0.05), 0.5, DRIED.dim(0.8));
            p
        }
        Kind::PillarSaint | Kind::Stillstone => {
            let saint = kind == Kind::PillarSaint;
            let mut t = Shape::default();
            let mut c = Clay::new(0.030, 0.0045);
            c.robe(v(0.0, 0.06, 0.0), &[(0.0, 0.240), (0.50, 0.185), (0.90, 0.155), (1.25, 0.180)], 0.80, 0.17, 7.0, STONE).ball(v(0.0, 1.32, 0.0), v(0.185, 0.165, 0.130), STONE).bone(v(0.0, 1.475, 0.0), v(0.185, 1.395, 0.0), 0.050, 0.054, STONE).bone(v(0.0, 1.475, 0.0), v(-0.185, 1.395, 0.0), 0.050, 0.054, STONE);
            c.soft(0.003).slab(v(0.08, 1.15, -0.12), v(0.006, 0.26, 0.10), 0.001, zed(0.5), VOID).cut().slab(v(-0.03, 0.80, -0.14), v(0.005, 0.20, 0.10), 0.001, zed(-0.4), VOID).cut();
            c.fire(0.0185, &mut t);
            let mut h = Shape::default();
            h.join(&face(STONE, if saint { Sewn } else { Open(0.045) }, if saint { 0.5 } else { 1.0 }), Transform::IDENTITY);
            h.rag(&[v(0.10, 0.14, -0.06), v(0.085, 0.24, 0.0), v(0.0, 0.265, 0.03), v(-0.085, 0.24, 0.0), v(-0.10, 0.14, -0.06)], v(0.0, -0.26, 0.09), 0.2, STONE.dim(0.8));
            for x in [-1.0f32, 1.0] {
                // It has been weeping, or something has.
                h.tube(&[(v(x * 0.030, 0.100, -0.092), 0.006), (v(x * 0.034, 0.040, -0.086), 0.005), (v(x * 0.032, -0.02, -0.064), 0.003)], 4, VOID);
            }
            if saint {
                for i in 0..11 {
                    let a = PI * (i as f32 / 10.0);
                    h.tube(&[(v(a.cos() * 0.13, 0.14 + a.sin() * 0.14, 0.05), 0.010), (v(a.cos() * 0.25, 0.14 + a.sin() * 0.27, 0.05), 0.003)], 4, IRON);
                }
                // Other hands, folded, that were never hers.
                for x in [-1.0f32, 1.0] {
                    t.join(&arm(STONE.dim(0.85), None, 0.8, 0.07, false), Transform::from_xyz(x * 0.15, 1.36, 0.06).with_rotation(Quat::from_rotation_y(x * -0.5) * ex(1.3) * zed(x * 0.5)));
                    t.join(&arm(STONE.dim(0.75), None, 0.8, 0.07, false), Transform::from_xyz(x * 0.14, 1.40, 0.10).with_rotation(Quat::from_rotation_y(x * 0.4) * ex(2.6)));
                }
            }
            let a = arm(STONE, Some(STONE.dim(0.9)), if saint { 1.35 } else { 1.0 }, if saint { 0.07 } else { 0.13 }, false);
            let mut m = Man::new(t, h, a, Shape::default());
            if saint {
                m = m.arm(Weapon::Mace).wide(0.24);
            }
            m.parts()
        }
        Kind::Ropejack => {
            let head = with(Shape::default(), |s| {
                // It was a long drop.
                s.join(&face(GREY, Open(0.03), 0.8), Transform::from_xyz(0.03, 0.03, 0.0).with_rotation(zed(-0.62) * ex(0.15)));
                s.bow(v(0.004, 0.030, -0.095), v(0.01, -0.02, -0.12), v(-0.01, -0.065, -0.095), 0.011, 0.007, GUM);
                for i in 0..4 {
                    noose(s, -0.035 + i as f32 * 0.014, 0.052 + (i % 2) as f32 * 0.004);
                }
                s.tube(&[(v(-0.055, 0.0, 0.03), 0.014), (v(-0.10, 0.14, 0.07), 0.013), (v(-0.09, 0.34, 0.10), 0.011), (v(-0.16, 0.42, 0.16), 0.010)], 5, ROPE);
            });
            let t = with(coat(Stain(0x2e_2a_28, 0.5), 0.38, 0.8, 0.10), |s| {
                for i in 0..7 {
                    let y = 1.02 + i as f32 * 0.058;
                    let r = 0.158 + (i as f32 * 0.5).sin() * 0.032;
                    let ring: Vec<_> = (0..=14).map(|k| { let a = k as f32 / 14.0 * TAU; (v(a.cos() * r, y + a.cos() * 0.03, -0.045 + a.sin() * r * 0.80), 0.0125) }).collect();
                    s.tube(&ring, 5, ROPE.dim(0.8 + (i % 2) as f32 * 0.2));
                }
            });
            let mut m = Man::new(t, head, arm(GREY, Some(Stain(0x2e_2a_28, 0.5)), 0.95, 0.09, false), leg(GREY, Some(ASH), 0.95)).lean(0.10);
            for a in &mut m.arms {
                a.tube(&[(WRIST, 0.030), (WRIST + v(0.0, 0.03, 0.0), 0.030)], 6, ROPE);
                a.tube(&[(WRIST + v(0.0, 0.0, 0.02), 0.012), (WRIST + v(0.03, -0.26, 0.06), 0.011), (WRIST + v(0.0, -0.46, 0.02), 0.009)], 5, ROPE);
            }
            m.arm(Weapon::Hooks).parts()
        }
        Kind::Gargoyle => {
            let head = with(hound(STONE, STONE, 0.045, false), |s| {
                for x in [-1.0f32, 1.0] {
                    s.bow(v(x * 0.045, 0.080, 0.0), v(x * 0.150, 0.150, 0.03), v(x * 0.130, 0.240, -0.06), 0.022, 0.003, STONE);
                    s.bow(v(x * 0.055, 0.040, 0.03), v(x * 0.150, 0.020, 0.08), v(x * 0.165, -0.050, 0.0), 0.018, 0.003, STONE.dim(0.8));
                }
            });
            beast(Hide { skin: STONE, bone: STONE.dim(0.8), ribs: false, head }, |s| {
                for x in [-1.0f32, 1.0] {
                    let root = v(x * 0.08, 0.92, -0.18);
                    let tips = [v(x * 0.42, 1.52, 0.18), v(x * 0.58, 1.18, 0.38), v(x * 0.46, 0.86, 0.46)];
                    for t in tips {
                        s.tube(&[(root, 0.026), (root.lerp(t, 0.5) + v(0.0, 0.10, 0.0), 0.018), (t, 0.004)], 5, STONE);
                    }
                    for w in tips.windows(2) {
                        let top: Vec<_> = (0..=5).map(|i| root.lerp(w[0], 0.15 + i as f32 / 5.0 * 0.85)).collect();
                        s.rag(&top, (w[1] - w[0]) * 0.9, 0.35, STONE.dim(0.7));
                    }
                }
            })
        }
        Kind::Clapper => {
            let head = with(sized(&bell(0.44, VERDIGRIS), 1.0, v(0.0, 0.38, 0.0)), |s| {
                // Someone is still in there, from the teeth up.
                s.join(&skull(OLD, Open(0.045)), Transform::from_xyz(0.0, -0.09, -0.01));
                s.tube(&[(v(0.0, -0.10, 0.01), 0.050), (v(0.0, 0.0, 0.0), 0.036)], 7, GREY);
                s.tube(&[(v(-0.06, 0.40, 0.0), 0.020), (v(0.0, 0.46, 0.0), 0.022), (v(0.06, 0.40, 0.0), 0.020)], 6, IRON);
            });
            let t = with(torso(GREY, 1.0, 0.06), |s| {
                s.skirt(v(0.0, 0.94, 0.0), 0.17, 0.14, v(0.0, -0.56, 0.0), 0.03, 0.6, LEATHER);
                s.chain(v(-0.20, 1.46, -0.10), v(0.16, 0.96, -0.17), 0.02, IRON).chain(v(0.20, 1.46, -0.10), v(-0.16, 0.96, -0.17), 0.02, IRON);
            });
            let mut m = Man::new(t, head, arm(GREY, None, 1.42, 0.055, true), leg(GREY, Some(LEATHER), 1.2)).wide(0.245);
            let mut tongue = Shape::default();
            tongue.tube(&[(v(0.0, 0.0, 0.18), 0.020), (v(0.0, 0.0, -0.55), 0.024)], 7, IRON);
            let mut c = Clay::new(0.03, 0.005);
            c.ball(v(0.0, 0.0, -0.66), v(0.115, 0.115, 0.150), IRON).ball(v(0.0, 0.0, -0.82), v(0.045, 0.045, 0.07), IRON);
            c.fire(0.017, &mut tongue);
            give(&mut m.arms[1], &tongue, -0.35);
            m.parts()
        }
        Kind::Tongueless => {
            let mask = Stain(0x80_78_6a, 0.32);
            let head = with(Shape::default(), |s| {
                let mut c = Clay::new(0.018, 0.0014);
                c.egg(v(0.0, 0.125, -0.012), v(0.076, 0.168, 0.086), ex(0.05), mask);
                c.soft(0.010);
                // Where the eyes would be it is quite smooth. The mouth goes most of the way up.
                c.slab(v(0.0, 0.095, -0.115), v(0.0060, 0.110, 0.050), 0.004, Quat::IDENTITY, GORE).cut();
                c.fire(0.0088, s);
                for i in 0..9 {
                    let y = 0.005 + i as f32 * 0.023;
                    let z = -0.088 + ((y - 0.10) * 3.2).powi(2) * 0.10;
                    s.tube(&[(v(-0.026, y + 0.006, z + 0.006), 0.0036), (v(0.0, y, z - 0.008), 0.0040), (v(0.026, y - 0.006, z + 0.006), 0.0036)], 4, HAIR);
                }
                s.rag(&[v(0.09, 0.12, -0.03), v(0.07, 0.27, 0.0), v(0.0, 0.305, 0.02), v(-0.07, 0.27, 0.0), v(-0.09, 0.12, -0.03)], v(0.0, -0.62, 0.13), 0.7, BLACK);
            });
            Robed::new(robes(BLACK, 1.0), head, wide_sleeve(BLACK, mask.dim(0.8), 0.19)).parts()
        }
        Kind::Hushling => hole(false),
        Kind::Nothing => hole(true),
        Kind::LateShadow | Kind::OtherHesk | Kind::FifthDelver => {
            let (cloth, skin) = match kind {
                Kind::LateShadow => (Stain(0x0a_09_0d, 0.3), Stain(0x0c_0b_10, 0.3)),
                Kind::OtherHesk => (Stain(0x3a_36_32, 0.5), GREY),
                _ => (Stain(0x26_24_2b, 0.5), OLD),
            };
            let head = match kind {
                Kind::OtherHesk => with(Shape::default(), |s| {
                    // His hair, his beard, and in between them a hole.
                    let mut c = Clay::new(0.02, 0.002);
                    c.ball(v(0.0, 0.140, 0.010), v(0.080, 0.095, 0.092), skin).ball(v(0.0, 0.070, -0.035), v(0.054, 0.075, 0.052), skin).bone(v(0.0, -0.03, 0.012), v(0.0, 0.06, 0.006), 0.044, 0.046, skin);
                    c.soft(0.010).egg(v(0.0, 0.105, -0.092), v(0.044, 0.068, 0.060), Quat::IDENTITY, VOID).cut();
                    c.fire(0.0088, s);
                    hair(s, 0.15, 0.0, Stain(0x5a_56_50, 0.4));
                    for i in 0..13 {
                        let x = (i as f32 - 6.0) * 0.0085;
                        s.tube(&[(v(x, 0.030, -0.085 + x * x * 6.0), 0.0085), (v(x * 0.7, -0.09 - (0.05 - x.abs()) * 0.6, -0.082), 0.001)], 4, Stain(0x5a_56_50, 0.4));
                    }
                }),
                Kind::LateShadow => with(hood(cloth, 1.0), |s| stare(s, 0.112, -0.060, 0.026, 0.0045, 0xb0_b8_c4)),
                _ => over(hood(cloth, 0.8), &sized(&skull(OLD, Open(0.02)), 0.95, v(0.0, 0.0, -0.015))),
            };
            let mut m = Man::new(coat(cloth, 0.55, 0.8, 0.06), head, if kind == Kind::FifthDelver { over(bone_arm(OLD, 0.05), &arm(OLD, Some(cloth), 0.9, 0.05, true)) } else { arm(skin, Some(cloth), 1.0, 0.06, true) }, leg(skin, Some(cloth), 1.0)).lean(0.06);
            if kind == Kind::LateShadow {
                m = m.arm(Weapon::Sword);
            } else {
                regalia::hold(&mut m.arms[1], steel::weapon(Weapon::Sword), -0.35, skin, false);
                let lamp = steel::hand_lamp(kind == Kind::OtherHesk);
                regalia::hold(&mut m.arms[0], lamp, 0.0, skin, true);
            }
            m.parts()
        }
        Kind::Pallbearer => {
            let t = with(coat(BLACK, 0.55, 0.6, 0.20), |s| {
                // It has not been told it may put it down.
                let mut coffin = Shape::default();
                let mut c = Clay::new(0.006, 0.0035);
                let turn = ex(0.30) * zed(0.10);
                let at = v(0.0, 1.38, 0.20);
                c.slab(at, v(0.200, 0.560, 0.095), 0.012, turn, HAFT).slab(at + turn * v(0.0, 0.10, 0.085), v(0.150, 0.420, 0.030), 0.010, turn, HAFT.dim(1.2));
                c.fire(0.0215, &mut coffin);
                for y in [-0.40f32, 0.0, 0.40] {
                    coffin.tube(&[(at + turn * v(-0.21, y, 0.0), 0.014), (at + turn * v(-0.21, y, 0.10), 0.012), (at + turn * v(0.21, y, 0.10), 0.012), (at + turn * v(0.21, y, 0.0), 0.014)], 5, IRON);
                }
                s.chain(v(-0.17, 1.50, -0.20), v(0.15, 1.05, -0.17), 0.02, IRON).chain(v(0.17, 1.50, -0.20), v(-0.15, 1.05, -0.17), 0.02, IRON);
                coffin.join(&arm(GREY, None, 0.8, 0.09, false), Transform::from_translation(at + turn * v(0.17, 0.30, 0.05)).with_rotation(zed(0.35)));
                s.join(&coffin.carried(), Transform::IDENTITY);
            });
            let head = with(hood(BLACK, 1.0), |s| { s.rag(&[v(-0.075, 0.19, -0.095), v(0.0, 0.215, -0.120), v(0.075, 0.19, -0.095)], v(0.0, -0.34, -0.03), 0.5, Stain(0x24_22_28, 0.4)); });
            Man::new(t, head, arm(GREY, Some(BLACK), 1.35, 0.06, true), leg(GREY, Some(BLACK), 1.2)).lean(0.20).wide(0.245).arm(Weapon::Mace).parts()
        }
        Kind::Candlewight => {
            let mut t = Shape::default();
            let mut c = Clay::new(0.05, 0.005);
            c.egg(v(0.0, 1.12, 0.0), v(0.130, 0.185, 0.100), ex(0.15), WAX).bone(v(-0.13, 1.25, 0.0), v(0.13, 1.25, 0.0), 0.040, 0.040, WAX).bone(v(0.0, 1.0, 0.0), v(0.0, 0.76, 0.04), 0.085, 0.045, WAX);
            for i in 0..12 {
                let a = i as f32 * 2.4;
                let r = 0.02 + (i % 3) as f32 * 0.035;
                c.soft(0.02).bone(v(a.cos() * (r + 0.02), 0.86, a.sin() * (r + 0.01)), v(a.cos() * r, 0.62 - (i % 4) as f32 * 0.10, a.sin() * r), 0.020, 0.005, WAX);
            }
            c.fire(0.0165, &mut t);
            let mut h = Shape::default();
            h.join(&face(WAX, Open(0.045), 1.0), Transform::IDENTITY);
            for i in 0..8 {
                let a = i as f32 * 2.4;
                let r = 0.024 + (i as f32 / 8.0) * 0.050;
                candle(&mut h, v(a.cos() * r, 0.205 - r * 0.45, 0.015 + a.sin() * r), 0.055 + (i % 3) as f32 * 0.032, i % 3 != 1);
            }
            for i in 0..9 {
                let a = i as f32 * 0.75;
                h.tube(&[(v(a.cos() * 0.072, 0.17, 0.012 + a.sin() * 0.088), 0.010), (v(a.cos() * 0.080, 0.10 - (i % 3) as f32 * 0.03, 0.010 + a.sin() * 0.098), 0.012)], 4, WAX.dim(1.1));
            }
            let a = with(Shape::default(), |s| {
                s.tube(&[(Vec3::ZERO, 0.036), (v(0.0, -0.24, 0.03), 0.026), (v(0.0, -0.42, -0.08), 0.022), (v(0.0, -0.52, -0.11), 0.018)], 6, WAX);
                candle(s, v(0.0, -0.46, -0.115), 0.09, true);
            });
            [limb(Vec3::ZERO, t), limb(v(0.0, 1.29, -0.03), h), limb(v(-0.155, 1.25, 0.0), a.clone()), limb(v(0.155, 1.25, 0.0), a), Limb::default(), Limb::default()]
        }
        Kind::HollowSquire => Man::new(plate(RUST.dim(0.95), DRIED.dim(0.8)), helm(Stain(0x40_3a_38, 0.5), true), plate_arm(Stain(0x40_3a_38, 0.5)), plate_leg(RUST.dim(0.95))).wide(0.232).arm(Weapon::Sword).shield().parts(),
        Kind::HungryChest => {
            let flesh = Stain(0x46_1c_1a, 0.44);
            let mut b = Shape::default();
            let mut c = Clay::new(0.008, 0.004);
            c.slab(v(0.0, 0.23, 0.0), v(0.41, 0.21, 0.26), 0.02, Quat::IDENTITY, HAFT).slab(v(0.0, 0.40, 0.0), v(0.35, 0.16, 0.205), 0.03, Quat::IDENTITY, flesh).cut();
            for x in [-0.30f32, 0.30] {
                c.slab(v(x, 0.23, 0.0), v(0.034, 0.218, 0.272), 0.008, Quat::IDENTITY, IRON);
            }
            c.fire(0.0215, &mut b);
            let mut l = Shape::default();
            let mut c = Clay::new(0.012, 0.004);
            c.egg(v(0.0, 0.03, -0.27), v(0.42, 0.20, 0.29), Quat::IDENTITY, HAFT).slab(v(0.0, -0.20, -0.27), v(0.6, 0.20, 0.5), 0.01, Quat::IDENTITY, flesh).cut().ball(v(0.0, 0.0, -0.27), v(0.34, 0.12, 0.22), flesh).cut();
            c.fire(0.0215, &mut l);
            for i in 0..22 {
                let a = PI * (i as f32 + 0.5) / 22.0;
                let (x, z) = (a.cos() * 0.37, -a.sin() * 0.235);
                b.tube(&[(v(x, 0.42, z - 0.015), 0.015), (v(x * 0.96, 0.51 + (i % 3) as f32 * 0.016, z - 0.01), 0.001)], 4, BONE);
                l.tube(&[(v(x, 0.0, z - 0.28), 0.015), (v(x * 0.96, -0.10 - (i % 4) as f32 * 0.012, z - 0.275), 0.001)], 4, BONE.dim(0.9));
            }
            // It has a great deal of tongue, and arms it took from the last one.
            b.tube(&[(v(0.0, 0.32, 0.05), 0.070), (v(0.03, 0.44, -0.16), 0.060), (v(0.0, 0.42, -0.36), 0.048), (v(-0.06, 0.22, -0.46), 0.032), (v(-0.02, 0.06, -0.52), 0.008)], 8, Stain(0x5a_20_20, 0.34));
            b.ember(v(0.0, 0.40, 0.06), 0.02, DULL);
            for x in [-1.0f32, 1.0] {
                b.join(&arm(GREY, None, 0.8, 0.11, false), Transform::from_xyz(x * 0.42, 0.32, -0.02).with_rotation(Quat::from_rotation_y(x * -0.35) * ex(0.95) * zed(x * 0.45)));
            }
            let f = arm(GREY, None, 0.8, 0.07, false).moved(Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::splat(0.40)));
            [limb(Vec3::ZERO, b), limb(v(0.0, 0.44, 0.27), l), Limb::default(), Limb::default(), limb(v(-0.28, 0.12, 0.0), f.clone()), limb(v(0.28, 0.12, 0.0), f)]
        }
        Kind::Choirless => {
            let gold = Stain(0x94_64_32,0.24);
            let wine = Stain(0x49_0e_14,0.34);
            let parchment = Stain(0x7f_65_47,0.32);
            let mut t = bones(BONE.dim(0.8),0.08);
            // A dark habit shows through the open fronts of the processional cope.
            t.skirt(v(0.0,1.48,0.0),0.206,0.15,v(0.0,-1.49,0.0),0.055,0.12,wine.dim(0.36));
            let braid = gold.dim(0.79);
            for side in [-1.0f32,1.0] {
                let p = |x,y,z| v(side*x,y,z);
                // Long narrow pleats fall from the shoulders, splitting into separate tails.
                for layer in 0..3 {
                    let n = layer as f32;
                    let mut high = Vec::new();
                    let mut mid = Vec::new();
                    let mut low = Vec::new();
                    for j in 0..=48 {
                        let u = j as f32 / 48.0;
                        let fold = (u*TAU*6.0+n).sin();
                        let fray = (u*129.0+side+n).sin().abs();
                        let notch = if (j+3*layer)%11==0 {0.21} else {0.0};
                        let reach = 0.715 - 0.142*n;
                        high.push(p(0.063+u*0.21,1.51-0.12*u,-0.16+0.32*u));
                        mid.push(p(0.065+u*(0.421-0.082*n),0.78+0.15*u,-0.19-0.026*n+0.38*u+0.034*fold));
                        low.push(p(0.098+u*reach-0.051*n,0.012+0.059*fray+0.037*(fold+1.0)+notch+u*u*(0.071-0.033*n),-0.207-0.03*n+u*0.56+0.06*fold));
                    }
                    let dye = wine.dim(0.93+0.165*n);
                    t.sheet(&high,&mid,dye);
                    t.sheet(&mid,&low,dye);
                    for j in (5..46).step_by(8) {
                        t.rag(&low[j..j+3],p(0.024,-0.136,0.042),0.68,dye);
                    }
                }
                // Peaked layered shoulders, each with a broken border of old gold.
                for i in 0..3 {
                    let n = i as f32;
                    let mut ridge = Vec::new();
                    let mut border = Vec::new();
                    for j in 0..=24 {
                        let u = j as f32/24.0;
                        let peak = (PI*u).sin();
                        let z = -0.304+u*0.505+0.012*(u*27.0).sin();
                        ridge.push(p(0.056+0.177*peak,1.515-0.147*n+0.08*peak,z*0.76));
                        border.push(p(0.105+(0.452+0.105*n)*peak,1.223-0.241*n+0.244*peak+0.081*(u*PI*5.0).sin(),z+0.036*n));
                    }
                    t.sheet(&ridge,&border,wine.dim(1.33-0.231*n));
                    t.tube(&border.iter().map(|&a|(a,0.007)).collect::<Vec<_>>(),4,braid);
                    for j in (1..23).step_by(2) {
                        t.tube(&[(border[j],0.008),(border[j].lerp(ridge[j],0.18),0.001)],4,gold);
                    }
                    t.rag(&border[10..22],p(0.108,-0.42,0.06),0.71,wine.dim(0.84));
                }
                let collar = [p(0.04,1.42,-0.219),p(0.20,1.56,-0.168),p(0.341,1.70,0.04),p(0.165,1.60,0.16)];
                t.sheet(&collar,&collar.map(|a|a-Vec3::Y*0.24),wine);
                t.tube(&collar.map(|a|(a,0.009)),5,gold);
                // The two embroidered stoles hang straight over the open coat.
                let at = |u:f32,f:f32|p(0.092+0.077*f+0.024*(f*6.0).sin()+u,1.402-1.326*f,-0.311-0.028*f);
                let band = |u| (0..=24).map(|i|at(u,i as f32/24.0)).collect::<Vec<_>>();
                t.sheet(&band(-0.067),&band(0.067),parchment.dim(0.89));
                for u in [-0.063,0.063] {
                    t.tube(&band(u).iter().map(|&a|(a,0.006)).collect::<Vec<_>>(),4,braid);
                }
                for i in 0..5 {
                    let f = 0.305+0.147*i as f32;
                    let stitch = |u,h|at(u,f+h)-Vec3::Z*0.009;
                    t.tube(&[(stitch(0.0,-0.067),0.002),(stitch(0.0,0.0),0.006),(stitch(0.0,0.064),0.002)],4,wine);
                    for x in [-1.0,1.0] {
                        for y in [-0.024,0.012,0.042] {
                            t.tube(&[(stitch(0.0,y),0.005),(stitch(0.032*x,y-0.018),0.003),(stitch(0.043*x,y-0.036),0.001)],4,wine);
                        }
                    }
                }
                t.rag(&[at(-0.061,1.0),at(0.061,1.0)],v(0.0,-0.082,0.0),0.58,braid);
            }
            // His office is a punishment. The iron mitre is nailed to the jaw.
            let iron = Stain(0x43_39_35,0.30);
            let ivory = Stain(0xa1_88_67,0.33);
            let mut head = skull(ivory,Mouth::Wired).moved(Transform::from_scale(v(1.20,1.44,1.13)));
            let mut hood = Clay::new(0.012,0.003);
            hood.egg(v(0.0,0.151,0.063),v(0.159,0.228,0.185),ex(0.11),BLACK);
            hood.egg(v(0.0,0.079,-0.112),v(0.118,0.192,0.15),ex(0.11),VOID).cut();
            hood.fire(0.012,&mut head);
            let mut sockets = Clay::new(0.007,0.001);
            for x in [-1.0,1.0] {
                let p = |u,h,z|v(x*u,h,z);
                let brim = [p(0.0,0.159,-0.162),p(0.086,0.20,-0.135),p(0.149,0.149,-0.04),p(0.142,0.176,0.114),p(0.0,0.184,0.189)];
                let crest = [p(0.0,0.487,-0.031),p(0.077,0.61,-0.015),p(0.153,0.411,0.012),p(0.122,0.497,0.093),p(0.0,0.466,0.122)];
                head.sheet(&brim,&crest,wine.dim(0.48));
                head.tube(&brim.map(|q|(q,0.015)),6,iron);
                for i in 1..4 {
                    let a = brim[i];
                    let b = crest[i];
                    head.tube(&[(a,0.022),(a.lerp(b,0.63),0.013),(b,0.002)],5,gold);
                }
                for i in 0..4 {
                    let n = i as f32;
                    let a = p(0.109+0.01*n,0.172,-0.1+n*0.067);
                    head.bow(a,a+p(0.068,0.186,0.012),a+p(0.072+n*0.033,0.385-n*0.068,0.076),0.021,0.001,iron);
                }
                // Deep sockets under the visor. The mouth is pinned behind long bone splints.
                head.tube(&[(p(0.0,0.153,-0.138),0.014),(p(0.078,0.203,-0.119),0.024),(p(0.12,0.15,-0.069),0.018)],5,iron);
                head.tube(&[(p(0.011,0.129,-0.122),0.014),(p(0.063,0.151,-0.118),0.021)],6,VOID);
                head.ember(p(0.041,0.135,-0.137),0.0049,0xff_43_17);
                // Each splint begins inside the cheek and emerges through a common jaw ridge.
                sockets.bone(p(0.0,0.076,-0.102),p(0.049,0.086,-0.097),0.022,0.024,ivory.dim(0.68));
                sockets.bone(p(0.049,0.086,-0.097),p(0.083,0.119,-0.048),0.024,0.014,ivory.dim(0.68));
                // The teeth have broken at different heights. The outer pair hook back under the chin.
                let lengths = if x < 0.0 { [0.225,0.118,0.186,0.093] } else { [0.192,0.145,0.112,0.171] };
                for (i, length) in lengths.into_iter().enumerate() {
                    let n = i as f32;
                    let root = p(0.057-0.015*n,0.097-0.007*n,-0.091-0.003*n);
                    let lip = p(0.059-0.015*n,0.061-0.005*n,-0.118-0.004*n);
                    let bend = [0.026,0.005,0.009,-0.002][i];
                    let kink = lip + p(bend,-length*0.34,-0.022-n*0.004);
                    let tip = lip + p([0.001,-0.017,0.002,-0.013][i],-length,0.02+0.01*x);
                    head.tube(&[(root,0.009),(lip,0.0125),(kink,0.0075),
                        (tip.lerp(kink,0.46)+p(0.005,0.0,-0.012),0.0038),(tip,0.0003)],6,ivory.dim(0.88+0.04*n));
                }
                head.bow(p(0.064,0.10,-0.072),p(0.143,0.062,-0.138),p(0.112,-0.051,-0.19),0.015,0.001,iron);
                head.rag(&[p(0.085,0.188,-0.109),p(0.148,0.213,0.0),p(0.125,0.198,0.117)],p(0.089,-0.568,-0.033),0.44,BLACK);
                // Iron fins run along the raised shoulders.
                for i in 0..5 {
                    let n = i as f32;
                    let a = p(0.16+0.069*n,1.501-0.022*n,-0.053+n*0.018);
                    let b = a+p(0.08+0.026*n,0.325-0.049*n,0.086);
                    t.tube(&[(a-Vec3::Y*0.09,0.06),(a,0.045),(b,0.001)],5,iron);
                    t.tube(&[(a-Vec3::Z*0.047,0.008),(b,0.001)],4,gold);
                }
                t.chain(p(0.39,1.431,-0.238),p(0.0,1.115,-0.39),0.035,iron.dim(1.7));
                t.chain(p(0.32,1.477,-0.284),p(0.0,1.209,-0.39),0.021,gold);
            }
            sockets.fire(0.004,&mut head);
            head.tube(&[(v(0.0,0.16,-0.16),0.004),(v(0.0,0.264,-0.137),0.018),(v(0.0,0.664,-0.015),0.001)],5,gold);
            head.tube(&[(v(-0.065,0.334,-0.118),0.003),(v(0.0,0.334,-0.123),0.011),(v(0.065,0.334,-0.118),0.003)],4,gold);
            let head = head.moved(Transform::from_xyz(0.0,0.002,-0.046).with_rotation(ex(-0.295)*zed(-0.125)));
            let mut m = Man::new(t,head,bone_arm(ivory,0.16),bone_leg(BONE.dim(0.7))).lean(0.179).wide(0.313);
            // Neither hand should retain the default spread fingers.
            m.arms = [bone_forearm(ivory).moved(Transform::from_scale(v(-1.0,1.0,1.0))), bone_forearm(ivory)];
            // The hand that takes tongues.
            for i in 0..4 {
                let x = (i as f32 - 1.5)*0.026;
                let knuckle = WRIST + v(x,-0.106,-0.093);
                let nail = knuckle+v(x*0.95,-0.116+x.abs(),-0.061);
                m.arms[0].tube(&[(WRIST,0.013),(knuckle,0.011),(nail,0.009),(nail+v(0.012,-0.085,0.047),0.001)],5,ivory);
            }
            for arm in &mut m.arms {
                arm.tube(&[(Vec3::ZERO,0.103),(v(0.0,-0.29,0.038),0.099),(v(0.0,-0.452,-0.058),0.133)],10,wine.dim(0.77));
                let rim:Vec<_> = (0..=16).map(|i| {
                    let a = i as f32*TAU/16.0;
                    v(0.136*a.cos(),-0.453+0.077*a.sin(),-0.058+0.127*a.sin())
                }).collect();
                arm.tube(&rim.iter().map(|&a|(a,0.009)).collect::<Vec<_>>(),5,gold);
                arm.rag(&rim[..9],v(0.0,-0.525,0.096),0.54,wine);
            }
            let mut crook = Shape::default();
            let shaft = |h: f32|v(0.0,0.0,-h);
            crook.tube(&[(shaft(-0.94),0.012),(shaft(-0.80),0.031),(shaft(0.67),0.028),(shaft(1.39),0.042),(shaft(1.555),0.001)],7,iron);
            for h in [-0.81,-0.19,0.13,0.69,0.745,1.21,1.311] {
                crook.tube(&[(shaft(h),0.045),(shaft(h+0.026),0.043)],7,gold);
            }
            // A bell hung inside the hook of the crozier.
            let edge = [shaft(0.91),v(0.122,0.0,-1.238),v(0.329,0.0,-1.31),v(0.503,0.0,-1.08),v(0.475,0.0,-0.711)];
            let hollow = [shaft(0.91),v(0.108,0.0,-1.026),v(0.274,0.0,-1.112),v(0.402,0.0,-1.0),edge[4]];
            for sign in [-1.0,1.0] {
                let bevel:Vec<_> = edge.iter().zip(hollow).map(|(&a,b)|a.lerp(b,0.46)+Vec3::Y*(sign*0.037)).collect();
                crook.sheet(&edge,&bevel,iron);
                crook.sheet(&bevel,&hollow,STEEL);
            }
            crook.tube(&edge.map(|a|(a,0.009)),5,gold);
            crook.chain(v(0.253,0.0,-1.158),v(0.253,0.0,-0.93),0.0,BRONZE);
            crook.join(&bell(0.193,BRONZE.dim(1.5)),Transform::from_xyz(0.253,0.0,-0.93).with_rotation(ex(-FRAC_PI_2)));
            let tilt = 0.1;
            clasp(&mut crook,tilt,ivory);
            give(&mut m.arms[1], &crook, tilt);
            m.parts()
        }
        Kind::Ferrywife => {
            let shroud = Stain(0x24_40_43,0.41);
            let weed = Stain(0x13_24_23,0.43);
            let salt = Stain(0x98_a6_95,0.24);
            let hemp = Stain(0x78_62_40,0.44);
            let patina = Stain(0x48_74_6a,0.34);
            // The jaw has stretched out of its sockets. Short rows of pike teeth line the opening.
            let mut head = Shape::default();
            let mut flesh = Clay::new(0.009,0.002);
            flesh.ball(v(0.0,0.14,0.012),v(0.094,0.121,0.104),salt);
            flesh.egg(v(0.0,0.03,-0.042),v(0.068,0.137,0.061),ex(0.1),salt);
            flesh.bone(v(0.0,0.14,-0.08),v(0.0,0.086,-0.118),0.012,0.009,salt);
            for x in [-1.0,1.0] {
                flesh.bone(v(x*0.024,0.087,-0.085),v(x*0.081,0.106,-0.032),0.015,0.016,salt);
                flesh.bone(v(x*0.067,0.074,-0.03),v(x*0.031,-0.092,-0.066),0.016,0.012,salt);
                flesh.egg(v(x*0.039,0.127,-0.088),v(0.031,0.024,0.031),zed(0.24*x),VOID).cut();
            }
            flesh.egg(v(0.0,-0.008,-0.092),v(0.042,0.079,0.056),ex(0.04),VOID).cut();
            // A lip inside the rim of the mouth seats the roots even at the thin chin.
            for sign in [-1.0,1.0] {
                let lip = |u: f32|v(u,-0.008+sign*(0.081*(1.0-u*u*540.0).sqrt()+0.006),-0.083);
                for j in -4..4 {
                    flesh.bone(lip(j as f32*0.008),lip((j+1) as f32*0.008),0.009,0.009,salt.dim(0.77));
                }
            }
            flesh.fire(0.0054,&mut head);
            for x in [-1.0,1.0] {
                head.tube(&[(v(x*0.036,0.118,-0.061),0.018),(v(x*0.041,0.135,-0.068),0.016)],7,VOID);
                head.ember(v(x*0.04,0.126,-0.082),0.0047,0x92_db_ca);
                for i in 0..4 {
                    let u = 0.005+0.009*i as f32;
                    let h = 0.081*(1.0-u*u*540.0).sqrt();
                    for sign in [-1.0,1.0] {
                        let root = v(x*u,-0.008+sign*(h+0.006),-0.083);
                        let length = 0.031+0.021*(i as f32*2.1+sign+x).sin().abs();
                        head.tube(&[(root,0.0045),(root+v(0.0,-sign*0.014,-0.015),0.004),
                            (root+v(-x*0.005,-sign*length,-0.006),0.0005)],5,BONE.dim(1.4));
                    }
                }
            }
            hair(&mut head,0.66,0.0,weed);
            // Wet hair parts in a low point and is knotted around the base of the bone comb.
            let mut locks = Clay::new(0.011,0.002);
            locks.egg(v(0.0,0.207,0.026),v(0.113,0.082,0.116),ex(-0.19),weed);
            for x in [-1.0,1.0] {
                let peak = v(0.0,0.184,-0.088);
                let temple = v(x*0.079,0.202,-0.061);
                locks.bone(peak,temple,0.017,0.032,weed);
                locks.bone(temple,v(x*0.106,0.102,-0.012),0.033,0.024,weed);
                for j in 0..4 {
                    let f = j as f32;
                    let a = v(x*(0.012+0.016*f),0.206,-0.083+0.003*f);
                    head.bow(a,a+v(-x*0.027,-0.047,-0.026),a+v(x*0.008,-0.137+0.019*f,-0.034),0.005,0.0006,weed);
                }
            }
            locks.fire(0.010,&mut head);
            // A shipwreck veil of streaming kelp, caught on the ribs of a drowned fish.
            for x in [-1.0,1.0] {
                let p = |u,y,z|v(x*u,y,z);
                for i in 0..15 {
                    let k = i as f32;
                    let phase = k*2.39+x;
                    let root = p(0.053,0.194,0.003);
                    let brow = p(0.09+k*0.004,0.132,-0.071+0.012*k);
                    let curl = p(0.22+0.15*phase.sin(),-0.159,-0.055+0.015*k);
                    let end = p(0.35+0.24*phase.sin(),-0.88+0.23*phase.cos(),0.13+0.14*phase.sin());
                    head.tube(&[(root,0.022),(brow,0.019),(curl,0.014),(end.lerp(curl,0.44)+p(0.093,0.0,0.02),0.009),(end,0.001)],5,weed.dim(1.41+0.56*phase.cos()));
                }
                let mut roots = Vec::new();
                let mut web = Vec::new();
                for i in 0..7 {
                    let f = i as f32/6.0;
                    let root = p(0.032+0.046*f,0.21-0.086*f,-0.013);
                    let tip = p(0.105+0.343*f,0.471-0.29*f+0.047*(f*17.0+x).sin(),0.127);
                    let joint = root.lerp(tip,0.53)+p(0.04,0.015,0.0);
                    roots.push(root);
                    web.push(joint);
                    head.tube(&[(root,0.016),(joint,0.01),(tip,0.001)],5,OLD.dim(1.39));
                    if i%2==1 {
                        head.bow(joint,joint+p(0.02,-0.12,-0.013),joint+p(0.046,-0.228,0.01),0.006,0.001,patina);
                    }
                }
                head.sheet(&roots,&web,shroud);
            }
            let head = head.moved(Transform::from_xyz(0.0,0.0,-0.123).with_rotation(zed(0.166)*ex(-0.18)));
            let mut t = robes(shroud,0.85);
            for side in [-1.0,1.0] {
                for layer in 0..3 {
                    let n = layer as f32;
                    let mut top = Vec::new();
                    let mut waist = Vec::new();
                    let mut hem = Vec::new();
                    for i in 0..=36 {
                        let u = i as f32/36.0;
                        let wave = (u*32.0+n).sin();
                        top.push(v(side*(0.037+0.189*u),1.585-0.082*u,-0.142+0.272*u));
                        waist.push(v(side*(0.089+u*(0.26-0.031*n)),1.10+wave*0.037,-0.17+0.35*u+0.034*wave));
                        let torn = 0.094*(i as f32*2.84+side).sin()+if i%5==1 {0.177} else {0.0};
                        hem.push(v(side*(0.122+(0.554-0.096*n)*u)+0.138*u,0.036+0.135*n+0.315*u+torn,-0.288+0.586*u+0.068*wave));
                    }
                    t.sheet(&top,&waist,weed);
                    t.sheet(&waist,&hem,shroud.dim(1.08+n*0.36));
                    for j in (2..34).step_by(6) {
                        t.rag(&hem[j..j+3],v(0.078,-0.22,0.036),0.59,weed);
                    }
                }
            }
            // A fishing net cinched around the dead, with a rope bridle over each shoulder.
            let knot = |u:f32,f:f32|v(u*(0.239+0.086*f),1.34-0.61*f+0.143*u*u-0.088*u,-0.25-0.129*f+0.155*u*u);
            for side in [-1.0,1.0] {
                let shoulder = v(side*0.198,1.57,-0.065);
                t.tube(&[(v(side*0.159,1.52,0.055),0.024),(shoulder,0.021),(knot(side,0.0),0.019),(knot(side,1.0),0.015)],6,hemp);
                for i in 0..6 {
                    let a = shoulder.lerp(knot(side,0.0),i as f32*0.16);
                    t.tube(&[(a,0.025),(a+v(0.0,-0.011,-0.006),0.025)],6,patina);
                }
            }
            for j in 0..=8 {
                let f = j as f32/8.0;
                let band:Vec<_> = (0..=16).map(|i|(knot(i as f32/8.0-1.0,f),if j==0||j==8 {0.013} else {0.004})).collect();
                t.tube(&band,5,hemp);
                if j<8 {
                    for i in 0..8 {
                        let u = i as f32/4.0-1.0;
                        for d in [0.0,0.25] {
                            t.tube(&[(knot(u+d,f),0.004),(knot(u+0.25-d,f+0.125),0.004)],4,hemp.dim(0.88));
                        }
                    }
                }
            }
            let drowned = skull_at(BONE,Open(0.037),0.0165);
            for i in -2..=2 {
                let u = i as f32*0.386;
                let at = knot(u,0.91)+v(0.0,-0.06,0.043);
                t.join(&drowned,Transform::from_translation(at).with_scale(Vec3::splat(0.71)).with_rotation(zed(u*0.59)));
                t.chain(knot(u,0.99),knot(u,0.99)+v(0.06,-0.176-0.094*u,0.027),0.014,BRONZE);
            }
            let mut arm = bone_forearm(DROWNED);
            arm.tube(&[(Vec3::ZERO,0.083),(v(0.0,-0.319,0.044),0.048),(WRIST,0.034)],9,shroud);
            for i in 0..5 {
                let a = WRIST.lerp(v(0.0,-0.319,0.044),0.12+i as f32*0.116);
                arm.tube(&[(a,0.045),(a+v(0.0,0.019,0.012),0.046)],7,if i==1 {BRONZE} else {hemp});
            }
            arm.rag(&[v(-0.045,-0.14,0.075),v(0.0,-0.32,0.074),v(0.044,-0.48,-0.04)],v(0.121,-0.73,0.105),0.58,shroud.dim(1.45));
            let mut r = Robed::new(t,head,arm);
            let mut oar = Shape::default();
            oar.tube(&[(v(0.0,0.0,0.71),0.021),(Vec3::ZERO,0.03),(v(0.0,0.0,-1.39),0.023)],8,HAFT.dim(1.5));
            oar.blade(&[(-0.78,-0.029,0.029,0.024),(-1.026,-0.096,0.13,0.018),(-1.34,-0.123,0.137,0.014),(-1.49,-0.104,0.035,0.009),(-1.525,-0.102,-0.09,0.003)],HAFT.dim(1.65),1.0);
            for i in 0..5 {
                let z = -1.041-i as f32*0.067;
                oar.tube(&[(v(0.0,0.08,z),0.023),(v(0.0,0.16,z),0.014),(v(0.0,0.216,z+0.073),0.001)],5,OLD.dim(1.35));
            }
            for h in [0.67,-0.65,-0.73,-0.786,-0.859] {
                oar.tube(&[(v(0.0,0.0,h),0.036),(v(0.0,0.0,h+0.029),0.037)],7,patina);
            }
            clasp(&mut oar,0.15,salt);
            give(&mut r.arms[1],&oar,0.15);
            let mut lamp = sized(&steel::hand_lamp(true),1.57,Vec3::ZERO);
            lamp.tube(&[(v(0.0,0.0,-0.071),0.029),(v(0.0,0.0,0.071),0.029)],8,BRONZE);
            clasp(&mut lamp,0.0,salt);
            give(&mut r.arms[0],&lamp.moved(Transform::from_scale(v(-1.0,1.0,1.0))),0.0);
            r.parts()
        }
        Kind::Hourwarden => {
            let metal = Stain(0x35_32_32, 0.46);
            let t = with(plate(metal, Stain(0x1c_1c_26, 0.4)), |s| {
                // Its works are open to the air.
                let mut c = Clay::new(0.004, 0.001);
                c.ball(v(0.0, 1.27, -0.150), v(0.112, 0.112, 0.035), BRONZE).ball(v(0.0, 1.27, -0.195), v(0.094, 0.094, 0.045), VOID).cut();
                c.fire(0.0125, s);
                for (x, y, r, n) in [(-0.03f32, 1.30f32, 0.046f32, 9), (0.040, 1.24, 0.036, 8), (-0.028, 1.215, 0.026, 7)] {
                    for i in 0..n {
                        let a = i as f32 / n as f32 * TAU;
                        s.tube(&[(v(x, y, -0.160), 0.008), (v(x + a.cos() * r, y + a.sin() * r, -0.160), 0.006)], 4, BRONZE.dim(1.2));
                    }
                }
                for i in 0..12 {
                    let a = i as f32 / 12.0 * TAU;
                    s.tube(&[(v(a.cos() * 0.118, 1.27 + a.sin() * 0.118, -0.155), 0.007), (v(a.cos() * 0.150, 1.27 + a.sin() * 0.150, -0.140), 0.003)], 4, IRON.dim(1.3));
                }
                s.ember(v(0.0, 1.265, -0.150), 0.010, DULL);
            });
            let head = with(helm(metal, false), |s| {
                for i in 0..12 {
                    let a = i as f32 / 12.0 * TAU;
                    let k = if i % 3 == 0 { 0.30 } else { 0.22 };
                    s.tube(&[(v(a.cos() * 0.10, 0.15 + a.sin() * 0.10, 0.055), 0.013), (v(a.cos() * k, 0.15 + a.sin() * k, 0.065), 0.003)], 4, BRONZE.dim(0.8));
                }
                stare(s, 0.127, -0.104, 0.045, 0.0055, DULL);
            });
            let mut m = Man::new(t, head, plate_arm(metal), plate_leg(metal)).wide(0.250);
            regalia::hold(&mut m.arms[1], sized(&steel::weapon(Weapon::Greatblade), 1.15, Vec3::ZERO), -0.35, metal, false);
            m.parts()
        }
        Kind::LanternStag => {
            let hide = Stain(0x32_29_24, 0.48);
            let mut t = Shape::default();
            let mut c = Clay::new(0.08, 0.008);
            c.egg(v(0.0, 1.56, -0.40), v(0.235, 0.320, 0.36), ex(0.15), hide).ball(v(0.0, 1.58, 0.14), v(0.150, 0.170, 0.42), hide).egg(v(0.0, 1.56, 0.58), v(0.200, 0.230, 0.23), ex(-0.2), hide).bone(v(0.0, 1.76, -0.62), v(0.0, 2.16, -0.98), 0.155, 0.095, hide);
            c.soft(0.02).ball(v(0.16, 1.48, -0.12), v(0.14, 0.20, 0.22), GORE.dim(0.4)).cut().ball(v(-0.18, 1.44, 0.02), v(0.12, 0.15, 0.17), GORE.dim(0.4)).cut();
            for i in 0..15 {
                let z = -0.60 + i as f32 * 0.09;
                c.soft(0.02).bone(v(0.0, 1.83 - (z * z) * 0.10, z), v(0.0, 1.92 - (z * z) * 0.10, z + 0.04), 0.030, 0.010, OLD);
            }
            c.fire(0.032, &mut t);
            for i in 0..8 {
                let z = -0.44 + i as f32 * 0.088;
                for x in [-1.0f32, 1.0] {
                    t.bow(v(x * 0.05, 1.80, z), v(x * 0.33, 1.62, z), v(x * 0.05, 1.26, z - 0.05), 0.017, 0.010, OLD);
                }
            }
            for i in 0..14 {
                let z = -0.52 + i as f32 * 0.085;
                t.rag(&[v(-0.10 + (i % 3) as f32 * 0.09, 1.36, z), v(-0.02 + (i % 3) as f32 * 0.09, 1.36, z + 0.05)], v(0.0, -0.34 - (i % 4) as f32 * 0.09, 0.03), 0.8, SHROUD.dim(0.6));
            }
            let mut h = sized(&hound(hide, BONE.dim(0.85), 0.17, false), 1.75, Vec3::ZERO);
            for x in [-1.0f32, 1.0] {
                // Antlers, and the ribbons people used to tie to them.
                let beam = [v(x * 0.08, 0.13, 0.0), v(x * 0.34, 0.38, 0.10), v(x * 0.52, 0.78, 0.04), v(x * 0.40, 1.12, -0.10)];
                h.tube(&[(beam[0], 0.038), (beam[1], 0.031), (beam[2], 0.023), (beam[3], 0.003)], 6, OLD);
                for (i, t, out) in [(0usize, 0.55f32, v(0.02, 0.26, -0.24)), (1, 0.25, v(0.26, 0.20, -0.06)), (1, 0.70, v(0.05, 0.30, -0.26)), (2, 0.30, v(0.24, 0.20, 0.05)), (2, 0.60, v(-0.16, 0.22, -0.08))] {
                    let p = beam[i].lerp(beam[i + 1], t);
                    h.bow(p, p + out * v(x, 0.4, 0.8), p + out * v(x, 1.0, 1.0), 0.019, 0.002, OLD);
                }
                for i in 0..3 {
                    let p = beam[1].lerp(beam[2], i as f32 * 0.4);
                    h.rag(&[p, p + v(0.03, 0.02, 0.0)], v(x * 0.02, -0.34 - i as f32 * 0.08, 0.05), 0.6, DRIED);
                }
            }
            h.chain(v(-0.416, 0.55, 0.075), v(0.416, 0.55, 0.075), 0.10, IRON);
            h.join(&steel::hand_lamp(true), Transform::from_xyz(0.0, 0.46, 0.05).with_scale(Vec3::splat(1.6)));
            let leg = |back: bool| with(Shape::default(), |s| {
                let mut c = Clay::new(0.03, 0.005);
                let (knee, heel) = if back { (v(0.0, -0.46, -0.13), v(0.0, -0.82, 0.13)) } else { (v(0.0, -0.58, 0.03), v(0.0, -1.0, 0.0)) };
                c.bone(v(0.0, 0.14, 0.0), knee, if back { 0.130 } else { 0.090 }, 0.045, hide).bone(knee, heel, 0.044, 0.030, hide).bone(heel, v(0.0, -1.30, -0.02), 0.029, 0.030, OLD).bone(v(0.0, -1.33, -0.02), v(0.0, -1.375, -0.05), 0.040, 0.050, BLACK);
                c.fire(0.023, s);
            });
            [limb(Vec3::ZERO, t), limb(v(0.0, 2.22, -1.02), h), limb(v(-0.19, 1.40, -0.50), leg(false)), limb(v(0.19, 1.40, -0.50), leg(false)), limb(v(-0.17, 1.40, 0.60), leg(true)), limb(v(0.17, 1.40, 0.60), leg(true))]
        }
        Kind::Choirmother => {
            let cloth = Stain(0x2a_24_2a, 0.46);
            let t = with(robes(cloth, 0.6), |s| {
                // The choir. They come in when she does.
                for (i, (x, y, k)) in [(-0.15f32, 1.40f32, 0.62f32), (0.14, 1.44, 0.60), (0.0, 1.30, 0.70), (-0.12, 1.17, 0.62), (0.13, 1.20, 0.64), (0.02, 1.05, 0.66), (-0.11, 0.92, 0.58), (0.12, 0.94, 0.60)].into_iter().enumerate() {
                    let tilt = ((i * 37) % 7) as f32 * 0.16 - 0.5;
                    s.join(&face_of(Stain(0x74_6c_62, 0.42), Open(0.045 + (i % 3) as f32 * 0.008), 0.9, 0.0115), Transform::from_xyz(x, y - 0.06, -0.125 - (1.0 - x.abs() * 4.0).max(0.0) * 0.03).with_rotation(zed(tilt) * Quat::from_rotation_y(-x * 3.0)).with_scale(Vec3::splat(k)));
                }
            });
            let head = with(face(SALT, Sewn, 0.9), |s| {
                let ring: Vec<_> = (0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; (v(a.cos() * 0.090, 0.195, 0.012 + a.sin() * 0.108), 0.012) }).collect();
                s.tube(&ring, 5, IRON);
                for i in 0..9 {
                    let a = i as f32 / 9.0 * TAU;
                    candle(s, v(a.cos() * 0.095, 0.20, 0.012 + a.sin() * 0.113), 0.09 + (i % 3) as f32 * 0.035, i % 4 != 2);
                }
                s.rag(&[v(0.092, 0.17, -0.03), v(0.085, 0.20, 0.06), v(0.0, 0.21, 0.115), v(-0.085, 0.20, 0.06), v(-0.092, 0.17, -0.03)], v(0.0, -1.05, 0.22), 0.5, LINEN.dim(0.55));
            });
            let mut r = Robed::new(t, head, wide_sleeve(cloth, SALT.dim(0.85), 0.16));
            for x in [-1.0f32, 1.0] {
                r.trunk.join(&wide_sleeve(cloth.dim(0.8), SALT.dim(0.7), 0.15), Transform::from_xyz(x * 0.18, 1.55, 0.05).with_rotation(Quat::from_rotation_y(x * -0.2) * zed(x * 0.95) * ex(1.5)));
            }
            r.parts()
        }
        Kind::Mae => {
            let cloth = Stain(0x24_2a_24, 0.46);
            let skin = Stain(0x74_62_54, 0.34);
            let head = with(hood(cloth, 0.7), |s| {
                let mut f = face(skin, Shut, 0.35);
                eyes(&mut f);
                // A scarf over the mouth. She knows better than to talk.
                f.rag(&[v(-0.070, 0.062, -0.02), v(-0.040, 0.066, -0.088), v(0.040, 0.066, -0.088), v(0.070, 0.062, -0.02)], v(0.0, -0.15, -0.006), 0.3, DRIED.dim(0.9));
                s.join(&f, Transform::from_xyz(0.0, 0.0, -0.012).with_scale(Vec3::splat(0.95)));
            });
            let t = with(coat(cloth, 0.46, 0.7, 0.10), |s| {
                // Nine of them, on a wire.
                for i in 0..9 {
                    let x = -0.13 + i as f32 * 0.0325;
                    let p = v(x, 0.93 - (0.13 - x.abs()) * 0.25, -0.130 - (0.13 - x.abs()) * 0.10);
                    s.tube(&[(p, 0.0045), (p - Vec3::Y * 0.05, 0.007), (p - Vec3::Y * 0.085, 0.0125), (p - Vec3::Y * 0.105, 0.005)], 5, BRONZE.dim(1.1));
                }
                s.skirt(v(0.0, 1.49, -0.09), 0.185, 0.130, v(0.0, -0.40, 0.05), 0.04, 0.6, cloth.dim(0.8));
            });
            let mut m = Man::new(t, head, arm(skin, Some(cloth), 0.92, 0.05, true), leg(skin, Some(ASH), 0.92)).lean(0.10).wide(0.190);
            regalia::hold(&mut m.arms[1], steel::weapon(Weapon::Dagger), -0.35, LEATHER, false);
            regalia::hold(&mut m.arms[0], steel::weapon(Weapon::Hooks), -0.35, LEATHER, true);
            m.parts()
        }
        Kind::FirstSleeper => {
            let skin = Stain(0x7a_72_6a, 0.30);
            let head = with(face(skin, Shut, 0.55), |s| hair(s, 0.62, 0.95, HAIR));
            let mut p = child(skin, Stain(0x6e_69_62, 0.44), head, 0.5);
            // The blanket has been dragged a long way, and things have come along on it.
            p[TRUNK].shape.rag(&[v(0.13, 0.86, 0.03), v(0.0, 0.89, 0.085), v(-0.13, 0.86, 0.03)], v(0.0, -0.84, 0.42), 0.4, DRIED.dim(0.9));
            p[TRUNK].shape.skirt(v(0.0, 0.62, 0.0), 0.125, 0.10, v(0.0, -0.60, 0.04), 0.10, 0.9, BLACK);
            for i in 0..10 {
                let a = i as f32 * 2.4;
                p[TRUNK].shape.tube(&[(v(a.cos() * 0.10, 0.80, 0.04 + a.sin() * 0.06), 0.011), (v(a.cos() * 0.34, 0.95 + a.sin() * 0.22, 0.24), 0.008), (v(a.cos() * 0.52, 0.62 + a.sin() * 0.40, 0.34), 0.0008)], 4, HAIR);
            }
            p
        }
        Kind::StrawKing => {
            let cloth = Stain(0x40_22_1c, 0.52);
            let t = with(coat(cloth, 0.66, 0.6, 0.06), |s| {
                for i in 0..60 {
                    let a = i as f32 * 2.4;
                    let y = [0.52f32, 0.96, 1.20, 1.47][i % 4];
                    s.tube(&[(v(a.cos() * 0.13, y, a.sin() * 0.11), 0.007), (v(a.cos() * 0.27, y - 0.12 + (i % 3) as f32 * 0.05, a.sin() * 0.24), 0.002)], 3, STRAW);
                }
                // Every blade anyone ever practised with is still in him.
                for (i, (x, y, yaw, tip)) in [(0.10f32, 1.30f32, 2.6f32, 0.4f32), (-0.12, 1.18, 3.5, 0.2), (0.02, 1.02, 3.0, -0.3), (-0.05, 1.38, 0.4, 0.5), (0.14, 1.12, -0.6, 0.3)].into_iter().enumerate() {
                    let w = steel::weapon(if i % 2 == 0 { Weapon::Sword } else { Weapon::Dagger });
                    s.join(&w.carried(), Transform::from_translation(v(x, y, 0.0) + Quat::from_rotation_y(yaw) * ex(tip) * v(0.0, 0.0, if i % 2 == 0 { 0.62 } else { 0.24 })).with_rotation(Quat::from_rotation_y(yaw) * ex(tip)));
                }
            });
            let head = with(sack(Stain(0x5a_4a_32, 0.52)), |s| {
                for i in 0..9 {
                    let a = i as f32 / 9.0 * TAU;
                    let p = v(a.cos() * 0.085, 0.20, a.sin() * 0.092);
                    let b = with(Shape::default(), |b| { b.blade(&[(0.0, -0.016, 0.016, 0.004), (-0.13, -0.013, 0.012, 0.003), (-0.17 - (i % 3) as f32 * 0.03, 0.0, 0.001, 0.001)], STEEL, 1.0); });
                    s.join(&b, Transform::from_translation(p).with_rotation(Quat::from_rotation_y(-a) * zed(-0.25) * ex(FRAC_PI_2)));
                }
                stare(s, 0.142, -0.090, 0.034, 0.0060, HOT);
                sewn(s, 0.080, 0.042, -0.092, 9);
            });
            let mut m = Man::new(t, head, arm(STRAW, Some(cloth), 1.2, 0.10, false), leg(STRAW, Some(cloth), 1.1)).lean(0.06).wide(0.225);
            regalia::hold(&mut m.arms[1], steel::weapon(Weapon::Scythe), 0.1, STRAW, false);
            m.parts()
        }
        _ => aside::anatomy(kind),
    };
    regalia::finish(kind, &mut parts);
    parts
}


pub fn foe(kind: Kind) -> Rig {
    let facts = kind.facts();
    let drawn = match facts.body {
        Body::Man => 1.8,
        Body::Robe => 2.05,
        Body::Beast => 1.05,
        Body::Moth | Body::Wisp => 1.6,
        Body::Crab => 1.4,
        Body::Stag => 3.2,
        Body::Chest => 0.8,
        Body::Hole => 1.6,
        Body::Child => 1.2,
    };
    Rig { parts: anatomy(kind), scale: facts.tall / drawn }
}

// Fingers rest at different lengths, curled toward the leg.
fn resting_hand(arm: &mut Shape, skin: Stain, side: f32) {
    let p = |x, y, z| WRIST + v(side * x, y, z);
    arm.tube(&[(p(0., 0.025, 0.), 0.019), (p(0., -0.02, -0.012), 0.028), (p(-0.003, -0.061, -0.018), 0.029)], 8, skin);
    for (i, len) in [0.067, 0.074, 0.068, 0.054].into_iter().enumerate() {
        let z = i as f32 * 0.016 - 0.042;
        arm.tube(
            &[
                (p(0., -0.042, z), 0.011),
                (p(0., -0.068, z), 0.009),
                (p(-0.007, -0.066 - len * 0.49, z - 0.004), 0.008),
                (p(-0.018, -0.06 - len * 0.85, z - 0.005), 0.007),
                (p(-0.028, -0.056 - len * 0.93, z - 0.005), 0.004),
            ],
            6,
            skin,
        );
    }
    arm.tube(&[(p(0., -0.019, -0.023), 0.014), (p(-0.009, -0.046, -0.049), 0.012), (p(-0.026, -0.068, -0.056), 0.007)], 6, skin);
}

/// Someone of the town: alive, and tired of it.
pub fn person(who: Who) -> Rig {
    let skins = [Stain(0x86_66_50, 0.30), Stain(0x5c_40_30, 0.32), Stain(0x74_5a_48, 0.30), Stain(0x90_74_60, 0.32)];
    // Skin, cloth, how long the coat is, hair (long, over), its colour, and how tall they stand.
    let (skin, cloth, long, locks, dye, tall) = match who {
        Who::Hesk => (skins[0], Stain(0x3c_38_34, 0.40), 0.55, 0.13, 0x5e_5a_54u32, 1.76),
        Who::Merrin => (skins[1], Stain(0x4a_2c_22, 0.40), 0.62, 0.16, 0x18_12_10, 1.70),
        Who::Tavi => (skins[2], Stain(0x4c_3e_28, 0.45), 0.34, 0.09, 0x2e_1e_14, 1.22),
        Who::Bram => (skins[3], Stain(0x36_2a_22, 0.45), 0.40, 0.0, 0x20_16_12, 1.92),
        Who::Olla => (skins[0], Stain(0x46_22_20, 0.38), 0.66, 0.14, 0x4a_30_20, 1.64),
        Who::Ness => (skins[1], Stain(0x50_4a_40, 0.42), 0.58, 0.24, 0x14_10_10, 1.70),
        Who::Vale => (skins[2], Stain(0x1e_24_34, 0.36), 0.40, 0.10, 0x24_1c_18, 1.80),
        Who::Widow => (skins[3], Stain(0x16_15_1a, 0.26), 0.78, 0.0, 0x60_5c_58, 1.56),
        Who::Odd => (skins[0], Stain(0x30_38_28, 0.48), 0.36, 0.12, 0x76_72_6a, 1.60),
        Who::Sister => (skins[2], Stain(0x2c_30_3a, 0.34), 0.80, 0.0, 0x10_0e_0f, 1.70),
        Who::Gravekeeper => (skins[3], Stain(0x30_2e_2c, 0.50), 0.50, 0.16, 0x44_40_3a, 1.76),
        Who::Fisher => (skins[1], Stain(0x26_38_38, 0.46), 0.44, 0.0, 0x12_10_10, 1.74),
        Who::Rook => (skins[2], Stain(0x26_34_36, 0.44), 0.44, 0.0, 0x20_18_14, 1.98),
        Who::Vex => (skins[0], Stain(0x30_20_38, 0.36), 0.60, 0.34, 0x14_10_14, 1.70),
        Who::Orin => (skins[1], Stain(0x22_26_38, 0.38), 0.66, 0.12, 0x3a_36_34, 1.76),
        Who::Mae => (skins[2], Stain(0x24_2a_24, 0.42), 0.46, 0.0, 0x24_1a_16, 1.74),
        Who::Iva => (skins[3], Stain(0x40_1e_20, 0.38), 0.40, 0.20, 0x5a_34_20, 1.80),
        Who::Wren => {
            let head = heads::head(&Look {
                skin: skins[2],
                dye: HAIR,
                iris: 0x3c_4a_4c,
                age: 0.0,
                jaw: 0.84,
                nose: 0.1,
                cut: Cut::Loose(0.24),
                beard: 0.0,
                seed: 4.4,
                more: heads::More::default(),
            });
            return Rig { parts: child(skins[2], Stain(0x5a_1e_1c, 0.36), sized(&head, 0.98, Vec3::ZERO), 0.2), scale: 1.0 };
        }
    };
    // A lamp held up at arm's length whitens everything; they start darker to allow for it.
    let (skin, cloth, dye) = (skin.dim(0.66), cloth.dim(0.72), Stain(dye, 0.3).dim(0.72));
    // How old, how wide in the jaw, how much nose, how the hair is worn, how long the beard.
    let (age, jaw, nose, cut, beard) = match who {
        Who::Hesk => (0.95, 0.98, 1.3, Cut::Loose(locks), 0.115),
        Who::Merrin => (0.45, 0.90, 0.8, Cut::Loose(locks), 0.0),
        Who::Tavi => (0.0, 0.88, 0.3, Cut::Loose(0.05), 0.0),
        Who::Bram => (0.50, 1.22, 1.2, Cut::Cropped, 0.070),
        Who::Olla => (0.60, 1.02, 0.7, Cut::Tied(0.12), 0.0),
        Who::Ness => (0.20, 0.90, 0.7, Cut::Tied(locks), 0.0),
        Who::Vale => (0.30, 1.04, 1.1, Cut::Loose(0.07), 0.018),
        Who::Widow => (0.90, 0.88, 1.0, Cut::Under, 0.0),
        Who::Odd => (1.00, 0.94, 1.6, Cut::Loose(locks), 0.170),
        Who::Sister => (0.35, 0.90, 0.8, Cut::Under, 0.0),
        Who::Gravekeeper => (0.80, 1.00, 1.4, Cut::Loose(locks), 0.060),
        Who::Fisher => (0.55, 1.05, 1.0, Cut::Cropped, 0.0),
        Who::Rook => (0.35, 1.18, 1.0, Cut::Cropped, 0.030),
        Who::Vex => (0.25, 0.86, 0.9, Cut::Loose(locks), 0.0),
        Who::Orin => (0.75, 0.96, 1.2, Cut::Loose(locks), 0.045),
        Who::Mae => (0.40, 0.94, 0.9, Cut::Under, 0.0),
        _ => (0.25, 0.96, 0.8, Cut::Tied(locks), 0.0),
    };
    let iris = [0x3c_4a_4c, 0x38_26_18, 0x34_40_2c, 0x4a_40_2a][who as usize % 4];
    // Give the townspeople individual proportions underneath their hats.
    let features = match who {
        Who::Hesk => (-0.22, 0.55, 0.40, 0.66, -0.30, 0.22),
        Who::Merrin => (0.28, 0.27, 0.56, -0.34, 0.46, 0.37),
        Who::Tavi => (0.48, -0.44, -0.25, -0.75, 0.85, -0.44),
        Who::Bram => (0.72, 0.85, 0.77, 0.48, -0.30, 0.74),
        Who::Olla => (0.85, -0.24, 0.42, -0.36, 0.10, 0.69),
        Who::Ness => (-0.58, 0.15, -0.36, -0.51, 0.61, 0.26),
        Who::Vale => (0.04, 0.75, -0.19, 0.22, -0.55, 0.16),
        Who::Widow => (-0.61, 0.70, -0.51, 0.82, -0.46, -0.52),
        Who::Odd => (0.06, -0.34, 0.87, 0.83, 0.22, 0.35),
        Who::Sister => (0.23, 0.11, -0.36, -0.26, 0.42, -0.44),
        Who::Gravekeeper => (-0.67, 0.51, 0.05, 0.95, -0.36, -0.24),
        Who::Fisher => (0.37, -0.47, 0.59, 0.38, -0.53, 0.44),
        Who::Rook => (0.81, 0.49, 0.58, 0.52, -0.24, 0.35),
        Who::Vex => (-0.44, -0.45, -0.32, 0.03, 0.38, -0.12),
        Who::Orin => (-0.16, 0.61, 0.21, 0.79, -0.09, -0.20),
        Who::Mae => (-0.50, 0.06, -0.46, 0.42, -0.41, 0.09),
        Who::Iva => (0.37, 0.27, 0.23, 0.0, 0.29, 0.47),
        Who::Wren => unreachable!(),
    };
    let (wide, chin, nose_wide, sunk, open, mouth) = features;
    let more = heads::More {
        wide,
        chin,
        nose_wide,
        sunk,
        open,
        mouth,
        cheek: 0.4 * chin + 0.5 * wide,
        lips: 0.55 * nose_wide - 0.36 * sunk,
        apart: 0.42 * wide + 0.34 * open,
        eye_big: open * 0.4,
        brow: 0.7 * sunk,
        ..Default::default()
    };
    let mut head = heads::head(&Look { skin, dye, iris, age, jaw, nose, cut, beard, seed: who as i32 as f32 * 1.7 + 0.3, more });
    match who {
        Who::Widow | Who::Sister | Who::Mae => head = over(hood(cloth, 0.6), &sized(&head, 0.95, v(0.0, 0.0, -0.018))),
        Who::Fisher | Who::Rook => {
            let mut c = Clay::new(0.012, 0.003);
            c.ball(v(0.0, 0.185, 0.012), v(0.082, 0.064, 0.100), ASH);
            c.fire(0.0115, &mut head);
        }
        _ => {}
    }
    if matches!(who, Who::Odd | Who::Gravekeeper | Who::Vex) {
        let mut c = Clay::new(0.010, 0.003);
        c.lathe(v(0.0, 0.170, 0.010), &[(0.0, 0.175), (0.010, 0.165), (0.022, 0.092), (0.10, 0.080), (0.125, 0.050)], 1.05, BLACK);
        c.fire(0.0115, &mut head);
    }
    let armed = matches!(who, Who::Vale | Who::Iva);
    let body = if armed { plate(IRON, cloth) } else { coat(cloth, long, 0.25, 0.02) };
    let build = match who {
        Who::Bram | Who::Rook => 1.25,
        Who::Fisher | Who::Olla => 1.12,
        Who::Ness | Who::Vex | Who::Tavi => 0.92,
        _ => 1.0,
    };
    let mut sleeve = if armed { plate_sleeve(IRON) } else { arm_to_wrist(skin, Some(cloth.dim(0.9)), build) };
    let mut legs = if armed { plate_leg(IRON) } else { leg(skin, Some(ASH), build) };
    if !armed {
        travelling_limbs(&mut sleeve, &mut legs, cloth.dim(0.9), ASH, build);
    }
    let mut m =
        Man::new(body, head, sleeve, legs).lean(0.014 + age * 0.038).wide(if armed { 0.228 } else { 0.205 + 0.10 * (build - 1.) });
    if !armed {
        wraps(&mut m.trunk, who, cloth);
        if matches!(who, Who::Widow | Who::Sister | Who::Olla | Who::Merrin | Who::Orin | Who::Vex) {
            skirt_panels(&mut m.trunk, cloth, long * 0.86);
        }
        if matches!(who, Who::Bram | Who::Fisher | Who::Gravekeeper | Who::Rook) {
            for arm in &mut m.arms {
                arm.tube(&[(v(0., -0.34, 0.035), 0.06), (WRIST, 0.038)], 8, LEATHER);
                for t in [0.24, 0.77] {
                    let p = v(0., -0.34, 0.035).lerp(WRIST, t);
                    arm.tube(&[(p, 0.064 - t * 0.02), (p + v(0., -0.026, -0.018), 0.061 - t * 0.02)], 8, BRONZE);
                }
            }
        }
        for (i, leg) in m.legs.iter_mut().enumerate() {
            riding_boot(leg, LEATHER.dim(1.35), if i == 0 { -1. } else { 1. });
        }
    }
    let hand_skin = if armed { IRON } else { skin };
    for (i, arm) in m.arms.iter_mut().enumerate() {
        let item = match (who, i) {
            (Who::Hesk, 1) => Some((steel::hand_lamp(true), 0.0)),
            (Who::Bram, 1) => Some((steel::weapon(Weapon::Mace), -1.15)),
            (Who::Vale | Who::Iva, 1) => Some((steel::weapon(Weapon::Sword), -1.15)),
            (Who::Gravekeeper, 1) => Some((steel::weapon(Weapon::Scythe), 1.2)),
            (Who::Fisher, 0) => Some((steel::weapon(Weapon::Spear), 1.35)),
            _ => None,
        };
        if let Some((tool, tilt)) = item {
            grasp(arm, tool, hand_skin, i == 0, tilt, false);
        } else {
            resting_hand(arm, hand_skin, if i == 0 { -1. } else { 1. });
        }
    }
    match who {
        Who::Bram => {
            m.trunk.rag(&[v(0.13, 1.33, -0.168), v(-0.13, 1.33, -0.168)], v(0.0, -0.80, -0.03), 0.2, LEATHER);
        }
        Who::Olla | Who::Merrin | Who::Ness => {
            m.trunk.rag(&[v(0.10, 0.96, -0.130), v(-0.10, 0.96, -0.130)], v(0.0, -0.52, -0.05), 0.2, WRAP);
        }
        Who::Widow => {
            m.trunk.rag(&[v(0.12, 1.47, -0.09), v(0.0, 1.49, -0.12), v(-0.12, 1.47, -0.09)], v(0.0, -0.42, -0.05), 0.4, ASH);
        }
        _ => {}
    }
    Rig { parts: m.parts(), scale: tall / 1.8 }
}

/// What about a delver changes how they are drawn.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Outfit {
    pub seat: u8,
    pub looks: Looks,
    pub weapon: Option<(Weapon, Element)>,
    pub off: Option<(What, Element)>,
    pub lit: bool,
    pub worn: Dressed,
}

impl Outfit {
    pub fn of(save: &crate::sim::save::Save, seat: u8) -> Self {
        let weapon = save.arm().and_then(|t| if let What::Arm(w) = t.what { Some((w, t.element())) } else { None });
        // Those who chose nothing are told apart by where they sit.
        Self { seat: if save.looks.made { 0 } else { seat }, looks: save.looks, weapon, off: save.other().map(|t| (t.what, t.element())), lit: save.lamp && save.oil > 0.0, worn: save.dressed() }
    }
}

/// How a face is to be sculpted, by what was chosen in the mirror.
fn chosen_face(l: &Looks, covered: bool) -> Look {
    let m = |k| l.much(k);
    let ink = |k| Stain(l.ink(k), 0.3);
    let long = f32::from(l.get(Knob::Long)) / 10.0;
    let cut = match l.get(Knob::Cut) {
        0 => Cut::Bald,
        1 => Cut::Cropped,
        2 => Cut::Loose(0.012 + long * 0.045),
        3 => Cut::Loose(0.060 + long * 0.090),
        4 => Cut::Loose(0.150 + long * 0.200),
        5 => Cut::Tied(0.060 + long * 0.260),
        6 => Cut::Top(0.040 + long * 0.160),
        7 => Cut::Braid(0.120 + long * 0.320),
        8 => Cut::Braids(0.100 + long * 0.220),
        9 => Cut::Crest(0.030 + long * 0.090),
        10 => Cut::Swept(0.040 + long * 0.120),
        _ => Cut::Curls(0.040 + long * 0.180),
    };
    // Nothing comes through the top of a helmet.
    let cut = match cut {
        Cut::Top(n) if covered => Cut::Tied(n),
        Cut::Crest(_) if covered => Cut::Cropped,
        c => c,
    };
    let (beard, kind) = match l.get(Knob::Beard) {
        0 => (0.0, Beard::Grown),
        1 => (0.01, Beard::Stubble),
        2 => (0.024, Beard::Grown),
        3 => (0.070, Beard::Grown),
        4 => (0.165, Beard::Grown),
        5 => (0.02, Beard::Lip),
        6 => (0.050, Beard::Chin),
        _ => (0.060, Beard::Braided),
    };
    let covers = l.get(Knob::Patch);
    let ring = l.get(Knob::Ring);
    Look {
        skin: Stain(l.ink(Knob::Skin), 0.30).dim(0.76), dye: ink(Knob::Dye).dim(0.85), iris: l.ink(Knob::Iris), age: (0.5 + m(Knob::Age) * 0.5).powf(1.35) * 0.95, jaw: 1.0 + 0.17 * m(Knob::Jaw), nose: 0.9 + 0.75 * m(Knob::Nose), cut, beard,
        // Whatever is not chosen follows from what is, so that it stays as it is.
        seed: f32::from(l.get(Knob::Cut)) * 1.7 + 0.9,
        more: heads::More {
            wide: m(Knob::Wide), chin: m(Knob::Chin), cheek: m(Knob::Cheek), nose_wide: m(Knob::NoseWide), lips: m(Knob::Lips), mouth: m(Knob::Mouth), ears: m(Knob::Ears), eye_big: m(Knob::EyeBig), apart: m(Knob::EyeApart), open: m(Knob::EyeOpen), sunk: m(Knob::Sunken),
            brow: m(Knob::Brow), thick: m(Knob::Thick), scar: l.get(Knob::Scar), paint: (l.get(Knob::Paint) > 0).then(|| (l.get(Knob::Paint), l.ink(Knob::PaintInk))), patch: [0.0, -1.0, 1.0][usize::from(covers)], rings: [ring & 1 != 0, ring & 2 != 0],
            beard: kind, beard_dye: Some(ink(Knob::BeardDye).dim(0.85)),
        },
    }
}

/// One of those who go down: a coat for the road, whatever they have found since over it, and
/// a scarf to be known by in the dark.
/// A shield on the fore-arm of somebody who holds that arm bent in front of them, so that it
/// stands upright there and covers the side it is on.
fn strap(arm: &mut Shape, shield: &Shape) {
    /// How far forward such an arm is turned, from hanging.
    const BENT: f32 = -1.25;
    arm.join(&shield.clone().carried(), Transform::from_translation(WRIST + v(-0.050, -0.045, -0.010)).with_rotation(ex(BENT) * Quat::from_rotation_y(0.55)));
}

pub fn delver(fit: &Outfit) -> Rig {
    use super::garb;
    let l = if fit.looks.made { fit.looks } else { Looks::of_seat(fit.seat) };
    let on = |slot| fit.worn.at(slot);
    let hooded = l.get(Knob::Hood) == 1 && on(Slot::Cap).is_none();
    let mut face = chosen_face(&l, garb::covers(on(Slot::Cap)));
    let skin = face.skin;
    let cloth = Stain(l.ink(Knob::Cloth), 0.42).dim(0.88);
    // Seen by its owner's friends long before the rest of them is.
    let mark = Stain(l.ink(Knob::Scarf), 0.40);
    if hooded && face.cut != Cut::Bald {
        face.cut = Cut::Under;
    }
    let mut head = heads::head(&face);
    if hooded {
        head = over(hood(cloth, 0.6), &sized(&head, 0.95, v(0.0, 0.0, -0.018)));
    }
    head = garb::on_head(head, &fit.worn);
    let mut trunk = coat(garb::under(&fit.worn, Slot::Coat, cloth), 0.52, 0.35, 0.02);
    if on(Slot::Coat).is_none() {
        road_gear(&mut trunk, cloth, mark);
    }
    garb::on_trunk(&mut trunk, &fit.worn);
    for (y, w, tip) in [(1.470f32, 0.088f32, 0.014f32), (1.500, 0.079, -0.012), (1.526, 0.070, 0.008)] {
        let coil: Vec<_> = (0..=14).map(|i| {
            let a = i as f32 / 14.0 * TAU;
            (v(a.sin() * w, y + a.cos() * tip, -0.004 + a.cos() * w * 0.92), 0.022 + (a * 2.0 + y * 40.0).sin() * 0.004)
        }).collect();
        trunk.tube(&coil, 6, mark);
    }
    trunk.rag(&[v(-0.075, 1.460, 0.105), v(0.0, 1.470, 0.118), v(0.060, 1.460, 0.108)], v(0.02, -0.52, 0.06), 0.45, mark.dim(0.85));
    // A cloak goes over all of it, and there is no room under one for a pack.
    if on(Slot::Cloak).is_none() {
    trunk.rag(&[v(0.17, 1.43, 0.06), v(0.0, 1.47, 0.12), v(-0.17, 1.43, 0.06)], v(0.0, -0.86, 0.10), 0.5, cloth.dim(0.7));
    // What they carry it all home in.
    let mut c = Clay::new(0.010, 0.004);
    c.slab(v(0.0, 1.17, 0.205), v(0.120, 0.140, 0.062), 0.035, Quat::IDENTITY, LEATHER.dim(0.85));
    c.slab(v(0.0, 1.27, 0.212), v(0.126, 0.052, 0.070), 0.022, Quat::IDENTITY, LEATHER.dim(0.65));
    c.fire(0.018, &mut trunk);
    trunk.tube(&[(v(-0.17, 1.345, 0.19), 0.045), (v(0.0, 1.352, 0.20), 0.048), (v(0.17, 1.345, 0.19), 0.045)], 8, WRAP.dim(0.8));
    }
    let (broad, stout) = (l.much(Knob::Broad), l.much(Knob::Stout));
    let trunk = trunk.moved(Transform::from_scale(v(1.0 + 0.08 * broad + 0.07 * stout, 1.0, 1.0 + 0.03 * broad + 0.15 * stout)));
    let thick = 1.02 + 0.07 * broad + 0.12 * stout;
    let sleeve = garb::under(&fit.worn, Slot::Coat, cloth.dim(0.9));
    let mut limb = Shape::default();
    limb.tube(
        &[(v(0.0, -0.27, 0.043), 0.043 * thick), (v(0.0, -0.32, 0.053), 0.046 * thick), (WRIST, 0.036)],
        10, sleeve,
    );
    let trousers = garb::under(&fit.worn, Slot::Legs, ASH);
    let mut walks = leg(skin, Some(trousers), thick);
    travelling_limbs(&mut limb, &mut walks, sleeve, trousers, thick);
    garb::on_arm(&mut limb, &fit.worn);
    garb::on_leg(&mut walks, &fit.worn);
    let mut m = Man::new(trunk, head, limb, walks).lean(0.026).wide(0.212 + 0.020 * broad + 0.010 * stout);
    if on(Slot::Coat).is_none() { road_limbs(&mut m); }
    let armed = |w: Weapon, e: Element| { let mut s = steel::weapon(w); garb::touched(&mut s, e); s };
    if let Some((w, e)) = fit.weapon {
        grasp(&mut m.arms[1], armed(w, e), skin, false, -0.35, w == Weapon::Bow);
    } else {
        hand(&mut m.arms[1], WRIST, 0.05, skin, false, BONE);
    }
    if let Some((off, e)) = fit.off {
        let shield = |arm: &mut Shape, item: &Shape| {
            hand(arm, WRIST, 0.05, skin, true, BONE);
            strap(arm, item);
        };
        match off {
            What::Arm(w) => grasp(&mut m.arms[0], armed(w, e), skin, true, -0.35, w == Weapon::Bow),
            What::Held(h) => {
                let mut held = steel::held(h);
                if !matches!(h, crate::data::gear::Held::Torch) {
                    garb::touched(&mut held, e);
                }
                if h.is_shield() {
                    shield(&mut m.arms[0], &held);
                } else {
                    grasp(&mut m.arms[0], held, skin, true, 0.0, true);
                }
            }
            _ => shield(&mut m.arms[0], &steel::shield()),
        }
        // Both hands are spoken for, so it swings at the belt.
        m.trunk.join(&steel::hand_lamp(fit.lit).moved(Transform::from_scale(Vec3::splat(0.75))), Transform::from_xyz(-0.200, 0.93, -0.05));
    } else {
        grasp(&mut m.arms[0], steel::hand_lamp(fit.lit), skin, true, 0.0, false);
    }
    Rig { parts: m.parts(), scale: (1.80 + 0.12 * l.much(Knob::Tall)) / 1.8 }
}

/// Everyone sculpted so far. Shaping takes a moment each, so it is begun early, out of the way.
static MADE: LazyLock<Mutex<HashMap<Kind, Arc<Rig>>>> = LazyLock::new(Mutex::default);

pub fn made(kind: Kind) -> Arc<Rig> {
    if let Some(rig) = MADE.lock().ok().and_then(|m| m.get(&kind).cloned()) {
        return rig;
    }
    let rig = Arc::new(foe(kind));
    if let Ok(mut m) = MADE.lock() {
        m.insert(kind, rig.clone());
    }
    rig
}

static FOLK: LazyLock<Mutex<HashMap<Who, Arc<Rig>>>> = LazyLock::new(Mutex::default);

pub fn someone(who: Who) -> Arc<Rig> {
    if let Some(rig) = FOLK.lock().ok().and_then(|m| m.get(&who).cloned()) {
        return rig;
    }
    let rig = Arc::new(person(who));
    if let Ok(mut m) = FOLK.lock() {
        m.insert(who, rig.clone());
    }
    rig
}

/// Sculpts all of these, on as many threads as there are.
pub fn gather(who: &[Who]) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let hands = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8);
    std::thread::scope(|s| {
        for _ in 0..hands.min(who.len()) {
            s.spawn(|| while let Some(w) = who.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                someone(*w);
            });
        }
    });
}

/// What lies about below, each sculpted once, by whoever wants it first.
pub fn dressed(n: usize) -> &'static Shape {
    static ALL: [std::sync::OnceLock<Shape>; DRESSING] = [const { std::sync::OnceLock::new() }; DRESSING];
    ALL[n].get_or_init(|| dressing(n))
}

/// All of it now, on as many threads as there are, for those who go down in a hurry.
pub fn dressed_all() -> impl Iterator<Item = &'static Shape> {
    std::thread::scope(|s| {
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8);
        for hand in 0..hands {
            s.spawn(move || (hand..DRESSING).step_by(hands).for_each(|n| _ = dressed(n)));
        }
    });
    (0..DRESSING).map(dressed)
}

/// Sculpts what walks below in the background, those met first, first. It keeps out of the
/// way of the picture: one thread, and a breath between each. It stops when what this gives is
/// dropped, which is when the game is left.
pub fn begin() -> Arc<()> {
    let here = Arc::new(());
    let wanted = Arc::downgrade(&here);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(2));
        for n in 0..DRESSING {
            if wanted.strong_count() == 0 {
                return;
            }
            dressed(n);
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        for kind in Kind::all() {
            if wanted.strong_count() == 0 {
                return;
            }
            made(kind);
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    });
    here
}

/// One of those on the shelves of the crypt.
pub fn kept() -> Shape {
    skull(OLD, Mouth::Open(0.012)).moved(Transform::from_xyz(0.0, 0.02, 0.0))
}

/// Two arms come up behind a box and over its lid, and the fingers hold the edge. About the
/// hinge of the lid.
pub fn holding() -> Shape {
    with(Shape::default(), |s| {
        for side in [-1.0f32, 1.0] {
            let x = side * 0.17;
            let (root, elbow, wrist) = (v(side * 0.30, -0.42, 0.16), v(side * 0.27, 0.40, 0.10), v(x, 0.212, -0.33));
            s.tube(&[(root, 0.026), (root.lerp(elbow, 0.12), 0.017), (root.lerp(elbow, 0.9), 0.016), (elbow, 0.028)], 6, OLD);
            for o in [-1.0f32, 1.0] {
                let across = v(o * 0.014, 0.0, 0.0);
                s.tube(&[(elbow + across, 0.015), (elbow.lerp(wrist, 0.5) + across * 1.5, 0.0095), (wrist + across, 0.013)], 5, OLD);
            }
            s.tube(&[(wrist + v(0.0, 0.004, 0.02), 0.018), (wrist + v(0.0, 0.0, -0.02), 0.020)], 6, OLD);
            for i in 0..4 {
                let f = i as f32 - 1.5;
                let long = [0.0, 0.028, 0.022, -0.012][i];
                s.tube(&[
                    (wrist + v(f * 0.014, 0.0, -0.02), 0.0085),
                    (v(x + f * 0.034, 0.172, -0.455), 0.0115),
                    (v(x + f * 0.042, 0.112, -0.545), 0.0095),
                    (v(x + f * 0.043, 0.035 - long, -0.580), 0.0090),
                    (v(x + f * 0.042, -0.030 - long, -0.572), 0.0022),
                ], 5, OLD);
            }
            s.tube(&[(wrist + v(-side * 0.020, 0.0, -0.01), 0.0095), (v(x - side * 0.085, 0.188, -0.40), 0.0105), (v(x - side * 0.115, 0.165, -0.47), 0.0030)], 5, OLD);
        }
    })
}

/// A hand come up out of the floor with the stub of a candle in it.
pub fn holder() -> Shape {
    with(Shape::default(), |s| {
        let mut c = Clay::new(0.04, 0.012);
        for i in 0..6 {
            let a = i as f32 * 1.05;
            c.ball(v(a.cos() * 0.15, 0.0, a.sin() * 0.14), v(0.10, 0.055, 0.09), STONE.dim(0.8));
        }
        c.ball(v(0.0, 0.0, 0.03), v(0.13, 0.06, 0.12), STONE.dim(0.7));
        c.fire(0.026, s);
        let mut c = Clay::new(0.018, 0.0020);
        c.bone(v(0.02, -0.04, 0.10), v(0.0, 0.64, 0.050), 0.050, 0.027, CORPSE).ball(v(0.012, 0.24, 0.085), v(0.056, 0.13, 0.052), CORPSE).egg(v(0.0, 0.725, 0.046), v(0.043, 0.062, 0.022), Quat::IDENTITY, CORPSE);
        c.fire(0.014, s);
        let mut c = Clay::new(0.004, 0.0010);
        for i in 0..4 {
            let y = 0.690 + i as f32 * 0.0255;
            c.bone(v(0.034, y, 0.040), v(0.050, y + 0.004, -0.004), 0.0125, 0.0115, CORPSE).bone(v(0.050, y + 0.004, -0.004), v(0.018, y, -0.046), 0.0112, 0.0100, CORPSE).bone(v(0.018, y, -0.046), v(-0.020, y - 0.004, -0.042), 0.0100, 0.0075, CORPSE);
        }
        c.bone(v(-0.034, 0.700, 0.040), v(-0.052, 0.745, 0.000), 0.0145, 0.0125, CORPSE).bone(v(-0.052, 0.745, 0.000), v(-0.022, 0.790, -0.040), 0.0120, 0.0085, CORPSE);
        c.fire(0.0085, s);
        s.tube(&[(v(0.0, 0.655, 0.0), 0.030), (v(0.0, 0.92, 0.0), 0.029), (v(0.003, 0.945, 0.0), 0.022), (v(0.0, 0.936, 0.0), 0.006)], 8, WAX);
        s.tube(&[(v(0.0, 0.93, 0.0), 0.004), (v(0.004, 0.965, 0.0), 0.003)], 4, VOID);
        // It has run down over the fingers.
        for i in 0..7 {
            let a = i as f32 * 0.9;
            let long = 0.07 + 0.05 * ((i * 5) % 4) as f32;
            s.tube(&[(v(a.cos() * 0.028, 0.935, a.sin() * 0.028), 0.007), (v(a.cos() * 0.033, 0.935 - long * 0.6, a.sin() * 0.033), 0.0065), (v(a.cos() * 0.036, 0.935 - long, a.sin() * 0.036), 0.009)], 4, WAX);
        }
    })
}

/// Loose skulls and bones, for a floor nobody sweeps.
pub fn remains(n: u32) -> Shape {
    with(Shape::default(), |s| {
        s.join(&skull(OLD, Mouth::Open(0.02)), Transform::from_xyz(0.0, 0.02, 0.0).with_rotation(Quat::from_rotation_y(n as f32 * 1.7) * zed(0.9)));
        for i in 0..5 {
            let a = (i + n) as f32 * 1.9;
            let p = v(a.cos() * 0.24, 0.025, a.sin() * 0.24);
            s.tube(&[(p, 0.022), (p + v((a * 1.7).cos() * 0.03, 0.008, 0.03), 0.013), (p + v((a * 1.7).cos() * 0.26, 0.0, (a * 1.7).sin() * 0.26), 0.021)], 5, OLD);
        }
    })
}

/// What is left lying about, by what it is; each stands with its back (+z) to a wall.
pub const DRESSING: usize = 21;
/// Where those of the places aside begin: two to each.
pub const ASIDE: usize = 9;
/// And those that grow out of a wall, towards +z.
pub const GROWN: usize = 17;
/// Those that hang from above, with the ceiling at nought.
pub const HUNG: [usize; 2] = [6, 7];
pub const CANDLES: usize = 3;

pub fn dressing(n: usize) -> Shape {
    let blood = |s: &mut Shape, at: Vec3, r: f32| {
        let mut c = Clay::new(0.05, 0.0);
        for i in 0..6 {
            let a = i as f32 * 2.4;
            c.ball(at + v(a.cos() * r * 0.6, -0.006, a.sin() * r * 0.6), v(r * (0.35 + (i % 3) as f32 * 0.14), 0.016, r * (0.32 + (i % 2) as f32 * 0.16)), Stain(0x3c_08_08, 0.18));
        }
        c.fire(0.026, s);
    };
    match n {
        0 | 1 => remains(n as u32),
        // Someone who sat down to rest.
        2 => with(Shape::default(), |s| {
            let turn = ex(-0.28);
            let up = v(0.0, -0.78, 0.0);
            s.join(&over(bones(OLD, 0.14), &with(Shape::default(), |s| { s.skirt(v(0.0, 1.45, -0.08), 0.18, 0.12, v(0.0, -0.50, 0.0), 0.02, 0.8, SHROUD.dim(0.7)); })), Transform::from_translation(up).with_rotation(turn));
            s.join(&skull(OLD, Mouth::Open(0.03)), Transform::from_xyz(0.03, 0.68, -0.02).with_rotation(zed(0.35) * ex(-0.75)));
            for x in [-1.0f32, 1.0] {
                s.join(&bone_leg(OLD), Transform::from_xyz(x * 0.11, 0.10, -0.02).with_rotation(Quat::from_rotation_y(x * -0.25) * ex(1.38)));
                s.join(&bone_arm(OLD, 0.06), Transform::from_xyz(x * 0.20, 0.60, 0.06).with_rotation(zed(x * 0.20) * ex(0.25)));
            }
            blood(s, v(0.05, 0.0, -0.2), 0.42);
        }),
        CANDLES => with(Shape::default(), |s| {
            for i in 0..11 {
                let a = i as f32 * 2.4;
                let r = 0.05 + i as f32 * 0.021;
                candle(s, v(a.cos() * r, 0.0, a.sin() * r * 0.7), 0.05 + ((i * 7) % 5) as f32 * 0.036, i % 3 != 1);
            }
            s.join(&skull(OLD, Mouth::Wired), Transform::from_xyz(0.02, 0.02, 0.05));
        }),
        // A warning, or a joke.
        4 => with(Shape::default(), |s| {
            for (i, (x, z, h)) in [(-0.22f32, 0.05f32, 1.35f32), (0.05, 0.12, 1.72), (0.28, 0.0, 1.18)].into_iter().enumerate() {
                s.tube(&[(v(x, 0.0, z), 0.024), (v(x + 0.02, h * 0.6, z), 0.020), (v(x + 0.01, h + 0.16, z), 0.004)], 5, HAFT);
                s.join(&if i == 1 { face(GREY, Mouth::Sewn, 1.0) } else { skull(OLD, Mouth::Wired) }, Transform::from_xyz(x + 0.01, h - 0.06, z).with_rotation(Quat::from_rotation_y(i as f32 * 0.5 - 0.4) * zed(0.12)));
                s.rag(&[v(x - 0.02, h - 0.04, z - 0.02), v(x + 0.03, h - 0.04, z - 0.02)], v(0.0, -0.30, 0.0), 0.7, DRIED);
            }
        }),
        5 => with(Shape::default(), |s| blood(s, v(0.0, 0.0, -0.3), 0.75)),
        // Hung, and left hanging.
        6 => with(Shape::default(), |s| {
            s.chain(v(0.0, 0.0, 0.0), v(0.0, -1.35, 0.0), 0.0, IRON);
            for y in [-1.38f32, -1.95, -2.62] {
                let ring: Vec<_> = (0..=12).map(|i| { let a = i as f32 / 12.0 * TAU; (v(a.cos() * 0.25, y, a.sin() * 0.25), 0.014) }).collect();
                s.tube(&ring, 4, RUST);
            }
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU;
                s.tube(&[(v(0.0, -1.24, 0.0), 0.010), (v(a.cos() * 0.25, -1.40, a.sin() * 0.25), 0.012), (v(a.cos() * 0.27, -2.0, a.sin() * 0.27), 0.012), (v(a.cos() * 0.24, -2.64, a.sin() * 0.24), 0.012)], 4, IRON);
            }
            s.join(&bones(OLD, 0.20), Transform::from_xyz(0.02, -3.32, -0.02).with_rotation(ex(-0.05)));
            s.join(&skull(OLD, Mouth::Open(0.04)), Transform::from_xyz(0.03, -1.86, -0.18).with_rotation(ex(-0.7) * zed(0.2)));
            s.join(&bone_arm(OLD, 0.06), Transform::from_xyz(-0.17, -1.92, -0.10).with_rotation(zed(-0.35) * ex(0.7)));
        }),
        7 => with(Shape::default(), |s| {
            s.chain(v(-0.12, 0.0, 0.0), v(-0.10, -1.9, 0.0), 0.0, IRON).chain(v(0.16, 0.0, 0.05), v(0.18, -1.35, 0.05), 0.0, RUST);
            s.bow(v(-0.10, -1.88, 0.0), v(-0.10, -2.20, -0.16), v(-0.10, -2.02, -0.17), 0.013, 0.003, IRON);
            s.bow(v(0.18, -1.33, 0.05), v(0.18, -1.62, -0.10), v(0.18, -1.46, -0.12), 0.013, 0.003, IRON);
        }),
        ASIDE.. => aside::dressing(n - ASIDE),
        // Where the bells were taken, somebody has been leaving things.
        _ => with(Shape::default(), |s| {
            for i in 0..12 {
                let a = i as f32 * 2.4;
                let layer = if i < 7 { 0.0 } else if i < 11 { 0.13 } else { 0.25 };
                let r = if i < 7 { 0.20 } else if i < 11 { 0.10 } else { 0.0 };
                s.join(&skull(if i % 3 == 0 { BONE.dim(0.7) } else { OLD }, Mouth::Shut), Transform::from_xyz(a.cos() * r, layer - 0.01, a.sin() * r * 0.8).with_rotation(Quat::from_rotation_y((i as f32 * 1.3).sin() * 0.7) * zed((i as f32).cos() * 0.25)));
            }
            candle(s, v(0.0, 0.46, 0.0), 0.10, true);
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_grip_meets_the_wrist_for_both_weapon_axes() {
        for left in [false, true] {
            for vertical in [false, true] {
                let mut arm = Shape::default();
                grasp(&mut arm, Shape::default(), BONE, left, -0.35, vertical);
                assert!(arm.lit.places().all(|(p, carried)| carried && p.is_finite()));
                assert!(arm.lit.places().any(|(p, _)| p.distance(WRIST) < 0.025));
            }
        }
    }

    #[test]
    fn everything_has_a_body_that_stands_on_the_floor() {
        for kind in Kind::all() {
            let rig = foe(kind);
            let many: usize = rig.parts.iter().map(|p| p.shape.many()).sum();
            assert!(many > 800, "{kind:?} is hardly there: {many}");
            assert!(many < 110_000, "{kind:?} is too much: {many}");
        }
    }
}
