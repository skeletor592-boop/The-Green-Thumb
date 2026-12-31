//! What is carried to kill with. A weapon lies along -z with its grip at nought and its edges
//! up and down, and every one of them has been used.

use oz_engine::sculpt::{Clay, Shape, Stain, v};
use crate::data::{arms::Weapon, gear::Held};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const STEEL: Stain = Stain(0x5a_5c_62, 0.34);
pub const IRON: Stain = Stain(0x30_31_37, 0.40);
pub const RUST: Stain = Stain(0x4a_2a_1b, 0.50);
pub const BRONZE: Stain = Stain(0x52_40_22, 0.46);
pub const BONE: Stain = Stain(0x8a_7b_5e, 0.42);
pub const LEATHER: Stain = Stain(0x2c_1d_15, 0.40);
pub const HAFT: Stain = Stain(0x32_24_1a, 0.42);
pub const WRAP: Stain = Stain(0x52_46_38, 0.52);
pub const GORE: Stain = Stain(0x3a_0b_0a, 0.42);
pub const VOID: Stain = Stain(0x03_02_04, 1.0);
pub const ROPE: Stain = Stain(0x56_45_2d, 0.46);

/// A grip with cord wound about it.
fn grip(s: &mut Shape, from: f32, to: f32, r: f32, core: Stain, cord: Stain) {
    s.tube(&[(v(0.0, 0.0, from), r), (v(0.0, 0.0, to), r * 0.95)], 7, core);
    let many = ((from - to).abs() / 0.024) as i32;
    for i in 0..many {
        let z = from + (to - from) * (i as f32 + 0.5) / many as f32;
        s.tube(&[(v(0.0, r * 0.5, z + 0.004), r * 0.86), (v(0.0, -r * 0.5, z - 0.008), r * 0.86)], 5, cord.dim(if i % 2 == 0 { 1.0 } else { 0.7 }));
    }
}

/// Blood gone brown, where it runs to.
fn stained(s: &mut Shape, z: f32, y: f32, long: f32) {
    s.blade(&[(z, 0.0, y, 0.0075), (z - long * 0.6, y * 0.2, y * 0.9, 0.0075), (z - long, y * 0.6, y * 0.7, 0.006)], GORE, 0.6);
}

pub fn weapon(w: Weapon) -> Shape {
    let s = &mut Shape::default();
    match w {
        Weapon::Dagger => {
            // A misericorde: long, thin, and only for the one thing.
            grip(s, 0.075, -0.055, 0.014, BONE, LEATHER);
            let mut c = Clay::new(0.008, 0.001);
            c.ball(v(0.0, 0.0, 0.09), Vec3::splat(0.019), IRON).bone(v(0.0, -0.055, -0.052), v(0.0, 0.0, -0.066), 0.007, 0.012, IRON).bone(v(0.0, 0.0, -0.066), v(0.0, 0.055, -0.052), 0.012, 0.007, IRON);
            c.fire(0.006, s);
            s.blade(&[(-0.065, -0.019, 0.019, 0.008), (-0.20, -0.015, 0.016, 0.0065), (-0.34, -0.008, 0.010, 0.004), (-0.39, 0.001, 0.002, 0.001)], STEEL, 0.5);
            stained(s, -0.22, 0.010, 0.13);
        }
        Weapon::Sword => {
            grip(s, 0.10, -0.075, 0.0155, HAFT, LEATHER);
            let mut c = Clay::new(0.012, 0.0012);
            c.slab(v(0.0, 0.0, 0.122), v(0.013, 0.027, 0.022), 0.010, Quat::IDENTITY, IRON);
            // The guard droops toward the blade, and one side of it is bent.
            c.bone(v(0.0, 0.0, -0.09), v(0.004, 0.085, -0.100), 0.015, 0.009, IRON).bone(v(0.004, 0.085, -0.100), v(0.010, 0.118, -0.128), 0.010, 0.012, IRON);
            c.bone(v(0.0, 0.0, -0.09), v(0.0, -0.085, -0.098), 0.015, 0.009, IRON).bone(v(0.0, -0.085, -0.098), v(-0.004, -0.112, -0.112), 0.010, 0.012, IRON);
            c.fire(0.007, s);
            s.blade(&[(-0.09, -0.027, 0.027, 0.0095), (-0.42, -0.024, 0.025, 0.0080), (-0.78, -0.019, 0.020, 0.0060), (-0.90, -0.011, 0.013, 0.0045), (-0.97, 0.0, 0.001, 0.001)], STEEL, 0.8);
            // The fuller, black with old oil.
            s.blade(&[(-0.10, -0.006, 0.006, 0.0102), (-0.46, -0.005, 0.005, 0.0086), (-0.62, -0.001, 0.001, 0.0075)], VOID, 0.0);
            stained(s, -0.52, 0.018, 0.34);
            s.tube(&[(v(0.0, 0.03, -0.078), 0.020), (v(0.0, -0.03, -0.074), 0.020)], 6, WRAP);
        }
        Weapon::Axe => {
            s.tube(&[(v(0.0, 0.01, 0.20), 0.017), (v(0.0, -0.004, 0.0), 0.0155), (v(0.0, 0.006, -0.30), 0.0165), (v(0.0, 0.0, -0.66), 0.018)], 7, HAFT);
            grip(s, 0.10, -0.08, 0.018, HAFT, WRAP);
            let mut c = Clay::new(0.012, 0.0015);
            c.slab(v(0.0, 0.0, -0.60), v(0.024, 0.034, 0.045), 0.010, Quat::IDENTITY, IRON).bone(v(0.0, 0.03, -0.60), v(0.0, 0.085, -0.585), 0.018, 0.006, IRON);
            c.fire(0.008, s);
            // The beard hangs back down the haft.
            let mut beard = [(-0.735, -0.200, -0.165, 0.002), (-0.70, -0.205, -0.075, 0.007), (-0.64, -0.200, -0.02, 0.013), (-0.57, -0.192, -0.02, 0.013), (-0.52, -0.188, -0.085, 0.009), (-0.46, -0.180, -0.125, 0.006), (-0.425, -0.170, -0.155, 0.002)];
            beard.reverse();
            s.blade(&beard, IRON.dim(1.35), 0.7);
            let mut edge = Shape::default();
            edge.blade(&[(-0.42, -0.178, -0.158, 0.003), (-0.57, -0.206, -0.168, 0.006), (-0.74, -0.206, -0.180, 0.003)], STEEL.dim(1.2), 0.9);
            s.join(&edge, Transform::IDENTITY);
            stained(s, -0.52, -0.17, 0.16);
        }
        Weapon::Spear => {
            s.tube(&[(v(0.0, 0.0, 0.72), 0.013), (v(0.0, 0.006, 0.1), 0.016), (v(0.0, -0.004, -0.6), 0.0165), (v(0.0, 0.0, -1.24), 0.014)], 6, HAFT);
            for (z, n) in [(-0.10, 7), (-1.16, 5)] {
                for i in 0..n {
                    s.tube(&[(v(0.0, 0.008, z - i as f32 * 0.018), 0.019), (v(0.0, -0.008, z - 0.006 - i as f32 * 0.018), 0.019)], 6, ROPE.dim(0.8));
                }
            }
            s.blade(&[(-1.24, -0.012, 0.012, 0.012), (-1.29, -0.043, 0.043, 0.010), (-1.36, -0.036, 0.034, 0.008), (-1.52, -0.012, 0.013, 0.005), (-1.60, 0.0, 0.001, 0.001)], STEEL, 0.8);
            stained(s, -1.32, 0.026, 0.2);
            // Somebody's hair.
            for i in 0..5 {
                let a = i as f32;
                s.rag(&[v(-0.012 + a * 0.006, -0.012, -1.20), v(-0.010 + a * 0.006, -0.012, -1.17)], v((a - 2.0) * 0.02, -0.16 - a * 0.012, 0.03), 0.5, Stain(0x12_0e_0d, 0.3));
            }
        }
        Weapon::Mace => {
            s.tube(&[(v(0.0, 0.0, 0.16), 0.017), (v(0.0, 0.0, -0.50), 0.015)], 7, IRON);
            grip(s, 0.13, -0.09, 0.0175, HAFT, LEATHER);
            let mut c = Clay::new(0.010, 0.0025);
            c.turned(v(0.0, 0.0, -0.58), Quat::from_rotation_x(-FRAC_PI_2), &[(-0.10, 0.018), (-0.06, 0.045), (0.05, 0.050), (0.09, 0.020)], 1.0, IRON);
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU;
                let out = v(a.cos(), a.sin(), 0.0);
                c.bone(out * 0.03 + v(0.0, 0.0, -0.50), out * 0.082 + v(0.0, 0.0, -0.575), 0.010, 0.0085, IRON).bone(out * 0.082 + v(0.0, 0.0, -0.575), out * 0.03 + v(0.0, 0.0, -0.66), 0.0085, 0.008, RUST);
            }
            c.fire(0.0085, s);
            s.blade(&[(-0.655, -0.012, 0.012, 0.012), (-0.76, 0.0, 0.001, 0.001)], IRON.dim(1.3), 0.2);
        }
        Weapon::Bow => {
            // Held upright: the limbs run up and down, the string is nearer the eye. Yew, horn and sinew.
            let bend = |t: f32| v(0.0, t * 0.62, 0.01 + t.abs().powf(1.8) * 0.30 - (t.abs() - 0.86).max(0.0) * 1.3);
            for side in [-1.0f32, 1.0] {
                let limb: Vec<_> = (0..=9).map(|i| { let t = i as f32 / 9.0; (bend(t * side), 0.019 - t * 0.010) }).collect();
                s.tube(&limb, 6, HAFT);
                for i in 0..4 {
                    let p = bend(side * (0.22 + i as f32 * 0.17));
                    s.tube(&[(p - Vec3::Y * 0.012, 0.0195 - i as f32 * 0.002), (p + Vec3::Y * 0.012, 0.0195 - i as f32 * 0.002)], 6, WRAP.dim(0.8));
                }
                s.tube(&[(bend(side * 0.93), 0.012), (bend(side), 0.006)], 5, BONE);
            }
            s.tube(&[(v(0.0, -0.07, 0.01), 0.023), (v(0.0, 0.07, 0.01), 0.023)], 7, LEATHER);
            s.tube(&[(bend(-0.95), 0.0028), (bend(0.95), 0.0028)], 4, BONE.dim(0.8));
        }
        Weapon::Staff => {
            // A gallows branch, and something in the fork of it that has not gone out.
            s.tube(&[(v(0.0, 0.0, 0.56), 0.014), (v(0.008, 0.012, 0.2), 0.019), (v(-0.006, -0.008, -0.2), 0.0165), (v(0.006, 0.010, -0.55), 0.020), (v(0.0, 0.0, -0.84), 0.024)], 7, HAFT);
            for (y, x) in [(1.0f32, 0.3f32), (-1.0, -0.2), (0.1, -0.9)] {
                s.bow(v(0.0, 0.0, -0.82), v(x * 0.12, y * 0.12, -0.90), v(x * 0.03, y * 0.055, -1.06), 0.015, 0.004, HAFT);
            }
            let mut c = Clay::new(0.012, 0.002);
            c.ball(v(0.0, 0.0, -0.93), v(0.034, 0.040, 0.042), BONE).ball(v(0.0, 0.018, -0.962), v(0.013, 0.010, 0.02), VOID).cut().ball(v(0.0, -0.014, -0.966), v(0.013, 0.010, 0.02), VOID).cut();
            c.fire(0.007, s);
            s.ember(v(0.0, 0.0, -0.945), 0.017, 0x9a_c8_d8);
            s.chain(v(0.0, -0.05, -0.86), v(0.0, -0.10, -0.72), 0.05, IRON);
        }
        Weapon::Handbell => {
            grip(s, 0.12, -0.10, 0.017, HAFT, LEATHER);
            let mut c = Clay::new(0.004, 0.0012);
            let turn = Quat::from_rotation_x(-FRAC_PI_2);
            c.turned(v(0.0, 0.0, -0.12), turn, &[(0.0, 0.022), (0.03, 0.052), (0.12, 0.066), (0.19, 0.088), (0.225, 0.110)], 1.0, BRONZE);
            c.turned(v(0.0, 0.0, -0.12), turn, &[(0.035, 0.030), (0.12, 0.054), (0.24, 0.098)], 1.0, VOID).cut();
            c.fire(0.008, s);
            // There is no tongue in it. Someone has hung a knuckle there instead.
            s.chain(v(0.0, 0.0, -0.18), v(0.0, -0.01, -0.30), 0.0, IRON);
            s.tube(&[(v(0.0, -0.01, -0.29), 0.014), (v(0.0, -0.01, -0.36), 0.019)], 6, BONE);
        }
        Weapon::Greatblade => {
            grip(s, 0.26, -0.12, 0.019, HAFT, LEATHER);
            let mut c = Clay::new(0.014, 0.002);
            c.slab(v(0.0, 0.0, 0.285), v(0.018, 0.034, 0.026), 0.012, Quat::IDENTITY, IRON);
            c.bone(v(0.0, 0.0, -0.15), v(0.0, 0.165, -0.17), 0.021, 0.012, IRON).bone(v(0.0, 0.0, -0.15), v(0.0, -0.165, -0.17), 0.021, 0.012, IRON);
            c.fire(0.009, s);
            s.blade(&[(-0.15, -0.030, 0.030, 0.013), (-0.27, -0.028, 0.028, 0.013), (-0.31, -0.070, 0.068, 0.012), (-0.36, -0.048, 0.046, 0.012), (-0.85, -0.044, 0.047, 0.010), (-1.18, -0.036, 0.040, 0.008), (-1.30, -0.010, 0.030, 0.005), (-1.37, 0.012, 0.014, 0.001)], STEEL.dim(0.85), 1.0);
            s.blade(&[(-0.18, -0.010, 0.010, 0.0145), (-0.75, -0.008, 0.008, 0.0115), (-0.92, -0.002, 0.002, 0.010)], VOID, 0.0);
            stained(s, -0.70, 0.036, 0.42);
            for i in 0..5 {
                s.tube(&[(v(0.0, 0.024, -0.18 - i as f32 * 0.018), 0.018), (v(0.0, -0.024, -0.185 - i as f32 * 0.018), 0.018)], 6, WRAP);
            }
        }
        Weapon::Scythe => {
            s.tube(&[(v(0.0, 0.0, 0.52), 0.015), (v(0.0, 0.03, 0.1), 0.018), (v(0.0, 0.0, -0.5), 0.018), (v(0.0, 0.03, -1.10), 0.017)], 7, HAFT);
            grip(s, 0.10, -0.10, 0.021, HAFT, WRAP);
            s.tube(&[(v(0.0, 0.06, -1.08), 0.020), (v(0.0, -0.04, -1.10), 0.024)], 7, IRON);
            // The blade is laid along its own line, and curves back.
            let mut b = Shape::default();
            b.blade(&[(0.0, -0.026, 0.040, 0.010), (-0.22, -0.020, 0.052, 0.008), (-0.46, -0.040, 0.022, 0.006), (-0.64, -0.090, -0.046, 0.004), (-0.76, -0.148, -0.142, 0.001)], STEEL, 1.0);
            b.blade(&[(-0.30, 0.030, 0.050, 0.0095), (-0.50, -0.010, 0.012, 0.007)], GORE, 0.4);
            s.join(&b, Transform::from_xyz(0.0, -0.03, -1.10).with_rotation(Quat::from_rotation_x(-FRAC_PI_2 + 0.12)));
        }
        Weapon::Hooks => {
            grip(s, 0.10, -0.09, 0.016, HAFT, WRAP);
            s.bow(v(0.0, 0.0, -0.08), v(0.0, 0.0, -0.66), v(0.0, -0.17, -0.56), 0.013, 0.011, IRON);
            s.bow(v(0.0, -0.165, -0.56), v(0.0, -0.21, -0.50), v(0.0, -0.17, -0.42), 0.011, 0.002, STEEL);
            s.tube(&[(v(0.0, -0.045, -0.06), 0.009), (v(0.0, 0.045, -0.06), 0.009)], 5, IRON);
        }
        Weapon::Lantern => {
            grip(s, 0.14, -0.14, 0.017, HAFT, LEATHER);
            s.chain(v(0.0, 0.0, -0.15), v(0.0, 0.0, -0.62), 0.02, IRON.dim(1.2));
            let turn = Quat::from_rotation_x(-FRAC_PI_2);
            let mut c = Clay::new(0.006, 0.002);
            c.turned(v(0.0, 0.0, -0.62), turn, &[(0.0, 0.018), (0.02, 0.075), (0.05, 0.082)], 1.0, IRON);
            c.turned(v(0.0, 0.0, -0.84), turn, &[(0.0, 0.085), (0.03, 0.075), (0.06, 0.012)], 1.0, IRON);
            c.fire(0.010, s);
            for i in 0..6 {
                let a = i as f32 / 6.0 * TAU;
                let p = v(a.cos() * 0.074, a.sin() * 0.074, 0.0);
                s.tube(&[(p + v(0.0, 0.0, -0.66), 0.008), (p * 1.12 + v(0.0, 0.0, -0.75), 0.008), (p + v(0.0, 0.0, -0.85), 0.008)], 5, IRON);
            }
            for (o, r) in [(v(0.0, 0.0, -0.75), 0.040), (v(0.012, 0.02, -0.77), 0.026)] {
                s.ember(o, r, 0xe8_98_38);
            }
        }
        Weapon::Shortsword => {
            // Broad at the hip and thick in the back: made for close rooms.
            grip(s, 0.085, -0.065, 0.0155, HAFT, WRAP);
            let mut c = Clay::new(0.010, 0.0014);
            c.ball(v(0.0, 0.0, 0.104), v(0.022, 0.026, 0.020), BRONZE).slab(v(0.0, 0.0, -0.078), v(0.016, 0.062, 0.012), 0.008, Quat::IDENTITY, BRONZE);
            c.fire(0.007, s);
            s.blade(&[(-0.085, -0.026, 0.026, 0.0095), (-0.24, -0.024, 0.026, 0.0085), (-0.40, -0.030, 0.033, 0.0070), (-0.50, -0.020, 0.022, 0.0050), (-0.58, 0.0, 0.001, 0.001)], STEEL.dim(1.1), 0.7);
            s.blade(&[(-0.10, -0.005, 0.005, 0.0102), (-0.36, -0.004, 0.004, 0.0082)], VOID, 0.0);
            stained(s, -0.34, 0.022, 0.18);
        }
        Weapon::Rapier => {
            grip(s, 0.095, -0.060, 0.013, HAFT, LEATHER);
            let mut c = Clay::new(0.008, 0.001);
            c.ball(v(0.0, 0.0, 0.112), v(0.017, 0.017, 0.022), IRON).turned(v(0.0, 0.0, -0.062), Quat::from_rotation_x(-FRAC_PI_2), &[(0.0, 0.056), (0.018, 0.047), (0.03, 0.018)], 1.0, IRON);
            c.fire(0.007, s);
            // The bow over the knuckles, and the long crossbar.
            s.bow(v(0.0, 0.050, -0.066), v(0.0, 0.082, 0.02), v(0.0, 0.012, 0.105), 0.005, 0.005, IRON.dim(1.2));
            s.tube(&[(v(0.0, -0.11, -0.076), 0.006), (v(0.0, 0.0, -0.070), 0.0075), (v(0.0, 0.11, -0.082), 0.006)], 5, IRON.dim(1.2));
            s.blade(&[(-0.08, -0.013, 0.013, 0.0075), (-0.55, -0.0095, 0.0095, 0.0055), (-0.95, -0.006, 0.006, 0.0035), (-1.10, 0.0, 0.001, 0.001)], STEEL.dim(1.25), 0.25);
            stained(s, -0.78, 0.006, 0.24);
        }
        Weapon::Flail => {
            s.tube(&[(v(0.0, 0.0, 0.18), 0.017), (v(0.0, 0.004, -0.34), 0.0155)], 7, HAFT);
            grip(s, 0.12, -0.09, 0.0175, HAFT, WRAP);
            s.tube(&[(v(0.0, 0.0, -0.32), 0.021), (v(0.0, 0.0, -0.37), 0.019)], 7, IRON);
            s.chain(v(0.0, 0.0, -0.37), v(0.0, -0.03, -0.66), 0.03, IRON.dim(1.25));
            let mut c = Clay::new(0.010, 0.0022);
            let ball = v(0.0, -0.03, -0.735);
            c.ball(ball, Vec3::splat(0.066), IRON);
            for i in 0..14 {
                // Spread over the ball as seeds are over a flower.
                let y = 1.0 - (i as f32 + 0.5) / 7.0;
                let (a, r) = (i as f32 * 2.4, (1.0 - y * y).sqrt());
                let out = v(a.cos() * r, y, a.sin() * r);
                c.bone(ball + out * 0.055, ball + out * 0.102, 0.014, 0.003, if i % 4 == 1 { RUST } else { IRON });
            }
            c.fire(0.009, s);
        }
        Weapon::Maul => {
            s.tube(&[(v(0.0, 0.0, 0.46), 0.018), (v(0.0, 0.008, 0.0), 0.020), (v(0.0, 0.0, -0.92), 0.021)], 7, HAFT);
            grip(s, 0.10, -0.10, 0.0225, HAFT, WRAP);
            let mut c = Clay::new(0.012, 0.005);
            // A lump off a tomb, banded so that it stays one lump.
            c.slab(v(0.0, 0.0, -0.90), v(0.078, 0.165, 0.092), 0.022, Quat::IDENTITY, Stain(0x46_45_48, 0.6));
            c.slab(v(0.0, 0.105, -0.90), v(0.084, 0.014, 0.098), 0.008, Quat::IDENTITY, IRON).slab(v(0.0, -0.105, -0.90), v(0.084, 0.014, 0.098), 0.008, Quat::IDENTITY, IRON);
            c.ball(v(0.085, 0.02, -0.92), v(0.028, 0.045, 0.040), VOID).cut();
            c.fire(0.013, s);
            s.blade(&[(-0.83, -0.172, -0.150, 0.05), (-0.97, -0.172, -0.150, 0.05)], GORE, 0.5);
        }
        Weapon::Crossbow => {
            grip(s, 0.075, -0.045, 0.016, HAFT, LEATHER);
            let mut c = Clay::new(0.010, 0.0016);
            c.slab(v(0.0, 0.032, -0.16), v(0.017, 0.016, 0.20), 0.008, Quat::IDENTITY, HAFT).slab(v(0.0, 0.050, -0.03), v(0.012, 0.010, 0.03), 0.004, Quat::IDENTITY, IRON);
            c.fire(0.008, s);
            for side in [-1.0f32, 1.0] {
                s.bow(v(0.0, 0.040, -0.335), v(side * 0.13, 0.040, -0.335), v(side * 0.215, 0.040, -0.245), 0.012, 0.007, IRON.dim(1.2));
                s.tube(&[(v(side * 0.212, 0.044, -0.246), 0.0026), (v(0.0, 0.052, -0.075), 0.0026)], 4, BONE.dim(0.8));
            }
            s.tube(&[(v(0.0, 0.055, -0.07), 0.0055), (v(0.0, 0.055, -0.36), 0.0055)], 5, HAFT.dim(1.4));
            s.blade(&[(-0.36, 0.044, 0.066, 0.008), (-0.42, 0.055, 0.056, 0.001)], STEEL, 0.4);
            s.tube(&[(v(0.0, 0.010, -0.36), 0.005), (v(0.0, -0.028, -0.385), 0.005), (v(0.0, 0.010, -0.41), 0.005)], 5, IRON);
        }
        Weapon::Halberd => {
            s.tube(&[(v(0.0, 0.0, 0.70), 0.014), (v(0.0, 0.006, 0.1), 0.017), (v(0.0, -0.004, -0.6), 0.0175), (v(0.0, 0.0, -1.22), 0.016)], 6, HAFT);
            grip(s, 0.10, -0.10, 0.019, HAFT, WRAP);
            s.tube(&[(v(0.0, 0.0, -1.06), 0.022), (v(0.0, 0.0, -1.26), 0.021)], 7, IRON);
            s.blade(&[(-1.00, -0.150, -0.105, 0.003), (-1.05, -0.172, -0.030, 0.009), (-1.14, -0.182, -0.018, 0.012), (-1.22, -0.170, -0.030, 0.009), (-1.27, -0.150, -0.105, 0.003)], IRON.dim(1.35), 0.7);
            s.blade(&[(-1.10, 0.018, 0.060, 0.010), (-1.135, 0.030, 0.135, 0.006), (-1.17, 0.018, 0.055, 0.010)], STEEL, 0.4);
            s.blade(&[(-1.24, -0.018, 0.018, 0.010), (-1.34, -0.022, 0.022, 0.008), (-1.56, 0.0, 0.001, 0.001)], STEEL, 0.6);
            stained(s, -1.09, -0.15, 0.14);
            for i in 0..4 {
                let a = i as f32;
                s.rag(&[v(-0.012 + a * 0.008, -0.012, -1.02), v(-0.010 + a * 0.008, -0.012, -0.98)], v((a - 1.5) * 0.03, -0.20 - a * 0.02, 0.04), 0.5, Stain(0x3a_12_10, 0.4));
            }
        }
    }
    fittings(s, w);
    std::mem::take(s)
}

/// What the other hand carries when it is neither a weapon nor the old shield.
pub fn held(h: Held) -> Shape {
    let s = &mut Shape::default();
    let ring = |s: &mut Shape, r: Vec2, z: f32, thick: f32, ink: Stain| {
        for i in 0..16 {
            let at = |i: i32| {
                let a = i as f32 / 16.0 * TAU;
                v(a.cos() * r.x, a.sin() * r.y, z)
            };
            s.tube(&[(at(i), thick), (at(i + 1), thick)], 5, ink);
        }
    };
    match h {
        Held::Buckler => {
            let mut c = Clay::new(0.006, 0.0028);
            c.turned(
                v(0.0, 0.0, -0.005),
                Quat::from_rotation_x(-FRAC_PI_2),
                &[(0.0, 0.150), (0.014, 0.140), (0.034, 0.080), (0.040, 0.066), (0.066, 0.052), (0.082, 0.018)],
                1.0,
                IRON.dim(1.15),
            );
            c.fire(0.0105, s);
            ring(s, Vec2::splat(0.150), -0.008, 0.010, BRONZE);
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + 0.2;
                s.tube(
                    &[(v(a.cos() * 0.118, a.sin() * 0.118, -0.018), 0.009), (v(a.cos() * 0.118, a.sin() * 0.118, -0.034), 0.004)],
                    6,
                    BRONZE,
                );
            }
            s.tube(&[(v(-0.09, 0.05, -0.034), 0.002), (v(0.02, 0.0, -0.050), 0.005), (v(0.10, -0.07, -0.030), 0.002)], 4, VOID);
        }
        Held::Tower => {
            let mut c = Clay::new(0.004, 0.004);
            for i in 0..5 {
                let x = -0.20 + i as f32 * 0.10;
                c.slab(
                    v(x, if i == 1 { -0.02 } else { 0.0 }, -0.02 + x * x * 0.7),
                    v(0.048, 0.44, 0.018),
                    0.006,
                    Quat::from_rotation_y(-x * 1.4),
                    HAFT.dim(if i % 2 == 0 { 0.95 } else { 0.72 }),
                );
            }
            c.fire(0.013, s);
            let mut c = Clay::new(0.008, 0.003);
            for y in [-0.32f32, 0.0, 0.32] {
                c.slab(v(0.0, y, -0.040), v(0.235, 0.024, 0.009), 0.004, Quat::IDENTITY, IRON);
            }
            c.slab(v(0.0, 0.0, -0.046), v(0.024, 0.44, 0.009), 0.004, Quat::IDENTITY, IRON).ball(
                v(0.0, 0.0, -0.050),
                v(0.062, 0.062, 0.040),
                IRON.dim(1.2),
            );
            c.fire(0.012, s);
            // It was a door. The knocker is still on it.
            ring(s, Vec2::new(0.042, 0.048), -0.092, 0.007, BRONZE);
            for (x, y) in [(-0.19, 0.32), (0.19, 0.32), (-0.19, -0.32), (0.19, -0.32), (-0.19, 0.0), (0.19, 0.0)] {
                s.tube(&[(v(x, y, -0.045), 0.013), (v(x, y, -0.062), 0.005)], 6, IRON.dim(1.3));
            }
        }
        Held::Torch => {
            s.tube(&[(v(0.0, -0.16, 0.02), 0.014), (v(0.0, 0.02, 0.0), 0.017), (v(0.004, 0.24, -0.02), 0.020)], 7, HAFT);
            for i in 0..5 {
                let y = 0.21 + i as f32 * 0.022;
                s.tube(
                    &[(v(0.012, y, -0.018), 0.032 + (i % 2) as f32 * 0.004), (v(-0.010, y + 0.018, -0.022), 0.034)],
                    7,
                    WRAP.dim(if i > 2 { 0.25 } else { 0.55 }),
                );
            }
            // Several tongues, the bright ones before the dull.
            for (x, z, tall) in
                [(0.0, -0.022, 0.150), (0.024, -0.006, 0.105), (-0.022, -0.010, 0.115), (0.006, 0.008, 0.085), (-0.008, -0.044, 0.075)]
            {
                s.flame(v(x, 0.315, z), tall);
            }
            for (x, y, r) in [(0.0, 0.350, 0.026), (0.014, 0.335, 0.020), (-0.012, 0.338, 0.020), (0.0, 0.385, 0.014)] {
                s.ember(v(x, y, -0.045), r, 0xff_e0_90);
            }
        }
        Held::Book => {
            // Open on the palm, and chained to the wrist so that nobody takes it home.
            let mut c = Clay::new(0.004, 0.0022);
            for x in [-1.0f32, 1.0] {
                let lean = Quat::from_rotation_x(0.55) * Quat::from_rotation_z(x * -0.16);
                c.slab(v(x * 0.088, 0.055, -0.03), v(0.086, 0.008, 0.115), 0.003, lean, Stain(0x2c_16_18, 0.46));
                c.slab(v(x * 0.082, 0.072, -0.034), v(0.076, 0.011, 0.104), 0.003, lean, Stain(0x7c_70_58, 0.36));
            }
            c.fire(0.010, s);
            for x in [-1.0f32, 1.0] {
                for i in 0..5 {
                    let (z, y) = (-0.10 + i as f32 * 0.034, 0.138 - i as f32 * 0.021);
                    s.tube(&[(v(x * 0.030, y - 0.004, z), 0.0025), (v(x * 0.130, y + 0.012, z), 0.0025)], 4, VOID);
                }
            }
            s.ember(v(0.0, 0.092, -0.036), 0.010, 0x9a_c8_d8);
            s.chain(v(-0.17, 0.04, 0.02), v(-0.03, -0.03, 0.08), 0.05, IRON);
        }
        Held::Relic => {
            // A hand, dried, in a silver cuff. The fingers are a little open.
            let skin = Stain(0x5e_4c_38, 0.5);
            let mut c = Clay::new(0.010, 0.0018);
            c.ball(v(0.0, 0.15, -0.01), v(0.036, 0.044, 0.018), skin);
            for i in 0..4 {
                let x = -0.030 + i as f32 * 0.020;
                let long = [0.060, 0.074, 0.070, 0.054][i];
                c.bone(v(x, 0.185, -0.010), v(x * 1.25, 0.185 + long * 0.6, -0.018), 0.0095, 0.0080, skin).bone(
                    v(x * 1.25, 0.185 + long * 0.6, -0.018),
                    v(x * 1.3, 0.185 + long, -0.040),
                    0.0080,
                    0.0055,
                    skin,
                );
            }
            c.bone(v(0.034, 0.145, -0.012), v(0.066, 0.180, -0.030), 0.0105, 0.0070, skin);
            c.fire(0.0068, s);
            s.tube(&[(v(0.0, 0.0, 0.0), 0.024), (v(0.0, 0.06, 0.0), 0.030), (v(0.0, 0.105, -0.004), 0.034)], 9, STEEL);
            s.tube(&[(v(0.0, 0.102, -0.004), 0.038), (v(0.0, 0.115, -0.004), 0.037)], 9, BRONZE);
            s.ember(v(0.0, 0.155, -0.030), 0.009, 0xe8_c0_70);
            s.chain(v(0.03, 0.06, 0.0), v(0.05, -0.06, 0.02), 0.03, BRONZE);
        }
    }
    match h {
        Held::Buckler => {
            ring(s, Vec2::splat(0.101), -0.029, 0.006, BRASS);
            for j in 0..8 {
                let a = TAU * j as f32 / 8.0;
                let dir = v(a.cos(), a.sin(), 0.);
                s.tube(&[(dir * 0.027 - Vec3::Z * 0.047, 0.012), (dir * 0.103 - Vec3::Z * 0.028, 0.003)], 6, BRASS);
            }
        }
        Held::Tower => {
            for side in [-1., 1.] {
                for t in [-1., 1.] {
                    s.tube(
                        &[
                            (v(0., t * 0.4, -0.048), 0.016),
                            (v(side * 0.21, t * 0.29, -0.017), 0.013),
                            (v(side * 0.22, t * 0.043, 0.), 0.014),
                        ],
                        6,
                        BRASS,
                    );
                    s.tube(&[(v(0., t * 0.113, -0.049), 0.021), (v(side * 0.183, t * 0.29, -0.017), 0.003)], 5, STEEL);
                }
            }
        }
        Held::Torch => {
            for i in 0..6 {
                let a = TAU * i as f32 / 6.;
                let d = v(a.cos(), 0., a.sin());
                s.tube(
                    &[
                        (v(0., 0.171, -0.018), 0.012),
                        (d * 0.048 + v(0., 0.255, -0.018), 0.009),
                        (d * 0.061 + v(0., 0.32, -0.018), 0.001),
                    ],
                    5,
                    IRON,
                );
            }
            hoop(s, v(0., 0.24, -0.018), Vec3::X * 0.044, Vec3::Z * 0.044, 0.006, BRASS);
        }
        Held::Book => {
            for x in [-1., 1.] {
                let lean = Quat::from_rotation_x(0.55) * Quat::from_rotation_z(-x * 0.16);
                let page = |u, d| v(x * 0.082, 0.072, -0.034) + lean * v(x * u, 0.011, d);
                for side in [-1., 1.] {
                    s.tube(
                        &[(page(-0.073, side * 0.091), 0.003), (page(0.071, side * 0.091), 0.003), (page(0.071, 0.), 0.003)],
                        5,
                        BRASS,
                    );
                }
                let p = page(0.028, 0.094);
                s.rag(&[p, p + v(0.016, 0., 0.)], v(-0.021, -0.09, 0.051), 0.16, OXBLOOD);
            }
        }
        Held::Relic => {
            for y in [0.015, 0.087, 0.11] {
                let r = 0.025 + y * 0.12;
                hoop(s, v(0., y, -0.003), Vec3::X * r, Vec3::Z * r, 0.005, BRASS);
            }
            for j in 0..4 {
                let x = (j as f32 - 1.5) * 0.021;
                s.tube(&[(v(x, 0.196, -0.013), 0.011), (v(x, 0.205, -0.015), 0.011)], 8, BRASS);
            }
        }
    }
    std::mem::take(s)
}

/// The hand about a grip at nought, and the arm behind it: a glove with the fingers through,
/// a bandage nobody has changed.
pub fn sleeve(left: bool) -> Shape {
    let m = if left { -1.0 } else { 1.0 };
    let s = &mut Shape::default();
    let skin = Stain(0x6e_58_48, 0.42);
    let mut c = Clay::new(0.012, 0.0012);
    // A hollow through the fist leaves room for the haft. The thumb crosses the index.
    let point = |x, y, z| v(m * x, y, z);
    c.bone(point(0.022, -0.020, 0.051), point(0.033, 0.015, -0.026), 0.025, 0.019, LEATHER);
    c.soft(0.004);
    for i in 0..4 {
        let z = -0.034 + i as f32 * 0.022;
        let r = [0.0115, 0.012, 0.011, 0.0095][i];
        let tip = [0.0, 0.004, 0.001, -0.006][i];
        let knuckle = point(0.023, 0.031, z);
        let mid = point(-0.012, 0.034, z - 0.002);
        let bend = point(-0.031, 0.008, z);
        c.bone(point(0.033, 0.008, z), knuckle, 0.015, r, LEATHER);
        c.bone(knuckle, mid, r, r * 0.93, LEATHER);
        c.bone(mid, bend, r, r * 0.9, skin);
        c.bone(bend, point(-0.018 + tip, -0.020, z + 0.004), r * 0.91, r * 0.78, skin);
    }
    c.bone(point(0.024, -0.018, 0.013), point(0.009, -0.033, -0.032), 0.021, 0.014, LEATHER);
    c.bone(point(0.009, -0.033, -0.032), point(-0.027, -0.017, -0.039), 0.014, 0.011, skin);
    c.soft(0.02);
    c.bone(v(m * 0.018, -0.022, 0.045), v(m * 0.050, -0.105, 0.24), 0.027, 0.036, WRAP);
    c.bone(v(m * 0.050, -0.105, 0.24), v(m * 0.085, -0.19, 0.44), 0.047, 0.062, Stain(0x1b_18_1d, 0.4));
    c.fire(0.005, s);
    for i in 0..4 {
        let z = -0.034 + i as f32 * 0.022;
        s.tube(&[(point(0.033, 0.015, z), 0.012), (point(0.027, 0.036, z), 0.011), (point(0.008, 0.04, z), 0.008)], 7, IRON);
        s.rivet(point(0.028, 0.041, z), BRASS);
    }
    for t in [0.08, 0.79] {
        let a = point(0.018, -0.022, 0.045).lerp(point(0.05, -0.105, 0.24), t);
        s.tube(&[(a, 0.035 + t * 0.009), (a + point(0.004, -0.008, 0.02), 0.036 + t * 0.009)], 10, LEATHER);
        s.rivet(a + point(0.005, 0.033 + t * 0.009, 0.019), BRASS);
    }
    // The turns of the bandage.
    for i in 0..7 {
        let t = i as f32 / 7.0;
        let p = v(m * 0.018, -0.022, 0.045).lerp(v(m * 0.050, -0.105, 0.24), t);
        s.tube(
            &[(p, 0.0295 + t * 0.008), (p + v(m * 0.004, -0.006, 0.016), 0.0305 + t * 0.008)],
            8,
            WRAP.dim(if i % 3 == 1 { 0.6 } else { 0.95 }),
        );
    }
    s.rag(&[v(m * 0.030, -0.075, 0.10), v(m * 0.034, -0.09, 0.15)], v(0.0, -0.09, 0.01), 0.7, WRAP.dim(0.7));
    // The cuff of the coat, and what holds it.
    s.tube(&[(v(m * 0.052, -0.11, 0.245), 0.050), (v(m * 0.058, -0.122, 0.275), 0.054)], 9, LEATHER);
    std::mem::take(s)
}

/// Oak and iron, split once and nailed back together. The face is toward -z.
pub fn shield() -> Shape {
    let s = &mut Shape::default();
    let mut c = Clay::new(0.004, 0.0035);
    for i in 0..5 {
        let x = -0.18 + i as f32 * 0.09;
        let tall = 0.30 - (x * x) * 1.6 + if i == 3 { -0.03 } else { 0.0 };
        c.slab(
            v(x, 0.0, -0.02 + x * x * 0.55),
            v(0.043, tall, 0.014),
            0.006,
            Quat::from_rotation_y(-x * 1.1),
            HAFT.dim(if i % 2 == 0 { 1.0 } else { 0.8 }),
        );
    }
    c.fire(0.011, s);
    let mut c = Clay::new(0.010, 0.0025);
    c.ball(v(0.0, 0.0, -0.035), v(0.072, 0.072, 0.045), IRON);
    c.slab(v(0.0, 0.0, -0.036), v(0.018, 0.29, 0.007), 0.004, Quat::IDENTITY, IRON);
    c.slab(v(0.0, 0.12, -0.030), v(0.19, 0.016, 0.008), 0.004, Quat::IDENTITY, IRON).slab(
        v(0.0, -0.13, -0.030),
        v(0.18, 0.016, 0.008),
        0.004,
        Quat::IDENTITY,
        IRON,
    );
    c.fire(0.0105, s);
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU;
        let b = (i as f32 + 1.0) / 18.0 * TAU;
        let rim = |a: f32| v(a.cos() * 0.226, a.sin() * 0.292, -0.02 + a.cos().powi(2) * 0.026);
        s.tube(&[(rim(a), 0.013), (rim(b), 0.013)], 5, if i % 5 == 2 { RUST } else { IRON });
    }
    for (x, y) in [(-0.13, 0.12), (0.13, 0.12), (-0.13, -0.13), (0.13, -0.13), (0.0, 0.22), (0.0, -0.22)] {
        s.tube(&[(v(x, y, -0.030), 0.012), (v(x, y, -0.046), 0.005)], 6, IRON.dim(1.3));
    }
    // Something with three claws has had a go at it.
    for i in 0..3 {
        let x = -0.10 + i as f32 * 0.045;
        s.tube(&[(v(x, 0.17, -0.034), 0.002), (v(x + 0.04, 0.03, -0.040), 0.0055), (v(x + 0.07, -0.08, -0.036), 0.002)], 4, VOID);
    }
    // The arm goes through a strap behind it.
    s.tube(&[(v(-0.05, 0.05, 0.0), 0.010), (v(-0.02, 0.0, 0.03), 0.010), (v(-0.05, -0.05, 0.0), 0.010)], 5, LEATHER);
    hoop(s, v(0., 0., -0.044), Vec3::X * 0.073, Vec3::Y * 0.073, 0.008, BRASS);
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            s.tube(
                &[
                    (v(x * 0.042, y * 0.05, -0.046), 0.013),
                    (v(x * 0.155, y * 0.128, -0.032), 0.007),
                    (v(x * 0.192, y * 0.22, -0.01), 0.003),
                ],
                5,
                BRASS,
            );
        }
    }
    std::mem::take(s)
}

/// The lamp one carries, hung from the fist.
pub fn hand_lamp(lit: bool) -> Shape {
    let s = &mut Shape::default();
    s.tube(&[(v(0.0, 0.0, 0.05), 0.006), (v(0.0, 0.0, -0.05), 0.006)], 5, IRON);
    s.chain(v(0.0, 0.0, -0.04), v(0.0, -0.085, 0.0), 0.0, IRON).chain(v(0.0, 0.0, 0.04), v(0.0, -0.085, 0.0), 0.0, IRON);
    let mut c = Clay::new(0.005, 0.0015);
    c.lathe(v(0.0, -0.16, 0.0), &[(0.0, 0.060), (0.018, 0.052), (0.05, 0.026), (0.07, 0.010)], 1.0, IRON);
    c.lathe(v(0.0, -0.31, 0.0), &[(0.0, 0.058), (0.018, 0.060), (0.03, 0.050)], 1.0, IRON);
    c.fire(0.008, s);
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU + 0.3;
        let p = v(a.cos() * 0.050, 0.0, a.sin() * 0.050);
        s.tube(
            &[(p + v(0.0, -0.155, 0.0), 0.0055), (p * 1.14 + v(0.0, -0.22, 0.0), 0.0055), (p + v(0.0, -0.29, 0.0), 0.0055)],
            4,
            IRON,
        );
    }
    s.tube(&[(v(0.0, -0.285, 0.0), 0.018), (v(0.0, -0.245, 0.0), 0.016)], 7, Stain(0x8a_7c_5c, 0.3));
    if lit {
        s.flame(v(0.0, -0.245, 0.0), 0.075);
    }
    for y in [-0.158, -0.286] {
        hoop(s, v(0., y, 0.), Vec3::X * 0.056, Vec3::Z * 0.056, 0.006, BRASS);
    }
    s.tube(&[(v(0., 0., -0.046), 0.015), (v(0., 0., 0.046), 0.015)], 8, LEATHER);
    std::mem::take(s)
}

// Old brass is worn bright where hands and straps polish it.
const BRASS: Stain = Stain(0xb6_83_47, 0.24);
const EDGE: Stain = Stain(0xa4_ad_b2, 0.2);
const OXBLOOD: Stain = Stain(0x67_20_1d, 0.36);

fn ferrule(s: &mut Shape, z: f32, r: f32) {
    let at = |d| v(0., 0., z + d);
    s.tube(
        &[(at(-0.027), r * 0.8), (at(-0.014), r), (at(0.014), r), (at(0.027), r * 0.8)],
        10,
        IRON,
    );
    s.tube(&[(at(-0.007), r * 1.04), (at(0.007), r * 1.04)], 10, BRASS);
}

fn hoop(s: &mut Shape, at: Vec3, u: Vec3, w: Vec3, r: f32, ink: Stain) {
    let points: Vec<_> = (0..=24)
        .map(|i| {
            let a = TAU * i as f32 / 24.;
            (at + u * a.cos() + w * a.sin(), r)
        })
        .collect();
    s.tube(&points, 6, ink);
}

// The guards, sockets and counterweights sit on the same local axis as the grip.
fn fittings(s: &mut Shape, w: Weapon) {
    let z = |d| v(0., 0., d);
    // Wind a continuous leather binding around the long haft. The ends tuck under brass collars.
    if matches!(w, Weapon::Spear | Weapon::Staff | Weapon::Halberd | Weapon::Maul | Weapon::Axe | Weapon::Mace | Weapon::Flail) {
        let end = match w {
            Weapon::Spear | Weapon::Halberd => -0.46,
            Weapon::Staff | Weapon::Maul => -0.37,
            _ => -0.24,
        };
        let radius = if w == Weapon::Maul { 0.026 } else { 0.022 };
        let bind = if matches!(w, Weapon::Spear | Weapon::Maul | Weapon::Staff) { OXBLOOD } else { WRAP };
        s.tube(&[(z(0.074), radius), (z(end), radius)], 9, bind);
        let winding: Vec<_> = (0..=64)
            .map(|i| {
                let t = i as f32 / 64.0;
                let a = t * TAU * 8.0;
                (v(radius * a.sin(), radius * a.cos(), 0.074 + t * (end - 0.074)), 0.004)
            })
            .collect();
        s.tube(&winding, 4, LEATHER);
        for at in [0.074, end] {
            ferrule(s, at, radius + 0.006);
        }
    }
    match w {
        Weapon::Dagger | Weapon::Sword | Weapon::Shortsword | Weapon::Greatblade | Weapon::Rapier => {
            let (guard, butt, span, sweep, ink) = match w {
                Weapon::Dagger => (-0.061, 0.081, 0.066, 0.044, BRASS),
                Weapon::Sword => (-0.086, 0.121, 0.153, -0.064, BRASS),
                Weapon::Greatblade => (-0.138, 0.284, 0.218, -0.121, EDGE),
                Weapon::Rapier => (-0.071, 0.104, 0.128, 0.066, BRASS),
                _ => (-0.078, 0.104, 0.094, -0.069, BRONZE.dim(1.85)),
            };
            let r = span * 0.091 + 0.005;
            for side in [-1., 1.] {
                let root = v(0., side * span * 0.63, guard);
                let tip = v(0., side * span, guard + sweep);
                s.tube(&[(z(guard), r * 1.5), (root, r * 0.68), (tip, r * 0.14)], 6, ink);
                s.bow(root, v(0., side * span * 0.48, guard + sweep * 0.63), z(guard + sweep * 0.48), r * 0.42, 0.005, IRON);
                s.tube(&[(z(guard), r * 1.72), (v(side * r * 2., 0., guard), r)], 8, ink);
                s.tube(&[(v(side * r * 1.88, 0., guard), r * 0.75), (v(side * r * 2.35, 0., guard), r * 0.45)], 6, OXBLOOD);
            }
            ferrule(s, butt - 0.022, r * 0.5 + 0.016);
            hoop(s, z(butt), Vec3::Y * r * 1.37, Vec3::Z * r * 1.37, 0.006, ink);
            if w == Weapon::Rapier {
                for i in 0..4 {
                    let x = (i as f32 - 1.5) * 0.043;
                    s.bow(z(butt), v(x, -0.16, 0.039), v(0., -0.078, guard), 0.006, 0.005, BRASS);
                }
            }
        }
        Weapon::Axe | Weapon::Halberd => {
            let hub = if w == Weapon::Axe { -0.60 } else { -1.125 };
            ferrule(s, hub + 0.092, 0.029);
            for side in [-1., 1.] {
                let x = 0.023 * side;
                s.tube(&[(v(x * 0.5, 0., hub + 0.25), 0.003), (v(x, 0., hub), 0.017), (v(0., -0.153, hub - 0.016), 0.003)], 6, BRASS);
                s.bow(v(x, 0., hub), v(x, -0.095, hub + 0.081), v(0., -0.158, hub + 0.07), 0.013, 0.004, EDGE);
            }
            if w == Weapon::Axe {
                s.blade(
                    &[(hub + 0.063, 0.012, 0.024, 0.006), (hub, 0.0, 0.133, 0.018), (hub - 0.033, 0.068, 0.161, 0.003)],
                    STEEL,
                    0.4,
                );
            } else {
                s.blade(&[(-1.17, -0.034, 0.036, 0.014), (-1.29, -0.063, 0.066, 0.012), (-1.5, 0., 0.003, 0.003)], EDGE, 0.4);
            }
        }
        Weapon::Spear => {
            ferrule(s, -1.22, 0.031);
            ferrule(s, 0.69, 0.023);
            for side in [-1., 1.] {
                s.bow(z(-1.212), v(0., side * 0.147, -1.234), v(0., side * 0.115, -1.355), 0.021, 0.002, STEEL);
                s.rag(&[z(-1.18), z(-1.11)], v(side * 0.056, -0.151, 0.304 + side * 0.075), 0.39, OXBLOOD);
            }
        }
        Weapon::Bow => {
            for side in [-1., 1.] {
                let base = v(0., side * 0.072, 0.017);
                s.bow(base, v(0., side * 0.17, -0.098), v(0., side * 0.365, 0.123), 0.018, 0.006, BONE.dim(1.36));
                for j in 0..4 {
                    let k = j as f32 * 0.034;
                    let a = base + v(0., k * side, k * 0.34);
                    s.tube(&[(a, 0.024), (a + v(0., side * 0.015, 0.004), 0.024)], 9, BRASS);
                }
            }
        }
        Weapon::Staff => {
            ferrule(s, -0.811, 0.039);
            hoop(s, z(-0.96), Vec3::Y * 0.124, Vec3::Z * 0.145, 0.012, BRASS);
            for i in 0..9 {
                let a = TAU * i as f32 / 9.;
                let d = v(0., a.sin() * 0.124, a.cos() * 0.145);
                s.tube(&[(z(-0.96) + d, 0.015), (z(-0.96) + d * 1.47, 0.001)], 5, BONE);
            }
            s.tube(&[(z(-0.937), 0.021), (z(-1.11), 0.01)], 6, BRASS);
        }
        Weapon::Handbell => {
            for (d, r) in [(-0.33, 0.104), (-0.273, 0.078), (-0.177, 0.057)] {
                hoop(s, z(d), Vec3::X * r, Vec3::Y * r, 0.006, BRASS);
            }
            for i in 0..10 {
                let a = TAU * i as f32 / 10.;
                let d = v(a.cos(), a.sin(), 0.);
                s.tube(&[(z(-0.172) + d * 0.052, 0.008), (z(-0.25) + d * 0.072, 0.004), (z(-0.33) + d * 0.104, 0.009)], 6, IRON);
            }
        }
        Weapon::Mace | Weapon::Flail => {
            let hub = if w == Weapon::Mace { -0.575 } else { -0.735 };
            ferrule(s, if w == Weapon::Mace { -0.472 } else { -0.332 }, 0.03);
            for i in 0..7 {
                let a = TAU * i as f32 / 7.;
                let d = v(a.cos(), a.sin(), 0.);
                let reach = if w == Weapon::Mace { 0.119 } else { 0.136 };
                s.tube(&[(z(hub) + d * 0.03, 0.024), (z(hub) + d * 0.079, 0.015), (z(hub - 0.022) + d * reach, 0.001)], 5, EDGE);
            }
        }
        Weapon::Maul => {
            ferrule(s, -0.787, 0.039);
            for side in [-1., 1.] {
                let a = v(side * 0.078, 0., -0.90);
                hoop(s, a, Vec3::Y * 0.075, Vec3::Z * 0.071, 0.009, BRASS);
                for k in [-1., 1.] {
                    s.tube(&[(a + v(0., k * 0.146, 0.), 0.01), (a, 0.024), (a + v(0., -k * 0.03, 0.073), 0.006)], 6, IRON);
                }
                let y = side * 0.158;
                for j in -2..=2 {
                    let p = v(0., y, -0.9 + j as f32 * 0.03);
                    s.tube(&[(p, 0.025), (p + Vec3::Y * side * 0.045, 0.008)], 5, STEEL);
                }
            }
        }
        Weapon::Crossbow => {
            for side in [-1., 1.] {
                let x = side * 0.017;
                s.tube(&[(v(x, 0.035, -0.33), 0.009), (v(x, 0.032, -0.06), 0.012), (v(x, 0.007, 0.08), 0.017)], 6, BRASS);
                s.bow(v(x, 0.032, -0.24), v(side * 0.098, 0.037, -0.346), v(side * 0.212, 0.04, -0.245), 0.017, 0.005, HAFT.dim(1.64));
            }
            hoop(s, z(-0.36) + Vec3::Y * 0.034, Vec3::X * 0.054, Vec3::Z * 0.056, 0.007, IRON);
        }
        Weapon::Scythe | Weapon::Hooks => {
            let long = w == Weapon::Scythe;
            let d = if long { -1.084 } else { -0.435 };
            ferrule(s, if long { -1.01 } else { -0.154 }, 0.026);
            if long {
                s.bow(z(d), v(0., 0.192, d), v(0., 0.1, d - 0.114), 0.028, 0.003, STEEL);
                s.bow(z(d + 0.21), v(0., -0.04, d - 0.02), v(0., -0.266, d - 0.044), 0.019, 0.009, BRASS);
            } else {
                s.bow(z(-0.16), v(0., 0.17, -0.49), v(0., 0.004, -0.47), 0.012, 0.002, EDGE);
            }
        }
        Weapon::Lantern => {
            for d in [-0.666, -0.804] {
                hoop(s, z(d), Vec3::X * 0.082, Vec3::Y * 0.082, 0.009, BRASS);
            }
            for side in [-1., 1.] {
                s.bow(z(-0.625), v(0., side * 0.205, -0.715), z(-0.889), 0.014, 0.008, STEEL);
            }
        }
    }
}
