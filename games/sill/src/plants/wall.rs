//! What climbs, and has something to climb up near by: a wall, a fence, a post or the side of a shelf. It sends
//! a few shoots over to that, and they spread out on it as far up as there is room.

use super::{Cut, Grower, Look, Pile, Species, State, along, cuts};
use crate::{house::{Solid, cast}, shape::{Dice, Shape, hex, mix, smooth}};
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

/// Shoots that go up it, beside each other.
const LANES: usize = 7;
/// The highest that any gets, in metres over the soil, and the least that is worth climbing.
const HIGHEST: f32 = 2.1;
const LEAST: f32 = 0.25;

/// Something upright near a plant, seen from the foot of its pot, which is turned with it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Support {
    /// On it, level with the soil, and the way it faces.
    foot: Vec3,
    out: Vec3,
    /// How far to the side each shoot goes, and how high it can.
    lanes: [(f32, f32); LANES],
}

impl Support {
    /// The nearest that a plant at a place could climb. `soil` is the height of its soil over the foot of its pot.
    pub fn near<'a>(solids: impl Iterator<Item = &'a Solid> + Clone, at: Vec3, turn: f32, soil: f32) -> Option<Self> {
        /// Metres to the side that the outermost shoots go.
        const WIDE: f32 = 0.5;
        /// From the stem to the wall.
        const FAR: f32 = 0.42;
        const INSIDE: f32 = 0.02;
        let from = at + Vec3::Y * soil;
        let (_, s) = solids.clone().filter(|s| !s.flat && s.lo.y < from.y + 0.06 && s.hi.y > from.y + LEAST + 0.05).filter_map(|s| {
            let off = (from - from.clamp(s.lo, s.hi)).with_y(0.0);
            (off.length() > 0.01 && off.length() < FAR).then_some((off.length(), s))
        }).min_by(|a, b| a.0.total_cmp(&b.0))?;
        let off = (from - from.clamp(s.lo, s.hi)).with_y(0.0);
        let out = if off.x.abs() > off.z.abs() { Vec3::X * off.x.signum() } else { Vec3::Z * off.z.signum() };
        let side = Vec3::new(-out.z, 0.0, out.x);
        // (Only what is over them is in their way.)
        let about: Vec<Solid> = solids.filter(|x| x.hi.y > from.y && x.lo.y < from.y + HIGHEST && from.clamp(x.lo, x.hi).with_y(0.0).distance(from.with_y(0.0)) < WIDE * 2.0).copied().collect();
        let foot = from.clamp(s.lo, s.hi).with_y(from.y);
        let ends = [s.lo, s.hi].map(|p| (p - foot).dot(side));
        let (left, right) = (ends[0].min(ends[1]) + INSIDE, ends[0].max(ends[1]) - INSIDE);
        let lanes = std::array::from_fn(|i| {
            let aside = (mix(-WIDE, WIDE, i as f32 / (LANES - 1) as f32)).clamp(left.min(0.0), right.max(0.0));
            let here = foot + side * aside + out * INSIDE;
            let free = cast(&about, here + Vec3::Y * 0.04, Vec3::Y, HIGHEST).map_or(HIGHEST, |h| h.at.y - from.y);
            (aside, free.min(s.hi.y - from.y).min(HIGHEST) - 0.03)
        });
        let back = Quat::from_rotation_y(turn).inverse();
        Some(Self { foot: back * (foot - at), out: back * out, lanes })
    }
}

/// How what climbs up a wall looks there.
struct Shoot {
    stem: u32,
    /// Metres from leaf to leaf, how long one is, and half its width as a part of that.
    apart: f32,
    long: f32,
    wide: f32,
    outline: fn(f32) -> f32,
    young: u32,
    old: u32,
    /// Flowers, if it has any: their colour, that of their middle, petals, size, and one for how many leaves.
    bloom: Option<(u32, u32, usize, f32, usize)>,
}

impl Species {
    /// Whether it grows up whatever upright thing stands near it.
    pub fn climbs(self) -> bool {
        self.shoot().is_some()
    }

    fn shoot(self) -> Option<Shoot> {
        let plain = Shoot { stem: 0x7a8a4a, apart: 0.040, long: 0.085, wide: 0.42, outline: cuts::HEART, young: 0x8fbf4a, old: 0x3f7a2e, bloom: None };
        Some(match self {
            Species::Ivy => Shoot { stem: 0x7a6a48, apart: 0.030, long: 0.074, wide: 0.5, outline: cuts::TOOTHED, young: 0x7fb04a, old: 0x24562e, bloom: None },
            Species::GlacierIvy => Shoot { stem: 0x7a6a48, apart: 0.030, long: 0.070, wide: 0.5, outline: cuts::TOOTHED, young: 0xdfe6cc, old: 0x6f9478, bloom: None },
            Species::MorningGlory => Shoot { bloom: Some((0x4a62d8, 0xf2f2fa, 5, 0.034, 5)), ..plain },
            Species::Jasmine => Shoot { stem: 0x6f7a48, apart: 0.029, long: 0.062, wide: 0.27, outline: cuts::LANCE, young: 0x4c8a2c, old: 0x2a5f2b, bloom: Some((0xfbfaf4, 0xf0e6b0, 5, 0.017, 2)) },
            Species::Clematis => Shoot { stem: 0x8a7a52, apart: 0.036, long: 0.074, wide: 0.3, outline: cuts::OVAL, bloom: Some((0x7a4ac0, 0xf0ecc0, 7, 0.04, 5)), ..plain },
            Species::PassionFlower => Shoot { long: 0.096, wide: 0.24, outline: cuts::LANCE, bloom: Some((0xe8e6f4, 0x5a4ac8, 10, 0.034, 6)), ..plain },
            Species::Pothos => Shoot { apart: 0.054, long: 0.132, wide: 0.4, young: 0x8dbb42, ..plain },
            Species::MarbleQueen => Shoot { apart: 0.054, long: 0.124, wide: 0.4, young: 0xe6e8c4, old: 0x7fa45c, ..plain },
            Species::Philodendron => Shoot { apart: 0.050, long: 0.116, wide: 0.44, old: 0x2f6a30, ..plain },
            Species::TricolorHoya => Shoot { apart: 0.043, long: 0.085, wide: 0.28, outline: cuts::OVAL, young: 0xe8b4b4, old: 0x5f8a50, ..plain },
            Species::Cucumber => Shoot { apart: 0.061, long: 0.132, wide: 0.48, outline: cuts::TOOTHED, bloom: Some((0xf2c92e, 0xd89a1a, 5, 0.022, 4)), ..plain },
            Species::Grape => Shoot { stem: 0x7a5c40, apart: 0.058, long: 0.120, wide: 0.5, outline: cuts::TOOTHED, ..plain },
            Species::Bougainvillea => Shoot { stem: 0x7a664c, apart: 0.030, long: 0.060, wide: 0.34, outline: cuts::OVAL, bloom: Some((0xd41e84, 0xfaf4d8, 3, 0.030, 1)), ..plain },
            Species::Wisteria => Shoot { stem: 0x7f7262, apart: 0.030, long: 0.078, wide: 0.24, outline: cuts::LANCE, young: 0xa0c85a, bloom: Some((0x9a82d8, 0xf4f0c8, 5, 0.030, 2)), ..plain },
            _ => return None,
        })
    }
}

/// The shoots on the wall, for one that climbs and is old enough.
pub(super) fn up(s: &State, pile: &mut Pile) {
    let (Some(on), Some(shoot)) = (s.on, s.species.shoot()) else { return };
    let mut g = Grower { s, leaves: Shape::default(), stems: Shape::default(), petals: Shape::default(), fruit: Shape::default(), dice: Dice::new(s.seed.wrapping_mul(104_729).wrapping_add(31)) };
    for lane in 0..LANES {
        g.shoot_up(&on, lane, &shoot);
    }
    for (look, shape) in [(Look::Leaf, g.leaves), (Look::Stem, g.stems), (Look::Petal, g.petals)] {
        if !shape.pos.is_empty() {
            pile.entry(look).or_default().join(shape);
        }
    }
}

impl Grower<'_> {
    fn shoot_up(&mut self, on: &Support, lane: usize, l: &Shoot) {
        /// Clear of the wall, and from point to point.
        const CLEAR: f32 = 0.007;
        const STEP: f32 = 0.05;
        // The middle ones are first.
        let late = (lane as f32 - (LANES / 2) as f32).abs() * 0.7;
        let grown = self.since(0.2 + late * 0.05, 0.75);
        let (aside, top) = on.lanes[lane];
        let high = top * (0.82 + 0.18 * self.dice.roll()) * grown;
        let phase = self.dice.roll() * TAU;
        if high < 0.03 || top < LEAST {
            return;
        }
        let side = Vec3::new(-on.out.z, 0.0, on.out.x);
        let start = self.at(0.0, 0.003, 0.0) + on.foot.with_y(0.0).normalize_or_zero() * 0.012;
        // Over to it first, a little upward, and then up.
        let meets = on.foot.with_y(self.s.soil + 0.05) + side * aside * 0.3 + on.out * CLEAR;
        let mut line: Vec<Vec3> = (0..=4).map(|i| i as f32 / 4.0).map(|t| start.lerp(meets, t) + Vec3::Y * (t * std::f32::consts::PI).sin() * 0.03).collect();
        let many = (high / STEP).ceil().max(1.0) as usize;
        // (On a narrow post there is no room to wander.)
        let sway = (aside.abs() * 0.3).clamp(0.004, 0.05);
        for i in 1..=many {
            let t = i as f32 / many as f32;
            let y = 0.05 + high * t;
            let over = aside * mix(0.3, 1.0, smooth(y / 0.7)) + (y * 7.0 + phase).sin() * sway;
            line.push(on.foot.with_y(self.s.soil + y.min(top)) + side * over + on.out * CLEAR);
        }
        let stout = 0.002 + 0.0026 * grown;
        self.stem(&line, 5, |t| stout * (1.15 - t), hex(l.stem));
        let long = line.len() as f32 * STEP;
        let leaves = (long / l.apart) as usize;
        let facing = on.out.z.atan2(on.out.x);
        for i in 0..leaves {
            let t = (i as f32 + 0.6) / leaves as f32;
            // The newest are at the tip.
            let old = ((1.0 - t) * high / 0.25).clamp(0.12, 1.0);
            let (r, turn) = (self.dice.roll(), if i % 2 == 0 { 1.0 } else { -1.0 } * (0.35 + 0.75 * self.dice.roll()));
            let size = l.long * old.sqrt() * (0.75 + 0.5 * r);
            let foot = along(&line, t) + on.out * (0.006 + 0.014 * self.dice.roll());
            // (Tiled like a roof: each hangs down over the one below, a little away from the wall.)
            self.leaf(foot, facing + turn, -0.75 + r * 0.5, size, size * l.wide, Cut { sweep: -0.03, ..cuts::of(l.outline, 0.35, 0.16, 3) }, hex(l.young), hex(l.young).lerp(hex(l.old), old));
            let Some((colour, middle, petals, big, each)) = l.bloom else { continue };
            let open = self.since(0.72 + 0.2 * t, 0.08);
            if open > 0.05 && i % each == 1 {
                let out = (on.out + side * turn * 0.5 + Vec3::Y * 0.3).normalize();
                self.blossom(foot + out * 0.025, out, open, big * open, petals, colour, middle);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plants::{PotKind, plant};

    fn wall(lo: Vec3, hi: Vec3) -> Solid {
        Solid { lo, hi, colour: Vec3::ONE, flat: false, shades: true }
    }

    fn ivy(on: Option<Support>, age: f32) -> Pile {
        plant(&State { species: Species::Ivy, age, seed: 5, wilt: 0.0, leggy: 0.0, dead: false, soil: 0.13, rim: 0.15, wide: 0.08, toward: Vec3::X, ground: &|_| 0.0, spread: 1.0, trunk: 0.0, over: 0.0, brown: 0.0, on })
    }

    fn highest(pile: &Pile) -> f32 {
        pile.values().flat_map(|s| &s.pos).map(|p| p[1]).fold(0.0, f32::max)
    }

    #[test]
    fn it_grows_up_what_is_near_and_not_through_it() {
        let solids = [wall(Vec3::new(-2.0, 0.0, -0.4), Vec3::new(2.0, 2.6, -0.2))];
        let soil = PotKind::Terracotta.soil_height(1.0);
        let on = Support::near(solids.iter(), Vec3::ZERO, 0.0, soil).expect("a wall");
        let (free, young, old) = (ivy(None, 1.0), ivy(Some(on), 0.4), ivy(Some(on), 1.0));
        assert!(highest(&free) < 0.5 && highest(&young) > 0.4 && highest(&old) > 1.6, "{} {} {}", highest(&free), highest(&young), highest(&old));
        assert!(old.values().flat_map(|s| &s.pos).filter(|p| p[1] > 0.5).all(|p| p[2] > -0.22 && p[2] < 0.0), "on it, and not in it");
        // However the pot is turned, it finds the same wall.
        let turned = Support::near(solids.iter(), Vec3::ZERO, 1.2, soil).expect("still there");
        assert!((Quat::from_rotation_y(1.2) * turned.out).distance(Vec3::Z) < 0.001);
        // Too far away, too low, or nothing for what does not climb.
        assert!(Support::near(solids.iter(), Vec3::Z * 0.6, 0.0, soil).is_none());
        assert!(Support::near([wall(Vec3::new(-1.0, 0.0, -0.4), Vec3::new(1.0, 0.3, -0.2))].iter(), Vec3::ZERO, 0.0, soil).is_none());
        assert!(Species::Ivy.climbs() && !Species::Basil.climbs());
    }

    #[test]
    fn it_stops_under_what_is_over_it() {
        let solids = [wall(Vec3::new(-2.0, 0.0, -0.4), Vec3::new(2.0, 2.6, -0.2)), wall(Vec3::new(-1.0, 1.0, -0.2), Vec3::new(1.0, 1.04, 0.1))];
        let on = Support::near(solids.iter(), Vec3::ZERO, 0.0, 0.13).expect("a wall");
        assert!(highest(&ivy(Some(on), 1.0)) < 1.0);
    }
}
