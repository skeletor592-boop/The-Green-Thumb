//! Games that are not about reaching a flag: laps round a track, gold studs, the hill, sumo and
//! football. Who started where, who has what, and when it is over.

use super::*;
use crate::level::{Road, Sport};

/// One machine's part in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Runner {
    /// Gold studs, seconds on the hill, or goals of the team.
    pub points: f32,
    /// How far round, in steps of the road since the line. Below zero: on the grid.
    pub way: i32,
    /// When this lap began, how long the last one took, and the best.
    pub since: f32,
    pub last: f32,
    pub best: f32,
    /// Where it was a while ago and for how long it has been there.
    seen: Vec3,
    pub idle: f32,
    /// Laps: the furthest it has been, and for how long.
    pub lag: f32,
    /// For how long it has been lying on its back or side.
    pub tipped: f32,
    /// Until the next push from a boost pad.
    spent: f32,
    /// When it left the table.
    pub lasted: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contest {
    pub bell: f32,
    /// When it ended.
    pub over: Option<f32>,
    pub runners: Vec<Runner>,
    /// Football: until everybody goes back for the kick-off.
    pause: f32,
    /// Football: where the ball was, and for how long it has been there.
    ball: (Vec3, f32),
    seed: u32,
}

/// Seconds on the hill that win at once.
pub const HILL: f32 = 30.0;
/// Goals that win at once.
pub const GOALS: f32 = 5.0;
/// How many gold studs lie about at a time.
const ABOUT: usize = 8;
/// Once somebody is in, the others have this long.
const HURRY: f32 = 60.0;
/// What a boost pad adds, in studs a second.
const PUSH: f32 = 16.0;

/// Which team machine `k` plays for.
pub fn team(k: usize) -> usize {
    k % 2
}

impl Sim {
    /// Gets everything ready for what is played here.
    pub fn open(&mut self) {
        match self.level.sport {
            Sport::Cross => {}
            Sport::Battle => self.allow_battle(),
            _ => {
                self.bump = true;
                self.contest = Some(Contest { bell: self.level.bell, seed: 7, ..Default::default() });
                // They turn up as soon as it starts.
                if self.level.sport == Sport::Gold { self.taken.fill(true) }
            }
        }
    }

    pub fn sport(&self) -> Sport {
        self.level.sport
    }

    /// Puts machine `k` of `n` where it starts in this game.
    pub fn enter(&mut self, build: Build, k: usize, n: usize) -> usize {
        let index = match self.level.sport {
            Sport::Cross => self.add_machine(build, 0.0),
            Sport::Laps => { let to = self.on_grid(&build, k); self.stand(build, to) }
            Sport::Football => {
                let side = if team(k) == 0 { -1.0 } else { 1.0 };
                let (row, of) = (k / 2, n.div_ceil(2));
                let at = self.level.start + vec3(side * self.level.ring * if row % 2 == 0 { 0.62 } else { 0.95 }, 0.0, (row as f32 - (of as f32 - 1.0) * 0.5) * 10.0);
                let to = Self::standing(&build, at, vec3(-side, 0.0, 0.0));
                self.stand(build, to)
            }
            _ => self.add_fighter(build, k, n),
        };
        let at = self.receiver_at(index).unwrap_or_default();
        let way = if self.level.sport == Sport::Laps { Self::slot(k) } else { 0 };
        if let Some(c) = &mut self.contest { c.runners.push(Runner { way, seen: at, ..Default::default() }) }
        index
    }

    /// A build standing with its middle at a place, its nose along `way`.
    fn standing(build: &Build, at: Vec3, way: Vec3) -> Pose {
        let (lo, hi) = build.bounds().unwrap_or_default();
        let mid = (lo + hi).as_vec3() * 0.5;
        let rot = Quat::from_rotation_y((-way.z).atan2(way.x));
        Pose { at: at - rot * vec3(mid.x, 0.0, mid.z) + Vec3::Y * (0.05 - build.floor()), rot }
    }

    /// Two abreast behind the line.
    fn slot(k: usize) -> i32 {
        -5 - (k / 2) as i32 * 8 - (k % 2) as i32 * 3
    }

    fn on_grid(&self, build: &Build, k: usize) -> Pose {
        let r = &self.level.road;
        let (i, way) = (Self::slot(k), r.way(Self::slot(k)));
        let right = vec3(-way.z, 0.0, way.x);
        Self::standing(build, r.at(i) + right * r.wide * if k.is_multiple_of(2) { -0.24 } else { 0.24 }, way)
    }

    /// Where a machine is put back in a contest. None: this is not one.
    pub(super) fn back_on(&self, machine: usize) -> Option<Pose> {
        let c = self.contest.as_ref()?;
        let m = &self.machines[machine];
        let run = c.runners.get(machine)?;
        let taken = |at: Vec3| (0..self.machines.len()).any(|k| k != machine && !self.machines[k].fell && self.receiver_at(k).is_some_and(|p| p.distance(at) < 11.0));
        if self.level.sport != Sport::Laps {
            let mut to = m.spawn;
            // Somebody may be standing there: a little higher does no harm.
            if taken(to.at) { to.at.y += 6.0 }
            return Some(to);
        }
        let r = &self.level.road;
        // The nearest place behind that is free and not on a ramp's lip.
        let i = (0..12).map(|k| run.way - k * 4).find(|i| !taken(r.at(*i))).unwrap_or(run.way);
        Some(Self::standing(&m.build, r.at(i) + Vec3::Y * 0.3, r.way(i)))
    }

    /// Machines, best first. Those of one team stand together.
    pub fn standings(&self) -> Vec<usize> {
        let mut all: Vec<usize> = (0..self.machines.len()).collect();
        let Some(c) = &self.contest else { return all };
        let mid = |i: &usize| self.receiver_at(*i).map_or(f32::MAX, |p| (p - self.level.start).length());
        all.sort_by(|a, b| {
            let (x, y) = (&c.runners[*a], &c.runners[*b]);
            match self.level.sport {
                Sport::Laps => { let t = |i: &usize| self.machines[*i].finished.unwrap_or(f32::MAX); t(a).total_cmp(&t(b)).then(y.way.cmp(&x.way)) }
                Sport::Sumo => { let t = |r: &Runner| r.lasted.unwrap_or(f32::MAX); t(y).total_cmp(&t(x)).then(mid(a).total_cmp(&mid(b))) }
                _ => y.points.total_cmp(&x.points),
            }
        });
        all
    }

    pub(super) fn referee(&mut self) {
        let Some(mut c) = self.contest.take() else { return };
        let over = c.over.is_some();
        let sport = self.level.sport;
        let mut lost = Vec::new();
        for i in 0..self.machines.len() {
            let Some(at) = self.receiver_at(i).filter(|a| a.is_finite()) else { continue };
            let up = self.body_poses(i).next().is_none_or(|p| (p.rot * Vec3::Y).y > 0.3);
            let run = &mut c.runners[i];
            run.tipped = if up { 0.0 } else { run.tipped + DT };
            if self.machines[i].fell { continue }
            if at.distance(run.seen) > 2.0 { (run.seen, run.idle) = (at, 0.0) } else { run.idle += DT }
            if at.y < self.level.floor {
                if sport != Sport::Sumo { lost.push(i); continue }
                self.machines[i].fell = true;
                run.lasted = Some(self.time);
                self.events.push(Event::Out { machine: i, at });
                continue;
            }
            run.spent -= DT;
            if run.spent <= 0.0 && let Some(b) = self.level.boosts.iter().find(|b| { let d = at - b.at; d.dot(b.way).abs() < 3.0 && vec3(-b.way.z, 0.0, b.way.x).dot(d).abs() < 4.5 && d.y.abs() < 6.0 }) {
                run.spent = 1.2;
                let by = b.way * PUSH;
                self.events.push(Event::Boost { machine: i, at });
                self.nudge(i, by);
            }
            if over { continue }
            match sport {
                Sport::Laps => self.go_round(i, at, &mut c),
                Sport::Gold => {
                    self.pick_up(i, at);
                    c.runners[i].points = self.machines[i].coins as f32;
                }
                _ => {}
            }
        }
        c.runners.resize(self.machines.len(), Runner::default());
        if !over {
            match sport {
                Sport::Gold => self.scatter(&mut c),
                Sport::Hill => {
                    let near = self.on_hill();
                    if let Some(i) = near { c.runners[i].points += DT }
                }
                Sport::Football => self.kick(&mut c),
                _ => {}
            }
            let n = self.machines.len();
            let done = match sport {
                Sport::Laps => n > 0 && self.machines.iter().all(|m| m.finished.is_some()),
                Sport::Hill => c.runners.iter().any(|r| r.points >= HILL),
                Sport::Football => c.runners.iter().any(|r| r.points >= GOALS),
                Sport::Sumo => n > 1 && self.machines.iter().filter(|m| !m.fell).count() <= 1,
                _ => false,
            };
            if done || self.time >= c.bell { c.over = Some(self.time); self.events.push(Event::Whistle) }
        }
        let ended = !over && c.over.is_some();
        self.contest = Some(c);
        if ended && sport != Sport::Laps { for i in self.winners() { self.machines[i].finished = Some(self.time) } }
        for i in lost { self.rescue(i) }
    }

    /// Who has won: one machine, a team, or nobody when it is a draw.
    pub fn winners(&self) -> Vec<usize> {
        let (order, Some(c)) = (self.standings(), &self.contest) else { return Vec::new() };
        let Some(first) = order.first().copied() else { return order };
        let points = |i: usize| c.runners[i].points;
        match self.level.sport {
            Sport::Laps => self.machines[first].finished.map(|_| first).into_iter().collect(),
            Sport::Sumo => vec![first],
            _ if points(first) <= 0.0 => Vec::new(),
            Sport::Football => {
                let side = team(first);
                let other = (0..self.machines.len()).find(|i| team(*i) != side).map_or(0.0, points);
                if other >= points(first) { return Vec::new() }
                order.into_iter().filter(|i| team(*i) == side).collect()
            }
            _ => order.into_iter().filter(|i| points(*i) >= points(first)).collect(),
        }
    }

    /// Whoever is nearest to the middle of the hill, if anybody is on it.
    pub fn on_hill(&self) -> Option<usize> {
        let top = self.level.start;
        (0..self.machines.len()).filter_map(|i| self.receiver_at(i).map(|p| (i, vec3(p.x - top.x, 0.0, p.z - top.z).length()))).filter(|(_, d)| *d < self.level.hill).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    }

    fn go_round(&mut self, i: usize, at: Vec3, c: &mut Contest) {
        if self.machines[i].finished.is_some() { return }
        let road = &self.level.road;
        let run = &mut c.runners[i];
        // Only ever onwards, and only along the road: cutting across does not count.
        let near = |k: i32| { let d = road.at(k) - at; if d.y.abs() < 9.0 { vec3(d.x, 0.0, d.z).length() } else { f32::MAX } };
        let (k, far) = (0..14).map(|k| (k, near(run.way + k))).fold((0, f32::MAX), |a, b| if b.1 < a.1 { b } else { a });
        if far > road.wide * 0.5 + 4.0 { run.lag += DT; return }
        let (was, n) = (run.way, road.line.len() as i32);
        run.way += k;
        if k > 0 { run.lag = 0.0 } else { run.lag += DT }
        if was < 0 && run.way >= 0 { run.since = self.time }
        if run.way > 0 && run.way / n > was.max(0) / n {
            let time = self.time - run.since;
            (run.since, run.last) = (self.time, time);
            run.best = if run.best > 0.0 { run.best.min(time) } else { time };
            self.events.push(Event::Lap { machine: i, at, time });
        }
        if run.way >= n * road.laps as i32 {
            self.machines[i].finished = Some(self.time);
            self.events.push(Event::Finished { machine: i });
            c.bell = c.bell.min(self.time + HURRY);
        }
    }

    /// As one is taken another turns up somewhere else.
    fn scatter(&mut self, c: &mut Contest) {
        while self.taken.iter().filter(|t| !**t).count() < ABOUT.min(self.taken.len() / 2) {
            c.seed = c.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let from = (c.seed >> 8) as usize;
            let n = self.taken.len();
            // Not right under somebody's wheels.
            let free = (0..n).map(|k| (from + k) % n).find(|k| self.taken[*k] && (0..self.machines.len()).all(|m| self.receiver_at(m).is_none_or(|p| p.distance(self.level.coins[*k]) > 9.0)));
            let Some(k) = free else { return };
            self.taken[k] = false;
        }
    }

    fn kick(&mut self, c: &mut Contest) {
        let Some(h) = self.props.first().copied() else { return };
        let ball = self.pose(h).at;
        let spot = self.level.props[0].block.at;
        if c.pause > 0.0 {
            c.pause -= DT;
            if c.pause <= 0.0 {
                self.put_down(h, Pose { at: spot, rot: Quat::IDENTITY });
                self.contest = Some(std::mem::take(c));
                for i in 0..self.machines.len() { self.place(i) }
                *c = self.contest.take().unwrap_or_default();
            }
            return;
        }
        if let Some(k) = self.level.nets.iter().position(|n| n.holds(ball)) {
            let team = 1 - k.min(1);
            for (i, r) in c.runners.iter_mut().enumerate() { if self::team(i) == team { r.points += 1.0 } }
            self.events.push(Event::Goal { team, at: ball });
            c.pause = 2.0;
            c.ball = (spot, 0.0);
            return;
        }
        if ball.distance(c.ball.0) > 4.0 { c.ball = (ball, 0.0) } else { c.ball.1 += DT }
        // Wedged in a corner nobody can get it out: a new one from the middle.
        let stuck = c.ball.1 > 9.0 && ball.distance(spot) > 8.0;
        if stuck || !ball.is_finite() || ball.y < self.level.floor || ball.y > spot.y + 60.0 {
            self.put_down(h, Pose { at: spot, rot: Quat::IDENTITY });
        }
    }

    /// Where the ball is, where there is one.
    pub fn ball(&self) -> Option<Vec3> {
        (self.level.sport == Sport::Football).then(|| self.props.first().map(|h| self.pose(*h).at)).flatten()
    }

    /// How far a point is along the road and how far beside it.
    pub fn along(road: &Road, at: Vec3) -> (i32, f32) {
        (0..road.line.len() as i32).map(|i| (i, road.at(i).distance(at))).fold((0, f32::MAX), |a, b| if b.1 < a.1 { b } else { a })
    }
}
