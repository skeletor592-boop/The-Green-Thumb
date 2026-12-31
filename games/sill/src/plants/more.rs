//! Twelve more plants: herbs and vegetables, flowers, and some that are only green.

use super::{Cut, DEEP, FRESH, GOLDEN, Grower, MID, STEM, along, curve, cuts};
use crate::shape::{hex, mix, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// The place round something: `a` radians about, so far out.
fn round(a: f32, out: f32) -> Vec3 {
    Vec3::new(a.cos() * out, 0.0, a.sin() * out)
}

impl Grower<'_> {
    pub(super) fn mint(&mut self) {
        let (tall, seed) = (self.tall(), self.s.seed as f32);
        for i in 0..7 {
            let k = i as f32;
            let (grown, long) = (self.since(0.04 + k * 0.05, 0.62), 0.2 + 0.06 * self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = k * GOLDEN + seed;
            let foot = self.at(0.0, 0.004, 0.0) + round(yaw, 0.008 + 0.006 * k.sqrt());
            self.basil_branch(foot, yaw, 1.42 - 0.07 * k, long * tall * grown, 0.05 + k * 0.05, 0.7, 6);
        }
    }

    pub(super) fn lettuce(&mut self) {
        const LEAVES: usize = 24;
        let (seed, thin) = (self.s.seed as f32, 1.0 - self.s.leggy * 0.3);
        for i in 0..LEAVES {
            let k = i as f32 / LEAVES as f32;
            let (grown, r) = (self.since(0.03 + k * 0.5, 0.45), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            // The first lie outermost; the heart stands up.
            let yaw = i as f32 * GOLDEN + seed;
            let long = (0.135 - 0.055 * k) * grown * (0.88 + r * 0.24);
            let cut = Cut { wave: 0.24, ..cuts::of(cuts::OVAL, mix(0.75, -0.55, k), 0.34, 12) };
            let foot = self.at(0.0, 0.003, 0.0) + round(yaw, 0.006);
            self.leaf(foot, yaw, mix(0.5, 1.35, k), long, long * 0.42 * thin, cut, hex(0xd3e29a), hex(0x86b53e).lerp(hex(0xa8cc58), k));
        }
    }

    pub(super) fn carrot(&mut self) {
        let (w, seed, tall) = (self.s.wilt, self.s.seed as f32, self.tall());
        // Its shoulders come up out of the soil.
        let swollen = self.since(0.55, 0.45);
        if swollen > 0.02 {
            let orange = self.flower(hex(0xe07a24));
            let (r, up) = (0.017 * swollen, 0.014 * swollen);
            for i in 0..3 {
                let at = self.at(0.0, 0.004, 0.0) + round(i as f32 * TAU / 3.0 + seed, 0.03);
                self.fruit.lathe(at, &[(r * 0.94, -0.01), (r, up * 0.5), (r * 0.72, up), (0.0, up * 1.05)], orange, 18);
            }
        }
        for i in 0..12 {
            let k = i as f32;
            let (grown, r) = (self.since(0.04 + k * 0.045, 0.5), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = k * GOLDEN + seed;
            let foot = self.at(0.0, 0.003, 0.0) + round((i % 3) as f32 * TAU / 3.0 + seed, 0.03);
            let line = curve(foot, yaw, 1.48 - 0.035 * k - w * 0.4, (0.2 + 0.07 * r) * grown * tall, 0.55 + w * 0.7, 8);
            self.stem(&line, 5, |t| 0.0017 * (1.0 - t * 0.6), FRESH.colour());
            // Leaves like feathers.
            for j in 0..9 {
                let t = 0.32 + j as f32 * 0.075;
                for side in [-1.0, 1.0] {
                    let long = 0.05 * grown * (1.15 - t);
                    let sprig = curve(along(&line, t), yaw + side * 1.05, 0.35, long, 0.5, 3);
                    self.stem(&sprig, 4, |_| 0.0006, FRESH.colour());
                    for m in 1..=3 {
                        for turn in [-0.7, 0.7] {
                            self.leaf(sprig[m], yaw + side * 1.05 + turn, 0.2, long * 0.42, long * 0.075, cuts::of(cuts::LANCE, 0.4, 0.2, 2), FRESH.colour(), MID.colour());
                        }
                    }
                }
            }
        }
    }

    /// Three toothed leaves on one stalk.
    fn trefoil(&mut self, end: Vec3, yaw: f32, long: f32) {
        for turn in [-1.25, 0.0, 1.25] {
            self.leaf(end, yaw + turn, 0.12, long, long * 0.4, Cut { wave: 0.06, ..cuts::of(cuts::TOOTHED, 0.6, 0.3, 9) }, MID.colour(), DEEP.colour().lerp(MID.colour(), 0.5));
        }
    }

    /// An open flower: petals about a yellow middle, facing `up`.
    fn bloom(&mut self, at: Vec3, up: Vec3, open: f32, long: f32, petals: usize, colour: Vec3, middle: f32) {
        let (colour, yellow, w) = (self.flower(colour), self.flower(hex(0xecb928)), self.s.wilt);
        let stand = crate::shape::Stand::along(at, up);
        self.petals.stand = stand;
        for m in 0..petals {
            let a = m as f32 * TAU / petals as f32;
            self.petals.leaf(round(a, middle * 0.7), a, mix(1.35, 0.12, open) - w * 0.5, long * (0.35 + 0.65 * open), long * 2.2 / petals as f32, cuts::of(cuts::PETAL, 0.25 + w * 0.6, 0.25, 5), |_, _| colour);
        }
        self.petals.ball(Vec3::Y * middle * 0.25, middle, yellow, 12, 0.55);
        self.petals.stand = crate::shape::Stand::HERE;
    }

    pub(super) fn strawberry(&mut self) {
        let (w, seed, tall) = (self.s.wilt, self.s.seed as f32, self.tall());
        for i in 0..13 {
            let k = i as f32;
            let (grown, r) = (self.since(0.04 + k * 0.04, 0.35), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = k * GOLDEN + seed;
            let stalk = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.008), yaw, 1.3 - 0.4 * r - w * 0.4, (0.09 + 0.05 * r) * grown * tall, 0.5 + w * 0.8, 6);
            self.stem(&stalk, 6, |_| 0.0014, STEM.colour());
            self.trefoil(stalk[6], yaw, (0.042 + 0.012 * r) * grown);
        }
        for i in 0..7 {
            let k = i as f32;
            let out = self.since(0.55 + k * 0.03, 0.12);
            if out < 0.02 {
                continue;
            }
            // Over the leaves, and down over the rim.
            let yaw = k * TAU / 7.0 + seed + 0.4;
            let line = curve(self.at(0.0, 0.0, 0.0) + round(yaw, 0.01), yaw, 1.05, 0.15 * out, 2.1, 8);
            self.stem(&line, 5, |_| 0.0012, STEM.colour());
            let (swollen, ripe) = (self.since(0.7 + k * 0.02, 0.18), self.since(0.84 + k * 0.012, 0.09));
            let end = line[8];
            if swollen < 0.1 {
                self.bloom(end, Vec3::Y, out, 0.012, 5, hex(0xf6f3ea), 0.004);
                continue;
            }
            let r = 0.005 + 0.0095 * swollen;
            let red = self.flower(hex(0xc4cf8a).lerp(hex(0xcf1f2c), ripe));
            self.fruit.lathe(end - Vec3::Y * r * 2.5, &[(0.0, 0.0), (r * 0.42, r * 0.28), (r * 0.82, r * 1.05), (r, r * 1.75), (r * 0.78, r * 2.3), (0.0, r * 2.45)], red, 16);
            let seeds = self.flower(hex(0xe8c65a));
            for m in 0..20 {
                let (a, y) = (m as f32 * GOLDEN, 0.4 + (m % 5) as f32 * 0.38);
                let wide = r * mix(0.55, 1.01, smooth(y / 1.7));
                self.fruit.ball(end + round(a, wide) - Vec3::Y * r * (2.5 - y), 0.0007, seeds, 5, 1.0);
            }
            for m in 0..6 {
                self.leaf(end, m as f32 * TAU / 6.0, 0.05, r * 0.95, r * 0.2, cuts::of(cuts::LANCE, 0.6, 0.2, 3), MID.colour(), MID.colour());
            }
        }
    }

    /// A stem that forks into others, for what grows as a bush. Gives where each ends.
    pub(super) fn bush(&mut self, long: f32, forks: usize, stout: f32, bark: Vec3) -> Vec<(Vec<Vec3>, f32)> {
        let (w, seed) = (self.s.wilt, self.s.seed as f32);
        let long = long * self.tall();
        let trunk = curve(self.at(0.0, 0.005, 0.0), seed, 1.55 - w * 0.1, long * 0.45 * self.since(0.04, 0.5) + 0.002, 0.06, 8);
        let age = self.s.age;
        self.stem(&trunk, 8, |t| stout * (1.0 - 0.4 * t) * (0.25 + 0.75 * age), bark);
        let mut out = Vec::new();
        for i in 0..forks {
            let k = i as f32 / forks as f32;
            let (grown, r) = (self.since(0.16 + k * 0.34, 0.5), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(along(&trunk, 0.5 + 0.5 * k), yaw, 0.75 + 0.55 * k - w * 0.4, long * (0.42 + 0.2 * r) * grown, 0.1 + w * 0.8, 7);
            self.stem(&line, 6, |t| stout * 0.6 * (1.0 - 0.55 * t) * grown, bark.lerp(STEM.colour(), 0.4));
            out.push((line, yaw));
        }
        out
    }

    pub(super) fn chili(&mut self) {
        let (w, thin) = (self.s.wilt, 1.0 - self.s.leggy * 0.3);
        for (i, (line, yaw)) in self.bush(0.44, 9, 0.0045, hex(0x7a944a)).into_iter().enumerate() {
            let k = i as f32;
            for j in 0..6 {
                let t = 0.25 + j as f32 * 0.15;
                let (grown, r) = (self.since(0.2 + k * 0.03 + t * 0.2, 0.3), self.dice.roll());
                if grown > 0.03 {
                    let long = (0.055 + 0.025 * r) * grown;
                    self.leaf(along(&line, t), yaw + if j % 2 == 0 { 1.1 } else { -1.1 }, 0.35, long, long * 0.27 * thin, cuts::of(cuts::LANCE, 0.8, 0.25, 7), MID.colour(), DEEP.colour());
                }
            }
            let out = self.since(0.6 + k * 0.015, 0.1);
            if out < 0.05 {
                continue;
            }
            for t in [0.6, 0.95] {
                let at = along(&line, t);
                let (swollen, ripe) = (self.since(0.7 + k * 0.012, 0.18), self.since(0.86 + k * 0.008, 0.07));
                if swollen < 0.1 {
                    self.bloom(at, Vec3::Y, out, 0.009, 5, hex(0xf6f3ea), 0.0025);
                    continue;
                }
                let red = self.flower(hex(0x4f8a2f).lerp(hex(0xc41a14), ripe));
                let pod = curve(at - Vec3::Y * 0.008, yaw + t, -1.25 - w * 0.2, 0.052 * swollen, -0.35, 6);
                self.fruit.tube(&pod, 10, None, |t| 0.0062 * swollen * (1.0 - t.powi(2)).max(0.03).sqrt(), |_| red);
                self.stem(&[at, at - Vec3::Y * 0.004, at - Vec3::Y * 0.01], 6, |t| 0.0014 + 0.0035 * t, MID.colour());
            }
        }
    }

    pub(super) fn daisy(&mut self) {
        let (w, seed, tall, thin) = (self.s.wilt, self.s.seed as f32, self.tall(), 1.0 - self.s.leggy * 0.3);
        for i in 0..22 {
            let k = i as f32;
            let (grown, r) = (self.since(0.03 + k * 0.02, 0.35), self.dice.roll());
            if grown > 0.02 {
                let yaw = k * GOLDEN + seed;
                self.leaf(self.at(0.0, 0.003, 0.0) + round(yaw, 0.01), yaw, 0.35 + 0.8 * (k / 22.0), (0.06 + 0.03 * r) * grown, 0.013 * grown * thin, cuts::of(cuts::PETAL, 0.7, 0.25, 7), MID.colour(), MID.colour());
            }
        }
        for i in 0..11 {
            let k = i as f32;
            let (up, r) = (self.since(0.42 + k * 0.022, 0.28), self.dice.roll());
            if up < 0.02 {
                continue;
            }
            let yaw = k * GOLDEN + seed + 1.0;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.012), yaw, 1.45 - 0.03 * k - w * 0.3, (0.17 + 0.09 * r) * up * tall, 0.22 + w, 8);
            self.stem(&line, 5, |_| 0.0014, FRESH.colour());
            let open = self.since(0.72 + k * 0.012, 0.15);
            let face = (line[8] - line[7]).normalize_or(Vec3::Y) + Vec3::Y * 0.6;
            self.bloom(line[8], face, open, 0.024 * (0.4 + 0.6 * up), 17, hex(0xf8f6ef), 0.0075 * (0.4 + 0.6 * up));
        }
    }

    pub(super) fn tulip(&mut self) {
        const COLOURS: [u32; 4] = [0xd8284a, 0xf0b428, 0xe87aa8, 0x7a3a9a];
        let (w, seed, tall, thin) = (self.s.wilt, self.s.seed as f32, self.tall(), 1.0 - self.s.leggy * 0.3);
        for i in 0..5 {
            let k = i as f32;
            let (turn, r) = (k * TAU / 5.0 + seed, self.dice.roll());
            let foot = self.at(0.0, 0.004, 0.0) + round(turn, 0.034);
            for j in 0..3 {
                let n = j as f32;
                let grown = self.since(0.02 + k * 0.02 + n * 0.07, 0.45);
                if grown > 0.02 {
                    self.leaf(foot, turn + n * 2.3, 1.38 - n * 0.12, (0.19 - n * 0.03) * grown * tall, 0.018 * grown.sqrt() * thin, cuts::of(cuts::LANCE, 0.55, 0.45, 10), hex(0x6f9f62), hex(0x7fae72));
                }
            }
            let up = self.since(0.34 + k * 0.03, 0.4);
            if up < 0.02 {
                continue;
            }
            let line = curve(foot, turn, 1.52 - w * 0.3, (0.27 + 0.06 * r) * up * tall, 0.08 + w * 1.1, 8);
            self.stem(&line, 7, |_| 0.0028, hex(0x86ae66));
            let (size, open, ripe) = (0.4 + 0.6 * self.since(0.55, 0.3), self.since(0.82 + k * 0.01, 0.14), self.since(0.62, 0.22));
            let colour = self.flower(hex(0x8fae62).lerp(hex(COLOURS[(i + self.s.seed as usize) % COLOURS.len()]), ripe));
            self.petals.stand = crate::shape::Stand::along(line[8], line[8] - line[7]);
            for m in 0..6 {
                let a = m as f32 * TAU / 6.0;
                let inner = (m % 2) as f32;
                // Out from the stem, up, and in again at the tip.
                self.petals.leaf(round(a, 0.002), a, 0.72 + inner * 0.08 - open * 0.12, 0.052 * size, 0.019 * size, cuts::of(cuts::OVAL, -1.15 + open * 0.4, 0.42, 9), |t, _| colour * (0.82 + 0.25 * t));
            }
            self.petals.stand = crate::shape::Stand::HERE;
        }
    }

    pub(super) fn rose(&mut self) {
        let (w, red) = (self.s.wilt, self.flower(hex(0xb3142e)));
        for (i, (line, yaw)) in self.bush(0.5, 9, 0.005, hex(0x5a6a38)).into_iter().enumerate() {
            let k = i as f32;
            for j in 0..5 {
                let t = 0.22 + j as f32 * 0.15;
                let (grown, r) = (self.since(0.2 + k * 0.03 + t * 0.2, 0.3), self.dice.roll());
                if grown < 0.03 {
                    continue;
                }
                let turn = yaw + if j % 2 == 0 { 1.0 } else { -1.0 };
                let stalk = curve(along(&line, t), turn, 0.5, 0.03 * grown, 0.4, 3);
                self.stem(&stalk, 5, |_| 0.0009, STEM.colour());
                self.trefoil(stalk[3], turn, (0.03 + 0.008 * r) * grown);
            }
            let bud = self.since(0.62 + k * 0.012, 0.14);
            if bud < 0.03 {
                continue;
            }
            let open = self.since(0.78 + k * 0.012, 0.12);
            let end = line[line.len() - 1];
            let up = (end - line[line.len() - 2]).normalize_or(Vec3::Y) + Vec3::Y * (0.8 - w);
            self.petals.stand = crate::shape::Stand::along(end, up);
            // Petal over petal, the inner ones upright.
            for m in 0..20 {
                let out = m as f32 / 20.0;
                let long = mix(0.012, 0.025, out) * (0.5 + 0.5 * bud);
                let a = m as f32 * GOLDEN;
                self.petals.leaf(round(a, 0.001 + 0.003 * out), a, mix(1.5, mix(1.3, 0.35, open), out), long, long * 0.52, cuts::of(cuts::OVAL, mix(-0.9, 0.35, out * open), 0.5, 5), |t, _| red * (0.62 + 0.3 * out + 0.25 * t));
            }
            self.petals.stand = crate::shape::Stand::HERE;
            for m in 0..5 {
                self.leaf(end, m as f32 * TAU / 5.0, 0.5 - open * 0.6, 0.014 * bud, 0.003, cuts::of(cuts::LANCE, 0.4, 0.2, 3), MID.colour(), MID.colour());
            }
        }
    }

    pub(super) fn fern(&mut self) {
        let (w, seed, tall, thin) = (self.s.wilt, self.s.seed as f32, self.tall(), 1.0 - self.s.leggy * 0.35);
        for i in 0..17 {
            let k = i as f32 / 17.0;
            let (grown, r) = (self.since(0.03 + k * 0.5, 0.4), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let long = (0.25 + 0.08 * r) * grown * tall;
            // Fronds unroll as they grow.
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.008), yaw, 1.05 + 0.38 * k - w * 0.4, long, 1.15 + (1.0 - grown) * 2.2 + w * 0.5, 12);
            self.stem(&line, 5, |t| 0.0017 * (1.0 - t * 0.7), STEM.colour());
            for j in 1..17 {
                let t = 0.12 + j as f32 * 0.052;
                let size = long * 0.21 * (3.0 * t.powf(0.7)).sin().max(0.08) * thin;
                for side in [-1.0, 1.0] {
                    self.leaf(along(&line, t), yaw + side * 1.3, 0.12 - t * 0.4, size, size * 0.17, cuts::of(cuts::LANCE, 0.35, 0.15, 3), MID.colour(), FRESH.colour());
                }
            }
        }
    }

    /// A tuft of long striped leaves.
    fn tuft(&mut self, foot: Vec3, leaves: usize, long: f32, wide: f32, began: f32) {
        let (w, seed) = (self.s.wilt, self.s.seed as f32);
        for i in 0..leaves {
            let k = i as f32 / leaves as f32;
            let (grown, r) = (self.since(began + k * 0.4, 0.4), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let (green, cream) = (self.tint(hex(0x4f8f38)), self.tint(hex(0xe6e8b8)));
            let yaw = i as f32 * GOLDEN + seed;
            let cut = cuts::of(cuts::BLADE, 1.9 - 0.7 * k + w * 0.7, 0.4, 13);
            self.leaves.leaf(foot + round(yaw, wide * 0.6), yaw, 0.95 + 0.5 * k - w * 0.5, long * (0.75 + 0.4 * r) * grown, wide, cut, |_, s| if s.abs() < 0.3 { cream } else { green });
        }
    }

    pub(super) fn spider_plant(&mut self) {
        let (tall, seed) = (self.tall(), self.s.seed as f32);
        self.tuft(self.at(0.0, 0.003, 0.0), 32, 0.27 * tall, 0.0075, 0.02);
        // Little ones on long stalks, out over the rim.
        for i in 0..3 {
            let out = self.since(0.7 + i as f32 * 0.05, 0.2);
            if out > 0.03 {
                let yaw = i as f32 * TAU / 3.0 + seed;
                let line = curve(self.at(0.0, 0.0, 0.0), yaw, 1.15, 0.27 * out, 1.9, 10);
                self.stem(&line, 5, |_| 0.0011, hex(0xc9cf7a));
                self.tuft(line[10], 9, 0.05 * out, 0.0028, 0.45);
            }
        }
    }

    pub(super) fn cactus(&mut self) {
        const RIBS: usize = 13;
        /// Points round it for each rib, and rows from its foot to its top.
        const EACH: usize = 6;
        const ROWS: usize = 18;
        let size = self.since(0.0, 1.0).max(self.s.age * 0.9) * (1.0 - self.s.wilt * 0.12);
        if self.s.age < 0.012 {
            return;
        }
        let (wide, high) = (0.008 + 0.05 * size, 0.012 + 0.135 * size * self.tall());
        let foot = self.at(0.0, 0.006, 0.0);
        let (green, pale) = (self.tint(hex(0x3f6f48)), self.tint(hex(0x7fa572)));
        let body = |t: f32| (1.0 - (t * 1.08 - 0.42).abs().powf(2.6) * 2.9).max(0.0).sqrt();
        let rib = |a: f32| (a * RIBS as f32).cos();
        let first = self.fruit.pos.len() as u32;
        let many = RIBS * EACH;
        for j in 0..=ROWS {
            let t = j as f32 / ROWS as f32;
            for i in 0..=many {
                let a = i as f32 / many as f32 * TAU;
                let out = wide * body(t) * (0.92 + 0.09 * rib(a));
                let slope = (body((t + 0.03).min(1.0)) - body((t - 0.03).max(0.0))) * wide / (0.06 * high);
                let side = (a * RIBS as f32).sin() * 0.9;
                let n = Vec3::new(a.cos() + a.sin() * -side, -slope, a.sin() + a.cos() * side);
                self.fruit.point(foot + round(a, out) + Vec3::Y * high * t, n, Vec2::new(a * wide, t * high), Vec3::new(-a.sin(), 0.0, a.cos()), green.lerp(pale, smooth(rib(a) * 0.5 + 0.5) * 0.7));
            }
        }
        let ring = many as u32 + 1;
        for j in 0..ROWS as u32 {
            for i in 0..many as u32 {
                let a = first + j * ring + i;
                self.fruit.quad(a, a + 1, a + ring + 1, a + ring);
            }
        }
        let spine = self.tint(hex(0xefe6c4));
        for i in 0..RIBS {
            let a = i as f32 / RIBS as f32 * TAU;
            for j in 1..9 {
                let t = j as f32 / 9.5;
                let at = foot + round(a, wide * body(t) * 1.0) + Vec3::Y * high * t;
                for m in 0..5 {
                    let turn = a + (m as f32 - 2.0) * 0.55;
                    self.stems.leaf(at, turn, (m % 3) as f32 * 0.6 - 0.35, 0.011 * size.sqrt(), 0.0005, cuts::of(cuts::THORN, 0.0, 0.0, 1), |_, _| spine);
                }
            }
        }
        let open = self.since(0.88, 0.12);
        for i in 0..4 {
            if open > 0.03 {
                let a = i as f32 * TAU / 4.0 + 0.5;
                let at = foot + round(a, wide * 0.3) + Vec3::Y * high * 0.985;
                self.bloom(at, Vec3::Y + round(a, 0.55), open, 0.03 * open, 13, hex(0xe0559a), 0.006 * open);
            }
        }
    }

    pub(super) fn lemon(&mut self) {
        let thin = 1.0 - self.s.leggy * 0.3;
        for (i, (line, yaw)) in self.bush(0.76, 13, 0.0085, hex(0x7a6248)).into_iter().enumerate() {
            let k = i as f32;
            for j in 0..11 {
                let t = 0.25 + j as f32 * 0.074;
                let (grown, r, up) = (self.since(0.18 + k * 0.025 + t * 0.15, 0.3), self.dice.roll(), self.dice.roll());
                if grown > 0.03 {
                    let long = (0.055 + 0.03 * r) * grown;
                    self.leaf(along(&line, t), yaw + j as f32 * GOLDEN, 0.7 - up * 0.8, long, long * 0.3 * thin, cuts::of(cuts::OVAL, 0.55, 0.25, 7), MID.colour(), DEEP.colour());
                }
            }
            let out = self.since(0.6 + k * 0.01, 0.1);
            if out < 0.05 {
                continue;
            }
            let at = along(&line, 0.8);
            let (swollen, ripe) = (self.since(0.7 + k * 0.01, 0.2), self.since(0.86 + k * 0.006, 0.08));
            if swollen < 0.1 {
                self.bloom(at, Vec3::Y, out, 0.013, 5, hex(0xf8f5ee), 0.003);
            } else if i % 5 != 4 {
                let r = 0.006 + 0.0165 * swollen;
                let yellow = self.flower(hex(0x6f9a34).lerp(hex(0xf0cc1e), ripe));
                self.stem(&[at, at - Vec3::Y * 0.006, at - Vec3::Y * 0.014], 5, |_| 0.0013, STEM.colour());
                self.fruit.lathe(at - Vec3::Y * (0.012 + r * 2.7), &[(0.0, 0.0), (r * 0.2, r * 0.1), (r * 0.34, r * 0.34), (r * 0.84, r * 0.85), (r, r * 1.45), (r * 0.8, r * 2.1), (r * 0.28, r * 2.55), (0.0, r * 2.7)], yellow, 20);
            }
        }
    }
}
