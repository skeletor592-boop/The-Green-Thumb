//! Playing by the rules, without a picture.

use super::*;
use crate::testing::{home, look_at};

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
const HOLD: Wish = Wish { using: true, used: true, turn: Vec2::ZERO, walk: Vec2::ZERO, hurry: false, crouch: false, pick: None, kind_by: 0, snap: false, harvest: false, remove: false, undo: false, lamp: false, faster: false, sleep: false };

#[test]
fn from_an_empty_table_to_ripe_tomatoes() {
    let (h, l) = world();
    let mut p = Play::new(h, l);
    let spot = Vec3::new(8.7, 0.86, 3.2);
    p.feet = Vec3::new(8.8, 0.0, 2.1);
    look_at(&mut p, spot);
    go(&mut p, with(Tool::Pots), 1);
    assert!(p.ghost.is_some_and(|g| g.fits), "{}", p.hint);
    go(&mut p, HOLD, 1);
    let id = p.pots.last().expect("a pot").id;
    assert_eq!(p.pots.len(), 4);
    // Soil first, then a seed: not the other way round.
    go(&mut p, Wish { pick: Some(Pick { tool: Tool::Seeds, kind: None }), kind_by: 1, ..Default::default() }, 1);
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
    }
    let plant = p.pot(id).expect("it").plant.clone().expect("alive");
    assert!(plant.age >= 1.0 && plant.health > 0.9 && !plant.dead, "{plant:?} in light {}", p.pot(id).expect("it").light);
    go(&mut p, Wish { harvest: true, ..Default::default() }, 1);
    assert_eq!((p.harvests, p.pot(id).expect("it").plant.as_ref().map(|x| x.age < 0.8)), (1, Some(true)));
}

#[test]
fn a_forgotten_plant_wilts_and_dies_and_a_dark_one_is_drawn_out() {
    let (h, l) = world();
    let mut p = Play::new(h, l);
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

#[test]
fn pots_are_carried_with_all_that_is_in_them() {
    let (h, l) = world();
    let mut p = Play::new(h, l);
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
        let rest = Play { pots: p.pots.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| x.clone()).collect(), ..Play::new(h, l) };
        assert!(rest.fits(pot.kind, pot.at, h).is_ok_and(|to| to.distance(pot.at) < 0.05), "{pot:?}");
    }
    assert!(p.fits(PotKind::Stone, Vec3::new(4.0, 0.0, 4.3), h).is_err_and(|why| why.contains("DOORWAY")));
}

#[test]
fn a_save_comes_back_as_it_was() {
    let (h, l) = world();
    let mut p = Play::new(h, l);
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
    let mut p = Play::new(h, l);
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
    let p = Play::new(h, l);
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
    let mut p = Play::new(h, l);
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
    let mut p = Play::new(h, l);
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
