//! One pilot's own ship: how it flies, fires, rolls, grazes, and what is fitted to it.
//!
//! Every machine judges its own ship. Bolts are the host's when they start and each machine's own
//! after that: a pulse or a TIDE ENGINE changes them for this pilot.

use crate::{
    battle::{Battle, Did, HIGH, News, SHEER, SHEET, Stage, WIDE},
    book::{Fit, Hull, Move, SHIPS, Ship},
};
use bevy::prelude::*;
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};

/// Only the bright dot in the middle can be hit.
pub const DOT: f32 = 0.42;
pub const GUARD: f32 = 1.7;
pub const GRAZES: u32 = 30;
pub const ROLL: f32 = 0.5;
const REST: f32 = 0.85;
const SHOT: f32 = 170.0;
const TICK: f32 = 1.0 / 120.0;
pub const GATE_SPEED: f32 = 30.0;
pub const GATE: f32 = 3.6;
/// Seconds a pod can be picked up.
pub const POD: f32 = 25.0;

/// What a pilot wants, from hands or from a bot.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub step: Vec2,
    pub look: Vec2,
    pub fire: bool,
    pub roll: bool,
    pub pulse: bool,
    pub wide: bool,
    /// Aims by itself at this.
    pub at: Option<Vec3>,
    /// The ship goes where the sight is.
    pub chase: bool,
    /// The sight stays where it was put (a mouse), and does not swing back ahead (a stick).
    pub keeps: bool,
    /// How much the shots help, 0 to 2.
    pub help: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    Shot,
    Tick(Vec3),
    /// A shot that took nothing.
    Ping(Vec3),
    Graze(Vec3),
    Hurt,
    Down,
    Up,
    Roll,
    Pulse(Vec2),
    /// The pulse is full.
    Full,
    Fitted(Fit),
    Missed,
    Ram(Vec3),
    Wide(bool),
    Turned(Vec3),
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub at: Vec3,
    pub vel: Vec3,
    pub hurt: f32,
    pub left: f32,
    /// Seeks something.
    pub seeks: bool,
    pub through: bool,
    /// Shields do not stop it.
    pub sheer: bool,
    struck: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Bolt {
    pub at: Vec3,
    pub vel: Vec3,
    /// Whose it is: a hull, or 100 and more for a boss.
    pub whose: u8,
    pub grazed: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub at: Vec3,
    pub what: Fit,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Pose {
    pub at: Vec2,
    pub vel: Vec2,
    /// The way it aims.
    pub aim: Vec2,
    pub roll: f32,
    pub ship: u8,
    /// Firing, wide, down, guarded.
    pub does: u8,
    pub hull: u8,
    pub mult: u8,
    pub pulses: u8,
    pub wings: u8,
    pub score: u32,
    pub kills: u16,
}

impl Pose {
    pub fn firing(&self) -> bool {
        self.does & 1 != 0
    }
    pub fn wide(&self) -> bool {
        self.does & 2 != 0
    }
    pub fn down(&self) -> bool {
        self.does & 4 != 0
    }
    pub fn guarded(&self) -> bool {
        self.does & 8 != 0
    }
}

impl oz_arcade::room::Blend for Pose {
    fn blend(&self, to: &Self, k: f32) -> Self {
        Self { at: self.at.lerp(to.at, k), vel: self.vel.lerp(to.vel, k), aim: self.aim.lerp(to.aim, k), roll: if to.roll < self.roll { to.roll } else { self.roll + (to.roll - self.roll) * k }, ..*to }
    }
}

pub struct Pilot {
    pub ship: u8,
    pub at: Vec2,
    pub vel: Vec2,
    /// Where it aims: right and up for each metre ahead.
    pub aim: Vec2,
    still: f32,
    pub hull: u8,
    pub guard: f32,
    /// How far through a roll, from 0 to 1, and to which side.
    pub roll: f32,
    pub side: f32,
    rest: f32,
    pub wide: bool,
    reload: f32,
    volley: u32,
    pub firing: bool,
    pub pulses: u8,
    pub grazes: u32,
    pub mult: f32,
    pub score: u32,
    pub kills: u16,
    pub fits: [u8; 14],
    pub shots: Vec<Shot>,
    pub bolts: Vec<Bolt>,
    pub gates: Vec<Gate>,
    /// A pulse that goes off again.
    again: f32,
    /// In the pod since.
    pub down: Option<f32>,
    pub out: bool,
    fetched: f32,
    hits: Vec<(u16, f32, u8)>,
    parts: Vec<(u8, f32)>,
    left: f32,
    rng: Rng,
}

impl Pilot {
    pub fn new(ship: u8, seat: u8, seed: u64) -> Self {
        let s = &SHIPS[ship as usize % SHIPS.len()];
        let mut fits = [0; 14];
        if let Some(f) = s.fit {
            fits[f as usize] = 1;
        }
        Self {
            ship: ship % SHIPS.len() as u8, at: Vec2::new([0.0, -7.0, 7.0, -14.0][seat as usize % 4], -2.0), vel: Vec2::ZERO, aim: Vec2::ZERO, still: 0.0, hull: s.hull, guard: 2.0, roll: 1.0, side: 1.0, rest: 0.0, wide: false, reload: 0.0, volley: 0, firing: false,
            pulses: 1, grazes: 0, mult: 1.0, score: 0, kills: 0, fits, shots: Vec::new(), bolts: Vec::new(), gates: Vec::new(), again: 0.0, down: None, out: false, fetched: 0.0, hits: Vec::new(), parts: Vec::new(), left: 0.0, rng: Rng::new(seed ^ ((seat as u64 + 1) * 977)),
        }
    }
    pub fn book(&self) -> &'static Ship {
        &SHIPS[self.ship as usize]
    }
    pub fn fit(&self, f: Fit) -> u8 {
        self.fits.get(f as usize).copied().unwrap_or(0)
    }
    pub fn most(&self) -> u8 {
        2 + (self.fit(Fit::Cell) > 0) as u8
    }
    pub fn cost(&self) -> u32 {
        [GRAZES, 22, 15][self.fit(Fit::Cell) as usize % 3]
    }
    pub fn live(&self) -> bool {
        self.down.is_none() && !self.out
    }
    pub fn here(&self) -> Vec3 {
        self.at.extend(0.0)
    }
    /// The way its shots go, and the ship's nose.
    pub fn nose(&self) -> Vec3 {
        Vec3::new(self.aim.x, self.aim.y, -1.0).normalize()
    }
    /// Nothing can touch it just now.
    pub fn hidden(&self) -> bool {
        self.guard > 0.0 || self.roll * ROLL < self.book().hides && self.roll < 1.0
    }
    pub fn pose(&self) -> Pose {
        Pose { at: self.at, vel: self.vel, aim: self.aim, roll: self.roll * self.side, ship: self.ship, does: self.firing as u8 | (self.wide as u8) << 1 | (!self.live() as u8) << 2 | ((self.guard > 0.0) as u8) << 3, hull: self.hull, mult: self.mult as u8, pulses: self.pulses, wings: self.fit(Fit::Wing), score: self.score, kills: self.kills }
    }

    /// What the host tells everybody.
    pub fn hear(&mut self, n: &News, me: u8, t: f32, fx: &mut Vec<Fx>) {
        match n {
            News::Bolts(born, whose, list) => {
                let age = (t - born).clamp(0.0, 0.6);
                self.bolts.extend(list.iter().map(|(p, v)| Bolt { at: *p + *v * age, vel: *v, whose: *whose, grazed: false }));
            }
            News::Pulse(..) | News::BossBroke(..) => {
                self.bolts.clear();
                if let News::BossBroke(kind, _) = n {
                    self.earn(crate::book::BOSSES[*kind as usize % 10].worth);
                }
            }
            News::Broke(_, hull, at, by, _) if *by == me => {
                self.kills += 1;
                self.earn(hull.nature().worth);
                let n = self.fit(Fit::Burst);
                if n > 0 {
                    // Pieces of it look for the next.
                    for _ in 0..3 + n * 2 {
                        let way = Vec3::new(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0)).normalize_or(Vec3::Y);
                        self.shots.push(Shot { at: *at, vel: way * 60.0, hurt: 0.8 + n as f32 * 0.4, left: 0.5 + 0.2 * n as f32, seeks: true, through: false, sheer: false, struck: 0 });
                    }
                }
            }
            News::Gun(_, _, by) if *by == me => self.earn(150),
            News::Gates(born, seed) if self.live() => {
                let mut rng = Rng::new(*seed as u64 ^ ((me as u64 + 3) * 7_368_787));
                let mut pool: Vec<Fit> = Fit::ALL.into_iter().filter(|f| self.fit(*f) < 2).collect();
                if self.hull < self.book().hull || pool.len() < 3 {
                    pool.push(Fit::Patch);
                }
                for x in [-11.0, 0.0, 11.0] {
                    if pool.is_empty() {
                        break;
                    }
                    let what = pool.swap_remove(rng.below(pool.len()));
                    self.gates.push(Gate { at: Vec3::new(x, rng.range(-4.0, 5.0), -120.0 - (born - t) * GATE_SPEED), what });
                }
            }
            News::Patch if self.live() && self.hull * 2 <= self.book().hull => self.hull += 1,
            News::Sky(n) => {
                if *n > 0 && self.ship == 3 {
                    self.pulses = (self.pulses + 1).min(self.most());
                }
            }
            News::Up(id) if *id == me && !self.live() => self.rise(fx),
            _ => {}
        }
    }

    fn earn(&mut self, worth: u32) {
        self.score += (worth as f32 * self.mult.floor()) as u32;
    }

    fn rise(&mut self, fx: &mut Vec<Fx>) {
        (self.down, self.out, self.hull, self.guard, self.fetched) = (None, false, (self.book().hull / 2).max(1), 3.0, 0.0);
        fx.push(Fx::Up);
    }

    fn hurt(&mut self, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        if self.hidden() || !self.live() {
            return;
        }
        self.mult = 1.0;
        self.guard = GUARD;
        self.hull = self.hull.saturating_sub(1);
        fx.push(Fx::Hurt);
        if self.hull == 0 {
            self.down = Some(0.0);
            self.gates.clear();
            fx.push(Fx::Down);
            dids.push(Did::Down);
        }
    }

    /// `others`: where the other ships that fly are.
    pub fn step(&mut self, hands: &Hands, b: &Battle, others: &[Vec2], t: f32, dt: f32) -> (Vec<Fx>, Vec<Did>) {
        let (mut fx, mut dids) = (Vec::new(), Vec::new());
        self.left += dt.min(0.1);
        let look = hands.look / (self.left / TICK).max(1.0);
        let steps = (self.left / TICK) as u32;
        self.left -= steps as f32 * TICK;
        for i in 0..steps {
            let now = t - (steps - 1 - i) as f32 * TICK;
            let h = Hands { look, roll: hands.roll && i == 0, pulse: hands.pulse && i == 0, wide: hands.wide && i == 0, ..*hands };
            self.tick(&h, b, others, now, &mut fx, &mut dids);
        }
        dids.extend(self.hits.drain(..).map(|(id, hurt, hits)| Did::Hit(id, hurt, hits)));
        dids.extend(self.parts.drain(..).map(|(n, hurt)| Did::Part(n, hurt)));
        (fx, dids)
    }

    fn tick(&mut self, hands: &Hands, b: &Battle, others: &[Vec2], t: f32, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        let h = TICK;
        let ship = self.book();
        self.guard = (self.guard - h).max(0.0);
        self.rest = (self.rest - h).max(0.0);
        self.reload -= h;
        if let Some(d) = &mut self.down {
            // The pod drifts; a friend close by picks it up.
            *d += h;
            self.vel *= 1.0 - h * 2.0;
            self.at = (self.at + self.vel * h).clamp(Vec2::new(-WIDE, -HIGH), Vec2::new(WIDE, HIGH));
            self.firing = false;
            if *d > POD {
                self.out = true;
            } else if others.iter().any(|o| o.distance(self.at) < 4.5) {
                self.fetched += h;
                if self.fetched > 0.5 {
                    self.rise(fx);
                    dids.push(Did::Up);
                }
            }
            self.fly_shots(b, t, fx);
            self.fly_bolts(b, t, false, fx, dids);
            return;
        }
        // ---- Fly ----------------------------------------------------------------------------
        let mut step = hands.step;
        if hands.chase {
            let goal = (self.aim * 40.0).clamp(Vec2::new(-WIDE, -HIGH), Vec2::new(WIDE, HIGH));
            step += ((goal - self.at) / 5.0).clamp_length_max(1.0);
        }
        let step = step.clamp_length_max(1.0);
        if hands.roll && self.rest <= 0.0 {
            (self.roll, self.rest) = (0.0, ROLL + REST);
            self.side = if step.x.abs() > 0.2 { step.x.signum() } else if self.vel.x.abs() > 2.0 { self.vel.x.signum() } else { self.side };
            fx.push(Fx::Roll);
            let near = [0.0, 9.0, 16.0][self.fit(Fit::Mirror) as usize % 3];
            if near > 0.0 {
                let me = self.here();
                let mut turned = Vec::new();
                self.bolts.retain(|b| {
                    let back = b.at.distance(me) < near;
                    if back {
                        turned.push(b.at);
                    }
                    !back
                });
                for p in turned {
                    self.shots.push(Shot { at: p, vel: Vec3::new(0.0, 0.0, -110.0), hurt: 3.0, left: 1.4, seeks: true, through: false, sheer: false, struck: 0 });
                    fx.push(Fx::Turned(p));
                }
            }
        }
        let mut want = step * ship.speed;
        if self.roll < 1.0 {
            self.roll = (self.roll + h / ROLL).min(1.0);
            want += Vec2::X * self.side * 22.0 * (1.0 - self.roll);
        }
        self.vel += (want - self.vel) * (ship.quick * h).min(1.0);
        self.at += self.vel * h;
        let edge = Vec2::new(WIDE, HIGH);
        for i in 0..2 {
            if self.at[i].abs() > edge[i] {
                self.at[i] = self.at[i].clamp(-edge[i], edge[i]);
                self.vel[i] = 0.0;
            }
        }
        // ---- Aim ----------------------------------------------------------------------------
        if let Some(p) = hands.at {
            let to = p - self.here();
            let want = to.xy() / (-to.z).max(4.0);
            self.aim += (want - self.aim) * (h * 14.0).min(1.0);
        } else if hands.look != Vec2::ZERO {
            self.aim += hands.look;
            self.still = 0.0;
        } else if !hands.chase && !hands.keeps {
            // Left alone it looks ahead again, a little to where the ship goes.
            self.still += h;
            if self.still > 0.7 {
                let ahead = self.vel / ship.speed * Vec2::new(0.12, 0.09);
                self.aim += (ahead - self.aim) * (h * 1.6).min(1.0);
            }
        }
        self.aim = self.aim.clamp(Vec2::new(-0.72, -0.44), Vec2::new(0.72, 0.44));
        // ---- Fire ---------------------------------------------------------------------------
        if hands.wide {
            self.wide = !self.wide;
            fx.push(Fx::Wide(self.wide));
        }
        self.firing = hands.fire;
        if hands.fire && self.reload <= 0.0 {
            self.fire(b, t, hands.help);
            fx.push(Fx::Shot);
        }
        if hands.pulse && self.pulses > 0 {
            self.pulses -= 1;
            self.pulse(fx, dids);
            self.again = if self.fit(Fit::Split) > 0 { 1.1 } else { 0.0 };
        }
        if self.again > 0.0 {
            self.again -= h;
            if self.again <= 0.0 {
                self.pulse(fx, dids);
                if self.fit(Fit::Split) > 1 {
                    dids.push(Did::Pulse(self.at));
                }
            }
        }
        self.fly_shots(b, t, fx);
        self.fly_bolts(b, t, true, fx, dids);
        self.bump(b, t, fx, dids);
        // ---- Gates --------------------------------------------------------------------------
        let me = self.at;
        let mut took = None;
        let had = self.gates.len();
        for g in &mut self.gates {
            let was = g.at.z;
            g.at.z += GATE_SPEED * h;
            if was < 0.0 && g.at.z >= 0.0 && g.at.xy().distance(me) < GATE && took.is_none() {
                took = Some(g.what);
            }
        }
        if let Some(f) = took {
            self.gates.clear();
            self.put_on(f);
            fx.push(Fx::Fitted(f));
        }
        self.gates.retain(|g| g.at.z < 8.0);
        if had > 0 && self.gates.is_empty() && took.is_none() {
            fx.push(Fx::Missed);
        }
        // It cools by itself.
        self.mult = (self.mult - h * (0.06 + self.mult * 0.012)).max(1.0);
    }

    pub fn put_on(&mut self, f: Fit) {
        if f == Fit::Patch {
            self.hull = (self.hull + 1).min(self.book().hull);
        } else {
            self.fits[f as usize] = (self.fit(f) + 1).min(2);
        }
    }

    fn pulse(&mut self, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        self.bolts.clear();
        self.guard = self.guard.max(0.6);
        fx.push(Fx::Pulse(self.at));
        dids.push(Did::Pulse(self.at));
    }

    /// What can be shot at: where, how near counts, and which it is (parts of a boss from 60000).
    pub fn marks(b: &Battle, t: f32) -> Vec<(Vec3, f32, u16)> {
        let mut out: Vec<_> = b.foes.iter().filter(|f| t >= f.born && f.life > 0.0).map(|f| (f.at(t), f.hull.nature().size, f.id)).filter(|m| m.0.z < -3.0 && m.0.z > -125.0).collect();
        if let Some(boss) = b.boss.as_ref().filter(|b| b.here(t)) {
            let guns = boss.guns();
            for n in 0..=guns {
                if boss.parts[n] > 0.0 && (n < guns || boss.phase > 0) {
                    out.push((boss.part(n, t), boss.reach(n), 60_000 + n as u16));
                }
            }
        }
        out
    }

    fn fire(&mut self, b: &Battle, t: f32, help: f32) {
        self.volley += 1;
        let (fork, heavy) = (self.fit(Fit::Fork), self.fit(Fit::Heavy));
        self.reload = 0.13 * [1.0, 0.78, 0.64][self.fit(Fit::Quick) as usize % 3] * [1.0, 1.12, 1.2][heavy as usize % 3];
        let last = self.hull <= self.fit(Fit::Last);
        let hurt = [1.0, 1.45, 1.9][heavy as usize % 3] * if last { 2.0 } else { 1.0 };
        let me = self.here();
        // A little help: what is all but in the sight is in it.
        let mut nose = self.nose();
        let cone = if self.wide { 0.05 } else { 0.075 } * help;
        let near = Self::marks(b, t).into_iter().map(|m| { let to = (Self::ahead(b, m.2, t + m.0.distance(me) / SHOT).unwrap_or(m.0) - me).normalize_or(Vec3::NEG_Z); (to, to.dot(nose).clamp(-1.0, 1.0).acos()) }).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((to, off)) = near
            && off < cone
        {
            nose = to;
        }
        let right = nose.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(nose);
        let through = self.fit(Fit::Lance) > 0;
        let sheer = self.fit(Fit::Lance) > 1;
        let mut add = |from: Vec3, way: Vec3, hurt: f32, seeks: bool| self.shots.push(Shot { at: from, vel: way.normalize() * SHOT, hurt, left: 0.8, seeks, through, sheer, struck: 0 });
        if self.wide {
            let n = 2 + fork as i32;
            for i in -n..=n {
                let a = i as f32 * 0.052;
                add(me + nose * 1.5, nose + right * a + up * (i as f32 * 1.7).sin() * 0.012, hurt * 0.62, false);
            }
        } else {
            for i in 0..2 + fork as i32 * 2 {
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let k = (i / 2) as f32;
                add(me + right * side * (0.55 + k * 0.5) + nose * 1.5 - up * 0.1, nose, hurt * if k > 0.0 { 0.55 } else { 1.0 }, false);
            }
        }
        for i in 0..self.fits[Fit::Wing as usize] {
            if self.volley.is_multiple_of(2) {
                add(me + wing(i, t), nose, hurt * 0.9, true);
            }
        }
        let needles = self.fits[Fit::Needles as usize];
        if needles > 0 && self.volley.is_multiple_of([6, 6, 4][needles as usize % 3]) {
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                add(me, nose + (right * a.cos() + up * a.sin()) * 0.3, hurt * 0.6, true);
            }
        }
    }

    fn ahead(b: &Battle, id: u16, t: f32) -> Option<Vec3> {
        if id >= 60_000 { b.boss.as_ref().map(|b| b.part((id - 60_000) as usize, t)) } else { b.foes.iter().find(|f| f.id == id).map(|f| f.at(t)) }
    }

    fn fly_shots(&mut self, b: &Battle, t: f32, fx: &mut Vec<Fx>) {
        if self.shots.is_empty() {
            return;
        }
        let marks = Self::marks(b, t);
        let open = b.boss.as_ref().is_some_and(|b| b.open());
        let heart = 60_000 + b.boss.as_ref().map_or(0, |b| b.guns()) as u16;
        let (hits, parts) = (&mut self.hits, &mut self.parts);
        self.shots.retain_mut(|s| {
            s.left -= TICK;
            if s.seeks {
                let speed = s.vel.length();
                if let Some(m) = marks.iter().min_by(|a, b| a.0.distance_squared(s.at).total_cmp(&b.0.distance_squared(s.at))) {
                    let want = (m.0 - s.at).normalize_or(Vec3::NEG_Z);
                    s.vel = (s.vel / speed + want * TICK * 9.0).normalize_or(want) * (speed + 60.0 * TICK);
                }
            }
            let to = s.at + s.vel * TICK;
            let mut live = s.left > 0.0;
            for (p, near, id) in &marks {
                if *id == s.struck {
                    continue;
                }
                let along = to - s.at;
                let k = ((*p - s.at).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
                let q = s.at + along * k;
                if q.distance(*p) > near + 0.25 {
                    continue;
                }
                s.struck = *id;
                if *id >= 60_000 {
                    parts.push(((id - 60_000) as u8, s.hurt));
                    fx.push(if *id == heart && !open { Fx::Ping(q) } else { Fx::Tick(q) });
                } else {
                    match hits.iter_mut().find(|h| h.0 == *id) {
                        Some(h) => (h.1, h.2) = (h.1 + s.hurt, if s.sheer { SHEER } else { h.2.saturating_add(1) }),
                        None => hits.push((*id, s.hurt, if s.sheer { SHEER } else { 1 })),
                    }
                    let shield = b.foes.iter().any(|f| f.id == *id && f.shield > 0) && !s.sheer;
                    fx.push(if shield { Fx::Ping(q) } else { Fx::Tick(q) });
                }
                if !s.through {
                    live = false;
                    break;
                }
            }
            s.at = to;
            live
        });
    }

    fn fly_bolts(&mut self, b: &Battle, t: f32, live: bool, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        let me = self.here();
        let slow = [1.0, 0.62, 0.45][self.fit(Fit::Tide) as usize % 3];
        let (ring, hidden) = (self.book().graze, self.hidden());
        let (mut grazed, mut hurt) = (Vec::new(), false);
        self.bolts.retain_mut(|b| {
            let k = if slow < 1.0 && b.at.distance(me) < 15.0 { slow } else { 1.0 };
            let to = b.at + b.vel * TICK * k;
            if live && b.at.z > -6.0 {
                let along = to - b.at;
                let near = (me - b.at).dot(along) / along.length_squared().max(1e-6);
                let off = (b.at + along * near.clamp(0.0, 1.0)).distance(me);
                if off < DOT && !hidden && !hurt {
                    hurt = true;
                    return false;
                }
                if off < ring && !b.grazed {
                    b.grazed = true;
                    grazed.push(b.at);
                }
            }
            b.at = to;
            b.at.z < 14.0
        });
        for p in grazed {
            fx.push(Fx::Graze(p));
            self.mult = (self.mult + 0.22).min(8.0);
            self.score += 5 * self.mult as u32;
            self.grazes += 1;
            if self.grazes >= self.cost() {
                self.grazes = 0;
                if self.pulses < self.most() {
                    self.pulses += 1;
                    fx.push(Fx::Full);
                }
            }
            for _ in 0..self.fit(Fit::Darts) {
                let way = Vec3::new(self.rng.range(-0.8, 0.8), self.rng.range(-0.2, 0.9), -0.6).normalize();
                self.shots.push(Shot { at: me, vel: way * 70.0, hurt: 2.2, left: 1.5, seeks: true, through: false, sheer: false, struck: 0 });
            }
        }
        if !live {
            return;
        }
        // Light: sheets, and the searchlight.
        if let Some(a) = b.boss.as_ref().and_then(|b| b.act).filter(|a| a.burns(t)) {
            hurt |= a.sheets().iter().any(|(row, at)| (if *row { self.at.y } else { self.at.x } - at).abs() < SHEET + DOT * 0.5);
            hurt |= a.what == Move::Sweep && a.light(t).distance(self.at) < crate::battle::LIGHT + DOT * 0.5;
        }
        // Walls: through the hole or into it.
        for w in &b.walls {
            let z = w.z(t);
            if z >= 0.0 && z - crate::battle::WALL_SPEED * TICK < 0.0 && (w.hole - self.at).abs().max_element() > w.wide - 0.4 {
                hurt = true;
            }
        }
        if hurt {
            self.hurt(fx, dids);
        }
    }

    /// Ships that touch.
    fn bump(&mut self, b: &Battle, t: f32, fx: &mut Vec<Fx>, dids: &mut Vec<Did>) {
        let me = self.here();
        let ram = self.fit(Fit::Ram);
        for f in b.foes.iter().filter(|f| t >= f.born && f.life > 0.0) {
            let p = f.at(t);
            if p.z.abs() > 5.0 || p.distance(me) > f.hull.nature().size + 0.7 {
                continue;
            }
            if ram > 0 && (f.hull.small() || ram > 1) {
                dids.push(Did::Hit(f.id, if f.hull.small() { 99.0 } else { 0.4 }, SHEER));
                fx.push(Fx::Ram(p));
                if f.hull.small() || self.roll < 1.0 {
                    continue;
                }
            }
            if !self.hidden() {
                dids.push(Did::Hit(f.id, 6.0, SHEER));
                self.hurt(fx, dids);
            }
        }
        if let Some(boss) = &b.boss {
            let p = boss.at(t);
            if p.z > -10.0 && p.xy().distance(self.at) < boss.book().wide {
                self.hurt(fx, dids);
            }
        }
    }
}

/// Where the drones of a WINGMAN fly.
pub fn wing(n: u8, t: f32) -> Vec3 {
    let side = if n == 0 { 1.0 } else { -1.0 };
    Vec3::new(side * 3.1, 0.8 + (t * 1.7 + n as f32).sin() * 0.25, -0.8)
}

/// Plays by itself: for tests, for pictures, and behind the title.
#[derive(Clone, Debug)]
pub struct Bot {
    rng: Rng,
    way: Vec2,
    think: f32,
}

impl Bot {
    pub fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed), way: Vec2::ZERO, think: 0.0 }
    }

    pub fn hands(&mut self, me: &Pilot, b: &Battle, others: &[(Vec2, bool)], t: f32) -> Hands {
        let mut hands = Hands { fire: true, help: 1.0, step: self.way, ..default() };
        if !me.live() {
            return hands;
        }
        // The nearest it can hit; the heart only when it is open.
        let marks = Pilot::marks(b, t);
        let aim = marks.iter().min_by(|x, y| {
            let worth = |m: &(Vec3, f32, u16)| m.0.distance(me.here()) * if b.foes.iter().any(|f| f.id == m.2 && f.gold) { 0.5 } else { 1.0 } + (m.0.xy() - me.at).length() * 0.8;
            worth(x).total_cmp(&worth(y))
        });
        hands.at = aim.map(|m| Pilot::ahead(b, m.2, t + m.0.distance(me.here()) / SHOT).unwrap_or(m.0));
        // Narrow for what is big, wide for swarms.
        let swarm = b.boss.is_none() && marks.iter().filter(|m| m.0.z > -80.0).count() > 4;
        hands.wide = swarm != me.wide && ((t * 60.0) as u32).is_multiple_of(60);
        self.think -= 1.0 / 60.0;
        if self.think > 0.0 {
            return hands;
        }
        self.think = 0.05;
        // What each way to go would lead to.
        let speed = me.book().speed;
        let mut best = (f32::MAX, Vec2::ZERO);
        for i in 0..17 {
            let way = if i == 0 { Vec2::ZERO } else { Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.0) * if i > 8 { 0.45 } else { 1.0 } };
            let at = |s: f32| (me.at + (me.vel * 0.5 * (-s * 6.0).exp() + way * speed) * s.min(0.55)).clamp(Vec2::new(-WIDE, -HIGH), Vec2::new(WIDE, HIGH));
            let mut bad = 0.0;
            for b in me.bolts.iter().filter(|b| b.at.z < 0.5) {
                let s = -b.at.z / b.vel.z.max(1.0);
                if s < 1.3 {
                    let off = (b.at.xy() + b.vel.xy() * s).distance(at(s));
                    bad += (1.9 - off).max(0.0).powi(2) * 9.0 * (1.5 - s);
                }
            }
            for f in &b.foes {
                for s in [0.2f32, 0.5, 0.9] {
                    let p = f.at(t + s);
                    if p.z.abs() < 8.0 {
                        bad += (f.hull.nature().size + 2.2 - p.xy().distance(at(s))).max(0.0) * 12.0;
                    }
                }
            }
            if let Some(boss) = &b.boss
                && let Some(a) = boss.act
            {
                let end = at(0.5);
                if t > a.from && t < a.ends {
                    for (row, k) in a.sheets() {
                        bad += (SHEET + 1.3 - (if row { end.y } else { end.x } - k).abs()).max(0.0) * 30.0;
                    }
                    if a.what == Move::Sweep {
                        for s in [0.05f32, 0.2, 0.4, 0.7] {
                            if t + s > a.strikes {
                                bad += (4.6 - a.light(t + s).distance(at(s))).max(0.0) * 16.0;
                            }
                        }
                    }
                    if a.what == Move::Ram && t < a.strikes + 1.0 {
                        bad += (boss.book().wide + 2.5 - a.mark.distance(end)).max(0.0) * 9.0;
                    }
                }
            }
            for w in &b.walls {
                if w.z(t) > -75.0 && w.z(t) < 2.0 {
                    bad += (w.hole.distance(at(0.5)) - w.wide * 0.35).max(0.0) * 14.0;
                }
            }
            if let Some(g) = me.gates.iter().filter(|g| g.at.z > -70.0).min_by(|a, b| a.at.xy().distance(me.at).total_cmp(&b.at.xy().distance(me.at))) {
                bad += g.at.xy().distance(at(0.4)) * 0.5;
            }
            if let Some(o) = others.iter().find(|o| o.1) {
                bad += o.0.distance(at(0.4)) * 0.6;
            }
            bad += at(0.5).length() * 0.05 + way.length() * 0.06 + self.rng.unit() * 0.05;
            if bad < best.0 {
                best = (bad, way);
            }
        }
        self.way = best.1;
        hands.step = best.1;
        // In trouble anyway.
        if best.0 > 9.0 && !me.hidden() {
            hands.roll = true;
            hands.pulse = best.0 > 16.0 && me.rest > 0.0;
        }
        hands
    }
}

/// A fight without any machine around it: for tests, and for the title.
pub struct Solo {
    pub battle: Battle,
    pub pilots: Vec<Pilot>,
    bots: Vec<Bot>,
    dids: Vec<(u8, Did)>,
    pub t: f32,
    pub news: Vec<News>,
    pub fx: Vec<Fx>,
}

impl Solo {
    pub fn new(plan: crate::battle::Plan, ships: &[u8], seed: u64) -> Self {
        Self { battle: Battle::new(plan, seed), pilots: ships.iter().enumerate().map(|(i, s)| Pilot::new(*s, i as u8, seed)).collect(), bots: (0..ships.len()).map(|i| Bot::new(seed + i as u64)).collect(), dids: Vec::new(), t: 0.0, news: Vec::new(), fx: Vec::new() }
    }
    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        let t = self.t;
        let here: Vec<u8> = (0..self.pilots.len() as u8).collect();
        let seen: Vec<_> = self.pilots.iter().enumerate().filter(|(_, p)| p.live()).map(|(i, p)| crate::battle::Seen { id: i as u8, at: p.at, vel: p.vel }).collect();
        self.news = self.battle.step(t, &seen, &here, std::mem::take(&mut self.dids));
        self.fx.clear();
        let places: Vec<_> = self.pilots.iter().map(|p| (p.at, p.live(), p.down.is_some())).collect();
        for i in 0..self.pilots.len() {
            let p = &mut self.pilots[i];
            for n in &self.news {
                p.hear(n, i as u8, t, &mut self.fx);
            }
            let others: Vec<_> = places.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, p)| (p.0, p.2)).collect();
            let live: Vec<_> = places.iter().enumerate().filter(|(k, p)| *k != i && p.1).map(|(_, p)| p.0).collect();
            let hands = self.bots[i].hands(p, &self.battle, &others, t);
            let (fx, dids) = p.step(&hands, &self.battle, &live, t, dt);
            self.fx.extend(fx);
            self.dids.extend(dids.into_iter().map(|d| (i as u8, d)));
        }
    }
    pub fn over(&self) -> bool {
        matches!(self.battle.stage, Stage::Won | Stage::Lost)
    }
}

/// Everything it is worth to be afraid of, for whoever needs a list.
pub fn whose(n: u8) -> &'static str {
    if n >= 100 { crate::book::BOSSES[(n as usize - 100) % 10].name } else { Hull::ALL[n as usize % 12].nature().name }
}
