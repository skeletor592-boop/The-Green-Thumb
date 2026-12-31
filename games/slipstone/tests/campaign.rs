//! Every campaign level is driven through the real physics by the pilot.

use bevy::prelude::*;
use slipstone::{campaign, level::{Kind, turn}, physics::{Course, DT, Drive, Event, Runner, World, clock}, pilot};

#[test]
fn every_level_can_be_finished_and_the_times_are_right() {
    let only = std::env::var("LEVEL").ok();
    let mut wrong = Vec::new();
    let mut times = Vec::new();
    for (i, entry) in campaign::all().iter().chain(campaign::bonus()).enumerate() {
        if only.as_ref().is_some_and(|o| !entry.level.name.contains(o.as_str())) {
            continue;
        }
        let course = Course::new(&entry.level);
        match pilot::best(&course, &entry.route) {
            Some((run, nerve)) => {
                let ms = run.ms.unwrap();
                times.push(ms);
                println!("{:2} {:<16} {} nerve {nerve:.2} falls {}", i + 1, entry.level.name, clock(ms), run.falls);
                if run.falls > 0 {
                    wrong.push(format!("{}: fell, last at {}", entry.level.name, run.last));
                } else if ms.abs_diff(entry.level.par) > 30 {
                    wrong.push(format!("{}: takes {ms}, the table says {}", entry.level.name, entry.level.par));
                }
            }
            None => {
                times.push(0);
                for nerve in [0.8, 1.0, 1.2] {
                    let run = pilot::drive(&course, &entry.route, nerve, 150.0);
                    let way = entry.route.get(run.reached);
                    println!("{:2} {:<16} FAILED nerve {nerve} falls {} reached {}/{} at {} gems {}/{} wanted {way:?}", i + 1, entry.level.name, run.falls, run.reached, entry.route.len(), run.last, run.gems, course.gems);
                }
                wrong.push(format!("{}: never finished", entry.level.name));
            }
        }
    }
    println!("{times:?}");
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// The camera looks along the start and the checkpoints, so they have to face the way on.
#[test]
fn starts_and_checkpoints_face_the_way_on_and_are_safe_to_come_back_to() {
    let mut wrong = Vec::new();
    for entry in campaign::all().iter().chain(campaign::bonus()) {
        let course = Course::new(&entry.level);
        let Some((_, nerve)) = pilot::best(&course, &entry.route) else { continue };
        let (mut world, mut me) = (World::default(), Runner::new(&course));
        let mut hand = pilot::Pilot::new(&entry.route, nerve);
        let mut events = Vec::new();
        // Where each place is left from, until the marble is far enough away to tell which way.
        let mut left = vec![("start".to_string(), me.pos, course.start.1)];
        for _ in 0..150 * 120 {
            hand.hear(me.pos, &events);
            let drive = hand.drive(&course, &world, &me);
            events.clear();
            me.step(&course, &mut world, drive, &mut events);
            world.advance();
            for e in &events {
                // (Flown past and come back to says nothing.)
                if let Event::Check { piece, .. } = e
                    && me.vel.dot(turn(course.piece(*piece).rot) * Vec3::NEG_Z) > 0.0
                {
                    left.push((format!("checkpoint {piece}"), me.pos, course.piece(*piece).rot));
                }
            }
            left.retain(|(what, from, rot)| {
                let gone = (me.pos - from) * Vec3::new(1.0, 0.0, 1.0);
                if gone.length() < if what == "start" { 5.0 } else { 12.0 } {
                    return true;
                }
                let k = gone.normalize().dot(turn(*rot) * Vec3::NEG_Z);
                // (The quarry starts looking into its pit, which is where the goal is; in the circus
                // the pilot flies too far and rolls back.)
                let known = [("THE QUARRY", "start"), ("CANNON CIRCUS", "checkpoint 13")].contains(&(entry.level.name.as_str(), what.as_str()));
                if k < 0.3 && !known {
                    wrong.push(format!("{}: {what} looks {:.0} degrees away from the way on", entry.level.name, k.acos().to_degrees()));
                }
                false
            });
            if me.finished.is_some() {
                break;
            }
        }
        for (i, _) in entry.level.pieces.iter().enumerate().filter(|(_, p)| p.kind == Kind::Check) {
            let (mut world, mut me) = (World::default(), Runner::new(&course));
            me.check = Some(i);
            me.respawn(&course);
            for _ in 0..(4.0 / DT) as u32 {
                me.step(&course, &mut world, Drive::default(), &mut Vec::new());
                world.advance();
            }
            if me.falls > 0 {
                wrong.push(format!("{}: checkpoint {i} drops the marble", entry.level.name));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Hands that know nothing, on every map: nothing may break, whatever they do.
#[test]
fn wild_steering_breaks_nothing() {
    let maps: Vec<_> = campaign::all().iter().chain(campaign::bonus()).collect();
    std::thread::scope(|s| {
        for (n, maps) in maps.chunks(maps.len().div_ceil(4)).enumerate() {
            s.spawn(move || {
                let mut dice = 99 + n as u32;
                let mut roll = |most: u32| {
                    dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (dice >> 16) % most
                };
                for entry in maps {
                    let course = Course::new(&entry.level);
                    let (mut world, mut me) = (World::default(), Runner::new(&course));
                    let mut drive = Drive::default();
                    for tick in 0..60 * 120 {
                        if tick % 30 == 0 {
                            // Mostly onward, so as to see more than the start.
                            let a = if roll(3) > 0 { me.vel.z.atan2(me.vel.x) } else { roll(628) as f32 * 0.01 };
                            drive = Drive { dir: Vec2::new(a.cos(), a.sin()), jump: roll(4) == 0, power: roll(5) == 0 };
                        }
                        let before = me.pos;
                        let cuts = me.cuts;
                        me.step(&course, &mut world, drive, &mut Vec::new());
                        world.advance();
                        assert!(me.pos.is_finite() && me.vel.is_finite() && me.spin.is_finite() && me.rot.is_finite(), "{}: lost at {before} on tick {tick}", entry.level.name);
                        assert!(me.cuts != cuts || me.pos.distance(before) < 2.5, "{}: leapt from {before} to {} on tick {tick}", entry.level.name, me.pos);
                        if me.finished.is_some() {
                            break;
                        }
                    }
                }
            });
        }
    });
}
