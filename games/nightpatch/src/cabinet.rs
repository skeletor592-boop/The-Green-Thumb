//! The games in the arcade machines: small ones for one or two players, all rules and no
//! screen. A machine is plain data that only [`Cab::step`] moves on, sixty times a second, so
//! whoever plays or watches can run it for themselves and is put right now and then.

use crate::ink::{hash, hex};
use bevy::math::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// The picture is this wide for the games; it is drawn at whatever size the screen has.
pub const WIDE: f32 = 160.0;
pub const HIGH: f32 = 128.0;
/// Below the line with the points.
pub const TOP: f32 = 14.0;
pub const DT: f32 = 1.0 / 60.0;
/// The pinball table, seen from above.
pub const FIELD: Vec2 = Vec2::new(100.0, 170.0);

pub const UP: u8 = 1;
pub const DOWN: u8 = 2;
pub const LEFT: u8 = 4;
pub const RIGHT: u8 = 8;
pub const FIRE: u8 = 16;

/// Squares on the boards of WIRES and CABLES.
pub const COLS: i8 = 40;
pub const ROWS: i8 = 28;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Static,
    Ping,
    Wires,
    Cables,
    Bricks,
    Tanks,
    Crossing,
    Pinball,
}

impl Kind {
    /// Those a cabinet has. (The pinball table is a machine of its own.)
    pub const ALL: [Kind; 7] = [Kind::Static, Kind::Ping, Kind::Wires, Kind::Cables, Kind::Bricks, Kind::Tanks, Kind::Crossing];

    pub fn name(self) -> &'static str {
        ["STATIC", "PING", "LIVE WIRES", "CABLE SNAKES", "BRICKS", "TANK YARD", "RUSH HOUR", "SILVER BALL"][self as usize]
    }

    pub fn how(self) -> &'static str {
        ["SHOOT THE NOISE, CATCH THE NOTES", "BACK AND FORTH. SEVEN POINTS WIN", "DO NOT TOUCH ANY WIRE. FIVE ROUNDS WIN", "EAT TWELVE NOTES BEFORE THE OTHER DOES", "ONE WALL, THREE BALLS. HELP EACH OTHER", "SHOTS BOUNCE. FIVE HITS WIN", "GET ACROSS FIVE TIMES. LOOK BOTH WAYS", "LEFT AND RIGHT: FLIPPERS. HOLD FIRE: PLUNGER"][self as usize]
    }

    /// It needs an opponent; a robot will do.
    pub fn duel(self) -> bool {
        !matches!(self, Kind::Static | Kind::Bricks | Kind::Pinball)
    }
}

/// What happened, for the loudspeaker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    Shot,
    Hit,
    Note,
    Crash,
    Blip,
    Win,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    #[default]
    Choose,
    Play,
    Over,
}

/// A bit of light that flies off. Nobody is told about these.
#[derive(Clone, Copy, Debug)]
pub struct Spark {
    pub at: Vec2,
    pub go: Vec2,
    pub life: f32,
    pub tone: Vec3,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cab {
    pub game: Kind,
    pub stage: Stage,
    /// People at it, 1 or 2.
    pub players: u8,
    pub t: f32,
    /// How long this stage has lasted.
    pub since: f32,
    pub seed: i32,
    pub score: [u32; 2],
    /// Who won, or 2: nobody in particular.
    pub won: u8,
    pub was: [u8; 2],
    pub play: Play,
    #[serde(skip)]
    pub sparks: Vec<Spark>,
}

impl PartialEq for Cab {
    fn eq(&self, o: &Self) -> bool {
        (self.game, self.stage, self.players, self.seed, self.score) == (o.game, o.stage, o.players, o.seed, o.score) && self.t == o.t && self.play == o.play
    }
}

impl Default for Cab {
    fn default() -> Self {
        Self { game: Kind::Static, stage: Stage::Choose, players: 1, t: 0.0, since: 0.0, seed: 1, score: [0; 2], won: 2, was: [0; 2], play: Play::None, sparks: vec![] }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Play {
    #[default]
    None,
    Static(Static),
    Ping(Ping),
    Wires(Wires),
    Cables(Snakes),
    Bricks(Bricks),
    Tanks(Tanks),
    Crossing(Crossing),
    Pinball(Pinball),
}

impl Cab {
    pub fn pinball() -> Self {
        Self { game: Kind::Pinball, ..Self::default() }
    }

    /// From somebody else's machine: nothing in it may be out of its bounds.
    pub fn fixed(mut self) -> Option<Self> {
        let fine = |v: Vec2| v.is_finite() && v.abs().max_element() < 1000.0;
        let small = |f: f32| f.is_finite() && f.abs() < 100_000.0;
        self.players = self.players.clamp(1, 2);
        self.won = self.won.min(2);
        let ok = small(self.t) && small(self.since) && match &self.play {
            Play::None => true,
            Play::Static(g) => g.motes.len() < 400 && g.motes.iter().all(|m| fine(m.at) && fine(m.go)) && g.ships.iter().all(|s| fine(s.at)) && small(g.next),
            Play::Ping(g) => fine(g.ball) && fine(g.go) && g.y.iter().all(|y| small(*y)),
            Play::Wires(g) => g.grid.len() == (COLS as usize * ROWS as usize) && g.heads.iter().all(|h| inside(*h)),
            Play::Cables(g) => g.snakes.iter().all(|s| !s.is_empty() && s.len() < 1200 && s.iter().all(|p| inside(*p))) && inside(g.note),
            Play::Bricks(g) => g.wall.len() == 60 && fine(g.ball) && fine(g.go) && g.x.iter().all(|x| small(*x)),
            Play::Tanks(g) => g.tanks.iter().all(|t| fine(t.at) && small(t.turn)) && g.shots.len() < 40 && g.shots.iter().all(|s| fine(s.at) && fine(s.go)),
            Play::Crossing(g) => g.at.iter().all(|p| (0..10).contains(&p.0) && (0..=LANES).contains(&p.1)),
            Play::Pinball(g) => fine(g.ball) && fine(g.go) && g.flip.iter().all(|f| small(*f)) && small(g.pull),
        };
        ok.then_some(self)
    }

    /// Takes over what the machine that runs the game says, but does not tear this player's own
    /// piece out of their hands for the time the news was on its way.
    pub fn put_right(&mut self, news: &Cab, own: Option<usize>) {
        let sparks = std::mem::take(&mut self.sparks);
        let old = std::mem::replace(self, Cab { sparks, ..news.clone() });
        let Some(n) = own.filter(|n| *n < 2) else { return };
        let near = |to: &mut Vec2, mine: Vec2| if to.distance(mine) < 26.0 { *to = mine.lerp(*to, 0.12) };
        match (&mut self.play, &old.play) {
            (Play::Static(a), Play::Static(b)) => near(&mut a.ships[n].at, b.ships[n].at),
            (Play::Tanks(a), Play::Tanks(b)) => {
                near(&mut a.tanks[n].at, b.tanks[n].at);
                if a.tanks[n].at.distance(b.tanks[n].at) < 26.0 { a.tanks[n].turn = b.tanks[n].turn }
            }
            (Play::Ping(a), Play::Ping(b)) => a.y[n] = b.y[n] + (a.y[n] - b.y[n]) * 0.12,
            (Play::Bricks(a), Play::Bricks(b)) => a.x[n] = b.x[n] + (a.x[n] - b.x[n]) * 0.12,
            _ => {}
        }
        self.was[n] = old.was[n];
    }

    fn start(&mut self) {
        let s = self.seed;
        (self.stage, self.since, self.score, self.won) = (Stage::Play, 0.0, [0; 2], 2);
        self.play = match self.game {
            Kind::Static => Play::Static(Static::new(self.players)),
            Kind::Ping => Play::Ping(Ping { y: [70.0; 2], ball: Vec2::new(80.0, 70.0), go: Vec2::ZERO, wait: 0.8, to: (s & 1) as u8 }),
            Kind::Wires => Play::Wires(Wires::new()),
            Kind::Cables => Play::Cables(Snakes::new(s)),
            Kind::Bricks => Play::Bricks(Bricks { x: [60.0, 100.0], wall: vec![1; 60], ball: Vec2::new(60.0, 112.0), go: Vec2::ZERO, lives: 3, level: 0, held: Some(0) }),
            Kind::Tanks => Play::Tanks(Tanks { tanks: Tanks::places(), shots: vec![], safe: [1.0; 2], cool: [0.0; 2], yard: (0..500).map(|k| s + k * 31).find(|y| { let [a, b] = Tanks::places(); Tanks::way(*y, a.at, b.at).is_some() }).unwrap_or(s) }),
            Kind::Crossing => Play::Crossing(Crossing { at: [(3, 0), (6, 0)], cool: [0.0; 2], down: [0.0; 2] }),
            Kind::Pinball => Play::Pinball(Pinball::new()),
        };
    }

    fn end(&mut self, won: u8, heard: &mut Vec<Heard>) {
        (self.stage, self.since, self.won) = (Stage::Over, 0.0, won);
        heard.push(if won < 2 { Heard::Win } else { Heard::Crash });
    }

    fn burst(&mut self, at: Vec2, tone: Vec3) {
        let s = self.seed + (self.t * 60.0) as i32;
        self.sparks.extend((0..14).map(|k| Spark { at, go: Vec2::from_angle(k as f32 * 0.45) * (20.0 + 50.0 * hash(k, s)), life: 0.5, tone }));
        let extra = self.sparks.len().saturating_sub(240);
        self.sparks.drain(..extra);
    }

    /// A sixtieth of a second, with what both players hold down.
    pub fn step(&mut self, hands: [u8; 2]) -> Vec<Heard> {
        let mut heard = Vec::new();
        self.t += DT;
        self.since += DT;
        for s in &mut self.sparks {
            s.at += s.go * DT;
            s.life -= DT;
        }
        self.sparks.retain(|s| s.life > 0.0);
        let new = [hands[0] & !self.was[0], hands[1] & !self.was[1]];
        let any = new[0] | new[1];
        match self.stage {
            Stage::Choose => {
                self.play = Play::None;
                if self.game != Kind::Pinball {
                    let n = Kind::ALL.iter().position(|k| *k == self.game).unwrap_or(0) as i32;
                    let d = (any & (DOWN | RIGHT) != 0) as i32 - (any & (UP | LEFT) != 0) as i32;
                    if d != 0 {
                        self.game = Kind::ALL[(n + d).rem_euclid(Kind::ALL.len() as i32) as usize];
                        heard.push(Heard::Blip);
                    }
                }
                if any & FIRE != 0 && self.since > 0.2 {
                    self.seed = (self.seed.wrapping_mul(1103) ^ (self.t * 977.0) as i32) & 0xff_ffff;
                    self.start();
                    heard.push(Heard::Note);
                }
            }
            Stage::Over => {
                if self.since > 0.7 {
                    if any & FIRE != 0 {
                        self.seed = self.seed.wrapping_add(7) & 0xff_ffff;
                        self.start();
                        heard.push(Heard::Note);
                    } else if any & (UP | DOWN | LEFT | RIGHT) != 0 && self.game != Kind::Pinball {
                        (self.stage, self.since) = (Stage::Choose, 0.0);
                        heard.push(Heard::Blip);
                    }
                }
            }
            Stage::Play => {
                let mut hands = hands;
                let mut new = new;
                if self.players < 2 && self.game.duel() {
                    hands[1] = self.robot();
                    new[1] = hands[1] & !self.was[1];
                }
                let mut play = std::mem::take(&mut self.play);
                match &mut play {
                    Play::Static(g) => g.step(self, hands, &mut heard),
                    Play::Ping(g) => g.step(self, hands, &mut heard),
                    Play::Wires(g) => g.step(self, hands, &mut heard),
                    Play::Cables(g) => g.step(self, hands, &mut heard),
                    Play::Bricks(g) => g.step(self, hands, new, &mut heard),
                    Play::Tanks(g) => g.step(self, hands, new, &mut heard),
                    Play::Crossing(g) => g.step(self, new, &mut heard),
                    Play::Pinball(g) => g.step(self, hands, &mut heard),
                    Play::None => self.stage = Stage::Choose,
                }
                if self.since > 240.0 && self.stage == Stage::Play && matches!(self.game, Kind::Cables | Kind::Crossing | Kind::Tanks) {
                    // Four minutes are enough: whoever has more has won.
                    let s = self.score;
                    self.end(if s[0] == s[1] { 2 } else { (s[1] > s[0]) as u8 }, &mut heard);
                }
                self.play = play;
                self.was = hands;
                return heard;
            }
        }
        self.was = hands;
        heard
    }

    /// What the robot at the second stick holds down.
    fn robot(&self) -> u8 {
        match &self.play {
            Play::Ping(g) => {
                // It watches the ball come, a little late and never quite right.
                let aim = if g.go.x > 0.0 && g.ball.x > 58.0 { g.ball.y + (hash((self.t * 1.3) as i32, 4) - 0.5) * 22.0 } else { 70.0 };
                if aim < g.y[1] - 4.0 { UP } else if aim > g.y[1] + 4.0 { DOWN } else { 0 }
            }
            Play::Wires(g) => {
                let free = |d: usize| { let mut p = g.heads[1]; let mut n = 0; while n < 14 { p = go(p, d); if !inside(p) || g.grid[cell(p)] != 0 { break } n += 1 } n };
                let now = g.dirs[1] as usize;
                let ahead = free(now);
                let sides = [(now + 1) % 4, (now + 3) % 4];
                let best = if free(sides[0]) >= free(sides[1]) { sides[0] } else { sides[1] };
                if ahead < 2 && free(best) > ahead || ahead < 9 && free(best) > ahead && hash((self.t * 12.0) as i32, 7) < 0.10 { BITS[best] } else { 0 }
            }
            Play::Cables(g) => {
                let head = g.snakes[1][0];
                let bad = |d: usize| { let p = go(head, d); !inside(p) || g.snakes.iter().flatten().any(|q| *q == p) };
                let far = |d: usize| { let p = go(head, d); (p.0 as i32 - g.note.0 as i32).abs() + (p.1 as i32 - g.note.1 as i32).abs() + if bad(d) { 500 } else { 0 } + if hash((self.t * 3.0) as i32, 5) < 0.12 && d != g.dirs[1] as usize { 60 } else { 0 } };
                (0..4).filter(|d| (*d + 2) % 4 != g.dirs[1] as usize).min_by_key(|d| far(*d)).map_or(0, |d| BITS[d])
            }
            Play::Tanks(g) => {
                let (me, you) = (g.tanks[1], g.tanks[0]);
                let to = you.at - me.at;
                let seen = !(1..24).any(|k| Tanks::wall(g.yard, me.at + to * k as f32 / 24.0));
                let k = (self.t * 0.9) as i32;
                let to = if seen { to } else { Tanks::way(g.yard, me.at, you.at).unwrap_or(you.at) - me.at };
                let want = to.y.atan2(to.x) + if seen { (hash(k, 3) - 0.5) * 0.3 } else { 0.0 };
                let off = (want - me.turn + PI).rem_euclid(TAU) - PI;
                let turn = if off > 0.08 { RIGHT } else if off < -0.08 { LEFT } else { 0 };
                turn | if off.abs() < 0.5 && (!seen || to.length() > 46.0) { UP } else { 0 } | if seen && off.abs() < 0.13 && (self.t * 2.0).fract() < 0.1 { FIRE } else { 0 }
            }
            Play::Crossing(g) => {
                if (self.t * 5.0).fract() > 0.3 || g.down[1] > 0.0 { return 0 }
                let (x, y) = g.at[1];
                let safe = |y: i8, long: i32| (0..long).all(|k| !Crossing::hit(self.seed, x, y, self.t + k as f32 * 0.07));
                if safe(y + 1, 8) { UP } else if safe(y, 6) { 0 } else if safe(y + 1, 3) { UP } else if safe(y - 1, 6) { DOWN } else { 0 }
            }
            _ => 0,
        }
    }
}

const BITS: [u8; 4] = [UP, RIGHT, DOWN, LEFT];

pub fn inside(p: (i8, i8)) -> bool {
    (0..COLS).contains(&p.0) && (0..ROWS).contains(&p.1)
}

pub fn cell(p: (i8, i8)) -> usize {
    p.1 as usize * COLS as usize + p.0 as usize
}

fn go(p: (i8, i8), d: usize) -> (i8, i8) {
    let (x, y) = [(0, -1), (1, 0), (0, 1), (-1, 0)][d % 4];
    (p.0 + x, p.1 + y)
}

/// Where somebody wants to turn; never straight back.
fn turned(now: u8, hands: u8) -> u8 {
    (0..4).find(|d| hands & BITS[*d] != 0 && d % 2 != now as usize % 2).map_or(now, |d| d as u8)
}

pub fn push(bits: u8) -> Vec2 {
    let axis = |a: u8, b: u8| (bits & a != 0) as i8 as f32 - (bits & b != 0) as i8 as f32;
    Vec2::new(axis(RIGHT, LEFT), axis(DOWN, UP))
}

pub fn tint(n: usize) -> Vec3 {
    hex([0x2fe6ff, 0xff9a3a][n % 2])
}

// ---- STATIC ---------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum What {
    Noise(f32),
    Note,
    /// Whose shot it is.
    Shot(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mote {
    pub what: What,
    pub at: Vec2,
    pub go: Vec2,
    pub life: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ship {
    pub at: Vec2,
    pub lives: u8,
    pub safe: f32,
    pub cool: f32,
}

/// You are a signal in a wire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Static {
    pub ships: [Ship; 2],
    pub motes: Vec<Mote>,
    next: f32,
    count: i32,
}

impl Static {
    fn new(players: u8) -> Self {
        let ship = |n: u8| Ship { at: Vec2::new(28.0, if players < 2 { 70.0 } else { 50.0 + n as f32 * 40.0 }), lives: if n < players { 3 } else { 0 }, safe: 1.5, cool: 0.0 };
        Self { ships: [ship(0), ship(1)], motes: vec![], next: 0.5, count: 0 }
    }

    fn step(&mut self, cab: &mut Cab, hands: [u8; 2], heard: &mut Vec<Heard>) {
        for m in &mut self.motes {
            m.at += m.go * DT;
            m.life -= DT;
        }
        let hard = 1.0 + cab.since / 40.0;
        for (n, s) in self.ships.iter_mut().enumerate().filter(|s| s.1.lives > 0) {
            s.at = (s.at + push(hands[n]).clamp_length_max(1.0) * 88.0 * DT).clamp(Vec2::new(8.0, TOP + 2.0), Vec2::new(WIDE * 0.7, HIGH - 8.0));
            s.cool -= DT;
            s.safe -= DT;
            if hands[n] & FIRE != 0 && s.cool <= 0.0 {
                s.cool = 0.17;
                self.motes.push(Mote { what: What::Shot(n as u8), at: s.at + Vec2::X * 9.0, go: Vec2::X * 190.0, life: 1.0 });
                heard.push(Heard::Shot);
            }
        }
        self.next -= DT;
        if self.next <= 0.0 {
            self.count += 1;
            let r = |k| hash(self.count + cab.seed, k);
            self.next = (0.62 / hard).max(0.16) * (0.6 + 0.8 * r(1)) * if cab.players > 1 { 0.7 } else { 1.0 };
            let at = Vec2::new(WIDE + 12.0, 18.0 + (HIGH - 30.0) * r(2));
            self.motes.push(if r(3) < 0.22 {
                Mote { what: What::Note, at, go: Vec2::new(-46.0, 0.0), life: 9.0 }
            } else {
                Mote { what: What::Noise(4.0 + 5.0 * r(4)), at, go: Vec2::new(-(38.0 + 40.0 * r(5)) * hard, (r(6) - 0.5) * 22.0), life: 9.0 }
            });
        }
        let shots: Vec<(usize, Vec2, u8)> = self.motes.iter().enumerate().filter_map(|(k, m)| if let What::Shot(n) = m.what { Some((k, m.at, n)) } else { None }).collect();
        let mut used = Vec::new();
        for k in 0..self.motes.len() {
            let m = &mut self.motes[k];
            match m.what {
                What::Noise(r) => {
                    if m.at.y < TOP + 2.0 && m.go.y < 0.0 || m.at.y > HIGH - 8.0 && m.go.y > 0.0 {
                        m.go.y = -m.go.y;
                    }
                    if let Some(s) = shots.iter().find(|s| !used.contains(&s.0) && s.1.distance(m.at) < r + 3.5) {
                        used.push(s.0);
                        m.life = 0.0;
                        cab.score[s.2 as usize % 2] += 10;
                        heard.push(Heard::Hit);
                        cab.burst(m.at, hex(0xff5fc0));
                    } else if let Some(s) = self.ships.iter_mut().find(|s| s.lives > 0 && s.safe <= 0.0 && s.at.distance(m.at) < r + 3.5) {
                        m.life = 0.0;
                        (s.safe, s.lives) = (1.8, s.lives - 1);
                        heard.push(Heard::Crash);
                        cab.burst(s.at, hex(0xffe04a));
                    }
                }
                What::Note => {
                    if let Some(n) = self.ships.iter().position(|s| s.lives > 0 && s.at.distance(m.at) < 10.0) {
                        m.life = 0.0;
                        cab.score[n] += 50;
                        heard.push(Heard::Note);
                        cab.burst(m.at, hex(0x3dffb0));
                    }
                }
                What::Shot(_) => {}
            }
        }
        for k in used {
            self.motes[k].life = 0.0;
        }
        self.motes.retain(|m| m.life > 0.0 && m.at.x > -14.0 && m.at.x < WIDE + 24.0);
        if self.ships.iter().all(|s| s.lives == 0) {
            cab.end(2, heard);
        }
    }
}

// ---- PING -----------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ping {
    pub y: [f32; 2],
    pub ball: Vec2,
    pub go: Vec2,
    pub wait: f32,
    /// Who gets the ball.
    to: u8,
}

pub const BAT: f32 = 11.0;

impl Ping {
    fn step(&mut self, cab: &mut Cab, hands: [u8; 2], heard: &mut Vec<Heard>) {
        for n in 0..2 {
            let fast = if n == 1 && cab.players < 2 { 78.0 } else { 105.0 };
            self.y[n] = (self.y[n] + push(hands[n]).y * fast * DT).clamp(TOP + BAT, HIGH - 3.0 - BAT);
        }
        if self.wait > 0.0 {
            self.wait -= DT;
            if self.wait <= 0.0 {
                let up = hash(cab.seed + (cab.t * 60.0) as i32, 1) - 0.5;
                self.go = Vec2::new(if self.to == 1 { 70.0 } else { -70.0 }, up * 80.0);
                heard.push(Heard::Blip);
            }
            return;
        }
        self.ball += self.go * DT;
        if self.ball.y < TOP + 2.0 && self.go.y < 0.0 || self.ball.y > HIGH - 5.0 && self.go.y > 0.0 {
            self.go.y = -self.go.y;
            heard.push(Heard::Blip);
        }
        for (n, x) in [(0, 10.0), (1, WIDE - 10.0)] {
            let side = if n == 0 { -1.0 } else { 1.0 };
            let off = (self.ball.y - self.y[n]) / BAT;
            if self.go.x * side > 0.0 && (self.ball.x - x) * side > -3.0 && (self.ball.x - x) * side < 4.0 && off.abs() < 1.2 {
                // Where it hits decides where it goes; every hit makes it faster.
                let fast = (self.go.length() * 1.06 + 2.0).min(230.0);
                self.go = Vec2::from_angle(off * 0.95) * fast;
                self.go.x = self.go.x.abs() * -side;
                heard.push(Heard::Hit);
                cab.burst(self.ball, tint(n) * 0.5);
            }
        }
        if self.ball.x < -4.0 || self.ball.x > WIDE + 4.0 {
            let n = (self.ball.x < 0.0) as usize;
            cab.score[n] += 1;
            (self.ball, self.go, self.wait, self.to) = (Vec2::new(80.0, 70.0), Vec2::ZERO, 0.9, 1 - n as u8);
            heard.push(Heard::Crash);
            if cab.score[n] >= 7 {
                cab.end(n as u8, heard);
            }
        }
    }
}

// ---- LIVE WIRES -----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wires {
    /// 0: free, else whose wire.
    pub grid: Vec<u8>,
    pub heads: [(i8, i8); 2],
    dirs: [u8; 2],
    want: [u8; 2],
    next: f32,
    /// The round is over for so long: who is left (2: nobody).
    pub pause: f32,
    pub left: u8,
}

impl Wires {
    fn new() -> Self {
        let mut w = Self { grid: vec![0; COLS as usize * ROWS as usize], heads: [(8, 14), (31, 13)], dirs: [1, 3], want: [1, 3], next: 0.8, pause: 0.0, left: 2 };
        for n in 0..2 { w.grid[cell(w.heads[n])] = n as u8 + 1 }
        w
    }

    fn step(&mut self, cab: &mut Cab, hands: [u8; 2], heard: &mut Vec<Heard>) {
        if self.pause > 0.0 {
            self.pause -= DT;
            if self.pause <= 0.0 {
                *self = Self::new();
            }
            return;
        }
        for n in 0..2 {
            let to = turned(self.dirs[n], hands[n]);
            if to != self.dirs[n] { self.want[n] = to }
        }
        self.next -= DT;
        if self.next > 0.0 {
            return;
        }
        self.next += 0.066;
        self.dirs = self.want;
        let to = [0, 1].map(|n| go(self.heads[n], self.dirs[n] as usize));
        let dead = [0, 1].map(|n: usize| !inside(to[n]) || self.grid[cell(to[n])] != 0 || to[0] == to[1]);
        for n in 0..2 {
            if dead[n] {
                cab.burst(Vec2::new(self.heads[n].0 as f32 * 4.0 + 2.0, TOP + 2.0 + self.heads[n].1 as f32 * 4.0), tint(n));
            } else {
                self.grid[cell(to[n])] = n as u8 + 1;
                self.heads[n] = to[n];
            }
        }
        if dead[0] || dead[1] {
            heard.push(Heard::Crash);
            (self.pause, self.left) = (1.4, if dead[0] && dead[1] { 2 } else { dead[0] as u8 });
            if self.left < 2 {
                let n = self.left as usize;
                cab.score[n] += 1;
                if cab.score[n] >= 5 {
                    cab.end(n as u8, heard);
                }
            }
        }
    }
}

// ---- CABLE SNAKES ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snakes {
    /// Squares from the head on.
    pub snakes: [Vec<(i8, i8)>; 2],
    dirs: [u8; 2],
    want: [u8; 2],
    grow: [u8; 2],
    pub note: (i8, i8),
    next: f32,
    count: i32,
}

impl Snakes {
    fn new(seed: i32) -> Self {
        let mut s = Self { snakes: [Self::fresh(0), Self::fresh(1)], dirs: [1, 3], want: [1, 3], grow: [0; 2], note: (20, 14), next: 0.8, count: seed };
        s.place();
        s
    }

    fn fresh(n: usize) -> Vec<(i8, i8)> {
        (0..4).map(|k| if n == 0 { (6 - k, 8) } else { (COLS - 7 + k, ROWS - 9) }).collect()
    }

    fn place(&mut self) {
        for k in 0..60 {
            self.count = self.count.wrapping_add(1);
            self.note = (1 + (hash(self.count, 3) * (COLS - 2) as f32) as i8, 1 + (hash(self.count, 8) * (ROWS - 2) as f32) as i8);
            if k == 59 || !self.snakes.iter().flatten().any(|p| *p == self.note) { return }
        }
    }

    fn step(&mut self, cab: &mut Cab, hands: [u8; 2], heard: &mut Vec<Heard>) {
        for n in 0..2 {
            let to = turned(self.dirs[n], hands[n]);
            if to != self.dirs[n] { self.want[n] = to }
        }
        self.next -= DT;
        if self.next > 0.0 {
            return;
        }
        self.next += 0.105;
        self.dirs = self.want;
        for n in 0..2 {
            let to = go(self.snakes[n][0], self.dirs[n] as usize);
            let tail = self.snakes[n].len() - 1;
            let bit = self.snakes.iter().enumerate().any(|(o, s)| s.iter().enumerate().any(|(k, p)| *p == to && !(o == n && k == tail)));
            if !inside(to) || bit {
                // Unplugged: it starts again, short, and has lost two notes.
                cab.burst(Vec2::new(self.snakes[n][0].0 as f32 * 4.0 + 2.0, TOP + 2.0 + self.snakes[n][0].1 as f32 * 4.0), tint(n));
                self.snakes[n] = Self::fresh(n);
                (self.dirs[n], self.want[n], self.grow[n]) = ([1, 3][n], [1, 3][n], 0);
                cab.score[n] = cab.score[n].saturating_sub(2);
                heard.push(Heard::Crash);
                continue;
            }
            self.snakes[n].insert(0, to);
            if self.grow[n] > 0 { self.grow[n] -= 1 } else { self.snakes[n].pop(); }
            if to == self.note {
                self.grow[n] += 3;
                cab.score[n] += 1;
                heard.push(Heard::Note);
                cab.burst(Vec2::new(to.0 as f32 * 4.0 + 2.0, TOP + 2.0 + to.1 as f32 * 4.0), hex(0x3dffb0));
                self.place();
                if cab.score[n] >= 12 {
                    return cab.end(n as u8, heard);
                }
            }
        }
    }
}

// ---- BRICKS ---------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bricks {
    pub x: [f32; 2],
    /// Ten by six; how many hits each still takes.
    pub wall: Vec<u8>,
    pub ball: Vec2,
    go: Vec2,
    pub lives: u8,
    pub level: u8,
    /// Whose bat the ball lies on.
    held: Option<u8>,
}

pub const BAT_WIDE: f32 = 13.0;
pub const FLOOR: f32 = 118.0;

impl Bricks {
    fn step(&mut self, cab: &mut Cab, hands: [u8; 2], new: [u8; 2], heard: &mut Vec<Heard>) {
        for n in 0..cab.players as usize {
            self.x[n] = (self.x[n] + push(hands[n]).x * 120.0 * DT).clamp(BAT_WIDE, WIDE - BAT_WIDE);
        }
        if let Some(n) = self.held {
            let n = n as usize % cab.players as usize;
            self.ball = Vec2::new(self.x[n], FLOOR - 4.0);
            if new[n] & FIRE != 0 {
                self.held = None;
                self.go = Vec2::from_angle(-1.2 - 0.7 * hash(cab.seed + (cab.t * 60.0) as i32, 2)) * (84.0 + self.level as f32 * 10.0);
                heard.push(Heard::Shot);
            }
            return;
        }
        // (In halves, so that a fast one goes through nothing.)
        for _ in 0..2 {
            let old = self.ball;
            self.ball += self.go * DT * 0.5;
            if self.ball.x < 2.0 && self.go.x < 0.0 || self.ball.x > WIDE - 2.0 && self.go.x > 0.0 { self.go.x = -self.go.x; heard.push(Heard::Blip) }
            if self.ball.y < TOP + 2.0 && self.go.y < 0.0 { self.go.y = -self.go.y; heard.push(Heard::Blip) }
            let at = |p: Vec2| { let q = ((p - Vec2::new(0.0, 24.0)) / Vec2::new(16.0, 6.0)).floor(); (q.x >= 0.0 && q.x < 10.0 && q.y >= 0.0 && q.y < 6.0).then(|| q.y as usize * 10 + q.x as usize) };
            if let Some(b) = at(self.ball).filter(|b| self.wall[*b] > 0) {
                self.wall[b] -= 1;
                let who = if cab.players > 1 && (self.x[1] - self.ball.x).abs() < (self.x[0] - self.ball.x).abs() { 1 } else { 0 };
                cab.score[who] += 10 * (6 - b as u32 / 10);
                heard.push(Heard::Hit);
                cab.burst(self.ball, crate::show::wheel(b as f32 / 60.0) * 0.8);
                if at(Vec2::new(old.x, self.ball.y)) == Some(b) { self.go.y = -self.go.y } else { self.go.x = -self.go.x }
                self.ball = old;
                self.go = (self.go * 1.004).clamp_length_max(190.0);
            }
            for n in 0..cab.players as usize {
                let off = (self.ball.x - self.x[n]) / BAT_WIDE;
                if self.go.y > 0.0 && self.ball.y > FLOOR - 3.0 && old.y < FLOOR + 1.0 && off.abs() < 1.15 {
                    self.go = Vec2::new(off * 0.9, -1.0).normalize() * self.go.length();
                    heard.push(Heard::Blip);
                }
            }
        }
        if self.ball.y > HIGH + 4.0 {
            self.lives -= 1;
            heard.push(Heard::Crash);
            self.held = Some(if cab.players > 1 { self.lives % 2 } else { 0 });
            if self.lives == 0 {
                return cab.end(2, heard);
            }
        }
        if self.wall.iter().all(|w| *w == 0) {
            self.level = self.level.saturating_add(1);
            self.held = Some(0);
            self.wall = (0..60).map(|b| 1 + (b / 10 < self.level as usize) as u8).collect();
            heard.push(Heard::Win);
        }
    }
}

// ---- TANK YARD ------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tank {
    pub at: Vec2,
    pub turn: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    pub at: Vec2,
    pub go: Vec2,
    pub whose: u8,
    left: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tanks {
    pub tanks: [Tank; 2],
    pub shots: Vec<Shot>,
    pub safe: [f32; 2],
    cool: [f32; 2],
    pub yard: i32,
}

pub const TANK: f32 = 3.5;

impl Tanks {
    fn places() -> [Tank; 2] {
        [Tank { at: Vec2::new(14.0, 70.0), turn: 0.0 }, Tank { at: Vec2::new(WIDE - 14.0, 70.0), turn: PI }]
    }

    /// Whether there is a wall: blocks of eight, the same from both ends, never near the start.
    pub fn wall(yard: i32, p: Vec2) -> bool {
        if p.x < 2.0 || p.x > WIDE - 2.0 || p.y < TOP + 1.0 || p.y > HIGH - 2.0 {
            return true;
        }
        let (x, y) = ((p.x / 8.0) as i32, ((p.y - TOP) / 8.0) as i32);
        let (x, y) = if x > 9 { (19 - x, 13 - y) } else { (x, y) };
        // Every wall is two blocks long, on a grid of four: there is always a way round.
        let (a, b) = (x / 4, (y + 1) / 4);
        let r = hash(yard + a * 7, b * 3 + 1);
        x > 3 && r < 0.86 && if r < 0.43 { x % 4 == 1 && (y + 1) % 4 != 0 } else { (y + 1) % 4 == 2 && x % 4 != 0 }
    }

    /// The next place to go on the way from one to the other.
    fn way(yard: i32, from: Vec2, to: Vec2) -> Option<Vec2> {
        let block = |p: Vec2| (((p.x / 8.0) as i32).clamp(0, 19), (((p.y - TOP) / 8.0) as i32).clamp(0, 13));
        let mid = |b: (i32, i32)| Vec2::new(b.0 as f32 * 8.0 + 4.0, TOP + b.1 as f32 * 8.0 + 4.0);
        let (start, end) = (block(from), block(to));
        // From the far end back, so that the first that touches the start is the next step.
        let mut seen = vec![end];
        let mut k = 0;
        while k < seen.len() {
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let b = (seen[k].0 + d.0, seen[k].1 + d.1);
                if b == start { return Some(mid(seen[k])) }
                if (0..20).contains(&b.0) && (0..14).contains(&b.1) && !seen.contains(&b) && !Self::wall(yard, mid(b)) { seen.push(b) }
            }
            k += 1;
        }
        None
    }

    fn free(yard: i32, p: Vec2) -> bool {
        (0..8).all(|k| !Self::wall(yard, p + Vec2::from_angle(k as f32 * TAU / 8.0) * TANK))
    }

    fn step(&mut self, cab: &mut Cab, hands: [u8; 2], new: [u8; 2], heard: &mut Vec<Heard>) {
        for n in 0..2 {
            self.safe[n] -= DT;
            self.cool[n] -= DT;
            let go = push(hands[n]);
            let other = self.tanks[1 - n].at;
            let t = &mut self.tanks[n];
            t.turn = (t.turn + go.x * 3.0 * DT).rem_euclid(TAU);
            let step = Vec2::from_angle(t.turn) * -go.y * if go.y < 0.0 { 34.0 } else { 22.0 } * DT;
            // (Along a wall it slides.)
            for d in [Vec2::new(step.x, 0.0), Vec2::new(0.0, step.y)] {
                let to = t.at + d;
                if Self::free(self.yard, to) && (to.distance(other) > TANK * 2.0 || to.distance(other) > t.at.distance(other)) { t.at = to }
            }
            if new[n] & FIRE != 0 && self.cool[n] <= 0.0 && self.shots.iter().filter(|s| s.whose == n as u8).count() < 3 {
                self.cool[n] = 0.3;
                let d = Vec2::from_angle(t.turn);
                let at = t.at + d * (TANK + 2.5);
                if !Self::wall(self.yard, at) {
                    self.shots.push(Shot { at, go: d * 85.0, whose: n as u8, left: 2 });
                }
                heard.push(Heard::Shot);
            }
        }
        let mut hit = None;
        for s in &mut self.shots {
            for d in [Vec2::new(s.go.x, 0.0), Vec2::new(0.0, s.go.y)] {
                if Self::wall(self.yard, s.at + d * DT) {
                    if d.x != 0.0 { s.go.x = -s.go.x } else { s.go.y = -s.go.y }
                    if s.left == 0 { s.go = Vec2::ZERO } else { s.left -= 1; heard.push(Heard::Blip) }
                } else {
                    s.at += d * DT;
                }
            }
            if let Some(n) = (0..2).find(|n| self.safe[*n] <= 0.0 && self.tanks[*n].at.distance(s.at) < TANK + 1.2) {
                hit = Some(n);
                break;
            }
        }
        self.shots.retain(|s| s.go != Vec2::ZERO);
        if let Some(n) = hit {
            cab.burst(self.tanks[n].at, tint(n));
            cab.burst(self.tanks[n].at, hex(0xffe04a));
            heard.push(Heard::Crash);
            self.shots.clear();
            self.tanks = Self::places();
            self.safe = [1.0; 2];
            cab.score[1 - n] += 1;
            if cab.score[1 - n] >= 5 {
                cab.end(1 - n as u8, heard);
            }
        }
    }
}

// ---- RUSH HOUR ------------------------------------------------------------------------------

/// The far side.
pub const LANES: i8 = 9;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crossing {
    /// Column and lane; lane 0 is this side.
    pub at: [(i8, i8); 2],
    cool: [f32; 2],
    /// Flat on the road for so long.
    pub down: [f32; 2],
}

impl Crossing {
    /// The cars in a lane: where the first is, how far apart they are, how long, which way.
    pub fn cars(seed: i32, lane: i8, t: f32) -> Option<(f32, f32, f32, f32)> {
        if lane <= 0 || lane >= LANES || lane == 5 {
            return None;
        }
        let r = |k| hash(seed + lane as i32 * 13, k);
        let (gap, long) = (52.0 + 34.0 * r(1), if r(2) < 0.3 { 24.0 } else { 13.0 });
        let way = if lane % 2 == 0 { 1.0 } else { -1.0 };
        Some((((r(3) * gap) + t * way * (20.0 + 26.0 * r(4) + lane as f32)).rem_euclid(gap), gap, long, way))
    }

    fn hit(seed: i32, x: i8, lane: i8, t: f32) -> bool {
        let Some((first, gap, long, _)) = Self::cars(seed, lane, t) else { return false };
        let at = x as f32 * 16.0 + 8.0;
        let off = (at - first + gap * 0.5).rem_euclid(gap) - gap * 0.5;
        off.abs() < long * 0.5 + 3.5
    }

    fn step(&mut self, cab: &mut Cab, new: [u8; 2], heard: &mut Vec<Heard>) {
        for n in 0..2 {
            self.cool[n] -= DT;
            if self.down[n] > 0.0 {
                self.down[n] -= DT;
                if self.down[n] <= 0.0 { self.at[n] = ([3, 6][n], 0) }
                continue;
            }
            let d = push(new[n]);
            if d != Vec2::ZERO && self.cool[n] <= 0.0 {
                self.cool[n] = 0.09;
                let p = &mut self.at[n];
                if d.y != 0.0 { p.1 = (p.1 - d.y as i8).clamp(0, LANES) } else { p.0 = (p.0 + d.x as i8).clamp(0, 9) }
                heard.push(Heard::Blip);
            }
            let (x, y) = self.at[n];
            let place = Vec2::new(x as f32 * 16.0 + 8.0, HIGH - 8.0 - y as f32 * 11.0);
            if Self::hit(cab.seed, x, y, cab.t) {
                self.down[n] = 0.9;
                heard.push(Heard::Crash);
                cab.burst(place, tint(n));
            } else if y >= LANES {
                cab.score[n] += 1;
                heard.push(Heard::Note);
                cab.burst(place, hex(0x3dffb0));
                self.at[n] = ([3, 6][n], 0);
                if cab.score[n] >= 5 {
                    return cab.end(n as u8, heard);
                }
            }
        }
    }
}

// ---- SILVER BALL ----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pinball {
    pub ball: Vec2,
    pub go: Vec2,
    /// How far up each flipper is, 0 to 1.
    pub flip: [f32; 2],
    /// How far the plunger is drawn.
    pub pull: f32,
    pub balls: [u8; 2],
    pub turn: u8,
    /// Which targets are down, and lamps of the bumpers.
    pub down: u8,
    pub lamps: [f32; 4],
    pub times: u8,
    /// How long the ball has hardly moved.
    still: f32,
}

pub const BALL: f32 = 2.6;
pub const PEGS: [(f32, f32, f32); 4] = [(32.0, 48.0, 7.5), (60.0, 44.0, 7.5), (46.0, 68.0, 7.5), (45.0, 26.0, 4.0)];
/// Where each flipper hangs, and its length.
pub const FLIPPERS: [(f32, f32); 2] = [(27.0, 146.0), (63.0, 146.0)];
pub const FLIPPER: f32 = 14.5;
const LANE: f32 = 94.0;
/// Where the ball lies on the plunger.
const REST: f32 = 160.0;

/// The walls: two ends each, and how much they kick.
pub const WALLS: [(f32, f32, f32, f32, f32); 17] = [
    (2.0, 30.0, 2.0, 120.0, 0.0),
    (2.0, 30.0, 12.0, 10.0, 0.0),
    (12.0, 10.0, 30.0, 2.0, 0.0),
    (30.0, 2.0, 74.0, 2.0, 0.0),
    (74.0, 2.0, 90.0, 9.0, 0.0),
    (90.0, 9.0, 98.0, 26.0, 0.0),
    (98.0, 26.0, 98.0, 166.0, 0.0),
    // The plunger's lane.
    (90.0, 40.0, 90.0, 166.0, 0.0),
    (90.0, 40.0, 84.0, 52.0, 0.0),
    (84.0, 52.0, 88.0, 120.0, 0.0),
    // Down to the flippers.
    (2.0, 120.0, 27.0, 144.0, 0.0),
    (88.0, 120.0, 63.0, 144.0, 0.0),
    // Rubber above them.
    (14.0, 100.0, 14.0, 116.0, 0.0),
    (14.0, 100.0, 23.0, 124.0, 1.0),
    (14.0, 116.0, 23.0, 124.0, 0.0),
    (76.0, 100.0, 67.0, 124.0, 1.0),
    (76.0, 100.0, 76.0, 116.0, 0.0),
];
/// Three to knock down.
pub const TARGETS: [(f32, f32); 3] = [(80.0, 62.0), (80.5, 72.0), (81.0, 82.0)];

pub fn flipper(n: usize, up: f32) -> (Vec2, Vec2) {
    let a = Vec2::from(FLIPPERS[n]);
    let turn = 0.52 - 1.05 * up;
    let d = Vec2::from_angle(turn);
    (a, a + Vec2::new(if n == 0 { d.x } else { -d.x }, d.y) * FLIPPER)
}

impl Pinball {
    pub fn new() -> Self {
        Self { ball: Vec2::new(LANE, REST), go: Vec2::ZERO, flip: [0.0; 2], pull: 0.0, balls: [3; 2], turn: 0, down: 0, lamps: [0.0; 4], times: 1, still: 0.0 }
    }

    pub fn waiting(&self) -> bool {
        self.ball.x > 90.0 && self.ball.y > 150.0
    }

    /// Off a line; how hard it hit, if it did.
    fn bounce(&mut self, a: Vec2, b: Vec2, thick: f32, give: f32, moving: Vec2) -> f32 {
        let ab = b - a;
        let near = a + ab * ((self.ball - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let off = self.ball - near;
        let far = off.length();
        if far >= BALL + thick || far < 1e-4 {
            return 0.0;
        }
        let out = off / far;
        self.ball = near + out * (BALL + thick);
        let into = (self.go - moving).dot(out);
        if into < 0.0 {
            self.go -= out * into * (1.0 + give);
        }
        (-into).max(0.0)
    }

    fn step(&mut self, cab: &mut Cab, hands: [u8; 2], heard: &mut Vec<Heard>) {
        let who = self.turn as usize % 2;
        let hold = hands[who] | if cab.players < 2 { hands[1] } else { 0 };
        for l in &mut self.lamps { *l = (*l - DT * 3.0).max(0.0) }
        let ready = self.waiting() && self.go.length() < 4.0;
        if ready {
            if hold & FIRE != 0 {
                self.pull = (self.pull + DT * 0.9).min(1.0);
            } else if self.pull > 0.0 {
                self.go = Vec2::new(0.0, -(110.0 + 150.0 * self.pull));
                self.pull = 0.0;
                heard.push(Heard::Shot);
            }
        } else {
            self.pull = 0.0;
        }
        let old = self.flip;
        const PARTS: usize = 10;
        let dt = DT / PARTS as f32;
        for _ in 0..PARTS {
            let was = self.flip;
            for (n, bit) in [LEFT, RIGHT].into_iter().enumerate() {
                let up = hold & bit != 0 || !ready && hold & FIRE != 0;
                self.flip[n] = (self.flip[n] + if up { 15.0 } else { -9.0 } * dt).clamp(0.0, 1.0);
            }
            if self.ball.y == REST && self.go == Vec2::ZERO {
                continue;
            }
            self.go.y += 118.0 * dt;
            self.go = self.go.clamp_length_max(330.0);
            self.ball += self.go * dt;
            // One way: out of the plunger's lane, never back in.
            if self.ball.x < 90.0 && self.ball.y < 40.0 { self.bounce(Vec2::new(90.0, 40.0), Vec2::new(97.0, 22.0), 0.3, 0.5, Vec2::ZERO); }
            for (k, w) in WALLS.iter().enumerate() {
                let hard = self.bounce(Vec2::new(w.0, w.1), Vec2::new(w.2, w.3), 0.6, 0.45, Vec2::ZERO);
                if w.4 > 0.0 && hard > 22.0 {
                    let out = Vec2::new(if k < 15 { 1.0 } else { -1.0 }, -0.5).normalize();
                    self.go += out * 95.0;
                    cab.score[who] += 10;
                    heard.push(Heard::Hit);
                }
            }
            for (k, p) in PEGS.iter().enumerate() {
                let at = Vec2::new(p.0, p.1);
                let off = self.ball - at;
                if off.length() < p.2 + BALL && off.length() > 1e-3 {
                    let out = off.normalize();
                    self.ball = at + out * (p.2 + BALL);
                    let into = self.go.dot(out).min(0.0);
                    self.go += out * (90.0 - into * 1.2);
                    cab.score[who] += 100 * self.times as u32;
                    self.lamps[k] = 1.0;
                    heard.push(Heard::Blip);
                }
            }
            for (k, t) in TARGETS.iter().enumerate() {
                if self.down & 1 << k == 0 && self.bounce(Vec2::new(t.0, t.1 - 3.5), Vec2::new(t.0, t.1 + 3.5), 0.8, 0.5, Vec2::ZERO) > 0.0 {
                    self.down |= 1 << k;
                    cab.score[who] += 250 * self.times as u32;
                    heard.push(Heard::Note);
                    cab.burst(self.ball, hex(0x3dffb0));
                }
            }
            if self.down == 7 {
                self.down = 0;
                self.times = (self.times + 1).min(9);
                heard.push(Heard::Win);
            }
            for n in 0..2 {
                let (a, b) = flipper(n, self.flip[n]);
                let tip = flipper(n, was[n]).1;
                let k = ((self.ball - a).dot(b - a) / FLIPPER.powi(2)).clamp(0.0, 1.0);
                self.bounce(a, b, 1.3, 0.25, (b - tip) / dt * k);
            }
        }
        if (0..2).any(|n| old[n] < 0.1 && self.flip[n] >= 0.1 && self.flip[n] > old[n]) {
            heard.push(Heard::Shot);
        }
        // A ball that lies on something nobody can reach is given a shove, as people do.
        self.still = if self.go.length() < 5.0 && !self.waiting() { self.still + DT } else { 0.0 };
        if self.still > 2.0 {
            self.go += Vec2::new(hash((cab.t * 60.0) as i32, 1) - 0.5, -0.8) * 90.0;
            self.still = 0.0;
        }
        if self.ball.y > FIELD.y + 6.0 || !self.ball.is_finite() || self.ball.x < -5.0 || self.ball.x > 105.0 || self.ball.y < -5.0 {
            heard.push(Heard::Crash);
            self.balls[who] -= 1;
            let other = 1 - who;
            if cab.players > 1 && self.balls[other] > 0 { self.turn = other as u8 }
            (self.ball, self.go, self.times, self.down) = (Vec2::new(LANE, REST), Vec2::ZERO, 1, 0);
            if self.balls[self.turn as usize] == 0 {
                let s = cab.score;
                cab.end(if cab.players < 2 || s[0] == s[1] { 2 } else { (s[1] > s[0]) as u8 }, heard);
            }
        } else if self.ball.y > 164.0 && self.ball.x > 90.0 {
            // It rests on the plunger.
            self.ball = Vec2::new(LANE, REST);
            self.go = Vec2::ZERO;
        }
    }
}

impl Default for Pinball {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begin(kind: Kind, players: u8, seed: i32) -> Cab {
        let mut c = Cab { game: kind, players, seed, ..Cab::default() };
        c.start();
        c
    }

    /// Every game comes to an end when two people press whatever they like, and is always in
    /// a state that may be sent to others.
    #[test]
    fn every_game_ends() {
        for kind in Kind::ALL.into_iter().chain([Kind::Pinball]) {
            for players in 1..=2u8 {
                let mut c = begin(kind, players, 11 + players as i32);
                let mut steps = 0;
                while c.stage == Stage::Play && steps < 60 * 60 * 30 {
                    // (A new idea every sixth of a second.)
                    let k = steps / 10;
                    let press = |n: i32| (0..5).map(|b| ((hash(k, n * 7 + b) < if b == 4 { 0.5 } else { 0.3 }) as u8) << b).sum::<u8>();
                    // Whoever catches every ball in BRICKS plays for ever: let go of it now and then.
                    c.step([press(1), press(2)]);
                    steps += 1;
                    if steps % 600 == 0 {
                        assert!(c.clone().fixed().is_some(), "{kind:?}");
                    }
                }
                assert_eq!(c.stage, Stage::Over, "{kind:?} with {players} goes on for ever: {:?}", c.score);
                assert!(kind.duel() == (c.won < 2) || matches!(kind, Kind::Pinball | Kind::Cables | Kind::Crossing | Kind::Tanks), "{kind:?}");
                for _ in 0..60 { c.step([0; 2]); }
                c.step([FIRE, 0]);
                assert_eq!((c.stage, c.score), (Stage::Play, [0; 2]));
            }
        }
    }

    /// The robot puts up a fight against somebody who does nothing.
    #[test]
    fn the_robot_beats_a_sleeper() {
        for kind in [Kind::Ping, Kind::Wires, Kind::Cables, Kind::Tanks, Kind::Crossing] {
            let mut won = 0;
            for seed in 1..=3 {
                let mut c = begin(kind, 1, seed);
                for _ in 0..60 * 60 * 8 {
                    c.step([0; 2]);
                    if c.stage != Stage::Play { break }
                }
                won += (c.won == 1) as i32;
            }
            assert_eq!(won, 3, "{kind:?}");
        }
    }

    /// The ball leaves its lane, stays on the table, and good play gets more out of it.
    #[test]
    fn the_ball_stays_on_the_table() {
        let mut best = 0;
        for seed in 0..6 {
            let mut c = begin(Kind::Pinball, 1, seed);
            for _ in 0..60 * 60 * 10 {
                let Play::Pinball(g) = &c.play else { break };
                assert!(g.ball.x > -1.0 && g.ball.x < 101.0 && g.ball.y > -1.0, "{:?}", g.ball);
                let near = g.ball.y > 138.0 && g.ball.y < 156.0;
                let hold = if g.waiting() { if g.pull < 0.8 { FIRE } else { 0 } } else if near && g.ball.x < 45.0 { LEFT } else if near { RIGHT } else { 0 };
                c.step([hold, 0]);
                if c.stage == Stage::Over { break }
            }
            best = best.max(c.score[0]);
        }
        assert!(best > 2000, "{best}");
    }

    #[test]
    fn yards_have_a_way_through() {
        for yard in 0..200 {
            let [a, b] = Tanks::places();
            if Tanks::way(yard, a.at, b.at).is_none() { continue }
            assert!(Tanks::free(yard, a.at) && Tanks::free(yard, b.at));
            // Flood the yard from one end, a tank wide.
            let mut seen = vec![a.at.as_ivec2()];
            let mut k = 0;
            while k < seen.len() {
                for d in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
                    let p = seen[k] + bevy::math::IVec2::from(d);
                    if !seen.contains(&p) && Tanks::free(yard, p.as_vec2()) { seen.push(p) }
                }
                k += 1;
            }
            assert!(seen.iter().any(|p| p.as_vec2().distance(b.at) < 3.0), "yard {yard}");
        }
    }

    #[test]
    fn what_is_mine_stays_in_my_hands() {
        let mut here = begin(Kind::Static, 2, 4);
        let mut there = here.clone();
        for _ in 0..12 { here.step([0, RIGHT | UP]); there.step([0, 0]); }
        let at = |c: &Cab| if let Play::Static(g) = &c.play { g.ships[1].at } else { Vec2::ZERO };
        let (mine, theirs) = (at(&here), at(&there));
        assert!(mine.distance(theirs) > 5.0);
        here.put_right(&there, Some(1));
        assert!(at(&here).distance(mine) < 4.0);
        here.put_right(&there, None);
        assert_eq!(at(&here), theirs);
    }
}
