//! Playing by the rules, without a picture.

use super::*;
use crate::{ails::{Ail, Free}, house::LOW, testing::{home, look_at, look_from}};

fn world() -> (&'static House, &'static Light) {
    (&home().house, &home().light)
}

fn go(p: &mut Play, w: Wish, frames: usize) {
    let (h, l) = world();
    for i in 0..frames {
        p.step(&Wish { used: w.used && i == 0, ..w }, h, l, 1.0 / 60.0);
    }
}

fn with(tool: Tool) -> Wish {
    Wish { pick: Some(Pick { tool, kind: None }), ..Default::default() }
}
const HOLD: Wish = Wish { using: true, used: true, turn: Vec2::ZERO, walk: Vec2::ZERO, hurry: false, crouch: false, jump: false, pick: None, to_box: None, keep: None, kind_by: 0, snap: false, rotate: false, harvest: false, remove: false, undo: false, lamp: false, faster: false };

#[test]
fn from_an_empty_table_to_ripe_tomatoes() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    let spot = Vec3::new(8.7, 0.86, 3.2);
    p.feet = Vec3::new(8.8, 0.0, 2.1);
    look_at(&mut p, spot);
    go(&mut p, with(Tool::Pots), 1);
    assert!(p.ghost.is_some_and(|g| g.fits), "{}", p.hint);
    go(&mut p, HOLD, 1);
    let id = p.pots.last().expect("a pot").id;
    assert_eq!(p.pots.len(), 4);
    // Soil first, then a seed: not the other way round.
    go(&mut p, Wish { pick: Some(Pick { tool: Tool::Seeds, kind: Some(1) }), ..Default::default() }, 1);
    look_at(&mut p, spot + Vec3::Y * 0.1);
    go(&mut p, HOLD, 1);
    assert!(p.pot(id).expect("it").plant.is_none() && p.aim == Some(id), "{}", p.hint);
    go(&mut p, with(Tool::Soil), 1);
    go(&mut p, HOLD, 120);
    assert_eq!(p.pot(id).expect("it").soil, 1.0);
    go(&mut p, with(Tool::Seeds), 1);
    p.seed_kind = 1;
    go(&mut p, HOLD, 1);
    assert_eq!(p.pot(id).expect("it").plant.as_ref().expect("sown").species, Species::Tomato);
    go(&mut p, with(Tool::Water), 1);
    go(&mut p, HOLD, 90);
    assert!(p.pot(id).expect("it").wet > 0.5 && p.can < 1.0);
    for hour in 0..24 * 13 {
        p.time += 1.0 / 24.0;
        p.grow(1.0 / 24.0);
        let pot = p.pots.iter_mut().find(|x| x.id == id).expect("it");
        if hour % 12 == 0 && pot.wet < 0.4 { pot.wet = 0.9 }
        // (Whether it catches something is up to chance, and has tests of its own.)
        if let Some(plant) = &mut pot.plant { plant.sick = None }
    }
    let plant = p.pot(id).expect("it").plant.clone().expect("alive");
    assert!(plant.age >= 1.0 && plant.health > 0.9 && !plant.dead, "{plant:?} in light {}", p.pot(id).expect("it").light);
    go(&mut p, Wish { harvest: true, ..Default::default() }, 1);
    assert_eq!((p.harvests, p.pot(id).expect("it").plant.as_ref().map(|x| x.age < 0.8)), (1, Some(true)));
}

#[test]
fn a_forgotten_plant_wilts_and_dies_and_a_dark_one_is_drawn_out() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    for (at, wet) in [(Vec3::new(10.0, 0.75, 6.6), 0.3), (Vec3::new(3.0, 0.0, 3.6), 0.9)] {
        let mut pot = p.fresh(PotKind::White, at);
        (pot.soil, pot.wet, pot.plant) = (1.0, wet, Some(Plant::new(Species::Basil, 0.2, 1)));
        p.stand(pot, h, l);
    }
    for _ in 0..24 * 3 { p.grow(1.0 / 24.0); p.pots[4].wet = 0.7 }
    assert!(p.pots[3].wilt() > 0.6);
    for _ in 0..24 * 4 { p.time += 1.0 / 24.0; p.grow(1.0 / 24.0); p.pots[4].wet = 0.7 }
    assert!(p.pots[3].plant.as_ref().is_some_and(|x| x.dead), "{:?}", p.pots[3]);
    let dark = p.pots[4].plant.as_ref().expect("alive");
    assert!(!dark.dead && dark.leggy > 0.1 && dark.age < 0.9, "{dark:?} {}", p.pots[4].light);
}

/// Too dark and too bright both cost health, the more the further off it is, and that is said before it dies.
#[test]
fn the_wrong_light_makes_a_plant_ill() {
    let (h, l) = world();
    let fern = |x: f32, z: f32, y: f32, species| {
        let mut p = Play::bare();
        let pot = Pot { soil: 1.0, wet: 0.6, plant: Some(Plant::new(species, 0.5, 1)), ..p.fresh(PotKind::White, Vec3::new(x, y, z)) };
        p.stand(pot, h, l);
        p
    };
    let passes = |p: &mut Play, days: u32| {
        for _ in 0..24 * days {
            p.time += 1.0 / 24.0;
            p.grow(1.0 / 24.0);
            p.pots[0].wet = 0.6;
            // (Whether it catches something has tests of its own.)
            if let Some(x) = &mut p.pots[0].plant { x.sick = None }
        }
        p.pots[0].plant.clone().expect("it")
    };
    let told = |p: &Play, kind: Kind| p.notices.list.iter().filter(|n| n.kind == kind).map(|n| n.text.clone()).collect::<Vec<_>>();
    // A fern in the open sun: told of once, weaker each day, and dead in the end.
    let mut sun = fern(3.6, 17.4, LOW, Species::Fern);
    assert!(matches!(sun.pots[0].plant.as_ref().and_then(|x| x.amiss(sun.light_on(&sun.pots[0]))), Some(Amiss::TooBright(_))));
    let (one, two) = (passes(&mut sun, 1).health, passes(&mut sun, 1).health);
    assert!(one < 0.95 && two < one - 0.05 && two > 0.3, "{one} {two}");
    assert!(told(&sun, Kind::Light).len() == 1 && told(&sun, Kind::Light)[0].contains("TOO MUCH SUN"));
    assert!(passes(&mut sun, 12).dead && told(&sun, Kind::Dead)[0].ends_with("OF TOO MUCH SUN"));
    // Sun lovers are well there.
    assert_eq!(passes(&mut fern(3.6, 17.4, LOW, Species::Tomato), 3).health, 1.0);
    // A tomato in a dark corner; and where it has light again, it gets well.
    let mut dark = fern(3.0, 3.6, 0.0, Species::Tomato);
    let weak = passes(&mut dark, 2).health;
    assert!(weak < 0.9 && told(&dark, Kind::Light)[0].contains("TOO LITTLE LIGHT"), "{weak}");
    let pot = Pot { at: Vec3::new(3.6, LOW, 17.4), ..dark.pots.remove(0) };
    dark.stand(pot, h, l);
    assert!(passes(&mut dark, 2).health > weak);
    // Nothing of the kind when everything just grows.
    let mut easy = fern(3.6, 17.4, LOW, Species::Fern).in_mode(Mode::Creative);
    assert!(passes(&mut easy, 3).health == 1.0 && told(&easy, Kind::Light).is_empty());
}

#[test]
fn pots_are_carried_with_all_that_is_in_them() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.feet = Vec3::new(1.2, 0.0, 4.86);
    look_at(&mut p, Vec3::new(0.42, 0.25, 4.62));
    go(&mut p, with(Tool::Hands), 1);
    go(&mut p, HOLD, 1);
    assert!(p.carried.is_some() && p.pots.len() == 2, "{}", p.hint);
    // Saved in the hand, it goes back to where it was.
    let back = Play::load(&p.save(), h, l).expect("a save");
    assert!(back.pots.iter().any(|x| x.at == Vec3::new(0.42, 0.0, 4.62) && x.plant.is_some()));
    look_at(&mut p, Vec3::new(2.9, 0.0, 4.86));
    go(&mut p, Wish::default(), 1);
    go(&mut p, HOLD, 1);
    assert!(p.carried.is_none() && p.pots.len() == 3 && p.pots[2].plant.is_some(), "{}", p.hint);
}

#[test]
fn pots_from_before_the_furniture_moved_find_a_place() {
    let (h, l) = world();
    // In the middle of the sofa, where a table is no more, and in a doorway.
    let old = "version=1\npot=0,2,0,5.6,1,0.5\npot=2,3.3,0.4,7,1,0.5\npot=4,4,0,4,1,0.5";
    let p = Play::load(old, h, l).expect("a save");
    assert_eq!(p.pots.len(), 3);
    for (i, pot) in p.pots.iter().enumerate() {
        let rest = Play { pots: p.pots.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| x.clone()).collect(), ..Play::garden_house(h, l) };
        assert!(rest.fits(pot.kind, pot.at, h).is_ok_and(|to| to.distance(pot.at) < 0.05), "{pot:?}");
    }
    assert!(p.fits(PotKind::Stone, Vec3::new(4.0, 0.0, 4.3), h).is_err_and(|why| why.contains("DOORWAY")));
}

#[test]
fn a_save_comes_back_as_it_was() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.lamps.push(Room::Kitchen);
    p.time = 5.25;
    let q = Play::load(&p.save(), h, l).expect("a save");
    assert_eq!((q.time, &q.lamps, q.pots.len()), (5.25, &p.lamps, p.pots.len()));
    assert!(q.pots.iter().zip(&p.pots).all(|(a, b)| (a.kind, a.at, a.soil, &a.plant.as_ref().map(|x| (x.species, x.age, x.seed))) == (b.kind, b.at, b.soil, &b.plant.as_ref().map(|x| (x.species, x.age, x.seed)))));
    assert!(Play::load("nonsense", h, l).is_none());
    assert!(Play::load("version=1\npot=99,NaN\npot=1,2\nlamp=77", h, l).is_some_and(|p| p.pots.is_empty()));
}

#[test]
fn nobody_walks_through_walls() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    let mut turn = crate::shape::Dice::new(8);
    for i in 0..60 * 90 {
        let w = Wish { walk: Vec2::Y, hurry: true, turn: if i % 40 == 0 { Vec2::new(turn.roll() * 3.0 - 1.5, 0.0) } else { Vec2::ZERO }, ..Default::default() };
        p.step(&w, h, l, 1.0 / 60.0);
        let inside = h.solids.iter().any(|s| s.hi.y > 0.2 && s.lo.y < 1.7 && p.feet.x > s.lo.x && p.feet.x < s.hi.x && p.feet.z > s.lo.z && p.feet.z < s.hi.z);
        assert!(!inside, "{:?}", p.feet);
    }
}

#[test]
fn pots_go_only_where_they_can_stand() {
    let (h, l) = world();
    let p = Play::garden_house(h, l);
    assert!(p.fits(PotKind::White, Vec3::new(10.0, 0.75, 6.7), h).is_ok());
    assert!(p.fits(PotKind::White, Vec3::new(10.0, 1.4, 6.7), h).is_err(), "in the air");
    assert!(p.fits(PotKind::Terracotta, Vec3::new(9.0, 0.86, 3.2), h).is_err(), "where one stands");
    // Too near a wall it moves off it.
    let at = p.fits(PotKind::White, Vec3::new(0.2, 0.6, 7.0), h).expect("the cabinet");
    assert!(at.x > 0.2);
    // Every window sill holds a small pot.
    for at in [Vec3::new(0.24, 0.905, 2.0), Vec3::new(2.5, 0.905, 0.24), Vec3::new(10.0, 0.755, 0.24), Vec3::new(12.78, 0.755, 2.0), Vec3::new(1.6, 0.755, 9.78)] {
        assert!(p.fits(PotKind::Terracotta, at, h).is_ok(), "{at:?}");
    }
}

#[test]
fn steps_sound_like_the_floor() {
    let house = House::new();
    for (x, z, floor) in [(2.0, 7.0, Floor::Rug), (5.5, 5.0, Floor::Boards), (6.5, 3.0, Floor::Tiles), (10.0, 2.5, Floor::Tiles), (6.0, 12.0, Floor::Boards)] {
        assert_eq!(Floor::at(Vec3::new(x, 0.0, z), &house), floor, "{x} {z}");
    }
}

#[test]
fn what_snaps_stands_in_rows() {
    let (h, l) = world();
    let whole = |x: f32| ((x / GRID).round() * GRID - x).abs() < 0.002;
    let mut p = Play::garden_house(h, l);
    p.pots.clear();
    p.stock = crate::stock::Stock::plenty();
    p.feet = Vec3::new(9.2, 0.0, 2.1);
    for i in 0..3 {
        look_at(&mut p, Vec3::new(8.63 + i as f32 * 0.271, 0.86, 3.2 + i as f32 * 0.009));
        go(&mut p, with(Tool::Pots), 1);
        go(&mut p, Wish { snap: true, ..HOLD }, 1);
    }
    assert_eq!(p.pots.len(), 3, "{}", p.hint);
    let [a, b, c] = [0, 1, 2].map(|i| p.pots[i].at);
    assert!(a.z == b.z && b.z == c.z && whole(b.x - a.x) && whole(c.x - b.x), "{a} {b} {c}");
    // A pot in the hand turns by eighths, from wherever it was.
    look_at(&mut p, a + Vec3::Y * 0.1);
    go(&mut p, with(Tool::Hands), 1);
    go(&mut p, HOLD, 1);
    p.carried.as_mut().expect("a pot").pot.turn = 0.2;
    go(&mut p, Wish { snap: true, kind_by: 1, ..Default::default() }, 1);
    assert!((p.carried.as_ref().expect("a pot").pot.turn - std::f32::consts::FRAC_PI_4).abs() < 1e-4);
    // And two shelves on one wall hang level.
    let mut p = Play::garden_house(h, l);
    p.stock = crate::stock::Stock::plenty();
    p.feet = Vec3::new(2.4, 0.0, 6.0);
    for at in [Vec3::new(2.23, 1.52, 4.2), Vec3::new(3.07, 1.47, 4.2)] {
        look_at(&mut p, at);
        go(&mut p, Wish { pick: Some(Pick { tool: Tool::Shelves, kind: Some(0) }), ..Default::default() }, 1);
        go(&mut p, Wish { snap: true, ..HOLD }, 1);
    }
    let put: Vec<Vec3> = p.shelves.iter().filter(|s| s.kind == ShelfKind::SmallWall).map(|s| s.at).collect();
    assert!(put.len() == 2 && put[0].y == put[1].y && whole(put[1].x - put[0].x), "{put:?} {}", p.hint);
}

/// Out of the deck's gate, down the step, and something sown, watered, picked and cleared in a bed.
#[test]
fn a_bed_in_the_yard_is_a_garden() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.pots.clear();
    (p.feet, p.yaw, p.pitch) = (Vec3::new(6.5, 0.0, 12.6), std::f32::consts::PI, -0.4);
    go(&mut p, Wish { walk: Vec2::Y, ..Default::default() }, 110);
    assert!(p.feet.z > 15.0 && p.feet.y < -0.1, "down in the yard: {}", p.feet);
    let bed = Vec3::new(4.5, crate::house::LOW + 0.21, 14.4);
    p.feet = Vec3::new(4.5, crate::house::LOW, 15.9);
    look_at(&mut p, bed);
    go(&mut p, Wish { pick: Some(Pick { tool: Tool::Seeds, kind: Some(0) }), ..Default::default() }, 1);
    assert!(p.ghost.is_some_and(|g| g.fits && g.kind == PotKind::Ground), "{}", p.hint);
    let seeds = p.stock.count(Item::Seeds(Species::Basil));
    go(&mut p, HOLD, 1);
    assert_eq!((p.pots.len(), p.stock.count(Item::Seeds(Species::Basil))), (1, seeds - 1));
    let id = p.pots[0].id;
    // Not another on top of it, and it cannot be carried off.
    go(&mut p, HOLD, 1);
    assert_eq!(p.pots.len(), 1);
    go(&mut p, with(Tool::Hands), 1);
    go(&mut p, HOLD, 1);
    assert!(p.carried.is_none() && p.aim == Some(id), "{}", p.hint);
    go(&mut p, with(Tool::Water), 1);
    go(&mut p, HOLD, 90);
    assert!(p.pots[0].wet > 0.5);
    // It is there again after a save, and grows out there.
    let mut p = Play::load(&p.save(), h, l).expect("a house");
    assert_eq!((p.pots.len(), p.pots[0].kind), (1, PotKind::Ground));
    assert!(p.pots[0].at.distance(bed) < 0.2 && p.feet.y < -0.1);
    assert!(p.pots[0].light > 0.7, "light {}", p.pots[0].light);
    for _ in 0..24 * 12 {
        p.time += 1.0 / 24.0;
        p.pots[0].wet = 0.8;
        p.grow(1.0 / 24.0);
    }
    look_at(&mut p, bed);
    go(&mut p, Wish { harvest: true, ..Default::default() }, 1);
    assert_eq!(p.harvests, 1, "{}", p.hint);
    // Cleared away and brought back, and no pot comes of it.
    let pots = p.stock.pots;
    go(&mut p, Wish { remove: true, ..Default::default() }, 1);
    assert!(p.pots.is_empty() && p.stock.pots == pots);
    go(&mut p, Wish { undo: true, ..Default::default() }, 1);
    assert!(p.pots.len() == 1 && p.pots[0].plant.is_some() && p.stock.pots == pots);
}

#[test]
fn pots_stand_on_the_lawn_but_seeds_do_not() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.feet = Vec3::new(12.0, crate::house::LOW, 18.5);
    let lawn = Vec3::new(12.0, crate::house::LOW, 17.0);
    look_at(&mut p, lawn);
    go(&mut p, with(Tool::Seeds), 1);
    assert!(p.ghost.is_none());
    go(&mut p, with(Tool::Pots), 1);
    go(&mut p, HOLD, 1);
    assert!(p.pots.last().is_some_and(|x| x.at.distance(lawn) < 0.05), "{}", p.hint);
    // Nobody leaves by walking.
    for yaw in [0.0, 1.0, 2.0, 3.0].map(|quarter| quarter * std::f32::consts::FRAC_PI_2) {
        p.yaw = yaw;
        go(&mut p, Wish { walk: Vec2::Y, hurry: true, ..Default::default() }, 1200);
        let [w, n, e, s] = Site::House.fence();
        assert!(p.feet.x > w && p.feet.x < e && p.feet.z > n && p.feet.z < s, "{}", p.feet);
    }
}

#[test]
fn the_wheel_goes_along_the_boxes() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    go(&mut p, Wish { kind_by: -1, ..Default::default() }, 1);
    assert_eq!((p.bar.at, p.tool), (BOXES - 1, Tool::Hands), "round from the first to the last, which is empty");
    go(&mut p, Wish { to_box: Some(4), ..Default::default() }, 1);
    assert_eq!((p.tool, Species::ALL[p.seed_kind]), (Tool::Seeds, Species::Tomato));
    // Its key again puts it away, and once more takes it out; the box keeps it. Another key just goes there.
    for tool in [Tool::Hands, Tool::Seeds, Tool::Hands] {
        go(&mut p, Wish { to_box: Some(4), ..Default::default() }, 1);
        assert_eq!((p.tool, p.bar.at, p.bar.boxes[4]), (tool, 4, Some(crate::stock::Item::Seeds(Species::Tomato))));
    }
    go(&mut p, Wish { to_box: Some(3), ..Default::default() }, 1);
    assert_eq!(p.tool, Tool::Water);
    go(&mut p, Wish { keep: Some((9, Pick { tool: Tool::Seeds, kind: Some(3) })), ..Default::default() }, 1);
    let back = Play::load(&p.save(), h, l).expect("a house");
    assert_eq!((back.bar.clone(), back.seed_kind, back.tool), (p.bar.clone(), 3, Tool::Seeds));
}

#[test]
fn how_fast_time_goes_is_told_in_chevrons() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    for sign in [">>", ">>>", ">"] {
        go(&mut p, Wish { faster: true, ..Default::default() }, 1);
        assert_eq!(p.news.0, sign);
    }
}

/// Soils do not mix with each other, perlite goes into any of them, and it all makes a difference.
#[test]
fn soils_differ() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.stock = Stock::plenty();
    let empty = p.pots.iter().position(|x| x.soil == 0.0).expect("an empty one");
    let at = p.pots[empty].at;
    p.feet = at.with_y(0.0) - Vec3::Z * 1.2;
    look_at(&mut p, at + Vec3::Y * 0.05);
    let pour = |p: &mut Play, earth: Earth, frames: usize| {
        go(p, Wish { pick: Some(Pick { tool: Tool::Soil, kind: Earth::ALL.iter().position(|e| *e == earth) }), ..Default::default() }, 1);
        go(p, HOLD, frames);
    };
    pour(&mut p, Earth::Perlite, 20);
    assert_eq!(p.pots[empty].mix.perlite, 0.0, "{}", p.hint);
    pour(&mut p, Earth::Cactus, 20);
    // A second soil goes on top, and not for one that was there already until the button is pressed again.
    pour(&mut p, Earth::Compost, 5);
    let (share, soil) = (p.pots[empty].mix.share(Earth::Compost), p.pots[empty].soil);
    assert!(share > 0.1 && share < 0.5 && soil > 0.1 && soil < 0.9, "{share} {soil} {}", p.hint);
    pour(&mut p, Earth::Cactus, 1);
    go(&mut p, Wish { using: true, ..Default::default() }, 120);
    let share = p.pots[empty].mix.share(Earth::Compost);
    assert!(p.pots[empty].soil == 1.0 && share > 0.02 && p.hint.contains("MIX IN"), "{share} {}", p.hint);
    // Then the rest of it is mixed out, little by little.
    go(&mut p, HOLD, 3);
    assert!(p.pots[empty].mix.share(Earth::Compost) < share);
    pour(&mut p, Earth::Cactus, 120);
    assert!(p.hint.contains("FULL OF CACTUS MIX"), "{}", p.hint);
    pour(&mut p, Earth::Perlite, 120);
    let pot = p.pots[empty].clone();
    assert!(pot.soil == 1.0 && pot.mix.share(Earth::Cactus) > 0.97 && pot.mix.perlite == MOST_PERLITE, "{:?}", pot.mix);
    let back = Play::load(&p.save(), h, l).expect("a house");
    assert!(Earth::ALL.iter().all(|e| (back.pots[empty].mix.share(*e) - pot.mix.share(*e)).abs() < 1e-5) && back.stock == p.stock);
    // Side by side: how damp each is after two days, and how far what grows in it has come.
    let mut after = |mix: Mix| {
        p.pots.truncate(1);
        let pot = &mut p.pots[0];
        (pot.soil, pot.wet, pot.mix, pot.light) = (1.0, 0.9, mix, 0.9);
        pot.plant = Some(Plant::new(Species::Basil, 0.1, 1));
        for _ in 0..48 {
            p.time += 1.0 / 24.0;
            p.grow(1.0 / 24.0);
        }
        (p.pots[0].wet, p.pots[0].plant.as_ref().expect("it").age)
    };
    let of = Mix::of;
    let [plain, cactus, compost, coir, airy] = [of(Earth::Potting, 0.0), of(Earth::Cactus, 0.0), of(Earth::Compost, 0.0), of(Earth::Coir, 0.0), of(Earth::Potting, 0.4)].map(&mut after);
    assert!(cactus.0 < plain.0 && coir.0 > plain.0 && airy.0 < plain.0, "{plain:?} {cactus:?} {coir:?} {airy:?}");
    assert!(compost.1 > plain.1 * 1.05 && airy.1 > plain.1);
}

#[test]
fn every_can_keeps_its_own_water() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    let can = |k: usize| Wish { pick: Some(Pick { tool: Tool::Water, kind: Some(k) }), ..Default::default() };
    p.stock.cans = [1; CanKind::ALL.len()];
    go(&mut p, can(0), 1);
    p.can = 0.5;
    go(&mut p, can(3), 1);
    p.can = 0.8;
    go(&mut p, can(0), 1);
    assert_eq!((p.can, p.full(CanKind::Garden)), (0.5, 0.8));
    let mut p = Play::load(&p.save(), h, l).expect("a house");
    assert_eq!((p.can, p.full(CanKind::Garden)), (0.5, 0.8));
    // The wide rose waters what stands beside as well; and what is not there pours nothing.
    p.pots.clear();
    for x in [4.0, 4.3, 5.5] {
        let mut pot = p.fresh(PotKind::White, Vec3::new(x, 0.0, 11.5));
        pot.soil = 1.0;
        p.stand(pot, h, l);
    }
    p.feet = Vec3::new(4.0, 0.0, 12.7);
    look_at(&mut p, Vec3::new(4.0, 0.1, 11.5));
    go(&mut p, can(3), 1);
    go(&mut p, HOLD, 30);
    assert!(p.pots[0].wet > 0.2 && p.pots[1].wet > 0.2 && p.pots[2].wet == 0.0, "{} {}", p.hint, p.pots[1].wet);
    p.stock.cans[3] = 0;
    let before = p.pots[0].wet;
    go(&mut p, HOLD, 30);
    assert!(p.pots[0].wet <= before);
}

/// Somebody before a pot of tomatoes, with one kind of fertilizer in the hand and two packages of each.
fn feeder(food: Food) -> Play {
    let (h, l) = world();
    let mut p = Play::bare();
    let at = Vec3::new(8.7, 0.86, 3.2);
    let mut pot = p.fresh(PotKind::White, at);
    (pot.soil, pot.wet, pot.plant) = (1.0, 0.8, Some(Plant::new(Species::Tomato, 0.2, 1)));
    p.stand(pot, h, l);
    p.feet = Vec3::new(8.8, 0.0, 2.1);
    look_at(&mut p, at + Vec3::Y * 0.1);
    Food::ALL.into_iter().for_each(|f| p.stock.add(Item::Food(f), 2));
    p.take(Pick { tool: Tool::Food, kind: Food::ALL.iter().position(|f| *f == food) });
    p
}

#[test]
fn fertilizer_does_what_it_says_and_wears_off() {
    let after = |food: Option<Food>, days: u32, health: f32| {
        let mut p = feeder(food.unwrap_or(Food::Plain));
        if food.is_some() {
            go(&mut p, HOLD, 1);
            assert_eq!(p.pots[0].fed.map(|f| f.food), food, "{}", p.hint);
        }
        p.pots[0].plant.as_mut().expect("it").health = health;
        for _ in 0..24 * days {
            p.grow(1.0 / 24.0);
        }
        p.pots.remove(0)
    };
    let age = |pot: &Pot| pot.plant.as_ref().expect("it").age;
    let bare = after(None, 1, 1.0);
    for food in [Food::Plain, Food::Pellets, Food::Castings] {
        assert!(age(&after(Some(food), 1, 1.0)) > age(&bare), "{food:?}");
    }
    assert!(after(Some(Food::Castings), 1, 1.0).wet > bare.wet);
    let health = |pot: Pot| pot.plant.expect("it").health;
    assert!(health(after(Some(Food::Seaweed), 1, 0.3)) > health(after(None, 1, 0.3)) + 0.2);
    assert!(after(Some(Food::Plain), 2, 1.0).fed.is_some() && after(Some(Food::Plain), 4, 1.0).fed.is_none());
    assert!(after(Some(Food::Pellets), 11, 1.0).fed.is_some());
}

#[test]
fn a_pot_takes_one_package_at_a_time_and_is_kept_with_it() {
    let (h, l) = world();
    let mut p = feeder(Food::Bloom);
    go(&mut p, HOLD, 1);
    go(&mut p, HOLD, 1);
    assert_eq!(p.stock.count(Item::Food(Food::Bloom)), 1, "the second was refused: {}", p.hint);
    let again = Play::load(&p.save(), h, l).expect("it can be read");
    assert_eq!((again.pots[0].fed, again.stock.foods), (p.pots[0].fed, p.stock.foods));
    // Twice as much is picked.
    p.pots[0].plant.as_mut().expect("it").age = 1.0;
    go(&mut p, Wish { harvest: true, ..Default::default() }, 1);
    assert_eq!(*p.stock.goods_of(Species::Tomato), 2);
    // None left, nothing sown: both are said, and nothing is used.
    (p.pots[0].fed, p.stock.foods) = (None, [0; Food::ALL.len()]);
    go(&mut p, Wish::default(), 1);
    assert!(p.pots[0].fed.is_none() && p.tool == Tool::Hands && !p.bar.boxes.contains(&Some(Item::Food(Food::Bloom))), "the last of it is gone, and so is its box");
    p.stock.add(Item::Food(Food::Bloom), 1);
    p.take(Pick { tool: Tool::Food, kind: Some(Food::Bloom as usize) });
    p.pots[0].plant = None;
    go(&mut p, HOLD, 1);
    assert_eq!((p.pots[0].fed, p.stock.count(Item::Food(Food::Bloom))), (None, 1));
}

/// The same person and pot, but the tomatoes have something, and a remedy is in the hand.
fn healer(ail: Ail, cure: Cure) -> Play {
    let mut p = feeder(Food::Plain);
    p.pots[0].plant.as_mut().expect("it").sick = Some(Sick { ail, much: 0.7 });
    Cure::ALL.into_iter().for_each(|c| p.stock.cures[c as usize] = 2);
    p.take(Pick { tool: Tool::Care, kind: Some(cure as usize) });
    p
}

fn sick(p: &Play) -> Option<Sick> {
    p.pots[0].plant.as_ref().expect("it").sick
}

#[test]
fn what_is_sick_dies_of_it_and_every_remedy_heals_what_it_is_for() {
    let days = |p: &mut Play, n: u32, wet: f32| for _ in 0..24 * n {
        p.pots[0].wet = wet;
        p.grow(1.0 / 24.0);
    };
    for ail in Ail::ALL {
        for cure in Cure::ALL {
            let mut p = healer(ail, cure);
            go(&mut p, HOLD, 1);
            assert_eq!(p.stock.count(Item::Cure(cure)), if cure.helps(ail) { 1 } else { 2 }, "{ail:?}, {cure:?}: {}", p.hint);
            days(&mut p, 1, 0.8);
            assert_eq!(sick(&p).is_none(), cure.helps(ail), "{ail:?}, {cure:?}");
        }
        // Left alone, it is dead before long, but not over night.
        let mut p = healer(ail, Cure::Soap);
        days(&mut p, 1, 0.8);
        assert!(!p.pots[0].plant.as_ref().expect("it").dead, "{ail:?}");
        days(&mut p, 9, 0.8);
        assert!(p.pots[0].plant.as_ref().expect("it").dead, "{ail:?}");
    }
}

#[test]
fn there_is_a_way_for_nothing_against_all_of_them() {
    for ail in Ail::ALL {
        let mut p = healer(ail, Cure::Soap);
        match ail.def().free {
            Free::Washing => (0..3).for_each(|_| { p.pots[0].wet = 0.3; p.pots[0].pour(0.7); }),
            Free::Picking => (0..2).for_each(|_| go(&mut p, Wish { harvest: true, ..Default::default() }, 1)),
            Free::Drying(to) => for _ in 0..30 { p.pots[0].wet = to - 0.05; p.grow(1.0 / 24.0) },
        }
        assert!(sick(&p).is_none() && !p.pots[0].plant.as_ref().expect("it").dead, "{ail:?}");
    }
}

#[test]
fn bugs_come_go_to_the_neighbours_and_are_kept() {
    let (h, l) = world();
    let mut p = feeder(Food::Plain);
    let mut other = p.fresh(PotKind::White, Vec3::new(9.3, 0.86, 3.2));
    (other.soil, other.wet, other.plant) = (1.0, 0.8, Some(Plant::new(Species::Basil, 0.5, 77)));
    p.stand(other, h, l);
    let live = |p: &mut Play, days: u32| for _ in 0..24 * days {
        p.time += 1.0 / 24.0;
        p.pots.iter_mut().for_each(|x| x.wet = 0.6);
        // (What is sick is kept alive, to see what comes of it.)
        p.pots.iter_mut().filter_map(|x| x.plant.as_mut()).for_each(|x| x.health = 1.0);
        p.grow(1.0 / 24.0);
    };
    // Not in the first days.
    p.time = 1.0;
    live(&mut p, 1);
    assert!(p.pots.iter().all(|x| x.plant.as_ref().expect("it").sick.is_none()));
    p.pots[0].plant.as_mut().expect("it").sick = Some(Sick { ail: Ail::Aphids, much: 1.0 });
    p.time = 5.0;
    live(&mut p, 25);
    assert!(p.pots[1].plant.as_ref().expect("it").sick.is_some());
    // Ladybugs fly to both.
    let id = p.pots[0].id;
    p.pots[1].plant.as_mut().expect("it").sick = Some(Sick::new(Ail::Aphids));
    p.treat(id, Cure::Ladybugs);
    let again = Play::load(&p.save(), h, l).expect("it can be read");
    for (a, b) in p.pots.iter().zip(&again.pots) {
        let (a, b) = (a.plant.as_ref().expect("it"), b.plant.as_ref().expect("it"));
        assert_eq!((a.sick, a.guard), (b.sick, b.guard));
        assert_eq!(b.guard.map(|g| g.cure), Some(Cure::Ladybugs));
    }
}

#[test]
fn the_bed_is_for_sleeping_till_morning() {
    let mut p = Play::bare();
    let ahead = |p: &mut Play| {
        p.feet = Vec3::new(2.5, 0.0, 3.4);
        look_at(p, Vec3::new(2.5, 0.5, 1.6));
    };
    ahead(&mut p);
    go(&mut p, with(Tool::Hands), 1);
    assert_eq!(p.thing, Some(Thing::Bed), "{}", p.hint);
    // Not in the middle of the day.
    p.time = p.time.floor() + 15.9 / 24.0;
    go(&mut p, HOLD, 1);
    assert!(!p.asleep() && p.hint.contains("16:00"), "{}", p.hint);
    go(&mut p, with(Tool::Hands), 1);
    p.time = p.time.floor() + 16.1 / 24.0;
    let day = p.time.floor();
    go(&mut p, HOLD, 1);
    assert!(p.asleep());
    // It is dark when the clock jumps, and then light again.
    let mut darkest = 0.0f32;
    for _ in 0..60 * 10 {
        let was = p.time;
        // (A press while it is still getting dark does nothing.)
        go(&mut p, Wish { walk: Vec2::Y, used: true, ..Default::default() }, 1);
        darkest = darkest.max(p.dark());
        assert!(p.time - was < 0.01 || p.dark() > 0.99);
        if !p.asleep() {
            break;
        }
    }
    assert!(!p.asleep() && p.dark() == 0.0 && darkest > 0.99);
    assert!((p.hour() - night::MORNING).abs() < 0.2 && p.time.floor() == day + 1.0, "{}", p.time);
    // A guest asks the host for it.
    p.guest = true;
    ahead(&mut p);
    p.time = p.time.floor() + 0.9;
    go(&mut p, Wish::default(), 1);
    go(&mut p, HOLD, 1);
    assert!(!p.asleep() && matches!(p.acts[..], [Act::Sleep { .. }]));
}

/// What was done since the last night is counted, kept in the save file, and told in the next one.
#[test]
fn a_night_tells_of_the_day() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.time = 3.0 + 9.0 / 24.0;
    go(&mut p, Wish::default(), 1);
    p.stock.money += 30;
    go(&mut p, Wish::default(), 1);
    p.stock.money -= 12;
    p.harvests += 2;
    p.water.run(4.5);
    go(&mut p, Wish::default(), 1);
    let mut p = Play::load(&p.save(), h, l).expect("a house");
    p.time = 3.0 + 22.0 / 24.0;
    p.go_to_bed(0, p.feet);
    go(&mut p, Wish::default(), 120);
    let night = p.night.expect("a night");
    let t = night.tally.expect("an account");
    assert!((t.earned, t.harvests, t.sown) == (30, 2, 0) && t.spent >= 12 && (t.litres - 4.5).abs() < 0.01, "{t:?}");
    assert!((t.since - 3.375).abs() < 0.01 && night.told() == 1.0 && p.tally.earned == 0);
    // It stays for as long as nothing is pressed, and time with it.
    let time = p.time;
    go(&mut p, Wish::default(), 60 * 60);
    assert!(p.asleep() && p.night.is_some_and(|n| n.told() == 1.0) && p.time == time);
    go(&mut p, HOLD, 1);
    go(&mut p, Wish::default(), 65);
    assert!(!p.asleep());
}

#[test]
fn everybody_begins_in_the_cabin_and_buys_one_house_after_the_other() {
    let (h, l) = world();
    let mut p = Play::new(h, l);
    assert_eq!((p.site(), p.owns(Site::Cabin), p.owns(Site::House), p.pots.len()), (Site::Cabin, true, false, 3));
    for pot in &p.pots {
        assert_eq!(Site::at(pot.at), Site::Cabin);
    }
    // Not without the money, and nobody goes to what is not theirs.
    p.stock.money = 0;
    p.trade(Act::BuyHome(Site::Apartment));
    assert!(!p.owns(Site::Apartment) && !p.travel(Site::Apartment) && !p.asleep() && p.acts.is_empty());
    // The apartment comes before the house.
    p.stock.money = Site::Apartment.price() + Site::House.price() + 25;
    p.trade(Act::BuyHome(Site::House));
    assert!(!p.owns(Site::House) && p.acts.is_empty());
    p.trade(Act::BuyHome(Site::Apartment));
    assert!(p.owns(Site::Apartment) && !p.owns(Site::House));
    p.trade(Act::BuyHome(Site::House));
    assert_eq!((p.owns(Site::House), p.stock.money, p.acts.clone()), (true, 25, vec![Act::BuyHome(Site::Apartment), Act::BuyHome(Site::House)]));
    // It is paid for once.
    p.stock.money = 5000;
    p.trade(Act::BuyHome(Site::House));
    assert_eq!(p.stock.money, 5000);
    // There and back: it is dark when one is suddenly somewhere else.
    for to in [Site::House, Site::Apartment, Site::Cabin] {
        assert!(p.travel(to));
        let mut darkest = 0.0_f32;
        for _ in 0..200 {
            let was = p.site();
            go(&mut p, Wish::default(), 1);
            darkest = darkest.max(p.dark());
            assert!(p.site() == was || p.dark() > 0.95, "{}", p.dark());
        }
        assert!(p.site() == to && !p.asleep() && darkest > 0.99 && p.dark() == 0.0);
        assert!(!h.solids.iter().any(|s| s.hi.y > 0.2 && p.feet.with_y(1.0).cmpgt(s.lo).all() && p.feet.with_y(1.0).cmplt(s.hi).all()), "in a wall");
    }
    // It stays dark for as long as the picture of the house is being made.
    assert!(p.travel(Site::House));
    p.settles = true;
    go(&mut p, Wish::default(), 400);
    assert!(p.site() == Site::House && p.asleep() && p.dark() > 0.95);
    p.settles = false;
    go(&mut p, Wish::default(), 200);
    assert!(!p.asleep() && p.dark() == 0.0);
}

#[test]
fn a_save_remembers_which_houses_there_are() {
    let (h, l) = world();
    let p = Play::new(h, l);
    let back = Play::load(&p.save(), h, l).expect("a save");
    assert!(!back.owns(Site::House) && back.site() == Site::Cabin && back.pots.len() == 3);
    for (a, b) in p.pots.iter().zip(&back.pots) {
        assert!(a.at.distance(b.at) < 0.01 && a.kind == b.kind, "{} {}", a.at, b.at);
    }
    let old = Play::garden_house(h, l);
    assert!(Play::load(&old.save(), h, l).is_some_and(|b| b.owns(Site::House) && b.site() == Site::House));
    // Saves from before there was a cabin say nothing of it: that house stays theirs.
    let before: String = old.save().lines().filter(|l| !l.starts_with("owns=")).map(|l| format!("{l}\n")).collect();
    assert!(Play::load(&before, h, l).is_some_and(|b| b.owns(Site::House) && b.site() == Site::House && b.pots.len() == 3));
    // Nobody wakes up in a house that is not theirs.
    let odd = old.save().replace("owns=1", "owns=0");
    assert!(Play::load(&odd, h, l).is_some_and(|b| b.site() == Site::Cabin));
}

#[test]
fn a_parcel_stands_before_the_door_one_is_at() {
    let (h, l) = world();
    let mut p = Play::new(h, l);
    p.order(vec![(Item::Seeds(Species::Basil), 2)]).expect("two dollars are there");
    p.time += 1.0;
    go(&mut p, Wish::default(), 2);
    let at = p.parcels[0].at(Site::Cabin).expect("it has come");
    look_from(&mut p, at + Vec3::new(0.0, 0.0, 1.0), at + Vec3::Y * 0.2);
    go(&mut p, Wish { used: true, ..Default::default() }, 1);
    assert!(p.parcels[0].open.is_some(), "{}", p.hint);
}

/// One that stands in the yard of the old house, with a hose in the hand and pots before the feet.
fn in_the_yard() -> Play {
    let mut p = Play::bare();
    for i in 0..3 {
        let mut pot = Pot { soil: 1.0, wet: 0.2, light: 1.0, ..p.fresh(PotKind::Terracotta, Vec3::new(3.2 + i as f32 * 0.4, LOW, 17.0)) };
        pot.plant = Some(Plant::new(Species::Tomato, 0.5, 1));
        p.pots.push(pot);
    }
    p.stock.add(Item::Can(CanKind::Hose), 1);
    p.take(Pick { tool: Tool::Water, kind: Some(CanKind::Hose as usize) });
    p.feet = Vec3::new(3.6, LOW, 19.2);
    look_at(&mut p, Vec3::new(3.6, LOW + 0.1, 17.0));
    p
}

#[test]
fn the_hose_waters_from_afar_and_never_runs_empty() {
    let mut p = in_the_yard();
    assert!(p.hosing());
    go(&mut p, HOLD, 60 * 4);
    assert!(p.pots.iter().rev().take(3).all(|x| x.wet > 0.6), "{:?} {} from {}", p.pots.iter().map(|x| x.wet).collect::<Vec<_>>(), p.hint, p.feet);
    assert!(p.water.meter > 0.0);
    // It does not go into the house: it is back on its spigot, and stays there until it is taken outside.
    let (meter, yard) = (p.water.meter, p.feet);
    p.feet = Vec3::new(4.0, 0.0, 6.0);
    go(&mut p, HOLD, 30);
    assert!(p.water.meter == meter && p.tool == Tool::Hands && p.has_hose(), "{}", p.hint);
    let hose = Pick { tool: Tool::Water, kind: Some(CanKind::Hose as usize) };
    p.take(hose);
    go(&mut p, Wish::default(), 1);
    assert_eq!(p.tool, Tool::Hands);
    p.feet = yard;
    go(&mut p, Wish::default(), 1);
    assert!(!p.hosing());
    p.take(hose);
    go(&mut p, Wish::default(), 1);
    assert!(p.hosing());
}

#[test]
fn water_is_paid_for_every_morning_and_costs_little() {
    let mut p = in_the_yard();
    (p.stock.money, p.water.meter) = (100, 27.0);
    p.time = 3.0 + 4.5 / 24.0;
    go(&mut p, with(Tool::Hands), 90);
    assert_eq!(p.stock.money, 100);
    p.time = 3.0 + 7.1 / 24.0;
    go(&mut p, with(Tool::Hands), 90);
    assert_eq!(p.stock.money, 98);
    assert!((p.water.meter - 7.0).abs() < 0.01 && p.notices.list[0].text.contains("WATER BILL"));
    // Whoever has nothing is not in debt, and can go on watering.
    (p.stock.money, p.water.meter) = (1, 300.0);
    p.time += 1.0;
    go(&mut p, with(Tool::Hands), 90);
    assert!(p.stock.money == 0 && p.water.meter < LITRES_A_DOLLAR);
}

#[test]
fn sprinklers_are_bought_and_then_keep_everything_watered() {
    let mut p = in_the_yard();
    p.stock.money = Sprinklers::PRICE - 1;
    p.trade(Act::BuySprinklers(Site::House));
    assert_eq!(p.sprinklers(Site::House), Sprinklers::Missing);
    p.stock.money = Sprinklers::PRICE;
    p.trade(Act::BuySprinklers(Site::House));
    assert_eq!((p.sprinklers(Site::House), p.stock.money), (Sprinklers::On, 0));
    p.stock.money = 500;
    p.time = 4.0 + 4.5 / 24.0;
    go(&mut p, with(Tool::Hands), 90);
    assert!(!p.sprinkling(Site::House));
    p.time = 4.0 + 7.1 / 24.0;
    go(&mut p, with(Tool::Hands), 90);
    assert!(p.sprinkling(Site::House) && !p.sprinkling(Site::Cabin));
    assert!(p.pots.iter().filter(|x| Site::at(x.at) == Site::House && x.plant.is_some()).all(|x| x.wet > 0.85));
    // Turned off, they give nothing.
    p.trade(Act::Sprinklers(Site::House, false));
    p.pots.iter_mut().for_each(|x| x.wet = 0.3);
    p.time += 1.0;
    go(&mut p, with(Tool::Hands), 90);
    assert!(p.pots.iter().all(|x| x.wet <= 0.3));
}

#[test]
fn whatever_grows_does_well_under_sprinklers() {
    let mut p = Play::bare();
    p.water.sprinklers = [Sprinklers::On; 3];
    p.stock.money = 100_000;
    for (i, species) in Species::ALL.into_iter().enumerate() {
        // (Each in as much light as it likes.)
        let mut pot = Pot { soil: 1.0, wet: 0.6, light: species.def().light.1, ..p.fresh(PotKind::Terracotta, Vec3::new(1.0 + (i % 12) as f32, LOW, 13.0 + (i / 12) as f32 * 0.6)) };
        pot.plant = Some(Plant::new(species, 0.5, i as u32));
        p.pots.push(pot);
    }
    // A week, an hour at a time.
    for _ in 0..24 * 7 {
        p.time += 1.0 / 24.0;
        p.grow(1.0 / 24.0);
        // (Bugs and mildew are another matter.)
        p.pots.iter_mut().filter_map(|x| x.plant.as_mut()).for_each(|x| x.sick = None);
    }
    for x in p.pots.iter().filter_map(|x| x.plant.as_ref().map(|y| (x, y))) {
        assert!(!x.1.dead && x.0.wet > 0.0, "{:?} wet {}", x.1.species, x.0.wet);
    }
}

fn in_stock(p: &mut Play, kind: ShelfKind, many: u16) {
    p.stock.add(Item::Shelf(kind), many);
    p.shelf_kind = ShelfKind::ALL.iter().position(|k| *k == kind).expect("a kind");
    p.tool = Tool::Shelves;
}

fn raised(span: crate::shelves::Span, rise: crate::shelves::Rise) -> ShelfKind {
    ShelfKind::Bed(crate::shelves::Bed { make: crate::shelves::Make::Timber, span, rise })
}

/// Beds of all heights, put up side by side in the lawn, sown in, saved, and taken down.
#[test]
fn raised_beds_click_together_and_are_sown_in() {
    use crate::{house::LOW, shelves::{Rise, Span}};
    let (h, l) = world();
    for rise in [Rise::Low, Rise::Knee, Rise::Hip, Rise::Waist] {
        let mut p = Play::garden_house(h, l);
        p.pots.clear();
        p.shelves.clear();
        p.rebuild();
        let kind = raised(Span::Long, rise);
        in_stock(&mut p, kind, 2);
        p.feet = Vec3::new(6.5, LOW, 20.5);
        for x in [5.6, 7.35] {
            p.feet.x = x;
            look_at(&mut p, Vec3::new(x, LOW, 18.6));
            go(&mut p, Wish { snap: true, ..HOLD }, 1);
            go(&mut p, Wish::default(), 1);
        }
        assert_eq!(p.shelves.len(), 2, "{rise:?}: {}", p.hint);
        let (a, b) = (p.shelves[0].hull(), p.shelves[1].hull());
        assert!((a.1.x - b.0.x).abs() < 0.002 && (a.0.z - b.0.z).abs() < 0.002, "flush: {a:?} {b:?}");
        // Nobody walks through them.
        p.feet = Vec3::new(5.6, LOW, 20.5);
        look_at(&mut p, Vec3::new(5.6, LOW + 1.0, 18.0));
        go(&mut p, Wish { walk: Vec2::Y, ..Default::default() }, 120);
        assert!(p.feet.z > a.1.z + 0.1, "{rise:?} {}", p.feet);
        // Sown straight into the soil, at its height.
        let soil = p.shelves[0].soil().expect("soil").hi.y;
        p.feet.z = a.1.z + 0.4;
        look_at(&mut p, Vec3::new(5.5, soil, (a.0.z + a.1.z) * 0.5));
        go(&mut p, Wish { pick: Some(Pick { tool: Tool::Seeds, kind: Some(0) }), ..Default::default() }, 1);
        go(&mut p, HOLD, 1);
        assert_eq!(p.pots.len(), 1, "{rise:?}: {}", p.hint);
        assert!(p.pots[0].kind == PotKind::Ground && (p.pots[0].at.y - soil).abs() < 0.01);
        // It is in use now, and the same after a save.
        let bed = p.shelves[0].clone();
        assert!(p.in_use(&bed) && !p.in_use(&p.shelves[1]));
        let q = Play::load(&p.save(), h, l).expect("a house");
        assert_eq!((q.shelves.len(), q.pots.len()), (2, 1));
        assert!(q.pots[0].at.distance(p.pots[0].at) < 0.01);
    }
}

/// A tree stops growing in its pot, is carried out, and grows on in the lawn.
#[test]
fn a_sapling_has_to_go_outside() {
    use crate::{house::LOW, plants::SAPLING};
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.pots.clear();
    let days = |p: &mut Play, n: usize| for _ in 0..24 * n {
        p.time += 1.0 / 24.0;
        for x in &mut p.pots {
            x.wet = 0.8;
            x.light = 1.0;
            if let Some(x) = &mut x.plant { x.health = 1.0; x.sick = None; }
        }
        p.grow(1.0 / 24.0);
    };
    let mut pot = Pot { soil: 1.0, wet: 0.8, ..p.fresh(PotKind::Blue, Vec3::new(6.0, LOW, 17.0)) };
    pot.plant = Some(Plant::new(Species::Cherry, 0.3, 5));
    let id = pot.id;
    p.stand(pot, h, l);
    days(&mut p, 20);
    assert_eq!(p.pots[0].plant.as_ref().map(|x| x.age), Some(SAPLING));
    assert_eq!(p.notices.list.iter().filter(|n| n.text.contains("SAPLING")).count(), 1, "said once");
    let pots = p.stock.count(Item::Pot(PotKind::Blue));
    // Not on the paving or indoors, but in the lawn.
    p.feet = Vec3::new(6.0, LOW, 18.6);
    look_at(&mut p, Vec3::new(6.0, LOW + 0.1, 17.0));
    go(&mut p, with(Tool::Hands), 1);
    go(&mut p, HOLD, 1);
    go(&mut p, Wish::default(), 1);
    assert!(p.carried.is_some(), "{}", p.hint);
    look_at(&mut p, Vec3::new(5.0, LOW, 17.0));
    go(&mut p, Wish::default(), 1);
    assert!(p.ghost.is_some_and(|g| g.fits && g.kind == PotKind::Tree), "{}", p.hint);
    go(&mut p, HOLD, 1);
    assert!(p.carried.is_none() && p.pots[0].kind == PotKind::Tree && p.pots[0].id == id);
    assert_eq!(p.stock.count(Item::Pot(PotKind::Blue)), pots + 1);
    let mut p = Play::load(&p.save(), h, l).expect("a house");
    days(&mut p, 20);
    assert_eq!(p.pots[0].plant.as_ref().map(|x| x.age), Some(1.0));
    assert_eq!(p.pots[0].plant.as_ref().map(|x| x.species.spreads(PotKind::Tree, x.age) > 2.0), Some(true));
}

/// A tank is filled, herbs are sown over it and grow faster than in soil, until it runs dry.
#[test]
fn water_systems_feed_their_plants() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.pots.clear();
    for kind in [ShelfKind::WaterGarden, ShelfKind::WaterTub, ShelfKind::WaterTower, ShelfKind::Channels] {
        let mut p = p_with(&mut p, kind, h, l);
        let many = p.shelves[0].sites().count();
        p.can = 1.0;
        let at = p.shelves[0].sites().next().expect("a site");
        look_at(&mut p, at);
        go(&mut p, with(Tool::Water), 1);
        for _ in 0..8 {
            p.can = 1.0;
            go(&mut p, HOLD, 600);
        }
        assert_eq!(p.shelves[0].tank, 1.0, "{kind:?} {}", p.hint);
        // Every place in it can be sown, and no more than that; and no tree.
        p.stock.add(Item::Seeds(Species::Lemon), 1);
        go(&mut p, Wish { pick: Some(Pick { tool: Tool::Seeds, kind: Species::ALL.iter().position(|s| *s == Species::Lemon) }), ..Default::default() }, 1);
        go(&mut p, HOLD, 1);
        assert!(p.pots.is_empty(), "no trees in water");
        p.stock.add(Item::Seeds(Species::Basil), 40);
        go(&mut p, Wish { pick: Some(Pick { tool: Tool::Seeds, kind: Some(0) }), ..Default::default() }, 1);
        for _ in 0..many + 3 {
            go(&mut p, HOLD, 1);
            go(&mut p, Wish::default(), 1);
        }
        assert_eq!(p.pots.len(), many, "{kind:?} {}", p.hint);
        assert!(p.in_use(&p.shelves[0]));
        let q = Play::load(&p.save(), h, l).expect("a house");
        assert!(q.pots.len() == many && q.shelves[0].tank > 0.99, "{kind:?}");
        for x in &mut p.pots {
            x.light = 1.0;
        }
        let mut soil = Pot { soil: 1.0, wet: 0.8, ..p.fresh(PotKind::Blue, Vec3::new(1.0, 0.0, 1.0)) };
        (soil.plant, soil.light) = (Some(Plant::new(Species::Basil, 0.0, 5)), 1.0);
        p.pots.push(soil);
        for _ in 0..24 * 2 {
            p.time += 1.0 / 24.0;
            p.pots.last_mut().expect("it").wet = 0.8;
            p.grow(1.0 / 24.0);
        }
        let age = |i: usize| p.pots[i].plant.as_ref().map_or(0.0, |x| x.age);
        assert!(age(0) > age(many) * 1.3, "{kind:?}: {} and {}", age(0), age(many));
        assert!(p.shelves[0].tank < 1.0);
        // Dry: that is said, and then they wilt.
        let mut told = false;
        for _ in 0..24 * 40 {
            p.time += 1.0 / 24.0;
            p.grow(1.0 / 24.0);
            // (A list that gets long loses its oldest.)
            told |= p.notices.list.iter().any(|n| n.text.contains("TANK"));
        }
        assert!(told && p.shelves[0].tank == 0.0 && p.pots[0].wet < DRY);
    }
}

/// Somebody before a system that stands in the middle of the deck.
fn p_with(p: &mut Play, kind: ShelfKind, h: &House, l: &Light) -> Play {
    let mut p = Play::load(&p.save(), h, l).expect("a house");
    p.pots.clear();
    p.shelves.clear();
    p.rebuild();
    in_stock(&mut p, kind, 1);
    p.feet = Vec3::new(3.6, 0.0, 12.9);
    look_at(&mut p, Vec3::new(3.6, 0.0, 11.3));
    go(&mut p, HOLD, 1);
    go(&mut p, Wish::default(), 1);
    assert_eq!(p.shelves.len(), 1, "{kind:?} {}", p.hint);
    p
}

/// The hose is ordered like everything else, comes in a parcel, and then hangs on the spigots for good.
#[test]
fn a_hose_has_to_be_bought() {
    let (h, l) = world();
    let hose = Item::Can(CanKind::Hose);
    let mut p = Play::bare();
    let tap = h.taps.iter().find(|t| t.hose.is_some() && Site::at(t.spout) == Site::House).expect("a spigot");
    p.feet = tap.stand.with_y(LOW) + Vec3::Z * 0.8;
    look_at(&mut p, tap.stand.lerp(tap.spout, 0.5));
    go(&mut p, with(Tool::Hands), 1);
    go(&mut p, HOLD, 1);
    assert!(p.tool == Tool::Hands && p.hint.contains("ORDER ONE"), "{}", p.hint);
    // A file from when everybody had one does not give it away.
    assert!(!Play::load(&format!("{}has=hose,1\n", p.save()), h, l).expect("a house").has_hose());
    let money = p.stock.money;
    p.order(vec![(hose, 1)]).expect("there is money for it");
    assert!(p.stock.money + hose.price() == money && !p.has_hose());
    let id = p.parcels[0].id;
    p.parcels[0].slot = Some(0);
    p.open(id);
    assert!(p.has_hose() && Play::load(&p.save(), h, l).expect("a house").has_hose());
    // A can is filled with it, and bare hands take it along.
    p.take(Pick { tool: Tool::Water, kind: Some(0) });
    go(&mut p, Wish::default(), 1);
    p.can = 0.2;
    go(&mut p, HOLD, 30);
    assert!(p.pours == Pours::Tap && p.can > 0.2 && p.hint.contains("WITH THE HOSE"), "{}", p.hint);
    go(&mut p, with(Tool::Hands), 1);
    go(&mut p, HOLD, 1);
    assert!(p.hosing(), "{}", p.hint);
    // And once more at the spigot hangs it up.
    go(&mut p, HOLD, 1);
    assert!(p.tool == Tool::Hands && p.pours == Pours::Nothing, "{}", p.hint);
}

/// Whoever does not sleep gets no further than five in the morning, and neither do the plants.
#[test]
fn time_stops_for_whoever_stays_up() {
    let (h, l) = world();
    // (Late in a long game too, where a time is rounded more.)
    for day in [2.0, 411.0] {
        let mut p = Play::garden_house(h, l);
        p.time = day + 4.9 / 24.0;
        p.speed = SPEEDS.len() - 1;
        go(&mut p, Wish::default(), 60 * 3);
        assert!(p.up_all_night() && (p.hour() - 5.0).abs() < 0.01 && p.speed == 0, "{}", p.hour());
        let said = |p: &Play| p.notices.list.iter().filter(|n| n.kind == Kind::Sleep).count();
        assert_eq!(said(&p), 1);
        let ages = |p: &Play| -> Vec<f32> { p.pots.iter().filter_map(|x| x.plant.as_ref().map(|x| x.age)).collect() };
        let (time, old) = (p.time, ages(&p));
        go(&mut p, Wish { faster: true, ..Default::default() }, 1);
        go(&mut p, Wish::default(), 60 * 5);
        assert!(p.time == time && ages(&p) == old && said(&p) == 1);
        p.go_to_bed(0, p.feet);
        go(&mut p, Wish::default(), 60 * 3);
        go(&mut p, HOLD, 1);
        go(&mut p, Wish::default(), 60 * 2);
        assert!(!p.up_all_night() && p.hour() > 7.0 && p.time.floor() == day, "{}", p.time);
    }
}

/// The card says all that is wrong with a plant, and nothing of one that is well.
#[test]
fn what_is_wrong_is_told() {
    let mut p = Play::bare();
    let well = Pot { soil: 1.0, wet: 0.6, light: 0.8, plant: Some(Plant::new(Species::Basil, 0.5, 1)), ..p.fresh(PotKind::Terracotta, Vec3::ZERO) };
    assert!(well.troubles(0.8).is_empty());
    let mut bad = Pot { wet: 0.05, ..well.clone() };
    bad.plant.as_mut().expect("a plant").sick = Some(Sick::new(Ail::Aphids));
    let told = bad.troubles(0.1);
    assert!(told.len() == 3 && told[0].starts_with("APHIDS: USE ") && told[1].contains("DRY") && told[2].contains("DARK"), "{told:?}");
    bad.plant.as_mut().expect("a plant").guard = Some(Guard::new(Cure::Soap));
    assert!(bad.troubles(0.8)[0].contains("AT WORK"));
    (bad.wet, bad.plant.as_mut().expect("a plant").dead) = (0.6, true);
    assert!(bad.troubles(0.1).is_empty(), "nothing helps it any more");
}

/// Shades go over beds and before windows, and what is there gets less sun, but no less lamp.
#[test]
fn shades_keep_the_sun_off() {
    let (h, l) = world();
    let mut p = Play::bare();
    let fern = Pot { soil: 1.0, wet: 0.6, plant: Some(Plant::new(Species::Fern, 0.5, 1)), ..p.fresh(PotKind::Terracotta, Vec3::new(3.6, LOW, 17.4)) };
    p.stand(fern, h, l);
    let before = p.light_on(&p.pots[0]);
    assert!(p.pots[0].troubles(before).iter().any(|t| t.contains("BRIGHT")), "{before}");
    for kind in [ShelfKind::Parasol, ShelfKind::ShadeFrame, ShelfKind::ShadeSail] {
        p.stock.add(Item::Shelf(kind), 1);
        p.feet = Vec3::new(3.6, LOW, 19.4);
        look_at(&mut p, Vec3::new(3.6, LOW, 17.9));
        p.take(Pick { tool: Tool::Shelves, kind: ShelfKind::ALL.iter().position(|k| *k == kind) });
        go(&mut p, Wish::default(), 1);
        go(&mut p, Wish { snap: true, ..HOLD }, 1);
        assert_eq!(p.shelves.len(), 1, "{kind:?}: {}", p.hint);
        let now = p.light_on(&p.pots[0]);
        assert!(now < before * 0.6 && p.pots[0].troubles(now).is_empty(), "{kind:?} {now}");
        assert_eq!(Play::load(&p.save(), h, l).expect("a house").shelves.len(), 1, "{kind:?} is kept");
        p.shelves.clear();
        p.rebuild();
    }
    // At every window of all houses, but for the small ones up high that racks and the like stand before.
    const SMALL: f32 = 0.32;
    for o in h.openings.iter().filter(|o| o.axis != 1 && o.half.y > SMALL && o.at.y - o.half.y > 0.3) {
        let mut out = Vec3::ZERO;
        out[o.axis] = 1.3;
        if !(House::indoors(o.at + out) && Site::at(o.at).covers(o.at + out)) {
            out = -out;
        }
        p.feet = (o.at + out).with_y(0.0);
        look_at(&mut p, o.at);
        p.stock.add(Item::Shelf(ShelfKind::Blind), 1);
        p.take(Pick { tool: Tool::Shelves, kind: ShelfKind::ALL.iter().position(|k| *k == ShelfKind::Blind) });
        go(&mut p, Wish::default(), 1);
        assert!(p.shelf_ghost.is_some_and(|g| g.fits && (g.at - o.at).dot(out) > 0.0), "{:?}: {}", o.at, p.hint);
    }
    p.feet = Vec3::new(3.6, LOW, 19.4);
    look_at(&mut p, Vec3::new(3.6, LOW, 17.9));
    go(&mut p, Wish::default(), 1);
    assert!(p.hint.contains("WINDOW"), "{}", p.hint);
}

#[test]
fn every_fitting_can_be_looked_at_and_turned_on_and_off() {
    use crate::house::fittings::{FILLS, Fitting};
    let home = home();
    let flat = Site::Apartment.origin();
    // From where somebody would stand before it.
    let from = [(CABIN, [1.0, 0.0, 1.9]), (CABIN, [5.9, LOW, 15.3]), (Vec3::ZERO, [10.4, 0.0, 8.4]), (Vec3::ZERO, [6.5, LOW, 17.9]), (Vec3::ZERO, [6.6, 0.0, 1.2]), (Vec3::ZERO, [12.3, 0.0, 8.2]), (flat, [3.4, 0.0, 6.35]), (flat, [5.4, 0.0, 5.8]), (flat, [7.5, LOW, 11.9]), (flat, [4.6, 0.0, 2.3])];
    let mut p = Play::garden_house(&home.house, &home.light);
    p.tool = Tool::Hands;
    for (what, (corner, at)) in Fitting::ALL.into_iter().zip(from) {
        let at = corner + Vec3::from_array(at);
        for on in [true, false] {
            p.feet = at;
            p.step(&Wish::default(), &home.house, &home.light, 0.02);
            crate::testing::look_from(&mut p, at, what.at());
            p.step(&Wish::default(), &home.house, &home.light, 0.02);
            assert!(p.thing == Some(Thing::Fitting(what)) && p.hint == what.hint(!on), "{what:?}: {:?}, {}", p.thing, p.hint);
            p.step(&Wish { used: true, ..Wish::default() }, &home.house, &home.light, 0.02);
            assert_eq!(p.on.contains(&what), on, "{what:?}");
        }
    }
    // A bath takes a while.
    p.on.push(Fitting::Bath);
    p.step(&Wish::default(), &home.house, &home.light, FILLS * 0.5);
    assert!(p.bath > 0.4 && p.bath < 0.6);
}

/// Before the bare south side of a wall in the house, whose face is at this `z`, with everything in the bag.
const WALL: f32 = 10.1;
fn before_a_wall(tool: Tool, kind: usize) -> Play {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.stock = crate::stock::Stock::plenty();
    p.feet = Vec3::new(12.0, 0.0, 12.1);
    go(&mut p, Wish { pick: Some(Pick { tool, kind: Some(kind) }), ..Default::default() }, 1);
    p
}

#[test]
fn a_pot_goes_where_one_looks_or_snaps_to_the_wall() {
    let (free, close) = (Vec3::new(12.03, 0.0, WALL + 1.03), Vec3::new(12.03, 0.0, WALL + 0.06));
    let look = |p: &mut Play, at: Vec3, snap: bool| {
        look_at(p, at);
        go(p, Wish { snap, ..Default::default() }, 1);
    };
    let mut p = before_a_wall(Tool::Pots, 0);
    look(&mut p, free, false);
    assert!(p.ghost.is_some_and(|g| g.fits && g.at.distance(free) < 0.01), "{:?} {}", p.ghost, p.hint);
    // Into the wall: not without snapping, and beside it with that.
    look(&mut p, close, false);
    assert!(p.ghost.is_some_and(|g| !g.fits && g.at.distance(close) < 0.01) && p.hint.contains("WALL"), "{:?} {}", p.ghost, p.hint);
    let many = p.pots.len();
    go(&mut p, HOLD, 1);
    assert_eq!(p.pots.len(), many);
    look(&mut p, close, true);
    assert!(p.ghost.is_some_and(|g| g.fits && g.at.z > WALL + g.kind.def().radius), "{:?} {}", p.ghost, p.hint);
    // The same for the wall itself: only what snaps goes to its foot.
    let wall = Vec3::new(12.03, 1.2, WALL);
    look(&mut p, wall, false);
    assert!(p.ghost.is_none() && p.hint.contains("STAND ON"), "{}", p.hint);
    look(&mut p, wall, true);
    assert!(p.ghost.is_some_and(|g| g.fits), "{}", p.hint);
}

#[test]
fn what_is_put_down_can_be_turned_first() {
    use std::f32::consts::FRAC_PI_4;
    let turn = |p: &mut Play, snap: bool| go(p, Wish { rotate: true, snap, ..Default::default() }, 1);
    // A new pot, as it then stands there.
    let mut p = before_a_wall(Tool::Pots, 0);
    look_at(&mut p, Vec3::new(12.0, 0.0, WALL + 1.0));
    go(&mut p, Wish::default(), 1);
    assert!(p.places());
    turn(&mut p, true);
    turn(&mut p, true);
    assert!(p.ghost.is_some_and(|g| (g.turn - 2.0 * FRAC_PI_4).abs() < 1e-4));
    go(&mut p, HOLD, 1);
    assert!(p.pots.last().is_some_and(|x| (x.turn - 2.0 * FRAC_PI_4).abs() < 1e-4) && p.acts.iter().any(|a| matches!(a, Act::Put { turn, .. } if *turn > 1.0)));
    // One that is carried.
    let at = p.pots.last().expect("a pot").at;
    look_at(&mut p, at + Vec3::Y * 0.1);
    go(&mut p, with(Tool::Hands), 1);
    assert!(!p.places());
    go(&mut p, HOLD, 1);
    turn(&mut p, true);
    assert!(p.places() && p.carried.as_ref().is_some_and(|c| (c.pot.turn - 3.0 * FRAC_PI_4).abs() < 1e-4));
    // Furniture, about its own middle; with another kind in the hand all begins anew.
    let kind = |k: ShelfKind| ShelfKind::ALL.iter().position(|x| *x == k).expect("a kind");
    let mut p = before_a_wall(Tool::Shelves, kind(ShelfKind::Bench));
    look_at(&mut p, Vec3::new(12.0, 0.0, WALL + 1.0));
    go(&mut p, Wish::default(), 1);
    let middle = |p: &Play| p.shelf_ghost.map(|g| { let (lo, hi) = g.kind.hull(g.at, g.turn); ((lo + hi) * 0.5, g.turn) }).expect("one");
    let (was, way) = middle(&p);
    turn(&mut p, false);
    let now = middle(&p);
    assert!(now.1 == (way + 1) % 4 && now.0.distance(was) < 0.01, "{was} {now:?} {}", p.hint);
    go(&mut p, Wish { pick: Some(Pick { tool: Tool::Shelves, kind: Some(kind(ShelfKind::Stand)) }), ..Default::default() }, 1);
    assert_eq!(p.quarters(), 0);
    // What hangs on a wall faces the room, and hangs where one looks with and without snapping.
    let mut p = before_a_wall(Tool::Shelves, kind(ShelfKind::SmallWall));
    let to = Vec3::new(12.03, 1.47, WALL);
    look_at(&mut p, to);
    go(&mut p, Wish::default(), 1);
    assert!(!p.places() && p.shelf_ghost.is_some_and(|g| g.fits && g.at.distance(to) < 0.05), "{:?} {}", p.shelf_ghost, p.hint);
}

#[test]
fn furniture_does_not_go_into_a_wall() {
    let bench = ShelfKind::ALL.iter().position(|k| *k == ShelfKind::Bench).expect("one");
    let mut p = before_a_wall(Tool::Shelves, bench);
    look_at(&mut p, Vec3::new(12.0, 0.0, WALL + 0.05));
    go(&mut p, Wish::default(), 1);
    assert!(p.shelf_ghost.is_some_and(|g| !g.fits) && p.hint.contains("WALL"), "{:?} {}", p.shelf_ghost, p.hint);
    for rotate in [false, true] {
        go(&mut p, Wish { snap: true, rotate, ..Default::default() }, 1);
        assert!(p.shelf_ghost.is_some_and(|g| g.fits && g.kind.hull(g.at, g.turn).0.z > WALL - 0.01), "{rotate}: {:?} {}", p.shelf_ghost, p.hint);
    }
}

#[test]
fn every_bed_of_the_yards_has_its_place() {
    let h = home();
    let mut p = Play::bare();
    p.lay_gardens(&h.house);
    let all: usize = Site::ALL.into_iter().map(|s| crate::house::garden::beds(s).len()).sum();
    let missing: Vec<_> = Site::ALL.into_iter().flat_map(crate::house::garden::beds).filter(|(kind, at, _)| !p.shelves.iter().any(|s| s.kind == *kind && s.at == *at)).map(|(k, at, turn)| (at, p.shelf_fits(k, at, turn, &h.house))).collect();
    assert!(missing.is_empty() && p.shelves.len() == all, "{missing:?}");
}

#[test]
fn pots_hang_from_ceilings_and_on_walls_without_hooks() {
    let h = home();
    let mut p = Play::bare();
    p.stock = Stock::plenty();
    p.tool = Tool::Pots;
    for (kind, eye, at) in [(PotKind::Hanging, Vec3::new(2.5, 0.0, 7.0), Vec3::new(2.9, HIGH, 7.0)), (PotKind::WallWhite, Vec3::new(3.0, 0.0, 6.0), Vec3::new(3.0, 1.5, 4.1))] {
        p.pots.clear();
        p.pot_kind = PotKind::ALL.iter().position(|k| *k == kind).unwrap();
        look_from(&mut p, eye, at);
        p.step(&Wish { used: true, ..Default::default() }, &h.house, &h.light, 1.0 / 60.0);
        assert_eq!(p.pots.len(), 1, "{kind:?}: {}", p.hint);
        let pot = &p.pots[0];
        assert!(if kind.hangs() { (pot.at.y + PotKind::ROPE - HIGH).abs() < 0.01 } else { pot.turn < 0.01 && (1.3..1.6).contains(&pot.at.y) && pot.at.z < 4.3 }, "{:?}", pot.at);
        // And it is there again in a save.
        let again = Play::load(&p.save(), &h.house, &h.light).expect("a save");
        assert_eq!((again.pots[0].kind, again.pots[0].at), (kind, pot.at));
        // On the floor there is no place for it.
        p.pots.clear();
        look_from(&mut p, eye, Vec3::new(3.0, 0.0, 5.0));
        p.step(&Wish { used: true, ..Default::default() }, &h.house, &h.light, 1.0 / 60.0);
        assert!(p.pots.is_empty());
    }
}

#[test]
fn saves_from_before_keep_their_hooks_and_get_their_beds() {
    let h = home();
    let old = "version=3\ntime=2.5\nowns=1\nmoney=100\nhas=shelf-hook,2\nhas=shelf-rail,1\nshelf=hook,2,2.7,7,0\nshelf=bracket,3,1.9,4.1,0\npot=5,2,2.04,7.035,1,0.5,pothos,1,1,0,3,0\npot=100,3,-0.32,14.3,1,0.5,daisy,1,1,0,3,0\npot=101,-3,-0.32,14,1,0.5,apple,0.6,1,0,3,0\n";
    let p = Play::load(old, &h.house, &h.light).expect("a save");
    assert_eq!(p.stock.money, 100);
    assert_eq!(p.stock.count(Item::Shelf(ShelfKind::CeilingHook)) + p.stock.count(Item::Shelf(ShelfKind::Rail)), 3);
    assert!([ShelfKind::CeilingHook, ShelfKind::WallHook].into_iter().all(|k| p.shelves.iter().any(|s| s.kind == k)));
    assert!(p.in_use(p.shelves.iter().find(|s| s.kind == ShelfKind::CeilingHook).unwrap()));
    assert_eq!(p.pots.len(), 3);
    assert!((p.pots[0].at.y + PotKind::ROPE - HIGH).abs() < 0.01 && p.pots[0].kind == PotKind::Hanging);
    assert!(p.pots[1].kind == PotKind::Ground && p.bedded(p.pots[1].at, 0.0) && p.pots[1].at.distance(Vec3::new(3.0, LOW, 14.3)) < 0.8, "{:?}", p.pots[1].at);
    assert_eq!(p.pots[2].kind, PotKind::Tree);
    let beds = p.shelves.len();
    assert!(beds > 40);
    // It is done once: whoever takes one away does not get it back.
    let mut p = p;
    let id = p.shelves.iter().find(|s| !p.in_use(s)).expect("a bed").id;
    p.take_down_one(id, &h.house);
    assert_eq!(Play::load(&p.save(), &h.house, &h.light).expect("a save").shelves.len(), beds - 1);
}

#[test]
fn round_beds_hold_what_is_in_their_circle() {
    let h = home();
    let mut p = Play::bare();
    let kind = ShelfKind::by_id("bed-stone-wide-low").unwrap();
    p.shelves.push(Shelf { id: 9, kind, at: Vec3::new(12.0, LOW, 17.0), turn: 0, tank: 0.0 });
    p.rebuild();
    let top = p.shelves[0].soil().expect("soil").hi.y;
    let middle = Vec3::new(12.0, top, 17.75);
    assert!(p.bedded(middle, 0.3) && p.bedded(middle + Vec3::X * 0.55, 0.05));
    assert!(!p.bedded(middle + Vec3::new(0.6, 0.0, 0.6), 0.0), "in the corner of the box it is lawn");
    assert_eq!(p.in_row(PotKind::Tree, middle + Vec3::new(0.3, 0.0, 0.2), &h.house), middle, "a tree goes in the middle");
}

/// Water goes into the air as well, slowly, and nobody is told of it where nothing grows.
#[test]
fn an_open_tank_dries_up_by_itself() {
    let mut p = Play::bare();
    p.shelves.push(Shelf { id: 9, kind: ShelfKind::WaterTub, at: Vec3::new(3.0, 0.0, 12.0), turn: 0, tank: 1.0 });
    let day = |p: &mut Play| (0..24).for_each(|_| p.grow(1.0 / 24.0));
    day(&mut p);
    assert!((0.85..0.97).contains(&p.shelves[0].tank), "{}", p.shelves[0].tank);
    (0..20).for_each(|_| day(&mut p));
    assert_eq!(p.shelves[0].tank, 0.0);
    assert!(p.notices.list.is_empty());
}

/// Far more than anybody puts up: it can be kept and read again, and growing stays quick.
#[test]
fn there_is_no_end_to_pots_and_lights() {
    let (h, l) = world();
    let mut p = Play::bare();
    const MANY: usize = 1600;
    for i in 0..MANY {
        let mut pot = Pot { soil: 1.0, wet: 0.6, light: 0.8, ..p.fresh(PotKind::Terracotta, Vec3::new(0.5 + (i % 40) as f32 * 0.42, LOW, 15.0 + (i / 40) as f32 * 0.42)) };
        pot.plant = Some(Plant::new(Species::ALL[i % Species::ALL.len()], 0.5, i as u32));
        p.pots.push(pot);
    }
    let began = std::time::Instant::now();
    p.grow(1.0 / 1440.0);
    println!("growing takes {:?}", began.elapsed());
    let began = std::time::Instant::now();
    let q = Play::load(&p.save(), h, l).expect("a house");
    println!("and loading {:?}", began.elapsed());
    assert!(q.pots.len() > MANY * 9 / 10, "{}", q.pots.len());
}

/// Too much water: other soil in the same pot, and what grows there goes on growing.
#[test]
fn a_pot_that_is_too_wet_gets_fresh_soil() {
    use crate::soils::Earth;
    let (h, l) = world();
    let mut p = Play::bare();
    p.stock = Stock::EMPTY;
    let id = p.fresh(PotKind::Terracotta, Vec3::new(6.0, 0.0, 6.0));
    let id = { let (n, mut pot) = (id.id, id); (pot.soil, pot.wet, pot.light) = (1.0, 1.25, 0.8); pot.plant = Some(Plant::new(Species::Basil, 0.6, 5)); p.pots.push(pot); n };
    let age = |p: &Play| p.pot(id).and_then(|x| x.plant.as_ref()).map(|x| x.age);
    let was = age(&p);
    assert!(p.pot(id).is_some_and(|x| x.soggy() && x.troubles(0.8).iter().any(|t| t.contains("FRESH SOIL"))));
    crate::testing::look_from(&mut p, Vec3::new(6.0, 0.0, 7.0), Vec3::new(6.0, 0.08, 6.0));
    let earth = Earth::ALL.iter().position(|e| *e == Earth::Compost);
    let hands = |p: &mut Play| {
        p.take(Pick { tool: Tool::Soil, kind: earth });
        p.step(&HOLD, h, l, 0.05);
        for _ in 0..59 {
            p.step(&Wish { used: false, ..HOLD }, h, l, 0.05);
        }
        p.step(&Wish::default(), h, l, 0.05);
    };
    *p.stock.litres_of(Earth::Compost) = 0.1;
    hands(&mut p);
    assert!(p.pot(id).is_some_and(Pot::soggy) && p.hint.contains("TAKES"), "{}", p.hint);
    *p.stock.litres_of(Earth::Compost) = 10.0;
    let needs = p.pot(id).map_or(0.0, Pot::renews);
    // It takes a while: whoever lets go too soon begins again.
    for hold in [true, false] {
        p.take(Pick { tool: Tool::Soil, kind: earth });
        p.step(&Wish { using: hold, used: hold, ..Default::default() }, h, l, 0.3);
    }
    assert!(p.pot(id).is_some_and(Pot::soggy) && (p.stock.litres(Earth::Compost) - 10.0).abs() < 1e-3);
    hands(&mut p);
    let pot = p.pot(id).expect("it");
    assert!(!pot.soggy() && (DRY..SWAMP).contains(&pot.wet) && pot.mix == crate::soils::Mix::of(Earth::Compost, 0.0), "{} {}", pot.wet, p.hint);
    assert!((p.stock.litres(Earth::Compost) - (10.0 - needs)).abs() < 1e-3, "and only once");
    assert!(age(&p).zip(was).is_some_and(|(now, was)| (now - was).abs() < 0.01));
    // The same from a friend's seat; and not if it does not need it.
    p.pots[0].wet = 1.25;
    for _ in 0..2 {
        p.done_by(1, crate::coop::Act::Renew { id, earth: Earth::Compost }, h, l);
    }
    assert!(!p.pots[0].soggy() && (p.stock.litres(Earth::Compost) - (10.0 - needs * 2.0)).abs() < 1e-3);
}

/// A jump goes up and comes down where it began, and not through what is over one's head or in the way.
#[test]
fn whoever_jumps_comes_down_again() {
    let (h, l) = world();
    for (site, feet) in [(Site::House, Play::garden_house(h, l).feet), (Site::Cabin, Play::new(h, l).feet)] {
        let mut p = if site == Site::House { Play::garden_house(h, l) } else { Play::new(h, l) };
        p.feet = feet.with_y(h.ground(feet));
        // (Whatever they stand too close to makes room first.)
        go(&mut p, Wish::default(), 5);
        let from = p.feet;
        let mut top = 0.0_f32;
        go(&mut p, Wish { jump: true, ..Default::default() }, 1);
        for _ in 0..60 {
            // (Pressed again in the air it does nothing.)
            let again = top > 0.2 && p.feet.y > from.y + 0.2;
            go(&mut p, Wish { jump: again, ..Default::default() }, 1);
            top = top.max(p.feet.y - from.y);
            assert!(p.feet.y >= from.y && p.cast(h, p.eye(), Vec3::Y, 0.05).is_none());
        }
        assert!((0.3..0.55).contains(&top) && p.feet.distance(from) < 1e-4, "{site:?} {top} {}", p.feet);
    }
    // Run at a wall, and jumping all the time, nobody gets through it or onto anything.
    let mut p = Play::garden_house(h, l);
    for i in 0..1500 {
        p.yaw = i as f32 * 0.004;
        go(&mut p, Wish { jump: true, hurry: true, walk: Vec2::Y, ..Default::default() }, 1);
        assert!(h.solids.iter().all(|s| s.flat || s.hi.y < p.feet.y + STEP || s.lo.y > p.feet.y + HEAD || push_out(Vec2::new(p.feet.x, p.feet.z), BODY - 0.05, s.lo, s.hi).is_none()), "{i} {}", p.feet);
    }
}

/// What stands by a fire dries sooner: the nearer the sooner, and only while it burns.
#[test]
fn a_fire_dries_what_stands_near_it() {
    let (h, l) = world();
    let mut p = Play::new(h, l);
    let fire = Fitting::WoodStove.at().with_y(0.0);
    let mut stand = |away: f32| {
        let pot = Pot { soil: 1.0, wet: 0.9, light: 0.5, plant: Some(Plant::new(Species::Basil, 0.5, 1)), ..p.fresh(PotKind::Terracotta, fire + Vec3::X * away) };
        let id = pot.id;
        p.pots.push(pot);
        id
    };
    let [by, near, far] = [0.8, 1.6, 4.0].map(&mut stand);
    let dried = |p: &mut Play| {
        for pot in &mut p.pots {
            pot.wet = 0.9;
        }
        p.grow(0.2);
        [by, near, far].map(|id| 0.9 - p.pot(id).expect("it").wet)
    };
    p.on.clear();
    let cold = dried(&mut p);
    assert!((cold[0] - cold[2]).abs() < 1e-5 && p.pot(by).is_some_and(|x| p.wrong_with(x).is_empty()));
    p.on.push(Fitting::WoodStove);
    let warm = dried(&mut p);
    assert!(warm[0] > cold[0] * 2.5 && warm[1] > cold[1] * 1.2 && warm[0] > warm[1] && warm[2] < cold[2] * 1.1, "{cold:?} {warm:?}");
    assert!(p.pot(by).is_some_and(|x| p.wrong_with(x).iter().any(|t| t.contains("FIRE"))));
}

/// Somebody who leans against a shelf while the game is kept finds it standing there again, with all that is in it.
#[test]
fn a_shelf_one_stands_against_is_still_there_after_loading() {
    let (h, l) = world();
    let mut tried = 0;
    for kind in ShelfKind::ALL.into_iter().filter(|k| k.hull(Vec3::ZERO, 0).0.y < 0.2) {
        let mut p = Play::bare();
        p.stock = Stock::plenty();
        // Wherever it fits with room before it.
        let places = (0..40).flat_map(|x| (0..40).map(move |z| Vec3::new(1.0 + x as f32 * 0.35, 0.0, 1.0 + z as f32 * 0.7))).flat_map(|at| [at, at.with_y(LOW)]);
        p.feet = Vec3::new(0.0, 0.0, -50.0);
        let Some(at) = places.into_iter().find_map(|at| p.shelf_fits(kind, at, 0, h).ok().filter(|to| to.distance(at) < 0.02)) else { continue };
        let shelf = Shelf { id: 900, kind, at, turn: 0, tank: 0.7 };
        assert!(p.stand_shelf(shelf.clone(), h));
        // As near as walking lets one come.
        let (lo, hi) = shelf.hull();
        p.feet = Vec3::new((lo.x + hi.x) * 0.5, at.y, hi.z + BODY + 1e-4);
        if h.ground(p.feet) != at.y {
            continue;
        }
        for site in shelf.sites() {
            let mut cup = p.fresh(PotKind::Cup, site);
            cup.plant = Some(Plant::new(Species::Basil, 0.5, 4));
            p.pots.push(cup);
        }
        tried += 1;
        let q = Play::load(&p.save(), h, l).expect("a house");
        assert_eq!((q.shelves.len(), q.pots.len()), (1, p.pots.len()), "{kind:?}");
        assert!(q.feet.distance(p.feet) < 0.01, "{kind:?}: {} {}", q.feet, p.feet);
    }
    assert!(tried > 3, "{tried}");
}

/// What is said of a cup whose water system is gone is not said of the pot before it.
#[test]
fn what_belonged_to_something_lost_goes_with_it() {
    let (h, l) = world();
    let mut p = Play::garden_house(h, l);
    p.pots.truncate(1);
    p.pots[0].plant = Some(Plant::new(Species::Mint, 0.5, 4));
    let mut cup = p.fresh(PotKind::Cup, Vec3::new(5.0, 0.5, 5.0));
    cup.plant = Some(Plant { sick: Some(Sick::new(Ail::Mealybugs)), ..Plant::new(Species::Basil, 0.5, 4) });
    cup.turn = 2.0;
    let turn = p.pots[0].turn;
    p.pots.push(cup);
    let q = Play::load(&p.save(), h, l).expect("a house");
    assert_eq!(q.pots.len(), 1);
    assert!(q.pots[0].plant.as_ref().is_some_and(|x| x.sick.is_none()) && (q.pots[0].turn - turn).abs() < 0.01, "{:?}", q.pots[0]);
}

/// In Creative one sleeps at any hour, and so do guests.
#[test]
fn a_guest_sleeps_by_day_in_creative_too() {
    let (h, l) = world();
    let (lo, hi) = h.beds[0];
    let at = ((lo + hi) * 0.5).with_y(h.ground((lo + hi) * 0.5));
    for (mode, sleeps) in [(Mode::Creative, true), (Mode::Story, false)] {
        let mut p = Play::garden_house(h, l).in_mode(mode);
        p.time = 2.5;
        p.done_by(1, crate::coop::Act::Sleep { at }, h, l);
        assert_eq!(p.night.is_some(), sleeps, "{mode:?}");
    }
}

/// Also one in the very middle of a round bed, where its slices meet.
#[test]
fn a_round_bed_stays_while_something_grows_in_it() {
    let (h, l) = world();
    for (turn, kind) in [(0, PotKind::Tree), (1, PotKind::Tree), (0, PotKind::Ground)] {
        let mut p = Play::bare();
        let bed = ShelfKind::by_id("bed-stone-wide-low").expect("it");
        p.shelves.push(Shelf { id: 9, kind: bed, at: Vec3::new(12.0, LOW, 17.0), turn, tank: 0.0 });
        p.rebuild();
        let soil = p.shelves[0].soil().expect("soil");
        let at = ((soil.lo + soil.hi) * 0.5).with_y(soil.hi.y);
        let tree = Pot { soil: 1.0, plant: Some(Plant::new(if kind == PotKind::Tree { Species::ALL.into_iter().find(|s| s.is_tree()).expect("a tree") } else { Species::Mint }, 0.6, 1)), ..p.fresh(kind, at) };
        p.stand(tree, h, l);
        assert!(p.in_use(&p.shelves[0]) && p.take_down_one(9, h).is_none(), "{kind:?} {turn}");
    }
}

/// Undoing puts a pot back where it was or not at all, and it can be tried again.
#[test]
fn undoing_waits_until_there_is_room_again() {
    let (h, l) = world();
    let mut p = Play::bare();
    let at = Vec3::new(8.0, LOW, 17.0);
    let pot = p.fresh(PotKind::Terracotta, at);
    p.stand(pot, h, l);
    look_from(&mut p, at + Vec3::Z * 1.3, at + Vec3::Y * 0.05);
    go(&mut p, with(Tool::Hands), 1);
    go(&mut p, Wish { remove: true, ..Default::default() }, 1);
    assert!(p.pots.is_empty());
    // A bed is put up whose edge comes over the place.
    let bed = ShelfKind::by_id("bed-stone-wide-low").expect("it");
    let size = bed.def().size;
    p.feet = at + Vec3::Z * 3.0;
    let shelf = Shelf { id: 900, kind: bed, at: at + Vec3::new(size.x * 0.5 - 0.3, 0.0, -size.z * 0.5), turn: 0, tank: 0.0 };
    assert!(p.stand_shelf(shelf, h));
    go(&mut p, Wish { undo: true, ..Default::default() }, 1);
    let inside = p.pots.iter().any(|x| p.solids(h).any(|s| !s.flat && push_out(Vec2::new(x.at.x, x.at.z), 0.05, s.lo, s.hi).is_some() && s.lo.y < x.at.y + 0.05 && s.hi.y > x.at.y + 0.02));
    assert!(!inside, "a pot in the wall of a bed");
    // It is taken away again, and now it can be.
    assert!(p.take_down_one(900, h).is_some());
    go(&mut p, Wish { undo: true, ..Default::default() }, 1);
    assert!(p.pots.iter().any(|x| x.at.distance(at) < 0.05), "it is not lost");
}

/// A plant that was cleared away is not lost because its pot was in the hand when it was asked for.
#[test]
fn a_plant_comes_back_once_its_pot_stands_again() {
    let (h, l) = world();
    let mut p = Play::bare();
    let at = Vec3::new(8.0, LOW, 17.0);
    let grown = Pot { soil: 1.0, plant: Some(Plant::new(Species::Mint, 1.0, 1)), ..p.fresh(PotKind::Terracotta, at) };
    p.stand(grown, h, l);
    look_from(&mut p, at + Vec3::Z * 1.3, at + Vec3::Y * 0.05);
    go(&mut p, with(Tool::Hands), 1);
    go(&mut p, Wish { remove: true, ..Default::default() }, 1);
    go(&mut p, HOLD, 1);
    assert!(p.carried.is_some(), "{}", p.hint);
    go(&mut p, Wish { undo: true, ..Default::default() }, 1);
    go(&mut p, HOLD, 1);
    assert!(p.carried.is_none(), "{}", p.hint);
    go(&mut p, Wish { undo: true, ..Default::default() }, 1);
    assert!(p.pots[0].plant.is_some());
}

/// The lowest board of the iron shelf is nearly as low as the lawn, and pots stand on it all the same.
#[test]
fn pots_stand_on_the_lowest_board_in_the_yard() {
    let (h, _) = world();
    let mut p = Play::bare();
    p.feet = Vec3::new(8.0, LOW, 20.0);
    let shelf = Shelf { id: 900, kind: ShelfKind::GardenIron, at: Vec3::new(8.0, LOW, 17.0), turn: 0, tank: 0.0 };
    assert!(p.stand_shelf(shelf.clone(), h));
    let board = shelf.solids().filter(|s| s.hi.y < 0.1).max_by(|a, b| a.hi.y.total_cmp(&b.hi.y)).expect("a low board");
    let middle = ((board.lo + board.hi) * 0.5).with_y(board.hi.y);
    let to = p.fits(PotKind::Terracotta, middle, h);
    assert!(to.is_ok_and(|to| to.distance(middle) < 0.05), "{middle} {to:?}");
    look_from(&mut p, Vec3::new(8.0, LOW, 18.4), middle);
    for snap in [false, true] {
        go(&mut p, Wish { snap, ..with(Tool::Pots) }, 1);
        assert!(p.ghost.is_some_and(|g| g.fits && (g.at.y - board.hi.y).abs() < 0.01), "{snap} {:?} {}", p.ghost, p.hint);
    }
}

/// Time goes on while flowers are pollinated, and they may be over when it is done. It counts all the same.
#[test]
fn pollen_counts_if_the_plant_ripened_meanwhile() {
    let (h, l) = world();
    let mut p = Play::bare();
    let species = Species::Tomato;
    p.games = true;
    let pot = Pot { soil: 1.0, plant: Some(Plant::new(species, 0.9, 1)), ..p.fresh(PotKind::Terracotta, Vec3::new(8.0, LOW, 17.0)) };
    let id = pot.id;
    p.stand(pot, h, l);
    assert!(p.begin_pollen(id));
    p.pots[0].plant.as_mut().expect("it").age = 1.0;
    p.pollinate(id, 3);
    assert_eq!(p.pots[0].plant.as_ref().expect("it").pollen, 3);
}

/// Water flies far. Hands do not reach as far as it.
#[test]
fn only_water_reaches_across_the_yard() {
    let mut p = in_the_yard();
    p.feet.z += 3.0;
    look_at(&mut p, Vec3::new(3.6, LOW + 0.1, 17.0));
    go(&mut p, Wish::default(), 1);
    assert!(p.aim.is_some(), "it can be watered");
    go(&mut p, Wish { remove: true, ..Default::default() }, 1);
    assert!(p.pots.iter().all(|x| x.plant.is_some()) && p.removal().is_none());
}

/// There is never more picked than can be kept.
#[test]
fn what_is_picked_is_kept_as_it_is_counted() {
    let (h, l) = world();
    let mut p = Play::bare();
    *p.stock.goods_of(Species::Tomato) = crate::stock::MOST_KEPT;
    let at = Vec3::new(8.0, LOW, 17.0);
    let ripe = Pot { soil: 1.0, plant: Some(Plant::new(Species::Tomato, 1.0, 1)), ..p.fresh(PotKind::Terracotta, at) };
    p.stand(ripe, h, l);
    look_from(&mut p, at + Vec3::Z * 1.3, at + Vec3::Y * 0.05);
    go(&mut p, Wish { harvest: true, ..with(Tool::Hands) }, 1);
    let q = Play::load(&p.save(), h, l).expect("a house");
    assert_eq!(q.stock.goods, p.stock.goods);
}
