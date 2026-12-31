//! Playing over the internet, straight from one computer to another. One player hosts a room;
//! everyone stays in it between races, and picks maps, readies up and races again from there.
//!
//! [`Room`] is the whole of it as plain rules: the host runs it, everyone else holds a copy that
//! is sent whenever it changes. Marbles are moved by the player they belong to.

use crate::{
    campaign::{self, LEVELS_PER_WORLD},
    controls::{Do, Hold},
    endless::{self, Plan},
    level::{Kind, Level},
    marbles::{DESIGNS, Tailor, Wardrobe},
    menus::{Page, Pages},
    race::{Launch, Phase, Racer, Remote, Rig, Run, Scene, Source, line_up},
    save::Settings,
    sound::{Fx, Speaker},
    stage::{Kit, Stage},
    together::{self, Change, Hand},
};
use bevy::{prelude::*, camera::visibility::RenderLayers};
use oz_net::{
    ClientEvent, HostEvent,
    lan::{Beacon, Finder, Found},
    meet::{Attempt, Lobby, Progress},
    rendezvous::Boards,
};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const PORT: u16 = 27_660;
/// Goes up when old and new games would not understand each other.
const VERSION: u16 = 4;
pub const MOST: usize = 8;
/// What the local network is asked for.
const GAME: &str = " SLIPSTONE";
/// How long the others get once someone is home, and how long the result stands.
const LAST_CALL: f32 = 45.0;
const RESULT: f32 = 9.0;
/// ...and the end of a cup.
const PODIUM: f32 = 16.0;
/// Not a word for this long: a guest tries to get back in, and later the host gives them up.
/// (Longer than the slowest computer needs to load a map.)
const LOST: Duration = Duration::from_secs(8);
const GIVEN_UP: Duration = Duration::from_secs(14);
/// Most are ready: the rest have this long.
const HURRY: f32 = 20.0;
/// Minutes an endless run may take in a room; 0 = until everyone is out.
pub const LIMITS: [u8; 5] = [0, 2, 3, 5, 10];
pub const CUPS: [u8; 5] = [0, 3, 5, 8, 12];
const POINTS: [u32; 8] = [10, 7, 5, 4, 3, 2, 1, 1];
pub const PHRASES: [&str; 12] = ["HELLO!", "NICE!", "GOOD RACE", "ONE MORE", "ANOTHER MAP?", "WAIT FOR ME", "BACK IN A MINUTE", "SO CLOSE", "HAHA", "OOPS", "READY UP!", "BYE!"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Member {
    pub id: u32,
    pub name: String,
    pub design: u8,
    pub trail: u8,
    pub ready: bool,
    /// On the course of this round, not only in the room.
    pub racing: bool,
    pub loaded: bool,
    /// This round's time; 0 = gave up.
    pub time: Option<u32>,
    pub best: u32,
    pub wins: u32,
    pub points: u32,
    pub ping: u16,
    /// Metres of this endless run.
    pub far: u32,
    /// In the level that is being built together.
    pub building: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub enum Part {
    #[default]
    Gathering,
    /// Everyone puts up the course.
    Loading,
    Racing,
    Results,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
pub enum After {
    /// Back to the room, to choose together.
    #[default]
    Room,
    NextLevel,
    SameAgain,
    AnyMap,
}

impl After {
    pub fn title(self) -> &'static str {
        ["CHOOSE AGAIN", "NEXT LEVEL", "SAME AGAIN", "ANY MAP"][self as usize]
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Room {
    pub members: Vec<Member>,
    pub part: Part,
    pub round: u32,
    pub level: String,
    pub world: u8,
    /// Its place in the campaign.
    pub number: Option<u16>,
    pub par: u32,
    /// Anyone may choose the map, not only the host.
    pub open: bool,
    /// Marbles have their own natures.
    pub powers: bool,
    pub after: After,
    /// Seconds in this part.
    pub time: f32,
    /// The last few things said.
    pub talk: Vec<String>,
    /// Lines said since the room opened, so a copy knows which are new.
    pub said: u32,
    /// What friends type to come here.
    pub code: String,
    /// Races in a cup (0: no cup), how many are done, and who won it.
    pub cup: u8,
    pub raced: u8,
    pub champion: Option<String>,
    /// Seconds until it starts by itself, now that most are ready.
    pub starts: Option<f32>,
    /// Seconds the last ones have left to come home.
    pub last: Option<f32>,
    /// No level but an endless run: whoever gets farthest wins.
    pub endless: Option<Plan>,
    pub limit: u8,
    /// The level being built together: a number for it, and its name.
    pub site: Option<(u32, String)>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Up {
    Hello { version: u16, name: String, design: u8, trail: u8 },
    Look { design: u8, trail: u8 },
    Ready(bool),
    Pick { level: Vec<u8>, number: Option<u16> },
    Loaded(u32),
    Here(Spot),
    Finished { round: u32, ms: u32 },
    /// Off the course, back in the room.
    Left,
    Say(u8),
    /// Before Hello: who this is, should the line break and they come back.
    Token(u64),
    Chat(String),
    /// Roll an endless run of this kind.
    Endless(Plan),
    /// How far an endless run went, when it is over.
    Far { round: u32, metres: u32 },
    /// A level to build together from here on.
    Site(Vec<u8>),
    /// In or out of it.
    Build(bool),
    Edit(Vec<Change>),
    Hand(Hand),
    /// Race what has been built, builders and all.
    RaceSite,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Down {
    Welcome(u32),
    Sorry(String),
    Room(Room),
    Level(Vec<u8>),
    /// Milliseconds until GO.
    Go { round: u32, ms: u32 },
    Spots(Vec<(u32, Spot)>),
    /// A stretch of an endless run: its level and the points of the way.
    Stretch { plan: Plan, n: u32, level: Vec<u8>, way: Vec<[f32; 3]> },
    Site(Vec<u8>),
    Edit { from: u32, changes: Vec<Change> },
    Hands(Vec<(u32, Hand)>),
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct Spot {
    pub round: u32,
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    /// Checkpoints and gems, or metres.
    pub progress: u32,
    pub cuts: u32,
    pub stretch: u32,
}

/// Who hears it: one, or all.
type Letter = (Option<u32>, Down);

const REMOVED: &str = "THE HOST TOOK YOU OUT OF THE ROOM";
const CLOSED: &str = "THE HOST CLOSED THE ROOM";

fn tidy(name: &str) -> String {
    let name: String = name.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(12).collect();
    if name.trim().is_empty() { "PLAYER".into() } else { name.to_ascii_uppercase() }
}

/// What someone typed, fit to be shown.
fn clean(text: &str) -> String {
    let text: String = text.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(60).collect();
    text.trim().to_ascii_uppercase()
}

/// Someone who left, should they come back.
struct Gone {
    name: String,
    token: u64,
    points: u32,
    wins: u32,
    best: u32,
}

/// The room as its host keeps it.
pub struct Keeper {
    pub room: Room,
    pub level: Level,
    bytes: Vec<u8>,
    out: Vec<Letter>,
    changed: bool,
    spots: Vec<(u32, Spot)>,
    first_home: Option<f32>,
    told: f32,
    tokens: Vec<(u32, u64)>,
    gone: Vec<Gone>,
    banned: Vec<u64>,
    /// To be cut off once they have heard why.
    out_you_go: Vec<u32>,
    /// Someone chose what comes next while the result stood.
    picked: bool,
    /// Stretches of this run made and sent so far.
    given: u32,
    /// The course chosen was raced already: an endless one is laid anew for the next round.
    raced_it: bool,
    site: Option<Level>,
    hands: Vec<(u32, Hand)>,
}

impl Keeper {
    pub fn new(name: &str, design: u8, trail: u8) -> Self {
        let mut k = Self { room: Room { open: true, powers: false, ..default() }, level: Level::default(), bytes: Vec::new(), out: Vec::new(), changed: true, spots: Vec::new(), first_home: None, told: 0.0, tokens: Vec::new(), gone: Vec::new(), banned: Vec::new(), out_you_go: Vec::new(), picked: false, given: 0, raced_it: false, site: None, hands: Vec::new() };
        k.room.limit = 5;
        k.room.members.push(Member { id: 0, name: tidy(name), design, trail, ..default() });
        k.choose(campaign::all()[0].level.clone(), Some(0));
        k
    }

    fn member(&mut self, id: u32) -> Option<&mut Member> {
        self.room.members.iter_mut().find(|m| m.id == id)
    }

    fn talk(&mut self, line: String) {
        self.room.talk.push(line);
        self.room.said += 1;
        let more = self.room.talk.len().saturating_sub(6);
        self.room.talk.drain(..more);
        self.changed = true;
    }

    fn choose(&mut self, level: Level, number: Option<u16>) {
        self.room.endless = None;
        self.bytes = level.to_bytes();
        (self.room.level, self.room.world, self.room.number, self.room.par) = (level.name.clone(), level.world, number, level.par);
        self.raced_it = false;
        self.level = level;
        self.out.push((None, Down::Level(self.bytes.clone())));
        self.changed = true;
    }

    /// The next endless course: new every time, but of the same kind.
    fn lay(&mut self, plan: Plan) {
        let plan = Plan { seed: oz_net::random_u64(), ..plan.sane() };
        let first = endless::stretch(&plan, 0);
        self.choose(first.entry.level.clone(), None);
        self.room.endless = Some(plan);
        self.room.level = format!("ENDLESS: {}", endless::STYLES[plan.style as usize]);
        self.given = 0;
        self.give(plan);
    }

    /// Sends stretches while there are ready ones: always two more than anyone has got to.
    fn give(&mut self, plan: Plan) {
        let ahead = self.spots.iter().filter(|s| s.1.round == self.room.round).map(|s| s.1.stretch).max().unwrap_or(0).min(self.given) + 2;
        while self.given <= ahead && let Some(s) = endless::ready(&plan, self.given) {
            let (level, way) = endless::pack(&s);
            self.out.push((None, Down::Stretch { plan, n: self.given, level, way }));
            self.given += 1;
        }
    }

    fn may(&self, from: u32) -> bool {
        (from == 0 || self.room.open) && matches!(self.room.part, Part::Gathering | Part::Results)
    }

    pub fn hear(&mut self, from: u32, up: Up) {
        if self.member(from).is_none() && !matches!(up, Up::Hello { .. } | Up::Token(_)) {
            return;
        }
        match up {
            Up::Token(token) => {
                self.tokens.retain(|t| t.0 != from);
                self.tokens.push((from, token));
                return;
            }
            Up::Hello { version, name, design, trail } => {
                if version != VERSION {
                    self.out.push((Some(from), Down::Sorry("ONE OF YOU HAS AN OLDER VERSION OF THE GAME".into())));
                    return;
                }
                let token = self.tokens.iter().find(|t| t.0 == from).map_or(0, |t| t.1);
                if token != 0 && self.banned.contains(&token) {
                    self.out.push((Some(from), Down::Sorry(REMOVED.into())));
                    return;
                }
                // Back on a new line before the old one was given up: that one goes.
                let old = self.tokens.iter().find(|t| token != 0 && t.1 == token && t.0 != from).map(|t| t.0).filter(|id| *id != 0);
                if let Some(old) = old {
                    self.gone(old);
                    self.out_you_go.push(old);
                }
                if self.room.members.len() >= MOST {
                    self.out.push((Some(from), Down::Sorry("THE ROOM IS FULL".into())));
                    return;
                }
                if self.member(from).is_some() {
                    return;
                }
                let mut name = tidy(&name);
                while self.room.members.iter().any(|m| m.name == name) {
                    name = format!("{} 2", name.chars().take(10).collect::<String>());
                    if self.room.members.iter().any(|m| m.name == name) {
                        name = format!("PLAYER {from}");
                    }
                }
                let before = self.gone.iter().position(|g| token != 0 && g.token == token || g.name == name).map(|i| self.gone.remove(i));
                self.talk(format!("{name} {}", if before.is_some() { "IS BACK" } else { "CAME IN" }));
                let (points, wins, best) = before.map_or((0, 0, 0), |g| (g.points, g.wins, g.best));
                self.room.members.push(Member { id: from, name, design: design.min(DESIGNS.len() as u8 - 1), trail, points, wins, best, ..default() });
                self.out.push((Some(from), Down::Welcome(from)));
                self.out.push((Some(from), Down::Level(self.bytes.clone())));
            }
            Up::Endless(plan) => {
                if self.may(from) {
                    let who = self.member(from).unwrap().name.clone();
                    self.lay(plan);
                    self.talk(format!("{who} CHOSE {}", self.room.level));
                    self.picked = self.room.part == Part::Results;
                    self.room.members.iter_mut().for_each(|m| m.ready = m.id == from && m.ready);
                }
            }
            Up::Far { round, metres } => {
                if round == self.room.round {
                    let m = self.member(from).unwrap();
                    m.far = m.far.max(metres);
                }
            }
            Up::Site(bytes) => {
                if (from == 0 || self.room.open) && !self.room.members.iter().any(|m| m.building)
                    && let Some(level) = Level::from_bytes_even_empty(&bytes)
                {
                    let who = self.member(from).unwrap().name.clone();
                    let id = self.room.site.as_ref().map_or(1, |s| s.0 + 1);
                    self.room.site = Some((id, level.name.clone()));
                    self.site = Some(level);
                    self.talk(format!("{who} STARTED A LEVEL TO BUILD TOGETHER"));
                }
            }
            Up::Build(on) => {
                let Some(site) = &self.site else { return };
                let bytes = site.to_bytes();
                let m = self.member(from).unwrap();
                let (new, who) = (on && !m.building, m.name.clone());
                (m.building, m.ready) = (on, m.ready && !on);
                self.hands.retain(|h| h.0 != from);
                if on {
                    self.out.push((Some(from), Down::Site(bytes)));
                }
                if new {
                    self.talk(format!("{who} IS BUILDING"));
                }
            }
            Up::Edit(changes) => {
                if let Some(site) = self.site.as_mut().filter(|_| changes.len() <= 2 * crate::level::MAX_PIECES + 8) {
                    together::apply(site, &changes);
                    if let Some(s) = self.room.site.as_mut().filter(|s| s.1 != site.name) {
                        s.1.clone_from(&site.name);
                        self.changed = true;
                    }
                    for m in self.room.members.iter().filter(|m| m.building) {
                        self.out.push((Some(m.id), Down::Edit { from, changes: changes.clone() }));
                    }
                }
                return;
            }
            Up::Hand(hand) => {
                self.hands.retain(|h| h.0 != from);
                self.hands.push((from, hand));
                return;
            }
            Up::RaceSite => {
                if let Some(site) = self.site.clone().filter(|l| self.may(from) && l.has(Kind::Start) && l.has(Kind::Goal)) {
                    self.choose(site, None);
                    self.start_with(true);
                }
            }
            Up::Look { design, trail } => {
                let m = self.member(from).unwrap();
                (m.design, m.trail) = (design.min(DESIGNS.len() as u8 - 1), trail);
            }
            Up::Ready(on) => {
                self.member(from).unwrap().ready = on;
            }
            Up::Pick { level, number } => {
                if (from == 0 || self.room.open) && matches!(self.room.part, Part::Gathering | Part::Results)
                    && let Some(level) = Level::from_bytes(&level)
                {
                    let who = self.member(from).unwrap().name.clone();
                    self.talk(format!("{who} CHOSE {}", level.name));
                    self.choose(level, number);
                    self.picked = self.room.part == Part::Results;
                    // A new map: everyone says again that they want it.
                    self.room.members.iter_mut().for_each(|m| m.ready = m.id == from && m.ready);
                }
            }
            Up::Loaded(round) => {
                if round == self.room.round {
                    self.member(from).unwrap().loaded = true;
                }
            }
            Up::Here(spot) => {
                if spot.round == self.room.round {
                    match self.spots.iter_mut().find(|s| s.0 == from) {
                        Some(s) => s.1 = spot,
                        None => self.spots.push((from, spot)),
                    }
                }
                return;
            }
            Up::Finished { round, ms } => {
                if round == self.room.round && self.room.part == Part::Racing {
                    let (now, endless) = (self.room.time, self.room.endless.is_some());
                    let m = self.member(from).unwrap();
                    if m.racing && m.time.is_none() {
                        m.time = Some(ms.max(1));
                        let name = m.name.clone();
                        if endless {
                            let line = format!("{name} IS OUT AT {} M", m.far);
                            self.talk(line);
                            return;
                        }
                        self.first_home.get_or_insert(now);
                        let first = self.room.members.iter().filter(|m| m.time.is_some_and(|t| t > 0)).count() == 1;
                        if first && self.room.members.iter().filter(|m| m.racing).count() > 2 {
                            self.talk(format!("{name} IS HOME FIRST"));
                        }
                    }
                }
            }
            Up::Left => {
                let m = self.member(from).unwrap();
                m.time = m.time.or(m.racing.then_some(0));
                m.ready = false;
            }
            Up::Say(n) => {
                let who = self.member(from).unwrap().name.clone();
                self.talk(format!("{who}: {}", PHRASES[n as usize % PHRASES.len()]));
            }
            Up::Chat(text) => {
                let (who, text) = (self.member(from).unwrap().name.clone(), clean(&text));
                if !text.is_empty() {
                    self.talk(format!("{who}: {text}"));
                }
            }
        }
        self.changed = true;
    }

    pub fn gone(&mut self, id: u32) {
        if let Some(i) = self.room.members.iter().position(|m| m.id == id) {
            let m = self.room.members.remove(i);
            self.talk(format!("{} LEFT", m.name));
            let token = self.tokens.iter().find(|t| t.0 == id).map_or(0, |t| t.1);
            self.gone.push(Gone { name: m.name, token, points: m.points, wins: m.wins, best: m.best });
        }
        self.tokens.retain(|t| t.0 != id);
        self.spots.retain(|s| s.0 != id);
        self.hands.retain(|h| h.0 != id);
    }

    /// Out of the room, and not to come back.
    pub fn remove(&mut self, id: u32) {
        if id != 0 && self.member(id).is_some() {
            self.banned.extend(self.tokens.iter().filter(|t| t.0 == id && t.1 != 0).map(|t| t.1));
            self.gone(id);
            self.out.push((Some(id), Down::Sorry(REMOVED.into())));
            self.out_you_go.push(id);
        }
    }

    /// Whoever is still rolling is out; the result stands.
    pub fn end(&mut self) {
        if self.room.part == Part::Racing {
            self.room.members.iter_mut().filter(|m| m.racing && m.time.is_none()).for_each(|m| m.time = Some(0));
        }
    }

    pub fn set_cup(&mut self, races: u8) {
        self.room.cup = races;
        self.fresh_cup();
    }

    fn fresh_cup(&mut self) {
        (self.room.raced, self.room.champion) = (0, None);
        self.gone.iter_mut().for_each(|g| g.points = 0);
        self.room.members.iter_mut().for_each(|m| m.points = 0);
    }

    fn choose_any(&mut self) {
        let all = campaign::all();
        let mut n = oz_net::random_u64() as usize % all.len();
        if Some(n as u16) == self.room.number {
            n = (n + 1) % all.len();
        }
        self.choose(all[n].level.clone(), Some(n as u16));
    }

    /// Whoever is building goes on building.
    pub fn start(&mut self) {
        self.start_with(false);
    }

    fn start_with(&mut self, builders: bool) {
        if matches!(self.room.part, Part::Gathering | Part::Results) {
            if self.room.champion.is_some() {
                self.fresh_cup();
            }
            self.room.round += 1;
            (self.room.starts, self.room.last, self.picked) = (None, None, false);
            if let Some(plan) = self.room.endless.filter(|_| self.raced_it) {
                self.lay(plan);
            }
            self.raced_it = true;
            self.enter(Part::Loading);
            self.spots.clear();
            self.first_home = None;
            for m in &mut self.room.members {
                (m.racing, m.loaded, m.time, m.ready, m.far) = (builders || !m.building, false, None, false, 0);
            }
        }
    }

    fn enter(&mut self, part: Part) {
        self.room.part = part;
        self.room.time = 0.0;
        self.changed = true;
    }

    pub fn tick(&mut self, dt: f32) {
        let room = &mut self.room;
        room.time += dt;
        match room.part {
            Part::Gathering => {
                // Everyone ready, and someone to race: off it goes.
                // (Two who are ready need not wait for the builders; one alone does.)
                let idle = room.members.iter().filter(|m| !m.building).count();
                let ready = room.members.iter().filter(|m| m.ready).count();
                if idle > 1 && ready == idle {
                    self.start();
                    return;
                }
                let most = idle > 2 && ready * 2 > idle;
                match &mut room.starts {
                    Some(left) if most => {
                        *left -= dt;
                        if *left <= 0.0 {
                            self.start();
                        }
                    }
                    Some(_) => (room.starts, self.changed) = (None, true),
                    None if most => (room.starts, self.changed) = (Some(HURRY), true),
                    None => {}
                }
            }
            Part::Loading => {
                let late = room.time > 15.0;
                if room.members.iter().filter(|m| m.racing).all(|m| m.loaded) || late {
                    for m in room.members.iter_mut().filter(|m| m.racing && !m.loaded) {
                        m.racing = false;
                    }
                    let round = room.round;
                    self.out.push((None, Down::Go { round, ms: 3_600 }));
                    self.enter(Part::Racing);
                }
            }
            Part::Racing => {
                let racing = room.members.iter().any(|m| m.racing && m.time.is_none());
                // (Long maps leave the last ones longer.)
                let call = LAST_CALL.max(room.par as f32 / 1000.0).min(150.0);
                room.last = match room.endless {
                    Some(_) => (room.limit > 0).then(|| room.limit as f32 * 60.0 - room.time),
                    None => self.first_home.map(|t| call - (room.time - t)),
                };
                if !racing || room.last.is_some_and(|t| t < 0.0) {
                    self.room.last = None;
                    self.end();
                    self.score();
                    self.enter(Part::Results);
                }
            }
            Part::Results => {
                if room.time > room.result() {
                    for m in &mut room.members {
                        (m.racing, m.ready) = (false, false);
                    }
                    let endless = room.endless.is_some();
                    match room.after {
                        After::Room => self.enter(Part::Gathering),
                        // (A cup is over: everyone looks up before the next one.)
                        _ if room.champion.is_some() => self.enter(Part::Gathering),
                        _ if self.picked => self.start(),
                        // (There is no next level after an endless one, only another.)
                        After::SameAgain | After::NextLevel if endless => self.start(),
                        After::SameAgain => self.start(),
                        After::AnyMap => {
                            self.choose_any();
                            self.start();
                        }
                        After::NextLevel => {
                            let next = room.number.map_or(0, |n| (n as usize + 1) % campaign::all().len());
                            self.choose(campaign::all()[next].level.clone(), Some(next as u16));
                            self.start();
                        }
                    }
                }
            }
        }
        if let Some(plan) = self.room.endless {
            for (id, spot) in &self.spots {
                if spot.round == self.room.round && let Some(m) = self.room.members.iter_mut().find(|m| m.id == *id) {
                    m.far = m.far.max(spot.progress);
                }
            }
            self.give(plan);
        }
        self.told += dt;
        if std::mem::take(&mut self.changed) || self.told > 2.0 {
            self.told = 0.0;
            // (After the course, which must be there when the round begins, and before GO.)
            let at = self.out.iter().position(|l| matches!(l.1, Down::Go { .. })).unwrap_or(self.out.len());
            self.out.insert(at, (None, Down::Room(self.room.clone())));
        }
    }

    fn score(&mut self) {
        for (place, i) in self.room.standings().into_iter().enumerate() {
            let endless = self.room.endless.is_some();
            let m = &mut self.room.members[i];
            if endless {
                if m.far > 0 {
                    m.points += POINTS[place.min(7)];
                    m.wins += (place == 0) as u32;
                }
            } else if let Some(ms) = m.time.filter(|t| *t > 0) {
                m.points += POINTS[place.min(7)];
                m.wins += (place == 0) as u32;
                m.best = if m.best == 0 { ms } else { m.best.min(ms) };
            }
        }
        if self.room.cup > 0 {
            self.room.raced += 1;
            if self.room.raced >= self.room.cup {
                // (Level on points: more wins, then the quicker one of the last race.)
                let order = self.room.standings();
                let last = |i: usize| order.iter().position(|o| *o == i).unwrap_or(usize::MAX);
                let best = (0..self.room.members.len()).max_by_key(|i| { let m = &self.room.members[*i]; (m.points, m.wins, std::cmp::Reverse(last(*i))) });
                if let Some(name) = best.map(|i| self.room.members[i].name.clone()) {
                    self.talk(format!("{name} WINS THE CUP"));
                    self.room.champion = Some(name);
                }
            }
        }
    }

    pub fn letters(&mut self) -> Vec<Letter> {
        std::mem::take(&mut self.out)
    }
}

impl Room {
    /// How long the result stands.
    pub fn result(&self) -> f32 {
        if self.champion.is_some() { PODIUM } else { RESULT }
    }

    /// Who raced this round, first home first; whoever gave up last.
    pub fn standings(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.members.len()).filter(|i| self.members[*i].racing).collect();
        if self.endless.is_some() {
            order.sort_by_key(|i| std::cmp::Reverse(self.members[*i].far));
            return order;
        }
        order.sort_by_key(|i| self.members[*i].time.filter(|t| *t > 0).unwrap_or(u32::MAX));
        order
    }

    pub fn number_text(&self) -> String {
        if let Some(plan) = self.endless {
            return plan.told();
        }
        self.number.map_or("A LEVEL OF YOUR OWN".into(), |n| format!("{}  {}-{}", campaign::WORLDS[self.world as usize % 5].name, n as usize / LEVELS_PER_WORLD + 1, n as usize % LEVELS_PER_WORLD + 1))
    }
}

// ---- The wire and the game -----------------------------------------------------------------

enum Line {
    Off,
    Host { lobby: Box<Lobby<Up, Down>>, keeper: Box<Keeper>, beacon: Option<Beacon> },
    Guest { attempt: Box<Attempt<Down, Up>>, said_hello: bool },
}

impl Drop for Line {
    /// However the host goes, the others hear that it was meant, and do not try to come back.
    fn drop(&mut self) {
        if let Line::Host { lobby, .. } = self {
            lobby.host.broadcast(&Down::Sorry(CLOSED.into()));
            lobby.host.flush();
        }
    }
}

/// One line of the order of a race.
#[derive(Clone, Debug, PartialEq)]
pub struct Rank {
    pub id: u32,
    pub name: String,
    pub design: u8,
    /// Home in this many milliseconds; 0 = out.
    pub time: Option<u32>,
    /// Seconds behind whoever leads, when that is known.
    pub gap: Option<f32>,
    /// Metres of an endless run.
    pub far: Option<u32>,
}

#[derive(Resource)]
pub struct Club {
    /// (The router's answers come over a channel, which only one thread may hold at a time.)
    line: Mutex<Line>,
    pub room: Room,
    pub me: u32,
    level: Level,
    /// The course of the round being raced is up.
    up: u32,
    /// Racers of the others still to be put on it.
    waiting: u8,
    finished: u32,
    owed: f32,
    pub trouble: Option<String>,
    finder: Option<Mutex<Finder>>,
    pub near: Vec<Found>,
    /// Codes and progress, read once a frame for the menus.
    pub hosting: bool,
    pub joined: bool,
    pub code: Option<String>,
    pub invite: Option<String>,
    pub reply: Option<String>,
    pub progress: Progress,
    /// Where we joined, how often we tried to get back since the line broke, and who we are.
    target: String,
    pub tries: u32,
    token: u64,
    /// What was said lately, and how many seconds ago.
    pub feed: Vec<(String, f32)>,
    said: Option<u32>,
    /// The order of the race, first to last.
    pub order: Vec<Rank>,
    /// The house's run of this map: how far along it someone is tells who leads, and by how much.
    track: Arc<Mutex<Vec<Vec3>>>,
    along: Vec<(u32, usize)>,
    weigh: f32,
    /// Seconds since our own race was over.
    home: f32,
    /// Building with the others, and what came for the editor.
    pub building: bool,
    pub mail: Vec<Down>,
    /// Where our own copy of which shared level is kept.
    pub site_file: Option<(u32, String)>,
    /// The stretch of the endless run we see.
    stretch: u32,
    far: u32,
}

impl Default for Club {
    fn default() -> Self {
        Self {
            line: Mutex::new(Line::Off),
            room: Room::default(),
            me: 0,
            level: Level::default(),
            up: 0,
            waiting: 0,
            finished: 0,
            owed: 0.0,
            trouble: None,
            finder: None,
            near: Vec::new(),
            hosting: false,
            joined: false,
            code: None,
            invite: None,
            reply: None,
            progress: Progress::LookingUp,
            target: String::new(),
            tries: 0,
            token: oz_net::random_u64() | 1,
            feed: Vec::new(),
            said: None,
            order: Vec::new(),
            track: default(),
            along: Vec::new(),
            weigh: 0.0,
            home: 0.0,
            building: false,
            mail: Vec::new(),
            site_file: None,
            stretch: 0,
            far: 0,
        }
    }
}

impl Club {
    /// In a room, or on the way into one.
    pub fn on(&self) -> bool {
        self.hosting || self.joined || self.trying()
    }

    pub fn trying(&self) -> bool {
        !self.hosting && !self.joined && matches!(*self.line.lock().unwrap(), Line::Guest { .. })
    }

    pub fn host(&mut self, settings: &Settings) {
        self.leave();
        // `SLIPSTONE_LOCAL` keeps off the internet (tests, screenshots).
        let boards = std::env::var_os("SLIPSTONE_LOCAL").is_none().then(Boards::chosen);
        match Lobby::open_as(PORT, boards, Some(&settings.room_code)) {
            Ok(lobby) => {
                let keeper = Keeper::new(&settings.name, settings.marbles[0], settings.trails[0]);
                (self.room, self.level) = (keeper.room.clone(), keeper.level.clone());
                *self.line.lock().unwrap() = Line::Host { lobby: Box::new(lobby), keeper: Box::new(keeper), beacon: Beacon::bind_for(GAME) };
                self.hosting = true;
                self.me = 0;
            }
            Err(e) => self.trouble = Some(format!("COULD NOT OPEN A ROOM: {e}").to_uppercase()),
        }
    }

    pub fn join(&mut self, target: &str) {
        self.leave();
        // An address without a port means this game's own.
        let target = target.trim();
        let target = if target.contains('.') && !target.contains(':') { format!("{target}:{PORT}") } else { target.into() };
        match Attempt::join(&target, Boards::chosen()) {
            Ok(attempt) => {
                *self.line.lock().unwrap() = Line::Guest { attempt: Box::new(attempt), said_hello: false };
                self.target = target;
            }
            Err(_) => self.trouble = Some("THAT IS NOT A CODE, AN INVITE OR AN ADDRESS".into()),
        }
    }

    pub fn leave(&mut self) {
        // (Still the same player, should they come back.)
        *self = Self { near: std::mem::take(&mut self.near), token: self.token, building: self.building, site_file: self.site_file.take(), ..default() };
    }

    /// The endless run this round is, once it has begun.
    pub fn endless(&self) -> Option<Plan> {
        self.room.endless.filter(|_| self.up == self.room.round && self.up > 0)
    }

    pub fn pick_endless(&mut self, plan: Plan) {
        self.send(Up::Endless(plan));
    }

    pub fn tell(&self, up: Up) {
        self.send(up);
    }

    /// A level for everyone to build at. `file`: where it was, if it is one of ours.
    pub fn open_site(&mut self, level: &Level, file: Option<String>) {
        self.send(Up::Site(level.to_bytes()));
        self.site_file = file.map(|f| (0, f));
        self.build();
    }

    pub fn build(&mut self) {
        self.building = true;
        self.send(Up::Build(true));
    }

    pub fn stop_building(&mut self) {
        self.building = false;
        self.send(Up::Build(false));
    }

    /// Another one may be started: nobody is at the one there is.
    pub fn site_free(&self) -> bool {
        (self.hosting || self.room.open) && !self.room.members.iter().any(|m| m.building)
    }

    pub fn set_limit(&mut self, minutes: u8) {
        self.keeper(|k| k.room.limit = minutes);
    }

    pub fn look_around(&mut self) {
        self.finder = Finder::start_for(GAME).ok().map(Mutex::new);
        self.near.clear();
    }

    pub fn accept_reply(&mut self, text: &str) -> bool {
        if let Line::Host { lobby, .. } = &mut *self.line.lock().unwrap() { lobby.accept_reply(text) } else { false }
    }

    fn send(&self, up: Up) {
        match &mut *self.line.lock().unwrap() {
            Line::Host { keeper, .. } => keeper.hear(0, up),
            Line::Guest { attempt, .. } => {
                if matches!(up, Up::Here(_) | Up::Hand(_)) { attempt.client.send_latest(&up) } else { attempt.client.send(&up) }
            }
            Line::Off => {}
        }
    }

    pub fn mine(&self) -> Option<&Member> {
        self.room.members.iter().find(|m| m.id == self.me)
    }

    pub fn ready(&mut self) {
        let on = self.mine().is_some_and(|m| m.ready);
        self.send(Up::Ready(!on));
    }

    pub fn may_pick(&self) -> bool {
        (self.hosting || self.room.open) && matches!(self.room.part, Part::Gathering | Part::Results)
    }

    pub fn pick(&mut self, level: &Level, number: Option<usize>) {
        self.send(Up::Pick { level: level.to_bytes(), number: number.map(|n| n as u16) });
    }

    pub fn say(&mut self, n: usize) {
        self.send(Up::Say(n as u8));
    }

    pub fn chat(&mut self, text: &str) {
        self.send(Up::Chat(text.into()));
    }

    /// In a room, not only on the way there.
    pub fn inside(&self) -> bool {
        self.hosting || self.joined
    }

    /// Home, or out: nothing left to do this round but watch.
    pub fn done(&self) -> bool {
        self.room.part == Part::Racing && self.finished == self.room.round
    }

    pub fn remove(&mut self, id: u32) {
        self.keeper(|k| k.remove(id));
    }

    pub fn end(&mut self) {
        self.keeper(Keeper::end);
    }

    pub fn set_cup(&mut self, races: u8) {
        self.keeper(|k| k.set_cup(races));
    }

    /// Any map at all, as a pick of our own.
    pub fn pick_any(&mut self) {
        let all = campaign::all();
        let n = oz_net::random_u64() as usize % all.len();
        let n = if Some(n as u16) == self.room.number { (n + 1) % all.len() } else { n };
        self.pick(&all[n].level, Some(n));
    }

    pub fn look(&mut self, design: u8, trail: u8) {
        if self.on() {
            self.send(Up::Look { design, trail });
        }
    }

    /// Off the course but still in the room.
    pub fn sit_out(&mut self) {
        self.send(Up::Left);
        self.finished = self.room.round;
    }

    fn keeper(&mut self, f: impl FnOnce(&mut Keeper)) {
        if let Line::Host { keeper, .. } = &mut *self.line.lock().unwrap() {
            f(keeper);
            keeper.changed = true;
        }
    }

    pub fn start(&mut self) {
        self.keeper(Keeper::start);
    }

    pub fn set_open(&mut self, open: bool) {
        self.keeper(|k| k.room.open = open);
    }

    pub fn set_powers(&mut self, powers: bool) {
        self.keeper(|k| k.room.powers = powers);
    }

    pub fn set_after(&mut self, after: After) {
        self.keeper(|k| k.room.after = after);
    }
}

/// Reads the wire; what it says is acted on in [`follow`].
pub fn listen(mut club: ResMut<Club>, mut settings: ResMut<Settings>, time: Res<Time<Real>>, mut inbox: Local<Vec<Down>>, mut pages: ResMut<Pages>, mut run: ResMut<Run>, mut racers: Query<&mut Racer>, mut speaker: ResMut<Speaker>) {
    let club = &mut *club;
    if let Some(finder) = &club.finder {
        let mut finder = finder.lock().unwrap();
        let more = finder.poll();
        club.near.clone_from(&finder.found);
        if !more {
            drop(finder);
            club.finder = None;
        }
    }
    let mut lost = None;
    // The line broke, which nobody meant: worth another try.
    let mut broke = false;
    match &mut *club.line.lock().unwrap() {
        Line::Off => return,
        Line::Host { lobby, keeper, beacon } => {
            for event in lobby.poll() {
                match event {
                    HostEvent::Connected(_) => {}
                    HostEvent::Disconnected(id) => keeper.gone(id),
                    HostEvent::Message(id, up) => keeper.hear(id, up),
                }
            }
            for id in lobby.host.silent(GIVEN_UP) {
                lobby.host.kick(id);
                keeper.gone(id);
            }
            for m in &mut keeper.room.members {
                m.ping = lobby.host.round_trip(m.id).map_or(0, |t| t.as_millis().min(9_999) as u16);
            }
            keeper.tick(time.delta_secs().min(0.25));
            if let Some(beacon) = beacon {
                beacon.poll(lobby.port(), &format!("{}'S ROOM", settings.name), &keeper.room.level, keeper.room.members.len() as u8);
            }
            for (to, down) in keeper.letters() {
                if to.is_none_or(|t| t == 0) {
                    inbox.push(down.clone());
                }
                for m in keeper.room.members.iter().filter(|m| m.id != 0 && to.is_none_or(|t| t == m.id)) {
                    match &down {
                        // It has been on its way for half a round trip when it arrives.
                        Down::Go { round, ms } => lobby.host.send(m.id, &Down::Go { round: *round, ms: ms.saturating_sub(m.ping as u32 / 2) }),
                        _ => lobby.host.send(m.id, &down),
                    }
                }
                // (Someone turned away was never a member.)
                if let (Some(id), Down::Sorry(_)) = (to, &down) {
                    lobby.host.send(id, &down);
                }
            }
            club.owed += time.delta_secs();
            if club.owed > 0.045 {
                club.owed = 0.0;
                if !keeper.spots.is_empty() {
                    let spots = Down::Spots(keeper.spots.clone());
                    lobby.host.broadcast_latest(&spots);
                    inbox.push(spots);
                }
                if keeper.hands.len() > 1 {
                    let hands = Down::Hands(keeper.hands.clone());
                    for m in keeper.room.members.iter().filter(|m| m.building && m.id != 0) {
                        lobby.host.send_latest(m.id, &hands);
                    }
                    inbox.push(hands);
                }
            }
            lobby.host.flush();
            for id in keeper.out_you_go.drain(..) {
                lobby.host.kick(id);
            }
            if club.code.is_none() {
                club.code = lobby.code().map(String::from).or(Some(format!("127.0.0.1:{}", lobby.port())));
                keeper.room.code = club.code.clone().unwrap_or_default();
                keeper.changed = true;
                if let Some(code) = lobby.code().filter(|c| *c != settings.room_code) {
                    settings.room_code = code.into();
                    settings.save();
                }
            }
            if club.invite.is_none() {
                club.invite = lobby.invite();
            }
        }
        Line::Guest { attempt, said_hello } => {
            for event in attempt.poll() {
                match event {
                    ClientEvent::Message(down) => inbox.push(down),
                    ClientEvent::Disconnected => {
                        lost = Some("THE LINE TO THE ROOM WENT DEAD".to_string());
                        broke = true;
                    }
                }
            }
            if club.joined && attempt.client.silent_for() > LOST {
                lost = Some("THE LINE TO THE ROOM WENT DEAD".to_string());
                broke = true;
            }
            club.progress = attempt.progress();
            if let Progress::Failed(why) = club.progress {
                lost = Some(if club.tries > 0 { "COULD NOT GET BACK INTO THE ROOM".into() } else { why.into() });
                broke = club.tries > 0;
            }
            club.reply = attempt.reply();
            if attempt.client.is_established() && !*said_hello {
                *said_hello = true;
                attempt.client.send(&Up::Token(club.token));
                attempt.client.send(&Up::Hello { version: VERSION, name: settings.name.clone(), design: settings.marbles[0], trail: settings.trails[0] });
            }
            attempt.client.flush();
        }
    }
    for down in inbox.drain(..) {
        match down {
            Down::Welcome(id) => {
                club.me = id;
                club.joined = true;
                club.tries = 0;
                if settings.last_room != club.target {
                    settings.last_room.clone_from(&club.target);
                    settings.save();
                }
                if club.building {
                    // (Back after the line broke: on with it.)
                    club.build();
                } else {
                    pages.home(Page::Room);
                }
                speaker.play(Fx::Accept);
            }
            Down::Sorry(why) => (lost, broke) = (Some(why), false),
            Down::Room(room) => {
                if room.members.len() > club.room.members.len() && club.room.members.len() > 1 - club.joined as usize {
                    speaker.play(Fx::Took);
                }
                // (What was said before we came is in the room to read.)
                let new = club.said.map_or(0, |s| room.said.saturating_sub(s) as usize).min(room.talk.len());
                if new > 0 {
                    speaker.play(Fx::Move);
                }
                club.feed.extend(room.talk[room.talk.len() - new..].iter().map(|t| (t.clone(), 0.0)));
                club.said = Some(room.said);
                club.room = room;
            }
            Down::Stretch { plan, n, level, way } => endless::receive(plan, n, &level, &way),
            down @ (Down::Site(_) | Down::Edit { .. } | Down::Hands(_)) => {
                if club.building {
                    club.mail.push(down);
                }
            }
            Down::Level(bytes) => {
                if let Some(level) = Level::from_bytes(&bytes) {
                    club.level = level;
                }
            }
            Down::Go { round, ms } => {
                if round == club.up && run.source == Source::Online {
                    run.phase = Phase::Count(ms as f32 / 1000.0);
                }
            }
            Down::Spots(spots) => {
                for (id, spot) in spots.iter().filter(|(id, s)| *id != club.me && s.round == club.up) {
                    for mut racer in &mut racers {
                        if let Some(far) = racer.remote.as_mut().filter(|f| f.peer == *id) {
                            let (pos, vel) = (Vec3::from(spot.pos), Vec3::from(spot.vel));
                            if pos.is_finite() && vel.is_finite() {
                                // Somewhere else on an endless run: out of sight.
                                let pos = if spot.stretch == club.stretch { pos } else { Vec3::NEG_Y * 5_000.0 };
                                (far.pos, far.vel, far.age, far.progress, far.stretch) = (pos, vel, 0.0, spot.progress, spot.stretch);
                                racer.run.cuts = spot.cuts;
                            }
                        }
                    }
                }
            }
        }
    }
    // The clocks of the room run on between two letters.
    let dt = time.delta_secs();
    club.room.time += dt;
    for left in [&mut club.room.starts, &mut club.room.last].into_iter().flatten() {
        *left = (*left - dt).max(0.0);
    }
    club.feed.iter_mut().for_each(|f| f.1 += dt);
    club.feed.retain(|f| f.1 < 9.0);
    let more = club.feed.len().saturating_sub(4);
    club.feed.drain(..more);
    if let Some(why) = lost {
        let (target, tries, was_in) = (club.target.clone(), club.tries, club.joined);
        if broke && (was_in || tries > 0) && tries < 3 {
            club.join(&target);
            club.tries = tries + 1;
            speaker.play(Fx::Deny);
            return;
        }
        club.leave();
        club.trouble = Some(why);
        // (What was open nearby may well be the room that just closed.)
        club.look_around();
        speaker.play(Fx::Deny);
    }
}

/// Puts up the course when a round starts, sends our marble, and goes back to the room after.
pub fn follow(
    mut commands: Commands,
    mut club: ResMut<Club>,
    mut run: ResMut<Run>,
    mut scene: ResMut<Scene>,
    mut pages: ResMut<Pages>,
    mut launch: MessageWriter<Launch>,
    mut racers: Query<(Entity, &mut Racer)>,
    stage: Res<Stage>,
    time: Res<Time<Real>>,
    mut owed: Local<f32>,
    mut wardrobe: ResMut<Wardrobe>,
    mut kit: ResMut<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    trek: Res<endless::Trek>,
) {
    let club = &mut *club;
    let here = *scene == Scene::Race && run.source == Source::Online;
    if !club.hosting && !club.joined {
        // Thrown out mid-race: back to the menus, which say why.
        if here || pages.at(&Page::Room) {
            *scene = Scene::Menu;
            pages.home(Page::Title);
            pages.push(Page::Online);
            run.source = Source::Demo;
        }
        return;
    }
    let round = club.room.round;
    let racing = club.mine().is_some_and(|m| m.racing);
    // (Whoever is typing finishes the sentence first.)
    let typing = pages.top() == Some(&Page::Type(crate::menus::Field::Chat));
    match club.room.part {
        Part::Loading if racing && club.up != round => {
            club.up = round;
            club.waiting = 2;
            (club.home, club.weigh) = (0.0, 0.0);
            club.along.clear();
            club.order.clear();
            // Working out the house's run takes a moment; nobody waits for it.
            club.track = default();
            club.stretch = 0;
            if club.room.endless.is_none() {
                let (track, level) = (club.track.clone(), club.level.clone());
                std::thread::spawn(move || {
                    if let Some(run) = crate::race::house(&level) {
                        *track.lock().unwrap() = run;
                    }
                });
            }
            pages.close();
            launch.write(Launch { source: Source::Online, level: club.level.clone(), players: vec![Hold::Anything], from: None, again: false });
            return;
        }
        Part::Results if here && !typing => {
            if !pages.at(&Page::Standings) {
                pages.home(Page::Standings);
            }
        }
        Part::Gathering if !typing && (here || pages.at(&Page::Standings)) => {
            run.source = Source::Demo;
            if club.building {
                // Back to work.
                racers.iter().for_each(|(e, _)| commands.entity(e).despawn());
                *scene = Scene::Edit;
                pages.close();
                return;
            }
            *scene = Scene::Menu;
            pages.home(Page::Room);
        }
        _ => {}
    }
    if !here || club.up != round {
        return;
    }
    let endless = club.room.endless.is_some();
    (club.stretch, club.far) = if endless { (trek.stretch(), trek.far as u32) } else { (0, 0) };
    // Whoever left the room leaves the course.
    for (e, racer) in &racers {
        if racer.remote.as_ref().is_some_and(|f| !club.room.members.iter().any(|m| m.id == f.peer && m.racing)) {
            commands.entity(e).despawn();
        }
    }
    if club.waiting > 0 {
        club.waiting -= 1;
        if club.waiting == 0 {
            let field: Vec<&Member> = club.room.members.iter().filter(|m| m.racing).collect();
            let mut tailor = Tailor { commands: &mut commands, wardrobe: &mut wardrobe, kit: &mut kit, materials: &mut materials, images: &mut images };
            for (i, m) in field.iter().enumerate() {
                if m.id == club.me {
                    if let Some((_, mut racer)) = racers.iter_mut().next() {
                        racer.name.clone_from(&m.name);
                        line_up(&mut racer, i, field.len());
                    }
                    continue;
                }
                let mut racer = Racer::new(&stage.course, None, Hold::Anything, &m.name, m.design, m.trail);
                line_up(&mut racer, i, field.len());
                racer.remote = Some(Remote { peer: m.id, pos: racer.run.pos, ..default() });
                let at = Transform::from_translation(racer.run.pos);
                let body = tailor.commands.spawn((racer, at, Visibility::default())).id();
                tailor.dress(body, m.design as usize, &RenderLayers::from_layers(&[0]));
            }
            run.phase = Phase::Count(999.0);
            club.send(Up::Loaded(round));
        }
        return;
    }
    for (e, mut racer) in &mut racers {
        if let Some(far) = &mut racer.remote {
            far.age += time.delta_secs();
            let id = far.peer;
            racer.run.finished = club.room.members.iter().find(|m| m.id == id).and_then(|m| m.time).filter(|t| *t > 0 && !endless);
            // They count when we ask which place we came in.
            if let Some(ms) = racer.run.finished && !run.places.iter().any(|p| p.0 == e) {
                run.places.push((e, ms));
            }
        } else {
            // (On an endless run every gate is a finish, and only the end is the end.)
            if endless && trek.over.is_some() && club.finished != round {
                club.send(Up::Far { round, metres: trek.far as u32 });
            }
            if let Some(ms) = racer.run.finished.filter(|_| club.finished != round && (!endless || trek.over.is_some())) {
                club.finished = round;
                club.send(Up::Finished { round, ms });
            }
            *owed += time.delta_secs();
            if *owed > 0.045 {
                *owed = 0.0;
                let me = &racer.run;
                club.send(Up::Here(Spot { round, pos: me.pos.into(), vel: me.vel.into(), progress: if endless { trek.far as u32 } else { me.splits.len() as u32 * 1000 + me.gems_taken() as u32 * 10 }, cuts: me.cuts, stretch: club.stretch }));
            }
        }
    }
}

/// How far along the house's run a marble is: near where it was before, or anywhere if it is not.
fn along(track: &[Vec3], was: usize, pos: Vec3) -> usize {
    let near = |from: usize, to: usize| (from..to.min(track.len())).map(|i| (track[i].distance_squared(pos), i)).min_by(|a, b| a.0.total_cmp(&b.0));
    match near(was.saturating_sub(90), was + 240) {
        Some((d, i)) if d < 144.0 => i,
        _ => near(0, track.len()).map_or(0, |n| n.1),
    }
}

/// Works out who is ahead, and gives those who are home someone to watch.
pub fn weigh_up(mut club: ResMut<Club>, mut run: ResMut<Run>, scene: Res<Scene>, pages: Res<Pages>, racers: Query<(Entity, &Racer)>, inputs: crate::controls::Inputs, settings: Res<Settings>, time: Res<Time<Real>>) {
    let club = &mut *club;
    if *scene != Scene::Race || run.source != Source::Online || club.up != club.room.round || club.waiting > 0 {
        if run.watch.is_some() {
            run.watch = None;
        }
        return;
    }
    club.weigh -= time.delta_secs();
    if club.weigh <= 0.0 {
        club.weigh = 0.2;
        let track = club.track.lock().unwrap();
        let mut order: Vec<((u32, u32, i64), usize, Rank)> = Vec::new();
        for (_, racer) in &racers {
            let id = racer.remote.as_ref().map_or(club.me, |f| f.peer);
            let Some(m) = club.room.members.iter().find(|m| m.id == id) else { continue };
            let was = club.along.iter().find(|a| a.0 == id).map_or(0, |a| a.1);
            let at = if track.is_empty() { 0 } else { along(&track, was, racer.run.pos) };
            club.along.retain(|a| a.0 != id);
            club.along.push((id, at));
            // (Our own time is known here before it has been to the host and back.)
            let time = m.time.or(racer.run.finished);
            let far = club.room.endless.map(|_| racer.remote.as_ref().map_or(club.far, |f| f.progress).max(m.far));
            let key = match time {
                _ if far.is_some() => (1, 0, -(far.unwrap_or(0) as i64)),
                Some(0) => (2, 0, 0),
                Some(ms) => (0, ms, 0),
                None if !track.is_empty() => (1, 0, -(at as i64)),
                None => crate::hud::standing(racer),
            };
            order.push((key, at, Rank { id, name: m.name.clone(), design: m.design, time: if far.is_some() { m.time } else { time }, gap: None, far }));
        }
        order.sort_by_key(|o| (o.0, o.2.id));
        let lead = order.first().map(|o| (o.1, o.2.time));
        for (key, at, rank) in &mut order {
            rank.gap = match (lead, rank.time) {
                _ if rank.far.is_some() => None,
                (Some((_, Some(first))), Some(ms)) if ms > 0 && first > 0 => Some(ms.saturating_sub(first) as f32 / 1000.0),
                (Some((ahead, None)), None) if key.0 == 1 && !track.is_empty() => Some(ahead.saturating_sub(*at) as f32 * crate::pilot::TRACK_EVERY as f32 / crate::physics::HZ as f32),
                _ => None,
            };
        }
        club.order = order.into_iter().map(|o| o.2).collect();
    }
    if !club.done() {
        (club.home, run.watch) = (0.0, None);
        return;
    }
    // A moment to enjoy the goal, then on to whoever is still rolling.
    club.home += time.delta_secs();
    let rolling: Vec<(Entity, u32)> = club.order.iter().filter(|r| r.time.is_none() && r.id != club.me).filter_map(|r| racers.iter().find(|(_, x)| x.remote.as_ref().is_some_and(|f| f.peer == r.id)).map(|(e, _)| (e, r.id))).collect();
    let now = run.watch.and_then(|w| rolling.iter().position(|r| r.0 == w));
    let step = if pages.open() { 0 } else {
        inputs.with(Hold::Anything, |h| settings.controls.just_pressed(Do::TurnRight, h) as i32 - settings.controls.just_pressed(Do::TurnLeft, h) as i32)
    };
    let next = match now {
        _ if rolling.is_empty() => None,
        Some(i) => Some(rolling[(i as i32 + step).rem_euclid(rolling.len() as i32) as usize].0),
        None if club.home > 2.5 || run.watch.is_some() => Some(rolling[0].0),
        None => None,
    };
    if run.watch != next {
        run.watch = next;
    }
}

/// The name over someone's marble.
#[derive(Component)]
pub struct Tag(Entity);

pub fn tags(
    mut commands: Commands,
    mut tags: Query<(Entity, &Tag, &mut Node, &mut Visibility)>,
    racers: Query<(Entity, &Racer, &Transform), Without<Rig>>,
    eyes: Query<(&Camera, &Transform), With<Rig>>,
    overlay: Query<Entity, With<crate::ui::Overlay>>,
    faces: Res<crate::face::Faces>,
    (run, scene, pages, settings): (Res<Run>, Res<Scene>, Res<Pages>, Res<Settings>),
) {
    let on = *scene == Scene::Race && run.source == Source::Online && settings.show_names;
    for (e, tag, ..) in &tags {
        if !on || racers.get(tag.0).is_err() {
            commands.entity(e).despawn();
        }
    }
    let (true, Ok((camera, eye)), Ok(overlay)) = (on, eyes.single(), overlay.single()) else { return };
    for (e, racer, body) in racers.iter().filter(|r| r.1.remote.is_some()) {
        let Some((_, _, mut node, mut seen)) = tags.iter_mut().find(|t| t.1.0 == e) else {
            commands
                .spawn((Tag(e), UiTargetCamera(overlay), GlobalZIndex(-11), Visibility::Hidden, Node { position_type: PositionType::Absolute, width: Val::Px(240.0), margin: UiRect::left(Val::Px(-120.0)), justify_content: JustifyContent::Center, ..default() }))
                .with_children(|c| {
                    c.spawn((Node { border_radius: BorderRadius::all(Val::Px(5.0)), padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)), ..default() }, BackgroundColor(Color::BLACK.with_alpha(0.4))))
                        .with_child((crate::ui::text(&faces, racer.name.clone(), 15.0, racer.color().lerp(Vec3::ONE, 0.55), false), TextShadow { offset: Vec2::splat(2.0), color: Color::BLACK.with_alpha(0.8) }));
                });
            continue;
        };
        let over = body.translation + Vec3::Y * 0.8;
        let away = over.distance(eye.translation);
        let at = camera.world_to_ndc(&GlobalTransform::from(*eye), over).filter(|n| n.z > 0.0 && n.z < 1.0 && n.x.abs() < 1.0 && n.y.abs() < 1.0 && away < 120.0);
        let want = if at.is_some() && !pages.open() { Visibility::Inherited } else { Visibility::Hidden };
        if *seen != want {
            *seen = want;
        }
        if let Some(at) = at {
            node.left = Val::Percent((at.x + 1.0) * 50.0);
            node.top = Val::Percent((1.0 - at.y) * 50.0 - 3.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn hello(name: &str) -> Up {
        Up::Hello { version: VERSION, name: name.into(), design: 3, trail: 1 }
    }

    #[test]
    fn a_room_stays_together_from_race_to_race() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, hello("BO"));
        k.hear(2, hello("BO"));
        assert_eq!(k.room.members.len(), 3);
        assert_ne!(k.room.members[1].name, k.room.members[2].name);
        k.tick(1.0);
        assert_eq!(k.room.part, Part::Gathering, "nobody is ready yet");
        // Anyone may choose while the room is open; choosing asks everyone again.
        k.hear(0, Up::Ready(true));
        k.hear(1, Up::Pick { level: campaign::all()[2].level.to_bytes(), number: Some(2) });
        assert_eq!((k.room.level.as_str(), k.room.members[0].ready), (campaign::all()[2].level.name.as_str(), false));
        k.room.open = false;
        k.hear(1, Up::Pick { level: campaign::all()[3].level.to_bytes(), number: Some(3) });
        assert_eq!(k.room.number, Some(2));
        for round in 1..=3 {
            (0..3).for_each(|i| k.hear(i, Up::Ready(true)));
            k.tick(0.1);
            assert_eq!((k.room.part, k.room.round), (Part::Loading, round));
            (0..3).for_each(|i| k.hear(i, Up::Loaded(round)));
            k.tick(0.1);
            assert_eq!(k.room.part, Part::Racing);
            assert!(k.letters().iter().any(|l| matches!(l.1, Down::Go { .. })));
            k.hear(1, Up::Finished { round, ms: 9_000 });
            k.hear(0, Up::Finished { round, ms: 9_500 });
            k.tick(1.0);
            assert_eq!(k.room.part, Part::Racing, "the last one still has time");
            k.hear(2, Up::Left);
            k.tick(0.1);
            assert_eq!(k.room.part, Part::Results);
            assert_eq!(k.room.standings(), [1, 0, 2]);
            k.tick(RESULT + 0.1);
            assert_eq!(k.room.part, Part::Gathering);
        }
        assert_eq!((k.room.members[1].wins, k.room.members[1].points, k.room.members[2].points), (3, 30, 0));
        k.gone(1);
        assert_eq!(k.room.members.len(), 2);
    }

    /// One race of everyone here, home in the order given.
    fn race(k: &mut Keeper, home: &[u32]) {
        k.start();
        let round = k.room.round;
        (0..9).for_each(|i| k.hear(i, Up::Loaded(round)));
        k.tick(0.1);
        for (n, id) in home.iter().enumerate() {
            k.hear(*id, Up::Finished { round, ms: 9_000 + n as u32 });
        }
        k.end();
        k.tick(0.1);
        assert_eq!(k.room.part, Part::Results);
    }

    /// The whole of it, as the game runs it: the host falls silent, comes back, and so does the guest.
    #[test]
    fn a_dead_line_is_noticed_and_mended() {
        let game = |name: &str| {
            let mut app = App::new();
            app.init_resource::<Club>().init_resource::<Pages>().init_resource::<Speaker>().init_resource::<Run>().init_resource::<Time<Real>>().insert_resource(Settings { name: name.into(), ..default() });
            app.add_systems(Update, listen);
            app
        };
        // (Nothing of this may reach the player's own files or the internet.)
        unsafe {
            std::env::set_var("SLIPSTONE_LOCAL", "1");
            std::env::set_var("OPNIX_BOARD", "none");
            std::env::set_var("SLIPSTONE_HOME", std::env::temp_dir().join("slipstone_line_test"));
        }
        let (mut ann, mut bo) = (game("ANN"), game("BO"));
        let settings = ann.world().resource::<Settings>().clone();
        ann.world_mut().resource_mut::<Club>().host(&settings);
        let port = match &*ann.world().resource::<Club>().line.lock().unwrap() {
            Line::Host { lobby, .. } => lobby.port(),
            _ => panic!("no room"),
        };
        bo.world_mut().resource_mut::<Club>().join(&format!("127.0.0.1:{port}"));
        let here = |app: &App| app.world().resource::<Club>().room.members.len();
        let until = |what: &str, secs: u64, step: &mut dyn FnMut() -> bool| {
            let start = Instant::now();
            while !step() {
                assert!(start.elapsed().as_secs() < secs, "{what}");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        until("in", 5, &mut || {
            ann.update();
            bo.update();
            here(&ann) == 2 && here(&bo) == 2
        });
        // The host's computer sleeps: the guest notices, and keeps knocking.
        until("noticed", 12, &mut || {
            bo.update();
            bo.world().resource::<Club>().tries > 0
        });
        until("back in", 8, &mut || {
            ann.update();
            bo.update();
            bo.world().resource::<Club>().joined && here(&ann) == 2 && here(&bo) == 2
        });
        assert_eq!(ann.world().resource::<Club>().room.members[1].name, "BO", "not twice, not BO 2");
        // The guest's computer is unplugged: the host does not keep an empty chair for ever.
        until("given up", 18, &mut || {
            ann.update();
            here(&ann) == 1
        });
    }

    #[test]
    fn an_endless_round_is_won_by_whoever_gets_farthest() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, hello("BO"));
        k.hear(1, Up::Endless(Plan { style: 200, grade: 0, falls: 1, chase: 1, look: 0, rules: 0, seed: 1 }));
        assert!(k.room.level.starts_with("ENDLESS: "));
        let mut seeds = Vec::new();
        for round in 1..=2 {
            k.letters();
            k.start();
            let plan = k.room.endless.unwrap();
            seeds.push(plan.seed);
            (0..2).for_each(|i| k.hear(i, Up::Loaded(round)));
            k.tick(0.1);
            assert_eq!(k.room.part, Part::Racing);
            // The host rolls on; the course keeps ahead of whoever is first.
            let spot = |progress, stretch| Spot { round, progress, stretch, ..default() };
            k.hear(0, Up::Here(spot(310, 1)));
            k.hear(1, Up::Here(spot(120, 0)));
            let began = Instant::now();
            while k.given < 4 {
                k.tick(0.0);
                std::thread::sleep(Duration::from_millis(5));
                assert!(began.elapsed().as_secs() < 20);
            }
            k.hear(1, Up::Far { round, metres: 140 });
            k.hear(1, Up::Finished { round, ms: 20_000 });
            k.tick(100.0);
            assert_eq!((k.room.part, k.room.last.map(|l| l < 201.0)), (Part::Racing, Some(true)), "being out first is not winning");
            k.hear(0, Up::Far { round, metres: 333 });
            k.hear(0, Up::Finished { round, ms: 90_000 });
            k.tick(0.1);
            assert_eq!((k.room.part, k.room.standings()), (Part::Results, vec![0, 1]));
            assert_eq!((k.room.members[0].far, k.room.members[1].far, k.room.members[0].wins), (333, 140, round));
            k.tick(RESULT + 0.1);
        }
        assert_ne!(seeds[0], seeds[1], "a new course every round");
        k.room.limit = 2;
        k.start();
        (0..2).for_each(|i| k.hear(i, Up::Loaded(3)));
        k.tick(0.1);
        k.tick(121.0);
        assert_eq!(k.room.part, Part::Results, "time is up");
    }

    #[test]
    fn builders_build_on_while_the_others_race() {
        let mut k = Keeper::new("ANN", 0, 0);
        (1..4).for_each(|i| k.hear(i, hello(&format!("P{i}"))));
        let level = Level { name: "OURS".into(), pieces: Vec::new(), ..default() };
        k.hear(1, Up::Build(true));
        assert!(!k.room.members[1].building, "nothing to build at yet");
        k.hear(1, Up::Site(level.to_bytes()));
        k.hear(1, Up::Build(true));
        k.hear(2, Up::Build(true));
        assert_eq!(k.letters().iter().filter(|l| matches!(l.1, Down::Site(_))).count(), 2);
        k.hear(3, Up::Site(level.to_bytes()));
        assert_eq!(k.room.site, Some((1, "OURS".into())), "not from under their hands");
        let start = crate::level::Piece::new(Kind::Start, IVec3::ZERO);
        k.hear(1, Up::Edit(vec![Change::Add(start.into()), Change::Name("BETTER".into())]));
        assert_eq!(k.letters().iter().filter(|l| matches!(l.1, Down::Edit { from: 1, .. }) && matches!(l.0, Some(1 | 2))).count(), 2);
        k.hear(0, Up::RaceSite);
        assert_eq!(k.room.part, Part::Gathering, "it has no goal yet");
        k.hear(0, Up::Ready(true));
        k.hear(3, Up::Ready(true));
        k.tick(0.1);
        assert_eq!(k.room.members.iter().map(|m| m.racing).collect::<Vec<_>>(), [true, false, false, true]);
        k.end();
        k.enter(Part::Gathering);
        k.hear(2, Up::Edit(vec![Change::Add(crate::level::Piece::new(Kind::Goal, IVec3::Z * -20).into())]));
        k.hear(2, Up::RaceSite);
        assert_eq!((k.room.part, k.room.level.as_str(), k.room.members.iter().all(|m| m.racing && m.building == (m.id == 1 || m.id == 2))), (Part::Loading, "BETTER", true));
        k.gone(2);
        k.hear(1, Up::Build(false));
        k.hear(3, Up::Site(level.to_bytes()));
        assert_eq!(k.room.site.as_ref().map(|s| s.0), Some(2));
    }

    #[test]
    fn a_cup_has_a_winner_and_then_starts_again() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, hello("BO"));
        k.set_cup(3);
        k.room.after = After::SameAgain;
        for n in 1..=3 {
            race(&mut k, &[1, 0]);
            assert_eq!(k.room.raced, n);
            assert_eq!(k.room.champion.as_deref(), (n == 3).then_some("BO"));
            if n < 3 {
                k.tick(RESULT + 0.1);
                assert_eq!(k.room.part, Part::Loading, "straight on within a cup");
                k.enter(Part::Gathering);
            }
        }
        k.tick(PODIUM + 0.1);
        assert_eq!(k.room.part, Part::Gathering, "a breath after a cup");
        k.start();
        assert_eq!((k.room.raced, k.room.champion.clone(), k.room.members[1].points, k.room.members[1].wins), (0, None, 0, 3));
    }

    #[test]
    fn when_most_are_ready_the_rest_are_not_waited_for_long() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, hello("BO"));
        k.hear(0, Up::Ready(true));
        k.tick(0.1);
        assert_eq!(k.room.starts, None, "one of two is not most");
        k.hear(2, hello("CY"));
        k.hear(1, Up::Ready(true));
        k.tick(0.1);
        assert_eq!(k.room.starts, Some(HURRY));
        k.hear(1, Up::Ready(false));
        k.tick(0.1);
        assert_eq!(k.room.starts, None);
        k.hear(1, Up::Ready(true));
        k.tick(0.1);
        k.tick(HURRY + 0.1);
        assert_eq!((k.room.part, k.room.starts), (Part::Loading, None));
        assert!(k.room.members.iter().all(|m| m.racing));
    }

    #[test]
    fn who_comes_back_has_their_points_and_who_was_removed_does_not_come_back() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, Up::Token(77));
        k.hear(1, hello("BO"));
        race(&mut k, &[1, 0]);
        // On a new line before the old one was given up.
        k.hear(5, Up::Token(77));
        k.hear(5, hello("BO"));
        assert_eq!((k.room.members.len(), k.room.members[1].id, k.room.members[1].name.as_str(), k.room.members[1].points), (2, 5, "BO", 10));
        assert_eq!(k.out_you_go, [1]);
        // Hours later, from a game started afresh.
        k.gone(5);
        k.hear(6, Up::Token(1234));
        k.hear(6, hello("BO"));
        assert_eq!(k.room.members[1].points, 10);
        k.letters();
        k.remove(6);
        assert_eq!((k.room.members.len(), k.out_you_go.as_slice()), (1, &[1, 6][..]));
        k.hear(7, Up::Token(1234));
        k.hear(7, hello("SOMEONE ELSE"));
        assert_eq!(k.room.members.len(), 1);
        assert_eq!(k.letters().iter().filter(|l| matches!(l.1, Down::Sorry(_))).count(), 2);
        k.remove(0);
        assert_eq!(k.room.members.len(), 1, "never the host");
    }

    #[test]
    fn what_is_typed_is_made_fit_to_show_and_a_map_picked_over_the_result_is_raced() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, hello("BO"));
        k.hear(1, Up::Chat(format!("  hi\n\u{202e}there {}", "x".repeat(500))));
        k.hear(1, Up::Chat("\n\n".into()));
        k.hear(9, Up::Chat("not in here".into()));
        assert_eq!((k.room.talk.len(), k.room.said), (2, 2));
        assert!(k.room.talk[1].starts_with("BO: HITHERE XXX") && k.room.talk[1].len() <= 64);
        k.room.after = After::NextLevel;
        race(&mut k, &[0, 1]);
        k.hear(1, Up::Pick { level: campaign::all()[20].level.to_bytes(), number: Some(20) });
        k.tick(RESULT + 0.1);
        assert_eq!((k.room.part, k.room.number), (Part::Loading, Some(20)));
        k.room.after = After::AnyMap;
        k.enter(Part::Results);
        k.tick(RESULT + 0.1);
        assert_ne!(k.room.number, Some(20));
    }

    #[test]
    fn how_far_along_someone_is_grows_and_finds_itself_again() {
        let track: Vec<Vec3> = (0..600).map(|i| Vec3::new((i as f32 * 0.02).sin() * 30.0, 0.0, i as f32 * -0.3)).collect();
        let mut at = 0;
        for i in (0..600).step_by(7) {
            at = along(&track, at, track[i] + Vec3::X);
            assert!(at.abs_diff(i) < 8, "{at} {i}");
        }
        assert!(along(&track, 590, track[10]) < 14, "back at a checkpoint");
        assert_eq!(along(&[], 5, Vec3::ZERO), 0);
    }

    #[test]
    fn slow_loaders_and_quitters_never_hold_up_the_rest() {
        let mut k = Keeper::new("ANN", 0, 0);
        k.hear(1, hello("BO"));
        k.start();
        k.hear(0, Up::Loaded(1));
        k.tick(16.0);
        assert_eq!((k.room.part, k.room.members[1].racing), (Part::Racing, false));
        k.hear(0, Up::Finished { round: 1, ms: 5 });
        k.tick(0.1);
        assert_eq!(k.room.part, Part::Results);
        k.room.after = After::NextLevel;
        k.tick(RESULT + 0.1);
        assert_eq!((k.room.part, k.room.number), (Part::Loading, Some(1)));
        // Gone in the middle: the race is over for them, not for the others.
        (0..2).for_each(|i| k.hear(i, Up::Loaded(2)));
        k.tick(0.1);
        k.gone(1);
        k.hear(0, Up::Finished { round: 2, ms: 5 });
        k.tick(0.1);
        assert_eq!(k.room.part, Part::Results);
        k.hear(5, Up::Hello { version: 99, name: "OLD".into(), design: 0, trail: 0 });
        assert!(k.letters().iter().any(|l| l.0 == Some(5) && matches!(l.1, Down::Sorry(_))));
    }

    /// The same over a real socket, with one packet in ten lost.
    #[test]
    fn a_round_over_the_wire() {
        let mut lobby: Lobby<Up, Down> = Lobby::open(0, None).unwrap();
        lobby.host.simulate_loss(0.1);
        let mut k = Keeper::new("ANN", 0, 0);
        let mut guest: Attempt<Down, Up> = Attempt::join(&format!("127.0.0.1:{}", lobby.port()), Boards(Vec::new())).unwrap();
        let (mut said, mut room, mut level, mut go) = (false, Room::default(), None, false);
        let (started, mut last) = (Instant::now(), Instant::now());
        while room.part != Part::Results {
            assert!(started.elapsed() < Duration::from_secs(20), "stuck in {:?}", room.part);
            for e in lobby.poll() {
                match e {
                    HostEvent::Message(id, up) => k.hear(id, up),
                    HostEvent::Disconnected(id) => k.gone(id),
                    HostEvent::Connected(_) => {}
                }
            }
            k.tick(last.elapsed().as_secs_f32());
            last = Instant::now();
            for (to, down) in k.letters() {
                for m in k.room.members.iter().filter(|m| m.id != 0 && to.is_none_or(|t| t == m.id)) {
                    lobby.host.send(m.id, &down);
                }
                if let Down::Go { round, .. } = down {
                    k.hear(0, Up::Finished { round, ms: 7_000 });
                }
            }
            lobby.host.flush();
            for e in guest.poll() {
                match e {
                    ClientEvent::Message(Down::Room(r)) => {
                        if r.part == Part::Gathering && !r.members.iter().any(|m| m.id != 0 && m.ready) {
                            guest.client.send(&Up::Ready(true));
                            k.hear(0, Up::Ready(true));
                        }
                        if r.part == Part::Loading && room.part != Part::Loading {
                            guest.client.send(&Up::Loaded(r.round));
                            k.hear(0, Up::Loaded(r.round));
                        }
                        room = r;
                    }
                    ClientEvent::Message(Down::Level(bytes)) => level = Level::from_bytes(&bytes),
                    ClientEvent::Message(Down::Go { round, .. }) => {
                        go = true;
                        guest.client.send(&Up::Finished { round, ms: 6_000 });
                    }
                    _ => {}
                }
            }
            if guest.client.is_established() && !said {
                said = true;
                guest.client.send(&hello("BO"));
            }
            guest.client.flush();
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(go && level.is_some_and(|l| l.name == campaign::all()[0].level.name));
        assert_eq!(room.members[room.standings()[0]].name, "BO");
    }
}
