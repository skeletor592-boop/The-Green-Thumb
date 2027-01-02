//! Twenty plants more: fruit trees, what climbs up a wall, large vegetables for the beds, and a flower as tall as a
//! child that smells of old cheese.

use super::{Cut, FRESH, GOLDEN, Grower, MID, STEM, along, curve, cuts};
use super::exotic::Stalked;
use super::wild::{Leafy, Tufted, round};
use crate::shape::{Stand, hex, mix, smooth};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

impl Grower<'_> {
    // Trees.

    pub(super) fn pear(&mut self) {
        let look = Leafy { many: 12, from: 0.22, long: 0.056, wide: 0.32, outline: cuts::OVAL, droop: 0.45, pieces: 6, young: 0x86b84a, old: 0x3a7a34 };
        for (i, (line, yaw)) in self.bush(0.84, 14, 0.009, hex(0x6f6254)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (open, swollen, ripe) = (self.since(0.56 + k * 0.006, 0.1), self.since(0.7 + k * 0.01, 0.2), self.since(0.87 + k * 0.005, 0.08));
            if swollen < 0.1 {
                for t in [0.45, 0.66, 0.88] {
                    if open > 0.05 {
                        self.blossom(along(&line, t), round(yaw + t * 9.0, 0.8) + Vec3::Y * 0.5, open, 0.014, 5, 0xfdfcf8, 0xb04a5a);
                    }
                }
            } else if i % 3 != 2 {
                // A small ball over a large one.
                let (at, r) = (along(&line, 0.76), 0.006 + 0.013 * swollen);
                let c = self.flower(hex(0x86a840).lerp(hex(if i % 2 == 0 { 0xe6d04a } else { 0xd8b848 }), ripe));
                self.stem(&[at, at - Vec3::Y * r * 0.5, at - Vec3::Y * r], 5, |_| 0.0012, STEM.colour());
                self.fruit.lathe(at - Vec3::Y * r * 3.6, &[(0.0, 0.0), (r * 0.7, r * 0.15), (r, r * 0.8), (r * 0.9, r * 1.3), (r * 0.58, r * 1.95), (r * 0.42, r * 2.5), (0.0, r * 2.8)], c, 14);
            }
        }
    }

    pub(super) fn pomegranate(&mut self) {
        let look = Leafy { many: 15, from: 0.18, long: 0.046, wide: 0.19, outline: cuts::LANCE, droop: 0.35, pieces: 5, young: 0xa4b84a, old: 0x3a7a30 };
        for (i, (line, yaw)) in self.bush(0.72, 15, 0.008, hex(0x7a6a58)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let k = i as f32;
            let (open, swollen, ripe) = (self.since(0.56 + k * 0.006, 0.1), self.since(0.7 + k * 0.01, 0.2), self.since(0.86 + k * 0.005, 0.09));
            let at = along(&line, 0.78);
            if swollen < 0.1 {
                if open > 0.05 {
                    self.double_flower(line[7], round(yaw, 0.8) + Vec3::Y * 0.4, open, 0.019, 11, 0xe83a1a, 0xf2542a);
                }
            } else if i % 3 != 1 {
                let r = 0.008 + 0.017 * swollen;
                self.fruit_on(at, r, 0.95, 0xa8a04a, 0xc0242e, ripe);
                // The crown under it.
                let crown = self.flower(hex(0xa8a04a).lerp(hex(0xa82a2a), ripe));
                let foot = at - Vec3::Y * r * 2.45;
                for m in 0..6 {
                    self.fruit.leaf(foot + round(m as f32 * TAU / 6.0, r * 0.16), m as f32 * TAU / 6.0, -1.1, r * 0.5, r * 0.12, cuts::of(cuts::THORN, -0.4, 0.0, 2), |_, _| crown);
                }
            }
        }
    }

    /// Leaves like feathers, and blue all over when it is grown.
    pub(super) fn jacaranda(&mut self) {
        for (i, (line, yaw)) in self.bush(0.86, 13, 0.009, hex(0x85796a)).into_iter().enumerate() {
            for j in 0..5 {
                let t = 0.25 + j as f32 * 0.17;
                let grown = self.since(0.14 + i as f32 * 0.02 + t * 0.2, 0.3);
                if grown < 0.03 {
                    continue;
                }
                let turn = yaw + j as f32 * GOLDEN;
                let frond = curve(along(&line, t), turn, 0.45, 0.12 * grown, 0.9, 7);
                self.stem(&frond, 4, |_| 0.0009, FRESH.colour());
                for m in 1..9 {
                    let u = m as f32 / 9.0;
                    for side in [-1.0, 1.0] {
                        let long = 0.030 * grown * (PI * (u * 0.8 + 0.15)).sin();
                        self.leaf(along(&frond, u), turn + side * 1.2, 0.05, long, long * 0.2, cuts::of(cuts::LANCE, 0.3, 0.1, 3), hex(0x8ac050), hex(0x4a8a3a));
                    }
                }
            }
            let open = self.since(0.7 + i as f32 * 0.012, 0.16);
            if open > 0.04 {
                for m in 0..16 {
                    let a = m as f32 * GOLDEN;
                    let high = m as f32 / 16.0;
                    let at = line[7] + round(a, 0.03 * (1.1 - high)) + Vec3::Y * (high * 0.075 - 0.01);
                    self.blossom(at, round(a, 1.0) + Vec3::Y * 0.3, open, 0.017 * open, 5, if m % 3 == 0 { 0x9a8ae8 } else { 0x7a66d0 }, 0xe6e0fa);
                }
            }
        }
    }

    // Shrubs.

    pub(super) fn lilac(&mut self) {
        let look = Leafy { many: 9, from: 0.15, long: 0.055, wide: 0.42, outline: cuts::HEART, droop: 0.4, pieces: 7, young: 0x7fb44a, old: 0x3a7438 };
        for (i, (line, yaw)) in self.bush(0.5, 11, 0.0065, hex(0x857a6c)).into_iter().enumerate() {
            self.dress(&line, yaw, i, look);
            let open = self.since(0.68 + i as f32 * 0.014, 0.16);
            if open < 0.04 || i % 4 == 3 {
                continue;
            }
            // A cone of small stars.
            const STARS: usize = 44;
            for m in 0..STARS {
                let (t, a) = (m as f32 / STARS as f32, m as f32 * GOLDEN);
                let out = round(a, 1.0) + Vec3::Y * mix(0.1, 1.4, t);
                self.blossom(line[7] + round(a, 0.023 * (1.02 - t) * open) + Vec3::Y * (t * 0.085 * open - 0.01), out, open, 0.0078 * open, 4, if m % 3 == 0 { 0xc6a0e4 } else { 0xa878d0 }, 0xf0e4a0);
            }
        }
    }

    pub(super) fn raspberry(&mut self) {
        let (seed, w, tall) = (self.s.turn(), self.s.wilt, self.tall());
        for i in 0..9 {
            let k = i as f32 / 9.0;
            let (grown, r) = (self.since(0.03 + k * 0.3, 0.5), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let cane = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.03 * k.sqrt()), yaw, 1.5 - 0.15 * k - w * 0.3, (0.46 + 0.12 * r) * grown * tall, 0.75 + w * 0.7, 10);
            self.stem(&cane, 6, |t| 0.0032 * (1.1 - 0.6 * t), hex(0x8a6a4a));
            for j in 0..8 {
                let (t, turn) = (0.2 + j as f32 * 0.1, yaw + j as f32 * GOLDEN);
                let stalk = curve(along(&cane, t), turn, 0.5 - w * 0.5, 0.04 * grown, 0.5, 3);
                self.stem(&stalk, 4, |_| 0.001, FRESH.colour());
                for (side, part) in [(0.0, 1.0), (0.95, 0.8), (-0.95, 0.8)] {
                    let long = 0.052 * grown * part;
                    self.leaf(stalk[3], turn + side, 0.0, long, long * 0.36, cuts::of(cuts::TOOTHED, 0.5, 0.2, 7), hex(0x86b44e), hex(0x3f7c38));
                }
                let (open, swollen, ripe) = (self.since(0.58 + t * 0.06, 0.1), self.since(0.68 + t * 0.06, 0.16), self.since(0.84 + t * 0.06, 0.1));
                if j < 3 {
                    continue;
                }
                let end = along(&cane, t) + round(turn + 1.6, 0.03) - Vec3::Y * 0.012 * swollen;
                if open > 0.05 {
                    self.stem(&[along(&cane, t), along(&cane, t).lerp(end, 0.6) + Vec3::Y * 0.006, end], 4, |_| 0.0009, FRESH.colour());
                }
                if swollen > 0.08 {
                    // Many small balls about a middle.
                    let c = self.flower(hex(0xc8d09a).lerp(hex(0xd81e4a), ripe));
                    for m in 0..17 {
                        let y = 1.0 - (m as f32 + 0.5) / 17.0 * 1.9;
                        let out = round(m as f32 * GOLDEN, (1.0 - y * y).max(0.0).sqrt() * 0.0078) + Vec3::Y * (y * 0.0095);
                        self.fruit.ball(end - Vec3::Y * 0.009 * swollen + out * swollen, 0.0036 * swollen, c, 6, 1.0);
                    }
                } else if open > 0.05 {
                    self.blossom(end, Vec3::Y, open, 0.01 * open, 5, 0xfbfaf4, 0xd8d890);
                }
            }
        }
    }

    // What climbs.

    pub(super) fn grape(&mut self) {
        let (seed, w) = (self.s.turn(), self.s.wilt);
        let line = self.climber(0.78, 2.5, 0.004, hex(0x7a5c40));
        for i in 0..20 {
            let t = (i as f32 + 0.8) / 20.0;
            let grown = self.since(0.06 + t * 0.55, 0.25);
            if grown < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let stalk = curve(along(&line, t), yaw, 0.5 - w * 0.4, 0.07 * grown, 0.5, 4);
            self.stem(&stalk, 5, |_| 0.0014, hex(0x9a8a52));
            let size = 0.062 * grown;
            for (lobe, part) in [(0.0, 1.0), (0.8, 0.85), (-0.8, 0.85), (1.7, 0.55), (-1.7, 0.55)] {
                self.leaf(stalk[4], yaw + lobe, -0.15, size * part, size * 0.38 * part, cuts::of(cuts::TOOTHED, 0.5, 0.15, 7), hex(0x8fc04a), hex(0x3f7a30));
            }
            let (swollen, ripe) = (self.since(0.64 + t * 0.06, 0.2), self.since(0.84 + t * 0.05, 0.1));
            if swollen > 0.05 && i % 4 == 1 {
                let at = along(&line, t) + round(yaw + 1.5, 0.045);
                self.stem(&[along(&line, t), along(&line, t).lerp(at, 0.5) + Vec3::Y * 0.008, at], 5, |_| 0.0013, hex(0x9a8a52));
                for m in 0..34 {
                    let u = m as f32 / 34.0;
                    let c = self.flower(hex(0x9ab84e).lerp(hex(if m % 5 == 0 { 0x7a3a6a } else { 0x4a2458 }), ripe));
                    self.fruit.ball(at + round(m as f32 * GOLDEN, 0.021 * (1.05 - u).sqrt() * swollen) - Vec3::Y * (u * 0.075 + 0.006) * swollen, 0.0068 * swollen, c, 8, 1.1);
                }
            }
        }
    }

    /// Three coloured leaves about each small white flower.
    pub(super) fn bougainvillea(&mut self) {
        let (seed, w) = (self.s.turn(), self.s.wilt);
        let line = self.climber(0.74, 3.0, 0.0032, hex(0x7a664c));
        for i in 0..26 {
            let t = (i as f32 + 0.7) / 26.0;
            let grown = self.since(0.06 + t * 0.6, 0.25);
            if grown < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let twig = curve(along(&line, t), yaw, 0.65 - w * 0.5, (0.07 + 0.03 * self.dice.roll()) * grown, 0.9 + w * 0.5, 6);
            self.stem(&twig, 5, |_| 0.0011, hex(0x8a7a52));
            for j in 0..4 {
                let long = 0.034 * grown;
                self.leaf(along(&twig, 0.2 + j as f32 * 0.2), yaw + j as f32 * 2.1, 0.1, long, long * 0.34, cuts::of(cuts::OVAL, 0.4, 0.2, 5), hex(0x76a848), hex(0x35703a));
            }
            let open = self.since(0.68 + t * 0.16, 0.14);
            if open > 0.05 {
                for m in 0..3 {
                    let a = yaw + m as f32 * 1.3 - 1.3;
                    let at = twig[6 - m] + round(a, 0.01) + Vec3::Y * 0.008;
                    self.blossom(at, round(a, 0.8) + Vec3::Y, open, 0.021 * open, 3, if m == 1 { 0xf03a9a } else { 0xd41e84 }, 0xfaf4d8);
                }
            }
        }
    }

    /// Long bunches that hang down all round.
    pub(super) fn wisteria(&mut self) {
        let (seed, w) = (self.s.turn(), self.s.wilt);
        let line = self.climber(0.8, 2.5, 0.0045, hex(0x7f7262));
        for i in 0..17 {
            let t = (i as f32 + 1.2) / 18.0;
            let grown = self.since(0.06 + t * 0.55, 0.25);
            if grown < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let frond = curve(along(&line, t), yaw, 0.5 - w * 0.5, 0.13 * grown, 1.0 + w * 0.5, 7);
            self.stem(&frond, 5, |_| 0.0011, hex(0x8a9a52));
            for m in 1..7 {
                for side in [-1.0, 1.0] {
                    let long = 0.034 * grown;
                    self.leaf(along(&frond, m as f32 / 6.5), yaw + side * 1.1, 0.0, long, long * 0.24, cuts::of(cuts::LANCE, 0.4, 0.15, 4), hex(0xa0c85a), hex(0x4a8a3a));
                }
            }
            let open = self.since(0.66 + t * 0.14, 0.18);
            if open > 0.05 && i % 2 == 0 && t > 0.3 {
                let turn = yaw + 1.3;
                let bunch = curve(along(&line, t), turn, 0.3, 0.16 * open, 2.6, 9);
                self.stem(&bunch, 4, |_| 0.0011, hex(0x9a9a62));
                for m in 0..34 {
                    let u = 0.2 + m as f32 / 34.0 * 0.8;
                    let a = m as f32 * GOLDEN;
                    self.blossom(along(&bunch, u) + round(a, 0.014 * (1.15 - u)), round(a, 1.0) - Vec3::Y * 0.2, open, 0.0115 * (1.2 - u * 0.6) * open, 4, if m % 3 == 0 { 0xd8ccf4 } else { 0x9a82d8 }, 0xf4f0c8);
                }
            }
        }
    }

    // What keeps water for dry times.

    /// A ball with golden thorns on every rib.
    pub(super) fn golden_barrel(&mut self) {
        const RIBS: usize = 18;
        const ROWS: usize = 9;
        if self.s.age < 0.012 {
            return;
        }
        let size = self.since(0.0, 1.0).max(self.s.age * 0.9) * (1.0 - self.s.wilt * 0.1);
        let r = 0.008 + 0.062 * size * self.tall().min(1.1);
        let middle = self.at(0.0, 0.004, 0.0) + Vec3::Y * r * 0.82;
        let (green, dark) = (self.tint(hex(0x5f8f4a)), self.tint(hex(0x3a6a3a)));
        self.fruit.ball(middle, r * 0.95, dark, 24, 0.9);
        let thorn = self.tint(hex(0xf0c84a));
        for i in 0..RIBS {
            let a = i as f32 / RIBS as f32 * TAU;
            let place = |t: f32| middle + round(a, t.sin() * r) + Vec3::Y * t.cos() * r * 0.92;
            let rib: Vec<Vec3> = (0..=12).map(|j| place(0.06 + j as f32 / 12.0 * 2.5)).collect();
            self.fruit.tube(&rib, 6, None, |t| r * 0.085 * (PI * (t * 0.8 + 0.12)).sin().max(0.12), |_| green);
            for j in 0..ROWS {
                let t = 0.2 + j as f32 / ROWS as f32 * 1.9;
                for m in 0..4 {
                    let turn = a + (m as f32 - 1.5) * 0.7;
                    self.stems.leaf(place(t) + round(a, r * 0.06), turn, 1.1 - t * 0.7 + (m % 2) as f32 * 0.5, r * 0.26, 0.0006, cuts::of(cuts::THORN, 0.4, 0.0, 2), |_, _| thorn);
                }
            }
        }
        // Yellow flowers in a ring on its crown.
        let open = self.since(0.86, 0.14);
        for i in (0..7).filter(|_| open > 0.04) {
            let a = i as f32 * TAU / 7.0;
            self.double_flower(middle + round(a, r * 0.3) + Vec3::Y * r * 0.9, round(a, 0.4) + Vec3::Y, open, r * 0.2 * open, 12, 0xf6e04a, 0xf2c22a);
        }
    }

    // Flowers.

    pub(super) fn peony(&mut self) {
        const COLOURS: [(u32, u32); 3] = [(0xe86a98, 0xf8c0d4), (0xf8e0d8, 0xfdf6f0), (0xa81a4a, 0xd83a6a)];
        let (inner, outer) = COLOURS[self.s.seed as usize % COLOURS.len()];
        self.herb(12, 0.2, 0.07, 0.24, 0.7, cuts::LANCE, |t, _, _| hex(0x2f6a30).lerp(hex(0x5a9a44), t));
        for (at, way, open, _) in self.flower_stems(7, 0.3, 0.035, 0.42) {
            if open < 0.03 {
                // A bud like a marble.
                let c = self.flower(hex(inner));
                self.petals.ball(at, 0.007, c, 10, 1.0);
                continue;
            }
            self.double_flower(at, way + Vec3::Y * 0.4, open, 0.043 * mix(0.5, 1.0, open), 52, inner, outer);
        }
    }

    /// Spires of bells, with freckles in their throats.
    pub(super) fn foxglove(&mut self) {
        const COLOURS: [(u32, u32); 3] = [(0xc858a8, 0xf4dcec), (0xf0e8d0, 0xfbf8ec), (0xe88aa0, 0xfae4e4)];
        let cut = Cut { wave: 0.1, ..cuts::of(cuts::OVAL, 0.6, 0.2, 9) };
        self.stalked(Stalked { many: 18, up: 0.05, steep: 0.5, stalk: 0x8ab05a, stout: 0.0026, long: 0.13, wide: 0.24, tilt: 0.45, cut }, |t, s, _| if s.abs() < 0.1 { hex(0x9ac070) } else { hex(0x3a7040).lerp(hex(0x5f9450), t) });
        let (seed, w, tall) = (self.s.turn(), self.s.wilt, self.tall());
        for i in 0..4 {
            let k = i as f32;
            let up = self.since(0.38 + k * 0.05, 0.36);
            if up < 0.02 {
                continue;
            }
            let yaw = k * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.025), yaw, 1.53 - w * 0.3, (0.5 - k * 0.04) * up * tall, 0.06 + w * 0.7, 9);
            self.stem(&line, 7, |t| 0.0034 * (1.1 - 0.7 * t), hex(0x7fa854));
            let (outer, inner) = COLOURS[(i + self.s.seed as usize) % COLOURS.len()];
            let (outer, inner, dark) = (self.flower(hex(outer)), self.flower(hex(inner)), self.flower(hex(0x6a1a4a)));
            for m in 0..26 {
                let t = 0.4 + m as f32 / 26.0 * 0.6;
                let open = self.since(0.64 + k * 0.03 + t * 0.14, 0.14);
                let size = open * (1.35 - t) * 1.15;
                if size < 0.05 {
                    continue;
                }
                let a = yaw + m as f32 * GOLDEN;
                let (r, deep) = (0.0115 * size, 0.032 * size);
                self.petals.stand = Stand::along(along(&line, t), round(a, 1.0) - Vec3::Y * 0.6);
                self.petals.lathe(Vec3::ZERO, &[(0.001, 0.0), (r * 0.55, deep * 0.15), (r * 0.8, deep * 0.55), (r * 0.85, deep * 0.8), (r * 1.25, deep)], outer, 10);
                self.petals.lathe(Vec3::ZERO, &[(r * 1.25, deep), (r * 0.78, deep * 0.8), (r * 0.4, deep * 0.3)], inner, 10);
                for spot in 0..3 {
                    self.petals.ball(round(spot as f32 * 0.7 - 0.7, r * 0.84) + Vec3::Y * deep * 0.9, r * 0.1, dark, 5, 0.6);
                }
                self.petals.stand = Stand::HERE;
            }
        }
    }

    // What grows from a bulb or a root under the soil.

    /// Three petals up and three that fall, with gold on them.
    pub(super) fn iris(&mut self) {
        let (seed, w, tall) = (self.s.turn(), self.s.wilt, self.tall());
        for i in 0..5 {
            let k = i as f32;
            let turn = k * TAU / 5.0 + seed;
            let foot = self.at(0.0, 0.004, 0.0) + round(turn, 0.034);
            // A flat fan of swords.
            for j in 0..6 {
                let grown = self.since(0.015 + k * 0.02 + j as f32 * 0.05, 0.4);
                if grown > 0.02 {
                    let lean = (j as f32 - 2.5) * 0.14;
                    self.leaf(foot + round(turn + 1.57, lean * 0.02), turn + if lean < 0.0 { -1.57 } else { 1.57 }, 1.52 - lean.abs() - w * 0.4, 0.27 * grown * tall * (1.0 - lean.abs() * 0.4), 0.0085 * grown.sqrt(), cuts::of(cuts::BLADE, 0.15, 0.3, 7), hex(0x5a8a62), hex(0x7aa878));
                }
            }
            let up = self.since(0.36 + k * 0.03, 0.34);
            if up < 0.02 {
                continue;
            }
            let line = curve(foot, turn, 1.52 - w * 0.3, 0.35 * up * tall, 0.06 + w, 7);
            self.stem(&line, 6, |_| 0.0027, hex(0x7aa86a));
            let open = self.since(0.7 + k * 0.025, 0.16);
            if open < 0.03 {
                continue;
            }
            let (high, low, gold) = (self.flower(hex(0x9a7ae0)), self.flower(hex(0x4a2aa0)), self.flower(hex(0xf6b82a)));
            self.petals.stand = Stand::along(line[7], Vec3::Y + round(turn, 0.15));
            for m in 0..3 {
                let a = m as f32 * TAU / 3.0;
                let cut = Cut { wave: 0.2, ..cuts::of(cuts::PETAL, -1.5, 0.3, 9) };
                self.petals.leaf(round(a, 0.003), a, 1.15, 0.052 * open, 0.017 * open, cut, |t, _| high * (0.8 + 0.25 * t));
                let b = a + PI / 3.0;
                let cut = Cut { wave: 0.18, ..cuts::of(cuts::PETAL, 1.9 * open, 0.1, 10) };
                self.petals.leaf(round(b, 0.003), b, mix(1.4, 0.45, open) - w * 0.4, 0.058 * open, 0.02 * open, cut, |t, s| {
                    if s.abs() < 0.16 && t < 0.5 { gold } else { low.lerp(high, smooth((t - 0.5) * 1.6) * 0.45) }
                });
            }
            self.petals.stand = Stand::HERE;
        }
    }

    /// A ball of stars on a bare stem.
    pub(super) fn allium(&mut self) {
        let (seed, w, tall) = (self.s.turn(), self.s.wilt, self.tall());
        for i in 0..5 {
            let k = i as f32;
            let turn = k * TAU / 5.0 + seed;
            let foot = self.at(0.0, 0.004, 0.0) + round(turn, 0.032);
            for j in 0..5 {
                let grown = self.since(0.015 + k * 0.02 + j as f32 * 0.05, 0.4);
                if grown > 0.02 {
                    self.leaf(foot, turn + j as f32 * 2.4, 1.1 - j as f32 * 0.06 - w * 0.4, 0.2 * grown * tall, 0.0105 * grown.sqrt(), cuts::of(cuts::BLADE, 1.3, 0.35, 9), hex(0x6a9a62), hex(0x8ab47a));
                }
            }
            let up = self.since(0.34 + k * 0.03, 0.36);
            if up < 0.02 {
                continue;
            }
            let line = curve(foot, turn, 1.53 - w * 0.3, (0.4 - 0.03 * k) * up * tall, 0.08 + w, 8);
            self.stem(&line, 6, |_| 0.0024, hex(0x86ac6a));
            let open = self.since(0.66 + k * 0.03, 0.22);
            const STARS: usize = 70;
            for m in 0..STARS {
                let y = 1.0 - (m as f32 + 0.5) / STARS as f32 * 2.0;
                let out = round(m as f32 * GOLDEN, (1.0 - y * y).max(0.0).sqrt()) + Vec3::Y * y;
                let r = 0.008 + 0.024 * open;
                self.blossom(line[8] + out * r, out, 0.4 + 0.6 * open, 0.004 + 0.006 * open, 5, if m % 3 == 0 { 0xc88ae0 } else { 0xa05ac8 }, 0x6a3a7a);
            }
        }
    }

    // Vegetables.

    /// Tall stalks with a cob or two on each, and a tassel on top.
    pub(super) fn corn(&mut self) {
        let (seed, w, tall) = (self.s.turn(), self.s.wilt, self.tall());
        for i in 0..3 {
            let k = i as f32;
            let grown = self.since(0.02 + k * 0.05, 0.75);
            if grown < 0.02 {
                continue;
            }
            let turn = k * TAU / 3.0 + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(turn, 0.035), turn, 1.53 - w * 0.2, (0.74 - 0.05 * k) * grown * tall, 0.05 + w * 0.5, 10);
            self.stem(&line, 8, |t| 0.0075 * (1.1 - 0.7 * t) * grown.sqrt(), hex(0x8aae52));
            for j in 0..9 {
                let t = 0.06 + j as f32 * 0.1;
                let out = self.since(0.04 + k * 0.04 + t * 0.5, 0.3);
                if out > 0.03 {
                    let a = turn + j as f32 * PI + (self.dice.roll() - 0.5) * 0.6;
                    self.leaf(along(&line, t), a, 1.05 - w * 0.6, 0.29 * out * (1.1 - t * 0.5), 0.0145 * out, Cut { wave: 0.06, ..cuts::of(cuts::BLADE, 1.7, 0.35, 12) }, hex(0x4f8a34), hex(0x86b84e));
                }
            }
            // The tassel.
            let top = self.since(0.58 + k * 0.03, 0.2);
            if top > 0.04 {
                let gold = self.flower(hex(0xd8bc6a));
                for m in 0..11 {
                    self.petals.leaf(line[10], m as f32 * GOLDEN, 1.3 - (m % 4) as f32 * 0.2, 0.095 * top, 0.0021, cuts::of(cuts::LANCE, 0.5, 0.0, 5), |_, _| gold);
                }
            }
            let (swollen, ripe) = (self.since(0.66 + k * 0.03, 0.22), self.since(0.86, 0.12));
            if swollen < 0.05 {
                continue;
            }
            for (t, side) in [(0.44, 0.0), (0.56, PI)] {
                let a = turn + side + 0.5;
                let (long, r) = (0.105 * swollen, 0.0155 * swollen);
                let husk = self.tint(hex(0x86b04e).lerp(hex(0xb8c070), ripe));
                let (gold, silk) = (self.flower(hex(0xf6cc3a)), self.flower(hex(0xe6c88a).lerp(hex(0x8a4a2a), ripe)));
                self.fruit.stand = Stand::along(along(&line, t) + round(a, 0.005), Vec3::Y + round(a, 0.42));
                self.fruit.lathe(Vec3::ZERO, &[(0.0, 0.0), (r * 0.8, long * 0.08), (r, long * 0.35), (r * 0.85, long * 0.7), (r * 0.4, long * 0.95), (0.0, long)], gold, 14);
                // Its leaves open when it is ripe, so that one sees what is in them.
                for m in 0..5 {
                    let b = m as f32 * TAU / 5.0;
                    self.fruit.leaf(round(b, r * 0.95), b, mix(1.57, 1.32, ripe), long * mix(1.1, 0.85, ripe), r * 0.8, cuts::of(cuts::OVAL, mix(-0.15, 0.5, ripe), -0.35, 7), |_, _| husk);
                }
                for m in 0..8 {
                    self.fruit.leaf(Vec3::Y * long * 0.96, m as f32 * GOLDEN, 1.2, 0.028 * swollen, 0.0009, cuts::of(cuts::LANCE, 1.4, 0.0, 4), |_, _| silk);
                }
                self.fruit.stand = Stand::HERE;
            }
        }
    }

    /// Broad leaves close to the ground, and large fruit between them.
    pub(super) fn pumpkin(&mut self) {
        let cut = Cut { wave: 0.14, sweep: -0.1, ..cuts::of(cuts::HEART, 0.5, 0.12, 12) };
        self.stalked(Stalked { many: 17, up: 0.17, steep: 0.5, stalk: 0x9ab866, stout: 0.0034, long: 0.12, wide: 0.5, tilt: -0.05, cut }, |t, s, r| {
            let vein = (t * 15.0 - s.abs() * 5.0 + r * 3.0).sin();
            hex(0x3f7c34).lerp(hex(0x86b058), if s.abs() < 0.08 { 0.8 } else { smooth(vein * 1.5 - 0.6) * 0.5 })
        });
        let seed = self.s.turn();
        for i in 0..3 {
            let k = i as f32;
            let (open, swollen, ripe) = (self.since(0.56 + k * 0.03, 0.1), self.since(0.66 + k * 0.03, 0.26), self.since(0.82 + k * 0.02, 0.12));
            let a = k * TAU / 3.0 + seed + 0.6;
            if swollen < 0.05 {
                if open > 0.05 {
                    self.blossom(self.at(0.0, 0.0, 0.0) + round(a, 0.06) + Vec3::Y * 0.05, round(a, 0.5) + Vec3::Y, open, 0.036 * open, 5, 0xf6b41e, 0xe88a1a);
                }
                continue;
            }
            let r = [0.05, 0.036, 0.042][i] * swollen;
            // (In a pot they lie on its rim, not in it.)
            let lies = (self.s.rim - self.s.soil).clamp(0.0, 0.2) + r * 0.72;
            let middle = self.at(0.0, 0.0, 0.0) + round(a, 0.085) + Vec3::Y * lies;
            let c = self.flower(hex(0x7a9a3a).lerp(hex(0xee7a1c), ripe));
            // Ribs all round, as so many slices.
            const SLICES: usize = 10;
            for m in 0..SLICES {
                let b = m as f32 * TAU / SLICES as f32;
                let slice: Vec<Vec3> = (0..=10).map(|j| {
                    let t = 0.12 + j as f32 / 10.0 * 2.9;
                    middle + round(b, t.sin() * r * 0.72) + Vec3::Y * t.cos() * r * 0.6
                }).collect();
                self.fruit.tube(&slice, 8, None, |t| r * 0.31 * (PI * (t * 0.86 + 0.07)).sin().max(0.2), |_| c);
            }
            self.stem(&[middle + Vec3::Y * r * 0.5, middle + Vec3::Y * r * 0.85, middle + Vec3::Y * r * 1.05 + round(a, r * 0.2)], 6, |t| r * 0.13 * (1.2 - 0.5 * t), hex(0x8a8a4a));
        }
    }

    pub(super) fn broccoli(&mut self) {
        let cut = Cut { wave: 0.24, ..cuts::of(cuts::OVAL, 0.6, 0.2, 12) };
        self.stalked(Stalked { many: 15, up: 0.1, steep: 0.65, stalk: 0xa8c49a, stout: 0.0036, long: 0.15, wide: 0.3, tilt: 0.55, cut }, |t, s, _| if s.abs() < 0.1 { hex(0xbcd0b0) } else { hex(0x4a7a66).lerp(hex(0x6a9a80), t) });
        let (head, tall) = (self.since(0.48, 0.5), self.tall());
        if head < 0.03 {
            return;
        }
        let foot = self.at(0.0, 0.0, 0.0);
        let top = foot + Vec3::Y * 0.13 * tall * head.sqrt();
        self.stem(&[foot, foot.lerp(top, 0.5), top], 10, |t| (0.011 + 0.006 * t) * head, hex(0x9abc7a));
        for i in 0..40 {
            let k = (i as f32 + 0.5) / 40.0;
            let r = 0.052 * k.sqrt() * head;
            let at = top + round(i as f32 * GOLDEN, r) + Vec3::Y * (0.03 - 0.03 * k) * head;
            let shade = self.dice.roll();
            let c = self.flower(hex(0x2f6a3a).lerp(hex(0x4f8a4a), shade));
            self.fruit.ball(at, 0.0105 * head, c, 8, 0.85);
            for m in 0..5 {
                let b = m as f32 * GOLDEN + shade * 6.0;
                self.fruit.ball(at + round(b, 0.006 * head) + Vec3::Y * 0.006 * head, 0.0046 * head, c * 1.1, 6, 1.0);
            }
        }
    }

    // A grass, a herb and a fern.

    /// White plumes high over a fountain of thin leaves.
    pub(super) fn pampas_grass(&mut self) {
        self.tufted(Tufted { many: 150, long: 0.44, wide: 0.0028, out: 0.04, pitch: 0.95, droop: 1.9, foot: 0x8a9a5a, tip: 0x9ab070 });
        let (seed, w, tall) = (self.s.turn(), self.s.wilt, self.tall());
        for i in 0..8 {
            let up = self.since(0.5 + i as f32 * 0.016, 0.28);
            if up < 0.03 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.02), yaw, 1.48 - i as f32 * 0.02 - w * 0.3, (0.58 + 0.1 * self.dice.roll()) * up * tall, 0.22 + w * 0.6, 12);
            self.stem(&line, 5, |_| 0.0018, hex(0xb8a878));
            let open = self.since(0.66 + i as f32 * 0.014, 0.2);
            const HAIRS: usize = 110;
            for j in 0..HAIRS {
                let u = j as f32 / HAIRS as f32;
                let long = 0.062 * open * (PI * (u * 0.8 + 0.14)).sin();
                let shade = self.dice.roll();
                let c = self.flower(hex(0xe0d0b0).lerp(hex(0xfbf6e8), shade));
                self.petals.leaf(along(&line, 0.62 + u * 0.38), j as f32 * GOLDEN, 1.05, long, 0.0019, cuts::of(cuts::LANCE, 0.7, 0.0, 3), |_, _| c);
            }
        }
    }

    pub(super) fn lemon_balm(&mut self) {
        self.herb(22, 0.2, 0.038, 0.38, 0.6, cuts::TOOTHED, |t, s, _| if s.abs() < 0.1 { hex(0xb8d870) } else { hex(0x6aa83e).lerp(hex(0xa4d058), t) });
    }

    /// Copper when young, and green when old, so that it is both at once.
    pub(super) fn autumn_fern(&mut self) {
        let (w, seed, tall, thin) = (self.s.wilt, self.s.turn(), self.tall(), 1.0 - self.s.leggy * 0.35);
        const FRONDS: usize = 19;
        for i in 0..FRONDS {
            let k = i as f32 / FRONDS as f32;
            let (grown, r) = (self.since(0.03 + k * 0.5, 0.4), self.dice.roll());
            if grown < 0.02 {
                continue;
            }
            let yaw = i as f32 * GOLDEN + seed;
            let long = (0.24 + 0.07 * r) * grown * tall;
            let line = curve(self.at(0.0, 0.003, 0.0) + round(yaw, 0.008), yaw, 1.0 + 0.45 * k - w * 0.4, long, 0.95 + (1.0 - grown) * 2.2 + w * 0.5, 12);
            self.stem(&line, 5, |t| 0.0017 * (1.0 - t * 0.7), hex(0x8a5a34));
            let leaf = hex(0x3f7a34).lerp(hex(0xe0803a), smooth((k - 0.3) * 2.2));
            for j in 1..17 {
                let t = 0.12 + j as f32 * 0.052;
                let size = long * 0.24 * (3.0 * t.powf(0.8)).sin().max(0.08) * thin;
                for side in [-1.0, 1.0] {
                    self.leaf(along(&line, t), yaw + side * 1.25, 0.1 - t * 0.4, size, size * 0.2, cuts::of(cuts::TOOTHED, 0.35, 0.15, 5), leaf * 0.85, leaf);
                }
            }
        }
    }

    // From far away.

    /// One flower, as tall as the whole plant: a pleated skirt, wine red inside, and a tall pale spike in it.
    pub(super) fn corpse_flower(&mut self) {
        let (w, tall) = (self.s.wilt, self.tall());
        let foot = self.at(0.0, 0.002, 0.0);
        // First only the spike, in a green sheath.
        let (up, open) = (self.since(0.02, 0.8), self.since(0.72, 0.24));
        if up < 0.01 {
            return;
        }
        let high = 0.52 * up * tall;
        let stem = high * 0.16;
        self.stem(&[foot, foot + Vec3::Y * stem * 0.5, foot + Vec3::Y * stem], 12, |_| 0.017 * up.sqrt(), hex(0x8aa868));
        let cup = foot + Vec3::Y * stem;
        let pale = self.flower(hex(0x9ab060).lerp(hex(0xe0cc86), open));
        let r = 0.021 * up.sqrt();
        self.petals.lathe(cup, &[(r * 0.8, 0.0), (r, high * 0.15), (r * 0.95, high * 0.4), (r * 0.6, high * 0.7), (r * 0.25, high * 0.83), (0.0, high * 0.85)], pale, 16);
        // The skirt: pleats beside each other, green outside and red inside.
        const PLEATS: usize = 22;
        let (green, rim, red) = (self.flower(hex(0xa4bc74)), self.flower(hex(0x8a2a4a)), self.flower(hex(0x6a1230)));
        for i in 0..PLEATS {
            let a = i as f32 * TAU / PLEATS as f32;
            let pitch = mix(1.5, 0.72, open) - w * 0.5;
            let (long, wide) = (high * 0.47, mix(0.011, 0.031, open) * up.sqrt());
            let cut = Cut { wave: 0.1, ..cuts::of(cuts::PETAL, mix(-0.1, 0.9, open), 0.5, 9) };
            self.petals.leaf(cup + round(a, r * 0.85), a, pitch, long, wide, cut, |t, _| red.lerp(rim, smooth((t - 0.6) * 2.5)).lerp(green, (1.0 - open) * 0.9));
            self.petals.leaf(cup + round(a, r * 1.05) - Vec3::Y * 0.002, a, pitch - 0.05, long * 0.97, wide * 0.98, cut, |t, _| green.lerp(rim, smooth((t - 0.75) * 3.0) * open));
        }
        // Small leaves at its foot.
        for i in 0..5 {
            let grown = self.since(0.05 + i as f32 * 0.05, 0.3);
            if grown > 0.03 {
                self.leaf(foot + round(i as f32 * GOLDEN, 0.014), i as f32 * GOLDEN, 0.8, 0.085 * grown, 0.02 * grown, cuts::of(cuts::LANCE, 0.5, 0.3, 6), MID.colour(), FRESH.colour());
            }
        }
    }
}
