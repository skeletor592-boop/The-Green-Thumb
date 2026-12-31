//! A host and a guest play a keeper to the end over real sockets.

use bevy::prelude::*;
use oz_arcade::{
    pair::{Pair, once},
    room::Room,
    save::Profile,
};
use reflex::{
    GAME,
    hall::{Mode, Plan, Stage},
    round::{self, Round},
};

#[test]
fn two_machines_put_out_the_same_keeper() {
    let mut pair = Pair::new(&GAME, |w| {
        w.insert_resource(Plan { mode: Mode::Practice, keeper: 0, act: 0, hard: 1 });
        w.insert_resource(Round { bot: Some(default()), ..default() });
    });
    // Each sees the other where they are, and the same keeper with the same life.
    pair.until(2000, |w| once(w, round::run), |p| p.host.resource::<Round>().hall.stage == Stage::Keeper && p.host.resource::<Round>().hall.boss.phase == 1);
    let (h, g) = (pair.host.resource::<Round>(), pair.guest.resource::<Round>());
    assert_eq!(h.others.len(), 1);
    assert_eq!(g.others.len(), 1);
    assert!(h.others[0].1.at.distance(g.me.at) < 3.0 && g.others[0].1.at.distance(h.me.at) < 3.0);
    assert!((h.now - g.now).abs() < 12.0, "{} {}", h.now, g.now);
    assert!(g.me.parries > 0, "the guest plays too");
    pair.until(9000, |w| once(w, round::run), |p| [&p.host, &p.guest].iter().all(|w| !w.resource::<Room>().playing()));
    for w in [&pair.host, &pair.guest] {
        let last = w.resource::<Round>().last.clone().unwrap();
        assert!(last.won && last.parries > 0, "{last:?}");
        assert!(w.resource::<Profile>().has("beat0"));
    }
}
