//! The bag: everything there is to have in the hand, in rows of boxes, on a page for each sort of thing.
//! This is what lies where and what is chosen; `face/bag.rs` draws it.

use crate::{
    books::{By, Goods, Sort, describe, in_hand},
    play::{DRY, Pick, Play, SOIL_FOR_SEED, Tool},
    search::Search,
    sieve::{Sieve, Trait},
    stock::Item,
};
use oz_input::nav::UiNav;

/// Boxes beside each other, and rows that are seen at once.
pub const ACROSS: usize = 8;
pub const ROWS: usize = 5;
/// The pages. The first has all that there is any of; the others also show what has run out.
pub const TABS: [Option<Goods>; 16] = [None, Some(Goods::Seeds), Some(Goods::Pots), Some(Goods::Soils), Some(Goods::Foods), Some(Goods::Cures), Some(Goods::Cans), Some(Goods::Shelves), Some(Goods::Hooks), Some(Goods::Lights), Some(Goods::Beds), Some(Goods::Hydro), Some(Goods::Shades), Some(Goods::Glass), Some(Goods::Cuttings), Some(Goods::Tools)];

/// What a box holds. None is the bare hands.
pub type Held = Option<Item>;

/// What was pressed with the pointer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Press {
    Tab(usize),
    /// The field that is searched by.
    Search,
    /// Another order.
    Sort(By),
    /// The panel that says what is left out, and a value in it; and all of them off again.
    Filter,
    Value(Trait, usize),
    Clear,
    /// A box, counted from the first of the page.
    Thing(usize),
}

/// What comes of a key.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    Stays,
    Closes,
    Takes(Pick),
}

/// It is open, at a page and a box of it.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Bag {
    pub tab: usize,
    pub at: usize,
    /// The first row that is seen.
    pub top: usize,
    /// The order on every page. What has run out comes last all the same.
    pub sort: Sort,
    /// While anything is looked for, all that fits is shown, from every page.
    pub search: Search,
    /// What is left out.
    pub sieve: Sieve,
    /// The row of the panel for that, while it is open.
    pub sifts: Option<usize>,
}

impl Bag {
    /// Opens where it was left, without what was looked for. The first time it opens on what the pot that is looked
    /// at needs, or else on everything.
    pub fn open(p: &Play, left: Option<&Bag>) -> Self {
        if let Some(left) = left {
            let mut bag = left.clone();
            bag.stop_searching();
            bag.sifts = None;
            bag.choose(bag.at.min(bag.ready(p).saturating_sub(1)));
            return bag;
        }
        let needs = p.aimed().and_then(|pot| match &pot.plant {
            Some(plant) if !plant.dead && pot.wet < DRY * 2.0 => Some(Goods::Cans),
            None if pot.soil < SOIL_FOR_SEED => Some(Goods::Soils),
            None => Some(Goods::Seeds),
            _ => None,
        });
        // On what was in the hand last, of that sort.
        let last = match needs {
            Some(Goods::Cans) => p.meant(Pick { tool: Tool::Water, kind: None }),
            Some(Goods::Soils) => p.meant(Pick { tool: Tool::Soil, kind: None }),
            Some(_) => p.meant(Pick { tool: Tool::Seeds, kind: None }),
            None => p.meant(Pick { tool: p.tool, kind: None }),
        };
        let mut bag = Self::default();
        bag.go(TABS.iter().position(|t| *t == needs).unwrap_or(0));
        bag.choose(bag.things(p).iter().take(bag.ready(p)).position(|t| *t == last).unwrap_or(0));
        bag
    }

    /// What lies on a page: first what there is, then what has run out.
    pub fn things(&self, p: &Play) -> Vec<Held> {
        let have = |i: &Item| p.stock.count(*i) > 0;
        let passes = |i: &Item| self.sieve.lets(*i, p, self.goods(), self.search.on());
        if self.search.on() {
            let (there, gone): (Vec<Item>, Vec<Item>) = self.sorted(TABS.into_iter().flatten().flat_map(Goods::all).filter(|i| i.fits(&self.search) && passes(i)), p).into_iter().partition(have);
            return there.into_iter().chain(gone).map(Some).collect();
        }
        match TABS[self.tab] {
            None => std::iter::once(None).filter(|_| self.sieved() == 0).chain(TABS.into_iter().flatten().flat_map(|g| self.sorted(g.all().filter(|i| have(i) && passes(i)), p).into_iter().map(Some))).collect(),
            Some(goods) => {
                let (there, gone): (Vec<Item>, Vec<Item>) = self.sorted(goods.all().filter(passes), p).into_iter().partition(have);
                there.into_iter().chain(gone).map(Some).collect()
            }
        }
    }

    /// How many of these there are any of. They come first, and only they can be chosen: what one does not have
    /// yet is there to be seen.
    pub fn ready(&self, p: &Play) -> usize {
        self.things(p).iter().take_while(|t| t.is_none_or(|item| p.stock.count(item) > 0)).count()
    }

    /// Whether something else is looked for than before: then the first that fits is chosen.
    pub fn looked_for(&mut self, before: &str) {
        if self.search.find != before {
            (self.at, self.top) = (0, 0);
        }
    }

    /// Goes back to the page there was before. False if nothing was looked for.
    pub fn stop_searching(&mut self) -> bool {
        let was = self.search.stop();
        if was {
            (self.at, self.top) = (0, 0);
        }
        was
    }

    /// The chosen thing. None as well where there is nothing to choose ([`Bag::ready`]).
    pub fn held(&self, p: &Play) -> Held {
        let ready = self.ready(p);
        self.things(p).get(self.at.min(ready.saturating_sub(1))).filter(|_| ready > 0).copied().flatten()
    }

    /// Opens a page at its beginning.
    pub fn go(&mut self, tab: usize) {
        *self = Self { tab: tab % TABS.len(), sort: self.sort, sieve: self.sieve, ..Self::default() };
    }

    fn sorted(&self, items: impl Iterator<Item = Item>, p: &Play) -> Vec<Item> {
        let mut all: Vec<Item> = items.collect();
        self.sort.order(&mut all, p);
        all
    }

    /// What sort of things is shown. Nothing for all of them.
    fn goods(&self) -> Option<Goods> {
        TABS[self.tab].filter(|_| !self.search.on())
    }

    /// What the things that are shown can be told apart by.
    pub fn sifts_by(&self) -> Vec<Trait> {
        Trait::ALL.into_iter().filter(|t| t.suits(self.goods(), self.search.on())).collect()
    }

    /// How many filters are at work on this page.
    pub fn sieved(&self) -> usize {
        self.sieve.many(self.goods(), self.search.on())
    }

    /// Opens or closes the panel for that.
    pub fn open_filter(&mut self) {
        self.sifts = if self.sifts.is_some() { None } else { Some(0) };
    }

    /// Asks for something else. What is shown begins at the top again.
    pub fn sift(&mut self, to: impl FnOnce(&mut Sieve)) {
        to(&mut self.sieve);
        (self.at, self.top) = (0, 0);
    }

    /// Whether what is shown can be in the order of that.
    pub fn offers(&self, by: By) -> bool {
        by.suits(self.goods())
    }

    /// Puts everything in another order: that of a button, or the next.
    pub fn sort_by(&mut self, by: Option<By>) {
        self.sort = by.map_or(self.sort.next(self.goods()), |by| self.sort.pressed(by));
        (self.at, self.top) = (0, 0);
    }

    /// Chooses a box, and keeps it in sight.
    pub fn choose(&mut self, at: usize) {
        let row = at / ACROSS;
        self.at = at;
        self.top = self.top.clamp((row + 1).saturating_sub(ROWS), row);
    }

    /// Moves the page under the pointer, by rows.
    pub fn scroll(&mut self, by: i32, p: &Play) {
        let rows = self.things(p).len().div_ceil(ACROSS);
        self.top = (self.top as i32 + by).clamp(0, rows.saturating_sub(ROWS) as i32) as usize;
        let row = (self.at / ACROSS).clamp(self.top, self.top + ROWS - 1);
        self.at = (row * ACROSS + self.at % ACROSS).min(self.ready(p).saturating_sub(1));
    }

    pub fn pick(&self, p: &Play) -> Pick {
        self.held(p).map_or(Pick { tool: Tool::Hands, kind: None }, in_hand)
    }

    /// One frame of keys or a controller.
    pub fn turn(&mut self, nav: &UiNav, p: &Play) -> Outcome {
        if let Some(row) = self.sifts && !nav.tab_next && !nav.tab_prev {
            let (was, rows) = (self.sieve, self.sifts_by());
            self.sifts = self.sieve.turn(nav, row, &rows);
            if self.sieve != was {
                (self.at, self.top) = (0, 0);
            }
            return Outcome::Stays;
        }
        let many = self.ready(p);
        self.at = self.at.min(many.saturating_sub(1));
        if nav.back || nav.alt {
            // One thing at a time: first what was looked for, then the bag.
            return if self.stop_searching() { Outcome::Stays } else { Outcome::Closes };
        }
        if nav.accept && many == 0 {
            return Outcome::Stays;
        }
        if nav.accept {
            return Outcome::Takes(self.pick(p));
        }
        if nav.tab_next || nav.tab_prev {
            let sifts = self.sifts;
            self.go(self.tab + if nav.tab_next { 1 } else { TABS.len() - 1 });
            self.sifts = sifts.map(|_| 0);
            return Outcome::Stays;
        }
        let at = self.at;
        let to = if nav.right {
            (at + 1) % many.max(1)
        } else if nav.left {
            (at + many.max(1) - 1) % many.max(1)
        } else if nav.down && at / ACROSS < many.saturating_sub(1) / ACROSS {
            // (Into the last row though it is shorter.)
            (at + ACROSS).min(many - 1)
        } else if nav.up && at >= ACROSS {
            at - ACROSS
        } else {
            at
        };
        // (Also back to it, if the wheel has moved the page away.)
        if to != at || nav.up || nav.down || nav.left || nav.right {
            self.choose(to);
        }
        Outcome::Stays
    }

    /// Its name, what sort of thing it is, how much there is of it, and what it is good for.
    pub fn says(&self, p: &Play) -> [String; 4] {
        if self.things(p).is_empty() && self.sieved() > 0 {
            return ["NOTHING FOUND".into(), String::new(), String::new(), "NOTHING HERE FITS THE FILTER. CLEAR IT TO SEE EVERYTHING AGAIN.".into()];
        }
        if self.things(p).is_empty() {
            return ["NOTHING FOUND".into(), String::new(), String::new(), "TRY FEWER LETTERS, OR A SORT OF THING: HERBS, SPRAY, POT, LIGHT.".into()];
        }
        if self.ready(p) == 0 {
            return ["NONE OF THESE YET".into(), String::new(), String::new(), "ORDER THEM ON THE COMPUTER. WHAT YOU HAVE CAN BE CHOSEN HERE.".into()];
        }
        let Some(item) = self.held(p) else {
            return ["HANDS".into(), "NOTHING IN THEM".into(), String::new(), "MOVE POTS AND SHELVES, HARVEST, AND OPEN THINGS.".into()];
        };
        let left = match item {
            Item::Can(crate::cans::CanKind::Hose) => "NEVER EMPTY".into(),
            Item::Can(k) => format!("{:.0}% FULL", p.full(k) * 100.0),
            _ => format!("YOU HAVE {}", p.stock.amount(item, p.units)),
        };
        let (sort, about) = match item {
            Item::Seeds(s) => (s.entry().chapter.whole_name().into(), format!("LIKES {}. GROWN IN ABOUT {} DAYS.", s.def().likes, s.def().days)),
            other => describe(other, p.units, p.clock),
        };
        [item.name(), sort, left, about]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{plants::Species, stock::Stock, testing::{home, look_from}};
    use glam::Vec3;

    #[test]
    fn everything_can_be_had_and_is_told_of() {
        let mut p = Play::bare();
        for full in [false, true] {
            p.stock = if full { Stock::plenty() } else { Stock::EMPTY };
            let mut had = Vec::new();
            for tab in 1..TABS.len() {
                let mut bag = Bag::default();
                bag.go(tab);
                // What there is none of is seen, but cannot be chosen.
                assert!(full || bag.ready(&p) == match TABS[tab] { Some(Goods::Cans) => 1, Some(Goods::Tools) => crate::young::Gear::ALL.len(), _ => 0 });
                if bag.ready(&p) == 0 {
                    assert!(!bag.things(&p).is_empty() && bag.held(&p).is_none() && bag.says(&p)[0].starts_with("NONE"));
                    for nav in [UiNav { accept: true, ..Default::default() }, UiNav { down: true, ..Default::default() }, UiNav { right: true, ..Default::default() }] {
                        assert_eq!((bag.turn(&nav, &p), bag.at), (Outcome::Stays, 0));
                    }
                }
                for at in 0..bag.ready(&p) {
                    bag.choose(at);
                    assert!((bag.top..bag.top + ROWS).contains(&(at / ACROSS)));
                    let Outcome::Takes(pick) = bag.turn(&UiNav { accept: true, ..Default::default() }, &p) else { panic!("nothing was taken") };
                    assert!(!had.contains(&pick), "{pick:?} twice");
                    had.push(pick);
                    let [name, _, left, about] = bag.says(&p);
                    assert!(!name.is_empty() && !about.is_empty() && about.len() < 170, "{about}");
                    assert!(!left.is_empty() && !left.starts_with("NONE"), "{name}: {left}");
                }
            }
            // (The first can is always there.)
            assert_eq!(had.len(), if full { Item::known().filter(|i| !matches!(i, Item::Cutting(_))).count() } else { 1 + crate::young::Gear::ALL.len() });
            // The first page has the hands, and only what there is.
            assert_eq!(Bag::default().things(&p).len(), if full { had.len() + 1 } else { 2 + crate::young::Gear::ALL.len() });
            assert_eq!(Bag::default().pick(&p).tool, Tool::Hands);
        }
    }

    fn look_for(bag: &mut Bag, find: &str) {
        let was = std::mem::replace(&mut bag.search.find, find.into());
        bag.looked_for(&was);
    }

    #[test]
    fn what_is_looked_for_is_found_on_every_page() {
        let mut p = Play::bare();
        let mut bag = Bag::default();
        bag.go(3);
        let before = bag.clone();
        let names = |bag: &Bag, p: &Play| bag.things(p).into_iter().flatten().map(Item::name).collect::<Vec<_>>();
        look_for(&mut bag, "TOM");
        assert_eq!(names(&bag, &p), ["TOMATO SEEDS"]);
        // Every word counts, wherever it stands; a sort finds all of it.
        look_for(&mut bag, "SEEDS LEMON ");
        assert!(names(&bag, &p).contains(&"LEMON TREE SEEDS".to_string()) && names(&bag, &p).iter().all(|n| n.contains("LEMON")));
        look_for(&mut bag, "REMEDIES");
        assert_eq!(bag.things(&p).len(), crate::ails::Cure::ALL.len());
        // What there is comes first.
        p.stock = Stock::EMPTY;
        p.stock.add(Item::Cure(crate::ails::Cure::Traps), 1);
        assert_eq!(names(&bag, &p)[0], "STICKY TRAPS");
        assert_eq!(bag.turn(&UiNav { accept: true, ..Default::default() }, &p), Outcome::Takes(in_hand(Item::Cure(crate::ails::Cure::Traps))));
        // Nothing found: nothing is taken, and that is said.
        look_for(&mut bag, "XYZ");
        assert_eq!(bag.turn(&UiNav { accept: true, ..Default::default() }, &p), Outcome::Stays);
        assert_eq!(bag.says(&p)[0], "NOTHING FOUND");
        for way in [UiNav { down: true, ..Default::default() }, UiNav { left: true, ..Default::default() }] {
            bag.turn(&way, &p);
        }
        bag.scroll(3, &p);
        // Back once for the page that was open, and once more to close it.
        let back = UiNav { back: true, ..Default::default() };
        assert_eq!((bag.turn(&back, &p), bag.clone()), (Outcome::Stays, before));
        assert_eq!(bag.turn(&back, &p), Outcome::Closes);
    }

    #[test]
    fn keys_and_the_wheel_reach_every_box() {
        let mut p = Play::bare();
        p.stock = Stock::plenty();
        let mut bag = Bag::default();
        let many = bag.things(&p).len();
        for _ in 0..many {
            bag.turn(&UiNav { right: true, ..Default::default() }, &p);
        }
        assert_eq!(bag.at, 0, "once through all of them and round again");
        for _ in 0..many {
            bag.turn(&UiNav { down: true, ..Default::default() }, &p);
        }
        assert_eq!(bag.at / ACROSS, (many - 1) / ACROSS);
        bag.scroll(-99, &p);
        assert!(bag.top == 0 && bag.at / ACROSS < ROWS);
        bag.scroll(99, &p);
        assert!(bag.top + ROWS == many.div_ceil(ACROSS) && bag.at < many);
        // Page by page, and back.
        for _ in 0..TABS.len() {
            bag.turn(&UiNav { tab_next: true, ..Default::default() }, &p);
        }
        assert_eq!(bag, Bag::default());
        bag.turn(&UiNav { tab_prev: true, ..Default::default() }, &p);
        assert_eq!(bag.tab, TABS.len() - 1);
        assert_eq!(bag.turn(&UiNav { alt: true, ..Default::default() }, &p), Outcome::Closes);
    }

    #[test]
    fn pots_can_be_put_in_order_of_size_and_of_where_they_hang() {
        let mut p = Play::bare();
        p.stock = Stock::plenty();
        let mut bag = Bag::default();
        bag.go(2);
        assert!(bag.offers(By::Size) && bag.offers(By::Place) && !bag.offers(By::Light));
        let pots = |bag: &Bag| bag.things(&p).into_iter().flatten().map(|i| if let Item::Pot(k) = i { k } else { panic!("{i:?}") }).collect::<Vec<_>>();
        bag.sort_by(Some(By::Size));
        assert!(pots(&bag).iter().map(|k| k.litres()).is_sorted());
        bag.sort_by(Some(By::Size));
        assert!(pots(&bag).iter().rev().map(|k| k.litres()).is_sorted());
        bag.sort_by(Some(By::Place));
        assert!(pots(&bag)[0].on_wall() && pots(&bag).iter().map(|k| !k.on_wall()).is_sorted());
        bag.sort_by(Some(By::Place));
        assert!(pots(&bag)[0].hangs());
        bag.sort_by(Some(By::Place));
        assert!(!pots(&bag)[0].hangs() && !pots(&bag)[0].on_wall());
        // Only seeds can be sorted by light.
        bag.go(1);
        assert!(!bag.offers(By::Size) && bag.offers(By::Light));
    }

    #[test]
    fn seeds_can_be_put_in_order() {
        let mut p = Play::bare();
        p.stock = Stock::plenty();
        let mut bag = Bag::default();
        bag.go(1);
        let seeds = |bag: &Bag, p: &Play| bag.things(p).into_iter().flatten().map(|i| if let Item::Seeds(s) = i { s } else { panic!("{i:?}") }).collect::<Vec<_>>();
        assert!(seeds(&bag, &p).iter().map(|s| (s.entry().chapter as usize, s.def().name)).is_sorted());
        bag.choose(30);
        bag.sort_by(Some(By::Name));
        assert!(bag.at == 0 && seeds(&bag, &p).iter().map(|s| s.def().name).is_sorted());
        bag.sort_by(Some(By::Days));
        assert!(seeds(&bag, &p).iter().map(|s| s.def().days).is_sorted());
        bag.sort_by(Some(By::Days));
        assert!(seeds(&bag, &p).iter().rev().map(|s| s.def().days).is_sorted());
        bag.sort_by(Some(By::Price));
        assert!(seeds(&bag, &p).iter().map(|s| s.def().seed_price).is_sorted());
        // It stays so on the next page, and when the bag is opened again.
        bag.go(2);
        assert!(bag.things(&p).into_iter().flatten().map(Item::price).is_sorted() && !bag.offers(By::Days));
        bag.choose(5);
        bag.scroll(1, &p);
        assert_eq!(Bag::open(&p, Some(&bag)), bag);
        // What was looked for is forgotten, and the page is the same.
        bag.search.find = "ROSE".into();
        assert!(Bag::open(&p, Some(&bag)).tab == 2 && !Bag::open(&p, Some(&bag)).search.on());
        // What has run out comes last, whatever the order.
        p.stock = Stock::EMPTY;
        p.stock.add(Item::Seeds(Species::Mango), 1);
        bag.go(1);
        assert_eq!(seeds(&bag, &p)[0], Species::Mango);
        // A key goes through all of them, and only through those that make sense on a page.
        for (tab, many) in [(1, Sort::OTHERS.iter().filter(|s| s.by().suits(Some(Goods::Seeds))).count() + crate::plants::Chapter::ALL.len()), (2, 10), (3, 5)] {
            bag.go(tab);
            bag.sort = Sort::Name;
            let mut met = Vec::new();
            while !met.contains(&bag.sort) {
                met.push(bag.sort);
                bag.sort_by(None);
            }
            assert_eq!(met.len(), many);
        }
    }

    #[test]
    fn it_opens_on_what_the_pot_needs() {
        let (house, light) = (&home().house, &home().light);
        let mut p = Play::garden_house(house, light);
        look_from(&mut p, Vec3::new(9.0, 0.0, 1.9), Vec3::new(9.0, 0.92, 3.2));
        p.step(&crate::play::Wish { pick: Some(Pick { tool: Tool::Hands, kind: None }), ..Default::default() }, house, light, 0.01);
        let id = p.aimed().expect("the empty pot").id;
        assert_eq!(TABS[Bag::open(&p, None).tab], Some(Goods::Soils));
        p.pots.iter_mut().find(|x| x.id == id).expect("it").soil = 1.0;
        let bag = Bag::open(&p, None);
        assert_eq!((TABS[bag.tab], bag.held(&p)), (Some(Goods::Seeds), Some(Item::Seeds(Species::ALL[p.seed_kind]))));
        // Nothing is looked at: all there is, at what is in the hand.
        p.aim = None;
        p.take(Pick { tool: Tool::Water, kind: Some(0) });
        let bag = Bag::open(&p, None);
        assert!(bag.tab == 0 && matches!(bag.held(&p), Some(Item::Can(_))));
    }

    /// The button for the type goes through them all: each in turn comes before the rest.
    #[test]
    fn every_type_of_plant_can_come_first() {
        let mut p = Play::bare();
        p.stock = crate::stock::Stock::plenty();
        let mut bag = Bag { sort: Sort::Name, ..Bag::default() };
        bag.go(1);
        for chapter in crate::plants::Chapter::ALL {
            bag.sort_by(Some(By::Kind));
            assert_eq!(bag.sort.says(By::Kind), chapter.first());
            let many = chapter.plants().len();
            assert!(bag.things(&p).iter().take(many).all(|t| matches!(t, Some(Item::Seeds(s)) if s.entry().chapter == chapter)), "{chapter:?}");
        }
        bag.sort_by(Some(By::Kind));
        assert_eq!(bag.sort, Sort::default(), "and then the first again");
    }
}
