//! What the others in the house look like: a gardener dressed as they like, in pieces that move.

use crate::{outfit::{Build, Dye, Face, Hair, Hat, Outfit}, plants::Pile, shape::{Dice, Look, Shape, curve, hex}};
use glam::{Vec2, Vec3};

/// A piece, which turns about its own origin.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Piece {
    Trunk,
    Head,
    ArmLeft,
    ArmRight,
    LegLeft,
    LegRight,
}

impl Piece {
    pub const ALL: [Piece; 6] = [Piece::Trunk, Piece::Head, Piece::ArmLeft, Piece::ArmRight, Piece::LegLeft, Piece::LegRight];

    /// Where that origin is, on somebody who stands at nought and looks along -Z.
    pub fn at(self) -> Vec3 {
        match self {
            Piece::Trunk => Vec3::new(0.0, 0.86, 0.0),
            Piece::Head => Vec3::new(0.0, 1.46, 0.0),
            Piece::ArmLeft => Vec3::new(-0.205, 1.36, 0.0),
            Piece::ArmRight => Vec3::new(0.205, 1.36, 0.0),
            Piece::LegLeft => Vec3::new(-0.09, 0.88, 0.0),
            Piece::LegRight => Vec3::new(0.09, 0.88, 0.0),
        }
    }
}

/// The hand, from the shoulder of a hanging arm.
pub const HAND: Vec3 = Vec3::new(0.0, -0.56, -0.05);

/// What is behind the name of each seat. Seat nought is the host.
const SEATS: [u32; 4] = [0x4f7f6a, 0xa84f3a, 0x3f6a9a, 0xc9973a];

/// The colour of a seat, for a name over a head.
pub fn colour(seat: u8) -> Vec3 {
    hex(SEATS[seat as usize % SEATS.len()])
}

/// Thinner from front to back than it is wide.
fn flat(mut s: Shape, by: f32) -> Shape {
    for (p, n) in s.pos.iter_mut().zip(&mut s.nor) {
        p[2] *= by;
        let m = Vec3::new(n[0], n[1], n[2] / by).normalize_or(Vec3::Y);
        *n = m.to_array();
    }
    s
}

fn along(foot: Vec3, by: Vec3, s: &mut Shape) {
    for p in &mut s.pos {
        *p = (Vec3::from_array(*p) * by + foot).to_array();
    }
}

fn add(pile: &mut Pile, look: Look, s: Shape) {
    pile.entry(look).or_default().join(s);
}

/// The chest of a woman, before what is otherwise a plain front. Clothes over it go out as far.
fn bust(s: &mut Shape) {
    /// Metres that it comes forward, how high it is from the hips, how far from the middle, and how large.
    const OUT: f32 = 0.034;
    const HIGH: f32 = 0.355;
    const ASIDE: f32 = 0.062;
    const TALL: f32 = 0.066;
    const WIDE: f32 = 0.052;
    for (p, n) in s.pos.iter_mut().zip(&mut s.nor).filter(|(p, _)| p[2] < 0.0) {
        let (up, side) = ((p[1] - HIGH) / TALL, (p[0].abs() - ASIDE) / WIDE);
        let out = OUT * (-up * up - side * side).exp();
        let (by_x, by_y) = (out * -2.0 * side / WIDE * p[0].signum(), out * -2.0 * up / TALL);
        p[2] -= out;
        *n = Vec3::new(n[0] + by_x * n[2], n[1] + by_y * n[2], n[2]).normalize_or(Vec3::NEG_Z).to_array();
    }
}

/// One piece of somebody who is dressed so.
pub fn piece(which: Piece, o: &Outfit) -> Pile {
    let v = Vec3::new;
    let (shirt, trousers, skin, hair) = (hex(o.shirt.colour()), hex(o.trousers.colour()), hex(o.skin.colour()), hex(o.hair_colour.colour()));
    let female = o.build == Build::Female;
    // How thick arms and legs are.
    let slim = if female { 0.88 } else { 1.0 };
    let mut out = Pile::new();
    match which {
        Piece::Trunk => {
            let mut hips = Shape::default();
            let round: &[(f32, f32)] = if female { &[(0.0, -0.09), (0.12, -0.08), (0.176, -0.025), (0.174, 0.03), (0.15, 0.1)] } else { &[(0.0, -0.09), (0.11, -0.08), (0.165, -0.02), (0.165, 0.05), (0.15, 0.1)] };
            hips.lathe(Vec3::ZERO, round, trousers, 32);
            add(&mut out, Look::Cloth, flat(hips, 0.6));
            let mut chest = Shape::default();
            if female {
                // (More rings, for it has more of a shape.)
                let side = [v(0.186, 0.0, 0.0), v(0.172, 0.07, 0.0), v(0.144, 0.15, 0.0), v(0.138, 0.21, 0.0), v(0.156, 0.3, 0.0), v(0.172, 0.38, 0.0), v(0.18, 0.46, 0.0), v(0.166, 0.52, 0.0), v(0.115, 0.56, 0.0), v(0.062, 0.585, 0.0), v(0.055, 0.6, 0.0)];
                let round: Vec<(f32, f32)> = curve(&side, 4).iter().map(|p| (p.x, p.y)).collect();
                chest.lathe(Vec3::ZERO, &round, shirt, 64);
                chest = flat(chest, 0.66);
                bust(&mut chest);
            } else {
                chest.lathe(Vec3::ZERO, &[(0.176, 0.03), (0.168, 0.07), (0.158, 0.13), (0.16, 0.24), (0.19, 0.38), (0.2, 0.46), (0.185, 0.52), (0.13, 0.56), (0.07, 0.585), (0.062, 0.6)], shirt, 36);
                chest = flat(chest, 0.64);
            }
            add(&mut out, Look::Cloth, chest);
            // The apron, a little before the shirt, and the strap about the neck.
            let Some(apron) = o.apron.map(|d| hex(d.colour())) else { return out };
            let mut front = Shape::default();
            let wide = |y: f32| if y > 0.2 { 0.1 } else { 0.15 };
            for k in 0..12 {
                let y = -0.3 + k as f32 * 0.06;
                let out = |x: f32, y: f32| -(0.116 + (0.024 * ((y + 0.3) / 0.7)).max(0.0) - x * x * 1.7);
                for j in 0..8 {
                    let x = |j: usize, w: f32| (j as f32 / 4.0 - 1.0) * w;
                    let (a, b) = (wide(y), wide(y + 0.06));
                    let corners = [(x(j, a), y), (x(j + 1, a), y), (x(j + 1, b), y + 0.06), (x(j, b), y + 0.06)];
                    let at: Vec<u32> = corners.iter().map(|(x, y)| front.point(v(*x, *y, out(*x, *y)), v(x * 3.0, 0.0, -1.0).normalize_or(Vec3::NEG_Z), Vec2::new(*x, *y), Vec3::X, apron)).collect();
                    front.quad(at[1], at[0], at[3], at[2]);
                    front.quad(at[0], at[1], at[2], at[3]);
                }
            }
            for side in [-1.0, 1.0] {
                front.tube(&[v(side * 0.09, 0.41, -0.137), v(side * 0.088, 0.5, -0.128), v(side * 0.084, 0.555, -0.085), v(side * 0.08, 0.584, -0.02), v(side * 0.078, 0.578, 0.03)], 8, Some(0.35), |_| 0.013, |_| apron);
            }
            if female {
                bust(&mut front);
            }
            add(&mut out, Look::Cloth, front);
        }
        Piece::Head => {
            let mut head = Shape::default();
            head.lathe(Vec3::ZERO, &[(0.05, -0.06), (0.048, 0.0), (0.05, 0.05)], skin, 20);
            let mut skull = Shape::default();
            skull.ball(Vec3::ZERO, 0.092, skin, 28, 1.0);
            along(v(0.0, 0.125, -0.012), v(0.92, 1.28, 1.05), &mut skull);
            // A narrow chin, or a broad one.
            for p in &mut skull.pos {
                let low = ((0.115 - p[1]) / 0.1).clamp(0.0, 1.0);
                p[0] *= 1.0 + low * if female { -0.16 } else { 0.1 };
            }
            add(&mut out, Look::Petal, head);
            add(&mut out, Look::Petal, skull);
            let mut face = Shape::default();
            let mut nose = Shape::default();
            nose.ball(Vec3::ZERO, 0.015, skin, 12, 1.0);
            along(v(0.0, 0.112, -0.112), v(0.85, 1.5, 1.1), &mut nose);
            add(&mut out, Look::Petal, nose);
            for side in [-1.0, 1.0] {
                face.ball(v(side * 0.032, 0.137, -0.094), 0.011, hex(0xf4efe6), 14, 1.0);
                face.ball(v(side * 0.032, 0.137, -0.102), 0.0055, hex(0x2a1c14), 10, 1.0);
                face.tube(&[v(side * 0.017, 0.157, -0.103), v(side * 0.034, 0.163, -0.1), v(side * 0.05, 0.157, -0.09)], 6, None, |_| if female { 0.0024 } else { 0.0042 }, |_| hair);
                if female {
                    // Lashes, out over the corner of the eye.
                    face.tube(&[v(side * 0.021, 0.144, -0.103), v(side * 0.032, 0.1487, -0.1035), v(side * 0.043, 0.1455, -0.099), v(side * 0.05, 0.149, -0.093)], 6, None, |_| 0.0016, |_| hex(0x1c1614));
                }
            }
            let (lips, full) = if female { (hex(0xb04a50), 0.005) } else { (hex(0x8a4038), 0.0035) };
            face.tube(&[v(-0.024, 0.073, -0.093), v(0.0, 0.066, -0.1), v(0.024, 0.073, -0.093)], 6, None, |t| full * (0.55 + 0.45 * (t * std::f32::consts::PI).sin()), |_| lips);
            add(&mut out, Look::Paint, face);
            on_the_face(&mut out, o.face, hair);
            hair_of(&mut out, o.hair, hair);
            hat_of(&mut out, o.hat, hex(o.hat_colour.colour()));
        }
        Piece::ArmLeft | Piece::ArmRight => {
            let mut sleeve = Shape::default();
            // (Narrower shoulders: the arm begins nearer to the middle, and hangs to the same place.)
            let inward = if !female { 0.0 } else if which == Piece::ArmLeft { 0.016 } else { -0.016 };
            sleeve.ball(v(inward, -0.012, 0.0), 0.056 * slim, shirt, 18, 1.0);
            sleeve.tube(&[v(inward, 0.0, 0.0), v(inward * 0.5, -0.14, 0.004), v(0.0, -0.27, 0.0)], 16, None, |t| (0.052 - 0.008 * t) * slim, |_| shirt);
            sleeve.tube(&[v(0.0, -0.25, 0.001), v(0.0, -0.275, -0.001)], 16, None, |_| 0.05 * slim, |_| shirt);
            add(&mut out, Look::Cloth, sleeve);
            let mut arm = Shape::default();
            arm.tube(&[v(0.0, -0.24, 0.0), v(0.0, -0.32, -0.006), v(0.0, -0.42, -0.026), v(0.0, -0.55, -0.049)], 14, None, |t| (0.038 - 0.013 * t) * slim, |_| skin);
            arm.ball(HAND, 0.036 * slim, skin, 16, 1.15);
            add(&mut out, Look::Petal, arm);
        }
        Piece::LegLeft | Piece::LegRight => {
            let mut leg = Shape::default();
            leg.tube(&[v(0.0, 0.02, 0.0), v(0.0, -0.2, -0.004), v(0.0, -0.42, -0.008), v(0.0, -0.62, 0.004), v(0.0, -0.76, 0.01)], 18, None, |t| (0.082 - 0.022 * t) * if female { 0.94 + 0.06 * (t * 1.6).min(1.0) } else { 1.0 }, |_| trousers);
            add(&mut out, Look::Cloth, leg);
            let boot = hex(o.boots.colour());
            let mut boots = Shape::default();
            boots.lathe(v(0.0, -0.88, 0.01), &[(0.05, 0.03), (0.056, 0.1), (0.066, 0.26), (0.07, 0.262), (0.07, 0.25)], boot, 20);
            boots.block(v(-0.048, -0.878, -0.15), v(0.048, -0.80, 0.065), boot, 0.035, true);
            boots.block(v(-0.05, -0.88, -0.153), v(0.05, -0.862, 0.068), boot * 0.5, 0.004, false);
            add(&mut out, Look::Glaze, boots);
        }
    }
    out
}

/// A ball drawn out to another shape.
fn lump(at: Vec3, by: Vec3, colour: Vec3) -> Shape {
    let mut s = Shape::default();
    s.ball(Vec3::ZERO, 1.0, colour, 22, 1.0);
    for (p, n) in s.pos.iter_mut().zip(&mut s.nor) {
        *p = (Vec3::from_array(*p) * by + at).to_array();
        *n = (Vec3::from_array(*n) / by).normalize_or(Vec3::Y).to_array();
    }
    s
}

/// How hair shines on the face of somebody, and glass.
fn on_the_face(out: &mut Pile, face: Face, hair: Vec3) {
    let v = Vec3::new;
    let (mut skin_deep, mut glass) = (Shape::default(), Shape::default());
    if face == Face::Freckles {
        let mut dice = Dice::new(41);
        for i in 0..16 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let at = v(side * (0.018 + dice.roll() * 0.036), 0.098 + dice.roll() * 0.024, 0.0);
            // (As far out as the skull is there.)
            let out = (1.0 - (at.x / 0.0846).powi(2) - ((at.y - 0.125) / 0.1178).powi(2)).max(0.0).sqrt() * 0.0966 + 0.012;
            skin_deep.ball(at.with_z(-out), 0.0021, hex(0x8a4a2a), 6, 1.0);
        }
    }
    if matches!(face, Face::Glasses | Face::Sunglasses | Face::BeardAndGlasses) {
        let rim = hex(0x26221f);
        for side in [-1.0, 1.0] {
            let middle = v(side * 0.034, 0.136, -0.113);
            let ring: Vec<Vec3> = (0..=20).map(|i| (i as f32 / 20.0 * std::f32::consts::TAU).sin_cos()).map(|(s, c)| middle + v(c * 0.024, s * 0.02, side * c * 0.006)).collect();
            glass.tube(&ring, 6, None, |_| 0.0022, |_| rim);
            glass.tube(&[v(side * 0.058, 0.14, -0.107), v(side * 0.084, 0.142, -0.06), v(side * 0.09, 0.138, 0.0)], 6, None, |_| 0.002, |_| rim);
            if face == Face::Sunglasses {
                glass.join(lump(middle, v(0.0235, 0.0195, 0.003), hex(0x15181c)));
            }
        }
        glass.tube(&[v(-0.011, 0.139, -0.115), v(0.0, 0.142, -0.119), v(0.011, 0.139, -0.115)], 6, None, |_| 0.002, |_| rim);
    }
    if matches!(face, Face::Beard | Face::BeardAndGlasses) {
        let mut beard = lump(v(0.0, 0.056, -0.028), v(0.076, 0.07, 0.08), hair);
        beard.join(lump(v(0.0, 0.01, -0.06), v(0.045, 0.045, 0.04), hair));
        add(out, Look::Cloth, beard);
        skin_deep.tube(&[v(-0.02, 0.071, -0.105), v(0.0, 0.066, -0.109), v(0.02, 0.071, -0.105)], 6, None, |_| 0.0035, |_| hex(0x8a4038));
    }
    if face == Face::Moustache {
        let mut under = Shape::default();
        for side in [-1.0, 1.0] {
            under.tube(&[v(0.0, 0.088, -0.106), v(side * 0.018, 0.088, -0.106), v(side * 0.036, 0.079, -0.097), v(side * 0.045, 0.084, -0.088)], 8, None, |t| 0.0078 * (1.0 - t * 0.75), |_| hair);
        }
        add(out, Look::Cloth, under);
    }
    for (look, s) in [(Look::Paint, skin_deep), (Look::Glaze, glass)] {
        if !s.is_empty() {
            add(out, look, s);
        }
    }
}

fn hair_of(out: &mut Pile, kind: Hair, colour: Vec3) {
    let v = Vec3::new;
    if kind == Hair::None {
        return;
    }
    // What covers the head, and ends over the brow.
    let mut s = lump(v(0.0, 0.147, 0.016), v(0.0935, 0.112, 0.1), colour);
    match kind {
        Hair::None | Hair::Short => {}
        Hair::Curly => {
            let mut dice = Dice::new(7);
            const CURLS: usize = 90;
            for i in 0..CURLS {
                // All over but the face, evenly.
                let (up, turn) = (1.0 - 1.45 * (i as f32 + 0.5) / CURLS as f32, i as f32 * 2.4);
                let level = (1.0 - up * up).max(0.0).sqrt();
                let way = v(turn.cos() * level, up, turn.sin() * level);
                if way.z < -0.3 && up < 0.55 {
                    continue;
                }
                s.ball(v(0.0, 0.145, 0.018) + way * v(0.097, 0.112, 0.1), 0.019 + dice.roll() * 0.007, colour * (0.88 + dice.roll() * 0.24), 9, 1.0);
            }
        }
        Hair::Long => s.join(lump(v(0.0, 0.04, 0.05), v(0.096, 0.17, 0.062), colour)),
        Hair::Bob => s.join(lump(v(0.0, 0.095, 0.026), v(0.108, 0.1, 0.088), colour)),
        Hair::Ponytail => {
            s.tube(&curve(&[v(0.0, 0.17, 0.1), v(0.0, 0.178, 0.145), v(0.0, 0.1, 0.17), v(0.0, -0.03, 0.15)], 6), 12, None, |t| 0.014 + 0.018 * (t * 3.0).sin().max(0.0) * (1.0 - t * 0.4), |_| colour);
            s.ball(v(0.0, 0.173, 0.118), 0.019, colour * 0.6, 12, 1.0);
        }
        Hair::Pigtails => for side in [-1.0, 1.0] {
            s.tube(&curve(&[v(side * 0.085, 0.115, 0.03), v(side * 0.118, 0.1, 0.03), v(side * 0.125, 0.02, 0.01), v(side * 0.11, -0.07, -0.01)], 6), 12, None, |t| 0.012 + 0.014 * (t * 3.0).sin().max(0.0), |_| colour);
            s.ball(v(side * 0.103, 0.108, 0.03), 0.016, colour * 0.6, 12, 1.0);
        },
        Hair::Bun => s.join(lump(v(0.0, 0.135, 0.125), v(0.046, 0.044, 0.038), colour)),
    }
    add(out, Look::Cloth, s);
}

fn hat_of(out: &mut Pile, kind: Hat, colour: Vec3) {
    let v = Vec3::new;
    let on = v(0.0, 0.185, 0.0);
    let mut s = Shape::default();
    match kind {
        Hat::None => return,
        Hat::Straw => {
            // With a band in the colour that was chosen.
            s.lathe(on, &[(0.095, 0.0), (0.16, -0.004), (0.205, -0.016), (0.208, -0.012), (0.16, 0.003), (0.108, 0.008), (0.104, 0.05), (0.092, 0.085), (0.062, 0.1), (0.0, 0.104)], hex(0xd9b978), 40);
            s.lathe(on, &[(0.1105, 0.008), (0.1085, 0.034)], colour, 40);
        }
        Hat::Cap => {
            s.lathe(on, &[(0.1, -0.012), (0.1075, -0.008), (0.107, 0.025), (0.094, 0.06), (0.062, 0.084), (0.0, 0.092)], colour, 32);
            s.ball(on + Vec3::Y * 0.092, 0.008, colour * 0.7, 10, 0.7);
            s.join(lump(v(0.0, 0.18, -0.115), v(0.083, 0.008, 0.075), colour * 0.8));
        }
        Hat::Beanie => {
            s.lathe(on, &[(0.1, -0.022), (0.111, -0.018), (0.112, 0.016), (0.107, 0.021), (0.104, 0.05), (0.086, 0.085), (0.048, 0.105), (0.0, 0.11)], colour, 32);
            s.ball(on + Vec3::Y * 0.122, 0.026, colour.lerp(Vec3::ONE, 0.5), 14, 1.0);
        }
        Hat::Bucket => {
            s.lathe(on, &[(0.1, -0.006), (0.15, -0.045), (0.154, -0.042), (0.112, 0.004), (0.104, 0.06), (0.096, 0.074), (0.0, 0.078)], colour, 36);
        }
        Hat::Flowers => {
            const FLOWERS: usize = 11;
            let ring: Vec<Vec3> = (0..=32).map(|i| (i as f32 / 32.0 * std::f32::consts::TAU).sin_cos()).map(|(s, c)| v(c * 0.101, 0.192, s * 0.108 + 0.004)).collect();
            s.tube(&ring, 8, None, |_| 0.007, |_| hex(0x4f7a3a));
            for i in 0..FLOWERS {
                let (sin, cos) = (i as f32 / FLOWERS as f32 * std::f32::consts::TAU).sin_cos();
                let (at, way) = (v(cos * 0.107, 0.196, sin * 0.114 + 0.004), v(cos, 0.25, sin).normalize());
                let side = way.any_orthonormal_vector();
                let petals = if i % 3 == 1 { hex(Dye::White.colour()) } else { colour };
                for k in 0..5 {
                    let (sin, cos) = (k as f32 / 5.0 * std::f32::consts::TAU).sin_cos();
                    s.ball(at + (side * cos + way.cross(side) * sin) * 0.0125, 0.0095, petals, 8, 0.8);
                }
                s.ball(at + way * 0.005, 0.0075, hex(Dye::Yellow.colour()), 8, 1.0);
            }
        }
    }
    add(out, Look::Cloth, s);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outfit::Part;

    #[test]
    fn everybody_is_whole_and_stands_on_the_floor() {
        // Everything there is to choose, one after another.
        for o in Part::ALL.into_iter().flat_map(|part| (0..part.many()).filter_map(move |i| Outfit::default().with(part, i))) {
            let mut low = f32::MAX;
            for which in Piece::ALL {
                for shape in piece(which, &o).values() {
                    let n = shape.pos.len();
                    assert!(n > 0 && [shape.nor.len(), shape.uv.len(), shape.tan.len(), shape.col.len()] == [n; 4]);
                    assert!(shape.idx.iter().all(|i| (*i as usize) < n) && shape.pos.iter().flatten().all(|x| x.is_finite()));
                    low = shape.pos.iter().fold(low, |l, p| l.min(p[1] + which.at().y));
                }
            }
            assert!(low.abs() < 0.01, "{low}");
        }
    }
}
