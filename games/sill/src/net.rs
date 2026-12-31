//! Playing together over the network. One player's house is the real one, and up to three more
//! are guests in it: over the internet with a code, or found by themselves on the local network.
//! No server and no account: `oz_net` finds the way from one machine to the other.

use crate::{
    coop::{Hears, Hosting, MOST_PEOPLE, Says, VERSION, Visiting},
    game::{Ask, Company, Game, Home, Near, Page},
};
use bevy::{platform::cell::SyncCell, prelude::*};
use oz_net::{
    Client, ClientEvent, DEFAULT_PORT, Host, HostEvent, PeerId,
    lan::{Beacon, Finder, local_ip},
    meet::{Attempt, Lobby, Progress, read_invite},
    normalize_address,
    rendezvous::{Boards, normalize_code, pretty_code},
};
use std::time::{Duration, Instant};

/// What it is called when one asks on the local network who is hosting.
const GAME: &str = "greenthumb";
/// Seconds between two words of the house, of oneself, and between two looks for games nearby.
const HOUSE_EVERY: f32 = 0.12;
const SELF_EVERY: f32 = 0.06;
const LOOK_EVERY: f32 = 3.0;
/// Nothing heard for so long: they are said to be slow, and then to be gone.
const QUIET: Duration = Duration::from_secs(2);
const GONE: Duration = Duration::from_secs(12);
/// How long somebody may take to say who they are, and how long a refusal has to arrive.
const MANNERS: Duration = Duration::from_secs(10);
const LAST_WORD: Duration = Duration::from_secs(1);

/// What goes to and fro is written by `coop.rs`.
type Words = Vec<u8>;

enum Door {
    Online(Box<Lobby<Words, Words>>),
    Local(Box<Host<Words, Words>>),
}

impl Door {
    fn poll(&mut self) -> Vec<HostEvent<Words>> {
        match self {
            Door::Online(lobby) => lobby.poll(),
            Door::Local(host) => host.poll(),
        }
    }

    fn host(&mut self) -> &mut Host<Words, Words> {
        match self {
            Door::Online(lobby) => &mut lobby.host,
            Door::Local(host) => host,
        }
    }
}

struct Hosted {
    door: Door,
    port: u16,
    beacon: Option<Beacon>,
    hosting: Hosting,
    /// Who sits where, and who is still at the door, until when.
    seats: Vec<(PeerId, u8)>,
    door_step: Vec<(PeerId, Instant)>,
    clock: f32,
    /// How many there were when it was last said.
    said: usize,
}

enum Line {
    Alone,
    Host(Box<Hosted>),
    Joining { way: Box<Attempt<Words, Words>>, asked: Option<Instant> },
    Guest { way: Box<Attempt<Words, Words>>, me: Box<Visiting>, clock: f32 },
}

#[derive(Resource)]
pub struct Net {
    line: SyncCell<Line>,
    finder: SyncCell<Option<Finder>>,
    look: f32,
}

impl Default for Net {
    fn default() -> Self {
        Self { line: SyncCell::new(Line::Alone), finder: SyncCell::new(None), look: 0.0 }
    }
}

/// Opens the house to others.
fn open(online: bool) -> std::io::Result<Hosted> {
    let (door, port) = if online {
        let lobby = Lobby::open(DEFAULT_PORT, Some(Boards::chosen()))?;
        let port = lobby.port();
        (Door::Online(Box::new(lobby)), port)
    } else {
        // Nothing outside this network is asked or told anything.
        let host = Host::bind(("0.0.0.0", DEFAULT_PORT)).or_else(|_| Host::bind(("0.0.0.0", 0)))?;
        let port = host.local_addr()?.port();
        (Door::Local(Box::new(host)), port)
    };
    Ok(Hosted { door, port, beacon: Beacon::bind_for(GAME), hosting: Hosting::default(), seats: Vec::new(), door_step: Vec::new(), clock: 0.0, said: 0 })
}

/// Whether what was typed can lead anywhere: a code, an invitation, or an address.
fn leads(text: &str) -> bool {
    if text.trim().is_empty() {
        return false;
    }
    normalize_code(text).is_some() || read_invite(text).is_some() || normalize_address(text).parse::<std::net::SocketAddr>().is_ok()
}

/// Everything there is to do for the network in a frame.
pub fn talk(time: Res<Time>, home: Res<Home>, mut game: ResMut<Game>, mut net: ResMut<Net>) {
    frame(&mut game, &mut net, &home, time.delta_secs());
}

fn frame(game: &mut Game, net: &mut Net, home: &Home, dt: f32) {
    if let Some(ask) = game.coop.ask.take() {
        asked(ask, game, net, home);
    }
    let line = net.line.get();
    let next = match line {
        Line::Alone => None,
        Line::Host(hosted) => {
            host(hosted, game, home, dt);
            None
        }
        Line::Joining { way, asked } => joining(way, asked, game, home),
        Line::Guest { way, me, clock } => guest(way, me, clock, game, home, dt),
    };
    match next {
        None => {}
        Some(Next::Enter(me)) => {
            if let Line::Joining { way, .. } = std::mem::replace(line, Line::Alone) {
                *line = Line::Guest { way, me, clock: 0.0 };
                (game.coop.state, game.coop.says) = (Company::Visiting, String::new());
            }
        }
        Some(Next::Leave(why)) => {
            *line = Line::Alone;
            home_again(game, why);
        }
    }
    search(game, net, dt);
}

enum Next {
    Enter(Box<Visiting>),
    Leave(String),
}

fn home_again(game: &mut Game, why: String) {
    let visited = game.coop.state == Company::Visiting;
    (game.coop.state, game.coop.code, game.coop.says) = (Company::Alone, None, why);
    if visited {
        game.go_home(Page::Coop);
    } else {
        game.row = 0;
    }
}

fn asked(ask: Ask, game: &mut Game, net: &mut Net, home: &Home) {
    let line = net.line.get();
    match ask {
        Ask::Host { online } if matches!(line, Line::Alone) => match open(online) {
            Ok(mut hosted) => {
                let own = |port: u16| local_ip().map(|ip| if port == DEFAULT_PORT { ip.to_string() } else { format!("{ip}:{port}") });
                game.coop.code = match &mut hosted.door {
                    Door::Online(lobby) => lobby.code().map(pretty_code),
                    Door::Local(_) => own(hosted.port),
                };
                (game.coop.state, game.coop.says, game.row) = (if online { Company::HostingOnline } else { Company::HostingLocal }, String::new(), 1);
                *line = Line::Host(Box::new(hosted));
            }
            Err(e) => {
                warn!("could not host: {e}");
                game.coop.says = "THE HOUSE COULD NOT BE OPENED. IS A FIREWALL IN THE WAY?".into();
            }
        },
        Ask::Join(text) if matches!(line, Line::Alone) => {
            if !leads(&text) {
                game.coop.says = "THAT IS NOT A CODE. ONE LOOKS LIKE K7Q-4MZ".into();
                return;
            }
            match Attempt::join(&text, Boards::chosen()) {
                Ok(way) => {
                    *line = Line::Joining { way: Box::new(way), asked: None };
                    (game.coop.state, game.coop.says, game.row) = (Company::Joining, String::new(), 0);
                }
                Err(e) => {
                    warn!("could not join: {e}");
                    game.coop.says = "THE NETWORK COULD NOT BE REACHED".into();
                }
            }
        }
        Ask::Part => {
            if let Line::Host(hosted) = line {
                // What guests carry stays here.
                for (_, seat) in &hosted.seats {
                    game.play.put_back(*seat, &home.house, &home.light);
                }
                game.play.others.clear();
            }
            // (Whoever was connected is told as the line is dropped.)
            *line = Line::Alone;
            home_again(game, String::new());
        }
        _ => {}
    }
}

fn host(h: &mut Hosted, game: &mut Game, home: &Home, dt: f32) {
    let (house, light) = (&home.house, &home.light);
    let mut news = std::mem::take(&mut game.play.spread);
    let mut gone = Vec::new();
    for event in h.door.poll() {
        match event {
            HostEvent::Connected(peer) => h.door_step.push((peer, Instant::now() + MANNERS)),
            HostEvent::Disconnected(peer) => gone.push(peer),
            HostEvent::Message(peer, words) => {
                let Some(says) = Says::read(&words) else { continue };
                if let Some((_, seat)) = h.seats.iter().find(|s| s.0 == peer) {
                    h.hosting.hear(*seat, says, &mut game.play, house, light);
                } else if let Says::Hello { version, name } = says {
                    match h.hosting.admit(version, &name) {
                        Ok(seat) => {
                            h.door_step.retain(|d| d.0 != peer);
                            h.seats.push((peer, seat));
                            let world = h.hosting.world(seat, &game.shared.name, &game.play);
                            h.door.host().send(peer, &Hears::Welcome { seat, host: game.name(), world }.write());
                            news.push(format!("{} CAME IN", h.hosting.name(seat)));
                        }
                        Err(why) => {
                            h.door.host().send(peer, &Hears::No(why.into()).write());
                            h.door_step.retain(|d| d.0 != peer);
                            h.door_step.push((peer, Instant::now() + LAST_WORD));
                        }
                    }
                }
            }
        }
    }
    let now = Instant::now();
    gone.extend(h.door_step.iter().filter(|d| d.1 < now).map(|d| d.0));
    gone.extend(h.door.host().silent(GONE));
    for peer in gone {
        h.door.host().kick(peer);
        h.door_step.retain(|d| d.0 != peer);
        if let Some(i) = h.seats.iter().position(|s| s.0 == peer) {
            let (_, seat) = h.seats.remove(i);
            news.extend(h.hosting.part(seat, &mut game.play, house, light).map(|name| format!("{name} WENT HOME")));
        }
    }
    h.hosting.show(&mut game.play);
    for line in news {
        for (peer, _) in &h.seats {
            h.door.host().send(*peer, &Hears::News(line.clone()).write());
        }
        game.play.tell(line);
    }
    h.clock += dt;
    if h.clock > HOUSE_EVERY {
        h.clock = 0.0;
        for (peer, seat) in &h.seats {
            let world = Hears::World(h.hosting.world(*seat, &game.shared.name, &game.play));
            h.door.host().send_latest(*peer, &world.write());
        }
    }
    h.door.host().flush();
    if let Some(beacon) = &h.beacon {
        beacon.poll(h.port, &game.name(), "", h.hosting.many() as u8);
    }
    let many = h.hosting.many();
    if h.said != many {
        h.said = many;
        game.coop.says = if many == 1 { "WAITING FOR FRIENDS. YOU CAN GO ON PLAYING".into() } else { format!("{many} OF {MOST_PEOPLE} PEOPLE IN THE HOUSE") };
    }
}

fn joining(way: &mut Attempt<Words, Words>, asked: &mut Option<Instant>, game: &mut Game, home: &Home) -> Option<Next> {
    for event in way.poll() {
        match event {
            ClientEvent::Message(words) => match Hears::read(&words) {
                Some(Hears::Welcome { seat, host, world }) => {
                    let me = game.visit(seat, world, home);
                    game.play.tell(format!("WELCOME TO THE HOUSE OF {host}"));
                    return Some(Next::Enter(Box::new(me)));
                }
                Some(Hears::No(why)) => return Some(Next::Leave(why)),
                _ => {}
            },
            ClientEvent::Disconnected => return Some(Next::Leave("THE HOST CLOSED THE DOOR".into())),
        }
    }
    game.coop.says = match way.progress() {
        Progress::LookingUp => "LOOKING FOR THE HOUSE. THIS CAN TAKE A MINUTE".into(),
        Progress::Connecting => "FOUND IT. KNOCKING".into(),
        Progress::Failed(why) => return Some(Next::Leave(why.into())),
        Progress::Connected => {
            let since = *asked.get_or_insert_with(|| {
                way.client.send(&Says::Hello { version: VERSION, name: game.name() }.write());
                Instant::now()
            });
            if since.elapsed() > MANNERS {
                return Some(Next::Leave("THE HOST DID NOT ANSWER".into()));
            }
            "GOING IN".into()
        }
    };
    None
}

fn guest(way: &mut Attempt<Words, Words>, me: &mut Visiting, clock: &mut f32, game: &mut Game, home: &Home, dt: f32) -> Option<Next> {
    me.did(&mut game.play);
    for event in way.poll() {
        match event {
            ClientEvent::Message(words) => match Hears::read(&words) {
                Some(Hears::World(world)) => me.hear(world, &mut game.play, &home.house, &home.light),
                Some(Hears::News(news)) => game.play.tell(news),
                _ => {}
            },
            ClientEvent::Disconnected => return Some(Next::Leave("THE HOST HAS CLOSED THE HOUSE".into())),
        }
    }
    let quiet = way.client.silent_for();
    if quiet > GONE {
        return Some(Next::Leave("THE CONNECTION WAS LOST".into()));
    }
    if quiet > QUIET {
        game.play.tell("WAITING FOR THE HOST");
    }
    *clock += dt;
    if *clock > SELF_EVERY {
        *clock = 0.0;
        say(&mut way.client, me, game);
    }
    let many = game.play.others.len() + 1;
    game.coop.says = format!("{many} OF {MOST_PEOPLE} PEOPLE IN THE HOUSE");
    None
}

fn say(client: &mut Client<Words, Words>, me: &mut Visiting, game: &Game) {
    client.send_latest(&Says::Body(game.play.body()).write());
    if let Some(acts) = me.say() {
        client.send(&acts.write());
    }
    client.flush();
}

/// While the page is open, games on the local network are looked for again and again.
fn search(game: &mut Game, net: &mut Net, dt: f32) {
    let finder = net.finder.get();
    if !game.paused || game.page != Page::Coop || game.coop.state != Company::Alone {
        (*finder, net.look) = (None, 0.0);
        return;
    }
    net.look -= dt;
    if net.look <= 0.0 {
        net.look = LOOK_EVERY;
        *finder = Finder::start_for(GAME).ok();
    }
    let Some(asking) = finder else { return };
    let done = !asking.poll();
    let near = |f: &oz_net::lan::Found| Near { name: f.name.clone(), people: f.players, address: f.address.to_string() };
    let mut found: Vec<Near> = asking.found.iter().map(near).collect();
    // One that has answered before stays until the look is over.
    if !done {
        found.extend(game.coop.found.iter().filter(|old| asking.found.iter().all(|f| f.address.to_string() != old.address)).cloned());
    }
    found.sort_by(|a, b| (&a.name, &a.address).cmp(&(&b.name, &b.address)));
    if game.coop.found != found {
        // The chosen row stays the same one if rows appear under it.
        let chosen = game.rows().get(game.row).copied();
        game.coop.found = found;
        let rows = game.rows();
        game.row = rows.iter().position(|r| Some(*r) == chosen).unwrap_or(0);
    }
    if done {
        *finder = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{house::House, light::Light, play::{Tool, Wish}};

    fn home() -> Home {
        let house = House::new();
        let light = Light::bake(&house);
        Home { house, light }
    }

    /// Two games on one machine, over a real socket.
    #[test]
    fn a_friend_comes_in_waters_a_plant_and_goes_home() {
        const FRAME: f32 = 1.0 / 60.0;
        let home = home();
        let start = |name: &str| {
            let mut g = Game::open(&home);
            g.end_film();
            (g.begun, g.shared.name) = (true, name.into());
            (g, Net::default())
        };
        let ((mut a, mut an), (mut b, mut bn)) = (start("ANN"), start("BEN"));
        a.coop.ask = Some(Ask::Host { online: false });
        frame(&mut a, &mut an, &home, FRAME);
        assert_eq!(a.coop.state, Company::HostingLocal, "{}", a.coop.says);
        let Line::Host(hosted) = an.line.get() else { panic!("no house is open") };
        b.coop.ask = Some(Ask::Join(format!("127.0.0.1:{}", hosted.port)));
        let play = |a: &mut Game, an: &mut Net, b: &mut Game, bn: &mut Net, w: Wish, frames: usize| {
            for _ in 0..frames {
                a.play.step(&Wish::default(), &home.house, &home.light, FRAME);
                frame(a, an, &home, FRAME);
                if b.coop.state == Company::Visiting {
                    b.play.step(&w, &home.house, &home.light, FRAME);
                }
                frame(b, bn, &home, FRAME);
                std::thread::sleep(Duration::from_millis(3));
            }
        };
        play(&mut a, &mut an, &mut b, &mut bn, Wish::default(), 200);
        assert_eq!((b.coop.state, a.play.others.len(), b.play.others.len()), (Company::Visiting, 1, 1), "{}", b.coop.says);
        assert_eq!((a.play.others[0].name.as_str(), b.play.others[0].name.as_str()), ("BEN", "ANN"));
        // The snake plant in the living room.
        let id = b.play.pots.iter().find(|p| p.at.y == 0.0).expect("it").id;
        let wet = |g: &Game| g.play.pots.iter().find(|p| p.id == id).expect("it").wet;
        let before = wet(&a);
        b.play.feet = Vec3::new(1.2, 0.0, 4.86);
        let d = (Vec3::new(0.42, 0.25, 4.62) - b.play.eye()).normalize();
        (b.play.yaw, b.play.pitch) = ((-d.x).atan2(-d.z), d.y.asin());
        play(&mut a, &mut an, &mut b, &mut bn, Wish { tool: Some(Tool::Water), using: true, used: true, ..Wish::default() }, 60);
        play(&mut a, &mut an, &mut b, &mut bn, Wish::default(), 60);
        assert!(wet(&a) > before + 0.05 && (wet(&a) - wet(&b)).abs() < 0.03, "{before} {} {}", wet(&a), wet(&b));
        // The host closes the house: the guest is back in their own.
        a.coop.ask = Some(Ask::Part);
        play(&mut a, &mut an, &mut b, &mut bn, Wish::default(), 100);
        assert_eq!((a.coop.state, b.coop.state, a.play.others.len()), (Company::Alone, Company::Alone, 0));
        assert!(b.paused && b.coop.says.contains("CLOSED") && b.play.pots.len() == 3);
    }

    #[test]
    fn only_what_can_be_a_way_is_tried() {
        for yes in ["K7Q-4MZ", " k7q4mz ", "192.168.1.20", "10.0.0.2:27650"] {
            assert!(leads(yes), "{yes}");
        }
        for no in ["", "hello", "MY FRIENDS HOUSE", "example.com"] {
            assert!(!leads(no), "{no}");
        }
    }
}
