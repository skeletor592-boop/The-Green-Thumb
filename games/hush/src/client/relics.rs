//! The things that stand about, sculpted: old wood, bad iron, green bronze, wet stone.

use super::{
    beings::{DRIED, bell, candle, remains},
    steel::{BRONZE, HAFT, IRON, LEATHER, ROPE, RUST, VOID},
};
use super::stair::{self, Stone};
use crate::{data::regions::{self, REGIONS}, sim::map::Prop};
use bevy::prelude::*;
use std::f32::consts::TAU;
use oz_engine::sculpt::{Clay, Shape, Stain, v};

const PLANK: Stain = Stain(0x35_26_1a, 0.52);
const STONE: Stain = Stain(0x4c_4a_4c, 0.46);
const CLAY: Stain = Stain(0x54_38_2a, 0.50);
const TARNISH: Stain = Stain(0x33_40_36, 0.46);
const PALM: Stain = Stain(0x5a_52_48, 0.44);
const TOOTH: Stain = Stain(0x78_6c_54, 0.40);
const PAPER: Stain = Stain(0x9a_8c_68, 0.60);
const OLD_GOLD: Stain = Stain(0x86_60_24, 0.40);

/// What stays, and what moves about a joint when it is used.
pub type Relic = (Shape, Option<(Vec3, Shape)>);

fn hoop(s: &mut Shape, at: Vec3, r: f32, thick: f32, stain: Stain) {
    let ring: Vec<_> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; (at + v(a.cos() * r, 0.0, a.sin() * r), thick) }).collect();
    s.tube(&ring, 5, stain);
}

/// None for what is still built of blocks.
pub fn relic(prop: Prop, town: bool, region: usize) -> Option<Relic> {
    let mut s = Shape::default();
    let mut moving = None;
    match prop {
        Prop::Well => s = super::village::well(),
        Prop::Down | Prop::Up | Prop::Aside(_) => {
            // The way aside is made of where it goes.
            let of = if let Prop::Aside(k) = prop { (regions::COUNT + usize::from(k)) % REGIONS.len() } else { region };
            let stone = Stone::of(REGIONS[of].floor, REGIONS[of].walls);
            s = if prop == Prop::Up { stair::up(stone) } else { stair::down(stone) };
        }
        Prop::Stall => s = super::village::stall(),
        Prop::Board => s = super::village::board(),
        Prop::Chest { rich } => {
            let band = if rich { OLD_GOLD } else { IRON };
            let mut c = Clay::new(0.006, 0.004);
            c.slab(v(0.0, 0.23, 0.0), v(0.41, 0.21, 0.26), 0.015, Quat::IDENTITY, PLANK).slab(v(0.0, 0.42, 0.0), v(0.36, 0.17, 0.21), 0.02, Quat::IDENTITY, VOID).cut();
            // The gaps between the boards.
            for y in [0.15f32, 0.29] {
                c.soft(0.002).slab(v(0.0, y, -0.27), v(0.40, 0.006, 0.022), 0.001, Quat::IDENTITY, VOID).cut();
            }
            c.soft(0.004);
            for x in [-0.30f32, 0.30] {
                c.slab(v(x, 0.23, 0.0), v(0.034, 0.218, 0.272), 0.006, Quat::IDENTITY, band);
            }
            c.slab(v(0.0, 0.33, -0.268), v(0.070, 0.085, 0.022), 0.010, Quat::IDENTITY, band).ball(v(0.0, 0.32, -0.295), v(0.014, 0.028, 0.02), VOID).cut();
            c.fire(0.020, &mut s);
            let mut l = Shape::default();
            let mut c = Clay::new(0.006, 0.004);
            c.egg(v(0.0, 0.0, -0.27), v(0.43, 0.185, 0.285), Quat::IDENTITY, PLANK);
            for x in [-0.30f32, 0.30] {
                c.egg(v(x, 0.0, -0.27), v(0.036, 0.165, 0.292), Quat::IDENTITY, band);
            }
            c.slab(v(0.0, -0.22, -0.27), v(0.6, 0.22, 0.5), 0.01, Quat::IDENTITY, PLANK).cut();
            c.fire(0.020, &mut l);
            for x in [-0.30f32, 0.30] {
                for i in 0..4 {
                    l.tube(&[(v(x, 0.10 - (i as f32 - 1.5).abs() * 0.020, -0.42 + i as f32 * 0.10), 0.014), (v(x, 0.165 - (i as f32 - 1.5).abs() * 0.022, -0.42 + i as f32 * 0.10), 0.010)], 5, band.dim(1.2));
                }
            }
            l.rag(&[v(0.02, 0.02, -0.565), v(0.10, 0.02, -0.56)], v(0.02, -0.22, 0.0), 0.7, DRIED);
            moving = Some((v(0.0, 0.44, 0.27), l));
        }
        Prop::Urn => {
            let mut c = Clay::new(0.012, 0.0035);
            c.lathe(Vec3::ZERO, &[(0.0, 0.105), (0.05, 0.095), (0.20, 0.180), (0.32, 0.190), (0.46, 0.085), (0.52, 0.080), (0.58, 0.115)], 1.0, CLAY).lathe(v(0.0, 0.42, 0.0), &[(0.0, 0.045), (0.2, 0.085)], 1.0, VOID).cut();
            c.soft(0.002).slab(v(0.07, 0.33, -0.17), v(0.006, 0.12, 0.08), 0.001, Quat::from_rotation_z(0.5), VOID).cut();
            c.fire(0.0165, &mut s);
            hoop(&mut s, v(0.0, 0.485, 0.0), 0.088, 0.011, ROPE);
            // Sealed once, over whoever it is.
            s.rag(&[v(-0.10, 0.575, -0.07), v(0.0, 0.585, -0.12), v(0.10, 0.575, -0.07)], v(0.0, -0.17, -0.02), 0.6, DRIED.dim(0.8));
        }
        Prop::Barrel => {
            let mut c = Clay::new(0.008, 0.0045);
            c.lathe(Vec3::ZERO, &[(0.0, 0.255), (0.42, 0.315), (0.84, 0.255)], 1.0, PLANK).lathe(v(0.0, 0.79, 0.0), &[(0.0, 0.225), (0.1, 0.225)], 1.0, PLANK.dim(0.5)).cut();
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU;
                c.soft(0.003).bone(v(a.cos() * 0.262, 0.0, a.sin() * 0.262), v(a.cos() * 0.322, 0.42, a.sin() * 0.322), 0.008, 0.008, VOID).cut().bone(v(a.cos() * 0.322, 0.42, a.sin() * 0.322), v(a.cos() * 0.262, 0.86, a.sin() * 0.262), 0.008, 0.008, VOID).cut();
            }
            c.fire(0.021, &mut s);
            for (y, r) in [(0.12f32, 0.280f32), (0.30, 0.308), (0.56, 0.308), (0.73, 0.280)] {
                hoop(&mut s, v(0.0, y, 0.0), r, 0.015, RUST);
            }
        }
        Prop::Bell(_) | Prop::Heartbell => {
            let k = if prop == Prop::Heartbell { 2.1f32 } else { 1.0 };
            for x in [-0.60f32, 0.60] {
                s.tube(&[(v(x * 1.12, 0.0, 0.0), 0.085), (v(x, 1.0, 0.01), 0.070), (v(x * 0.94, 1.84, 0.0), 0.062)], 6, HAFT);
                s.tube(&[(v(x, 1.36, 0.0), 0.040), (v(x * 0.35, 1.78, 0.0), 0.036)], 5, HAFT);
            }
            s.tube(&[(v(-0.80, 1.80, 0.0), 0.072), (v(0.05, 1.83, 0.02), 0.082), (v(0.80, 1.79, 0.0), 0.066)], 6, HAFT);
            for x in [-0.08f32, 0.08] {
                hoop(&mut s, v(x, 1.80, 0.0), 0.0, 0.09, IRON);
            }
            s.chain(v(-0.62, 1.70, 0.05), v(-0.62, 0.75, 0.08), 0.0, IRON);
            for i in 0..3 {
                candle(&mut s, v(-0.42 + i as f32 * 0.40, 0.0, 0.22), 0.09 + i as f32 * 0.03, i != 1);
            }
            let s2 = s.moved(Transform::from_scale(Vec3::splat(k)));
            let mut b = Shape::default();
            b.tube(&[(v(0.0, 0.02, 0.0), 0.040), (v(0.0, -0.12, 0.0), 0.050)], 6, IRON);
            b.join(&bell(0.62, TARNISH), Transform::from_xyz(0.0, -0.08, 0.0));
            // The stump of a tongue.
            b.tube(&[(v(0.0, -0.45, 0.0), 0.030), (v(0.02, -0.66, 0.0), 0.024), (v(0.03, -0.72, 0.01), 0.006)], 5, RUST);
            return Some((s2, Some((v(0.0, 1.74 * k, 0.0), b.moved(Transform::from_scale(Vec3::splat(k)))))));
        }
        Prop::Tablet(..) | Prop::Grave => {
            let grave = prop == Prop::Grave;
            let k = if grave { 0.68 } else { 1.0 };
            let lean = Quat::from_rotation_z(if grave { 0.09 } else { 0.02 }) * Quat::from_rotation_x(0.05);
            let mut c = Clay::new(0.020, 0.008);
            c.slab(v(0.0, 0.78, 0.04) * k, v(0.35, 0.78, 0.075) * k, 0.02, lean, STONE).egg(v(0.0, 1.52, 0.02) * k, v(0.37, 0.28, 0.085) * k, lean, STONE).slab(v(0.0, 0.06, 0.0), v(0.44, 0.09, 0.24) * k, 0.03, Quat::IDENTITY, STONE.dim(0.8));
            c.soft(0.003);
            for i in 0..if grave { 3 } else { 7 } {
                let y = (1.38 - i as f32 * 0.135) * k;
                c.slab(v(0.0, y, -0.055 * k), v(0.23 - ((i * 5) % 3) as f32 * 0.035, 0.014, 0.030) * k, 0.002, lean, VOID).cut();
            }
            c.slab(v(0.24, 1.62, 0.0) * k, v(0.14, 0.020, 0.3) * k, 0.002, Quat::from_rotation_z(-0.8), VOID).cut();
            c.fire(0.024 * k.max(0.8), &mut s);
            if grave {
                let mut c = Clay::new(0.05, 0.016);
                c.egg(v(0.0, -0.02, -0.75), v(0.42, 0.15, 0.72), Quat::IDENTITY, Stain(0x22_1b_16, 0.5));
                c.fire(0.040, &mut s);
            } else {
                candle(&mut s, v(-0.36, 0.0, -0.22), 0.14, true);
                candle(&mut s, v(0.33, 0.0, -0.26), 0.08, false);
            }
        }
        Prop::Bones => s = remains(3),
        Prop::Lamp => {
            let tall = if town { 2.55 } else { 1.28 };
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU + 0.5;
                s.bow(v(0.0, 0.34, 0.0), v(a.cos() * 0.10, 0.20, a.sin() * 0.10), v(a.cos() * 0.25, 0.0, a.sin() * 0.25), 0.022, 0.016, IRON);
            }
            s.tube(&[(v(0.0, 0.24, 0.0), 0.030), (v(0.01, tall * 0.5, 0.0), 0.022), (v(0.0, tall, 0.0), 0.026)], 6, IRON);
            hoop(&mut s, v(0.0, tall + 0.14, 0.0), 0.165, 0.014, RUST);
            hoop(&mut s, v(0.0, tall + 0.03, 0.0), 0.115, 0.014, RUST);
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU;
                s.tube(&[(v(0.0, tall - 0.04, 0.0), 0.013), (v(a.cos() * 0.115, tall + 0.03, a.sin() * 0.115), 0.012), (v(a.cos() * 0.190, tall + 0.24, a.sin() * 0.190), 0.003)], 4, IRON);
            }
            for i in 0..6 {
                let a = i as f32 * 2.4;
                s.tube(&[(v(a.cos() * 0.09, tall + 0.03, a.sin() * 0.09), 0.030), (v(-a.cos() * 0.05, tall + 0.12, -a.sin() * 0.05), 0.024)], 5, Stain(0x16_10_0e, 0.4));
            }
            s.flame(v(0.0, tall + 0.09, 0.0), 0.26).flame(v(0.06, tall + 0.08, 0.03), 0.17).flame(v(-0.05, tall + 0.08, -0.04), 0.14);
        }
        Prop::Casket(_) => {
            let (still, joint) = relic(Prop::Chest { rich: true }, town, region)?;
            s = still;
            moving = joint.map(|(at, mut lid)| {
                lid.join(&super::beings::holding(), Transform::IDENTITY);
                (at, lid)
            });
        }
        Prop::Chime(n) => {
            // The lower it is the larger it is.
            let k = [0.34f32, 0.24, 0.155][usize::from(n) % 3];
            let mut c = Clay::new(0.03, 0.010);
            c.lathe(Vec3::ZERO, &[(0.0, 0.26), (0.08, 0.22), (0.14, 0.10)], 1.0, STONE);
            c.fire(0.024, &mut s);
            s.tube(&[(v(0.0, 0.10, 0.10), 0.040), (v(0.01, 0.80, 0.11), 0.034), (v(-0.01, 1.52, 0.10), 0.030), (v(0.0, 1.62, -0.02), 0.028), (v(0.0, 1.60, -0.20), 0.018)], 6, HAFT);
            for i in 0..=n {
                hoop(&mut s, v(0.0, 0.92 + f32::from(i) * 0.09, 0.11), 0.0, 0.046, BRONZE);
            }
            let mut b = Shape::default();
            b.chain(Vec3::ZERO, v(0.0, -0.12, 0.0), 0.0, IRON);
            b.join(&bell(k, TARNISH), Transform::from_xyz(0.0, -0.10, 0.0));
            b.tube(&[(v(0.0, -0.10 - k * 0.6, 0.0), 0.014), (v(0.0, -0.10 - k * 1.15, 0.0), 0.022), (v(0.0, -0.10 - k * 1.25, 0.0), 0.006)], 5, IRON);
            b.tube(&[(v(0.0, -0.10 - k * 1.2, 0.0), 0.007), (v(0.02, -0.30 - k * 1.2, 0.0), 0.007)], 4, LEATHER);
            moving = Some((v(0.0, 1.60, -0.16), b));
        }
        Prop::Taper => {
            // A small hand, holding it up.
            s = super::beings::holder();
            let mut f = Shape::default();
            f.flame(v(0.0, 0.955 - 3.0, 0.0), 0.13);
            moving = Some((Vec3::ZERO, f));
        }
        Prop::Lever => {
            let mut c = Clay::new(0.015, 0.006);
            c.slab(v(0.0, 0.38, 0.0), v(0.20, 0.40, 0.15), 0.02, Quat::IDENTITY, STONE).slab(v(0.0, 0.80, 0.0), v(0.035, 0.09, 0.20), 0.004, Quat::IDENTITY, VOID).cut();
            c.fire(0.022, &mut s);
            let mut l = Shape::default();
            l.tube(&[(Vec3::ZERO, 0.024), (v(0.0, 0.50, -0.26), 0.021), (v(0.0, 0.62, -0.32), 0.032), (v(0.0, 0.68, -0.35), 0.014)], 6, RUST);
            l.tube(&[(v(0.0, 0.46, -0.24), 0.029), (v(0.0, 0.56, -0.29), 0.029)], 6, LEATHER);
            moving = Some((v(0.0, 0.78, 0.0), l));
        }
        Prop::Key => {
            let ring: Vec<_> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; (v(a.cos() * 0.085, 0.94 + a.sin() * 0.085, 0.0), 0.017) }).collect();
            s.tube(&ring, 5, OLD_GOLD).tube(&[(v(0.0, 0.86, 0.0), 0.019), (v(0.0, 0.52, 0.0), 0.016)], 6, OLD_GOLD);
            s.tube(&[(v(0.0, 0.56, 0.0), 0.015), (v(0.085, 0.56, 0.0), 0.017)], 4, OLD_GOLD).tube(&[(v(0.0, 0.63, 0.0), 0.015), (v(0.065, 0.63, 0.0), 0.014)], 4, OLD_GOLD);
            s.rag(&[v(-0.03, 0.87, 0.0), v(0.02, 0.86, 0.01)], v(-0.03, -0.26, 0.02), 0.6, DRIED);
        }
        Prop::Quest(_) => {
            let mut c = Clay::new(0.020, 0.008);
            c.lathe(Vec3::ZERO, &[(0.0, 0.30), (0.10, 0.27), (0.14, 0.17), (0.55, 0.15), (0.62, 0.26), (0.68, 0.27)], 0.85, STONE);
            c.fire(0.023, &mut s);
            s.rag(&[v(-0.21, 0.70, -0.20), v(0.0, 0.70, -0.24), v(0.21, 0.70, -0.20)], v(0.0, -0.34, -0.03), 0.4, DRIED);
            s.tube(&[(v(0.0, 0.70, 0.0), 0.050), (v(0.0, 0.76, 0.0), 0.075), (v(0.0, 0.84, 0.0), 0.070), (v(0.0, 0.88, 0.0), 0.020)], 8, BRONZE);
            s.ember(v(0.0, 0.93, 0.0), 0.028, 0xe0_a0_48);
            candle(&mut s, v(0.17, 0.69, 0.08), 0.12, true);
            candle(&mut s, v(-0.17, 0.69, 0.05), 0.07, true);
        }
        Prop::Brazier => {
            // As high as a chest, on three legs that were something's once.
            let mut c = Clay::new(0.02, 0.006);
            c.lathe(v(0.0, 1.02, 0.0), &[(0.0, 0.10), (0.06, 0.26), (0.20, 0.42), (0.30, 0.47), (0.34, 0.44)], 1.0, IRON);
            c.fire(0.026, &mut s);
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU + 0.4;
                let out = |r: f32, y: f32| v(a.cos() * r, y, a.sin() * r);
                s.tube(&[(out(0.20, 1.12), 0.045), (out(0.30, 0.72), 0.034), (out(0.17, 0.34), 0.030), (out(0.40, 0.02), 0.050)], 6, IRON);
            }
            // What is to burn.
            for i in 0..7 {
                let a = i as f32 * 2.4;
                s.tube(&[(v(a.cos() * 0.26, 1.30, a.sin() * 0.26), 0.045), (v(-a.cos() * 0.10, 1.42 + (i % 3) as f32 * 0.03, -a.sin() * 0.10), 0.035)], 5, HAFT);
            }
        }
        Prop::Hand => {
            // It has come up through the flags, and it is far too large. The palm is a dish, and
            // three small lights lie in it.
            let mut c = Clay::new(0.05, 0.016);
            // Flags, broken and tipped up as it came: no two alike.
            for (x, z, wide, deep, turn, tip) in [
                (-0.36f32, -0.22f32, 0.20f32, 0.15f32, 0.3f32, -0.42f32), (0.02, -0.44, 0.17, 0.11, 1.2, 0.25), (0.40, -0.20, 0.15, 0.20, -0.5, 0.50),
                (0.38, 0.24, 0.19, 0.13, 0.9, 0.34), (-0.04, 0.42, 0.22, 0.12, 0.1, -0.12), (-0.44, 0.20, 0.13, 0.17, -0.3, -0.55),
            ] {
                c.slab(v(x, 0.03 + tip.abs() * 0.06, z), v(wide, 0.035, deep), 0.012, Quat::from_rotation_y(turn) * Quat::from_rotation_z(tip), STONE.dim(0.7));
            }
            c.ball(v(0.0, 0.0, 0.0), v(0.36, 0.07, 0.36), VOID);
            c.fire(0.032, &mut s);
            let mut c = Clay::new(0.06, 0.010);
            c.bone(v(0.03, -0.10, 0.10), v(0.0, 0.46, 0.04), 0.115, 0.085, PALM).ball(v(0.0, 0.62, -0.01), v(0.20, 0.10, 0.19), PALM);
            c.ball(v(0.0, 0.60, 0.13), v(0.15, 0.09, 0.08), PALM).ball(v(0.15, 0.61, 0.03), v(0.07, 0.08, 0.11), PALM);
            // Sinews, down the arm.
            for o in [-0.04f32, 0.0, 0.045] {
                c.bone(v(o * 1.3 + 0.02, 0.02, 0.02), v(o, 0.52, -0.03), 0.020, 0.013, PALM.dim(0.85));
            }
            c.fire(0.022, &mut s);
            let mut c = Clay::new(0.020, 0.004);
            for i in 0..4 {
                let f = i as f32 - 1.5;
                let long = [0.88, 1.0, 0.95, 0.76][i as usize];
                let (a, b, d, e) = (v(f * 0.095, 0.64, -0.14), v(f * 0.125, 0.72 + 0.04 * long, -0.30 * long - 0.02), v(f * 0.128, 0.90 * long + 0.02, -0.36 * long), v(f * 0.105, 1.06 * long, -0.27 * long));
                c.bone(a, b, 0.046, 0.036, PALM).bone(b, d, 0.036, 0.028, PALM).bone(d, e, 0.028, 0.013, PALM);
                c.ball(b, v(0.040, 0.038, 0.038), PALM.dim(0.9)).ball(d, v(0.031, 0.030, 0.030), PALM.dim(0.9));
            }
            let (a, b, d) = (v(0.17, 0.60, 0.02), v(0.31, 0.74, -0.06), v(0.27, 0.92, -0.12));
            c.bone(a, b, 0.050, 0.036, PALM).bone(b, d, 0.034, 0.014, PALM).ball(b, v(0.040, 0.040, 0.040), PALM.dim(0.9));
            c.fire(0.015, &mut s);
            for (x, z, hex) in [(-0.085f32, -0.03f32, 0xe0_a0_48u32), (0.0, 0.05, 0x78_c8_b8), (0.085, -0.03, 0xb8_90_ff)] {
                s.ember(v(x, 0.755, z), 0.034, hex);
            }
        }
        Prop::Mouth(_) => {
            // A face that takes up a whole slab, or what is left of one: no eyes, and all the
            // rest of it is mouth. It opens for those who know.
            let mut c = Clay::new(0.06, 0.018);
            c.slab(v(0.0, 0.95, 0.22), v(0.62, 0.98, 0.13), 0.06, Quat::from_rotation_x(0.05), STONE.dim(0.8));
            c.ball(v(0.0, 1.62, 0.10), v(0.40, 0.17, 0.12), STONE).ball(v(-0.24, 1.42, 0.08), v(0.16, 0.12, 0.10), STONE).ball(v(0.24, 1.42, 0.08), v(0.16, 0.12, 0.10), STONE);
            c.bone(v(0.0, 1.52, 0.05), v(0.0, 1.26, -0.04), 0.05, 0.075, STONE);
            for side in [-1.0f32, 1.0] {
                c.bone(v(side * 0.10, 1.20, 0.00), v(side * 0.46, 0.98, 0.04), 0.045, 0.06, STONE).bone(v(side * 0.46, 0.98, 0.04), v(side * 0.36, 0.46, 0.03), 0.06, 0.07, STONE);
            }
            c.bone(v(-0.30, 0.42, 0.0), v(0.30, 0.42, 0.0), 0.075, 0.075, STONE).bone(v(-0.26, 1.13, 0.0), v(0.26, 1.13, 0.0), 0.05, 0.05, STONE);
            c.fire(0.030, &mut s);
            // Where the eyes were it has been chiselled flat.
            for side in [-1.0f32, 1.0] {
                for i in 0..4 {
                    let x = side * 0.22 + (i as f32 - 1.5) * 0.05;
                    s.tube(&[(v(x - 0.03, 1.55, -0.005), 0.007), (v(x + 0.03, 1.36, -0.030), 0.009)], 4, VOID);
                }
            }
            let mut c = Clay::new(0.02, 0.0);
            c.slab(v(0.0, 0.77, 0.075), v(0.37, 0.31, 0.02), 0.02, Quat::IDENTITY, VOID);
            c.fire(0.030, &mut s);
            let mut c = Clay::new(0.010, 0.004);
            for i in 0..9 {
                let f = i as f32 / 8.0 - 0.5;
                let sag = 0.10 * (f * 2.0) * (f * 2.0);
                let odd = ((i * 7) % 5) as f32 * 0.010;
                c.slab(v(f * 0.68, 1.05 - sag, -0.015), v(0.034, 0.065 + odd, 0.026), 0.016, Quat::from_rotation_z(f * 0.3 + odd), TOOTH);
                if i % 4 != 2 {
                    c.slab(v(f * 0.60, 0.52 + sag * 0.5, -0.015), v(0.031, 0.055 + odd, 0.024), 0.016, Quat::from_rotation_z(-f * 0.3 - odd), TOOTH);
                }
            }
            c.fire(0.014, &mut s);
            s.ember(v(0.0, 0.74, 0.045), 0.040, 0xb8_90_ff);
        }
        Prop::Watcher => {
            // Somebody in a hood, no higher than your chest, on a round stone that turns. It
            // holds its own lamp up to where the face would be.
            let mut c = Clay::new(0.02, 0.006);
            c.lathe(Vec3::ZERO, &[(0.0, 0.40), (0.09, 0.40), (0.11, 0.35), (0.17, 0.34), (0.19, 0.28)], 1.0, STONE.dim(0.7));
            c.robe(v(0.0, 0.17, 0.0), &[(0.0, 0.28), (0.30, 0.22), (0.62, 0.19), (0.80, 0.21), (0.90, 0.13)], 0.85, 0.016, 9.0, STONE);
            c.fire(0.026, &mut s);
            let mut c = Clay::new(0.045, 0.006);
            c.egg(v(0.0, 1.20, 0.02), v(0.145, 0.19, 0.155), Quat::from_rotation_x(-0.25), STONE).ball(v(0.0, 1.38, 0.10), v(0.05, 0.05, 0.08), STONE);
            c.cut().egg(v(0.0, 1.16, -0.13), v(0.090, 0.125, 0.11), Quat::IDENTITY, VOID);
            c.fire(0.018, &mut s);
            let mut c = Clay::new(0.024, 0.004);
            for side in [-1.0f32, 1.0] {
                c.bone(v(side * 0.19, 0.95, 0.0), v(side * 0.20, 0.76, -0.17), 0.062, 0.052, STONE).bone(v(side * 0.20, 0.76, -0.17), v(side * 0.055, 0.86, -0.29), 0.050, 0.030, STONE);
            }
            c.fire(0.018, &mut s);
            hoop(&mut s, v(0.0, 0.84, -0.32), 0.055, 0.010, BRONZE);
            hoop(&mut s, v(0.0, 0.97, -0.32), 0.045, 0.010, BRONZE);
            for i in 0..4 {
                let a = i as f32 * TAU / 4.0 + 0.8;
                s.tube(&[(v(a.cos() * 0.055, 0.84, -0.32 + a.sin() * 0.055), 0.007), (v(a.cos() * 0.045, 0.97, -0.32 + a.sin() * 0.045), 0.007)], 4, BRONZE);
            }
            s.ember(v(0.0, 0.905, -0.32), 0.026, 0xe0_a0_48);
            // An arrow in the stone it stands on, for those who look down.
            s.tube(&[(v(0.0, 0.115, -0.37), 0.004), (v(0.0, 0.115, -0.30), 0.020)], 4, OLD_GOLD);
        }
        Prop::Leaf(_) => {
            // Under a stone, so that it would still be here.
            let top: Vec<_> = (0..5).map(|i| { let x = (i as f32 / 4.0 - 0.5) * 0.30; v(x, 0.018 + (x * 14.0).sin().abs() * 0.022, -0.20) }).collect();
            let foot: Vec<_> = (0..5).map(|i| { let x = (i as f32 / 4.0 - 0.5) * 0.30; v(x + 0.04, 0.012 + (x * 11.0).cos().abs() * 0.028, 0.20) }).collect();
            s.sheet(&top, &foot, PAPER);
            for i in 0..7 {
                let z = -0.14 + i as f32 * 0.045;
                s.tube(&[(v(-0.10, 0.044, z), 0.0022), (v(0.10 - ((i * 5) % 4) as f32 * 0.024, 0.046, z), 0.0022)], 3, VOID);
            }
            let mut c = Clay::new(0.02, 0.006);
            c.egg(v(0.09, 0.05, 0.13), v(0.065, 0.040, 0.050), Quat::from_rotation_y(0.6), STONE);
            c.fire(0.016, &mut s);
            s.ember(v(0.0, 0.10, -0.02), 0.012, 0xd8_e8_c0);
        }
        _ => return None,
    }
    Some((s, moving))
}
