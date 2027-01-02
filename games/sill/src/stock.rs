//! What belongs to the house besides what stands in it: money, seeds, pots, soil and shelves in the
//! storage room, what was harvested, and parcels that are on their way or wait at the front door.

use crate::{ails::Cure, cans::CanKind, foods::Food, plants::{PotKind, Species}, shelves::ShelfKind, soils::Earth, units::Units, young::{Gear, Way}};

/// Litres in a bag of soil.
pub const BAG: f32 = 25.0;
/// The most of one thing in an order, and the most that is kept of anything.
pub const MOST_ORDERED: u8 = 20;
pub const MOST_KEPT: u16 = 999;
pub const MOST_MONEY: u32 = 9_999_999;
/// Days from an order to its parcel: half an hour, which is half a minute for the player.
pub const DELIVERY: f32 = 30.0 / (24.0 * 60.0);
/// Orders that can be on their way at once, and parcels that fit before the door.
pub const MOST_PARCELS: usize = 8;
pub const DOORSTEP_HOLDS: usize = 3;
/// Seconds a parcel takes to open, and until its box is cleared away.
pub const OPENS: f32 = 0.7;
pub const CLEARED: f32 = 2.0;

/// What is used up lasts so many times, each time it is bought.
pub const USES: u16 = 3;

const SPECIES: usize = Species::ALL.len();
const POTS: usize = PotKind::ALL.len();
const SHELVES: usize = ShelfKind::ALL.len();
const SOILS: usize = Earth::ALL.len();
const CANS: usize = CanKind::ALL.len();
const FOODS: usize = Food::ALL.len();
const CURES: usize = Cure::ALL.len();

/// Something that can be bought.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Seeds(Species),
    Pot(PotKind),
    Soil(Earth),
    Can(CanKind),
    Shelf(ShelfKind),
    /// Fertilizer, enough for a few pots.
    Food(Food),
    /// A remedy against bugs or an illness, enough for a few pots.
    Cure(Cure),
    /// A piece of a plant, taken with the shears.
    Cutting(Species),
    /// A tool that one always has.
    Gear(Gear),
}

impl Item {
    /// Everything there is to buy, in an order that never changes within a version.
    pub fn all() -> impl Iterator<Item = Item> {
        Species::ALL.into_iter().map(Item::Seeds).chain(PotKind::ALL.into_iter().map(Item::Pot)).chain(Earth::ALL.into_iter().map(Item::Soil)).chain(CanKind::ALL.into_iter().map(Item::Can)).chain(ShelfKind::ALL.into_iter().map(Item::Shelf)).chain(Food::ALL.into_iter().map(Item::Food)).chain(Cure::ALL.into_iter().map(Item::Cure))
    }

    /// Everything there can be in a bag: also what cannot be bought.
    pub fn known() -> impl Iterator<Item = Item> {
        Self::all().chain(Species::ALL.into_iter().filter(|s| s.way() != Way::Seed).map(Item::Cutting)).chain(Gear::ALL.into_iter().map(Item::Gear))
    }

    /// Whether the shop has it.
    pub fn is_sold(self) -> bool {
        !matches!(self, Item::Cutting(_) | Item::Gear(_))
    }

    pub fn name(self) -> String {
        match self {
            Item::Seeds(s) => format!("{} SEEDS", s.def().name),
            Item::Pot(k) => k.def().name.into(),
            Item::Soil(e) => e.def().name.into(),
            Item::Can(k) => k.def().name.into(),
            Item::Shelf(k) => k.def().name.into(),
            Item::Food(f) => f.def().name.into(),
            Item::Cure(c) => c.def().name.into(),
            Item::Cutting(s) => format!("{} {}", s.def().name, s.way().name()),
            Item::Gear(g) => g.name().into(),
        }
    }

    /// Of these one is enough for everybody.
    pub fn once(self) -> bool {
        matches!(self, Item::Can(_) | Item::Gear(_))
    }

    /// How many times one that is bought can be used: a packet of seeds, a box of fertilizer and a bottle of a
    /// remedy are each used up bit by bit. (Soil is counted in litres.)
    pub fn uses(self) -> u16 {
        if matches!(self, Item::Seeds(_) | Item::Food(_) | Item::Cure(_)) { USES } else { 1 }
    }

    /// In dollars.
    pub fn price(self) -> u32 {
        match self {
            Item::Seeds(s) => s.def().seed_price,
            Item::Pot(k) => k.price(),
            Item::Soil(e) => e.def().price,
            Item::Can(k) => k.def().price,
            Item::Shelf(k) => k.def().price,
            Item::Food(f) => f.def().price,
            Item::Cure(c) => c.def().price,
            Item::Cutting(_) | Item::Gear(_) => 0,
        }
    }
}

/// What a thing is called in a save. Never change one.
pub fn word(item: Item) -> String {
    match item {
        Item::Seeds(s) => format!("seed-{}", s.def().id),
        Item::Pot(k) => format!("pot-{}", place(&PotKind::ALL, &k)),
        // (There was only one kind once.)
        Item::Soil(Earth::Potting) => "soil".into(),
        Item::Soil(e) => format!("soil-{}", e.def().id),
        Item::Can(k) => k.def().id.into(),
        Item::Shelf(k) => format!("shelf-{}", k.def().id),
        Item::Food(f) => format!("food-{}", f.def().id),
        Item::Cure(c) => format!("cure-{}", c.def().id),
        Item::Cutting(s) => format!("cutting-{}", s.def().id),
        Item::Gear(g) => format!("gear-{}", g.id()),
    }
}

/// The thing that a save calls so.
pub fn called(text: &str) -> Option<Item> {
    Item::known().find(|i| word(*i) == text)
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
    /// In litres, of each kind.
    pub soils: [f32; SOILS],
    pub cans: [u16; CANS],
    pub seeds: [u16; SPECIES],
    pub pots: [u16; POTS],
    pub shelves: [u16; SHELVES],
    pub foods: [u16; FOODS],
    pub cures: [u16; CURES],
    pub cuttings: [u16; SPECIES],
    /// Harvests that were not sold yet.
    pub goods: [u16; SPECIES],
    /// There is always enough of everything, and nothing is used up.
    pub endless: bool,
}

fn place<T: PartialEq>(all: &[T], one: &T) -> usize {
    all.iter().position(|x| x == one).unwrap_or(0)
}

impl Stock {
    /// Nothing but the can that was always there.
    pub const EMPTY: Stock = Stock { money: 0, soils: [0.0; SOILS], cans: [1, 0, 0, 0, 0, 0], seeds: [0; SPECIES], pots: [0; POTS], shelves: [0; SHELVES], foods: [0; FOODS], cures: [0; CURES], cuttings: [0; SPECIES], goods: [0; SPECIES], endless: false };

    /// What a new house begins with: enough for the first plants, and to buy a few more.
    pub fn starter() -> Self {
        let mut s = Self { money: 40, ..Self::EMPTY };
        s.unpack(Item::Soil(Earth::Potting), 2);
        s.unpack(Item::Soil(Earth::Perlite), 1);
        for (species, n) in [(Species::Basil, 3), (Species::Tomato, 2), (Species::Sunflower, 2), (Species::Lavender, 2), (Species::Lettuce, 2), (Species::Daisy, 1), (Species::Pothos, 1)] {
            s.unpack(Item::Seeds(species), n);
        }
        for (kind, n) in [(PotKind::Terracotta, 4), (PotKind::LargeTerracotta, 1), (PotKind::White, 2), (PotKind::Blue, 1), (PotKind::Stone, 1), (PotKind::Hanging, 1), (PotKind::WallTerracotta, 1)] {
            s.unpack(Item::Pot(kind), n);
        }
        s.unpack(Item::Food(Food::Plain), 2);
        s.unpack(Item::Cure(Cure::Soap), 1);
        s.unpack(Item::Shelf(ShelfKind::WallHook), 1);
        s.unpack(Item::Shelf(ShelfKind::SmallWall), 1);
        s.unpack(Item::Shelf(ShelfKind::Stand), 1);
        s
    }

    /// Enough of everything, for the house to practise in.
    pub fn plenty() -> Self {
        let mut s = Self { money: 500, soils: [900.0; SOILS], cans: [1; CANS], ..Self::EMPTY };
        (s.seeds, s.pots, s.shelves, s.foods, s.cures) = ([50; SPECIES], [50; POTS], [20; SHELVES], [20; FOODS], [20; CURES]);
        s
    }

    fn cell(&mut self, item: Item) -> Option<&mut u16> {
        match item {
            Item::Seeds(s) => self.seeds.get_mut(place(&Species::ALL, &s)),
            Item::Pot(k) => self.pots.get_mut(place(&PotKind::ALL, &k)),
            Item::Shelf(k) => self.shelves.get_mut(place(&ShelfKind::ALL, &k)),
            Item::Can(k) => self.cans.get_mut(place(&CanKind::ALL, &k)),
            Item::Food(f) => self.foods.get_mut(place(&Food::ALL, &f)),
            Item::Cure(c) => self.cures.get_mut(place(&Cure::ALL, &c)),
            Item::Cutting(s) => self.cuttings.get_mut(place(&Species::ALL, &s)),
            Item::Soil(_) | Item::Gear(_) => None,
        }
    }

    /// How many there are; of what is used up bit by bit, how many times it can still be used; of soil, bags
    /// that are at least begun.
    pub fn count(&self, item: Item) -> u32 {
        match item {
            Item::Pot(k) if k.rooted() => 0,
            Item::Gear(_) => 1,
            _ if self.endless => if item.once() { 1 } else { MOST_KEPT as u32 },
            Item::Seeds(s) => self.seeds[place(&Species::ALL, &s)] as u32,
            Item::Pot(k) => self.pots[place(&PotKind::ALL, &k)] as u32,
            Item::Shelf(k) => self.shelves[place(&ShelfKind::ALL, &k)] as u32,
            Item::Can(k) => self.cans[place(&CanKind::ALL, &k)] as u32,
            Item::Food(f) => self.foods[place(&Food::ALL, &f)] as u32,
            Item::Cure(c) => self.cures[place(&Cure::ALL, &c)] as u32,
            Item::Cutting(s) => self.cuttings[place(&Species::ALL, &s)] as u32,
            Item::Soil(e) => (self.litres(e) / BAG).ceil() as u32,
        }
    }

    pub fn litres(&self, e: Earth) -> f32 {
        if self.endless { MOST_KEPT as f32 * BAG } else { self.soils[place(&Earth::ALL, &e)] }
    }

    pub fn litres_of(&mut self, e: Earth) -> &mut f32 {
        &mut self.soils[place(&Earth::ALL, &e)]
    }

    /// How much there is, in a word: so much soil, and a number of everything else.
    pub fn amount(&self, item: Item, units: Units) -> String {
        match item {
            _ if self.endless && !item.once() => "PLENTY".into(),
            Item::Soil(e) => units.soil_in_short(self.litres(e)),
            _ => self.count(item).to_string(),
        }
    }

    /// What is said of it beside what can be done with it.
    pub fn left(&self, item: Item) -> String {
        if self.endless { String::new() } else { format!(". {} LEFT", self.count(item)) }
    }

    pub fn add(&mut self, item: Item, n: u16) {
        // (Ground is not kept in a storage room, and there is always enough of it.)
        if matches!(item, Item::Pot(k) if k.rooted()) {
            return;
        }
        match self.cell(item) {
            Some(cell) => *cell = cell.saturating_add(n).min(MOST_KEPT),
            None => if let Item::Soil(e) = item {
                let all = self.litres_of(e);
                *all = (*all + n as f32 * BAG).min(MOST_KEPT as f32 * BAG);
            },
        }
    }

    /// Puts in what was bought: so many packets, boxes or things.
    pub fn unpack(&mut self, item: Item, n: u16) {
        self.add(item, n.saturating_mul(item.uses()));
    }

    /// Takes one out. False if there is none.
    pub fn take(&mut self, item: Item) -> bool {
        if matches!(item, Item::Pot(k) if k.rooted()) {
            return true;
        }
        if self.endless || matches!(item, Item::Gear(_)) {
            return true;
        }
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

    /// So much was harvested. There is never more than can be kept.
    pub fn picked(&mut self, s: Species, n: u16) {
        let all = self.goods_of(s);
        *all = all.saturating_add(n).min(MOST_KEPT);
    }

    /// Numbers from outside, made to be possible.
    pub fn sane(mut self) -> Self {
        self.money = self.money.min(MOST_MONEY);
        for x in &mut self.soils {
            *x = if x.is_finite() { x.clamp(0.0, MOST_KEPT as f32 * BAG) } else { 0.0 };
        }
        let first = &mut self.cans[place(&CanKind::ALL, &CanKind::Classic)];
        *first = (*first).max(1);
        for n in self.seeds.iter_mut().chain(&mut self.cans).chain(&mut self.pots).chain(&mut self.shelves).chain(&mut self.foods).chain(&mut self.cures).chain(&mut self.cuttings).chain(&mut self.goods) {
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
            // (One can is always there.)
            s.cans = [0; CANS];
            assert!(s.count(item) == 0 && !s.take(item) && item.price() > 0 && !item.name().is_empty());
            s.add(item, 2);
            assert_eq!(s.count(item), 2, "{item:?}");
            if !matches!(item, Item::Soil(_)) {
                assert!(s.take(item) && s.take(item) && !s.take(item));
            }
        }
        assert!(Item::all().count() < u16::MAX as usize, "two bytes say which");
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
