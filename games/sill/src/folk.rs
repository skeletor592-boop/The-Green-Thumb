//! What the others in the house look like: a gardener with a straw hat, in pieces that move.

use crate::{plants::Pile, shape::{Look, Shape, hex}};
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

/// What each seat wears: shirt, apron and trousers. Seat nought is the host.
const CLOTHES: [[u32; 3]; 4] = [[0x4f7f6a, 0xc9a46a, 0x3c4a5c], [0xa84f3a, 0x5b6b4a, 0x4a4038], [0x3f6a9a, 0xd8cdb4, 0x54493c], [0xc9973a, 0x6a4a5e, 0x36423c]];
const SKIN: [u32; 4] = [0xc98f6c, 0x8a5a3c, 0xe0b090, 0xa9714c];
const HAIR: [u32; 4] = [0x3a2a1e, 0x1c1614, 0x8a5a30, 0x2a211c];

/// The colour of a seat, for a name over a head.
pub fn colour(seat: u8) -> Vec3 {
    hex(CLOTHES[seat as usize % CLOTHES.len()][0])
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
    let all = pile.entry(look).or_default();
    let first = all.pos.len() as u32;
    all.pos.extend(s.pos);
    all.nor.extend(s.nor);
    all.uv.extend(s.uv);
    all.tan.extend(s.tan);
    all.col.extend(s.col);
    all.idx.extend(s.idx.iter().map(|i| i + first));
}

/// One piece of whoever has that seat.
pub fn piece(which: Piece, seat: u8) -> Pile {
    let v = Vec3::new;
    let i = seat as usize % CLOTHES.len();
    let ([shirt, apron, trousers], skin, hair) = (CLOTHES[i].map(hex), hex(SKIN[i]), hex(HAIR[i]));
    let mut out = Pile::new();
    match which {
        Piece::Trunk => {
            let mut hips = Shape::default();
            hips.lathe(Vec3::ZERO, &[(0.0, -0.09), (0.11, -0.08), (0.165, -0.02), (0.165, 0.05), (0.15, 0.1)], trousers, 32);
            add(&mut out, Look::Cloth, flat(hips, 0.6));
            let mut chest = Shape::default();
            chest.lathe(Vec3::ZERO, &[(0.176, 0.03), (0.168, 0.07), (0.158, 0.13), (0.16, 0.24), (0.19, 0.38), (0.2, 0.46), (0.185, 0.52), (0.13, 0.56), (0.07, 0.585), (0.062, 0.6)], shirt, 36);
            add(&mut out, Look::Cloth, flat(chest, 0.64));
            // The apron, a little before the shirt, and the strap about the neck.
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
            add(&mut out, Look::Cloth, front);
        }
        Piece::Head => {
            let mut head = Shape::default();
            head.lathe(Vec3::ZERO, &[(0.05, -0.06), (0.048, 0.0), (0.05, 0.05)], skin, 20);
            let mut skull = Shape::default();
            skull.ball(Vec3::ZERO, 0.092, skin, 28, 1.0);
            along(v(0.0, 0.125, -0.012), v(0.92, 1.28, 1.05), &mut skull);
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
                face.tube(&[v(side * 0.017, 0.157, -0.103), v(side * 0.034, 0.163, -0.1), v(side * 0.05, 0.157, -0.09)], 6, None, |_| 0.0035, |_| hair);
            }
            face.tube(&[v(-0.024, 0.073, -0.093), v(0.0, 0.066, -0.1), v(0.024, 0.073, -0.093)], 6, None, |_| 0.0035, |_| hex(0x8a4038));
            add(&mut out, Look::Paint, face);
            let mut back = Shape::default();
            back.ball(Vec3::ZERO, 0.097, hair, 24, 1.0);
            along(v(0.0, 0.135, 0.014), v(0.96, 1.2, 1.0), &mut back);
            add(&mut out, Look::Cloth, back);
            // Straw, with a band in the colour of the shirt.
            let mut hat = Shape::default();
            hat.lathe(v(0.0, 0.185, 0.0), &[(0.095, 0.0), (0.16, -0.004), (0.205, -0.016), (0.208, -0.012), (0.16, 0.003), (0.108, 0.008), (0.102, 0.05), (0.09, 0.085), (0.06, 0.1), (0.0, 0.104)], hex(0xd9b978), 40);
            hat.lathe(v(0.0, 0.185, 0.0), &[(0.1095, 0.008), (0.1065, 0.034)], shirt, 40);
            add(&mut out, Look::Cloth, hat);
        }
        Piece::ArmLeft | Piece::ArmRight => {
            let mut sleeve = Shape::default();
            sleeve.ball(v(0.0, -0.012, 0.0), 0.056, shirt, 18, 1.0);
            sleeve.tube(&[v(0.0, 0.0, 0.0), v(0.0, -0.14, 0.004), v(0.0, -0.27, 0.0)], 16, None, |t| 0.052 - 0.008 * t, |_| shirt);
            sleeve.tube(&[v(0.0, -0.25, 0.001), v(0.0, -0.275, -0.001)], 16, None, |_| 0.05, |_| shirt);
            add(&mut out, Look::Cloth, sleeve);
            let mut arm = Shape::default();
            arm.tube(&[v(0.0, -0.24, 0.0), v(0.0, -0.32, -0.006), v(0.0, -0.42, -0.026), v(0.0, -0.51, -0.044)], 14, None, |t| 0.038 - 0.013 * t, |_| skin);
            arm.ball(HAND, 0.036, skin, 16, 1.15);
            add(&mut out, Look::Petal, arm);
        }
        Piece::LegLeft | Piece::LegRight => {
            let mut leg = Shape::default();
            leg.tube(&[v(0.0, 0.02, 0.0), v(0.0, -0.2, -0.004), v(0.0, -0.42, -0.008), v(0.0, -0.62, 0.004), v(0.0, -0.76, 0.01)], 18, None, |t| 0.082 - 0.022 * t, |_| trousers);
            add(&mut out, Look::Cloth, leg);
            let boot = hex(0x4a6a3c);
            let mut boots = Shape::default();
            boots.lathe(v(0.0, -0.88, 0.01), &[(0.05, 0.03), (0.056, 0.1), (0.066, 0.26), (0.07, 0.262), (0.07, 0.25)], boot, 20);
            boots.block(v(-0.048, -0.878, -0.15), v(0.048, -0.80, 0.065), boot, 0.035, true);
            boots.block(v(-0.05, -0.88, -0.153), v(0.05, -0.862, 0.068), hex(0x2c3a24), 0.004, false);
            add(&mut out, Look::Glaze, boots);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_is_whole_and_stands_on_the_floor() {
        for seat in 0..4 {
            let mut low = f32::MAX;
            for which in Piece::ALL {
                for shape in piece(which, seat).values() {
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
