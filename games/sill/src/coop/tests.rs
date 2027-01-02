//! Several people in one house at once, with every word on its way for a while.

use super::*;
use crate::{ails::{Ail, Cure, Sick}, foods::Food, game::Home, play::{Pick, Tool, Wish}, shape::Dice, stock::Item, testing::{home, look_from}};
use crate::play::stress::anything;
use std::collections::VecDeque;

const FRAME: f32 = 1.0 / 60.0;

/// A host and guests, with every word on its way for a while.
struct Table {
    house: &'static House,
    light: &'static Light,
    host: Play,
    hosting: Hosting,
    guests: Vec<(Visiting, Play)>,
    up: VecDeque<(u32, u8, Vec<u8>)>,
    down: VecDeque<(u32, u8, Vec<u8>)>,
    now: u32,
    /// Words of the whole house are lost on the way, as long ones are on a bad line.
    bad: bool,
}

/// Frames a word takes, a tenth of a second.
const AWAY: u32 = 6;

impl Table {
    fn new(many: usize) -> Self {
        let Home { house, light } = home();
        let host = Play::garden_house(house, light);
        let mut t = Self { house, light, host, hosting: Hosting::default(), guests: Vec::new(), up: VecDeque::new(), down: VecDeque::new(), now: 0, bad: false };
        for i in 0..many {
            let seat = t.hosting.admit(VERSION, &format!("guest {i}"), 0).expect("room");
            let world = t.hosting.world(seat, "host", &t.host);
            let said = Hears::read(&Hears::Welcome { seat, host: "HOST".into(), world }.write()).expect("readable");
            let Hears::Welcome { seat, world, .. } = said else { panic!() };
            t.guests.push(Visiting::enter(seat, world, t.house, t.light));
        }
        t
    }

    fn frame(&mut self, host: Wish, wishes: &[Wish]) {
        self.now += 1;
        while self.up.front().is_some_and(|m| m.0 <= self.now) {
            let (_, seat, bytes) = self.up.pop_front().expect("one");
            self.hosting.hear(seat, Says::read(&bytes).expect("readable"), &mut self.host, self.house, self.light);
        }
        self.host.step(&host, self.house, self.light, FRAME);
        self.hosting.show(&mut self.host);
        self.hosting.watch(&self.host, FRAME);
        while self.down.front().is_some_and(|m| m.0 <= self.now) {
            let (_, seat, bytes) = self.down.pop_front().expect("one");
            let Some((me, play)) = self.guests.iter_mut().find(|g| g.0.seat == seat) else { continue };
            match Hears::read(&bytes) {
                Some(Hears::World(world)) => me.hear(world, play, self.house, self.light),
                Some(Hears::People(people, busy)) => me.see(people, busy, play, self.house, self.light),
                _ => panic!(),
            }
        }
        for ((me, play), w) in self.guests.iter_mut().zip(wishes) {
            play.step(w, self.house, self.light, FRAME);
            me.did(play);
            if self.now.is_multiple_of(4) {
                self.up.push_back((self.now + AWAY, me.seat, Says::Body(play.body()).write()));
                self.up.extend(me.say().map(|s| (self.now + AWAY, me.seat, s.write())));
            }
        }
        if self.now.is_multiple_of(2) {
            let people = Hears::People(self.hosting.people("host", &self.host), self.hosting.busy(&self.host)).write();
            self.down.extend(self.guests.iter().map(|(me, _)| (self.now + AWAY, me.seat, people.clone())));
        }
        if self.now.is_multiple_of(6) && !self.bad {
            for (me, _) in &self.guests {
                self.down.push_back((self.now + AWAY, me.seat, Hears::World(self.hosting.world(me.seat, "host", &self.host)).write()));
            }
        }
    }

    fn wait(&mut self, frames: usize) {
        let idle = vec![Wish::default(); self.guests.len()];
        for _ in 0..frames {
            self.frame(Wish::default(), &idle);
        }
    }

    /// One guest does something, and the others stand about.
    fn does(&mut self, who: usize, w: Wish, frames: usize) {
        for i in 0..frames {
            let mut all = vec![Wish::default(); self.guests.len()];
            all[who] = Wish { used: w.used && i == 0, ..w };
            self.frame(Wish::default(), &all);
        }
    }

    fn same(&self) {
        for (_, play) in &self.guests {
            assert_eq!(play.pots.len(), self.host.pots.len());
            for (a, b) in play.pots.iter().zip(&self.host.pots) {
                assert_eq!((a.id, a.kind, a.at, a.light), (b.id, b.kind, b.at, b.light));
                assert!((a.soil - b.soil).abs() < 0.01 && (a.wet - b.wet).abs() < 0.02, "{a:?} {b:?}");
                assert_eq!(a.plant.as_ref().map(|p| (p.species, p.seed, p.dead)), b.plant.as_ref().map(|p| (p.species, p.seed, p.dead)));
            }
            assert_eq!(Room::ALL.map(|r| play.lamps.contains(&r)), Room::ALL.map(|r| self.host.lamps.contains(&r)));
            // (Word of it is a moment old, and the clock may be running fast.)
            assert!((play.time - self.host.time).abs() < 0.005 * crate::play::SPEEDS[self.host.speed]);
        }
    }
}

fn with(tool: Tool) -> Wish {
    Wish { pick: Some(Pick { tool, kind: None }), ..Default::default() }
}

fn hold() -> Wish {
    Wish { using: true, used: true, ..Default::default() }
}

#[test]
fn a_guest_grows_a_plant_in_the_hosts_house() {
    let mut t = Table::new(2);
    let spot = Vec3::new(10.6, 0.62, 0.5);
    look_from(&mut t.guests[0].1, Vec3::new(10.5, 0.0, 1.5), spot);
    t.does(0, with(Tool::Pots), 1);
    t.does(0, hold(), 1);
    assert_eq!((t.guests[0].1.pots.len(), t.host.pots.len()), (4, 3), "their own hand is quicker than the word of it");
    t.wait(30);
    assert_eq!(t.host.pots.len(), 4);
    t.same();
    look_from(&mut t.guests[0].1, Vec3::new(10.5, 0.0, 1.5), spot + Vec3::Y * 0.08);
    t.does(0, with(Tool::Soil), 1);
    t.does(0, hold(), 110);
    t.does(0, with(Tool::Seeds), 1);
    t.does(0, hold(), 1);
    t.does(0, with(Tool::Water), 1);
    t.does(0, hold(), 80);
    t.wait(40);
    t.same();
    let pot = t.host.pots.last().expect("it").clone();
    assert!(pot.soil == 1.0 && pot.wet > 0.4 && pot.plant.is_some(), "{pot:?}");
    // Fertilizer comes out of the one storage, and everybody knows of it.
    let had = t.host.stock.count(Item::Food(Food::Plain));
    t.does(0, with(Tool::Food), 1);
    t.does(0, hold(), 1);
    t.wait(30);
    let fed = |p: &Play| p.pots.last().and_then(|p| p.fed).map(|f| f.food);
    assert_eq!((fed(&t.host), fed(&t.guests[1].1)), (Some(Food::Plain), Some(Food::Plain)));
    assert_eq!(t.host.stock.count(Item::Food(Food::Plain)), had - 1);
    // So does a remedy, and everybody sees what the plant has and that it was treated.
    let what = |p: &Play| p.pots.last().and_then(|p| p.plant.as_ref()).map(|p| (p.sick.map(|s| s.ail), p.guard.map(|g| g.cure)));
    t.host.pots.last_mut().and_then(|p| p.plant.as_mut()).expect("it").sick = Some(Sick::new(Ail::Mealybugs));
    t.wait(40);
    assert_eq!(what(&t.guests[1].1), Some((Some(Ail::Mealybugs), None)));
    t.does(0, Wish { harvest: true, ..Default::default() }, 1);
    t.wait(30);
    assert_eq!([what(&t.host), what(&t.guests[1].1)], [Some((None, None)); 2], "the sick leaves were picked off");
    t.host.pots.last_mut().and_then(|p| p.plant.as_mut()).expect("it").sick = Some(Sick::new(Ail::Mealybugs));
    t.wait(40);
    t.does(0, with(Tool::Care), 1);
    t.does(0, hold(), 1);
    t.wait(30);
    assert_eq!([what(&t.host), what(&t.guests[1].1)], [Some((Some(Ail::Mealybugs), Some(Cure::Soap))); 2]);
    assert_eq!(t.host.stock.count(Item::Cure(Cure::Soap)) as u16, crate::stock::USES - 1);
    // The other guest sees it, and who did it.
    assert!(t.guests[1].1.pots.iter().any(|p| p.id == pot.id && p.plant.is_some()));
    assert_eq!(t.guests[1].1.others.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["HOST", "GUEST 0"]);
    t.does(1, Wish { lamp: true, ..Default::default() }, 1);
    t.wait(30);
    assert_eq!(t.host.lamps.len(), 1);
    t.same();
}

#[test]
fn only_one_of_two_gets_the_pot() {
    let mut t = Table::new(2);
    for (_, play) in &mut t.guests {
        look_from(play, Vec3::new(1.2, 0.0, 4.86), Vec3::new(0.42, 0.25, 4.62));
    }
    t.frame(Wish::default(), &[with(Tool::Hands); 2]);
    t.frame(Wish::default(), &[hold(); 2]);
    assert!(t.guests.iter().all(|g| g.1.carried.is_some()), "both think so at first");
    t.wait(40);
    let have: Vec<bool> = t.guests.iter().map(|g| g.1.carried.is_some()).collect();
    assert_eq!(have.iter().filter(|h| **h).count(), 1, "{have:?}");
    assert_eq!(t.host.pots.len(), 2);
    assert_eq!(t.host.others.iter().filter(|p| p.holds.is_some()).count(), 1);
    t.same();
    // Whoever carries it off and leaves does not take it along; and it is in a save of the time.
    assert_eq!(t.host.save().lines().filter(|l| l.starts_with("pot=")).count(), 3);
    for seat in [1, 2] {
        t.hosting.part(seat, &mut t.host, t.house, t.light);
    }
    assert_eq!((t.host.pots.len(), t.host.others.len(), t.hosting.many()), (3, 0, 1));
}

#[test]
fn four_people_making_a_mess_still_agree() {
    let mut t = Table::new(3);
    let mut d = Dice::new(12);
    let mut any = move || {
        let mut w = Wish { turn: glam::Vec2::new(d.roll() * 0.24 - 0.12, d.roll() * 0.1 - 0.05), walk: glam::Vec2::Y, using: d.roll() > 0.4, used: d.roll() > 0.9, ..Default::default() };
        if d.roll() > 0.96 {
            w.pick = Some(Pick { tool: Tool::ALL[(d.roll() * 5.0) as usize % 5], kind: None });
            w.kind_by = 1;
        }
        (w.remove, w.undo, w.harvest, w.lamp, w.faster) = (d.roll() > 0.995, d.roll() > 0.99, d.roll() > 0.99, d.roll() > 0.997, d.roll() > 0.999);
        w
    };
    for _ in 0..60 * 60 * 3 {
        t.frame(any(), &[any(), any(), any()]);
    }
    t.wait(60);
    t.same();
    assert!(t.host.pots.len() > 3, "{}", t.host.pots.len());
    let mut ids: Vec<u32> = t.host.pots.iter().map(|p| p.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), t.host.pots.len());
}

#[test]
fn the_house_has_four_seats_and_one_version() {
    let mut h = Hosting::default();
    assert!(h.admit(VERSION + 1, "x", 0).is_err());
    assert_eq!([0; 3].map(|_| h.admit(VERSION, " ", 0).ok()), [Some(1), Some(2), Some(3)]);
    assert!(h.admit(VERSION, "one too many", 0).is_err());
    assert_eq!(h.name(2), "GARDENER");
}

#[test]
fn nonsense_from_outside_does_no_harm() {
    let mut d = Dice::new(99);
    let t = Table::new(1);
    let whole = Hears::World(t.hosting.world(1, "host", &t.host)).write();
    let acts = Says::Acts { seq: 1, acts: vec![Act::Put { id: 5, kind: PotKind::Blue, at: Vec3::ONE, turn: 0.0 }, Act::RestorePot(t.host.pots[0].clone()), Act::Lamp(Room::Kitchen, true)] }.write();
    let (house, light) = (t.house, t.light);
    let mut play = Play::garden_house(house, light);
    for i in 0..60_000 {
        let mut bytes = if i % 2 == 0 { whole.clone() } else { acts.clone() };
        for _ in 0..1 + (d.roll() * 6.0) as usize {
            let at = (d.roll() * bytes.len() as f32) as usize % bytes.len();
            bytes[at] = (d.roll() * 256.0) as u8;
        }
        bytes.truncate((d.roll() * 1.3 * bytes.len() as f32) as usize);
        Hears::read(&bytes);
        if let Some(Says::Acts { acts, .. }) = Says::read(&bytes) {
            for act in acts {
                play.done_by(1, act, house, light);
            }
        }
    }
    assert!(play.pots.len() < 80 && play.pots.iter().all(|p| p.at.is_finite() && p.soil <= 1.0 && p.wet <= 1.31));
    play.step(&Wish::default(), house, light, FRAME);
}

#[test]
fn while_the_host_is_in_the_menu_the_clock_stands_for_everybody() {
    let mut t = Table::new(1);
    t.wait(30);
    t.host.still = true;
    t.wait(30);
    let (own, theirs) = (t.host.time, t.guests[0].1.time);
    assert!(t.guests[0].1.still);
    // The guest can still walk about.
    let from = t.guests[0].1.feet;
    t.does(0, Wish { walk: glam::Vec2::Y, ..Default::default() }, 60);
    assert!(t.host.time == own && t.guests[0].1.time == theirs && t.guests[0].1.feet != from);
    t.host.still = false;
    t.wait(60);
    assert!(t.host.time > own && t.guests[0].1.time > theirs && !t.guests[0].1.still);
    t.same();
}

/// What a guest buys and sells on the computer is between two steps of the game, and the host hears of it.
#[test]
fn what_a_guest_orders_is_ordered_for_everybody() {
    let mut t = Table::new(2);
    t.wait(30);
    let (money, parcels) = (t.host.stock.money, t.host.parcels.len());
    t.guests[0].1.trade(Act::Buy(List::from([(Item::Pot(PotKind::Terracotta), 1)])));
    t.wait(60);
    assert!(t.host.stock.money < money && t.host.parcels.len() == parcels + 1, "{} {}", t.host.stock.money, t.host.parcels.len());
    assert!(t.guests.iter().all(|g| g.1.stock.money == t.host.stock.money && g.1.parcels.len() == parcels + 1));
}

/// Orders are the shop's: a guest can take and send them, and everybody has the same weather.
#[test]
fn a_guest_takes_an_order_and_sends_it() {
    use crate::play::orders::{Order, Wants};
    let mut t = Table::new(2);
    t.host.sky = 77;
    let order = Order { id: 3, who: 1, species: Species::Basil, wants: Wants::Harvest, many: 2, pays: 31, until: t.host.time + 2.0, taken: false };
    (t.host.desk.orders, t.host.desk.came, t.host.desk.next) = (vec![order], 3, 999.0);
    *t.host.stock.goods_of(Species::Basil) = 2;
    t.wait(60);
    assert!(t.guests.iter().all(|g| g.1.desk.orders == [order] && g.1.sky == 77));
    t.guests[0].1.trade(Act::TakeOrder(3));
    t.wait(60);
    assert!(t.host.desk.orders[0].taken && t.guests.iter().all(|g| g.1.desk == t.host.desk));
    let money = t.host.stock.money;
    t.guests[0].1.trade(Act::SendOrder(3));
    t.wait(60);
    assert_eq!((t.host.stock.money, t.host.desk.sent, t.host.desk.orders.len()), (money + 31, 1, 0));
    assert!(t.guests.iter().all(|g| g.1.desk == t.host.desk && g.1.stock.money == money + 31));
}

/// Whoever it is that goes to another house, everybody goes along; and what they carried stays in the old one.
#[test]
fn everybody_moves_house_together() {
    for who in [0, 1] {
        let mut t = Table::new(3);
        t.wait(30);
        let from = t.host.site();
        for to in [Site::Cabin, Site::Apartment, from] {
            let pots: Vec<_> = t.host.pots.iter().map(|p| (p.id, p.at)).collect();
            let first = pots.iter().find(|p| Site::at(p.1) == from).expect("a pot").0;
            if to == Site::Cabin {
                // Somebody else has one in their hands.
                let at = pots.iter().find(|p| p.0 == first).expect("it").1;
                let to = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].into_iter().find(|way| {
                    look_from(&mut t.guests[1].1, at.with_y(0.0) + *way * 1.1, at + Vec3::Y * 0.1);
                    t.does(1, with(Tool::Hands), 1);
                    t.guests[1].1.aim == Some(first)
                });
                assert!(to.is_some(), "it can be seen");
                t.does(1, with(Tool::Hands), 1);
                t.does(1, hold(), 1);
                t.wait(20);
                assert_eq!(t.guests[1].1.carried.as_ref().map(|c| c.pot.id), Some(first));
            }
            let goes = if who == 0 { &mut t.host } else { &mut t.guests[who - 1].1 };
            assert!(goes.travel(to));
            t.wait(260);
            let all: Vec<&Play> = std::iter::once(&t.host).chain(t.guests.iter().map(|g| &g.1)).collect();
            for (i, p) in all.iter().enumerate() {
                assert!(p.site() == to && !p.asleep() && p.dark() == 0.0 && p.carried.is_none(), "{who} {i}: {:?}", p.site());
                assert!(all[..i].iter().all(|o| o.feet.distance(p.feet) > 0.4), "{who} {i}: two in one spot");
            }
            let mut now: Vec<_> = t.host.pots.iter().map(|p| (p.id, p.at)).collect();
            now.sort_by_key(|p| p.0);
            let mut pots = pots;
            pots.sort_by_key(|p| p.0);
            assert_eq!(now, pots, "nothing came along");
            t.same();
        }
    }
}

#[test]
fn guests_come_to_whichever_house_the_host_is_in() {
    let Home { house, light } = home();
    for site in Site::ALL {
        let mut play = Play::new(house, light);
        play.bought = Site::House;
        play.arrive(site);
        let mut host = Hosting::default();
        let seat = host.admit(VERSION, "BEN", 0).expect("room");
        // By way of bytes, as over the network.
        let told = Hears::World(host.world(seat, "ANN", &play)).write();
        let Some(Hears::World(world)) = Hears::read(&told) else { panic!("it can be read") };
        for (a, b) in play.pots.iter().zip(&world.pots) {
            assert_eq!(a.at, b.at, "to the millimetre");
        }
        let (_, guest) = Visiting::enter(seat, world, house, light);
        assert_eq!((guest.site(), guest.owns(Site::House)), (site, true));
        // The guest buys nothing twice, and the host hears of what they buy.
        play.bought = Site::Cabin;
        play.stock.money = Site::Apartment.price();
        play.done_by(seat, Act::BuyHome(Site::Apartment), house, light);
        play.done_by(seat, Act::BuyHome(Site::Apartment), house, light);
        assert!(play.owns(Site::Apartment) && !play.owns(Site::House) && play.stock.money == 0);
    }
}

/// A friend plants the host's sapling in the lawn, and fills and sows a water system.
#[test]
fn a_guest_plants_a_tree_and_sows_in_water() {
    use crate::{house::LOW, plants::{PotKind, SAPLING}, play::{Plant, Pot}, shelves::{Shelf, ShelfKind}};
    let mut t = Table::new(2);
    let mut pot = Pot { soil: 1.0, wet: 0.8, ..t.host.fresh(PotKind::Blue, Vec3::new(6.0, LOW, 17.0)) };
    pot.plant = Some(Plant::new(Species::Fig, SAPLING, 5));
    let id = pot.id;
    t.host.stand(pot, t.house, t.light);
    t.host.stock.add(Item::Shelf(ShelfKind::WaterTub), 1);
    t.host.stock.add(Item::Seeds(Species::Basil), 3);
    assert!(t.host.stand_shelf(Shelf { id: 900, kind: ShelfKind::WaterTub, at: Vec3::new(3.6, 0.0, 11.0), turn: 0, tank: 0.0 }, t.house));
    t.wait(30);
    let me = |t: &mut Table, feet: Vec3, at: Vec3| look_from(&mut t.guests[0].1, feet, at);
    me(&mut t, Vec3::new(6.0, LOW, 18.6), Vec3::new(6.0, LOW + 0.1, 17.0));
    t.does(0, with(Tool::Hands), 1);
    t.does(0, hold(), 1);
    t.wait(30);
    me(&mut t, Vec3::new(6.0, LOW, 18.6), Vec3::new(5.0, LOW, 17.0));
    t.does(0, Wish::default(), 1);
    t.does(0, hold(), 1);
    t.wait(40);
    t.same();
    let tree = t.host.pots.iter().find(|p| p.id == id).expect("the tree");
    assert!(tree.kind == PotKind::Tree && tree.at.distance(Vec3::new(5.0, LOW, 17.0)) < 0.2, "{tree:?}");
    // The tank, and a seed over it.
    let tub = |p: &Play| p.shelves.iter().find(|s| s.id == 900).expect("the tub").clone();
    let hole = tub(&t.host).sites().next().expect("a hole");
    me(&mut t, Vec3::new(3.6, 0.0, 12.6), hole);
    t.guests[0].1.can = 1.0;
    t.does(0, with(Tool::Water), 1);
    t.does(0, hold(), 120);
    t.does(0, Wish { pick: Some(Pick { tool: Tool::Seeds, kind: Some(0) }), ..Default::default() }, 1);
    t.does(0, hold(), 1);
    t.wait(40);
    t.same();
    let full = tub(&t.host).tank;
    assert!(full > 0.02 && t.guests.iter().all(|g| (tub(&g.1).tank - full).abs() < 0.01), "{full}");
    assert_eq!(t.host.pots.iter().filter(|p| p.kind == PotKind::Cup && p.plant.is_some()).count(), 1);
    assert_eq!(t.host.stock.count(Item::Seeds(Species::Basil)), t.guests[1].1.stock.count(Item::Seeds(Species::Basil)));
}

/// Whoever goes to bed, all of them sleep the same night and get up beside that bed.
#[test]
fn everybody_sleeps_when_one_does() {
    for who in [0, 1] {
        let mut t = Table::new(3);
        t.host.time = 2.0 + 20.0 / 24.0;
        t.host.stock.money += 7;
        t.wait(30);
        let (lo, hi) = *t.house.beds.iter().find(|b| Site::at(b.0) == Site::House).expect("a bed");
        // Before whichever side of it is free.
        let middle = (lo + hi) * 0.5;
        let feet = [Vec3::new(middle.x, 0.0, hi.z + 0.5), Vec3::new(middle.x, 0.0, lo.z - 0.5), Vec3::new(hi.x + 0.5, 0.0, middle.z), Vec3::new(lo.x - 0.5, 0.0, middle.z)]
            .into_iter().find(|f| t.house.solids.iter().all(|s| s.flat || f.x < s.lo.x - 0.25 || f.x > s.hi.x + 0.25 || f.z < s.lo.z - 0.25 || f.z > s.hi.z + 0.25 || s.lo.y > 1.7 || s.hi.y < 0.2)).expect("a free side");
        let sleeper = if who == 0 { &mut t.host } else { &mut t.guests[who - 1].1 };
        look_from(sleeper, feet, middle);
        if who == 0 {
            t.frame(with(Tool::Hands), &[Wish::default(); 3]);
            t.frame(hold(), &[Wish::default(); 3]);
        } else {
            t.does(who - 1, with(Tool::Hands), 1);
            t.does(who - 1, hold(), 1);
        }
        t.wait(70);
        fn everybody(t: &Table) -> Vec<&Play> {
            std::iter::once(&t.host).chain(t.guests.iter().map(|g| &g.1)).collect()
        }
        let all = everybody(&t);
        assert!(all.iter().all(|p| p.asleep() && p.dark() > 0.9), "{who}: {:?} {}", all.iter().map(|p| p.dark()).collect::<Vec<_>>(), all[who].hint);
        t.wait(150);
        let all = everybody(&t);
        let told: Vec<_> = all.iter().map(|p| p.night.and_then(|n| n.tally)).collect();
        assert!(told[0].is_some() && told.iter().all(|x| *x == told[0]), "{told:?}");
        // Everybody goes on when they have read it. Whoever does not press anything stays, and holds up nobody else.
        let press = Wish { used: true, ..Wish::default() };
        t.does(1, press, 1);
        t.wait(70);
        let all = everybody(&t);
        assert_eq!(all.iter().map(|p| p.asleep()).collect::<Vec<_>>(), [true, true, false, true]);
        t.frame(press, &[press; 3]);
        t.wait(70);
        let all = everybody(&t);
        for (i, p) in all.iter().enumerate() {
            assert!(!p.asleep() && p.dark() == 0.0 && p.time.floor() == 3.0 && p.hour() < 8.0, "{who} {i}");
            let far = p.feet.distance(feet);
            assert!(if i == who { far < 0.05 } else { (0.5..1.7).contains(&far) }, "{who} {i}: {far}");
            assert!(all[..i].iter().all(|o| o.feet.distance(p.feet) > 0.4), "{who} {i}: two in one spot");
        }
    }
}

#[test]
fn fires_and_the_story_are_everybodys() {
    use crate::{house::fittings::Fitting, play::Mode};
    let mut t = Table::new(2);
    t.host.set_mode(Mode::Story);
    t.wait(40);
    assert!(t.guests.iter().all(|g| g.1.mode == Mode::Story && g.1.tale.step == 0));
    // A guest lights the stove: it burns for everybody, and the story goes on with it.
    let at = crate::house::CABIN + glam::Vec3::new(1.0, 0.0, 1.9);
    t.guests[0].1.tool = Tool::Hands;
    look_from(&mut t.guests[0].1, at, Fitting::WoodStove.at());
    t.wait(5);
    t.does(0, Wish { used: true, ..Wish::default() }, 1);
    t.wait(60);
    assert!(t.host.on == [Fitting::WoodStove] && t.host.tale.step == 1, "{:?}", t.host.tale);
    assert!(t.guests.iter().all(|g| g.1.on == [Fitting::WoodStove] && g.1.tale.step == 1));
}

/// While anybody fills or waters something, all of them see it fill alike, whoever else is at it, also on a line on
/// which every word of the whole house is lost.
#[test]
fn everybody_sees_a_pot_fill_as_it_is_filled() {
    use crate::soils::Earth;
    for bad in [false, true] {
        let mut t = Table::new(3);
        t.host.stock = crate::stock::Stock::plenty();
        t.wait(30);
        let (id, at) = t.host.pots.iter().find(|p| p.soil == 0.0 && !p.kind.hangs()).map(|p| (p.id, p.at)).expect("an empty pot");
        let all = |t: &mut Table, act: &mut dyn FnMut(usize, &mut Play)| {
            act(0, &mut t.host);
            for (i, g) in t.guests.iter_mut().enumerate() {
                act(i + 1, &mut g.1);
            }
        };
        let earth = |e: Earth| Earth::ALL.iter().position(|x| *x == e);
        all(&mut t, &mut |i, p| {
            look_from(p, (at - Vec3::Z * 1.2).with_y(0.0), at + Vec3::Y * 0.05);
            p.can = 1.0;
            // (Two have one soil, and two another.)
            p.take(Pick { tool: Tool::Soil, kind: earth(if i < 2 { Earth::Potting } else { Earth::Compost }) });
        });
        t.bad = bad;
        let levels = |t: &Table| -> Vec<(f32, f32, f32)> { std::iter::once(&t.host).chain(t.guests.iter().map(|g| &g.1)).map(|p| p.pot(id).map_or((-1.0, 0.0, 0.0), |x| (x.soil, x.wet, x.mix.share(Earth::Compost)))).collect() };
        // What there is between two of them, at most: as much as comes about while a word is under way.
        let apart = |all: &[(f32, f32, f32)], much: f32| all.iter().all(|a| (a.0 - all[0].0).abs() < much && (a.1 - all[0].1).abs() < much);
        let using = Wish { using: true, ..Wish::default() };
        let idle = Wish::default();
        // One guest alone, then a guest and the host and another one at once.
        for (host, guests, frames) in [(idle, [using, idle, idle], 20), (using, [using, using, idle], 12), (idle, [idle, using, idle], 4)] {
            for _ in 0..frames {
                let before = levels(&t);
                t.frame(host, &guests);
                let now = levels(&t);
                assert!(apart(&now, 0.45), "{bad} {now:?}");
                // It never sinks back before anybody's eyes.
                assert!(before.iter().zip(&now).all(|(a, b)| b.0 > a.0 - 0.02), "{bad} {before:?} {now:?}");
            }
        }
        let watched = levels(&t);
        assert!(watched[3].0 > 0.15, "who only looks on sees it too: {bad} {watched:?}");
        t.wait(40);
        let now = levels(&t);
        assert!(now[0].0 > 0.5 && apart(&now, 0.01) && now.iter().all(|a| (a.2 - now[0].2).abs() < 0.02), "{bad} {now:?}");
        // And water, by two at once.
        all(&mut t, &mut |_, p| p.take(Pick { tool: Tool::Water, kind: Some(0) }));
        for _ in 0..20 {
            t.frame(idle, &[using, using, idle]);
        }
        let watched = levels(&t);
        t.wait(40);
        let now = levels(&t);
        assert!(watched[3].1 > now[0].1 * 0.2 && now[0].1 > 0.1 && apart(&now, 0.02), "{bad} {watched:?} {now:?}");
        // What is in the storage room is the same for all, once the whole house was told of again.
        t.bad = false;
        t.wait(30);
        let host = t.host.stock.litres(Earth::Compost);
        assert!(host < 900.0 && t.guests.iter().all(|g| (g.1.stock.litres(Earth::Compost) - host).abs() < 0.01));
        t.same();
    }
}

/// What is taken up is gone from its place at once for everybody, and there again when it is put down.
#[test]
fn what_is_carried_is_in_one_place_only() {
    let mut t = Table::new(2);
    t.wait(30);
    let (id, at) = t.host.pots.iter().find(|p| p.soil == 0.0 && !p.kind.hangs()).map(|p| (p.id, p.at)).expect("a pot");
    look_from(&mut t.guests[0].1, (at - Vec3::Z * 1.2).with_y(0.0), at + Vec3::Y * 0.05);
    t.does(0, with(Tool::Hands), 1);
    t.bad = true;
    t.does(0, hold(), 1);
    for _ in 0..40 {
        t.wait(1);
        let other = &t.guests[1].1;
        let held = other.others.iter().filter(|o| o.holds.as_ref().is_some_and(|h| h.id == id)).count();
        assert_eq!(held + other.pots.iter().filter(|p| p.id == id).count(), 1);
    }
    assert!(t.guests[1].1.pot(id).is_none());
    t.does(0, hold(), 1);
    t.wait(20);
    assert!(t.guests.iter().all(|g| g.1.pot(id).is_some_and(|p| p.at.distance(at) < 0.6)));
}

/// A plant is dug up in the host's house, carried about and planted again: everybody sees the same, and if the guest
/// goes away with it in their hands it is where it was.
#[test]
fn a_guest_moves_a_plant_with_the_shovel() {
    use crate::{plants::{PotKind, Species}, play::Plant, young::Gear};
    let mut t = Table::new(2);
    let at = Vec3::new(10.6, 0.62, 0.5);
    t.host.pots.clear();
    for (i, grows) in [true, false].into_iter().enumerate() {
        let mut pot = t.host.fresh(PotKind::Terracotta, at + Vec3::X * 0.4 * i as f32);
        (pot.soil, pot.wet) = (if grows { 1.0 } else { 0.0 }, 0.7);
        pot.plant = grows.then(|| Plant::new(Species::Mint, 1.0, 5));
        t.host.stand(pot, t.house, t.light);
    }
    t.wait(40);
    let (from, to) = (t.host.pots[0].clone(), t.host.pots[1].clone());
    let looks = |t: &mut Table, at: Vec3| look_from(&mut t.guests[0].1, at + Vec3::new(0.0, 0.0, 1.0), at + Vec3::Y * 0.05);
    looks(&mut t, from.at);
    t.does(0, Wish { pick: Some(Pick { tool: Tool::Gear, kind: Some(crate::young::Gear::ALL.iter().position(|g| *g == Gear::Shovel).expect("one")) }), ..Default::default() }, 2);
    t.does(0, hold(), 1);
    assert!(t.guests[0].1.has_dug(), "{}", t.guests[0].1.hint);
    t.wait(40);
    assert!(t.guests[0].1.has_dug() && t.host.held_by(1).is_some_and(|p| p.kind == PotKind::Ball));
    assert!(t.guests[1].1.others.iter().any(|o| o.holds.as_ref().is_some_and(|p| p.kind == PotKind::Ball)), "the other guest sees it");
    looks(&mut t, to.at);
    t.does(0, Wish::default(), 2);
    t.does(0, hold(), 1);
    t.wait(40);
    t.same();
    assert!(t.host.pot(to.id).is_some_and(|p| p.plant.is_some() && p.soil >= 0.6) && t.host.pot(from.id).is_some_and(|p| p.plant.is_none() && p.soil == 0.0));
    // Once more, and then the guest is gone.
    looks(&mut t, to.at);
    t.does(0, Wish::default(), 2);
    t.does(0, hold(), 1);
    t.wait(40);
    assert!(t.host.held_by(1).is_some(), "{} {:?}", t.guests[0].1.hint, t.guests[0].1.aim);
    t.host.put_back(1, t.house, t.light);
    assert!(t.host.pot(to.id).is_some_and(|p| p.plant.is_some()));
}

/// A guest weeds, pollinates and cooks: the host's house has it all, and the money.
#[test]
fn what_a_guest_does_in_the_small_games_counts_for_everybody() {
    use crate::{plants::{PotKind, Species}, play::Plant};
    let mut t = Table::new(2);
    t.host.pots.clear();
    let mut pot = t.host.fresh(PotKind::Terracotta, Vec3::new(10.6, 0.62, 0.5));
    (pot.soil, pot.wet) = (1.0, 0.7);
    let mut tomato = Plant::new(Species::Tomato, 0.9, 5);
    tomato.weeds = 1.0;
    pot.plant = Some(tomato);
    t.host.stand(pot, t.house, t.light);
    *t.host.stock.goods_of(Species::Tomato) = 2;
    t.wait(40);
    let (id, had) = (t.host.pots[0].id, t.host.stock.money);
    assert_eq!(t.guests[0].1.pot(id).and_then(|p| p.plant.as_ref()).map(|p| p.pollen), Some(0));
    t.guests[0].1.acts.extend([Act::Weed { id, out: 6 }, Act::Pollinate { id, well: 3 }, Act::Cook { what: vec![(Species::Tomato, 2)], well: 5 }]);
    // (As the end of a frame does it.)
    let (me, play) = &mut t.guests[0];
    me.did(play);
    t.wait(40);
    t.same();
    let now = t.host.pots[0].plant.as_ref().expect("it");
    assert!((now.pollen, now.weeds < 0.1, *t.host.stock.clone().goods_of(Species::Tomato), t.host.stock.money > had) == (3, true, 0, true), "{now:?} {had} {}", t.host.stock.money);
    assert!(t.guests.iter().all(|g| g.1.pot(id).and_then(|p| p.plant.as_ref()).is_some_and(|p| p.pollen == 3 && p.weeds < 0.1)));
}

/// A pot put down by a guest, somewhere in the garden room.
fn puts_a_pot(t: &mut Table, at: Vec3) {
    look_from(&mut t.guests[0].1, Vec3::new(at.x, 0.0, at.z + 1.0), at);
    t.does(0, with(Tool::Pots), 1);
    t.does(0, hold(), 1);
    t.wait(30);
}

/// Whoever comes back later gets new numbers for what they make, not those of what they made the last time.
#[test]
fn whoever_comes_back_can_still_put_pots_down() {
    let mut t = Table::new(1);
    puts_a_pot(&mut t, Vec3::new(10.6, 0.62, 0.5));
    assert_eq!(t.host.pots.len(), 4);
    assert!(t.hosting.part(1, &mut t.host, t.house, t.light).is_some());
    let seat = t.hosting.admit(VERSION, "another", 0).expect("room");
    (t.up, t.down) = Default::default();
    t.guests = vec![Visiting::enter(seat, t.hosting.world(seat, "host", &t.host), t.house, t.light)];
    puts_a_pot(&mut t, Vec3::new(11.1, 0.62, 0.5));
    assert_eq!(t.host.pots.len(), 5, "the second one is there for everybody");
    t.same();
}

/// The line breaks just as a pot is put down: then it is still in the hand, and nowhere else.
#[test]
fn a_pot_put_down_as_the_line_broke_is_still_in_the_hand() {
    let mut t = Table::new(1);
    let (id, at) = t.host.pots.iter().find(|p| p.soil == 0.0 && !p.kind.hangs()).map(|p| (p.id, p.at)).expect("a pot");
    look_from(&mut t.guests[0].1, (at - Vec3::Z * 1.2).with_y(0.0), at + Vec3::Y * 0.05);
    t.does(0, with(Tool::Hands), 1);
    t.does(0, hold(), 1);
    t.wait(30);
    assert!(t.host.held_by(1).is_some_and(|p| p.id == id));
    let world = t.hosting.world(1, "host", &t.host);
    let (me, play) = &mut t.guests[0];
    play.step(&hold(), t.house, t.light, FRAME);
    me.did(play);
    assert!(play.carried.is_none() && me.say().is_some(), "said, and lost");
    me.again(1, world, play, t.house, t.light);
    assert!(play.carried.as_ref().is_some_and(|c| c.pot.id == id), "it is neither here nor there");
    t.does(0, hold(), 1);
    t.wait(40);
    assert!(t.host.held_by(1).is_none());
    t.same();
}

/// Somebody who left and is back before the host missed them hears of the house as before.
#[test]
fn whoever_is_back_before_they_were_missed_hears_everything() {
    let mut t = Table::new(1);
    t.hosting.hear(1, Says::Acts { seq: 500, acts: Vec::new() }, &mut t.host, t.house, t.light);
    (t.up, t.down) = Default::default();
    t.guests = vec![Visiting::enter(1, t.hosting.world(1, "host", &t.host), t.house, t.light)];
    t.does(0, Wish { lamp: true, ..Wish::default() }, 1);
    t.wait(30);
    t.host.stock.money += 77;
    t.wait(30);
    assert_eq!(t.guests[0].1.stock.money, t.host.stock.money);
    t.same();
}

/// Everything there is to be told arrives whole, here and in what is kept.
#[test]
fn long_news_arrive_whole() {
    let text = "THE SNAKE PLANT IN THE LIVING ROOM GETS TOO LITTLE LIGHT: MOVE IT TO A WINDOW OR UNDER A GROW LIGHT";
    let Some(Hears::News(crate::notices::News { text: said, .. })) = Hears::read(&Hears::News(crate::notices::News::of(crate::notices::Kind::Light, text)).write()) else { panic!() };
    assert_eq!(said, text);
}

/// Three people press everything at once, one of them leaves and comes back again and again, and some of what is said
/// is lost. Once they let go, it is the same house for everybody, and no pot has come or gone.
#[test]
fn whoever_presses_everything_together_still_agrees() {
    let long = std::env::var("SILL_SOAK").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let count = |p: &Play| {
        use crate::plants::PotKind;
        let held: Vec<Pot> = (1..MOST_PEOPLE as u8).filter_map(|seat| p.held_by(seat)).collect();
        let stands = p.pots.iter().chain(&held).chain(p.carried.iter().map(|c| &c.pot));
        stands.filter(|x| PotKind::ALL.contains(&x.kind) && x.kind != PotKind::Ball).count() as u32 + PotKind::ALL.iter().map(|k| p.stock.count(Item::Pot(*k))).sum::<u32>()
    };
    for seed in 0..4 * long {
        let mut d = Dice::new(seed + 900);
        let mut t = Table::new(2);
        t.host.stock = crate::stock::Stock::plenty();
        t.wait(20);
        let pots = count(&t.host);
        for frame in 1..60 * 60 {
            let all = [anything(&mut d), anything(&mut d)];
            t.bad = frame % 600 > 500;
            t.frame(anything(&mut d), &all);
            assert_eq!(count(&t.host), pots, "seed {seed}, frame {frame}: pots came or went");
            if frame % 700 == 0 {
                // The second guest leaves, or the line breaks and they are back.
                t.up.retain(|m| m.1 != 2);
                t.down.retain(|m| m.1 != 2);
                let gone = d.roll() > 0.5;
                if gone {
                    t.hosting.part(2, &mut t.host, t.house, t.light);
                    assert_eq!(t.hosting.admit(VERSION, "again", 0), Ok(2));
                }
                let world = t.hosting.world(2, "host", &t.host);
                if gone {
                    t.guests[1] = Visiting::enter(2, world, t.house, t.light);
                } else {
                    let (me, play) = &mut t.guests[1];
                    me.again(2, world, play, t.house, t.light);
                }
            }
            if frame % 1500 == 0 {
                let at = [Vec3::new(8.6, 0.0, 1.9), Vec3::new(3.5, crate::house::LOW, 18.0), Vec3::new(9.0, 0.0, 7.0)][(d.roll() * 3.0) as usize % 3];
                for p in std::iter::once(&mut t.host).chain(t.guests.iter_mut().map(|g| &mut g.1)) {
                    p.feet = at;
                }
            }
        }
        t.bad = false;
        t.wait(15 * 60);
        t.same();
        for (_, play) in &t.guests {
            let shelves = |p: &Play| p.shelves.iter().map(|s| (s.id, s.kind, s.at, s.turn)).collect::<Vec<_>>();
            assert_eq!(shelves(play), shelves(&t.host), "seed {seed}");
            assert_eq!(play.stock, t.host.stock, "seed {seed}");
        }
        for (i, (_, play)) in t.guests.iter().enumerate() {
            assert_eq!(play.carried.as_ref().map(|c| c.pot.id), t.host.held_by(i as u8 + 1).map(|p| p.id), "seed {seed}");
        }
        println!("seed {seed}: {} pots, {} shelves", t.host.pots.len(), t.host.shelves.len());
    }
}
