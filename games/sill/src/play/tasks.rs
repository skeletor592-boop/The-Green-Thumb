//! Weeds in the beds and the rake for them, flowers that somebody pollinates, and what is cooked on a stove or over a fire: when there is
//! something to do, and what comes of it. The small games themselves are in `play/chores.rs`.

use super::{Act, Chore, Deed, Heard, Plant, Play, Pot, Thing, Wish, chores::SHOWN};
use crate::{house::{House, fittings::Fitting}, plants::{PotKind, Species}, stock::Stock};
use super::chores::{ROUNDS, TASTY, Work};

/// Days until a bed in the open is full of weeds, and how much slower things grow among them.
const WEEDS_AFTER: f32 = 4.5;
const CROWDED: f32 = 0.6;
/// Parts that the weeds around a plant come out in. (What is said over the network is counted in them.)
pub const WEEDS: usize = 6;
/// From here on they are seen, and there is something to rake: as a part of a bed that is full of them.
pub const SEEN_WEEDS: f32 = 0.1;
/// From this age on a fruit plant is in bloom, until it is grown.
const BLOOMS: f32 = 0.6;
/// The most that fits into a pan.
const PAN: u8 = 6;
/// What a meal brings, as a part of what its parts are worth: at least, and more for each point.
const PLAIN: f32 = 1.2;
const BETTER: f32 = 0.2;
/// As good as somebody in a hurry does it, where no games are wanted.
const FAIR_POLLEN: u8 = 1;
const FAIR_MEAL: u8 = 2;

/// Something to cook, out of the pan: what, and how much of each.
pub type Pan = Vec<(Species, u8)>;

impl Species {
    /// Whether its harvest is a fruit, which wants a visit to its flowers first.
    pub fn sets_fruit(self) -> bool {
        use Species::*;
        matches!(self, Tomato | Strawberry | Chili | Lemon | Olive | Apple | Blueberry | PricklyPear | PassionFlower | DragonFruit | Coffee | Cherry | Avocado | Mango | Eggplant | Cucumber | Orange | Peach | Holly | BellPepper | Pear | Pomegranate | Raspberry | Grape | Pumpkin)
    }

    /// Whether what is picked of it can be eaten.
    pub fn is_food(self) -> bool {
        use Species::*;
        self.def().harvest.is_some() && !matches!(self, Lavender | Daisy | Rose | Hydrangea | Jasmine | Daffodil | Anthurium | BirdOfParadise | KingProtea | Marigold | Hibiscus | Holly | Lily | Zinnia | Cosmos | Geranium | Lilac | Iris | Peony)
    }
}

impl Plant {
    /// Whether the weeds around it should be raked out.
    pub fn weedy(&self) -> bool {
        !self.dead && self.weeds >= 1.0
    }

    /// Whether it is in bloom, and nobody has pollinated it yet.
    pub fn blooms(&self) -> bool {
        self.takes_pollen() && self.age < 1.0
    }

    /// Also if it ripened while somebody was at it.
    fn takes_pollen(&self) -> bool {
        !self.dead && self.young.is_none() && self.species.sets_fruit() && self.pollen == 0 && self.age >= BLOOMS
    }

    /// How many more harvests come of that.
    pub(crate) fn more_fruit(&self) -> u16 {
        self.pollen.div_ceil(2) as u16
    }

    /// Lets weeds grow around it for a while, where they can. Says whether there are too many since just now.
    pub(super) fn crowds(&mut self, days: f32, open: bool) -> bool {
        if !open {
            self.weeds = 0.0;
            return false;
        }
        let was = self.weedy();
        self.weeds = (self.weeds + days / WEEDS_AFTER).min(1.0);
        self.weedy() && !was
    }

    /// How much slower it grows because of them.
    pub(super) fn crowded(&self) -> f32 {
        if self.weedy() { CROWDED } else { 1.0 }
    }
}

/// What it says of something that was cooked.
fn dish(what: &Pan) -> String {
    let named = |s: Species| s.def().harvest.map_or(s.def().name, |h| h.0);
    match what.as_slice() {
        [] => "NOTHING".into(),
        [(one, _)] => format!("FRIED {}", named(*one)),
        [(one, _), (two, _)] => format!("A PAN OF {} AND {}", named(*one), named(*two)),
        [(one, _), (two, _), ..] => format!("A STEW OF {}, {} AND MORE", named(*one), named(*two)),
    }
}

/// What the best meal of all that was picked takes: the dearest first, and a little of each.
pub fn pan(stock: &Stock) -> Pan {
    const OF_EACH: u16 = 2;
    let mut food: Vec<(Species, u16)> = Species::ALL.into_iter().zip(stock.goods).filter(|(s, n)| *n > 0 && s.is_food()).collect();
    food.sort_by_key(|(s, _)| std::cmp::Reverse(s.def().harvest_sells));
    let mut room = PAN;
    food.into_iter().map_while(|(s, n)| {
        let some = (n.min(OF_EACH) as u8).min(room);
        room -= some;
        (some > 0).then_some((s, some))
    }).collect()
}

impl Play {
    /// Whether something can be cooked on it now: it burns, and there is something.
    pub fn can_cook(&self, thing: Option<Thing>) -> bool {
        matches!(thing, Some(Thing::Fitting(what)) if what.burns() && self.on.contains(&what)) && self.stock.goods.iter().zip(Species::ALL).any(|(n, s)| *n > 0 && s.is_food())
    }

    pub(super) fn begin_cooking(&mut self, on: Fitting) {
        let what = pan(&self.stock);
        if what.is_empty() {
            self.heard.push(Heard::Refuse);
            return self.tell("PICK SOMETHING THAT CAN BE EATEN FIRST");
        }
        if !self.games {
            return self.finish_meal(on, what, FAIR_MEAL);
        }
        self.chore = Some(Chore::cook(on, what, self.next_id ^ (self.time * 1000.0) as u32));
        self.heard.push(Heard::Light);
    }

    /// A frame at the stove.
    pub(super) fn cooks(&mut self, mut chore: Chore, w: &Wish, house: &House, dt: f32) {
        /// Seconds from one sizzle to the next.
        const SIZZLES: f32 = 0.42;
        let Work::Cook { on, .. } = chore.work else { return };
        // (Somebody else may have turned it off.)
        if !self.on.contains(&on) || w.remove && chore.over.is_none() {
            return self.tell("LEFT AS IT WAS");
        }
        chore.step(w, house, dt);
        if let Work::Cook { sizzles, .. } = &mut chore.work && chore.over.is_none() {
            *sizzles -= dt;
            if *sizzles <= 0.0 {
                *sizzles = SIZZLES;
                self.heard.push(Heard::Sizzle);
            }
        }
        if chore.over.is_none_or(|t| t < SHOWN) {
            self.chore = Some(chore);
            return;
        }
        let well = chore.score().0 as u8;
        if let Work::Cook { what, .. } = chore.work {
            self.finish_meal(on, what, well);
        }
    }

    fn finish_meal(&mut self, on: Fitting, what: Pan, well: u8) {
        let named = dish(&what);
        let Some(dollars) = self.serve(&what, well) else { return };
        self.acts.push(Act::Cook { what, well });
        self.heard.push(Heard::Till);
        self.does(Deed::Set, on.at());
        let how = match well { 0 | 1 => "BURNT, BUT SOMEBODY ATE IT", 2 | 3 => "QUITE GOOD", 4 => "VERY GOOD", _ => "PERFECT" };
        self.tell(format!("{named}: {how}. SOLD FOR ${dollars}"));
    }

    /// Takes what was cooked out of the storage room, and the money for the meal. None if it is not there any more.
    pub(super) fn serve(&mut self, what: &Pan, well: u8) -> Option<u32> {
        let mut worth = 0;
        for (species, n) in what.iter().filter(|(s, _)| s.is_food()).take(PAN as usize) {
            let all = self.stock.goods_of(*species);
            let some = (*n).min(PAN) as u16;
            let some = some.min(*all);
            *all -= some;
            worth += some as u32 * species.def().harvest_sells;
        }
        let dollars = (worth as f32 * (PLAIN + BETTER * well.min(TASTY as u8) as f32)).round() as u32;
        self.stock.earn(dollars);
        (worth > 0).then_some(dollars)
    }

    /// The rake in the hand: as long as the button is held it is drawn through the weeds around what is looked at,
    /// again and again until none are left.
    pub(super) fn rake(&mut self, w: &Wish, house: &House, dt: f32) {
        /// Of [`WEEDS`], what comes out with each. What little is left then comes with the last one.
        const OUT: u8 = 2;
        const LITTLE: f32 = 0.32;
        /// Metres from where one looks that still count as there.
        const ABOUT: f32 = 0.7;
        self.rakes = (self.rakes - dt).max(0.0);
        let hit = self.cast(house, self.eye(), self.ahead(), super::REACH + 0.4).filter(|h| h.normal.y > 0.5).map(|h| h.at);
        let wild = |p: &&Pot| p.plant.as_ref().is_some_and(|x| x.weeds > SEEN_WEEDS);
        let aimed = self.aimed().filter(wild);
        let near = || { let hit = hit?; self.pots.iter().filter(wild).map(|p| (p.at.distance(hit), p)).filter(|x| x.0 < ABOUT).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1) };
        let Some(pot) = aimed.or_else(near) else {
            self.hint = if self.aimed().is_some_and(|p| p.kind == PotKind::Ground) { "NO WEEDS HERE" } else { "AIM AT WEEDS IN A BED TO RAKE THEM OUT" }.into();
            return;
        };
        let (id, at, weeds) = (pot.id, pot.at, pot.plant.as_ref().map_or(0.0, |x| x.weeds));
        self.hint = "HOLD TO RAKE OUT THE WEEDS".into();
        if !w.using || self.rakes > 0.0 {
            return;
        }
        self.rakes = Deed::RAKES;
        let last = weeds < LITTLE;
        let out = if last { WEEDS as u8 } else { OUT };
        self.clear_weeds(id, out);
        self.acts.push(Act::Weed { id, out });
        self.heard.push(Heard::Rake);
        self.does(Deed::Rake, at);
        if last {
            self.heard.push(Heard::Harvest);
            self.tell("ALL THE WEEDS ARE GONE");
        }
    }

    /// Takes weeds from around a plant and from those beside it.
    pub(super) fn clear_weeds(&mut self, id: u32, out: u8) {
        /// Metres that one reaches from there.
        const AROUND: f32 = 0.7;
        let Some(at) = self.pot(id).map(|p| p.at) else { return };
        let left = 1.0 - (out as f32 / WEEDS as f32).min(1.0);
        for p in self.pots.iter_mut().filter(|p| p.at.distance(at) < AROUND).filter_map(|p| p.plant.as_mut()) {
            p.weeds *= left;
        }
    }

    /// True if there was something to pollinate.
    pub(super) fn begin_pollen(&mut self, id: u32) -> bool {
        let Some(seed) = self.pot(id).and_then(|p| p.plant.as_ref()).filter(|p| p.blooms()).map(|p| p.seed ^ (p.age * 999.0) as u32) else { return false };
        if self.games {
            self.chore = Some(Chore::pollinate(id, seed));
            self.heard.push(Heard::Choose);
        } else {
            self.finish_pollen(id, FAIR_POLLEN);
        }
        true
    }

    pub(super) fn finish_pollen(&mut self, id: u32, well: u8) {
        let Some(at) = self.pot(id).map(|p| p.at) else { return };
        let more = self.pollinate(id, well);
        if more == 0 {
            return self.tell("NO POLLEN REACHED THE FLOWERS. TRY AGAIN");
        }
        self.acts.push(Act::Pollinate { id, well });
        self.heard.push(Heard::Harvest);
        self.does(Deed::Sow, at);
        self.tell(format!("POLLINATED: THE NEXT HARVEST IS {} TIMES AS LARGE", more + 1));
    }

    /// Gives how much more there will be to pick.
    pub(super) fn pollinate(&mut self, id: u32, well: u8) -> u16 {
        let Some(p) = self.pots.iter_mut().find(|p| p.id == id).and_then(|p| p.plant.as_mut()).filter(|p| p.takes_pollen()) else { return 0 };
        p.pollen = well.min(ROUNDS as u8);
        p.more_fruit()
    }
}

impl Pot {
    /// Whether weeds come up around what grows there: in the earth under the open sky.
    pub(super) fn open_ground(&self) -> bool {
        self.kind == PotKind::Ground && !crate::house::House::indoors(self.at)
    }
}
