//! The small games of a gardener: trimming what is overgrown, getting at bugs and spots with a remedy, pulling weeds,
//! pollinating flowers, and cooking what was picked. All are played with one button and, for some, whatever one looks
//! around or walks with. What comes of the last three is in `play/tasks.rs`.

use super::{Act, Deed, Heard, Item, Play, Plant, Wish};
use crate::{ails::{Ail, Cure}, house::fittings::Fitting, plants::Species, young::Way};
use glam::Vec2;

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
/// Weeds that there are, seedlings that are to stay, and seconds for them.
pub const WEEDS: usize = 6;
pub const SEEDLINGS: usize = 4;
pub const WEED_SECONDS: f32 = 20.0;
/// How far from its middle a weed can be taken hold of.
pub const GRASP: f32 = 0.1;
/// The flowers, where they are, and how far around one it can be touched.
pub const FLOWERS: [Vec2; 5] = [Vec2::new(0.32, 0.34), Vec2::new(0.62, 0.68), Vec2::new(0.88, 0.28), Vec2::new(1.14, 0.7), Vec2::new(1.4, 0.36)];
pub const FLOWER: f32 = 0.15;
/// How often they are to be pollinated, and how many flowers it is the first time. Each time it is one more.
pub const ROUNDS: usize = 3;
const FIRST_FLOWERS: usize = 3;
/// Seconds from one flower that is shown to the next, and how much of that it is lit.
const SHOWS: f32 = 0.55;
const LIT: f32 = 0.38;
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
struct Chance(u32);

impl Chance {
    /// 0 to 1.
    fn roll(&mut self) -> f32 {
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

/// Something small that grows in a bed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sprout {
    pub at: Vec2,
    pub weed: bool,
    /// It was pulled out.
    pub out: bool,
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
    /// Weeds among seedlings. Each is held until it comes out with its root.
    Weed {
        sprouts: Vec<Sprout>,
        aim: Vec2,
        left: f32,
        /// Which one is held, and how far out it is, 0 to 1.
        on: Option<usize>,
        pulled: f32,
    },
    /// Flowers light up one after the other, and are to be touched in the same order.
    Pollinate {
        order: Vec<usize>,
        /// How many of them were touched.
        touched: usize,
        /// Seconds since the first one began to be shown.
        shown: f32,
        aim: Vec2,
        round: usize,
        won: usize,
        /// The flower that was touched last, whether it was the right one, and seconds since then.
        last: Option<(usize, bool, f32)>,
    },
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
            Work::Treat { aim, .. } | Work::Weed { aim, .. } | Work::Pollinate { aim, .. } => Some(*aim),
            Work::Trim { .. } | Work::Cook { .. } => None,
        }
    }

    /// The flower that is lit just now, while they are shown.
    pub fn lit(&self) -> Option<usize> {
        let Work::Pollinate { order, shown, .. } = self else { return None };
        let i = (*shown / SHOWS).floor();
        (*shown >= 0.0 && shown - i * SHOWS < LIT).then(|| order.get(i as usize).copied()).flatten()
    }

    /// Whether the flowers are still being shown.
    pub fn watches(&self) -> bool {
        matches!(self, Work::Pollinate { order, shown, .. } if *shown < order.len() as f32 * SHOWS)
    }
}

/// Moves what somebody points with, by what they look and walk with.
fn points(aim: &mut Vec2, w: &Wish, dt: f32) {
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
}

impl Chore {
    pub(crate) fn trim(id: u32) -> Self {
        let mut it = Self { id, work: Work::Trim { cuts: Vec::new(), at: 0.0, back: false, good: 0.0, half: 0.0 }, over: None, chance: Chance(id.wrapping_mul(2_654_435_761) | 1) };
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
        Self { id, work: Work::Treat { cure, ail, pests, aim: Vec2::new(FIELD * 0.5, 0.5), puffs: PUFFS, left: SECONDS, puffed: f32::MAX }, over: None, chance }
    }

    pub(crate) fn weed(id: u32) -> Self {
        let mut chance = Chance(id.wrapping_mul(2_654_435_761) | 1);
        const COLUMNS: usize = 5;
        // Which of the places have something that is to stay: as many as there are of those, by chance.
        let mut stay = [false; WEEDS + SEEDLINGS];
        stay[..SEEDLINGS].fill(true);
        for i in (1..stay.len()).rev() {
            stay.swap(i, (chance.roll() * (i + 1) as f32) as usize % (i + 1));
        }
        let sprouts = stay.into_iter().enumerate().map(|(i, stays)| {
            let (col, row) = (i % COLUMNS, i / COLUMNS);
            let at = Vec2::new((col as f32 + 0.3 + 0.4 * chance.roll()) / COLUMNS as f32 * FIELD, (row as f32 + 0.3 + 0.4 * chance.roll()) * 0.5);
            Sprout { at, weed: !stays, out: false }
        }).collect();
        Self { id, work: Work::Weed { sprouts, aim: Vec2::new(FIELD * 0.5, 0.5), left: WEED_SECONDS, on: None, pulled: 0.0 }, over: None, chance }
    }

    pub(crate) fn pollinate(id: u32, seed: u32) -> Self {
        let chance = Chance(id.wrapping_mul(2_654_435_761) ^ seed | 1);
        let work = Work::Pollinate { order: Vec::new(), touched: 0, shown: 0.0, aim: Vec2::new(FIELD * 0.5, 0.5), round: 0, won: 0, last: None };
        let mut it = Self { id, work, over: None, chance };
        it.next_flowers();
        it
    }

    pub(crate) fn cook(on: Fitting, what: Vec<(Species, u8)>, seed: u32) -> Self {
        let work = Work::Cook { on, what, heat: 0.2, rises: 0.0, good: 0.5, to: 0.6, left: COOKS, well: 0.0, sizzles: 0.0 };
        Self { id: 0, work, over: None, chance: Chance(seed.wrapping_mul(2_654_435_761) | 1) }
    }

    /// Other flowers, one more than last time, and never the same one twice running.
    fn next_flowers(&mut self) {
        /// Seconds until the first is shown.
        const SOON: f32 = 0.7;
        let Self { work: Work::Pollinate { order, touched, shown, round, .. }, chance, .. } = self else { return };
        order.clear();
        for _ in 0..FIRST_FLOWERS + *round {
            let others: Vec<usize> = (0..FLOWERS.len()).filter(|f| order.last() != Some(f)).collect();
            order.push(others[(chance.roll() * others.len() as f32) as usize % others.len()]);
        }
        (*touched, *shown) = (0, -SOON);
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
            // (A seedling that was torn out counts against them.)
            Work::Weed { sprouts, .. } => {
                let out = |weed: bool| sprouts.iter().filter(|s| s.out && s.weed == weed).count();
                (out(true).saturating_sub(out(false)), WEEDS)
            }
            Work::Pollinate { won, .. } => (*won, ROUNDS),
            Work::Cook { well, .. } => {
                /// So much of the time is enough for the best.
                const ENOUGH: f32 = 0.75;
                (((well / (COOKS * ENOUGH) * TASTY as f32).round() as usize).min(TASTY), TASTY)
            }
        }
    }

    /// Lets a frame go by. Gives what was done in it.
    pub(super) fn step(&mut self, w: &Wish, dt: f32) -> Option<Deed> {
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
            Work::Weed { sprouts, aim, left, on, pulled } => {
                /// Seconds until one is out.
                const HOLDS: f32 = 0.55;
                points(aim, w, dt);
                *left -= dt;
                let near = sprouts.iter().enumerate().filter(|(_, s)| !s.out).map(|(i, s)| (s.at.distance(*aim), i)).filter(|(far, _)| *far < GRASP).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
                let held = near.filter(|_| w.using);
                *pulled = if held.is_some() && held == *on { *pulled + dt / HOLDS } else { 0.0 };
                *on = held;
                let out = held.filter(|_| *pulled >= 1.0);
                if let Some(i) = out {
                    (sprouts[i].out, *on, *pulled) = (true, None, 0.0);
                }
                if *left <= 0.0 || sprouts.iter().all(|s| s.out || !s.weed) {
                    *over = Some(0.0);
                }
                out.map(|_| Deed::Clear)
            }
            Work::Pollinate { order, touched, shown, aim, round, won, last } => {
                points(aim, w, dt);
                if let Some(last) = last {
                    last.2 += dt;
                }
                let all_shown = order.len() as f32 * SHOWS;
                *shown = (*shown + dt).min(all_shown);
                if *shown < all_shown || !w.used {
                    return None;
                }
                let which = (0..FLOWERS.len()).find(|f| FLOWERS[*f].distance(*aim) < FLOWER)?;
                let right = order[*touched] == which;
                *last = Some((which, right, 0.0));
                *touched += 1;
                if right && *touched < order.len() {
                    return Some(Deed::Sow);
                }
                // That was the last one, or the wrong one: on to the next.
                *won += right as usize;
                *round += 1;
                if *round >= ROUNDS {
                    *over = Some(0.0);
                } else {
                    self.next_flowers();
                }
                Some(Deed::Sow)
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
    pub(super) fn begin_treat(&mut self, id: u32, cure: Cure) -> bool {
        let sick = self.pot(id).and_then(|p| p.plant.as_ref()).and_then(|p| p.sick);
        let Some(sick) = sick.filter(|_| self.games) else { return false };
        self.chore = Some(Chore::treat(id, cure, sick.ail));
        self.heard.push(Heard::Choose);
        true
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
    pub(super) fn work(&mut self, w: &Wish, dt: f32) {
        let Some(mut chore) = self.chore.take() else { return };
        self.hint.clear();
        if matches!(chore.work, Work::Cook { .. }) {
            return self.cooks(chore, w, dt);
        }
        // (Somebody else may have taken the plant away, or trimmed it.)
        let Some(pot) = self.pot(chore.id).filter(|p| p.plant.is_some()) else { return };
        let at = pot.at;
        self.aim = Some(chore.id);
        if w.remove && chore.over.is_none() {
            return self.tell("LEFT AS IT WAS");
        }
        let was = chore.score().0;
        if let Some(deed) = chore.step(w, dt) {
            self.heard.extend(deed.heard());
            self.heard.push(if chore.score().0 > was { Heard::Harvest } else { Heard::Choose });
            self.does(deed, at);
        }
        if chore.over.is_none_or(|t| t < SHOWN) {
            self.chore = Some(chore);
            return;
        }
        let (done, of) = chore.score();
        match chore.work {
            Work::Trim { .. } => self.finish_trim(chore.id, done as u8),
            Work::Weed { .. } => self.finish_weeds(chore.id, done as u8),
            Work::Pollinate { .. } => self.finish_pollen(chore.id, done as u8),
            Work::Cook { .. } => {}
            Work::Treat { cure, ail, .. } => {
                if self.pot(chore.id).is_none_or(|p| p.takes_cure(cure).is_err()) || !self.stock.take(Item::Cure(cure)) {
                    return;
                }
                let well = done as f32 / of as f32;
                self.treat_well(chore.id, cure, well);
                self.acts.push(Act::Treat { id: chore.id, cure, well });
                self.tell(format!("{} OF {of} HIT. THE {} WILL {}BE GONE", done, ail.def().name, if done == of { "VERY SOON " } else { "SOON " }));
            }
        }
    }
}
