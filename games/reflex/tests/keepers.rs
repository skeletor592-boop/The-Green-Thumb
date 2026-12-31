//! A bot against all of it, without a window.

use bevy::prelude::*;
use reflex::{
    hall::{Body, Host, Mode, News, Plan, Stage, heard},
    plays::plays,
    warden::{Bot, Warden},
};

struct Told {
    won: bool,
    seconds: f32,
    hits: u32,
    parries: u32,
    phases: u8,
}

fn fight(plan: Plan, players: u8, limit: f32, seed: u64) -> Told {
    let mut host = Host::new(plan, seed);
    let practice = plan.mode == Mode::Practice;
    let mut wardens: Vec<(Warden, Bot)> = (0..players).map(|i| (Warden::new(plan.hard, practice, i, seed + i as u64), Bot::default())).collect();
    let dt = 1.0 / 60.0;
    let (mut t, mut dids, mut phases) = (0.0f32, Vec::new(), 0);
    while t < limit {
        t += dt;
        let steps = t * 60.0;
        let bodies: Vec<Body> = wardens.iter().enumerate().map(|(i, (w, _))| Body { id: i as u8, at: w.at.xz(), up: !w.down }).collect();
        let news = host.step(steps, &bodies, std::mem::take(&mut dids));
        let mut fx = Vec::new();
        for n in &news {
            let now = reflex::hall::clock(host.hall.keeper, steps);
            heard(&mut host.hall, n, now);
            for (i, (w, _)) in wardens.iter_mut().enumerate() {
                w.hear(n, i as u8, &host.hall, &mut fx);
            }
            if let News::Phase(_) = n {
                phases += 1;
            }
        }
        for (i, (w, bot)) in wardens.iter_mut().enumerate() {
            if !w.offer.is_empty() && host.hall.stage == Stage::Quiet {
                w.choose(0);
                dids.push((i as u8, reflex::hall::Did::Chose));
            }
            let hands = bot.hands(w, &host.hall, steps, dt);
            let (did, _) = w.step(&hands, &host.hall, steps, dt);
            assert!(w.at.is_finite() && w.at.xz().length() <= 18.0);
            dids.extend(did.into_iter().map(|d| (i as u8, d)));
        }
        if matches!(host.hall.stage, Stage::Won | Stage::Lost) {
            break;
        }
    }
    Told { won: host.hall.stage == Stage::Won, seconds: t, hits: wardens.iter().map(|w| w.0.hurts).sum(), parries: wardens.iter().map(|w| w.0.parries).sum(), phases }
}

#[test]
fn every_keeper_falls_to_a_bot_with_no_panes() {
    let mut bad = Vec::new();
    for (k, p) in plays().iter().enumerate() {
        let told = fight(Plan { mode: Mode::Practice, keeper: k as u8, act: 0, hard: 1 }, 1, 420.0, 5);
        println!("{:14} {} in {:5.0} s, {} parries, {} hits taken, {} phases", p.name, if told.won { "falls" } else { "STANDS" }, told.seconds, told.parries, told.hits, told.phases);
        if !told.won || told.phases != 3 {
            bad.push(p.name);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn four_play_an_act_from_beginning_to_end() {
    let told = fight(Plan { mode: Mode::Lamps, act: 0, keeper: 0, hard: 0 }, 4, 2400.0, 3);
    println!("an act: {} in {:.0} s, {} hits", told.won, told.seconds, told.hits);
    assert!(told.seconds < 2399.0, "it goes on for ever");
}
