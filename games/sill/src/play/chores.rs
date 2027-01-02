//! The small games of a gardener: trimming what is overgrown, a remedy for bugs and spots, pollinating flowers, and
//! cooking what was picked. All are played with one button and, for some, whatever one looks around or walks with.
//! Those with more to them have a file each: bugs on the real plant in `hunt.rs`, oil on a leaf in `wipe.rs`, gnats and
//! a card in `swat.rs`, and a bee's flight in `bee.rs`. What comes of the last two is in `play/tasks.rs`.

use super::{Act, Deed, Heard, Item, Play, Plant, Wish, bee::{self, Flight}, hunt::{self, BUGS, Hunt}, swat::{GNATS, Swat}, wipe::Wipe};
use crate::{ails::{Ail, Cure}, house::{House, fittings::Fitting}, plants::Species, young::Way};
use glam::{Quat, Vec2, Vec3};

/// Shoots that are cut in one game.
pub const SHOOTS: usize = 5;
/// Bugs or spots that there are.
pub const PESTS: usize = 6;
/// Puffs for them, and seconds.
pub const PUFFS: u8 = 9;
pub const SECONDS: f32 = 15.0;
/// How wide the field is in which they are; it is 1 high.
pub const FIELD: f32 = 1.7;
/// How far around its middle a puff reaches.
pub const PUFF: f32 = 0.13;
/// The best that flowers can be pollinated.
pub const ROUNDS: usize = 3;
/// Seconds something stays in the pan, and the most points that it can get.
pub const COOKS: f32 = 12.0;
pub const TASTY: usize = 5;

/// How long the result is shown before the plant is done.
pub(super) const SHOWN: f32 = 1.1;
/// How much of an illness goes at once if all of it was hit.
const TAKES_AWAY: f32 = 0.65;
/// Health that a clean cut gives back.
const CLEAN_HELPS: f32 = 0.04;

/// Numbers by chance, which are the same for the same seed.
#[derive(Clone, Copy, Debug)]
pub(super) struct Chance(u32);

impl Chance {
    /// 0 to 1.
    pub(super) fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
}

/// Something to be hit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pest {
    pub at: Vec2,
    to: Vec2,
    pub hit: bool,
}

#[derive(Clone, Debug)]
pub enum Work {
    /// The shears slide along a shoot and back, and are to be closed in the right part of it.
    Trim {
        /// Whether each cut was clean, so far.
        cuts: Vec<bool>,
        /// Where the shears are, 0 to 1, and which way they go.
        at: f32,
        back: bool,
        /// The middle of the right part, and half of how wide it is.
        good: f32,
        half: f32,
    },
    /// Bugs run about, and spots stay where they are.
    Treat {
        cure: Cure,
        ail: Ail,
        pests: Vec<Pest>,
        aim: Vec2,
        puffs: u8,
        left: f32,
        /// Seconds since the last puff.
        puffed: f32,
    },
    /// Bugs on the plant itself.
    Hunt(Hunt),
    /// Oil on a leaf.
    Wipe(Wipe),
    /// Gnats, and a sticky card.
    Swat(Swat),
    /// A bee among flowers.
    Fly(Flight),
    /// The flame goes up while the button is held, and down without. What is in the pan is to stay as hot as it should be.
    Cook {
        on: Fitting,
        what: Vec<(Species, u8)>,
        heat: f32,
        rises: f32,
        /// The middle of what is right, and where that goes.
        good: f32,
        to: f32,
        left: f32,
        /// Seconds that it was right.
        well: f32,
        /// Until it sizzles again.
        sizzles: f32,
    },
}

impl Work {
    /// Half of how much of the heat is right.
    pub const HALF: f32 = 0.14;

    /// Where somebody points, in those that need it.
    pub fn aim(&self) -> Option<Vec2> {
        match self {
            Work::Treat { aim, .. } => Some(*aim),
            Work::Hunt(h) => Some(h.aim),
            Work::Wipe(x) => Some(x.aim),
            Work::Swat(x) => Some(x.aim),
            Work::Fly(x) => Some(x.aim),
            Work::Trim { .. } | Work::Cook { .. } => None,
        }
    }

}

/// Moves what somebody points with, by what they look and walk with.
pub(super) fn points(aim: &mut Vec2, w: &Wish, dt: f32) {
    /// Of the field's height, for each radian that one looks, and for each second that one walks.
    const LOOKS: f32 = 1.2;
    const WALKS: f32 = 0.95;
    *aim += Vec2::new(w.turn.x, w.turn.y) * LOOKS + Vec2::new(w.walk.x, -w.walk.y) * WALKS * dt;
    *aim = aim.clamp(Vec2::ZERO, Vec2::new(FIELD, 1.0));
}

/// A game that goes on just now.
#[derive(Clone, Debug)]
pub struct Chore {
    /// The pot it is about.
    pub id: u32,
    pub work: Work,
    /// Seconds since it was over.
    pub over: Option<f32>,
    chance: Chance,
    /// Seconds until what goes on is heard again.
    hums: f32,
}

impl Chore {
    pub(crate) fn trim(id: u32) -> Self {
        let mut it = Self { id, work: Work::Trim { cuts: Vec::new(), at: 0.0, back: false, good: 0.0, half: 0.0 }, over: None, chance: Chance(id.wrapping_mul(2_654_435_761) | 1), hums: 0.0 };
        it.next_shoot();
        it
    }

    pub(crate) fn treat(id: u32, cure: Cure, ail: Ail) -> Self {
        let mut chance = Chance(id.wrapping_mul(2_654_435_761) | 1);
        // Apart from one another: each in a part of the field of its own.
        const COLUMNS: usize = 3;
        let pests = (0..PESTS).map(|i| {
            let (col, row) = (i % COLUMNS, i / COLUMNS);
            let at = Vec2::new((col as f32 + 0.2 + 0.6 * chance.roll()) / COLUMNS as f32 * FIELD, (row as f32 + 0.2 + 0.6 * chance.roll()) * 0.5);
            Pest { at, to: at, hit: false }
        }).collect();
        Self { id, work: Work::Treat { cure, ail, pests, aim: Vec2::new(FIELD * 0.5, 0.5), puffs: PUFFS, left: SECONDS, puffed: f32::MAX }, over: None, chance, hums: 0.0 }
    }

    /// The game of a remedy that has one of its own. `perches` are places on the leaves, `from` is where one stands.
    pub(crate) fn remedy(id: u32, cure: Cure, ail: Ail, perches: Vec<(Vec3, Vec3)>, from: Vec3) -> Self {
        let mut chance = Chance(id.wrapping_mul(2_654_435_761) | 1);
        let work = match cure {
            Cure::Soap => Hunt::new(ail, perches, from, &mut chance).map(Work::Hunt),
            Cure::Neem => Some(Work::Wipe(Wipe::new(&mut chance))),
            Cure::Traps => Some(Work::Swat(Swat::new(&mut chance))),
            Cure::Copper | Cure::Rescue | Cure::Ladybugs => None,
        };
        match work {
            Some(work) => Self { id, work, over: None, chance, hums: 0.0 },
            None => Self::treat(id, cure, ail),
        }
    }

    pub(crate) fn pollinate(id: u32, seed: u32) -> Self {
        let mut chance = Chance(id.wrapping_mul(2_654_435_761) ^ seed | 1);
        Self { id, work: Work::Fly(Flight::new(&mut chance)), over: None, chance, hums: 0.0 }
    }

    pub(crate) fn cook(on: Fitting, what: Vec<(Species, u8)>, seed: u32) -> Self {
        let work = Work::Cook { on, what, heat: 0.2, rises: 0.0, good: 0.5, to: 0.6, left: COOKS, well: 0.0, sizzles: 0.0 };
        Self { id: 0, work, over: None, chance: Chance(seed.wrapping_mul(2_654_435_761) | 1), hums: 0.0 }
    }

    /// Where the next one is to be cut. Each is a little harder.
    fn next_shoot(&mut self) {
        let roll = self.chance.roll();
        if let Work::Trim { cuts, at, back, good, half } = &mut self.work {
            (*at, *back) = (0.0, false);
            (*good, *half) = (0.3 + 0.5 * roll, 0.13 - 0.01 * cuts.len() as f32);
        }
    }

    /// How many of how many were done well.
    pub fn score(&self) -> (usize, usize) {
        match &self.work {
            Work::Trim { cuts, .. } => (cuts.iter().filter(|c| **c).count(), SHOOTS),
            Work::Treat { pests, .. } => (pests.iter().filter(|p| p.hit).count(), PESTS),
            Work::Hunt(h) => (h.hit(), BUGS),
            Work::Wipe(x) => (x.done(), 100),
            Work::Swat(x) => (x.caught(), GNATS),
            Work::Fly(x) => (x.pollen, bee::FLOWERS),
            Work::Cook { well, .. } => {
                /// So much of the time is enough for the best.
                const ENOUGH: f32 = 0.75;
                (((well / (COOKS * ENOUGH) * TASTY as f32).round() as usize).min(TASTY), TASTY)
            }
        }
    }

    /// Lets a frame go by. Gives what was done in it.
    pub(crate) fn step(&mut self, w: &Wish, house: &House, dt: f32) -> Option<Deed> {
        if let Work::Hunt(h) = &mut self.work {
            h.falls(dt);
        }
        if let Some(over) = &mut self.over {
            *over += dt;
            return None;
        }
        let Self { work, chance, over, .. } = self;
        match work {
            Work::Trim { cuts, at, back, good, half } => {
                /// How much of the shoot in a second.
                const SLIDES: f32 = 0.62;
                const FASTER: f32 = 0.07;
                let by = dt * (SLIDES + FASTER * cuts.len() as f32);
                *at += if *back { -by } else { by };
                if !(0.0..=1.0).contains(at) {
                    (*at, *back) = (at.clamp(0.0, 1.0), !*back);
                }
                if !w.used {
                    return None;
                }
                cuts.push((*at - *good).abs() <= *half);
                if cuts.len() >= SHOOTS {
                    *over = Some(0.0);
                } else {
                    self.next_shoot();
                }
                Some(Deed::Snip)
            }
            Work::Treat { cure, ail, pests, aim, puffs, left, puffed } => {
                points(aim, w, dt);
                *left -= dt;
                *puffed += dt;
                for p in pests.iter_mut().filter(|p| !p.hit && ail.def().bug) {
                    const RUNS: f32 = 0.11;
                    const THERE: f32 = 0.02;
                    if p.at.distance(p.to) < THERE {
                        p.to = (p.at + Vec2::new(chance.roll() - 0.5, chance.roll() - 0.5) * 0.9).clamp(Vec2::splat(0.06), Vec2::new(FIELD - 0.06, 0.94));
                    }
                    p.at += (p.to - p.at).clamp_length_max(RUNS * dt);
                }
                let deed = (w.used && *puffs > 0).then(|| {
                    (*puffs, *puffed) = (*puffs - 1, 0.0);
                    for p in pests.iter_mut().filter(|p| p.at.distance(*aim) <= PUFF) {
                        p.hit = true;
                    }
                    if cure.sprays() { Deed::Spray } else { Deed::Sow }
                });
                if *left <= 0.0 || *puffs == 0 || pests.iter().all(|p| p.hit) {
                    *over = Some(0.0);
                }
                deed
            }
            Work::Hunt(h) => {
                let puffed = h.step(w, chance, |from, way, far| crate::house::cast(&house.solids, from, way, far).map_or(far, |hit| hit.at.distance(from)), dt);
                *over = h.over().then_some(0.0);
                puffed.then_some(Deed::Spray)
            }
            Work::Wipe(x) => {
                let wiped = x.step(w, dt);
                *over = x.over().then_some(0.0);
                wiped.then_some(Deed::Spray)
            }
            Work::Swat(x) => {
                let caught = x.step(w, dt);
                *over = x.over().then_some(0.0);
                caught.then_some(Deed::Sow)
            }
            Work::Fly(x) => {
                let came = x.step(w, dt);
                *over = (x.done() >= 1.0).then_some(0.0);
                match came {
                    bee::Came::Nothing => None,
                    bee::Came::Flower => Some(Deed::Sow),
                    bee::Came::Web => Some(Deed::Clear),
                }
            }
            Work::Cook { heat, rises, good, to, left, well, .. } => {
                /// How quickly the flame answers, and what the pan loses by itself.
                const FLAME: f32 = 2.3;
                const COOLS: f32 = 1.7;
                const FASTEST: f32 = 0.85;
                /// How fast what is right moves, of the whole in a second.
                const MOVES: f32 = 0.16;
                *rises = (*rises + if w.using { FLAME } else { -COOLS } * dt).clamp(-FASTEST, FASTEST);
                *heat += *rises * dt;
                if !(0.0..=1.0).contains(heat) {
                    (*heat, *rises) = (heat.clamp(0.0, 1.0), 0.0);
                }
                if (*to - *good).abs() < 0.01 {
                    *to = 0.2 + 0.6 * chance.roll();
                }
                *good += (*to - *good).clamp(-MOVES * dt, MOVES * dt);
                if (*heat - *good).abs() <= Work::HALF {
                    *well += dt;
                }
                *left -= dt;
                if *left <= 0.0 {
                    *over = Some(0.0);
                }
                None
            }
        }
    }
}

impl Plant {
    /// Whether it is time to trim it.
    pub fn untidy(&self) -> bool {
        !self.dead && self.over >= 1.0
    }
}

impl Play {
    /// Trims an overgrown plant: in the small game, or at once where that is not wanted.
    pub(super) fn begin_trim(&mut self, id: u32) {
        if self.games {
            self.chore = Some(Chore::trim(id));
            return self.heard.push(Heard::Choose);
        }
        /// As good as somebody in a hurry does it.
        const FAIR: u8 = 3;
        self.finish_trim(id, FAIR);
    }

    /// Gives a remedy to what is ill, in the same way. False if there is nothing to aim at.
    pub(crate) fn begin_treat(&mut self, id: u32, cure: Cure, house: &House) -> bool {
        let sick = self.pot(id).and_then(|p| p.plant.as_ref()).and_then(|p| p.sick);
        let Some(sick) = sick.filter(|_| self.games) else { return false };
        let perches = if cure == Cure::Soap { self.perches(id, house) } else { Vec::new() };
        self.chore = Some(Chore::remedy(id, cure, sick.ail, perches, self.eye()));
        self.heard.push(Heard::Choose);
        true
    }

    /// Places on the leaves of a plant, and which way each looks.
    fn perches(&self, id: u32, house: &House) -> Vec<(Vec3, Vec3)> {
        let Some((pot, plant)) = self.pot(id).and_then(|p| Some((p, p.plant.as_ref()?))) else { return Vec::new() };
        // (What is ill is not on it: its bugs are those that run about.)
        let well = Plant { sick: None, ..plant.clone() };
        let on = plant.species.climbs().then(|| crate::plants::Support::near(house.solids.iter().chain(self.built.iter().map(|b| &b.1)), pot.at, pot.turn, pot.kind.soil_height(pot.soil))).flatten();
        let pile = crate::young::looks::grown_in(pot, &well, pot.at, pot.turn, house, on);
        let about = Quat::from_rotation_y(pot.turn);
        crate::ails::places(&pile, hunt::PERCHES, &mut crate::shape::Dice::new(plant.seed)).into_iter().map(|(at, up)| (pot.at + about * at, about * up)).collect()
    }

    /// What is left of a plant after it was trimmed: tidy, and the better the cleaner the cuts were.
    pub(super) fn trim(&mut self, id: u32, clean: u8) -> u16 {
        let clean = clean.min(SHOOTS as u8);
        let Some(p) = self.pots.iter_mut().find(|p| p.id == id).and_then(|p| p.plant.as_mut()).filter(|p| p.untidy()) else { return 0 };
        (p.over, p.told_over) = (0.0, false);
        p.health = (p.health + CLEAN_HELPS * clean as f32).min(1.0);
        let species = p.species;
        // Good shoots can be used.
        let pieces = if species.way() == Way::Seed { 0 } else { clean as u16 / 2 };
        self.stock.add(Item::Cutting(species), pieces);
        pieces
    }

    fn finish_trim(&mut self, id: u32, clean: u8) {
        let Some(at) = self.pot(id).map(|p| p.at) else { return };
        let pieces = self.trim(id, clean);
        self.acts.push(Act::Trim { id, clean });
        self.heard.push(Heard::Harvest);
        self.does(Deed::Snip, at);
        self.tell(match pieces {
            0 => "TRIMMED: IT LOOKS GOOD AGAIN".into(),
            1 => "TRIMMED. 1 CUTTING FOR THE BAG".into(),
            n => format!("TRIMMED. {n} CUTTINGS FOR THE BAG"),
        });
    }

    /// Gives a remedy that was aimed so well, 0 to 1.
    pub(super) fn treat_well(&mut self, id: u32, cure: Cure, well: f32) {
        self.treat(id, cure);
        if let Some(s) = self.pots.iter_mut().find(|p| p.id == id).and_then(|p| p.plant.as_mut()).and_then(|p| p.sick.as_mut()) {
            s.much *= 1.0 - TAKES_AWAY * well.clamp(0.0, 1.0);
        }
    }

    /// A frame of the game that goes on.
    pub(super) fn work(&mut self, w: &Wish, house: &House, dt: f32) {
        let Some(mut chore) = self.chore.take() else { return };
        self.hint.clear();
        if matches!(chore.work, Work::Cook { .. }) {
            return self.cooks(chore, w, house, dt);
        }
        // (Somebody else may have taken the plant away, or trimmed it.)
        let Some(pot) = self.pot(chore.id).filter(|p| p.plant.is_some()) else { return };
        let at = pot.at;
        self.aim = Some(chore.id);
        if w.remove && chore.over.is_none() {
            return self.tell("LEFT AS IT WAS");
        }
        let was = chore.score().0;
        if let Some(deed) = chore.step(w, house, dt) {
            self.heard.extend(deed.heard());
            self.heard.push(if chore.score().0 > was { Heard::Harvest } else { Heard::Choose });
            self.does(deed, at);
        }
        // What goes on is heard: wings, and a cloth on a leaf.
        if chore.over.is_none() {
            const WINGS: f32 = 0.36;
            const WIPES: f32 = 0.3;
            let (sound, often) = match &chore.work {
                Work::Fly(_) => (Some(Heard::Buzz), WINGS),
                Work::Wipe(x) if x.wipes => (Some(Heard::Wipe), WIPES),
                _ => (None, 0.0),
            };
            chore.hums -= dt;
            if let Some(sound) = sound.filter(|_| chore.hums <= 0.0) {
                chore.hums = often;
                self.heard.push(sound);
            }
        }
        // The eye goes to the plant, and comes back when it is over.
        if let Work::Hunt(h) = &chore.work {
            self.near.get_or_insert((self.lens, self.yaw, self.pitch));
            let (eye, way) = h.eye();
            (self.lens, self.yaw, self.pitch) = (Some(eye), (-way.x).atan2(-way.z), way.y.asin());
        }
        if chore.over.is_none_or(|t| t < SHOWN) {
            self.chore = Some(chore);
            return;
        }
        let (done, of) = chore.score();
        match chore.work {
            Work::Trim { .. } => self.finish_trim(chore.id, done as u8),
            Work::Fly(x) => self.finish_pollen(chore.id, x.stars() as u8),
            Work::Cook { .. } => {}
            Work::Hunt(Hunt { ail, .. }) => self.finish_treat(chore.id, Cure::Soap, done as f32 / of as f32, format!("{done} OF {of} HIT. THE {} WILL", ail.def().name)),
            Work::Wipe(_) => self.finish_treat(chore.id, Cure::Neem, done as f32 / of as f32, format!("{done}% OF THE LEAF SHINES. WHAT IT HAD WILL")),
            Work::Swat(_) => self.finish_treat(chore.id, Cure::Traps, done as f32 / of as f32, format!("{done} OF {of} CAUGHT. THE GNATS WILL")),
            Work::Treat { cure, ail, .. } => self.finish_treat(chore.id, cure, done as f32 / of as f32, format!("{done} OF {of} HIT. THE {} WILL", ail.def().name)),
        }
    }

    /// Uses a package up, aimed so well, and says what came of it.
    fn finish_treat(&mut self, id: u32, cure: Cure, well: f32, says: String) {
        if self.pot(id).is_none_or(|p| p.takes_cure(cure).is_err()) || !self.stock.take(Item::Cure(cure)) {
            return;
        }
        self.treat_well(id, cure, well);
        self.acts.push(Act::Treat { id, cure, well });
        self.tell(format!("{says} {}BE GONE", if well >= 1.0 { "VERY SOON " } else { "SOON " }));
    }
}
