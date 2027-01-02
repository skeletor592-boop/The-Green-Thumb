//! Bugs on a plant, and somebody with a bottle of soap: the eye goes close to the real plant, and round it. The bugs run
//! about on its leaves, and are hit where one points.

use super::{Chance, FIELD, Wish, chores::points};
use crate::ails::Ail;
use glam::{Quat, Vec2, Vec3};

/// Bugs that there are, puffs for them, and seconds.
pub const BUGS: usize = 8;
const PUFFS: u8 = 14;
const SECONDS: f32 = 24.0;
/// How far around its middle a puff reaches, of the field's height.
pub const PUFF: f32 = 0.105;
/// How much of the picture's height the field takes, in which one points.
const FILLS: f32 = 0.78;
/// How far down the eye looks, in radians.
const DOWN: f32 = 0.42;
/// Places that they run between.
pub const PERCHES: usize = 220;

#[derive(Clone, Copy, Debug)]
pub struct Bug {
    pub at: Vec3,
    /// Away from the leaf, and where it runs.
    pub up: Vec3,
    pub way: Vec3,
    /// The perch that it runs to.
    to: usize,
    /// Seconds for which it is still scared.
    scared: f32,
    /// Seconds since it was hit, and how fast it falls.
    pub fell: Option<f32>,
}

#[derive(Clone, Debug)]
pub struct Hunt {
    pub ail: Ail,
    /// Places on the leaves, and away from them.
    perches: Vec<(Vec3, Vec3)>,
    pub bugs: Vec<Bug>,
    /// The middle of the plant, and how much of the world is as high as the field.
    middle: Vec3,
    pub high: f32,
    /// From which side one looks, in radians, and from how far.
    side: f32,
    far: f32,
    pub aim: Vec2,
    pub puffs: u8,
    pub left: f32,
}

impl Hunt {
    /// `from` is where whoever does it stands.
    pub(super) fn new(ail: Ail, perches: Vec<(Vec3, Vec3)>, from: Vec3, chance: &mut Chance) -> Option<Self> {
        let first = perches.first()?.0;
        let (lo, hi) = perches.iter().fold((first, first), |(lo, hi), p| (lo.min(p.0), hi.max(p.0)));
        /// Metres of the world that are seen at least, and at most: of a tree only a part.
        const LEAST: f32 = 0.2;
        const MOST: f32 = 1.6;
        const AROUND: f32 = 1.25;
        let size = hi - lo;
        let high = (size.y.max(size.x.hypot(size.z) / FIELD) * AROUND).clamp(LEAST, MOST);
        let middle = (lo + hi) * 0.5;
        let perches: Vec<_> = perches.into_iter().filter(|p| p.0.distance(middle) < high * 0.8).collect();
        if perches.is_empty() {
            return None;
        }
        let pick = |chance: &mut Chance| ((chance.roll() * perches.len() as f32) as usize).min(perches.len() - 1);
        let bugs = (0..BUGS).map(|_| {
            let (at, to) = (pick(chance), pick(chance));
            Bug { at: perches[at].0, up: perches[at].1, way: Vec3::X, to, scared: 0.0, fell: None }
        }).collect();
        let way = from - middle;
        let far = high / FILLS * 0.5 / (crate::game::Game::NARROW.to_radians() * 0.5).tan();
        Some(Self { ail, perches, bugs, middle, high, side: way.x.atan2(way.z), far, aim: Vec2::new(FIELD * 0.5, 0.5), puffs: PUFFS, left: SECONDS })
    }

    fn out(&self, side: f32) -> Vec3 {
        Quat::from_rotation_y(side) * Quat::from_rotation_x(-DOWN) * Vec3::Z
    }

    /// Where the eye is, and which way it looks.
    pub fn eye(&self) -> (Vec3, Vec3) {
        let out = self.out(self.side);
        (self.middle + out * self.far, -out)
    }

    /// How large a bug is: as large in the picture on a cactus as on a tree.
    pub fn size(&self) -> f32 {
        self.high * 0.055
    }

    /// Where in the world one points, as far away as the middle of the plant.
    pub fn points_at(&self) -> Vec3 {
        let (_, ahead) = self.eye();
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        self.middle + (right * (self.aim.x - FIELD * 0.5) + right.cross(ahead) * (0.5 - self.aim.y)) * self.high
    }

    /// Where something is seen in the field, and how far behind the middle of the plant.
    pub fn seen(&self, p: Vec3) -> (Vec2, f32) {
        let (eye, ahead) = self.eye();
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let (d, up) = (p - eye, right.cross(ahead));
        let deep = d.dot(ahead).max(1e-3);
        let scale = self.far / deep / self.high;
        (Vec2::new(d.dot(right) * scale + FIELD * 0.5, 0.5 - d.dot(up) * scale), deep - self.far)
    }

    /// Whether one could hit it there: not on the far side of the plant.
    pub fn open(&self, p: Vec3) -> bool {
        self.seen(p).1 < self.high * 0.16
    }

    pub fn hit(&self) -> usize {
        self.bugs.iter().filter(|b| b.fell.is_some()).count()
    }

    pub(super) fn over(&self) -> bool {
        self.left <= 0.0 || self.puffs == 0 || self.hit() == self.bugs.len()
    }

    /// What goes on by itself, also when it is over: those that were hit fall.
    pub(super) fn falls(&mut self, dt: f32) {
        for b in &mut self.bugs {
            if let Some(since) = &mut b.fell {
                *since += dt;
                b.at.y -= since.min(0.5) * self.high * 3.2 * dt;
            }
        }
    }

    /// Lets a frame go by. `clear` says how far one can look from a place that way, up to so far. True if it puffed.
    pub(super) fn step(&mut self, w: &Wish, chance: &mut Chance, clear: impl Fn(Vec3, Vec3, f32) -> f32, dt: f32) -> bool {
        // One goes round the plant, and points with the rest.
        const ROUND: f32 = 1.7;
        let side = self.side + w.walk.x * ROUND * dt;
        if clear(self.middle, self.out(side), self.far) >= self.far * 0.98 {
            self.side = side;
        }
        points(&mut self.aim, &Wish { walk: Vec2::ZERO, ..*w }, dt);
        self.left -= dt;
        let size = self.size();
        for b in self.bugs.iter_mut().filter(|b| b.fell.is_none()) {
            /// Of the field's height in a second, and how much faster they are when they are scared.
            const RUNS: f32 = 0.085;
            const SCARED: f32 = 3.2;
            /// How far they see another place to run to.
            const SEES: f32 = 0.24;
            b.scared = (b.scared - dt).max(0.0);
            let (to, up) = self.perches[b.to];
            let to = to + up * size * 0.5;
            let way = to - b.at;
            let by = self.high * RUNS * if b.scared > 0.0 { SCARED } else { 1.0 } * dt;
            if way.length() <= by {
                let next = (0..14).map(|_| ((chance.roll() * self.perches.len() as f32) as usize).min(self.perches.len() - 1)).find(|i| (self.perches[*i].0 - b.at).length() < self.high * SEES);
                b.to = next.unwrap_or(b.to);
                continue;
            }
            b.at += way.normalize_or_zero() * by;
            b.way = way.normalize_or(b.way);
            b.up = b.up.lerp(up, (dt * 6.0).min(1.0)).normalize_or(Vec3::Y);
        }
        if !w.used || self.puffs == 0 {
            return false;
        }
        self.puffs -= 1;
        let here = self.clone();
        for b in self.bugs.iter_mut().filter(|b| b.fell.is_none()) {
            let (at, _) = here.seen(b.at);
            let far = at.distance(here.aim);
            if far <= PUFF && here.open(b.at) {
                b.fell = Some(0.0);
            } else if far <= PUFF * 2.6 {
                b.scared = 0.9;
            }
        }
        true
    }
}
