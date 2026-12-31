//! Friends over real sockets, on this machine alone, with some of what they say lost.

mod common;

use common::Bot;
use glam::Vec2;
use hush::{
    net::{Door, Knock, Visit},
    sim::{Game, Input, map::Prop, save::Save},
};
use oz_net::rendezvous::Boards;
use std::time::{Duration, Instant};

fn delver(name: &str, level: u32) -> Save {
    let mut save = Save::new(name, 0, 0, 7);
    save.level = level;
    save
}

struct Table {
    door: Door,
    host: Game,
    guests: Vec<(Visit, Option<Game>, Knock)>,
}

impl Table {
    fn set(loss: f32) -> Self {
        let mut door = Door::open(None).expect("a loopback door opens");
        door.simulate_loss(loss);
        Self { door, host: Game::new(delver("HOST", 4)), guests: Vec::new() }
    }
    fn knock(&mut self, save: Save, loss: f32) {
        let mut visit = Visit::knock(&format!("127.0.0.1:{}", self.door.port()), save, Boards(Vec::new())).expect("a socket");
        visit.simulate_loss(loss);
        self.guests.push((visit, None, Knock::Waiting("")));
    }
    /// A sixtieth of a second for everybody, by the clock on the wall.
    fn go(&mut self, host: &Input, guest: &mut dyn FnMut(&mut Game) -> Input) {
        let began = Instant::now();
        self.door.poll(&mut self.host);
        self.door.step(&mut self.host, host);
        self.door.flush();
        self.host.fx.clear();
        for (visit, game, knock) in &mut self.guests {
            let (how, new) = visit.poll();
            *knock = how;
            if let Some(new) = new {
                *game = Some(new);
            }
            if let Some(game) = game {
                let input = if visit.is_ready() { guest(game) } else { Input::default() };
                visit.step(game, &input);
                game.fx.clear();
            }
            visit.flush();
        }
        std::thread::sleep(Duration::from_secs_f32(1.0 / 60.0).saturating_sub(began.elapsed()));
    }
    fn until(&mut self, secs: f32, done: impl Fn(&Table) -> bool) -> bool {
        let from = Instant::now();
        while from.elapsed().as_secs_f32() < secs {
            if done(self) {
                return true;
            }
            self.go(&Input::default(), &mut |_| Input::default());
        }
        done(self)
    }
}

#[test]
fn friends_come_in_walk_about_and_go_home_with_what_is_theirs() {
    let mut t = Table::set(0.05);
    t.knock(delver("ANN", 3), 0.05);
    t.knock(delver("BEA", 6), 0.05);
    assert!(t.until(10.0, |t| t.guests.iter().all(|(v, g, k)| v.is_ready() && g.is_some() && *k == Knock::In)), "they get in");
    assert!(t.until(3.0, |t| t.guests.iter().all(|(_, g, _)| g.as_ref().is_some_and(|g| g.others.len() == 2))), "everybody sees everybody");
    assert_eq!(t.guests[0].0.host, "HOST");

    // Down together, and the guests walk by themselves while nothing pulls them about.
    for _ in 0..60 {
        t.go(&Input::default(), &mut |_| Input::default());
    }
    t.host.enter(1);
    assert!(t.until(8.0, |t| t.guests.iter().all(|(_, g, _)| g.as_ref().is_some_and(|g| g.floor.number == 1))), "all of them go down");
    let mut last: Vec<Option<Vec2>> = vec![None; 2];
    let (mut worst, mut gone) = (0.0f32, 0.0f32);
    let mut bots = [Bot { dodge: None, blows: 0, hurt: 0 }, Bot { dodge: None, blows: 0, hurt: 0 }];
    for step in 0..360 {
        let mut n = 0;
        t.go(&Input::default(), &mut |g| {
            let to = g.floor.find(|p| matches!(p, Prop::Down)).map_or(g.body.at, |i| g.floor.props[i].at);
            n += 1;
            bots[n - 1].ask(g, to, false)
        });
        for (i, (_, g, _)) in t.guests.iter().enumerate() {
            let at = g.as_ref().expect("in").body.at;
            if let Some(before) = last[i] {
                if at.distance(before) > 0.25 {
                    println!("{step}: {i} went {:.2} m at once: {:?} {before} to {at}", at.distance(before), g.as_ref().expect("in").body.now);
                }
                worst = worst.max(at.distance(before));
                gone += at.distance(before);
            }
            last[i] = Some(at);
        }
    }
    println!("furthest in one step {worst:.3} m, walked {gone:.1} m");
    assert!(gone > 10.0, "they walk");
    assert!(worst < 0.25, "and are never snatched from where they are: {worst}");
    // The host saw them there, once word has come.
    assert!(t.until(3.0, |t| t.guests.iter().all(|(_, g, _)| {
        let g = g.as_ref().expect("in");
        t.host.others.iter().any(|o| o.id == g.me && o.body.at.distance(g.body.at) < 0.3)
    })));

    // One goes without a word, and is missed; the other stays.
    let (visit, game, _) = t.guests.remove(0);
    let kept = visit.keep(&game.expect("in"));
    assert_eq!(kept.name, "ANN");
    drop(visit);
    assert!(t.until(20.0, |t| t.host.others.len() == 1), "the empty place is noticed");
    assert_eq!(t.host.others[0].save.name, "BEA");
    // And the place can be taken again, halfway down.
    t.knock(kept, 0.05);
    assert!(t.until(10.0, |t| t.host.others.len() == 2 && t.guests[1].0.is_ready()));
    assert_eq!(t.guests[1].1.as_ref().expect("in").floor.number, 1);
}

#[test]
fn a_full_house_says_so_and_a_shut_one_is_told_of() {
    let mut t = Table::set(0.0);
    for i in 0..3 {
        t.knock(delver(["ANN", "BEA", "CAL"][i], 1), 0.0);
        assert!(t.until(10.0, |t| t.host.others.len() == i + 1));
    }
    t.knock(delver("DOT", 1), 0.0);
    assert!(t.until(10.0, |t| matches!(t.guests[3].2, Knock::Shut(_))));
    let Knock::Shut(why) = &t.guests[3].2 else { unreachable!() };
    assert!(why.contains("NO ROOM"), "{why}");
    assert_eq!(t.host.others.len(), 3);

    // Sent home, with a reason.
    let id = t.guests[1].1.as_ref().expect("in").me;
    t.door.send_home(&mut t.host, id);
    assert_eq!(t.host.others.len(), 2);
    assert!(t.until(10.0, |t| matches!(t.guests[1].2, Knock::Shut(_))));

    // The host's machine goes away.
    let Table { door, mut guests, .. } = t;
    drop(door);
    let from = Instant::now();
    while from.elapsed().as_secs() < 25 && !matches!(guests[0].0.poll().0, Knock::Shut(_)) {
        std::thread::sleep(Duration::from_millis(15));
    }
    let (Knock::Shut(why), _) = guests[0].0.poll() else { panic!("nobody told them") };
    assert!(why.contains("STILL YOURS"), "{why}");
}

#[test]
fn whoever_falls_off_is_missed_and_can_come_straight_back() {
    let mut t = Table::set(0.0);
    let ann = delver("ANN", 3);
    t.knock(ann.clone(), 0.0);
    assert!(t.until(10.0, |t| t.guests[0].0.is_ready()));
    t.host.enter(3);
    assert!(t.until(8.0, |t| t.guests[0].1.as_ref().is_some_and(|g| g.floor.number == 3)));
    let foes = t.host.foes.len();

    // Their machine stops dead, and they are back before anybody has noticed.
    for _ in 0..2 {
        std::mem::forget(t.guests.remove(0));
        assert!(!t.until(2.0, |t| t.host.others.is_empty()));
        assert_eq!(t.host.hushed.len(), 1, "it shows that nothing is heard of them");
        t.knock(ann.clone(), 0.0);
        assert!(t.until(10.0, |t| t.guests[0].0.is_ready()));
        assert_eq!(t.host.others.len(), 1, "there are not two of them");
        assert_eq!(t.guests[0].1.as_ref().expect("in").floor.number, 3);
        assert_eq!(t.host.foes.len(), foes, "and no more foes than there were");
    }
    // The host's machine stops for a while: the guest knows, and that it was nobody's wish.
    let (visit, _, _) = &mut t.guests[0];
    let from = Instant::now();
    while from.elapsed().as_secs() < 14 && !matches!(visit.poll().0, Knock::Shut(_)) {
        visit.flush();
        std::thread::sleep(Duration::from_millis(15));
    }
    assert!(visit.is_lost());
    t.guests.clear();
    t.knock(ann, 0.0);
    assert!(t.until(10.0, |t| t.guests[0].0.is_ready() && t.host.others.len() == 1));
    // And if they do not come back, the seat is free again.
    std::mem::forget(t.guests.remove(0));
    assert!(t.until(18.0, |t| t.host.others.is_empty()), "nobody waits for ever");
}
