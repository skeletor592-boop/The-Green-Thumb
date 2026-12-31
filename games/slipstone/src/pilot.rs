//! An autopilot that drives a level's route through the real physics, with only the inputs a
//! player has. It proves every campaign level can be finished, sets the times to beat, and is
//! the "house" ghost you race.

use crate::{
    physics::{Course, DT, Drive, Event, HZ, RADIUS, Runner, World, laser_on},
    twist::{Drum, SLICES, Sieve, Slice},
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Act {
    #[default]
    Roll,
    /// Jump on reaching this point.
    Jump,
    /// Stop here until piece `.0` (a mover) is within `.1` metres of the next point.
    Board(usize, f32),
    /// Stay on mover `.0` until it is within `.1` metres of the next point.
    Ride(usize, f32),
    /// Stop here until the top of pillar `.0` is about level with us, then hop over.
    Step(usize),
    /// Stop here until crossing to the next point misses spinner `.0`'s arms.
    Pass(usize),
    /// Stop here until channel `.0` is open.
    Gate(usize),
    /// Stop here until laser `.0` has just gone dark.
    Dark(usize),
    /// Stop here until blinking tile `.0` has just come back.
    Blink(usize),
    /// Use the power-up held.
    Power,
    /// Roll through turning tube `.0` to here, round its holes.
    Weave(usize),
    /// Find a gap in trapdoor floor `.0`, whose middle this is, and drop through it.
    Sink(usize),
    /// Aim at the next point in a straight line, ignoring how far off the track it is (loops, flight).
    Fly,
}

#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub at: Vec3,
    /// How fast to be going at this point.
    pub speed: f32,
    pub act: Act,
}

pub struct Pilot<'a> {
    pub route: &'a [Way],
    pub next: usize,
    /// Scales every speed in the route.
    pub nerve: f32,
    jumping: u32,
    runup: u32,
    /// Route position at each checkpoint, to pick up from after a fall.
    saved: usize,
    waiting: bool,
    /// Ticks spent getting nowhere: a hop usually helps.
    stuck: u32,
}

impl<'a> Pilot<'a> {
    pub fn new(route: &'a [Way], nerve: f32) -> Self {
        Self { route, next: 0, nerve, jumping: 0, runup: 0, saved: 0, waiting: false, stuck: 0 }
    }

    /// What happened to the marble since the last push, which can put it elsewhere on the route.
    pub fn hear(&mut self, pos: Vec3, events: &[Event]) {
        for event in events {
            match event {
                Event::Check { .. } => self.saved = self.next,
                // Thrown across the map: on from the nearest point ahead.
                Event::Warp => {
                    let ahead = self.next..(self.next + 4).min(self.route.len());
                    self.next = ahead.min_by(|a, b| self.route[*a].at.distance(pos).total_cmp(&self.route[*b].at.distance(pos))).unwrap_or(self.next);
                    self.waiting = false;
                }
                Event::Fall => {
                    // Pick up from the first point ahead of where we came back.
                    let from = self.saved.saturating_sub(4);
                    self.next = (from..(self.saved + 3).min(self.route.len())).min_by(|a, b| self.route[*a].at.distance(pos).total_cmp(&self.route[*b].at.distance(pos))).unwrap_or(from);
                    self.waiting = false;
                }
                _ => {}
            }
        }
    }

    pub fn drive(&mut self, course: &Course, world: &World, me: &Runner) -> Drive {
        let mut drive = Drive::default();
        let flat = |v: Vec3| Vec2::new(v.x, v.z);
        let pose = |piece: usize, time: f32| course.moving.iter().find(|m| m.index == piece).and_then(|m| m.boxes(world, time).first().map(|(h, t)| t.translation + Vec3::Y * h.y));
        while let Some(way) = self.route.get(self.next) {
            let from = if self.next == 0 { course.start.0 } else { self.route[self.next - 1].at };
            let leg = flat(way.at - from);
            let gap = flat(way.at - me.pos);
            let passed = leg.length() > 0.5 && gap.dot(leg.normalize()) < 0.0 && gap.length() < 6.0;
            let level = (me.pos.y - way.at.y).abs() < 4.0;
            if let Act::Sink(_) = way.act {
                if me.pos.y > way.at.y - 0.2 {
                    break;
                }
                self.next += 1;
                continue;
            }
            if !self.waiting {
                if !(level && (gap.length() < 0.9 || passed)) {
                    break;
                }
                match way.act {
                    Act::Jump => self.jumping = 6,
                    Act::Power => drive.power = true,
                    Act::Step(_) | Act::Board(..) | Act::Ride(..) | Act::Gate(_) | Act::Pass(_) | Act::Dark(_) | Act::Blink(_) => self.waiting = true,
                    _ => {}
                }
            }
            if self.waiting {
                let next = self.route.get(self.next + 1).map_or(way.at, |w| w.at);
                let clear = match way.act {
                    Act::Board(piece, near) | Act::Ride(piece, near) => pose(piece, world.time() + 0.25).is_none_or(|p| flat(p - next).length() < near && (p.y - next.y).abs() < 1.2),
                    Act::Step(piece) => {
                        let feet = me.pos.y - RADIUS;
                        let top = |t: f32| pose(piece, world.time() + t).unwrap_or(next).y;
                        // (Level when we get there, and not above us as we cross.)
                        [0.5, 0.75, 1.0].iter().all(|t| (-1.8..0.45).contains(&(top(*t) - feet))) && flat(way.at - me.pos).length() < 0.6 && me.vel.length() < 2.5
                    }
                    Act::Gate(channel) => world.opened(channel, world.time()) > 0.9,
                    Act::Dark(piece) => {
                        let p = course.piece(piece);
                        !laser_on(p, world.time()) && laser_on(p, world.time() - 0.15)
                    }
                    Act::Blink(piece) => course.moving.iter().find(|m| m.index == piece).is_none_or(|m| m.blink(world.time()) > m.piece.s(2) - 0.15),
                    Act::Pass(piece) => {
                        let m = course.moving.iter().find(|m| m.index == piece);
                        let speed = way.speed.max(6.0) * self.nerve;
                        let length = flat(next - me.pos).length();
                        // Imagine rolling across: does an arm meet us anywhere on the way?
                        m.is_none_or(|m| {
                            (0..40).all(|i| {
                                let t = i as f32 * 0.05;
                                let gone = (0.5 * 15.0 * t * t).min(speed * t - speed * speed / 30.0).max(0.5 * 15.0 * t.min(speed / 15.0).powi(2));
                                if gone > length {
                                    return true;
                                }
                                let at = me.pos.lerp(next + Vec3::Y * 0.5, gone / length.max(0.1));
                                m.boxes(world, world.time() + t).iter().all(|(half, pose)| {
                                    let local = pose.rotation.inverse() * (at - pose.translation);
                                    (local - local.clamp(-*half, *half)).length() > 0.95
                                })
                            })
                        })
                    }
                    _ => true,
                };
                if !clear {
                    break;
                }
                if matches!(way.act, Act::Step(_)) {
                    // (Not before the edge.)
                    self.jumping = 14;
                    self.runup = 46;
                }
                self.waiting = false;
            }
            self.next += 1;
        }
        let Some(way) = self.route.get(self.next) else { return drive };
        let from = if self.next == 0 { course.start.0 } else { self.route[self.next - 1].at };
        let speed = me.vel.length();
        let mut aim = way.at;
        let mut wish = way.speed * self.nerve;
        if self.waiting {
            // Hold still, or stand in the middle of what carries us.
            if let Act::Ride(piece, _) = way.act {
                aim = pose(piece, world.time()).unwrap_or(aim);
                let gap = flat(aim - me.pos);
                let carried = pose(piece, world.time() + DT).map_or(Vec2::ZERO, |p| flat(p - aim) / DT);
                let want = gap * 2.5 + carried;
                drive.dir = ((want - flat(me.vel)) * 0.4).clamp_length_max(1.0);
                return drive;
            }
            let gap = flat(aim - me.pos);
            drive.dir = ((gap * 2.5 - flat(me.vel)) * 0.4).clamp_length_max(1.0);
            return drive;
        }
        if let Act::Weave(piece) = way.act {
            self.weave(&Drum::new(course.piece(piece)), wish, world.time(), me, &mut drive);
            return drive;
        }
        if let Act::Sink(piece) = way.act {
            sink(&Sieve::new(course.piece(piece)), world.time(), me, &mut drive);
            return drive;
        }
        if way.act != Act::Fly {
            // Follow the line, looking further ahead the faster we go.
            let leg = flat(way.at - from);
            let length = leg.length().max(0.01);
            let done = flat(me.pos - from).dot(leg) / length;
            let look = (done + 2.0 + speed * 0.22).clamp(0.0, length);
            let point = flat(from) + leg / length * look;
            aim = Vec3::new(point.x, way.at.y, point.y);
            // Slow down in time for the next point.
            let left = (length - done).max(0.0);
            wish = if speed > wish { (wish * wish + 2.0 * 11.0 * left).sqrt().min(speed.max(wish)) } else { wish.max((wish * wish + 2.0 * 11.0 * left).sqrt().min(40.0)) };
        }
        let gap = flat(aim - me.pos);
        if way.act == Act::Fly {
            // In the air, or about to be: speed is what gets us there.
            wish = wish.max(flat(me.vel).dot(gap.normalize_or_zero()));
        }
        self.stuck = if speed < 1.0 { self.stuck + 1 } else { 0 };
        if self.stuck > 60 {
            self.stuck = 0;
            self.jumping = 6;
        }
        let want = gap.normalize_or_zero() * wish;
        drive.dir = ((want - flat(me.vel)) * 0.35).clamp_length_max(1.0);
        self.runup = self.runup.saturating_sub(1);
        if self.jumping > 0 && self.runup == 0 {
            self.jumping -= 1;
            drive.jump = true;
        }
        drive
    }
}

/// Toward the nearest gap that can be reached without crossing anything hot.
fn sink(floor: &Sieve, time: f32, me: &Runner, drive: &mut Drive) {
    let local = me.pos - floor.at;
    let round = local.x.atan2(-local.z);
    let mine = floor.slice(me.pos, time) as i32;
    let mut best: Option<(f32, f32)> = None;
    for way in [-1, 1] {
        for k in 0..SLICES {
            let at = (mine + way * k).rem_euclid(SLICES) as usize;
            if floor.slices[at] == Slice::Hot && k > 0 {
                break;
            }
            if floor.slices[at] == Slice::Gap {
                // (Two slices make a gap: on into the middle of it.)
                let turn = (floor.middle(at, time) - round + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let turn = if k > 3 && turn.signum() != way as f32 { turn + way as f32 * std::f32::consts::TAU } else { turn } + way as f32 * 0.15;
                if best.is_none_or(|(b, _)| turn.abs() < b) {
                    best = Some((turn.abs(), turn));
                }
                break;
            }
        }
    }
    let turn = best.map_or(0.6, |b| b.1).clamp(-0.7, 0.7);
    let ring = floor.radius * 0.62;
    let to = Sieve::point(round + turn, ring, 0.0) - local;
    let carried = (Vec3::Y * floor.rate).cross(local);
    let want = (Vec2::new(to.x, to.z) * 3.5).clamp_length_max(7.0) + Vec2::new(carried.x, carried.z);
    drive.dir = ((want - me.vel.xz()) * 0.35).clamp_length_max(1.0);
}

impl Pilot<'_> {
    /// Along a turning tube by the line with the fewest holes in it.
    fn weave(&mut self, tube: &Drum, wish: f32, time: f32, me: &Runner, drive: &mut Drive) {
        let (along, round, _) = tube.place(me.pos);
        let home = tube.pose(0.0).rotation;
        let (ahead, right) = (home * Vec3::NEG_Z, home * Vec3::X);
        let speed = me.vel.dot(ahead).max(4.0);
        let hole = |to: f32, t: f32| {
            let at = round + (to - round) * (t / 0.45).min(1.0);
            let on = along + speed * t;
            let wide = 0.55 / tube.radius;
            [(0.0, 0.0), (0.55, 0.0), (-0.55, 0.0), (0.0, wide), (0.0, -wide)].iter().any(|(a, r)| tube.open(on + a, at + r, time + t))
        };
        let cost = |to: f32| {
            let holes: f32 = (0..14).map(|i| i as f32 * 0.09).filter(|t| hole(to, *t)).map(|t| 10.0 / (t + 0.25)).sum();
            holes + to.abs() * 1.5 + (to - round).abs()
        };
        let to = (-7..=7).map(|i| i as f32 * 0.12).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap_or(0.0);
        // Over what cannot be gone round.
        drive.jump = me.on_ground && (hole(to, 0.12) || hole(round, 0.12)) && self.stuck == 0;
        let aside = (to.sin() - round.sin()) * tube.radius;
        let want = ahead * wish + right * (aside * 4.0).clamp(-8.0, 8.0);
        drive.dir = ((want.xz() - me.vel.xz()) * 0.35).clamp_length_max(1.0);
    }
}

/// A finished drive: its time, where the marble was 30 times a second, falls.
#[derive(Clone, Default)]
pub struct Drove {
    pub ms: Option<u32>,
    pub track: Vec<Vec3>,
    pub splits: Vec<(usize, u32)>,
    pub falls: u32,
    /// How far along the route it got, for finding what went wrong.
    pub reached: usize,
    pub last: Vec3,
    pub gems: usize,
}

pub const TRACK_EVERY: u32 = HZ / 30;

pub fn drive(course: &Course, route: &[Way], nerve: f32, limit: f32) -> Drove {
    let (mut world, mut me) = (World::default(), Runner::new(course));
    let mut pilot = Pilot::new(route, nerve);
    let mut out = Drove::default();
    let mut events = Vec::new();
    let mut fell_at = Vec3::ZERO;
    let trace = std::env::var("TRACE").is_ok_and(|n| n.parse() == Ok(nerve));
    for tick in 0..(limit * HZ as f32) as u32 {
        if tick % TRACK_EVERY == 0 {
            out.track.push(me.pos);
        }
        pilot.hear(me.pos, &events);
        let input = pilot.drive(course, &world, &me);
        events.clear();
        let before = me.pos;
        me.step(course, &mut world, input, &mut events);
        if events.contains(&Event::Fall) {
            fell_at = before;
        }
        world.advance();
        if trace && tick % 8 == 0 && me.falls == 0 {
            println!("{tick:5} next {} at {:.1} vel {:.1} ground {}", pilot.next, me.pos, me.vel, me.on_ground);
        }
        if me.finished.is_some() || me.falls > 3 {
            break;
        }
    }
    out.track.push(me.pos);
    Drove { ms: me.finished, splits: me.splits.clone(), falls: me.falls, reached: pilot.next, last: if me.falls > 0 { fell_at } else { me.pos }, gems: me.gems_taken(), ..out }
}

/// The best clean run over a spread of boldness; between those tried first, too, if none is clean.
pub fn best(course: &Course, route: &[Way]) -> Option<(Drove, f32)> {
    const TRIES: usize = 12;
    const STEP: f32 = 0.07;
    let spread = |from: f32| {
        let runs = std::thread::scope(|scope| {
            let hands: Vec<_> = (0..TRIES).map(|i| from + i as f32 * STEP).map(|nerve| scope.spawn(move || (drive(course, route, nerve, 150.0), nerve))).collect();
            hands.into_iter().filter_map(|h| h.join().ok()).collect::<Vec<_>>()
        });
        runs.into_iter().filter(|(d, _)| d.ms.is_some()).min_by_key(|(d, _)| (d.falls, d.ms))
    };
    let mut best = None;
    for part in [0.0, 0.5, 0.25, 0.75] {
        best = best.into_iter().chain(spread(0.75 + part * STEP)).min_by_key(|(d, _): &(Drove, f32)| (d.falls, d.ms));
        if best.as_ref().is_some_and(|(d, _)| d.falls == 0) {
            break;
        }
    }
    best
}
