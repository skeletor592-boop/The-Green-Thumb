//! The yard, laid out as a gardener would: lawn mown in stripes, beds with edges of stone and with low
//! things before tall ones, clipped hedges and balls of box, trees in rings of mulch, a round terrace
//! in the south and a path to the gate in the north. Nobody walks there; it is seen from the windows,
//! the deck and the porch.

use super::*;

/// How far below the floor the ground is.
const LOW: f32 = -0.16;
/// West, north, east, south: where the fence runs.
const FENCE: [f32; 4] = [-9.0, -10.0, 27.0, 26.0];

const MULCH: u32 = 0x4a3427;
const EDGING: u32 = 0x9d978c;
const PAVING: [u32; 4] = [0xb9b1a3, 0xaaa397, 0xc4bcad, 0xa39a8b];

fn oval(t: f32) -> f32 {
    (PI * t.powf(0.8)).sin().max(0.0)
}

fn blade(t: f32) -> f32 {
    (1.0 - t).sqrt() * (0.6 + t * 0.4)
}

fn leafy(droop: f32, pieces: usize) -> Cut {
    Cut { droop, fold: 0.2, pieces, ..Cut::new(oval) }
}

/// What is planted.
#[derive(Clone, Copy)]
enum Bush {
    /// Clipped to a ball.
    Box,
    Lavender,
    Hydrangea,
    /// Large leaves close to the ground, for shade.
    Hosta,
    /// Tall blades that bend over.
    Grass,
    Tulips,
    /// Small and white, to fill the front.
    Alyssum,
}

struct Yard {
    pile: Pile,
    dice: Dice,
    lights: Vec<Vec3>,
}

/// The whole of it, and where the lights along its paths stand.
pub(super) fn lay_out() -> (Pile, Vec<Vec3>) {
    let mut y = Yard { pile: Pile::new(), dice: Dice::new(44), lights: Vec::new() };
    y.ground();
    y.fence();
    y.terrace();
    y.front();
    y.beds();
    // Two and two, so that each view has its frame.
    for (x, z, tall, seed) in [(-4.8, 18.2, 6.0, 3), (18.4, 18.2, 6.2, 9), (-5.0, 3.6, 5.6, 15), (4.0, -6.2, 6.0, 21), (23.6, 2.6, 5.6, 12)] {
        y.ring(Vec2::new(x, z), 0.85);
        tree(&mut y.pile, v(x, LOW, z), tall, seed);
    }
    (y.pile, y.lights)
}

impl Yard {
    fn of(&mut self, look: Look) -> &mut Shape {
        self.pile.entry(look).or_default()
    }

    fn pick(&mut self, colours: &[u32]) -> Vec3 {
        hex(colours[(self.dice.roll() * colours.len() as f32) as usize % colours.len()])
    }

    fn ground(&mut self) {
        // Finer near the house than far off.
        const SQUARES: u32 = 24;
        const REACH: f32 = 70.0;
        let g = self.of(Look::Grass);
        let far = |i: u32| { let t = i as f32 / SQUARES as f32 - 0.5; t * t.abs() * 4.0 * REACH };
        for j in 0..=SQUARES {
            for i in 0..=SQUARES {
                let p = v(9.0 + far(i), LOW - 0.02, 8.0 + far(j));
                g.point(p, Vec3::Y, Vec2::new(p.x, p.z), Vec3::X, hex(0x64853d));
            }
        }
        for j in 0..SQUARES {
            for i in 0..SQUARES {
                let a = j * (SQUARES + 1) + i;
                g.quad(a, a + 1, a + SQUARES + 2, a + SQUARES + 1);
            }
        }
        // The lawn, in the stripes a mower leaves.
        const STRIPE: f32 = 0.72;
        let [w, n, e, s] = FENCE;
        let many = ((e - w) / STRIPE).round() as u32;
        for i in 0..many {
            let (a, b) = (w + (e - w) * i as f32 / many as f32, w + (e - w) * (i + 1) as f32 / many as f32);
            let green = hex(if i % 2 == 0 { 0x6f9640 } else { 0x7fa84c });
            const PIECES: usize = 12;
            for k in 0..PIECES {
                let at = |k: usize| n + (s - n) * k as f32 / PIECES as f32;
                let c = [v(a, LOW, at(k)), v(b, LOW, at(k)), v(b, LOW, at(k + 1)), v(a, LOW, at(k + 1))].map(|p| g.point(p, Vec3::Y, Vec2::new(p.x, p.z), Vec3::X, green));
                g.quad(c[0], c[1], c[2], c[3]);
            }
        }
    }

    fn fence(&mut self) {
        const BOARD: f32 = 0.24;
        const HIGH: f32 = 1.55;
        const GATE: [f32; 2] = [13.5, 14.9];
        let [w, n, e, s] = FENCE;
        let f = self.of(Look::Wood);
        let (stain, cap) = (hex(0x6f5642), hex(0x5d4735));
        // Boards lying one over the other, between posts with caps.
        let mut run = |a: Vec2, b: Vec2| {
            let long = a.distance(b);
            let posts = (long / 2.25).round().max(1.0) as usize;
            let along = (b - a) / posts as f32;
            for i in 0..posts {
                let p = a + along * i as f32;
                f.block(v(p.x - 0.05, LOW, p.y - 0.05), v(p.x + 0.05, HIGH + 0.06, p.y + 0.05), cap, 0.0, false);
                f.block(v(p.x - 0.07, HIGH + 0.06, p.y - 0.07), v(p.x + 0.07, HIGH + 0.09, p.y + 0.07), cap, 0.0, false);
                let q = p + along;
                for k in 0..7 {
                    let y = LOW + 0.06 + k as f32 * BOARD;
                    let (lo, hi) = (p.min(q), p.max(q));
                    f.block(v(lo.x - 0.012, y, lo.y - 0.012), v(hi.x + 0.012, y + BOARD - 0.02, hi.y + 0.012), stain, 0.0, false);
                }
            }
        };
        run(Vec2::new(w, s), Vec2::new(e, s));
        run(Vec2::new(w, n), Vec2::new(w, s));
        run(Vec2::new(e, n), Vec2::new(e, s));
        run(Vec2::new(w, n), Vec2::new(GATE[0], n));
        run(Vec2::new(GATE[1], n), Vec2::new(e, n));
        // The gate: two posts, and pickets that rise to the middle.
        let white = hex(TRIM);
        let p = self.of(Look::Paint);
        for x in GATE {
            p.block(v(x - 0.08, LOW, n - 0.08), v(x + 0.08, 1.62, n + 0.08), white, 0.006, false);
            p.ball(v(x, 1.7, n), 0.09, white, 16, 1.0);
        }
        for i in 0..11 {
            let t = (i as f32 + 0.5) / 11.0;
            let x = GATE[0] + 0.1 + (GATE[1] - GATE[0] - 0.2) * t;
            let top = 0.95 + (t * PI).sin() * 0.24;
            p.block(v(x - 0.032, LOW + 0.06, n - 0.012), v(x + 0.032, top, n + 0.012), white, 0.0, false);
        }
        for y in [0.1, 0.72] {
            p.block(v(GATE[0] + 0.08, y, n + 0.012), v(GATE[1] - 0.08, y + 0.07, n + 0.035), white, 0.0, false);
        }
    }

    /// A flat stone with an irregular outline.
    fn flag(&mut self, at: Vec2, r: f32, turn: f32) {
        const CORNERS: usize = 7;
        let colour = self.pick(&PAVING);
        let rim: Vec<Vec2> = (0..CORNERS).map(|i| {
            let (sin, cos) = (turn + i as f32 * TAU / CORNERS as f32).sin_cos();
            at + Vec2::new(cos * 1.15, sin * 0.9) * r * (0.88 + self.dice.roll() * 0.24)
        }).collect();
        self.plate(&rim, 0.035, colour);
    }

    /// A level piece of stone, a little above the ground, with its edge.
    fn plate(&mut self, rim: &[Vec2], thick: f32, colour: Vec3) {
        let y = LOW + thick;
        let s = self.of(Look::Stone);
        let top: Vec<u32> = rim.iter().map(|p| s.point(v(p.x, y, p.y), Vec3::Y, *p, Vec3::X, colour)).collect();
        for i in 1..top.len() - 1 {
            s.tri(top[0], top[i], top[i + 1]);
        }
        let middle = rim.iter().sum::<Vec2>() / rim.len() as f32;
        for (i, a) in rim.iter().enumerate() {
            let b = rim[(i + 1) % rim.len()];
            let out = ((*a + b) * 0.5 - middle).normalize_or(Vec2::X);
            let along = (b - *a).normalize_or(Vec2::X);
            let c = [(*a, y), (b, y), (b, LOW - 0.02), (*a, LOW - 0.02)].map(|(p, y)| s.point(v(p.x, y, p.y), v(out.x, 0.0, out.y), Vec2::new(p.dot(along), y), v(along.x, 0.0, along.y), colour * 0.8));
            s.quad(c[0], c[1], c[2], c[3]);
        }
    }

    /// Paving in rings of wedges about a middle, with a joint between them.
    fn paving(&mut self, middle: Vec2, rings: &[f32]) {
        const WEDGE: f32 = 0.52;
        const JOINT: f32 = 0.012;
        for pair in rings.windows(2) {
            let many = (pair[1] * TAU / WEDGE).round().max(6.0) as usize;
            let shift = self.dice.roll();
            for i in 0..many {
                let angle = |t: f32| (i as f32 + shift + t) / many as f32 * TAU;
                let gap = JOINT / pair[1] * many as f32 / TAU;
                let on = |t: f32, r: f32| { let (sin, cos) = angle(t).sin_cos(); middle + Vec2::new(cos, sin) * r };
                let (a, b) = (gap, 1.0 - gap);
                let rim = [on(a, pair[0] + JOINT), on(a, pair[1] - JOINT), on(0.5, pair[1] - JOINT), on(b, pair[1] - JOINT), on(b, pair[0] + JOINT), on(0.5, pair[0] + JOINT)];
                let colour = self.pick(&PAVING);
                self.plate(&rim, 0.045, colour);
            }
        }
    }

    /// The round terrace south of the deck, with a bowl of water in its middle and two benches.
    fn terrace(&mut self) {
        let middle = Vec2::new(6.5, 19.4);
        const R: f32 = 2.7;
        self.paving(middle, &[0.62, 1.1, 1.62, 2.16, R]);
        for i in 0..40 {
            let (a, b) = (i as f32 / 40.0 * TAU, (i as f32 + 0.94) / 40.0 * TAU);
            let on = |a: f32, r: f32| middle + Vec2::new(a.cos(), a.sin()) * r;
            self.plate(&[on(a, R + 0.02), on(a, R + 0.17), on(b, R + 0.17), on(b, R + 0.02)], 0.075, hex(EDGING));
        }
        let foot = v(middle.x, LOW, middle.y);
        self.of(Look::Stone).lathe(foot, &[(0.62, 0.0), (0.62, 0.05), (0.3, 0.09), (0.17, 0.2), (0.14, 0.42), (0.22, 0.5), (0.62, 0.66), (0.72, 0.74), (0.72, 0.79), (0.65, 0.79), (0.6, 0.72), (0.0, 0.66)], hex(0xb5aea2), 48);
        self.of(Look::Glaze).lathe(foot, &[(0.0, 0.755), (0.635, 0.755), (0.635, 0.75)], hex(0x2c4a4c), 48);
        self.of(Look::Stone).lathe(foot, &[(0.1, 0.66), (0.07, 0.86), (0.05, 0.98), (0.13, 1.06), (0.12, 1.1), (0.0, 1.07)], hex(0xb5aea2), 32);
        // Curved benches, facing one another over the water.
        for side in [0.0, PI] {
            const PARTS: usize = 9;
            let on = |t: f32, r: f32| { let (sin, cos) = (side + (t - 0.5) * 1.15).sin_cos(); v(middle.x + cos * r, 0.0, middle.y + sin * r) };
            for k in 0..3 {
                let r = 1.86 + k as f32 * 0.135;
                let way: Vec<Vec3> = (0..=PARTS).map(|i| on(i as f32 / PARTS as f32, r) + Vec3::Y * (LOW + 0.45)).collect();
                self.of(Look::Wood).tube(&way, 8, Some(0.35), |_| 0.062, |_| hex(0x9a6f47));
            }
            for t in [0.12, 0.88] {
                let (a, b) = (on(t, 1.8), on(t, 2.2));
                let (lo, hi) = (a.min(b) - v(0.05, 0.0, 0.05), a.max(b) + v(0.05, 0.0, 0.05));
                self.of(Look::Stone).block(lo.with_y(LOW + 0.04), hi.with_y(LOW + 0.42), hex(EDGING), 0.01, false);
            }
        }
        // Stones from the deck, in a line that swings a little.
        for i in 0..5 {
            let z = 14.05 + i as f32 * 0.6;
            self.flag(Vec2::new(6.5 + (i as f32 * 1.3).sin() * 0.1, z), 0.3, i as f32);
        }
        // Pots of box where the terrace opens, and lights around it.
        for a in [-2.1_f32, -1.04] {
            let at = middle + Vec2::new(a.cos(), a.sin()) * (R + 0.55);
            self.of(Look::Terracotta).lathe(v(at.x, LOW, at.y), &[(0.0, 0.0), (0.2, 0.0), (0.27, 0.36), (0.3, 0.36), (0.3, 0.43), (0.26, 0.43), (0.25, 0.38), (0.0, 0.38)], hex(0xa9603f), 36);
            self.ball(v(at.x, LOW + 0.64, at.y), 0.31);
        }
        for a in [0.95_f32, 2.19, 3.9, 5.52] {
            let at = middle + Vec2::new(a.cos(), a.sin()) * (R + 0.42);
            self.light(at);
        }
    }

    /// The way from the porch to the gate, with low hedges to its sides.
    fn front(&mut self) {
        // Steps down from the porch.
        self.of(Look::Stone).block(v(13.6, LOW, 1.4), v(14.8, LOW + 0.09, 1.86), hex(SLATE), 0.008, false);
        let middle = |t: f32| Vec2::new(14.2 + (t * TAU).sin() * 0.55, 1.2 - t * 10.9);
        const ROWS: usize = 22;
        for i in 0..ROWS {
            let t = |k: f32| (i as f32 + k) / ROWS as f32;
            let across = |t: f32| { let d = middle(t + 0.01) - middle(t - 0.01); Vec2::new(-d.y, d.x).normalize_or(Vec2::X) };
            // Three stones to a row, never joint on joint.
            let cuts = if i % 2 == 0 { [-0.66, -0.2, 0.3, 0.66] } else { [-0.66, -0.34, 0.14, 0.66] };
            for pair in cuts.windows(2) {
                let on = |k: f32, side: f32| middle(t(k)) + across(t(k)) * side;
                let (a, b) = (pair[0] + 0.012, pair[1] - 0.012);
                let colour = self.pick(&PAVING);
                self.plate(&[on(0.03, a), on(0.03, b), on(0.97, b), on(0.97, a)], 0.04, colour);
            }
        }
        for side in [-1.0, 1.0] {
            let line: Vec<Vec2> = (0..=16).map(|i| {
                let t = 0.05 + i as f32 / 16.0 * 0.88;
                let d = middle(t + 0.01) - middle(t - 0.01);
                middle(t) + Vec2::new(-d.y, d.x).normalize_or(Vec2::X) * side * 1.25
            }).collect();
            self.bed(&line, 0.36);
            for (i, p) in line.iter().enumerate() {
                match i % 4 {
                    0 => self.plant(Bush::Box, *p, 0.29),
                    2 => self.plant(Bush::Alyssum, *p, 0.24),
                    _ => self.plant(Bush::Lavender, *p, 0.27),
                }
            }
            for t in [0.06, 0.36, 0.66, 0.94] {
                self.light(middle(t) + Vec2::new(side * 0.86, 0.0));
            }
        }
        for x in [12.7, 15.7] {
            self.cypress(Vec2::new(x, -9.0), 2.6);
        }
    }

    /// Beds along the house, the deck and the fence.
    fn beds(&mut self) {
        let [w, n, e, s] = FENCE;
        // Before the deck, open in the middle for the stones. Low in front, taller behind.
        for (a, b) in [(-0.3_f32, 5.7_f32), (7.3, 13.3)] {
            self.bed(&[Vec2::new(a, 14.25), Vec2::new((a + b) * 0.5, 14.38), Vec2::new(b, 14.25)], 0.62);
            let many = 9;
            for i in 0..many {
                let t = (i as f32 + 0.5) / many as f32;
                let x = a + (b - a) * t;
                match i % 4 {
                    0 => self.plant(Bush::Box, Vec2::new(x, 14.1), 0.33),
                    2 => self.plant(Bush::Hydrangea, Vec2::new(x, 14.05), 0.36),
                    _ => self.plant(Bush::Lavender, Vec2::new(x, 14.08), 0.33),
                }
                for k in 0..2 {
                    let front = Vec2::new(x + (k as f32 - 0.5) * 0.33, 14.62 + (t * PI).sin() * 0.1);
                    self.plant(if i % 3 == 1 { Bush::Tulips } else { Bush::Alyssum }, front, 0.17);
                }
            }
        }
        // Along the south fence: a hedge, columns before it, and a border that swings.
        self.hedge(Vec2::new(w + 0.35, s - 0.75), Vec2::new(e - 0.35, s - 0.3), 1.15);
        let wavy = |x: f32| s - 1.75 - (x * 0.45).sin() * 0.35;
        let line: Vec<Vec2> = (0..=36).map(|i| { let x = w + 0.8 + (e - w - 1.6) * i as f32 / 36.0; Vec2::new(x, wavy(x)) }).collect();
        self.bed(&line, 0.95);
        for (i, p) in line.iter().enumerate() {
            match i % 6 {
                0 => self.cypress(*p + Vec2::Y * 0.25, 2.3),
                1 | 5 => self.plant(Bush::Hydrangea, *p + Vec2::Y * 0.2, 0.42),
                2 | 4 => self.plant(Bush::Grass, *p + Vec2::Y * 0.2, 0.42),
                _ => self.plant(Bush::Box, *p + Vec2::Y * 0.1, 0.4),
            }
            self.plant(if i % 2 == 0 { Bush::Hosta } else { Bush::Lavender }, *p - Vec2::new(-0.3, 0.52), 0.26);
        }
        // The sides, the same in small.
        for (x, inward) in [(w, 1.0), (e, -1.0)] {
            let hedge = [x + inward * 0.3, x + inward * 0.75];
            self.hedge(Vec2::new(hedge[0].min(hedge[1]), n + 0.35), Vec2::new(hedge[0].max(hedge[1]), s - 1.0), 1.15);
            let line: Vec<Vec2> = (0..=26).map(|i| { let z = n + 1.0 + (s - n - 4.6) * i as f32 / 26.0; Vec2::new(x + inward * (1.6 + (z * 0.5).sin() * 0.28), z) }).collect();
            self.bed(&line, 0.75);
            for (i, p) in line.iter().enumerate() {
                match i % 5 {
                    0 => self.cypress(*p, 2.1),
                    1 | 4 => self.plant(Bush::Hydrangea, *p, 0.4),
                    2 => self.plant(Bush::Grass, *p, 0.4),
                    _ => self.plant(Bush::Box, *p, 0.36),
                }
                self.plant(Bush::Hosta, *p + Vec2::new(inward * 0.5, 0.35), 0.24);
            }
        }
        self.hedge(Vec2::new(w + 0.8, n + 0.3), Vec2::new(12.2, n + 0.75), 1.15);
        self.hedge(Vec2::new(16.2, n + 0.3), Vec2::new(e - 0.8, n + 0.75), 1.15);
        // Under the windows, never higher than their sills.
        let walls: [(Vec2, Vec2, usize); 4] = [
            (Vec2::new(0.1, -0.62), Vec2::new(12.7, -0.62), 20),
            (Vec2::new(-0.62, 0.2), Vec2::new(-0.62, 9.6), 15),
            (Vec2::new(16.0, 3.3), Vec2::new(18.9, 3.3), 6),
            (Vec2::new(19.65, 4.2), Vec2::new(19.65, 9.8), 9),
        ];
        for (a, b, many) in walls {
            self.bed(&[a, b], 0.44);
            for i in 0..many {
                let p = a.lerp(b, (i as f32 + 0.5) / many as f32);
                match i % 5 {
                    0 => self.plant(Bush::Box, p, 0.3),
                    2 => self.plant(Bush::Hydrangea, p, 0.28),
                    4 => self.plant(Bush::Tulips, p, 0.26),
                    _ => self.plant(Bush::Lavender, p, 0.28),
                }
            }
        }
    }

    /// Mulch along a line, so far to either side of it, and stones set on edge around it.
    fn bed(&mut self, line: &[Vec2], half: f32) {
        let side = |i: usize| {
            let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
            let d = (b - a).normalize_or(Vec2::X);
            Vec2::new(-d.y, d.x)
        };
        // Finer than the points given, so that the edge is a curve.
        const FINE: usize = 3;
        let mut left = Vec::new();
        let mut right = Vec::new();
        for i in 0..line.len() {
            for k in 0..if i + 1 < line.len() { FINE } else { 1 } {
                let t = k as f32 / FINE as f32;
                let j = (i + 1).min(line.len() - 1);
                let (p, n) = (line[i].lerp(line[j], t), side(i).lerp(side(j), t).normalize_or(Vec2::Y));
                left.push(p + n * half);
                right.push(p - n * half);
            }
        }
        let y = LOW + 0.03;
        let brown = hex(MULCH);
        let s = self.of(Look::Soil);
        for i in 0..left.len() - 1 {
            let c = [left[i], left[i + 1], right[i + 1], right[i]].map(|p| s.point(v(p.x, y, p.y), Vec3::Y, p, Vec3::X, brown));
            s.quad(c[0], c[1], c[2], c[3]);
        }
        right.reverse();
        let mut rim = left;
        rim.extend(right);
        rim.push(rim[0]);
        self.edging(&rim);
    }

    /// Small stones in a row along a line.
    fn edging(&mut self, rim: &[Vec2]) {
        const STONE: f32 = 0.24;
        for pair in rim.windows(2) {
            let long = pair[0].distance(pair[1]);
            let many = (long / STONE).round().max(1.0) as usize;
            let along = (pair[1] - pair[0]) / long.max(0.001);
            for i in 0..many {
                let at = pair[0].lerp(pair[1], (i as f32 + 0.5) / many as f32);
                let shade = 0.9 + self.dice.roll() * 0.18;
                let s = self.of(Look::Stone);
                s.stand = Stand::turned(v(at.x, LOW, at.y), -along.y.atan2(along.x), 0.0);
                let half = long / many as f32 * 0.5 - 0.006;
                s.block(v(-half, -0.02, -0.045), v(half, 0.07, 0.045), hex(EDGING) * shade, 0.0, false);
                s.stand = Stand::HERE;
            }
        }
    }

    /// Mulch around the foot of a tree.
    fn ring(&mut self, at: Vec2, r: f32) {
        const SIDES: usize = 24;
        let rim: Vec<Vec2> = (0..=SIDES).map(|i| { let (sin, cos) = (i as f32 / SIDES as f32 * TAU).sin_cos(); at + Vec2::new(cos, sin) * r }).collect();
        let brown = hex(MULCH);
        let s = self.of(Look::Soil);
        let top: Vec<u32> = rim.iter().map(|p| s.point(v(p.x, LOW + 0.03, p.y), Vec3::Y, *p, Vec3::X, brown)).collect();
        for i in 1..top.len() - 1 {
            s.tri(top[0], top[i], top[i + 1]);
        }
        self.edging(&rim);
        for i in 0..7 {
            let (sin, cos) = (i as f32 / 7.0 * TAU).sin_cos();
            self.plant(Bush::Hosta, at + Vec2::new(cos, sin) * r * 0.66, 0.2);
        }
    }

    /// Leaves lying close on what is clipped: `on` gives a place and which way is out, for two rolls.
    fn clipped(&mut self, many: usize, long: f32, on: impl Fn(f32, f32) -> (Vec3, Vec3)) {
        for _ in 0..many {
            let (at, out) = on(self.dice.roll(), self.dice.roll());
            let green = self.pick(&[0x3f6a2c, 0x4c7a34, 0x588a3b, 0x35602a]);
            let yaw = out.z.atan2(out.x) + (self.dice.roll() - 0.5) * 2.2;
            let pitch = out.y.asin() * 0.7 + self.dice.roll() * 0.9 - 0.1;
            self.of(Look::Leaf).leaf(at, yaw, pitch, long, long * 0.32, leafy(0.5, 1), |_, _| green);
        }
    }

    fn ball(&mut self, middle: Vec3, r: f32) {
        self.of(Look::Leaf).ball(middle, r * 0.94, hex(0x33582a), 14, 1.0);
        self.clipped((r * r * 1500.0) as usize, 0.075, |a, b| {
            let y = 1.0 - 1.75 * a;
            let (sin, cos) = (b * TAU).sin_cos();
            let out = v(cos * (1.0 - y * y).max(0.0).sqrt(), y, sin * (1.0 - y * y).max(0.0).sqrt());
            (middle + out * r * 0.93, out)
        });
    }

    fn hedge(&mut self, lo: Vec2, hi: Vec2, high: f32) {
        let (a, b) = (v(lo.x, LOW, lo.y), v(hi.x, LOW + high, hi.y));
        self.of(Look::Leaf).block(a, b, hex(0x33582a), 0.03, false);
        let size = b - a;
        // On its top and on its two long sides.
        let area = size.x * size.z + size.y * size.x.max(size.z) * 2.0;
        let long_x = size.x > size.z;
        let top = size.x * size.z / area;
        self.clipped((area * 42.0) as usize, 0.13, |p, q| {
            if p < top {
                return (a + size * v(p / top, 1.0, q), Vec3::Y);
            }
            let p = (p - top) / (1.0 - top) * 2.0;
            let (side, t) = (p.floor(), p.fract());
            let out = if side > 0.0 { 1.0 } else { -1.0 };
            if long_x { (a + size * v(t, q, side), v(0.0, 0.0, out)) } else { (a + size * v(side, q, t), v(out, 0.0, 0.0)) }
        });
    }

    /// A slim green column that comes to a point.
    fn cypress(&mut self, at: Vec2, tall: f32) {
        let foot = v(at.x, LOW, at.y);
        let wide = |t: f32| 0.3 * (t * 9.0).min(1.0) * (1.0 - t).powf(0.55);
        let profile: Vec<(f32, f32)> = (0..=10).map(|i| { let t = i as f32 / 10.0; (wide(t) * 0.9, 0.05 + t * tall) }).collect();
        self.of(Look::Leaf).lathe(foot, &profile, hex(0x2b4d2a), 12);
        self.clipped((tall * 95.0) as usize, 0.13, |t, b| {
            let (sin, cos) = (b * TAU).sin_cos();
            (foot + v(cos * wide(t) * 0.9, 0.05 + t * tall, sin * wide(t) * 0.9), v(cos * 0.6, 0.8, sin * 0.6))
        });
    }

    fn plant(&mut self, bush: Bush, at: Vec2, r: f32) {
        let foot = v(at.x, LOW + 0.03, at.y);
        match bush {
            Bush::Box => self.ball(foot + Vec3::Y * r * 0.85, r),
            Bush::Lavender => {
                for i in 0..34 {
                    let (yaw, lean) = (i as f32 * 2.4, 0.95 + self.dice.roll() * 0.55);
                    let long = r * (1.0 + self.dice.roll() * 0.35);
                    let grey = self.pick(&[0x7d8f6e, 0x8a9b7a, 0x6d8060]);
                    self.of(Look::Leaf).leaf(foot, yaw, lean, long, 0.012, Cut { droop: 0.25, pieces: 1, ..Cut::new(blade) }, |_, _| grey);
                    if i % 2 == 0 {
                        let tip = foot + v(yaw.cos() * lean.cos(), lean.sin(), yaw.sin() * lean.cos()) * long * 1.25;
                        let blue = self.pick(&[0x7a68b0, 0x8f7cc4, 0x6a58a0]);
                        self.of(Look::Petal).leaf(tip - Vec3::Y * 0.05, yaw, 1.4, 0.13, 0.017, leafy(0.2, 1), |_, _| blue);
                    }
                }
            }
            Bush::Hydrangea => {
                self.bushy(foot, r, 46, 0.17, &[0x4a7434, 0x5b8a40, 0x3f672f]);
                let hue: [u32; 3] = if self.dice.roll() < 0.5 { [0x8fa9dc, 0xa9bdea, 0x7b95cf] } else { [0xe3a9c4, 0xf0c4d8, 0xd58fb0] };
                for i in 0..9 {
                    let (sin, cos) = (i as f32 * 2.4).sin_cos();
                    let out = (i as f32 / 9.0).sqrt() * r * 0.85;
                    let head = foot + v(cos * out, r * 1.55 - out * 0.55, sin * out);
                    for k in 0..16 {
                        let y = 1.0 - k as f32 / 12.0;
                        let (s, c) = (k as f32 * 2.4).sin_cos();
                        let level = (1.0 - y * y).max(0.0).sqrt();
                        let colour = self.pick(&hue);
                        self.of(Look::Petal).leaf(head + v(c * level, y * 0.8, s * level) * 0.07, k as f32 * 2.4, y, 0.05, 0.027, leafy(0.3, 1), |_, _| colour);
                    }
                }
            }
            Bush::Hosta => {
                for i in 0..15 {
                    let ring = i as f32 / 15.0;
                    let green = self.pick(&[0x5f8f45, 0x6f9f52, 0x4f7f3c]);
                    let pale = hex(0xc9d79a);
                    self.of(Look::Leaf).leaf(foot + Vec3::Y * 0.02, i as f32 * 2.4, 1.15 - ring * 0.75, r * (0.75 + ring * 0.45), r * 0.26, leafy(1.1, 4), |_, s| if s.abs() > 0.8 { pale } else { green });
                }
            }
            Bush::Grass => {
                for i in 0..60 {
                    let lean = 1.0 + self.dice.roll() * 0.5;
                    let long = r * (1.5 + self.dice.roll() * 0.8);
                    let straw = self.pick(&[0x9aa65a, 0xb3b56c, 0x869850]);
                    self.of(Look::Leaf).leaf(foot, i as f32 * 2.4, lean, long, 0.012, Cut { droop: 1.3, pieces: 4, ..Cut::new(blade) }, |_, _| straw);
                }
            }
            Bush::Tulips => {
                let hue = self.pick(&[0xd8443a, 0xeeb33a, 0xe57fa6, 0xf3efe2]);
                for i in 0..6 {
                    let (sin, cos) = (i as f32 * 2.4).sin_cos();
                    let p = foot + v(cos, 0.0, sin) * r * (i as f32 / 6.0).sqrt() * 0.8;
                    let high = 0.27 + self.dice.roll() * 0.08;
                    self.of(Look::Stem).tube(&[p, p + Vec3::Y * high], 5, None, |_| 0.005, |_| hex(0x6f9a4a));
                    for k in 0..2 {
                        self.of(Look::Leaf).leaf(p, i as f32 + k as f32 * PI, 1.25, 0.21, 0.024, leafy(0.6, 2), |_, _| hex(0x6a9455));
                    }
                    for k in 0..6 {
                        let a = k as f32 / 6.0 * TAU;
                        self.of(Look::Petal).leaf(p + Vec3::Y * high, a, 0.55, 0.085, 0.026, leafy(-1.4, 3), |_, _| hue);
                    }
                }
            }
            Bush::Alyssum => {
                self.bushy(foot, r * 0.85, 16, 0.07, &[0x6a9148, 0x5b8340]);
                for i in 0..26 {
                    let (sin, cos) = (i as f32 * 2.4).sin_cos();
                    let out = (i as f32 / 26.0).sqrt() * r;
                    let white = self.pick(&[0xf5f3ec, 0xefe9f4]);
                    self.of(Look::Petal).leaf(foot + v(cos * out, 0.1 - out * 0.2, sin * out), i as f32, 0.4, 0.05, 0.024, leafy(0.2, 1), |_, _| white);
                }
            }
        }
    }

    /// Leaves all through a low dome.
    fn bushy(&mut self, foot: Vec3, r: f32, many: usize, long: f32, greens: &[u32]) {
        for i in 0..many {
            let (sin, cos) = (i as f32 * 2.4).sin_cos();
            let (t, high) = ((i as f32 / many as f32).sqrt(), self.dice.roll());
            let at = foot + v(cos * t * r * 0.8, (0.25 + high * 0.75) * r * 1.4 * (1.0 - t * t * 0.55), sin * t * r * 0.8);
            let green = self.pick(greens);
            self.of(Look::Leaf).leaf(at, i as f32 * 2.4 + high, 0.7 - t * 0.4, long, long * 0.32, leafy(0.8, 2), |_, _| green);
        }
    }

    /// A low lantern beside a path. What shines in it is lit with the lamp of the porch.
    fn light(&mut self, at: Vec2) {
        let foot = v(at.x, LOW, at.y);
        self.of(Look::Metal).lathe(foot, &[(0.03, 0.0), (0.016, 0.03), (0.016, 0.34), (0.045, 0.35), (0.045, 0.36), (0.0, 0.36)], hex(IRON), 12);
        self.of(Look::Metal).lathe(foot + Vec3::Y * 0.44, &[(0.0, 0.05), (0.075, 0.0), (0.07, -0.006), (0.0, 0.03)], hex(IRON), 16);
        self.lights.push(foot + Vec3::Y * 0.4);
    }
}

const IRON: u32 = 0x35383a;
const SLATE: u32 = 0x8d8a84;

fn tree(garden: &mut Pile, foot: Vec3, tall: f32, seed: u32) {
    let mut dice = Dice::new(seed);
    let bark = hex(0x5b4735);
    let up = |by: f32| foot + Vec3::Y * tall * by;
    let wood = garden.entry(Look::Wood).or_default();
    wood.tube(&[foot, up(0.25) + v(0.05, 0.0, 0.0), up(0.55) + v(-0.06, 0.0, 0.08), up(0.85)], 9, None, |t| 0.17 * (1.0 - t * 0.75) * tall / 5.0, |_| bark);
    let mut ends = Vec::new();
    for _ in 0..13 {
        let (a, y, l) = (dice.roll() * TAU, 0.38 + dice.roll() * 0.5, tall * (0.2 + dice.roll() * 0.17));
        let l = l * (1.2 - y * 0.6);
        let end = up(y) + v(a.cos() * l, l * 0.55, a.sin() * l);
        wood.tube(&[up(y * 0.86), up(y).lerp(end, 0.5), end], 5, None, |t| 0.05 * (1.0 - t * 0.8) * tall / 5.0, |_| bark);
        ends.push(up(y).lerp(end, 0.75));
    }
    let leaves = garden.entry(Look::Leaf).or_default();
    for end in ends {
        for _ in 0..95 {
            let (u, w, q) = (dice.roll() * TAU, (2.0 * dice.roll() - 1.0).acos(), dice.roll().cbrt() * tall * 0.17);
            let at = end + v(w.sin() * u.cos(), w.cos() * 0.8, w.sin() * u.sin()) * q;
            let green = hex([0x4f7a2e, 0x5f8a35, 0x3f6a2a, 0x74953f][(dice.roll() * 4.0) as usize % 4]);
            leaves.leaf(at, dice.roll() * TAU, dice.roll() * 1.2 - 0.5, 0.24 + dice.roll() * 0.12, 0.085, leafy(0.6, 2), |_, _| green);
        }
    }
}
