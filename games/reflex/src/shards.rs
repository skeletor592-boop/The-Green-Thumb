//! What flies. The host sends one [`Beat`] - who, which voice, from where, at whom - and every
//! machine makes the same shards of it. Where a shard is at any moment is worked out from its
//! age alone, so nobody has to be told.

use crate::plays::{From, Hue, Move, Shape, Towards, Voice, Way, plays};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

/// One unit of the book in metres, and the steps in a second.
pub const PX: f32 = 0.15;
pub const HZ: f32 = 60.0;
/// The hall is round.
pub const HALL: f32 = 18.0;
/// How far a shard reaches, and the height most fly at. Low ones can be jumped over.
pub const REACH: f32 = 0.3;
pub const CHEST: f32 = 1.25;
pub const LOW: f32 = 0.5;
const BOLT: f32 = 1.15 * PX;
const BEHIND: f32 = 0.13;
const GOLDEN: f32 = 0.618_034;
const LIFE: f32 = 620.0;
const FASTEST: f32 = 2.6 * PX;
const SWAY: f32 = 5.6 * PX;
const SWAY_PACE: f32 = 0.16;
const DROP_FROM: f32 = 12.0;
pub const POOL_LIFE: f32 = 320.0;
pub const POOL: f32 = 1.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tone {
    /// Four points: the mirror sends it back.
    Gold,
    /// Round: it goes through a ward.
    Red,
}

/// How a shard flies besides straight on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flight {
    Straight,
    Sway,
    Curl(f32),
    /// Off the wall once: when, where, and which way then.
    Rebound(f32, Vec2, Vec2),
    /// Bursts at this age.
    Fuse(f32),
    /// Turns back at this age.
    Back(f32),
    /// Stops at this age for so long.
    Hang(f32, f32),
    /// And then goes for somebody. None yet: it waits for the word.
    Thaw(f32, f32, Option<Vec2>),
    Gather(f32),
    /// Falls onto its mark.
    Drop,
}

#[derive(Clone, Debug)]
pub struct Shard {
    /// Beat, number in it, and which piece of a burst.
    pub id: u64,
    /// Its age zero, on the hall's own clock.
    pub born: f32,
    pub at: Vec2,
    pub vel: Vec2,
    pub high: f32,
    pub tone: Tone,
    pub flight: Flight,
    /// Not from a keeper but from one of the lesser lights.
    pub lesser: bool,
    /// From this age on it goes backwards.
    pub turned: Option<f32>,
}

impl Shard {
    pub fn age(&self, now: f32) -> f32 {
        let age = now - self.born;
        match self.turned {
            Some(at) if age > at => 2.0 * at - age,
            _ => age,
        }
    }

    /// Where it is at this age.
    pub fn place(&self, t: f32) -> Vec3 {
        let (p, v, t) = (self.at, self.vel, t.max(0.0));
        let flat = match self.flight {
            Flight::Straight | Flight::Fuse(_) => p + v * t,
            Flight::Sway => p + v * t + v.perp().normalize_or_zero() * SWAY * (SWAY_PACE * t).sin(),
            Flight::Curl(w) => {
                let (a, s) = (v.y.atan2(v.x), v.length() / w);
                p + Vec2::new((a + w * t).sin() - a.sin(), a.cos() - (a + w * t).cos()) * s
            }
            Flight::Rebound(at, from, way) => if t < at { p + v * t } else { from + way * (t - at) },
            Flight::Back(at) => p + v * if t < at { t } else { 2.0 * at - t },
            Flight::Hang(at, wait) => p + v * if t < at { t } else { at + (t - at - wait).max(0.0) },
            Flight::Thaw(at, wait, to) => {
                let stop = p + v * t.min(at);
                match to {
                    Some(to) if t > at + wait => stop + (to - stop).normalize_or(Vec2::Y) * v.length() * (t - at - wait),
                    _ => stop,
                }
            }
            Flight::Gather(g) => {
                let (s, ln) = (v.length().max(1e-4), g.ln());
                let full = ((FASTEST / s).ln() / ln).max(0.0);
                let far = |t: f32| s * ((g.powf(t)) - 1.0) / ln;
                p + v / s * if t < full { far(t) } else { far(full) + FASTEST.max(s) * (t - full) }
            }
            Flight::Drop => return Vec3::new(p.x, DROP_FROM - v.x * t, p.y),
        };
        Vec3::new(flat.x, self.high, flat.y)
    }

    pub fn done(&self, now: f32) -> bool {
        let t = self.age(now);
        if now - self.born > LIFE || (self.turned.is_some() && t <= 0.0) {
            return true;
        }
        let far = t > 30.0 && { let p = self.place(t); p.xz().length() > HALL + 9.0 };
        match self.flight {
            Flight::Fuse(at) => t >= at,
            Flight::Drop => self.place(t).y <= 0.1,
            Flight::Rebound(at, ..) => t > at && far,
            Flight::Back(at) => t > 2.0 * at + 200.0 || (t > at && far),
            _ => far,
        }
    }

    /// What comes of it when it ends by itself.
    pub fn leaves(&self) -> Vec<Shard> {
        let piece = |n: u64, at: Vec2, born: f32, angle: f32, speed: f32, tone: Tone| Shard { id: self.id | (n + 1), born, at, vel: Vec2::from_angle(angle) * speed, high: self.high, tone, flight: Flight::Straight, lesser: self.lesser, turned: None };
        match self.flight {
            Flight::Fuse(at) => {
                let p = self.place(at).xz();
                (0..6).map(|n| piece(n, p, self.born + at, self.vel.to_angle() + n as f32 * TAU / 6.0, BOLT * 0.75, Tone::Red)).collect()
            }
            Flight::Drop => (0..4).map(|n| Shard { high: CHEST * 0.8, ..piece(n, self.at, self.born + DROP_FROM / self.vel.x.max(0.01), n as f32 * TAU / 4.0 + 0.4, BOLT * 0.62, Tone::Gold) }).collect(),
            _ => Vec::new(),
        }
    }
}

/// Lesser lights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Light {
    /// One gold one, at you.
    Lamp,
    /// Red and gold in turn.
    Ember,
    /// A fan of both.
    Prism,
    /// Comes itself, and sheds gold.
    Wisp,
    /// Two arms going round.
    Spinner,
    /// A ring that stops, and then comes.
    Seed,
}

impl Light {
    pub const ALL: [Light; 6] = [Light::Lamp, Light::Ember, Light::Prism, Light::Wisp, Light::Spinner, Light::Seed];

    pub fn name(self) -> &'static str {
        ["LAMP", "EMBER", "PRISM", "WISP", "SPINNER", "SEED"][self as usize]
    }
    pub fn about(self) -> &'static str {
        ["ONE GOLD SHARD, AT YOU", "RED AND GOLD IN TURN", "GOLD BETWEEN TWO REDS", "COMES AT YOU, SHEDDING GOLD", "TWO ARMS GOING ROUND", "ITS RING STOPS, AND THEN COMES FOR YOU"][self as usize]
    }
    pub fn life(self) -> f32 {
        [3.0, 4.0, 5.0, 2.0, 5.0, 5.0][self as usize]
    }
    /// Steps between two throws.
    pub fn every(self) -> f32 {
        [105.0, 84.0, 120.0, 90.0, 10.0, 170.0][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Who {
    /// Keeper, phase, move and voice, by number.
    Keeper(u8, u8, u8, u8),
    Light(Light),
}

/// One beat of one voice, as it goes over the line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beat {
    pub n: u32,
    /// On the hall's own clock.
    pub at: f32,
    pub who: Who,
    pub beat: u16,
    pub from: Vec<Vec2>,
    /// Where the one it is meant for is, and was as the move began.
    pub to: Vec2,
    pub held: Vec2,
    /// Angle from the keeper to them then; walls stand by it too.
    pub door: f32,
    /// Everything this much quicker, and thicker.
    pub pace: f32,
    pub thick: f32,
}

pub fn move_of(k: u8, p: u8, m: u8) -> Option<&'static Move> {
    plays().get(k as usize)?.phases.get(p as usize)?.moves.get(m as usize)
}

/// The shards of a beat.
pub fn shoot(b: &Beat) -> Vec<Shard> {
    let mut out = Vec::new();
    match b.who {
        Who::Light(kind) => light(b, kind, &mut out),
        Who::Keeper(k, p, m, v) => {
            let Some(voice) = move_of(k, p, m).and_then(|m| m.voices.get(v as usize)) else { return out };
            let voice = &if b.thick > 1.0 { voice.thicker(b.thick) } else { *voice };
            let speed = BOLT * b.pace * (voice.speed + voice.gain * b.beat as f32);
            match (voice.shape, voice.from) {
                (_, From::Drops) => out.extend(b.from.iter().map(|at| Shard { id: 0, born: 0.0, at: *at, vel: Vec2::new(speed * 1.3, 0.0), high: 0.0, tone: Tone::Red, flight: Flight::Drop, lesser: false, turned: None })),
                (Shape::Row(gap), _) => row(b, voice, gap * PX, speed, &mut out),
                (Shape::Rain(n), _) => {
                    for drop in 0..n {
                        let number = b.beat * n + drop;
                        let at = ((number as f32 * GOLDEN).fract() * 2.0 - 1.0) * HALL;
                        let tone = tone(voice, b.beat, number, 9.0);
                        let (from, angle) = wall(b, voice, at);
                        out.push(shot(voice, from, angle + voice.tilt, speed, tone));
                    }
                }
                _ => b.from.iter().for_each(|from| bloom(b, voice, *from, speed, &mut out)),
            }
        }
    }
    // None is born on top of whoever it is for.
    out.retain(|s| s.tone == Tone::Gold || s.flight == Flight::Drop || s.at.distance(b.to) > 1.8);
    for (i, s) in out.iter_mut().enumerate() {
        s.id = (b.n as u64) << 20 | (i as u64) << 4;
        s.born = b.at;
    }
    out
}

fn tone(v: &Voice, beat: u16, shot: u16, off: f32) -> Tone {
    let gold = match v.hue {
        Hue::Gold => true,
        Hue::Red => false,
        Hue::Door(half) => off <= half,
        Hue::Turns => beat.is_multiple_of(2),
        Hue::Nth(n) => shot.is_multiple_of(n.max(1)),
    };
    if gold { Tone::Gold } else { Tone::Red }
}

fn shot(v: &Voice, at: Vec2, angle: f32, speed: f32, tone: Tone) -> Shard {
    let vel = Vec2::from_angle(angle) * speed;
    let flight = match v.way {
        Way::Straight => Flight::Straight,
        Way::Sway => Flight::Sway,
        Way::Curl(w) => Flight::Curl(w),
        Way::Gather(g) => Flight::Gather(g),
        Way::Fuse(t) => Flight::Fuse(t),
        Way::Back(t) => Flight::Back(t),
        Way::Hang(t, w) => Flight::Hang(t, w),
        Way::Thaw(t, w) => Flight::Thaw(t, w, None),
        Way::Rebound => {
            // When it leaves the round hall: |at + vel t| = r, the later of the two.
            let r = HALL - 0.3;
            let (a, h, c) = (vel.length_squared().max(1e-6), at.dot(vel), at.length_squared() - r * r);
            let root = (h * h - a * c).max(0.0).sqrt();
            let t = ((-h + root) / a).max(0.0);
            let hit = at + vel * t;
            let n = -hit.normalize_or(Vec2::Y);
            Flight::Rebound(t, hit, vel - 2.0 * vel.dot(n) * n)
        }
    };
    let low = matches!(v.from, From::Floor | From::Trail);
    Shard { id: 0, born: 0.0, at, vel, high: if low { LOW } else { CHEST }, tone, flight, lesser: false, turned: None }
}

/// How far two angles are apart.
fn apart(a: f32, b: f32) -> f32 {
    ((a - b + PI).rem_euclid(TAU) - PI).abs()
}

fn bloom(b: &Beat, v: &Voice, from: Vec2, speed: f32, out: &mut Vec<Shard>) {
    let at_them = (b.to - from).to_angle();
    let ahead = match v.towards {
        Towards::Aimed => at_them,
        Towards::Held => (b.held - from).to_angle(),
        Towards::Spin => b.door,
    };
    let turned = v.tilt + v.turn * b.beat as f32;
    let (count, step, long, first) = match v.shape {
        Shape::Ring(n) => (n, TAU / n.max(1) as f32, 1, 0.0),
        Shape::Spokes(n, long) => (n, TAU / n.max(1) as f32, long, 0.0),
        Shape::Fan(n, step) => (n, step, 1, -(n.saturating_sub(1) as f32) * 0.5 * step),
        _ => return,
    };
    // The way out moves on from where it first was, so it can be known.
    let way_out = if v.slide == 0.0 { at_them } else { b.door + v.slide * b.beat as f32 };
    for n in 0..count {
        let angle = ahead + turned + first + n as f32 * step;
        let share = 1.0 + v.petals.1 * ((angle - ahead) * v.petals.0).cos();
        if let From::Round(radius) = v.from {
            // A circle that closes round where they were.
            let round = n as f32 * step;
            let way_out = if v.slide == 0.0 { round_out(b) } else { round_out(b) + v.slide * b.beat as f32 };
            let off = apart(round, way_out);
            let at = b.held + Vec2::from_angle(round) * radius * PX;
            if (v.hole > 0.0 && off < v.hole) || at.length() > HALL {
                continue;
            }
            out.push(shot(v, at, round + PI + turned, speed, tone(v, b.beat, n, off)));
            continue;
        }
        let off = apart(angle, way_out);
        if v.hole > 0.0 && off < v.hole {
            continue;
        }
        for behind in 0..long {
            out.push(shot(v, from, angle, speed * share * (1.0 - behind as f32 * BEHIND), tone(v, b.beat, n, off)));
        }
    }
}

/// The way out of a circle lies towards its keeper at first.
fn round_out(b: &Beat) -> f32 {
    b.door + PI
}

/// A place along a wall, and the way in from there. The keeper stands before "top" and faces
/// whoever the move is for, so the other walls lie around that.
fn wall(b: &Beat, v: &Voice, along: f32) -> (Vec2, f32) {
    let ahead = b.door + match v.from {
        From::Left => -PI / 2.0,
        From::Right => PI / 2.0,
        From::Floor => PI,
        _ => 0.0,
    };
    let way = Vec2::from_angle(ahead);
    (-way * HALL + way.perp() * along, ahead)
}

fn row(b: &Beat, v: &Voice, gap: f32, speed: f32, out: &mut Vec<Shard>) {
    let side = (wall(b, v, 1.0).0 - wall(b, v, 0.0).0).normalize_or(Vec2::X);
    let width = HALL * 2.0;
    let fold = |x: f32| {
        let x = (x + HALL).rem_euclid(width * 2.0);
        (if x > width { width * 2.0 - x } else { x }) - HALL
    };
    let way_out = if v.slide == 0.0 { b.to.dot(side) } else { fold(b.held.dot(side) + v.slide * PX * b.beat as f32) };
    let mut at = -HALL + gap * 0.5 + (v.turn * PX * b.beat as f32).rem_euclid(gap);
    let mut n = 0;
    while at < HALL {
        let off = (at - way_out).abs();
        n += 1;
        if v.hole == 0.0 || off >= v.hole * PX {
            let (from, angle) = wall(b, v, at);
            out.push(shot(v, from, angle + v.tilt, speed, tone(v, b.beat, n, off / PX)));
        }
        at += gap;
    }
}

fn light(b: &Beat, kind: Light, out: &mut Vec<Shard>) {
    let from = b.from.first().copied().unwrap_or_default();
    let aim = (b.to - from).to_angle();
    let speed = BOLT * 0.8 * b.pace;
    let mut add = |angle: f32, k: f32, tone: Tone, flight: Flight| out.push(Shard { id: 0, born: 0.0, at: from, vel: Vec2::from_angle(angle) * speed * k, high: CHEST, tone, flight, lesser: true, turned: None });
    let turns = if b.beat.is_multiple_of(2) { Tone::Gold } else { Tone::Red };
    match kind {
        Light::Lamp => add(aim, 1.0, Tone::Gold, Flight::Straight),
        Light::Ember => add(aim, 1.0, turns, Flight::Straight),
        Light::Prism => [(-0.34, Tone::Red), (0.0, Tone::Gold), (0.34, Tone::Red)].into_iter().for_each(|(a, t)| add(aim + a, 1.0, t, Flight::Straight)),
        Light::Wisp => (0..3).for_each(|n| add(aim + n as f32 * TAU / 3.0, 0.6, Tone::Gold, Flight::Straight)),
        Light::Spinner => (0..2).for_each(|n| add(b.beat as f32 * 0.36 + n as f32 * PI, 0.8, if b.beat.is_multiple_of(3) { Tone::Gold } else { Tone::Red }, Flight::Straight)),
        Light::Seed => (0..7).for_each(|n| add(aim + n as f32 * TAU / 7.0, 1.0, if n % 2 == 0 { Tone::Gold } else { Tone::Red }, Flight::Thaw(28.0, 54.0, None))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beats() -> Vec<Beat> {
        let mut out = Vec::new();
        for (k, play) in plays().iter().enumerate() {
            for (p, phase) in play.phases.iter().enumerate() {
                for (m, mv) in phase.moves.iter().enumerate() {
                    for (v, voice) in mv.voices.iter().enumerate() {
                        for beat in 0..voice.times {
                            let to = Vec2::new(3.0, 9.0);
                            out.push(Beat { n: out.len() as u32 + 1, at: 100.0, who: Who::Keeper(k as u8, p as u8, m as u8, v as u8), beat, from: vec![Vec2::ZERO], to, held: to, door: to.to_angle(), pace: 1.0, thick: 1.0 });
                        }
                    }
                }
            }
        }
        out
    }

    #[test]
    fn every_beat_throws_and_every_shard_ends() {
        for b in beats() {
            let mut shards = shoot(&b);
            assert!(!shards.is_empty() && shards.len() < 90, "{:?} beat {}: {}", b.who, b.beat, shards.len());
            let mut ids: Vec<u64> = shards.iter().map(|s| s.id).collect();
            ids.dedup();
            assert_eq!(ids.len(), shards.len());
            for s in &mut shards {
                if let Flight::Thaw(_, _, to) = &mut s.flight {
                    *to = Some(b.to);
                }
                assert!(!s.done(101.0));
                assert!(s.done(100.0 + LIFE + 1.0));
                let mut last = s.place(0.0);
                for t in 0..600 {
                    let p = s.place(t as f32);
                    assert!(p.is_finite() && p.distance(last) < 0.6, "{:?} jumps {} at {t}", s.flight, p.distance(last));
                    last = p;
                }
            }
        }
    }

    #[test]
    fn a_rewound_shard_goes_home() {
        let b = &beats()[0];
        let mut s = shoot(b)[0].clone();
        let there = s.place(s.age(130.0));
        s.turned = Some(40.0);
        assert!((s.place(s.age(150.0)) - there).length() < 1e-3, "ten steps later it is where it was ten before");
        assert!(s.done(181.0) && !s.done(179.0));
    }

    #[test]
    fn walls_have_their_way_out() {
        for b in beats() {
            let Who::Keeper(k, p, m, v) = b.who else { continue };
            let voice = move_of(k, p, m).unwrap().voices[v as usize];
            if let (Shape::Row(_), true) = (voice.shape, voice.hole > 0.0) {
                let all = shoot(&b);
                assert!(all.len() < shoot_whole(&b, voice), "{:?}", b.who);
            }
        }
    }

    fn shoot_whole(b: &Beat, v: Voice) -> usize {
        let mut out = Vec::new();
        let Shape::Row(gap) = v.shape else { return 0 };
        row(b, &Voice { hole: 0.0, ..v }, gap * PX, 0.1, &mut out);
        out.len()
    }
}
