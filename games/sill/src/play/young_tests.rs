//! Cuttings, jars, the shovel and the two small games, by the rules.

use super::*;
use glam::Vec3Swizzles;
use crate::{ails::Ail, game::Home, testing::{home, look_at, look_from}, young::{Gear, PLANTLETS}};

const TABLE: Vec3 = Vec3::new(10.6, 0.62, 0.5);

/// Somebody before pots of these kinds in a row, each with soil and water in it.
fn before(kinds: &[PotKind]) -> (Play, Vec<u32>) {
    let Home { house, light } = home();
    let mut p = Play::garden_house(house, light);
    p.pots.clear();
    for (i, kind) in kinds.iter().enumerate() {
        let mut pot = p.fresh(*kind, TABLE + Vec3::X * (i as f32 * 0.3 - 0.3));
        (pot.soil, pot.wet, pot.light) = (1.0, 0.8, 0.7);
        p.pots.push(pot);
    }
    let ids = p.pots.iter().map(|p| p.id).collect();
    look_from(&mut p, TABLE + Vec3::new(0.0, 0.0, 1.0), TABLE);
    (p, ids)
}

fn go(p: &mut Play, w: Wish, frames: usize) {
    let Home { house, light } = home();
    for i in 0..frames {
        p.step(&Wish { used: w.used && i == 0, ..w }, house, light, 1.0 / 60.0);
    }
}

fn press() -> Wish {
    Wish { using: true, used: true, ..Default::default() }
}

fn holds(p: &mut Play, tool: Tool, kind: usize) {
    go(p, Wish { pick: Some(Pick { tool, kind: Some(kind) }), ..Default::default() }, 1);
}

fn uses(p: &mut Play, id: u32) {
    let at = p.pot(id).expect("it").at + Vec3::Y * 0.05;
    look_at(p, at);
    go(p, Wish::default(), 1);
    assert_eq!(p.aim, Some(id), "{}", p.hint);
    go(p, press(), 1);
}

fn grows(p: &mut Play, id: u32, species: Species) {
    p.pots.iter_mut().find(|x| x.id == id).expect("it").plant = Some(Plant::new(species, 1.0, 7));
}

fn plant(p: &Play, id: u32) -> &Plant {
    p.pot(id).expect("a pot").plant.as_ref().expect("a plant")
}

/// Lets so many days go by, with everything watered.
fn days(p: &mut Play, n: f32) {
    const HOUR: f32 = 1.0 / 24.0;
    for _ in 0..(n * 24.0) as usize {
        p.time += HOUR;
        p.grow(HOUR);
        for pot in &mut p.pots {
            pot.wet = pot.wet.max(0.6);
            if let Some(x) = &mut pot.plant { x.sick = None }
        }
    }
}

#[test]
fn a_cutting_roots_in_water_and_moves_into_soil() {
    let (mut p, ids) = before(&[PotKind::Terracotta, PotKind::RootingJar, PotKind::Terracotta]);
    grows(&mut p, ids[0], Species::Pothos);
    holds(&mut p, Tool::Gear, 1);
    uses(&mut p, ids[0]);
    assert_eq!(p.stock.count(Item::Cutting(Species::Pothos)), 1, "{}", p.hint);
    assert!(plant(&p, ids[0]).age < 1.0);
    holds(&mut p, Tool::Cuttings, Species::ALL.iter().position(|s| *s == Species::Pothos).expect("one"));
    uses(&mut p, ids[1]);
    assert_eq!((p.stock.count(Item::Cutting(Species::Pothos)), plant(&p, ids[1]).young.map(|y| y.stage)), (0, Some(Stage::Cutting)));
    // Without roots it stays where it is.
    holds(&mut p, Tool::Gear, 0);
    uses(&mut p, ids[1]);
    assert!(p.carried.is_none());
    days(&mut p, 3.0);
    assert!(plant(&p, ids[1]).young.is_some_and(|y| y.ready()) && p.notices.list.iter().any(|n| n.kind == Kind::Rooted));
    uses(&mut p, ids[1]);
    assert!(p.has_dug(), "{}", p.hint);
    uses(&mut p, ids[2]);
    assert!(p.carried.is_none() && plant(&p, ids[2]).young.is_none() && p.pot(ids[1]).expect("the jar").plant.is_none());
    let was = plant(&p, ids[2]).age;
    days(&mut p, 1.0);
    assert!(plant(&p, ids[2]).age > was, "now it grows on");
}

#[test]
fn one_piece_in_a_culture_jar_becomes_several_plants() {
    let (mut p, ids) = before(&[PotKind::CultureJar, PotKind::Terracotta]);
    p.stock.add(Item::Cutting(Species::PinkPrincess), 1);
    holds(&mut p, Tool::Cuttings, Species::ALL.iter().position(|s| *s == Species::PinkPrincess).expect("one"));
    uses(&mut p, ids[0]);
    days(&mut p, 5.0);
    holds(&mut p, Tool::Gear, 0);
    for left in (0..PLANTLETS).rev() {
        uses(&mut p, ids[0]);
        assert!(p.has_dug());
        assert_eq!(p.pot(ids[0]).expect("the jar").plant.as_ref().and_then(|x| x.young).map_or(0, |y| y.left), left);
        // Thought better of: it goes back into the jar, and comes out again.
        go(&mut p, Wish { remove: true, ..Default::default() }, 1);
        assert_eq!(plant(&p, ids[0]).young.map(|y| y.left), Some(left + 1));
        uses(&mut p, ids[0]);
        uses(&mut p, ids[1]);
        assert_eq!(plant(&p, ids[1]).young.map(|y| y.stage), Some(Stage::Soft), "{}", p.hint);
        p.pots.iter_mut().find(|x| x.id == ids[1]).expect("it").plant = None;
    }
    assert!(p.pot(ids[0]).expect("the jar").plant.is_none());
}

#[test]
fn the_shovel_moves_a_plant_with_its_soil_to_an_empty_pot() {
    let (mut p, ids) = before(&[PotKind::Terracotta, PotKind::Terracotta, PotKind::Terracotta]);
    grows(&mut p, ids[0], Species::Basil);
    grows(&mut p, ids[2], Species::Mint);
    p.pots[1].soil = 0.0;
    holds(&mut p, Tool::Gear, 0);
    uses(&mut p, ids[0]);
    assert!(p.has_dug() && p.pot(ids[0]).is_some_and(|x| x.plant.is_none() && x.soil == 0.0));
    uses(&mut p, ids[2]);
    assert!(p.has_dug(), "where something grows there is no room");
    // Whoever stops now finds it where it was.
    let Home { house, light } = home();
    let back = Play::load(&p.save(), house, light).expect("a save");
    assert!(back.pots.iter().any(|x| x.at.distance(p.pots[0].at) < 0.01 && x.soil > 0.5 && x.plant.as_ref().is_some_and(|x| x.species == Species::Basil)), "{:?}", back.pots);
    uses(&mut p, ids[1]);
    assert!(p.carried.is_none() && plant(&p, ids[1]).species == Species::Basil && p.pot(ids[1]).expect("it").soil >= 0.6);
}

#[test]
fn an_overgrown_plant_is_trimmed_in_a_small_game() {
    let (mut p, ids) = before(&[PotKind::Terracotta]);
    grows(&mut p, ids[0], Species::Mint);
    days(&mut p, 14.0);
    assert!(plant(&p, ids[0]).untidy(), "{:?} light {}", plant(&p, ids[0]), p.pots[0].light);
    assert!(p.notices.list.iter().filter(|n| n.kind == Kind::Overgrown).count() == 1);
    let worth = Play::worth(p.pot(ids[0]).expect("it"));
    p.games = true;
    holds(&mut p, Tool::Gear, 1);
    uses(&mut p, ids[0]);
    assert!(p.chore.is_some());
    // Left alone, nothing has happened.
    go(&mut p, Wish { remove: true, ..Default::default() }, 1);
    assert!(p.chore.is_none() && plant(&p, ids[0]).untidy());
    go(&mut p, press(), 1);
    let feet = p.feet;
    for _ in 0..4000 {
        let Some(chore) = &p.chore else { break };
        let Work::Trim { at, good, .. } = &chore.work else { panic!() };
        let now = (at - good).abs() < 0.03 && chore.over.is_none();
        go(&mut p, Wish { walk: Vec2::ONE, ..if now { press() } else { Wish::default() } }, 1);
    }
    assert!(p.chore.is_none() && !plant(&p, ids[0]).untidy() && p.feet.xz() == feet.xz(), "whoever works stands still");
    assert_eq!(p.stock.count(Item::Cutting(Species::Mint)), 2);
    assert!(Play::worth(p.pot(ids[0]).expect("it")) > worth);
    assert!(p.acts.iter().any(|a| matches!(a, Act::Trim { clean: 5, .. })));
}

/// What somebody who is good at it does next.
fn plays_well(work: &Work) -> Wish {
    // (As the stick does: full speed until one is nearly there.)
    let to = |from: Vec2, to: Vec2| { let way = (to - from) * 14.0; Vec2::new(way.x, -way.y).clamp_length_max(1.0) };
    match work {
        Work::Treat { pests, aim, .. } => {
            let goal = pests.iter().find(|x| !x.hit).map_or(*aim, |x| x.at);
            if goal.distance(*aim) < 0.05 { press() } else { Wish { walk: to(*aim, goal), ..Default::default() } }
        }
        Work::Hunt(h) => {
            let seen: Vec<Vec2> = h.bugs.iter().filter(|b| b.fell.is_none() && h.open(b.at)).map(|b| h.seen(b.at).0).collect();
            match seen.iter().min_by(|a, b| a.distance(h.aim).total_cmp(&b.distance(h.aim))) {
                // None on this side: round the plant.
                None => Wish { walk: Vec2::X, ..Default::default() },
                Some(goal) if goal.distance(h.aim) < HUNT_PUFF * 0.4 => press(),
                Some(goal) => Wish { turn: ((*goal - h.aim) * 0.3).clamp_length_max(0.03), ..Default::default() },
            }
        }
        Work::Wipe(x) => {
            let goal = (0..x.needs.len()).filter(|i| x.needs[*i] > 0.0).map(crate::play::wipe::middle).min_by(|a, b| a.distance(x.aim).total_cmp(&b.distance(x.aim)));
            Wish { using: x.oil > 0.05 && x.left < 17.9, walk: goal.map_or(Vec2::ZERO, |g| to(x.aim, g)), ..Default::default() }
        }
        Work::Swat(x) => {
            let goal = x.gnats.iter().filter(|g| g.sticks.is_none()).map(|g| g.at).min_by(|a, b| a.distance(x.aim).total_cmp(&b.distance(x.aim)));
            Wish { walk: goal.map_or(Vec2::ZERO, |g| to(x.aim, g) * 0.5), ..Default::default() }
        }
        Work::Fly(x) => {
            let goal = x.flowers.iter().find(|f| !f.taken && f.at.x - x.far > x.at.x).map_or(x.aim, |f| Vec2::new(0.4, f.at.y));
            Wish { walk: to(x.aim, goal), ..Default::default() }
        }
        Work::Trim { .. } | Work::Cook { .. } => Wish::default(),
    }
}

/// Each remedy has its game. Who does it well is rid of more at once, and the eye is where it was when it is over.
#[test]
fn a_remedy_that_is_aimed_well_works_sooner() {
    for (cure, ail) in [(Cure::Soap, Ail::Aphids), (Cure::Neem, Ail::Mites), (Cure::Traps, Ail::Gnats), (Cure::Copper, Ail::Mildew)] {
        let much = |well: bool| {
            let (mut p, ids) = before(&[PotKind::Terracotta]);
            grows(&mut p, ids[0], Species::Basil);
            p.pots[0].plant.as_mut().expect("it").sick = Some(Sick { ail, much: 0.9 });
            p.games = true;
            p.stock.add(Item::Cure(cure), 1);
            let had = p.stock.count(Item::Cure(cure));
            holds(&mut p, Tool::Care, Cure::ALL.iter().position(|c| *c == cure).expect("it"));
            uses(&mut p, ids[0]);
            assert!(p.chore.is_some() && p.stock.count(Item::Cure(cure)) == had, "used up when it is over");
            let (looked, mut done) = (p.near.unwrap_or((p.lens, p.yaw, p.pitch)), (0, 0));
            for _ in 0..3000 {
                let Some(chore) = &p.chore else { break };
                done = chore.score();
                let w = if well { plays_well(&chore.work) } else { Wish::default() };
                go(&mut p, w, 1);
            }
            go(&mut p, Wish::default(), 1);
            assert!(p.chore.is_none() && p.stock.count(Item::Cure(cure)) == had - 1, "{cure:?}");
            assert_eq!((p.lens, p.yaw, p.pitch), looked, "{cure:?}");
            (plant(&p, ids[0]).sick.map_or(0.0, |s| s.much), done)
        };
        let (well, badly) = (much(true), much(false));
        assert!(well.0 < badly.0 * 0.6, "{cure:?}: {well:?} {badly:?}");
        assert!(badly.1.0 * 2 <= badly.1.1, "{cure:?}: it does not do itself: {badly:?}");
    }
}

#[test]
fn young_plants_are_kept_in_a_save() {
    let Home { house, light } = home();
    let (mut p, ids) = before(&[PotKind::CultureJar, PotKind::Terracotta]);
    p.stock.add(Item::Cutting(Species::Monstera), 3);
    assert!(p.stick(ids[0], Species::Monstera, 9));
    let young = Young { stage: Stage::Culture, far: 0.5, left: 2 };
    p.pots[0].plant.as_mut().expect("it").young = Some(young);
    grows(&mut p, ids[1], Species::Mint);
    p.pots[1].plant.as_mut().expect("it").over = 0.75;
    let back = Play::load(&p.save(), house, light).expect("a save");
    assert_eq!(back.stock.count(Item::Cutting(Species::Monstera)), 2);
    let of = |s: Species| back.pots.iter().find_map(|x| x.plant.as_ref().filter(|x| x.species == s)).expect("kept");
    assert_eq!((of(Species::Monstera).young, of(Species::Mint).over), (Some(young), 0.75));
}

#[test]
fn what_grows_in_a_greenhouse_has_it_moist() {
    let Home { house, light } = home();
    let (mut p, ids) = before(&[PotKind::Terracotta]);
    assert!(!p.is_moist(&p.pots[0]));
    p.stock.add(Item::Shelf(ShelfKind::Propagator), 1);
    let at = p.home_for(PotKind::Terracotta, p.pots[0].at, house);
    p.shelves.push(Shelf { id: 999, kind: ShelfKind::Propagator, at: at.with_y(0.0), turn: 0, tank: 0.0 });
    let tray = at.with_y(0.62);
    p.pots[0].at = tray;
    assert!(p.is_moist(&p.pots[0]), "{tray}");
    let _ = (ids, light);
}

/// Nobody gets a tool twice, nobody runs out of them, and the shop does not sell them.
#[test]
fn tools_are_always_there_and_not_for_sale() {
    let mut p = before(&[]).0;
    p.stock = crate::stock::Stock::EMPTY;
    p.stock.money = 100;
    assert!(Gear::ALL.iter().all(|g| p.stock.count(Item::Gear(*g)) == 1 && p.stock.take(Item::Gear(*g)) && p.stock.count(Item::Gear(*g)) == 1));
    assert!(p.order(vec![(Item::Gear(Gear::Shovel), 1), (Item::Cutting(Species::Monstera), 5)]).is_err() && p.stock.money == 100);
}

/// Somebody in the yard of the garden house, before a tomato that grows in the ground.
fn in_the_yard(age: f32) -> (Play, u32) {
    let (mut p, _) = before(&[]);
    let at = Vec3::new(3.0, crate::house::LOW, 14.3);
    let mut pot = p.fresh(PotKind::Ground, at);
    (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.8, 1.0, Some(Plant::new(Species::Tomato, age, 7)));
    let id = pot.id;
    p.pots.push(pot);
    (p, id)
}

#[test]
fn weeds_come_up_in_beds_and_are_raked_out() {
    let (mut p, id) = in_the_yard(1.0);
    days(&mut p, 6.0);
    assert!(plant(&p, id).weedy() && p.notices.list.iter().filter(|n| n.kind == Kind::Weeds).count() == 1);
    // What grows in a pot in the house has none.
    let (mut q, ids) = before(&[PotKind::Terracotta]);
    grows(&mut q, ids[0], Species::Basil);
    days(&mut q, 6.0);
    assert!(plant(&q, ids[0]).weeds == 0.0);
    // One looks at the plant, holds the button, and after a few strokes there are none.
    let at = p.pot(id).expect("it").at;
    p.feet = at + Vec3::new(0.0, 0.0, 1.0);
    (p.yaw, p.pitch) = (0.0, -1.0);
    p.take(Pick { tool: Tool::Gear, kind: Gear::ALL.iter().position(|g| *g == Gear::Rake) });
    let (mut acts, mut strokes) = (Vec::new(), 0);
    for _ in 0..200 {
        go(&mut p, Wish { using: true, ..Default::default() }, 1);
        strokes += p.acts.iter().filter(|a| matches!(a, Act::Weed { .. })).count();
        acts.append(&mut p.acts);
    }
    assert!(plant(&p, id).weeds < 0.01 && (3..=5).contains(&strokes), "{strokes} strokes");
    assert!(matches!(acts.last(), Some(Act::Weed { out: 6, .. })), "{acts:?}");
    assert_eq!(p.deed, Deed::Rake);
}

#[test]
fn flowers_that_are_pollinated_bear_more() {
    let (mut p, id) = in_the_yard(0.8);
    let plain = p.pot(id).expect("it").picks();
    p.games = true;
    assert!(p.begin_pollen(id));
    for _ in 0..6000 {
        let Some(Chore { work, .. }) = &p.chore else { break };
        let w = plays_well(work);
        go(&mut p, w, 1);
    }
    assert!(p.chore.is_none() && plant(&p, id).pollen == 3, "{:?}", plant(&p, id).pollen);
    assert_eq!(p.pot(id).expect("it").picks(), plain + 2);
    assert!(!p.begin_pollen(id), "once is enough, until it was picked");
    p.pots[0].plant.as_mut().expect("it").picked(0.3);
    assert_eq!(plant(&p, id).pollen, 0);
}

/// Somebody who keeps the heat where it should be gets more for the same food than who lets it burn.
#[test]
fn a_good_cook_earns_more() {
    use crate::house::fittings::Fitting;
    let cooked = |well: bool| {
        let (mut p, _) = before(&[]);
        p.games = true;
        p.on = vec![Fitting::Stove];
        *p.stock.goods_of(Species::Tomato) = 5;
        *p.stock.goods_of(Species::Rose) = 5;
        let had = p.stock.money;
        assert!(p.can_cook(Some(Thing::Fitting(Fitting::Stove))) && !p.can_cook(Some(Thing::Fitting(Fitting::WoodStove))));
        p.begin_cooking(Fitting::Stove);
        for _ in 0..1200 {
            let Some(Chore { work: Work::Cook { heat, rises, good, .. }, .. }) = &p.chore else { break };
            let using = !well || heat + rises * 0.25 < *good;
            go(&mut p, Wish { using, ..Default::default() }, 1);
        }
        assert!(p.chore.is_none());
        assert_eq!((*p.stock.goods_of(Species::Tomato), *p.stock.goods_of(Species::Rose)), (3, 5), "nobody eats roses");
        p.stock.money - had
    };
    let (well, badly) = (cooked(true), cooked(false));
    let raw = 2 * Species::Tomato.def().harvest_sells;
    assert!(well > badly && badly >= raw, "{well} {badly} {raw}");
}

#[test]
fn a_stove_that_is_turned_off_cooks_nothing() {
    use crate::house::fittings::Fitting;
    let (mut p, _) = before(&[]);
    p.games = true;
    p.on = vec![Fitting::Stove];
    *p.stock.goods_of(Species::Tomato) = 1;
    p.begin_cooking(Fitting::Stove);
    p.on.clear();
    go(&mut p, Wish::default(), 1);
    assert!(p.chore.is_none() && *p.stock.goods_of(Species::Tomato) == 1);
}

#[test]
fn weeds_and_pollen_are_kept_in_a_save() {
    let Home { house, light } = home();
    let (mut p, id) = in_the_yard(0.9);
    let x = p.pots[0].plant.as_mut().expect("it");
    (x.weeds, x.pollen) = (0.5, 2);
    let back = Play::load(&p.save(), house, light).expect("a save");
    let x = back.pots[0].plant.as_ref().expect("kept");
    assert_eq!((x.weeds, x.pollen, x.species), (0.5, 2, plant(&p, id).species));
}

/// A small pot is hardly felt, a large one is, and more so once it is full and wet. Free hands are as fast as ever.
#[test]
fn heavy_pots_are_carried_slowly() {
    let slows = |kind, soil, wet| {
        let (mut p, _) = before(&[kind]);
        (p.pots[0].soil, p.pots[0].wet) = (soil, wet);
        p.pots[0].slows()
    };
    let all = [slows(PotKind::Terracotta, 0.0, 0.0), slows(PotKind::Terracotta, 1.0, 0.5), slows(PotKind::LargeTerracotta, 1.0, 0.5), slows(PotKind::Barrel, 1.0, 0.5), slows(PotKind::Barrel, 1.0, 1.0)];
    assert!(all[0] > 0.95 && all[4] >= 0.3 && all.is_sorted_by(|a, b| a > b), "{all:?}");
    let goes = |carries: bool| {
        let (mut p, ids) = before(&[PotKind::Barrel]);
        (p.pots[0].soil, p.pots[0].wet) = (1.0, 1.0);
        if carries {
            holds(&mut p, Tool::Hands, 0);
            uses(&mut p, ids[0]);
            assert!(p.carried.is_some());
        }
        p.yaw = 0.0;
        go(&mut p, Wish { walk: Vec2::NEG_Y, ..Default::default() }, 30);
        p.going.length()
    };
    assert!(goes(true) < goes(false) * 0.6);
}
