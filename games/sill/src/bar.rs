//! The ten boxes along the bottom of the screen: what one keeps at hand, and which of it is in the hand.
//! An empty box is a free hand; whoever likes can give the hands a box of their own.

use crate::{
    cans::CanKind,
    ails::Cure,
    foods::Food,
    plants::{PotKind, Species},
    play::{Heard, Pick, Play, Tool},
    shelves::ShelfKind,
    soils::Earth,
    stock::{self, Item},
    young::Gear,
};

/// How many boxes there are.
pub const BOXES: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    /// (Nothing is taken out of the storage room by that: a box shows how many are left there.)
    pub boxes: [Option<Item>; BOXES],
    /// The box that is chosen.
    pub at: usize,
    /// What is in it was put away, and the hands are free. The box keeps it.
    pub away: bool,
}

/// What a save calls an empty box.
const NOTHING: &str = "-";

impl Bar {
    /// What one begins with: a pot, soil, a seed and water, in the order they are needed.
    pub fn starter() -> Self {
        let mut boxes = [None; BOXES];
        let first = [Item::Pot(PotKind::Terracotta), Item::Soil(Earth::Potting), Item::Seeds(Species::Basil), Item::Can(CanKind::Classic), Item::Seeds(Species::Tomato), Item::Shelf(ShelfKind::SmallWall)];
        for (to, what) in boxes.iter_mut().zip(first) {
            *to = Some(what);
        }
        Self { boxes, at: 0, away: false }
    }

    /// Has something in the hand: from the box it lies in, or else in a free one. If none is free it
    /// takes the place of what was in the hand. (Free hands take no place: that is only put away.)
    pub fn take(&mut self, what: Option<Item>) {
        self.away = what.is_none() && self.boxes.iter().all(Option::is_some);
        if self.away {
            return;
        }
        let free = || self.boxes.iter().position(Option::is_none);
        let own = self.boxes[self.at] == what;
        self.at = if own { self.at } else { self.boxes.iter().position(|b| *b == what).or_else(|| if self.boxes[self.at].is_none() { None } else { free() }).unwrap_or(self.at) };
        self.boxes[self.at] = what;
    }

    /// Puts something in one box and no other, and chooses that. If it was in another, the two swap.
    pub fn put(&mut self, to: usize, what: Option<Item>) {
        let to = to.min(BOXES - 1);
        if what.is_some() && let Some(from) = self.boxes.iter().position(|b| *b == what) {
            self.boxes[from] = self.boxes[to];
        }
        (self.boxes[to], self.at, self.away) = (what, to, false);
    }

    /// As a line of a save.
    pub fn text(&self) -> String {
        let one = |b: &Option<Item>| match b {
            None => NOTHING.into(),
            Some(item) => stock::word(*item),
        };
        format!("{},{}", self.at, self.boxes.iter().map(one).collect::<Vec<String>>().join(","))
    }

    /// Reads that again. What it does not know leaves an empty box.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split(',');
        let at = parts.next()?.parse::<usize>().ok()?.min(BOXES - 1);
        let mut bar = Self { boxes: [None; BOXES], at, away: false };
        for (to, word) in bar.boxes.iter_mut().zip(parts) {
            *to = stock::called(word);
        }
        Some(bar)
    }
}

impl Play {
    /// What a choice means. Without a kind, the one that was last in the hand.
    pub fn meant(&self, pick: Pick) -> Option<Item> {
        let kind = |own: usize, many: usize| pick.kind.unwrap_or(own) % many;
        Some(match pick.tool {
            Tool::Hands => return None,
            Tool::Water => Item::Can(CanKind::ALL[kind(self.can_kind, CanKind::ALL.len())]),
            Tool::Soil => Item::Soil(Earth::ALL[kind(self.soil_kind, Earth::ALL.len())]),
            Tool::Pots => Item::Pot(PotKind::ALL[kind(self.pot_kind, PotKind::ALL.len())]),
            Tool::Seeds => Item::Seeds(Species::ALL[kind(self.seed_kind, Species::ALL.len())]),
            Tool::Food => Item::Food(Food::ALL[kind(self.food_kind, Food::ALL.len())]),
            Tool::Care => Item::Cure(Cure::ALL[kind(self.cure_kind, Cure::ALL.len())]),
            Tool::Gear => Item::Gear(Gear::ALL[kind(self.gear_kind, Gear::ALL.len())]),
            Tool::Cuttings => Item::Cutting(Species::ALL[kind(self.cutting_kind, Species::ALL.len())]),
            Tool::Shelves => Item::Shelf(ShelfKind::ALL[kind(self.shelf_kind, ShelfKind::ALL.len())]),
        })
    }

    /// Has in the hand what is in the chosen box.
    pub fn hold(&mut self) {
        fn at<T: PartialEq>(all: &[T], one: T) -> usize {
            all.iter().position(|x| *x == one).unwrap_or(0)
        }
        self.tool = match self.bar.boxes[self.bar.at].filter(|_| !self.bar.away) {
            None => Tool::Hands,
            Some(Item::Can(k)) => {
                self.grab_can(at(&CanKind::ALL, k));
                Tool::Water
            }
            Some(Item::Soil(e)) => {
                self.soil_kind = at(&Earth::ALL, e);
                Tool::Soil
            }
            Some(Item::Pot(k)) => {
                self.pot_kind = at(&PotKind::ALL, k);
                Tool::Pots
            }
            Some(Item::Seeds(s)) => {
                self.seed_kind = at(&Species::ALL, s);
                Tool::Seeds
            }
            Some(Item::Food(f)) => {
                self.food_kind = at(&Food::ALL, f);
                Tool::Food
            }
            Some(Item::Cure(c)) => {
                self.cure_kind = at(&Cure::ALL, c);
                Tool::Care
            }
            Some(Item::Gear(Gear::Hands)) => Tool::Hands,
            Some(Item::Gear(g)) => {
                self.gear_kind = at(&Gear::ALL, g);
                Tool::Gear
            }
            Some(Item::Cutting(s)) => {
                self.cutting_kind = at(&Species::ALL, s);
                Tool::Cuttings
            }
            Some(Item::Shelf(k)) => {
                self.shelf_kind = at(&ShelfKind::ALL, k);
                Tool::Shelves
            }
        };
    }

    /// Changes cans. Each keeps the water that is in it.
    fn grab_can(&mut self, to: usize) {
        self.cans[self.can_kind] = self.can;
        (self.can_kind, self.can) = (to, self.cans[to]);
    }

    /// How full a can is, whether or not it is in the hand.
    pub fn full(&self, kind: CanKind) -> f32 {
        let i = CanKind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
        if i == self.can_kind { self.can } else { self.cans[i] }
    }

    /// Takes something in the hand, by way of the boxes.
    pub fn take(&mut self, pick: Pick) {
        let what = self.meant(pick);
        // (Free hands need no box. They have one only where somebody gave them one.)
        let free = what == Some(Item::Gear(Gear::Hands)) && !self.bar.boxes.contains(&what);
        self.bar.take(what.filter(|_| !free));
        self.hold();
        self.heard.push(Heard::Choose);
    }

    /// Puts something in a box of its own.
    pub fn keep(&mut self, to: usize, pick: Pick) {
        self.bar.put(to, self.meant(pick));
        self.hold();
        self.heard.push(Heard::Choose);
    }

    /// Clears the boxes of what has been used up. Whoever had the last of it in the hand has free hands then.
    pub(crate) fn clear_boxes(&mut self) {
        let mut own = false;
        for (i, held) in self.bar.boxes.iter_mut().enumerate() {
            if held.is_some_and(|item| self.stock.count(item) == 0) {
                *held = None;
                own |= i == self.bar.at;
            }
        }
        if own {
            self.hold();
        }
    }

    /// Goes to a box.
    pub fn go_to_box(&mut self, to: usize) {
        (self.bar.at, self.bar.away) = (to % BOXES, false);
        self.hold();
        self.heard.push(Heard::Choose);
    }

    /// The key of a box: goes to it, or puts away what is in the hand if it came from there.
    pub fn press_box(&mut self, to: usize) {
        let own = self.bar.boxes[self.bar.at];
        if to == self.bar.at && own.is_some() && own == self.meant(Pick { tool: self.tool, kind: None }) {
            self.bar.away = true;
            self.hold();
            self.heard.push(Heard::Choose);
        } else {
            self.go_to_box(to);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAISY: Option<Item> = Some(Item::Seeds(Species::Daisy));

    #[test]
    fn what_is_taken_lies_in_one_box() {
        let mut bar = Bar::starter();
        bar.take(Some(Item::Can(CanKind::Classic)));
        assert_eq!(bar.at, 3, "where it was");
        bar.take(DAISY);
        assert_eq!((bar.at, bar.boxes[6], bar.boxes[3]), (6, DAISY, Some(Item::Can(CanKind::Classic))), "in the first that is free");
        bar.take(None);
        assert_eq!((bar.at, bar.boxes[7]), (7, None), "a free hand is an empty box");
        bar.boxes = bar.boxes.map(|b| b.or(Some(Item::Can(CanKind::Classic))));
        bar.at = 2;
        bar.take(Some(Item::Pot(PotKind::Stone)));
        assert_eq!((bar.at, bar.boxes[2]), (2, Some(Item::Pot(PotKind::Stone))), "all full: instead of what was in the hand");
        bar.take(None);
        assert!(bar.away && bar.boxes[2] == Some(Item::Pot(PotKind::Stone)), "free hands take nobody's place");
    }

    #[test]
    fn boxes_can_be_put_in_order() {
        let mut bar = Bar::starter();
        let pot = bar.boxes[0];
        bar.put(0, Some(Item::Can(CanKind::Classic)));
        assert_eq!((bar.boxes[0], bar.boxes[3], bar.at), (Some(Item::Can(CanKind::Classic)), pot, 0), "they swap");
        bar.put(1, None);
        assert_eq!((bar.boxes[1], bar.at), (None, 1), "hands empty a box");
        assert_eq!(Bar::parse(&bar.text()), Some(bar));
        assert_eq!(Bar::parse("99,can,seed-moonflower").map(|b| (b.at, b.boxes[0], b.boxes[1])), Some((9, Some(Item::Can(CanKind::Classic)), None)));
        assert_eq!(Bar::parse("x"), None);
    }
}
