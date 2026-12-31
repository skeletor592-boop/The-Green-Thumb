//! Bots fly every sky.

use starbreak::{battle::{Mode, Plan, Stage}, pilot::Solo};

fn fly(plan: Plan, ships: &[u8], seed: u64, most: f32, safe: bool) -> Solo {
    let mut s = Solo::new(plan, ships, seed);
    let (mut hurts, mut lines) = (0, Vec::new());
    while !s.over() && s.t < most {
        s.step(1.0 / 60.0);
        for f in &s.fx {
            if *f == starbreak::pilot::Fx::Hurt { hurts += 1; }
        }
        for n in &s.news {
            use starbreak::battle::News::*;
            match n {
                Sky(n) => lines.push(format!("\n  {:.0}s sky {n}: hurts {hurts}, kills {} score {} |", s.t, s.battle.kills, s.pilots[0].score)),
                Wave(_) | Turned(_) => lines.push(format!("{:.0}", s.t)),
                Boss(k) => lines.push(format!("{:.0} {}", s.t, starbreak::book::BOSSES[*k as usize].name)),
                BossBroke(..) => lines.push(format!("{:.0} broke", s.t)),
                _ => {}
            }
        }
        if safe {
            for p in &mut s.pilots { if p.hull < 3 { p.hull = 3; } }
        }
    }
    println!("{plan:?} {} ships: {:?} at {:.0} s, {hurts} hurts, fits {:?}{}", ships.len(), s.battle.stage, s.t, s.pilots[0].fits, lines.join(" "));
    s
}

#[test]
fn a_bot_flies_the_whole_way() {
    let s = fly(Plan { mode: Mode::Way, sky: 0, hard: 1 }, &[0], 5, 1800.0, true);
    assert_eq!(s.battle.stage, Stage::Won);
}

#[test]
fn four_break_every_boss() {
    let s = fly(Plan { mode: Mode::Bosses, sky: 0, hard: 1 }, &[0, 1, 2, 3], 6, 1500.0, true);
    assert_eq!(s.battle.stage, Stage::Won);
}

#[test]
fn an_ordinary_flight_ends_sometime() {
    for seed in 0..4 {
        let s = fly(Plan { mode: Mode::Endless, sky: 0, hard: 2 }, &[seed as u8], seed, 3600.0, false);
        assert_eq!(s.battle.stage, Stage::Lost);
    }
}

/// Flies one ship by a rule of its own, and tells when it was hit.
fn hurts(plan: Plan, seed: u64, most: f32, mut rule: impl FnMut(&starbreak::pilot::Pilot, f32) -> starbreak::pilot::Hands) -> Vec<f32> {
    use starbreak::{battle::{Battle, Seen}, pilot::{Fx, Pilot}};
    let (mut b, mut p, mut dids, mut out) = (Battle::new(plan, seed), Pilot::new(0, 0, seed), Vec::new(), Vec::new());
    let mut t = 0.0;
    while t < most {
        t += 1.0 / 60.0;
        let mut fx = Vec::new();
        for n in b.step(t, &[Seen { id: 0, at: p.at, vel: p.vel }], &[0], std::mem::take(&mut dids)) {
            p.hear(&n, 0, t, &mut fx);
        }
        let hands = rule(&p, t);
        let (more, did) = p.step(&hands, &b, &[], t, 1.0 / 60.0);
        dids.extend(did.into_iter().map(|d| (0, d)));
        if more.contains(&Fx::Hurt) {
            out.push(t);
        }
        p.hull = 4;
    }
    out
}

#[test]
fn one_who_sits_still_is_hit() {
    for hard in 0..3 {
        for sky in [0, 4, 9] {
            let plan = Plan { mode: Mode::Way, sky, hard };
            let still = hurts(plan, 3, 90.0, |_, _| default());
            let circles = hurts(plan, 3, 90.0, |_, t| starbreak::pilot::Hands { step: bevy::math::Vec2::from_angle(t * 1.2), ..default() });
            println!("hard {hard} sky {sky}: still {} hits, first at {:.0} s; in circles {}", still.len(), still[0], circles.len());
            assert!(still.len() >= 3);
        }
    }
}

fn default<T: Default>() -> T {
    T::default()
}
