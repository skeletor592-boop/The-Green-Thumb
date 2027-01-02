//! What is left out of the bag: only seeds for the shade, only large pots, only what there is any of. The bag
//! (`crate::bag`) asks it about each thing, and `face/bag.rs` draws it.

use crate::{
    books::Goods,
    plants::{Chapter, PotKind},
    play::Play,
    stock::Item,
};
use oz_input::nav::UiNav;

/// What things are told apart by. Each is a row of the panel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trait {
    Have,
    /// What sort of plant it is.
    Kind,
    Light,
    Water,
    /// Where a pot goes: on the ground, on a wall or under a ceiling.
    Place,
    Size,
}

impl Trait {
    pub const ALL: [Trait; 6] = [Trait::Have, Trait::Kind, Trait::Light, Trait::Water, Trait::Place, Trait::Size];

    pub fn name(self) -> &'static str {
        ["SHOW", "TYPE", "LIGHT", "WATER", "WHERE IT GOES", "SIZE"][self as usize]
    }

    /// What can be chosen. The first lets everything through.
    pub fn values(self) -> Vec<&'static str> {
        match self {
            Trait::Have => vec!["ALL", "ONLY WHAT I HAVE"],
            Trait::Kind => std::iter::once("ANY").chain(Chapter::ALL.map(Chapter::name)).collect(),
            Trait::Light => vec!["ANY", "SHADE", "SOME SUN", "FULL SUN"],
            Trait::Water => vec!["ANY", "LITTLE", "SOME", "LOTS"],
            Trait::Place => vec!["ANY", "STANDS", "ON A WALL", "HANGS"],
            Trait::Size => vec!["ANY", "SMALL", "MEDIUM", "LARGE"],
        }
    }

    /// Whether it makes sense for what is on a page. (Nothing stands for the page with everything.)
    pub fn suits(self, goods: Option<Goods>, searched: bool) -> bool {
        match self {
            // (On that page there is only what one has anyhow, unless something is looked for.)
            Trait::Have => goods.is_some() || searched,
            Trait::Kind | Trait::Light | Trait::Water => goods.is_none_or(|g| matches!(g, Goods::Seeds | Goods::Cuttings)),
            Trait::Place | Trait::Size => goods == Some(Goods::Pots),
        }
    }

    /// Which of the values a thing has. None if this says nothing about such a thing.
    fn of(self, item: Item, p: &Play) -> Option<usize> {
        /// The least light that is no shade any more, and that is full sun.
        const SOME_SUN: f32 = 0.35;
        const FULL_SUN: f32 = 0.6;
        /// How thirsty are those that like some water, and those that like a lot.
        const SOME: f32 = 0.7;
        const LOTS: f32 = 1.2;
        /// As the radius of a pot, in metres.
        const MEDIUM: f32 = 0.1;
        const LARGE: f32 = 0.16;
        let step = |x: f32, some: f32, much: f32| 1 + (x >= some) as usize + (x >= much) as usize;
        let plant = match item {
            Item::Seeds(s) | Item::Cutting(s) => Some(s),
            _ => None,
        };
        let pot: Option<PotKind> = if let Item::Pot(k) = item { Some(k) } else { None };
        match self {
            Trait::Have => Some((p.stock.count(item) > 0) as usize),
            Trait::Kind => plant.and_then(|s| Chapter::ALL.iter().position(|c| *c == s.entry().chapter)).map(|i| i + 1),
            Trait::Light => plant.map(|s| step(s.def().light.0, SOME_SUN, FULL_SUN)),
            Trait::Water => plant.map(|s| step(s.def().drinks, SOME, LOTS)),
            Trait::Place => pot.map(|k| if k.on_wall() { 2 } else if k.hangs() { 3 } else { 1 }),
            Trait::Size => pot.map(|k| step(k.def().radius, MEDIUM, LARGE)),
        }
    }
}

/// What is let through: of each trait the value that is asked for, or 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Sieve([u8; Trait::ALL.len()]);

impl Sieve {
    pub fn value(&self, of: Trait) -> usize {
        self.0[of as usize] as usize
    }

    /// Asks for a value, or for none any more if it was asked for already.
    pub fn press(&mut self, of: Trait, value: usize) {
        self.0[of as usize] = if self.value(of) == value { 0 } else { value.min(of.values().len() - 1) as u8 };
    }

    /// How many traits of what is on a page something is asked of.
    pub fn many(&self, goods: Option<Goods>, searched: bool) -> usize {
        Trait::ALL.into_iter().filter(|t| t.suits(goods, searched) && self.value(*t) > 0).count()
    }

    pub fn lets(&self, item: Item, p: &Play, goods: Option<Goods>, searched: bool) -> bool {
        Trait::ALL.into_iter().filter(|t| t.suits(goods, searched) && self.value(*t) > 0).all(|t| t.of(item, p) == Some(self.value(t)))
    }

    /// One frame of keys in the open panel: up and down the rows, left and right through what can be chosen. Gives
    /// the row, or nothing when it closes.
    pub fn turn(&mut self, nav: &UiNav, row: usize, rows: &[Trait]) -> Option<usize> {
        if nav.back || nav.alt || nav.accept || rows.is_empty() {
            return None;
        }
        let row = (row.min(rows.len() - 1) + rows.len() + nav.down as usize - nav.up as usize) % rows.len();
        let by = nav.right as usize + rows[row].values().len() - nav.left as usize;
        self.0[rows[row] as usize] = ((self.value(rows[row]) + by) % rows[row].values().len()) as u8;
        Some(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bag::{Bag, TABS}, stock::Stock};

    #[test]
    fn it_lets_through_what_is_asked_for() {
        let mut p = Play::bare();
        p.stock = Stock::plenty();
        let mut bag = Bag::default();
        bag.go(TABS.iter().position(|t| *t == Some(Goods::Seeds)).expect("it"));
        let all = bag.things(&p).len();
        // Each value of each trait has some things, and together they have all.
        for (goods, traits) in [(Goods::Seeds, [Trait::Kind, Trait::Light, Trait::Water].as_slice()), (Goods::Pots, &[Trait::Place, Trait::Size])] {
            bag.go(TABS.iter().position(|t| *t == Some(goods)).expect("it"));
            for t in traits {
                bag.sieve = Sieve::default();
                let whole = bag.things(&p).len();
                let parts: Vec<usize> = (1..t.values().len()).map(|i| { bag.sieve = Sieve::default(); bag.sieve.press(*t, i); bag.things(&p).len() }).collect();
                assert!(parts.iter().all(|n| *n > 0) && parts.iter().sum::<usize>() == whole, "{t:?}: {parts:?} of {whole}");
            }
        }
        // What is asked of pots says nothing about seeds.
        bag.go(TABS.iter().position(|t| *t == Some(Goods::Seeds)).expect("it"));
        assert!(bag.sieve.value(Trait::Size) > 0 && bag.things(&p).len() == all && bag.sieved() == 0);
        // Only what there is.
        p.stock = Stock::starter();
        bag.sieve.press(Trait::Have, 1);
        assert!(bag.things(&p).len() == bag.ready(&p) && bag.sieved() == 1);
        // Two at once; and when nothing is left that is said.
        bag.sieve.press(Trait::Kind, 1 + Chapter::ALL.iter().position(|c| *c == Chapter::Succulents).expect("it"));
        bag.sieve.press(Trait::Water, 3);
        assert!(bag.things(&p).is_empty() && bag.says(&p)[0] == "NOTHING FOUND" && bag.says(&p)[3].contains("FILTER"));
        // Pressed again it is off.
        bag.sieve.press(Trait::Water, 3);
        assert_eq!(bag.sieve.value(Trait::Water), 0);
    }

    #[test]
    fn keys_go_through_all_of_it_and_out_again() {
        let p = Play::bare();
        let mut bag = Bag::default();
        bag.go(1);
        bag.sifts = Some(0);
        let press = |f: fn(&mut UiNav)| { let mut nav = UiNav::default(); f(&mut nav); nav };
        bag.turn(&press(|n| n.down = true), &p);
        assert_eq!(bag.sifts, Some(1));
        bag.turn(&press(|n| n.right = true), &p);
        assert_eq!((bag.sieve.value(Trait::Kind), bag.at), (1, 0));
        bag.turn(&press(|n| n.left = true), &p);
        bag.turn(&press(|n| n.left = true), &p);
        assert_eq!(bag.sieve.value(Trait::Kind), Chapter::ALL.len());
        bag.turn(&press(|n| n.up = true), &p);
        bag.turn(&press(|n| n.up = true), &p);
        assert_eq!(bag.sifts, Some(bag.sifts_by().len() - 1), "round again");
        // Back closes the panel and not the bag.
        assert_eq!(bag.turn(&press(|n| n.back = true), &p), crate::bag::Outcome::Stays);
        assert!(bag.sifts.is_none() && bag.sieved() == 1);
        // Another page keeps it.
        bag.go(0);
        assert_eq!(bag.sieved(), 1);
    }
}
