//! Thirty-one more plants: trees, shrubs, herbs, climbers, grasses, succulents, and what grows from
//! bulbs. Most of a kind are drawn by the same few helpers with other leaves and flowers.

use super::{Cut, DEEP, FRESH, GOLDEN, Grower, MID, STEM, along, curve, cuts};
use crate::shape::{Stand, hex, mix, smooth};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The place round something: `a` radians about, so far out.
pub(super) fn round(a: f32, out: f32) -> Vec3 {
    Vec3::new(a.cos() * out, 0.0, a.sin() * out)
}

/// How the leaves along a branch look.
#[derive(Clone, Copy)]
pub(super) struct Leafy {
    /// How many to a branch, and how far along it they begin.
    pub(super) many: usize,
    pub(super) from: f32,
    pub(super) long: f32,
    /// Half its width, as a part of its length.
    pub(super) wide: f32,
    pub(super) outline: fn(f32) -> f32,
    pub(super) droop: f32,
    pub(super) pieces: usize,
    pub(super) young: u32,
    pub(super) old: u32,
}

/// How a tuft of grass grows.
#[derive(Clone, Copy)]
pub(super) struct Tufted {
    pub(super) many: usize,
    pub(super) long: f32,
    pub(super) wide: f32,
    /// How far from the middle the outermost stand.
    pub(super) out: f32,
    /// How steep the outermost are, and how far they bend over.
    pub(super) pitch: f32,
    pub(super) droop: f32,
    pub(super) foot: u32,
    pub(super) tip: u32,
}

impl Grower<'_> {
    fn thin(&self) -> f32 {
        1.0 - self.s.leggy * 0.3
    }

    /// Leaves all round a branch, the one numbered `k`.
    pub(super) fn dress(&mut self, line: &[Vec3], yaw: f32, k: usize, l: Leafy) {
        let thin = self.thin();
        for j in 0..l.many {
            let t = l.from + (1.0 - l.from) * (j as f32 + 0.5) / l.many as f32;
            let (grown, r, up) = (self.since(0.14 + k as f32 * 0.022 + t * 0.2, 0.3), self.dice.roll(), self.dice.roll());
            if grown > 0.03 {
                let long = l.long * (0.8 + 0.4 * r) * grown;
                self.leaf(along(line, t), yaw + j as f32 * GOLDEN, 0.75 - up * 0.8, long, long * l.wide * thin, cuts::of(l.outline, l.droop, 0.25, l.pieces), hex(l.young), hex(l.old));
            }
        }
    }

    /// An open flower of a few petals about a small middle, facing `up`.
    pub(super) fn blossom(&mut self, at: Vec3, up: Vec3, open: f32, long: f32, petals: usize, colour: u32, middle: u32) {
        let (colour, middle, w) = (self.flower(hex(colour)), self.flower(hex(middle)), self.s.wilt);
        self.petals.stand = Stand::along(at, up);
        for m in 0..petals {
            let a = m as f32 * TAU / petals as f32;
            self.petals.leaf(round(a, long * 0.08), a, mix(1.35, 0.3, open) - w * 0.5, long * (0.4 + 0.6 * open), long * 1.9 / petals as f32, cuts::of(cuts::PETAL, 0.3 + w * 0.5, 0.2, 4), |t, _| colour * (0.86 + 0.18 * t));
        }
        self.petals.ball(Vec3::Y * long * 0.06, long * 0.17, middle, 8, 0.7);
        self.petals.stand = Stand::HERE;
    }

    /// Fruit that hangs under a place on a short stalk.
    fn hanging(&mut self, at: Vec3, r: f32, colour: Vec3) {
        self.stem(&[at, at - Vec3::Y * r * 0.3, at - Vec3::Y * r * 0.7], 5, |_| 0.0011, STEM.colour());
        self.fruit.ball(at - Vec3::Y * r * 1.55, r, colour, 14, 0.94);
    }

    // Trees.

    pub(super) fn olive(&mut self) {
        let look = Leafy { many: 15, from: 0.2, long: 0.045, wide: 0.15, outline: cuts::LANCE, droop: 0.3, pieces: 4, young: 0xa3b592, old: 0x6f8763 };
        for (i, (line, yaw)) in self.bush(0.76, 15, 0.009, hex(0x8a8070)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let (swollen, ripe) = (self.since(0.66 + i as f32 * 0.008, 0.2), self.since(0.85 + i as f32 * 0.005, 0.08));
            if swollen > 0.05 {
                let dark = self.flower(hex(0x8ea24a).lerp(hex(0x3a2a3e), ripe));
                for t in [0.45, 0.65, 0.85] {
                    self.hanging(along(&line, t), 0.0068 * swollen, dark);
                }
            }
        }
    }

    pub(super) fn maple(&mut self) {
        const LOBES: [f32; 5] = [0.0, 0.62, -0.62, 1.25, -1.25];
        let thin = self.thin();
        for (i, (line, yaw)) in self.bush(0.78, 14, 0.008, hex(0x6a4a3c)).into_iter().enumerate() {
            for j in 0..7 {
                let t = 0.25 + j as f32 * 0.12;
                let (grown, r) = (self.since(0.14 + i as f32 * 0.02 + t * 0.2, 0.3), self.dice.roll());
                if grown < 0.03 {
                    continue;
                }
                // Each leaf is a hand of five fingers on a stalk.
                let turn = yaw + j as f32 * GOLDEN;
                let stalk = curve(along(&line, t), turn, 0.45, 0.025 * grown, 0.5, 3);
                self.stem(&stalk, 4, |_| 0.0008, hex(0x9a3a2a));
                let long = (0.04 + 0.014 * r) * grown;
                for lobe in LOBES {
                    self.leaf(stalk[3], turn + lobe, -0.12, long * (1.0 - lobe.abs() * 0.3), long * 0.17 * thin, cuts::of(cuts::LANCE, 0.45, 0.2, 5), hex(0xd2492a), hex(0x9a1f1f));
                }
            }
        }
    }

    pub(super) fn pine(&mut self) {
        let (seed, w, thin) = (self.s.seed as f32, self.s.wilt, self.thin());
        let high = 0.66 * self.tall() * self.since(0.03, 0.9) + 0.012 * self.since(0.012, 0.06) + 0.002;
        let age = self.s.age;
        let trunk = curve(self.at(0.0, 0.005, 0.0), seed, 1.55, high, 0.04 + w * 0.2, 10);
        self.stem(&trunk, 8, |t| 0.0095 * (1.05 - t) * (0.2 + 0.8 * age) + 0.0008, hex(0x6b4c36));
        for tier in 0..10 {
            let k = tier as f32 / 10.0;
            let grown = self.since(0.05 + k * 0.4, 0.45);
            if grown < 0.02 {
                continue;
            }
            // The lowest branches are the longest.
            let reach = (0.2 * (1.0 - k) + 0.035) * grown;
            for b in 0..7 {
                let yaw = b as f32 * TAU / 7.0 + tier as f32 * 0.7 + seed;
                let line = curve(along(&trunk, 0.14 + k * 0.84), yaw, 0.3 + k * 0.7 - w * 0.5, reach, -0.25 + w * 0.6, 5);
                self.stem(&line, 5, |t| 0.0026 * (1.05 - t) * grown, hex(0x6b4c36));
                for j in 0..10 {
                    let t = 0.12 + j as f32 * 0.094;
                    for side in [-1.0, 0.0, 1.0] {
                        let long = 0.03 * grown.sqrt() * (0.85 + self.dice.roll() * 0.3);
                        self.leaf(along(&line, t), yaw + side * 0.95, 0.75 - side.abs() * 0.35, long, 0.0021 * thin, cuts::of(cuts::LANCE, 0.1, 0.0, 2), hex(0x2f6040), hex(0x5a8c50));
                    }
                }
            }
        }
    }

    pub(super) fn apple(&mut self) {
        let look = Leafy { many: 10, from: 0.2, long: 0.058, wide: 0.31, outline: cuts::OVAL, droop: 0.55, pieces: 6, young: 0x6fa53a, old: 0x3f7a2e };
        for (i, (line, yaw)) in self.bush(0.8, 14, 0.009, hex(0x6f5640)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (out, swollen, ripe) = (self.since(0.58 + k * 0.008, 0.1), self.since(0.7 + k * 0.01, 0.2), self.since(0.86 + k * 0.006, 0.08));
            let at = along(&line, 0.78);
            if swollen < 0.1 {
                if out > 0.05 {
                    self.blossom(at, Vec3::Y, out, 0.014, 5, 0xf7dfe4, 0xe8c65a);
                }
            } else if i % 5 != 3 {
                let red = self.flower(hex(0x9ab84a).lerp(hex(0xc3202a), ripe));
                self.hanging(at, 0.007 + 0.016 * swollen, red);
            }
        }
    }

    pub(super) fn palm(&mut self) {
        let (seed, w, tall, thin) = (self.s.seed as f32, self.s.wilt, self.tall(), self.thin());
        let age = self.s.age;
        let trunk = curve(self.at(0.0, 0.006, 0.0), seed, 1.52, 0.2 * tall * self.since(0.1, 0.85) + 0.004, 0.05, 6);
        self.stem(&trunk, 9, |t| (0.0085 - 0.003 * t) * (0.2 + 0.8 * age), hex(0x7a9a5a));
        for i in 0..13 {
            let k = i as f32 / 13.0;
            let (grown, r) = (self.since(0.02 + k * 0.5, 0.42), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let long = (0.34 + 0.1 * r) * grown * tall;
            let line = curve(along(&trunk, 0.45 + 0.55 * k), yaw, 0.85 + 0.6 * k - w * 0.4, long, 1.25 + w * 0.6, 12);
            self.stem(&line, 5, |t| 0.0022 * (1.0 - t * 0.7), STEM.colour());
            for j in 0..14 {
                let t = 0.26 + j as f32 * 0.055;
                let size = 0.1 * grown * (PI * (0.18 + t * 0.78)).sin().max(0.15);
                for side in [-1.0, 1.0] {
                    self.leaf(along(&line, t), yaw + side * 0.95, 0.1 - t * 0.45, size, size * 0.09 * thin, cuts::of(cuts::LANCE, 0.55, 0.2, 5), MID.colour(), hex(0x3a7a30));
                }
            }
        }
    }

    // Shrubs.

    pub(super) fn hydrangea(&mut self) {
        // As the soil decides elsewhere, here chance does.
        const COLOURS: [u32; 3] = [0x6f8fe0, 0xe08ab8, 0xa98be0];
        let look = Leafy { many: 7, from: 0.15, long: 0.085, wide: 0.34, outline: cuts::TOOTHED, droop: 0.7, pieces: 9, young: 0x6fa53a, old: 0x3a7432 };
        let colour = COLOURS[self.s.seed as usize % COLOURS.len()];
        for (i, (line, yaw)) in self.bush(0.44, 9, 0.0055, hex(0x7a7048)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let open = self.since(0.62 + i as f32 * 0.02, 0.2);
            if open < 0.03 || i % 4 == 3 {
                continue;
            }
            // A ball of little flowers.
            let r = 0.042 * open;
            let middle = line[line.len() - 1] + Vec3::Y * r * 0.5;
            for m in 0..44 {
                let y = 1.0 - (m as f32 + 0.5) / 44.0 * 1.6;
                let out = round(m as f32 * GOLDEN, (1.0 - y * y).max(0.0).sqrt()) + Vec3::Y * y;
                self.blossom(middle + out * r * Vec3::new(1.0, 0.82, 1.0), out, open, 0.0125 * open, 4, colour, 0xf4f0dc);
            }
        }
    }

    pub(super) fn blueberry(&mut self) {
        let look = Leafy { many: 12, from: 0.15, long: 0.034, wide: 0.3, outline: cuts::OVAL, droop: 0.4, pieces: 5, young: 0x7fb048, old: 0x3f7c3a };
        for (i, (line, yaw)) in self.bush(0.48, 12, 0.005, hex(0x8a5a3a)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (swollen, ripe) = (self.since(0.64 + k * 0.012, 0.2), self.since(0.84 + k * 0.006, 0.1));
            if swollen < 0.05 {
                continue;
            }
            let blue = self.flower(hex(0xa4b46a).lerp(hex(0x3d4f94), ripe));
            for t in [0.55, 0.97] {
                let at = along(&line, t);
                for m in 0..6 {
                    let berry = at + round(m as f32 * GOLDEN, 0.0085) - Vec3::Y * (0.004 + m as f32 * 0.0042);
                    self.stem(&[at, at.lerp(berry, 0.5), berry], 4, |_| 0.0006, STEM.colour());
                    self.fruit.ball(berry, 0.0058 * swollen, blue, 9, 0.92);
                }
            }
        }
    }

    pub(super) fn boxwood(&mut self) {
        const LEAVES: usize = 1100;
        let (size, thin, w, seed) = (self.since(0.03, 0.95), self.thin(), self.s.wilt, self.s.seed as f32);
        if size < 0.01 {
            return;
        }
        let r = 0.125 * size + 0.004;
        let middle = self.at(0.0, -(0.05 * size + r * 0.86), 0.0);
        let foot = self.at(0.0, 0.004, 0.0);
        self.stem(&[foot, foot.lerp(middle, 0.5), middle], 8, |_| 0.001 + 0.007 * size, hex(0x8a7650));
        let many = (LEAVES as f32 * (0.06 + 0.94 * size)) as usize;
        for i in 0..many {
            let y = 1.0 - (i as f32 + 0.5) / many as f32 * 2.0;
            let yaw = i as f32 * GOLDEN + seed;
            let out = round(yaw, (1.0 - y * y).max(0.0).sqrt()) + Vec3::Y * y * 0.96;
            let deep = 0.84 + 0.16 * self.dice.roll();
            let long = 0.02 * (0.45 + 0.55 * size);
            // Clipped to a ball: what is new is paler.
            let green = hex(0x2f6a2c).lerp(hex(0x7aa844), smooth((deep - 0.88) * 8.0));
            // Two of three lie along the ball: one that only points at the eye is not seen.
            let aside = [0.0, 1.35, -1.35][i % 3];
            let turn = yaw + aside + self.dice.roll() - 0.5;
            let up = if aside == 0.0 { y * 1.1 + 0.25 } else { self.dice.roll() * 1.8 - 0.7 };
            self.leaf(middle + out * r * deep, turn, up - w * 0.4, long, long * 0.42 * thin, cuts::of(cuts::OVAL, 0.2, 0.25, 3), green * 0.8, green);
        }
    }

    pub(super) fn azalea(&mut self) {
        let look = Leafy { many: 12, from: 0.2, long: 0.034, wide: 0.28, outline: cuts::OVAL, droop: 0.35, pieces: 5, young: 0x6a9c3c, old: 0x356a30 };
        for (i, (line, yaw)) in self.bush(0.38, 15, 0.006, hex(0x6f5640)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let open = self.since(0.68 + i as f32 * 0.012, 0.16);
            if open > 0.03 {
                for (t, turn) in [(0.6, 0.6), (0.8, -0.9), (0.99, 0.0), (0.92, 2.0)] {
                    self.blossom(along(&line, t), Vec3::Y * 0.7 + round(yaw + turn, 0.8), open, 0.025 * open, 5, 0xe0488a, 0xf6c8d8);
                }
            }
        }
    }

    // Herbs.

    pub(super) fn rosemary(&mut self) {
        let (seed, w, tall, thin) = (self.s.seed as f32, self.s.wilt, self.tall(), self.thin());
        for i in 0..15 {
            let k = i as f32 / 15.0;
            let (grown, r) = (self.since(0.03 + k * 0.4, 0.55), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.02 * k.sqrt()), yaw, 1.5 - 0.5 * k - w * 0.4, (0.25 + 0.09 * r) * grown * tall, 0.1 + w * 0.7, 8);
            self.stem(&line, 6, |t| 0.0024 * (1.1 - t) * (0.4 + 0.6 * grown), hex(0x8a7352));
            for j in 0..26 {
                let t = 0.12 + j as f32 * 0.034;
                for half in [0.0, PI] {
                    let long = 0.026 * grown * (1.15 - t * 0.5);
                    self.leaf(along(&line, t), yaw + j as f32 * 1.9 + half, 0.65, long, 0.0017 * thin, cuts::of(cuts::LANCE, 0.25, 0.35, 2), hex(0x4f7a56), hex(0x7f9c74));
                }
            }
            let open = self.since(0.8 + k * 0.05, 0.12);
            if open > 0.05 && i % 2 == 0 {
                for t in [0.62, 0.74, 0.86] {
                    self.blossom(along(&line, t), round(yaw + t * 9.0, 1.0) + Vec3::Y * 0.4, open, 0.007 * open, 4, 0x9aa4e4, 0xf0f0ff);
                }
            }
        }
    }

    pub(super) fn parsley(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..18 {
            let k = i as f32 / 18.0;
            let (grown, r) = (self.since(0.03 + k * 0.45, 0.45), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.008), yaw, 1.05 + 0.45 * k - w * 0.4, (0.15 + 0.07 * r) * grown * tall, 0.35 + w * 0.8, 7);
            self.stem(&line, 6, |_| 0.0014, FRESH.colour());
            // Three times three curled leaves.
            for (t, side) in [(0.62, -0.95), (0.62, 0.95), (1.0, 0.0)] {
                let sprig = curve(along(&line, t), yaw + side, 0.5, 0.032 * grown, 0.3, 3);
                self.stem(&sprig, 4, |_| 0.0009, FRESH.colour());
                for turn in [-1.2, 0.0, 1.2] {
                    let long = 0.031 * grown;
                    self.leaf(sprig[3], yaw + side + turn, 0.25, long, long * 0.42, Cut { wave: 0.34, ..cuts::of(cuts::TOOTHED, 0.7, 0.3, 9) }, hex(0x5fa03a), hex(0x3c8432));
                }
            }
        }
    }

    pub(super) fn chives(&mut self) {
        self.tufted(Tufted { many: 70, long: 0.24, wide: 0.0014, out: 0.035, pitch: 1.25, droop: 0.3, foot: 0x9cc070, tip: 0x3f7f3a });
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..9 {
            let up = self.since(0.55 + i as f32 * 0.02, 0.25);
            if up < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.022), yaw, 1.45 - w * 0.4, (0.24 + 0.05 * self.dice.roll()) * up * tall, 0.12 + w, 6);
            self.stem(&line, 5, |_| 0.0013, FRESH.colour());
            let open = self.since(0.72 + i as f32 * 0.015, 0.16);
            for m in 0..34 {
                let y = 1.0 - (m as f32 + 0.5) / 34.0 * 1.7;
                let out = round(m as f32 * GOLDEN, (1.0 - y * y).max(0.0).sqrt()) + Vec3::Y * y;
                let shade = self.dice.roll();
                let purple = self.flower(hex(0xb07ad0).lerp(hex(0x8a52b4), shade));
                self.petals.leaf(line[6] + out * 0.004, m as f32 * GOLDEN, y * 1.4, 0.005 + 0.0095 * open, 0.0022, cuts::of(cuts::LANCE, 0.0, 0.2, 2), |_, _| purple);
            }
        }
    }

    pub(super) fn thyme(&mut self) {
        let (seed, w, tall, thin) = (self.s.seed as f32, self.s.wilt, self.tall(), self.thin());
        for i in 0..38 {
            let k = i as f32 / 38.0;
            let (grown, r) = (self.since(0.03 + k * 0.4, 0.5), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.045 * k.sqrt()), yaw, 1.4 - 0.85 * k - w * 0.4, (0.1 + 0.055 * r) * grown * tall, -0.25 + w * 0.9, 6);
            self.stem(&line, 4, |_| 0.0009, hex(0x8a6f52));
            for j in 0..9 {
                let t = 0.14 + j as f32 * 0.1;
                for half in [0.0, PI] {
                    self.leaf(along(&line, t), yaw + j as f32 * FRAC_PI_2 + half, 0.45, 0.0105 * grown, 0.0033 * grown * thin, cuts::of(cuts::OVAL, 0.2, 0.3, 2), hex(0x6f9468), hex(0x8fae7c));
                }
            }
            let open = self.since(0.78 + k * 0.08, 0.12);
            if open > 0.05 && i % 3 != 2 {
                for m in 0..3 {
                    self.blossom(line[6] + round(m as f32 * 2.1, 0.0035), Vec3::Y + round(m as f32 * 2.1, 0.6), open, 0.0055 * open, 4, 0xd8a0d8, 0xf8e8f8);
                }
            }
        }
    }

    // What climbs, and what creeps.

    pub(super) fn ivy(&mut self) {
        const LOBES: [(f32, f32); 5] = [(0.0, 1.0), (0.75, 0.74), (-0.75, 0.74), (1.6, 0.45), (-1.6, 0.45)];
        let thin = self.thin();
        for k in 0..7 {
            let Some((line, long)) = self.vine(k, 0.95) else { continue };
            self.stem(&line, 5, |t| 0.0018 - 0.0008 * t, hex(0x7a6a48));
            self.along_vine(&line, long, 1.35, |g, at, turn, pitch, old| {
                let size = 0.034 * old.powf(0.6) * (0.8 + 0.4 * g.dice.roll()) * thin;
                let stalk = curve(at, turn, 0.75, 0.018 * old, 0.6, 3);
                g.stem(&stalk, 4, |_| 0.0008, STEM.colour());
                for (lobe, part) in LOBES {
                    g.leaf(stalk[3], turn + lobe, pitch, size * part, size * 0.3 * part.sqrt(), cuts::of(cuts::LANCE, 0.4, 0.15, 5), hex(0x9fbe86), hex(0x7fb04a).lerp(hex(0x24562e), old));
                }
            });
        }
    }

    pub(super) fn creeping_jenny(&mut self) {
        let thin = self.thin();
        for k in 0..10 {
            let Some((line, long)) = self.vine(k, 0.75) else { continue };
            self.stem(&line, 5, |_| 0.0011, hex(0xa4b84a));
            self.along_vine(&line, long, 0.8, |g, at, turn, pitch, old| {
                let size = 0.02 * old.powf(0.5) * thin;
                // Round as coins, always two and two.
                for half in [0.0, PI] {
                    g.leaf(at, turn + half, pitch + 0.35, size, size * 0.47, cuts::of(cuts::HEART, 0.3, 0.12, 5), hex(0xcfe05a), hex(0xa9c93a));
                }
                let open = g.since(0.86, 0.12);
                if open > 0.1 && g.dice.roll() > 0.9 {
                    g.blossom(at, Vec3::Y + round(turn + FRAC_PI_2, 0.8), open, 0.012, 5, 0xf4d02a, 0xd89a1a);
                }
            });
        }
    }

    pub(super) fn string_of_pearls(&mut self) {
        for k in 0..13 {
            let Some((line, long)) = self.vine(k, 0.6) else { continue };
            self.stem(&line, 4, |_| 0.0008, hex(0x8aa86a));
            let n = line.len() - 1;
            for i in 1..=n {
                let old = ((long * (1.0 - i as f32 / n as f32)) / 0.06).clamp(0.25, 1.0);
                for half in [0.0, 0.5] {
                    let at = along(&line, (i as f32 - half) / n as f32);
                    let shade = self.dice.roll();
                    let (green, r) = (self.tint(hex(0x5f9a48).lerp(hex(0x8abf6a), shade)), 0.0058 * old * (0.85 + 0.3 * self.dice.roll()));
                    let side = round(self.dice.roll() * TAU, r * 1.1);
                    self.fruit.ball(at + side, r * (1.0 - self.s.wilt * 0.3), green, 7, 1.05);
                }
            }
        }
    }

    /// A stem that winds itself up a cane. Gives the stem, and which way round it goes at each place.
    pub(super) fn climber(&mut self, high: f32, windings: f32, stout: f32, colour: Vec3) -> Vec<Vec3> {
        const STEPS: usize = 64;
        let up = high * self.since(0.04, 0.86) + 0.02 * self.since(0.012, 0.05) + 0.001;
        let cane = self.since(0.22, 0.1);
        if cane > 0.01 {
            let top = high * cane * 1.02;
            self.stems.tube(&[self.at(0.0, 0.03, 0.0), self.at(0.0, -top, 0.0)], 8, None, |_| 0.0045, |_| hex(0xb99a5e));
        }
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        let line: Vec<Vec3> = (0..=STEPS).map(|i| {
            let t = i as f32 / STEPS as f32;
            let y = t * up;
            self.at(0.0, 0.006 - y, 0.0) + round(seed + y / high * windings * TAU, 0.0075 + 0.012 * (1.0 - t) + w * 0.006)
        }).collect();
        self.stem(&line, 6, |t| stout * (1.1 - t), colour);
        line
    }

    pub(super) fn morning_glory(&mut self) {
        let (seed, w, thin) = (self.s.seed as f32, self.s.wilt, self.thin());
        let line = self.climber(0.72, 4.5, 0.0024, hex(0x7a9a50));
        for i in 0..24 {
            let t = (i as f32 + 0.7) / 24.0;
            let grown = self.since(0.06 + t * 0.6, 0.25);
            if grown < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let stalk = curve(along(&line, t), yaw, 0.7 - w * 0.4, (0.045 + 0.02 * self.dice.roll()) * grown, 0.5, 4);
            self.stem(&stalk, 5, |_| 0.0011, STEM.colour());
            let long = (0.068 - 0.022 * t) * grown;
            self.leaf(stalk[4], yaw, -0.25, long, long * 0.45 * thin, Cut { sweep: -0.05, ..cuts::of(cuts::HEART, 0.6, 0.18, 8) }, FRESH.colour(), MID.colour());
            let open = self.since(0.7 + t * 0.16, 0.13);
            if open < 0.05 || i % 2 == 1 {
                continue;
            }
            // Trumpets, twisted shut before they open.
            let turn = yaw + 1.3;
            let neck = curve(along(&line, t), turn, 0.55 - w * 0.6, 0.045, -0.1, 3);
            self.stem(&neck, 5, |_| 0.0011, STEM.colour());
            let (blue, white) = (self.flower(hex(0x4a62d8)), self.flower(hex(0xf2f2fa)));
            let (r, deep) = (0.031 * open, 0.036);
            self.petals.stand = Stand::along(neck[3], neck[3] - neck[2]);
            self.petals.lathe(Vec3::ZERO, &[(0.002, 0.0), (0.0035, deep * 0.45), (0.0035 + r * 0.3, deep * 0.8), (0.003 + r, deep)], blue, 20);
            self.petals.lathe(Vec3::ZERO, &[(0.003 + r, deep + 0.0004), (0.0035 + r * 0.42, deep * 0.86)], blue, 20);
            self.petals.lathe(Vec3::ZERO, &[(0.0035 + r * 0.42, deep * 0.86), (0.001, deep * 0.55)], white, 20);
            self.petals.stand = Stand::HERE;
        }
    }

    pub(super) fn jasmine(&mut self) {
        let (seed, w, thin) = (self.s.seed as f32, self.s.wilt, self.thin());
        let line = self.climber(0.66, 3.0, 0.0026, hex(0x6f7a48));
        for i in 0..26 {
            let t = (i as f32 + 0.7) / 26.0;
            let grown = self.since(0.06 + t * 0.6, 0.25);
            if grown < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let stalk = curve(along(&line, t), yaw, 0.65 - w * 0.5, (0.08 + 0.035 * self.dice.roll()) * grown, 0.8 + w * 0.5, 6);
            self.stem(&stalk, 5, |_| 0.0009, STEM.colour());
            for j in 0..3 {
                for side in [-1.0, 1.0] {
                    let long = 0.028 * grown;
                    self.leaf(along(&stalk, 0.35 + j as f32 * 0.22), yaw + side * 1.1, 0.1, long, long * 0.27 * thin, cuts::of(cuts::LANCE, 0.4, 0.2, 4), MID.colour(), DEEP.colour());
                }
            }
            self.leaf(stalk[6], yaw, -0.2, 0.038 * grown, 0.0095 * grown * thin, cuts::of(cuts::LANCE, 0.4, 0.2, 4), MID.colour(), DEEP.colour());
            let open = self.since(0.72 + t * 0.14, 0.13);
            if open > 0.05 {
                for m in 0..3 {
                    let turn = yaw + 1.6 + m as f32 * 0.7;
                    let at = along(&line, t) + round(turn, 0.022) + Vec3::Y * (0.01 + m as f32 * 0.006);
                    self.stem(&[along(&line, t), along(&line, t).lerp(at, 0.5) + Vec3::Y * 0.003, at], 4, |_| 0.0007, FRESH.colour());
                    self.blossom(at, round(turn, 1.0) + Vec3::Y * 0.5, open, 0.014 * open, 5, 0xfbfaf4, 0xf0e6b0);
                }
            }
        }
    }

    // Grasses, and a sedge.

    fn tufted(&mut self, g: Tufted) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..g.many {
            let k = i as f32 / g.many as f32;
            let (grown, r, turn) = (self.since(0.015 + k * 0.4, 0.55), self.dice.roll(), self.dice.roll() - 0.5);
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed + turn;
            let (long, out) = (g.long * (0.7 + 0.5 * r) * grown * tall, k.sqrt());
            let foot = self.at(0.0, 0.003, 0.0) + round(yaw, g.out * out);
            let (from, to) = (self.tint(hex(g.foot)), self.tint(hex(g.tip)));
            let cut = cuts::of(cuts::BLADE, g.droop * (0.4 + out) + w, 0.35, if g.droop > 0.5 { 9 } else { 5 });
            self.leaves.leaf(foot, yaw, mix(1.52, g.pitch, out) - w * 0.5, long, g.wide, cut, |t, _| from.lerp(to, (t * 2.0).min(1.0)));
        }
    }

    pub(super) fn lemongrass(&mut self) {
        self.tufted(Tufted { many: 75, long: 0.52, wide: 0.0052, out: 0.038, pitch: 1.12, droop: 1.35, foot: 0xd6dca0, tip: 0x7ea84a });
    }

    pub(super) fn blue_fescue(&mut self) {
        self.tufted(Tufted { many: 260, long: 0.18, wide: 0.0011, out: 0.028, pitch: 0.35, droop: 0.4, foot: 0x6a8a78, tip: 0x93b4c0 });
    }

    pub(super) fn fountain_grass(&mut self) {
        self.tufted(Tufted { many: 130, long: 0.4, wide: 0.0025, out: 0.034, pitch: 0.95, droop: 1.6, foot: 0x7a8a4a, tip: 0x8a4a4e });
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..13 {
            let up = self.since(0.55 + i as f32 * 0.014, 0.25);
            if up < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed + 0.5;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.02), yaw, 1.38 - w * 0.4, (0.4 + 0.1 * self.dice.roll()) * up * tall, 0.75 + w * 0.6, 12);
            self.stem(&line, 5, |_| 0.0011, hex(0x9a8a5a));
            // Plumes as soft as a brush.
            let open = self.since(0.68 + i as f32 * 0.012, 0.2);
            for j in 0..70 {
                let t = 0.64 + j as f32 / 70.0 * 0.36;
                let long = 0.022 * open * (PI * ((t - 0.64) / 0.36 * 0.86 + 0.1)).sin();
                let shade = self.dice.roll();
                let c = self.flower(hex(0xb8788a).lerp(hex(0xe6c8c4), shade));
                self.petals.leaf(along(&line, t), j as f32 * GOLDEN, 0.55, long, 0.0011, cuts::of(cuts::LANCE, 0.3, 0.0, 2), |_, _| c);
            }
        }
    }

    pub(super) fn papyrus(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..13 {
            let k = i as f32 / 13.0;
            let (up, r) = (self.since(0.02 + k * 0.4, 0.5), self.dice.roll());
            if up < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.035 * k.sqrt()), yaw, 1.53 - 0.26 * k - w * 0.3, (0.46 + 0.2 * r) * up * tall, 0.1 + w * 0.7, 8);
            // (Its stems have three edges, as those of all sedges do.)
            self.stem(&line, 3, |t| 0.0032 - 0.0012 * t, hex(0x4f8a3a));
            let open = self.since(0.18 + k * 0.4, 0.4);
            for m in 0..46 {
                let (y, long) = (self.dice.roll(), 0.095 + 0.03 * self.dice.roll());
                self.leaf(line[8], m as f32 * GOLDEN, mix(-0.05, 1.35, y), long * open, 0.0011, cuts::of(cuts::LANCE, 0.75, 0.0, 4), hex(0x7fb04a), hex(0xa4c86a));
            }
        }
    }

    pub(super) fn bamboo(&mut self) {
        let (seed, w, tall, thin) = (self.s.seed as f32, self.s.wilt, self.tall(), self.thin());
        const JOINTS: usize = 9;
        for i in 0..8 {
            let k = i as f32 / 8.0;
            let (up, r) = (self.since(0.02 + k * 0.35, 0.6), self.dice.roll());
            if up < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.004, 0.0) + round(yaw, 0.04 * k.sqrt()), yaw, 1.53 - 0.1 * k - w * 0.1, (0.66 + 0.25 * r) * up * tall, 0.14 + w * 0.3, JOINTS * 4);
            let stout = (0.0062 - 0.002 * k) * (0.35 + 0.65 * up);
            self.stem(&line, 9, |t| {
                let near = ((t * JOINTS as f32).fract() - 0.5).abs() * 2.0;
                stout * (1.0 - 0.45 * t) * if near > 0.9 { 1.22 } else { 1.0 }
            }, hex(0x9ab04a));
            for j in 3..=JOINTS {
                let t = j as f32 / JOINTS as f32;
                let grown = self.since(0.12 + k * 0.25 + t * 0.3, 0.3);
                if grown < 0.03 {
                    continue;
                }
                for b in 0..3 {
                    let turn = yaw + j as f32 * 2.2 + b as f32 * 1.4;
                    let twig = curve(along(&line, t), turn, 0.75, 0.07 * grown, 0.5, 3);
                    self.stem(&twig, 4, |_| 0.0008, hex(0x9ab04a));
                    for m in 0..4 {
                        let long = (0.062 + 0.02 * self.dice.roll()) * grown;
                        self.leaf(along(&twig, 0.4 + m as f32 * 0.2), turn + (m as f32 - 1.5) * 0.6, 0.05, long, long * 0.095 * thin, cuts::of(cuts::LANCE, 0.7, 0.2, 5), hex(0x7fb040), hex(0x5a9436));
                    }
                }
            }
        }
    }

    // What keeps water for dry times.

    pub(super) fn echeveria(&mut self) {
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        const LEAVES: usize = 52;
        for i in 0..LEAVES {
            // The innermost are the youngest.
            let k = i as f32 / LEAVES as f32;
            let grown = self.since(0.012 + k * 0.55, 0.42);
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let long = mix(0.072, 0.016, k.powf(0.8)) * grown;
            let (blue, pink) = (self.tint(hex(0x9dbfb4)), self.tint(hex(0xd98a94)));
            let foot = self.at(0.0, -0.004 - 0.02 * k * self.s.age, 0.0) + round(yaw, 0.004);
            let line = curve(foot, yaw, mix(0.22, 1.35, k) - w * 0.2, long, -0.4 + w * 0.7, 6);
            self.fruit.tube(&line, 10, Some(0.34), move |t| long * 0.36 * (PI * (0.1 + 0.88 * t.powf(1.3))).sin().max(0.0).powf(0.8) + 0.0002, |t| blue.lerp(pink, smooth((t - 0.8) * 5.0) * 0.9));
        }
    }

    pub(super) fn jade(&mut self) {
        let thin = self.thin();
        for (i, (line, yaw)) in self.bush(0.36, 12, 0.0095, hex(0x9a7f5e)).into_iter().enumerate() {
            for j in 0..6 {
                let t = 0.3 + j as f32 * 0.14;
                let grown = self.since(0.14 + i as f32 * 0.025 + t * 0.2, 0.3);
                if grown < 0.03 {
                    continue;
                }
                // Thick leaves, two and two, each pair across the last.
                for half in [0.0, PI] {
                    let turn = yaw + j as f32 * FRAC_PI_2 + half;
                    let long = (0.03 + 0.008 * self.dice.roll()) * grown * thin;
                    let (green, red) = (self.tint(hex(0x4f8f46)), self.tint(hex(0xa8503c)));
                    let leaf = curve(along(&line, t), turn, 0.6 - self.s.wilt * 0.5, long, -0.35, 5);
                    self.fruit.tube(&leaf, 9, Some(0.36), move |u| long * 0.33 * (PI * (0.08 + 0.88 * u.powf(1.15))).sin().max(0.0).powf(0.7) + 0.0002, |u| green.lerp(red, smooth((u - 0.86) * 7.0) * 0.8));
                }
            }
        }
    }

    pub(super) fn prickly_pear(&mut self) {
        /// Where each pad stands: on which other, how far round its edge, its size, and when it begins.
        const PADS: [(usize, f32, f32, f32); 11] = [
            (0, 0.0, 1.0, 0.0), (0, -0.55, 0.86, 0.2), (0, 0.6, 0.82, 0.26), (1, -0.35, 0.7, 0.4), (1, 0.5, 0.66, 0.45), (2, 0.1, 0.72, 0.42),
            (2, 0.95, 0.56, 0.5), (3, 0.2, 0.5, 0.58), (4, 0.1, 0.52, 0.6), (5, -0.5, 0.5, 0.6), (5, 0.5, 0.48, 0.64),
        ];
        let (seed, w) = (self.s.seed as f32, self.s.wilt);
        let across = round(seed, 1.0);
        let through = round(seed + FRAC_PI_2, 1.0);
        let (green, spine) = (self.tint(hex(0x5f9a5a)), self.tint(hex(0xf0e8c8)));
        // Each pad: its foot, which way it leans, and its half height.
        let mut made: Vec<(Vec3, f32, f32)> = Vec::new();
        for (i, (on, round_edge, size, began)) in PADS.into_iter().enumerate() {
            let grown = if i == 0 { self.since(0.012, 0.5) } else { self.since(began, 0.35) };
            let half = 0.062 * size * grown;
            let (foot, lean) = if i == 0 { (self.at(0.0, 0.006, 0.0), 0.06) } else {
                let (foot, lean, high) = made[on];
                let a = lean + round_edge;
                (foot + (across * lean.sin() + Vec3::Y * lean.cos()) * high + (across * a.sin() + Vec3::Y * a.cos()) * high * 0.88, a * 0.75 + w * 0.2)
            };
            made.push((foot, lean, half));
            if grown < 0.02 {
                continue;
            }
            // Turned a little, so that not all of them lie in one plane.
            let twist = (i as f32 * 1.7).sin() * 0.5;
            let face = (through + across * twist).normalize();
            let up = across * lean.sin() + Vec3::Y * lean.cos();
            let middle = foot + up * half;
            self.fruit.stand = Stand::along(middle, face);
            self.fruit.ball(Vec3::ZERO, half, green, 22, 0.17);
            self.fruit.stand = Stand::HERE;
            let side = up.cross(face).normalize_or(across);
            for m in 0..15 {
                let (a, q) = (m as f32 * GOLDEN, ((m as f32 + 0.5) / 15.0).sqrt() * 0.86);
                for front in [1.0, -1.0] {
                    let at = middle + (up * a.sin() + side * a.cos()) * half * q + face * front * half * 0.17 * (1.0 - q * q).sqrt();
                    for n in 0..3 {
                        let yaw = (face * front).z.atan2((face * front).x) + (n as f32 - 1.0) * 0.8;
                        self.stems.leaf(at, yaw, 0.3 + (n % 2) as f32 * 0.5, 0.01 * grown, 0.0005, cuts::of(cuts::THORN, 0.0, 0.0, 1), |_, _| spine);
                    }
                }
            }
            let (swollen, ripe) = (self.since(0.72, 0.18), self.since(0.86, 0.1));
            if i >= 6 && swollen > 0.05 {
                let red = self.flower(hex(0x7aa04a).lerp(hex(0xc42a58), ripe));
                for a in [-0.5, 0.05, 0.6f32] {
                    let out = up * a.cos() + side * a.sin();
                    self.fruit.stand = Stand::along(middle + out * half * 0.94, out);
                    let r = 0.0085 * swollen;
                    self.fruit.lathe(Vec3::ZERO, &[(0.0, 0.0), (r * 0.7, r * 0.3), (r, r * 1.3), (r * 0.85, r * 2.3), (r * 0.5, r * 2.45), (0.0, r * 2.3)], red, 12);
                    self.fruit.stand = Stand::HERE;
                }
            }
        }
    }

    // From bulbs and tubers.

    /// Long leaves from one bulb.
    fn straps(&mut self, foot: Vec3, turn: f32, many: usize, long: f32, wide: f32, began: f32, droop: f32, colour: u32) {
        let (tall, thin) = (self.tall(), self.thin());
        for j in 0..many {
            let n = j as f32;
            let grown = self.since(began + n * 0.05, 0.42);
            if grown > 0.02 {
                let long = long * (1.0 - n * 0.06) * (0.9 + 0.2 * self.dice.roll()) * grown * tall;
                self.leaf(foot, turn + n * 2.4, 1.4 - n * 0.07, long, wide * grown.sqrt() * thin, cuts::of(cuts::BLADE, droop, 0.4, 10), hex(colour) * 0.85, hex(colour));
            }
        }
    }

    pub(super) fn daffodil(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..6 {
            let k = i as f32;
            let turn = k * TAU / 6.0 + seed;
            let foot = self.at(0.0, 0.004, 0.0) + round(turn, 0.032);
            self.straps(foot, turn, 4, 0.24, 0.0062, 0.015 + k * 0.02, 0.35, 0x5f9a5a);
            let up = self.since(0.36 + k * 0.03, 0.35);
            if up < 0.02 {
                continue;
            }
            let line = curve(foot, turn, 1.5 - w * 0.3, (0.27 + 0.05 * self.dice.roll()) * up * tall, 0.1 + w, 7);
            self.stem(&line, 6, |_| 0.0022, hex(0x7aa85a));
            let open = self.since(0.72 + k * 0.02, 0.16);
            let face = round(turn + (self.dice.roll() - 0.5), 1.0) + Vec3::Y * 0.12;
            self.blossom(line[7], face, open, 0.034 * (0.4 + 0.6 * open), 6, 0xf6d838, 0xeea81e);
            // The trumpet in the middle.
            let (r, deep, orange) = (0.0105 * open + 0.001, 0.018 * open + 0.001, self.flower(hex(0xf0a31c)));
            self.petals.stand = Stand::along(line[7], face);
            self.petals.lathe(Vec3::ZERO, &[(r * 0.62, 0.0), (r * 0.72, deep * 0.7), (r * 1.12, deep)], orange, 16);
            self.petals.lathe(Vec3::ZERO, &[(r * 1.12, deep), (r * 0.64, deep * 0.66), (r * 0.4, deep * 0.1)], orange * 0.8, 16);
            self.petals.stand = Stand::HERE;
        }
    }

    pub(super) fn hyacinth(&mut self) {
        const COLOURS: [u32; 3] = [0x6a5cc8, 0xe07aa8, 0xf4f0ea];
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        for i in 0..3 {
            let k = i as f32;
            let turn = k * TAU / 3.0 + seed;
            let foot = self.at(0.0, 0.004, 0.0) + round(turn, 0.03);
            self.straps(foot, turn, 6, 0.17, 0.0105, 0.015 + k * 0.02, 0.4, 0x5a9a48);
            let up = self.since(0.34 + k * 0.03, 0.4);
            if up < 0.02 {
                continue;
            }
            let line = curve(foot, turn, 1.53 - w * 0.25, 0.23 * up * tall, 0.05 + w * 0.9, 8);
            self.stem(&line, 8, |_| 0.0042 * up.sqrt(), hex(0x7aa85a));
            let open = self.since(0.6 + k * 0.03, 0.26);
            let colour = COLOURS[(i + self.s.seed as usize) % COLOURS.len()];
            for m in 0..46 {
                let t = 0.42 + m as f32 / 46.0 * 0.58;
                let a = m as f32 * GOLDEN;
                let at = along(&line, t) + round(a, 0.006 + 0.008 * open);
                self.blossom(at, round(a, 1.0) + Vec3::Y * mix(-0.1, 0.8, t * t), open, 0.0155 * (0.35 + 0.65 * open) * mix(1.1, 0.75, t), 6, colour, 0xe8ecd0);
            }
        }
    }

    pub(super) fn amaryllis(&mut self) {
        let (seed, w, tall) = (self.s.seed as f32, self.s.wilt, self.tall());
        // Half of the bulb stands out of the soil.
        let bulb = 0.024 * (0.3 + 0.7 * self.since(0.0, 0.2)) * self.since(0.004, 0.05);
        let brown = self.tint(hex(0xa87848));
        self.stems.lathe(self.at(0.0, 0.006, 0.0), &[(0.0, -0.002), (bulb * 1.05, 0.0), (bulb * 1.1, bulb * 0.5), (bulb * 0.5, bulb * 1.3), (bulb * 0.3, bulb * 1.5), (0.0, bulb * 1.5)], brown, 20);
        let top = self.at(0.0, 0.006 - bulb * 1.3, 0.0);
        self.straps(top, seed, 6, 0.3, 0.014, 0.05, 1.1, 0x4a8a3c);
        for i in 0..2 {
            let up = self.since(0.24 + i as f32 * 0.1, 0.45);
            if up < 0.02 {
                continue;
            }
            let turn = seed + i as f32 * PI + 0.6;
            let line = curve(top + round(turn, bulb * 0.2), turn, 1.52 - w * 0.2, (0.42 - 0.08 * i as f32) * up * tall, 0.06 + w * 0.5, 8);
            self.stem(&line, 10, |_| 0.0062 * up.sqrt(), hex(0x7aa85a));
            for m in 0..4 {
                let open = self.since(0.66 + i as f32 * 0.05 + m as f32 * 0.025, 0.2);
                if open < 0.02 {
                    continue;
                }
                let yaw = turn + m as f32 * FRAC_PI_2;
                let neck = curve(line[8], yaw, 0.7, 0.03, 0.5, 3);
                self.stem(&neck, 6, |_| 0.0022, hex(0x7aa85a));
                self.blossom(neck[3], neck[3] - neck[2] - Vec3::Y * w * 0.02, open * 0.75, 0.085 * (0.35 + 0.65 * open), 6, 0xc81e28, 0xe6e07a);
            }
        }
    }

    pub(super) fn potato(&mut self) {
        let (seed, w, tall, thin) = (self.s.seed as f32, self.s.wilt, self.tall(), self.thin());
        let swollen = self.since(0.6, 0.4);
        if swollen > 0.02 {
            // Some of them look out of the soil.
            for i in 0..5 {
                let c = self.flower(hex(0xc89a5e));
                self.fruit.ball(self.at(0.0, 0.003, 0.0) + round(i as f32 * GOLDEN + seed, 0.045), 0.015 * swollen, c, 12, 0.72);
            }
        }
        for i in 0..9 {
            let k = i as f32 / 9.0;
            let grown = self.since(0.03 + k * 0.35, 0.5);
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.004, 0.0) + round(yaw, 0.02 * k), yaw, 1.45 - 0.45 * k - w * 0.4, (0.27 + 0.08 * self.dice.roll()) * grown * tall, 0.3 + w * 0.8, 8);
            self.stem(&line, 7, |t| 0.0032 * (1.1 - t * 0.6), hex(0x7a9a50));
            for j in 0..6 {
                let t = 0.25 + j as f32 * 0.15;
                let turn = yaw + j as f32 * GOLDEN;
                let stalk = curve(along(&line, t), turn, 0.55, 0.075 * grown, 0.6, 4);
                self.stem(&stalk, 5, |_| 0.0011, STEM.colour());
                for (u, side, size) in [(0.45, -1.1, 0.03), (0.45, 1.1, 0.03), (0.75, -1.0, 0.036), (0.75, 1.0, 0.036), (1.0, 0.0, 0.045)] {
                    let long = size * grown;
                    self.leaf(along(&stalk, u), turn + side, 0.05, long, long * 0.34 * thin, cuts::of(cuts::OVAL, 0.5, 0.25, 6), MID.colour(), DEEP.colour());
                }
            }
            let open = self.since(0.7 + k * 0.1, 0.14);
            if open > 0.05 && i % 2 == 0 {
                for m in 0..3 {
                    self.blossom(line[8] + round(m as f32 * 2.1, 0.011) + Vec3::Y * 0.008, Vec3::Y + round(m as f32 * 2.1, 0.5), open, 0.013 * open, 5, 0xf2ecf8, 0xf0b028);
                }
            }
        }
    }

    pub(super) fn caladium(&mut self) {
        let (seed, w, tall, thin) = (self.s.seed as f32, self.s.wilt, self.tall(), self.thin());
        for i in 0..17 {
            let k = i as f32 / 17.0;
            let (grown, r) = (self.since(0.02 + k * 0.5, 0.4), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let stalk = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.012), yaw, 1.0 + 0.48 * k - w * 0.4, (0.17 + 0.09 * k) * grown * tall, 0.35 + w * 0.8, 7);
            self.stem(&stalk, 6, |_| 0.0018, hex(0x9a6a6e));
            let (green, pink, vein) = (self.tint(hex(0x3f8a3e)), self.tint(hex(0xeeb0bc)), self.tint(hex(0xc42a50)));
            let long = (0.085 + 0.04 * r) * grown * thin;
            let cut = Cut { sweep: -0.12, ..cuts::of(cuts::HEART, 0.7 + w * 1.2, 0.12 + w * 0.4, 14) };
            // Green at the edge, pink within, with red veins.
            self.leaves.leaf(stalk[7], yaw + r - 0.5, -0.35 - w * 0.7, long, long * 0.42, cut, |t, s| {
                let within = pink.lerp(green, smooth((s.abs() - 0.45) * 3.0).max(smooth((t - 0.72) * 4.0)));
                if s.abs() < 0.12 { vein } else { within }
            });
        }
    }
}
