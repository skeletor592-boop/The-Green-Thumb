//! What the host keeps: who comes and when, what they fire, and the boss at the end of each sky.
//!
//! Everything lives in a box of air that flies along: ships at `z = 0`, what comes at them from
//! far down `-Z`. Where a foe is follows from when it came ([`Foe::at`]), so all machines agree
//! without being told; its life and its volleys are the host's.

use crate::book::{BOSSES, Hull, Move, ORBIT, ORRERY, SKIES};
use bevy::prelude::*;
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// Half the box.
pub const WIDE: f32 = 22.0;
pub const HIGH: f32 = 12.0;
/// How far off a boss holds.
pub const HOLD: f32 = 58.0;
/// Half as thick as a sheet of light, and as far from the lane's middle as the two of a fork.
pub const SHEET: f32 = 1.5;
pub const LANE: f32 = 5.2;
/// The searchlight's reach around its middle.
pub const LIGHT: f32 = 2.9;
pub const WALL_SPEED: f32 = 34.0;
const WALL_FROM: f32 = 150.0;
pub const WAVES: u8 = 3;
pub const SHEER: u8 = 255;
/// Bolts at once, at most, that a host lets fly.
const BOLTS: f32 = 90.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Way,
    Bosses,
    Endless,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub mode: Mode,
    /// The sky it starts in.
    pub sky: u8,
    /// Cadet, pilot, ace.
    pub hard: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Foe {
    pub id: u16,
    pub hull: Hull,
    pub born: f32,
    pub spot: Vec2,
    pub seed: u32,
    pub life: f32,
    pub full: f32,
    pub shield: u8,
    /// Wears the gold ring.
    pub gold: bool,
    /// When it fires next.
    pub fires: f32,
}

impl Foe {
    /// Where it is, and how it banks.
    pub fn place(&self, t: f32) -> (Vec3, f32) {
        let a = (t - self.born).max(0.0);
        let r = (self.seed % 1000) as f32 / 1000.0;
        let sign = if self.seed & 1 == 0 { 1.0 } else { -1.0 };
        // Comes in fast, stays a while, goes past.
        let ease = |from: f32, hold: f32, stay: f32| {
            let k = (a / 2.0).min(1.0);
            let into = from + (hold - from) * (1.0 - (1.0 - k).powi(3));
            let gone = (a - 2.0 - stay).max(0.0);
            into + 9.0 * gone + 16.0 * gone * gone
        };
        let s = self.spot;
        let sway = |wide: f32, high: f32, pace: f32| Vec2::new((a * pace + r * TAU).sin() * wide, (a * pace * 0.83 + r * 9.0).cos() * high);
        let past = |p: Vec2, z: f32| p + p.normalize_or(Vec2::Y) * ((z + 26.0).max(0.0) * 0.35);
        let (p, z, bank) = match self.hull {
            Hull::Kite => {
                let w = sway(4.5, 1.5, 1.7);
                (s + w, -150.0 + 30.0 * a, -(a * 1.7 + r * TAU).cos() * 0.8)
            }
            Hull::Wasp => (s + sway(4.0, 3.0, 2.3), ease(-160.0, -48.0, 6.0), (a * 2.3 + r * TAU).cos() * -0.6),
            Hull::Gunship => (s + sway(3.0, 1.0, 0.6), ease(-180.0, -58.0, 13.0), 0.0),
            Hull::Mine => (s + sway(1.0, 1.0, 0.7), -130.0 + 13.0 * a, a * 0.7),
            Hull::Railship => (s + sway(6.0, 1.0, 0.45), ease(-190.0, -70.0, 14.0), 0.0),
            Hull::Hornet => {
                // From wherever it starts to where you were when it came.
                let k = (a / 2.6).min(1.0);
                let from = s + Vec2::new(sign * 26.0, 9.0);
                (from.lerp(s, k * k * (3.0 - 2.0 * k)) + sway(0.8, 0.8, 9.0), -125.0 + 42.0 * a, sign * (1.0 - k) * 1.2)
            }
            Hull::Bulwark => (s + sway(3.0, 2.0, 0.8), ease(-170.0, -44.0, 12.0), 0.0),
            Hull::Raider => {
                // Past you from behind, then it turns to look at you.
                let k = (a / 2.6).min(1.0);
                let z = 40.0 - 92.0 * (1.0 - (1.0 - k).powi(2));
                let gone = (a - 10.0).max(0.0);
                (s + sway(3.0, 2.0, 1.3) * k, z + 16.0 * gone * gone, (1.0 - k) * PI * sign)
            }
            Hull::Diver => {
                let k = a / 3.6;
                let up = if self.seed & 2 == 0 { 1.0 } else { -1.0 };
                (Vec2::new(s.x + sign * (k - 0.5) * 18.0, up * (34.0 - 68.0 * k)), -52.0 + 12.0 * k, sign * -0.9)
            }
            Hull::Talon => (s + sway(5.0, 2.5, 1.2), ease(-160.0, -52.0, 9.0), -(a * 1.2 + r * TAU).cos() * 0.7),
            Hull::Skater => (Vec2::new((a * 1.15 + r * TAU).sin() * 19.0, s.y + (a * 2.3 + r * 5.0).sin() * 2.0), ease(-150.0, -46.0, 9.0), -(a * 1.15 + r * TAU).cos() * 1.1),
            Hull::Pulsar => (s + sway(2.0, 2.0, 0.5), ease(-170.0, -50.0, 13.0), a * 0.9),
        };
        (past(p, z).extend(z), bank)
    }
    pub fn at(&self, t: f32) -> Vec3 {
        self.place(t).0
    }
    pub fn gone(&self, t: f32) -> bool {
        let p = self.at(t);
        let a = t - self.born;
        match self.hull {
            Hull::Raider => a > 4.0 && p.z > 14.0,
            Hull::Diver => a > 3.7,
            _ => p.z > 14.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Attack {
    pub what: Move,
    pub from: f32,
    pub strikes: f32,
    pub ends: f32,
    /// The place it is meant for, and where in it things turn from.
    pub mark: Vec2,
    pub turn: f32,
}

impl Attack {
    /// The sheets of light: along a row (or else a column), and where.
    pub fn sheets(&self) -> Vec<(bool, f32)> {
        let m = self.mark;
        match self.what {
            Move::Beam => vec![(true, m.y)],
            Move::Cross => vec![(true, m.y), (false, m.x)],
            Move::Fork => vec![(true, m.y + LANE), (true, m.y - LANE)],
            Move::Cage => vec![(true, m.y + LANE), (true, m.y - LANE), (false, m.x)],
            _ => Vec::new(),
        }
    }
    /// Where the searchlight stands in the ships' plane.
    pub fn light(&self, t: f32) -> Vec2 {
        let k = ((t - self.strikes) / (self.ends - self.strikes)).clamp(0.0, 1.0);
        let along = Vec2::from_angle(self.turn);
        self.mark + along * (k - 0.35) * 46.0 + along.perp() * (k * PI).sin() * 3.0
    }
    pub fn burns(&self, t: f32) -> bool {
        t >= self.strikes && t < self.ends
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Foul {
    pub kind: u8,
    pub born: f32,
    /// Life of each gun, then of its heart.
    pub parts: Vec<f32>,
    /// How much more than its book says each part has.
    pub tough: f32,
    /// Guns, heart, furious.
    pub phase: u8,
    pub act: Option<Attack>,
    pub next: f32,
    pub script: u32,
    /// Volleys of this attack that went out.
    pub fired: u16,
    pub learnt: Option<u8>,
}

impl Foul {
    pub fn book(&self) -> &'static crate::book::Boss {
        &BOSSES[self.kind as usize % BOSSES.len()]
    }
    pub fn full(&self, part: usize) -> f32 {
        self.book().guns.get(part).map_or(self.book().heart.1, |g| g.1) * self.tough
    }
    pub fn at(&self, t: f32) -> Vec3 {
        let a = (t - self.born).max(0.0);
        let k = (a / 4.0).min(1.0);
        let into = -260.0 + (260.0 - HOLD) * (1.0 - (1.0 - k).powi(3));
        let mut p = Vec3::new((a * 0.31).sin() * 8.0 * k, (a * 0.47).sin() * 3.0 * k + 0.5, into);
        if let Some(act) = self.act.filter(|a| a.what == Move::Ram) {
            // Finds the row first, then comes, then goes back.
            let find = ((t - act.from) / (act.strikes - act.from)).clamp(0.0, 1.0);
            let out = ((t - act.strikes) / 0.62).clamp(0.0, 1.0);
            let back = ((t - act.strikes - 0.72) / 0.98).clamp(0.0, 1.0);
            let away = (find * find * (3.0 - 2.0 * find)) * (1.0 - back * back * (3.0 - 2.0 * back));
            let m = Vec2::new(act.mark.x, act.mark.y - 1.0);
            let q = p.xy().lerp(m, away);
            p = q.extend(p.z + (HOLD - 5.0) * out * out * (1.0 - back * back * (3.0 - 2.0 * back)) - 6.0 * find * (1.0 - out));
        }
        p
    }
    pub fn part(&self, n: usize, t: f32) -> Vec3 {
        let b = self.book();
        let Some((seat, _)) = b.guns.get(n) else { return self.at(t) + b.heart.0 };
        if self.kind as usize == ORRERY {
            let a = n as f32 * TAU / 4.0 + (t - self.born) * if self.phase == 2 { 1.5 } else { 0.8 };
            return self.at(t) + Vec3::new(a.cos() * ORBIT, a.sin() * ORBIT, a.sin() * 3.0);
        }
        self.at(t) + *seat
    }
    /// How near a shot must come.
    pub fn reach(&self, part: usize) -> f32 {
        if part < self.book().guns.len() { 2.6 } else { 3.2 }
    }
    pub fn guns(&self) -> usize {
        self.book().guns.len()
    }
    pub fn open(&self) -> bool {
        self.phase > 0 && self.act.is_none()
    }
    pub fn here(&self, t: f32) -> bool {
        t - self.born > 3.4
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wall {
    pub born: f32,
    pub hole: Vec2,
    /// Half as wide and as high as its hole.
    pub wide: f32,
}

impl Wall {
    pub fn z(&self, t: f32) -> f32 {
        -WALL_FROM + (t - self.born) * WALL_SPEED
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    #[default]
    Wave,
    /// Nothing comes: gates float in, the next wave or boss is announced.
    Calm,
    Boss,
    /// It broke; on through the wreck.
    Broken,
    Won,
    Lost,
}

/// What a pilot did.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Did {
    /// Hits on a foe: what they took, and how many ([`SHEER`]: no shield stops them).
    Hit(u16, f32, u8),
    /// Hits on a part of the boss.
    Part(u8, f32),
    Pulse(Vec2),
    Down,
    Up,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum News {
    /// Bolts: when, whose (a hull, or 100 and more for a boss), from where and how fast each.
    Bolts(f32, u8, Vec<(Vec3, Vec3)>),
    /// Broken: what, where, by whom.
    Broke(u16, Hull, Vec3, u8, bool),
    /// A part of the boss went, by whom.
    Gun(u8, Vec3, u8),
    /// Its heart opens for the first time; it turns furious.
    Turned(u8),
    BossBroke(u8, Vec3),
    Gates(f32, u32),
    Pulse(u8, Vec2),
    /// The hull gets a patch.
    Patch,
    /// A new sky, a new wave, the boss.
    Sky(u16),
    Wave(u8),
    Boss(u8),
    Down(u8),
    Up(u8),
    Over(bool),
}

/// A pilot as the host sees one.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub id: u8,
    pub at: Vec2,
    pub vel: Vec2,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Battle {
    pub plan: Plan,
    pub seed: u64,
    pub stage: Stage,
    /// Skies flown since the start of the way: past nine it goes round again.
    pub sky: u16,
    pub wave: u8,
    pub since: f32,
    pub foes: Vec<Foe>,
    pub boss: Option<Foul>,
    pub walls: Vec<Wall>,
    pub down: Vec<u8>,
    pub broken: u16,
    pub kills: u32,
    ids: u16,
    /// Squads still to come in this wave, when the next one does, and which wears gold.
    squads: u8,
    next: f32,
    gold: u8,
    wall: f32,
    begun: bool,
    #[serde(skip)]
    wants: Option<u8>,
    #[serde(skip)]
    rng: Option<Rng>,
    /// When the bolts now in the air will be gone.
    #[serde(skip)]
    air: Vec<(f32, u16)>,
}

impl Battle {
    pub fn new(plan: Plan, seed: u64) -> Self {
        Self { plan, seed, sky: plan.sky as u16, rng: Some(Rng::new(seed)), ..Self::default() }
    }
    pub fn sky(&self) -> &'static crate::book::Sky {
        &SKIES[self.sky as usize % 10]
    }
    /// Which boss closes this sky: another order every flight, but HELIOS always last.
    pub fn closes(&self) -> u8 {
        let n = self.sky as usize % 10;
        if n == 9 {
            return 9;
        }
        if self.plan.mode == Mode::Way && self.sky == 0 {
            return 0;
        }
        let mut order: Vec<u8> = (if self.plan.mode == Mode::Way { 1 } else { 0 }..9).collect();
        let mut rng = Rng::new(self.seed ^ (self.sky as u64 / 10) << 8);
        for i in (1..order.len()).rev() {
            order.swap(i, rng.below(i + 1));
        }
        order[(n - if self.plan.mode == Mode::Way { 1 } else { 0 }).min(order.len() - 1)]
    }
    /// Skies flown, as they make things harder: in step at first, then ever more slowly.
    pub fn deep(&self) -> f32 {
        let n = self.sky as f32;
        if n <= 10.0 { n } else { 10.0 + (n - 10.0).sqrt() * 2.0 }
    }
    pub fn bolt_speed(&self) -> f32 {
        ((19.0 + self.deep() * 1.05) * [0.86, 1.0, 1.15][self.plan.hard as usize % 3]).min(36.0)
    }

    pub fn step(&mut self, t: f32, pilots: &[Seen], here: &[u8], dids: Vec<(u8, Did)>) -> Vec<News> {
        let mut news = Vec::new();
        let mut rng = self.rng.take().unwrap_or(Rng::new(self.seed));
        self.air.retain(|a| a.0 > t);
        for (by, did) in dids {
            self.did(by, did, t, &mut news);
        }
        self.down.retain(|d| here.contains(d));
        match self.stage {
            Stage::Won | Stage::Lost => {}
            _ if !here.is_empty() && here.iter().all(|h| self.down.contains(h)) => {
                (self.stage, self.since) = (Stage::Lost, t);
                news.push(News::Over(false));
            }
            _ if !self.begun => {
                self.begun = true;
                news.push(News::Sky(self.sky));
                if self.plan.mode == Mode::Bosses {
                    (self.stage, self.since, self.wave) = (Stage::Calm, t, WAVES);
                } else {
                    self.wave(t, 0, here.len(), &mut rng, &mut news);
                }
            }
            Stage::Wave => {
                if self.squads > 0 && t >= self.next {
                    self.squads -= 1;
                    self.squad(t, here.len(), pilots, &mut rng);
                }
                // From the third sky on, now and then, a wall with one hole.
                if self.sky >= 2 && t > self.wall && self.squads > 0 {
                    self.wall = t + rng.range(13.0, 20.0);
                    let wide = 5.6 - self.deep() * 0.12;
                    self.walls.push(Wall { born: t, hole: Vec2::new(rng.range(-14.0, 14.0), rng.range(-6.0, 6.0)), wide });
                }
                if self.squads == 0 && self.foes.is_empty() && self.walls.is_empty() {
                    (self.stage, self.since) = (Stage::Calm, t);
                    self.wave += 1;
                    news.push(News::Patch);
                }
            }
            Stage::Calm => {
                if t - self.since > 3.2 {
                    if self.wave >= WAVES {
                        self.enter(t, here.len(), &mut news);
                    } else {
                        self.wave(t, self.wave, here.len(), &mut rng, &mut news);
                    }
                }
            }
            Stage::Boss => self.fight(t, pilots, here.len(), &mut rng, &mut news),
            Stage::Broken => {
                if t - self.since > 7.5 {
                    if self.plan.mode != Mode::Endless && self.sky >= 9 {
                        (self.stage, self.since) = (Stage::Won, t);
                        news.push(News::Over(true));
                    } else {
                        self.sky += 1;
                        for d in self.down.drain(..) {
                            news.push(News::Up(d));
                        }
                        news.push(News::Sky(self.sky));
                        if self.plan.mode == Mode::Bosses {
                            (self.stage, self.since, self.wave) = (Stage::Calm, t, WAVES);
                        } else {
                            self.wave(t, 0, here.len(), &mut rng, &mut news);
                        }
                    }
                }
            }
        }
        if !matches!(self.stage, Stage::Won | Stage::Lost) {
            self.shoot(t, pilots, &mut rng, &mut news);
        }
        self.foes.retain(|f| !f.gone(t));
        self.walls.retain(|w| w.z(t) < 14.0);
        self.rng = Some(rng);
        news
    }

    fn wave(&mut self, t: f32, wave: u8, pilots: usize, rng: &mut Rng, news: &mut Vec<News>) {
        (self.stage, self.since, self.wave) = (Stage::Wave, t, wave);
        self.squads = ((5.0 + wave as f32 * 1.5 + self.deep() * 0.6) * (1.0 + 0.35 * pilots.saturating_sub(1) as f32)) as u8;
        // One gold ring in each sky, in its second wave; the other gates come from the boss.
        self.gold = if wave == 1 { self.squads / 2 + rng.below(2) as u8 } else { u8::MAX };
        self.next = t + 1.6;
        self.wall = t + rng.range(6.0, 12.0);
        news.push(News::Wave(wave));
    }

    fn squad(&mut self, t: f32, pilots: usize, seen: &[Seen], rng: &mut Rng) {
        let sky = self.sky();
        let mut pick = rng.below(sky.foes.iter().map(|f| f.1 as usize).sum()) as i32;
        let hull = sky.foes.iter().find(|f| { pick -= f.1 as i32; pick < 0 }).map_or(Hull::Kite, |f| f.0);
        self.send(hull, t, pilots, seen, rng, self.squads == self.gold);
        let calm = [1.25, 1.0, 0.82][self.plan.hard as usize % 3];
        self.next = t + (rng.range(2.6, 3.8) - self.deep() * 0.09).max(1.3) * calm / (1.0 + 0.3 * pilots.saturating_sub(1) as f32);
    }

    /// A squad comes. The first of it may wear the gold ring.
    fn send(&mut self, hull: Hull, t: f32, pilots: usize, seen: &[Seen], rng: &mut Rng, gold: bool) {
        if self.foes.len() > 26 {
            return;
        }
        let nature = hull.nature();
        let count = nature.squad + (nature.squad > 1 && self.deep() > 5.0) as u8;
        let mut spot = Vec2::new(rng.range(-15.0, 15.0), rng.range(-7.0, 8.0));
        if (hull == Hull::Hornet || hull == Hull::Raider)
            && let Some(s) = rng.pick(seen) {
                spot = s.at;
            }
        let life = nature.life * (1.0 + self.deep() * 0.07) * (1.0 + 0.2 * pilots.saturating_sub(1) as f32);
        let lead = rng.next_u64() as u32;
        for i in 0..count {
            self.ids = self.ids.wrapping_add(1);
            let k = i as f32 - (count as f32 - 1.0) * 0.5;
            let (born, off) = match hull {
                Hull::Kite => (t + i as f32 * 0.28, Vec2::new(0.0, k * 0.8)),
                Hull::Hornet => (t + i as f32 * 0.4, Vec2::new(k * 3.0, 0.0)),
                Hull::Diver => (t + i as f32 * 0.5, Vec2::new(k * 7.0, 0.0)),
                _ => (t + i as f32 * 0.2, Vec2::new(k * 9.0, k * 3.0)),
            };
            // (A row of kites sways as one; the others each their own way.)
            let seed = if hull == Hull::Kite { lead } else { lead.wrapping_add(i as u32 * 377) };
            self.foes.push(Foe { id: self.ids, hull, born, spot: (spot + off).clamp(Vec2::new(-19.0, -9.5), Vec2::new(19.0, 9.5)), seed, life, full: life, shield: if hull == Hull::Bulwark { 4 } else { 0 }, gold: gold && i == 0, fires: born + nature.fires.0 + rng.unit() * 0.6 });
        }
    }

    /// Lets bolts go, if there is room for them.
    fn loose(&mut self, t: f32, whose: u8, bolts: Vec<(Vec3, Vec3)>, news: &mut Vec<News>) {
        let flying: u32 = self.air.iter().map(|a| a.1 as u32).sum();
        if bolts.is_empty() || flying as f32 + bolts.len() as f32 > BOLTS + self.deep() * 3.0 {
            return;
        }
        let long = bolts.iter().map(|b| b.0.z.abs() / b.1.z.abs().max(1.0)).fold(0.0, f32::max);
        self.air.push((t + long, bolts.len() as u16));
        news.push(News::Bolts(t, whose, bolts));
    }

    /// Foes fire.
    fn shoot(&mut self, t: f32, pilots: &[Seen], rng: &mut Rng, news: &mut Vec<News>) {
        let speed = self.bolt_speed();
        let mut out = Vec::new();
        for f in &mut self.foes {
            if t < f.fires || f.life <= 0.0 {
                continue;
            }
            let p = f.at(t);
            let nature = f.hull.nature();
            f.fires = t + nature.fires.1 * rng.range(0.85, 1.25) * [1.3, 1.0, 0.85][self.plan.hard as usize % 3];
            // Nobody fires from closer than can be seen coming.
            let Some(who) = rng.pick(pilots) else { continue };
            if p.z > -speed * 1.05 {
                continue;
            }
            let aim = |pace: f32, lead: f32| who.at + who.vel * (-p.z / pace) * lead;
            let to = |target: Vec2, pace: f32| (p, (target.extend(0.0) - p).normalize_or(Vec3::Z) * pace);
            let bolts = match f.hull {
                Hull::Kite => vec![to(aim(speed, 0.0), speed)],
                Hull::Wasp | Hull::Raider => vec![to(aim(speed * 1.15, 0.35), speed * 1.15)],
                Hull::Gunship => (-1..=1).map(|k| to(aim(speed, 0.2) + Vec2::X * k as f32 * 4.2, speed)).collect(),
                Hull::Mine => {
                    let c = aim(speed * 0.8, 0.0);
                    (0..6).map(|k| to(c + Vec2::from_angle(k as f32 * TAU / 6.0 + p.x) * 4.8, speed * 0.8)).chain([to(c, speed * 0.8)]).collect()
                }
                Hull::Railship => (0..3).map(|k| { let v = to(aim(40.0, 0.3), 40.0); (v.0 - v.1 * k as f32 * 0.05, v.1) }).collect(),
                Hull::Hornet => Vec::new(),
                Hull::Bulwark => (-1..=1).map(|k| to(aim(speed, 0.0) + Vec2::Y * k as f32 * 3.6, speed)).collect(),
                Hull::Diver => (-1..=1).map(|k| to(aim(speed, 0.0) + Vec2::X * k as f32 * 5.0, speed)).collect(),
                Hull::Talon => [-1.4f32, 1.4].into_iter().map(|k| { let v = to(aim(speed * 1.1, 0.3) + Vec2::X * k, speed * 1.1); (v.0 + Vec3::X * k, v.1) }).collect(),
                Hull::Skater => vec![to(aim(speed, 0.5), speed)],
                Hull::Pulsar => (0..6).map(|k| to(Vec2::from_angle(k as f32 * TAU / 6.0 + (t - f.born) * 0.7) * 8.5 + p.xy() * 0.5, speed * 0.9)).collect(),
            };
            out.push((f.hull as u8, bolts));
        }
        for (whose, bolts) in out {
            self.loose(t, whose, bolts, news);
        }
    }

    /// Straight to this boss, for pictures and for trying it.
    pub fn call(&mut self, kind: u8) {
        self.wants = Some(kind);
        (self.begun, self.stage, self.wave, self.since) = (true, Stage::Calm, WAVES, 0.0);
        self.foes.clear();
    }

    fn enter(&mut self, t: f32, pilots: usize, news: &mut Vec<News>) {
        let kind = self.wants.take().unwrap_or_else(|| self.closes());
        // (What is fitted to the ships by then hits several times as hard.)
        let tough = (2.2 + self.deep() * 0.75) * (1.0 + 0.6 * pilots.saturating_sub(1) as f32) * [0.8, 1.0, 1.15][self.plan.hard as usize % 3];
        let b = &BOSSES[kind as usize];
        (self.stage, self.since) = (Stage::Boss, t);
        // Round again they have learnt from each other.
        let learnt = (self.sky >= 10).then_some((kind + 3 + (self.sky / 10) as u8) % 10);
        self.boss = Some(Foul { kind, born: t, parts: b.guns.iter().map(|g| g.1).chain([b.heart.1]).map(|l| l * tough).collect(), tough, phase: 0, act: None, next: t + 5.2, script: 0, fired: 0, learnt });
        news.push(News::Boss(kind));
    }

    fn fight(&mut self, t: f32, pilots: &[Seen], count: usize, rng: &mut Rng, news: &mut Vec<News>) {
        let speed = self.bolt_speed();
        let Some(mut boss) = self.boss.take() else { return };
        let guns: Vec<Vec3> = {
            let live: Vec<_> = (0..boss.guns()).filter(|n| boss.parts[*n] > 0.0).map(|n| boss.part(n, t)).collect();
            if live.is_empty() { vec![boss.part(boss.guns(), t)] } else { live }
        };
        let heart = boss.part(boss.guns(), t);
        if boss.act.is_none() && t >= boss.next && !pilots.is_empty() {
            let script = boss.book().script[boss.phase as usize % 3];
            let mut what = script[boss.script as usize % script.len()];
            if let Some(l) = boss.learnt.filter(|_| boss.script % 4 == 3) {
                what = BOSSES[l as usize].habit;
            }
            boss.script += 1;
            boss.fired = 0;
            let mark = rng.pick(pilots).map_or(Vec2::ZERO, |p| p.at);
            // The lane of a fork stays inside the box.
            let mark = if matches!(what, Move::Fork | Move::Cage) { Vec2::new(mark.x, mark.y.clamp(-HIGH + LANE, HIGH - LANE)) } else { mark };
            let warn = what.warning() * [1.25, 1.0, 0.9][self.plan.hard as usize % 3];
            boss.act = Some(Attack { what, from: t, strikes: t + warn, ends: t + warn + what.lasts(), mark, turn: rng.unit() * TAU });
        }
        if let Some(act) = boss.act {
            let aimed = |rng: &mut Rng| rng.pick(pilots).map_or(act.mark, |p| p.at);
            // How many volleys there are, and when the next is due.
            let (volleys, gap) = match act.what {
                Move::Aimed(n) => (n as u16, 0.32),
                Move::Pincer | Move::Volley => (3, 0.32),
                Move::Rewind(_) | Move::Spiral(_) => (24, 0.14),
                Move::Burst(n) => (n as u16, 0.2),
                Move::Ring(_) | Move::Fan(_) | Move::Launch(_) | Move::Mines(_) => (1, 0.0),
                _ => (0, 0.0),
            };
            while boss.fired < volleys && t >= act.strikes + boss.fired as f32 * gap {
                let n = boss.fired;
                boss.fired += 1;
                let to = |from: Vec3, target: Vec2, pace: f32| (from, (target.extend(0.0) - from).normalize_or(Vec3::Z) * pace);
                let bolts: Vec<_> = match act.what {
                    Move::Aimed(_) => {
                        let target = aimed(rng);
                        guns.iter().map(|g| to(*g, target, speed * 1.1)).collect()
                    }
                    Move::Pincer => guns.iter().flat_map(|g| [-1.0, 0.0, 1.0].map(|k| to(*g, act.mark + Vec2::from_angle(act.turn + n as f32) * k * 2.2, speed * 1.15))).collect(),
                    Move::Volley => {
                        let side = [0.0, 1.0, -1.0][n as usize % 3] * 7.0;
                        (-3..=3).map(|k| to(heart, act.mark + Vec2::new(side + k as f32 * 3.0, (k as f32 * 1.3).sin() * 1.5), speed)).collect()
                    }
                    Move::Fan(k) => {
                        let k = k as i32 + 1;
                        let target = aimed(rng);
                        (-k..=k).flat_map(|i| [to(heart, target + Vec2::X * i as f32 * 3.4, speed), to(heart, target + Vec2::Y * i as f32 * 3.4, speed * 0.9)]).collect()
                    }
                    Move::Spiral(arms) | Move::Rewind(arms) => {
                        let back = matches!(act.what, Move::Rewind(_)) && n >= 12;
                        let k = if back { 23 - n } else { n } as f32;
                        let far = 3.0 + (n as f32 * 0.5).sin().abs() * 13.0;
                        (0..arms).map(|i| to(heart, act.mark * 0.4 + Vec2::from_angle(act.turn + i as f32 * TAU / arms as f32 + k * 0.23) * far * Vec2::new(1.3, 0.8), speed * 0.85)).collect()
                    }
                    Move::Ring(count) => {
                        // One in the middle, a ring around it with a gap, and a wider one with another.
                        let ring = |n: u8, far: f32, gap: f32| (0..n).map(move |i| i as f32 * TAU / n as f32).filter(move |a| ((a - gap + PI).rem_euclid(TAU) - PI).abs() > 0.5).map(move |a| act.mark + Vec2::from_angle(a) * far);
                        ring(count * 2 / 3, 4.6, act.turn).chain(ring(count, 8.6, act.turn + 1.4)).chain([act.mark]).map(|p| to(heart, p, speed * 0.9)).collect()
                    }
                    Move::Burst(_) => guns.iter().flat_map(|g| (0..4).map(|k| to(*g, g.xy() + Vec2::from_angle(act.turn + n as f32 * 0.5 + k as f32 * TAU / 4.0) * 9.0, speed * 0.9)).collect::<Vec<_>>()).collect(),
                    Move::Launch(n) => {
                        for i in 0..n {
                            self.send(if i % 2 == 0 { Hull::Raider } else { Hull::Diver }, t, count, pilots, rng, false);
                        }
                        Vec::new()
                    }
                    Move::Mines(n) => {
                        for _ in 0..n {
                            self.send(Hull::Mine, t, count, pilots, rng, false);
                        }
                        Vec::new()
                    }
                    _ => Vec::new(),
                };
                self.loose(t, 100 + boss.kind, bolts, news);
            }
            if t >= act.ends {
                boss.act = None;
                boss.next = t + [1.1, 2.6, 2.1][boss.phase as usize % 3];
            }
        }
        self.boss = Some(boss);
    }

    fn did(&mut self, by: u8, did: Did, t: f32, news: &mut Vec<News>) {
        match did {
            Did::Hit(id, hurt, hits) => {
                let Some(f) = self.foes.iter_mut().find(|f| f.id == id && f.life > 0.0) else { return };
                let shield = if hits == SHEER { 0 } else { f.shield.min(hits) };
                f.shield -= shield;
                if shield < hits {
                    f.life -= hurt * (hits - shield) as f32 / hits as f32;
                }
                if f.life <= 0.0 {
                    let (hull, at, gold) = (f.hull, f.at(t), f.gold);
                    self.foes.retain(|f| f.id != id);
                    self.kills += 1;
                    news.push(News::Broke(id, hull, at, by, gold));
                    if gold {
                        news.push(News::Gates(t, self.kills.wrapping_mul(7919) ^ self.seed as u32));
                    }
                }
            }
            Did::Part(n, hurt) => self.part(by, n as usize, hurt, t, news),
            Did::Pulse(at) => {
                news.push(News::Pulse(by, at));
                self.air.clear();
                let near: Vec<u16> = self.foes.iter().filter(|f| f.at(t).z < 6.0 && f.at(t).z > -110.0).map(|f| f.id).collect();
                for id in near {
                    if let Some(f) = self.foes.iter_mut().find(|f| f.id == id) {
                        f.shield = 0;
                    }
                    self.did(by, Did::Hit(id, 12.0, 1), t, news);
                }
                if let Some(b) = &self.boss {
                    for n in 0..b.parts.len() {
                        self.part(by, n, 9.0, t, news);
                    }
                }
            }
            Did::Down => {
                if !self.down.contains(&by) {
                    self.down.push(by);
                    news.push(News::Down(by));
                }
            }
            Did::Up => {
                self.down.retain(|d| *d != by);
                news.push(News::Up(by));
            }
        }
    }

    fn part(&mut self, by: u8, n: usize, hurt: f32, t: f32, news: &mut Vec<News>) {
        let Some(b) = &mut self.boss else { return };
        let guns = b.guns();
        if !b.here(t) || n > guns || b.parts[n] <= 0.0 {
            return;
        }
        if n < guns {
            b.parts[n] -= hurt;
            if b.parts[n] <= 0.0 {
                b.parts[n] = 0.0;
                news.push(News::Gun(n as u8, b.part(n, t), by));
                if b.parts[..guns].iter().all(|l| *l <= 0.0) {
                    (b.phase, b.script, b.act, b.next) = (1, 0, None, t + 3.0);
                    news.push(News::Turned(1));
                }
            }
            return;
        }
        if b.phase == 0 {
            return;
        }
        // Closed, only a little comes through.
        b.parts[n] -= hurt * if b.open() { 1.0 } else { 0.15 };
        if b.phase == 1 && b.parts[n] < b.full(n) * 0.5 {
            (b.phase, b.script, b.act, b.next) = (2, 0, None, t + 2.4);
            news.push(News::Turned(2));
        }
        if b.parts[n] <= 0.0 {
            let (kind, at) = (b.kind, b.at(t));
            self.boss = None;
            self.broken += 1;
            self.foes.clear();
            self.air.clear();
            (self.stage, self.since) = (Stage::Broken, t);
            news.push(News::BossBroke(kind, at));
            news.push(News::Gates(t + 2.2, (self.broken as u32 * 104_729) ^ self.seed as u32));
        }
    }
}
