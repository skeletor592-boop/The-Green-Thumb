//! A house under load: somebody who presses everything for a long time, and houses full of plants.

use super::*;
use crate::{shape::Dice, testing::home};
use std::time::{Duration, Instant};

const FRAME: f32 = 1.0 / 60.0;

fn world() -> (&'static House, &'static Light) {
    (&home().house, &home().light)
}

/// Whatever somebody could do who never thinks about it.
pub(crate) fn anything(d: &mut Dice) -> Wish {
    let mut w = Wish { turn: Vec2::new(d.roll() * 0.3 - 0.15, d.roll() * 0.14 - 0.07), walk: Vec2::new(d.roll() - 0.5, d.roll() * 1.6 - 0.5), using: d.roll() > 0.4, used: d.roll() > 0.85, snap: d.roll() > 0.5, ..Default::default() };
    if d.roll() > 0.97 {
        let tool = Tool::ALL[(d.roll() * Tool::ALL.len() as f32) as usize % Tool::ALL.len()];
        w.pick = Some(Pick { tool, kind: (d.roll() > 0.3).then(|| (d.roll() * 400.0) as usize) });
    }
    if d.roll() > 0.99 {
        w.to_box = Some((d.roll() * BOXES as f32) as usize % BOXES);
    }
    (w.remove, w.undo, w.harvest, w.lamp, w.faster) = (d.roll() > 0.992, d.roll() > 0.98, d.roll() > 0.97, d.roll() > 0.998, d.roll() > 0.999);
    (w.rotate, w.jump, w.crouch, w.hurry) = (d.roll() > 0.97, d.roll() > 0.99, d.roll() > 0.9, d.roll() > 0.5);
    w
}

/// What has to be so, whatever was done. `pots` are as many as there ever were of them.
fn sound(p: &Play, pots: u32, seed: u32, frame: usize) {
    let said = || format!("seed {seed}, frame {frame}");
    assert!(p.feet.is_finite() && p.yaw.is_finite() && p.time.is_finite(), "{}: {:?}", said(), p.feet);
    assert!((0.0..=1.0).contains(&p.can) && p.stock.money < 1_000_000, "{}: can {}", said(), p.can);
    let mut ids: Vec<u32> = p.pots.iter().map(|x| x.id).chain(p.carried.iter().map(|c| c.pot.id)).chain(p.shelves.iter().map(|s| s.id)).collect();
    let many = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), many, "{}: one number twice", said());
    for x in &p.pots {
        assert!(x.at.is_finite() && (0.0..=1.0).contains(&x.soil) && (0.0..=BRIMFUL).contains(&x.wet) && x.light.is_finite(), "{}: {x:?}", said());
        assert!(x.plant.as_ref().is_none_or(|g| (0.0..=1.0).contains(&g.age) && (0.0..=1.0).contains(&g.health)), "{}: {x:?}", said());
    }
    let stand = p.pots.iter().chain(p.carried.iter().map(|c| &c.pot)).filter(|x| PotKind::ALL.contains(&x.kind) && x.kind != PotKind::Ball).count() as u32;
    let kept: u32 = PotKind::ALL.iter().map(|k| p.stock.count(Item::Pot(*k))).sum();
    assert_eq!(stand + kept, pots, "{}: pots came or went", said());
}

#[test]
fn whoever_presses_everything_breaks_nothing() {
    let (h, l) = world();
    let long = std::env::var("SILL_SOAK").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    for seed in 0..6 * long {
        let mut d = Dice::new(seed);
        let mut p = Play::garden_house(h, l);
        p.stock = Stock::plenty();
        p.games = seed % 2 == 0;
        for i in 0..Species::ALL.len() {
            p.stock.add(Item::Cutting(Species::ALL[i]), 2);
        }
        let count = |p: &Play| p.pots.iter().filter(|x| PotKind::ALL.contains(&x.kind)).count() as u32 + PotKind::ALL.iter().map(|k| p.stock.count(Item::Pot(*k))).sum::<u32>();
        let pots = count(&p);
        for frame in 0..60 * 60 * 4 {
            p.step(&anything(&mut d), h, l, FRAME);
            sound(&p, pots, seed, frame);
            if frame % 3000 == 0 {
                // Somewhere else, and the evening does not stop them.
                let at = [Vec3::new(8.6, 0.0, 1.9), Vec3::new(3.5, LOW, 18.0), Vec3::new(3.0, 0.0, 3.6), Vec3::new(9.0, 0.0, 7.0)][(d.roll() * 4.0) as usize % 4];
                (p.feet, p.night) = (at, None);
                if p.hour() > 20.0 || p.hour() < 6.0 {
                    p.time = p.time.floor() + 1.4;
                }
            }
        }
        // What is kept is what there was.
        let text = p.save();
        let q = Play::load(&text, h, l).expect("a house");
        let all = |p: &Play| {
            let mut all: Vec<String> = p.pots.iter().map(|x| format!("{:?} {:?}", x.kind, x.plant.as_ref().map(|g| (g.species, g.seed, g.dead)))).collect();
            all.sort();
            all
        };
        assert_eq!(all(&q).len(), text.lines().filter(|l| l.starts_with("pot=")).count(), "seed {seed}");
        let again = Play::load(&q.save(), h, l).expect("a house");
        assert_eq!(all(&q), all(&again), "seed {seed}");
        println!("seed {seed}: {} pots, {} shelves, day {}", p.pots.len(), p.shelves.len(), p.time);
    }
}

/// A house with so many plants, on the floor and in the yard.
fn crowded(many: usize) -> Play {
    let mut p = Play::bare();
    p.stock = Stock::plenty();
    let across = (many as f32).sqrt().ceil() as usize;
    for i in 0..many {
        let at = Vec3::new(0.5 + (i % across) as f32 * 0.32, LOW, 14.0 + (i / across) as f32 * 0.32);
        let mut pot = Pot { soil: 1.0, wet: 0.6, light: 0.8, ..p.fresh(PotKind::Terracotta, at) };
        pot.plant = Some(Plant::new(Species::ALL[i % Species::ALL.len()], 0.5, i as u32));
        p.pots.push(pot);
    }
    p.feet = Vec3::new(4.0, LOW, 20.0);
    p
}

/// What the rules cost in a full house. Prints it; the limits are wide, for slow machines.
#[test]
fn a_full_house_is_still_quick() {
    let (h, l) = world();
    for many in [100, 500, 2000] {
        let p = crowded(many);
        for tool in Tool::ALL {
            let mut p = p.clone_for_test();
            let (mut worst, mut all) = (Duration::ZERO, Duration::ZERO);
            p.take(Pick { tool, kind: None });
            (p.pitch, p.yaw) = (-0.6, 0.3);
            const FRAMES: u32 = 180;
            for _ in 0..FRAMES {
                let began = Instant::now();
                p.step(&Wish { turn: Vec2::new(0.01, 0.0), using: true, snap: true, ..Default::default() }, h, l, FRAME);
                let took = began.elapsed();
                (worst, all) = (worst.max(took), all + took);
            }
            println!("{many:5} {tool:?}: {:?} a frame, worst {worst:?}", all / FRAMES);
            assert!(all / FRAMES < Duration::from_millis(20), "{many} {tool:?}");
        }
        let began = Instant::now();
        let text = p.save();
        let saving = began.elapsed();
        let began = Instant::now();
        let q = Play::load(&text, h, l).expect("a house");
        let loading = began.elapsed();
        let began = Instant::now();
        assert!(Play::glance(&text).is_some_and(|g| g.1.1 == many));
        println!("{many:5} saving {saving:?} ({} KB), loading {loading:?}, {} pots, for the list of saves {:?}", text.len() / 1024, q.pots.len(), began.elapsed());
    }
}

impl Play {
    fn clone_for_test(&self) -> Self {
        let mut p = Play::bare();
        (p.pots, p.stock, p.feet, p.next_id) = (self.pots.clone(), self.stock.clone(), self.feet, self.next_id);
        p
    }
}
