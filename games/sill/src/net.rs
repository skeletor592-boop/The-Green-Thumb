//! Playing together over the network. One player's house is the real one, and up to three more
//! are guests in it: over the internet with a code, or found by themselves on the local network.
//! No server and no account: `oz_net` finds the way from one machine to the other.

use crate::{
    coop::{Hears, Hosting, MOST_PEOPLE, Says, VERSION, Visiting, World, name_of},
    game::{Ask, Company, Game, Home, Near},
    menu::Page,
    notices::{Kind, News},
};
use bevy::{platform::cell::SyncCell, prelude::*};
use oz_net::{
    Client, ClientEvent, DEFAULT_PORT, Host, HostEvent, PeerId,
    doorway::Reach,
    lan::{Beacon, Finder, local_ip},
    meet::{Attempt, Lobby, Progress, read_invite},
    normalize_address,
    rendezvous::{Boards, normalize_code, pretty_code},
};
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

/// What it is called when one asks on the local network who is hosting.
const GAME: &str = "greenthumb";
/// Said to a host whose router is hard to get through.
pub const STRICT: &str = "THE CODE WORKS, BUT YOUR ROUTER IS STRICT. IF A FRIEND CANNOT COME IN, LET THEM HOST";
/// Seconds between two words of the house, of who is where in it, of oneself, and between two looks for games nearby.
const HOUSE_EVERY: f32 = 0.12;
/// Up to so many pots it is said as often as that.
const MANY_POTS: f32 = 250.0;
/// How often it is said again and again until it was heard.
const SURE_EVERY: f32 = 1.5;
const PEOPLE_EVERY: f32 = 1.0 / 30.0;
const SELF_EVERY: f32 = 1.0 / 30.0;
const LOOK_EVERY: f32 = 3.0;
/// Nothing heard for so long: they are said to be slow, a guest tries to get back in, and the host gives up their seat.
const QUIET: Duration = Duration::from_secs(2);
const LOST: Duration = Duration::from_secs(8);
const GONE: Duration = Duration::from_secs(20);
/// Seconds a guest keeps trying after the line broke, and between two tries.
const MENDING: f32 = 45.0;
const TRY_EVERY: f32 = 10.0;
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
    /// Since the house was told so that it surely arrives.
    sure_clock: f32,
    people_clock: f32,
    /// How many there were, and who could find the house, when it was last said.
    said: (usize, Reach),
}

type Way = Box<Attempt<Words, Words>>;

/// Knocking at a house.
struct Knock {
    way: Way,
    asked: Option<Instant>,
}

/// In a house whose line broke. Two ways lead back: the old line if the network was only away for a while, and a new one.
struct Mending {
    me: Box<Visiting>,
    old: Option<Way>,
    new: Option<Knock>,
    /// Where the host was last: tried before anybody is asked.
    seen: Option<SocketAddr>,
    left: f32,
    retry: f32,
}

enum Line {
    Alone,
    Host(Box<Hosted>),
    Joining(Knock),
    Guest { way: Way, me: Box<Visiting>, clock: f32 },
    Mending(Mending),
}

#[derive(Resource)]
pub struct Net {
    line: SyncCell<Line>,
    /// What a host knows this player by, and where they went.
    token: u64,
    to: String,
    finder: SyncCell<Option<Finder>>,
    look: f32,
}

impl Default for Net {
    fn default() -> Self {
        Self { line: SyncCell::new(Line::Alone), token: oz_net::random_u64(), to: String::new(), finder: SyncCell::new(None), look: 0.0 }
    }
}

/// Opens the house to others, under the code of last time if there was one.
fn open(online: bool, code: &str) -> std::io::Result<Hosted> {
    let (door, port) = if online {
        let lobby = Lobby::open_as(DEFAULT_PORT, Some(Boards::chosen()), Some(code).filter(|c| !c.is_empty()))?;
        let port = lobby.port();
        (Door::Online(Box::new(lobby)), port)
    } else {
        // Nothing outside this network is asked or told anything.
        let host = Host::bind(("0.0.0.0", DEFAULT_PORT)).or_else(|_| Host::bind(("0.0.0.0", 0)))?;
        let port = host.local_addr()?.port();
        (Door::Local(Box::new(host)), port)
    };
    Ok(Hosted { door, port, beacon: Beacon::bind_for(GAME), hosting: Hosting::default(), seats: Vec::new(), door_step: Vec::new(), clock: 0.0, sure_clock: 0.0, people_clock: 0.0, said: (0, Reach::Near) })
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
    game.coop.chat.pass(dt);
    let token = net.token;
    let line = net.line.get();
    let next = match line {
        Line::Alone => None,
        Line::Host(hosted) => {
            host(hosted, game, home, dt);
            None
        }
        Line::Joining(knock) => joining(knock, token, game, home),
        Line::Guest { way, me, clock } => guest(way, me, clock, game, home, dt),
        Line::Mending(m) => mend(m, token, &net.to, game, home, dt),
    };
    match next {
        None => {}
        Some(Next::Enter(me)) => {
            if let Line::Joining(knock) = std::mem::replace(line, Line::Alone) {
                *line = Line::Guest { way: knock.way, me, clock: 0.0 };
                (game.coop.state, game.coop.says) = (Company::Visiting, String::new());
            }
        }
        Some(Next::Break) => {
            if let Line::Guest { way, me, .. } = std::mem::replace(line, Line::Alone) {
                let seen = way.client.host_addr();
                let old = way.client.is_connected().then_some(way);
                *line = Line::Mending(Mending { me, old, new: None, seen, left: MENDING, retry: 0.5 });
            }
        }
        Some(Next::Back(way)) => {
            if let Line::Mending(m) = std::mem::replace(line, Line::Alone) {
                *line = Line::Guest { way, me: m.me, clock: 0.0 };
                game.play.tell("THE LINE HOLDS AGAIN");
            }
        }
        Some(Next::Leave(why)) => {
            *line = Line::Alone;
            home_again(game, home, why);
        }
    }
    search(game, net, dt);
}

enum Next {
    Enter(Box<Visiting>),
    /// The line broke.
    Break,
    /// And holds again, this way.
    Back(Way),
    Leave(String),
}

fn home_again(game: &mut Game, home: &Home, why: String) {
    let visited = game.coop.state == Company::Visiting;
    (game.coop.state, game.coop.code, game.coop.says) = (Company::Alone, None, why);
    game.coop.chat.clear();
    if visited {
        game.go_home(home);
    } else if game.leaving {
        game.show_title(home);
    } else {
        game.row = 0;
    }
}

fn asked(ask: Ask, game: &mut Game, net: &mut Net, home: &Home) {
    let line = net.line.get();
    match ask {
        Ask::Host { online } if matches!(line, Line::Alone) => match open(online, &game.settings.room) {
            Ok(mut hosted) => {
                let own = |port: u16| local_ip().map(|ip| if port == DEFAULT_PORT { ip.to_string() } else { format!("{ip}:{port}") });
                game.coop.code = match &mut hosted.door {
                    Door::Online(lobby) => {
                        if let Some(code) = lobby.code().filter(|c| *c != game.settings.room) {
                            game.settings.room = code.into();
                            game.keep_settings();
                        }
                        lobby.code().map(pretty_code)
                    }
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
                    *line = Line::Joining(Knock { way: Box::new(way), asked: None });
                    net.to = text;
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
            home_again(game, home, String::new());
        }
        _ => {}
    }
}

fn host(h: &mut Hosted, game: &mut Game, home: &Home, dt: f32) {
    let (house, light) = (&home.house, &home.light);
    // (What the house said itself, the host knows already.)
    let own = std::mem::take(&mut game.play.spread);
    let mut news = Vec::new();
    let mut written: Vec<(u8, String)> = game.coop.chat.outgoing().into_iter().map(|text| (0, text)).collect();
    let mut points: Vec<(u8, Vec3)> = game.coop.ping.take().into_iter().map(|at| (0, at)).collect();
    let mut gone = Vec::new();
    for event in h.door.poll() {
        match event {
            HostEvent::Connected(peer) => h.door_step.push((peer, Instant::now() + MANNERS)),
            HostEvent::Disconnected(peer) => gone.push(peer),
            HostEvent::Message(peer, words) => {
                let Some(says) = Says::read(&words) else { continue };
                if let Some((_, seat)) = h.seats.iter().find(|s| s.0 == peer) {
                    match says {
                        Says::Chat(text) => written.push((*seat, text)),
                        Says::Ping(at) => points.push((*seat, at)),
                        says => h.hosting.hear(*seat, says, &mut game.play, house, light),
                    }
                } else if let Says::Hello { version, name, token } = says {
                    let back = h.hosting.known(version, token);
                    if let Some(i) = h.seats.iter().position(|s| Some(s.1) == back) {
                        // (Their old line, if it is still there, is not to hear a word more.)
                        let (old, _) = h.seats.remove(i);
                        h.door.host().kick(old);
                        gone.retain(|p| *p != old);
                    }
                    match back.map_or_else(|| h.hosting.admit(version, &name, token), Ok) {
                        Ok(seat) => {
                            h.door_step.retain(|d| d.0 != peer);
                            h.seats.push((peer, seat));
                            let world = h.hosting.world(seat, &game.shared.name, &game.play);
                            h.door.host().send(peer, &Hears::Welcome { seat, host: game.name(), world }.write());
                            news.push(News::of(Kind::People, format!("{} {}", h.hosting.name(seat), if back.is_some() { "IS BACK" } else { "CAME IN" })));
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
            news.extend(h.hosting.part(seat, &mut game.play, house, light).map(|name| News::of(Kind::People, format!("{name} WENT HOME"))));
        }
    }
    h.hosting.show(&mut game.play);
    for line in &news {
        game.play.noted(line);
    }
    for line in own.into_iter().chain(news) {
        let words = Hears::News(line).write();
        for (peer, _) in &h.seats {
            h.door.host().send(*peer, &words);
        }
    }
    for (seat, at) in points {
        // (Their own they have seen already, and so has the host.)
        if seat == 0 || game.play.pinged(seat, at) {
            for (peer, _) in h.seats.iter().filter(|s| s.1 != seat) {
                h.door.host().send(*peer, &Hears::Ping { seat, at }.write());
            }
        }
    }
    // (Everybody reads it in the order in which it came to the host.)
    for (seat, text) in written {
        let name = if seat == 0 { name_of(&game.shared.name) } else { h.hosting.name(seat).to_string() };
        if game.hears_from(seat, &name, &text) {
            for (peer, _) in &h.seats {
                h.door.host().send(*peer, &Hears::Chat { seat, name: name.clone(), text: text.clone() }.write());
            }
        }
    }
    h.hosting.watch(&game.play, dt);
    h.clock += dt;
    h.sure_clock += dt;
    // (A house full of plants is a long message: then it is said less often, for the sake of slow lines.)
    let every = HOUSE_EVERY * (game.play.pots.len() as f32 / MANY_POTS).max(1.0);
    if h.clock > every {
        h.clock = 0.0;
        // Now and then it is said so that it surely arrives: of a long message some part is soon lost on a bad line.
        let sure = h.sure_clock > SURE_EVERY;
        if sure {
            h.sure_clock = 0.0;
        }
        for (peer, seat) in &h.seats {
            let world = Hears::World(h.hosting.world(*seat, &game.shared.name, &game.play));
            if sure { h.door.host().send(*peer, &world.write()) } else { h.door.host().send_latest(*peer, &world.write()) }
        }
    }
    h.people_clock += dt;
    if h.people_clock > PEOPLE_EVERY {
        // (What is over counts for the next, or it would be as often as frames happen to fall.)
        h.people_clock = (h.people_clock - PEOPLE_EVERY).min(PEOPLE_EVERY);
        let people = Hears::People(h.hosting.people(&game.shared.name, &game.play), h.hosting.busy(&game.play)).write();
        for (peer, _) in &h.seats {
            h.door.host().send_latest(*peer, &people);
        }
    }
    h.door.host().flush();
    if let Some(beacon) = &h.beacon {
        beacon.poll(h.port, &game.name(), "", h.hosting.many() as u8);
    }
    let reach = if let Door::Online(lobby) = &h.door { lobby.reach() } else { Reach::Near };
    let now = (h.hosting.many(), reach);
    if h.said != now {
        h.said = now;
        game.coop.says = match now {
            (1, Reach::Asking) => "MAKING THE CODE KNOWN. THIS CAN TAKE A MOMENT".into(),
            (1, Reach::Unanswered) => "NOBODY OUT THERE ANSWERS. ONLY FRIENDS ON YOUR OWN NETWORK CAN COME IN".into(),
            (1, Reach::Strict) => STRICT.into(),
            (1, Reach::Anywhere) => "THE CODE WORKS NOW. YOU CAN GO ON PLAYING WHILE YOU WAIT".into(),
            (1, Reach::Near) => "WAITING FOR FRIENDS. YOU CAN GO ON PLAYING".into(),
            (many, _) => format!("{many} OF {MOST_PEOPLE} PEOPLE IN THE HOUSE"),
        };
    }
}

/// What came of knocking so far.
enum Answer {
    Not(&'static str),
    Welcome { seat: u8, host: String, world: Box<World> },
    No(String),
}

fn knocks(knock: &mut Knock, token: u64, game: &Game) -> Answer {
    let way = &mut knock.way;
    for event in way.poll() {
        match event {
            ClientEvent::Message(words) => match Hears::read(&words) {
                Some(Hears::Welcome { seat, host, world }) => return Answer::Welcome { seat, host, world: Box::new(world) },
                Some(Hears::No(why)) => return Answer::No(why),
                _ => {}
            },
            ClientEvent::Disconnected => return Answer::No("THE HOST CLOSED THE DOOR".into()),
        }
    }
    match way.progress() {
        Progress::LookingUp => Answer::Not("LOOKING FOR THE HOUSE. THIS CAN TAKE A MINUTE"),
        Progress::Connecting => Answer::Not("FOUND IT. KNOCKING"),
        Progress::Failed(why) => Answer::No(why.into()),
        Progress::Connected => {
            let since = *knock.asked.get_or_insert_with(|| {
                way.client.send(&Says::Hello { version: VERSION, name: game.name(), token }.write());
                way.client.flush();
                Instant::now()
            });
            if since.elapsed() > MANNERS { Answer::No("THE HOST DID NOT ANSWER".into()) } else { Answer::Not("GOING IN") }
        }
    }
}

fn joining(knock: &mut Knock, token: u64, game: &mut Game, home: &Home) -> Option<Next> {
    match knocks(knock, token, game) {
        Answer::Not(yet) => {
            game.coop.says = yet.into();
            None
        }
        Answer::Welcome { seat, host, world } => {
            let me = game.visit(seat, *world, home);
            game.play.tell(format!("WELCOME TO THE HOUSE OF {host}"));
            Some(Next::Enter(Box::new(me)))
        }
        Answer::No(why) => Some(Next::Leave(why)),
    }
}

/// The line broke in the middle of things. The guest stays where they are, and goes on as soon as there is a way again.
fn mend(m: &mut Mending, token: u64, to: &str, game: &mut Game, home: &Home, dt: f32) -> Option<Next> {
    m.me.did(&mut game.play);
    m.left -= dt;
    m.retry -= dt;
    game.coop.says = "THE LINE BROKE. MENDING IT".into();
    game.play.tell("THE LINE BROKE. MENDING IT");
    if !m.new.as_ref().is_some_and(|new| new.way.client.is_established()) && let Some(mut old) = m.old.take() {
        // (Once a new one is through, the host has given it the seat.)
        let holds = hears(&mut old, &mut m.me, game, home) && old.client.is_connected();
        if holds && old.client.silent_for() < LOST {
            return Some(Next::Back(old));
        }
        m.old = holds.then_some(old);
    }
    if let Some(new) = &mut m.new {
        match knocks(new, token, game) {
            Answer::Not(_) => {}
            Answer::Welcome { seat, world, .. } => {
                game.visit_again(&mut m.me, seat, *world, home);
                return m.new.take().map(|new| Next::Back(new.way));
            }
            Answer::No(why) => {
                debug!("not back in yet: {why}");
                m.new = None;
            }
        }
    } else if m.retry <= 0.0 && m.left > 0.0 {
        m.retry = TRY_EVERY;
        if let Ok(mut way) = Attempt::join(to, Boards::chosen()) {
            way.client.add_candidates(m.seen.as_slice());
            m.new = Some(Knock { way: Box::new(way), asked: None });
        }
    }
    (m.left <= 0.0).then(|| Next::Leave("THE CONNECTION WAS LOST".into()))
}

/// Takes in what the host said. False if they said goodbye.
fn hears(way: &mut Way, me: &mut Visiting, game: &mut Game, home: &Home) -> bool {
    let mut stays = true;
    for event in way.poll() {
        match event {
            ClientEvent::Message(words) => match Hears::read(&words) {
                Some(Hears::World(world)) => me.hear(world, &mut game.play, &home.house, &home.light),
                Some(Hears::People(people, busy)) => me.see(people, busy, &mut game.play, &home.house, &home.light),
                Some(Hears::News(news)) => game.play.noted(&news),
                Some(Hears::Ping { seat, at }) => drop(game.play.pinged(seat, at)),
                Some(Hears::Chat { seat, name, text }) => drop(game.hears_from(seat, &name_of(&name), &text)),
                _ => {}
            },
            ClientEvent::Disconnected => stays = false,
        }
    }
    stays
}

fn guest(way: &mut Way, me: &mut Visiting, clock: &mut f32, game: &mut Game, home: &Home, dt: f32) -> Option<Next> {
    me.did(&mut game.play);
    let before = way.client.silent_for();
    if !hears(way, me, game, home) {
        // Whoever closes the house says so. If nothing was heard for a while, they only gave this line up.
        return Some(if before > QUIET { Next::Break } else { Next::Leave("THE HOST HAS CLOSED THE HOUSE".into()) });
    }
    let quiet = way.client.silent_for();
    if quiet > LOST {
        return Some(Next::Break);
    }
    if quiet > QUIET {
        game.play.tell("WAITING FOR THE HOST");
    }
    *clock += dt;
    if *clock > SELF_EVERY {
        *clock = (*clock - SELF_EVERY).min(SELF_EVERY);
        say(&mut way.client, me, game);
    }
    let many = game.play.others.len() + 1;
    game.coop.says = format!("{many} OF {MOST_PEOPLE} PEOPLE IN THE HOUSE");
    None
}

fn say(client: &mut Client<Words, Words>, me: &mut Visiting, game: &mut Game) {
    for text in game.coop.chat.outgoing() {
        client.send(&Says::Chat(text).write());
    }
    if let Some(at) = game.coop.ping.take() {
        client.send(&Says::Ping(at).write());
    }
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
    use crate::{house::CABIN, play::{Pick, Tool, Wish}, testing::{home, look_from}};

    /// Two games on one machine, over a real socket.
    #[test]
    fn a_friend_comes_in_waters_a_plant_and_goes_home() {
        const FRAME: f32 = 1.0 / 60.0;
        let home = home();
        let start = |name: &str| {
            let mut g = Game::open(home);
            g.leave_stage();
            (g.begun, g.shared.name) = (true, name.into());
            (g, Net::default())
        };
        let ((mut a, mut an), (mut b, mut bn)) = (start("ANN"), start("BEN"));
        a.coop.ask = Some(Ask::Host { online: false });
        frame(&mut a, &mut an, home, FRAME);
        assert_eq!(a.coop.state, Company::HostingLocal, "{}", a.coop.says);
        let Line::Host(hosted) = an.line.get() else { panic!("no house is open") };
        b.coop.ask = Some(Ask::Join(format!("127.0.0.1:{}", hosted.port)));
        let play = |a: &mut Game, an: &mut Net, b: &mut Game, bn: &mut Net, w: Wish, frames: usize| {
            for _ in 0..frames {
                a.play.step(&Wish::default(), &home.house, &home.light, FRAME);
                frame(a, an, home, FRAME);
                if b.coop.state == Company::Visiting {
                    b.play.step(&w, &home.house, &home.light, FRAME);
                }
                frame(b, bn, home, FRAME);
                std::thread::sleep(Duration::from_millis(3));
            }
        };
        play(&mut a, &mut an, &mut b, &mut bn, Wish::default(), 200);
        assert_eq!((b.coop.state, a.play.others.len(), b.play.others.len()), (Company::Visiting, 1, 1), "{}", b.coop.says);
        assert_eq!((a.play.others[0].name.as_str(), b.play.others[0].name.as_str()), ("BEN", "ANN"));
        // The snake plant beside the stove.
        let id = b.play.pots.iter().find(|p| p.at.y == 0.0).expect("it").id;
        let wet = |g: &Game| g.play.pots.iter().find(|p| p.id == id).expect("it").wet;
        let before = wet(&a);
        look_from(&mut b.play, CABIN + Vec3::new(1.5, 0.0, 1.5), CABIN + Vec3::new(0.5, 0.25, 1.85));
        play(&mut a, &mut an, &mut b, &mut bn, Wish { pick: Some(Pick { tool: Tool::Water, kind: None }), using: true, used: true, ..Wish::default() }, 60);
        play(&mut a, &mut an, &mut b, &mut bn, Wish::default(), 60);
        assert!(wet(&a) > before + 0.05 && (wet(&a) - wet(&b)).abs() < 0.03, "{before} {} {}", wet(&a), wet(&b));
        // What either writes both can read, in the same order, and as tidy as names are.
        for (guest, text) in [(true, " water this one "), (false, "I DO")] {
            let who = if guest { &mut b } else { &mut a };
            who.coop.chat.open();
            who.coop.chat.writing = Some(text.into());
            who.coop.chat.send();
            play(&mut a, &mut an, &mut b, &mut bn, Wish::default(), 40);
        }
        for g in [&a, &b] {
            let lines: Vec<_> = g.coop.chat.lines.iter().map(|l| (l.seat, l.name.as_str(), l.text.as_str())).collect();
            assert_eq!(lines, [(1, "BEN", "WATER THIS ONE"), (0, "ANN", "I DO")]);
        }
        // The host closes the house: the guest is back in their own.
        a.coop.ask = Some(Ask::Part);
        play(&mut a, &mut an, &mut b, &mut bn, Wish::default(), 100);
        assert_eq!((a.coop.state, b.coop.state, a.play.others.len()), (Company::Alone, Company::Alone, 0));
        assert!(b.paused && b.coop.says.contains("CLOSED") && b.own().pots.len() == 3);
    }

    /// The guest's line is dead for a while, and then they are back in the same seat with what they did meanwhile.
    #[test]
    fn a_line_that_broke_is_mended() {
        const FRAME: f32 = 1.0 / 60.0;
        let home = home();
        let start = |name: &str| {
            let mut g = Game::open(home);
            g.leave_stage();
            (g.begun, g.shared.name) = (true, name.into());
            (g, Net::default())
        };
        let ((mut a, mut an), (mut b, mut bn)) = (start("ANN"), start("BEN"));
        a.coop.ask = Some(Ask::Host { online: false });
        frame(&mut a, &mut an, home, FRAME);
        let Line::Host(hosted) = an.line.get() else { panic!("no house is open") };
        b.coop.ask = Some(Ask::Join(format!("127.0.0.1:{}", hosted.port)));
        let both = |a: &mut Game, an: &mut Net, b: &mut Game, bn: &mut Net, until: &dyn Fn(&Game, &mut Net) -> bool| {
            for _ in 0..1500 {
                for (g, n) in [(&mut *a, &mut *an), (&mut *b, &mut *bn)] {
                    g.play.step(&Wish::default(), &home.house, &home.light, FRAME);
                    frame(g, n, home, FRAME);
                }
                if until(b, bn) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            panic!("it never came to that: {}", b.coop.says);
        };
        both(&mut a, &mut an, &mut b, &mut bn, &|b, _| b.coop.state == Company::Visiting && b.play.others.len() == 1);
        // The old line never comes back.
        let line = std::mem::replace(bn.line.get(), Line::Alone);
        let Line::Guest { mut me, .. } = line else { panic!("not a guest") };
        let id = b.play.pots.iter().find(|p| p.at.y == 0.0).expect("the snake plant").id;
        b.play.acts.push(crate::coop::Act::Water { id, by: 0.3 });
        me.did(&mut b.play);
        *bn.line.get() = Line::Mending(Mending { me, old: None, new: None, seen: None, left: MENDING, retry: 0.0 });
        let before = a.play.pots.iter().find(|p| p.id == id).expect("it").wet;
        both(&mut a, &mut an, &mut b, &mut bn, &|_, bn| matches!(bn.line.get(), Line::Guest { .. }));
        // (And time for the words of it to go there.)
        for _ in 0..30 {
            both(&mut a, &mut an, &mut b, &mut bn, &|b, _| b.play.others.len() == 1);
        }
        let Line::Host(h) = an.line.get() else { panic!("the house is closed") };
        assert_eq!((h.seats.len(), h.seats[0].1, h.hosting.many()), (1, 1, 2), "in their own seat");
        let wet = |g: &Game| g.play.pots.iter().find(|p| p.id == id).expect("it").wet;
        assert!(wet(&a) > before + 0.05, "what they did meanwhile counts: {before} {} {}", wet(&a), wet(&b));
        assert_eq!(b.coop.state, Company::Visiting);
    }

    /// One player of `NAT_PLAYERS=(this program) tools/nat_test.sh`, in a house of their own behind a router: hosts, or
    /// joins with the code and waters a plant, while one packet in twenty gets lost.
    #[test]
    #[ignore = "a part of tools/nat_test.sh"]
    fn one_side_of_two_houses() {
        const FRAME: Duration = Duration::from_millis(16);
        const LOSS: f32 = 0.05;
        const CODE: &str = "K7Q4MZ";
        let (home, began) = (home(), Instant::now());
        let hosts = std::env::var("OZ_SIDE").is_ok_and(|side| side == "host");
        let (mut g, mut net) = (Game::open(home), Net::default());
        g.leave_stage();
        (g.begun, g.settings.room, g.shared.name) = (true, CODE.into(), if hosts { "ANN" } else { "BEN" }.into());
        g.coop.ask = Some(if hosts { Ask::Host { online: true } } else { Ask::Join(CODE.into()) });
        let (mut said, mut entered, mut seen, mut moves) = (String::new(), None, Vec3::ZERO, 0);
        while began.elapsed() < Duration::from_secs(if hosts { 40 } else { 32 }) {
            // The host walks to and fro, and the guest counts how often they are seen to move.
            let along = if (began.elapsed().as_secs() / 2).is_multiple_of(2) { 1.0 } else { -1.0 };
            let wish = if hosts { Wish { walk: Vec2::new(along, 0.0), ..Wish::default() } } else { Wish::default() };
            g.play.step(&wish, &home.house, &home.light, FRAME.as_secs_f32());
            frame(&mut g, &mut net, home, FRAME.as_secs_f32());
            if said != g.coop.says {
                said.clone_from(&g.coop.says);
                println!("{:.1} s: {said}", began.elapsed().as_secs_f32());
            }
            match net.line.get() {
                Line::Host(h) => h.door.host().simulate_loss(LOSS),
                Line::Guest { way, .. } => way.client.simulate_loss(LOSS),
                Line::Alone if !hosts => panic!("NOT THROUGH: {said}"),
                _ => {}
            }
            if g.coop.state == Company::Visiting && !hosts {
                let since = *entered.get_or_insert_with(Instant::now);
                if let Some(host) = g.play.others.first().filter(|o| o.body.feet != seen) {
                    (seen, moves) = (host.body.feet, moves + 1);
                }
                if since.elapsed() > Duration::from_secs(8) {
                    println!("GUEST: IN AFTER {:.1} s, SAW THE HOST MOVE {:.0} TIMES A SECOND", (since - began).as_secs_f32(), moves as f32 / 8.0);
                    return;
                }
            }
            std::thread::sleep(FRAME);
        }
        assert!(hosts, "NOT THROUGH: {said}");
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
