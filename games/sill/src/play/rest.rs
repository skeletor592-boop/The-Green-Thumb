//! Sitting down in the yard, on a log by the fire or on a bench; and the lamps, which go on by themselves at dusk.

use super::{BODY, Heard, Play, Wish};
use crate::house::{House, Room, Seat, Site};
use glam::{Vec2, Vec3};

/// The hours at which the lamps of the houses go on and off.
const DUSK: f32 = 18.5;
const DAYLIGHT: f32 = 6.5;

impl Play {
    /// Turns the lamps on when the sun has gone down, and off when it is up again. In between everybody does as they
    /// like with them.
    pub(super) fn dusk(&mut self) {
        let evening = !(DAYLIGHT..DUSK).contains(&self.hour());
        let was = self.evening.replace(evening);
        if was.is_none_or(|was| was == evening) {
            return;
        }
        let own = |r: &Room| r.lamp().is_some_and(|at| self.owns(Site::at(at)));
        self.lamps = if evening { Room::ALL.into_iter().filter(own).collect() } else { Vec::new() };
        self.heard_from_afar.push(Heard::Lamp);
    }

    /// Sits down on something, beside whoever is there already.
    pub(super) fn take_seat(&mut self, which: usize, w: &Wish, house: &House) {
        let Some(seat) = house.seats.get(which) else { return };
        let free = self.place_on(seat);
        self.hint = if free.is_some() { "SIT DOWN" } else { "THERE IS NO ROOM LEFT" }.into();
        if !w.used {
            return;
        }
        let Some(at) = free else { return self.heard.push(Heard::Refuse) };
        (self.sitting, self.feet, self.going, self.rises) = (Some(Seat { at, ..*seat }), at, Vec2::ZERO, None);
        (self.yaw, self.pitch) = (seat.yaw, self.pitch.clamp(-0.4, 0.2));
        self.heard.push(Heard::Sit);
        self.tell("WALK TO GET UP");
    }

    /// The nearest place on a seat where nobody sits.
    fn place_on(&self, seat: &Seat) -> Option<Vec3> {
        /// From the middle of one person to the middle of the next.
        const APART: f32 = 0.62;
        let size = seat.hi - seat.lo;
        let along = if size.x > size.z { Vec3::X } else { Vec3::Z };
        let places = [-0.5, 0.5].map(|i| seat.at + along * APART * i);
        let taken = |at: &Vec3| self.others.iter().any(|o| o.body.sits && o.body.feet.distance(*at) < APART * 0.8);
        places.into_iter().filter(|at| !taken(at)).min_by(|a, b| a.distance(self.feet).total_cmp(&b.distance(self.feet)))
    }

    /// One frame on a seat: one looks around, and gets up by walking or jumping. False if nobody sits there.
    pub(super) fn stays_seated(&mut self, w: &Wish, dt: f32) -> bool {
        /// How far to each side somebody who sits can turn.
        const TURNS: f32 = 1.9;
        const SOON: f32 = 3.5;
        /// A stick that is not quite still is not a wish to go.
        const MEANT: f32 = 0.35;
        let down = self.sitting.is_some() as u8 as f32;
        self.sunk += (down - self.sunk).clamp(-SOON * dt, SOON * dt);
        // (Asleep, or on the way to another house, one is somewhere else.)
        let Some(seat) = self.sitting.filter(|s| s.at.distance(self.feet) < 0.1) else {
            self.sitting = None;
            return false;
        };
        if w.walk.length() > MEANT || w.jump {
            let way = Vec3::new(-seat.yaw.sin(), 0.0, -seat.yaw.cos());
            let deep = ((seat.hi - seat.lo) * 0.5 * way.abs()).element_sum();
            let middle = (seat.lo + seat.hi) * 0.5;
            let out = deep + BODY + 0.02 - (seat.at - middle).dot(way);
            self.feet = seat.at + way * out;
            self.sitting = None;
            return false;
        }
        use std::f32::consts::{PI, TAU};
        let off = (self.yaw - w.turn.x - seat.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw = (seat.yaw + off.clamp(-TURNS, TURNS)).rem_euclid(TAU);
        self.pitch = (self.pitch - w.turn.y).clamp(-1.3, 1.5);
        self.crouched += (0.0 - self.crouched) * (1.0 - (-10.0 * dt).exp());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{play::Thing, testing::{home, look_from}};

    #[test]
    fn the_lamps_go_on_at_dusk_and_off_in_the_morning() {
        let mut p = Play::bare();
        let all = Room::ALL.into_iter().filter(|r| r.lamp().is_some()).count();
        p.time = 2.0 + 18.45 / 24.0;
        p.pass(0.01);
        assert!(p.lamps.is_empty());
        p.time = 2.0 + 18.55 / 24.0;
        p.pass(0.01);
        assert_eq!(p.lamps.len(), all);
        // What is turned off after that stays off.
        p.lamps.pop();
        p.pass(0.01);
        assert_eq!(p.lamps.len(), all - 1);
        p.time = 3.0 + 7.0 / 24.0;
        p.pass(0.01);
        assert!(p.lamps.is_empty());
        // In houses that are not theirs nobody turns on anything.
        p.bought = Site::Cabin;
        p.time = 3.0 + 19.0 / 24.0;
        p.pass(0.01);
        assert!(!p.lamps.is_empty() && p.lamps.iter().all(|r| r.lamp().is_some_and(|at| Site::at(at) == Site::Cabin)));
        // And a game that is opened at night is as it was left.
        let mut p = Play::bare();
        p.time = 2.0 + 22.0 / 24.0;
        p.pass(0.01);
        assert!(p.lamps.is_empty());
    }

    #[test]
    fn one_sits_down_on_every_log_and_bench_and_gets_up_before_it() {
        let h = home();
        for seat in &h.house.seats {
            let mut p = Play::bare();
            p.tool = crate::play::Tool::Hands;
            let way = Vec3::new(-seat.yaw.sin(), 0.0, -seat.yaw.cos());
            let middle = (seat.lo + seat.hi) * 0.5;
            look_from(&mut p, seat.at + way * 1.0, middle);
            p.step(&Wish::default(), &h.house, &h.light, 0.016);
            assert!(matches!(p.thing, Some(Thing::Seat(_))), "{seat:?}: {}", p.hint);
            p.step(&Wish { used: true, ..Wish::default() }, &h.house, &h.light, 0.016);
            assert!(p.sitting.is_some() && p.body().sits);
            let at = p.feet;
            for _ in 0..60 {
                p.step(&Wish { turn: Vec2::new(0.1, 0.0), ..Wish::default() }, &h.house, &h.light, 0.016);
            }
            assert!(p.feet == at && p.eye().y - at.y < 1.2);
            p.step(&Wish { walk: Vec2::new(0.0, 1.0), ..Wish::default() }, &h.house, &h.light, 0.016);
            assert!(p.sitting.is_none() && (p.feet - middle).dot(way) > 0.2, "{seat:?}: {}", p.feet);
        }
    }
    #[test]
    fn nothing_is_put_on_a_fence() {
        use crate::plants::PotKind;
        let h = &home().house;
        let p = Play::bare();
        assert!(h.fences.len() > 6);
        for (lo, hi) in &h.fences {
            let top = ((*lo + *hi) * 0.5).with_y(hi.y);
            assert_eq!(p.fits(PotKind::Seedling, top, h), Err("NOTHING STANDS ON THE FENCE"), "{top}");
        }
        // Nor on its side, though on the walls of the house all is as it was.
        let (lo, hi) = h.fences[0];
        let middle = (lo + hi) * 0.5;
        assert!(h.on_fence(Vec3::new(middle.x, 1.0, hi.z + 0.1), true, 0.1) && !h.on_fence(Vec3::new(middle.x, 1.0, hi.z + 0.6), true, 0.1));
        // And the ground beside it is free.
        assert!(!h.on_fence(Vec3::new(middle.x, lo.y, hi.z + 0.15), false, 0.1));
    }

    #[test]
    fn a_tree_by_the_side_of_its_bed_stays_small_and_says_why() {
        use crate::{foods::Food, plants::{PotKind, SAPLING, Species}, play::{Mode, Plant}, shelves::{Shelf, ShelfKind}};
        let h = home();
        let bed = ShelfKind::ALL.into_iter().find(|k| k.def().id == "bed-timber-wide-low").expect("it");
        let grown = |off: f32| {
            let mut p = Play::bare();
            p.set_mode(Mode::Creative);
            let middle = Vec3::new(6.5, crate::house::LOW, 15.0);
            p.stand_shelf(Shelf { id: 900, kind: bed, at: middle, turn: 0, tank: 0.0 }, &h.house);
            let soil = p.shelves[0].soil().expect("soil");
            let at = ((soil.lo + soil.hi) * 0.5).with_y(soil.hi.y) + Vec3::X * off;
            let mut pot = p.fresh(PotKind::Tree, at);
            (pot.soil, pot.wet, pot.plant) = (1.0, 0.8, Some(Plant::new(Species::Lemon, SAPLING, 1)));
            let id = pot.id;
            p.pots.push(pot);
            p.feed(id, Food::Plain);
            for _ in 0..40 {
                p.grow(0.5);
                p.pots[0].wet = 0.8;
            }
            let pot = p.pots[0].clone();
            (pot.plant.as_ref().expect("lives").age, p.wrong_with(&pot).iter().any(|w| w.contains("SIDE OF THE BED")))
        };
        assert_eq!(grown(0.0), (1.0, false));
        let (near, nearer) = (grown(0.5), grown(0.58));
        assert!(near.0 < 0.95 && near.1, "{near:?}");
        assert!(nearer.0 < near.0 && nearer.0 >= SAPLING - 0.001 && nearer.1, "{nearer:?}");
    }

    #[test]
    fn a_plant_goes_browner_the_drier_and_the_weaker_it_is() {
        use crate::{plants::{PotKind, Species}, play::Plant};
        let mut pot = Play::bare().fresh(PotKind::White, Vec3::ZERO);
        pot.plant = Some(Plant::new(Species::Basil, 0.8, 1));
        let mut brown = |wet: f32, health: f32| {
            pot.wet = wet;
            pot.plant.as_mut().expect("it").health = health;
            pot.brown()
        };
        assert_eq!(brown(0.6, 1.0), 0.0);
        assert!(brown(0.1, 1.0) > 0.1 && brown(0.02, 1.0) > brown(0.1, 1.0));
        assert!(brown(0.6, 0.5) > 0.3 && brown(0.6, 0.1) > brown(0.6, 0.5));
    }
}
