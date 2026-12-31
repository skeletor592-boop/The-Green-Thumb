//! A host and a guest run the same way to the office over real sockets.

use bevy::prelude::*;
use ledge::{
    GAME,
    race::{Mode, Plan},
    round::{self, Round},
    runner::Bot,
};
use oz_arcade::{
    pair::{Pair, once},
    room::Room,
    save::Profile,
};

fn play(mode: Mode) -> Pair {
    let mut pair = Pair::new(&GAME, |w| {
        w.insert_resource(Plan { mode, level: 0 });
        w.insert_resource(Round { bot: Some(Bot::new(3)), ..default() });
    });
    pair.until(900, |w| once(w, round::run), |p| p.host.resource::<Round>().t > 8.0 && p.guest.resource::<Round>().t > 8.0);
    let (h, g) = (pair.host.resource::<Round>(), pair.guest.resource::<Round>());
    assert_eq!(h.way, g.way, "the same roofs for both");
    assert_eq!((h.others.len(), g.others.len()), (1, 1));
    assert!(h.others[0].1.at.distance(g.me.at) < 6.0 && g.others[0].1.at.distance(h.me.at) < 6.0);
    pair
}

#[test]
fn two_machines_race_to_the_same_door() {
    let mut pair = play(Mode::Race);
    pair.until(9000, |w| once(w, round::run), |p| [&p.host, &p.guest].iter().all(|w| !w.resource::<Room>().playing()));
    for w in [&pair.host, &pair.guest] {
        let last = w.resource::<Round>().last.clone().unwrap();
        assert!(last.mine.is_some() && last.rows.len() == 2, "{last:?}");
        assert!(last.rows.iter().all(|r| r.2.is_some()));
        assert!(w.resource::<Profile>().has("time0"));
    }
}

#[test]
fn the_deadline_takes_both_in_the_end() {
    let mut pair = play(Mode::Overtime);
    // They stop running.
    for w in [&mut pair.host, &mut pair.guest] {
        w.resource_mut::<Round>().bot = None;
    }
    pair.until(9000, |w| once(w, round::run), |p| [&p.host, &p.guest].iter().all(|w| !w.resource::<Room>().playing()));
    for w in [&pair.host, &pair.guest] {
        assert!(w.resource::<Round>().last.clone().unwrap().mine.is_some());
    }
}
