//! The yard, laid out as a gardener would: lawn mown in stripes, clipped hedges, a round
//! terrace in the south and a path to the gate in the north. Every tree within the fence is one that somebody
//! planted; old ones stand only beyond it. Its beds are in `house/garden.rs`.

use super::*;
use oz_engine::clash::{Piece, lay};

const EDGING: u32 = 0x9d978c;
const PAVING: [u32; 4] = [0xb9b1a3, 0xaaa397, 0xc4bcad, 0xa39a8b];

fn oval(t: f32) -> f32 {
    (PI * t.powf(0.8)).sin().max(0.0)
}

fn leafy(droop: f32, pieces: usize) -> Cut {
    Cut { droop, fold: 0.2, pieces, ..Cut::new(oval) }
}

/// The yard as it is drawn, and as it is walked and planted.
pub(super) struct Yard {
    pub pile: Pile,
    dice: Dice,
    /// Where the lights along its paths stand.
    pub lights: Vec<Vec3>,
    pub strips: Vec<Strip>,
    /// What is in the way.
    pub solids: Vec<(Vec3, Vec3)>,
    /// All that lies or stands on the ground, to see that none of it is in another.
    pub laid: Vec<Piece>,
    /// What goes around the yard: nothing is put on it.
    pub fences: Vec<(Vec3, Vec3)>,
    pub seats: Vec<Seat>,
}

/// How high paving lies on the ground.
const PAVED: f32 = LOW + 0.045;
/// Old trees beyond the fence, so far off that no bough hangs over it: where, how high, and the roll they are made with.
const TREES: [(f32, f32, f32, u32); 5] = [(-13.0, 24.5, 6.0, 3), (19.5, 30.0, 6.2, 9), (-12.5, 3.6, 5.6, 15), (4.0, -15.0, 6.0, 21), (31.5, 4.6, 5.6, 12)];

/// The whole of it.
pub(super) fn lay_out() -> Yard {
    let mut y = Yard::plain(44);
    y.ground();
    y.fence();
    y.terrace();
    y.front();
    y.hedges();
    for (x, z, tall, seed) in TREES {
        tree(&mut y.pile, v(x, LOW, z), tall, seed);
    }
    y
}

impl Yard {
    /// Nothing yet, to be laid out by somebody else.
    pub fn plain(seed: u32) -> Self {
        Self { pile: Pile::new(), dice: Dice::new(seed), lights: Vec::new(), strips: Vec::new(), solids: Vec::new(), laid: Vec::new(), fences: Vec::new(), seats: Vec::new() }
    }

    /// A step of stone, from corner to corner.
    pub fn step(&mut self, lo: Vec3, hi: Vec3) {
        self.of(Look::Stone).block(lo, hi, hex(SLATE), 0.008, false);
        let half = (hi.z - lo.z) * 0.5;
        self.strips.push(Strip { line: vec![Vec2::new(lo.x + half, lo.z + half), Vec2::new(hi.x - half, lo.z + half)], half, high: hi.y });
        self.laid.push(Piece::slab("a step", Vec2::new(lo.x, lo.z), Vec2::new(hi.x, hi.z), lo.y, hi.y));
    }

    /// Flat stones to walk on, from one place to another: as many as there is room for, and never one on another.
    pub fn flagstones(&mut self, way: &[Vec2], r: f32) {
        const GAP: f32 = 0.05;
        const THICK: f32 = 0.035;
        let (mut turn, mut dice) = (0.0, Dice::new(way.len() as u32 + 31));
        let stones = lay(way, GAP, || {
            turn += 1.0;
            outline(r, turn, &mut dice)
        });
        for rim in stones {
            let colour = self.pick(&PAVING);
            self.plate(&rim, THICK, colour);
            let (lo, hi) = rim.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            let (middle, half) = ((lo + hi) * 0.5, (hi.y - lo.y) * 0.5);
            let along = Vec2::X * ((hi.x - lo.x) * 0.5 - half).max(0.0);
            self.strips.push(Strip { line: vec![middle - along, middle + along], half, high: LOW + THICK });
            self.laid.push(Piece { name: "a stone", rim, low: LOW, high: LOW + THICK });
        }
    }

    /// Something to sit on, between two corners: whoever does looks to `to`.
    pub fn seat(&mut self, lo: Vec3, hi: Vec3, to: Vec2) {
        let middle = (lo + hi) * 0.5;
        let way = (to - Vec2::new(middle.x, middle.z)).normalize_or(Vec2::X);
        self.seats.push(Seat { lo, hi, at: v(middle.x + way.x * 0.1, lo.y, middle.z + way.y * 0.1), yaw: (-way.x).atan2(-way.y) });
    }

    /// Paving about a middle, that far out.
    pub fn round_paving(&mut self, middle: Vec2, rings: &[f32]) {
        self.paving(middle, rings);
        let half = rings.last().copied().unwrap_or(0.0);
        self.strips.push(Strip { line: vec![middle], half, high: PAVED });
        self.laid.push(Piece::round("paving", middle, half, LOW, PAVED));
    }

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
        self.solids.push((v(w, LOW - 1.0, n), v(e, LOW, s)));
        let g = self.pile.entry(Look::Grass).or_default();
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
        let f = self.pile.entry(Look::Wood).or_default();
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
        const THICK: f32 = 0.12;
        let boards = [
            (v(w, LOW, s - THICK), v(e, HIGH, s + THICK)),
            (v(w, LOW, n - THICK), v(e, HIGH, n + THICK)),
            (v(w - THICK, LOW, n), v(w + THICK, HIGH, s)),
            (v(e - THICK, LOW, n), v(e + THICK, HIGH, s)),
        ];
        self.solids.extend(boards);
        self.fences.extend(boards);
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
        self.strips.push(Strip { line: vec![middle], half: R + 0.1, high: PAVED });
        self.laid.push(Piece::round("the terrace", middle, R + 0.17, LOW, PAVED));
        let foot = v(middle.x, LOW, middle.y);
        self.solids.push((foot - v(0.55, 0.0, 0.55), foot + v(0.55, 0.9, 0.55)));
        self.of(Look::Stone).lathe(foot, &[(0.62, 0.0), (0.62, 0.05), (0.3, 0.09), (0.17, 0.2), (0.14, 0.42), (0.22, 0.5), (0.62, 0.66), (0.72, 0.74), (0.72, 0.79), (0.65, 0.79), (0.6, 0.72), (0.0, 0.66)], hex(0xb5aea2), 48);
        self.of(Look::Glaze).lathe(foot, &[(0.0, 0.755), (0.635, 0.755), (0.635, 0.75)], hex(0x2c4a4c), 48);
        self.of(Look::Stone).lathe(foot, &[(0.1, 0.66), (0.07, 0.86), (0.05, 0.98), (0.13, 1.06), (0.12, 1.1), (0.0, 1.07)], hex(0xb5aea2), 32);
        // Curved benches, facing one another over the water.
        for side in [0.0, PI] {
            let far = if side == 0.0 { [1.7, 2.2] } else { [-2.2, -1.7] };
            let (lo, hi) = (v(middle.x + far[0], LOW, middle.y - 1.0), v(middle.x + far[1], LOW + 0.5, middle.y + 1.0));
            self.solids.push((lo, hi));
            self.seat(lo, hi, middle);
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
        // A step down from the deck, and stones from there in a line that swings a little.
        self.step(v(DOWN[0], LOW, 13.5), v(DOWN[1], LOW + 0.09, 13.88));
        let way: Vec<Vec2> = (0..=8).map(|i| i as f32 / 8.0).map(|t| Vec2::new(6.5 + (t * 5.2).sin() * 0.1, 14.24 + t * 1.94)).collect();
        self.flagstones(&way, 0.3);
        // Lights around it.
        for a in [0.95_f32, 2.19, 3.9, 5.52] {
            let at = middle + Vec2::new(a.cos(), a.sin()) * (R + 0.42);
            self.lantern(at);
        }
    }

    /// The way from the porch to the gate, with low hedges to its sides.
    fn front(&mut self) {
        // Steps down from the porch.
        self.step(v(13.6, LOW, 1.4), v(14.8, LOW + 0.09, 1.86));
        let middle = |t: f32| Vec2::new(14.2 + (t * TAU).sin() * 0.55, 1.2 - t * 10.9);
        const ROWS: usize = 22;
        self.strips.push(Strip { line: (0..=ROWS).map(|i| middle(i as f32 / ROWS as f32)).collect(), half: 0.66, high: LOW + 0.04 });
        for i in 0..ROWS {
            let (a, b) = (middle(i as f32 / ROWS as f32), middle((i + 1) as f32 / ROWS as f32));
            self.laid.push(Piece::slab("the path", a.min(b) - Vec2::X * 0.66, a.max(b) + Vec2::X * 0.66, LOW, LOW + 0.04));
        }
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
            for t in [0.06, 0.36, 0.66, 0.94] {
                self.lantern(middle(t) + Vec2::new(side * 0.86, 0.0));
            }
        }
    }

    /// Along the fence.
    fn hedges(&mut self) {
        let [w, n, e, s] = FENCE;
        self.hedge(Vec2::new(w + 0.35, s - 0.75), Vec2::new(e - 0.35, s - 0.3), 1.15);
        for (x, inward) in [(w, 1.0), (e, -1.0)] {
            let hedge = [x + inward * 0.3, x + inward * 0.75];
            self.hedge(Vec2::new(hedge[0].min(hedge[1]), n + 0.35), Vec2::new(hedge[0].max(hedge[1]), s - 1.0), 1.15);
        }
        self.hedge(Vec2::new(w + 0.8, n + 0.3), Vec2::new(12.2, n + 0.75), 1.15);
        self.hedge(Vec2::new(16.2, n + 0.3), Vec2::new(e - 0.8, n + 0.75), 1.15);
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

    fn hedge(&mut self, lo: Vec2, hi: Vec2, high: f32) {
        let (a, b) = (v(lo.x, LOW, lo.y), v(hi.x, LOW + high, hi.y));
        self.of(Look::Leaf).block(a, b, hex(0x33582a), 0.03, false);
        self.solids.push((a, b));
        self.fences.push((a, b));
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

    /// A low lantern beside a path. What shines in it is lit with the lamp of the porch.
    pub fn lantern(&mut self, at: Vec2) {
        let foot = v(at.x, LOW, at.y);
        self.of(Look::Metal).lathe(foot, &[(0.03, 0.0), (0.016, 0.03), (0.016, 0.34), (0.045, 0.35), (0.045, 0.36), (0.0, 0.36)], hex(IRON), 12);
        self.of(Look::Metal).lathe(foot + Vec3::Y * 0.44, &[(0.0, 0.05), (0.075, 0.0), (0.07, -0.006), (0.0, 0.03)], hex(IRON), 16);
        self.lights.push(foot + Vec3::Y * 0.4);
        self.laid.push(Piece::round("a lantern", at, 0.045, LOW, LOW + 0.49));
    }
}

/// A flat stone with an irregular outline, around nothing.
fn outline(r: f32, turn: f32, dice: &mut Dice) -> Vec<Vec2> {
    const CORNERS: usize = 7;
    (0..CORNERS).map(|i| {
        let (sin, cos) = (turn + i as f32 * TAU / CORNERS as f32).sin_cos();
        Vec2::new(cos * 1.15, sin * 0.9) * r * (0.88 + dice.roll() * 0.24)
    }).collect()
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
