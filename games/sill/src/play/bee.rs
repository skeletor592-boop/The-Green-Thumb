//! A bee's round through the garden: it flies on by itself, and is steered from flower to flower. Spiders' webs hold it for
//! a moment, and what it carries falls off.

use super::{Chance, FIELD, Wish, chores::points};
use glam::Vec2;

/// How far it is, in heights of the field, and how fast it flies at the beginning and at the end.
const LONG: f32 = 15.0;
const SLOW: f32 = 0.62;
const FAST: f32 = 1.05;
pub const FLOWERS: usize = 20;
const WEBS: usize = 8;
/// How near it has to come to a flower, and to a web.
pub const FLOWER: f32 = 0.085;
pub const WEB: f32 = 0.085;
/// Flowers' worth of pollen that a web costs, and seconds that it holds the bee.
const COSTS: usize = 2;
const HOLDS: f32 = 0.6;

/// Something on the way.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Blossom {
    pub at: Vec2,
    pub taken: bool,
}

#[derive(Clone, Debug)]
pub struct Flight {
    /// How far it has come, and how long it has been on the way.
    pub far: f32,
    pub since: f32,
    /// Where it is in the picture, which way it goes, and where it is steered.
    pub at: Vec2,
    pub way: Vec2,
    pub aim: Vec2,
    pub flowers: Vec<Blossom>,
    pub webs: Vec<Blossom>,
    /// What it carries, and how many flowers it came to one after the other.
    pub pollen: usize,
    pub row: usize,
    /// Seconds for which a web holds it.
    pub held: f32,
}

/// What a frame of it brought.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Came {
    Nothing,
    Flower,
    Web,
}

impl Flight {
    pub(super) fn new(chance: &mut Chance) -> Self {
        let apart = (LONG - 1.6) / FLOWERS as f32;
        // (Each can be reached from the one before.)
        let mut y = 0.5;
        let flowers: Vec<Blossom> = (0..FLOWERS).map(|i| {
            y = (y + (chance.roll() - 0.5) * 0.75_f32).clamp(0.14, 0.82);
            Blossom { at: Vec2::new(1.5 + (i as f32 + chance.roll() * 0.3) * apart, y), taken: false }
        }).collect();
        let webs = (0..WEBS).map(|i| {
            // Between two flowers, off the straight way from one to the other.
            let k = 2 + i * (FLOWERS - 3) / WEBS;
            let (a, b) = (flowers[k].at, flowers[k + 1].at);
            let mid = (a + b) * 0.5;
            Blossom { at: Vec2::new(mid.x, if mid.y > 0.5 { mid.y - 0.26 } else { mid.y + 0.26 }), taken: false }
        }).collect();
        let at = Vec2::new(0.4, 0.5);
        Self { far: 0.0, since: 0.0, at, way: Vec2::ZERO, aim: at, flowers, webs, pollen: 0, row: 0, held: 0.0 }
    }

    /// How much of the way is done.
    pub fn done(&self) -> f32 {
        (self.far / LONG).min(1.0)
    }

    pub(super) fn step(&mut self, w: &Wish, dt: f32) -> Came {
        self.since += dt;
        self.held = (self.held - dt).max(0.0);
        // It flies where one points: soon, but not at once.
        points(&mut self.aim, w, dt);
        self.aim = self.aim.clamp(Vec2::new(0.12, 0.06), Vec2::new(FIELD * 0.72, 0.93));
        let stuck = self.held > 0.0;
        let pull = if stuck { 2.0 } else { 9.0 };
        let was = self.at;
        self.at += (self.aim - self.at) * (1.0 - (-pull * dt).exp());
        self.way = (self.at - was) / dt.max(1e-4);
        self.far += (SLOW + (FAST - SLOW) * self.done()) * if stuck { 0.35 } else { 1.0 } * dt;
        let here = self.at + Vec2::X * self.far;
        let mut came = Came::Nothing;
        if let Some(f) = self.flowers.iter_mut().find(|f| !f.taken && f.at.distance(here) < FLOWER) {
            f.taken = true;
            (self.pollen, self.row, came) = (self.pollen + 1, self.row + 1, Came::Flower);
        }
        // (One that was flown past ends the row.)
        if self.flowers.iter().any(|f| !f.taken && f.at.x < here.x - FLOWER && f.at.x > here.x - FLOWER * 1.5) {
            self.row = 0;
        }
        if let Some(web) = self.webs.iter_mut().find(|f| !f.taken && f.at.distance(here) < WEB) {
            web.taken = true;
            (self.pollen, self.row, self.held, came) = (self.pollen.saturating_sub(COSTS), 0, HOLDS, Came::Web);
        }
        came
    }

    /// How well it was done, 0 to 3.
    pub fn stars(&self) -> usize {
        let share = self.pollen as f32 / FLOWERS as f32;
        [0.25, 0.55, 0.85].iter().filter(|least| share >= **least).count()
    }
}
