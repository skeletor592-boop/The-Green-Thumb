//! One player: the body, the mirror in their hand, and what flies at them. Every machine runs
//! its own player and says what came of it.

use crate::{
    hall::{Did, Hall, Mark, News, Stage, State, clock, drag, wind},
    panes::Pane,
    shards::{Flight, HALL, HZ, POOL, POOL_LIFE, REACH, Shard, Tone, shoot},
};
use bevy::prelude::*;
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

pub const EYES: f32 = 1.65;
/// How far the mirror reaches, and a body.
const MIRROR: f32 = 1.45;
const BODY: f32 = 0.36;
const PACE: f32 = 7.0;
const JUMP: f32 = 7.2;
const FALL: f32 = 17.0;
const DASH: f32 = 0.2;
const DASH_PACE: f32 = 21.0;
const BACK_PACE: f32 = 34.0;
const GRACE: f32 = 1.3;
pub const FLARE: f32 = 10.8;

/// One frame of a player's hands.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub step: Vec2,
    pub look: Vec2,
    pub ward: bool,
    pub parry: bool,
    pub dash: bool,
    pub flare: bool,
    pub jump: bool,
    /// How much aim bends by itself, 0..1.
    pub help: f32,
}

/// For eyes and ears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    /// On your feet again, or a pane taken.
    Up,
    Parry(Vec3, Tone),
    Ward(Vec3),
    Through(Vec3),
    Miss,
    Broken,
    Hurt,
    Fell,
    Dash,
    Jump,
    Land,
    Flare(Vec3),
    Ready,
    /// It went by close to this ear.
    Whiz(Vec3),
    Struck(Vec3, bool),
    Cut(Vec3),
    Burst(Vec3),
    Splash(Vec3),
}

/// A shard on its way back.
#[derive(Clone, Copy, Debug)]
pub struct Glint {
    pub at: Vec3,
    pub way: Vec3,
    pub harm: f32,
    pub parried: bool,
    pub life: f32,
    /// Another player's: only to look at.
    pub show: bool,
}

/// What others see of a player.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Pose {
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub ward: bool,
    pub down: bool,
    pub hearts: u8,
    pub dash: bool,
}

impl oz_arcade::room::Blend for Pose {
    fn blend(&self, to: &Self, k: f32) -> Self {
        Self { at: self.at.lerp(to.at, k), yaw: self.yaw + oz_arcade::easel::turn(self.yaw, to.yaw) * k, pitch: self.pitch.lerp(to.pitch, k), ..*to }
    }
}

pub struct Warden {
    pub at: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub hearts: u8,
    pub most: u8,
    pub down: bool,
    pub light: f32,
    pub broken: bool,
    pub ward: bool,
    /// Seconds of the parry window left, and until one can be tried again.
    pub window: f32,
    met: bool,
    rest: f32,
    quiet: f32,
    pub dashes: f32,
    dash: f32,
    dash_way: Vec2,
    pub grace: f32,
    pub glint: f32,
    grazes: u8,
    pub streak: u32,
    pub best: u32,
    pub parries: u32,
    pub hurts: u32,
    pub panes: Vec<Pane>,
    pub offer: Vec<Pane>,
    dawn: bool,
    pub flying: Vec<(Shard, Vec3)>,
    pub back: Vec<Glint>,
    pub pools: Vec<(Vec2, f32)>,
    hard: u8,
    practice: bool,
    grounded: bool,
    razed: f32,
    rng: Rng,
}

impl Warden {
    pub fn new(hard: u8, practice: bool, seat: u8, seed: u64) -> Self {
        let a = seat as f32 * TAU / 6.0;
        let at = Vec3::new(a.sin() * 11.0, 0.0, a.cos() * 11.0);
        Self {
            at, vel: Vec3::ZERO, yaw: a, pitch: 0.0, hearts: 4, most: 4, down: false, light: 100.0, broken: false, ward: false, window: 0.0, met: true, rest: 0.0, quiet: 0.0, dashes: 2.0, dash: 0.0,
            dash_way: Vec2::Y, grace: 0.0, glint: 0.0, grazes: 0, streak: 0, best: 0, parries: 0, hurts: 0, panes: Vec::new(), offer: Vec::new(), dawn: false, flying: Vec::new(), back: Vec::new(), pools: Vec::new(), hard, practice, grounded: true, razed: 0.0, rng: Rng::new(seed),
        }
    }

    pub fn has(&self, p: Pane) -> bool {
        self.panes.contains(&p)
    }
    pub fn eye(&self) -> Vec3 {
        self.at + Vec3::Y * if self.down { 0.5 } else { EYES }
    }
    pub fn aim(&self) -> Vec3 {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0) * Vec3::NEG_Z
    }
    pub fn ahead(&self) -> Vec2 {
        Vec2::new(-self.yaw.sin(), -self.yaw.cos())
    }
    pub fn pose(&self) -> Pose {
        Pose { at: self.at, yaw: self.yaw, pitch: self.pitch, ward: self.ward || self.window > 0.0, down: self.down, hearts: self.hearts, dash: self.dash > 0.0 }
    }
    pub fn most_dashes(&self) -> f32 {
        2.0 + self.has(Pane::Third) as u8 as f32
    }
    pub fn full(&self) -> f32 {
        if self.has(Pane::Bright) { 8.0 } else { 12.0 }
    }
    pub fn dashing(&self) -> bool {
        self.dash > 0.0
    }
    fn opening(&self) -> f32 {
        [0.30, 0.19, 0.13][self.hard as usize % 3] + if self.has(Pane::Keen) { 0.07 } else { 0.0 }
    }
    /// Half of what the ward covers, in radians.
    pub fn cover(&self) -> f32 {
        if self.has(Pane::Broad) { 2.2 } else { 1.4 }
    }

    /// What the host told everyone, as far as it flies or concerns this player.
    pub fn hear(&mut self, news: &News, me: u8, hall: &Hall, fx: &mut Vec<Fx>) {
        match news {
            News::Beat(b) => self.flying.extend(shoot(b).into_iter().map(|s| { let p = s.place(0.0); (s, p) })),
            News::Thaw { beat, to } => {
                for (s, _) in self.flying.iter_mut().filter(|(s, _)| (s.id >> 20) as u32 == *beat) {
                    if let Flight::Thaw(_, _, aim) = &mut s.flight {
                        *aim = Some(*to);
                    }
                }
            }
            News::Swap => self.flying.iter_mut().for_each(|(s, _)| s.tone = if s.tone == Tone::Gold { Tone::Red } else { Tone::Gold }),
            News::Rewind(at) => {
                for (s, _) in self.flying.iter_mut().filter(|(s, _)| !s.lesser && s.turned.is_none()) {
                    s.turned = Some(at - s.born);
                }
            }
            News::Clear => {
                self.flying.clear();
                self.pools.clear();
            }
            News::Took { by, ids, at, back } if *by != me => {
                self.flying.retain(|(s, _)| !ids.contains(&s.id));
                if *back {
                    let to = hall.boss.held;
                    let to = if hall.stage == Stage::Keeper { Vec3::new(hall.boss.loose.0.x, 1.4, hall.boss.loose.0.y) } else { Vec3::new(to.x, 1.4, to.y) };
                    self.back.push(Glint { at: *at, way: (to - *at).normalize_or(Vec3::Y), harm: 0.0, parried: true, life: 0.5, show: true });
                }
            }
            News::Up(id, _) if *id == me => {
                self.rise(1);
                fx.push(Fx::Up);
            }
            News::Stage(Stage::Quiet) => {
                if self.down {
                    self.rise(1);
                }
                self.hearts = (self.hearts + 1).min(self.most);
                self.offer = Pane::offer(&self.panes, &mut self.rng);
                // In front of the three panes, side by side.
                (self.at, self.vel, self.yaw, self.pitch) = (Vec3::new(me as f32 * 1.1 - 1.6, 0.0, 1.0), Vec3::ZERO, 0.0, 0.0);
                if me == 0 && hall.plan.mode != crate::hall::Mode::Practice {
                    self.at.x = 0.0;
                }
                self.back.clear();
            }
            News::Stage(_) => self.offer.clear(),
            _ => {}
        }
        let _ = fx;
    }

    fn rise(&mut self, hearts: u8) {
        self.down = false;
        self.hearts = hearts.max(1);
        self.grace = 2.0;
        self.light = 100.0;
    }

    pub fn choose(&mut self, n: usize) -> bool {
        let Some(p) = self.offer.get(n).copied() else { return false };
        self.offer.clear();
        self.panes.push(p);
        match p {
            Pane::Heart => {
                self.most = (self.most + 2).min(8);
                self.hearts = (self.hearts + 2).min(self.most);
            }
            Pane::Glass => {
                self.most = self.most.div_ceil(2);
                self.hearts = self.hearts.min(self.most);
            }
            Pane::Dawn => self.dawn = true,
            _ => {}
        }
        true
    }

    /// One frame. `steps`: since the round began.
    pub fn step(&mut self, hands: &Hands, hall: &Hall, steps: f32, dt: f32) -> (Vec<Did>, Vec<Fx>) {
        let (mut did, mut fx) = (Vec::new(), Vec::new());
        let now = clock(hall.keeper, steps);
        self.yaw = (self.yaw - hands.look.x).rem_euclid(TAU);
        self.pitch = (self.pitch + hands.look.y).clamp(-1.4, 1.4);
        self.walk(hands, hall, now, dt, &mut fx);
        self.mirror(hands, dt, &mut fx);
        self.fly(hall, now, &mut did, &mut fx, hands.help);
        if hands.flare && !self.down && self.glint >= self.full() {
            self.flare(hall, now, &mut did, &mut fx, hands.help);
        }
        self.answers(hall, now, dt, &mut did, &mut fx);
        self.ground(hall, now, &mut did, &mut fx);
        (did, fx)
    }

    fn walk(&mut self, hands: &Hands, hall: &Hall, now: f32, dt: f32, fx: &mut Vec<Fx>) {
        self.grace = (self.grace - dt).max(0.0);
        self.dashes = (self.dashes + dt / if self.has(Pane::Swift) { 1.0 } else { 1.6 }).min(self.most_dashes());
        let ahead = self.ahead();
        let side = Vec2::new(-ahead.y, ahead.x);
        let want = if self.down { Vec2::ZERO } else { (ahead * hands.step.y + side * hands.step.x).clamp_length_max(1.0) };
        if hands.dash && !self.down && self.dash <= 0.0 && self.dashes >= 1.0 {
            self.dashes -= 1.0;
            self.dash = DASH;
            self.dash_way = want.normalize_or(ahead);
            fx.push(Fx::Dash);
        }
        let here = self.at.xz();
        let mut pace = PACE * if self.has(Pane::Haste) { 1.2 } else { 1.0 };
        if self.ward && !self.has(Pane::Haste) {
            pace *= 0.62;
        }
        if hall.webs.iter().any(|w| w.0.distance(here) < 2.0) && self.dash <= 0.0 {
            pace *= 0.35;
        }
        let ice = hall.keeper == 3 && self.grounded;
        let grip = if ice { 1.8 } else if self.grounded { 12.0 } else { 4.0 };
        let mut flat = self.vel.xz();
        if self.dash > 0.0 {
            self.dash -= dt;
            flat = self.dash_way * if self.dash > 0.0 { DASH_PACE } else { pace };
        } else {
            flat += (want * pace - flat) * (grip * dt).min(1.0);
        }
        if hands.jump && self.grounded && !self.down {
            self.vel.y = JUMP;
            self.grounded = false;
            fx.push(Fx::Jump);
        }
        self.vel = Vec3::new(flat.x, self.vel.y - FALL * dt, flat.y);
        let push = if self.dash > 0.0 { Vec2::ZERO } else { drag(hall, here, now) };
        self.at += (self.vel + Vec3::new(push.x, 0.0, push.y)) * dt;
        if self.at.y <= 0.0 {
            if !self.grounded && self.vel.y < -3.0 {
                fx.push(Fx::Land);
            }
            (self.at.y, self.vel.y, self.grounded) = (0.0, 0.0, true);
        }
        let mut flat = self.at.xz();
        // Not through the keeper, unless dashing.
        if hall.stage == Stage::Keeper && hall.boss.there() && self.dash <= 0.0 {
            let boss = hall.boss.place(now);
            let off = flat - boss;
            if off.length() < 1.7 {
                flat = boss + off.normalize_or(Vec2::Y) * 1.7;
            }
        }
        flat = flat.clamp_length_max(HALL - 0.8);
        (self.at.x, self.at.z) = (flat.x, flat.y);
    }

    fn mirror(&mut self, hands: &Hands, dt: f32, fx: &mut Vec<Fx>) {
        self.rest = (self.rest - dt).max(0.0);
        self.quiet = (self.quiet - dt).max(0.0);
        if self.window > 0.0 {
            self.window -= dt;
            if self.window <= 0.0 && !self.met {
                if !self.has(Pane::Nerve) {
                    self.rest = 0.4;
                }
                if !hands.ward {
                    fx.push(Fx::Miss);
                }
            }
        }
        let can = !self.down && self.dash <= 0.0;
        if hands.parry && can && self.rest <= 0.0 {
            (self.window, self.met) = (self.opening(), false);
        }
        self.ward = hands.ward && can && !self.broken && self.light > 0.0;
        let still = self.vel.xz().length() < 0.6;
        if self.ward && !(still && self.has(Pane::Still)) {
            self.light -= 46.0 * dt;
            self.quiet = 0.6;
            if self.light <= 0.0 {
                (self.light, self.broken, self.ward) = (0.0, true, false);
                fx.push(Fx::Broken);
            }
        } else if self.quiet <= 0.0 {
            self.light = (self.light + 30.0 * dt).min(100.0);
        }
        if self.light >= 60.0 {
            self.broken = false;
        }
    }

    fn harm(&self) -> f32 {
        let mut k = 1.0;
        if self.has(Pane::Glass) {
            k *= 2.0;
        }
        if self.has(Pane::Crescendo) {
            k *= 1.0 + (self.streak as f32 * 0.1).min(1.0);
        }
        k
    }

    /// Back it goes: where they look, and a little by itself to what is near there.
    fn send(&mut self, from: Vec3, harm: f32, parried: bool, hall: &Hall, now: f32, help: f32) {
        let aim = self.aim();
        let mut way = aim;
        let mut best = 0.24 + help * 0.5;
        for (_, at, _) in targets(hall, now) {
            let to = (at - from).normalize_or(aim);
            let off = to.angle_between(aim);
            if off < best {
                (best, way) = (off, to);
            }
        }
        // One parried while looking elsewhere still finds its way, with half the strength.
        let mut harm = harm;
        if parried && best >= 0.24 + help * 0.5 && let Some((_, at, _)) = targets(hall, now).into_iter().min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from))) {
            (way, harm) = ((at - from).normalize_or(aim), harm * 0.5);
        }
        self.back.push(Glint { at: from, way, harm: harm * self.harm(), parried, life: 1.3, show: false });
        if parried && self.has(Pane::Split) {
            let side = Quat::from_rotation_y(0.12) * way;
            self.back.push(Glint { at: from, way: side, harm: harm * 0.5 * self.harm(), parried: false, life: 1.3, show: false });
        }
    }

    fn charge(&mut self, n: f32, fx: &mut Vec<Fx>) {
        let was = self.glint;
        self.glint = (self.glint + n).min(self.full());
        if was < self.full() && self.glint >= self.full() {
            fx.push(Fx::Ready);
        }
    }

    fn fly(&mut self, hall: &Hall, now: f32, did: &mut Vec<Did>, fx: &mut Vec<Fx>, help: f32) {
        let (eye, ahead, cover) = (self.eye(), self.ahead(), self.cover());
        let middle = self.at + Vec3::Y * 0.95;
        let mut all = std::mem::take(&mut self.flying);
        let mut more = Vec::new();
        let mut took = Vec::new();
        let mut hurt = false;
        let drift = wind(hall.keeper, now);
        all.retain_mut(|(s, last)| {
            if s.done(now) {
                let end = *last;
                for piece in s.leaves() {
                    let p = piece.place(0.0);
                    more.push((piece, p));
                }
                match s.flight {
                    Flight::Fuse(_) => fx.push(Fx::Burst(end)),
                    Flight::Drop => {
                        fx.push(Fx::Splash(Vec3::new(s.at.x, 0.1, s.at.y)));
                        if self.pools.len() < 8 {
                            self.pools.push((s.at, now + POOL_LIFE));
                        }
                    }
                    _ => {}
                }
                return false;
            }
            let mut p = s.place(s.age(now));
            let blown = drift - wind(hall.keeper, s.born);
            p += Vec3::new(blown.x, 0.0, blown.y);
            let was = std::mem::replace(last, p);
            if self.down {
                return true;
            }
            // How near it came on the way here since the last frame.
            let near = |to: Vec3| {
                let (a, d) = (was - to, p - was);
                let k = (-a.dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                (a + d * k, k)
            };
            let chest = Vec3::new(eye.x, p.y, eye.z);
            let (off, _) = near(chest);
            let flat = off.xz();
            let tall = p.y > self.at.y - 0.1 && p.y < self.at.y + 2.4;
            if tall && flat.length() < MIRROR {
                let front = flat.normalize_or(ahead).angle_to(ahead).abs() < cover;
                let coming = off.dot(p - was) < 0.02 || flat.length() < 0.8;
                if front && coming && self.window > 0.0 {
                    self.met = true;
                    // (What was parried lets the next one be parried as well.)
                    self.window = self.window.max(0.07);
                    self.rest = 0.0;
                    self.streak += 1;
                    self.parries += 1;
                    self.best = self.best.max(self.streak);
                    self.light = (self.light + 14.0).min(100.0);
                    if self.has(Pane::Interval) {
                        self.grace = self.grace.max(0.5);
                    }
                    if self.has(Pane::Wind) {
                        self.dashes = (self.dashes + 0.5).min(self.most_dashes());
                    }
                    self.charge(1.0, fx);
                    took.push((s.id, p, true));
                    fx.push(Fx::Parry(p, s.tone));
                    return false;
                }
                if front && coming && self.ward && s.tone == Tone::Gold {
                    self.charge(0.5, fx);
                    took.push((s.id, p, false));
                    fx.push(Fx::Ward(p));
                    return false;
                }
            }
            if s.tone == Tone::Gold {
                return true;
            }
            let (off, _) = near(middle);
            let (flat, up) = (off.xz().length(), off.y.abs());
            if flat < BODY + REACH && up < 0.95 + REACH * 0.6 {
                if self.dash > 0.0 || self.grace > 0.0 {
                    return true;
                }
                if self.ward {
                    fx.push(Fx::Through(p));
                }
                hurt = true;
                took.push((s.id, p, false));
                return false;
            }
            let (off, k) = near(chest);
            if off.length() < 1.3 && k > 0.0 && k < 1.0 {
                fx.push(Fx::Whiz(p));
                self.grazes += 1;
                if self.grazes >= 3 {
                    self.grazes = 0;
                    self.charge(1.0, fx);
                }
            }
            true
        });
        all.extend(more);
        if all.len() > 900 {
            all.drain(..200);
        }
        self.flying = all;
        for (_, p, parried) in took.iter().filter(|t| t.2 || !hurt) {
            self.send(*p, if *parried { 2.0 } else { 1.0 }, *parried, hall, now, help);
        }
        if let Some((_, at, _)) = took.first() {
            did.push(Did::Took { ids: took.iter().map(|t| t.0).collect(), at: *at, back: !hurt });
        }
        if hurt {
            self.hurt(did, fx);
        }
    }

    fn hurt(&mut self, did: &mut Vec<Did>, fx: &mut Vec<Fx>) {
        if self.grace > 0.0 || self.down || self.dash > 0.0 {
            return;
        }
        self.hurts += 1;
        self.grace = GRACE;
        self.streak = 0;
        fx.push(Fx::Hurt);
        if self.practice {
            return;
        }
        self.hearts = self.hearts.saturating_sub(1);
        if self.hearts == 0 {
            if std::mem::take(&mut self.dawn) {
                self.rise(2);
                did.push(Did::Rose);
                return;
            }
            self.down = true;
            self.ward = false;
            fx.push(Fx::Fell);
            did.push(Did::Fell(self.at.xz()));
        }
    }

    fn flare(&mut self, hall: &Hall, now: f32, did: &mut Vec<Did>, fx: &mut Vec<Fx>, help: f32) {
        self.glint = 0.0;
        self.grace = self.grace.max(0.8);
        let eye = self.eye();
        let mut ids = Vec::new();
        let mut from = Vec::new();
        self.flying.retain(|(s, p)| {
            let near = p.distance(eye) < FLARE;
            if near {
                ids.push(s.id);
                from.push(*p);
            }
            !near
        });
        from.sort_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)));
        for p in from.into_iter().take(12) {
            // Each finds something by itself.
            let to = targets(hall, now).into_iter().map(|t| t.1).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)));
            let way = to.map_or(self.aim(), |t| (t - p).normalize_or(Vec3::Y));
            self.back.push(Glint { at: p, way, harm: 2.0 * self.harm(), parried: false, life: 1.3, show: false });
        }
        let _ = help;
        if !ids.is_empty() {
            did.push(Did::Took { ids, at: eye, back: false });
        }
        did.push(Did::Flare(eye));
        fx.push(Fx::Flare(eye));
    }

    /// What was sent back flies, and strikes.
    fn answers(&mut self, hall: &Hall, now: f32, dt: f32, did: &mut Vec<Did>, fx: &mut Vec<Fx>) {
        let marks = targets(hall, now);
        self.back.retain_mut(|g| {
            g.life -= dt;
            // It bends to what it is nearly going to hit.
            if let Some((_, at, _)) = marks.iter().min_by(|a, b| (a.1 - g.at).angle_between(g.way).total_cmp(&(b.1 - g.at).angle_between(g.way))) {
                let to = (*at - g.at).normalize_or(g.way);
                if to.angle_between(g.way) < 0.5 {
                    g.way = g.way.lerp(to, (dt * 9.0).min(1.0)).normalize_or(to);
                }
            }
            let next = g.at + g.way * BACK_PACE * dt;
            for (what, at, reach) in &marks {
                let (a, d) = (g.at - *at, next - g.at);
                let k = (-a.dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                if (a + d * k).length() < reach + 0.35 {
                    if !g.show {
                        did.push(Did::Hit { what: *what, harm: g.harm, parried: g.parried });
                    }
                    fx.push(Fx::Struck(*at, g.parried && !g.show));
                    return false;
                }
            }
            g.at = next;
            g.life > 0.0 && g.at.xz().length() < HALL + 1.0 && g.at.y > 0.0
        });
    }

    /// Burning wax, webs to cut, and a keeper that comes itself.
    fn ground(&mut self, hall: &Hall, now: f32, did: &mut Vec<Did>, fx: &mut Vec<Fx>) {
        self.pools.retain(|p| p.1 > now);
        let here = self.at.xz();
        if self.at.y < 0.3 && self.pools.iter().any(|p| p.0.distance(here) < POOL * 0.85) {
            self.hurt(did, fx);
        }
        self.razed = (self.razed - 1.0 / HZ).max(0.0);
        if hall.stage != Stage::Keeper || !hall.boss.there() || self.down {
            return;
        }
        let boss = hall.boss.place(now);
        let near = boss.distance(here);
        if self.dash > 0.0 && near < 2.2 && self.razed <= 0.0 && self.has(Pane::Razor) {
            self.razed = 0.6;
            did.push(Did::Hit { what: Mark::Keeper, harm: 3.0, parried: false });
            fx.push(Fx::Cut(Vec3::new(boss.x, 1.3, boss.y)));
        }
        if hall.boss.rushing(now) && near < 2.3 && hall.boss.state == State::Making {
            let front = (boss - here).normalize_or(self.ahead()).angle_to(self.ahead()).abs() < self.cover();
            if self.window > 0.0 && front {
                self.met = true;
                self.window = 0.0;
                self.grace = self.grace.max(0.7);
                self.streak += 1;
                self.parries += 1;
                self.charge(2.0, fx);
                let at = self.eye() + self.aim() * 1.2;
                fx.push(Fx::Parry(at, Tone::Gold));
                did.push(Did::Hit { what: Mark::Keeper, harm: 4.0 * self.harm(), parried: true });
            } else {
                self.hurt(did, fx);
            }
        }
    }
}

/// Everything there is to strike: what, where, how big.
pub fn targets(hall: &Hall, now: f32) -> Vec<(Mark, Vec3, f32)> {
    let high = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    let mut out: Vec<_> = hall.foes.iter().filter(|f| now - f.born > 25.0).map(|f| (Mark::Light(f.id), high(f.at, 1.4), 0.75)).collect();
    if hall.stage == Stage::Keeper && hall.boss.there() {
        out.push((Mark::Keeper, high(hall.boss.place(now), 1.7), 1.35));
        out.extend(hall.boss.copies.iter().enumerate().map(|(i, c)| (Mark::Copy(i as u8), high(*c, 1.7), 1.2)));
    }
    out
}

/// Plays by itself: for tests, and to look at.
#[derive(Default)]
pub struct Bot {
    held: f32,
}

impl Bot {
    pub fn hands(&mut self, w: &Warden, hall: &Hall, steps: f32, dt: f32) -> Hands {
        let now = clock(hall.keeper, steps);
        let mut h = Hands { help: 0.6, ..default() };
        if w.down {
            return h;
        }
        let here = w.at.xz();
        self.held = (self.held - dt).max(0.0);
        // Where everything will be in a moment.
        let mut soonest: Option<(f32, Vec3, Tone)> = None;
        let mut push = Vec2::ZERO;
        for (s, p) in &w.flying {
            let next = s.place(s.age(now) + 4.0);
            let vel = (next - *p) / 4.0 * HZ;
            let off = p.xz() - here;
            let v = vel.xz();
            let near = -off.dot(v) / v.length_squared().max(1e-3);
            let miss = off + v * near.clamp(0.0, 2.0);
            if near > 0.0 && near < 1.2 && miss.length() < 1.0 && p.y < 3.0 {
                let t = ((off.length() - MIRROR) / v.length().max(0.1)).max(0.0);
                if soonest.is_none_or(|b| t < b.0) {
                    soonest = Some((t, *p, s.tone));
                }
            }
            if s.tone == Tone::Red && near < 0.9 && miss.length() < 1.6 {
                push -= miss.normalize_or(v.perp().normalize_or_zero()) / (0.3 + near.abs());
            }
        }
        for (p, _) in &w.pools {
            let off = here - *p;
            if off.length() < POOL + 0.8 {
                push += off.normalize_or(Vec2::X) * 3.0;
            }
        }
        for spot in &hall.boss.spots {
            let off = here - *spot;
            if hall.boss.state != State::Open && off.length() < 1.6 {
                push += off.normalize_or(Vec2::X) * 2.0;
            }
        }
        // Looks at what it wants to hit, or at what is about to hit it from elsewhere.
        let mark = targets(hall, now).into_iter().min_by(|a, b| a.1.distance(w.at).total_cmp(&b.1.distance(w.at)));
        let mut look = mark.map_or(Vec3::ZERO, |m| m.1);
        if let Some((t, p, _)) = soonest {
            let flat = (p.xz() - here).normalize_or(w.ahead());
            let to_mark = (look.xz() - here).normalize_or(w.ahead());
            if t < 0.35 && flat.angle_to(to_mark).abs() > 1.2 {
                look = Vec3::new(p.x, EYES, p.z);
            }
            // (What it presses for is where the shard will be when the window opens.)
            if t < 0.09 && w.window <= 0.0 && self.held <= 0.0 {
                h.parry = true;
                self.held = 0.1;
            }
        }
        if hall.boss.rushing(now) && hall.stage == Stage::Keeper {
            let boss = hall.boss.place(now);
            if boss.distance(here) < 4.6 && w.window <= 0.0 {
                h.parry = true;
            }
        }
        let to = look - w.eye();
        let yaw = (-to.x).atan2(-to.z);
        let pitch = to.y.atan2(to.xz().length());
        let turn = 9.0 * dt;
        h.look = Vec2::new(-oz_arcade::easel::turn(w.yaw, yaw).clamp(-turn, turn), (pitch - w.pitch).clamp(-turn, turn));
        // Keeps its distance, and steps out of the way.
        let away = look.xz() - here;
        let mut go = push;
        let good = 7.5;
        go += away.normalize_or_zero() * ((away.length() - good) * 0.3).clamp(-1.0, 1.0);
        go += away.normalize_or_zero().perp() * 0.25;
        go -= here * 0.02 * (here.length() - 9.0).max(0.0);
        let friend = hall.down.first().map(|d| d.1);
        if let Some(f) = friend {
            go = go * 0.4 + (f - here).normalize_or_zero();
        }
        go -= drag(hall, here, now) * 0.2;
        let (ahead, go) = (w.ahead(), go.clamp_length_max(1.0));
        h.step = Vec2::new(go.dot(Vec2::new(-ahead.y, ahead.x)), go.dot(ahead));
        h.flare = w.glint >= w.full() && w.flying.len() > 5;
        h.dash = soonest.is_some_and(|(t, _, tone)| t < 0.03 && tone == Tone::Red && w.window <= 0.0 && w.rest > 0.0) && w.dashes >= 1.0;
        h
    }
}

