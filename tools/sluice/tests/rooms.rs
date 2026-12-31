//! Whole rooms on this machine: several programs' worth of engines that find each other, share,
//! leave and come back. Only what a user could see is checked.

use sluice::engine::{
    Engine,
    disk,
    room::{Cmd, Event, Phase, Setup, State, Target, View},
    trust::Code,
};
use std::{
    fs,
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

struct Friend {
    engine: Engine,
    dir: PathBuf,
}

impl Drop for Friend {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn setup(name: &str, dir: &std::path::Path) -> Setup {
    let mut secret = [0; 32];
    secret[..8].copy_from_slice(&oz_net::random_u64().to_le_bytes());
    Setup { name: name.into(), color: 1, downloads: dir.join("got"), auto: 0, upload: 0, nearby: true, lookup: false, secret, inside: true }
}

impl Friend {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("sluice-room-{:x}", oz_net::random_u64()));
        fs::create_dir_all(&dir).unwrap();
        Self { engine: Engine::start(setup(name, &dir)).unwrap(), dir }
    }

    fn view(&self) -> Arc<View> {
        self.engine.view()
    }

    #[track_caller]
    fn until(&self, what: &str, test: impl Fn(&View) -> bool) -> Arc<View> {
        let start = Instant::now();
        loop {
            let view = self.view();
            if test(&view) {
                return view;
            }
            assert!(start.elapsed() < Duration::from_secs(40), "waited too long: {what}: {view:#?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    /// Opens a room and returns how to get in.
    fn open(&self) -> Target {
        self.engine.tell(Cmd::Open(None));
        let view = self.until("the room", |v| v.phase == Phase::In && v.invite.is_some());
        let target = Target::read(view.invite.as_ref().unwrap()).unwrap();
        // This machine is all there is in a test.
        Target { addrs: target.addrs.into_iter().filter(|a| a.ip().is_loopback()).collect(), ..target }
    }

    fn join(&self, target: &Target) {
        self.engine.tell(Cmd::Join(target.clone()));
        self.until("getting in", |v| v.phase == Phase::In);
    }

    fn is_done(view: &View) -> bool {
        !view.cards.is_empty() && view.cards.iter().all(|c| matches!(c.state, State::Done(_)))
    }
}

fn noise(size: usize, mut seed: u64) -> Vec<u8> {
    (0..size.div_ceil(8))
        .flat_map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed.to_le_bytes()
        })
        .take(size)
        .collect()
}

#[test]
fn a_file_goes_from_one_friend_to_another() {
    let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
    let target = ada.open();
    bob.join(&target);
    let data = noise(30_000_001, 7);
    ada.engine.tell(Cmd::Share(vec![ada.file("film.bin", &data)], None));
    let view = bob.until("the offer", |v| v.cards.len() == 1);
    assert_eq!((view.cards[0].offer.name.as_str(), view.cards[0].offer.by.as_str(), &view.cards[0].state), ("film.bin", "ADA", &State::New));
    bob.engine.tell(Cmd::Get(view.cards[0].offer.id));
    bob.until("the file", Friend::is_done);
    assert!(fs::read(bob.dir.join("got/film.bin")).unwrap() == data);
    assert!(bob.engine.events().iter().any(|e| matches!(e, Event::Done { name, .. } if name == "film.bin")));
}

#[test]
fn an_empty_file_and_an_empty_folder_arrive_too() {
    let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
    bob.join(&ada.open());
    fs::create_dir_all(ada.dir.join("hollow/inside")).unwrap();
    ada.engine.tell(Cmd::Share(vec![ada.file("nothing.txt", b""), ada.dir.join("hollow")], None));
    bob.until("both", |v| v.cards.len() == 2);
    bob.engine.tell(Cmd::GetAll);
    bob.until("both done", Friend::is_done);
    assert_eq!(fs::read(bob.dir.join("got/nothing.txt")).unwrap(), b"");
    assert!(bob.dir.join("got/hollow/inside").is_dir());
}

#[test]
fn a_wrong_code_stays_outside() {
    let (ada, eve) = (Friend::new("ADA"), Friend::new("EVE"));
    let target = ada.open();
    // The part that can be looked up is right, only the secret one is not.
    let near = Code::read(&format!("{}2222", target.code.lookup())).unwrap();
    assert_ne!(near, target.code);
    eve.engine.tell(Cmd::Join(Target { code: near, ..target }));
    eve.until("being turned away", |v| matches!(&v.phase, Phase::Failed(why) if why.contains("code")));
    assert_eq!(ada.view().people.len(), 1);
}

#[test]
fn a_locked_room_lets_nobody_new_in() {
    let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
    let target = ada.open();
    ada.engine.tell(Cmd::Lock(true));
    ada.until("the lock", |v| v.locked);
    bob.engine.tell(Cmd::Join(target.clone()));
    bob.until("being turned away", |v| matches!(&v.phase, Phase::Failed(why) if why.contains("locked")));
    ada.engine.tell(Cmd::Lock(false));
    ada.until("no lock", |v| !v.locked);
    bob.join(&target);
}

#[test]
fn someone_without_the_code_can_knock() {
    let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
    let at: SocketAddr = ada.open().addrs[0];
    bob.engine.tell(Cmd::Knock(at));
    let door = ada.until("a knock", |v| !v.door.is_empty()).door[0].clone();
    let view = bob.until("the digits", |v| matches!(v.phase, Phase::Knocking(Some(_))));
    assert_eq!((door.name.as_str(), Phase::Knocking(Some(door.check))), ("BOB", view.phase.clone()));
    ada.engine.tell(Cmd::Door(door.id, true));
    bob.until("being let in", |v| v.phase == Phase::In && v.people.len() == 2);
    // And one who is not wanted.
    let eve = Friend::new("EVE");
    eve.engine.tell(Cmd::Knock(at));
    let door = ada.until("a knock", |v| !v.door.is_empty()).door[0].clone();
    ada.engine.tell(Cmd::Door(door.id, false));
    eve.until("a no", |v| matches!(v.phase, Phase::Failed(_)));
}

#[test]
fn the_room_and_its_files_outlast_whoever_opened_it() {
    let (ada, bob, cy) = (Friend::new("ADA"), Friend::new("BOB"), Friend::new("CY"));
    let target = ada.open();
    bob.join(&target);
    let data = noise(5_000_000, 3);
    ada.engine.tell(Cmd::Chat("hello".into(), None));
    ada.engine.tell(Cmd::Share(vec![ada.file("a.bin", &data)], None));
    let id = bob.until("the offer", |v| v.cards.len() == 1 && v.chat.len() == 1).cards[0].offer.id;
    bob.engine.tell(Cmd::Get(id));
    bob.until("the file", Friend::is_done);
    let way = Target { addrs: bob.view().invite.as_deref().and_then(Target::read).unwrap().addrs.into_iter().filter(|a| a.ip().is_loopback()).collect(), code: target.code.clone() };
    drop(ada);
    bob.until("ADA leaving", |v| v.people.len() == 1);
    assert_eq!(bob.view().cards.len(), 1, "what is still here stays on offer");
    cy.join(&way);
    let view = cy.until("the offer and the talk", |v| v.cards.len() == 1 && v.chat.len() == 1);
    assert_eq!((view.cards[0].offer.by.as_str(), view.chat[0].text.as_str()), ("ADA", "hello"));
    cy.engine.tell(Cmd::Get(id));
    cy.until("the file from BOB", Friend::is_done);
    assert!(fs::read(cy.dir.join("got/a.bin")).unwrap() == data);
}

#[test]
fn everyone_is_connected_to_everyone_and_helps() {
    let ada = Friend::new("ADA");
    let friends: Vec<Friend> = ["BOB", "CY", "DEE"].map(Friend::new).into();
    let target = ada.open();
    friends.iter().for_each(|f| f.join(&target));
    for f in friends.iter().chain([&ada]) {
        f.until("all lines of their own", |v| v.people.len() == 4 && v.people.iter().filter(|p| p.way == sluice::engine::room::Way::Near).count() == 3);
    }
    // Slow enough that it matters who gives what.
    ada.engine.tell(Cmd::Setup(Setup { upload: 25_000_000, ..setup("ADA", &ada.dir) }));
    let data = noise(100_000_000, 5);
    ada.engine.tell(Cmd::Share(vec![ada.file("big.bin", &data)], None));
    let start = Instant::now();
    for f in &friends {
        let id = f.until("the offer", |v| v.cards.len() == 1).cards[0].offer.id;
        f.engine.tell(Cmd::Get(id));
    }
    for f in &friends {
        f.until("the file", Friend::is_done);
        assert!(fs::read(f.dir.join("got/big.bin")).unwrap() == data);
    }
    let (took, sent) = (start.elapsed().as_secs_f32(), ada.view().cards[0].sent);
    println!("three downloads of 100 MB from a 25 MB/s upload took {took:.1} s; sent {sent:.2} times");
    assert!(sent < 1.75, "ADA had to send it {sent:.2} times");
    // One after the other from ADA alone would be twelve seconds.
    assert!(took < 8.0, "took {took:.1} s");
}

#[test]
fn a_download_can_be_paused_continued_and_thrown_away() {
    let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
    bob.join(&ada.open());
    ada.engine.tell(Cmd::Setup(Setup { upload: 20_000_000, ..setup("ADA", &ada.dir) }));
    let data = noise(20_000_000, 9);
    ada.engine.tell(Cmd::Share(vec![ada.file("p.bin", &data)], None));
    let id = bob.until("the offer", |v| v.cards.len() == 1).cards[0].offer.id;
    bob.engine.tell(Cmd::Get(id));
    bob.until("some of it", |v| matches!(v.cards[0].state, State::Getting(k) if k > 0.3));
    bob.engine.tell(Cmd::Pause(id));
    let view = bob.until("the pause", |v| matches!(v.cards[0].state, State::Paused(k) if k > 0.3));
    let before = ada.view().cards[0].sent;
    let State::Paused(done) = view.cards[0].state else { unreachable!() };
    bob.engine.tell(Cmd::Get(id));
    bob.until("the rest", Friend::is_done);
    assert!(fs::read(bob.dir.join("got/p.bin")).unwrap() == data);
    let again = ada.view().cards[0].sent - before;
    assert!(again < 1.0 - done + 0.25, "went on at {done}, yet {again} came again");

    // A second one, thrown away half way: nothing is left behind.
    ada.engine.tell(Cmd::Share(vec![ada.file("q.bin", &noise(20_000_000, 10))], None));
    let id = bob.until("another", |v| v.cards.len() == 2).cards[1].offer.id;
    bob.engine.tell(Cmd::Get(id));
    bob.until("some of it", |v| matches!(v.cards[1].state, State::Getting(k) if k > 0.2));
    bob.engine.tell(Cmd::Cancel(id));
    bob.until("not wanted", |v| v.cards[1].state == State::New);
    let start = Instant::now();
    while bob.dir.join("got/.unfinished").exists() {
        assert!(start.elapsed() < Duration::from_secs(5), "left behind");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn what_is_for_one_is_seen_by_one() {
    let (ada, bob, cy) = (Friend::new("ADA"), Friend::new("BOB"), Friend::new("CY"));
    let target = ada.open();
    bob.join(&target);
    cy.join(&target);
    let to = ada.until("both", |v| v.people.len() == 3).people.iter().find(|p| p.name == "BOB").unwrap().id;
    ada.engine.tell(Cmd::Share(vec![ada.file("secret.txt", b"psst")], Some(to)));
    ada.engine.tell(Cmd::Chat("only you".into(), Some(to)));
    ada.engine.tell(Cmd::Share(vec![ada.file("open.txt", b"hi")], None));
    bob.until("both files", |v| v.cards.len() == 2 && v.chat.len() == 1);
    let view = cy.until("the open one", |v| !v.cards.is_empty());
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!((view.cards.len(), cy.view().cards.len(), cy.view().chat.len()), (1, 1, 0));
    bob.engine.tell(Cmd::GetAll);
    bob.until("both done", Friend::is_done);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(cy.view().cards.len(), 1, "having it does not spread it");
}

#[test]
fn a_file_taken_back_is_gone_and_a_changed_one_is_offered_anew() {
    let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
    bob.join(&ada.open());
    let path = ada.file("draft.txt", b"one");
    ada.engine.tell(Cmd::Share(vec![path.clone()], None));
    let id = bob.until("the offer", |v| v.cards.len() == 1).cards[0].offer.id;
    std::thread::sleep(Duration::from_millis(20));
    fs::write(&path, b"three").unwrap();
    bob.engine.tell(Cmd::Get(id));
    let new = bob.until("the new one", |v| v.cards.len() == 1 && v.cards[0].offer.id != id).cards[0].offer.id;
    bob.engine.tell(Cmd::Get(new));
    bob.until("the file", Friend::is_done);
    assert_eq!(fs::read(bob.dir.join("got/draft.txt")).unwrap(), b"three");
    ada.engine.tell(Cmd::Share(vec![ada.file("b.txt", b"b")], None));
    let id = bob.until("another", |v| v.cards.len() == 2).cards[1].offer.id;
    ada.engine.tell(Cmd::Unshare(id));
    bob.until("one less", |v| v.cards.len() == 1);
}

#[test]
fn talk_hearts_and_new_names_reach_everyone() {
    let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
    bob.join(&ada.open());
    ada.engine.tell(Cmd::Chat("look: https://example.com\nsecond line \u{202e}".into(), None));
    let line = bob.until("the words", |v| v.chat.len() == 1).chat[0].clone();
    assert_eq!(line.text, "look: https://example.com\nsecond line ");
    bob.engine.tell(Cmd::Heart(line.id as u128));
    ada.until("a heart", |v| v.hearts.get(&(line.id as u128)) == Some(&(1, false)));
    bob.engine.tell(Cmd::Heart(line.id as u128));
    ada.until("no heart", |v| v.hearts.is_empty());
    bob.engine.tell(Cmd::Setup(Setup { ..setup("ROBERT", &bob.dir) }));
    ada.until("the new name", |v| v.people.iter().any(|p| p.name == "ROBERT"));
    let me = ada.view().people.iter().find(|p| p.name == "ROBERT").unwrap().id;
    ada.engine.tell(Cmd::Nudge(me));
    let start = Instant::now();
    while !bob.engine.events().iter().any(|e| matches!(e, Event::Nudged(by) if by == "ADA")) {
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn downloads_start_by_themselves_when_asked_to() {
    let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
    bob.engine.tell(Cmd::Setup(Setup { auto: 1_000, ..setup("BOB", &bob.dir) }));
    bob.join(&ada.open());
    ada.engine.tell(Cmd::Share(vec![ada.file("small.txt", b"small"), ada.file("large.txt", &[1; 5_000])], None));
    let view = bob.until("the small one", |v| v.cards.len() == 2 && v.cards.iter().any(|c| matches!(c.state, State::Done(_))));
    assert!(view.cards.iter().any(|c| c.offer.name == "large.txt" && c.state == State::New));
    assert!(disk::unfinished(&bob.dir.join("got"), &view.cards[1].offer).is_none());
}

/// A long way between two sockets, both directions: `delay` each way, `loss` in a thousand, and
/// `rate` bytes a second behind a buffer of a tenth of a second.
fn far(to: SocketAddr, delay: Duration, loss: u64, rate: f64) -> SocketAddr {
    use std::net::UdpSocket;
    let (front, back) = (UdpSocket::bind("127.0.0.1:0").unwrap(), UdpSocket::bind("127.0.0.1:0").unwrap());
    let at = front.local_addr().unwrap();
    let caller = Arc::new(std::sync::Mutex::new(None));
    for ahead in [true, false] {
        let (from, out) = if ahead { (front.try_clone().unwrap(), back.try_clone().unwrap()) } else { (back.try_clone().unwrap(), front.try_clone().unwrap()) };
        let (caller, (send, line)) = (Arc::clone(&caller), std::sync::mpsc::channel::<(Instant, Vec<u8>)>());
        let who = Arc::clone(&caller);
        let _ = socket2::SockRef::from(&from).set_recv_buffer_size(8 << 20);
        std::thread::spawn(move || {
            let (mut buffer, mut free, mut dice) = ([0; 65_536], Instant::now(), 88_172_645_463_325_252u64);
            while let Ok((n, by)) = from.recv_from(&mut buffer) {
                if ahead {
                    *caller.lock().unwrap() = Some(by);
                }
                let now = Instant::now();
                dice ^= dice << 13;
                dice ^= dice >> 7;
                dice ^= dice << 17;
                // (An ordinary line takes no packets larger than this.)
                if n > 1_472 || dice % 1_000 < loss || free > now + Duration::from_millis(100) {
                    continue;
                }
                free = free.max(now) + Duration::from_secs_f64(n as f64 / rate);
                if send.send((free + delay, buffer[..n].to_vec())).is_err() {
                    return;
                }
            }
        });
        std::thread::spawn(move || {
            for (when, packet) in line {
                std::thread::sleep(when.saturating_duration_since(Instant::now()));
                let to = if ahead { Some(to) } else { *who.lock().unwrap() };
                let _ = to.map(|to| out.send_to(&packet, to));
            }
        });
    }
    at
}

/// How well far lines are filled. Takes a while and only means something with `--release`:
/// `cargo test --release -p sluice --test rooms far -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn far_lines_are_filled() {
    for (delay, loss, rate) in [(10, 0, 12.5e6), (40, 0, 60e6), (40, 2, 60e6), (75, 0, 30e6), (40, 10, 12.5e6)] {
        let (ada, bob) = (Friend::new("ADA"), Friend::new("BOB"));
        let mut target = ada.open();
        target.addrs = vec![far(target.addrs[0], Duration::from_millis(delay), loss, rate)];
        bob.join(&target);
        let size = (rate * 5.0) as usize;
        ada.engine.tell(Cmd::Share(vec![ada.file("a.bin", &noise(size, 3))], None));
        bob.until("the offer", |v| v.cards.len() == 1);
        let start = Instant::now();
        bob.engine.tell(Cmd::GetAll);
        bob.until("the file", Friend::is_done);
        let speed = size as f64 / start.elapsed().as_secs_f64();
        println!("{} ms there and back, {} % lost, {:.0} MB/s: {:.1} MB/s, {:.0} %", delay * 2, loss as f32 / 10.0, rate / 1e6, speed / 1e6, speed / rate * 100.0);
    }
}
