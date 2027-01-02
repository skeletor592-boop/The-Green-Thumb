//! Gnats about a pot, and a yellow sticky card: they fly to it while it is held still, and flee when it comes quickly.
//! Each that touches it stays there.

use super::{Chance, FIELD, Wish, chores::points};
use glam::Vec2;

pub const GNATS: usize = 10;
const SECONDS: f32 = 17.0;
/// Half of how wide and high the card is, of the field's height.
pub const CARD: Vec2 = Vec2::new(0.085, 0.115);
/// The soil is there, and nothing flies into it.
pub const SOIL: f32 = 0.86;

#[derive(Clone, Copy, Debug)]
pub struct Gnat {
    pub at: Vec2,
    pub way: Vec2,
    /// Where on the card it sticks.
    pub sticks: Option<Vec2>,
    /// Its own beat, so that they do not all fly alike.
    beat: f32,
}

#[derive(Clone, Debug)]
pub struct Swat {
    pub gnats: Vec<Gnat>,
    pub aim: Vec2,
    /// How fast the card moves, in heights of the field in a second.
    pub fast: f32,
    pub left: f32,
}

impl Swat {
    pub(super) fn new(chance: &mut Chance) -> Self {
        let gnats = (0..GNATS).map(|i| {
            let right = i % 2 == 0;
            let x = 0.1 + chance.roll() * 0.45;
            Gnat { at: Vec2::new(if right { FIELD - x } else { x }, 0.1 + chance.roll() * 0.65), way: Vec2::ZERO, sticks: None, beat: chance.roll() * 20.0 }
        }).collect();
        Self { gnats, aim: Vec2::new(FIELD * 0.5, 0.5), fast: 0.0, left: SECONDS }
    }

    pub fn caught(&self) -> usize {
        self.gnats.iter().filter(|g| g.sticks.is_some()).count()
    }

    pub(super) fn over(&self) -> bool {
        self.left <= 0.0 || self.caught() == GNATS
    }

    /// Lets a frame go by. True if one was caught.
    pub(super) fn step(&mut self, w: &Wish, dt: f32) -> bool {
        /// From there on the card frightens them, and how near.
        const QUICK: f32 = 0.55;
        const FRIGHT: f32 = 0.34;
        /// How far away the yellow is seen.
        const SEEN: f32 = 0.42;
        const FLIES: f32 = 0.42;
        let was = self.aim;
        points(&mut self.aim, w, dt);
        // (It slows down a little later than the hand does.)
        let now = self.aim.distance(was) / dt.max(1e-4);
        self.fast = if now > self.fast { now } else { self.fast + (now - self.fast) * (1.0 - (-7.0 * dt).exp()) };
        self.left -= dt;
        let (card, quick, mut more) = (self.aim, self.fast > QUICK, false);
        for g in &mut self.gnats {
            if g.sticks.is_some() {
                continue;
            }
            g.beat += dt;
            let t = g.beat;
            // Each goes its own way, in loops.
            let mut wants = Vec2::new((t * 2.3).sin() + (t * 5.1).cos() * 0.8, (t * 3.1).cos() + (t * 6.3).sin() * 0.7) * FLIES * 0.6;
            let from = g.at - card;
            let far = from.length().max(1e-3);
            if quick && far < FRIGHT {
                wants += from / far * FLIES * 2.1;
            } else if !quick && far < SEEN {
                wants -= from / far * FLIES * 0.2;
            }
            g.way += (wants - g.way) * (1.0 - (-5.0 * dt).exp());
            g.at += g.way * dt;
            for (at, way, most) in [(&mut g.at.x, &mut g.way.x, FIELD - 0.03), (&mut g.at.y, &mut g.way.y, SOIL - 0.03)] {
                if *at < 0.03 || *at > most {
                    (*at, *way) = (at.clamp(0.03, most), -*way);
                }
            }
            let on = g.at - card;
            if on.abs().cmple(CARD).all() {
                (g.sticks, more) = (Some(on), true);
            }
        }
        more
    }
}
