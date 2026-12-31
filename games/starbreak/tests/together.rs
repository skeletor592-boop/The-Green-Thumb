//! A host and a guest fly the same sky over real sockets.

use bevy::prelude::*;
use oz_arcade::{
    pair::{Pair, once},
    room::Room,
    save::Profile,
};
use starbreak::{
    GAME,
    battle::{Mode, Plan, Stage},
    pilot::Bot,
    round::{self, Round},
};

fn play(plan: Plan) -> Pair {
    let mut pair = Pair::new(&GAME, |w| {
        w.insert_resource(plan);
        w.insert_resource(Round { bot: Some(Bot::new(3)), ..default() });
    });
    pair.until(1500, |w| once(w, round::run), |p| p.host.resource::<Round>().t > 12.0 && p.guest.resource::<Round>().t > 12.0);
    pair
}

#[test]
fn both_see_and_shoot_the_same_foes() {
    let mut pair = play(Plan { mode: Mode::Way, sky: 0, hard: 1 });
    pair.until(1200, |w| once(w, round::run), |p| [&p.host, &p.guest].iter().all(|w| w.resource::<Round>().me.kills > 0));
    let (h, g) = (pair.host.resource::<Round>(), pair.guest.resource::<Round>());
    assert_eq!((h.others.len(), g.others.len()), (1, 1));
    assert!(h.others[0].1.at.distance(g.me.at) < 8.0, "the guest is where the host sees it");
    assert_eq!(h.battle.seed, g.battle.seed);
    // The same foes, in the same places.
    let mut shared = 0;
    for f in &g.battle.foes {
        if let Some(o) = h.battle.foes.iter().find(|o| o.id == f.id) {
            assert_eq!(o.at(h.t), f.at(h.t));
            shared += 1;
        }
    }
    assert!(shared > 0 || h.battle.foes.is_empty() || g.battle.foes.is_empty());
}

#[test]
fn a_friend_picks_up_the_pod_and_both_are_lost_in_the_end() {
    let mut pair = play(Plan { mode: Mode::Way, sky: 0, hard: 1 });
    // The guest is shot down; the host's bot flies to the pod.
    {
        let mut r = pair.guest.resource_mut::<Round>();
        (r.me.hull, r.me.guard, r.me.at) = (1, 0.0, Vec2::ZERO);
        r.bot = None;
    }
    // (It sits still until something hits it.)
    pair.until(6000, |w| once(w, round::run), |p| p.guest.resource::<Round>().me.down.is_some());
    pair.until(300, |w| once(w, round::run), |p| !p.host.resource::<Round>().battle.down.is_empty());
    pair.until(2400, |w| once(w, round::run), |p| p.guest.resource::<Round>().me.live() && p.host.resource::<Round>().battle.down.is_empty());
    assert!(pair.guest.resource::<Round>().me.hull > 0);
    // Nobody flies any more: both sit still until it is over.
    for w in [&mut pair.host, &mut pair.guest] {
        let mut r = w.resource_mut::<Round>();
        r.bot = None;
        r.me.hull = 1;
    }
    pair.until(9000, |w| once(w, round::run), |p| [&p.host, &p.guest].iter().all(|w| !w.resource::<Room>().playing()));
    for w in [&pair.host, &pair.guest] {
        let r = w.resource::<Round>();
        assert_eq!(r.battle.stage, Stage::Lost);
        assert_eq!(r.last.clone().unwrap().rows.len(), 2);
        assert!(w.resource::<Profile>().has("best01"));
    }
}

#[test]
fn a_boss_breaks_for_both() {
    let mut pair = Pair::new(&GAME, |w| {
        w.insert_resource(Plan { mode: Mode::Bosses, sky: 0, hard: 0 });
        w.insert_resource(Round { bot: Some(Bot::new(3)), ..default() });
    });
    pair.until(12_000, |w| once(w, round::run), |p| [&p.host, &p.guest].iter().all(|w| w.resource::<Round>().broken > 0));
    assert!([&pair.host, &pair.guest].iter().all(|w| w.resource::<Profile>().get("bosses") > 0));
}
