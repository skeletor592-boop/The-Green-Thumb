//! What a delver has on. Plain clothes are made here, of whatever each region had to make them
//! of; pieces of a suit are made in [`super::armour`]; and here both are put on. So is what a
//! weapon does to whatever it hits.

use super::{
    armour::{self, Inks},
    beings::{WRIST, hood, zed},
    steel::{BONE, IRON, LEATHER, ROPE, VOID},
};
use crate::{
    data::{arms::Element, gear::{Slot, What}, suits::Suit},
    sim::wardrobe::{Dressed, Seen},
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};
use oz_engine::sculpt::{Clay, Shape, Stain, v};

/// A thing that is on: how good it is, and its name if it has one of its own.
type On = Option<(u8, Option<u8>)>;

/// Either plain clothes, or part of a suit and the colours it comes in.
enum Made {
    Plain(On),
    Part(Suit, Inks),
}

fn made(worn: &Dressed, slot: Slot) -> Made {
    match worn.at(slot) {
        Some(Seen { what: What::Piece(suit, _), quality, .. }) => Made::Part(suit, Inks::of(suit, quality, worn.dye)),
        seen => Made::Plain(seen.map(|s| (s.tier, s.named))),
    }
}

/// The cloth under all of it: a suit brings its own.
pub fn under(worn: &Dressed, slot: Slot, cloth: Stain) -> Stain {
    if let Made::Part(_, inks) = made(worn, slot) { inks.cloth.dim(0.8) } else { cloth }
}

/// Everything that goes on the head.
pub fn on_head(mut head: Shape, worn: &Dressed) -> Shape {
    let helm = made(worn, Slot::Cap);
    let hidden = matches!(&helm, Made::Part(suit, _) if armour::hides_face(suit.facts().shapes.helm));
    if let Made::Part(suit, inks) = made(worn, Slot::Mask) && !hidden {
        armour::mask(&mut head, suit.facts().shapes.mask, &inks);
    }
    match helm {
        Made::Part(suit, inks) => armour::helm(head, suit.facts().shapes.helm, &inks),
        Made::Plain(on) => cap(head, on),
    }
}

pub fn on_trunk(trunk: &mut Shape, worn: &Dressed) {
    match made(worn, Slot::Coat) {
        Made::Part(suit, inks) => armour::chest(trunk, suit.facts().shapes.chest, &inks),
        Made::Plain(on) => coat(trunk, on),
    }
    if let Made::Part(suit, inks) = made(worn, Slot::Legs) {
        armour::hips(trunk, suit.facts().shapes.legs, &inks);
    }
    if let Made::Part(suit, inks) = made(worn, Slot::Belt) {
        armour::belt(trunk, suit.facts().shapes.belt, &inks);
    }
    if let Made::Part(suit, inks) = made(worn, Slot::Cloak) {
        armour::cloak(trunk, suit.facts().shapes.cloak, &inks);
    }
    if let Made::Part(suit, inks) = made(worn, Slot::Shoulders) {
        armour::shoulders(trunk, suit.facts().shapes.shoulders, &inks);
    }
}

pub fn on_arm(arm: &mut Shape, worn: &Dressed) {
    match made(worn, Slot::Gloves) {
        Made::Part(suit, inks) => armour::glove(arm, suit.facts().shapes.gloves, &inks),
        Made::Plain(on) => glove(arm, on),
    }
}

pub fn on_leg(leg: &mut Shape, worn: &Dressed) {
    if let Made::Part(suit, inks) = made(worn, Slot::Legs) {
        armour::leg(leg, suit.facts().shapes.legs, &inks);
    }
    match made(worn, Slot::Boots) {
        Made::Part(suit, inks) => armour::boot(leg, suit.facts().shapes.boots, &inks),
        Made::Plain(on) => boot(leg, on),
    }
}

/// What each tier is made of, by [`crate::data::gear::STUFF`].
fn stuff(on: (u8, Option<u8>)) -> (usize, Stain) {
    let n = usize::from(on.0).min(9);
    let own = [
        Stain(0x4a_34_22, 0.40), Stain(0x4c_4e_56, 0.34), Stain(0x16_15_18, 0.20), Stain(0x86_62_2a, 0.28), Stain(0x3a_40_22, 0.42), Stain(0x7a_38_20, 0.36), Stain(0x3c_52_74, 0.24), Stain(0x9a_9c_98, 0.26),
        Stain(0x7a_62_3c, 0.40), Stain(0x34_24_48, 0.20),
    ][n];
    (n, own)
}

/// What the edges of it are picked out in: a thing with a name has gold on it.
fn trim(on: (u8, Option<u8>), own: Stain) -> Stain {
    if on.1.is_some() { Stain(0xb4_84_30, 0.10) } else { own.dim(1.35) }
}

fn ring(y: f32, w: f32, d: f32) -> Vec<Vec3> {
    (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; v(a.sin() * w, y, a.cos() * d) }).collect()
}
fn band(s: &mut Shape, y: f32, w: f32, d: f32, r: f32, ink: Stain) {
    s.tube(&ring(y, w, d).into_iter().map(|p| (p, r)).collect::<Vec<_>>(), 5, ink);
}

/// Over the coat one came in, whatever one has found since.
fn coat(s: &mut Shape, on: On) {
    let Some(on) = on else { return };
    let (n, own) = stuff(on);
    let edge = trim(on, own);
    let chest = [(0.0, 0.150), (0.07, 0.168), (0.18, 0.200), (0.25, 0.190), (0.30, 0.152)];
    let mut c = Clay::new(0.010, 0.003);
    match n {
        0 | 2 => {
            // Hide, laced up the front; or oilcloth, buckled, with a short cape to it.
            c.lathe(v(0.0, 0.98, -0.004), &[(0.0, 0.168), (0.12, 0.156), (0.28, 0.194), (0.40, 0.186), (0.45, 0.150)], 0.80, own);
            c.slab(v(0.0, 1.18, -0.17), v(0.006, 0.22, 0.05), 0.002, Quat::IDENTITY, VOID).cut();
            c.fire(0.013, s);
            for i in 0..6 {
                let y = 1.03 + i as f32 * 0.058;
                let z = -0.142 - (i as f32 * 0.55).sin() * 0.018;
                if n == 0 {
                    s.tube(&[(v(-0.024, y, z), 0.0045), (v(0.024, y + 0.026, z), 0.0045)], 4, ROPE).tube(&[(v(0.024, y, z), 0.0045), (v(-0.024, y + 0.026, z), 0.0045)], 4, ROPE);
                } else {
                    s.tube(&[(v(-0.04, y, z), 0.010), (v(0.04, y, z), 0.010)], 4, LEATHER).tube(&[(v(-0.008, y, z - 0.008), 0.009), (v(0.010, y, z - 0.008), 0.009)], 4, edge);
                }
            }
            if n == 2 {
                let top: Vec<Vec3> = (0..=12).map(|i| { let a = (i as f32 / 12.0 - 0.5) * TAU * 0.80; v(a.sin() * 0.150, 1.440 - a.sin().powi(2) * 0.030, 0.010 + a.cos() * 0.128) }).collect();
                let foot: Vec<Vec3> = top.iter().map(|p| v(p.x * 1.72, p.y - 0.235, p.z * 1.42)).collect();
                s.sheet(&top, &foot, own);
            }
        }
        6 => {
            // A soldier's: mail to the thigh, and the colours of a town that is not there.
            c.robe(v(0.0, 0.72, 0.0), &[(0.0, 0.205), (0.26, 0.160), (0.42, 0.172), (0.60, 0.202), (0.70, 0.150)], 0.80, 0.02, 14.0, Stain(0x44_48_52, 0.30));
            c.fire(0.013, s);
            for i in 0..11 {
                band(s, 0.77 + i as f32 * 0.052, 0.196 - (i as f32 * 0.6).sin() * 0.018, 0.158, 0.0045, IRON.dim(1.5));
            }
            s.sheet(&[v(0.085, 1.42, -0.140), v(0.0, 1.41, -0.160), v(-0.085, 1.42, -0.140)], &[v(0.105, 0.66, -0.190), v(0.0, 0.62, -0.205), v(-0.105, 0.66, -0.190)], own);
            // A bell, for the town had one.
            let mut b = Clay::new(0.004, 0.001);
            b.turned(v(0.0, 1.205, -0.178), Quat::IDENTITY, &[(0.0, 0.044), (0.012, 0.034), (0.050, 0.026), (0.070, 0.008)], 0.30, edge);
            b.fire(0.007, s);
        }
        8 => {
            // Rope, round and round, by somebody with a great deal of time.
            c.lathe(v(0.0, 1.00, -0.004), &[(0.0, 0.160), (0.12, 0.154), (0.28, 0.190), (0.40, 0.176)], 0.80, ROPE.dim(0.6));
            c.fire(0.014, s);
            for i in 0..17 {
                let y = 1.00 + i as f32 * 0.025;
                let w = 0.166 + ((i as f32 - 2.0) / 14.0 * PI).sin().max(0.0) * 0.040;
                let turn: Vec<_> = ring(y, w, w * 0.82).into_iter().enumerate().map(|(k, p)| (p + v(0.0, (k as f32 * 0.8 + i as f32).sin() * 0.006, 0.0), 0.0125)).collect();
                s.tube(&turn, 5, own.dim(0.85 + (i % 3) as f32 * 0.14));
            }
            s.tube(&[(v(0.15, 1.42, -0.09), 0.014), (v(-0.02, 1.24, -0.172), 0.014), (v(-0.16, 1.05, -0.09), 0.014)], 6, own.dim(1.2));
        }
        _ => {
            c.lathe(v(0.0, 1.12, -0.006), &chest, 0.82, own).bone(v(0.0, 1.39, -0.145), v(0.0, 1.14, -0.138), 0.012, 0.017, own.dim(1.1));
            for i in 0..3 {
                c.lathe(v(0.0, 1.075 - i as f32 * 0.048, 0.0), &[(0.0, 0.166 + i as f32 * 0.012), (0.042, 0.150 + i as f32 * 0.010)], 0.82, own.dim(0.86));
            }
            c.soft(0.004);
            c.slab(v(-0.06, 1.28, -0.17), v(0.036, 0.004, 0.05), 0.002, zed(0.8), VOID).cut();
            c.fire(0.0125, s);
            band(s, 1.115, 0.158, 0.130, 0.0075, edge);
            // Over the shoulders.
            for x in [-1.0f32, 1.0] {
                let mut p = Clay::new(0.006, 0.002);
                for k in 0..3 {
                    let k = k as f32;
                    p.egg(v(x * (0.192 + k * 0.022), 1.425 - k * 0.038, 0.004), v(0.070 - k * 0.004, 0.036, 0.082 - k * 0.006), zed(-x * (0.45 + k * 0.25)), own.dim(1.05 - k * 0.12));
                }
                p.fire(0.0125, s);
                s.tube(&[(v(x * 0.150, 1.448, -0.066), 0.006), (v(x * 0.222, 1.436, -0.082), 0.006), (v(x * 0.262, 1.392, -0.060), 0.006)], 4, edge);
            }
        }
    }
    match n {
        3 => {
            // Rivets, polished by worrying at them.
            for i in 0..8 {
                let a = (i as f32 / 7.0 - 0.5) * 2.2;
                s.tube(&[(v(a.sin() * 0.178, 1.355, -a.cos() * 0.146), 0.0085), (v(a.sin() * 0.186, 1.355, -a.cos() * 0.154), 0.003)], 5, edge);
            }
        }
        4 => thorns(s, &[v(0.21, 1.46, 0.0), v(-0.21, 1.46, 0.0), v(0.25, 1.41, -0.03), v(-0.25, 1.41, -0.03), v(0.10, 1.34, -0.15), v(-0.11, 1.22, -0.15), v(0.02, 1.44, 0.14), v(0.09, 1.16, -0.145)], 0.10),
        5 => {
            // Fired, and still not cold in the cracks.
            for (a, b, d) in [(v(0.05, 1.37, -0.150), v(0.02, 1.27, -0.168), v(0.06, 1.17, -0.150)), (v(-0.12, 1.33, -0.124), v(-0.08, 1.24, -0.156), v(-0.11, 1.15, -0.130)), (v(0.24, 1.44, -0.05), v(0.22, 1.42, -0.082), v(0.25, 1.37, -0.07))] {
                let mut t = Shape::default();
                t.tube(&[(a, 0.002), (b, 0.0052), (d, 0.002)], 4, VOID);
                s.join(&t.alight(0xd8_50_12), Transform::IDENTITY);
            }
        }
        7 => crystals(s, &[v(0.21, 1.45, 0.02), v(-0.22, 1.45, -0.01), v(0.24, 1.42, 0.05), v(-0.17, 1.46, 0.05), v(0.09, 1.38, -0.14), v(-0.05, 1.18, -0.15)], 0.070, 0xb8_c4_c4, false),
        9 => {
            // Nobody has ever heard it move.
            let top: Vec<Vec3> = (0..=10).map(|i| { let a = (i as f32 / 10.0 - 0.5) * TAU * 0.62; v(a.sin() * 0.165, 1.460 - a.sin().powi(2) * 0.02, 0.020 + a.cos() * 0.125) }).collect();
            let foot: Vec<Vec3> = top.iter().map(|p| v(p.x * 1.55, 0.60, p.z * 1.9 + 0.03)).collect();
            s.sheet(&top, &foot, own.dim(0.8));
            for (x, y) in [(0.0f32, 1.30f32), (0.062, 1.24), (-0.062, 1.24)] {
                s.ember(v(x, y, -0.176 + x.abs() * 0.25), 0.010, 0x9a_70_e0);
            }
        }
        _ => {}
    }
}

fn thorns(s: &mut Shape, at: &[Vec3], long: f32) {
    for (i, p) in at.iter().enumerate() {
        let out = v(p.x * 2.2, 0.7 - (i % 2) as f32 * 0.4, p.z * 2.2 - 0.05).normalize();
        s.tube(&[(*p, 0.014), (*p + out * long * 0.55 + v(0.0, 0.010, 0.0), 0.008), (*p + out * long, 0.0006)], 5, Stain(0x2a_20_14, 0.3));
    }
}

/// Splinters of something clear, standing about these places. They may give light.
fn crystals(s: &mut Shape, at: &[Vec3], long: f32, hex: u32, lit: bool) {
    for (i, p) in at.iter().enumerate() {
        for k in 0..3 {
            let a = (i * 3 + k) as f32 * 2.4;
            let out = (v(p.x, 0.0, p.z).normalize_or(Vec3::Y) + v(a.cos() * 0.6, 0.7, a.sin() * 0.6)).normalize();
            let l = long * (1.0 - k as f32 * 0.28);
            let mut t = Shape::default();
            t.tube(&[(*p - out * 0.006, l * 0.12), (*p + out * l * 0.65, l * 0.15), (*p + out * l, 0.0006)], 4, Stain(hex, 0.0));
            s.join(&if lit { t.alight(hex) } else { t }, Transform::IDENTITY);
        }
    }
}

/// Whether a cap of this sort hides the top of the hair.
pub fn covers(on: Option<Seen>) -> bool {
    on.is_some_and(|on| matches!(on.what, What::Piece(..)) || on.tier != 4)
}

/// On the head, whose middle is where [`super::heads`] puts it.
fn cap(head: Shape, on: On) -> Shape {
    let Some(on) = on else { return head };
    let (n, own) = stuff(on);
    let edge = trim(on, own);
    let crown = v(0.0, 0.152, 0.018);
    let mut s = head;
    let mut c = Clay::new(0.006, 0.002);
    // Down to the brow and no lower: a face is to be seen.
    let shell = |c: &mut Clay, grow: f32, ink: Stain| {
        c.ball(crown + v(0.0, 0.004, 0.002), v(0.0735, 0.0850, 0.0925) + Vec3::splat(grow), ink);
        c.soft(0.002);
        c.slab(v(0.0, 0.060, -0.060), v(0.2, 0.082, 0.110), 0.010, Quat::IDENTITY, VOID).cut();
        c.slab(v(0.0, 0.010, 0.050), v(0.2, 0.070, 0.2), 0.010, Quat::IDENTITY, VOID).cut();
        c.soft(0.006);
    };
    match n {
        0 => {
            shell(&mut c, 0.016, own);
            c.fire(0.0085, &mut s);
            band(&mut s, 0.150, 0.092, 0.108, 0.011, own.dim(0.75));
            for x in [-1.0f32, 1.0] {
                s.sheet(&[v(x * 0.088, 0.150, -0.030), v(x * 0.092, 0.150, 0.030)], &[v(x * 0.080, 0.058, -0.012), v(x * 0.082, 0.062, 0.028)], own.dim(0.9));
            }
        }
        2 => {
            // The kind the rain runs off.
            c.lathe(v(0.0, 0.176, 0.018), &[(0.0, 0.196), (0.010, 0.190), (0.022, 0.100), (0.085, 0.086), (0.112, 0.060)], 1.08, own);
            c.fire(0.0100, &mut s);
            let brim: Vec<_> = ring(0.204, 0.101, 0.110).into_iter().map(|p| (p + v(0.0, 0.0, 0.018), 0.008)).collect();
            s.tube(&brim, 5, edge);
        }
        4 => {
            // It was a hedge, and it has not forgiven anyone.
            for k in 0..3 {
                let path: Vec<_> = (0..=18).map(|i| {
                    let a = i as f32 / 18.0 * TAU;
                    (v(a.sin() * 0.088, 0.182 + (a * 3.0 + k as f32 * 2.1).sin() * 0.011, 0.018 - a.cos() * 0.106), 0.0060)
                }).collect();
                s.tube(&path, 5, Stain(0x33_28_18, 0.3).dim(0.8 + k as f32 * 0.2));
            }
            for i in 0..13 {
                let a = i as f32 / 13.0 * TAU;
                let p = v(a.sin() * 0.088, 0.186, 0.018 - a.cos() * 0.106);
                let out = v(a.sin(), 0.9 + (i % 3) as f32 * 0.5, -a.cos()).normalize();
                s.tube(&[(p, 0.0060), (p + out * (0.045 + (i % 3) as f32 * 0.018), 0.0005)], 4, if on.1.is_some() { edge } else { Stain(0x2a_20_14, 0.3) });
            }
        }
        7 => {
            // A cowl, stiff and white with it.
            let mut out = hood(own.dim(0.8), 0.45);
            out.join(&s.moved(Transform::from_translation(v(0.0, 0.0, -0.018)).with_scale(Vec3::splat(0.95))), Transform::IDENTITY);
            crystals(&mut out, &[v(0.07, 0.262, 0.02), v(-0.06, 0.268, 0.05), v(0.02, 0.282, 0.08), v(-0.10, 0.215, 0.05)], 0.048, 0xb8_c4_c4, false);
            if on.1.is_some() {
                band(&mut out, 0.205, 0.112, 0.128, 0.006, edge);
            }
            return out;
        }
        8 => {
            for i in 0..8 {
                let y = 0.158 + i as f32 * 0.013;
                let w = (1.0 - ((y - 0.152) / 0.118).powi(2)).max(0.05).sqrt();
                let turn: Vec<_> = ring(0.0, 0.086 * w + 0.006, 0.104 * w + 0.006).into_iter().enumerate().map(|(k, p)| (p + v(0.0, y + (k as f32 * 0.8 + i as f32 * 2.0).sin() * 0.004, 0.018), 0.0098)).collect();
                s.tube(&turn, 5, own.dim(0.85 + (i % 3) as f32 * 0.15));
            }
            s.rag(&[v(0.03, 0.165, 0.118), v(-0.02, 0.165, 0.122)], v(0.0, -0.20, 0.03), 0.4, own);
        }
        _ => {
            shell(&mut c, 0.014, own);
            match n {
                1 => { c.lathe(v(0.0, 0.158, 0.018), &[(0.0, 0.146), (0.007, 0.142), (0.018, 0.090)], 1.10, own.dim(0.9)); }
                3 => { c.slab(v(0.0, 0.250, 0.022), v(0.007, 0.030, 0.092), 0.006, Quat::IDENTITY, edge).bone(v(0.0, 0.158, -0.090), v(0.0, 0.098, -0.110), 0.010, 0.007, own); }
                5 => { c.lathe(v(0.0, 0.232, 0.018), &[(0.0, 0.066), (0.030, 0.054), (0.046, 0.034), (0.070, 0.030)], 1.0, own.dim(0.85)).bone(v(0.0, 0.158, -0.090), v(0.0, 0.102, -0.108), 0.010, 0.007, own); }
                6 => { c.soft(0.010).lathe(v(0.0, -0.060, 0.030), &[(0.0, 0.150), (0.06, 0.104), (0.16, 0.096)], 0.90, Stain(0x44_48_52, 0.3)).ball(v(0.0, 0.082, -0.075), v(0.062, 0.095, 0.075), VOID).cut(); }
                _ => {
                    // Nine points, and each would ring if there were anything in it.
                    for x in [-1.0f32, 1.0] {
                        c.bone(v(x * 0.070, 0.200, 0.010), v(x * 0.105, 0.290, 0.030), 0.017, 0.010, own).bone(v(x * 0.105, 0.290, 0.030), v(x * 0.088, 0.370, 0.000), 0.010, 0.0025, own.dim(1.2));
                    }
                    c.bone(v(0.0, 0.158, -0.092), v(0.0, 0.092, -0.112), 0.011, 0.006, own);
                }
            }
            c.fire(0.0085, &mut s);
            band(&mut s, 0.150, 0.0895, 0.1085, 0.0068, edge);
            if n == 5 {
                s.ember(v(0.0, 0.306, 0.018), 0.016, 0xe0_60_18);
            }
            if n == 9 {
                s.ember(v(0.0, 0.182, -0.096), 0.009, 0x9a_70_e0);
            }
        }
    }
    s
}

/// The colour of the hand, and what goes round the arm behind it.
fn glove(arm: &mut Shape, on: On) {
    let Some(on) = on else { return };
    let (n, own) = stuff(on);
    let edge = trim(on, own);
    let (elbow, wrist) = (v(0.0, -0.31, 0.055), WRIST);
    let along = |t: f32| elbow.lerp(wrist, t);
    let mut c = Clay::new(0.008, 0.002);
    c.bone(along(0.18), along(0.92), 0.049, 0.042, own).ball(wrist + v(0.0, -0.040, -0.026), v(0.041, 0.040, 0.031), own);
    c.fire(0.0115, arm);
    match n {
        8 | 0 => for i in 0..7 {
            let p = along(0.22 + i as f32 * 0.10);
            arm.tube(&[(p, 0.053 - i as f32 * 0.0014), (p + v(0.0, -0.012, -0.007), 0.053 - i as f32 * 0.0014)], 8, if n == 8 { own.dim(0.85 + (i % 2) as f32 * 0.3) } else { LEATHER.dim(0.8) });
        },
        2 => { arm.tube(&[(along(0.10), 0.062), (along(0.26), 0.050)], 9, own.dim(1.3)); }
        _ => {
            // A cuff that flares, plates down the back of the hand, and knuckles.
            arm.tube(&[(along(0.05), 0.064), (along(0.16), 0.055), (along(0.30), 0.050)], 9, own.dim(1.1));
            arm.tube(&[(along(0.04), 0.065), (along(0.08), 0.063)], 9, edge);
            for i in 0..4 {
                let p = wrist + v((i as f32 - 1.5) * 0.018, -0.066, -0.052);
                arm.tube(&[(p, 0.010), (p + v(0.0, -0.004, -0.010), 0.004)], 5, edge);
            }
        }
    }
    match n {
        4 => thorns(arm, &[along(0.3) + v(0.045, 0.0, 0.0), along(0.55) + v(0.042, 0.0, 0.01), along(0.75) + v(0.040, 0.0, 0.0)], 0.06),
        5 => { arm.ember(along(0.5) + v(0.045, 0.0, 0.0), 0.012, 0xd8_50_12); }
        7 => crystals(arm, &[along(0.3) + v(0.042, 0.0, 0.0), along(0.6) + v(0.038, 0.0, 0.0)], 0.045, 0xb8_c4_c4, false),
        9 => { arm.ember(along(0.45) + v(0.046, 0.0, 0.0), 0.009, 0x9a_70_e0); }
        _ => {}
    }
}

fn boot(leg: &mut Shape, on: On) {
    let Some(on) = on else { return };
    let (n, own) = stuff(on);
    let edge = trim(on, own);
    let (knee, ankle) = (v(0.0, -0.42, -0.040), v(0.0, -0.80, 0.018));
    let along = |t: f32| knee.lerp(ankle, t);
    let hard = !matches!(n, 0 | 2 | 8);
    let mut c = Clay::new(0.010, 0.0025);
    c.bone(along(0.20), ankle, 0.056, 0.046, own).bone(v(0.0, -0.832, 0.032), v(0.0, -0.846, -0.108), 0.045, 0.037, own);
    if hard {
        c.ball(knee + v(0.0, 0.0, -0.012), v(0.055, 0.058, 0.055), own.dim(1.1)).bone(knee + v(0.0, 0.02, -0.055), along(0.9) + v(0.0, 0.0, -0.040), 0.010, 0.008, own.dim(1.15));
    }
    c.slab(v(0.0, -0.876, -0.035), v(0.046, 0.008, 0.115), 0.006, Quat::IDENTITY, LEATHER.dim(0.6));
    c.fire(0.0130, leg);
    leg.tube(&[(along(0.14), 0.062), (along(0.24), 0.059)], 9, if n == 2 { own.dim(1.35) } else { edge });
    match n {
        0 | 2 => for i in 0..3 {
            let p = along(0.40 + i as f32 * 0.22);
            leg.tube(&[(p, 0.0575 - i as f32 * 0.002), (p + v(0.0, -0.014, 0.002), 0.0575 - i as f32 * 0.002)], 8, LEATHER);
        },
        8 => for i in 0..9 {
            let p = along(0.20 + i as f32 * 0.09);
            leg.tube(&[(p, 0.060 - i as f32 * 0.0014), (p + v(0.0, -0.014, 0.002), 0.060 - i as f32 * 0.0014)], 8, own.dim(0.85 + (i % 2) as f32 * 0.3));
        },
        4 => thorns(leg, &[knee + v(0.0, 0.03, -0.06), along(0.4) + v(0.05, 0.0, 0.0), along(0.4) - v(0.05, 0.0, 0.0)], 0.07),
        5 => { leg.ember(along(0.5) + v(0.0, 0.0, -0.066), 0.011, 0xd8_50_12); }
        7 => crystals(leg, &[along(0.3) + v(0.048, 0.0, 0.0), along(0.3) - v(0.048, 0.0, 0.0)], 0.05, 0xb8_c4_c4, false),
        9 => { leg.ember(knee + v(0.0, 0.0, -0.072), 0.010, 0x9a_70_e0); }
        _ => {}
    }
}

/// What the hands one sees out of one's own eyes have on: the back of the hand, the fore-arm
/// and the cuff.
pub fn sleeve(left: bool, looks: &crate::data::looks::Looks, seat: u8, worn: &Dressed) -> Shape {
    use crate::data::looks::{Knob, Looks};
    let looks = if looks.made { *looks } else { Looks::of_seat(seat) };
    let mut s = super::steel::sleeve(left);
    let m = if left { -1.0 } else { 1.0 };
    let (skin, cloth) = (Stain(looks.ink(Knob::Skin), 0.42).dim(0.92), Stain(looks.ink(Knob::Cloth), 0.40).dim(0.62));
    // The cloth behind the bandage, and the fingers past the leather.
    s.paint(|p, _| if p.z > 0.27 { (cloth, 1.0) } else if p.z < 0.045 && p.x * m < -0.008 && p.y < 0.034 { (skin, 1.0) } else { (cloth, 0.0) });
    let gloves = match made(worn, Slot::Gloves) {
        Made::Plain(on) => on,
        Made::Part(suit, inks) => {
            armour::cuff(&mut s, suit.facts().shapes.gloves, &inks, m);
            None
        }
    };
    if let Some(on) = gloves {
        let (n, own) = stuff(on);
        let edge = trim(on, own);
        s.paint(|p, _| if p.z < 0.05 && p.x * m > -0.012 { (own, 0.92) } else { (own, 0.0) });
        let (a, b) = (v(m * 0.018, -0.024, 0.055), v(m * 0.050, -0.105, 0.24));
        let mut c = Clay::new(0.006, 0.0014);
        c.bone(a.lerp(b, 0.10), b, 0.034, 0.047, own);
        c.fire(0.0085, &mut s);
        if matches!(n, 0 | 2 | 8) {
            for i in 0..8 {
                let p = a.lerp(b, 0.15 + i as f32 * 0.11);
                s.tube(&[(p, 0.037 + i as f32 * 0.0015), (p + v(m * 0.003, -0.006, 0.012), 0.037 + i as f32 * 0.0015)], 9, own.dim(0.75 + (i % 2) as f32 * 0.45));
            }
        } else {
            // Lames on the back of the hand, and a ridge up the arm.
            for i in 0..4 {
                let z = -0.036 + i as f32 * 0.024;
                s.tube(&[(v(m * 0.036, 0.020, z), 0.0145), (v(m * 0.010, 0.043, z - 0.002), 0.0135), (v(m * -0.012, 0.040, z - 0.002), 0.0100)], 6, own.dim(1.0 + (i % 2) as f32 * 0.25));
            }
            s.tube(&[(a.lerp(b, 0.12) + v(m * 0.012, 0.031, 0.0), 0.006), (b + v(m * 0.012, 0.043, 0.0), 0.009)], 5, edge);
        }
        s.tube(&[(b.lerp(a, 0.05), 0.053), (b + v(m * 0.004, -0.008, 0.018), 0.058)], 10, edge);
        match n {
            4 => thorns(&mut s, &[a.lerp(b, 0.4) + v(m * 0.020, 0.034, 0.0), a.lerp(b, 0.75) + v(m * 0.020, 0.040, 0.0)], 0.04),
            5 => { s.ember(a.lerp(b, 0.5) + v(m * 0.008, 0.043, 0.0), 0.007, 0xd8_50_12); }
            7 => crystals(&mut s, &[a.lerp(b, 0.45) + v(m * 0.012, 0.036, 0.0), a.lerp(b, 0.8) + v(m * 0.012, 0.042, 0.0)], 0.026, 0xb8_c4_c4, false),
            9 => { s.ember(a.lerp(b, 0.5) + v(m * 0.008, 0.043, 0.0), 0.006, 0x9a_70_e0); }
            _ => {}
        }
    }
    let coat = match made(worn, Slot::Coat) {
        Made::Plain(on) => on.map(|on| stuff(on).1),
        Made::Part(_, inks) => Some(inks.cloth),
    };
    if let Some(own) = coat {
        s.paint(|p, _| if p.z > 0.285 { (own.dim(0.8), 0.7) } else { (own, 0.0) });
    }
    s
}

/// Makes a weapon look like what it does. It lies along -z with its grip at nought.
pub fn touched(s: &mut Shape, what: Element) {
    if what == Element::None {
        return;
    }
    let all = s.corners();
    // What kills is whatever is farthest from the hand; a bow is that all the way up.
    let far = |p: Vec3| (p.z.min(0.0).powi(2) + p.y * p.y * if p.z > -0.25 { 0.6 } else { 0.0 }).sqrt();
    let end = all.iter().map(|(p, _)| far(*p)).fold(0.0, f32::max);
    if end < 0.05 {
        return;
    }
    let along = |p: Vec3| ((far(p) / end - 0.22) / 0.78).clamp(0.0, 1.0);
    let (ink, most) = match what {
        Element::Fire => (Stain(0x1c_10_0c, 0.1), 0.85),
        Element::Frost => (Stain(0x3c_8c_e0, 0.0), 0.94),
        Element::Toll => (Stain(0xb0_80_2c, 0.05), 0.85),
        Element::Blood => (Stain(0x5c_08_0a, 0.0), 0.90),
        _ => (Stain(0xd8_d0_a8, 0.0), 0.75),
    };
    s.paint(|p, _| { let k = along(p); (ink, if k > 0.0 { most * (0.35 + 0.65 * k).min(1.0) } else { 0.0 }) });
    // Places on it, spread evenly over how far out they are.
    let mut edge: Vec<(Vec3, Vec3)> = all.into_iter().filter(|(p, _)| along(*p) > 0.02).collect();
    edge.sort_by(|a, b| far(a.0).total_cmp(&far(b.0)));
    if edge.is_empty() {
        return;
    }
    let pick = |i: usize, of: usize| {
        let base = i * (edge.len() - 1) / of.max(1);
        edge[(base + (i * 7919) % (edge.len() / of.max(1)).max(1)).min(edge.len() - 1)]
    };
    let many = ((end * 26.0) as usize).clamp(9, 30);
    for i in 0..many {
        let (p, n) = pick(i, many);
        let h = (i as f32 * 2.399).fract();
        match what {
            Element::Frost => {
                let out = (n + v(0.0, (h - 0.35) * 0.8, -0.55)).normalize_or(Vec3::Y);
                let long = 0.022 + h * 0.040;
                let mut t = Shape::default();
                t.tube(&[(p - out * 0.004, long * 0.16), (p + out * long * 0.6, long * 0.17), (p + out * long, 0.0004)], 4, Stain(0x70_b8_f4, 0.0));
                if i % 2 == 0 {
                    s.join(&t.alight(if i % 4 == 0 { 0x38_90_f0 } else { 0x8c_d8_ff }), Transform::IDENTITY);
                } else {
                    s.join(&t, Transform::IDENTITY);
                }
                if i % 4 == 1 {
                    // It hangs in points under the edge.
                    s.tube(&[(p, 0.0050), (p - Vec3::Y * (0.030 + h * 0.03), 0.0004)], 4, Stain(0x80_c0_f0, 0.0));
                }
            }
            Element::Fire => {
                let mut t = Shape::default();
                let q = p + v(0.0, (h - 0.5) * 0.02, -0.030);
                t.tube(&[(p + n * 0.0012, 0.0010), (p.lerp(q, 0.5) + n * 0.0028, 0.0040), (q + n * 0.0012, 0.0008)], 4, VOID);
                s.join(&t.alight(if i % 2 == 0 { 0xf0_70_18 } else { 0xff_b0_40 }), Transform::IDENTITY);
                if i % 3 == 0 {
                    s.flame(p + v(0.0, 0.004, 0.0), 0.040 + h * 0.045);
                }
            }
            Element::Blood => {
                let long = 0.018 + h * 0.055;
                s.tube(&[(p, 0.0045), (p - Vec3::Y * long * 0.7, 0.0026), (p - Vec3::Y * long * 0.92, 0.0052), (p - Vec3::Y * long, 0.0010)], 5, Stain(0x7a_06_08, 0.0));
                if i % 4 == 0 {
                    s.ember(p + n * 0.003, 0.0050, 0xb0_12_14);
                }
            }
            Element::Toll => if i % 3 == 0 {
                // Little bells, all along it, none in tune.
                s.chain(p, p - Vec3::Y * 0.022, 0.0, BONE.dim(0.7));
                let mut c = Clay::new(0.003, 0.0006);
                c.lathe(p - Vec3::Y * 0.052, &[(0.0, 0.0165), (0.006, 0.0125), (0.020, 0.0095), (0.030, 0.0030)], 1.0, Stain(0xc0_90_38, 0.05));
                c.fire(0.0048, s);
                s.ember(p - Vec3::Y * 0.056, 0.0040, 0xff_c8_58);
            } else {
                s.ember(p + n * 0.002, 0.0034, 0xf0_a8_38);
            },
            _ => { s.ember(p + n * 0.003, 0.0045 + h * 0.003, 0xff_f4_b8); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{arms::Weapon, gear::Held};

    #[test]
    fn everything_worn_and_every_weapon_that_does_something_is_a_shape() {
        for tier in 0..10u8 {
            for named in [None, Some(3)] {
                let on = Some((tier, named));
                let (mut a, mut b, mut c) = (Shape::default(), Shape::default(), Shape::default());
                coat(&mut a, on);
                glove(&mut b, on);
                boot(&mut c, on);
                for s in [a, b, c, cap(Shape::default(), on)] {
                    assert!(s.corners().len() > 50 && s.corners().iter().all(|(p, _)| p.is_finite() && p.length() < 2.0), "tier {tier}");
                }
            }
        }
        for what in [Element::Fire, Element::Frost, Element::Toll, Element::Blood, Element::Light] {
            for mut s in Weapon::ALL.map(super::super::steel::weapon).into_iter().chain(Held::ALL.map(super::super::steel::held)) {
                let long = s.reach();
                touched(&mut s, what);
                assert!(s.corners().iter().all(|(p, _)| p.is_finite()) && s.reach() < long + 0.12);
            }
        }
    }
}
