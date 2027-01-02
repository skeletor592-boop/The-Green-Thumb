//! What is pointed out to a player for a few seconds, through walls: the plant that a notification is about, and
//! whatever a friend points at.

use super::{Heard, Play, REACH};
use crate::house::{House, Site, called};
use glam::Vec3;

/// Seconds one of them is there.
pub const LASTS: f32 = 7.0;
/// Seconds between one and the next of the same friend.
const PAUSE: f32 = 0.35;

/// What is pointed out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Marked {
    /// A plant, by its seed: wherever it is carried.
    Plant(u32),
    Place(Vec3),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark {
    pub to: Marked,
    /// Whose finger it is, if it is somebody's.
    pub seat: Option<u8>,
    /// Seconds it has been there.
    pub since: f32,
}

impl Play {
    /// Points out a plant to this player. What it says instead if that is not to be seen from here.
    pub fn point_out(&mut self, plant: u32) -> Result<(), String> {
        let here = self.site();
        let all: Vec<Vec3> = self.pots.iter().filter(|p| p.plant.as_ref().is_some_and(|x| x.seed == plant)).map(|p| p.at).collect();
        if all.iter().any(|at| Site::at(*at) == here) {
            self.marks.retain(|m| m.seat.is_some());
            self.marks.push(Mark { to: Marked::Plant(plant), seat: None, since: 0.0 });
            return Ok(());
        }
        Err(match all.first() {
            Some(at) => format!("IT IS AT THE {}, IN THE {}", Site::at(*at).name(), called(*at)),
            None => "THAT PLANT IS NOT THERE ANY MORE".into(),
        })
    }

    /// Somebody points at a place. False if that was too soon after the last time.
    pub fn pinged(&mut self, seat: u8, at: Vec3) -> bool {
        if self.marks.iter().any(|m| m.seat == Some(seat) && m.since < PAUSE) {
            return false;
        }
        self.marks.retain(|m| m.seat != Some(seat));
        self.marks.push(Mark { to: Marked::Place(at), seat: Some(seat), since: 0.0 });
        if Site::at(at) == self.site() {
            self.heard_from_afar.push(Heard::Ping);
        }
        true
    }

    /// What the player would point at: the plant before them, or the first thing that is there. None for the sky.
    pub fn points_at(&self, house: &House) -> Option<Vec3> {
        /// As far as one sees in any of the yards.
        const FAR: f32 = REACH * 20.0;
        /// How far over what is pointed at the sign is.
        const OVER: f32 = 0.12;
        if let Some(pot) = self.aimed() {
            return Some(Self::top(pot));
        }
        self.cast(house, self.eye(), self.ahead(), FAR).map(|h| h.at + h.normal * OVER)
    }

    /// Just over what grows in a pot.
    fn top(pot: &super::Pot) -> Vec3 {
        const OVER: f32 = 0.16;
        let tall = pot.plant.as_ref().map_or(0.0, |x| x.species.trunk(pot.kind, x.age) + x.species.def().tall * x.age * x.species.spreads(pot.kind, x.age));
        pot.at + Vec3::Y * (pot.kind.def().height + tall + OVER)
    }

    /// Where the sign for it is now. None if it is in another house, or gone.
    pub fn marked_at(&self, mark: &Mark) -> Option<Vec3> {
        let here = self.site();
        let at = match mark.to {
            Marked::Place(at) => Some(at),
            Marked::Plant(seed) => self.pots.iter().find(|p| Site::at(p.at) == here && p.plant.as_ref().is_some_and(|x| x.seed == seed)).map(Self::top),
        };
        at.filter(|at| Site::at(*at) == here)
    }

    /// What grows where a mark for a plant is.
    pub fn marked_plant(&self, mark: &Mark) -> Option<&'static str> {
        let Marked::Plant(seed) = mark.to else { return None };
        self.pots.iter().filter_map(|p| p.plant.as_ref()).find(|x| x.seed == seed).map(|x| x.species.def().name)
    }

    pub(super) fn pass_marks(&mut self, dt: f32) {
        self.marks.iter_mut().for_each(|m| m.since += dt);
        self.marks.retain(|m| m.since < LASTS);
    }
}
