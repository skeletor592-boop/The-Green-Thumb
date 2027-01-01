//! Forty-six plants more, some for every chapter of the encyclopedia. Many of them are variegated: part of the
//! leaf has no green in it, and is cream, white, yellow or pink instead.

use super::{Cut, FRESH, GOLDEN, Grower, MID, STEM, along, curve, cuts};
use super::exotic::Stalked;
use super::wild::{Leafy, Tufted, round};
use crate::shape::{Stand, hex, mix, smooth};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The colour of a leaf at a place: along it, across it from -1 to 1, and by what is its own, 0 to 1.
type Paint = fn(f32, f32, f32) -> Vec3;

const CREAM: u32 = 0xf2eec6;
const WHITE: u32 = 0xf6f6ea;

/// One colour in the middle and another at the edge, which is not the same width all along.
fn edged(middle: u32, edge: u32, t: f32, s: f32, r: f32) -> Vec3 {
    let uneven = (t * 11.0 + r * 20.0 + s.signum() * 2.0).sin() * 0.3;
    hex(middle).lerp(hex(edge), smooth((s.abs() - 0.45 + uneven * s.abs()) * 2.6))
}

/// Splashes of another colour, other ones on every leaf. `part` is about how much of it they take.
fn splashed(green: u32, other: u32, part: f32, t: f32, s: f32, r: f32) -> Vec3 {
    let patch = (t * 9.0 + r * 40.0 + s * 2.3).sin() + (t * 17.0 - s * 4.1 + r * 90.0).sin() * 0.8 + (r - 0.5) * 1.2;
    hex(green).lerp(hex(other), smooth((patch * 0.5 + part * 2.0 - 1.0) * 2.4))
}

/// Leaves of a vine.
#[derive(Clone, Copy)]
struct Trailing {
    vines: usize,
    reach: f32,
    /// Steps of the vine between two leaves.
    apart: f32,
    long: f32,
    /// Half its width, as a part of its length.
    wide: f32,
    stalk: f32,
    stem: u32,
    cut: Cut,
}

impl Grower<'_> {
    /// A leaf in more than one colour, as light, thirst and age leave it.
    fn painted(&mut self, foot: Vec3, yaw: f32, pitch: f32, long: f32, wide: f32, cut: Cut, paint: Paint) {
        let (w, r) = (self.s.wilt, self.dice.roll());
        let cut = Cut { droop: cut.droop + w * 1.25, fold: cut.fold + w * 0.45, ..cut };
        let (pale, dead) = ((self.s.leggy * 0.45 + w * 0.3).min(1.0), self.s.dead);
        self.leaves.leaf(foot, yaw, pitch - w * 0.75, long, wide, cut, |t, s| {
            let c = paint(t, s, r).lerp(hex(0xa9a63e), pale);
            if dead { c.lerp(hex(0x6b4e2c), 0.88) } else { c }
        });
    }

    /// Painted leaves all round a branch, the one numbered `k`.
    fn clothe(&mut self, line: &[Vec3], yaw: f32, k: usize, l: Leafy, paint: Paint) {
        for j in 0..l.many {
            let t = l.from + (1.0 - l.from) * (j as f32 + 0.5) / l.many as f32;
            let (grown, r, up) = (self.since(0.14 + k as f32 * 0.022 + t * 0.2, 0.3), self.dice.roll(), self.dice.roll());
            if grown > 0.03 {
                let long = l.long * (0.8 + 0.4 * r) * grown;
                let wide = long * l.wide * (1.0 - self.s.leggy * 0.3);
                self.painted(along(line, t), yaw + j as f32 * GOLDEN, 0.75 - up * 0.8, long, wide, cuts::of(l.outline, l.droop, 0.25, l.pieces), paint);
            }
        }
    }

    /// Vines that hang over the rim, with painted leaves.
    fn trailing(&mut self, v: Trailing, paint: Paint) {
        let thin = 1.0 - self.s.leggy * 0.3;
        for k in 0..v.vines {
            let Some((line, long)) = self.vine(k, v.reach) else { continue };
            self.stem(&line, 6, |t| 0.002 - 0.0009 * t, hex(v.stem));
            self.along_vine(&line, long, v.apart, |g, at, turn, pitch, old| {
                let size = v.long * old.powf(0.6) * (0.85 + 0.3 * g.dice.roll()) * thin;
                let stalk = curve(at, turn, 0.75, v.stalk * old, 0.6, 3);
                g.stem(&stalk, 4, |_| 0.0009, hex(v.stem));
                g.painted(stalk[3], turn, pitch, size, size * v.wide, v.cut, paint);
            });
        }
    }

    /// A fruit at a place on a short stalk, from green to ripe.
    fn fruit_on(&mut self, at: Vec3, r: f32, high: f32, young: u32, old: u32, ripe: f32) {
        let end = at - Vec3::Y * r * 0.8;
        self.stem(&[at, at.lerp(end, 0.5), end], 5, |_| 0.0011, STEM.colour());
        let c = self.flower(hex(young).lerp(hex(old), ripe));
        self.fruit.ball(end - Vec3::Y * r * high * 0.8, r, c, 14, high);
    }

    /// A flower of petals in rings, each ring wider than the one in it, facing `up`.
    fn double_flower(&mut self, at: Vec3, up: Vec3, open: f32, long: f32, petals: usize, inner: u32, outer: u32) {
        let (inner, outer, w) = (self.flower(hex(inner)), self.flower(hex(outer)), self.s.wilt);
        self.petals.stand = Stand::along(at, up);
        for m in 0..petals {
            let out = m as f32 / petals as f32;
            let a = m as f32 * GOLDEN;
            let l = mix(long * 0.45, long, out) * (0.4 + 0.6 * open);
            self.petals.leaf(round(a, long * 0.12 * out), a, mix(1.5, mix(1.25, 0.25, open), out) - w * 0.4, l, l * 0.42, cuts::of(cuts::PETAL, mix(-0.7, 0.3, out * open), 0.35, 5), |t, _| inner.lerp(outer, out) * (0.8 + 0.25 * t));
        }
        self.petals.stand = Stand::HERE;
    }

    /// Flower stems out of the soil: gives where each ends, which way it points, and how far it is open.
    fn flower_stems(&mut self, many: usize, long: f32, spread: f32, began: f32) -> Vec<(Vec3, Vec3, f32, f32)> {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        let mut ends = Vec::new();
        for i in 0..many {
            let k = i as f32 / many as f32;
            let (up, r) = (self.since(began + k * 0.14, 0.28), self.dice.roll());
            if up < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed + 0.8;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, spread * k.sqrt()), yaw, 1.48 - 0.35 * k - w * 0.3, long * (0.8 + 0.35 * r) * up * tall, 0.2 + w, 7);
            self.stem(&line, 6, |_| 0.0016, FRESH.colour());
            let open = self.since(began + 0.26 + k * 0.1, 0.16);
            ends.push((line[7], (line[7] - line[6]).normalize_or(Vec3::Y), open, yaw));
        }
        ends
    }

    // Trees.

    pub(super) fn orange(&mut self) {
        let look = Leafy { many: 12, from: 0.2, long: 0.062, wide: 0.28, outline: cuts::OVAL, droop: 0.45, pieces: 6, young: 0x6fae3a, old: 0x2a6a30 };
        for (i, (line, yaw)) in self.bush(0.8, 14, 0.009, hex(0x6f5a44)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (out, swollen, ripe) = (self.since(0.6 + k * 0.008, 0.1), self.since(0.7 + k * 0.01, 0.2), self.since(0.86 + k * 0.006, 0.08));
            let at = along(&line, 0.72);
            if swollen < 0.1 {
                if out > 0.05 {
                    self.blossom(at, Vec3::Y, out, 0.014, 5, 0xfbfaf2, 0xf0d870);
                }
            } else if i % 4 != 3 {
                self.fruit_on(at, 0.008 + 0.016 * swollen, 0.96, 0x7a9a3a, 0xf08a1c, ripe);
            }
        }
    }

    pub(super) fn peach(&mut self) {
        let look = Leafy { many: 12, from: 0.25, long: 0.075, wide: 0.15, outline: cuts::LANCE, droop: 0.85, pieces: 7, young: 0x8aba4a, old: 0x4a8a38 };
        for (i, (line, yaw)) in self.bush(0.8, 15, 0.009, hex(0x6a4a3a)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (open, swollen, ripe) = (self.since(0.54 + k * 0.006, 0.1), self.since(0.7 + k * 0.01, 0.2), self.since(0.87 + k * 0.005, 0.08));
            if swollen < 0.1 {
                for t in [0.4, 0.62, 0.84] {
                    if open > 0.05 {
                        self.blossom(along(&line, t), round(yaw + t * 9.0, 0.9) + Vec3::Y * 0.4, open, 0.015, 5, 0xf08ab0, 0xb03a5a);
                    }
                }
            } else if i % 3 != 2 {
                self.fruit_on(along(&line, 0.76), 0.007 + 0.016 * swollen, 1.0, 0x9ab050, if i % 2 == 0 { 0xf09a5a } else { 0xe4684a }, ripe);
            }
        }
    }

    /// Fans, yellow as gold once it is grown.
    pub(super) fn ginkgo(&mut self) {
        /// A fan, widest at its far end, with a notch in it.
        fn fan(t: f32) -> f32 {
            if t < 0.3 { 0.04 } else { ((t - 0.3) / 0.45).min(1.0).powf(0.8) * (1.0 - ((t - 0.86) / 0.14).max(0.0).powi(2) * 0.6) }
        }
        let gold = self.since(0.8, 0.2);
        for (i, (line, yaw)) in self.bush(0.84, 15, 0.0085, hex(0x8a7a66)).into_iter().enumerate() {
            for j in 0..11 {
                let t = 0.14 + j as f32 * 0.085;
                let (grown, r) = (self.since(0.14 + i as f32 * 0.02 + t * 0.2, 0.3), self.dice.roll());
                if grown < 0.03 {
                    continue;
                }
                let long = (0.056 + 0.016 * r) * grown;
                let leaf = hex(0x7fb04a).lerp(hex(0xf2c42c), gold);
                self.leaf(along(&line, t), yaw + j as f32 * GOLDEN, 0.5 - r * 0.7, long, long * 0.5, Cut { sweep: -0.1, ..cuts::of(fan, 0.5, 0.15, 9) }, leaf * 0.9, leaf);
            }
        }
    }

    /// Few leaves, and large ones, green and grey in the middle with a broad cream edge.
    pub(super) fn rubber_tree(&mut self) {
        let look = Leafy { many: 7, from: 0.12, long: 0.14, wide: 0.27, outline: cuts::OVAL, droop: 0.3, pieces: 12, young: 0, old: 0 };
        for (i, (line, yaw)) in self.bush(0.76, 8, 0.0095, hex(0x6a5a4a)).into_iter().enumerate() {
            self.clothe(&line, yaw, i, look, |t, s, r| if s.abs() < 0.1 { hex(0xd8a08a) } else { edged(0x4a7a4a, CREAM, t, s, r).lerp(hex(0x8aa48a), if r > 0.5 { 0.25 } else { 0.0 }) });
            // The next leaf is rolled up in a red sheath.
            let red = self.flower(hex(0xc8505a));
            self.leaf(line[7], yaw, 1.2, 0.05, 0.0045, cuts::of(cuts::LANCE, 0.1, 0.6, 4), red, red);
        }
    }

    // Shrubs.

    pub(super) fn camellia(&mut self) {
        let look = Leafy { many: 11, from: 0.15, long: 0.052, wide: 0.3, outline: cuts::OVAL, droop: 0.35, pieces: 6, young: 0x5a9438, old: 0x1f5028 };
        for (i, (line, yaw)) in self.bush(0.44, 12, 0.006, hex(0x7a6a5a)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let open = self.since(0.66 + i as f32 * 0.014, 0.16);
            if open > 0.03 && i % 4 != 3 {
                self.double_flower(line[7], round(yaw, 0.7) + Vec3::Y, open, 0.03 * open, 30, 0xf6a8c0, 0xe0587e);
            }
        }
    }

    pub(super) fn hibiscus(&mut self) {
        let look = Leafy { many: 10, from: 0.15, long: 0.062, wide: 0.33, outline: cuts::TOOTHED, droop: 0.5, pieces: 8, young: 0x6fae3a, old: 0x2f6f30 };
        for (i, (line, yaw)) in self.bush(0.46, 10, 0.006, hex(0x7a6a50)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let open = self.since(0.68 + i as f32 * 0.016, 0.15);
            if open < 0.04 || i % 3 == 2 {
                continue;
            }
            // Five broad petals, dark at the foot, and a long column out of the middle.
            let (petal, dark, gold) = (self.flower(hex(0xf0543a)), self.flower(hex(0x8a1028)), self.flower(hex(0xf6d23a)));
            let up = round(yaw, 1.0) + Vec3::Y * 0.5;
            self.petals.stand = Stand::along(line[7], up);
            for m in 0..5 {
                let a = m as f32 * TAU / 5.0;
                self.petals.leaf(round(a, 0.003), a, mix(1.4, 0.3, open) - self.s.wilt * 0.5, 0.052 * open, 0.021 * open, Cut { wave: 0.14, ..cuts::of(cuts::PETAL, 0.5, 0.1, 9) }, |t, _| dark.lerp(petal, smooth(t * 3.2)));
            }
            self.petals.tube(&[Vec3::ZERO, Vec3::Y * 0.02 * open, Vec3::Y * 0.042 * open], 7, None, |t| 0.0016 * (1.1 - t * 0.5), |_| petal);
            for m in 0..9 {
                self.petals.ball(Vec3::Y * (0.024 + m as f32 * 0.002) * open + round(m as f32 * GOLDEN, 0.0034), 0.0014 * open, gold, 6, 1.0);
            }
            self.petals.stand = Stand::HERE;
        }
    }

    /// Every leaf another mixture of green, yellow, orange and red.
    pub(super) fn croton(&mut self) {
        let look = Leafy { many: 13, from: 0.1, long: 0.1, wide: 0.2, outline: cuts::OVAL, droop: 0.5, pieces: 16, young: 0, old: 0 };
        for (i, (line, yaw)) in self.bush(0.42, 9, 0.007, hex(0x6a5a46)).into_iter().enumerate() {
            self.clothe(&line, yaw, i, look, |t, s, r| {
                let (ground, mark) = if r < 0.35 { (0x2a5a2c, 0xf0c832) } else if r < 0.7 { (0x8a2a24, 0xf09a2a) } else { (0x3a3a24, 0xe0442e) };
                let rib = ((t + s.abs() * 0.1) * 40.0 + r * 9.0).sin();
                if s.abs() < 0.1 { hex(mark) } else { hex(ground).lerp(hex(mark), smooth(rib * 1.6 - 0.2)) }
            });
        }
    }

    /// Thorns along a cream edge, and red berries.
    pub(super) fn holly(&mut self) {
        fn thorny(t: f32) -> f32 {
            (PI * t.powf(0.85)).sin().max(0.0).powf(0.6) * (0.74 + 0.26 * (t * 25.0).cos())
        }
        let look = Leafy { many: 13, from: 0.12, long: 0.046, wide: 0.36, outline: thorny, droop: 0.25, pieces: 14, young: 0, old: 0 };
        for (i, (line, yaw)) in self.bush(0.46, 13, 0.0065, hex(0x7a7264)).into_iter().enumerate() {
            self.clothe(&line, yaw, i, look, |t, s, r| edged(0x1f5630, CREAM, t, s, r));
            let (swollen, ripe) = (self.since(0.64 + i as f32 * 0.01, 0.2), self.since(0.85 + i as f32 * 0.005, 0.1));
            if swollen > 0.05 && i % 3 != 1 {
                let red = self.flower(hex(0x7a9a3a).lerp(hex(0xd01a20), ripe));
                for m in 0..7 {
                    self.fruit.ball(along(&line, 0.82) + round(m as f32 * GOLDEN, 0.0085) + Vec3::Y * 0.003 * (m % 3) as f32, 0.0046 * swollen, red, 8, 1.0);
                }
            }
        }
    }

    // Herbs.

    /// Many thin stems with a pair of leaves every so often.
    fn herb(&mut self, stems: usize, long: f32, leaf: f32, wide: f32, lies: f32, outline: fn(f32) -> f32, paint: Paint) -> Vec<(Vec3, f32)> {
        let (seed, w, tall, thin) = (self.s.seed as f32, self.s.wilt, self.tall(), 1.0 - self.s.leggy * 0.3);
        let mut ends = Vec::new();
        for i in 0..stems {
            let k = i as f32 / stems as f32;
            let (grown, r) = (self.since(0.03 + k * 0.4, 0.5), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.04 * k.sqrt()), yaw, 1.48 - lies * k - w * 0.4, long * (0.75 + 0.4 * r) * grown * tall, -0.15 + w * 0.9, 7);
            self.stem(&line, 5, |t| 0.0016 * (1.2 - 0.6 * t), hex(0x8a8a5a));
            const PAIRS: usize = 7;
            for j in 1..=PAIRS {
                let t = j as f32 / PAIRS as f32;
                for half in [0.0, PI] {
                    let size = leaf * grown * (1.1 - 0.45 * t) * (0.85 + 0.3 * self.dice.roll());
                    self.painted(along(&line, t), yaw + j as f32 * FRAC_PI_2 + half, 0.45 + 0.35 * t, size, size * wide * thin, cuts::of(outline, 0.45, 0.25, 7), paint);
                }
            }
            ends.push((line[7], k));
        }
        ends
    }

    pub(super) fn oregano(&mut self) {
        for (at, k) in self.herb(26, 0.16, 0.022, 0.36, 0.75, cuts::OVAL, |t, _, _| hex(0x6a9a50).lerp(hex(0x86b466), t)) {
            let open = self.since(0.8 + k * 0.08, 0.12);
            if open > 0.05 {
                for m in 0..5 {
                    self.blossom(at + round(m as f32 * GOLDEN, 0.005), Vec3::Y + round(m as f32 * GOLDEN, 0.7), open, 0.0055 * open, 4, 0xe0b4dc, 0xf6e6f4);
                }
            }
        }
    }

    /// Sage in three colours: green, cream at the edge, and pink where it is young.
    pub(super) fn tricolor_sage(&mut self) {
        self.herb(16, 0.2, 0.052, 0.24, 0.6, cuts::OVAL, |t, s, r| edged(0x7f9a78, if r > 0.6 { 0xe0a0b4 } else { CREAM }, t, s, r));
    }

    pub(super) fn pineapple_mint(&mut self) {
        self.herb(22, 0.2, 0.034, 0.42, 0.55, cuts::TOOTHED, |t, s, r| if r > 0.9 { hex(WHITE) } else { edged(0x5fa04a, WHITE, t, s, r) });
    }

    /// Threads instead of leaves, and a wheel of yellow flowers on top.
    pub(super) fn dill(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..9 {
            let k = i as f32 / 9.0;
            let (grown, r) = (self.since(0.03 + k * 0.35, 0.5), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.025 * k.sqrt()), yaw, 1.5 - 0.3 * k - w * 0.4, (0.3 + 0.07 * r) * grown * tall, 0.15 + w * 0.9, 8);
            self.stem(&line, 6, |t| 0.0022 * (1.2 - 0.7 * t), hex(0x7fa84e));
            for j in 1..8 {
                let t = j as f32 / 9.0;
                let turn = yaw + j as f32 * GOLDEN;
                let frond = curve(along(&line, t), turn, 0.8 - w * 0.5, 0.085 * grown * (1.15 - t * 0.6), 0.5, 6);
                self.stem(&frond, 4, |_| 0.0007, hex(0x7fa84e));
                for m in 0..16 {
                    let u = 0.2 + m as f32 * 0.05;
                    let side = if m % 2 == 0 { 1.0 } else { -1.0 };
                    let up = 0.35 - self.dice.roll() * 0.5;
                    self.leaf(along(&frond, u), turn + side * 0.9, up, 0.022 * grown * (1.25 - u * 0.6), 0.0006, cuts::of(cuts::LANCE, 0.3, 0.0, 2), hex(0x5f9440), hex(0x86b85a));
                }
            }
            let open = self.since(0.78 + k * 0.08, 0.14);
            if open > 0.05 && i % 2 == 0 {
                let gold = self.flower(hex(0xe2cc38));
                for m in 0..15 {
                    let a = m as f32 * GOLDEN;
                    let end = line[8] + (round(a, 0.03 * ((m as f32 + 0.5) / 15.0).sqrt()) + Vec3::Y * 0.022) * open;
                    self.stem(&[line[8], line[8].lerp(end, 0.5) + Vec3::Y * 0.002, end], 4, |_| 0.0005, hex(0x9ab04a));
                    for n in 0..4 {
                        self.petals.ball(end + round(n as f32 * FRAC_PI_2, 0.0026), 0.0015 * open, gold, 6, 0.8);
                    }
                }
            }
        }
    }

    // What climbs, and what creeps.

    /// A monstera with half of some leaves white.
    pub(super) fn white_monstera(&mut self) {
        let (w, thin, seed, tall) = (self.s.wilt, 1.0 - self.s.leggy * 0.3, self.s.seed as f32, self.tall());
        for i in 0..10 {
            let k = i as f32;
            let grown = self.since(0.05 + k * 0.082, 0.24);
            if grown < 0.02 {
                continue;
            }
            let (size, yaw) = (0.42 + 0.58 * k / 9.0, k * GOLDEN + seed);
            let foot = self.at(yaw.cos() * 0.012, 0.004, yaw.sin() * 0.012);
            let stalk = curve(foot, yaw, 1.32 - (1.0 - k / 10.0) * 0.32 - w * 0.3, (0.12 + 0.31 * size) * grown * tall, 0.42 + w * 0.7, 9);
            self.stem(&stalk, 8, |t| 0.0042 * size * (1.0 - 0.4 * t) * (0.4 + 0.6 * grown), hex(0x8aa468));
            let l = (0.07 + 0.19 * size) * smooth(grown * 1.15 - 0.1) * thin;
            let (turn, pitch, roll) = (yaw + (self.dice.roll() - 0.5) * 0.5, (self.dice.roll() - 0.5) * 0.3 - 0.12, (self.dice.roll() - 0.5) * 0.35);
            let (outline, wide, pieces) = if i >= 3 { (cuts::SPLIT, 0.47, 44) } else { (cuts::HEART, 0.4, 14) };
            self.painted(stalk[9], turn, pitch, l, l * wide, Cut { sweep: 0.13, roll, ..cuts::of(outline, 0.85, 0.13, pieces) }, |t, s, r| {
                // On some leaves one whole half is white, on the others there are splashes of it.
                if (r < 0.35 && s > 0.1) || (r > 0.8 && s < -0.1) { hex(WHITE) } else { splashed(0x2a6434, WHITE, 0.3, t, s, r) }
            });
        }
    }

    pub(super) fn marble_queen(&mut self) {
        let cut = Cut { sweep: -0.05, ..cuts::of(cuts::HEART, 0.75, 0.2, 14) };
        self.trailing(Trailing { vines: 7, reach: 0.9, apart: 1.6, long: 0.078, wide: 0.4, stalk: 0.026, stem: 0xa8b878, cut }, |t, s, r| splashed(0x5a9440, WHITE, 0.58, t, s, r));
    }

    /// Ivy, grey and green with a white edge.
    pub(super) fn glacier_ivy(&mut self) {
        const LOBES: [(f32, f32); 5] = [(0.0, 1.0), (0.75, 0.74), (-0.75, 0.74), (1.6, 0.45), (-1.6, 0.45)];
        let thin = 1.0 - self.s.leggy * 0.3;
        for k in 0..8 {
            let Some((line, long)) = self.vine(k, 0.85) else { continue };
            self.stem(&line, 5, |t| 0.0018 - 0.0008 * t, hex(0x8a7a62));
            self.along_vine(&line, long, 1.3, |g, at, turn, pitch, old| {
                let size = 0.032 * old.powf(0.6) * (0.8 + 0.4 * g.dice.roll()) * thin;
                let stalk = curve(at, turn, 0.75, 0.018 * old, 0.6, 3);
                g.stem(&stalk, 4, |_| 0.0008, hex(0xa89a78));
                for (lobe, part) in LOBES {
                    g.painted(stalk[3], turn + lobe, pitch, size * part, size * 0.33 * part.sqrt(), cuts::of(cuts::LANCE, 0.4, 0.15, 6), |t, s, _| hex(0x5f8a6c).lerp(hex(WHITE), smooth((s.abs() - 0.3) * 1.8).max(smooth((t - 0.72) * 4.0))));
                }
            });
        }
    }

    pub(super) fn philodendron(&mut self) {
        let cut = Cut { sweep: -0.12, ..cuts::of(cuts::HEART, 0.8, 0.16, 10) };
        self.trailing(Trailing { vines: 7, reach: 1.0, apart: 1.5, long: 0.07, wide: 0.44, stalk: 0.03, stem: 0x8a9a52, cut }, |t, s, _| hex(0x2f7030).lerp(hex(0x6aa844), t * 0.5 + if s.abs() < 0.1 { 0.3 } else { 0.0 }));
    }

    /// Stripes of silver and purple.
    pub(super) fn inch_plant(&mut self) {
        let cut = cuts::of(cuts::LANCE, 0.45, 0.3, 8);
        self.trailing(Trailing { vines: 12, reach: 0.62, apart: 0.95, long: 0.052, wide: 0.24, stalk: 0.003, stem: 0x8a5a7a, cut }, |_, s, r| {
            if s.abs() < 0.1 { hex(0x6a3a72) } else if s.abs() < 0.8 { hex(0xc2cfc4) } else { hex(0x4a6a4a).lerp(hex(0x7a3a78), 0.4 + r * 0.5) }
        });
    }

    pub(super) fn clematis(&mut self) {
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        let line = self.climber(0.72, 3.5, 0.0024, hex(0x7a6248));
        for i in 0..26 {
            let t = (i as f32 + 0.7) / 26.0;
            let grown = self.since(0.06 + t * 0.6, 0.25);
            if grown < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let stalk = curve(along(&line, t), yaw, 0.6 - w * 0.4, 0.05 * grown, 0.5, 4);
            self.stem(&stalk, 5, |_| 0.001, hex(0x8a7a52));
            for side in [-0.9, 0.0, 0.9] {
                self.leaf(stalk[4], yaw + side, 0.0, 0.042 * grown, 0.012 * grown, cuts::of(cuts::OVAL, 0.5, 0.2, 6), FRESH.colour(), MID.colour());
            }
            let open = self.since(0.68 + t * 0.16, 0.14);
            if open > 0.05 && i % 2 == 0 {
                let out = along(&line, t) + round(yaw + 1.4, 0.045) + Vec3::Y * 0.012;
                self.stem(&[along(&line, t), along(&line, t).lerp(out, 0.5) + Vec3::Y * 0.006, out], 5, |_| 0.001, hex(0x8a7a52));
                self.blossom(out, round(yaw + 1.4, 1.0) + Vec3::Y * 0.35, open, 0.036 * open, 7, 0x7a4ac0, 0xf0ecc0);
            }
        }
    }

    // Grasses.

    /// Painted blades in a tuft.
    fn blades(&mut self, g: Tufted, pieces: usize, paint: Paint) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..g.many {
            let k = i as f32 / g.many as f32;
            let (grown, r, turn) = (self.since(0.015 + k * 0.4, 0.55), self.dice.roll(), self.dice.roll() - 0.5);
            if grown < 0.02 {
                continue;
            }
            let (yaw, out) = (i as f32 * GOLDEN + seed + turn, k.sqrt());
            let foot = self.at(0.0, 0.003, 0.0) + round(yaw, g.out * out);
            self.painted(foot, yaw, mix(1.52, g.pitch, out) + w * 0.25, g.long * (0.7 + 0.5 * r) * grown * tall, g.wide, cuts::of(cuts::BLADE, g.droop * (0.4 + out), 0.35, pieces), paint);
        }
    }

    /// Bands across it, as if the sun shone through a blind.
    pub(super) fn zebra_grass(&mut self) {
        self.blades(Tufted { many: 80, long: 0.56, wide: 0.0048, out: 0.036, pitch: 1.15, droop: 1.2, foot: 0, tip: 0 }, 34, |t, _, r| hex(0x4f8a34).lerp(hex(0xf0e88a), smooth(((t * 9.0 + r).fract() - 0.66) * 9.0) * smooth((0.97 - (t * 9.0 + r).fract()) * 12.0)));
    }

    pub(super) fn golden_sedge(&mut self) {
        self.blades(Tufted { many: 150, long: 0.24, wide: 0.0032, out: 0.03, pitch: 0.75, droop: 1.9, foot: 0, tip: 0 }, 10, |_, s, _| if s.abs() < 0.6 { hex(0xf0e070) } else { hex(0x3f7a34) });
    }

    pub(super) fn blood_grass(&mut self) {
        self.blades(Tufted { many: 95, long: 0.34, wide: 0.0034, out: 0.036, pitch: 1.25, droop: 0.45, foot: 0, tip: 0 }, 8, |t, _, r| hex(0x7aa83e).lerp(hex(0xb8142c), smooth((t - 0.2 - r * 0.2) * 2.2)));
    }

    // What keeps water for dry times.

    /// Like the snake plant, silver all over.
    pub(super) fn moonshine(&mut self) {
        let (w, seed) = (self.s.wilt, self.s.seed as f32);
        for i in 0..12 {
            let k = i as f32;
            let grown = self.since(0.015 + k * 0.07, 0.32);
            let r = [0; 3].map(|_| self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let (yaw, out) = (k * GOLDEN + seed, 0.008 + 0.028 * (k / 12.0).sqrt());
            let cut = Cut { roll: (r[1] - 0.5) * 1.2, ..cuts::of(cuts::BLADE, 0.16 + w * 0.2, 0.34, 18) };
            self.painted(self.at(0.0, 0.004, 0.0) + round(yaw, out), yaw, 1.48 - 0.1 * r[2], (0.24 + 0.22 * r[0]) * grown, 0.032, cut, |t, s, _| if s.abs() > 0.9 { hex(0x3a6a4a) } else { hex(0xb4cdb8).lerp(hex(0x93b49c), smooth((t * 30.0 + s).sin())) });
        }
    }

    /// A jade plant with cream in its leaves and pink at their edge.
    pub(super) fn tricolor_jade(&mut self) {
        let thin = 1.0 - self.s.leggy * 0.3;
        for (i, (line, yaw)) in self.bush(0.34, 12, 0.009, hex(0x9a7f5e)).into_iter().enumerate() {
            for j in 0..6 {
                let t = 0.3 + j as f32 * 0.14;
                let grown = self.since(0.14 + i as f32 * 0.025 + t * 0.2, 0.3);
                if grown < 0.03 {
                    continue;
                }
                for half in [0.0, PI] {
                    let turn = yaw + j as f32 * FRAC_PI_2 + half;
                    let (long, r) = ((0.03 + 0.008 * self.dice.roll()) * grown * thin, self.dice.roll());
                    let main = self.tint(hex(if r < 0.45 { 0x6a9f5c } else if r < 0.8 { 0xb8cc90 } else { CREAM }));
                    let pink = self.tint(hex(0xe07a86));
                    let leaf = curve(along(&line, t), turn, 0.6 - self.s.wilt * 0.5, long, -0.35, 5);
                    self.fruit.tube(&leaf, 9, Some(0.36), move |u| long * 0.33 * (PI * (0.08 + 0.88 * u.powf(1.15))).sin().max(0.0).powf(0.7) + 0.0002, |u| main.lerp(pink, smooth((u - 0.74) * 5.0) * 0.9));
                }
            }
        }
    }

    /// A rosette of fat leaves, every one a tube that runs to a point.
    fn spears(&mut self, many: usize, long: f32, stout: f32, flat: f32, low: f32, paint: impl Fn(f32, usize) -> Vec3) {
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        for i in 0..many {
            let k = i as f32 / many as f32;
            let (grown, r) = (self.since(0.012 + k * 0.5, 0.42), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let l = long * mix(1.0, 0.5, k) * (0.85 + 0.3 * r) * grown;
            let line = curve(self.at(0.0, 0.002, 0.0) + round(yaw, 0.008 * (1.0 - k)), yaw, mix(low, 1.45, k) - w * 0.3, l, -0.35 + w * 0.8, 16);
            let (dead, pale) = (self.s.dead, self.s.leggy * 0.4);
            self.fruit.tube(&line, 9, Some(flat), move |t| stout * grown.sqrt() * (0.75 + 0.5 * t).min(1.0) * (1.0 - t.powf(2.6)) + 0.0002, |t| {
                let c = paint(t, i).lerp(hex(0xa9a63e), pale);
                if dead { c.lerp(hex(0x6b4e2c), 0.88) } else { c }
            });
        }
    }

    /// White ridges across dark green.
    pub(super) fn haworthia(&mut self) {
        self.spears(34, 0.09, 0.0066, 0.6, 0.5, |t, _| hex(0x24502e).lerp(hex(0xf0f2e6), smooth(((t * 15.0).fract() - 0.62) * 7.0)));
    }

    /// Broad leaves with a yellow edge and a thorn at the tip.
    pub(super) fn agave(&mut self) {
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        for i in 0..26 {
            let k = i as f32 / 26.0;
            let (grown, r) = (self.since(0.012 + k * 0.52, 0.42), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let (long, pitch) = (0.2 * mix(1.0, 0.62, k) * (0.9 + 0.2 * r) * grown, mix(0.35, 1.42, k) + w * 0.4);
            self.painted(self.at(0.0, 0.0, 0.0) + round(yaw, 0.01), yaw, pitch, long, 0.0215 * grown.sqrt(), cuts::of(cuts::BLADE, -0.28, 0.55, 14), |t, s, _| {
                if t > 0.96 { hex(0x4a2a20) } else if s.abs() > 0.9 { hex(0xf0dc78) } else { hex(0x5a8a7a).lerp(hex(0x7aa694), t) }
            });
        }
    }

    // From bulbs and tubers.

    pub(super) fn crocus(&mut self) {
        const COLOURS: [u32; 3] = [0x7a4ac8, 0xf4b82a, 0xf2eefa];
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..11 {
            let k = i as f32 / 11.0;
            let yaw = i as f32 * GOLDEN + seed;
            let foot = self.at(0.0, 0.003, 0.0) + round(yaw, 0.05 * k.sqrt());
            for j in 0..5 {
                let grown = self.since(0.02 + k * 0.1 + j as f32 * 0.03, 0.45);
                if grown > 0.02 {
                    let long = (0.1 + 0.03 * self.dice.roll()) * grown * tall;
                    self.painted(foot, yaw + j as f32 * GOLDEN, 1.25, long, 0.0018, cuts::of(cuts::BLADE, 0.7, 0.3, 6), |_, s, _| if s.abs() < 0.1 { hex(0xe6eed8) } else { hex(0x3f7f38) });
                }
            }
            let up = self.since(0.45 + k * 0.1, 0.25);
            if up < 0.03 {
                continue;
            }
            let line = curve(foot, yaw, 1.5 - w * 0.4, 0.06 * up * tall, 0.1 + w, 5);
            self.stem(&line, 6, |_| 0.0016, hex(0xe8e6f0));
            let (open, c) = (self.since(0.7 + k * 0.1, 0.16), self.flower(hex(COLOURS[(i + self.s.seed as usize) % COLOURS.len()])));
            let orange = self.flower(hex(0xf08a1a));
            self.petals.stand = Stand::along(line[5], line[5] - line[4]);
            for m in 0..6 {
                let a = m as f32 * TAU / 6.0;
                self.petals.leaf(round(a, 0.0015), a, 1.15 - open * 0.35, 0.036 * (0.4 + 0.6 * up), 0.0105, cuts::of(cuts::OVAL, -0.65, 0.4, 7), |t, _| c * (0.72 + 0.35 * t));
            }
            self.petals.tube(&[Vec3::ZERO, Vec3::Y * 0.014, Vec3::Y * 0.026], 6, None, |t| 0.0008 + 0.001 * t, |_| orange);
            self.petals.stand = Stand::HERE;
        }
    }

    pub(super) fn lily(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..4 {
            let k = i as f32;
            let yaw = k * TAU / 4.0 + seed;
            let up = self.since(0.02 + k * 0.03, 0.66);
            if up < 0.02 {
                continue;
            }
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.03), yaw, 1.48 - w * 0.2, (0.42 + 0.06 * self.dice.roll()) * up * tall, 0.08 + w * 0.7, 10);
            self.stem(&line, 7, |t| 0.0032 * (1.2 - 0.5 * t), hex(0x6a9a48));
            for j in 0..20 {
                let t = 0.06 + j as f32 * 0.042;
                let long = 0.085 * up * (1.1 - t * 0.5);
                self.leaf(along(&line, t), yaw + j as f32 * GOLDEN, 0.5, long, long * 0.085, cuts::of(cuts::LANCE, 0.7, 0.25, 6), MID.colour(), FRESH.colour());
            }
            let open = self.since(0.72 + k * 0.03, 0.16);
            for m in 0..3 {
                let turn = yaw + m as f32 * TAU / 3.0;
                let neck = curve(line[10], turn, 0.5, 0.04, 0.3, 3);
                self.stem(&neck, 5, |_| 0.0014, hex(0x6a9a48));
                if open > 0.03 {
                    let (pink, white, rust) = (self.flower(hex(0xe86a98)), self.flower(hex(0xfcf2f0)), self.flower(hex(0xa84a1c)));
                    self.petals.stand = Stand::along(neck[3], neck[3] - neck[2] + Vec3::Y * 0.006);
                    for n in 0..6 {
                        let a = n as f32 * TAU / 6.0;
                        // The tips roll back.
                        self.petals.leaf(round(a, 0.002), a, mix(1.5, 0.75, open), 0.062 * (0.5 + 0.5 * open), 0.013 * open + 0.002, cuts::of(cuts::LANCE, 1.3 * open, 0.3, 9), |_, s| white.lerp(pink, 1.0 - s.abs() * 0.9));
                        let end = round(a + 0.5, 0.012 * open) + Vec3::Y * 0.034;
                        self.petals.tube(&[Vec3::ZERO, end * 0.6, end], 4, None, |_| 0.0006, |_| white);
                        self.petals.ball(end, 0.0024 * open, rust, 6, 0.7);
                    }
                    self.petals.stand = Stand::HERE;
                }
            }
        }
    }

    /// Yellow stripes along every vein, and orange flags on top.
    pub(super) fn striped_canna(&mut self) {
        let cut = cuts::of(cuts::OVAL, 0.55, 0.22, 40);
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..4 {
            let k = i as f32;
            let yaw = k * GOLDEN + seed;
            let up = self.since(0.02 + k * 0.06, 0.65);
            if up < 0.02 {
                continue;
            }
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.022), yaw, 1.5 - w * 0.15, 0.48 * (1.0 - k * 0.07) * up * tall, 0.06 + w * 0.5, 9);
            self.stem(&line, 8, |t| 0.0055 * (1.15 - 0.6 * t), hex(0x8a6a4a));
            for j in 0..6 {
                let t = 0.12 + j as f32 * 0.14;
                let grown = self.since(0.08 + k * 0.04 + t * 0.4, 0.3);
                if grown > 0.03 {
                    let long = (0.2 - 0.05 * t) * grown;
                    self.painted(along(&line, t), yaw + j as f32 * 2.5, 1.0 - 0.2 * t, long, long * 0.22, cut, |t, s, _| {
                        let vein = ((t + s.abs() * 0.12) * 62.0).sin();
                        if s.abs() < 0.1 { hex(0xf0e48a) } else { hex(0x4f8f34).lerp(hex(0xf0e070), smooth(vein * 1.5 + 0.1)) }
                    });
                }
            }
            let open = self.since(0.72 + k * 0.04, 0.16);
            for m in 0..6 {
                if open > 0.03 {
                    let at = along(&line, 0.9 + m as f32 * 0.02);
                    self.blossom(at + round(m as f32 * GOLDEN, 0.008), round(m as f32 * GOLDEN, 0.8) + Vec3::Y, open, 0.036 * open, 4, 0xf2762a, 0xf6c83a);
                }
            }
        }
    }

    // Vegetables.

    pub(super) fn bell_pepper(&mut self) {
        const COLOURS: [u32; 3] = [0xd8241e, 0xf2c01e, 0xf07a1a];
        let look = Leafy { many: 10, from: 0.15, long: 0.07, wide: 0.3, outline: cuts::OVAL, droop: 0.55, pieces: 7, young: 0x6fb03c, old: 0x35782c };
        let colour = COLOURS[self.s.seed as usize % COLOURS.len()];
        for (i, (line, yaw)) in self.bush(0.46, 10, 0.006, hex(0x6a8a3a)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (swollen, ripe) = (self.since(0.68 + k * 0.01, 0.2), self.since(0.86 + k * 0.006, 0.1));
            let at = along(&line, 0.7);
            if swollen < 0.08 {
                let out = self.since(0.58 + k * 0.01, 0.08);
                if out > 0.05 {
                    self.blossom(at, round(yaw, 0.5) - Vec3::Y * 0.4, out, 0.011, 6, 0xf8f6ec, 0xe8d050);
                }
            } else if i % 3 != 2 {
                let (c, r) = (self.flower(hex(0x3f8a2c).lerp(hex(colour), ripe)), 0.021 * swollen);
                self.stem(&[at, at - Vec3::Y * r * 0.3, at - Vec3::Y * r * 0.7], 5, |_| 0.0022, hex(0x4f8a2c));
                // Four lobes about a middle, which narrow to the foot.
                for lobe in 0..4 {
                    let middle = at - Vec3::Y * r * 1.5 + round(lobe as f32 * FRAC_PI_2 + yaw, r * 0.38);
                    self.fruit.ball(middle, r * 0.62, c, 12, 1.5);
                }
            }
        }
    }

    pub(super) fn spinach(&mut self) {
        let cut = Cut { wave: 0.16, ..cuts::of(cuts::OVAL, 0.6, 0.2, 10) };
        self.stalked(Stalked { many: 24, up: 0.075, steep: 0.55, stalk: 0x7ab04a, stout: 0.0022, long: 0.088, wide: 0.34, tilt: 0.45, cut }, |t, s, _| if s.abs() < 0.1 { hex(0x86b858) } else { hex(0x1f5f2a).lerp(hex(0x3a8036), t) });
    }

    /// A ball of leaves, one wrapped over the other.
    pub(super) fn red_cabbage(&mut self) {
        const LEAVES: usize = 30;
        let seed = self.s.seed as f32;
        for i in 0..LEAVES {
            let k = i as f32 / LEAVES as f32;
            let (grown, r) = (self.since(0.02 + k * 0.45, 0.45), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let long = mix(0.16, 0.095, k) * grown * (0.9 + r * 0.2);
            let cut = Cut { wave: mix(0.3, 0.05, k), ..cuts::of(cuts::OVAL, mix(0.45, -1.9, smooth(k * 1.6)), 0.4, 12) };
            self.painted(self.at(0.0, 0.002, 0.0) + round(yaw, 0.01), yaw, mix(0.4, 0.95, smooth(k * 1.6)), long, long * 0.46, cut, |t, s, _| {
                if s.abs() < 0.1 { hex(0xe0b8d4) } else { hex(0x6a2a62).lerp(hex(0x8a7a9e), t * 0.5) }
            });
        }
        let heart = self.since(0.4, 0.55);
        let c = self.tint(hex(0x7a3270));
        if heart > 0.02 {
            self.fruit.ball(self.at(0.0, -0.045 * heart, 0.0), 0.047 * heart, c, 20, 0.95);
        }
    }

    /// Dark leaves with red ribs, and the root half out of the soil.
    pub(super) fn beet(&mut self) {
        let cut = Cut { wave: 0.2, ..cuts::of(cuts::OVAL, 0.6, 0.25, 12) };
        let seed = self.s.seed as f32;
        let swollen = self.since(0.35, 0.65);
        for i in (0..3).filter(|_| swollen > 0.02) {
            let at = self.at(0.0, 0.0, 0.0) + round(i as f32 * TAU / 3.0 + seed, 0.042);
            let red = self.flower(hex(0x7a1a3a));
            self.fruit.ball(at, 0.006 + 0.019 * swollen, red, 16, 0.9);
        }
        self.stalked(Stalked { many: 20, up: 0.1, steep: 1.0, stalk: 0xb01a48, stout: 0.0024, long: 0.12, wide: 0.27, tilt: 0.75, cut }, |t, s, _| if s.abs() < 0.1 { hex(0xc0204e) } else { hex(0x2a5a2a).lerp(hex(0x4f7a34), t) });
    }

    // Flowers.

    pub(super) fn zinnia(&mut self) {
        const COLOURS: [(u32, u32); 4] = [(0xc81a5a, 0xf0508a), (0xe0701a, 0xf8a83a), (0xa81a1a, 0xe83a2e), (0xd8c83a, 0xf6ec9a)];
        self.herb(8, 0.17, 0.05, 0.27, 0.45, cuts::OVAL, |t, _, _| hex(0x3f7a2e).lerp(hex(0x6aa844), t));
        for (i, (at, way, open, _)) in self.flower_stems(9, 0.28, 0.03, 0.42).into_iter().enumerate() {
            let (inner, outer) = COLOURS[(i + self.s.seed as usize) % COLOURS.len()];
            if open > 0.03 {
                self.double_flower(at, way + Vec3::Y * 0.5, open, 0.027 * open, 34, inner, outer);
                let gold = self.flower(hex(0xf0c030));
                self.petals.ball(at + Vec3::Y * 0.008 * open, 0.0045 * open, gold, 8, 0.7);
            }
        }
    }

    /// Faces: two petals up, two aside and one down, with a dark mask.
    pub(super) fn pansy(&mut self) {
        const COLOURS: [(u32, u32); 3] = [(0x5a2ab0, 0xf6d030), (0xf6d030, 0x3a1a4a), (0xb02a5a, 0xf8ecd0)];
        self.herb(14, 0.08, 0.036, 0.36, 0.9, cuts::TOOTHED, |t, _, _| hex(0x3a7a34).lerp(hex(0x66a84a), t));
        for (i, (at, way, open, yaw)) in self.flower_stems(13, 0.15, 0.04, 0.4).into_iter().enumerate() {
            if open < 0.03 {
                continue;
            }
            let (petal, other) = COLOURS[(i + self.s.seed as usize) % COLOURS.len()];
            let (petal, other, mask) = (self.flower(hex(petal)), self.flower(hex(other)), self.flower(hex(0x24102c)));
            self.petals.stand = Stand::along(at, round(yaw, 1.0) + way * 0.7);
            for (m, (a, size)) in [(1.2_f32, 1.0), (1.94, 1.0), (0.1, 0.9), (3.04, 0.9), (4.71, 1.15)].into_iter().enumerate() {
                let c = if m < 2 { petal } else { petal.lerp(other, 0.75) };
                let long = 0.024 * open * size;
                self.petals.leaf(Vec3::Y * 0.0006 * m as f32, a, 0.2 - self.s.wilt * 0.5, long, long * 0.5, cuts::of(cuts::PETAL, 0.3, 0.05, 7), |t, _| if m < 2 { c } else { mask.lerp(c, smooth((t - 0.3) * 4.0)) });
            }
            let gold = self.flower(hex(0xf8d838));
            self.petals.ball(Vec3::Y * 0.003, 0.0018 * open, gold, 6, 0.8);
            self.petals.stand = Stand::HERE;
        }
    }

    pub(super) fn cosmos(&mut self) {
        const COLOURS: [u32; 3] = [0xe86aa8, 0xf8f0f4, 0xb81a5a];
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..12 {
            let k = i as f32 / 12.0;
            let grown = self.since(0.03 + k * 0.35, 0.5);
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.03 * k.sqrt()), yaw, 1.45 - 0.4 * k - w * 0.4, 0.22 * grown * tall, 0.2 + w, 6);
            self.stem(&line, 5, |_| 0.0013, FRESH.colour());
            for m in 0..18 {
                let t = 0.15 + m as f32 * 0.046;
                self.leaf(along(&line, t), yaw + m as f32 * GOLDEN, 0.5, 0.045 * grown, 0.0007, cuts::of(cuts::LANCE, 0.5, 0.0, 3), MID.colour(), FRESH.colour());
            }
        }
        for (i, (at, way, open, _)) in self.flower_stems(10, 0.36, 0.03, 0.42).into_iter().enumerate() {
            if open > 0.03 {
                self.blossom(at, way + Vec3::Y * 0.6, open, 0.034 * open, 8, COLOURS[(i + self.s.seed as usize) % COLOURS.len()], 0xf0c030);
            }
        }
    }

    /// Grown for its leaves: red and pink within, lime at the edge.
    pub(super) fn coleus(&mut self) {
        self.herb(13, 0.24, 0.075, 0.33, 0.5, cuts::TOOTHED, |t, s, r| {
            let heart = hex(0xb01a3e).lerp(hex(0xf0789a), smooth((0.45 - s.abs()) * 2.4) * smooth((0.8 - t) * 2.5));
            heart.lerp(hex(0xb8d83e), smooth((s.abs() - 0.55 + (t * 13.0 + r * 8.0).sin() * 0.12) * 2.6).max(smooth((t - 0.88) * 7.0)))
        });
    }

    /// Round leaves with a white edge, and balls of red flowers over them.
    pub(super) fn geranium(&mut self) {
        /// Round, with a wavy edge.
        fn disc(t: f32) -> f32 {
            (1.0 - (t * 2.0 - 1.0).powi(2)).max(0.0).sqrt() * (0.95 + 0.05 * (t * 30.0).cos())
        }
        let cut = Cut { wave: 0.14, ..cuts::of(disc, 0.25, -0.15, 12) };
        self.stalked(Stalked { many: 26, up: 0.13, steep: 0.6, stalk: 0x8aa85a, stout: 0.0017, long: 0.062, wide: 0.5, tilt: 0.15, cut }, |t, s, r| edged(0x5f9a48, WHITE, t, s, r).lerp(hex(WHITE), smooth((t - 0.84) * 6.0)));
        for (at, _, open, _) in self.flower_stems(6, 0.25, 0.02, 0.44) {
            if open < 0.03 {
                continue;
            }
            for m in 0..18 {
                let y = 1.0 - (m as f32 + 0.5) / 18.0 * 1.3;
                let out = round(m as f32 * GOLDEN, (1.0 - y * y).max(0.0).sqrt()) + Vec3::Y * y;
                self.blossom(at + out * 0.023 * open, out, open, 0.0135 * open, 5, 0xe0283a, 0xf6d8d0);
            }
        }
    }

    // Ferns.

    /// Black threads with little green fans.
    pub(super) fn maidenhair(&mut self) {
        let (w, seed, tall, thin) = (self.s.wilt, self.s.seed as f32, self.tall(), 1.0 - self.s.leggy * 0.35);
        for i in 0..24 {
            let k = i as f32 / 24.0;
            let (grown, r) = (self.since(0.03 + k * 0.5, 0.4), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.012), yaw, 1.1 + 0.35 * k - w * 0.4, (0.2 + 0.07 * r) * grown * tall, 1.0 + w * 0.5, 9);
            self.stem(&line, 5, |t| 0.001 * (1.1 - t * 0.6), hex(0x2a1c18));
            for j in 0..6 {
                let t = 0.4 + j as f32 * 0.11;
                for side in [-1.0, 1.0] {
                    let twig = curve(along(&line, t), yaw + side * 0.9, 0.1, 0.055 * grown * (1.3 - t), 0.5, 4);
                    self.stem(&twig, 4, |_| 0.0005, hex(0x2a1c18));
                    for m in 0..5 {
                        let long = 0.0135 * grown * thin;
                        let turn = yaw + side * 0.9 + if m % 2 == 0 { 0.8 } else { -0.8 };
                        self.leaf(along(&twig, 0.2 + m as f32 * 0.2), turn, -0.1, long, long * 0.5, cuts::of(|t| t.powf(0.7) * (1.0 - ((t - 0.85) / 0.15).max(0.0) * 0.5), 0.3, 0.1, 4), hex(0x86c05a), hex(0x6aae48));
                    }
                }
            }
        }
    }

    /// Whole leaves in a nest, apple green with a dark rib.
    pub(super) fn birds_nest(&mut self) {
        let (seed, tall) = (self.s.seed as f32, self.tall());
        for i in 0..24 {
            let k = i as f32 / 24.0;
            let (grown, r) = (self.since(0.02 + k * 0.52, 0.42), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let long = mix(0.28, 0.15, k) * (0.85 + 0.25 * r) * grown * tall;
            self.painted(self.at(0.0, 0.002, 0.0) + round(yaw, 0.014), yaw, mix(0.75, 1.4, k), long, 0.024 * grown.sqrt(), Cut { wave: 0.35, ..cuts::of(cuts::BLADE, 0.75, 0.25, 18) }, |t, s, _| if s.abs() < 0.1 { hex(0x4a3a24) } else { hex(0x6fb43e).lerp(hex(0xa4d45a), t * 0.6) });
        }
    }

    /// Few long fingers to a frond, each with silver down its middle.
    pub(super) fn silver_lace(&mut self) {
        let (w, seed, tall) = (self.s.wilt, self.s.seed as f32, self.tall());
        for i in 0..20 {
            let k = i as f32 / 20.0;
            let (grown, r) = (self.since(0.03 + k * 0.5, 0.4), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.01), yaw, 1.05 + 0.4 * k - w * 0.4, (0.19 + 0.07 * r) * grown * tall, 0.8 + w * 0.5, 9);
            self.stem(&line, 5, |_| 0.0011, hex(0x9aa85a));
            let paint: Paint = |_, s, _| hex(0xe6eee0).lerp(hex(0x3f7f42), smooth((s.abs() - 0.35) * 2.2));
            for j in 0..4 {
                let t = 0.5 + j as f32 * 0.14;
                for side in [-1.0, 1.0] {
                    let long = 0.085 * grown * (1.35 - t);
                    self.painted(along(&line, t), yaw + side * 0.95, 0.1, long, long * 0.11, Cut { wave: 0.3, ..cuts::of(cuts::LANCE, 0.6, 0.15, 7) }, paint);
                }
            }
            self.painted(line[9], yaw, -0.2, 0.06 * grown, 0.0065 * grown, cuts::of(cuts::LANCE, 0.5, 0.15, 7), paint);
        }
    }

    // From far away.

    /// Dark leaves with patches as pink as chewing gum.
    pub(super) fn pink_princess(&mut self) {
        let cut = Cut { sweep: -0.12, ..cuts::of(cuts::HEART, 0.6, 0.14, 18) };
        self.stalked(Stalked { many: 15, up: 0.2, steep: 0.95, stalk: 0x7a3a46, stout: 0.0025, long: 0.13, wide: 0.37, tilt: -0.15, cut }, |t, s, r| if r < 0.2 { hex(0xf09ab8) } else { splashed(0x24402e, 0xf09ab8, 0.36, t, s, r) });
    }

    /// Red veins on two greens. It folds its leaves at night, like hands.
    pub(super) fn prayer_plant(&mut self) {
        let cut = cuts::of(cuts::OVAL, 0.45, 0.14, 26);
        self.stalked(Stalked { many: 24, up: 0.1, steep: 0.6, stalk: 0xa8485a, stout: 0.0015, long: 0.105, wide: 0.32, tilt: 0.35, cut }, |t, s, _| {
            let vein = ((t - s.abs() * 0.14) * 44.0).sin();
            if s.abs() < 0.1 || vein > 0.8 { return hex(0xe0344a) }
            hex(0xa8cc5a).lerp(hex(0x2a5a34), smooth((s.abs() - 0.25) * 3.0) * smooth(vein + 1.1))
        });
    }

    pub(super) fn polka_dot(&mut self) {
        self.herb(20, 0.17, 0.042, 0.36, 0.7, cuts::OVAL, |t, s, r| splashed(0x3f6f42, if r > 0.92 { WHITE } else { 0xf0a0b8 }, 0.6, t * 2.2, s * 1.8, r));
    }

    /// Waxy leaves, green, cream and pink, and balls of flowers like stars.
    pub(super) fn tricolor_hoya(&mut self) {
        let cut = cuts::of(cuts::OVAL, 0.35, 0.18, 9);
        self.trailing(Trailing { vines: 8, reach: 0.8, apart: 1.35, long: 0.058, wide: 0.27, stalk: 0.008, stem: 0xb07a6a, cut }, |t, s, r| if r > 0.85 { hex(0xf0b0b8) } else { hex(CREAM).lerp(hex(0x3f7a3e), smooth((s.abs() - 0.3 + (t * 9.0 + r * 30.0).sin() * 0.2) * 2.4)) });
        for k in 0..5 {
            let open = self.since(0.78 + k as f32 * 0.025, 0.14);
            if open < 0.05 {
                continue;
            }
            let yaw = k as f32 * TAU / 5.0 + self.s.seed as f32;
            let foot = self.at(0.0, 0.003, 0.0) + round(yaw, 0.02);
            let line = curve(foot, yaw, 1.25, 0.09 * self.tall(), 0.9, 5);
            self.stem(&line, 5, |_| 0.0014, hex(0xb07a6a));
            for m in 0..20 {
                let y = 1.0 - (m as f32 + 0.5) / 20.0 * 1.6;
                let out = round(m as f32 * GOLDEN, (1.0 - y * y).max(0.0).sqrt()) + Vec3::Y * y;
                self.blossom(line[5] + out * 0.017 * open, out, open, 0.0075 * open, 5, 0xf6d4dc, 0xc82a4a);
            }
        }
    }

    /// Long leaves as if somebody had painted them in cream, and wine red below.
    pub(super) fn stromanthe(&mut self) {
        let cut = cuts::of(cuts::OVAL, 0.5, 0.2, 22);
        self.stalked(Stalked { many: 20, up: 0.17, steep: 0.95, stalk: 0xa02a4e, stout: 0.0018, long: 0.17, wide: 0.17, tilt: 0.75, cut }, |t, s, r| {
            let brushed = ((t - s.abs() * 0.1) * 21.0 + r * 40.0 + s * 2.0).sin() + (r * 70.0 + t * 8.0).sin() * 0.7;
            hex(0x2f6a3a).lerp(if r > 0.6 { hex(0xf2c8cc) } else { hex(CREAM) }, smooth(brushed * 1.2 + 0.1))
        });
        // The backs of the leaves are red: what stands in the middle is still rolled up, and shows them.
        for i in 0..4 {
            let grown = self.since(0.3 + i as f32 * 0.15, 0.3);
            if grown > 0.05 {
                let yaw = i as f32 * GOLDEN + self.s.seed as f32;
                let red = self.flower(hex(0xb02a56));
                self.leaf(self.at(0.0, 0.0, 0.0) + round(yaw, 0.008), yaw, 1.45, 0.24 * grown, 0.006, cuts::of(cuts::LANCE, 0.15, 0.7, 6), red, red);
            }
        }
    }

    /// A taro of the jungle with half its leaf white.
    pub(super) fn white_alocasia(&mut self) {
        let cut = Cut { sweep: -0.2, ..cuts::of(cuts::HEART, 0.45, 0.1, 24) };
        self.stalked(Stalked { many: 9, up: 0.3, steep: 1.1, stalk: 0x9ab080, stout: 0.0034, long: 0.22, wide: 0.34, tilt: -0.5, cut }, |t, s, r| {
            if r < 0.3 && s < -0.1 || r > 0.75 && s > 0.1 { hex(WHITE) } else { splashed(0x3f7f3e, WHITE, 0.34, t, s, r) }
        });
    }
}
