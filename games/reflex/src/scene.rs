//! What a round looks like: the hall, its keeper, all that flies, the mirror in your hand, and
//! the numbers around the edge.

use crate::{
    hall::{LINES, Mark, Mode, News, Stage, State, pulls},
    keepers::{Limbs, shape},
    plays::plays,
    round::{Round, WARD, idle_keeper, panes_at, pointed},
    shards::{Flight, HALL, LOW, Light, POOL, Tone, move_of},
    warden::{EYES, FLARE, Fx},
};
use oz_arcade::{
    easel::{Air, Surface, around, facing, turn},
    prelude::*,
    sky,
    sparks::Spark,
};
use std::{collections::HashMap, f32::consts::{PI, TAU}};

pub const GOLD: Vec3 = Vec3::new(1.0, 0.66, 0.16);
pub const RED: Vec3 = Vec3::new(1.0, 0.13, 0.17);
const PALE: Vec3 = Vec3::new(0.65, 0.85, 1.0);

/// Floor, its color, the walls' color, and the light in it, hall by hall.
const HALLS: [(Surface, [f32; 3], [f32; 3], [f32; 3], &str); 18] = [
    (Surface::Planks, [0.30, 0.20, 0.13], [0.20, 0.16, 0.16], [1.0, 0.62, 0.28], "LAMP ROW"),
    (Surface::Brick, [0.34, 0.22, 0.16], [0.26, 0.20, 0.13], [1.0, 0.72, 0.36], "BELL COURT"),
    (Surface::Stone, [0.26, 0.20, 0.18], [0.20, 0.12, 0.10], [1.0, 0.42, 0.18], "WAX CELLAR"),
    (Surface::Plain, [0.30, 0.44, 0.54], [0.16, 0.24, 0.32], [0.45, 0.78, 1.0], "ICE HOUSE"),
    (Surface::Tiles, [0.26, 0.18, 0.36], [0.18, 0.13, 0.26], [0.78, 0.40, 1.0], "GLASS STAIR"),
    (Surface::Tiles, [0.10, 0.26, 0.28], [0.08, 0.18, 0.22], [0.22, 0.88, 0.82], "LOW SLUICE"),
    (Surface::Planks, [0.36, 0.22, 0.10], [0.22, 0.15, 0.10], [1.0, 0.82, 0.5], "DIAL ROOM"),
    (Surface::Tread, [0.18, 0.24, 0.26], [0.14, 0.20, 0.22], [0.55, 0.92, 0.78], "ROOF WALK"),
    (Surface::Sandstone, [0.38, 0.28, 0.18], [0.24, 0.16, 0.12], [1.0, 0.60, 0.22], "SUN WELL"),
    (Surface::Fabric, [0.24, 0.22, 0.32], [0.18, 0.17, 0.24], [0.88, 0.86, 1.0], "SILK LOFT"),
    (Surface::Tiles, [0.24, 0.25, 0.32], [0.18, 0.19, 0.26], [0.70, 0.78, 1.0], "CHOIR STALL"),
    (Surface::Planks, [0.34, 0.14, 0.12], [0.24, 0.05, 0.07], [1.0, 0.40, 0.40], "PUPPET STAGE"),
    (Surface::Fabric, [0.36, 0.05, 0.08], [0.24, 0.15, 0.08], [1.0, 0.78, 0.32], "THRONE HALL"),
    (Surface::Plaster, [0.32, 0.30, 0.26], [0.10, 0.12, 0.22], [0.45, 0.58, 1.0], "WRITING ROOM"),
    (Surface::Corroded, [0.24, 0.20, 0.20], [0.16, 0.16, 0.20], [1.0, 0.34, 0.26], "PULL OF THE NORTH"),
    (Surface::Stone, [0.18, 0.26, 0.20], [0.12, 0.18, 0.15], [0.62, 1.0, 0.58], "ROOM WITH NO HOUR"),
    (Surface::Panel, [0.26, 0.29, 0.36], [0.16, 0.18, 0.24], [0.72, 0.88, 1.0], "HALL OF MIRRORS"),
    (Surface::Stone, [0.28, 0.16, 0.10], [0.20, 0.09, 0.05], [1.0, 0.50, 0.16], "THE FIRST HEARTH"),
];

fn night(d: Vec3) -> Vec3 {
    let stars = sky::stars(d, 0.03);
    let mist = sky::fbm(d * 3.0, 7, 4);
    let up = d.y.max(0.0);
    let moon = (d.dot(Vec3::new(0.35, 0.82, -0.45).normalize()) - 0.9985).max(0.0) * 900.0;
    Vec3::new(0.012, 0.018, 0.045) * (1.3 - up) + Vec3::new(0.05, 0.03, 0.09) * mist * mist * 0.8 + stars * 0.8 + Vec3::new(1.0, 0.95, 0.8) * moon.min(1.6)
}

/// The room itself, once for each hall.
fn build(easel: &mut Easel, k: u8) {
    let (surface, floor, wall, light, _) = HALLS[k as usize % 18];
    let (floor, wall, light) = (Vec3::from(floor), Vec3::from(wall), Vec3::from(light));
    easel.clear();
    let mut s = Sculpt::new();
    // The floor, with a sun cut into it.
    let ring: Vec<Vec3> = around(48).map(|(_, p)| p * (HALL + 1.5)).collect();
    s.of(surface).plate(&ring, floor).plain();
    for (r, w) in [(HALL - 0.9, 0.07), (9.0, 0.05), (4.4, 0.05)] {
        for i in 0..64 {
            let a = i as f32 / 64.0 * TAU;
            let at = Vec3::new(a.sin(), 0.0, a.cos()) * r;
            s.block_at(Transform::from_translation(at + Vec3::Y * 0.006).with_rotation(Quat::from_rotation_y(a)), Vec3::new(r * TAU / 64.0 * 1.02, 0.012, w), light * 0.42);
        }
    }
    for (i, p) in around(24) {
        let a = i / TAU * 24.0;
        let long = if a as i32 % 2 == 0 { 3.6 } else { 1.8 };
        s.block_at(Transform::from_translation(p * (4.4 + long * 0.5) + Vec3::Y * 0.005).with_rotation(Quat::from_rotation_y(i)), Vec3::new(0.05, 0.01, long), light * 0.3);
    }
    // Walls between black pillars, a gallery, and a dome with a hole in it for the moon.
    let n = 16;
    let wide = (HALL + 1.0) * TAU / n as f32;
    for (a, p) in around(n) {
        let turned = Quat::from_rotation_y(a);
        let mid = a + TAU / n as f32 * 0.5;
        let q = Vec3::new(mid.sin(), 0.0, mid.cos());
        s.of(Surface::Stone).block_at(Transform::from_translation(p * (HALL + 1.2) + Vec3::Y * 2.6).with_rotation(turned), Vec3::new(wide * 1.03, 5.2, 0.8), wall);
        s.of(Surface::Plaster).block_at(Transform::from_translation(p * (HALL + 1.6) + Vec3::Y * 8.2).with_rotation(turned), Vec3::new(wide * 1.06, 6.4, 0.5), wall * 0.8).plain();
        s.block_at(Transform::from_translation(p * (HALL + 0.75) + Vec3::Y * 5.25).with_rotation(turned), Vec3::new(wide, 0.28, 0.9), wall * 1.5);
        s.block_at(Transform::from_translation(p * (HALL + 0.75) + Vec3::Y * 0.2).with_rotation(turned), Vec3::new(wide, 0.4, 0.25), wall * 0.5);
        // An alcove with a lamp in it, every other one.
        s.block_at(Transform::from_translation(p * (HALL + 0.79) + Vec3::Y * 2.2).with_rotation(turned), Vec3::new(1.5, 3.0, 0.06), Vec3::splat(0.012));
        s.block_at(Transform::from_translation(p * (HALL + 0.7) + Vec3::Y * 3.8).with_rotation(turned), Vec3::new(1.9, 0.22, 0.3), wall * 1.8);
        s.block_at(Transform::from_translation(p * (HALL + 0.62) + Vec3::Y * 0.95).with_rotation(turned), Vec3::new(0.9, 0.12, 0.4), wall * 1.8);
        s.glow(4.0).gem(p * (HALL + 0.55) + Vec3::Y * 1.3, Vec3::new(0.09, 0.24, 0.09), light).plain();
        // The window above it.
        s.glow(0.55).block_at(Transform::from_translation(p * (HALL + 1.33) + Vec3::Y * 7.9).with_rotation(turned), Vec3::new(1.5, 3.2, 0.06), light.lerp(PALE, 0.4)).plain();
        for x in [-0.4, 0.0, 0.4] {
            s.block_at(Transform::from_translation(p * (HALL + 1.28) + Vec3::Y * 7.9 + turned * Vec3::X * x * 1.2).with_rotation(turned), Vec3::new(0.06, 3.2, 0.06), Vec3::splat(0.02));
        }
        s.block_at(Transform::from_translation(p * (HALL + 1.28) + Vec3::Y * 7.9).with_rotation(turned), Vec3::new(1.5, 0.06, 0.06), Vec3::splat(0.02));
        // Pillars.
        let black = Vec3::splat(0.05).lerp(wall, 0.25);
        s.rod(q * (HALL + 0.55), q * (HALL + 0.55) + Vec3::Y * 9.5, 0.42, 0.36, black);
        for y in [0.3, 5.3, 9.4] {
            s.rod(q * (HALL + 0.55) + Vec3::Y * (y - 0.25), q * (HALL + 0.55) + Vec3::Y * (y + 0.2), 0.62, 0.55, black * 1.6);
        }
        // Ribs of the dome.
        let mut from = q * (HALL + 0.6) + Vec3::Y * 9.5;
        for j in 1..=6 {
            let b = j as f32 / 6.0 * 1.12;
            let to = q * (HALL + 0.6) * b.cos() + Vec3::Y * (9.5 + 9.0 * b.sin());
            s.rod(from, to, 0.24, 0.22, black * 1.3);
            let (p0, p1) = (from.xz().length(), to.xz().length());
            let r = |k: f32, y: f32, d: f32| Vec3::new((mid + d).sin() * k, y, (mid + d).cos() * k);
            let step = TAU / n as f32;
            s.plate(&[r(p0 + 0.2, from.y, 0.0), r(p0 + 0.2, from.y, step), r(p1 + 0.2, to.y, step), r(p1 + 0.2, to.y, 0.0)], wall * 0.55);
            from = to;
        }
    }
    // What makes this hall this one.
    match k % 18 {
        1 => for (_, p) in around(4) {
            s.rod(p * 12.0 + Vec3::Y * 9.2, p * 12.0 + Vec3::Y * 7.4, 0.25, 0.9, Vec3::new(0.5, 0.33, 0.1)).rod(p * 12.0 + Vec3::Y * 9.2, p * 12.0 + Vec3::Y * 15.0, 0.03, 0.03, Vec3::splat(0.05));
        },
        2 => for i in 0..40 {
            let a = i as f32 * 2.4;
            let p = Vec3::new(a.sin(), 0.0, a.cos()) * (HALL - 0.6 + (i as f32 * 1.7).sin() * 0.45);
            let h = 0.3 + (i as f32 * 3.1).sin().abs() * 0.9;
            s.rod(p, p + Vec3::Y * h, 0.12, 0.09, Vec3::new(0.7, 0.58, 0.42)).glow(4.0).gem(p + Vec3::Y * (h + 0.12), Vec3::new(0.04, 0.11, 0.04), light).plain();
        },
        3 => for i in 0..60 {
            let a = i as f32 * 2.4;
            let p = Vec3::new(a.sin(), 0.0, a.cos()) * (HALL - 0.2) + Vec3::Y * (5.0 + (i % 3) as f32 * 0.1);
            s.rod(p, p - Vec3::Y * (0.5 + (i as f32 * 1.3).sin().abs() * 1.4), 0.1, 0.005, Vec3::new(0.6, 0.8, 0.95));
        },
        6 => {
            for (a, p) in around(12) {
                s.glow(1.4).block_at(Transform::from_translation(p * 15.5 + Vec3::Y * 0.012).with_rotation(Quat::from_rotation_y(a)), Vec3::new(0.2, 0.012, 1.4), light).plain();
            }
        }
        11 | 12 => for (_, p) in around(8) {
            for j in -3..=3 {
                let q = Quat::from_rotation_y(j as f32 * 0.03) * p * (HALL + 0.35);
                s.rod(q + Vec3::Y * 5.1, q + Vec3::Y * 0.4, 0.14, 0.2, Vec3::new(0.3, 0.02, 0.04));
            }
        },
        13 => for i in 0..26 {
            let a = i as f32 * 2.4;
            let p = Vec3::new(a.sin(), 0.0, a.cos()) * (12.0 + (i as f32 * 1.9).sin() * 4.5);
            s.block_at(Transform::from_translation(p + Vec3::Y * 0.01).with_rotation(Quat::from_rotation_y(a)), Vec3::new(0.5, 0.015, 0.7), Vec3::new(0.7, 0.68, 0.58));
        },
        _ => {}
    }
    easel.build(s);
    easel.air = Some(Air { name: "night".into(), sky: std::sync::Arc::new(night), sun_from: Vec3::new(0.35, 0.82, -0.45), sun: PALE.lerp(light, 0.3), lux: 2500.0, fill: 9.0, fog: light * 0.012 + Vec3::splat(0.004), fog_far: 90.0, shadow_far: 60.0 });
}

fn shapes(easel: &mut Easel) {
    for k in 0..18 {
        let s = shape(k);
        easel.shape(format!("keeper{k}"), s.body);
        easel.shape(format!("limb{k}"), s.limb);
    }
    let make = |f: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        f(&mut s);
        s
    };
    // Gold: four points in a ring.
    easel.shape("gold", make(&|s| {
        s.glow(3.2).gem(Vec3::ZERO, Vec3::new(0.09, 0.34, 0.09), GOLD).gem(Vec3::ZERO, Vec3::new(0.34, 0.09, 0.09), GOLD).ring(Vec3::ZERO, Vec3::Z, 0.23, 0.022, GOLD * 0.8);
        s.glow(9.0).gem(Vec3::ZERO, Vec3::splat(0.1), Vec3::new(1.0, 0.9, 0.6));
    }));
    // Red: round, with a dark heart.
    easel.shape("red", make(&|s| { s.glow(3.4).ball(Vec3::ZERO, Vec3::splat(0.21), RED).glow(1.0).ring(Vec3::ZERO, Vec3::Y, 0.22, 0.035, Vec3::new(1.0, 0.35, 0.2)); }));
    // One that bends or comes off walls wears a hoop; one that stops, a cut stone.
    easel.shape("redhoop", make(&|s| { s.glow(3.4).ball(Vec3::ZERO, Vec3::splat(0.17), RED).glow(2.4).ring(Vec3::ZERO, Vec3::Y, 0.33, 0.025, RED); }));
    easel.shape("redstone", make(&|s| { s.glow(3.0).gem(Vec3::ZERO, Vec3::new(0.22, 0.36, 0.22), RED).glow(7.0).gem(Vec3::ZERO, Vec3::splat(0.1), Vec3::new(1.0, 0.5, 0.3)); }));
    // The mirror, held in the left hand.
    easel.shape("mirror", make(&|s| {
        let brass = Vec3::new(0.6, 0.42, 0.16);
        s.rod(Vec3::new(0.0, 0.0, 0.015), Vec3::new(0.0, 0.0, -0.015), 0.185, 0.185, Vec3::new(0.32, 0.38, 0.46));
        s.ring(Vec3::ZERO, Vec3::Z, 0.19, 0.018, brass).rod(Vec3::new(0.0, -0.19, 0.0), Vec3::new(0.0, -0.42, 0.02), 0.018, 0.024, brass);
        for (_, p) in around(8) {
            s.gem(Vec3::new(p.x, p.z, 0.0) * 0.215, Vec3::splat(0.022), brass * 1.4);
        }
        // A sleeve and a hand.
        s.ball(Vec3::new(0.01, -0.36, 0.035), Vec3::new(0.045, 0.055, 0.05), Vec3::new(0.5, 0.34, 0.26));
        for i in 0..4 {
            s.rod(Vec3::new(-0.035, -0.33 - i as f32 * 0.022, 0.0), Vec3::new(0.04, -0.33 - i as f32 * 0.022, -0.012), 0.012, 0.012, Vec3::new(0.55, 0.38, 0.29));
        }
        s.rod(Vec3::new(0.02, -0.4, 0.06), Vec3::new(-0.02, -0.75, 0.3), 0.045, 0.075, Vec3::new(0.07, 0.08, 0.15));
    }));
    easel.shape("glass", make(&|s| {
        s.glow(1.0).rod(Vec3::new(0.0, 0.0, 0.004), Vec3::new(0.0, 0.0, -0.004), 1.0, 1.0, Vec3::ONE);
    }));
    easel.shape("rim", make(&|s| { s.glow(1.0).ring(Vec3::ZERO, Vec3::Y, 1.0, 0.012, Vec3::ONE); }));
    easel.shape("disc", make(&|s| { s.glow(1.0).rod(Vec3::Y * -0.004, Vec3::Y * 0.004, 1.0, 1.0, Vec3::ONE); }));
    // A friend: a robe, a hood and a mirror.
    easel.shape("friend", make(&|s| {
        let robe = Vec3::splat(0.55);
        s.rod(Vec3::ZERO, Vec3::Y * 1.3, 0.42, 0.24, robe).ball(Vec3::Y * 1.32, Vec3::new(0.3, 0.17, 0.24), robe).ball(Vec3::Y * 1.62, Vec3::new(0.2, 0.25, 0.23), robe * 1.2);
        s.ball(Vec3::new(0.0, 1.6, -0.1), Vec3::new(0.13, 0.17, 0.12), Vec3::splat(0.01)).glow(4.0);
        for x in [-0.05, 0.05] {
            s.ball(Vec3::new(x, 1.63, -0.215), Vec3::new(0.018, 0.028, 0.01), Vec3::ONE);
        }
        s.plain().rod(Vec3::new(0.28, 1.25, 0.0), Vec3::new(0.36, 0.95, -0.3), 0.08, 0.06, robe).rod(Vec3::new(-0.28, 1.25, 0.0), Vec3::new(-0.3, 1.1, -0.35), 0.08, 0.06, robe);
    }));
    easel.shape("web", make(&|s| {
        s.glow(0.7);
        for (_, p) in around(9) {
            s.rod(Vec3::Y * 0.03, p * 2.0 + Vec3::Y * 0.03, 0.014, 0.014, Vec3::ONE);
        }
        for r in [0.5, 1.0, 1.5, 1.95] {
            let pts: Vec<Vec3> = around(9).map(|(_, p)| p * r + Vec3::Y * 0.03).collect();
            for i in 0..9 {
                s.rod(pts[i], pts[(i + 1) % 9], 0.012, 0.012, Vec3::ONE);
            }
        }
    }));
    // Lesser lights.
    for kind in Light::ALL {
        let c = light_color(kind);
        easel.shape(format!("light{}", kind as u8), make(&|s| {
            let iron = Vec3::splat(0.09);
            match kind {
                Light::Lamp => {
                    s.rod(Vec3::Y * 0.4, Vec3::Y * 0.62, 0.3, 0.05, iron).rod(Vec3::Y * -0.42, Vec3::Y * -0.34, 0.22, 0.3, iron).ring(Vec3::Y * 0.7, Vec3::Z, 0.09, 0.02, iron);
                    for (_, p) in around(6) {
                        s.rod(p * 0.27 + Vec3::Y * -0.35, p * 0.27 + Vec3::Y * 0.42, 0.018, 0.018, iron);
                    }
                    s.glow(5.0).gem(Vec3::ZERO, Vec3::new(0.13, 0.28, 0.13), c);
                }
                Light::Ember => { s.gem(Vec3::ZERO, Vec3::splat(0.4), iron).glow(3.0).ring(Vec3::ZERO, Vec3::new(0.3, 1.0, 0.1), 0.33, 0.035, c).ring(Vec3::ZERO, Vec3::new(1.0, 0.2, 0.3), 0.33, 0.035, c).ball(Vec3::ZERO, Vec3::splat(0.24), c); }
                Light::Prism => { s.glow(0.9).gem(Vec3::ZERO, Vec3::new(0.3, 0.55, 0.3), c).plain().ring(Vec3::ZERO, Vec3::Y, 0.42, 0.035, iron * 3.0).glow(5.0).gem(Vec3::ZERO, Vec3::splat(0.17), Vec3::ONE); }
                Light::Wisp => { s.glow(3.0).ball(Vec3::ZERO, Vec3::splat(0.2), c).glow(1.4).ball(Vec3::new(0.0, 0.12, 0.22), Vec3::splat(0.14), c).ball(Vec3::new(0.0, 0.2, 0.42), Vec3::splat(0.08), c); }
                Light::Spinner => { s.ball(Vec3::ZERO, Vec3::splat(0.2), iron * 2.0).rod(Vec3::X * -0.6, Vec3::X * 0.6, 0.05, 0.05, iron * 2.0).glow(4.0).ball(Vec3::X * 0.62, Vec3::splat(0.11), c).ball(Vec3::X * -0.62, Vec3::splat(0.11), c); }
                Light::Seed => { s.gem(Vec3::ZERO, Vec3::new(0.32, 0.46, 0.32), Vec3::new(0.1, 0.15, 0.1)); for (_, p) in around(7) { s.glow(2.6).gem(p * 0.36, Vec3::new(0.07, 0.2, 0.07), c); } }
            }
        }));
    }
    // A pane of painted glass in its frame.
    easel.shape("pane", make(&|s| {
        let lead = Vec3::splat(0.05);
        for x in [-0.62, 0.62] {
            s.block(Vec3::new(x, 0.0, 0.0), Vec3::new(0.09, 2.3, 0.12), lead * 2.0);
        }
        for y in [-1.15, 1.15] {
            s.block(Vec3::new(0.0, y, 0.0), Vec3::new(1.33, 0.09, 0.12), lead * 2.0);
        }
        s.block(Vec3::new(0.0, -1.45, 0.0), Vec3::new(0.7, 0.5, 0.5), lead * 1.5).ring(Vec3::Y * 0.25, Vec3::Z, 0.42, 0.03, lead);
        for (_, p) in around(8) {
            s.rod(Vec3::Y * 0.25 + Vec3::new(p.x, p.z, 0.0) * 0.42, Vec3::Y * 0.25 + Vec3::new(p.x, p.z, 0.0) * 0.85, 0.018, 0.018, lead);
        }
    }));
}

fn light_color(kind: Light) -> Vec3 {
    [[1.0, 0.7, 0.25], [1.0, 0.3, 0.12], [0.6, 0.75, 1.0], [0.5, 1.0, 0.75], [1.0, 0.4, 0.8], [0.7, 1.0, 0.3]].map(Vec3::from)[kind as usize]
}

#[derive(Resource, Default)]
pub struct Scene {
    made: bool,
    hall: Option<u8>,
    shake: f32,
    kick: f32,
    hurt: f32,
    parry: f32,
    raise: f32,
    struck: f32,
    /// Numbers flying off what was hit.
    marks: Vec<(Vec3, f32, String, Vec3)>,
    title: Option<(String, String, f32)>,
    at: Vec3,
    seen: HashMap<u16, Vec2>,
    out: Option<(Vec3, f32)>,
    bob: f32,
    pub time: f32,
    /// Shown while nobody plays, for pictures.
    pub show: Option<u8>,
}

/// Where a keeper stands and how it holds itself, for a pose this far along.
fn pose(name: &str, k: f32, t: f32) -> Transform {
    let e = (k * 1.3).min(1.0);
    let quick = (t * 40.0).sin();
    let (mut at, mut turned, mut size) = (Vec3::ZERO, Quat::IDENTITY, Vec3::ONE);
    match name {
        "shiver" => at.x = quick * 0.07 * e,
        "breathe" => size += 0.22 * e,
        "beat" => at.y = (t * 14.0).sin() * 0.3 * e,
        "draw" => at.z = 1.1 * e,
        "coil" => (size, at.y) = (Vec3::new(1.15, 1.0 - 0.32 * e, 1.15), -0.35 * e),
        "flat" => turned = Quat::from_rotation_x(-0.5 * e),
        "swing" => turned = Quat::from_rotation_z((t * 6.0).sin() * 0.5 * e),
        "sway" => turned = Quat::from_rotation_z((t * 3.4).sin() * 0.3 * e),
        "shake" => turned = Quat::from_rotation_y(quick * 0.25 * e),
        "hop" => at.y = (t * 9.0).sin().abs() * 0.7 * e,
        "droop" => (at.y, turned) = (-0.35 * e, Quat::from_rotation_x(0.35 * e)),
        "rise" => at.y = 0.9 * e,
        "stretch" => size = Vec3::new(1.0 - 0.18 * e, 1.0 + 0.32 * e, 1.0 - 0.18 * e),
        "quarter" => turned = Quat::from_rotation_z((k * 4.0).floor() * TAU / 16.0),
        "lean" => turned = Quat::from_rotation_z(0.5 * e),
        "spin" => turned = Quat::from_rotation_y(k * k * TAU * 2.0),
        "sweep" => turned = Quat::from_rotation_y((k * PI * 1.5).sin() * 0.9),
        "bow" => turned = Quat::from_rotation_x(0.75 * e),
        "shrink" => size -= 0.35 * e,
        "lunge" => (at.z, turned) = (0.7 * e, Quat::from_rotation_x(0.3 * e)),
        _ => {}
    }
    Transform { translation: at, rotation: turned, scale: size }
}

fn draw_keeper(easel: &mut Easel, k: u8, at: Transform, t: f32, tint: Vec3, spread: f32) {
    let s = shape_of(k);
    let paint = if tint == Vec3::ONE { Paint::Own } else { Paint::Tint(tint) };
    let (body, limb) = (format!("keeper{k}"), format!("limb{k}"));
    easel.put(&body, at, paint);
    match s {
        Limbs::None => {}
        Limbs::Wings => {
            let a = (t * (5.0 + spread * 9.0)).sin() * 0.55 - 0.15;
            easel.put(&limb, at * Transform::from_rotation(Quat::from_rotation_y(a)), paint);
            easel.put(&limb, at * Transform::from_rotation(Quat::from_rotation_y(-a)).with_scale(Vec3::new(-1.0, 1.0, 1.0)), paint);
        }
        Limbs::Orbit(n, r, y, w) => {
            for i in 0..n {
                let a = t * w + i as f32 * TAU / n as f32;
                let r = r * (1.0 + spread * 0.5);
                let p = Vec3::new(a.sin() * r, y + (t * 2.0 + i as f32 * 1.9).sin() * 0.25, a.cos() * r);
                easel.put(&limb, at * Transform::from_translation(p).with_rotation(Quat::from_rotation_y(a)), paint);
            }
        }
        Limbs::Swing => easel.put(&limb, at * Transform::from_rotation(Quat::from_rotation_z((t * 2.6).sin() * (0.4 + spread * 0.5))), paint),
        Limbs::Wheel(w) => easel.put(&limb, at * Transform::from_xyz(0.0, 0.3, 0.75).with_rotation(Quat::from_rotation_z(t * w * (1.0 + spread * 3.0))), paint),
    }
}

/// (Shapes are heavy to make; how limbs move is asked for every frame.)
fn shape_of(k: u8) -> Limbs {
    static ALL: std::sync::OnceLock<Vec<(Limbs, Vec3)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| (0..18).map(|k| { let s = shape(k); (s.limbs, s.color) }).collect())[k as usize % 18].0
}
pub fn color_of(k: u8) -> Vec3 {
    Vec3::from(HALLS[k as usize % 18].3)
}

pub fn draw(mut s: ResMut<Scene>, r: Res<Round>, room: Res<Room>, mut easel: ResMut<Easel>, mut sparks: ResMut<Sparks>, mut hud: ResMut<Hud>, settings: Res<Settings>, shell: Res<Shell>, menu: Res<oz_arcade::controls::Menu>, time: Res<Time>) {
    let s = &mut *s;
    let dt = time.delta_secs();
    if !s.made {
        s.made = true;
        shapes(&mut easel);
    }
    let still = room.playing() && !room.online() && room.paused;
    if !still {
        s.time += dt;
    }
    let t = s.time;
    let playing = room.playing();
    let k = if playing { r.hall.keeper } else if r.last.is_some() && shell.page() == Some(Page::Game(crate::pages::RESULT)) { r.last.as_ref().map_or(0, |l| l.keeper) } else { s.show.unwrap_or_else(|| idle_keeper(t)) };
    if s.hall != Some(k) {
        s.hall = Some(k);
        s.title = None;
        s.seen.clear();
        build(&mut easel, k);
        sparks.clear();
    }
    let c = color_of(k);
    // The hall's own lamps, breathing a little.
    for (i, (_, p)) in around(8).enumerate() {
        easel.lamp(p * (HALL - 1.2) + Vec3::Y * 2.2, c, 1300.0 + (t * 3.0 + i as f32 * 2.0).sin() * 110.0, 22.0);
    }
    for i in 0..2 {
        let a = sparks.rng.unit() * TAU;
        let far = sparks.rng.range(3.0, 17.0);
        if i == 0 && sparks.rng.chance(0.3) {
            let at = Vec3::new(a.sin() * far, sparks.rng.range(0.3, 7.0), a.cos() * far);
            sparks.add(Spark { at, vel: Vec3::Y * 0.12, color: c * 0.5, size: 0.02, life: 4.0, drag: 0.0, ..default() });
        }
    }
    if !playing {
        easel.wider = 0.0;
        easel.dim += (1.0 - easel.dim) * (dt * 3.0).min(1.0);
        let a = t * 0.07;
        easel.eye = Transform::from_translation(Vec3::new(a.sin() * 9.5, 2.0 + (t * 0.21).sin() * 0.5, a.cos() * 9.5)).looking_at(Vec3::new(0.0, 2.3, 0.0) + Quat::from_rotation_y(a) * Vec3::X * -2.6, Vec3::Y);
        let at = Transform::from_xyz(0.0, 1.95 + (t * 1.1).sin() * 0.15, 0.0).with_rotation(Quat::from_rotation_y(a + PI + (t * 0.4).sin() * 0.4));
        draw_keeper(&mut easel, k, at, t, Vec3::ONE, 0.0);
        easel.lamp(Vec3::new(a.sin() * 3.4, 3.4, a.cos() * 3.4), Vec3::ONE.lerp(c, 0.5), 800.0, 18.0);
        for i in 0..26 {
            let a = i as f32 * TAU / 26.0 + t * 0.25;
            let far = 3.0 + (t * 1.4 + (i / 13) as f32 * 3.0).rem_euclid(8.0);
            let p = Vec3::new(a.sin() * far, 1.3, a.cos() * far);
            let name = if i % 3 == 0 { "gold" } else { "red" };
            easel.put_light(name, Transform::from_translation(p).with_rotation(Quat::from_rotation_y(t * 2.0)), Paint::Own);
        }
        return;
    }
    happen(s, &r, &mut sparks, &mut hud, &room, &mut easel);
    // ---- Eyes ------------------------------------------------------------------------------
    let me = &r.me;
    for v in [&mut s.shake, &mut s.kick, &mut s.hurt, &mut s.parry, &mut s.struck] {
        *v = (*v - dt * 3.2).max(0.0);
    }
    let motion = settings.get("motion");
    let speed = me.vel.xz().length();
    s.bob += speed * dt * 1.5;
    let lift = if me.down { 0.5 } else { EYES };
    s.at = me.at + Vec3::Y * (lift + (s.bob * 2.0).sin() * 0.03 * motion * (speed / 7.0));
    let shake = s.shake * s.shake * settings.get("shake") * 0.05;
    let jolt = Vec3::new((t * 71.0).sin(), (t * 83.0).cos(), 0.0) * shake;
    let side = me.vel.dot(Quat::from_rotation_y(me.yaw) * Vec3::X) / 7.0;
    let turned = Quat::from_euler(EulerRot::YXZ, me.yaw + jolt.x * 0.5, me.pitch + jolt.y * 0.5 - s.kick * 0.015, -side * 0.018 * motion + if me.down { 0.5 } else { 0.0 });
    easel.eye = Transform::from_translation(s.at + turned * jolt).with_rotation(turned);
    easel.wider = if me.dashing() { 9.0 * motion } else { easel.wider * (1.0 - dt * 7.0).max(0.0) };
    let ending = matches!(r.hall.stage, Stage::Won | Stage::Lost);
    let since = (r.now - r.hall.since) / 60.0;
    easel.dim = if r.steps < 0.0 { (1.0 + r.steps / 150.0).clamp(0.02, 1.0) } else if ending { (4.4 - since).clamp(0.0, 1.0) } else { 1.0 };
    let eye = easel.eye;
    if speed > 10.0 {
        for _ in 0..3 {
            let at = s.at + turned * Vec3::new(sparks.rng.range(-2.0, 2.0), sparks.rng.range(-1.0, 1.0), -3.0);
            sparks.add(Spark { at, vel: -me.vel * 0.5, color: PALE * 0.5, size: 0.012, life: 0.25, tail: 0.06, ..default() });
        }
    }
    hand(s, &r, &mut easel, t, &settings);
    // ---- The keeper -------------------------------------------------------------------------
    let hall = &r.hall;
    let boss = &hall.boss;
    let now = r.now;
    if hall.stage == Stage::Keeper && boss.most > 0.0 {
        let gone = now - boss.since;
        let place = boss.place(now);
        let watch = if boss.state == State::Making || boss.rush.is_some() { boss.door } else { (me.at.xz() - place).to_angle() };
        let yaw = Quat::from_rotation_y(-watch - PI * 0.5);
        let mv = move_of(k, boss.phase, boss.play);
        let (mut own, mut tint, mut spread) = (Transform::IDENTITY, Vec3::ONE, 0.0);
        let mut high = 1.95 + (t * 1.3).sin() * 0.12;
        match boss.state {
            State::Arrive => {
                let e = (gone / 90.0).min(1.0);
                high += (1.0 - e) * (1.0 - e) * 9.0;
                own.scale = Vec3::splat(0.2 + 0.8 * e);
                sparks.line(Vec3::new(place.x, 0.0, place.y), Vec3::new(place.x, high + 6.0, place.y), c * (1.0 - e) * 1.5, 0.5);
            }
            State::Windup => if let Some(m) = mv {
                let e = (gone / m.windup as f32).min(1.0);
                own = pose(m.pose, e, t);
                tint = Vec3::ONE + c * e * 0.7;
                spread = e;
                // It draws light in, and a ring on the floor closes as the moment comes.
                if sparks.rng.chance(0.7) {
                    let from = sparks.way() * 3.4;
                    sparks.add(Spark { at: Vec3::new(place.x, high, place.y) + from, vel: -from * 2.4, color: c * 1.6, size: 0.045, life: 0.4, drag: 0.0, tail: 0.05, ..default() });
                }
                easel.put_light("ring", Transform::from_xyz(place.x, 0.05, place.y).with_scale(Vec3::splat(1.6 + (1.0 - e) * 5.0)), Paint::Light(c * (0.4 + e * 2.5)));
            },
            State::Making => if let Some(m) = mv {
                own = pose(m.pose, (1.0 - gone / 24.0).max(0.0), t);
                spread = 0.7;
                tint = Vec3::ONE + c * 0.5;
            },
            State::Open => {
                high -= 0.45;
                own.rotation = Quat::from_rotation_x(0.32) * Quat::from_rotation_z((t * 2.0).sin() * 0.08);
                easel.put_light("hoop", Transform::from_xyz(place.x, 0.1, place.y).with_scale(Vec3::new(2.2, 1.0, 2.2)), Paint::Light(GOLD * (1.5 + (t * 12.0).sin())));
            }
            State::Reel => {
                high -= 0.7;
                own.rotation = Quat::from_euler(EulerRot::XYZ, (t * 5.0).sin() * 0.4, t * 2.0, (t * 4.1).cos() * 0.4);
                easel.put_light("hoop", Transform::from_xyz(place.x, 0.1, place.y).with_scale(Vec3::new(2.5, 1.0, 2.5)), Paint::Light(GOLD * 4.0));
                for i in 0..5 {
                    let a = t * 4.0 + i as f32 * TAU / 5.0;
                    easel.put_light("gem", Transform::from_xyz(place.x + a.sin() * 0.9, high + 2.0, place.y + a.cos() * 0.9).with_scale(Vec3::splat(0.12)), Paint::Light(GOLD * 5.0));
                }
            }
            State::Break => {
                own.scale = Vec3::splat(1.0 + (gone * 0.09).sin() * 0.12);
                tint = Vec3::splat(1.0 + (1.0 - gone / 75.0).max(0.0) * 4.0);
                spread = 1.0;
            }
            State::Gone => {
                let e = (gone / 70.0).min(1.0);
                own.scale = Vec3::splat(1.0 - e);
                own.rotation = Quat::from_rotation_y(e * e * 14.0);
                tint = Vec3::ONE + c * e * 8.0;
                if e < 1.0 {
                    let at = Vec3::new(place.x, high, place.y);
                    sparks.burst(at, c * 3.0, 4, 6.0);
                }
            }
        }
        tint += Vec3::splat(s.struck * 0.8);
        let at = Transform::from_xyz(place.x, high, place.y).with_rotation(yaw) * own;
        draw_keeper(&mut easel, k, at, t, tint, spread);
        let toward = (me.at.xz() - place).normalize_or_zero() * 2.6;
        easel.lamp(Vec3::new(place.x + toward.x, high + 1.5, place.y + toward.y), Vec3::ONE.lerp(c, 0.6) * tint.min(Vec3::splat(1.5)), 480.0, 20.0);
        for (i, p) in boss.copies.iter().enumerate() {
            let yaw = Quat::from_rotation_y(-(me.at.xz() - *p).to_angle() - PI * 0.5);
            draw_keeper(&mut easel, k, Transform::from_xyz(p.x, high + (t * 1.3 + i as f32).sin() * 0.15, p.y).with_rotation(yaw) * own, t + i as f32, tint * 0.8, spread);
        }
        // (Only the real one stands on a shadow.)
        if !boss.copies.is_empty() {
            easel.put_light("disc", Transform::from_xyz(place.x, 0.02, place.y).with_scale(Vec3::new(1.3, 1.0, 1.3)), Paint::Light(Vec3::splat(0.004)));
        }
        if k == 8 {
            let m = boss.moon(now);
            easel.put_light("ball", Transform::from_xyz(m.x, 1.8, m.y).with_scale(Vec3::splat(0.5)), Paint::Light(PALE * 0.8));
            easel.lamp(Vec3::new(m.x, 2.6, m.y), PALE, 220.0, 9.0);
        }
        if k == 10 {
            for (i, p) in boss.posts(now).iter().enumerate().filter(|(i, _)| *i != 1) {
                let yaw = Quat::from_rotation_y(-(me.at.xz() - *p).to_angle() - PI * 0.5);
                easel.put(&format!("keeper{k}"), Transform::from_xyz(p.x, 1.7 + (t + i as f32).sin() * 0.1, p.y).with_rotation(yaw).with_scale(Vec3::splat(0.85)), Paint::Own);
            }
            // The order they will sing in, one light after another.
            if boss.state == State::Windup && !boss.order.is_empty() {
                let step = (gone / 16.0) as usize;
                if let Some(h) = boss.order.get(step) {
                    let p = boss.posts(now)[*h as usize % 3];
                    easel.put_light("ball", Transform::from_xyz(p.x, 3.6, p.y).with_scale(Vec3::splat(0.35)), Paint::Light(GOLD * 6.0));
                    sparks.line(Vec3::new(p.x, 3.4, p.y), Vec3::new(p.x, 0.0, p.y), GOLD * 1.4, 0.35);
                }
            }
        }
        if k == 14 {
            let pull = pulls(now);
            let e = (t * 0.8).fract();
            let size = if pull { 9.0 * (1.0 - e) } else { 9.0 * e } + 1.5;
            easel.put_light("ring", Transform::from_xyz(place.x, 0.06, place.y).with_scale(Vec3::splat(size)), Paint::Light(if pull { RED } else { PALE } * 1.6));
        }
        if matches!(boss.state, State::Windup | State::Making) {
            for p in &boss.spots {
                easel.put_light("ring", Transform::from_xyz(p.x, 0.05, p.y).with_scale(Vec3::splat(POOL)), Paint::Light(RED * (1.6 + (t * 14.0).sin())));
            }
        }
        // Where a charge will go.
        if let (Some(m), State::Making) = (mv, boss.state) && matches!(m.does, crate::plays::Does::Rush(_)) && !boss.rushing(now) {
            let to = me.at.xz();
            let way = (to - place).normalize_or_zero();
            for i in 1..9 {
                let p = place + way * i as f32 * 1.3;
                easel.put_light("disc", Transform::from_xyz(p.x, 0.04, p.y).with_scale(Vec3::new(0.12, 1.0, 0.12)), Paint::Light(RED * 2.5));
            }
        }
        if boss.rushing(now) {
            for _ in 0..4 {
                let at = Vec3::new(place.x, high, place.y) + sparks.way();
                sparks.add(Spark { at, color: c * 2.0, size: 0.16, life: 0.35, ..default() });
            }
        }
    }
    // ---- Lesser lights ----------------------------------------------------------------------
    s.seen.retain(|id, _| hall.foes.iter().any(|f| f.id == *id));
    for f in &hall.foes {
        let at = s.seen.entry(f.id).or_insert(f.at);
        *at += (f.at - *at) * (dt * 8.0).min(1.0);
        let e = ((now - f.born) / 30.0).clamp(0.02, 1.0);
        let c = light_color(f.kind);
        let near = 1.0 - ((f.next - now) / 26.0).clamp(0.0, 1.0);
        let p = Vec3::new(at.x, 1.4 + (t * 1.7 + f.id as f32).sin() * 0.15, at.y);
        let way = facing(p, me.eye() - p).rotation;
        let turned = match f.kind {
            Light::Spinner => Quat::from_rotation_y(f.beat as f32 * -0.36 - t * 0.4),
            Light::Wisp | Light::Lamp => way,
            _ => Quat::from_rotation_y(t * 0.9),
        };
        easel.put(&format!("light{}", f.kind as u8), Transform::from_translation(p).with_rotation(turned).with_scale(Vec3::splat(e * (1.0 + near * 0.25))), if near > 0.0 { Paint::Tint(Vec3::splat(1.0 + near * 2.5)) } else { Paint::Own });
        easel.lamp(p, c, 420.0 * e * (1.0 + near), 9.0);
        if near > 0.0 {
            easel.put_light("ring", Transform::from_xyz(p.x, 0.05, p.z).with_scale(Vec3::splat(0.5 + (1.0 - near) * 1.6)), Paint::Light(c * near * 3.0));
        }
        if e < 1.0 {
            sparks.line(Vec3::new(p.x, 0.0, p.z), Vec3::new(p.x, 7.0, p.z), c * (1.0 - e), 0.3);
        }
    }
    // ---- What flies -------------------------------------------------------------------------
    let mut lamps: Vec<(f32, Vec3, Vec3)> = Vec::new();
    for (shard, p) in &me.flying {
        if p.xz().length() > HALL + 0.4 {
            continue;
        }
        let age = shard.age(now);
        let grow = (age / 6.0).clamp(0.2, 1.0);
        let bent = matches!(shard.flight, Flight::Sway | Flight::Curl(_) | Flight::Rebound(..));
        let stops = matches!(shard.flight, Flight::Fuse(_) | Flight::Back(_) | Flight::Hang(..) | Flight::Thaw(..));
        let near = p.distance(eye.translation);
        let (name, tint) = match shard.tone {
            Tone::Gold => ("gold", GOLD),
            Tone::Red if bent => ("redhoop", RED),
            Tone::Red if stops => ("redstone", RED),
            Tone::Red => ("red", RED),
        };
        // Gold turns its face to you, so its points are always seen.
        let turned = if shard.tone == Tone::Gold { facing(*p, *p - eye.translation).rotation * Quat::from_rotation_z(age * 0.06) } else { Quat::from_euler(EulerRot::XYZ, age * 0.05, age * 0.08, 0.3) };
        // One about to burst or to go on again beats.
        let beat = match shard.flight {
            Flight::Fuse(at) => 1.0 + (age / at).clamp(0.0, 1.0) * (age * 0.6).sin().abs() * 0.7,
            Flight::Hang(at, w) | Flight::Thaw(at, w, _) if age > at && age < at + w => 1.0 + (age * 0.5).sin().abs() * 0.35,
            _ => 1.0,
        };
        easel.put_light(name, Transform::from_translation(*p).with_rotation(turned).with_scale(Vec3::splat(grow * beat)), Paint::Own);
        if shard.high <= LOW {
            easel.put_light("disc", Transform::from_xyz(p.x, 0.03, p.z).with_scale(Vec3::new(0.2, 1.0, 0.2)), Paint::Light(tint * 0.5));
        }
        lamps.push((near, *p, tint));
        if near < 9.0 && settings.get("particles") > 0.4 {
            sparks.add(Spark { at: *p, color: tint * 0.7, size: 0.09, life: 0.22, drag: 0.0, ..default() });
        }
        if shard.flight == Flight::Drop {
            sparks.line(*p, *p + Vec3::Y * 1.3, RED * 1.5, 0.12);
        }
    }
    lamps.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, p, tint) in lamps.iter().step_by((lamps.len() / 10).max(1)).take(10) {
        easel.lamp(*p, *tint, 260.0, 7.0);
    }
    for g in &me.back {
        easel.put_light("gem", facing(g.at, g.way).with_scale(Vec3::new(0.09, 0.09, 0.5)), Paint::Light(if g.parried { Vec3::new(5.0, 6.0, 8.0) } else { GOLD * 5.0 }));
        sparks.line(g.at, g.at - g.way * 1.6, if g.parried { PALE * 1.8 } else { GOLD }, 0.09);
        easel.lamp(g.at, PALE, 120.0, 6.0);
    }
    for (p, until) in &me.pools {
        let e = ((until - now) / 40.0).clamp(0.0, 1.0);
        easel.put_light("disc", Transform::from_xyz(p.x, 0.03, p.y).with_scale(Vec3::new(POOL * e, 1.0, POOL * e)), Paint::Light(Vec3::new(1.4, 0.24, 0.05)));
        if sparks.rng.chance(0.4) {
            let at = Vec3::new(p.x, 0.1, p.y) + sparks.way() * Vec3::new(POOL, 0.0, POOL) * 0.8;
            sparks.add(Spark { at, vel: Vec3::Y * 1.4, color: Vec3::new(1.4, 0.5, 0.1), size: 0.06, life: 0.5, ..default() });
        }
    }
    for (p, _) in &hall.webs {
        easel.put_light("web", Transform::from_xyz(p.x, 0.02, p.y), Paint::Own);
    }
    if hall.keeper == 5 && hall.stage != Stage::Quiet {
        let way = crate::hall::drag(hall, me.at.xz(), now);
        for _ in 0..2 {
            let at = Vec3::new(sparks.rng.range(-16.0, 16.0), 0.06, sparks.rng.range(-16.0, 16.0));
            sparks.add(Spark { at, vel: Vec3::new(way.x, 0.0, way.y) * 1.6, color: Vec3::new(0.2, 0.7, 0.7), size: 0.03, life: 0.9, drag: 0.0, tail: 0.25, ..default() });
        }
    }
    if hall.keeper == 7 {
        let blow = (crate::hall::wind(7, now + 1.0) - crate::hall::wind(7, now)) * 60.0;
        for _ in 0..2 {
            let at = Vec3::new(sparks.rng.range(-16.0, 16.0), sparks.rng.range(0.3, 4.0), sparks.rng.range(-16.0, 16.0));
            sparks.add(Spark { at, vel: Vec3::new(blow.x, 0.0, blow.y) * 4.0, color: Vec3::splat(0.35), size: 0.014, life: 0.8, drag: 0.0, tail: 0.14, ..default() });
        }
    }
    // ---- Friends ----------------------------------------------------------------------------
    for (id, p) in &r.others {
        let robe = room.color(*id);
        let mut at = Transform::from_translation(p.at).with_rotation(Quat::from_rotation_y(p.yaw));
        if p.down {
            at = at * Transform::from_xyz(0.0, 0.3, 0.0).with_rotation(Quat::from_rotation_x(1.35));
        }
        easel.put("friend", at, Paint::Tint(robe));
        if !p.down {
            let hold = if p.ward { Vec3::new(0.0, 1.35, -0.65) } else { Vec3::new(-0.35, 1.15, -0.45) };
            easel.put("mirror", at * Transform::from_translation(hold).with_scale(Vec3::splat(if p.ward { 1.7 } else { 1.0 })), Paint::Own);
        }
        easel.lamp(p.at + Vec3::Y * 2.2, robe, 70.0, 5.0);
    }
    for (id, place, k) in &hall.down {
        let at = r.others.iter().find(|o| o.0 == *id).map_or(*place, |o| o.1.at.xz());
        easel.put_light("ring", Transform::from_xyz(at.x, 0.05, at.y).with_scale(Vec3::splat(crate::hall::NEAR)), Paint::Light(PALE * (0.8 + (t * 4.0).sin() * 0.3)));
        easel.put_light("ring", Transform::from_xyz(at.x, 0.07, at.y).with_scale(Vec3::splat(crate::hall::NEAR * k.max(0.01))), Paint::Light(PALE * 3.0));
    }
    // ---- Glass to choose from -----------------------------------------------------------------
    let looked = pointed(&r);
    for (n, pane) in me.offer.iter().enumerate() {
        let at = panes_at(n);
        let hue = Vec3::from(sky_hue(*pane as usize));
        let on = looked == Some(n);
        let stand = facing(at, Vec3::new(at.x, 0.0, at.z)).with_scale(Vec3::splat(if on { 1.08 } else { 1.0 }));
        easel.put("pane", stand, Paint::Own);
        easel.put_light("cube", stand * Transform::from_scale(Vec3::new(1.16, 2.22, 0.03)), Paint::Haze(hue * if on { 0.9 } else { 0.35 }));
        easel.put_light("gem", stand * Transform::from_xyz(0.0, 0.25, 0.08).with_rotation(Quat::from_rotation_y(t)).with_scale(Vec3::new(0.22, 0.3, 0.22)), Paint::Light(hue * if on { 5.0 } else { 2.0 }));
        easel.lamp(at + Vec3::new(0.0, 0.3, 0.8), hue, if on { 1000.0 } else { 450.0 }, 7.0);
        if let Some(q) = hud.find(&eye, easel.fov, at + Vec3::Y * 1.75) {
            let (name, _) = pane.told();
            hud.loud(At::Share(q), Vec2::ZERO, if on { 26.0 } else { 19.0 }, if on { Vec3::ONE } else { hue }, name);
        }
    }
    let _ = s.out;
    crate::board::show(s_board(s, dt), &r, &room, &mut hud, &settings, &menu, &easel, looked);
}

pub fn sky_hue(n: usize) -> [f32; 3] {
    let h = n as f32 * 0.381_966 * TAU;
    [0.55 + 0.45 * h.sin(), 0.55 + 0.45 * (h + 2.1).sin(), 0.55 + 0.45 * (h + 4.2).sin()]
}

/// The mirror in your hand, and the glass of the ward before you.
fn hand(s: &mut Scene, r: &Round, easel: &mut Easel, t: f32, settings: &Settings) {
    let me = &r.me;
    let up = me.ward || me.window > 0.0;
    s.raise += (up as u8 as f32 - s.raise) * 0.45;
    let eye = easel.eye;
    let e = s.raise;
    let sway = Vec3::new((s.bob).sin() * 0.012, (s.bob * 2.0).cos() * 0.01, 0.0);
    let rest = Vec3::new(-0.4, -0.3, -0.62);
    let raised = Vec3::new(-0.2, -0.2, -0.56 - s.parry * 0.14);
    let at = rest.lerp(raised, e) + sway + Vec3::Y * if me.down { -0.4 } else { 0.0 };
    let side = if settings.on("hand") { -1.0 } else { 1.0 };
    let at = at * Vec3::new(side, 1.0, 1.0);
    let turned = Quat::from_euler(EulerRot::YXZ, 0.55 * (1.0 - e) * side, -0.12, (0.3 * (1.0 - e) - 0.08) * side);
    let light = me.light / 100.0;
    let shine = if me.broken { Vec3::new(0.5, 0.2, 0.2) } else { Vec3::splat(0.7 + light * 0.5 + s.parry * 3.0) };
    easel.put_light("mirror", eye * Transform::from_translation(at).with_rotation(turned).with_scale(Vec3::splat(0.62)), Paint::Tint(shine));
    // How much light is left, in the glass itself.
    let glass = eye * Transform::from_translation(at + Vec3::Z * 0.014).with_rotation(turned);
    easel.put_light("glass", glass.with_scale(Vec3::splat(0.105 * light.max(0.02))), Paint::Light(if me.broken { RED * 0.6 } else if s.parry > 0.2 { Vec3::new(4.0, 5.0, 6.0) } else { Vec3::new(0.12, 0.2, 0.3) * (0.7 + (t * 2.0).sin() * 0.08) }));
    let glass = settings.get("ward_glass");
    if e > 0.05 && glass > 0.0 {
        let wide = 0.42 * me.cover() / 1.4;
        let front = eye * Transform::from_xyz(0.0, -0.02, -0.75);
        let c = if me.window > 0.0 { Vec3::new(0.35, 0.5, 0.7) } else { Vec3::new(0.05, 0.09, 0.14) };
        easel.put_light("glass", front.with_scale(Vec3::new(wide, wide * 0.92, 1.0)), Paint::Haze(c * e * 0.14 * glass));
        let rim = front.rotation * Quat::from_rotation_x(PI * 0.5);
        easel.put_light("rim", Transform { translation: front.translation, rotation: rim, scale: Vec3::new(wide, 0.2, wide * 0.92) }, Paint::Light((if me.window > 0.0 { Vec3::new(3.0, 4.0, 5.0) } else { PALE * (0.3 + light) }) * e * glass));
    }
}

/// Everything that just happened, for the eyes.
fn happen(s: &mut Scene, r: &Round, sparks: &mut Sparks, hud: &mut Hud, room: &Room, easel: &mut Easel) {
    for fx in &r.fx {
        match *fx {
            Fx::Parry(p, tone) => {
                let c = if tone == Tone::Gold { GOLD } else { PALE };
                s.parry = 1.0;
                s.kick = 1.0;
                sparks.flash(p, c * 4.0, 0.5, 0.12);
                sparks.burst(p, c * 3.0, 26, 9.0);
                sparks.hoop(p, r.me.aim(), c * 2.0, 1.3, 0.25);
                easel.lamp(p, c, 900.0, 12.0);
            }
            Fx::Ward(p) => {
                s.parry = s.parry.max(0.4);
                sparks.burst(p, GOLD * 2.0, 10, 5.0);
            }
            Fx::Through(p) => sparks.burst(p, RED * 2.0, 18, 5.0),
            Fx::Hurt => {
                (s.shake, s.hurt) = (1.4, 1.0);
                hud.flash(RED, 0.5);
            }
            Fx::Fell => hud.toast("YOU HAVE FALLEN", RED),
            Fx::Broken => {
                sparks.burst(r.me.eye() + r.me.aim() * 0.8, PALE * 1.5, 40, 4.0);
                hud.toast("THE WARD BROKE", RED);
            }
            Fx::Dash => s.kick = 0.5,
            Fx::Flare(p) => {
                hud.flash(Vec3::new(1.0, 0.9, 0.7), 0.7);
                s.shake = 0.8;
                for i in 0..4 {
                    sparks.hoop(p - Vec3::Y * (0.4 + i as f32 * 0.3), Vec3::Y, GOLD * 2.5, FLARE * (1.0 - i as f32 * 0.12), 0.5);
                }
                sparks.burst(p, GOLD * 3.0, 80, 16.0);
            }
            Fx::Struck(p, big) => {
                s.struck = 1.0;
                sparks.flash(p, PALE * 3.0, if big { 1.3 } else { 0.7 }, 0.14);
                sparks.burst(p, PALE * 2.0, if big { 34 } else { 14 }, 10.0);
            }
            Fx::Cut(p) => sparks.burst(p, PALE * 3.0, 40, 12.0),
            Fx::Burst(p) => {
                sparks.flash(p, RED * 3.0, 0.7, 0.15);
                sparks.burst(p, RED * 2.0, 12, 5.0);
            }
            Fx::Splash(p) => sparks.spray(p, Vec3::Y, Vec3::new(1.8, 0.6, 0.12), 16, 5.0, 0.5),
            Fx::Whiz(_) | Fx::Miss | Fx::Jump | Fx::Land | Fx::Ready | Fx::Up => {}
        }
    }
    let k = r.hall.keeper;
    let play = &plays()[k as usize % 18];
    for n in &r.news {
        match n {
            News::Stage(Stage::Lights) => s.title = Some((HALLS[k as usize % 18].4.into(), "PUT OUT THE LESSER LIGHTS".into(), 4.0)),
            News::Stage(Stage::Keeper) => s.title = Some((play.name.into(), play.about.into(), 4.5)),
            News::Stage(Stage::Quiet) => s.title = Some(("A QUIET ROOM".into(), "LOOK AT A PANE AND PRESS WARD TO TAKE IT".into(), 4.0)),
            News::Stage(Stage::Won) => s.title = Some(("THE LAMPS ARE LIT".into(), "".into(), 5.0)),
            News::Stage(Stage::Lost) => s.title = Some(("THE HALL GOES DARK".into(), "".into(), 5.0)),
            News::Phase(p) => {
                s.shake = 1.0;
                let last = *p as usize + 1 == play.phases.len();
                s.title = Some((play.phases.get(*p as usize).map_or("", |p| p.name).into(), if last { "ITS LAST STAND" } else { "" }.into(), 2.6));
                let at = r.hall.boss.place(r.now);
                sparks.blast(Vec3::new(at.x, 1.9, at.y), color_of(k), 2.4);
            }
            News::Reel => {
                hud.toast("IT REELS! EVERYTHING COUNTS DOUBLE", GOLD);
                s.shake = 0.7;
            }
            News::Turned(p) => sparks.burst(Vec3::new(p.x, 1.8, p.y), PALE * 3.0, 30, 9.0),
            News::Struck { what, at, by, harm } => {
                let open = *what == Mark::Keeper && r.hall.boss.open();
                let c = if *by == room.me { if open { GOLD } else { Vec3::ONE } } else { room.color(*by) };
                let jitter = sparks.way() * 0.5;
                s.marks.push((Vec3::new(at.x, 3.0, at.y) + jitter, 0.9, format!("{:.0}", harm * 10.0), c));
            }
            News::Out { what, at } => {
                let c = color_of(k);
                let p = Vec3::new(at.x, 1.6, at.y);
                sparks.blast(p, c, if *what == Mark::Keeper { 4.0 } else { 0.9 });
                if *what == Mark::Keeper {
                    s.shake = 1.6;
                    hud.flash(c, 0.7);
                    s.title = Some((format!("{} IS OUT", play.name), "".into(), 3.0));
                }
            }
            News::Took { by, at, back: true, .. } if *by != room.me => sparks.burst(*at, PALE * 2.0, 12, 6.0),
            News::Flare(by, p) if *by != room.me => sparks.hoop(*p - Vec3::Y * 0.6, Vec3::Y, GOLD * 2.0, FLARE, 0.5),
            News::Fell(id) if *id != room.me => hud.toast(format!("{} HAS FALLEN. STAND BY THEM", room.name(*id)), RED),
            News::Up(id, by) if *id != *by => hud.toast(format!("{} IS UP AGAIN", room.name(*id)), PALE),
            _ => {}
        }
    }
}

/// What the numbers need of the scene.
pub struct Board<'a> {
    pub title: &'a Option<(String, String, f32)>,
    pub marks: &'a [(Vec3, f32, String, Vec3)],
    pub hurt: f32,
    pub parry: f32,
    pub time: f32,
}

fn s_board(s: &mut Scene, dt: f32) -> Board<'_> {
    if let Some((_, _, left)) = &mut s.title {
        *left -= dt;
        if *left <= 0.0 {
            s.title = None;
        }
    }
    s.marks.retain_mut(|m| {
        m.0.y += dt * 1.4;
        m.1 -= dt;
        m.1 > 0.0
    });
    Board { title: &s.title, marks: &s.marks, hurt: s.hurt, parry: s.parry, time: s.time }
}

/// Off-screen threats, for [`crate::board`]: which way around the screen, and how near.
pub fn threats(r: &Round) -> Vec<(f32, f32, Tone)> {
    let me = &r.me;
    let here = me.at.xz();
    let mut out: Vec<(f32, f32, Tone)> = Vec::new();
    for (s, p) in &me.flying {
        let next = s.place(s.age(r.now) + 3.0).xz();
        let v = (next - p.xz()) / 3.0 * 60.0;
        let off = p.xz() - here;
        let when = -off.dot(v) / v.length_squared().max(0.01);
        if !(0.0..1.1).contains(&when) || (off + v * when).length() > 1.1 {
            continue;
        }
        // (Yaw 0 looks along -Z.)
        let side = turn(me.yaw, (-off.x).atan2(-off.y));
        if side.abs() > 0.75 {
            out.push((side, 1.0 - when / 1.1, s.tone));
        }
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.truncate(6);
    out
}

pub const MODE_NAMES: fn(Mode) -> &'static str = |m| match m {
    Mode::Lamps => "THE LAMPS",
    Mode::EveryOne => "EVERY ONE",
    Mode::Endless => "ENDLESS",
    Mode::Practice => "PRACTICE",
};
pub const PHASE_LINES: [f32; 4] = LINES;
pub const TIP: Do = WARD;

/// The first keeper, for the shelf with all the games.
pub fn portrait(easel: &mut Easel) {
    shapes(easel);
    draw_keeper(easel, 0, Transform::default(), 0.35, Vec3::ONE, 0.0);
}

/// What it throws, in a ring of this radius.
pub fn shards_portrait(easel: &mut Easel, radius: f32) {
    shapes(easel);
    for (i, (_, p)) in around(9).enumerate() {
        easel.put(if i % 3 == 0 { "red" } else { "gold" }, Transform::from_translation(p * radius), Paint::Own);
    }
}
