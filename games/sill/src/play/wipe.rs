//! Neem oil on a leaf: a soft cloth is drawn over all of it while the button is held. It dries, and is dipped again when
//! one lets go. What is ill takes more.

use super::{Chance, FIELD, Wish, chores::points};
use glam::Vec2;

/// The leaf in squares: how many there are across it, and from top to bottom.
pub const ACROSS: usize = 51;
pub const DOWN: usize = 30;
const SECONDS: f32 = 18.0;
/// How far around the cloth reaches, of the field's height.
pub const CLOTH: f32 = 0.1;
/// Places that are ill, and how large each is.
const SPOTS: usize = 5;
const SPOT: f32 = 0.1;
/// Of the leaf, what is as good as all of it.
const ENOUGH: f32 = 0.97;

#[derive(Clone, Debug)]
pub struct Wipe {
    /// What each square still needs, in seconds under a wet cloth; less than 0 where there is no leaf.
    pub needs: Vec<f32>,
    pub aim: Vec2,
    /// How wet the cloth is, 0 to 1.
    pub oil: f32,
    pub wipes: bool,
    pub left: f32,
    all: usize,
}

/// Whether there is leaf at a place of the field. Its stalk is at the left, its point at the right.
pub fn on_leaf(p: Vec2) -> bool {
    let t = (p.x / FIELD - 0.03) / 0.94;
    if !(0.0..=1.0).contains(&t) {
        return false;
    }
    let half = 0.47 * (std::f32::consts::PI * t.powf(0.8)).sin().max(0.0).powf(0.62);
    (p.y - 0.5).abs() < half
}

/// The middle of a square.
pub fn middle(i: usize) -> Vec2 {
    Vec2::new(((i % ACROSS) as f32 + 0.5) / ACROSS as f32 * FIELD, ((i / ACROSS) as f32 + 0.5) / DOWN as f32)
}

impl Wipe {
    pub(super) fn new(chance: &mut Chance) -> Self {
        let mut spots: Vec<Vec2> = Vec::new();
        while spots.len() < SPOTS {
            let at = Vec2::new(0.25 + chance.roll() * (FIELD - 0.5), 0.2 + chance.roll() * 0.6);
            if on_leaf(at) && spots.iter().all(|s| s.distance(at) > SPOT * 1.6) {
                spots.push(at);
            }
        }
        const PLAIN: f32 = 0.05;
        const ILL: f32 = 0.24;
        let needs: Vec<f32> = (0..ACROSS * DOWN).map(middle).map(|p| if !on_leaf(p) { -1.0 } else if spots.iter().any(|s| s.distance(p) < SPOT) { ILL } else { PLAIN }).collect();
        let all = needs.iter().filter(|n| **n > 0.0).count();
        Self { needs, aim: Vec2::new(FIELD * 0.5, 0.5), oil: 1.0, wipes: false, left: SECONDS, all }
    }

    /// How much of the leaf shines, in the hundred.
    pub fn done(&self) -> usize {
        let dull = self.needs.iter().filter(|n| **n > 0.0).count();
        ((1.0 - dull as f32 / self.all.max(1) as f32) / ENOUGH * 100.0).min(100.0) as usize
    }

    pub(super) fn over(&self) -> bool {
        self.left <= 0.0 || self.done() >= 100
    }

    /// Lets a frame go by. True when the cloth is put on the leaf.
    pub(super) fn step(&mut self, w: &Wish, dt: f32) -> bool {
        /// Seconds that a wet cloth lasts, and that it takes to dip it.
        const LASTS: f32 = 2.6;
        const DIPS: f32 = 0.55;
        let from = self.aim;
        points(&mut self.aim, w, dt);
        self.left -= dt;
        let began = w.used;
        self.wipes = w.using && self.oil > 0.0;
        if !w.using {
            self.oil = (self.oil + dt / DIPS).min(1.0);
        } else if self.wipes {
            self.oil = (self.oil - dt / LASTS).max(0.0);
            // (All along the way that it went, for a mouse is quick.)
            let way = self.aim - from;
            for (i, needs) in self.needs.iter_mut().enumerate().filter(|(_, n)| **n > 0.0) {
                let p = middle(i);
                let t = ((p - from).dot(way) / way.length_squared().max(1e-9)).clamp(0.0, 1.0);
                if p.distance(from + way * t) <= CLOTH {
                    *needs = (*needs - dt).max(0.0);
                }
            }
        }
        began
    }
}
