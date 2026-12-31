//! How a friend stands and what they do with their hands when they are not fighting: each kind
//! of weapon is carried its own way, and everything that can be said has a gesture to it.

use crate::data::{arms::Weapon, words::Sign};
use oz_core::noise::smooth;
use oz_engine::skeleton::{CHEST, HEAD, HIPS, NECK, Pose, WAIST};
use std::f32::consts::PI;

/// Seconds a gesture takes, and how long it takes to begin it and to let it go.
pub const SIGN: f32 = 1.9;
const INTO: f32 = 0.16;
const OUT_OF: f32 = 0.40;

/// How they hold what they have, standing or walking (`run` is 0) or running (1).
pub fn carry(p: &mut Pose, weapon: Weapon, free: bool, ready: bool, breath: f32, run: f32) {
    let walk = 1.0 - run;
    let still = p.clone();
    match weapon {
        // On the shoulder, until there is something to take it off for.
        Weapon::Greatblade | Weapon::Maul | Weapon::Scythe | Weapon::Halberd if !ready => {
            p.arm(1, 0.62 + breath * 0.02, 0.10, 0.20, 2.10, -0.55);
            if free {
                p.arm(0, 0.70, -0.35, 0.05, 1.55, 0.0);
            }
            p.add(CHEST, 0.05, -0.10, -0.03);
        }
        Weapon::Greatblade | Weapon::Maul | Weapon::Scythe | Weapon::Halberd => {
            // Low across the front, both hands on it, the weight on the back foot.
            p.arm(1, 0.55 + breath * 0.03, 0.15, 0.10, 1.05, -0.15);
            p.arm(0, 0.85 + breath * 0.03, -0.45, 0.12, 1.00, 0.0);
            p.add(HIPS, 0.0, -0.30, 0.0);
            p.add(CHEST, -0.08, -0.12, 0.0);
        }
        Weapon::Spear | Weapon::Staff => {
            // Walked with, like a stick; or levelled, both hands along it.
            if ready {
                p.arm(1, 0.28 + breath * 0.02, 0.0, 0.22, 1.45, -0.10);
                p.arm(0, 1.00 + breath * 0.02, -0.30, 0.10, 0.80, 0.0);
                p.add(HIPS, 0.0, -0.40, 0.0);
            } else {
                p.arm(1, 0.72, 0.0, 0.26, 1.20, -0.85);
            }
        }
        Weapon::Bow | Weapon::Crossbow => {
            p.arm(0, 0.50 + if ready { 0.40 } else { 0.0 }, 0.0, 0.05, 0.75, 0.0);
            p.arm(1, 0.45 + if ready { 0.45 } else { 0.0 }, 0.25, 0.10, 1.35, 0.0);
        }
        Weapon::Dagger | Weapon::Hooks => {
            // Low, on the toes, both hands in front.
            let low = if ready { 1.0 } else { 0.35 };
            p.add(WAIST, -0.16 * low, 0.0, 0.0);
            p.add(CHEST, -0.10 * low, -0.10, 0.0);
            p.add(HEAD, 0.20 * low, 0.0, 0.0);
            p.arm(1, 0.55 + breath * 0.04, 0.20, 0.10, 1.45, -0.30);
            if free {
                p.arm(0, 0.65 - breath * 0.04, -0.20, 0.0, 1.30, 0.2);
            }
        }
        Weapon::Rapier => {
            // Side on, the point out, the other hand behind.
            p.add(HIPS, 0.0, -0.45, 0.0);
            p.add(CHEST, 0.06, -0.25, 0.0);
            p.arm(1, 0.85 + breath * 0.03, 0.10, 0.12, 0.70, -0.25);
            if free {
                p.arm(0, -0.55, 0.0, -0.35, 1.50, 0.3);
            }
        }
        Weapon::Flail | Weapon::Handbell | Weapon::Lantern => {
            p.arm(1, 0.75 + breath * 0.04, 0.0, 0.18, 1.35, 0.25);
        }
        _ => {}
    }
    // At a run the arms are for running with.
    if walk < 1.0 {
        let own = p.clone();
        *p = still;
        p.blend(&own, walk.max(if weapon.facts().two_hands { 0.45 } else { 0.0 }));
    }
}

/// `t` seconds into saying it. Points `way` round from straight ahead, and `up`.
pub fn sign(p: &mut Pose, sign: Sign, t: f32, way: f32, up: f32) {
    let k = smooth(t / INTO) * (1.0 - smooth((t - SIGN + OUT_OF) / OUT_OF));
    if k <= 0.0 {
        return;
    }
    let mut q = p.clone();
    let beat = |hz: f32| (t * hz * PI * 2.0).sin();
    match sign {
        Sign::Point => {
            // The whole of them goes along with the arm; it jabs once.
            let jab = smooth(1.0 - (t - 0.30).abs() / 0.14) * 0.16;
            q.add(HIPS, 0.0, way * 0.25, 0.0);
            q.add(CHEST, -0.06 - jab * 0.4, way * 0.35 + 0.22, 0.0);
            q.arm(0, 1.50 + up + jab, 0.0, -way * 0.40, 0.06, 0.0);
            q.set(NECK, up * 0.4, way * 0.25, 0.0);
            q.set(HEAD, up * 0.4, way * 0.30, 0.0);
        }
        Sign::Wave => {
            let b = beat(2.6);
            q.arm(0, 2.75, 0.0, -0.25 + b * 0.32, 0.25, 0.0);
            q.arm(1, 2.75, 0.0, 0.25 - b * 0.32, 0.25, 0.0);
            q.add(CHEST, 0.12, 0.0, b * 0.08);
            q.add(HEAD, 0.15, 0.0, 0.0);
            q.shift.y += b.abs() * 0.05;
        }
        Sign::Halt => {
            q.arm(0, 1.45, 0.0, -0.05, 0.12, -1.25);
            q.add(CHEST, 0.08, 0.12, 0.0);
            q.add(HEAD, 0.04, beat(1.4) * 0.16, 0.0);
            q.leg(0, 0.25, 0.22, -0.08);
        }
        Sign::Beckon => {
            let b = beat(1.6) * 0.5 + 0.5;
            q.arm(0, 1.35 + b * 0.25, 0.0, -0.45 + b * 0.35, 0.35 + b * 1.35, 0.5);
            q.add(CHEST, 0.04, 0.20 - b * 0.18, 0.0);
            q.add(HEAD, 0.10 * b, 0.0, 0.10);
        }
        Sign::Onward => {
            let b = smooth(t / 0.45);
            q.arm(0, 2.60 - b * 1.05, 0.0, -0.10, 1.25 * (1.0 - b) + 0.05, 0.0);
            q.add(WAIST, 0.14 - b * 0.28, -0.20 + b * 0.35, 0.0);
            q.add(CHEST, 0.10 - b * 0.18, -0.20 + b * 0.35, 0.0);
            q.leg(0, 0.45 * b, 0.35 * b, -0.05);
        }
        Sign::Hold => {
            let b = beat(0.8);
            q.arm(0, 0.95 + b * 0.04, 0.25, -0.15, 0.80, 0.9);
            q.add(CHEST, -0.08, 0.06, 0.0);
            q.add(HEAD, -0.06, 0.0, 0.14);
        }
        Sign::Bow => {
            q.set(WAIST, -0.62, 0.0, 0.0);
            q.set(CHEST, -0.38, 0.10, 0.0);
            q.set(NECK, -0.15, 0.0, 0.0);
            q.set(HEAD, -0.20, 0.0, 0.0);
            q.arm(0, 0.55, 0.55, 0.20, 1.75, 0.2);
            q.arm(1, 0.10, 0.0, 0.75, 0.20, -0.2);
            q.leg(0, 0.35, 0.10, -0.04);
            q.leg(1, -0.20, 0.35, 0.10);
            q.plant = true;
        }
        Sign::Cheer => {
            let b = beat(1.7).max(0.0);
            q.arm(1, 2.55 + b * 0.35, 0.0, 0.10, 0.75 * (1.0 - b), -0.2);
            q.arm(0, 0.55 + b * 0.35, 0.0, -0.45, 1.65, 0.3);
            q.add(CHEST, 0.12 + b * 0.10, 0.0, 0.0);
            q.add(HEAD, 0.22, 0.0, 0.0);
            q.shift.y += b * 0.07;
        }
        Sign::Kneel => {
            q.leg(0, 1.45, 1.55, -0.10);
            q.leg(1, -0.10, 1.75, 0.12);
            q.set(WAIST, -0.22, 0.0, 0.0);
            q.set(CHEST, -0.28, 0.08, 0.0);
            q.set(NECK, -0.28, 0.0, 0.0);
            q.set(HEAD, -0.24, 0.0, 0.0);
            q.arm(1, 0.90, 0.0, 0.10, 0.85, -0.5);
            q.arm(0, 0.90, 0.0, -0.05, 0.80, 0.4);
            q.plant = true;
        }
        Sign::Dare => {
            let b = beat(2.2);
            q.arm(0, 0.75, 0.75, 0.0, 1.95 + b * 0.25, 0.0);
            q.arm(1, 1.10, 0.0, 1.10, 0.25, -0.3);
            q.add(CHEST, 0.20 + b * 0.05, 0.0, 0.0);
            q.add(HEAD, 0.14, 0.0, b * 0.05);
            q.leg(0, 0.28, 0.25, -0.22);
            q.leg(1, -0.15, 0.25, 0.22);
        }
    }
    p.blend(&q, k);
    p.fast = p.fast.max(22.0);
}
