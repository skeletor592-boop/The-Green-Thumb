//! What the host runs: the rooms of lesser lights, the keeper and its plays, who has fallen,
//! and when the next hall opens. Everyone else gets a copy of [`Hall`] a few times a second,
//! and the [`News`] as it happens.

use crate::{
    plays::{Does, From, Move, Play, plays},
    shards::{Beat, HALL, HZ, Light, PX, Who, move_of},
};
use bevy::prelude::*;
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// Six halls of an act.
    Lamps,
    /// Keeper after keeper.
    EveryOne,
    Endless,
    /// One keeper, no hearts lost.
    Practice,
}

/// What was chosen before the round.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub mode: Mode,
    pub act: u8,
    pub keeper: u8,
    /// CALM, NORMAL, SHARP.
    pub hard: u8,
}

impl Default for Plan {
    fn default() -> Self {
        Self { mode: Mode::Lamps, act: 0, keeper: 0, hard: 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    Lights,
    Keeper,
    /// Panes to choose from.
    Quiet,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum State {
    #[default]
    Arrive,
    Windup,
    Making,
    /// All that is done to it counts double.
    Open,
    /// Between two phases.
    Break,
    Reel,
    Gone,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Boss {
    pub life: f32,
    pub most: f32,
    pub phase: u8,
    pub play: u8,
    pub state: State,
    pub since: f32,
    pub target: u8,
    pub held: Vec2,
    pub door: f32,
    pub copies: Vec<Vec2>,
    pub spots: Vec<Vec2>,
    pub order: Vec<u8>,
    pub poise: f32,
    /// From, to, when.
    pub rush: Option<(Vec2, Vec2, f32)>,
    /// Where it was let go of, and when: it drifts home from there.
    pub loose: (Vec2, f32),
}

pub const RUSH: f32 = 15.0;
const RUSH_AIM: f32 = 26.0;

impl Boss {
    pub fn place(&self, now: f32) -> Vec2 {
        if let Some((from, to, at)) = self.rush {
            let k = ((now - at) / RUSH).clamp(0.0, 1.0);
            return from.lerp(to, k);
        }
        let home = Vec2::new((now * 0.0061).sin(), (now * 0.0088 + 1.0).sin()) * 5.0;
        let k = ((now - self.loose.1) / 70.0).clamp(0.0, 1.0);
        self.loose.0.lerp(home, k * k * (3.0 - 2.0 * k))
    }
    pub fn rushing(&self, now: f32) -> bool {
        self.rush.is_some_and(|(_, _, at)| (0.0..RUSH + 3.0).contains(&(now - at)))
    }
    /// The second light that goes round some of them.
    pub fn moon(&self, now: f32) -> Vec2 {
        self.place(now) + Vec2::from_angle(now * 0.03) * 4.2
    }
    pub fn open(&self) -> bool {
        matches!(self.state, State::Open | State::Reel)
    }
    /// Three heads stand apart.
    pub fn posts(&self, now: f32) -> [Vec2; 3] {
        let at = self.place(now);
        [-1.0, 0.0, 1.0].map(|k| at + Vec2::from_angle(self.door + k * 1.3) * if k == 0.0 { 1.0 } else { 6.5 })
    }
    pub fn there(&self) -> bool {
        self.state != State::Gone && self.most > 0.0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Foe {
    pub id: u16,
    pub kind: Light,
    pub at: Vec2,
    pub born: f32,
    pub life: f32,
    pub next: f32,
    pub beat: u16,
    pub target: u8,
}

/// All there is to know.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hall {
    pub plan: Plan,
    /// How many halls this run has seen, and whose this is.
    pub no: u8,
    pub keeper: u8,
    pub stage: Stage,
    pub since: f32,
    pub boss: Boss,
    pub foes: Vec<Foe>,
    /// Lesser lights still to come.
    pub left: u8,
    pub webs: Vec<(Vec2, f32)>,
    /// Who has fallen, where, and how nearly they are up again (0..1).
    pub down: Vec<(u8, Vec2, f32)>,
    pub chosen: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mark {
    Keeper,
    Copy(u8),
    Light(u16),
}

/// What a player did.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Did {
    Hit { what: Mark, harm: f32, parried: bool },
    /// These shards are no more; the mirror took them.
    Took { ids: Vec<u64>, at: Vec3, back: bool },
    Fell(Vec2),
    /// Up again by themselves.
    Rose,
    Chose,
    Flare(Vec3),
}

/// What came of it, for everyone.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum News {
    Beat(Beat),
    Thaw { beat: u32, to: Vec2 },
    /// All that flies changes color, or goes back where it came from.
    Swap,
    Rewind(f32),
    /// Nothing hostile flies any more.
    Clear,
    Stage(Stage),
    /// A move begins.
    Call(u8, u8),
    Rush(Vec2, Vec2, f32),
    Phase(u8),
    Reel,
    Struck { what: Mark, at: Vec2, by: u8, harm: f32 },
    Out { what: Mark, at: Vec2 },
    Took { by: u8, ids: Vec<u64>, at: Vec3, back: bool },
    Flare(u8, Vec3),
    Fell(u8),
    Up(u8, u8),
    /// It turned a shot back.
    Turned(Vec2),
}

/// The phases begin at these shares of its life.
pub const LINES: [f32; 4] = [1.0, 0.74, 0.46, 0.17];
const LIFT: f32 = 2.0;
pub const NEAR: f32 = 2.4;

/// The hall's own clock: some keepers have time go by differently.
pub fn clock(keeper: u8, steps: f32) -> f32 {
    match keeper {
        // On the tick, and still between.
        6 => (steps / 40.0).floor() * 40.0 + ((steps.rem_euclid(40.0)) / 20.0).min(1.0) * 40.0,
        // Fast on the beat and slow between.
        17 => steps + 52.0 / TAU * 0.75 * (steps * TAU / 52.0).sin(),
        _ => steps,
    }
}

/// How far the wind has carried what flies, since the beginning.
pub fn wind(keeper: u8, now: f32) -> Vec2 {
    if keeper != 7 {
        return Vec2::ZERO;
    }
    const W: f32 = TAU / 900.0;
    Vec2::new((now * W).sin(), -(now * W).cos()) * 0.03 / W
}

/// What the hall does to those who stand in it, in metres a second.
pub fn drag(hall: &Hall, at: Vec2, now: f32) -> Vec2 {
    if hall.stage == Stage::Quiet {
        return Vec2::ZERO;
    }
    match hall.keeper {
        5 => Vec2::from_angle((now / 480.0).floor() * 2.1 + 0.4) * 2.3 * ((now.rem_euclid(480.0)) / 60.0).min(1.0),
        14 if hall.stage == Stage::Keeper && hall.boss.there() => {
            let to = hall.boss.place(now) - at;
            to.normalize_or_zero() * 2.2 * if pulls(now) { 1.0 } else { -1.0 }
        }
        _ => Vec2::ZERO,
    }
}

pub fn pulls(now: f32) -> bool {
    now.rem_euclid(600.0) < 300.0
}

pub fn halls(plan: Plan) -> u8 {
    match plan.mode {
        Mode::Lamps => 6,
        Mode::EveryOne => 18,
        Mode::Endless => u8::MAX,
        Mode::Practice => 1,
    }
}

pub fn keeper_of(plan: Plan, no: u8) -> u8 {
    match plan.mode {
        Mode::Lamps => (plan.act * 6 + no) % 18,
        Mode::Practice => plan.keeper % 18,
        _ => no % 18,
    }
}

/// A player, as the host sees them.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub id: u8,
    pub at: Vec2,
    pub up: bool,
}

pub struct Host {
    pub hall: Hall,
    rng: Rng,
    beats: u32,
    /// Steps of the move already sung.
    sung: u16,
    rushes: u8,
    trail: Vec<Vec2>,
    trail_at: f32,
    thaws: Vec<(f32, u32, u8)>,
    next_foe: f32,
    foe_ids: u16,
    turn: usize,
    moves: usize,
    last: f32,
}

impl Host {
    pub fn new(plan: Plan, seed: u64) -> Self {
        let keeper = keeper_of(plan, 0);
        let hall = Hall { plan, no: 0, keeper, stage: Stage::Lights, since: 0.0, boss: Boss::default(), foes: Vec::new(), left: 0, webs: Vec::new(), down: Vec::new(), chosen: Vec::new() };
        Self { hall, rng: Rng::new(seed), beats: 0, sung: 0, rushes: 0, trail: Vec::new(), trail_at: 0.0, thaws: Vec::new(), next_foe: 0.0, foe_ids: 0, turn: 0, moves: 0, last: -1.0 }
    }

    fn play(&self) -> &'static Play {
        &plays()[self.hall.keeper as usize % plays().len()]
    }
    fn pace(&self) -> f32 {
        let round = if self.hall.plan.mode == Mode::Endless { self.hall.no as f32 * 0.02 } else { 0.0 };
        [0.78, 0.94, 1.1][self.hall.plan.hard as usize % 3] + round
    }

    fn stage(&mut self, stage: Stage, now: f32, players: usize, out: &mut Vec<News>) {
        let h = &mut self.hall;
        (h.stage, h.since) = (stage, now);
        h.webs.clear();
        self.thaws.clear();
        match stage {
            Stage::Lights => {
                h.left = ((3 + h.no.min(8)) as f32 * (0.7 + 0.3 * players as f32)) as u8;
                h.boss = Boss::default();
                self.next_foe = now + 40.0;
            }
            Stage::Keeper => {
                h.foes.clear();
                let hard = [0.8, 1.0, 1.15][h.plan.hard as usize % 3];
                let life = plays()[h.keeper as usize % 18].life * hard * 1.5 * (0.5 + 0.5 * players as f32) * (1.0 + (h.no / 18) as f32 * 0.4);
                h.boss = Boss { life, most: life, since: now, loose: (Vec2::ZERO, now), ..default() };
                self.moves = 0;
            }
            Stage::Quiet => {
                h.chosen.clear();
                h.down.clear();
                h.foes.clear();
            }
            Stage::Won | Stage::Lost => {}
        }
        out.push(News::Clear);
        out.push(News::Stage(stage));
    }

    /// One frame. `steps`: since the round began.
    pub fn step(&mut self, steps: f32, bodies: &[Body], dids: Vec<(u8, Did)>) -> Vec<News> {
        let mut out = Vec::new();
        let dt = (steps - self.last).clamp(0.0, 30.0);
        self.last = steps;
        let now = clock(self.hall.keeper, steps);
        if self.hall.since == 0.0 && self.hall.stage == Stage::Lights && self.hall.left == 0 && self.hall.foes.is_empty() && self.foe_ids == 0 {
            let first = if matches!(self.hall.plan.mode, Mode::Lamps | Mode::Endless) { Stage::Lights } else { Stage::Keeper };
            self.foe_ids = 1;
            self.stage(first, now.max(0.01), bodies.len(), &mut out);
        }
        for (by, did) in dids {
            self.did(by, did, now, bodies, &mut out);
        }
        self.lift(dt, bodies, &mut out);
        let up: Vec<Body> = bodies.iter().copied().filter(|b| b.up && !self.hall.down.iter().any(|d| d.0 == b.id)).collect();
        if matches!(self.hall.stage, Stage::Lights | Stage::Keeper) && up.is_empty() && !bodies.is_empty() {
            self.stage(Stage::Lost, now, bodies.len(), &mut out);
        }
        self.hall.webs.retain(|w| w.1 > now);
        for i in (0..self.thaws.len()).rev() {
            if now >= self.thaws[i].0 {
                let (_, beat, who) = self.thaws.remove(i);
                let to = up.iter().find(|b| b.id == who).or(up.first()).map_or(Vec2::ZERO, |b| b.at);
                out.push(News::Thaw { beat, to });
            }
        }
        match self.hall.stage {
            Stage::Lights => {
                self.lights(now, dt, &up, &mut out);
                if self.hall.left == 0 && self.hall.foes.is_empty() {
                    self.stage(Stage::Keeper, now, bodies.len(), &mut out);
                }
            }
            Stage::Keeper => {
                self.lights(now, dt, &up, &mut out);
                self.keep(now, &up, bodies.len(), &mut out);
            }
            Stage::Quiet => {
                let all = bodies.iter().all(|b| self.hall.chosen.contains(&b.id));
                if (all && now - self.hall.since > 40.0) || now - self.hall.since > 30.0 * HZ {
                    let h = &mut self.hall;
                    h.no += 1;
                    h.keeper = keeper_of(h.plan, h.no);
                    // (The next hall's clock may run differently.)
                    let now = clock(h.keeper, steps);
                    let next = if h.plan.mode == Mode::EveryOne { Stage::Keeper } else { Stage::Lights };
                    self.stage(next, now, bodies.len(), &mut out);
                }
            }
            Stage::Won | Stage::Lost => {}
        }
        out
    }

    fn did(&mut self, by: u8, did: Did, now: f32, bodies: &[Body], out: &mut Vec<News>) {
        match did {
            Did::Took { ids, at, back } => out.push(News::Took { by, ids, at, back }),
            Did::Flare(at) => out.push(News::Flare(by, at)),
            Did::Chose => {
                if !self.hall.chosen.contains(&by) {
                    self.hall.chosen.push(by);
                }
            }
            Did::Fell(at) => {
                if !self.hall.down.iter().any(|d| d.0 == by) {
                    self.hall.down.push((by, at, 0.0));
                    out.push(News::Fell(by));
                }
            }
            Did::Rose => {
                self.hall.down.retain(|d| d.0 != by);
                out.push(News::Up(by, by));
            }
            Did::Hit { what, harm, parried } => {
                // (Nobody hits harder than this, whatever they say.)
                let harm = harm.clamp(0.0, 14.0);
                self.hit(by, what, harm, parried, now, bodies, out);
            }
        }
    }

    fn hit(&mut self, by: u8, what: Mark, harm: f32, parried: bool, now: f32, bodies: &[Body], out: &mut Vec<News>) {
        let players = bodies.len() as f32;
        match what {
            Mark::Light(id) => {
                let Some(i) = self.hall.foes.iter().position(|f| f.id == id) else { return };
                let f = &mut self.hall.foes[i];
                f.life -= harm;
                f.next += 25.0;
                let at = f.at;
                out.push(News::Struck { what, at, by, harm });
                if f.life <= 0.0 {
                    self.hall.foes.remove(i);
                    out.push(News::Out { what, at });
                    if self.hall.stage == Stage::Keeper {
                        self.hall.boss.life -= 7.0;
                        out.push(News::Struck { what: Mark::Keeper, at: self.hall.boss.place(now), by, harm: 7.0 });
                    }
                }
            }
            Mark::Copy(n) => {
                if (n as usize) < self.hall.boss.copies.len() {
                    let at = self.hall.boss.copies.remove(n as usize);
                    out.push(News::Out { what, at });
                }
            }
            Mark::Keeper => {
                let boss = &mut self.hall.boss;
                let at = boss.place(now);
                if self.hall.stage != Stage::Keeper || matches!(boss.state, State::Arrive | State::Break | State::Gone) {
                    return;
                }
                // (The last of them parries too.)
                let turns = self.hall.keeper == 16 && !boss.open();
                if !turns {
                    // Never past the next line in one blow, so that no phase is skipped.
                    let line = LINES.get(boss.phase as usize + 1).map_or(-1.0, |l| boss.most * l - 0.1);
                    let harm = if boss.open() { harm * 2.0 } else { harm };
                    boss.life = (boss.life - harm).max(line);
                    out.push(News::Struck { what, at, by, harm });
                }
                if parried && !boss.open() {
                    boss.poise += 1.0;
                    if boss.poise >= 6.0 * (0.5 + 0.5 * players) {
                        (boss.poise, boss.state, boss.since, boss.loose, boss.rush) = (0.0, State::Reel, now, (at, now + 60.0), None);
                        out.extend([News::Reel, News::Clear]);
                        return;
                    }
                }
                if turns && let Some(b) = bodies.iter().find(|b| b.id == by) {
                    out.push(News::Turned(at));
                    let to = b.at;
                    self.beat(Who::Light(Light::Lamp), 0, vec![at], to, to, 0.0, now, out);
                }
            }
        }
    }

    /// Whoever stands by a fallen friend gets them up.
    fn lift(&mut self, dt: f32, bodies: &[Body], out: &mut Vec<News>) {
        let down: Vec<u8> = self.hall.down.iter().map(|d| d.0).collect();
        let mut raised = None;
        for d in &mut self.hall.down {
            let by = bodies.iter().find(|b| b.up && !down.contains(&b.id) && b.at.distance(d.1) < NEAR);
            d.2 = (d.2 + if by.is_some() { dt / HZ / LIFT } else { -dt / HZ * 0.3 }).max(0.0);
            if d.2 >= 1.0 {
                raised = by.map(|b| (d.0, b.id));
            }
        }
        if let Some((id, by)) = raised {
            self.hall.down.retain(|d| d.0 != id);
            out.push(News::Up(id, by));
        }
        self.hall.down.retain(|d| bodies.iter().any(|b| b.id == d.0));
    }

    fn beat(&mut self, who: Who, beat: u16, from: Vec<Vec2>, to: Vec2, held: Vec2, door: f32, now: f32, out: &mut Vec<News>) {
        self.beats += 1;
        let thick = 1.0 + (self.hall.no / 18) as f32 * 0.18;
        out.push(News::Beat(Beat { n: self.beats, at: now, who, beat, from, to, held, door, pace: self.pace(), thick: thick.min(1.6) }));
    }

    fn spot(&mut self, up: &[Body], clear: f32) -> Vec2 {
        for _ in 0..30 {
            let at = Vec2::from_angle(self.rng.unit() * TAU) * self.rng.range(4.0, 14.0);
            if up.iter().all(|b| b.at.distance(at) > clear) && self.hall.foes.iter().all(|f| f.at.distance(at) > 3.0) {
                return at;
            }
        }
        Vec2::new(0.0, -10.0)
    }

    fn add_light(&mut self, kind: Light, at: Vec2, now: f32, up: &[Body]) {
        self.foe_ids += 1;
        let target = up.get(self.foe_ids as usize % up.len().max(1)).map_or(0, |b| b.id);
        self.hall.foes.push(Foe { id: self.foe_ids, kind, at, born: now, life: kind.life(), next: now + 75.0, beat: 0, target });
    }

    fn lights(&mut self, now: f32, dt: f32, up: &[Body], out: &mut Vec<News>) {
        if self.hall.left > 0 && now > self.next_foe && self.hall.foes.len() < 3 + up.len() {
            let known = (2 + self.hall.keeper as usize).min(Light::ALL.len());
            let kind = Light::ALL[self.rng.below(known)];
            let at = self.spot(up, 6.5);
            self.add_light(kind, at, now, up);
            self.hall.left -= 1;
            self.next_foe = now + 50.0;
        }
        let mut due = Vec::new();
        for f in &mut self.hall.foes {
            let Some(b) = up.iter().find(|b| b.id == f.target).or(up.first()) else { continue };
            let way = (b.at - f.at).normalize_or_zero();
            let pace = match f.kind {
                Light::Wisp => 0.45 * PX,
                Light::Prism => 0.2 * PX,
                _ => 0.0,
            };
            if f.at.distance(b.at) > 2.5 {
                f.at += way * pace * dt;
            }
            if now >= f.next {
                due.push((f.kind, f.beat, f.at, b.at, f.target));
                f.next = now + f.kind.every() * if f.kind == Light::Spinner && f.beat % 9 == 8 { 10.0 } else { 1.0 } / self.hall.plan.hard.max(1) as f32 * if self.hall.plan.hard > 1 { 1.7 } else { 1.0 };
                f.beat += 1;
            }
        }
        // Left alone for long, they burn down by themselves, so a room always ends.
        let mut spent = Vec::new();
        self.hall.foes.retain(|f| {
            let gone = now - f.born > 2700.0;
            if gone {
                spent.push(News::Out { what: Mark::Light(f.id), at: f.at });
            }
            !gone
        });
        out.extend(spent);
        for (kind, beat, at, to, target) in due {
            self.beat(Who::Light(kind), beat, vec![at], to, to, 0.0, now, out);
            if kind == Light::Seed {
                self.thaws.push((now + 82.0, self.beats, target));
            }
        }
    }

    // ---- The keeper -----------------------------------------------------------------------

    fn moving(&self) -> &'static Move {
        let b = &self.hall.boss;
        move_of(self.hall.keeper, b.phase, b.play).unwrap_or(&self.play().phases[0].moves[0])
    }

    fn become_(&mut self, state: State, now: f32) {
        (self.hall.boss.state, self.hall.boss.since) = (state, now);
    }

    fn keep(&mut self, now: f32, up: &[Body], players: usize, out: &mut Vec<News>) {
        let play = self.play();
        let gone = now - self.hall.boss.since;
        // Its life has come to a line.
        let b = &mut self.hall.boss;
        if b.life <= 0.0 && b.state != State::Gone {
            b.state = State::Gone;
            b.since = now;
            self.hall.foes.clear();
            out.extend([News::Clear, News::Out { what: Mark::Keeper, at: b.place(now) }]);
            return;
        }
        let line = LINES.get(b.phase as usize + 1).copied().unwrap_or(0.0);
        if b.life < b.most * line && !matches!(b.state, State::Gone | State::Break) {
            (b.phase, b.play, b.poise) = (b.phase + 1, 0, 0.0);
            b.loose = (b.place(now), now);
            b.rush = None;
            b.copies.clear();
            self.moves = 0;
            self.thaws.clear();
            self.become_(State::Break, now);
            out.extend([News::Clear, News::Phase(self.hall.boss.phase)]);
            return;
        }
        match self.hall.boss.state {
            State::Gone => {
                if gone > 110.0 {
                    let last = self.hall.no + 1 >= halls(self.hall.plan);
                    self.stage(if last { Stage::Won } else { Stage::Quiet }, now, players, out);
                }
            }
            State::Arrive if gone < 100.0 => {}
            State::Break if gone < 75.0 => {}
            State::Reel if gone < 130.0 => {}
            State::Open if gone < self.moving().open as f32 + 14.0 => {}
            State::Arrive | State::Break | State::Reel | State::Open => {
                let n = play.phases[self.hall.boss.phase as usize].moves.len();
                self.hall.boss.play = (self.moves % n) as u8;
                self.moves += 1;
                self.begin(now, up, out);
            }
            State::Windup => {
                let slow = [1.35, 1.12, 0.95][self.hall.plan.hard as usize % 3];
                if gone >= self.moving().windup as f32 * slow {
                    (self.sung, self.rushes) = (0, 0);
                    self.become_(State::Making, now);
                }
            }
            State::Making => self.make(now, gone, up, out),
        }
    }

    fn begin(&mut self, now: f32, up: &[Body], out: &mut Vec<News>) {
        self.turn += 1;
        let Some(at_them) = up.get(self.turn % up.len().max(1)).copied() else { return };
        let mv = self.moving();
        let at = self.hall.boss.place(now);
        {
            let b = &mut self.hall.boss;
            if b.rush.take().is_some() {
                b.loose = (at, now);
            }
            (b.target, b.held, b.door) = (at_them.id, at_them.at, (at_them.at - at).to_angle());
            b.spots.clear();
            b.copies.clear();
            b.order.clear();
        }
        self.trail.clear();
        self.trail_at = now;
        match mv.does {
            Does::Decoys(n) => {
                let from = self.rng.unit() * TAU;
                self.hall.boss.copies = (0..n).map(|i| Vec2::from_angle(from + (i + 1) as f32 * TAU / (n + 1) as f32) * 8.0).collect();
                // It is itself one of the circle.
                self.hall.boss.loose = (Vec2::from_angle(from) * 8.0, now + 400.0);
            }
            Does::Marks(n) => {
                self.hall.boss.spots = (0..n).map(|i| {
                    let near = up[i as usize % up.len()].at;
                    (near + Vec2::from_angle(self.rng.unit() * TAU) * self.rng.range(0.0, 4.5)).clamp_length_max(HALL - 1.0)
                }).collect();
            }
            Does::Order(n) => self.hall.boss.order = (0..n).map(|_| self.rng.below(3) as u8).collect(),
            Does::Summon(n) => {
                for i in 0..n {
                    if self.hall.foes.len() < 5 {
                        let angle = self.hall.boss.door + if i % 2 == 0 { 1.2 } else { -1.2 };
                        self.add_light(Light::Lamp, (at + Vec2::from_angle(angle) * 6.0).clamp_length_max(HALL - 2.0), now, up);
                    }
                }
            }
            Does::Webs(n) => {
                for i in 0..n {
                    let near = up[i as usize % up.len()].at;
                    let web = (near + Vec2::from_angle(self.rng.unit() * TAU) * self.rng.range(2.0, 5.0)).clamp_length_max(HALL - 1.0);
                    self.hall.webs.push((web, now + 900.0));
                }
            }
            _ => {}
        }
        self.become_(State::Windup, now);
        out.push(News::Call(self.hall.boss.phase, self.hall.boss.play));
    }

    fn make(&mut self, now: f32, gone: f32, up: &[Body], out: &mut Vec<News>) {
        let mv = self.moving();
        let target = up.iter().find(|b| b.id == self.hall.boss.target).or(up.first()).map_or(self.hall.boss.held, |b| b.at);
        // Every so often, where they stood.
        if now - self.trail_at > 12.0 {
            self.trail_at = now;
            self.trail.push(target);
            if self.trail.len() > 26 {
                self.trail.remove(0);
            }
        }
        let to = gone as u16 + 1;
        if let Does::Rush(times) = mv.does {
            let each = mv.steps as f32 / times.max(1) as f32;
            let n = self.rushes;
            if n < times && gone > n as f32 * each + RUSH_AIM {
                self.rushes += 1;
                let from = self.hall.boss.place(now);
                let end = (target + (target - from).normalize_or_zero() * 2.5).clamp_length_max(HALL - 2.0);
                self.hall.boss.rush = Some((from, end, now));
                self.hall.boss.door = (target - from).to_angle();
                out.push(News::Rush(from, end, now));
            }
            // Where it lands it bursts.
            let landed = (n as f32 - 1.0) * each + RUSH_AIM + RUSH;
            if n > 0 && gone >= landed && self.sung < n as u16 {
                self.sung = n as u16;
                for v in 0..mv.voices.len() {
                    let at = self.hall.boss.place(now);
                    self.sing(v, n as u16 - 1, vec![at], target, now, out);
                }
            }
        } else {
            for (v, voice) in mv.voices.iter().enumerate() {
                for beat in voice.beats(self.sung, to) {
                    let b = &self.hall.boss;
                    let at = b.place(now);
                    let from = match voice.from {
                        From::Moon => vec![b.moon(now)],
                        From::All => b.copies.iter().copied().chain([at]).collect(),
                        From::Posts => b.order.get(beat as usize).map(|h| b.posts(now)[*h as usize % 3]).into_iter().collect(),
                        From::Trail if self.trail.is_empty() => vec![],
                        From::Trail => vec![self.trail[beat as usize % self.trail.len()]],
                        From::Drops => b.spots.get(beat as usize).copied().into_iter().collect(),
                        _ => vec![at],
                    };
                    if !from.is_empty() {
                        self.sing(v, beat, from, target, now, out);
                    }
                }
            }
            match mv.does {
                Does::Swap(at) if (self.sung..to).contains(&at) => out.push(News::Swap),
                Does::Rewind(at) if (self.sung..to).contains(&at) => out.push(News::Rewind(now)),
                _ => {}
            }
            self.sung = to;
        }
        if gone >= mv.steps as f32 {
            let at = self.hall.boss.place(now);
            // It stays where it is while it stands open.
            self.hall.boss.loose = (at, now + mv.open as f32 + 14.0);
            self.hall.boss.rush = None;
            self.become_(State::Open, now);
        }
    }

    fn sing(&mut self, v: usize, beat: u16, from: Vec<Vec2>, target: Vec2, now: f32, out: &mut Vec<News>) {
        let b = &self.hall.boss;
        let (who, held, door, target_id) = (Who::Keeper(self.hall.keeper, b.phase, b.play, v as u8), b.held, b.door, b.target);
        self.beat(who, beat, from, target, held, door, now, out);
        if let Some(crate::plays::Way::Thaw(at, wait)) = self.moving().voices.get(v).map(|v| v.way) {
            self.thaws.push((now + at + wait, self.beats, target_id));
        }
    }
}

/// Everyone's copy keeps up between two snapshots.
pub fn heard(hall: &mut Hall, news: &News, now: f32) {
    match news {
        News::Rush(from, to, at) => hall.boss.rush = Some((*from, *to, *at)),
        News::Stage(s) => (hall.stage, hall.since) = (*s, now),
        News::Fell(id) if !hall.down.iter().any(|d| d.0 == *id) => hall.down.push((*id, Vec2::ZERO, 0.0)),
        News::Up(id, _) => hall.down.retain(|d| d.0 != *id),
        _ => {}
    }
}

pub fn half_turn(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
