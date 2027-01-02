//! What shovel, shears, cuttings and the filling of jars look like, and how untidy a plant gets.

use super::{Gear, HEAD_START};
use crate::{
    ails,
    house::House,
    play::{Plant, Pot},
    plants::{self, Medium, Pile, PotKind, Species, Support},
    shape::{Cut, Dice, Look, Shape, curve, hex, mix},
    soils::Mix,
};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const STEEL: u32 = 0xb9bec0;
const ASH: u32 = 0x9c6b3e;
const GRIP: u32 = 0xb5452f;

fn oval(t: f32) -> f32 {
    (std::f32::consts::PI * t.powf(0.7)).sin().max(0.0).powf(0.8)
}

impl Gear {
    /// Standing upright, its handle below.
    pub fn pile(self) -> Pile {
        let v = Vec3::new;
        let (mut grip, mut steel) = (Shape::default(), Shape::default());
        match self {
            Gear::Shovel => {
                grip.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.012, 0.004), (0.015, 0.03), (0.011, 0.06), (0.014, 0.1), (0.01, 0.115), (0.0, 0.118)], hex(ASH), 20);
                steel.tube(&curve(&[v(0.0, 0.115, 0.0), v(0.0, 0.14, 0.01), v(0.0, 0.16, 0.014)], 5), 10, None, |_| 0.0055, |_| hex(STEEL));
                // Long and narrow, with a point, to go down beside the roots. Seen from both sides.
                let blade = Cut { droop: 0.08, fold: 0.55, pieces: 16, ..Cut::new(|t| if t < 0.45 { 0.92 + 0.18 * t } else { (1.0 - ((t - 0.45) / 0.55).powi(3)).max(0.0) }) };
                steel.leaf(v(0.0, 0.155, 0.014), FRAC_PI_2, FRAC_PI_2, 0.16, 0.028, blade, |_, _| hex(STEEL));
                steel.leaf(v(0.0, 0.155, 0.0155), -FRAC_PI_2, FRAC_PI_2, 0.16, 0.028, Cut { droop: -0.08, fold: -0.55, ..blade }, |_, _| hex(STEEL));
                Pile::from([(Look::Wood, grip), (Look::Metal, steel)])
            }
            Gear::Shears => {
                const PIVOT: f32 = 0.125;
                for side in [-1.0, 1.0] {
                    grip.tube(&curve(&[v(side * 0.03, 0.0, 0.0), v(side * 0.034, 0.05, 0.0), v(side * 0.014, 0.1, 0.0), v(0.0, PIVOT, side * 0.002)], 6), 12, None, |t| 0.0085 - 0.003 * t, |_| hex(GRIP));
                    steel.plank([v(-side * 0.002, PIVOT - 0.01, side * 0.002), v(-side * 0.016, PIVOT + 0.075, side * 0.002)], Vec3::X * 0.016, Vec3::Z * 0.0025, hex(STEEL));
                }
                steel.ball(v(0.0, PIVOT, 0.0), 0.008, hex(0x8a8c8e), 12, 0.8);
                Pile::from([(Look::Paint, grip), (Look::Metal, steel)])
            }
            Gear::Hands => glove(),
            Gear::Rake => {
                // A long handle, and a head of bent teeth that spread like a fan.
                const NECK: f32 = 0.34;
                const TEETH: usize = 7;
                grip.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.011, 0.004), (0.0125, 0.03), (0.0095, 0.12), (0.0095, NECK - 0.03), (0.0, NECK - 0.02)], hex(ASH), 20);
                steel.lathe(Vec3::ZERO, &[(0.0105, NECK - 0.07), (0.0125, NECK - 0.06), (0.011, NECK), (0.0, NECK + 0.004)], hex(GRIP), 18);
                for i in 0..TEETH {
                    let side = i as f32 / (TEETH - 1) as f32 * 2.0 - 1.0;
                    let end = v(side * 0.085, NECK + 0.125 - side * side * 0.018, 0.0);
                    steel.tube(&curve(&[v(side * 0.005, NECK - 0.01, 0.0), v(side * 0.05, NECK + 0.07, 0.0), end, end + v(side * 0.004, 0.012, -0.014), end + v(side * 0.005, 0.004, -0.042)], 5), 8, None, |t| 0.0032 - 0.0012 * t, |_| hex(STEEL));
                }
                // The bar that holds them together.
                steel.tube(&curve(&[v(-0.058, NECK + 0.078, 0.0), v(0.0, NECK + 0.088, 0.0), v(0.058, NECK + 0.078, 0.0)], 6), 8, None, |_| 0.0032, |_| hex(STEEL));
                Pile::from([(Look::Wood, grip), (Look::Metal, steel)])
            }
        }
    }
}

/// A gardener's glove, held up.
fn glove() -> Pile {
    let v = Vec3::new;
    let (leather, cuff) = (hex(0xc79a62), hex(0x5e7f78));
    let mut glove = Shape::default();
    glove.block(v(-0.042, -0.045, -0.014), v(0.042, 0.045, 0.014), leather, 0.013, true);
    for (i, long) in [0.062, 0.074, 0.07, 0.054].into_iter().enumerate() {
        let x = -0.031 + i as f32 * 0.0207;
        let lean = (i as f32 - 1.5) * 0.006;
        glove.tube(&[v(x, 0.035, 0.0), v(x + lean * 0.5, 0.04 + long * 0.5, 0.002), v(x + lean, 0.04 + long, 0.006)], 12, None, |_| 0.0098, |_| leather);
        glove.ball(v(x + lean, 0.04 + long, 0.006), 0.0098, leather, 12, 1.0);
    }
    glove.tube(&[v(-0.03, -0.025, 0.0), v(-0.058, 0.0, 0.006), v(-0.07, 0.03, 0.012)], 12, None, |_| 0.0115, |_| leather);
    glove.ball(v(-0.07, 0.03, 0.012), 0.0115, leather, 12, 1.0);
    let mut wrist = Shape::default();
    wrist.block(v(-0.046, -0.085, -0.018), v(0.046, -0.038, 0.018), cuff, 0.015, true);
    Pile::from([(Look::Cloth, glove), (Look::Petal, wrist)])
}

/// The plant in a pot that stands there, turned so.
pub fn grown_in(pot: &Pot, x: &Plant, at: Vec3, turn: f32, house: &House, on: Option<Support>) -> Pile {
    /// What grows at the foot of a tree keeps close to it, as if it were still in a pot.
    const TRUNK: f32 = 0.12;
    let high = pot.kind.soil_height(pot.soil);
    let about = Quat::from_rotation_y(turn);
    let ground = |q: Vec3| crate::house::cast(&house.solids, at + about * q + Vec3::Y * 0.02, Vec3::NEG_Y, 3.0).map_or(-3.0, |h| h.at.y - at.y);
    let mut pile = plants::plant(&plants::State { species: x.species, age: x.age, seed: x.seed, wilt: pot.wilt(), leggy: x.leggy, dead: x.dead, soil: high, rim: pot.kind.def().height, wide: if pot.kind == PotKind::Tree { TRUNK } else { pot.kind.inside(high) }, spread: x.species.spreads(pot.kind, x.age), trunk: x.species.trunk(pot.kind, x.age), over: x.over, brown: pot.brown(), on, toward: about.inverse() * pot.toward, ground: &ground });
    match (pot.kind.medium(), x.young) {
        (Medium::Water, y) => pile.entry(Look::Petal).or_default().join(roots(y.map_or(1.0, |y| y.far), high, x.seed)),
        (Medium::Gel, y) => {
            /// What is free in the jar over the jelly.
            const FREE: f32 = 0.7;
            // (Several are seen when half of the time has gone by.)
            let n = y.map_or(1, |y| if y.far < 0.4 { 1 } else { y.left });
            pile = plantlets(&pile, n, high, pot.kind.inside(high) * 0.9, pot.kind.def().height * FREE);
        }
        _ => {}
    }
    if x.weeds > 0.1 {
        weeds(&mut pile, x.weeds, x.seed, high);
    }
    ails::mark(&mut pile, x.sick, x.guard, x.seed, high, pot.kind.inside(high));
    pile
}

/// Any cutting, as it is held: a stem with a few leaves. (Which one it is, its name says.)
pub fn sprig() -> Pile {
    let (mut stem, mut leaves) = (Shape::default(), Shape::default());
    let line = curve(&[Vec3::ZERO, Vec3::new(0.004, 0.06, 0.0), Vec3::new(-0.003, 0.13, 0.0)], 6);
    stem.tube(&line, 8, None, |t| 0.0032 - 0.0014 * t, |_| hex(0x7f9a4f));
    for i in 0..6 {
        let t = i as f32 / 5.0;
        leaves.leaf(Vec3::new(0.0, 0.055 + t * 0.072, 0.0), i as f32 * 2.4, 0.35 + t * 0.7, 0.06 - t * 0.02, 0.016 - t * 0.004, Cut { droop: 0.3, fold: 0.15, pieces: 10, ..Cut::new(oval) }, |t, _| hex(0x5b8f3c).lerp(hex(0x8db95a), t));
    }
    Pile::from([(Look::Stem, stem), (Look::Leaf, leaves)])
}

/// A cutting of its own kind, for its picture.
pub fn cutting(species: Species) -> Pile {
    let ground = |_: Vec3| -1.0;
    plants::plant(&plants::State { species, age: HEAD_START + 0.1, seed: 5, wilt: 0.0, leggy: 0.0, brown: 0.0, on: None, dead: false, soil: 0.0, rim: 0.0, wide: 0.06, toward: Vec3::Z, ground: &ground, spread: 1.0, trunk: 0.0, over: 0.0 })
}

/// What a pot or a jar is filled with.
pub fn filling(kind: PotKind, full: f32, wet: f32, mix: Mix, seed: u32) -> Pile {
    /// How high the water stands in a jar that is full of it, as a part of the jar.
    const UP_TO: f32 = 0.74;
    let inside = kind.def().radius - 0.0035;
    match kind.medium() {
        // (A ball of roots is soil all through.)
        Medium::Soil if kind == PotKind::Ball => Pile::new(),
        Medium::Soil => Pile::from([(Look::Soil, plants::soil(kind, full, wet, mix, seed))]),
        Medium::Water => {
            let high = 0.008 + wet.clamp(0.0, 1.0) * UP_TO * kind.def().height * 0.82;
            let mut water = Shape::default();
            water.lathe(Vec3::ZERO, &[(0.0, 0.008), (inside, 0.01), (inside, high), (0.0, high)], hex(0x7fb4c4), 36);
            Pile::from([(Look::Glass, water)])
        }
        Medium::Gel => {
            let mut jelly = Shape::default();
            jelly.lathe(Vec3::ZERO, &[(0.0, 0.007), (inside, 0.008), (inside, kind.soil_height(1.0)), (0.0, kind.soil_height(1.0))], hex(0xe6dcae), 36);
            Pile::from([(Look::Petal, jelly)])
        }
    }
}

/// Roots in a jar of water, which hang down from the foot of a cutting.
pub fn roots(far: f32, high: f32, seed: u32) -> Shape {
    const MOST: f32 = 9.0;
    let (mut out, mut dice) = (Shape::default(), Dice::new(seed));
    let foot = Vec3::Y * high;
    // The stem goes on into the water.
    let end = Vec3::Y * (high * 0.5);
    out.tube(&[foot, end], 8, None, |_| 0.0024, |_| hex(0x86a15a));
    for i in 0..(MOST * far).ceil() as usize {
        let (s, c) = (i as f32 * 2.4).sin_cos();
        let (wide, deep) = (0.012 + dice.roll() * 0.018, high * 0.38 * (0.4 + 0.6 * far));
        let from = end + Vec3::Y * dice.roll() * 0.015;
        out.tube(&curve(&[from, from + Vec3::new(c * wide, -deep * 0.35, s * wide), from + Vec3::new(c * wide * 0.8, -deep, s * wide * 1.2)], 5), 5, None, |t| 0.0009 - 0.0005 * t, |_| hex(0xf3ecd8));
    }
    out
}

/// The same plant several times and small, as in a culture jar.
pub fn plantlets(one: &Pile, n: u8, high: f32, room: f32, tall: f32) -> Pile {
    let tops = one.values().flat_map(|s| &s.pos).fold(Vec2::splat(1e-3), |m, p| Vec2::new(m.x.max(p[0].hypot(p[2])), m.y.max(p[1] - high)));
    let apart = if n > 1 { room * 0.45 } else { 0.0 };
    let by = ((room - apart) / tops.x).min(tall / tops.y).min(1.0);
    let mut all = Pile::new();
    for i in 0..n {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        for (look, shape) in one {
            let mut shape = shape.clone();
            for p in &mut shape.pos {
                *p = [p[0] * by + c * apart, (p[1] - high) * by + high, p[2] * by + s * apart];
            }
            all.entry(*look).or_default().join(shape);
        }
    }
    all
}

/// Weeds in the earth around a plant: tufts of grass, and flat stars of toothed leaves, some with a yellow flower.
pub fn weeds(pile: &mut Pile, much: f32, seed: u32, soil: f32) {
    const TUFTS: usize = 9;
    /// Metres from the plant.
    const NEAR: f32 = 0.05;
    const FAR: f32 = 0.19;
    let mut dice = Dice::new(seed.wrapping_add(401));
    let (mut leaves, mut petals) = (Shape::default(), Shape::default());
    for i in 0..TUFTS {
        let (yaw, far, size) = (i as f32 * 2.4 + dice.roll(), mix(NEAR, FAR, dice.roll().sqrt()), (0.6 + 0.6 * dice.roll()) * much);
        // (They come one after the other.)
        if i as f32 / TUFTS as f32 > much {
            continue;
        }
        let at = Vec3::new(yaw.cos() * far, soil, yaw.sin() * far);
        if i % 3 == 0 {
            for k in 0..8 {
                let turn = k as f32 * 0.785 + dice.roll() * 0.3;
                leaves.leaf(at, turn, 0.35, 0.055 * size, 0.011 * size, Cut { droop: 0.5, fold: 0.1, pieces: 5, ..Cut::new(|t| oval(t) * (0.7 + 0.3 * (t * 26.0).cos())) }, |t, _| hex(0x5f7a34).lerp(hex(0x3f5a26), t));
            }
            if much > 0.8 {
                for k in 0..10 {
                    petals.leaf(at + Vec3::Y * 0.045 * size, k as f32 * 0.628, 0.5, 0.012 * size, 0.0035 * size, Cut { pieces: 3, ..Cut::new(oval) }, |_, _| hex(0xf2c62a));
                }
                leaves.tube(&[at, at + Vec3::Y * 0.046 * size], 5, None, |_| 0.0012, |_| hex(0x8a9a54));
            }
        } else {
            for _ in 0..7 {
                let long = (0.06 + 0.07 * dice.roll()) * size;
                leaves.leaf(at + Vec3::new(dice.roll() - 0.5, 0.0, dice.roll() - 0.5) * 0.02, dice.roll() * TAU, 1.25, long, 0.0028, Cut { droop: 1.1, pieces: 4, ..Cut::new(|t| 1.0 - t * t) }, |t, _| hex(0x6f8a3c).lerp(hex(0xa4b25a), t));
            }
        }
    }
    pile.entry(Look::Leaf).or_default().join(leaves);
    if !petals.pos.is_empty() {
        pile.entry(Look::Petal).or_default().join(petals);
    }
}

/// Long thin shoots all over a plant that nobody has trimmed, in the colours of its leaves.
pub fn untidy(pile: &mut Pile, over: f32, seed: u32, soil: f32) {
    const SHOOTS: usize = 13;
    let Some(leaf) = pile.get(&Look::Leaf).filter(|s| !s.pos.is_empty()) else { return };
    let green = leaf.col.iter().map(|c| Vec3::from_slice(&c[..3])).sum::<Vec3>() / leaf.col.len() as f32;
    let (wide, top) = leaf.pos.iter().fold((0.0_f32, soil), |(w, t), p| (w.max(p[0].hypot(p[2])), t.max(p[1])));
    let tall = (top - soil).max(0.06);
    let mut dice = Dice::new(seed.wrapping_add(77));
    let (mut stems, mut leaves) = (Shape::default(), Shape::default());
    for i in 0..SHOOTS {
        let yaw = i as f32 * 2.4 + dice.roll() * 0.6;
        let out = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let long = (0.45 + 0.55 * dice.roll()) * (wide.max(tall) * 0.75).clamp(0.08, 0.5) * over;
        let foot = Vec3::Y * (soil + tall * (0.45 + 0.45 * dice.roll())) + out * wide * 0.25;
        let line = curve(&[foot, foot + out * (wide * 0.35 + long * 0.4) + Vec3::Y * long * 0.7, foot + out * (wide * 0.5 + long) + Vec3::Y * long * 0.55], 6);
        stems.tube(&line, 6, None, |t| 0.0022 - 0.0013 * t, |_| green * 0.85);
        for k in 1..line.len() {
            let t = k as f32 / line.len() as f32;
            leaves.leaf(line[k], yaw + if k % 2 == 0 { 1.1 } else { -1.1 }, 0.3, (0.036 - 0.014 * t) * over.sqrt(), 0.010, Cut { droop: 0.35, fold: 0.1, pieces: 6, ..Cut::new(oval) }, |_, _| green);
        }
    }
    pile.entry(Look::Stem).or_default().join(stems);
    pile.entry(Look::Leaf).or_default().join(leaves);
}
