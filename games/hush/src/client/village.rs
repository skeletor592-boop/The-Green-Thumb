//! Lowmarch as it has become: nothing in it stands straight any more. Houses lean on one
//! another over the lanes, their plaster is off, most windows are boarded and nobody sweeps.
//! Everything here goes through one bend ([`Bend`]) on its way to the mesh, so that a beam
//! and the wall behind it have rotted the same way.

use super::{
    scene::{Lamp, Shaper, v3},
    steel::{BRONZE, IRON, ROPE, RUST},
};
use crate::sim::{map::{CELL, Floor, Tile}, town};
use bevy::prelude::*;
use oz_engine::art::MeshBuilder;
use oz_core::model::Paint as P;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use oz_engine::sculpt::{Clay, Shape, Stain, v};
use oz_core::noise::{hash3, value3};

/// How a house has settled.
struct Bend {
    at: Vec3,
    turn: Quat,
    tall: f32,
    long: f32,
    lean: Vec2,
    twist: f32,
    sag: f32,
    seed: f32,
}

impl Bend {
    fn go(&self, p: Vec3) -> Vec3 {
        let up = (p.y / self.tall).max(0.0);
        let k = up.powf(1.4);
        let mut q = Quat::from_rotation_y(self.twist * k) * p;
        q.x += self.lean.x * k;
        q.z += self.lean.y * k;
        // The middle has gone down more than the ends.
        q.y -= self.sag * up * (1.0 - (2.0 * p.x / self.long).powi(2)).max(0.0);
        let n = p * 0.42 + Vec3::splat(self.seed);
        q += v(value3(n), value3(n + Vec3::splat(17.0)) * 0.6, value3(n + Vec3::splat(41.0))) * 0.13 * (p.y / 1.2).clamp(0.0, 1.0);
        self.at + self.turn * q
    }
    fn way(&self, d: Vec3) -> Vec3 {
        self.turn * d
    }
}

impl Shaper<'_> {
    /// A face whose front is towards `out`, however its corners were given.
    fn facing(&mut self, mut p: [Vec3; 4], out: Vec3, paint: P, mut t: [f32; 4]) {
        if (p[2] - p[0]).cross(p[3] - p[1]).dot(out) < 0.0 {
            p.reverse();
            t.reverse();
        }
        self.quad(p, paint, t);
    }

    /// Timber from one place to another, `side` and `out` being half its width and depth.
    /// It has never been quite straight.
    fn timber(&mut self, b: &Bend, from: Vec3, to: Vec3, side: Vec3, out: Vec3, paint: P, tint: f32) {
        let n = ((from.distance(to) / 0.8).ceil() as usize).clamp(1, 12);
        let ring = |i: usize| {
            let c = from.lerp(to, i as f32 / n as f32);
            [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(s, o)| {
                let p = c + side * s + out * o;
                b.go(p + v(value3(p * 3.1), value3(p * 3.1 + Vec3::splat(5.0)), value3(p * 3.1 + Vec3::splat(9.0))) * 0.035)
            })
        };
        let k = |p: Vec3| tint * (0.80 + 0.35 * value3(p * 2.3));
        for i in 0..n {
            let (a, c) = (ring(i), ring(i + 1));
            for (e, way) in [(0, out), (1, side), (2, -out), (3, -side)] {
                let f = (e + 1) % 4;
                self.facing([a[e], a[f], c[f], c[e]], b.way(way), paint, [k(a[e]), k(a[f]), k(c[f]), k(c[e])]);
            }
        }
        let along = to - from;
        for (r, way) in [(ring(0), -along), (ring(n), along)] {
            self.facing(r, b.way(way), paint, [tint * 0.7; 4]);
        }
    }

    /// A patch of a wall or a roof, cut fine enough to bend.
    fn sheet(&mut self, b: &Bend, nu: usize, nv: usize, out: Vec3, at: impl Fn(f32, f32) -> Vec3, ink: impl Fn(Vec3) -> (P, f32)) {
        for j in 0..nv {
            for i in 0..nu {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| at(i as f32 / nu as f32, j as f32 / nv as f32));
                let mid = (c[0] + c[1] + c[2] + c[3]) / 4.0;
                self.facing(c.map(|p| b.go(p)), b.way(out), ink(mid).0, c.map(|p| ink(p).1));
            }
        }
    }
}

/// A plastered wall, and what forty years have done to it.
fn rot(p: Vec3, seed: f32, plaster: P, foot: f32, head: f32) -> (P, f32) {
    let q = p + Vec3::splat(seed);
    // Damp comes up from the ground and down from the eaves, and runs in streaks.
    let low = ((p.y - foot) / 1.3).clamp(0.0, 1.0);
    let high = ((head - p.y) / 0.9).clamp(0.0, 1.0);
    let run = value3(v(q.x * 2.2, q.y * 0.35, q.z * 2.2));
    let broad = value3(q * 0.6);
    let off = value3(q * 0.85 + Vec3::splat(60.0)) + (1.0 - low) * 0.28;
    let tint = (0.30 + 0.38 * low) * (0.55 + 0.45 * high) * (1.0 + 0.32 * run + 0.22 * broad);
    if off > 0.36 { (P::Brick, tint * 0.62) } else { (plaster, tint) }
}

pub fn house(s: &mut Shaper, lamps: &mut Vec<Lamp>, (x, y, w, h, storeys): (i32, i32, i32, i32, i32), n: i32) {
    let r = |k: i32| hash3(n, k, 77);
    let (wide, deep) = (w as f32 * CELL, h as f32 * CELL);
    let along = wide >= deep;
    let (long, half) = if along { (wide, deep / 2.0) } else { (deep, wide / 2.0) };
    let tall = 0.5 + storeys as f32 * 2.65;
    let b = Bend {
        at: v3(Vec2::new(x as f32, y as f32) * CELL + Vec2::new(wide, deep) / 2.0, 0.0), turn: Quat::from_rotation_y(if along { 0.0 } else { FRAC_PI_2 }), tall, long,
        lean: Vec2::new(r(1) - 0.5, r(2) - 0.5) * 0.75 * (0.6 + 0.4 * storeys as f32), twist: (r(3) - 0.5) * 0.07, sag: 0.12 + r(4) * 0.34, seed: n as f32 * 7.3,
    };
    let plaster = [P::Concrete, P::Bone, P::Sandstone, P::Rock][n as usize % 4];
    let seed = n as f32 * 3.1;
    let (hl, hw) = (long / 2.0 - 0.10, half - 0.10);
    // Each storey hangs out over the one below it.
    let out = |f: i32| f as f32 * 0.26;
    for f in 0..storeys {
        let (y0, y1) = (f as f32 * 2.65 + 0.35, (f + 1) as f32 * 2.65 + 0.5);
        for side in 0..4 {
            let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
            let (span, off) = if side % 2 == 0 { (hl + out(f) * 0.4, hw + out(f)) } else { (hw + out(f), hl + out(f) * 0.4) };
            let way = turn * Vec3::Z;
            let across = turn * Vec3::X;
            let put = |u: f32, y: f32, o: f32| turn * v(u, y, off + o);
            let nu = (span * 2.0 / 0.62).ceil() as usize;
            s.sheet(&b, nu, 5, way, |u, t| put((u * 2.0 - 1.0) * span, y0 + (y1 - y0) * t, 0.0), |p| rot(p, seed, plaster, if f == 0 { 0.2 } else { y0 }, y1));
            if f > 0 {
                // The dark under the overhang.
                s.sheet(&b, nu, 1, -Vec3::Y, |u, t| put((u * 2.0 - 1.0) * span, y0 + 0.02, -0.3 * t), |_| (P::Wood, 0.12));
            }
            // The frame: sills, posts, and braces that no longer meet anything.
            for (y, k) in [(y0 + 0.05, 0.12), (y1 - 0.08, 0.10)] {
                s.timber(&b, put(-span - 0.06, y, 0.03), put(span + 0.06, y, 0.03), Vec3::Y * k, way * 0.08, P::Wood, 0.36);
            }
            let bays = ((span * 2.0) / 2.5).round().max(1.0) as i32;
            for i in 0..=bays {
                let u = (i as f32 / bays as f32 * 2.0 - 1.0) * span + (r(i * 7 + side * 3 + f) - 0.5) * 0.24 * f32::from(u8::from(i > 0 && i < bays));
                s.timber(&b, put(u, y0, 0.03), put(u + (r(i + 40 + side) - 0.5) * 0.12, y1, 0.03), across * 0.10, way * 0.07, P::Wood, 0.34);
            }
            let door = (n + 1) % bays;
            for i in 0..bays {
                let mid = ((i as f32 + 0.5) / bays as f32 * 2.0 - 1.0) * span;
                let k = side * 31 + f * 7 + i * 3;
                let tilt = (r(k + 9) - 0.5) * 0.12;
                if f == 0 && i == door && side % 2 == 0 {
                    doorway(s, &b, &put, across, way, mid, n + side, tilt);
                } else if r(k) < 0.74 && span * 2.0 / bays as f32 > 1.5 {
                    window(s, &b, &put, across, way, (mid, y0 + 1.42), n * 97 + k, tilt, lamps);
                } else {
                    let (a, c) = if r(k + 3) < 0.5 { (-0.9, 0.9) } else { (0.9, -0.9) };
                    s.timber(&b, put(mid + a, y0 + 0.2, 0.02), put(mid + c, y1 - 0.2, 0.02), across * 0.08, way * 0.05, P::Wood, 0.30);
                }
            }
            creeper(s, &b, &put, across, way, span, y0, y1, n * 13 + side + f * 5);
        }
    }
    roof(s, &b, (hl + out(storeys - 1) * 0.4, hw + out(storeys - 1)), tall, n, |p, head| rot(p, seed, plaster, tall - 1.0, head));
}

type Put<'a> = &'a dyn Fn(f32, f32, f32) -> Vec3;

#[allow(clippy::too_many_arguments)]
fn doorway(s: &mut Shaper, b: &Bend, put: Put, across: Vec3, way: Vec3, mid: f32, n: i32, tilt: f32) {
    let r = |k: i32| hash3(n, k, 78);
    let dark = [mid - 0.62, mid + 0.62];
    s.facing([put(dark[0], 0.1, 0.05), put(dark[1], 0.1, 0.05), put(dark[1], 2.3, 0.05), put(dark[0], 2.3, 0.05)].map(|p| b.go(p)), b.way(way), P::Dark, [0.05; 4]);
    for i in 0..5 {
        let u = mid - 0.5 + i as f32 * 0.25;
        s.timber(b, put(u, 0.12 + r(i) * 0.14, 0.09), put(u + tilt * 0.3, 2.18 - r(i + 9) * 0.06, 0.09), across * 0.115, way * 0.03, P::Wood, 0.24 + r(i + 5) * 0.22);
    }
    for y in [0.55, 1.75] {
        s.timber(b, put(mid - 0.58, y, 0.13), put(mid + 0.5, y + tilt * 0.4, 0.13), Vec3::Y * 0.045, way * 0.015, P::Iron, 0.32);
    }
    for side in [-1.0f32, 1.0] {
        s.timber(b, put(mid + side * 0.70, 0.0, 0.06), put(mid + side * 0.70 + tilt * 0.4, 2.42, 0.06), across * 0.11, way * 0.14, P::Wood, 0.30);
    }
    s.timber(b, put(mid - 0.95, 2.42, 0.08), put(mid + 0.95, 2.42 + tilt, 0.08), Vec3::Y * 0.13, way * 0.17, P::Wood, 0.30);
    // A step, worn hollow, and a hood over it that has half come down.
    s.timber(b, put(mid - 0.85, 0.06, 0.38), put(mid + 0.85, 0.06, 0.38), Vec3::Y * 0.09, way * 0.34, P::Rock, 0.42);
    if r(20) < 0.6 {
        let fall = (r(21) - 0.4) * 0.5;
        for i in 0..6 {
            let u = mid - 0.95 + i as f32 * 0.38;
            let drop = fall * (i as f32 / 5.0 - 0.5);
            s.timber(b, put(u, 2.92 + drop, 0.05), put(u, 2.58 + drop, 0.95 + r(22 + i) * 0.12), across * 0.18, Vec3::Y * 0.025, P::Wood, 0.20 + r(i + 30) * 0.14);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn window(s: &mut Shaper, b: &Bend, put: Put, across: Vec3, way: Vec3, (mid, y): (f32, f32), n: i32, tilt: f32, lamps: &mut Vec<Lamp>) {
    let r = |k: i32| hash3(n, k, 79);
    let (hw, hh) = (0.40 + r(0) * 0.08, 0.52 + r(1) * 0.12);
    let lit = r(2) < 0.17;
    let boarded = !lit && r(3) < 0.42;
    let at = |u: f32, t: f32, o: f32| b.go(put(mid + u * hw + t * tilt * 0.5, y + t * hh + u * tilt * 0.5, o));
    for i in 0..3 {
        for j in 0..4 {
            let c = |i: i32, j: i32| at(i as f32 / 1.5 - 1.0, j as f32 / 2.0 - 1.0, 0.035);
            let gone = r(10 + i * 4 + j) < 0.13;
            let k = if lit { 0.30 + 0.24 * r(30 + i * 4 + j) + 0.10 * (1.5 - j as f32).abs() } else { 0.10 + 0.10 * r(30 + i * 4 + j) };
            let paint = if gone { P::Dark } else if lit { P::Glow } else { P::Navy };
            s.facing([c(i, j), c(i + 1, j), c(i + 1, j + 1), c(i, j + 1)], b.way(way), paint, [if gone { 0.02 } else { k }; 4]);
        }
    }
    if lit {
        if r(4) < 0.5 {
            // Somebody is standing there. They do not move.
            let o = 0.05;
            let x = (r(5) - 0.5) * 0.5;
            let line = [(0.62, -1.0), (0.60, -0.42), (0.50, -0.20), (0.16, -0.10), (0.15, 0.0), (0.23, 0.14), (0.24, 0.32), (0.15, 0.48), (0.0, 0.52)];
            for p in line.windows(2) {
                let ((w0, t0), (w1, t1)) = (p[0], p[1]);
                s.facing([at(x - w0 * 0.8, t0, o), at(x + w0 * 0.8, t0, o), at(x + w1 * 0.8, t1, o), at(x - w1 * 0.8, t1, o)], b.way(way), P::Dark, [0.02; 4]);
            }
        }
        lamps.push(Lamp { at: at(0.0, 0.0, 0.9), color: [1.0, 0.58, 0.24], power: 0.20, reach: 6.5 });
    }
    // The leads, the frame, the sill.
    for (a, c) in [((-0.33, -1.0), (-0.33, 1.0)), ((0.33, -1.0), (0.33, 1.0)), ((-1.0, -0.5), (1.0, -0.5)), ((-1.0, 0.0), (1.0, 0.0)), ((-1.0, 0.5), (1.0, 0.5))] {
        let p = |(u, t): (f32, f32)| put(mid + u * hw + t * tilt * 0.5, y + t * hh + u * tilt * 0.5, 0.05);
        s.timber(b, p(a), p(c), if a.0 == c.0 { across } else { Vec3::Y } * 0.014, way * 0.014, P::Iron, 0.16);
    }
    for (a, c, thick) in [((-1.0, -1.1), (-1.0, 1.1), 0.06), ((1.0, -1.1), (1.0, 1.1), 0.06), ((-1.2, 1.08), (1.2, 1.08), 0.07), ((-1.35, -1.1), (1.35, -1.1), 0.05)] {
        let p = |(u, t): (f32, f32)| put(mid + u * hw + t * tilt * 0.5, y + t * hh + u * tilt * 0.5, 0.06);
        let sill = a.1 == c.1 && a.1 < 0.0;
        s.timber(b, p(a), p(c), if a.0 == c.0 { across } else { Vec3::Y } * thick, way * if sill { 0.16 } else { 0.07 }, P::Wood, 0.34);
    }
    if boarded {
        for i in 0..2 + (r(6) * 3.0) as i32 {
            let t = -0.75 + i as f32 * 0.5 + (r(50 + i) - 0.5) * 0.2;
            let slant = (r(60 + i) - 0.5) * 0.34;
            s.timber(b, put(mid - hw * 1.35, y + t * hh - slant, 0.13), put(mid + hw * 1.35, y + t * hh + slant, 0.13), Vec3::Y * 0.085, way * 0.018, P::Wood, 0.22 + r(70 + i) * 0.26);
        }
    } else if r(7) < 0.6 {
        // Shutters. One of them hangs by a hinge.
        for side in [-1.0f32, 1.0] {
            let hang = if r(8) < 0.45 && side > 0.0 { 0.5 } else { 0.03 };
            for i in 0..2 {
                let u = side * (hw + 0.17 + i as f32 * 0.17);
                s.timber(b, put(mid + u, y - hh * 1.05, 0.08), put(mid + u + side * hang * 0.6, y + hh * 1.05 - hang * 0.3, 0.08 + hang * 0.1), across * 0.08, way * 0.02, P::Wood, 0.20 + r(80 + i) * 0.12);
            }
        }
    }
}

/// Whatever that is, it is not ivy any more.
#[allow(clippy::too_many_arguments)]
fn creeper(s: &mut Shaper, b: &Bend, put: Put, across: Vec3, way: Vec3, span: f32, y0: f32, y1: f32, n: i32) {
    if hash3(n, 1, 80) > 0.45 {
        return;
    }
    let mut u = (hash3(n, 2, 80) * 2.0 - 1.0) * span * 0.9;
    let mut y = y0;
    let mut i = 0;
    while y < y1 + 0.4 && i < 40 {
        let (du, dy) = ((hash3(n, i, 81) - 0.5) * 0.5, 0.10 + hash3(n, i, 82) * 0.16);
        let to = ((u + du).clamp(-span, span), y + dy);
        s.timber(b, put(u, y, 0.05), put(to.0, to.1, 0.05), across * 0.018, way * 0.018, P::Wood, 0.18);
        for k in 0..4 {
            let a = hash3(n * 5 + k, i, 83) * TAU;
            let c = put(u + a.cos() * 0.22, y + a.sin() * 0.2, 0.09);
            let (e, f) = (across * 0.09 + Vec3::Y * 0.04, Vec3::Y * 0.10 - across * 0.03);
            s.facing([c - e, c - f, c + e + way * 0.05, c + f].map(|p| b.go(p)), b.way(way), P::Leaf, [0.16 + hash3(n, i + k, 84) * 0.22; 4]);
        }
        (u, y) = to;
        i += 1;
    }
}

/// Slates, one by one, and the ones that are gone.
fn roof(s: &mut Shaper, b: &Bend, (hl, hw): (f32, f32), tall: f32, n: i32, gable: impl Fn(Vec3, f32) -> (P, f32)) {
    let r = |k: i32| hash3(n, k, 90);
    let rise = hw * (1.12 + r(0) * 0.35);
    let (over, end) = (0.55, 0.42);
    let foot = tall + 0.42 - over * rise / hw;
    let slope = |x: f32, k: f32, side: f32, lift: f32| {
        // It has gone at the knees.
        let dip = (1.0 - (x / hl).powi(2)).max(0.0) * 0.30 * k;
        let n = v(0.0, hw, side * rise).normalize();
        v(x, foot + (tall + rise - foot) * k - dip, side * (hw + over) * (1.0 - k)) + n * lift
    };
    let face = (hw * hw + rise * rise).sqrt() + over;
    let (rows, step) = ((face / 0.40).ceil(), 0.52);
    let moss = n as f32 * 1.7;
    for side in [-1.0f32, 1.0] {
        let up = v(0.0, hw, side * rise).normalize();
        s.sheet(b, (hl * 2.0 / 1.2) as usize + 1, 6, up, |u, k| slope((u * 2.0 - 1.0) * (hl + end), k, side, -0.03), |_| (P::Wood, 0.08));
        s.sheet(b, (hl * 2.0 / 1.2) as usize + 1, 6, -up, |u, k| slope((u * 2.0 - 1.0) * (hl + end), k, side, -0.09), |_| (P::Wood, 0.13));
        for j in 0..rows as i32 {
            let many = ((hl + end) * 2.0 / step).ceil() as i32;
            for i in 0..many {
                let h = |k: i32| hash3(n * 31 + i, j * 7 + k, if side > 0.0 { 91 } else { 92 });
                let bald = value3(v(i as f32 * 0.22, j as f32 * 0.3, moss * side)) > 0.52;
                if h(0) < if bald { 0.7 } else { 0.05 } {
                    continue;
                }
                let x = -(hl + end) + (i as f32 + if j % 2 == 0 { 0.0 } else { 0.5 }) * step;
                let (x0, x1) = (x + 0.015 + h(1) * 0.03, (x + step - 0.015 - h(2) * 0.03).min(hl + end));
                if x1 <= x0 {
                    continue;
                }
                let slip = if h(3) < 0.08 { 0.18 } else { h(4) * 0.05 };
                let (k0, k1) = ((j as f32 / rows - slip / face).max(-0.02), ((j as f32 + 1.35) / rows - slip / face).min(1.0));
                let skew = (h(5) - 0.5) * 0.05;
                let lift = 0.05 + h(6) * 0.035;
                let p = [slope(x0, k0 + skew / 9.0, side, lift), slope(x1, k0 - skew / 9.0, side, lift), slope(x1, k1, side, 0.005), slope(x0, k1, side, 0.005)].map(|p| b.go(p));
                let green = value3(v(x * 0.5, j as f32 * 0.24, moss)) + h(7) * 0.25 > 0.42;
                let k = (0.34 + h(8) * 0.34) * if green { 0.62 } else { 1.0 };
                let paint = if green { P::Leaf } else if h(9) < 0.12 { P::Rust } else { P::Slate };
                s.facing(p, b.way(up), paint, [k * 0.7, k * 0.7, k, k]);
                let low = [slope(x0, k0 + skew / 9.0, side, 0.0), slope(x1, k0 - skew / 9.0, side, 0.0)].map(|p| b.go(p));
                s.facing([low[0], low[1], p[1], p[0]], b.way(v(0.0, -0.4, side)), paint, [k * 0.35; 4]);
            }
        }
        // Rafters show under the eaves.
        for i in 0..(hl * 2.0 / 0.9) as i32 {
            let x = -hl + 0.3 + i as f32 * 0.9;
            s.timber(b, slope(x, 0.02, side, -0.13), slope(x, 0.22, side, -0.13), Vec3::X * 0.045, up * 0.05, P::Wood, 0.22);
        }
    }
    for e in [-1.0f32, 1.0] {
        let at = |u: f32, k: f32| v(e * hl, tall + 0.2 + (rise - 0.1) * k, (u * 2.0 - 1.0) * hw * (1.0 - k));
        s.sheet(b, 6, 6, Vec3::X * e, at, |p| gable(p, tall + rise));
        for side in [-1.0f32, 1.0] {
            s.timber(b, slope(e * (hl + end), 0.0, side, 0.0), slope(e * (hl + end), 1.0, side, 0.0), v(0.0, 0.11, 0.0), Vec3::X * 0.05, P::Wood, 0.28);
        }
        s.timber(b, v(e * (hl + 0.03), tall + 0.3, 0.0), v(e * (hl + 0.03), tall + rise - 0.2, 0.0), Vec3::Z * 0.09, Vec3::X * 0.05, P::Wood, 0.3);
        // The loft: a hole, with something's eyes' worth of dark in it.
        let hole = |u: f32, y: f32| b.go(v(e * (hl + 0.03), tall + rise * 0.42 + y, u));
        s.facing([hole(-0.3, -0.35), hole(0.3, -0.3), hole(0.28, 0.35), hole(-0.32, 0.3)], b.way(Vec3::X * e), P::Dark, [0.03; 4]);
    }
    s.timber(b, slope(-hl - end, 1.0, 1.0, 0.06), slope(hl + end, 1.0, 1.0, 0.06), Vec3::Z * 0.12, Vec3::Y * 0.07, P::Slate, 0.40);
    // A chimney that will come down one winter.
    let (cx, cz) = ((r(5) - 0.5) * hl * 1.2, hw * 0.42 * if r(6) < 0.5 { 1.0 } else { -1.0 });
    let tilt = v((r(7) - 0.5) * 0.45, 0.0, (r(8) - 0.5) * 0.45);
    let top = tall + rise + 0.9;
    s.timber(b, v(cx, tall + 0.3, cz), v(cx, top, cz) + tilt, Vec3::X * 0.44, Vec3::Z * 0.40, P::Brick, 0.30);
    s.timber(b, v(cx, top, cz) + tilt, v(cx, top + 0.16, cz) + tilt, Vec3::X * 0.54, Vec3::Z * 0.50, P::Rock, 0.26);
    for k in [-0.2f32, 0.2] {
        s.timber(b, v(cx + k, top + 0.1, cz) + tilt, v(cx + k * 1.1, top + 0.55 - k * 0.5, cz) + tilt * 1.2, Vec3::X * 0.11, Vec3::Z * 0.11, P::Rust, 0.26);
    }
}

/// The chapel. The tower has been going over for years, and the bell in it has no tongue.
pub fn chapel(s: &mut Shaper, lamps: &mut Vec<Lamp>) {
    let (x, y, w, h) = town::CHAPEL;
    let (wide, deep) = (w as f32 * CELL, h as f32 * CELL);
    let at = v3(Vec2::new(x as f32, y as f32) * CELL + Vec2::new(wide, deep) / 2.0, 0.0);
    let nave = Bend { at: at + Vec3::Z * 2.3, turn: Quat::from_rotation_y(FRAC_PI_2), tall: 6.5, long: deep - 4.8, lean: Vec2::new(0.1, 0.25), twist: 0.01, sag: 0.35, seed: 911.0 };
    let (hl, hw) = ((deep - 4.8) / 2.0, wide / 2.0 - 1.3);
    let stone = |p: Vec3| {
        let (_, k) = rot(p, 9.0, P::Rock, 0.0, 6.6);
        (P::Rock, k * 0.80)
    };
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        let (span, off) = if side % 2 == 0 { (hl, hw) } else { (hw, hl) };
        let (way, across) = (turn * Vec3::Z, turn * Vec3::X);
        let put = |u: f32, y: f32, o: f32| turn * v(u, y, off + o);
        s.sheet(&nave, (span * 2.0 / 0.7) as usize, 9, way, |u, t| put((u * 2.0 - 1.0) * span, 6.5 * t, 0.0), stone);
        if side % 2 == 1 {
            continue;
        }
        for i in 0..4 {
            let u = -span + 1.6 + i as f32 * (span * 2.0 - 3.2) / 3.0;
            // Tall, pointed; what light there is behind them is green.
            for j in 0..7 {
                let half = |k: f32| 0.46 * (1.0 - ((k - 0.62).max(0.0) / 0.38).powi(2));
                let (k0, k1) = (j as f32 / 7.0, (j + 1) as f32 / 7.0);
                let p = |e: f32, k: f32| nave.go(put(u + e * half(k), 1.5 + k * 3.6, 0.04));
                let broken = hash3(i, j, 95) < 0.2;
                s.facing([p(-1.0, k0), p(1.0, k0), p(1.0, k1), p(-1.0, k1)], nave.way(way), if broken { P::Dark } else { P::Green }, [if broken { 0.02 } else { 0.10 + hash3(i, j, 96) * 0.10 }; 4]);
                s.timber(&nave, put(u - half(k0), 1.5 + k0 * 3.6, 0.07), put(u - half(k1), 1.5 + k1 * 3.6, 0.07), across * 0.09, way * 0.09, P::Rock, 0.36);
                s.timber(&nave, put(u + half(k0), 1.5 + k0 * 3.6, 0.07), put(u + half(k1), 1.5 + k1 * 3.6, 0.07), across * 0.09, way * 0.09, P::Rock, 0.36);
            }
            s.timber(&nave, put(u, 1.5, 0.06), put(u, 5.0, 0.06), across * 0.03, way * 0.02, P::Iron, 0.2);
            let u = u + (span * 2.0 - 3.2) / 6.0;
            if i < 3 {
                s.timber(&nave, put(u, 0.0, 0.5), put(u, 3.6, 0.42), across * 0.34, way * 0.5, P::Rock, 0.38);
                s.timber(&nave, put(u, 3.6, 0.25), put(u, 5.6, 0.12), across * 0.28, way * 0.25, P::Rock, 0.34);
            }
            if i == 1 {
                lamps.push(Lamp { at: nave.go(put(u, 2.6, 1.6)), color: [0.45, 0.80, 0.50], power: 0.22, reach: 8.0 });
            }
        }
    }
    roof(s, &nave, (hl, hw), 6.3, 211, |p, _| stone(p));

    let tower = Bend { at: at - Vec3::Z * (deep / 2.0 - 2.5), turn: Quat::IDENTITY, tall: 14.0, long: 5.0, lean: Vec2::new(1.1, -0.5), twist: 0.10, sag: 0.0, seed: 77.0 };
    for side in 0..4 {
        let turn = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        let (way, across) = (turn * Vec3::Z, turn * Vec3::X);
        let put = |u: f32, y: f32, o: f32| turn * v(u, y, 2.3 + o);
        s.sheet(&tower, 7, 17, way, |u, t| put((u * 2.0 - 1.0) * (2.3 - t * 0.2), 12.0 * t, -0.2 * t), stone);
        for e in [-1.0f32, 1.0] {
            s.timber(&tower, put(e * 1.9, 11.9, -0.4), put(e * 1.85, 15.0, -0.4), across * 0.34, way * 0.34, P::Rock, 0.34);
            s.timber(&tower, put(e * 2.2, 0.0, 0.1), put(e * 2.15, 7.0, 0.0), across * 0.34, way * 0.34, P::Rock, 0.36);
        }
        for y in [4.2, 8.4, 12.0, 15.1] {
            s.timber(&tower, put(-2.4, y, 0.0), put(2.4, y, 0.0), Vec3::Y * 0.14, way * 0.14, P::Rock, 0.40);
        }
        // The spire, with a side of it gone.
        for j in 0..9 {
            for i in 0..5 {
                let at = |i: i32, j: i32| {
                    let k = 1.0 - j as f32 / 9.0;
                    tower.go(put((i as f32 / 2.5 - 1.0) * 2.5 * k, 15.2 + j as f32 * 0.95, -2.3 + 2.5 * k))
                };
                if hash3(i + side * 5, j, 97) < if side == 1 && (2..6).contains(&j) { 0.6 } else { 0.05 } {
                    continue;
                }
                let k = 0.30 + hash3(i, j + side * 9, 98) * 0.24;
                s.facing([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], tower.way(way + Vec3::Y * 0.3), P::Slate, [k; 4]);
            }
        }
    }
    let put = |u: f32, y: f32, o: f32| v(u, y, -2.3 - o);
    doorway(s, &tower, &put, Vec3::X, -Vec3::Z, 0.0, 4, 0.03);
    s.timber(&tower, v(-1.8, 14.7, 0.0), v(1.8, 14.7, 0.0), Vec3::Y * 0.12, Vec3::Z * 0.12, P::Wood, 0.3);
    // Its bell.
    let line = [(0.16, 14.5), (0.5, 14.3), (0.58, 13.7), (0.70, 13.2), (0.95, 12.9)];
    for w in line.windows(2) {
        for i in 0..10 {
            let p = |i: i32, (r, y): (f32, f32)| {
                let a = i as f32 / 10.0 * TAU;
                tower.go(v(a.cos() * r, y, a.sin() * r))
            };
            let a = (i as f32 + 0.5) / 10.0 * TAU;
            s.facing([p(i, w[0]), p(i + 1, w[0]), p(i + 1, w[1]), p(i, w[1])], v(a.cos(), 0.2, a.sin()), P::Copper, [0.42; 4]);
            s.facing([p(i, w[0]), p(i + 1, w[0]), p(i + 1, w[1]), p(i, w[1])], -v(a.cos(), 0.2, a.sin()), P::Dark, [0.1; 4]);
        }
    }
}

// ---- underfoot ---------------------------------------------------------------------------

/// How the ground lies. Everyone walks at nought; it is never far from that.
fn lie(p: Vec2) -> f32 {
    let q = v(p.x, 0.0, p.y);
    value3(q * 0.21) * 0.085 + value3(q * 0.8 + Vec3::splat(7.0)) * 0.035 - 0.035
}

const PUDDLE: f32 = -0.062;

/// Dark gathers along the foot of a house.
fn shade(floor: &Floor, p: Vec2) -> f32 {
    let near = crate::sim::map::AROUND.iter().any(|w| matches!(floor.tile_at(p + w.as_vec2()), Tile::House | Tile::Rock));
    if near { 0.55 } else { 1.0 }
}

fn bridged(floor: &Floor, c: IVec2) -> bool {
    floor.tile(c) == Tile::Path && (43..53).contains(&c.x) && [IVec2::Y, -IVec2::Y].iter().any(|w| floor.tile(c + *w) == Tile::Deep)
}

/// Mud, and what is left of the cobbles, and what has collected in the low places.
pub fn ground(s: &mut Shaper, water: &mut MeshBuilder, floor: &Floor, c: IVec2) {
    let r = |k: i32| hash3(c.x, c.y, 100 + k);
    let low = c.as_vec2() * CELL;
    let path = |p: Vec2| floor.tile_at(p) == Tile::Path;
    let bridge = bridged(floor, c);
    // Nobody will ever see under the middle of a house.
    let round = (-1..=1).flat_map(|y| (-1..=1).map(move |x| IVec2::new(x, y)));
    if round.into_iter().all(|w| floor.tile(c + w) == Tile::House) {
        return;
    }
    if bridge {
        // Boards, not all of them.
        let still = Bend { at: Vec3::ZERO, turn: Quat::IDENTITY, tall: 9.0, long: 9e9, lean: Vec2::ZERO, twist: 0.0, sag: 0.0, seed: 3.0 };
        for i in 0..9 {
            let x = low.x + 0.17 + i as f32 * 0.333;
            let k = |n: i32| hash3(c.x * 9 + i, c.y, 110 + n);
            if k(0) < 0.07 {
                continue;
            }
            s.timber(&still, v(x, -0.05 - k(1) * 0.05, low.y - 0.1 - k(2) * 0.1), v(x + (k(3) - 0.5) * 0.08, -0.05 - k(4) * 0.05, low.y + CELL + 0.1), Vec3::X * 0.15, Vec3::Y * 0.04, P::Wood, 0.28 + k(5) * 0.24);
        }
        for (w, z) in [(-IVec2::Y, low.y + 0.12), (IVec2::Y, low.y + CELL - 0.12)] {
            s.timber(&still, v(low.x, -0.3, z), v(low.x + CELL, -0.3, z), Vec3::Z * 0.14, Vec3::Y * 0.2, P::Wood, 0.2);
            if floor.tile(c + w) == Tile::Deep {
                s.timber(&still, v(low.x + 0.2, -1.5, z), v(low.x + 0.2 + (r(1) - 0.5) * 0.2, 1.08, z), Vec3::X * 0.08, Vec3::Z * 0.08, P::Wood, 0.3);
                if r(2) < 0.75 {
                    s.timber(&still, v(low.x + 0.2, 0.95 - r(3) * 0.2, z), v(low.x + CELL + 0.2, 0.95 - r(4) * 0.3, z), Vec3::Y * 0.06, Vec3::Z * 0.035, P::Wood, 0.32);
                }
            }
        }
        return;
    }
    const N: i32 = 4;
    let step = CELL / N as f32;
    for j in 0..N {
        for i in 0..N {
            let p = [(0, 1), (1, 1), (1, 0), (0, 0)].map(|(a, b)| low + Vec2::new((i + a) as f32, (j + b) as f32) * step);
            let mid = low + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * step;
            // The edge of the road is wherever feet have left it.
            let stray = Vec2::new(value3(v3(mid, 3.0) * 0.7), value3(v3(mid, 90.0) * 0.7)) * 1.3;
            let bare = value3(v3(mid, 40.0) * 0.33);
            let paint = if path(mid + stray) { if bare > 0.18 { P::Wood } else { P::Rock } } else if bare > 0.05 { P::Wood } else { P::Leaf };
            let base = match paint { P::Rock => 0.42, P::Wood => 0.24, _ => 0.34 };
            let tint = p.map(|q| base * shade(floor, q) * (1.0 + 0.5 * value3(v3(q, 12.0) * 0.5) + 0.25 * value3(v3(q, 2.0) * 1.9)) * if lie(q) < PUDDLE + 0.02 { 0.5 } else { 1.0 });
            s.quad(p.map(|q| v3(q, lie(q))), paint, tint);
            if p.iter().any(|q| lie(*q) < PUDDLE) {
                for k in [0, 1, 2, 0, 2, 3] {
                    water.corner(v3(p[k], PUDDLE), Vec3::Y, P::Teal, 0.45);
                }
            }
        }
    }
}

/// What lies on the ground and is too small to be seen from across the square.
pub fn underfoot(s: &mut Shaper, floor: &Floor, c: IVec2) {
    if !matches!(floor.tile(c), Tile::Floor | Tile::Path | Tile::Tree | Tile::Fence) || bridged(floor, c) {
        return;
    }
    let low = c.as_vec2() * CELL;
    let path = |p: Vec2| floor.tile_at(p) == Tile::Path;
    // Cobbles, where there still are any.
    for k in 0..26 {
        let h = |n: i32| hash3(c.x * 61 + k, c.y * 53 + n, 120);
        let q = low + Vec2::new(((k % 5) as f32 + 0.2 + h(0) * 0.6) * CELL / 5.0, ((k / 5) as f32 + 0.2 + h(1) * 0.6) * CELL / 5.0);
        let stray = Vec2::new(value3(v3(q, 3.0) * 0.7), value3(v3(q, 90.0) * 0.7)) * 1.1;
        if path(q + stray) && value3(v3(q, 40.0) * 0.33) < 0.16 + h(2) * 0.12 {
            let (y, size, turn) = (lie(q), 0.19 + h(3) * 0.12, h(4) * TAU);
            let tint = (0.34 + h(5) * 0.30) * shade(floor, q);
            let up = 0.035 + h(6) * 0.045;
            let p = |i: i32, k: f32, up: f32| {
                let a = turn + i as f32 / 6.0 * TAU;
                v3(q + Vec2::new(a.cos(), a.sin() * 0.82) * size * k * (0.85 + 0.3 * hash3(c.x + k as i32, i + c.y, 121)), y + up)
            };
            for i in 0..6 {
                let a = turn + (i as f32 + 0.5) / 6.0 * TAU;
                s.facing([p(i, 1.0, -0.02), p(i + 1, 1.0, -0.02), p(i + 1, 0.72, up), p(i, 0.72, up)], v(a.cos(), 0.6, a.sin()), P::Rock, [tint * 0.45, tint * 0.45, tint, tint]);
            }
            for i in [0, 2, 4] {
                s.facing([v3(q, y + up * 1.15), p(i, 0.72, up), p(i + 1, 0.72, up), p(i + 2, 0.72, up)], Vec3::Y, P::Rock, [tint * 1.1, tint, tint, tint]);
            }
        } else if k % 3 == 0 && !path(q) && floor.tile_at(q).walks() {
            // Dead grass, in tufts.
            let turn = h(7) * TAU;
            for i in 0..5 {
                let a = turn + i as f32 * 1.3;
                let (root, tall) = (v3(q + Vec2::from_angle(a) * 0.07, lie(q) - 0.02), 0.18 + h(8 + i) * 0.38);
                let side = v(-a.sin(), 0.0, a.cos()) * 0.018;
                let tip = root + v(a.cos() * tall * 0.5, tall, a.sin() * tall * 0.5);
                let ink = if h(20) < 0.6 { P::Sand } else { P::Leaf };
                for way in [1.0, -1.0] {
                    s.facing([root - side, root + side, tip + side * 0.1, tip - side * 0.1], v(a.cos(), 0.3, a.sin()) * way, ink, [0.10, 0.10, 0.34, 0.34]);
                }
            }
        }
    }
}

// ---- what stands and lies about --------------------------------------------------------

const BARK: Stain = Stain(0x2a_24_22, 0.42);
const PLANK: Stain = Stain(0x3a_2c_20, 0.55);
const SACK: Stain = Stain(0x4c_40_30, 0.55);
const LINEN: Stain = Stain(0x5e_58_4c, 0.62);

/// Trees that did not come back in the spring. `far` is for those further off: the same tree,
/// with straighter branches and then without its twigs.
pub fn tree(n: i32, far: usize) -> Shape {
    let mut s = Shape::default();
    let r = |k: i32| hash3(n, k, 130);
    fn grow(s: &mut Shape, n: i32, seed: &mut i32, at: Vec3, way: Vec3, long: f32, thick: f32, left: i32, far: usize) {
        let mut h = || {
            *seed += 1;
            hash3(n, *seed, 131)
        };
        // A branch never goes the way it meant to.
        let mut path = vec![(at, thick)];
        let (mut p, mut w) = (at, way);
        let steps = [2, 3, 4, 4, 4][left as usize];
        for i in 1..=steps {
            w = (w + v(h() - 0.5, (h() - 0.42) * 0.7, h() - 0.5) * 0.75).normalize();
            p += w * long / steps as f32;
            path.push((p, thick * (1.0 - 0.52 * i as f32 / steps as f32)));
        }
        let forks: Vec<(Vec3, Vec3)> = (0..if left > 2 { 3 } else { 2 }).map(|i| {
            let from = path[if i == 0 { steps } else { steps / 2 + (h() * 2.0) as usize % 2 }].0;
            let side = Quat::from_rotation_y(h() * TAU) * v(0.9, 0.35 + h() * 0.5, 0.0);
            (from, (w * 0.7 + side).normalize())
        }).collect();
        match far {
            0 => s.tube(&path, [3, 3, 4, 6, 8][left as usize], BARK),
            // The bend in the middle is kept, and the rest of them are not missed.
            1 => s.tube(&if left > 0 { vec![path[0], path[path.len() / 2], path[path.len() - 1]] } else { vec![path[0], path[path.len() - 1]] }, if left > 2 { 5 } else { 3 }, BARK),
            _ if left == 4 => s.tube(&[path[0], path[2], path[4]], 4, BARK),
            _ if left > 0 => s.tube(&[path[0], path[path.len() - 1]], 3, BARK),
            _ => s,
        };
        if left > 0 {
            for (from, to) in forks {
                grow(s, n, seed, from, to, long * 0.68, thick * 0.50, left - 1, far);
            }
        }
    }
    let mut seed = 0;
    let thick = 0.24 + r(1) * 0.12;
    grow(&mut s, n, &mut seed, v(0.0, 0.25, 0.0), v(r(2) - 0.5, 1.7, r(3) - 0.5).normalize(), 2.7 + r(4) * 0.9, thick, 4, far);
    for i in 0..if far > 1 { 0 } else { 6 } {
        let a = i as f32 * 1.05 + r(5);
        s.bow(v(0.0, 0.55, 0.0), v(a.cos() * 0.35, 0.10, a.sin() * 0.35), v(a.cos() * (0.7 + r(10 + i) * 0.5), -0.14, a.sin() * (0.7 + r(20 + i) * 0.5)), thick * 0.62, 0.05, BARK);
    }
    if n % 4 == 1 && far == 0 {
        // Somebody hung a small bell in this one. It does not ring either.
        s.tube(&[(v(0.9, 3.4, 0.2), 0.008), (v(0.9, 2.3, 0.2), 0.008)], 4, ROPE);
        s.join(&super::beings::bell(0.16, BRONZE), Transform::from_xyz(0.9, 2.3, 0.2));
    }
    s
}

pub const JUNK: usize = 7;

/// What has been left out in the rain.
pub fn junk(n: usize) -> Shape {
    let mut s = Shape::default();
    let board = |c: &mut Clay, at: Vec3, half: Vec3, turn: Quat, k: f32| {
        c.slab(at, half, 0.008, turn, PLANK.dim(k));
    };
    match n {
        // Boxes, one stove in.
        0 => {
            let mut c = Clay::new(0.003, 0.004);
            for (at, size, turn) in [(v(0.0, 0.27, 0.0), 0.27, 0.2f32), (v(0.62, 0.22, 0.1), 0.22, -0.4), (v(0.12, 0.76, 0.03), 0.21, 0.7)] {
                let q = Quat::from_rotation_y(turn);
                board(&mut c, at, Vec3::splat(size - 0.02), q, 0.7);
                for k in [-0.66f32, 0.0, 0.66] {
                    for (d, half) in [(v(0.0, k * size, 0.0), v(size, size * 0.27, size)), (v(k * size, 0.0, 0.0), v(size * 0.27, size * 0.985, size * 0.985))] {
                        board(&mut c, at + q * d, half, q, 0.9 + k * 0.3);
                    }
                }
            }
            c.fire(0.035, &mut s);
        }
        // Firewood, wet through.
        1 => {
            for i in 0..19 {
                let (row, k) = if i < 7 { (0, i) } else if i < 13 { (1, i - 7) } else if i < 17 { (2, i - 13) } else { (3, i - 17) };
                let x = (k as f32 - (6 - row) as f32 / 2.0) * 0.19 + (hash3(i, 1, 140) - 0.5) * 0.04;
                let (y, r) = (0.09 + row as f32 * 0.165, 0.075 + hash3(i, 2, 140) * 0.025);
                s.tube(&[(v(x, y, -0.32 - hash3(i, 3, 140) * 0.08), r), (v(x, y, 0.32 + hash3(i, 4, 140) * 0.08), r * 0.95)], 7, if i % 3 == 0 { PLANK } else { BARK.dim(1.5) });
            }
        }
        // Sacks. One has gone over.
        2 => {
            let mut c = Clay::new(0.05, 0.008);
            for (x, z, k) in [(0.0f32, 0.0f32, 1.0f32), (0.48, 0.12, 0.86)] {
                c.lathe(v(x, 0.0, z), &[(0.0, 0.18 * k), (0.10, 0.27 * k), (0.36 * k, 0.26 * k), (0.55 * k, 0.12 * k), (0.60 * k, 0.07 * k), (0.70 * k, 0.12 * k)], 0.85, SACK.dim(k));
            }
            c.egg(v(-0.50, 0.17, 0.10), v(0.34, 0.17, 0.22), Quat::from_rotation_y(0.4), SACK.dim(0.8));
            c.fire(0.035, &mut s);
        }
        // A cart, and the wheel it lost.
        3 => {
            let mut c = Clay::new(0.004, 0.005);
            let tip = Quat::from_rotation_z(-0.20) * Quat::from_rotation_x(0.05);
            for i in 0..6 {
                board(&mut c, v(0.0, 0.62, 0.0) + tip * v(0.0, hash3(i, 1, 141) * 0.02, -0.5 + i as f32 * 0.2), v(1.05, 0.022, 0.09), tip, 0.7 + hash3(i, 2, 141) * 0.4);
            }
            for z in [-0.6f32, 0.6] {
                board(&mut c, v(0.0, 0.62, 0.0) + tip * v(-0.1, 0.24, z), v(0.95, 0.10, 0.02), tip, 0.8);
                board(&mut c, v(0.0, 0.62, 0.0) + tip * v(-1.6, -0.02, z * 0.7), v(0.75, 0.03, 0.03), tip, 0.7);
            }
            c.fire(0.035, &mut s);
            let mut wheel = |at: Vec3, turn: Quat| {
                let rim: Vec<_> = (0..=16).map(|i| (at + turn * (v((i as f32 / 16.0 * TAU).cos(), (i as f32 / 16.0 * TAU).sin(), 0.0) * 0.44), 0.036)).collect();
                s.tube(&rim, 6, PLANK.dim(0.8));
                for i in 0..8 {
                    if i != 3 {
                        let a = i as f32 / 8.0 * TAU;
                        s.tube(&[(at, 0.028), (at + turn * (v(a.cos(), a.sin(), 0.0) * 0.43), 0.018)], 5, PLANK);
                    }
                }
                s.tube(&[(at - turn * Vec3::Z * 0.09, 0.075), (at + turn * Vec3::Z * 0.09, 0.075)], 8, IRON);
            };
            wheel(v(-0.2, 0.44, 0.74), Quat::from_rotation_z(0.3));
            wheel(v(0.95, 0.42, -0.86), Quat::from_rotation_y(0.5) * Quat::from_rotation_x(-0.35));
        }
        // A bucket, and a broom nobody used.
        4 => {
            let mut c = Clay::new(0.004, 0.004);
            c.lathe(Vec3::ZERO, &[(0.0, 0.15), (0.34, 0.20)], 1.0, PLANK).lathe(v(0.0, 0.05, 0.0), &[(0.0, 0.12), (0.40, 0.18)], 1.0, Stain(0x0a_0c_0e, 0.0)).cut();
            c.fire(0.022, &mut s);
            s.bow(v(-0.19, 0.33, 0.0), v(-0.02, 0.62, 0.16), v(0.19, 0.33, 0.0), 0.010, 0.010, RUST);
            s.tube(&[(v(0.55, 0.0, 0.1), 0.018), (v(0.42, 1.45, -0.28), 0.015)], 5, PLANK);
            for i in 0..12 {
                let a = i as f32 * 0.52;
                s.tube(&[(v(0.55, 0.30, 0.02), 0.012), (v(0.55 + a.cos() * 0.13, -0.02, 0.08 + a.sin() * 0.08), 0.004)], 3, SACK);
            }
        }
        // Lights left on a step for someone who has not woken.
        5 => {
            for (i, (x, z)) in [(0.0f32, 0.0f32), (0.16, 0.09), (-0.15, 0.06), (0.08, -0.14), (-0.10, -0.13), (0.26, -0.04)].into_iter().enumerate() {
                super::beings::candle(&mut s, v(x, 0.0, z), 0.07 + hash3(i as i32, 1, 142) * 0.13, i % 3 != 2);
            }
            s.rag(&[v(-0.34, 0.03, 0.22), v(0.36, 0.03, 0.24)], v(0.0, -0.01, 0.22), 0.3, LINEN.dim(0.6));
        }
        // A stool, a small shoe.
        _ => {
            let mut c = Clay::new(0.01, 0.003);
            c.slab(v(0.0, 0.40, 0.0), v(0.19, 0.022, 0.15), 0.015, Quat::from_rotation_z(0.08), PLANK);
            c.egg(v(0.42, 0.05, 0.1), v(0.045, 0.04, 0.095), Quat::from_rotation_y(0.7), Stain(0x3a_18_16, 0.4)).ball(v(0.445, 0.09, 0.125), v(0.03, 0.05, 0.035), Stain(0x3a_18_16, 0.4));
            c.fire(0.015, &mut s);
            for (x, z) in [(-0.14f32, -0.1f32), (0.14, -0.1), (0.0, 0.11)] {
                s.tube(&[(v(x * 0.7, 0.40, z * 0.7), 0.020), (v(x * 1.3, 0.0, z * 1.3), 0.016)], 5, PLANK);
            }
        }
    }
    s
}

/// A line across a lane, with what was hung out on it and never taken in.
pub fn washing(a: Vec3, b: Vec3, n: i32) -> Shape {
    let mut s = Shape::default();
    let at = |t: f32| a.lerp(b, t) - Vec3::Y * 0.55 * 4.0 * t * (1.0 - t);
    let path: Vec<_> = (0..=14).map(|i| (at(i as f32 / 14.0), 0.012)).collect();
    s.tube(&path, 4, ROPE);
    let long = a.distance(b);
    let mut t = 0.12;
    let mut i = 0;
    while t < 0.85 {
        let h = |k: i32| hash3(n, i * 5 + k, 150);
        let w = (0.35 + h(0) * 0.8) / long;
        if h(1) < 0.8 {
            let ink = [LINEN, LINEN.dim(0.7), Stain(0x3c_22_20, 0.6), Stain(0x26_2c_34, 0.55)][(h(2) * 4.0) as usize % 4];
            s.rag(&[at(t), at(t + w / 2.0), at(t + w)], Vec3::NEG_Y * (0.5 + h(3) * 0.75), 0.45, ink);
        }
        t += w + 0.05 + h(4) * 0.12;
        i += 1;
    }
    s
}

/// The well, as it stands now: a mouth of worn stone, and a frame over it that has gone.
pub fn well() -> Shape {
    let mut s = Shape::default();
    let stone = Stain(0x45_44_46, 0.55);
    let mut c = Clay::new(0.018, 0.010);
    for row in 0..4 {
        for i in 0..13 {
            let a = (i as f32 + row as f32 * 0.5) / 13.0 * TAU;
            let k = |n: i32| hash3(i, row * 9 + n, 160);
            if row == 3 && (i == 4 || i == 5 || i == 9) {
                continue;
            }
            let r = 1.18 - row as f32 * 0.02 + (k(0) - 0.5) * 0.06;
            c.slab(v(a.cos() * r, 0.12 + row as f32 * 0.235, a.sin() * r), v(0.17, 0.105, 0.255 + k(1) * 0.03), 0.045, Quat::from_rotation_y(-a) * Quat::from_rotation_z((k(2) - 0.5) * 0.16), stone.dim(0.72 + k(3) * 0.5));
        }
    }
    c.fire(0.045, &mut s);
    // It goes down.
    s.tube(&[(v(0.0, -0.6, 0.0), 1.02), (v(0.0, 0.52, 0.0), 1.02)], 14, Stain(0x02_02_03, 0.0));
    for (x, lean) in [(-1.32f32, 0.10f32), (1.32, -0.04)] {
        s.tube(&[(v(x, -0.1, 0.0), 0.115), (v(x + lean * 0.6, 1.3, 0.02), 0.10), (v(x + lean, 2.55, -0.03), 0.095)], 7, PLANK);
        s.tube(&[(v(x + lean * 0.7, 1.75, 0.0), 0.05), (v(x + lean - x.signum() * 0.62, 2.52, 0.0), 0.045)], 5, PLANK.dim(0.8));
    }
    s.tube(&[(v(-1.45, 2.56, -0.02), 0.10), (v(0.0, 2.48, 0.03), 0.095), (v(1.5, 2.58, -0.02), 0.09)], 7, PLANK.dim(0.9));
    s.tube(&[(v(-1.30, 1.55, 0.0), 0.12), (v(1.36, 1.52, 0.0), 0.12)], 9, PLANK);
    s.bow(v(1.36, 1.52, 0.0), v(1.62, 1.52, 0.0), v(1.62, 1.22, 0.0), 0.022, 0.022, RUST);
    s.tube(&[(v(1.62, 1.22, 0.0), 0.022), (v(1.86, 1.22, 0.0), 0.025)], 5, RUST);
    for i in 0..9 {
        let x = -0.32 + i as f32 * 0.075;
        let turn: Vec<_> = (0..=8).map(|k| { let a = k as f32 / 8.0 * TAU; (v(x, 1.53 + a.sin() * 0.135, a.cos() * 0.135), 0.018) }).collect();
        s.tube(&turn, 4, ROPE);
    }
    s.tube(&[(v(0.05, 1.53, -0.14), 0.020), (v(0.07, 0.6, -0.12), 0.018), (v(0.03, -0.5, -0.05), 0.018)], 5, ROPE);
    // Bells that were hung on it for luck, and a rag for each who has not woken.
    for (i, x) in [-0.95f32, -0.55, 0.62, 1.0].into_iter().enumerate() {
        let long = 0.24 + hash3(i as i32, 3, 161) * 0.26;
        s.tube(&[(v(x, 2.46, 0.0), 0.006), (v(x, 2.46 - long, 0.0), 0.006)], 3, ROPE);
        if i % 2 == 0 {
            s.join(&super::beings::bell(0.10, BRONZE), Transform::from_xyz(x, 2.46 - long, 0.0));
        } else {
            s.rag(&[v(x - 0.05, 2.46 - long, 0.0), v(x + 0.05, 2.46 - long, 0.0)], v(0.0, -0.34, 0.0), 0.5, LINEN.dim(0.7));
        }
    }
    for (x, z, tall) in [(1.55f32, 0.75f32, 0.14f32), (1.68, 0.66, 0.09), (-1.5, -0.72, 0.12), (1.45, 0.92, 0.06)] {
        super::beings::candle(&mut s, v(x, 0.0, z), tall, true);
    }
    s
}

pub fn stall() -> Shape {
    let mut s = Shape::default();
    let mut c = Clay::new(0.004, 0.005);
    for i in 0..5 {
        c.slab(v(0.0, 0.86 + hash3(i, 1, 170) * 0.02, -0.32 + i as f32 * 0.16), v(1.12, 0.022, 0.073), 0.006, Quat::from_rotation_z((hash3(i, 2, 170) - 0.5) * 0.03), PLANK.dim(0.7 + hash3(i, 3, 170) * 0.5));
    }
    for i in 0..5 {
        c.slab(v(-0.9 + i as f32 * 0.45, 0.45, 0.36), v(0.19, 0.38, 0.016), 0.006, Quat::from_rotation_z((hash3(i, 4, 170) - 0.5) * 0.06), PLANK.dim(0.6 + hash3(i, 5, 170) * 0.4));
    }
    c.fire(0.032, &mut s);
    for (x, z, tall) in [(-1.12f32, 0.42f32, 2.1f32), (1.12, 0.42, 1.95), (-1.12, -0.42, 2.35), (1.12, -0.42, 2.38)] {
        s.tube(&[(v(x, -0.05, z), 0.045), (v(x * 1.02, tall, z), 0.036)], 6, PLANK);
    }
    // An awning that has been out too long.
    let edge: Vec<_> = (0..=6).map(|i| { let t = i as f32 / 6.0; v(-1.2 + 2.4 * t, 2.38 - 0.16 * (t * PI).sin(), -0.45) }).collect();
    s.rag(&edge, v(0.0, -0.42, 1.10), 0.16, Stain(0x44_1e_1c, 0.62));
    let front: Vec<_> = (0..=6).map(|i| { let t = i as f32 / 6.0; v(-1.2 + 2.4 * t, 1.98 - 0.14 * (t * PI).sin(), 0.62) }).collect();
    s.rag(&front, v(0.0, -0.34, 0.02), 0.6, Stain(0x44_1e_1c, 0.66));
    let mut c = Clay::new(0.02, 0.005);
    for i in 0..9 {
        let (x, z) = (-0.85 + hash3(i, 6, 170) * 1.7, -0.2 + hash3(i, 7, 170) * 0.4);
        match i % 3 {
            0 => { c.lathe(v(x, 0.88, z), &[(0.0, 0.05), (0.07, 0.085), (0.13, 0.075), (0.18, 0.035), (0.21, 0.045)], 1.0, Stain(0x46_3a_30, 0.5)); }
            1 => { c.egg(v(x, 0.94, z), v(0.13, 0.06, 0.07), Quat::from_rotation_y(hash3(i, 8, 170) * 3.0), Stain(0x50_3a_22, 0.45)); }
            _ => { c.ball(v(x, 0.93, z), Vec3::splat(0.05), Stain(0x48_24_1c, 0.5)); }
        }
    }
    c.fire(0.018, &mut s);
    s.tube(&[(v(0.9, 2.05, 0.44), 0.006), (v(0.9, 1.78, 0.44), 0.006)], 3, ROPE);
    super::beings::candle(&mut s, v(-0.98, 0.88, 0.2), 0.13, true);
    s
}

/// Names, pinned up. Most of them are the same few.
pub fn board() -> Shape {
    let mut s = Shape::default();
    let mut c = Clay::new(0.004, 0.005);
    for i in 0..6 {
        c.slab(v(0.0, 0.92 + i as f32 * 0.165, 0.0), v(0.86 + hash3(i, 1, 180) * 0.05, 0.076, 0.022), 0.006, Quat::from_rotation_z((hash3(i, 2, 180) - 0.5) * 0.04), PLANK.dim(0.6 + hash3(i, 3, 180) * 0.5));
    }
    c.slab(v(0.0, 1.98, 0.02), v(1.08, 0.026, 0.19), 0.01, Quat::from_rotation_x(0.35) * Quat::from_rotation_z(0.03), PLANK.dim(0.7));
    c.fire(0.028, &mut s);
    for x in [-0.88f32, 0.88] {
        s.tube(&[(v(x, -0.1, -0.03), 0.065), (v(x * 1.03, 2.0, -0.03), 0.055)], 6, PLANK);
    }
    for i in 0..11 {
        let (x, y) = (-0.72 + (i % 4) as f32 * 0.42 + hash3(i, 4, 180) * 0.16, 1.80 - (i / 4) as f32 * 0.30 - hash3(i, 5, 180) * 0.07);
        let w = 0.075 + hash3(i, 6, 180) * 0.05;
        let tip = (hash3(i, 7, 180) - 0.5) * 0.05;
        for z in [0.034f32, -0.034] {
            s.rag(&[v(x - w, y - tip, z), v(x + w, y + tip, z)], v(tip, -0.20 - hash3(i, 8, 180) * 0.08, 0.0), 0.35, Stain(0x7c_70_58, 0.42));
        }
        s.tube(&[(v(x, y - 0.012, 0.03), 0.009), (v(x, y - 0.012, 0.055), 0.006)], 4, RUST);
    }
    s
}

/// Where a line can be strung: across a lane between two houses.
pub fn lines() -> Vec<(Vec3, Vec3)> {
    let mut all = Vec::new();
    for (i, a) in town::HOUSES.iter().enumerate() {
        for b in &town::HOUSES[i + 1..] {
            let mid = |lo: i32, w: i32, lo2: i32, w2: i32| (lo.max(lo2) < (lo + w).min(lo2 + w2)).then(|| (lo.max(lo2) + (lo + w).min(lo2 + w2)) as f32 / 2.0 * CELL);
            let up = 2.65 * a.4.min(b.4) as f32 + 0.35;
            if let Some(y) = mid(a.1, a.3, b.1, b.3) {
                let (l, r) = if a.0 < b.0 { (a, b) } else { (b, a) };
                let gap = r.0 - (l.0 + l.2);
                if (1..=3).contains(&gap) {
                    all.push((v((l.0 + l.2) as f32 * CELL, up, y), v(r.0 as f32 * CELL, up + 0.2, y + 0.8)));
                }
            }
            if let Some(x) = mid(a.0, a.2, b.0, b.2) {
                let (t, l) = if a.1 < b.1 { (a, b) } else { (b, a) };
                let gap = l.1 - (t.1 + t.3);
                if (1..=3).contains(&gap) {
                    all.push((v(x, up, (t.1 + t.3) as f32 * CELL), v(x + 0.7, up + 0.2, l.1 as f32 * CELL)));
                }
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_in_the_town_can_be_made() {
        let all = [well(), stall(), board()].into_iter().chain((0..6).flat_map(|n| (0..3).map(move |far| tree(n, far)))).chain((0..JUNK).map(junk)).chain(lines().into_iter().map(|(a, b)| washing(a, b, 1)));
        for (i, s) in all.enumerate() {
            assert!((100..60_000).contains(&s.many()), "{i}: {}", s.many());
        }
    }
}
