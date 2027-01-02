//! Orders: people write to the shop and want something grown for them. Whoever takes an order has some days to grow
//! it, and sends it off on the computer for more than it fetches otherwise. That makes a name, and the better the
//! name is, the harder and dearer are the plants that people ask for.

use super::{Play, Pot};
use crate::{notices::Kind, plants::Species, shape::Dice};

/// The most that can lie open, and that can be taken at once.
pub const MOST_OFFERS: usize = 5;
pub const MOST_TAKEN: usize = 4;
/// Days until the first comes, and from one to the next at the least and at the most.
const FIRST: f32 = 0.12;
const APART: [f32; 2] = [0.45, 0.95];
/// Days that an offer waits for somebody to take it.
const WAITS: f32 = 3.0;
/// Plants have to be at least so healthy.
const GOOD: f32 = 0.5;
/// Days before the end at which people are reminded.
const REMINDS: f32 = 1.0;

/// Who orders.
const FROM: [&str; 14] = [
    "THE CORNER CAFE", "LAKESIDE SCHOOL", "JUNIPER", "MARLOW", "THE OLD LIBRARY", "HOTEL AURORA", "PIPPA AND SONS", "ROWAN", "THE VILLAGE INN", "DR. ALDER", "STUDIO NORTH", "THE WEDDING HOUSE", "QUILL", "SUNDAY MARKET",
];

/// How hard something is to grow, and how well known one has to be to be asked for it.
pub const LEVELS: usize = 5;
/// What people call the shop, and the points from which on they do.
const NAMES: [(&str, u32); LEVELS] = [("NEW IN TOWN", 0), ("KNOWN", 4), ("TRUSTED", 12), ("SOUGHT AFTER", 28), ("FAMOUS", 60)];

/// What somebody wants.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wants {
    Plants,
    Harvest,
}

impl Wants {
    pub const ALL: [Wants; 2] = [Wants::Plants, Wants::Harvest];
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Order {
    pub id: u32,
    /// Which of `FROM`.
    pub who: u8,
    pub species: Species,
    pub wants: Wants,
    pub many: u8,
    pub pays: u32,
    /// The time it ends at: that of the offer, and once it is taken, that by which it has to be sent.
    pub until: f32,
    pub taken: bool,
}

/// All orders, and the name that was made with them.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Desk {
    pub orders: Vec<Order>,
    /// Points.
    pub fame: u32,
    pub sent: u32,
    /// How many ever came, and when the next one does.
    pub came: u32,
    pub next: f32,
}

impl Desk {
    /// From 1 to `LEVELS`.
    pub fn level(&self) -> usize {
        NAMES.iter().filter(|n| n.1 <= self.fame).count()
    }

    pub fn called(&self) -> &'static str {
        NAMES[self.level() - 1].0
    }

    /// The next name, and how many points are missing.
    pub fn ahead(&self) -> Option<(&'static str, u32)> {
        NAMES.get(self.level()).map(|n| (n.0, n.1 - self.fame))
    }

    pub fn order(&self, id: u32) -> Option<&Order> {
        self.orders.iter().find(|o| o.id == id)
    }
}

/// How hard a plant is to grow, from 1 to `LEVELS`: what takes longest and wants the most care sells for the most.
pub fn hard(species: Species) -> usize {
    const FROM: [u32; LEVELS - 1] = [18, 27, 40, 60];
    1 + FROM.iter().filter(|n| species.def().sells >= **n).count()
}

impl Order {
    /// Makes one that suits a name.
    fn new(id: u32, level: usize, time: f32, dice: &mut Dice) -> Self {
        /// How often somebody asks for the hardest that one is trusted with.
        const HARDEST: f32 = 0.5;
        const PICKED: f32 = 0.4;
        let pick = |dice: &mut Dice, many: usize| ((dice.roll() * many as f32) as usize).min(many - 1);
        let how_hard = if dice.roll() < HARDEST { level } else { 1 + pick(dice, level) };
        let all: Vec<Species> = Species::ALL.into_iter().filter(|s| hard(*s) == how_hard).collect();
        let species = all[pick(dice, all.len())];
        let def = species.def();
        let wants = if def.harvest.is_some() && dice.roll() < PICKED { Wants::Harvest } else { Wants::Plants };
        let many = match wants {
            Wants::Harvest => 2 + pick(dice, 3),
            Wants::Plants if species.is_tree() => 1,
            Wants::Plants => 1 + pick(dice, if how_hard < 3 { 3 } else { 2 }),
        };
        /// How much more it brings than on the market, and how much more yet for each step that it is harder.
        const MORE: f32 = 1.45;
        const HARDER: f32 = 0.15;
        let each = if wants == Wants::Harvest { def.harvest_sells } else { def.sells };
        let pays = ((each * many as u32) as f32 * (MORE + HARDER * how_hard as f32)).round() as u32 + how_hard as u32 * 2;
        Self { id, who: pick(dice, FROM.len()) as u8, species, wants, many: many as u8, pays, until: time + WAITS, taken: false }
    }

    pub fn from(&self) -> &'static str {
        FROM[self.who as usize % FROM.len()]
    }

    /// Days there are for it, counted from when it is taken: enough to begin with the seed.
    pub fn days(&self) -> f32 {
        const SLOWER: f32 = 1.6;
        const SPARE: f32 = 2.5;
        /// Days for every harvest after the first, as a part of those that a plant takes.
        const AGAIN: f32 = 0.35;
        let again = if self.wants == Wants::Harvest { (self.many - 1) as f32 * AGAIN } else { 0.0 };
        (self.species.def().days * (SLOWER + again) + SPARE).ceil()
    }

    /// "2 X BASIL" or "3 X TOMATOES".
    pub fn what(&self) -> String {
        let def = self.species.def();
        format!("{} X {}", self.many, match self.wants { Wants::Plants => def.name, Wants::Harvest => def.harvest.map_or(def.name, |h| h.0) })
    }
}

impl Play {
    /// Nobody orders where money means nothing, nor in a house to practise in.
    pub fn takes_orders(&self) -> bool {
        self.sky != 0 && !self.creative()
    }

    /// Whether what grows in a pot is good enough to be sent to somebody.
    fn is_good(pot: &Pot) -> bool {
        Self::worth(pot).is_some() && pot.plant.as_ref().is_some_and(|p| p.health >= GOOD && p.sick.is_none())
    }

    /// The pots with the plants for an order, the best of them first.
    fn plants_for(&self, order: &Order) -> Vec<u32> {
        let health = |p: &Pot| p.plant.as_ref().map_or(0.0, |x| x.health);
        let mut all: Vec<&Pot> = self.pots.iter().filter(|p| p.plant.as_ref().is_some_and(|x| x.species == order.species) && Self::is_good(p)).collect();
        all.sort_by(|a, b| health(b).total_cmp(&health(a)).then(a.id.cmp(&b.id)));
        all.into_iter().take(order.many as usize).map(|p| p.id).collect()
    }

    /// How much of an order is there already.
    pub fn ready_for(&self, order: &Order) -> u32 {
        match order.wants {
            Wants::Plants => self.plants_for(order).len() as u32,
            Wants::Harvest => (self.stock.goods[Species::ALL.iter().position(|s| *s == order.species).unwrap_or(0)] as u32).min(order.many as u32),
        }
    }

    /// Where the plants for it stand.
    pub fn places_for(&self, order: &Order) -> Vec<&'static str> {
        let mut all: Vec<&str> = if order.wants == Wants::Harvest { Vec::new() } else { self.plants_for(order).into_iter().filter_map(|id| self.pot(id)).map(|p| crate::house::called(p.at)).collect() };
        all.dedup();
        all
    }

    /// Says yes to an order. Says why not.
    pub(super) fn take_order(&mut self, id: u32) -> Result<Order, &'static str> {
        if self.desk.orders.iter().filter(|o| o.taken).count() >= MOST_TAKEN {
            return Err("SEND OFF ONE OF THE ORDERS YOU HAVE FIRST");
        }
        let time = self.time;
        let order = self.desk.orders.iter_mut().find(|o| o.id == id && !o.taken).ok_or("THAT ORDER IS GONE")?;
        (order.taken, order.until) = (true, time + order.days());
        Ok(*order)
    }

    /// Sends off what somebody ordered, out of the pots or out of storage. Says why not.
    pub(super) fn send_order(&mut self, id: u32) -> Result<Order, &'static str> {
        let order = *self.desk.order(id).filter(|o| o.taken).ok_or("THAT ORDER IS GONE")?;
        if self.ready_for(&order) < order.many as u32 {
            return Err("THERE IS NOT ENOUGH OF IT YET");
        }
        match order.wants {
            Wants::Harvest => *self.stock.goods_of(order.species) -= order.many as u16,
            Wants::Plants => {
                for id in self.plants_for(&order) {
                    if let Some(pot) = self.pots.iter_mut().find(|p| p.id == id) {
                        pot.plant = None;
                    }
                    // Out of a bed it takes its place along.
                    self.pots.retain(|p| p.id != id || !p.kind.rooted());
                }
            }
        }
        self.stock.earn(order.pays);
        self.desk.orders.retain(|o| o.id != id);
        let was = self.desk.level();
        self.desk.fame += hard(order.species) as u32;
        self.desk.sent += 1;
        if self.desk.level() > was && !self.guest {
            self.note(Kind::Order, format!("YOUR SHOP IS NOW {}: PEOPLE ASK FOR HARDER PLANTS, AND PAY MORE", self.desk.called()));
        }
        Ok(order)
    }

    /// New orders come, and old ones end.
    pub(super) fn run_desk(&mut self) {
        if !self.takes_orders() {
            return;
        }
        let time = self.time;
        let (ended, left): (Vec<Order>, Vec<Order>) = self.desk.orders.iter().partition(|o| o.until <= time);
        self.desk.orders = left;
        for o in ended.iter().filter(|o| o.taken) {
            self.desk.fame = self.desk.fame.saturating_sub(hard(o.species) as u32 + 1);
            self.note(Kind::Order, format!("{} WAITED FOR {} IN VAIN. YOUR REPUTATION SUFFERS", o.from(), o.what()));
        }
        // (A reminder comes as the last day begins, and once: whoever loads a house may hear it again.)
        let late: Vec<Order> = self.desk.orders.iter().filter(|o| o.taken && o.until - time < REMINDS && !self.reminded.contains(&o.id)).copied().collect();
        for o in late {
            self.reminded.push(o.id);
            self.note(Kind::Order, format!("{} WANTS {} WITHIN A DAY", o.from(), o.what()));
        }
        if self.desk.came == 0 && self.desk.next == 0.0 {
            self.desk.next = time + FIRST;
        }
        if time < self.desk.next {
            return;
        }
        let mut dice = Dice::new(self.sky ^ self.desk.came.wrapping_add(1).wrapping_mul(0x9e37_79b9));
        // (The first rolls of numbers that are alike are alike.)
        for _ in 0..4 {
            dice.roll();
        }
        self.desk.next = time + APART[0] + dice.roll() * (APART[1] - APART[0]);
        if self.desk.orders.iter().filter(|o| !o.taken).count() >= MOST_OFFERS {
            return;
        }
        self.desk.came += 1;
        let order = Order::new(self.desk.came, self.desk.level(), time, &mut dice);
        self.note(Kind::Order, format!("{} ORDERS {} FOR ${}. SEE ORDERS ON THE COMPUTER", order.from(), order.what(), order.pays));
        self.desk.orders.push(order);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{coop::Act, plants::PotKind, play::{Mode, Plant}, testing};
    use glam::Vec3;

    fn shop() -> Play {
        let home = testing::home();
        let mut p = Play::garden_house(&home.house, &home.light).in_mode(Mode::Free);
        p.pots.clear();
        p.sky = 5;
        p
    }

    fn grown(p: &mut Play, species: Species, many: usize) {
        for i in 0..many {
            let pot = p.fresh(PotKind::Terracotta, Vec3::new(3.0 + i as f32 * 0.4, 0.0, 5.0));
            p.pots.push(Pot { soil: 1.0, wet: 0.5, light: 0.7, plant: Some(Plant::new(species, 1.0, i as u32)), ..pot });
        }
    }

    #[test]
    fn harder_plants_pay_more_and_are_only_asked_of_a_known_shop() {
        let mut dice = Dice::new(8);
        let many = |level: usize, dice: &mut Dice| (0..600).map(|i| Order::new(i, level, 1.0, dice)).collect::<Vec<_>>();
        let (new, famous) = (many(1, &mut dice), many(LEVELS, &mut dice));
        assert!(new.iter().all(|o| hard(o.species) == 1));
        assert!((1..=LEVELS).all(|h| famous.iter().any(|o| hard(o.species) == h)));
        let mean = |all: &[Order], h: usize| { let p: Vec<f32> = all.iter().filter(|o| hard(o.species) == h && o.wants == Wants::Plants).map(|o| o.pays as f32 / o.many as f32).collect(); p.iter().sum::<f32>() / p.len() as f32 };
        assert!((1..LEVELS).all(|h| mean(&famous, h) < mean(&famous, h + 1)));
        for o in new.iter().chain(&famous) {
            let d = o.species.def();
            let each = if o.wants == Wants::Plants { d.sells } else { d.harvest_sells };
            assert!(o.pays > each * o.many as u32, "it pays to take {o:?}");
            assert!(o.many > 0 && o.days() > d.days * 1.5);
        }
    }

    #[test]
    fn an_order_is_taken_grown_and_sent() {
        let mut p = shop();
        for _ in 0..40 {
            p.time += 0.01;
            p.run_desk();
        }
        let order = p.desk.orders[0];
        assert!(!order.taken && p.notices.list.iter().any(|n| n.kind == Kind::Order));
        p.trade(Act::SendOrder(order.id));
        assert_eq!(p.desk.sent, 0, "nobody sends what was not agreed on");
        p.trade(Act::TakeOrder(order.id));
        assert!(p.desk.orders[0].taken && p.desk.orders[0].until > p.time + order.species.def().days);
        p.trade(Act::SendOrder(order.id));
        assert_eq!(p.desk.sent, 0, "nor what is not there");
        match order.wants {
            Wants::Plants => grown(&mut p, order.species, order.many as usize + 1),
            Wants::Harvest => *p.stock.goods_of(order.species) = order.many as u16 + 1,
        }
        let (money, before) = (p.stock.money, p.pots.iter().filter(|x| x.plant.is_some()).count());
        p.trade(Act::SendOrder(order.id));
        assert_eq!((p.stock.money, p.desk.sent, p.desk.fame), (money + order.pays, 1, 1));
        assert!(p.desk.order(order.id).is_none());
        if order.wants == Wants::Plants {
            assert_eq!(p.pots.iter().filter(|x| x.plant.is_some()).count(), before - order.many as usize, "the pots stay, and so does the one too many");
        }
    }

    #[test]
    fn a_good_name_is_made_slowly_and_lost_by_keeping_nobody_waiting() {
        let mut p = shop();
        p.desk.fame = 12;
        let order = Order { id: 1, who: 0, species: Species::Basil, wants: Wants::Plants, many: 1, pays: 20, until: 2.0, taken: true };
        p.desk.orders = vec![order, Order { id: 2, taken: false, ..order }];
        (p.time, p.desk.next) = (1.5, 99.0);
        p.run_desk();
        p.run_desk();
        let told = |p: &Play| p.notices.list.iter().filter(|n| n.kind == Kind::Order).count();
        assert_eq!((p.desk.called(), told(&p)), ("TRUSTED", 1), "one is reminded once");
        p.time = 2.1;
        p.run_desk();
        // (An offer that nobody took costs nothing.)
        assert_eq!((p.desk.orders.len(), p.desk.fame, p.desk.called()), (0, 10, "KNOWN"));
        assert_eq!(p.desk.ahead(), Some(("TRUSTED", 2)));
    }

    #[test]
    fn nobody_orders_where_one_only_creates() {
        let mut p = shop().in_mode(Mode::Creative);
        for _ in 0..40 {
            p.time += 0.1;
            p.run_desk();
        }
        assert!(p.desk.orders.is_empty());
        let mut p = shop();
        for _ in 0..200 {
            p.time += 0.1;
            p.run_desk();
        }
        assert!((2..=MOST_OFFERS).contains(&p.desk.orders.len()));
    }

    #[test]
    fn a_save_keeps_them() {
        let mut p = shop();
        for _ in 0..40 {
            p.time += 0.1;
            p.run_desk();
        }
        p.desk.fame = 9;
        let id = p.desk.orders[0].id;
        p.trade(Act::TakeOrder(id));
        let home = testing::home();
        let back = Play::load(&p.save(), &home.house, &home.light).expect("it loads");
        assert_eq!(back.desk, p.desk);
        assert_eq!(back.sky, p.sky);
    }
}
