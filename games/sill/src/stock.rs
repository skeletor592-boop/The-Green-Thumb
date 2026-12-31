//! What belongs to the house besides what stands in it: money, seeds, pots, soil and shelves in the
//! storage room, what was harvested, and parcels that are on their way or wait at the front door.

use crate::{plants::{PotKind, Species}, shelves::ShelfKind};

/// Litres in a bag of soil.
pub const BAG: f32 = 25.0;
/// The most of one thing in an order, and the most that is kept of anything.
pub const MOST_ORDERED: u8 = 20;
pub const MOST_KEPT: u16 = 999;
const MOST_MONEY: u32 = 9_999_999;
/// Days from an order to its parcel: half an hour, which is half a minute for the player.
pub const DELIVERY: f32 = 30.0 / (24.0 * 60.0);
/// Orders that can be on their way at once, and parcels that fit before the door.
pub const MOST_PARCELS: usize = 8;
pub const DOORSTEP_HOLDS: usize = 3;
/// Seconds a parcel takes to open, and until its box is cleared away.
pub const OPENS: f32 = 0.7;
pub const CLEARED: f32 = 2.0;

const SPECIES: usize = Species::ALL.len();
const POTS: usize = PotKind::ALL.len();
const SHELVES: usize = ShelfKind::ALL.len();

/// Something that can be bought.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Seeds(Species),
    Pot(PotKind),
    Soil,
    Shelf(ShelfKind),
}

impl Item {
    /// Everything there is to buy, in an order that never changes within a version.
    pub fn all() -> impl Iterator<Item = Item> {
        Species::ALL.into_iter().map(Item::Seeds).chain(PotKind::ALL.into_iter().map(Item::Pot)).chain([Item::Soil]).chain(ShelfKind::ALL.into_iter().map(Item::Shelf))
    }

    pub fn name(self) -> String {
        match self {
            Item::Seeds(s) => format!("{} SEEDS", s.def().name),
            Item::Pot(k) => k.def().name.into(),
            Item::Soil => format!("BAG OF SOIL, {BAG:.0} L"),
            Item::Shelf(k) => k.def().name.into(),
        }
    }

    /// In dollars.
    pub fn price(self) -> u32 {
        match self {
            Item::Seeds(s) => s.def().seed_price,
            Item::Pot(k) => k.price(),
            Item::Soil => 5,
            Item::Shelf(k) => k.def().price,
        }
    }
}

/// How many of each thing: an order, or what a parcel holds.
pub type List = Vec<(Item, u8)>;

pub fn cost(list: &[(Item, u8)]) -> u32 {
    list.iter().map(|(item, n)| item.price() * *n as u32).sum()
}

/// What lies in the storage room, and the money.
#[derive(Clone, Debug, PartialEq)]
pub struct Stock {
    pub money: u32,
    /// In litres.
    pub soil: f32,
    pub seeds: [u16; SPECIES],
    pub pots: [u16; POTS],
    pub shelves: [u16; SHELVES],
    /// Harvests that were not sold yet.
    pub goods: [u16; SPECIES],
}

fn place<T: PartialEq>(all: &[T], one: &T) -> usize {
    all.iter().position(|x| x == one).unwrap_or(0)
}

impl Stock {
    pub const EMPTY: Stock = Stock { money: 0, soil: 0.0, seeds: [0; SPECIES], pots: [0; POTS], shelves: [0; SHELVES], goods: [0; SPECIES] };

    /// What a new house begins with: enough for the first plants, and to buy a few more.
    pub fn starter() -> Self {
        let mut s = Self { money: 40, soil: 50.0, ..Self::EMPTY };
        for (species, n) in [(Species::Basil, 3), (Species::Tomato, 2), (Species::Sunflower, 2), (Species::Lavender, 2), (Species::Lettuce, 2), (Species::Daisy, 1), (Species::Pothos, 1)] {
            s.add(Item::Seeds(species), n);
        }
        for (kind, n) in [(PotKind::Terracotta, 4), (PotKind::LargeTerracotta, 1), (PotKind::White, 2), (PotKind::Blue, 1), (PotKind::Stone, 1), (PotKind::Hanging, 1)] {
            s.add(Item::Pot(kind), n);
        }
        s.add(Item::Shelf(ShelfKind::SmallWall), 1);
        s.add(Item::Shelf(ShelfKind::Stand), 1);
        s.add(Item::Shelf(ShelfKind::WallHook), 1);
        s
    }

    /// Enough of everything, for the house to practise in.
    pub fn plenty() -> Self {
        let mut s = Self { money: 500, soil: 900.0, ..Self::EMPTY };
        (s.seeds, s.pots, s.shelves) = ([50; SPECIES], [50; POTS], [20; SHELVES]);
        s
    }

    fn cell(&mut self, item: Item) -> Option<&mut u16> {
        match item {
            Item::Seeds(s) => self.seeds.get_mut(place(&Species::ALL, &s)),
            Item::Pot(k) => self.pots.get_mut(place(&PotKind::ALL, &k)),
            Item::Shelf(k) => self.shelves.get_mut(place(&ShelfKind::ALL, &k)),
            Item::Soil => None,
        }
    }

    /// How many there are; of soil, bags that are at least begun.
    pub fn count(&self, item: Item) -> u32 {
        match item {
            Item::Seeds(s) => self.seeds[place(&Species::ALL, &s)] as u32,
            Item::Pot(k) => self.pots[place(&PotKind::ALL, &k)] as u32,
            Item::Shelf(k) => self.shelves[place(&ShelfKind::ALL, &k)] as u32,
            Item::Soil => (self.soil / BAG).ceil() as u32,
        }
    }

    pub fn add(&mut self, item: Item, n: u16) {
        match self.cell(item) {
            Some(cell) => *cell = cell.saturating_add(n).min(MOST_KEPT),
            None => self.soil = (self.soil + n as f32 * BAG).min(MOST_KEPT as f32 * BAG),
        }
    }

    /// Takes one out. False if there is none.
    pub fn take(&mut self, item: Item) -> bool {
        match self.cell(item) {
            Some(cell) if *cell > 0 => {
                *cell -= 1;
                true
            }
            _ => false,
        }
    }

    pub fn earn(&mut self, dollars: u32) {
        self.money = self.money.saturating_add(dollars).min(MOST_MONEY);
    }

    pub fn goods_of(&mut self, s: Species) -> &mut u16 {
        &mut self.goods[place(&Species::ALL, &s)]
    }

    /// Numbers from outside, made to be possible.
    pub fn sane(mut self) -> Self {
        self.money = self.money.min(MOST_MONEY);
        self.soil = if self.soil.is_finite() { self.soil.clamp(0.0, MOST_KEPT as f32 * BAG) } else { 0.0 };
        for n in self.seeds.iter_mut().chain(&mut self.pots).chain(&mut self.shelves).chain(&mut self.goods) {
            *n = (*n).min(MOST_KEPT);
        }
        self
    }
}

/// Something ordered.
#[derive(Clone, Debug, PartialEq)]
pub struct Parcel {
    pub id: u32,
    /// The day, and the part of it, when it comes.
    pub due: f32,
    /// Where before the door it stands, once it has come.
    pub slot: Option<u8>,
    /// Seconds since it was opened.
    pub open: Option<f32>,
    pub holds: List,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_put_in_can_be_taken_out() {
        for item in Item::all() {
            let mut s = Stock::EMPTY;
            assert!(s.count(item) == 0 && !s.take(item) && item.price() > 0 && !item.name().is_empty());
            s.add(item, 2);
            assert_eq!(s.count(item), 2, "{item:?}");
            if item != Item::Soil {
                assert!(s.take(item) && s.take(item) && !s.take(item));
            }
        }
        assert!(Item::all().count() < 256, "one byte says which");
    }

    #[test]
    fn growing_pays() {
        for s in Species::ALL {
            let d = s.def();
            assert!(d.sells > d.seed_price * 2, "{}", d.name);
            // Picking again and again pays less at a time than selling the whole plant.
            assert!(d.harvest.is_none() == (d.harvest_sells == 0) && d.harvest_sells < d.sells, "{}", d.name);
        }
    }
}
