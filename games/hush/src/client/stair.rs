//! The stair: a flight that goes down through the floor, and the one that comes down into the
//! next. Both stand in one cell, facing whoever walks up to them.

use super::{
    beings::{DRIED, candle},
    steel::{BONE, IRON, VOID},
};
use bevy::prelude::*;
use oz_core::{model::Paint, noise::hash3};
use oz_engine::sculpt::{Clay, Shape, Stain, v};

const STEPS: usize = 10;
const RISE: f32 = 0.30;
const RUN: f32 = 0.285;
/// Where the first step begins, from the middle of the cell.
const FRONT: f32 = -1.38;
/// Half as wide as the steps are, and as the cell.
const HALF: f32 = 1.05;
const EDGE: f32 = 1.5;
/// The middle of what is to either side of the steps.
const SIDE: f32 = (HALF + EDGE) * 0.5;
/// Metres between the points clay is measured at: the steps are large, and seen for a moment.
const GRAIN: f32 = 0.062;

/// What one is built of.
#[derive(Clone, Copy)]
pub struct Stone {
    pub steps: Stain,
    pub walls: Stain,
}

impl Stone {
    /// Old, wet, and gone over by a great many feet, whatever it was cut from.
    pub fn of(steps: Paint, walls: Paint) -> Self {
        const AGE: u32 = 0x3a_39_3c;
        let aged = |p: Paint| {
            let part = |shift: u32| (((p.hex() >> shift) & 0xff) * 2 + ((AGE >> shift) & 0xff) * 3) / 5;
            Stain(part(16) << 16 | part(8) << 8 | part(0), 0.52)
        };
        Self { steps: aged(steps).dim(0.62), walls: aged(walls).dim(0.50) }
    }
}

/// One step: hollow in the middle, where the feet go, and chipped along its lip.
fn step(s: &mut Shape, stone: Stone, i: usize, top: f32, deep: f32) {
    let h = |k: i32| hash3(i as i32, k, 401);
    let z = FRONT + (i as f32 + 0.5) * RUN;
    let mut c = Clay::new(0.020, 0.012);
    let turn = Quat::from_euler(EulerRot::XYZ, 0.0, (h(1) - 0.5) * 0.03, (h(2) - 0.5) * 0.02);
    c.slab(v((h(3) - 0.5) * 0.03, top - deep * 0.5, z), v(HALF, deep * 0.5, RUN * 0.5 + 0.02), 0.025, turn, stone.steps.dim(0.80 + h(4) * 0.42));
    c.egg(v((h(5) - 0.5) * 0.30, top + 0.085, z - 0.03), v(0.55 + h(6) * 0.2, 0.125, 0.26), Quat::IDENTITY, stone.steps.dim(1.25)).cut();
    if h(7) > 0.45 {
        c.ball(v((h(8) - 0.5) * 1.8, top, z - RUN * 0.5), v(0.13, 0.07, 0.07), stone.steps.dim(0.6)).cut();
    }
    c.fire(GRAIN, s);
}

/// Courses of stones, none of them quite square to the next.
fn wall(s: &mut Shape, stone: Stain, from: Vec3, to: Vec3, seed: i32) {
    let mut c = Clay::new(0.018, 0.012);
    let (size, mid) = ((to - from).abs(), (from + to) * 0.5);
    let along = if size.x > size.z { Vec3::X } else { Vec3::Z };
    let long = size.dot(along);
    let rows = (size.y / 0.36).round().max(1.0) as i32;
    let many = (long / 0.62).round().max(1.0) as i32;
    let thick = size - along * long - Vec3::Y * size.y;
    for row in 0..rows {
        for i in 0..many {
            let h = |k: i32| hash3(i * 7 + seed, row * 9 + k, 402);
            let part = long / many as f32;
            let off = (i as f32 + 0.5 + if row % 2 == 0 { 0.12 } else { -0.12 }) * part - long * 0.5;
            let at = mid + along * off + Vec3::Y * ((row as f32 + 0.5) / rows as f32 - 0.5) * size.y + thick.normalize_or_zero() * (h(0) - 0.5) * 0.04;
            let half = along * (part * 0.5 + 0.03) + Vec3::Y * (size.y / rows as f32 * 0.5 + 0.004) + thick * 0.5;
            c.slab(at, half, 0.030, Quat::from_rotation_y((h(1) - 0.5) * 0.03), stone.dim(0.72 + h(2) * 0.55));
        }
    }
    c.fire(GRAIN, s);
}

/// A squat post with candles run together on the top of it, and something that was left there.
fn post(s: &mut Shape, stone: Stone, at: Vec3, tall: f32, seed: i32) {
    let mut c = Clay::new(0.020, 0.010);
    c.slab(at + v(0.0, tall * 0.5, 0.0), v(0.17, tall * 0.5, 0.17), 0.03, Quat::from_rotation_y(0.03), stone.walls.dim(1.15)).slab(at + v(0.0, 0.09, 0.0), v(0.21, 0.09, 0.21), 0.03, Quat::IDENTITY, stone.walls.dim(0.9)).slab(at + v(0.0, tall + 0.03, 0.0), v(0.21, 0.05, 0.21), 0.02, Quat::from_rotation_y(-0.04), stone.walls.dim(1.3));
    c.fire(0.05, s);
    for i in 0..4 {
        let h = |k: i32| hash3(seed + i, k, 403);
        candle(s, at + v((h(0) - 0.5) * 0.26, tall + 0.075, (h(1) - 0.5) * 0.26), 0.05 + h(2) * 0.13, i < 2);
    }
}

fn skull(s: &mut Shape, at: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    let p = |x: f32, y: f32, z: f32| at + turn * v(x, y, z);
    let mut c = Clay::new(0.012, 0.003);
    c.egg(p(0.0, 0.085, 0.02), v(0.072, 0.078, 0.092), turn, BONE.dim(0.7)).slab(p(0.0, 0.030, -0.045), v(0.040, 0.030, 0.034), 0.012, turn, BONE.dim(0.6));
    for x in [-0.029f32, 0.029] {
        c.ball(p(x, 0.072, -0.070), v(0.019, 0.021, 0.028), VOID).cut();
    }
    c.ball(p(0.0, 0.045, -0.082), v(0.009, 0.014, 0.018), VOID).cut();
    c.fire(0.014, s);
}

/// Down through the floor, into a dark that has a little light at the bottom of it.
pub fn down(stone: Stone) -> Shape {
    let mut s = Shape::default();
    let deep = STEPS as f32 * RISE + 0.5;
    for i in 0..STEPS {
        step(&mut s, stone, i, -(i as f32) * RISE - 0.03, 0.42);
    }
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        wall(&mut s, stone.walls, v(m * (HALF + 0.02), -deep, -EDGE), v(m * EDGE, 0.02, EDGE), i as i32 * 50);
        // The kerb, and what has been dripped on it.
        wall(&mut s, stone.walls.dim(1.35), v(m * (HALF - 0.02), 0.0, -EDGE + 0.05), v(m * EDGE, 0.26, EDGE), i as i32 * 50 + 20);
        for k in 0..3 {
            let h = |n: i32| hash3(k, n + i as i32 * 5, 404);
            candle(&mut s, v(m * SIDE + (h(0) - 0.5) * 0.2, 0.27, -1.1 + k as f32 * 0.85 + h(1) * 0.3), 0.04 + h(2) * 0.12, h(3) > 0.35);
        }
    }
    // The far wall stops at the head of the way on.
    wall(&mut s, stone.walls.dim(0.8), v(-EDGE, -1.35, EDGE - 0.24), v(EDGE, 0.26, EDGE), 90);
    let mut dark = Clay::new(0.01, 0.0);
    dark.slab(v(0.0, -2.5, EDGE - 0.02), v(HALF + 0.1, 1.3, 0.03), 0.01, Quat::IDENTITY, VOID);
    dark.fire(0.12, &mut s);
    // An arch over it: two leaning stones, and one that keeps them apart.
    let mut c = Clay::new(0.030, 0.014);
    let z = EDGE - 0.16;
    for m in [-1.0f32, 1.0] {
        for i in 0..4 {
            let y = 0.26 + (i as f32 + 0.5) * 0.44;
            c.slab(v(m * (SIDE + 0.02 - i as f32 * 0.012), y, z), v(0.215 - i as f32 * 0.008, 0.228, 0.18), 0.03, Quat::from_rotation_z((hash3(i, m as i32, 405) - 0.5) * 0.05), stone.walls.dim(0.85 + hash3(i, m as i32, 406) * 0.5));
        }
        c.slab(v(m * 0.80, 2.17, z), v(0.36, 0.17, 0.19), 0.03, Quat::from_rotation_z(-m * 0.42), stone.walls.dim(1.1));
    }
    c.slab(v(0.0, 2.36, z), v(0.30, 0.19, 0.22), 0.03, Quat::from_rotation_z(0.03), stone.walls.dim(1.35));
    c.fire(0.05, &mut s);
    skull(&mut s, v(0.0, 2.53, z), 0.12);
    // A lamp somebody keeps lit, on its chain.
    let hook = v(0.03, 2.18, z - 0.06);
    s.chain(hook, hook - Vec3::Y * 0.42, 0.0, IRON);
    let lamp = hook - Vec3::Y * 0.60;
    for y in [0.15f32, -0.13] {
        s.tube(&[(lamp + Vec3::Y * y, 0.10), (lamp + Vec3::Y * (y + 0.025), 0.075)], 6, IRON);
    }
    for k in 0..6 {
        let a = k as f32 * std::f32::consts::FRAC_PI_3;
        let p = v(a.cos() * 0.085, 0.0, a.sin() * 0.085);
        s.tube(&[(lamp + p - Vec3::Y * 0.12, 0.008), (lamp + p + Vec3::Y * 0.15, 0.008)], 4, IRON);
    }
    s.flame(lamp - Vec3::Y * 0.09, 0.17);
    // And what hangs from the arch, for those who went down it.
    for (x, long) in [(-0.62f32, 0.62f32), (-0.44, 0.40), (0.52, 0.52), (0.72, 0.34)] {
        s.rag(&[v(x - 0.05, 2.08, z - 0.12), v(x + 0.05, 2.08, z - 0.12)], v(0.0, -long, 0.0), 0.6, DRIED);
    }
    s
}

/// Up, out of the light: the way one came.
pub fn up(stone: Stone) -> Shape {
    let mut s = Shape::default();
    for i in 0..STEPS {
        let top = (i + 1) as f32 * RISE;
        step(&mut s, stone, i, top, top.min(0.62));
    }
    for (i, m) in [-1.0f32, 1.0].into_iter().enumerate() {
        // Its sides go up with it, in three.
        for k in 0..5usize {
            let (z0, z1) = (FRONT + (k * 2) as f32 * RUN, FRONT + (k * 2 + 2) as f32 * RUN);
            let high = (k * 2 + 2) as f32 * RISE + 0.12;
            wall(&mut s, stone.walls.dim(1.1), v(m * HALF, 0.0, z0), v(m * EDGE, high, z1 + if k == 4 { EDGE - z1 } else { 0.0 }), i as i32 * 50 + k as i32 * 11);
            let mut c = Clay::new(0.02, 0.01);
            c.slab(v(m * SIDE, high + 0.04, (z0 + z1) * 0.5), v(0.26, 0.055, RUN + 0.02), 0.02, Quat::from_rotation_z((hash3(k as i32, i as i32, 407) - 0.5) * 0.05), stone.walls.dim(1.4));
            c.fire(0.05, &mut s);
            if k < 4 {
                let h = |n: i32| hash3(k as i32, n + i as i32 * 5, 408);
                candle(&mut s, v(m * SIDE + (h(0) - 0.5) * 0.24, high + 0.095, z0 + 0.2 + h(1) * 0.2), 0.05 + h(2) * 0.12, h(3) > 0.3);
            }
        }
        post(&mut s, stone, v(m * SIDE, 0.0, FRONT - 0.05), 0.72, i as i32 * 30);
    }
    skull(&mut s, v(-SIDE + 0.24, 0.0, FRONT - 0.36), 0.7);
    // The door at the top: black, but for the edges of it.
    let top = STEPS as f32 * RISE;
    let mut dark = Clay::new(0.01, 0.0);
    dark.slab(v(0.0, top + 1.1, EDGE - 0.06), v(HALF, 1.1, 0.03), 0.01, Quat::IDENTITY, VOID);
    dark.fire(0.12, &mut s);
    let mut c = Clay::new(0.03, 0.014);
    for m in [-1.0f32, 1.0] {
        for i in 0..5 {
            c.slab(v(m * (HALF + 0.18), top + (i as f32 + 0.5) * 0.46, EDGE - 0.20), v(0.22, 0.24, 0.20), 0.03, Quat::from_rotation_z((hash3(i, m as i32, 409) - 0.5) * 0.05), stone.walls.dim(0.9 + hash3(i, m as i32, 410) * 0.5));
        }
    }
    c.slab(v(0.0, top + 2.42, EDGE - 0.20), v(1.52, 0.17, 0.23), 0.03, Quat::from_rotation_z(0.012), stone.walls.dim(1.25));
    c.fire(0.06, &mut s);
    let mut back = Clay::new(0.02, 0.01);
    back.slab(v(0.0, top * 0.5, EDGE - 0.05), v(EDGE, top * 0.5, 0.05), 0.02, Quat::IDENTITY, stone.walls.dim(0.8));
    back.fire(0.10, &mut s);
    s
}

