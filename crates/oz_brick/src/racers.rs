//! Ready-made machines for the tracks, and robots at the wheel in every game. Nothing here that
//! a player could not build and wire as well.

use crate::{
    build::{Build, Part},
    catalog::kind,
    control::{Ctl, Pad},
    designs::{chassis, driven_axle},
    fighters::{self, Trigger},
    grid::Orient,
    level::Sport,
    part::Material,
    sim::{Sim, contest},
};
use glam::{IVec3, Vec3, vec3};

pub struct Racer {
    pub name: &'static str,
    pub blurb: &'static str,
    len: i32,
    motor: &'static str,
    wheel: &'static str,
    power: i32,
}

pub static ALL: [Racer; 6] = [
    Racer { name: "Dune Hopper", blurb: "Big soft wheels for sand, snow and jumps. Quick everywhere.", len: 10, motor: "motor_battle", wheel: "wheel_l", power: 2 },
    Racer { name: "Mudlark", blurb: "Wide tyres that hold on to anything.", len: 10, motor: "motor_battle", wheel: "wheel_lw", power: 2 },
    Racer { name: "Tail Happy", blurb: "Short and light on big wheels. Turns before you ask.", len: 9, motor: "motor_battle", wheel: "wheel_l", power: 2 },
    Racer { name: "Steady Eddie", blurb: "Never the fastest, never in the wall.", len: 9, motor: "motor_battle", wheel: "wheel_mw", power: 2 },
    Racer { name: "Pocket Rocket", blurb: "As small and light as it gets.", len: 8, motor: "motor_battle", wheel: "wheel_m", power: 2 },
    Racer { name: "Slipper", blurb: "Low and wide on slicks. Likes a clean floor.", len: 9, motor: "motor_battle", wheel: "slick", power: 2 },
];

const O: Orient = Orient(0);

impl Racer {
    pub fn build(&self) -> Build {
        let mut b = chassis(self.name, self.len, u8::MAX);
        let half = match self.wheel { "wheel_xl" => 3, w if w.starts_with("wheel_l") => 2, _ => 1 };
        // Close together, so that it turns without scrubbing.
        let x = (self.len - 1 - half) / 2;
        for x in [x - half + 1, x + half + 2] { driven_axle(&mut b, x, 0, self.motor, self.wheel); }
        b.add("receiver", [self.len / 2 - 1, 1, 0], O);
        let mut left = self.power;
        for x in 0..self.len - 1 {
            if left > 0 && b.place(Part::new(kind("battery"), IVec3::new(x, 1, 0), O), None).is_some() { left -= 1 }
        }
        for p in &mut b.parts { if p.def().material_choice() { p.material = Material::Plastic } }
        b
    }
}

/// A ready-made machine for a game: racers where it is about speed, robots where it is about
/// pushing.
pub fn ready(sport: Sport, k: usize) -> Build {
    match sport {
        Sport::Battle | Sport::Sumo => fighters::ALL[if sport == Sport::Sumo { [0, 2, 8, 10, 3, 9][k % 6] } else { k % fighters::ALL.len() }].build(),
        _ => ALL[k % ALL.len()].build(),
    }
}

pub fn count(sport: Sport) -> usize {
    match sport { Sport::Battle => fighters::ALL.len(), _ => 6 }
}

/// Steers towards a point. `keen`: how much throttle.
fn towards(sim: &Sim, me: usize, to: Vec3, keen: f32) -> Pad {
    let mut pad = Pad::default();
    let (Some(at), Some(pose)) = (sim.receiver_at(me), sim.body_poses(me).next()) else { return pad };
    let flat = |v: Vec3| vec3(v.x, 0.0, v.z);
    let (ahead, right) = (flat(pose.rot * Vec3::X).normalize_or(Vec3::X), flat(pose.rot * Vec3::Z).normalize_or(Vec3::Z));
    let way = flat(to - at);
    let off = way.dot(right).atan2(way.dot(ahead));
    let mut throttle = keen * if off.abs() < 0.35 { 1.0 } else if off.abs() < 0.9 { 0.6 } else { 0.15 };
    let mut steer = (off * 1.2).clamp(-1.0, 1.0);
    // Against something that does not give: back off and come again.
    let idle = sim.contest.as_ref().and_then(|c| c.runners.get(me)).map_or(0.0, |r| r.idle);
    if idle > 1.2 && (idle * 0.7).fract() > 0.45 { (throttle, steer) = (-1.0, off.signum() * 0.6) }
    if (pose.rot * Vec3::Y).y < 0.0 { throttle = -throttle }
    pad.set(if throttle >= 0.0 { Ctl::LUp } else { Ctl::LDown }, throttle.abs());
    pad.set(if steer > 0.0 { Ctl::LRight } else { Ctl::LLeft }, steer.abs());
    pad
}

/// What a robot presses in the game that is being played. `skill` runs from 0 to 1.
pub fn play(sim: &Sim, me: usize, skill: f32) -> Pad {
    let Some(at) = sim.receiver_at(me) else { return Pad::default() };
    let Some(c) = &sim.contest else { return if sim.is_battle() { fighters::hunt(sim, me, Trigger::Near(12.0)) } else { Pad::default() } };
    if c.over.is_some() || sim.machines[me].fell || sim.machines[me].finished.is_some() { return Pad::default() }
    let mid = sim.level.start;
    let half = sim.level.ring / 0.68;
    let others = || (0..sim.machines.len()).filter(|m| *m != me && !sim.machines[*m].fell).filter_map(|m| sim.receiver_at(m));
    let nearest = |to: Vec3| others().min_by(|a, b| a.distance_squared(to).total_cmp(&b.distance_squared(to)));
    match sim.level.sport {
        Sport::Laps => {
            let (r, way) = (&sim.level.road, c.runners[me].way);
            let speed = sim.velocity(me).length();
            // Looks further ahead the faster it goes; everybody keeps to a line of their own.
            let far = 6 + (speed * 0.14) as i32;
            let (to, on) = (r.at(way + far), r.way(way + far));
            let right = vec3(-on.z, 0.0, on.x);
            let lane = [-0.16, 0.16, 0.0, -0.08, 0.08, -0.2, 0.2, 0.04][me % 8];
            // Before a bend it lifts.
            let bend = r.way(way + 4).angle_between(r.way(way + far + 8));
            let keen = (1.0 - (bend * (1.1 - 0.3 * skill) * (speed / 30.0).powi(2)).min(0.85)) * (0.74 + 0.26 * skill);
            towards(sim, me, to + right * lane * r.wide, keen)
        }
        Sport::Gold => {
            let facing = sim.body_poses(me).next().map_or(Vec3::X, |p| p.rot * Vec3::X);
            // What is close and straight ahead, unless somebody else is closer.
            let cost = |p: &Vec3| p.distance(at) * (1.35 - 0.5 * (*p - at).normalize_or_zero().dot(facing)) + if others().any(|o| o.distance(*p) < p.distance(at) * 0.6) { 14.0 } else { 0.0 };
            let to = sim.level.coins.iter().zip(&sim.taken).filter(|(_, t)| !**t).map(|(c, _)| *c).min_by(|a, b| cost(a).total_cmp(&cost(b))).unwrap_or(mid);
            towards(sim, me, to, 0.62 + 0.3 * skill)
        }
        Sport::Hill => {
            let on = vec3(at.x - mid.x, 0.0, at.z - mid.z).length();
            // Up there: shove whoever is closest to the middle.
            let to = if on < sim.level.hill * 0.7 { nearest(mid).filter(|o| o.distance(mid) < sim.level.hill * 1.3).unwrap_or(mid) } else { mid };
            towards(sim, me, to, if on < 4.0 && to == mid { 0.0 } else { 0.75 + 0.25 * skill })
        }
        Sport::Sumo => {
            // Nobody wins by jumping off: near the edge it turns back.
            let edge = vec3(at.x - mid.x, 0.0, at.z - mid.z);
            let prey = nearest(at).unwrap_or(mid);
            let outward = edge.normalize_or_zero().dot((prey - at).normalize_or_zero()) > 0.3;
            let to = if edge.length() > half * 0.66 && outward { mid } else { prey };
            let mut pad = towards(sim, me, to, 0.7 + 0.3 * skill);
            if prey.distance(at) < 12.0 { pad.set(Ctl::A, 1.0) }
            pad
        }
        Sport::Football => {
            let Some(ball) = sim.ball() else { return Pad::default() };
            let side = contest::team(me);
            let net = |k: usize| sim.level.nets.get(k).map_or(mid, |n| (n.lo + n.hi) * 0.5);
            let (own, theirs) = (net(side), net(1 - side));
            let mates = sim.machines.len().div_ceil(2);
            // With three or more a side the last one stays at home.
            if mates > 2 && me / 2 == mates - 1 && ball.distance(own) > 26.0 {
                let post = own.lerp(ball, 0.16);
                return if post.distance(at) < 5.0 { towards(sim, me, ball, 0.0) } else { towards(sim, me, post, 0.7) };
            }
            let aim = vec3(theirs.x - ball.x, 0.0, theirs.z - ball.z).normalize_or(Vec3::X);
            let behind = ball - aim * 9.0;
            let lined = vec3(ball.x - at.x, 0.0, ball.z - at.z).normalize_or_zero().dot(aim);
            if lined > 0.8 { return towards(sim, me, ball + aim * 4.0, 0.8 + 0.2 * skill) }
            // Go round it rather than through it.
            let aside = vec3(-aim.z, 0.0, aim.x);
            let turn = if (at - ball).dot(aside) > 0.0 { 1.0 } else { -1.0 };
            let to = if lined < 0.1 { ball + aside * turn * 9.0 - aim * 3.0 } else { behind };
            towards(sim, me, to, 0.7 + 0.2 * skill)
        }
        _ => Pad::default(),
    }
}

/// Puts a robot that is stuck, or lies on its back, where it can go on.
pub fn mind(sim: &mut Sim, me: usize) {
    let Some((idle, lag, tipped)) = sim.contest.as_ref().and_then(|c| c.runners.get(me)).map(|r| (r.idle, r.lag, r.tipped)) else { return };
    let waits = sim.level.sport == Sport::Hill && sim.on_hill() == Some(me) || sim.level.sport == Sport::Football;
    if (lag > 5.0 || tipped > 2.0 || idle > if waits { 12.0 } else { 7.0 }) && sim.machines[me].finished.is_none() && sim.contest.as_ref().is_some_and(|c| c.over.is_none()) { sim.rescue(me) }
}

/// Plays a whole game with robots only.
pub fn contest(level: &crate::level::Level, who: usize, limit: f32) -> Sim {
    let mut sim = Sim::new(level.clone());
    sim.open();
    for k in 0..who { sim.enter(ready(level.sport, k), k, who); }
    for t in 0..(limit * crate::sim::RATE) as usize {
        for m in 0..who { sim.machines[m].pad = if t < 20 { Pad::default() } else { play(&sim, m, 1.0 - m as f32 * 0.08) }; mind(&mut sim, m) }
        sim.step();
        sim.events.clear();
        if sim.contest.as_ref().is_some_and(|c| c.over.is_some()) || !sim.is_finite() { break }
    }
    sim
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::{self, tracks};

    #[test]
    fn racers_are_sound() {
        for r in &ALL {
            assert!(r.build().problems().is_empty(), "{}: {:?}", r.name, r.build().problems());
        }
    }

    /// Every track can be driven to the end, by itself and in a crowd.
    #[test]
    fn robots_get_round_every_track() {
        std::thread::scope(|s| for l in tracks::all() {
            s.spawn(move || {
                let sim = contest(l, 4, 240.0);
                let c = sim.contest.as_ref().unwrap();
                let home = sim.machines.iter().filter(|m| m.finished.is_some()).count();
                eprintln!("{}: {:.0} studs, {home} home, best laps {:?}, put back {:?}", l.name, l.road.length(), c.runners.iter().map(|r| r.best).collect::<Vec<_>>(), sim.machines.iter().map(|m| m.rescues).collect::<Vec<_>>());
                assert!(sim.is_finite() && home >= 2 && c.runners.iter().all(|r| r.best > 0.0), "{}: {:?}", l.name, c.runners);
            });
        });
    }

    #[test]
    fn every_game_is_played_to_an_end() {
        std::thread::scope(|s| for sport in [Sport::Gold, Sport::Hill, Sport::Sumo, Sport::Football] {
            for n in levels::places(sport) {
                s.spawn(move || {
                    let l = levels::number(n);
                    let sim = contest(l, 4, l.bell + 1.0);
                    let c = sim.contest.as_ref().unwrap();
                    eprintln!("{:?} {}: over {:?}, points {:?}, winners {:?}, put back {:?}", sport, l.name, c.over, c.runners.iter().map(|r| r.points).collect::<Vec<_>>(), sim.winners(), sim.machines.iter().map(|m| m.rescues).collect::<Vec<_>>());
                    assert!(sim.is_finite() && c.over.is_some(), "{}", l.name);
                    if sport != Sport::Sumo { assert!(c.runners.iter().any(|r| r.points >= 1.0), "{}: nothing happened", l.name) }
                });
            }
        });
    }

    #[test]
    fn letting_go_or_reversing_at_full_speed_does_not_tip_a_racer() {
        for r in &ALL { for then in [None, Some(Ctl::LDown)] {
            let mut level = crate::levels::tracks::all()[0].clone();
            level.boosts.clear();
            level.blocks.retain(|b| !b.slick);
            let mut sim = Sim::new(level);
            sim.open();
            sim.enter(r.build(), 0, 1);
            for t in 0..260 {
                let mut p = Pad::default();
                if t < 100 { p.set(Ctl::LUp, 1.0) } else if let Some(c) = then { p.set(c, 1.0) }
                sim.machines[0].pad = p;
                sim.step();
                let up = (sim.body_poses(0).next().unwrap().rot * Vec3::Y).y;
                assert!(up > 0.6, "{} tips over at {t}, {then:?}", r.name);
            }
        } }
    }
}
