//! One runner on the roofs: how fast, how far, how high. Every player's own computer runs their
//! own; the others only see where they are.

use crate::way::{AWNING, DEEP, GIRDER_TOP, Kind, Roof, UNDER, VENT, Way, What, dir, right};
use bevy::math::{Quat, Vec2, Vec3, Vec3Swizzles};
use oz_core::rng::Rng;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    f32::consts::{PI, TAU},
};

pub const TROT: f32 = 7.0;
pub const STRIDE: f32 = 11.5;
pub const MOST: f32 = 12.8;
/// A jump: how fast it leaves the roof, and what pulls it down while held, let go, and falling.
pub const JUMP: f32 = 6.5;
const HELD: f32 = 15.0;
const LET_GO: f32 = 38.0;
const FALLING: f32 = 22.0;
/// The awning throws this hard.
const THROW: f32 = 11.4;
pub const LAST: f32 = 1.5;
pub const ROW: u32 = 5;
const LATE: f32 = 0.12;
const EARLY: f32 = 0.14;
const HANDS: f32 = 1.3;
pub const TALL: f32 = 1.66;
/// How far from a wall he falls past it.
const OFF: f32 = 1.3;
pub const LOW: f32 = 0.72;
/// How long a fall takes, from below the ledge to being back up.
const BACK: f32 = 1.5;
const BODY: f32 = 0.3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub step: Vec2,
    pub look: Vec2,
    pub jump: bool,
    pub jumping: bool,
    pub slide: bool,
    pub back: bool,
    /// He runs, and finds his own way.
    pub himself: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    Step,
    Hop,
    /// A last step: how many in a row, and what it paid.
    Last(u32, u32),
    Grip,
    Caught,
    /// How hard, 0..1.
    Land(f32),
    Roll,
    Slide,
    Bump,
    Throw,
    Crack,
    Fall,
    Up,
    /// The row is broken.
    Lost,
    Door,
}

#[derive(Clone, Debug)]
pub struct Runner {
    pub at: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub pace: f32,
    /// The roof under him, and the last one there was.
    pub on: Option<u16>,
    pub last: u16,
    pub air: f32,
    want: f32,
    held: f32,
    rising: bool,
    pub sliding: bool,
    pub slid: f32,
    pub row: u32,
    pub best: u32,
    pub grip: bool,
    pub points: u32,
    pub lasts: u32,
    pub falls: u32,
    pub worn: HashMap<u16, f32>,
    /// Pulling himself up: how long yet, from where, to where.
    pub hang: Option<(f32, Vec3, Vec3)>,
    pub fallen: Option<f32>,
    pub done: Option<f32>,
    /// He left the last roof well.
    well: bool,
    left: bool,
    pub stride: f32,
    high: f32,
}

/// What others see of him.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Pose {
    pub at: Vec3,
    pub yaw: f32,
    pub pace: f32,
    pub stride: f32,
    /// 0 running, 1 in the air, 2 sliding, 3 hanging, 4 falling, 5 at work.
    pub does: u8,
    pub s: f32,
}

impl oz_arcade::room::Blend for Pose {
    fn blend(&self, to: &Self, k: f32) -> Self {
        // (Back up on a roof is a cut, not a flight.)
        if self.at.distance(to.at) > 6.0 {
            return *to;
        }
        Self {
            at: self.at.lerp(to.at, k),
            yaw: self.yaw + oz_arcade::easel::turn(self.yaw, to.yaw) * k,
            pace: self.pace + (to.pace - self.pace) * k,
            stride: self.stride + (to.stride - self.stride) * k,
            does: if k < 0.5 { self.does } else { to.does },
            s: self.s + (to.s - self.s) * k,
        }
    }
}

impl Runner {
    pub fn new(way: &Way, seat: u8) -> Self {
        let home = &way.roofs[0];
        let x = ((seat as f32 + 1.0) * 0.5).floor() * if seat.is_multiple_of(2) { -1.5 } else { 1.5 };
        let p = home.world(Vec2::new(x, -6.0));
        Self {
            at: Vec3::new(p.x, home.at.y, p.y), vel: Vec3::ZERO, yaw: home.yaw, pitch: 0.0, pace: TROT, on: Some(0), last: 0, air: 0.0, want: 0.0, held: 0.0, rising: false, sliding: false, slid: 0.0,
            row: 0, best: 0, grip: false, points: 0, lasts: 0, falls: 0, worn: HashMap::new(), hang: None, fallen: None, done: None, well: true, left: false, stride: 0.0, high: home.at.y,
        }
    }

    pub fn eye(&self) -> f32 {
        if self.sliding { LOW } else { TALL }
    }
    pub fn top(&self, way: &Way, id: u16, t: f32) -> f32 {
        way.roofs[id as usize].top(t, self.worn.get(&id).copied().unwrap_or(0.0))
    }
    /// Metres of the way behind him.
    pub fn s(&self, way: &Way) -> f32 {
        let r = &way.roofs[self.last as usize];
        let l = r.local(self.at.xz());
        if r.corner {
            // Round the corner: what is behind him is what was, less what is left to the way out.
            let left = r.next.first().map_or(0.0, |n| (n.1 - self.at.xz()).dot(dir(n.2)));
            return r.s + r.half.y * 2.0 - left.min(r.half.y * 2.0);
        }
        r.s + (l.y + r.half.y).max(0.0)
    }
    pub fn pose(&self, way: &Way) -> Pose {
        let does = if self.done.is_some() { 5 } else if self.fallen.is_some() { 4 } else if self.hang.is_some() { 3 } else if self.on.is_none() { 1 } else if self.sliding { 2 } else { 0 };
        Pose { at: self.at, yaw: self.yaw, pace: self.vel.xz().length(), stride: self.stride, does, s: self.s(way) }
    }

    /// Which roof comes next, for somebody who wants to go this way, and where to aim.
    pub fn aim(&self, way: &Way, lean: f32) -> (u16, Vec2) {
        let here = &way.roofs[self.last as usize];
        let me = self.at.xz();
        let Some(best) = here.next.iter().max_by(|a, b| {
            let side = |n: &(u16, Vec2, f32)| {
                let to = &way.roofs[n.0 as usize];
                lean * (to.at.xz() - me).dot(right(self.yaw)) - to.low as u8 as f32
            };
            side(a).total_cmp(&side(b))
        }) else {
            return (self.last, here.world(Vec2::new(0.0, here.half.y + 2.0)));
        };
        let to = &way.roofs[best.0 as usize];
        let ahead = (best.1 - me).dot(dir(best.2));
        let aim = if here.has(me, 0.3) && ahead > 2.2 {
            // First to where the way leaves this roof, in time to look down it.
            best.1 - dir(best.2) * (ahead - 3.4).clamp(0.0, 2.0)
        } else {
            to.world(Vec2::new(to.local(me).x.clamp(-to.half.x * 0.5, to.half.x * 0.5), (-to.half.y + 2.5).min(0.0)))
        };
        (best.0, aim)
    }

    pub fn step(&mut self, hands: &Hands, way: &Way, t: f32, dt: f32) -> Vec<Fx> {
        let mut fx = Vec::new();
        self.pitch = (self.pitch + hands.look.y).clamp(-1.35, 1.35);
        self.yaw = (self.yaw - hands.look.x + PI).rem_euclid(TAU) - PI;
        if hands.jump {
            self.want = EARLY;
        }
        let mut left = dt;
        while left > 1e-5 {
            let h = left.min(1.0 / 120.0);
            self.tick(hands, way, t - left + h, h, &mut fx);
            left -= h;
        }
        fx
    }

    fn tick(&mut self, hands: &Hands, way: &Way, t: f32, h: f32, fx: &mut Vec<Fx>) {
        self.want -= h;
        for (id, w) in &mut self.worn {
            // A loose ledge goes on falling; a slab comes back up.
            match way.roofs[*id as usize].kind {
                Kind::Loose => *w += h,
                _ if self.on != Some(*id) => *w = (*w - h * 0.5).max(0.0),
                _ => {}
            }
        }
        if self.done.is_some() {
            self.vel *= 1.0 - (h * 4.0).min(1.0);
            self.vel.y = 0.0;
            return;
        }
        if let Some(gone) = &mut self.fallen {
            *gone += h;
            self.vel.y = (self.vel.y - FALLING * h).max(-42.0);
            self.at += self.vel * h;
            // Off the wall of whatever he did not reach.
            for r in way.roofs.iter().skip(self.last.saturating_sub(2) as usize).take(8) {
                if r.kind == Kind::Roof && self.at.y < r.at.y - 0.1 && r.has(self.at.xz(), OFF) {
                    let l = r.local(self.at.xz());
                    let deep = r.half + OFF - l.abs();
                    let back = if deep.x < deep.y { Vec2::new(l.x.signum() * deep.x, 0.0) } else { Vec2::new(0.0, l.y.signum() * deep.y) };
                    let p = r.world(l + back);
                    (self.at.x, self.at.z) = (p.x, p.y);
                    (self.vel.x, self.vel.z) = (0.0, 0.0);
                }
            }
            if *gone > BACK {
                self.up_again(way, t);
                fx.push(Fx::Up);
            }
            return;
        }
        if hands.back && self.last > 0 {
            self.fall(fx);
            return;
        }
        if let Some((left, from, to)) = &mut self.hang {
            *left -= h;
            let k = 1.0 - (*left / 0.42).clamp(0.0, 1.0);
            // Up first, then over.
            self.at = Vec3::new(from.x + (to.x - from.x) * (k * 2.0 - 1.0).max(0.0), from.y + (to.y - from.y) * (k * 1.5).min(1.0), from.z + (to.z - from.z) * (k * 2.0 - 1.0).max(0.0));
            if *left <= 0.0 {
                self.hang = None;
                self.vel = Vec3::new(0.0, -0.1, 0.0) + self.flat(dir(self.yaw)) * TROT;
                self.pace = self.pace.min(8.5);
            }
            return;
        }
        self.run(hands, way, h, fx);
        self.jump(hands, way, t, h, fx);
        self.move_on(way, t, h, fx);
    }

    fn flat(&self, v: Vec2) -> Vec3 {
        Vec3::new(v.x, 0.0, v.y)
    }

    fn run(&mut self, hands: &Hands, way: &Way, h: f32, fx: &mut Vec<Fx>) {
        let mut step = hands.step.clamp_length_max(1.0);
        if hands.himself {
            let (_, aim) = self.aim(way, hands.step.x);
            let d = aim - self.at.xz();
            if d.length_squared() > 0.3 {
                let want = (-d.x).atan2(-d.y);
                self.yaw += oz_arcade::easel::turn(self.yaw, want) * (h * 7.0).min(1.0);
            }
            step = Vec2::Y;
        }
        let wish = dir(self.yaw) * step.y + right(self.yaw) * step.x;
        let flat = self.vel.xz();
        let speed = flat.length();
        let forward = step.y > 0.3;
        if self.on.is_some() {
            // Down: on purpose, or because something hangs over him.
            let under = self.under(way);
            let down = (hands.slide && (self.sliding || speed > 3.0)) || (self.sliding && under);
            if down && !self.sliding {
                self.slid = 0.0;
                fx.push(Fx::Slide);
                if self.girder_ahead(way).is_some_and(|d| d < LAST + 0.7) {
                    self.last_step(fx);
                }
            }
            self.sliding = down;
        }
        if self.sliding && self.on.is_some() {
            self.slid += h;
            // Down there speed is kept a while, and turning is hard.
            let slow = if self.slid > 0.8 { 7.0 } else { 0.8 };
            let speed = (speed - slow * h).max(2.5);
            let way = flat.normalize_or(dir(self.yaw)).lerp(wish.normalize_or(dir(self.yaw)), h * 2.5).normalize_or_zero();
            self.set_flat(way * speed);
            self.pace = self.pace.min(speed.max(TROT));
            return;
        }
        if self.on.is_some() {
            if forward && speed > self.pace * 0.8 {
                let up = if self.pace < 9.5 { 1.0 } else { 0.4 };
                if self.pace < STRIDE {
                    self.pace = (self.pace + up * h).min(STRIDE);
                } else {
                    self.pace = (self.pace - 0.45 * h).max(STRIDE);
                }
            } else if speed < 4.0 {
                self.pace = TROT;
            }
            let most = if forward { self.pace } else { self.pace.min(6.0) };
            let target = wish * most;
            // Quick off the mark and quick to stop, but fast legs turn in a wider bow.
            let grip = if wish == Vec2::ZERO { 38.0 } else { 62.0 };
            let change = target - flat;
            self.set_flat(flat + change.clamp_length_max(grip * h));
        } else if wish != Vec2::ZERO {
            // In the air: a little to each side, and hardly any faster.
            let next = flat + wish * 13.0 * h;
            self.set_flat(next.clamp_length_max(speed.max(4.5)));
        }
        self.stride += self.vel.xz().length() * h;
    }

    fn set_flat(&mut self, v: Vec2) {
        (self.vel.x, self.vel.z) = (v.x, v.y);
    }

    fn under(&self, way: &Way) -> bool {
        let r = &way.roofs[self.last as usize];
        let l = r.local(self.at.xz());
        r.things.iter().any(|(w, z)| *w == What::Girder && (l.y - z).abs() < DEEP + BODY + 0.1)
    }
    fn girder_ahead(&self, way: &Way) -> Option<f32> {
        let r = &way.roofs[self.last as usize];
        let l = r.local(self.at.xz());
        r.thing(What::Girder).map(|z| z - DEEP - l.y).filter(|d| *d > 0.0)
    }

    fn last_step(&mut self, fx: &mut Vec<Fx>) {
        self.row += 1;
        self.lasts += 1;
        self.best = self.best.max(self.row);
        let paid = 50 * self.row.min(10);
        self.points += paid;
        self.pace = (self.pace + 0.7).min(MOST);
        self.well = true;
        fx.push(Fx::Last(self.row, paid));
        if self.row.is_multiple_of(ROW) && !self.grip {
            self.grip = true;
            fx.push(Fx::Grip);
        }
    }

    fn jump(&mut self, hands: &Hands, way: &Way, _t: f32, h: f32, fx: &mut Vec<Fx>) {
        let can = self.on.is_some() || (self.air < LATE && !self.left);
        if self.want > 0.0 && can && !(self.sliding && self.under(way)) {
            let r = &way.roofs[self.last as usize];
            let p = self.at.xz();
            let going = self.vel.xz().normalize_or(dir(self.yaw));
            let edge = if self.on.is_none() { 0.0 } else { r.edge(p, going) };
            let vent = r.thing(What::Vent).map(|z| z - DEEP - r.local(p).y).filter(|d| *d > 0.0);
            let near = |d: f32| d <= LAST + 0.15;
            self.well = vent.is_some_and(near) || near(edge);
            if self.well && self.vel.xz().length() > 4.0 {
                self.last_step(fx);
            }
            self.vel.y = JUMP;
            (self.on, self.want, self.held, self.rising, self.left, self.sliding) = (None, 0.0, 0.0, true, true, false);
            self.air = 0.0;
            // A jump goes at the pace he has, not at what a turn left of it.
            let v = self.vel.xz();
            if v.length() > 3.0 {
                self.set_flat(v.normalize_or_zero() * v.length().max(self.pace * 0.96).min(MOST));
            }
            fx.push(Fx::Hop);
        }
        if self.on.is_none() {
            self.air += h;
            self.held += h;
            let pull = if self.vel.y <= 0.0 {
                self.rising = false;
                FALLING
            } else if self.rising && (hands.jumping || self.held < 0.07) {
                HELD
            } else {
                self.rising = false;
                LET_GO
            };
            self.vel.y = (self.vel.y - pull * h).max(-42.0);
        }
    }

    /// The floor under a point: a roof, or a vent he is on top of.
    fn floor(&self, way: &Way, id: u16, p: Vec2, feet: f32, t: f32) -> Option<f32> {
        let r = &way.roofs[id as usize];
        if !r.has(p, 0.12) {
            return None;
        }
        let top = self.top(way, id, t);
        if r.kind == Kind::Loose && top < r.at.y - 0.6 {
            return None;
        }
        let y = r.local(p).y;
        let vent = r.things.iter().any(|(w, z)| *w == What::Vent && (y - z).abs() < DEEP + 0.1);
        Some(if vent && feet > top + 0.42 { top + VENT } else { top })
    }

    fn near(&self, way: &Way) -> std::ops::Range<u16> {
        self.last.saturating_sub(4)..(self.last + 9).min(way.roofs.len() as u16)
    }

    fn move_on(&mut self, way: &Way, t: f32, h: f32, fx: &mut Vec<Fx>) {
        let was = self.at;
        self.at += self.vel * h;
        self.high = self.high.max(self.at.y);
        // Walls: a roof higher than his feet, a vent, a girder.
        for id in self.near(way) {
            let r = &way.roofs[id as usize];
            let top = self.top(way, id, t);
            let p = self.at.xz();
            if !r.has(p, BODY) || (r.kind == Kind::Loose && top < r.at.y - 0.6) {
                continue;
            }
            if self.at.y < top - 0.34 && self.on != Some(id) && self.at.y > top - 26.0 {
                let from = was.xz();
                // (Coming from below or beside; a ledge just missed can be caught.)
                if self.grip && self.at.y > top - HANDS && self.vel.y < 2.0 {
                    let way_in = (r.at.xz() - from).normalize_or_zero();
                    let mut to = p;
                    for _ in 0..12 {
                        if r.has(to, -0.6) || r.has(to, -r.half.min_element() * 0.8) {
                            break;
                        }
                        to += way_in * 0.2;
                    }
                    self.grip = false;
                    self.hang = Some((0.42, Vec3::new(from.x, top - 1.1, from.y), Vec3::new(to.x, top + 0.02, to.y)));
                    (self.on, self.last, self.vel, self.high) = (None, id, Vec3::ZERO, top);
                    fx.push(Fx::Caught);
                    return;
                }
                let l = r.local(from);
                let out = (l.abs() - r.half - BODY).max(Vec2::splat(-1.0));
                let mut to = r.local(p);
                let mut v = Vec2::new(self.vel.xz().dot(right(r.yaw)), self.vel.xz().dot(dir(r.yaw)));
                let hard = v.length();
                if out.x > out.y {
                    to.x = (r.half.x + BODY + 0.01) * l.x.signum();
                    v.x = 0.0;
                } else {
                    to.y = (r.half.y + BODY + 0.01) * l.y.signum();
                    v.y = 0.0;
                }
                let p = r.world(to);
                (self.at.x, self.at.z) = (p.x, p.y);
                self.set_flat(right(r.yaw) * v.x + dir(r.yaw) * v.y);
                if hard > 4.0 && v.length() < hard * 0.7 {
                    self.pace = TROT;
                    fx.push(Fx::Bump);
                }
                continue;
            }
            let l = r.local(p);
            let feet = self.at.y - top;
            let head = feet + if self.sliding { 0.92 } else { 1.78 };
            for (what, z) in &r.things {
                let solid = match what {
                    What::Vent => feet < 0.42,
                    What::Girder => head > UNDER && feet < GIRDER_TOP,
                    _ => false,
                };
                let deep = DEEP + BODY;
                if solid && (l.y - z).abs() < deep && l.x.abs() < r.half.x + 0.2 {
                    let side = (r.local(was.xz()).y - z).signum();
                    let to = r.world(Vec2::new(l.x, z + side * (deep + 0.01)));
                    (self.at.x, self.at.z) = (to.x, to.y);
                    let v = self.vel.xz();
                    let into = v.dot(dir(r.yaw));
                    if into * side < 0.0 {
                        self.set_flat(v - dir(r.yaw) * into * 1.25);
                        if into.abs() > 3.0 {
                            self.pace = TROT;
                            self.lose(fx);
                            fx.push(Fx::Bump);
                        }
                    }
                }
            }
        }
        // Floors.
        let p = self.at.xz();
        if let Some(on) = self.on {
            match self.floor(way, on, p, self.at.y + 0.1, t) {
                Some(y) if self.at.y - y < 0.5 => self.at.y = y,
                _ => {
                    // Off the edge without a jump. (One still counts for a moment.)
                    (self.on, self.air, self.left, self.high, self.sliding) = (None, 0.0, false, self.at.y, false);
                    self.vel.y = 0.0;
                    self.well = false;
                }
            }
        }
        if self.on.is_none() && self.vel.y <= 0.0 {
            for id in self.near(way) {
                let Some(y) = self.floor(way, id, p, was.y, t) else { continue };
                if self.at.y <= y && was.y >= y - 0.36 {
                    self.land(way, id, y, t, fx);
                    break;
                }
            }
        }
        if let Some(on) = self.on {
            let r = &way.roofs[on as usize];
            if r.kind != Kind::Roof && !matches!(r.kind, Kind::Cradle(_)) {
                let w = self.worn.entry(on).or_insert(0.0);
                if *w == 0.0 && r.kind == Kind::Loose {
                    fx.push(Fx::Crack);
                }
                *w += if r.kind == Kind::Slab { h } else { 1e-4 };
            }
            let l = r.local(self.at.xz());
            if r.thing(What::Awning).is_some_and(|z| (l.y - z).abs() < AWNING) && self.vel.xz().dot(dir(r.yaw)) > 2.0 {
                self.vel.y = THROW;
                self.pace = self.pace.max(10.6);
                let flat = self.vel.xz().normalize_or_zero() * self.pace.max(self.vel.xz().length());
                self.set_flat(flat);
                (self.on, self.air, self.left, self.held, self.rising, self.well, self.sliding) = (None, 0.0, true, -9.0, true, true, false);
                fx.push(Fx::Throw);
            }
            if r.thing(What::Door).is_some_and(|z| l.y > z - 1.3) {
                self.done = Some(t);
                fx.push(Fx::Door);
            }
        }
        // Lost: well below where he was and where he could be.
        let floor = way.roofs[self.last as usize].next.iter().map(|n| way.roofs[n.0 as usize].at.y).fold(way.roofs[self.last as usize].at.y, f32::min);
        if self.on.is_none() && self.at.y < floor - 5.0 {
            self.fall(fx);
        }
    }

    fn land(&mut self, way: &Way, id: u16, y: f32, _t: f32, fx: &mut Vec<Fx>) {
        self.at.y = y;
        let drop = self.high - y;
        self.vel.y = 0.0;
        (self.on, self.high, self.left) = (Some(id), y, false);
        if id != self.last {
            if !self.well {
                self.lose(fx);
            }
            self.last = id;
        }
        let _ = way;
        fx.push(Fx::Land((drop / 6.0).clamp(0.0, 1.0)));
        if drop > 4.6 {
            // Rolling saves the speed; standing up straight does not.
            if self.sliding || self.want > 0.0 {
                fx.push(Fx::Roll);
            } else {
                self.pace = (self.pace - 2.5).max(TROT);
                let v = self.vel.xz();
                self.set_flat(v.clamp_length_max(self.pace));
            }
        }
    }

    fn lose(&mut self, fx: &mut Vec<Fx>) {
        if self.row > 0 {
            self.row = 0;
            fx.push(Fx::Lost);
        }
    }

    fn fall(&mut self, fx: &mut Vec<Fx>) {
        self.falls += 1;
        self.lose(fx);
        self.fallen = Some(0.0);
        self.on = None;
        fx.push(Fx::Fall);
    }

    /// Back on the last roof he stood on.
    fn up_again(&mut self, way: &Way, t: f32) {
        let r: &Roof = &way.roofs[self.last as usize];
        self.worn.remove(&self.last);
        for (n, ..) in &r.next {
            self.worn.remove(n);
        }
        let z = if self.last == 0 { -4.0 } else { (-r.half.y + 1.2).min(0.0) };
        let p = r.world(Vec2::new(0.0, z));
        self.at = Vec3::new(p.x, self.top(way, self.last, t), p.y);
        (self.vel, self.pace, self.on, self.fallen, self.high, self.well, self.sliding, self.air) = (Vec3::ZERO, TROT, Some(self.last), None, self.at.y, true, false, 0.0);
        self.pitch = 0.0;
        self.yaw = r.next.first().map_or(r.yaw, |n| {
            let d = n.1 - p;
            (-d.x).atan2(-d.y)
        });
    }

    pub fn look(&self) -> Quat {
        Quat::from_euler(bevy::math::EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }
}

/// A runner with a program for a brain.
#[derive(Clone, Debug)]
pub struct Bot {
    rng: Rng,
    hold: bool,
    margin: f32,
    lean: f32,
    roof: u16,
}

impl Bot {
    pub fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed), hold: false, margin: 0.4, lean: 0.0, roof: u16::MAX }
    }

    pub fn hands(&mut self, me: &Runner, way: &Way, t: f32) -> Hands {
        let mut hands = Hands { himself: true, ..Default::default() };
        if me.last != self.roof {
            self.roof = me.last;
            self.margin = self.rng.range(0.15, 0.9);
            self.lean = self.rng.range(-1.0, 1.0);
        }
        hands.step.x = self.lean;
        let r = &way.roofs[me.last as usize];
        let (next, _) = me.aim(way, self.lean);
        let to = &way.roofs[next as usize];
        let p = me.at.xz();
        let v = me.vel.xz();
        let going = v.normalize_or(dir(me.yaw));
        let speed = v.length();
        let y = r.local(p).y;
        if me.on.is_none() {
            // Let go as soon as it would do.
            if self.hold && me.vel.y > 0.0 && !r.has(p, 0.0) {
                let rise = me.vel.y / LET_GO;
                let high = me.at.y + me.vel.y * rise * 0.5 - me.top(way, next, t + 0.6);
                let far = speed * (rise + (2.0 * high.max(0.0) / FALLING).sqrt());
                self.hold = high < 0.15 || !to.has(p + going * (far - 1.3), 0.0);
            }
            hands.jumping = self.hold;
            return hands;
        }
        let ahead = |what: What| r.thing(what).map(|z| z - DEEP - y).filter(|d| *d > -2.0 * DEEP - BODY);
        hands.slide = ahead(What::Girder).is_some_and(|d| d < 2.0);
        if ahead(What::Vent).is_some_and(|d| d > 0.0 && d < 1.0 + speed * 0.02) {
            (hands.jump, self.hold) = (true, false);
            return hands;
        }
        if r.next.is_empty() || hands.slide || ahead(What::Awning).is_some() {
            return hands;
        }
        let edge = r.edge(p, going);
        // (Only when he looks at where he is going: on a corner the near edge is not the way out.)
        let across = to.local(p + going * (edge + 0.2));
        let facing = going.dot((to.at.xz() - p).normalize_or_zero()) > 0.6 || across.y > -to.half.y - 7.0;
        if edge < self.margin + speed * 0.017 && facing {
            let gap = (0..200).map(|k| k as f32 * 0.05).find(|k| to.has(p + going * (edge + k), 0.0)).unwrap_or(9.0) + edge;
            let up = me.top(way, next, t + 0.5) - me.at.y;
            hands.jump = true;
            self.hold = gap > 2.6 || up > 0.1 || matches!(to.kind, Kind::Cradle(_));
            hands.jumping = self.hold;
        }
        hands
    }
}
