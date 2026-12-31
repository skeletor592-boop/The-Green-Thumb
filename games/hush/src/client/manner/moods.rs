//! What goes through one of them and shows: that it has noticed you, that it is on its knees to
//! a bell, that it has won.

use super::Gait;
use bevy::math::Vec3;
use oz_core::{body::Body, noise::smooth};
use oz_engine::skeleton::{ARM, CHEST, HEAD, HIPS, JAW, LEG, NECK, Pose, TAIL, TAIL2, WAIST};

/// Seconds noticing takes.
const NOTICES: f32 = 0.70;
/// How near it comes to be pleased with itself.
pub const GLOATS_WITHIN: f32 = 9.0;
/// Nothing reels for as long as this: it is kneeling.
pub const KNEELS_FROM: f32 = 3.6;

/// `t` seconds after it noticed: all of it says so, and then it comes.
pub fn notices(p: &mut Pose, body: Body, how: Gait, t: f32, now: f32) {
    if t >= NOTICES {
        return;
    }
    let k = smooth(t / 0.10) * (1.0 - smooth((t - NOTICES * 0.55) / (NOTICES * 0.45)));
    let shiver = (now * 43.0).sin() * 0.05 * k;
    let mut q = p.clone();
    match body {
        Body::Man | Body::Robe | Body::Hole | Body::Child => match how {
            Gait::Stride => {
                // Weight back, weapon out to one side: there you are.
                q.arm(1, 0.55, 0.0, 1.15, 0.45, -0.3);
                q.arm(0, 0.80, 0.0, -0.65, 1.00, 0.2);
                q.set(CHEST, 0.26, 0.20, shiver);
                q.set(WAIST, 0.10, 0.0, 0.0);
            }
            Gait::Shamble => {
                // The head comes up first, and the rest is lifted after it.
                q.set(CHEST, 0.22, 0.0, shiver);
                q.set(NECK, 0.35, 0.0, 0.0);
                q.set(HEAD, 0.45, shiver * 2.0, 0.35);
                q.arm(0, 0.65, 0.0, -0.75, 0.55, -0.4);
                q.arm(1, 0.60, 0.0, 0.70, 0.60, -0.4);
            }
            Gait::Creep => {
                // Up out of its crouch, far higher than it looked.
                q.set(HIPS, 0.05, 0.0, 0.0);
                q.set(WAIST, 0.22, 0.0, 0.0);
                q.set(CHEST, 0.40, 0.0, shiver);
                q.set(NECK, -0.10, 0.0, 0.0);
                q.set(HEAD, 0.10, 0.0, -0.45);
                q.arm(0, 0.90, 0.0, -1.10, 1.10, -0.7);
                q.arm(1, 0.90, 0.0, 1.10, 1.10, -0.7);
            }
            Gait::Glide => {
                q.shift.y += 0.16 * k;
                q.arm(0, 0.25, 0.0, -0.95, 0.30, -0.4);
                q.arm(1, 0.25, 0.0, 0.95, 0.30, -0.4);
                q.set(HEAD, -0.22, 0.0, 0.0);
            }
            Gait::Jerk => {
                // Everything in it at once.
                let r = |hz: f32| (now * hz).sin();
                q.set(CHEST, r(61.0) * 0.22, r(47.0) * 0.35, r(53.0) * 0.25);
                q.set(HEAD, r(71.0) * 0.45, r(59.0) * 0.55, r(67.0) * 0.55);
                q.arm(0, 0.6 + r(49.0) * 0.4, 0.0, -0.5, 0.9 + r(57.0) * 0.5, 0.6);
                q.arm(1, 0.6 + r(63.0) * 0.4, 0.0, 0.5, 0.9 + r(51.0) * 0.5, 0.6);
            }
        },
        Body::Beast | Body::Stag => howl(&mut q, shiver),
        Body::Crab => {
            for (a, m) in [(ARM[0], -1.0f32), (ARM[1], 1.0)] {
                q.turn[a] += Vec3::new(0.85, -0.5 * m, 0.0);
                q.turn[a + 1] += Vec3::new(0.35, 0.0, 0.0);
            }
            q.add(HIPS, 0.22, 0.0, shiver);
        }
        Body::Moth | Body::Wisp => {
            q.add(HIPS, 0.45, 0.0, shiver);
            q.add(TAIL, 0.5, 0.0, 0.0);
            q.shift.y += 0.18 * k;
        }
        Body::Chest => {}
    }
    q.turn[JAW].x -= 0.55;
    p.blend(&q, k);
    p.fast = p.fast.max(24.0);
}

fn howl(q: &mut Pose, shiver: f32) {
    q.set(NECK, 0.62, 0.0, shiver);
    q.set(HEAD, 0.55, 0.0, shiver);
    q.set(CHEST, 0.14, 0.0, 0.0);
    q.set(TAIL, 0.35, 0.0, 0.0);
    q.set(TAIL2, 0.35, 0.0, 0.0);
    for l in LEG {
        q.add(l, 0.18, 0.0, 0.0);
    }
}

/// Nobody is getting up. It takes its time over that.
pub fn gloats(p: &mut Pose, body: Body, creeps: bool, id: u32, now: f32) {
    let beat = |hz: f32| (now * hz).sin();
    let k = 0.85;
    let mut q = p.clone();
    match body {
        Body::Man | Body::Robe | Body::Hole | Body::Child if creeps => {
            // Both fists on the floor, one and then the other.
            let b = beat(9.0);
            q.arm(0, 1.25 + b.max(0.0) * 1.1, 0.0, -0.15, 0.35 + b.max(0.0) * 0.8, 0.2);
            q.arm(1, 1.25 + (-b).max(0.0) * 1.1, 0.0, 0.15, 0.35 + (-b).max(0.0) * 0.8, 0.2);
            q.add(CHEST, 0.0, b * 0.12, 0.0);
        }
        Body::Man | Body::Robe | Body::Hole | Body::Child => match id % 4 {
            0 => {
                // What it did it with, up where the others can see.
                let b = beat(5.0).max(0.0);
                q.arm(1, 2.45 + b * 0.35, 0.0, 0.15, 0.80 * (1.0 - b), -0.2);
                q.set(CHEST, 0.24, 0.0, 0.0);
                q.set(HEAD, 0.35, 0.0, 0.0);
            }
            1 => {
                // It laughs, or something like it.
                let b = beat(13.0);
                q.set(WAIST, 0.12, 0.0, 0.0);
                q.set(CHEST, 0.18 + b * 0.05, 0.0, 0.0);
                q.set(HEAD, 0.30 + b * 0.09, 0.0, 0.2);
                q.arm(0, 0.70, 0.60, 0.0, 1.70, 0.3);
                q.set(JAW, -0.45 - b * 0.12, 0.0, 0.0);
            }
            2 => {
                // It bends down to look.
                q.set(WAIST, -0.55, 0.0, 0.0);
                q.set(CHEST, -0.35, 0.0, 0.0);
                q.set(NECK, 0.10, 0.0, 0.25);
                q.set(HEAD, 0.05, beat(0.9) * 0.3, 0.45);
                q.plant = true;
            }
            _ => {
                // Arms out and face up, as if it were raining.
                q.arm(0, 0.60, 0.0, -1.25, 0.25, -0.8);
                q.arm(1, 0.60, 0.0, 1.25, 0.25, -0.8);
                q.set(CHEST, 0.32, beat(0.8) * 0.15, 0.0);
                q.set(HEAD, 0.55, 0.0, beat(0.6) * 0.2);
            }
        },
        Body::Beast | Body::Stag => howl(&mut q, beat(17.0) * 0.03),
        _ => return,
    }
    p.blend(&q, k);
}
