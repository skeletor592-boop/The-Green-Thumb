//! Birds: now and then by day a few of them cross the sky over the yard, or one circles there for a while. They
//! are only to be seen; each player has birds of their own.

use super::{Kit, mesh, visible};
use crate::{game::Game, light::Sky, shape::{Dice, Look, Shape, hex}};
use bevy::{light::NotShadowCaster, prelude::*};
use std::f32::consts::{PI, TAU};

/// The most that fly together.
const MOST: usize = 7;
/// Half the way that they are seen for, in metres, and how fast they are.
const REACH: f32 = 62.0;
const FAST: f32 = 8.5;
/// How often one that circles goes round.
const ROUNDS: f32 = 2.2;

/// One of them, by its place in the flock.
#[derive(Component)]
pub struct Bird(usize);
/// A wing of one: which bird's, and on which side.
#[derive(Component)]
pub struct Wing(usize, f32);

/// How a flock goes.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Straight over, from one side of the sky to the other.
    Across { from: f32, aside: f32 },
    /// In circles over the yard, lower each time, and off again.
    Round { from: f32, wide: f32 },
}

/// What is in the sky, and how long it is until the next.
#[derive(Resource)]
pub struct Flock {
    way: Way,
    many: usize,
    high: f32,
    /// Seconds since they came; before that, less than none.
    gone: f32,
    dice: Dice,
}

impl Default for Flock {
    fn default() -> Self {
        /// Seconds until the first.
        const FIRST: f32 = 9.0;
        Self { way: Way::Across { from: 0.7, aside: 4.0 }, many: 4, high: 13.0, gone: -FIRST, dice: Dice::new(2027) }
    }
}

impl Flock {
    /// Some are overhead at once: for pictures.
    pub fn overhead() -> Self {
        Self { gone: REACH / FAST, high: 9.0, many: 5, ..Self::default() }
    }

    fn lasts(&self) -> f32 {
        match self.way {
            Way::Across { .. } => REACH * 2.0 / FAST,
            Way::Round { wide, .. } => (TAU * wide * ROUNDS + REACH * 2.0) / FAST,
        }
    }

    /// The next ones, after a while.
    fn next(&mut self) {
        /// Seconds without any.
        const QUIET: [f32; 2] = [22.0, 70.0];
        let d = &mut self.dice;
        let from = d.roll() * TAU;
        self.way = if d.roll() < 0.3 { Way::Round { from, wide: 9.0 + d.roll() * 7.0 } } else { Way::Across { from, aside: (d.roll() - 0.5) * 26.0 } };
        self.many = if matches!(self.way, Way::Round { .. }) { 1 + (d.roll() * 2.0) as usize } else { 1 + (d.roll() * MOST as f32) as usize }.min(MOST);
        self.high = 8.0 + d.roll() * 11.0;
        self.gone = -(QUIET[0] + d.roll() * (QUIET[1] - QUIET[0]));
    }

    /// Where one of them is, seen from over the middle of the yard.
    fn place(&self, i: usize, t: f32) -> Vec3 {
        // Two lines behind the first, like an arrow, and none quite in its place.
        let (row, side) = (i.div_ceil(2) as f32, if i.is_multiple_of(2) { 1.0 } else { -1.0 });
        let loose = Vec3::new((t * 0.9 + i as f32 * 2.1).sin() * 0.35, (t * 1.3 + i as f32).sin() * 0.3, (t * 0.7 + i as f32 * 1.4).cos() * 0.35);
        let at = match self.way {
            Way::Across { from, aside } => {
                let (ahead, right) = (Vec3::new(from.cos(), 0.0, from.sin()), Vec3::new(-from.sin(), 0.0, from.cos()));
                ahead * (t * FAST - REACH - row * 1.1) + right * (aside + row * side * 0.95 + (t * 0.35).sin() * 2.5) + Vec3::Y * self.high
            }
            Way::Round { from, wide } => {
                // Out of the distance onto the circle, round it, and away as straight as it came.
                let (gone, half) = ((t - row * 0.16 - self.lasts() * 0.5) * FAST, TAU * wide * ROUNDS * 0.5);
                let (on, off) = (gone.clamp(-half, half), gone - gone.clamp(-half, half));
                let (sin, cos) = (from + on / wide).sin_cos();
                let up = self.high * 0.75 + (off.abs() / REACH).min(1.0) * 6.0;
                Vec3::new(cos * wide - sin * off, up, sin * wide + cos * off)
            }
        };
        at + loose
    }

    /// How far its wings are up, in radians: a few strokes, and then it glides.
    fn flaps(i: usize, t: f32) -> f32 {
        const STROKES: f32 = 4.2;
        let t = t + i as f32 * 0.37;
        let works = ((t * 0.9).sin() * 2.0 + 0.9).clamp(0.0, 1.0);
        0.16 + (t * STROKES * TAU).sin() * 0.62 * works
    }
}

/// A body, looking along -z, a little smaller than a crow's.
fn body() -> Shape {
    let mut s = Shape::default();
    let (dark, pale) = (hex(0x2e2f35), hex(0x6a6a70));
    s.tube(&[Vec3::new(0.0, 0.0, 0.17), Vec3::new(0.0, 0.0, 0.05), Vec3::new(0.0, 0.0, -0.08), Vec3::new(0.0, 0.012, -0.15), Vec3::new(0.0, 0.01, -0.2)], 7, None, |t| 0.006 + 0.036 * (PI * (t * 0.92 + 0.06)).sin(), |_| dark);
    // Its beak and its tail.
    s.tube(&[Vec3::new(0.0, 0.01, -0.19), Vec3::new(0.0, 0.004, -0.235)], 5, None, |t| 0.011 * (1.0 - t) + 0.001, |_| hex(0xc98a3a));
    for side in [-0.5, 0.0, 0.5] {
        s.leaf(Vec3::new(0.0, 0.0, 0.13), PI * 0.5 + side * 0.5, 0.04, 0.15, 0.022, crate::shape::Cut::new(|t| (1.0 - t).sqrt()), |_, _| dark.lerp(pale, 0.2));
    }
    s
}

/// The wing on its right, from the shoulder out along +x.
fn wing(side: f32) -> Shape {
    let mut s = Shape::default();
    let (dark, pale) = (hex(0x34353b), hex(0x77777c));
    let yaw = if side > 0.0 { 0.0 } else { PI };
    for (i, (z, long)) in [(-0.03, 0.42), (0.0, 0.37), (0.03, 0.27)].into_iter().enumerate() {
        let back = i as f32 * 0.1 * side;
        s.leaf(Vec3::new(0.0, 0.0, z), yaw + back, 0.0, long, 0.046, crate::shape::Cut { droop: 0.12, pieces: 5, ..crate::shape::Cut::new(|t| (1.0 - t * t).sqrt()) }, |t, _| dark.lerp(pale, t * 0.4));
    }
    s
}

pub fn fly(mut commands: Commands, time: Res<Time>, game: Res<Game>, kit: Res<Kit>, mut meshes: ResMut<Assets<Mesh>>, mut flock: ResMut<Flock>, mut made: Local<bool>, mut birds: Query<(&Bird, &mut Transform, &mut Visibility), Without<Wing>>, mut wings: Query<(&Wing, &mut Transform), Without<Bird>>) {
    if !std::mem::replace(&mut *made, true) {
        let material = kit.looks[&Look::Petal].clone();
        let (body, wing) = (meshes.add(mesh(body())), [-1.0, 1.0].map(|side| (side, meshes.add(mesh(wing(side))))));
        for i in 0..MOST {
            commands.spawn((Bird(i), Mesh3d(body.clone()), MeshMaterial3d(material.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster)).with_children(|c| for (side, shape) in &wing {
                c.spawn((Wing(i, *side), Mesh3d(shape.clone()), MeshMaterial3d(material.clone()), Transform::from_xyz(side * 0.02, 0.015, -0.04), NotShadowCaster));
            });
        }
        return;
    }
    /// At less daylight than this they sleep.
    const AWAKE: f32 = 0.45;
    if !game.waits() {
        flock.gone += time.delta_secs();
    }
    let day = Sky::at(game.play.hour()).day > AWAKE;
    // (When it gets dark those that fly go on, and no others come.)
    if flock.gone > flock.lasts() || flock.gone < 0.0 && !day {
        if flock.gone > 0.0 { flock.next() } else { flock.gone = flock.gone.min(-1.0) }
    }
    let (t, middle) = (flock.gone, game.play.site().middle());
    for (Bird(i), mut at, mut shown) in &mut birds {
        let there = t >= 0.0 && *i < flock.many;
        shown.set_if_neq(visible(there));
        if there {
            /// Seconds ahead that they look.
            const SOON: f32 = 0.15;
            let (here, next) = (flock.place(*i, t), flock.place(*i, t + SOON));
            *at = Transform::from_translation(middle + here).looking_to(next - here, Vec3::Y);
        }
    }
    if t >= 0.0 {
        for (Wing(i, side), mut at) in &mut wings {
            at.rotation = Quat::from_rotation_z(Flock::flaps(*i, t) * side);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_come_over_the_yard_and_go_again_and_never_into_a_house() {
        /// Higher than any roof.
        const ROOFS: f32 = 5.4;
        let mut f = Flock::default();
        let mut round = 0;
        for _ in 0..200 {
            f.next();
            assert!(f.gone < -20.0 && (1..=MOST).contains(&f.many));
            round += matches!(f.way, Way::Round { .. }) as usize;
            let end = f.lasts();
            let near = (0..=100).map(|k| f.place(0, k as f32 / 100.0 * end)).inspect(|p| assert!(p.y > ROOFS, "{p}")).map(|p| p.with_y(0.0).length()).fold(f32::MAX, f32::min);
            assert!(near < 20.0 && f.place(0, 0.0).length() > 45.0 && f.place(0, end).length() > 45.0, "{:?}: {near}", f.way);
            // They go forward, and not too fast.
            for k in 0..40 {
                let t = end * k as f32 / 40.0;
                let pace = f.place(1, t).distance(f.place(1, t + 0.1)) / 0.1;
                assert!((3.0..30.0).contains(&pace), "{:?} at {t}: {pace}", f.way);
            }
        }
        assert!((20..120).contains(&round));
    }
}
