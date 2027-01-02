//! Sleeping till morning: whoever goes to bed, everybody in the house sleeps, hears what was done since the
//! last night, and gets up beside that bed.

use super::{BODY, HEAD, Heard, Kind, Play, STEP, Wish, push_out, smooth};
use crate::house::House;
use glam::{Vec2, Vec3};

/// The hour a night's sleep ends.
pub(super) const MORNING: f32 = 7.0;
/// The hour at which time stops for whoever is still up.
const CURFEW: f32 = 5.0;
/// The hour from which one can sleep, until [`MORNING`].
const BEDTIME: f32 = 16.0;
/// Seconds it takes to sleep through a night, besides those for which what was done is read.
pub(super) const NIGHT: f32 = 3.0;
/// And until it is dark, or light again.
const FALLS: f32 = 0.95;
/// It is dark by then, and the clock goes on to the morning.
const TURNS: f32 = 1.3;

/// From then on it gets light. What was done is there to be read until a key is pressed.
const READS: f32 = NIGHT - FALLS;

/// What was done in the house since the last night.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Tally {
    /// The day, and the part of it, when it was begun.
    pub since: f32,
    pub harvests: u32,
    pub sown: u32,
    pub grown: u32,
    pub died: u32,
    pub earned: u32,
    pub spent: u32,
    pub litres: f32,
}

/// A night that is slept through.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Night {
    /// Which one it is since the game was started, so that nobody sleeps the same one twice.
    pub number: u32,
    /// The seat of whoever went to bed, and where they stood.
    pub who: u8,
    pub at: Vec3,
    /// Seconds since then.
    pub gone: f32,
    /// What was done, as soon as it is known.
    pub tally: Option<Tally>,
}

impl Night {
    /// How much of the account of the day is there to be read, 0 to 1.
    pub fn told(&self) -> f32 {
        const COMES: f32 = 0.5;
        if self.tally.is_none() { 0.0 } else { smooth(((self.gone - TURNS) / COMES).min((READS - self.gone) / COMES + 1.0)) }
    }
}

impl Play {
    /// Whether it is late enough to sleep, or still so early that the night is not over.
    pub fn sleepy(&self) -> bool {
        !(MORNING..BEDTIME).contains(&self.hour())
    }

    /// Whether they stayed up so long that time stands still, and nothing grows, until they sleep.
    pub fn up_all_night(&self) -> bool {
        /// Hours before the morning that are left out: whoever gets up is not late because of some rounding.
        const SPARE: f32 = 0.1;
        !self.creative() && (CURFEW..MORNING - SPARE).contains(&self.hour())
    }

    /// The next time at which the clock stops.
    pub(super) fn curfew(&self) -> f32 {
        if self.creative() {
            return f32::INFINITY;
        }
        let at = (self.time - CURFEW / 24.0).floor() + 1.0 + CURFEW / 24.0;
        // (Never a hair before the hour because of its rounding.)
        if at.fract() * 24.0 < CURFEW { at.next_up() } else { at }
    }

    /// Says once that time stands still, when it does. True for as long as that lasts.
    pub(super) fn stays_up(&mut self) -> bool {
        let late = self.up_all_night();
        if late && !self.told_late && !self.guest {
            self.speed = 0;
            self.note(Kind::Sleep, "TIME STOPS AND NOTHING GROWS UNTIL YOU SLEEP. GO TO BED");
        }
        self.told_late = late;
        if late {
            self.owed = 0.0;
        }
        late
    }

    /// Why nobody can go to bed now; nothing if they can.
    pub(super) fn awake_because(&self) -> Option<String> {
        if !self.sleepy() && !self.creative() {
            Some(format!("YOU CAN SLEEP FROM {} ON", self.clock.at(BEDTIME)))
        } else if self.guest && self.still {
            Some("THE HOST IS IN THE MENU. WAIT A MOMENT".into())
        } else {
            None
        }
    }

    /// Somebody lies down. The house goes dark for everybody, and it is morning when it can be seen again.
    pub(crate) fn go_to_bed(&mut self, who: u8, at: Vec3) {
        if self.night.is_none() {
            self.fall_asleep(Night { number: self.nights + 1, who, at, gone: 0.0, tally: None });
        }
    }

    /// Takes part in a night, unless it is one that was slept through already. The account of it may come later.
    pub(crate) fn sleeps_too(&mut self, night: Night) {
        match &mut self.night {
            Some(own) if own.number == night.number => own.tally = own.tally.or(night.tally),
            _ if night.number > self.nights => self.fall_asleep(night),
            _ => {}
        }
    }

    fn fall_asleep(&mut self, night: Night) {
        (self.nights, self.night, self.trip) = (night.number, Some(night), None);
        self.heard_from_afar.push(Heard::Sit);
    }

    /// Whether somebody at `at` is beside a bed of the house.
    pub(super) fn by_a_bed(at: Vec3, house: &House) -> bool {
        const NEAR: f32 = super::REACH + 0.5;
        house.beds.iter().any(|(lo, hi)| at.clamp(*lo, *hi).with_y(at.y).distance(at) < NEAR)
    }

    /// How dark it is before the eyes of somebody who sleeps, 0 to 1.
    pub(super) fn dark_of_night(&self) -> f32 {
        self.night.map_or(0.0, |n| smooth((n.gone / FALLS).min((NIGHT - n.gone) / FALLS)))
    }

    /// Lets a little of the night go by. False if nobody sleeps. The account of the day stays until somebody
    /// has seen enough of it: every player for themselves.
    pub(super) fn dream(&mut self, w: &Wish, house: &House, dt: f32) -> bool {
        let Some(mut night) = self.night else { return false };
        let (before, read) = (night.gone, night.told() >= 1.0);
        night.gone += dt;
        if night.tally.is_some() && before <= READS {
            night.gone = if w.used && read { READS.next_up() } else { night.gone.min(READS) };
        }
        if before < TURNS && night.gone >= TURNS {
            if !self.guest {
                self.sleep();
                night.tally = Some(std::mem::replace(&mut self.tally, Tally { since: self.time, ..Tally::default() }));
            }
            if night.who != self.seat {
                self.gets_up_beside(&night, house);
            }
        }
        if before <= READS && night.gone > READS {
            self.tell(format!("GOOD MORNING. DAY {}", self.time.floor()));
        }
        self.night = Some(night).filter(|n| n.gone < NIGHT);
        true
    }

    /// Lets everything grow until the next morning.
    fn sleep(&mut self) {
        let to = (self.time - MORNING / 24.0).floor() + 1.0 + MORNING / 24.0;
        const NAPS: usize = 60;
        let each = (to - self.time) / NAPS as f32;
        for _ in 0..NAPS {
            self.time += each;
            self.grow(each);
        }
        self.speed = 0;
        self.done.nights += 1;
        self.count();
    }

    /// Places to stand beside another, each with nothing in it and nothing between, and apart from one another.
    pub(super) fn free_around(&self, middle: Vec3, house: &House) -> Vec<Vec3> {
        /// How far from it, or a little further where it is narrow.
        const AWAY: [f32; 3] = [0.7, 1.1, 1.5];
        const WAYS: usize = 8;
        /// At the height of the belt nothing may be between them, such as a wall.
        const BELT: f32 = 1.0;
        let free = |at: Vec3| {
            let flat = Vec2::new(at.x, at.z);
            let clear = self.solids(house).filter(|s| s.hi.y > at.y + STEP && s.lo.y < at.y + HEAD).all(|s| push_out(flat, BODY, s.lo, s.hi).is_none());
            let way = at - middle;
            clear && self.cast(house, middle + Vec3::Y * BELT, way.normalize_or(Vec3::X), way.length()).is_none()
        };
        let around = AWAY.iter().flat_map(|far| (0..WAYS).map(move |i| (far, i as f32 / WAYS as f32 * std::f32::consts::TAU))).map(|(far, a)| middle + Vec3::new(a.sin(), 0.0, a.cos()) * *far);
        let mut places: Vec<Vec3> = Vec::new();
        for at in around.filter(|at| free(*at)) {
            if places.iter().all(|p| p.distance(at) > BODY * 2.0) {
                places.push(at);
            }
        }
        places
    }

    /// Stands near whoever went to bed, looking at them: every seat in a place of its own.
    fn gets_up_beside(&mut self, night: &Night, house: &House) {
        // (Counted without the sleeper, and all count the same.)
        let turn = if self.seat < night.who { self.seat } else { self.seat - 1 } as usize;
        let places = self.free_around(night.at, house);
        self.feet = places.get(turn).or(places.last()).copied().unwrap_or(night.at);
        let to = night.at - self.feet;
        (self.yaw, self.pitch, self.going, self.crouched) = ((-to.x).atan2(-to.z).rem_euclid(std::f32::consts::TAU), -0.1, Vec2::ZERO, 0.0);
    }

    /// Notices what money came and went, and what was picked, by whomever.
    pub(super) fn count(&mut self) {
        let now = (self.stock.money, self.harvests, self.water.used);
        let Some((money, harvests, used)) = self.counted.replace(now) else {
            // The first look at a house: nothing of it was done just now.
            if self.tally.since == 0.0 {
                self.tally.since = self.time;
            }
            return;
        };
        self.tally.earned += now.0.saturating_sub(money);
        self.tally.spent += money.saturating_sub(now.0);
        self.tally.harvests += now.1.saturating_sub(harvests);
        self.done.earned += now.0.saturating_sub(money);
        self.done.harvests += now.1.saturating_sub(harvests);
        self.tally.litres += (now.2 - used).max(0.0);
    }

    /// Counts what is told of plants.
    pub(super) fn counts(&mut self, kind: Kind) {
        match kind {
            Kind::Grown => {
                self.tally.grown += 1;
                self.done.grown += 1;
            }
            Kind::Dead => self.tally.died += 1,
            _ => {}
        }
    }
}
