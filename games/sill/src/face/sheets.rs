//! The pictures of the small games that are drawn anew in every frame: a leaf that is oiled, gnats about a card, and a
//! bee among flowers. They are drawn on one sheet, a little smaller than it is shown.

use crate::play::{ACROSS, CARD, DOWN, FIELD, FLOWER, Flight, SOIL, Swat, WEB, Wipe, Work, CLOTH};
use bevy::prelude::*;
use oz_engine::canvas::{Canvas, Ink, fade, mix};
use std::f32::consts::{PI, TAU};

/// Pixels of the sheet.
pub const HIGH: f32 = 273.0;
pub const WIDE: f32 = HIGH * FIELD;

const NIGHT: Ink = [13, 17, 12, 255];
const CREAM: Ink = [244, 236, 214, 255];
const YELLOW: Ink = [246, 200, 44, 255];

/// Draws a game, if it is one of these.
pub fn draw(c: &mut Canvas, work: &Work, t: f32) {
    c.fit(WIDE as i32, HIGH as i32);
    match work {
        Work::Wipe(x) => leaf(c, x),
        Work::Swat(x) => gnats(c, x, t),
        Work::Fly(x) => garden(c, x),
        _ => {}
    }
}

/// From one colour at the top to another at the bottom.
fn sky(c: &mut Canvas, from: f32, to: f32, top: Ink, low: Ink) {
    let (from, to) = ((from * HIGH) as i32, (to * HIGH) as i32);
    for y in from..to {
        c.rect(0, y, c.w, 1, mix(top, low, (y - from) as f32 / (to - from).max(1) as f32));
    }
}

fn leaf(c: &mut Canvas, x: &Wipe) {
    /// What a place that is ill needs; the rest of the leaf needs less.
    const ILL: f32 = 0.24;
    const PLAIN: f32 = 0.05;
    let (dull, shiny) = (Vec3::new(62.0, 88.0, 46.0), Vec3::new(64.0, 142.0, 48.0));
    sky(c, 0.0, 1.0, [20, 26, 18, 255], NIGHT);
    // How much each place still needs, smoothly from one square to the next.
    let needs = |px: f32, py: f32| {
        let (gx, gy) = ((px / FIELD * ACROSS as f32 - 0.5).max(0.0), (py * DOWN as f32 - 0.5).max(0.0));
        let (i, j) = ((gx as usize).min(ACROSS - 2), (gy as usize).min(DOWN - 2));
        let (fx, fy) = ((gx - i as f32).min(1.0), (gy - j as f32).min(1.0));
        let at = |i: usize, j: usize| x.needs[j * ACROSS + i].max(0.0);
        (at(i, j) * (1.0 - fx) + at(i + 1, j) * fx) * (1.0 - fy) + (at(i, j + 1) * (1.0 - fx) + at(i + 1, j + 1) * fx) * fy
    };
    // (A little of what is around it as well: the squares are not to be seen.)
    const SOFT: f32 = 0.7 / DOWN as f32;
    let needs = |px: f32, py: f32| [(-SOFT, 0.0), (SOFT, 0.0), (0.0, -SOFT), (0.0, SOFT)].iter().map(|d| needs(px + d.0, py + d.1)).sum::<f32>() / 4.0;
    for px in 0..c.w {
        let fx = px as f32 / HIGH;
        let t = (fx / FIELD - 0.03) / 0.94;
        if !(0.0..=1.0).contains(&t) {
            continue;
        }
        let half = 0.47 * (PI * t.powf(0.8)).sin().max(0.0).powf(0.62);
        let (from, to) = (((0.5 - half) * HIGH).max(0.0) as i32, ((0.5 + half) * HIGH).min(HIGH - 1.0) as i32);
        for py in from..=to {
            let fy = py as f32 / HIGH;
            let side = (fy - 0.5).abs();
            let need = needs(fx, fy);
            let wet = 1.0 - (need / PLAIN).min(1.0);
            let mut ink = dull.lerp(shiny, wet);
            // Ribs: one along the middle, and others from it to the edge.
            let rib = (1.0 - side * 90.0).max(0.0).max(1.0 - ((fx * 5.6 - side * 4.4).rem_euclid(1.0) - 0.5).abs() * 16.0).clamp(0.0, 1.0);
            ink = ink.lerp(Vec3::new(150.0, 178.0, 110.0), rib * 0.4);
            ink *= 0.72 + 0.4 * (1.0 - side / half.max(0.01) * 0.8);
            // Light on the oil.
            let gloss = (1.0 - ((fy - 0.34 - (fx * 3.0).sin() * 0.03) * 9.0).abs()).max(0.0) * wet;
            ink += Vec3::splat(120.0) * gloss * gloss;
            // What is ill is pale, with a brown middle.
            let ill = (need / ILL).min(1.0);
            if need > PLAIN * 1.2 {
                ink = ink.lerp(Vec3::new(196.0, 178.0, 120.0), (ill * 1.3).min(0.9)).lerp(Vec3::new(120.0, 70.0, 34.0), (ill * 2.0 - 1.2).max(0.0));
            }
            let edge = ((half - side) * HIGH).clamp(0.0, 1.0);
            let ink = ink.clamp(Vec3::ZERO, Vec3::splat(255.0));
            c.dot(px, py, [ink.x as u8, ink.y as u8, ink.z as u8, (edge * 255.0) as u8]);
        }
    }
    // The cloth, which shines as long as it is wet.
    let at = x.aim * HIGH;
    let r = CLOTH * HIGH;
    c.oval(at + Vec2::new(3.0, 5.0), Vec2::splat(r), 0.0, [0, 0, 0, 90]);
    c.oval(at, Vec2::splat(r), 0.0, mix([196, 188, 172, 255], [236, 200, 104, 255], x.oil));
    for i in 0..5 {
        let a = i as f32 * 1.3 + 0.4;
        let out = Vec2::from_angle(a);
        c.stroke(at + out * r * 0.25, at + Vec2::from_angle(a + 0.5) * r * 0.8, 2.0, [120, 104, 70, 120]);
    }
    if !x.wipes {
        c.ring(at.x, at.y, r + 4.0, 2.0, fade(CREAM, 0.7));
    }
    // And how much oil is left in it.
    bar(c, x.oil);
}

fn bar(c: &mut Canvas, share: f32) {
    let (wide, x, y) = (150.0, 12.0, HIGH - 15.0);
    c.stroke(Vec2::new(x, y), Vec2::new(x + wide, y), 9.0, [8, 10, 8, 200]);
    c.stroke(Vec2::new(x, y), Vec2::new(x + wide * share.max(0.01), y), 6.0, if share > 0.25 { [236, 190, 70, 255] } else { [214, 92, 50, 255] });
}

/// A small fly with its wings up or down.
fn gnat(c: &mut Canvas, at: Vec2, way: f32, t: f32, alive: bool) {
    let beats = if alive { (t * 70.0).sin() } else { 0.4 };
    let along = Vec2::from_angle(way);
    for side in [-1.0, 1.0] {
        let wing = way + PI * 0.5 * side + 0.5 * side * beats;
        c.oval(at + Vec2::from_angle(wing) * 6.0 - along * 1.0, Vec2::new(6.5, 2.6), wing, [226, 236, 240, 130]);
    }
    for (by, half) in [(-4.0, 3.2), (0.0, 3.4), (4.2, 2.6)] {
        c.oval(at + along * by, Vec2::new(half * 1.25, half), way, [26, 20, 17, 255]);
    }
    for side in [-1.0, 1.0] {
        c.stroke(at, at + along.perp() * side * 6.0 - along * 4.0, 1.0, [26, 20, 17, 200]);
    }
}

fn gnats(c: &mut Canvas, x: &Swat, t: f32) {
    sky(c, 0.0, SOIL, [126, 150, 130, 255], [176, 188, 150, 255]);
    // Stems and leaves out of focus behind, and the soil in its pot.
    for i in 0..7 {
        let k = i as f32;
        let (x0, lean) = ((k + 0.5) / 7.0 * WIDE, ((k * 2.1).sin() * 26.0) + (t * 0.6 + k).sin() * 2.0);
        let (foot, top) = (Vec2::new(x0, SOIL * HIGH), Vec2::new(x0 + lean, HIGH * (0.18 + 0.1 * (k * 1.7).sin())));
        c.stroke(foot, top, 5.0, [92, 124, 80, 255]);
        for n in 1..5 {
            let at = foot.lerp(top, n as f32 / 4.5);
            let side = if (n + i) % 2 == 0 { 1.0 } else { -1.0 };
            c.oval(at + Vec2::new(side * 22.0, -6.0), Vec2::new(24.0, 9.0), -0.35 * side, [104, 142, 88, 255]);
        }
    }
    sky(c, SOIL, 1.0, [74, 50, 34, 255], [42, 28, 20, 255]);
    for i in 0..90 {
        let (a, b) = ((i as f32 * 0.618).fract(), (i as f32 * 0.387).fract());
        c.oval(Vec2::new(a * WIDE, HIGH * (SOIL + 0.012 + b * (1.0 - SOIL))), Vec2::new(3.4, 2.2), 0.0, if i % 3 == 0 { [108, 78, 54, 255] } else { [52, 35, 25, 255] });
    }
    for g in x.gnats.iter().filter(|g| g.sticks.is_none()) {
        gnat(c, g.at * HIGH, g.way.y.atan2(g.way.x), t, true);
    }
    // The card, with lines on it, and who sits there.
    let (at, half) = (x.aim * HIGH, CARD * HIGH);
    let (lo, size) = ((at - half).round().as_ivec2(), (half * 2.0).round().as_ivec2());
    c.stroke(at + Vec2::Y * half.y, at + Vec2::Y * (half.y + 42.0), 6.0, [196, 164, 110, 255]);
    c.rect(lo.x + 4, lo.y + 5, size.x, size.y, [0, 0, 0, 70]);
    c.rect(lo.x, lo.y, size.x, size.y, YELLOW);
    for k in 1..5 {
        c.rect(lo.x + 3, lo.y + size.y * k / 5, size.x - 6, 1, [206, 158, 24, 255]);
    }
    c.frame(lo.x, lo.y, size.x, size.y, [150, 112, 14, 255]);
    for (i, g) in x.gnats.iter().enumerate() {
        if let Some(on) = g.sticks {
            gnat(c, at + on * HIGH, i as f32 * 1.9, t, false);
        }
    }
}

fn garden(c: &mut Canvas, x: &Flight) {
    sky(c, 0.0, 0.8, [104, 170, 220, 255], [214, 232, 226, 255]);
    c.oval(Vec2::new(WIDE * 0.82 - x.far * 2.0, 44.0), Vec2::splat(19.0), 0.0, [255, 246, 200, 255]);
    c.oval(Vec2::new(WIDE * 0.82 - x.far * 2.0, 44.0), Vec2::splat(34.0), 0.0, [255, 246, 200, 60]);
    // Hills far away, a hedge, and the grass: the nearer, the faster they go by.
    for px in 0..c.w {
        let at = |slow: f32| px as f32 / HIGH + x.far * slow;
        let hills = 0.66 + (at(0.12) * 2.3).sin() * 0.07 + (at(0.12) * 5.1).sin() * 0.025;
        let hedge = 0.79 + (at(0.45) * 9.0).sin().abs() * -0.05 + (at(0.45) * 23.0).sin() * 0.008;
        let grass = 0.92 + (at(1.0) * 61.0).sin() * 0.012 + (at(1.0) * 37.0).sin() * 0.012;
        for (top, low, ink) in [(hills, hedge, [134, 176, 140, 255]), (hedge, grass, [72, 124, 66, 255]), (grass, 1.01, [88, 156, 58, 255])] {
            let (top, low) = ((top * HIGH) as i32, (low * HIGH) as i32);
            c.rect(px, top, 1, low - top, ink);
        }
    }
    let place = |at: Vec2| Vec2::new(at.x - x.far, at.y) * HIGH;
    let seen = |at: Vec2| (-20.0..WIDE + 20.0).contains(&place(at).x);
    const PETALS: [Ink; 4] = [[236, 96, 128, 255], [250, 250, 244, 255], [150, 106, 216, 255], [250, 150, 60, 255]];
    for (i, f) in x.flowers.iter().enumerate().filter(|f| seen(f.1.at)) {
        let (at, r) = (place(f.at), FLOWER * HIGH);
        let sways = Vec2::new((x.since * 1.7 + i as f32).sin() * 2.0, 0.0);
        let foot = Vec2::new(at.x + 6.0, HIGH * 0.97);
        c.stroke(at, foot, 4.0, [52, 104, 44, 255]);
        c.oval(at.lerp(foot, 0.6) + Vec2::new(10.0, 0.0), Vec2::new(12.0, 5.0), -0.5, [64, 126, 52, 255]);
        let at = at + sways;
        let petal = if f.taken { mix(PETALS[i % 4], [150, 150, 140, 255], 0.35) } else { PETALS[i % 4] };
        for k in 0..7 {
            let a = k as f32 * TAU / 7.0 + i as f32;
            c.oval(at + Vec2::from_angle(a) * r * 0.58, Vec2::new(r * 0.46, r * 0.27), a, mix(petal, [30, 20, 40, 255], if k % 2 == 0 { 0.0 } else { 0.08 }));
        }
        c.oval(at, Vec2::splat(r * 0.32), 0.0, if f.taken { [140, 104, 40, 255] } else { [255, 214, 52, 255] });
        if !f.taken {
            // Pollen that glitters.
            c.ring(at.x, at.y, r * (0.98 + 0.06 * (x.since * 5.0 + i as f32).sin()), 1.6, [255, 240, 150, 150]);
        }
    }
    for web in x.webs.iter().filter(|w| seen(w.at)) {
        let (at, r) = (place(web.at), WEB * HIGH);
        let ink: Ink = if web.taken { [244, 246, 250, 90] } else { [244, 246, 250, 235] };
        c.oval(at, Vec2::splat(r * 1.05), 0.0, [26, 30, 44, if web.taken { 40 } else { 130 }]);
        for k in 0..8 {
            let out = Vec2::from_angle(k as f32 * TAU / 8.0 + 0.2);
            let next = Vec2::from_angle((k + 1) as f32 * TAU / 8.0 + 0.2);
            c.stroke(at, at + out * r * 1.15, 1.2, ink);
            for ring in [0.35, 0.65, 0.95] {
                c.stroke(at + out * r * ring, at + next * r * ring, 1.2, ink);
            }
        }
        if !web.taken {
            c.oval(at, Vec2::new(6.0, 5.0), 0.0, [36, 24, 26, 255]);
            c.oval(at + Vec2::new(6.0, 0.0), Vec2::splat(3.2), 0.0, [36, 24, 26, 255]);
        }
    }
    bee(c, x);
    // How much of the way is left.
    let y = HIGH - 7.0;
    c.stroke(Vec2::new(8.0, y), Vec2::new(WIDE - 8.0, y), 5.0, [10, 20, 10, 150]);
    c.stroke(Vec2::new(8.0, y), Vec2::new(8.0 + (WIDE - 16.0) * x.done().max(0.002), y), 4.0, CREAM);
}

fn bee(c: &mut Canvas, x: &Flight) {
    let lean = (x.way.y * 0.5).clamp(-0.6, 0.6);
    let shakes = if x.held > 0.0 { (x.since * 60.0).sin() * 2.5 } else { 0.0 };
    let at = x.at * HIGH + Vec2::new(shakes, (x.since * 11.0).sin() * 1.6);
    let p = |ahead: f32, down: f32| at + Vec2::from_angle(lean).rotate(Vec2::new(ahead, down));
    // Where it has just been.
    for k in 1..6 {
        let back = k as f32;
        c.oval(p(-16.0 - back * 7.0, (x.since * 11.0 - back * 0.7).sin() * 3.0), Vec2::splat(1.6), 0.0, [255, 250, 220, (150.0 - back * 24.0) as u8]);
    }
    let beats = (x.since * 75.0).sin();
    for (ahead, long) in [(-1.0, 14.0), (5.0, 17.0)] {
        c.oval(p(ahead - 4.0, -13.0 - beats * 2.5), Vec2::new(long * 0.55, long * 0.34), lean - 0.9 + beats * 0.5, [236, 246, 255, 170]);
    }
    c.oval(p(0.0, 0.0), Vec2::new(16.0, 10.5), lean, [30, 22, 14, 255]);
    c.oval(p(0.0, 0.0), Vec2::new(15.0, 9.5), lean, [250, 190, 40, 255]);
    for ahead in [-9.0, -3.0, 3.0] {
        let half = 9.3 * (1.0 - (ahead / 16.0_f32).powi(2)).sqrt();
        c.stroke(p(ahead, -half + 1.5), p(ahead, half - 1.5), 3.4, [44, 30, 18, 255]);
    }
    c.oval(p(13.0, -1.0), Vec2::new(7.0, 7.4), lean, [44, 30, 18, 255]);
    c.oval(p(15.5, -2.5), Vec2::splat(2.6), 0.0, CREAM);
    c.oval(p(16.2, -2.4), Vec2::splat(1.3), 0.0, [10, 8, 8, 255]);
    for up in [-3.0, 1.0] {
        c.stroke(p(16.0, -7.0), p(23.0, -12.0 + up), 1.4, [44, 30, 18, 255]);
    }
    c.stroke(p(-15.0, 0.0), p(-20.0, 1.0), 1.8, [44, 30, 18, 255]);
    // What it carries on its legs: the more, the larger.
    let load = 2.0 + (x.pollen as f32).sqrt() * 1.3;
    c.oval(p(-2.0, 11.0), Vec2::new(load * 1.15, load), 0.0, [255, 224, 80, 255]);
    if x.held > 0.0 {
        c.ring(at.x, at.y, 24.0, 2.0, [255, 255, 255, 170]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ails::{Ail, Cure}, play::Chore};

    /// Each of them fills its sheet, also at its edges and when somebody points into a corner.
    #[test]
    fn every_sheet_is_full() {
        let mut c = Canvas::default();
        let mut all = vec![Chore::pollinate(1, 3)];
        all.extend([Cure::Neem, Cure::Traps].map(|cure| Chore::remedy(1, cure, Ail::Mites, Vec::new(), Vec3::ZERO)));
        for mut chore in all {
            for corner in [Vec2::ZERO, Vec2::new(FIELD, 1.0)] {
                match &mut chore.work {
                    Work::Wipe(x) => x.aim = corner,
                    Work::Swat(x) => x.aim = corner,
                    Work::Fly(x) => x.at = corner,
                    _ => panic!("drawn another way"),
                }
                draw(&mut c, &chore.work, 1.0);
                assert!(c.data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
            }
        }
    }
}
