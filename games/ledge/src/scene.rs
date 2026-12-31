//! What a run looks like: the city, the roofs, his own hands, the others, and the weather.

use crate::{
    hours,
    race::{Mode, Plan, deadline},
    round::Round,
    runner::{Bot, Fx, LOW, Pose, Runner, TALL},
    way::{AWNING, DISTRICTS, GIRDER_TOP, Kind, Roof, UNDER, VENT, Way, What, dir, lay, right},
};
use bevy::math::Vec3Swizzles;
use oz_arcade::{
    easel::{Surface, facing, turn},
    prelude::*,
    sparks::Spark,
};
use oz_arcade::robot::{self, Piece, Stance};
use oz_core::{
    rng::Rng,
    robot::{ARM, face},
};
use std::{collections::HashMap, f32::consts::{PI, TAU}};

const GOLD: Vec3 = Vec3::new(1.0, 0.75, 0.2);
/// Radians of a stride for each metre: half a turn is one step.
pub const STRIDE: f32 = 2.05;
const STREET: f32 = -62.0;
/// Roofs built in one piece, and how many pieces ahead.
const PIECE: usize = 5;
const AHEAD: usize = 6;

fn v3(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

struct Style {
    wall: Surface,
    wall_ink: Vec3,
    top: Surface,
    top_ink: Vec3,
    glass: Vec3,
    /// Width and height of a window, and how far apart they are.
    pane: Vec2,
    grid: Vec2,
}

fn style(district: u8, seed: u32) -> Style {
    let v = Vec3::new;
    let odd = seed.is_multiple_of(3);
    let (wall, wall_ink, top, top_ink, glass, pane, grid) = match district % 6 {
        0 => (Surface::Panel, v(0.34, 0.46, 0.56), Surface::Panel, v(0.44, 0.52, 0.58), v(0.10, 0.24, 0.34), Vec2::new(2.3, 2.7), Vec2::new(2.6, 3.3)),
        1 => (Surface::Sheet, v(0.40, 0.44, 0.50), Surface::Tread, v(0.36, 0.40, 0.46), v(0.08, 0.16, 0.24), Vec2::new(3.4, 1.4), Vec2::new(4.0, 3.2)),
        2 => (Surface::Brick, v(0.52, 0.26, 0.18), Surface::Concrete, v(0.46, 0.40, 0.36), v(0.07, 0.09, 0.12), Vec2::new(1.1, 1.8), Vec2::new(2.5, 3.3)),
        3 => (Surface::Sandstone, v(0.58, 0.50, 0.38), Surface::Stone, v(0.48, 0.44, 0.38), v(0.08, 0.09, 0.10), Vec2::new(1.2, 2.2), Vec2::new(2.8, 3.8)),
        4 => (Surface::Corroded, v(0.55, 0.36, 0.20), Surface::Planks, v(0.50, 0.38, 0.24), v(0.05, 0.06, 0.08), Vec2::new(2.2, 1.8), Vec2::new(4.2, 3.6)),
        _ => (Surface::Tiles, v(0.20, 0.23, 0.32), Surface::Tiles, v(0.34, 0.36, 0.44), v(0.10, 0.16, 0.28), Vec2::new(1.5, 2.9), Vec2::new(1.9, 3.5)),
    };
    let k = 0.82 + (seed / 7 % 10) as f32 * 0.035;
    if odd && district != 0 {
        return Style { wall: Surface::Concrete, wall_ink: v(0.46, 0.45, 0.43) * k, top: Surface::Concrete, top_ink: v(0.42, 0.42, 0.42) * k, glass, pane, grid };
    }
    Style { wall, wall_ink: wall_ink * k, top, top_ink: top_ink * k, glass, pane, grid }
}

/// A house from its top down, with windows. `rows` of them, no more: haze hides the rest.
fn house(s: &mut Sculpt, at: Vec3, yaw: f32, half: Vec2, look: &Style, hour: u8, rows: usize, rng: &mut Rng) {
    let turned = Quat::from_rotation_y(yaw);
    let place = Transform::from_translation(at).with_rotation(turned);
    let deep = at.y - STREET;
    s.of(look.wall).block_at(place * Transform::from_xyz(0.0, -deep * 0.5 - 0.15, 0.0), Vec3::new(half.x * 2.0, deep - 0.3, half.y * 2.0), look.wall_ink);
    let (chance, power) = hours::lit(hour);
    for side in 0..4 {
        let turned = place * Transform::from_rotation(Quat::from_rotation_y(side as f32 * PI * 0.5));
        let (wide, out) = if side % 2 == 0 { (half.x, half.y) } else { (half.y, half.x) };
        let n = ((wide * 2.0 - 0.8) / look.grid.x).floor() as usize;
        for row in 0..rows {
            let y = -1.3 - look.pane.y * 0.5 - row as f32 * look.grid.y;
            if at.y + y < STREET + 3.0 {
                break;
            }
            for col in 0..n {
                let x = (col as f32 - (n as f32 - 1.0) * 0.5) * look.grid.x;
                let (w, h) = (look.pane.x * 0.5, look.pane.y * 0.5);
                let c = |a: f32, b: f32| turned.transform_point(Vec3::new(x + a, y + b, -out - 0.012));
                let corners = [c(-w, -h), c(-w, h), c(w, h), c(w, -h)];
                if rng.chance(chance) {
                    let warm = [Vec3::new(1.0, 0.72, 0.36), Vec3::new(1.0, 0.84, 0.6), Vec3::new(0.7, 0.86, 1.0)][rng.below(3)];
                    s.glow(power * rng.range(0.35, 1.0)).plate(&corners, warm);
                    s.plain();
                } else {
                    s.plain().plate(&corners, look.glass * rng.range(0.7, 1.3));
                }
            }
        }
    }
}

/// Everything about one roof that never moves.
fn roof(s: &mut Sculpt, r: &Roof, hour: u8) {
    let mut rng = Rng::new(r.seed as u64);
    let look = style(r.district, r.seed);
    let place = Transform::from_translation(r.at).with_rotation(Quat::from_rotation_y(r.yaw));
    let (w, l) = (r.half.x, r.half.y);
    if r.kind == Kind::Roof {
        house(s, r.at, r.yaw, r.half, &look, hour, 9, &mut rng);
        s.of(look.top).block_at(place * Transform::from_xyz(0.0, -0.15, 0.0), Vec3::new(w * 2.0 + 0.3, 0.3, l * 2.0 + 0.3), look.top_ink);
    }
    if !matches!(r.kind, Kind::Roof) {
        return;
    }
    // The last metre and a half, painted: where a jump pays.
    s.plain();
    for (_, exit, yaw) in &r.next {
        let side = place.rotation.inverse() * v3(dir(*yaw), 0.0);
        let along = side.z.abs() > 0.7;
        let e = r.local(*exit);
        // (Local z runs against the way.)
        let (mid, wide) = if along { (Vec3::new(if r.next.len() > 1 { e.x } else { 0.0 }, 0.006, -e.y), if r.next.len() > 1 { 7.0 } else { w * 2.0 }) } else { (Vec3::new(e.x, 0.006, -e.y), l * 2.0) };
        let back = -side;
        let mut stripe = |d: f32, deep: f32, ink: Vec3| {
            let size = if along { Vec3::new(wide, 0.012, deep) } else { Vec3::new(deep, 0.012, wide) };
            s.block_at(place * Transform::from_translation(mid + back * d), size, ink);
        };
        stripe(0.16, 0.32, Vec3::new(0.9, 0.62, 0.10));
        stripe(1.5, 0.07, Vec3::new(0.85, 0.82, 0.74));
    }
    // Things across the way.
    for (what, z) in &r.things {
        let p = |x: f32, y: f32, dz: f32| place * Transform::from_xyz(x, y, -z + dz);
        match what {
            What::Vent => {
                s.of(Surface::Sheet).block_at(p(0.0, VENT * 0.5, 0.0), Vec3::new(w * 2.0 - 0.2, VENT - 0.06, 0.8), Vec3::new(0.72, 0.09, 0.07));
                s.plain().block_at(p(0.0, VENT - 0.02, 0.0), Vec3::new(w * 2.0 - 0.1, 0.05, 0.9), Vec3::new(0.85, 0.16, 0.1));
                for i in 0..(w * 1.6) as i32 {
                    s.block_at(p(i as f32 * 1.2 - w + 1.0, 0.38, 0.41), Vec3::new(0.7, 0.4, 0.03), Vec3::splat(0.03));
                }
            }
            What::Girder => {
                let y = (UNDER + GIRDER_TOP) * 0.5;
                s.of(Surface::Panel);
                for x in [-w + 0.12, w - 0.12] {
                    s.block_at(p(x, GIRDER_TOP * 0.5, 0.0), Vec3::new(0.24, GIRDER_TOP, 0.5), Vec3::new(0.22, 0.22, 0.25));
                }
                s.plain();
                for dy in [UNDER + 0.17, GIRDER_TOP - 0.17] {
                    s.block_at(p(0.0, dy, 0.0), Vec3::new(w * 2.0, 0.24, 0.6), Vec3::new(0.12, 0.12, 0.13));
                }
                // Striped, so nobody can say they did not see it.
                let n = (w * 2.0 / 0.8) as i32;
                for i in 0..n {
                    let x = (i as f32 + 0.5) * 0.8 - n as f32 * 0.4;
                    let ink = if i % 2 == 0 { Vec3::new(1.0, 0.72, 0.05) } else { Vec3::splat(0.03) };
                    s.block_at(p(x, y, 0.0), Vec3::new(0.8, GIRDER_TOP - UNDER - 0.5, 0.36), ink);
                }
                s.glow(2.0);
                for x in [-w * 0.6, 0.0, w * 0.6] {
                    s.block_at(p(x, UNDER + 0.03, 0.3), Vec3::new(0.5, 0.05, 0.05), Vec3::new(1.0, 0.2, 0.1));
                }
                s.plain();
            }
            What::Awning => {
                s.of(Surface::Fabric);
                let n = (w * 2.0 / 0.9) as i32;
                for i in 0..n {
                    let x = (i as f32 + 0.5) * (w * 2.0 / n as f32) - w;
                    let ink = if i % 2 == 0 { Vec3::new(0.80, 0.08, 0.10) } else { Vec3::new(0.92, 0.9, 0.84) };
                    s.block_at(p(x, 0.16, 0.0), Vec3::new(w * 2.0 / n as f32, 0.08, AWNING * 2.0), ink);
                }
                s.glow(1.4).block_at(p(0.0, 0.22, -AWNING), Vec3::new(w * 2.0, 0.05, 0.08), GOLD);
                s.plain();
            }
            What::Door => {
                s.of(Surface::Tiles).block_at(p(0.0, 3.5, -2.1), Vec3::new(w * 2.0, 7.0, 3.2), Vec3::new(0.24, 0.27, 0.36));
                s.plain().block_at(p(0.0, 7.1, -2.1), Vec3::new(w * 2.0 + 0.6, 0.3, 3.8), Vec3::new(0.6, 0.45, 0.2));
                s.block_at(p(0.0, 1.5, -0.46), Vec3::new(3.4, 3.1, 0.12), Vec3::new(0.55, 0.42, 0.18));
                s.glow(2.4).block_at(p(-0.72, 1.4, -0.40), Vec3::new(1.36, 2.7, 0.06), Vec3::new(1.0, 0.86, 0.6)).block_at(p(0.72, 1.4, -0.40), Vec3::new(1.36, 2.7, 0.06), Vec3::new(1.0, 0.86, 0.6));
                // A clock over it: it is nine.
                s.plain().rod(p(0.0, 4.9, -0.52).translation, p(0.0, 4.9, -0.34).translation, 1.0, 1.0, Vec3::new(0.9, 0.88, 0.8));
                s.block_at(p(0.0, 5.25, -0.30), Vec3::new(0.09, 0.75, 0.05), Vec3::splat(0.03)).block_at(p(-0.25, 4.9, -0.30), Vec3::new(0.55, 0.11, 0.05), Vec3::splat(0.03));
                s.glow(2.0);
                for x in [-5.2, -3.4, 3.4, 5.2] {
                    s.block_at(p(x, 2.6, -0.46), Vec3::new(1.2, 3.8, 0.05), Vec3::new(0.7, 0.8, 1.0));
                }
                s.plain();
            }
        }
    }
    // What stands about, at the sides, out of the way.
    let n = if w > 4.4 { 2 } else { 1 };
    for i in 0..n {
        let x = (w - 0.75) * if i == 0 { 1.0 } else { -1.0 } * if rng.chance(0.5) { 1.0 } else { -1.0 };
        let z = rng.range(-l * 0.6, l * 0.7);
        let t = |x2: f32, y: f32, z2: f32| place * Transform::from_xyz(x + x2, y, z + z2);
        let at = |x2: f32, y: f32, z2: f32| t(x2, y, z2).translation;
        match rng.below(8) {
            0 => {
                for (a, b) in [(-0.4, -0.4), (0.4, -0.4), (-0.4, 0.4), (0.4, 0.4)] {
                    s.rod(at(a, 0.0, b), at(a, 1.1, b), 0.05, 0.05, Vec3::splat(0.12));
                }
                s.of(Surface::Planks).rod(at(0.0, 1.1, 0.0), at(0.0, 2.7, 0.0), 0.68, 0.68, Vec3::new(0.42, 0.28, 0.17)).plain().rod(at(0.0, 2.7, 0.0), at(0.0, 3.3, 0.0), 0.78, 0.04, Vec3::new(0.25, 0.2, 0.17));
            }
            1 => {
                s.of(Surface::Sheet).block_at(t(0.0, 0.5, 0.0), Vec3::new(1.2, 1.0, 1.6), Vec3::new(0.6, 0.62, 0.62)).plain().rod(at(0.0, 1.0, 0.0), at(0.0, 1.08, 0.0), 0.48, 0.48, Vec3::splat(0.05));
            }
            2 => {
                s.rod(at(0.0, 0.0, 0.0), at(0.0, 4.6, 0.0), 0.05, 0.03, Vec3::splat(0.25));
                for y in [2.6, 3.3, 4.0] {
                    s.rod(at(-0.6, y, 0.0), at(0.6, y, 0.0), 0.02, 0.02, Vec3::splat(0.3));
                }
                s.glow(4.0).ball(at(0.0, 4.65, 0.0), Vec3::splat(0.07), Vec3::new(1.0, 0.15, 0.1)).plain();
            }
            3 => {
                s.of(Surface::Brick).block_at(t(0.0, 0.9, 0.0), Vec3::new(0.8, 1.8, 0.8), Vec3::new(0.48, 0.24, 0.17)).plain().rod(at(0.0, 1.8, 0.0), at(0.0, 2.2, 0.0), 0.2, 0.17, Vec3::new(0.5, 0.25, 0.14));
            }
            4 => {
                s.plain().block_at(t(0.0, 0.22, 0.0), Vec3::new(1.2, 0.44, 2.4), Vec3::splat(0.2)).glow(1.3).block_at(t(0.0, 0.46, 0.0), Vec3::new(1.0, 0.05, 2.2), Vec3::new(1.0, 0.85, 0.6)).plain();
            }
            5 => {
                s.of(Surface::Planks).block_at(t(0.0, 0.25, 0.0), Vec3::new(0.9, 0.5, 2.2), Vec3::new(0.35, 0.22, 0.13)).of(Surface::Foliage);
                for j in 0..4 {
                    s.ball(at(0.0, 0.75, j as f32 * 0.5 - 0.75), Vec3::splat(0.36 + (j % 2) as f32 * 0.12), Vec3::new(0.16, 0.36, 0.12));
                }
                s.plain();
            }
            6 => {
                // Washing.
                s.rod(at(0.0, 0.0, -1.6), at(0.0, 2.0, -1.6), 0.04, 0.04, Vec3::splat(0.3)).rod(at(0.0, 0.0, 1.6), at(0.0, 2.0, 1.6), 0.04, 0.04, Vec3::splat(0.3)).rod(at(0.0, 1.95, -1.6), at(0.0, 1.95, 1.6), 0.012, 0.012, Vec3::splat(0.6)).of(Surface::Fabric);
                for (j, ink) in [Vec3::new(0.85, 0.85, 0.88), Vec3::new(0.3, 0.5, 0.8), Vec3::new(0.8, 0.3, 0.3)].into_iter().enumerate() {
                    s.block_at(t(0.0, 1.45, j as f32 - 1.0), Vec3::new(0.03, 0.95, 0.75), ink);
                }
                s.plain();
            }
            _ => {
                // A sign on its frame, looking at whoever comes.
                let side = x.signum();
                for dx in [-0.9, 0.9] {
                    s.rod(at(side * 1.6 + dx, -0.6, 0.0), at(side * 1.6 + dx, 3.0, 0.0), 0.06, 0.06, Vec3::splat(0.15));
                }
                let ink = [Vec3::new(1.0, 0.35, 0.3), Vec3::new(0.3, 0.8, 1.0), Vec3::new(1.0, 0.8, 0.3), Vec3::new(0.6, 1.0, 0.5)][rng.below(4)];
                s.block_at(t(side * 1.6, 3.2, 0.0), Vec3::new(3.4, 2.0, 0.16), Vec3::splat(0.05)).glow(1.5);
                for k in 0..3 {
                    s.block_at(t(side * 1.6 - 0.2 * k as f32, 3.8 - k as f32 * 0.55, 0.1), Vec3::new(2.8 - k as f32 * 0.7, 0.26, 0.04), ink);
                }
                s.plain();
            }
        }
    }
}

/// The town beside and below a few roofs.
fn town(s: &mut Sculpt, way: &Way, from: usize, hour: u8, seed: u64) {
    let mut rng = Rng::new(seed ^ (from as u64 * 7_919));
    let end = (from + PIECE).min(way.roofs.len());
    let near = &way.roofs[from.saturating_sub(12)..(end + 14).min(way.roofs.len())];
    for r in &way.roofs[from..end] {
        if r.low {
            continue;
        }
        for side in [-1.0, 1.0] {
            for ring in 0..3 {
                if ring == 2 && !rng.chance(0.6) {
                    continue;
                }
                let half = Vec2::new(rng.range(6.0, 11.0), rng.range(6.0, 11.0)) * (1.0 + ring as f32 * 0.45);
                let far = [24.0, 52.0, 105.0][ring] + rng.range(-3.0, 16.0);
                let p = r.at.xz() + right(r.yaw) * side * far + dir(r.yaw) * rng.range(-8.0, 8.0);
                let clear = half.length() + 3.0;
                if near.iter().any(|o| (o.at.xz() - p).length() < clear + o.half.length()) {
                    continue;
                }
                let up = [rng.range(-20.0, 9.0), rng.range(-14.0, 30.0), rng.range(5.0, 70.0)][ring];
                let look = style(if rng.chance(0.7) { r.district } else { rng.below(6) as u8 }, rng.next_u64() as u32);
                // (Windows of far houses are few and large: they are only a glimmer.)
                let look = if ring > 0 { Style { grid: look.grid * (1.0 + ring as f32 * 0.7), pane: look.pane * (1.0 + ring as f32 * 0.6), ..look } } else { look };
                let at = v3(p, r.at.y + up);
                let yaw = r.yaw + rng.range(-0.25, 0.25);
                house(s, at, yaw, half, &look, hour, [9, 9, 12][ring], &mut rng);
                let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
                s.of(look.top).block_at(place * Transform::from_xyz(0.0, -0.1, 0.0), Vec3::new(half.x * 2.0 + 0.5, 0.4, half.y * 2.0 + 0.5), look.top_ink);
                s.block_at(place * Transform::from_xyz(half.x * 0.3, 1.4, half.y * 0.2), Vec3::new(half.x * 0.8, 3.0, half.y * 0.7), look.wall_ink * 0.9).plain();
                if ring == 2 || rng.chance(0.3) {
                    let top = place.transform_point(Vec3::new(0.0, 0.0, 0.0));
                    s.rod(top, top + Vec3::Y * 12.0, 0.25, 0.05, Vec3::splat(0.2)).glow(5.0).ball(top + Vec3::Y * 12.0, Vec3::splat(0.3), Vec3::new(1.0, 0.12, 0.08)).plain();
                }
            }
        }
        // The street under the gap in front of it, and the one along the way.
        let place = Transform::from_translation(v3(r.world(Vec2::new(0.0, -r.half.y - 2.0)), STREET)).with_rotation(Quat::from_rotation_y(r.yaw));
        s.of(Surface::Asphalt).block_at(place * Transform::from_xyz(0.0, -0.2 - (from % 7) as f32 * 0.01, 0.0), Vec3::new(260.0, 0.3, 30.0), Vec3::splat(0.05)).plain();
        let (_, power) = hours::lit(hour);
        if power > 0.0 {
            s.glow(1.6 * power);
            for i in 0..14 {
                let x = i as f32 * 17.0 - 119.0;
                s.block_at(place * Transform::from_xyz(x, 6.0, 4.0), Vec3::new(1.4, 0.3, 0.5), Vec3::new(1.0, 0.7, 0.36));
            }
            s.plain();
        }
    }
}

fn shapes(easel: &mut Easel) {
    let make = |f: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        f(&mut s);
        s
    };
    let steel = Vec3::splat(0.32);
    // Platforms that move, one metre square, to be stretched.
    easel.shape("cradle", make(&|s| {
        s.of(Surface::Tread).block(Vec3::Y * -0.1, Vec3::new(1.0, 0.2, 1.0), Vec3::new(0.75, 0.55, 0.12)).plain();
        for x in [-0.49, 0.49] {
            s.block(Vec3::new(x, 0.5, 0.0), Vec3::new(0.012, 0.05, 1.0), steel);
            for z in [-0.48, 0.0, 0.48] {
                s.block(Vec3::new(x, 0.25, z), Vec3::new(0.012, 0.5, 0.02), steel);
            }
        }
    }));
    easel.shape("loose", make(&|s| {
        s.of(Surface::Stone).block(Vec3::Y * -0.3, Vec3::new(1.0, 0.6, 1.0), Vec3::new(0.5, 0.45, 0.38)).block(Vec3::Y * -0.9, Vec3::new(0.8, 0.8, 0.8), Vec3::new(0.4, 0.36, 0.3)).plain();
        for (x, z, a, l) in [(-0.2, -0.3, 0.6, 0.5), (0.1, -0.1, -0.5, 0.6), (-0.1, 0.25, 0.3, 0.7), (0.3, 0.3, 1.2, 0.4), (0.25, -0.32, 0.1, 0.4)] {
            s.block_at(Transform::from_xyz(x, 0.003, z).with_rotation(Quat::from_rotation_y(a)), Vec3::new(l, 0.008, 0.018), Vec3::splat(0.02));
        }
    }));
    easel.shape("slab", make(&|s| { s.of(Surface::Concrete).block(Vec3::Y * -0.25, Vec3::new(1.0, 0.5, 1.0), Vec3::new(0.55, 0.55, 0.53)).plain().block(Vec3::Y * -0.25, Vec3::new(1.01, 0.12, 1.01), Vec3::new(0.95, 0.65, 0.08)); }));
    easel.shape("paper", make(&|s| {
        s.glow(1.5).block(Vec3::ZERO, Vec3::new(0.42, 0.56, 0.015), GOLD).glow(0.25);
        for i in 0..4 {
            s.block(Vec3::new(0.0, 0.15 - i as f32 * 0.1, 0.0), Vec3::new(0.3, 0.03, 0.025), GOLD);
        }
    }));
    robot::shapes(easel);
    easel.shape("case", make(&|s| {
        s.block(Vec3::Y * -0.19, Vec3::new(0.1, 0.28, 0.42), Vec3::new(0.32, 0.17, 0.08)).block(Vec3::Y * -0.13, Vec3::new(0.105, 0.03, 0.425), Vec3::new(0.2, 0.1, 0.05)).block(Vec3::Y * -0.03, Vec3::new(0.03, 0.02, 0.14), Vec3::splat(0.05));
        for z in [-0.12, 0.12] {
            s.block(Vec3::new(0.0, -0.13, z), Vec3::new(0.112, 0.045, 0.045), GOLD);
        }
    }));
    easel.shape("bird", make(&|s| { s.ball(Vec3::ZERO, Vec3::new(0.06, 0.06, 0.13), Vec3::splat(0.4)).ball(Vec3::new(0.0, 0.05, -0.13), Vec3::splat(0.045), Vec3::splat(0.25)); }));
    easel.shape("wing", make(&|s| { s.plate(&[Vec3::new(0.02, 0.02, -0.06), Vec3::new(0.3, 0.02, 0.0), Vec3::new(0.02, 0.02, 0.09)], Vec3::splat(0.55)); }));
    easel.shape("car", make(&|s| {
        s.glow(5.0).block(Vec3::new(0.0, 0.0, -2.0), Vec3::new(2.4, 0.7, 0.3), Vec3::new(1.0, 0.95, 0.8)).block(Vec3::new(0.0, 0.0, 2.0), Vec3::new(2.4, 0.7, 0.3), Vec3::new(1.0, 0.08, 0.05));
        s.plain().block(Vec3::ZERO, Vec3::new(2.2, 1.4, 4.0), Vec3::splat(0.12));
    }));
}

#[derive(Resource, Default)]
pub struct Scene {
    made: bool,
    /// Which way stands, and how much of it.
    way: Option<(u64, u8, usize)>,
    built: usize,
    pub hour: u8,
    /// Nobody plays: he runs by himself, to be looked at.
    demo: Option<(Plan, Way, Runner, Bot, f32)>,
    pub time: f32,
    eye: f32,
    dip: f32,
    bank: f32,
    was_yaw: f32,
    shake: f32,
    flash: f32,
    /// Birds that flew up, by roof.
    flew: HashMap<u16, f32>,
    pub birds: bool,
    dropped: Option<(Vec3, Vec3, f32)>,
    cam: Vec3,
    watch: f32,
}

fn hour_of(plan: Plan, district: u8) -> u8 {
    if plan.mode == Mode::Overtime { return 3; }
    match plan.level {
        n if n < 18 => (n / 3 + [0, 3, 1][n as usize % 3] + (n / 3) * (n % 3 == 1) as u8) % 6,
        19 => district % 6,
        _ => 0,
    }
}

fn man(easel: &mut Easel, p: &Pose, color: Vec3, time: f32) {
    // (At work he turns around and waves.)
    let place = Transform::from_translation(p.at).with_rotation(Quat::from_rotation_y(p.yaw + if p.does == 5 { PI } else { 0.0 }));
    let k = (p.pace / 9.0).clamp(0.0, 1.1);
    let mut s = match p.does {
        1 => Stance::leap(p.stride % 2.0 < 1.0),
        2 => Stance::slide(),
        3 => Stance::hang((time * 6.0).sin()),
        4 => Stance::fall(time),
        5 => Stance::wave(time),
        _ => Stance::run(p.stride * STRIDE, k),
    };
    if s.face == face::SMILE && p.does < 3 {
        s.face = if p.pace >= 11.0 { face::ANGRY } else if (time * 0.4).fract() < 0.05 { face::BLINK } else { face::SMILE };
    }
    let hands = robot::draw(easel, place, &s, color);
    if p.s < 90.0 {
        easel.put("case", Transform::from_translation(hands[1].translation).with_rotation(place.rotation), Paint::Own);
    }
}

pub fn draw(mut s: ResMut<Scene>, r: Res<Round>, plan: Res<Plan>, room: Res<Room>, mut easel: ResMut<Easel>, mut sparks: ResMut<Sparks>, mut hud: ResMut<Hud>, settings: Res<Settings>, time: Res<Time>) {
    let s = &mut *s;
    let easel = &mut *easel;
    let dt = time.delta_secs().min(0.1);
    if !s.made {
        s.made = true;
        shapes(easel);
    }
    let still = room.playing() && !room.online() && room.paused;
    if !still {
        s.time += dt;
    }
    s.birds = false;
    let playing = room.playing();
    // ---- The way that stands ------------------------------------------------------------------
    if playing {
        s.demo = None;
    } else if s.demo.as_ref().is_none_or(|d| d.0 != *plan || d.2.done.is_some_and(|t| d.4 > t + 3.0)) {
        let spec = if plan.mode == Mode::Overtime { crate::race::overtime(5) } else { crate::race::spec(plan.level, crate::race::day()) };
        let way = lay(spec);
        let mut runner = Runner::new(&way, 0);
        runner.pace = 9.0;
        s.demo = Some((*plan, way, runner, Bot::new(9), 0.0));
    }
    let mut demo = s.demo.take();
    let (plan, way) = match &demo {
        Some(d) => (d.0, &d.1),
        None => (r.race.plan, &r.way),
    };
    let first = &way.roofs[0];
    let key = (way.roofs.last().map_or(0, |r| r.seed) as u64 | (first.seed as u64) << 32, first.district, way.roofs.len());
    let new = s.way != Some(key);
    if new {
        s.way = Some(key);
        s.hour = hour_of(plan, first.district);
        s.built = 0;
        s.flew.clear();
        s.dropped = None;
        easel.clear();
        sparks.clear();
        easel.air = Some(hours::air(s.hour));
        s.cam = Vec3::ZERO;
    }
    let at = demo.as_ref().map_or(r.me.last, |d| d.2.last).max(r.others.iter().map(|o| way.roofs.iter().position(|w| w.s > o.1.s).unwrap_or(0) as u16).max().filter(|_| r.out).unwrap_or(0)) as usize;
    // A piece at a time as he comes near, so a long way costs no more than a short one.
    let mut quota = if new { AHEAD } else { 1 };
    while s.built * PIECE < way.roofs.len() && s.built < at / PIECE + AHEAD && quota > 0 {
        let from = s.built * PIECE;
        let mut piece = Sculpt::new();
        for r in &way.roofs[from..(from + PIECE).min(way.roofs.len())] {
            roof(&mut piece, r, s.hour);
        }
        easel.build(piece);
        let mut piece = Sculpt::new();
        town(&mut piece, way, from, s.hour, key.0);
        easel.build(piece);
        s.built += 1;
        quota -= 1;
    }
    let t = demo.as_ref().map_or(r.t, |d| d.4);
    // ---- Who runs -------------------------------------------------------------------------------
    let mut fx = r.fx.clone();
    if let Some((_, way, me, bot, t)) = &mut demo {
        *t += dt;
        let hands = bot.hands(me, way, *t);
        fx = me.step(&hands, way, *t, dt);
    }
    let me = demo.as_ref().map_or(&r.me, |d| &d.2);
    let way = demo.as_ref().map_or(&r.way, |d| &d.1);
    moving(easel, &mut sparks, way, me, t, s.time);
    let motion = settings.get("motion");
    let here = &way.roofs[me.last as usize];
    let speed = me.vel.xz().length();
    let there = me.done.is_some() && playing;
    if demo.is_some() || r.out || there {
        // From behind and beside.
        let pose = if r.out && playing { r.others.iter().filter(|o| !r.race.out.iter().any(|x| x.0 == o.0)).map(|o| o.1).max_by(|a, b| a.s.total_cmp(&b.s)).unwrap_or(me.pose(way)) } else { me.pose(way) };
        s.watch += dt;
        let around = if there { 0.5 + (s.watch * 0.3).sin() * 0.25 } else if playing { (s.watch * 0.13).sin() * 0.7 + 0.35 } else { PI + 0.25 + (s.watch * 0.21).sin() * 0.4 };
        let back = Quat::from_rotation_y(pose.yaw + around) * Vec3::new(0.0, 0.9 + (s.watch * 0.17).sin() * 0.6, 4.3);
        let want = pose.at + Vec3::Y + back;
        if s.cam == Vec3::ZERO || s.cam.distance(want) > 30.0 {
            s.cam = want;
        }
        s.cam += (want - s.cam) * (dt * 3.0).min(1.0);
        s.cam.y = s.cam.y.max(pose.at.y + 0.6);
        // (A little to the left of him: the menu is there.)
        let look = pose.at + Vec3::Y * 1.1;
        let aside = if playing { Vec3::ZERO } else { (look - s.cam).normalize_or_zero().cross(Vec3::Y) * -1.9 };
        easel.eye = Transform::from_translation(s.cam).looking_at(look + aside, Vec3::Y);
        easel.wider = 0.0;
        easel.dim = 1.0;
        easel.lamp(s.cam + Vec3::Y, Vec3::new(1.0, 0.9, 0.78), 260.0, 11.0);
        if demo.is_some() || there {
            man(easel, &pose, room.color(room.me), s.time);
        }
    } else {
        eyes(s, easel, me, speed, motion, &settings, dt);
        own(s, easel, me, way, t, room.color(room.me));
    }
    for f in &fx {
        happen(s, *f, me, &mut sparks);
    }
    let eye = easel.eye;
    for (id, p) in &r.others {
        if playing {
            man(easel, p, room.color(*id), s.time);
        }
    }
    // ---- Paper, birds, cars, weather --------------------------------------------------------------
    if settings.on("paper") && me.done.is_none() {
        for (n, exit, yaw) in &here.next {
            let to = &way.roofs[*n as usize];
            let spot = to.world(Vec2::new(to.local(*exit).x.clamp(-to.half.x + 1.0, to.half.x - 1.0), (1.6 - to.half.y).min(0.0)));
            let top = if demo.is_some() { to.at.y } else { me.top(way, *n, t) };
            let p = v3(spot, top + 1.5 + (s.time * 2.2).sin() * 0.12);
            easel.put_light("paper", Transform::from_translation(p).with_rotation(Quat::from_rotation_y(yaw + (s.time * 1.6).sin() * 0.7)), Paint::Own);
            if sparks.rng.chance(0.2) {
                let off = sparks.way() * 0.4;
                sparks.add(Spark { at: p + off, vel: Vec3::Y * 0.5, color: GOLD, size: 0.03, life: 0.7, ..default() });
            }
        }
    }
    for (i, r) in way.roofs.iter().enumerate().skip(me.last as usize).take(4) {
        if r.seed % 4 != 1 || r.kind != Kind::Roof {
            continue;
        }
        let spot = v3(r.world(Vec2::new(r.half.x * 0.4, r.half.y * 0.3)), r.at.y);
        if !s.flew.contains_key(&(i as u16)) && spot.distance(me.at) < 11.0 {
            s.flew.insert(i as u16, s.time);
            s.birds = true;
        }
        let gone = s.flew.get(&(i as u16)).map_or(0.0, |t0| s.time - t0);
        if gone > 5.0 {
            continue;
        }
        for b in 0..6 {
            let a = b as f32 * 1.9 + r.seed as f32;
            let sit = Vec3::new(a.sin() * 1.1, 0.12, a.cos() * 1.1);
            let away = Vec3::new(a.sin(), 0.75, a.cos()) * gone * (4.0 + b as f32 * 0.6);
            let p = spot + sit + if gone > 0.0 { away } else { Vec3::ZERO };
            let place = facing(p, Vec3::new(a.sin(), 0.0, a.cos()));
            easel.put_light("bird", place, Paint::Own);
            let flap = if gone > 0.0 { (s.time * 38.0 + b as f32).sin() * 0.9 } else { 1.3 };
            easel.put_light("wing", place * Transform::from_rotation(Quat::from_rotation_z(flap)), Paint::Own);
            easel.put_light("wing", place * Transform::from_rotation(Quat::from_rotation_z(-flap)).with_scale(Vec3::new(-1.0, 1.0, 1.0)), Paint::Own);
        }
    }
    for i in 0..3 {
        let Some(r) = way.roofs.get(me.last as usize + i * 2) else { continue };
        for c in 0..6 {
            let lane = if c % 2 == 0 { 1.0 } else { -1.0 };
            let x = (s.time * (14.0 + c as f32) * lane + c as f32 * 41.0 + r.seed as f32 % 90.0).rem_euclid(240.0) - 120.0;
            let place = Transform::from_translation(v3(r.world(Vec2::new(x, -r.half.y - 2.0 + lane * 4.0)), STREET + 1.0)).with_rotation(Quat::from_rotation_y(r.yaw - lane * PI * 0.5));
            easel.put_light("car", place, Paint::Own);
        }
    }
    if s.hour == 2 {
        for _ in 0..26 {
            let off = Vec3::new(sparks.rng.range(-9.0, 9.0), sparks.rng.range(1.0, 7.0), sparks.rng.range(-14.0, 4.0));
            let p = eye.translation + Quat::from_rotation_y(eye.rotation.to_euler(EulerRot::YXZ).0) * off + me.vel * 0.15;
            sparks.add(Spark { at: p, vel: Vec3::new(1.5, -19.0, 0.6), color: Vec3::new(0.35, 0.42, 0.5), size: 0.012, life: 0.42, drag: 0.0, tail: 0.05, ..default() });
        }
        s.flash = (s.flash - dt * 3.0).max(0.0);
        if (s.time / 17.0).fract() < dt / 17.0 {
            s.flash = 1.0;
            hud.flash(Vec3::new(0.8, 0.85, 1.0), 0.35);
        }
    }
    if speed > 9.5 && demo.is_none() && motion > 0.0 && !still {
        for _ in 0..2 {
            let a = sparks.rng.unit() * TAU;
            let p = eye.transform_point(Vec3::new(a.cos() * 1.7, a.sin() * 1.1, -5.0));
            sparks.add(Spark { at: p, vel: -me.vel * 0.3, color: Vec3::splat(0.22) * (speed - 9.0) * 0.4, size: 0.008, life: 0.3, drag: 0.0, tail: 0.09, ..default() });
        }
    }
    // ---- The deadline ---------------------------------------------------------------------------
    if playing && r.race.plan.mode == Mode::Overtime && r.t > 0.0 {
        let (p, yaw, y) = way.at(deadline(r.t).max(-20.0));
        let base = Transform::from_translation(v3(p, y)).with_rotation(Quat::from_rotation_y(yaw));
        for i in 0..5 {
            let back = i as f32 * 2.2 + (s.time * 3.0 + i as f32).sin() * 0.4;
            easel.put_light("cube", base * Transform::from_xyz(0.0, 0.0, back).with_scale(Vec3::new(240.0, 160.0, 0.05)), Paint::Haze(Vec3::new(0.34, 0.02, 0.015)));
        }
        for i in 0..9 {
            let y = (i as f32 * 7.0 + s.time * 11.0).rem_euclid(60.0) - 22.0;
            easel.put_light("cube", base * Transform::from_xyz(0.0, y, -0.1).with_scale(Vec3::new(240.0, 0.12, 0.05)), Paint::Light(Vec3::new(3.0, 0.2, 0.12)));
        }
        for _ in 0..4 {
            let q = base.transform_point(Vec3::new(sparks.rng.range(-14.0, 14.0), sparks.rng.range(-3.0, 9.0), 0.0));
            sparks.add(Spark { at: q, vel: v3(dir(yaw), 0.0) * 7.0, color: Vec3::new(2.0, 0.25, 0.15), size: 0.07, life: 0.7, ..default() });
        }
        easel.lamp(base.transform_point(Vec3::new(0.0, 4.0, -2.0)), Vec3::new(1.0, 0.1, 0.06), 4000.0, 40.0);
    }
    // The office has its lights on.
    if let Some(r) = way.roofs.last().filter(|r| r.at.distance(me.at) < 80.0) {
        easel.lamp(v3(r.world(Vec2::new(0.0, 6.0)), r.at.y + 3.0), Vec3::new(1.0, 0.85, 0.6), 900.0, 16.0);
    }
    s.demo = demo;
}

fn eyes(s: &mut Scene, easel: &mut Easel, me: &Runner, speed: f32, motion: f32, settings: &Settings, dt: f32) {
    let high = if me.sliding { LOW } else { TALL };
    if s.eye == 0.0 {
        s.eye = high;
    }
    s.eye += (high - s.eye) * (dt * 14.0).min(1.0);
    s.dip = (s.dip - dt * s.dip.max(0.25) * 6.0).max(0.0);
    s.shake = (s.shake - dt * 3.0).max(0.0);
    let turning = turn(s.was_yaw, me.yaw) / dt.max(1e-3);
    s.was_yaw = me.yaw;
    s.bank += ((-turning * speed * 0.0035).clamp(-0.12, 0.12) - s.bank) * (dt * 6.0).min(1.0);
    let beat = me.stride * STRIDE;
    let on = (me.on.is_some() && !me.sliding) as u8 as f32;
    let k = (speed / 11.0).min(1.0) * on * motion;
    let bob = Vec3::new(beat.sin() * 0.035, (beat * 2.0).cos() * 0.045, 0.0) * k;
    let shake = s.shake * s.shake * settings.get("shake") * 0.04;
    let mut turned = Quat::from_euler(EulerRot::YXZ, me.yaw + (s.time * 67.0).sin() * shake, me.pitch - s.dip * 0.22 * motion + (s.time * 79.0).cos() * shake, s.bank * settings.get("lean") * motion + beat.sin() * 0.006 * k);
    if let Some(gone) = me.fallen {
        // He looks up at where he should have been.
        turned *= Quat::from_rotation_x((gone * 1.4).min(0.9));
        easel.dim = (1.45 - gone * 1.0).clamp(0.0, 1.0);
    } else {
        easel.dim = (easel.dim + dt * 3.0).min(1.0);
    }
    easel.eye = Transform::from_translation(me.at + Vec3::Y * (s.eye - s.dip * 0.45) + turned * bob).with_rotation(turned);
    let wide = ((speed - 7.0) * 2.2).clamp(0.0, 12.0) * motion;
    easel.wider += (wide - easel.wider) * (dt * 5.0).min(1.0);
}

/// His own arms, the briefcase, and his shoes when they are ahead of him.
fn own(s: &mut Scene, easel: &mut Easel, me: &Runner, way: &Way, t: f32, color: Vec3) {
    let eye = easel.eye;
    let level = Transform::from_translation(eye.translation).with_rotation(eye.rotation * Quat::from_rotation_x(-me.pitch * 0.45));
    let beat = me.stride * STRIDE;
    let k = (me.vel.xz().length() / 10.0).min(1.0);
    let has = me.s(way) < 90.0 && s.dropped.is_none();
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let swing = (beat + i as f32 * PI).sin();
        let mut at = Vec3::new(side * (0.30 - swing.max(0.0) * 0.03 * k), -0.46 + swing.max(0.0) * 0.10 * k, -0.16 - swing * 0.16 * k);
        let mut turned = Quat::from_euler(EulerRot::YXZ, side * (0.05 + swing.max(0.0) * 0.30 * k), 0.22 + swing * 0.34 * k, 0.0);
        if me.hang.is_some() {
            (at, turned) = (Vec3::new(side * 0.24, -0.25, -0.2), Quat::from_euler(EulerRot::YXZ, 0.0, 0.1, side * -0.2));
        } else if me.fallen.is_some() {
            (at, turned) = (Vec3::new(side * 0.28, -0.1 + (t * 13.0 + i as f32 * 2.0).sin() * 0.05, -0.2), Quat::from_euler(EulerRot::YXZ, side * -0.3, 0.7 + (t * 11.0 + i as f32).sin() * 0.3, 0.0));
        } else if me.on.is_none() {
            let up = (me.vel.y * 0.05).clamp(-0.35, 0.3);
            (at, turned) = (Vec3::new(side * 0.37, -0.36 + up * 0.25, -0.2), Quat::from_euler(EulerRot::YXZ, side * -0.3, 0.1 + up * 0.8, side * 0.4));
        } else if me.sliding {
            (at, turned) = (Vec3::new(side * 0.36, -0.26, if i == 0 { -0.25 } else { 0.05 }), Quat::from_euler(EulerRot::YXZ, side * -0.5, if i == 0 { 0.3 } else { -0.4 }, 0.0));
        }
        let arm = level * Transform::from_translation(at).with_rotation(turned);
        // (Pieces hang down from their joint; an arm held out points ahead.)
        let ahead = Quat::from_rotation_x(PI * 0.5);
        let elbow = arm * Transform::from_xyz(0.0, 0.0, -0.13).with_rotation(ahead);
        robot::piece(easel, Piece::Arm, elbow * Transform::from_xyz(0.0, ARM, 0.0), color, false);
        robot::piece(easel, Piece::Hand, elbow, color, false);
        if i == 1 && has {
            let held = arm.transform_point(Vec3::new(0.0, -0.05, -0.46));
            easel.put_light("case", Transform::from_translation(held).with_rotation(Quat::from_rotation_y(me.yaw + 0.15) * Quat::from_rotation_x(swing * 0.25 * k)), Paint::Own);
        }
        if i == 1 && !has && s.dropped.is_none() && me.s(way) < 130.0 {
            s.dropped = Some((arm.transform_point(Vec3::new(0.1, -0.05, -0.5)), me.vel * 0.8 + Vec3::new(0.0, 1.5, 0.0), 0.0));
        }
    }
    if let Some((p, v, age)) = &mut s.dropped
        && *age < 3.0
    {
        let h = 1.0 / 60.0;
        *age += h;
        v.y -= 14.0 * h;
        *p += *v * h;
        easel.put_light("case", Transform::from_translation(*p).with_rotation(Quat::from_euler(EulerRot::XYZ, *age * 5.0, *age * 2.0, 1.0)), Paint::Own);
    }
    if me.sliding && me.on.is_some() {
        let base = Transform::from_translation(me.at + Vec3::Y * 0.22).with_rotation(Quat::from_rotation_y(me.yaw));
        for side in [-1.0f32, 1.0] {
            let thigh = base * Transform::from_xyz(side * 0.13, if side > 0.0 { 0.20 } else { 0.12 }, -0.12).with_rotation(Quat::from_rotation_x(1.62 + side * 0.08));
            robot::piece(easel, Piece::Thigh, thigh, color, false);
            robot::piece(easel, Piece::Shin, thigh * Transform::from_xyz(0.0, -0.42, 0.0).with_rotation(Quat::from_rotation_x(-0.1 - side * 0.1)), color, false);
        }
    } else if me.pitch < -0.7 && me.on.is_some() {
        let base = Transform::from_translation(me.at).with_rotation(Quat::from_rotation_y(me.yaw));
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let swing = (beat + i as f32 * PI).sin();
            robot::piece(easel, Piece::Shin, base * Transform::from_xyz(side * 0.13, 0.5 + swing.max(0.0) * 0.1, -swing * 0.4 * k).with_rotation(Quat::from_rotation_x(swing * 0.3 * k)), color, false);
        }
    }
}

/// Platforms where they are just now, with what they hang from.
fn moving(easel: &mut Easel, sparks: &mut Sparks, way: &Way, me: &Runner, t: f32, time: f32) {
    let from = me.last.saturating_sub(4) as usize;
    for (i, r) in way.roofs.iter().enumerate().skip(from).take(24) {
        if r.kind == Kind::Roof {
            continue;
        }
        let worn = me.worn.get(&(i as u16)).copied().unwrap_or(0.0);
        let top = me.top(way, i as u16, t);
        if top < STREET {
            continue;
        }
        let turned = Quat::from_rotation_y(r.yaw);
        let mut place = Transform::from_translation(Vec3::new(r.at.x, top, r.at.z)).with_rotation(turned);
        let size = Vec3::new(r.half.x * 2.0, 1.0, r.half.y * 2.0);
        let ropes = |easel: &mut Easel, up: f32| {
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let a = place.transform_point(Vec3::new(x * r.half.x * 0.96, 0.0, z * r.half.y * 0.96));
                easel.put_light("rod", Transform::from_translation(a + Vec3::Y * up * 0.5).with_scale(Vec3::new(0.018, up, 0.018)), Paint::Tint(Vec3::splat(0.1)));
            }
        };
        match r.kind {
            Kind::Cradle(_) => {
                ropes(easel, 26.0);
                easel.put("cradle", place.with_scale(size), Paint::Own);
            }
            Kind::Slab => {
                let hook = place.translation + Vec3::Y * 7.0;
                for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let a = place.transform_point(Vec3::new(x * r.half.x * 0.9, 0.0, z * r.half.y * 0.9));
                    easel.beam(a, hook, 0.025, Paint::Tint(Vec3::splat(0.08)));
                }
                easel.beam(hook, hook + Vec3::Y * 40.0, 0.05, Paint::Tint(Vec3::splat(0.08)));
                easel.put("cube", Transform::from_translation(hook).with_scale(Vec3::new(0.7, 0.8, 0.7)), Paint::Tint(Vec3::new(0.95, 0.65, 0.08)));
                easel.put("slab", place.with_scale(size), Paint::Own);
            }
            _ => {
                if worn > 0.0 && worn < crate::way::HOLDS {
                    place.translation += Vec3::new((time * 71.0).sin(), (time * 83.0).cos(), 0.0) * 0.025 * worn;
                    let p = place.transform_point(Vec3::new(sparks.rng.range(-1.0, 1.0) * r.half.x, -0.6, sparks.rng.range(-1.0, 1.0) * r.half.y));
                    sparks.puff(p, Vec3::new(0.4, 0.36, 0.3), 1, 0.3);
                } else if worn > 0.0 {
                    place.rotation *= Quat::from_rotation_z((worn - 1.2) * 0.4);
                }
                easel.put("loose", place.with_scale(size), Paint::Own);
            }
        }
    }
}

fn happen(s: &mut Scene, f: Fx, me: &Runner, sparks: &mut Sparks) {
    let feet = me.at + Vec3::Y * 0.05;
    match f {
        Fx::Land(k) => {
            s.dip = s.dip.max(0.25 + k);
            s.shake = s.shake.max(k * 1.2);
            sparks.puff(feet, Vec3::splat(0.35), 3 + (k * 8.0) as usize, 0.25);
        }
        Fx::Last(n, _) => {
            sparks.hoop(feet, Vec3::Y, GOLD * 1.6, 1.2 + n.min(8) as f32 * 0.1, 0.35);
            sparks.spray(feet, -me.vel.normalize_or_zero() + Vec3::Y, GOLD * 2.0, 10 + n.min(10) as usize * 2, 4.0, 0.7);
        }
        Fx::Grip => sparks.hoop(me.at + Vec3::Y, Vec3::Y, Vec3::new(0.5, 1.6, 0.8), 1.5, 0.5),
        Fx::Caught | Fx::Bump => s.shake = 1.3,
        Fx::Throw => {
            s.dip = 0.8;
            sparks.hoop(feet, Vec3::Y, Vec3::new(2.0, 0.6, 0.5), 2.4, 0.4);
        }
        Fx::Crack => {
            s.shake = 0.6;
            sparks.puff(feet, Vec3::new(0.45, 0.4, 0.34), 10, 0.4);
        }
        Fx::Roll => s.dip = 1.4,
        _ => {}
    }
}

/// The districts' names on their first roofs, for whoever needs a list of them.
pub fn district(n: u8) -> &'static str {
    DISTRICTS[n as usize % 6]
}

/// Roofs with a gap between them and someone on the last step, for the shelf with all the games:
/// about 26 metres across.
pub fn portrait(easel: &mut Easel) {
    shapes(easel);
    let mut s = Sculpt::new();
    let mut rng = Rng::new(5);
    s.at = Transform::from_xyz(0.0, -STREET, 0.0);
    for (x, z, tall, half, district) in [(-6.4, 1.0, 9.0, Vec2::new(4.6, 4.6), 2), (6.8, 0.4, 6.8, Vec2::new(3.8, 4.4), 0), (0.6, -8.0, 15.0, Vec2::new(3.4, 2.6), 5), (-7.6, -8.2, 12.0, Vec2::new(2.6, 2.2), 3)] {
        let (at, look) = (Vec3::new(x, STREET + tall, z), style(district, 1));
        house(&mut s, at, 0.0, half, &look, 4, 6, &mut rng);
        s.of(look.top).block(at - Vec3::Y * 0.15, Vec3::new(half.x * 2.0 + 0.3, 0.3, half.y * 2.0 + 0.3), look.top_ink);
    }
    s.plain().block(Vec3::new(-1.95, STREET + 9.01, 1.0), Vec3::new(0.32, 0.03, 9.2), Vec3::new(0.9, 0.62, 0.10));
    easel.shape("corner", s);
    easel.put("corner", Transform::default(), Paint::Own);
}

/// Late, with a briefcase. Looks to -Z.
pub fn robot_portrait(easel: &mut Easel) {
    shapes(easel);
    let hands = robot::draw(easel, Transform::default(), &Stance::leap(false), Vec3::new(0.35, 0.6, 1.0));
    easel.put("case", Transform::from_translation(hands[1].translation), Paint::Own);
}
