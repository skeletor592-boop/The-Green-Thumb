//! Twenty-seven plants more: the strange ones from far away, trees for the yard, greens that do as well in
//! water as in soil, and some for the beds.

use super::{Cut, DEEP, FRESH, GOLDEN, Grower, MID, STEM, along, curve, cuts};
use super::wild::{Leafy, round};
use crate::shape::{Stand, hex, mix, smooth};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// Leaves that stand on stalks of their own, out of the soil.
#[derive(Clone, Copy)]
pub(super) struct Stalked {
    pub(super) many: usize,
    /// How long the stalks are, and how steep the outermost of them.
    pub(super) up: f32,
    pub(super) steep: f32,
    pub(super) stalk: u32,
    pub(super) stout: f32,
    pub(super) long: f32,
    /// Half its width, as a part of its length.
    pub(super) wide: f32,
    /// How steep the leaf is on its stalk.
    pub(super) tilt: f32,
    pub(super) cut: Cut,
}

impl Grower<'_> {
    /// Leaves on stalks, coloured by where on the leaf one looks: along it, across it from -1 to 1, and by
    /// what is its own, 0 to 1.
    pub(super) fn stalked(&mut self, l: Stalked, paint: impl Fn(f32, f32, f32) -> Vec3) -> Vec<(Vec3, f32, f32)> {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        let thin = 1.0 - self.s.leggy * 0.3;
        let mut ends = Vec::new();
        for i in 0..l.many {
            let k = i as f32 / l.many as f32;
            let (grown, r) = (self.since(0.02 + k * 0.5, 0.4), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            // (The later ones stand up in the middle.)
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.012), yaw, mix(l.steep, 1.5, k) - w * 0.4, l.up * (0.75 + 0.35 * k) * grown * tall, 0.35 + w * 0.8, 7);
            self.stem(&line, 7, |t| l.stout * (1.1 - 0.5 * t) * (0.4 + 0.6 * grown), hex(l.stalk));
            let long = l.long * (0.82 + 0.3 * r) * grown * thin;
            let cut = Cut { droop: l.cut.droop + w * 1.2, fold: l.cut.fold + w * 0.4, ..l.cut };
            let (pale, turn) = (self.s.leggy * 0.45 + self.s.wilt * 0.3, yaw + (r - 0.5) * 0.5);
            let dead = self.s.dead;
            self.leaves.leaf(line[7], turn, l.tilt * (0.7 + 0.6 * k) - w * 0.7, long, long * l.wide, cut, |t, s| {
                let c = paint(t, s, r).lerp(hex(0xa9a63e), pale.min(1.0));
                if dead { c.lerp(hex(0x6b4e2c), 0.88) } else { c }
            });
            ends.push((line[7], turn, grown));
        }
        ends
    }

    /// Fruit under a place, longer than it is wide.
    fn long_fruit(&mut self, at: Vec3, r: f32, long: f32, colour: Vec3) {
        self.stem(&[at, at - Vec3::Y * r * 0.5, at - Vec3::Y * r], 5, |_| 0.0013, STEM.colour());
        self.fruit.lathe(at - Vec3::Y * (r * 0.8 + long), &[(0.0, 0.0), (r * 0.6, long * 0.05), (r * 0.95, long * 0.22), (r, long * 0.42), (r * 0.72, long * 0.72), (r * 0.42, long * 0.92), (0.0, long)], colour, 14);
    }

    // From far away.

    /// Leaves whose tips grow on into a thread with a jug at its end.
    pub(super) fn pitcher_plant(&mut self) {
        let cut = cuts::of(cuts::LANCE, 0.7, 0.25, 9);
        let seed = self.s.seed as f32;
        for (i, (foot, yaw, grown)) in self.stalked(Stalked { many: 13, up: 0.07, steep: 0.9, stalk: 0x8aa04a, stout: 0.0022, long: 0.15, wide: 0.19, tilt: 0.55, cut }, |t, _, _| hex(0x4f8a34).lerp(hex(0x86ab48), t)).into_iter().enumerate() {
            let jug = self.since(0.4 + i as f32 * 0.035, 0.3);
            if jug < 0.03 || i % 4 == 3 {
                continue;
            }
            let tip = foot + round(yaw, 0.12 * grown) + Vec3::Y * 0.01;
            let thread = curve(tip, yaw, -0.2, 0.085 * jug, 1.6, 8);
            self.stem(&thread, 5, |_| 0.0011, hex(0x9a8a44));
            let (r, high) = (0.0165 * jug, 0.062 * jug);
            let at = thread[8] - Vec3::Y * high * 0.35;
            let (green, red) = (self.flower(hex(0x93a945)), self.flower(hex(0xa8283a)));
            let speckled = green.lerp(red, 0.35 + 0.45 * (i as f32 * 1.7 + seed).sin().abs());
            self.fruit.lathe(at, &[(0.0, 0.0), (r * 0.55, high * 0.04), (r * 0.95, high * 0.25), (r, high * 0.42), (r * 0.8, high * 0.72), (r * 0.86, high)], speckled, 16);
            // Its rim, and the dark within.
            self.fruit.lathe(at, &[(r * 0.86, high), (r * 1.14, high * 1.02), (r * 1.1, high * 1.06), (r * 0.8, high * 1.01), (r * 0.5, high * 0.8), (0.0, high * 0.7)], red, 16);
            self.petals.leaf(at + Vec3::Y * high - round(yaw, r), yaw, 0.75, r * 2.6, r * 1.0, cuts::of(cuts::OVAL, 0.5, 0.2, 6), |t, _| speckled.lerp(red, t * 0.7));
        }
    }

    /// Each leaf ends in two halves with teeth, that shut on flies.
    pub(super) fn venus_flytrap(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..15 {
            let k = i as f32 / 15.0;
            let (grown, r) = (self.since(0.015 + k * 0.5, 0.35), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let (long, pitch) = ((0.055 + 0.035 * k) * grown * tall, mix(0.3, 1.25, k) - w * 0.5);
            let foot = self.at(0.0, 0.003, 0.0) + round(yaw, 0.007);
            self.leaf(foot, yaw, pitch, long, long * 0.16, cuts::of(cuts::BLADE, 0.12, 0.35, 7), hex(0x9cc458), hex(0x78ad44));
            let end = foot + (round(yaw, 1.0) * (pitch - 0.06 - w * 0.6).cos() + Vec3::Y * (pitch - 0.06 - w * 0.6).sin()) * long * 0.97;
            let size = (0.017 + 0.007 * r) * smooth(grown * 1.4 - 0.3);
            if size < 0.002 {
                continue;
            }
            // Some are open wide, and some nearly shut.
            let gape = 0.55 + 0.45 * self.dice.roll() * (1.0 - w);
            let (rim, throat) = (self.tint(hex(0x8fbf4a)), self.flower(hex(0xc8304a)));
            for side in [-1.0_f32, 1.0] {
                let turn = yaw + side * 1.35;
                let up = mix(1.45, 0.45, gape);
                self.leaves.leaf(end, turn, up, size, size * 0.92, cuts::of(cuts::HEART, -0.5, 0.0, 5), |t, s| if s.abs() > 0.8 || t > 0.85 { rim } else { throat });
                let hinge = round(yaw, 1.0);
                let out = round(turn, 1.0) * up.cos() + Vec3::Y * up.sin();
                for tooth in 0..7 {
                    let a = (tooth as f32 - 3.0) / 3.0;
                    let at = end + hinge * a * size * 0.8 + out * size * (1.0 - a * a * 0.45);
                    self.stems.leaf(at, turn, up + 0.5, size * 0.5, size * 0.035, cuts::of(cuts::THORN, -0.5, 0.0, 2), |_, _| rim);
                }
            }
        }
    }

    /// Two black wings over a face with whiskers.
    pub(super) fn bat_flower(&mut self) {
        let cut = Cut { wave: 0.05, ..cuts::of(cuts::OVAL, 0.75, 0.22, 11) };
        self.stalked(Stalked { many: 11, up: 0.15, steep: 0.95, stalk: 0x5a6a34, stout: 0.0026, long: 0.2, wide: 0.25, tilt: 0.3, cut }, |t, s, _| hex(0x24552a).lerp(hex(0x4c8a3c), t * 0.6 + if s.abs() < 0.1 { 0.4 } else { 0.0 }));
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..3 {
            let k = i as f32;
            let (up, open) = (self.since(0.5 + k * 0.07, 0.25), self.since(0.72 + k * 0.06, 0.16));
            if up < 0.03 {
                continue;
            }
            let yaw = k * 2.2 + seed;
            let line = curve(self.at(0.0, 0.003, 0.0), yaw, 1.38 - w * 0.5, 0.36 * up * tall, 0.25 + w, 8);
            self.stem(&line, 7, |_| 0.0027, hex(0x4a3a34));
            if open < 0.03 {
                continue;
            }
            let (top, dark, purple) = (line[8], self.flower(hex(0x1c1018)), self.flower(hex(0x4a2440)));
            for side in [-1.0, 1.0] {
                self.petals.leaf(top, yaw + side * 1.15, 0.9, 0.075 * open, 0.036 * open, Cut { wave: 0.08, ..cuts::of(cuts::HEART, 0.7 + w, 0.25, 8) }, |t, _| purple.lerp(dark, smooth(t * 1.6)));
                self.petals.leaf(top, yaw + side * 0.55, -0.3, 0.045 * open, 0.014 * open, cuts::of(cuts::LANCE, 0.5, 0.2, 6), |_, _| dark);
            }
            for m in 0..9 {
                let a = m as f32 * TAU / 9.0;
                let at = top + round(a, 0.011) - Vec3::Y * 0.004;
                self.petals.ball(at, 0.0052 * open, purple, 8, 1.25);
            }
            // Whiskers, down past the rim.
            for m in 0..14 {
                let a = yaw + (m as f32 / 13.0 - 0.5) * 4.2;
                let whisker = curve(top, a, 0.25, (0.14 + 0.06 * self.dice.roll()) * open, 1.9, 9);
                let c = self.flower(hex(0x6a4a60));
                self.stems.tube(&whisker, 4, None, |t| 0.0007 * (1.1 - t), |_| c);
            }
        }
    }

    pub(super) fn anthurium(&mut self) {
        let cut = Cut { sweep: -0.14, ..cuts::of(cuts::HEART, 0.6, 0.12, 11) };
        self.stalked(Stalked { many: 13, up: 0.17, steep: 0.95, stalk: 0x6a8a3c, stout: 0.0019, long: 0.115, wide: 0.37, tilt: -0.25, cut }, |t, s, _| hex(0x2c6a30).lerp(hex(0x5f9f3c), t * 0.4 + if s.abs() < 0.1 { 0.5 } else { 0.0 }));
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..6 {
            let k = i as f32;
            let (up, open) = (self.since(0.48 + k * 0.05, 0.25), self.since(0.66 + k * 0.045, 0.14));
            if up < 0.03 {
                continue;
            }
            let yaw = k * GOLDEN + seed + 0.7;
            let line = curve(self.at(0.0, 0.003, 0.0), yaw, 1.3 - w * 0.5, (0.25 + 0.04 * self.dice.roll()) * up * tall, 0.3 + w, 7);
            self.stem(&line, 6, |_| 0.0018, hex(0x7a9a48));
            if open < 0.03 {
                continue;
            }
            let (red, deep, gold) = (self.flower(hex(0xd81e2c)), self.flower(hex(0x9a1020)), self.flower(hex(0xf2dc8a)));
            let long = 0.068 * open;
            self.fruit.leaf(line[7], yaw, 0.15 - w * 0.6, long, long * 0.46, Cut { sweep: -0.16, ..cuts::of(cuts::HEART, 0.5 + w, 0.16, 11) }, |t, s| red.lerp(deep, if s.abs() < 0.08 { 0.6 } else { t * 0.25 }));
            let spadix = curve(line[7] + Vec3::Y * 0.002, yaw, 0.95, 0.042 * open, 0.25, 5);
            self.petals.tube(&spadix, 8, None, |t| 0.0034 * (1.05 - t * 0.5) * open, |t| gold.lerp(hex(0xd8a83a), t));
            self.petals.ball(spadix[5], 0.0018 * open, gold, 8, 1.0);
        }
    }

    /// Flowers like moths in a row along a bent stem.
    pub(super) fn moth_orchid(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..6 {
            let grown = self.since(0.02 + i as f32 * 0.09, 0.4);
            if grown > 0.02 {
                let yaw = seed + (i % 2) as f32 * PI + (i as f32 * 0.9).sin() * 0.35;
                let long = (0.12 + 0.03 * self.dice.roll()) * grown;
                self.leaf(self.at(0.0, 0.002, 0.0) + round(yaw, 0.006), yaw, 0.85 - i as f32 * 0.03, long, 0.026 * grown.sqrt(), cuts::of(cuts::BLADE, 0.9, 0.3, 10), hex(0x2f6a34), hex(0x4f8f40));
            }
        }
        const COLOURS: [(u32, u32); 3] = [(0xf6f0f4, 0xd83a78), (0xe088c0, 0x9a1e5a), (0xf4e2a4, 0xc2483a)];
        let (pale, lip) = COLOURS[self.s.seed as usize % COLOURS.len()];
        for spray in 0..2 {
            let q = spray as f32;
            let up = self.since(0.42 + q * 0.08, 0.35);
            if up < 0.03 {
                continue;
            }
            let yaw = seed + 1.4 + q * 2.6;
            let line = curve(self.at(0.0, 0.003, 0.0), yaw, 1.5 - w * 0.3, 0.44 * up * tall, 1.35 + w * 0.6, 16);
            self.stem(&line, 6, |t| 0.0024 * (1.1 - t * 0.6), hex(0x5f6a38));
            for j in 0..8 {
                let t = 0.5 + j as f32 * 0.068;
                let open = self.since(0.66 + q * 0.04 + j as f32 * 0.025, 0.1);
                if open < 0.02 {
                    continue;
                }
                let side = if j % 2 == 0 { 1.0 } else { -1.0 };
                let out = round(yaw + side * 0.9, 1.0);
                let at = along(&line, t) + out * 0.014;
                self.stem(&[along(&line, t), along(&line, t).lerp(at, 0.5) + Vec3::Y * 0.002, at], 4, |_| 0.0008, hex(0x8a8a5a));
                let (petal, deep) = (self.flower(hex(pale)), self.flower(hex(lip)));
                let size = 0.023 * open * (1.05 - j as f32 * 0.05);
                // Seen from the front: three narrow ones, two wide ones, and the lip.
                self.petals.stand = Stand::along(at, out + Vec3::Y * 0.1);
                let first = Vec3::Y.cross(out).length();
                for m in 0..3 {
                    self.petals.leaf(Vec3::ZERO, m as f32 * TAU / 3.0 + first, 0.12, size, size * 0.3, cuts::of(cuts::OVAL, 0.2, 0.15, 5), |_, _| petal * 0.94);
                }
                for m in [0.5, 2.5] {
                    self.petals.leaf(Vec3::Y * 0.001, m * TAU / 3.0 + first, 0.2, size * 1.05, size * 0.56, cuts::of(cuts::HEART, 0.25, 0.1, 6), |t, _| petal.lerp(deep, (0.25 - t).max(0.0) * 1.6));
                }
                self.petals.leaf(Vec3::Y * 0.002, 1.5 * TAU / 3.0 + first, 0.7, size * 0.62, size * 0.2, cuts::of(cuts::PETAL, 0.5, 0.5, 4), |_, _| deep);
                self.petals.ball(Vec3::Y * 0.004 * open, size * 0.1, self.flower(hex(0xf0c838)), 8, 0.9);
                self.petals.stand = Stand::HERE;
            }
        }
    }

    /// Flowers like the head of a crane.
    pub(super) fn bird_of_paradise(&mut self) {
        let cut = cuts::of(cuts::OVAL, 0.4, 0.3, 12);
        self.stalked(Stalked { many: 12, up: 0.4, steep: 1.15, stalk: 0x6f8f4a, stout: 0.0036, long: 0.27, wide: 0.22, tilt: 0.95, cut }, |t, s, _| hex(0x3a7440).lerp(hex(0x74a468), if s.abs() < 0.09 { 0.8 } else { t * 0.25 }));
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..4 {
            let k = i as f32;
            let (up, open) = (self.since(0.48 + k * 0.05, 0.3), self.since(0.74 + k * 0.045, 0.12));
            if up < 0.03 {
                continue;
            }
            let yaw = k * 1.75 + seed + 0.5;
            let line = curve(self.at(0.0, 0.003, 0.0), yaw, 1.36 - w * 0.4, (0.5 + 0.05 * self.dice.roll()) * up * tall, 0.15 + w, 9);
            self.stem(&line, 8, |_| 0.0038, hex(0x6f9450));
            let (top, beak) = (line[9], 0.1 * up);
            self.fruit.leaf(top - round(yaw, 0.012), yaw, 0.12 - w * 0.5, beak, 0.0095 * up, cuts::of(cuts::LANCE, -0.1, 1.2, 8), |t, s| hex(0x4f7a58).lerp(hex(0xb04a5a), (t * 0.8 + s.abs() * 0.5).min(1.0)));
            if open > 0.03 {
                let (orange, blue) = (self.flower(hex(0xf28a16)), self.flower(hex(0x2a44c0)));
                for m in 0..5 {
                    let n = m as f32;
                    self.petals.leaf(top + round(yaw, 0.012 + n * 0.005), yaw + (n - 2.0) * 0.3, 1.5 - n * 0.13 - w * 0.5, 0.082 * open, 0.0125 * open, cuts::of(cuts::LANCE, -0.1, 0.4, 7), |t, _| orange * (0.85 + 0.2 * t));
                }
                for side in [-0.12, 0.12] {
                    self.petals.leaf(top + round(yaw, 0.02), yaw + side, 0.55, 0.07 * open, 0.0055 * open, cuts::of(cuts::LANCE, 0.1, 0.5, 6), |_, _| blue);
                }
            }
        }
    }

    pub(super) fn passion_flower(&mut self) {
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        let thin = 1.0 - self.s.leggy * 0.3;
        let line = self.climber(0.72, 3.6, 0.0027, hex(0x6f8a46));
        for i in 0..26 {
            let t = (i as f32 + 0.7) / 26.0;
            let grown = self.since(0.06 + t * 0.6, 0.25);
            if grown < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let stalk = curve(along(&line, t), yaw, 0.55 - w * 0.5, 0.045 * grown, 0.6 + w * 0.5, 4);
            self.stem(&stalk, 5, |_| 0.0011, STEM.colour());
            let long = 0.064 * grown;
            for (lobe, part) in [(0.0, 1.0), (0.85, 0.85), (-0.85, 0.85)] {
                self.leaf(stalk[4], yaw + lobe, -0.15, long * part, long * 0.2 * thin, cuts::of(cuts::LANCE, 0.5, 0.2, 6), MID.colour(), DEEP.colour());
            }
            let (open, ripe) = (self.since(0.66 + t * 0.1, 0.12), self.since(0.82 + t * 0.08, 0.1));
            if i % 3 == 0 && open > 0.04 {
                let out = round(yaw + 1.8, 1.0);
                let at = along(&line, t) + out * 0.035;
                self.stem(&[along(&line, t), along(&line, t).lerp(at, 0.6) + Vec3::Y * 0.004, at], 5, |_| 0.0011, STEM.colour());
                let (white, blue, plum) = (self.flower(hex(0xf0eef6)), self.flower(hex(0x5a4ac8)), self.flower(hex(0x4a1a50)));
                let size = 0.03 * open;
                self.petals.stand = Stand::along(at, out + Vec3::Y * 0.35);
                for m in 0..10 {
                    self.petals.leaf(Vec3::ZERO, m as f32 * TAU / 10.0, 0.12 + (m % 2) as f32 * 0.1, size, size * 0.24, cuts::of(cuts::OVAL, 0.2, 0.2, 5), |_, _| white);
                }
                // A crown of threads, white within and blue without.
                for m in 0..44 {
                    self.petals.leaf(Vec3::Y * 0.0015, m as f32 * TAU / 44.0, 0.28, size * 0.82, 0.0006, cuts::of(cuts::BLADE, 0.25, 0.0, 3), |t, _| if t < 0.28 { plum } else if t < 0.5 { white } else { blue });
                }
                self.petals.lathe(Vec3::ZERO, &[(0.0022, 0.0), (0.0015, 0.008 * open), (0.0, 0.0085 * open)], self.flower(hex(0xb8c45a)), 8);
                for m in 0..5 {
                    self.petals.leaf(Vec3::Y * 0.007 * open, m as f32 * TAU / 5.0, 0.1, 0.0075 * open, 0.0018, cuts::of(cuts::OVAL, 0.6, 0.0, 3), |_, _| hex(0xe0d06a));
                }
                self.petals.stand = Stand::HERE;
            } else if i % 3 == 1 && ripe > 0.05 {
                let c = self.flower(hex(0x8aa84a).lerp(hex(0x5a2048), ripe));
                self.long_fruit(along(&line, t) + round(yaw + 2.2, 0.028), 0.0135 * ripe, 0.032 * ripe, c);
            }
        }
    }

    /// Fronds forked like antlers, from behind a shield.
    pub(super) fn staghorn_fern(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..7 {
            let grown = self.since(0.015 + i as f32 * 0.05, 0.4);
            if grown > 0.02 {
                let yaw = i as f32 * GOLDEN + seed;
                self.leaf(self.at(0.0, 0.0, 0.0) + round(yaw, 0.004), yaw, 0.7, 0.07 * grown, 0.045 * grown, Cut { wave: 0.06, ..cuts::of(cuts::HEART, 0.9, 0.1, 7) }, hex(0x8a7a48), hex(0x9ab060));
            }
        }
        for i in 0..13 {
            let k = i as f32 / 13.0;
            let (grown, r) = (self.since(0.05 + k * 0.5, 0.42), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed + 0.4;
            let (pitch, long) = (mix(0.85, 1.42, k) - w * 0.5, (0.16 + 0.05 * r) * grown * tall);
            let line = curve(self.at(0.0, 0.003, 0.0), yaw, pitch, long, 0.55 + w * 0.7, 6);
            let (from, to) = (self.tint(hex(0x6f9f5a)), self.tint(hex(0x8fb878)));
            self.fruit.tube(&line, 6, Some(0.22), |t| (0.004 + 0.0105 * t) * grown, |t| from.lerp(to, t));
            for (fork, part) in [(-0.5, 1.0), (0.45, 0.9)] {
                let tip = curve(line[6], yaw + fork, pitch - 0.55 - w * 0.5, 0.075 * part * grown, 0.5, 5);
                self.fruit.tube(&tip, 6, Some(0.2), |t| 0.0105 * (1.0 - t * 0.35) * grown, |_| to);
                for end in [-0.55, 0.05, 0.6] {
                    self.leaf(tip[5], yaw + fork + end, pitch - 1.05, 0.05 * grown * (1.0 - end.abs() * 0.25), 0.0078 * grown, cuts::of(cuts::BLADE, 0.6, 0.3, 5), hex(0x8fb878), hex(0xa4c48a));
                }
            }
        }
    }

    /// Three-edged stems over a post, with fruit like flames.
    pub(super) fn dragon_fruit(&mut self) {
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        let post = self.since(0.18, 0.12);
        if post > 0.01 {
            self.stems.tube(&[self.at(0.0, 0.03, 0.0), self.at(0.0, -0.4 * post, 0.0)], 10, None, |_| 0.0075, |_| hex(0x9a7a4e));
        }
        for i in 0..9 {
            let k = i as f32 / 9.0;
            let (grown, r) = (self.since(0.012 + k * 0.4, 0.52), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let foot = self.at(0.0, 0.004, 0.0) + round(yaw, 0.016);
            let line = curve(foot, yaw, 1.53 - w * 0.2, (0.5 + 0.16 * r) * grown * self.tall(), 2.0 + w * 0.4, 18);
            let (green, edge) = (self.tint(hex(0x4f8a44)), self.tint(hex(0x8ab05a)));
            self.fruit.tube(&line, 3, None, |t| 0.0125 * (0.5 + 0.5 * grown) * (1.15 - t * 0.45), |t| green.lerp(edge, t * 0.5));
            for j in 1..17 {
                for m in 0..3 {
                    self.stems.leaf(line[j] + round(yaw + m as f32 * 2.1 + 0.5, 0.0105), yaw + m as f32 * 2.1, 0.3, 0.0045 * grown, 0.0006, cuts::of(cuts::THORN, 0.0, 0.0, 1), |_, _| hex(0xe8dcb0));
                }
            }
            let (out, ripe) = (self.since(0.66 + k * 0.1, 0.15), self.since(0.84 + k * 0.05, 0.1));
            if out > 0.05 && i % 2 == 0 {
                let at = line[17] - Vec3::Y * 0.02;
                let (pink, tip) = (self.flower(hex(0x8ab05a).lerp(hex(0xe02a74), ripe)), self.flower(hex(0xa8c85a)));
                let size = 0.023 * out;
                self.fruit.ball(at, size, pink, 16, 1.25);
                for m in 0..16 {
                    let y = 0.75 - m as f32 * 0.1;
                    let a = m as f32 * GOLDEN;
                    let side = round(a, (1.0 - y * y).max(0.0).sqrt() * size) + Vec3::Y * y * size * 1.2;
                    self.petals.leaf(at + side * 0.94, a, -0.7, size * 0.75, size * 0.2, cuts::of(cuts::THORN, -0.5, 0.2, 4), |t, _| pink.lerp(tip, t));
                }
            }
        }
    }

    /// Two halves of a pebble, with a slit that a flower comes out of.
    pub(super) fn living_stones(&mut self) {
        const COLOURS: [(u32, u32); 4] = [(0xa08a70, 0x6a5440), (0x8f9a82, 0x56664e), (0xb89a86, 0x8a5a4c), (0x9a948e, 0x5c5854)];
        let seed = self.s.seed as f32;
        for i in 0..9 {
            let grown = self.since(0.01 + i as f32 * 0.045, 0.6).sqrt();
            let r = self.dice.roll();
            if grown < 0.05 {
                continue;
            }
            let out = if i == 0 { 0.0 } else { 0.044 + 0.012 * (i % 2) as f32 };
            let at = self.at(0.0, 0.004, 0.0) + round(i as f32 * TAU / 8.0 + seed, out);
            let (size, turn) = ((0.0165 + 0.004 * r) * grown, r * PI);
            let (body, marks) = COLOURS[(i + self.s.seed as usize) % COLOURS.len()];
            let (body, marks) = (self.tint(hex(body)), self.tint(hex(marks)));
            for half in [-1.0_f32, 1.0] {
                let middle = at + round(turn, half * size * 0.62) + Vec3::Y * size * 0.5;
                self.fruit.ball(middle, size * 0.78, body, 14, 1.2);
                for m in 0..7 {
                    let a = m as f32 * GOLDEN;
                    let spot = round(a, size * 0.14 * (m as f32).sqrt());
                    self.fruit.ball(middle + spot + Vec3::Y * size * 0.9, size * 0.11, marks, 6, 0.35);
                }
            }
            let open = self.since(0.78 + i as f32 * 0.02, 0.1);
            if open > 0.05 && i % 2 == 0 {
                let (white, yellow) = (self.flower(hex(0xfaf6e8)), self.flower(hex(0xf0c83a)));
                let top = at + Vec3::Y * size * 1.5;
                for m in 0..26 {
                    self.petals.leaf(top, m as f32 * TAU / 26.0, mix(1.4, 0.35, open), 0.018 * open, 0.0013, cuts::of(cuts::PETAL, 0.3, 0.1, 3), |_, _| white);
                }
                self.petals.ball(top + Vec3::Y * 0.001, 0.0042 * open, yellow, 9, 0.6);
            }
        }
    }

    /// Leaves with feathers painted on them.
    pub(super) fn calathea(&mut self) {
        let cut = Cut { wave: 0.06, ..cuts::of(cuts::OVAL, 0.55, 0.15, 24) };
        self.stalked(Stalked { many: 22, up: 0.17, steep: 0.9, stalk: 0x7a4a5a, stout: 0.0016, long: 0.15, wide: 0.27, tilt: 0.55, cut }, |t, s, _| {
            let (dark, light) = (hex(0x1f4f2e), hex(0xb9d89a));
            // Stripes that run out and forward from the middle.
            let stripe = ((t - s.abs() * 0.12) * 52.0).sin();
            if s.abs() < 0.08 { light } else { dark.lerp(light, smooth(stripe * 1.5 + 0.1) * (1.0 - smooth((s.abs() - 0.75) * 4.0)) * 0.9) }
        });
    }

    /// Arrowheads with white veins.
    pub(super) fn alocasia(&mut self) {
        let cut = Cut { sweep: -0.22, ..cuts::of(cuts::HEART, 0.45, 0.1, 26) };
        self.stalked(Stalked { many: 11, up: 0.27, steep: 1.1, stalk: 0x6f7a52, stout: 0.0026, long: 0.19, wide: 0.28, tilt: -0.55, cut }, |t, s, _| {
            let (dark, vein) = (hex(0x1d3f2e), hex(0xdfe8cc));
            let rib = ((t + s.abs() * 0.22) * 34.0).sin();
            if s.abs() < 0.06 || s.abs() > 0.96 { vein } else { dark.lerp(vein, smooth((rib - 0.8) * 6.0) * 0.85) }
        });
    }

    /// A funnel of straps with a red star in it.
    pub(super) fn bromeliad(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..26 {
            let k = i as f32 / 26.0;
            let (grown, r) = (self.since(0.015 + k * 0.5, 0.42), self.dice.roll());
            if grown > 0.02 {
                let yaw = i as f32 * GOLDEN + seed;
                self.leaf(self.at(0.0, 0.003, 0.0) + round(yaw, 0.01), yaw, mix(0.65, 1.3, k), (0.2 + 0.04 * r) * grown * (1.0 - k * 0.25), 0.0135 * grown.sqrt(), cuts::of(cuts::BLADE, 1.05, 0.5, 12), hex(0x3f7f3c), hex(0x6fa84a));
            }
        }
        let up = self.since(0.55, 0.3);
        if up < 0.03 {
            return;
        }
        let line = curve(self.at(0.0, 0.0, 0.0), seed, 1.52 - w * 0.2, 0.25 * up * tall, 0.05 + w * 0.4, 7);
        self.stem(&line, 8, |_| 0.004, hex(0x8a4a3a));
        let (red, deep, gold) = (self.flower(hex(0xe4283a)), self.flower(hex(0xa8142c)), self.flower(hex(0xf6d848)));
        let open = self.since(0.68, 0.24);
        for m in 0..26 {
            let k = m as f32 / 26.0;
            let at = along(&line, 0.52 + 0.48 * k);
            self.petals.leaf(at, m as f32 * GOLDEN + seed, mix(1.35, mix(0.35, 1.1, k), open) - w * 0.3, (0.078 - 0.03 * k) * open, 0.0115 * open, cuts::of(cuts::LANCE, 0.35, 0.45, 8), |t, _| deep.lerp(red, t * 1.5));
        }
        for m in 0..6 {
            self.petals.ball(line[7] + round(m as f32 * TAU / 6.0, 0.0055) + Vec3::Y * 0.006, 0.0032 * open, gold, 8, 1.7);
        }
    }

    /// Heads as large as a hand, pink about a silver dome.
    pub(super) fn king_protea(&mut self) {
        let look = Leafy { many: 11, from: 0.1, long: 0.062, wide: 0.33, outline: cuts::OVAL, droop: 0.2, pieces: 6, young: 0x8aa860, old: 0x4f7a48 };
        for (i, (line, yaw)) in self.bush(0.4, 7, 0.007, hex(0x8a5a4a)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let open = self.since(0.62 + i as f32 * 0.03, 0.2);
            if open < 0.04 || i % 3 == 2 {
                continue;
            }
            let (pink, pale, silver) = (self.flower(hex(0xd8486e)), self.flower(hex(0xf4b8c4)), self.flower(hex(0xf2e6e2)));
            let way = line[7] - line[6];
            self.petals.stand = Stand::along(line[7], way.normalize_or(Vec3::Y) + Vec3::Y);
            self.petals.ball(Vec3::Y * 0.012 * open, 0.021 * open, silver, 16, 1.0);
            for ring in 0..3 {
                for m in 0..14 {
                    let a = (m as f32 + ring as f32 * 0.5) * TAU / 14.0;
                    self.petals.leaf(round(a, 0.012 * open), a, mix(1.4, 1.15 - ring as f32 * 0.32, open) - self.s.wilt * 0.4, (0.056 - ring as f32 * 0.006) * open, 0.0082 * open, cuts::of(cuts::LANCE, -0.2, 0.4, 6), |t, _| pale.lerp(pink, t));
                }
            }
            self.petals.stand = Stand::HERE;
        }
    }

    pub(super) fn coffee(&mut self) {
        let look = Leafy { many: 11, from: 0.15, long: 0.082, wide: 0.26, outline: cuts::OVAL, droop: 0.7, pieces: 8, young: 0x5f9a38, old: 0x225a2a };
        for (i, (line, yaw)) in self.bush(0.56, 11, 0.006, hex(0x7a6248)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let (swollen, ripe) = (self.since(0.64 + i as f32 * 0.012, 0.18), self.since(0.84 + i as f32 * 0.006, 0.1));
            if swollen < 0.05 {
                continue;
            }
            for t in [0.3, 0.5, 0.7, 0.9] {
                for m in 0..5 {
                    let late = self.dice.roll() * 0.3;
                    let red = self.flower(hex(0x86a83e).lerp(hex(0xc21e24), (ripe * 1.3 - late).clamp(0.0, 1.0)));
                    self.fruit.ball(along(&line, t) + round(m as f32 * TAU / 5.0 + yaw, 0.0078), 0.0055 * swollen, red, 8, 1.15);
                }
            }
        }
    }

    // Trees for the yard.

    pub(super) fn fig(&mut self) {
        const LOBES: [(f32, f32); 5] = [(0.0, 1.0), (0.7, 0.86), (-0.7, 0.86), (1.5, 0.58), (-1.5, 0.58)];
        let thin = 1.0 - self.s.leggy * 0.3;
        for (i, (line, yaw)) in self.bush(0.78, 12, 0.0095, hex(0x9a9082)).into_iter().enumerate() {
            for j in 0..6 {
                let t = 0.2 + j as f32 * 0.15;
                let (grown, r) = (self.since(0.14 + i as f32 * 0.022 + t * 0.2, 0.3), self.dice.roll());
                if grown < 0.03 {
                    continue;
                }
                let turn = yaw + j as f32 * GOLDEN;
                let stalk = curve(along(&line, t), turn, 0.5, 0.035 * grown, 0.5, 3);
                self.stem(&stalk, 5, |_| 0.0012, hex(0x8aa04e));
                let long = (0.07 + 0.02 * r) * grown;
                for (lobe, part) in LOBES {
                    self.leaf(stalk[3], turn + lobe, -0.1, long * part, long * 0.25 * thin, cuts::of(cuts::OVAL, 0.45, 0.15, 6), hex(0x6fa044), hex(0x2f6a34));
                }
            }
            let (swollen, ripe) = (self.since(0.66 + i as f32 * 0.01, 0.2), self.since(0.85 + i as f32 * 0.006, 0.09));
            if swollen > 0.05 {
                let c = self.flower(hex(0x8aa84e).lerp(hex(0x4a2848), ripe));
                for t in [0.5, 0.82] {
                    self.long_fruit(along(&line, t), 0.013 * swollen, 0.03 * swollen, c);
                }
            }
        }
    }

    /// White and pink all over before its leaves are out, and red fruit after.
    pub(super) fn cherry(&mut self) {
        let look = Leafy { many: 10, from: 0.25, long: 0.05, wide: 0.27, outline: cuts::TOOTHED, droop: 0.6, pieces: 7, young: 0x86b04a, old: 0x3f7f36 };
        for (i, (line, yaw)) in self.bush(0.82, 16, 0.009, hex(0x6a4038)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (open, over, ripe) = (self.since(0.52 + k * 0.006, 0.12), self.since(0.84 + k * 0.004, 0.08), self.since(0.9 + k * 0.004, 0.06));
            let left = open * (1.0 - over);
            for (m, t) in [0.3, 0.45, 0.6, 0.74, 0.87, 0.99].into_iter().enumerate() {
                let at = along(&line, t);
                if left > 0.05 {
                    for n in 0..3 {
                        let a = yaw + n as f32 * 2.1 + m as f32;
                        self.blossom(at + round(a, 0.009), round(a, 0.8) + Vec3::Y * 0.5, left, 0.015 * left, 5, 0xfbd3de, 0xe89ab0);
                    }
                }
                if ripe > 0.05 && m % 2 == 0 {
                    let red = self.flower(hex(0xd8a04a).lerp(hex(0xb01228), ripe));
                    for side in [-1.0, 1.0] {
                        let end = at + round(yaw + side * 1.4, 0.011) - Vec3::Y * 0.03;
                        self.stem(&[at, at.lerp(end, 0.55) + Vec3::Y * 0.004, end], 4, |_| 0.0006, STEM.colour());
                        self.fruit.ball(end - Vec3::Y * 0.006, 0.0078 * ripe, red, 11, 0.95);
                    }
                }
            }
        }
    }

    pub(super) fn avocado(&mut self) {
        let look = Leafy { many: 11, from: 0.2, long: 0.085, wide: 0.24, outline: cuts::OVAL, droop: 0.75, pieces: 7, young: 0x7fae48, old: 0x2a6434 };
        for (i, (line, yaw)) in self.bush(0.84, 13, 0.0095, hex(0x7a6a54)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let (swollen, ripe) = (self.since(0.64 + i as f32 * 0.01, 0.24), self.since(0.87 + i as f32 * 0.005, 0.08));
            if swollen > 0.05 && i % 4 != 3 {
                let c = self.flower(hex(0x6f9a3c).lerp(hex(0x2c3a26), ripe));
                self.long_fruit(along(&line, 0.75), 0.0165 * swollen, 0.045 * swollen, c);
            }
        }
    }

    pub(super) fn mango(&mut self) {
        let look = Leafy { many: 13, from: 0.25, long: 0.105, wide: 0.13, outline: cuts::LANCE, droop: 0.9, pieces: 7, young: 0xb0744a, old: 0x2c6a34 };
        for (i, (line, yaw)) in self.bush(0.82, 14, 0.01, hex(0x6a5a4a)).into_iter().enumerate() {
            self.dress(&line, yaw, i, Leafy { young: if i % 5 == 4 { look.young } else { 0x6fa044 }, ..look });
            let (swollen, ripe) = (self.since(0.66 + i as f32 * 0.01, 0.2), self.since(0.86 + i as f32 * 0.006, 0.08));
            if swollen > 0.05 && i % 3 != 2 {
                let at = along(&line, 0.85);
                let end = at - Vec3::Y * 0.045;
                self.stem(&[at, at.lerp(end, 0.5), end], 4, |_| 0.0011, STEM.colour());
                let c = self.flower(hex(0x86a844).lerp(if i % 2 == 0 { hex(0xe8862a) } else { hex(0xd84a34) }, ripe));
                self.fruit.ball(end - Vec3::Y * 0.02 * swollen, 0.0185 * swollen, c, 14, 1.25);
            }
        }
    }

    pub(super) fn magnolia(&mut self) {
        let look = Leafy { many: 8, from: 0.3, long: 0.078, wide: 0.27, outline: cuts::OVAL, droop: 0.45, pieces: 7, young: 0x7fa850, old: 0x2f6236 };
        for (i, (line, yaw)) in self.bush(0.8, 14, 0.0095, hex(0x8a8078)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let open = self.since(0.66 + i as f32 * 0.014, 0.15);
            if open < 0.04 || i % 5 == 4 {
                continue;
            }
            let (white, pink, gold) = (self.flower(hex(0xfbf3ee)), self.flower(hex(0xd878a4)), self.flower(hex(0xd8c060)));
            self.petals.stand = Stand::along(line[7], Vec3::Y * 1.5 + round(yaw, 0.6));
            for m in 0..9 {
                let (a, inner) = (m as f32 * TAU / 9.0 * 2.0, m >= 5);
                self.petals.leaf(round(a, 0.003), a, mix(1.5, if inner { 1.15 } else { 0.55 }, open), 0.045 * open, 0.0165 * open, cuts::of(cuts::PETAL, -0.45 + self.s.wilt, 0.5, 7), |t, _| pink.lerp(white, smooth(t * 1.7)));
            }
            self.petals.lathe(Vec3::ZERO, &[(0.004 * open, 0.0), (0.0045 * open, 0.008 * open), (0.0, 0.017 * open)], gold, 10);
            self.petals.stand = Stand::HERE;
        }
    }

    // Greens and vegetables.

    pub(super) fn kale(&mut self) {
        const LEAVES: usize = 24;
        let (seed, w, thin) = (self.s.seed as f32, self.s.wilt, 1.0 - self.s.leggy * 0.3);
        for i in 0..LEAVES {
            let k = i as f32 / LEAVES as f32;
            let (grown, r) = (self.since(0.02 + k * 0.5, 0.45), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let stalk = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.008), yaw, mix(0.8, 1.45, k) - w * 0.4, 0.07 * grown * self.tall(), 0.15, 4);
            self.stem(&stalk, 6, |_| 0.0026 * grown, hex(0xa8c48a));
            let long = (0.15 - 0.05 * k) * grown * (0.9 + r * 0.2);
            self.leaf(stalk[4], yaw, mix(0.75, 1.4, k), long, long * 0.27 * thin, Cut { wave: 0.5, ..cuts::of(cuts::TOOTHED, 0.65, 0.35, 18) }, hex(0x7f9f78), hex(0x3f6f54));
        }
    }

    /// Stalks in every colour.
    pub(super) fn chard(&mut self) {
        const STALKS: [u32; 4] = [0xd82a4a, 0xf0b828, 0xe87a2a, 0xf0ece0];
        let (seed, w, thin) = (self.s.seed as f32, self.s.wilt, 1.0 - self.s.leggy * 0.3);
        for i in 0..16 {
            let k = i as f32 / 16.0;
            let (grown, r) = (self.since(0.02 + k * 0.5, 0.42), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let (yaw, colour) = (i as f32 * GOLDEN + seed, hex(STALKS[i % STALKS.len()]));
            let stalk = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.01), yaw, mix(1.0, 1.5, k) - w * 0.4, (0.11 + 0.02 * r) * grown * self.tall(), 0.2 + w * 0.5, 6);
            self.stem(&stalk, 7, |t| 0.0036 * (1.1 - t * 0.4) * grown, colour);
            let (long, green, rib) = ((0.14 + 0.02 * r) * grown, self.tint(hex(0x2f6f34)), self.tint(colour));
            let cut = Cut { wave: 0.3, ..cuts::of(cuts::OVAL, 0.6 + w * 1.2, 0.3 + w * 0.4, 14) };
            self.leaves.leaf(stalk[6], yaw, mix(0.85, 1.35, k) - w * 0.7, long, long * 0.34 * thin, cut, |t, s| if s.abs() < 0.12 { rib } else { green * (0.9 + 0.3 * t) });
        }
    }

    pub(super) fn cilantro(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..22 {
            let k = i as f32 / 22.0;
            let (grown, r) = (self.since(0.03 + k * 0.45, 0.45), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.01), yaw, 1.0 + 0.5 * k - w * 0.4, (0.17 + 0.08 * r) * grown * tall, 0.3 + w * 0.8, 7);
            self.stem(&line, 6, |_| 0.0011, FRESH.colour());
            for (t, side) in [(0.6, -1.0), (0.6, 1.0), (0.82, -0.8), (0.82, 0.8), (1.0, 0.0)] {
                let sprig = curve(along(&line, t), yaw + side, 0.35, 0.022 * grown, 0.3, 3);
                self.stem(&sprig, 4, |_| 0.0007, FRESH.colour());
                for turn in [-0.9, 0.0, 0.9] {
                    let long = 0.021 * grown;
                    self.leaf(sprig[3], yaw + side + turn, 0.1, long, long * 0.36, cuts::of(cuts::TOOTHED, 0.3, 0.15, 7), hex(0x7fbf4a), hex(0x4f9a38));
                }
            }
        }
    }

    pub(super) fn eggplant(&mut self) {
        let look = Leafy { many: 7, from: 0.15, long: 0.095, wide: 0.33, outline: cuts::OVAL, droop: 0.7, pieces: 9, young: 0x8aa860, old: 0x4a7a48 };
        for (i, (line, yaw)) in self.bush(0.48, 9, 0.0058, hex(0x6a5a5e)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (open, swollen, ripe) = (self.since(0.56 + k * 0.012, 0.1), self.since(0.68 + k * 0.012, 0.2), self.since(0.84 + k * 0.008, 0.08));
            let at = along(&line, 0.72);
            if swollen < 0.08 {
                if open > 0.05 {
                    self.blossom(at, round(yaw, 0.6) + Vec3::Y * 0.3, open, 0.016, 5, 0x9a78c8, 0xf0c838);
                }
            } else if i % 3 != 2 {
                let c = self.flower(hex(0xa8b878).lerp(hex(0x35183e), ripe));
                self.long_fruit(at, 0.0165 * swollen, 0.062 * swollen, c);
            }
        }
    }

    pub(super) fn cucumber(&mut self) {
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        let thin = 1.0 - self.s.leggy * 0.3;
        let line = self.climber(0.7, 2.6, 0.0032, hex(0x8aa85a));
        for i in 0..20 {
            let t = (i as f32 + 0.7) / 20.0;
            let grown = self.since(0.05 + t * 0.58, 0.25);
            if grown < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let stalk = curve(along(&line, t), yaw, 0.6 - w * 0.5, 0.065 * grown, 0.6 + w * 0.5, 5);
            self.stem(&stalk, 5, |_| 0.0016, STEM.colour());
            let long = 0.078 * grown;
            for (lobe, part) in [(0.0, 1.0), (0.9, 0.75), (-0.9, 0.75)] {
                self.leaf(stalk[5], yaw + lobe, -0.25, long * part, long * 0.36 * part * thin, cuts::of(cuts::TOOTHED, 0.55, 0.15, 9), hex(0x7fae48), hex(0x3f7c38));
            }
            let (open, swollen) = (self.since(0.56 + t * 0.12, 0.1), self.since(0.7 + t * 0.12, 0.2));
            let at = along(&line, t) + round(yaw + 1.9, 0.022);
            if i % 3 == 1 && swollen > 0.06 {
                let (r, long) = (0.0098 * swollen, 0.085 * swollen);
                let fruit = curve(at, yaw + 1.9, -1.2, long, 0.3, 7);
                let (green, pale) = (self.flower(hex(0x2f6a2c)), self.flower(hex(0x8ab05a)));
                self.stem(&[along(&line, t), at], 5, |_| 0.0014, STEM.colour());
                self.fruit.tube(&fruit, 10, None, |t| r * (PI * (0.1 + 0.8 * t)).sin().powf(0.35), |t| green.lerp(pale, (t - 0.55).max(0.0)));
                self.fruit.ball(fruit[0], r * 0.68, green, 9, 0.8).ball(fruit[7], r * 0.68, green.lerp(pale, 0.45), 9, 0.8);
            } else if i % 3 == 2 && open > 0.05 {
                self.blossom(at, round(yaw + 1.9, 1.0) + Vec3::Y * 0.4, open, 0.017 * open, 5, 0xf4cc28, 0xe0a018);
            }
        }
    }

    // For the beds.

    pub(super) fn marigold(&mut self) {
        let look = Leafy { many: 12, from: 0.1, long: 0.042, wide: 0.17, outline: cuts::TOOTHED, droop: 0.4, pieces: 7, young: 0x5f9a3a, old: 0x336a2e };
        const COLOURS: [(u32, u32); 3] = [(0xf28a14, 0xc8480e), (0xf6c020, 0xe0860e), (0xe05a12, 0x8a1e0c)];
        for (i, (line, yaw)) in self.bush(0.27, 11, 0.0035, hex(0x7a9048)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let open = self.since(0.6 + i as f32 * 0.02, 0.18);
            if open < 0.03 {
                continue;
            }
            let (light, deep) = COLOURS[self.s.seed as usize % COLOURS.len()];
            let (light, deep) = (self.flower(hex(light)), self.flower(hex(deep)));
            // A ball of frills.
            self.petals.stand = Stand::along(line[7], Vec3::Y * 1.3 + round(yaw, 0.6));
            for ring in 0..4 {
                let n = ring as f32;
                for m in 0..13 {
                    let a = (m as f32 + n * 0.5) * TAU / 13.0;
                    self.petals.leaf(Vec3::Y * n * 0.0022, a, mix(1.3, 0.1 + n * 0.37, open) - self.s.wilt * 0.4, (0.022 - n * 0.0026) * open, 0.0062 * open, Cut { wave: 0.3, ..cuts::of(cuts::HEART, 0.3, 0.3, 4) }, |t, _| deep.lerp(light, smooth(t * 1.8)));
                }
            }
            self.petals.stand = Stand::HERE;
        }
    }

    pub(super) fn poppy(&mut self) {
        let (seed, w, tall, thin) = (self.s.seed as f32, self.s.wilt, self.tall(), 1.0 - self.s.leggy * 0.3);
        for i in 0..20 {
            let k = i as f32 / 20.0;
            let (grown, r) = (self.since(0.02 + k * 0.35, 0.4), self.dice.roll());
            if grown > 0.02 {
                let yaw = i as f32 * GOLDEN + seed;
                self.leaf(self.at(0.0, 0.003, 0.0) + round(yaw, 0.012), yaw, mix(0.55, 1.25, k), (0.1 + 0.03 * r) * grown, 0.013 * grown * thin, Cut { wave: 0.35, ..cuts::of(cuts::TOOTHED, 0.7, 0.3, 14) }, hex(0x7f9f74), hex(0x5a8a5a));
            }
        }
        for i in 0..9 {
            let k = i as f32;
            let (up, open) = (self.since(0.4 + k * 0.035, 0.3), self.since(0.7 + k * 0.025, 0.1));
            if up < 0.03 {
                continue;
            }
            let yaw = k * GOLDEN + seed + 1.0;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.014), yaw, 1.46 - w * 0.4, (0.28 + 0.1 * self.dice.roll()) * up * tall, 0.22 + w, 9);
            self.stem(&line, 5, |_| 0.0013, hex(0x8aa070));
            if open < 0.05 {
                self.stems.ball(line[9], 0.0065 * up, hex(0x7f9a62), 10, 1.35);
                continue;
            }
            let (red, dark) = (self.flower(hex(0xe02a1c)), self.flower(hex(0x1a1214)));
            self.petals.stand = Stand::along(line[9], Vec3::Y + round(yaw, 0.5));
            for m in 0..4 {
                let a = m as f32 * TAU / 4.0;
                self.petals.leaf(Vec3::Y * 0.001 * (m % 2) as f32, a, mix(1.45, 0.55, open) - w * 0.5, 0.036 * open, 0.028 * open, Cut { wave: 0.14, ..cuts::of(cuts::HEART, -0.25, 0.25, 7) }, |t, _| if t < 0.2 { dark } else { red * (0.85 + 0.2 * t) });
            }
            self.petals.ball(Vec3::Y * 0.005, 0.0045 * open, self.flower(hex(0x8a9a5a)), 9, 1.0);
            for m in 0..16 {
                let a = m as f32 * TAU / 16.0;
                self.petals.leaf(Vec3::Y * 0.002, a, 0.8, 0.011 * open, 0.0008, cuts::of(cuts::BLADE, 0.2, 0.0, 2), |_, _| dark);
            }
            self.petals.stand = Stand::HERE;
        }
    }
}
