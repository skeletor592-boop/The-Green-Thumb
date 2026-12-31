//! Who goes where, and who got there: what the host runs. It knows no roofs, only metres.

use crate::{
    runner::ROW,
    way::{DISTRICTS, Spec},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Race,
    Together,
    Overtime,
}

/// What was chosen.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Plan {
    pub mode: Mode,
    pub level: u8,
}

pub const COMMUTES: u8 = 18;
pub const WHOLE: u8 = 18;
pub const TODAY: u8 = 19;
pub const LEVELS: u8 = 20;
const DAYS: [&str; 3] = ["MONDAY", "WEDNESDAY", "FRIDAY"];

pub fn title(level: u8) -> String {
    match level {
        WHOLE => "THE WHOLE WAY".into(),
        TODAY => "TODAY".into(),
        n => format!("{}, {}", DISTRICTS[n as usize / 3 % 6], DAYS[n as usize % 3]),
    }
}

/// The days since 1970, for the way of the day.
pub fn day() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400)
}

pub fn spec(level: u8, seed: u64) -> Spec {
    match level {
        WHOLE => Spec { seed: 4_711, from: 0, count: 6, length: 430.0, hard: 0.55 },
        TODAY => Spec { seed: seed ^ 0xDA7, from: (seed % 6) as u8, count: 2, length: 400.0, hard: 0.6 },
        n => {
            let (district, day) = (n / 3, n % 3);
            Spec { seed: 100 + n as u64 * 17, from: district, count: 1, length: [360.0, 480.0, 620.0][day as usize % 3], hard: (district as f32 / 6.0 * 0.7 + day as f32 * 0.15).min(1.0) }
        }
    }
}
/// Longer than anybody has breath for.
pub fn overtime(seed: u64) -> Spec {
    Spec { seed, from: 0, count: 20, length: 330.0, hard: 0.35 }
}

/// Where the deadline is, `t` seconds in.
pub fn deadline(t: f32) -> f32 {
    -34.0 + t * 6.6 + t * t * 0.028
}

/// Gold, silver and bronze for a way this long, in seconds.
pub fn medals(length: f32, hard: f32) -> [f32; 3] {
    [10.4, 9.0, 7.4].map(|v| length / (v - hard * 0.4) + 1.5)
}
pub fn medal(time: f32, length: f32, hard: f32) -> u8 {
    3 - medals(length, hard).iter().position(|m| time <= *m).unwrap_or(3) as u8
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Stage {
    #[default]
    Run,
    /// Somebody is there; the others have a little longer.
    Closing,
    Over,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Race {
    pub plan: Plan,
    pub seed: u64,
    pub stage: Stage,
    pub since: f32,
    /// Who is at work, and after how long.
    pub done: Vec<(u8, f32)>,
    /// Whom the deadline took, and how far they got.
    pub out: Vec<(u8, f32)>,
    /// TOGETHER's shared row.
    pub row: u32,
    /// Points over the rounds played in this room.
    pub points: Vec<(u8, u32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Did {
    Done(f32),
    Out(f32),
    Last,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum News {
    /// Who, when, and as which one.
    Done(u8, f32, u8),
    Out(u8, f32),
    Row(u32),
    /// Everybody's hands are steady.
    Grip,
    Over,
}

pub const WAIT: f32 = 25.0;
const PAYS: [u32; 8] = [10, 7, 5, 4, 3, 2, 1, 1];

impl Race {
    pub fn spec(&self) -> Spec {
        if self.plan.mode == Mode::Overtime { overtime(self.seed) } else { spec(self.plan.level, self.seed) }
    }

    /// The host's own step: `here` is who is playing.
    pub fn step(&mut self, t: f32, here: &[u8], dids: Vec<(u8, Did)>) -> Vec<News> {
        let mut news = Vec::new();
        for (by, did) in dids {
            let gone = self.done.iter().any(|d| d.0 == by) || self.out.iter().any(|o| o.0 == by);
            match did {
                _ if gone || self.stage == Stage::Over => {}
                Did::Done(at) => {
                    self.done.push((by, at));
                    self.done.sort_by(|a, b| a.1.total_cmp(&b.1));
                    let place = self.done.iter().position(|d| d.0 == by).unwrap_or(0) as u8;
                    news.push(News::Done(by, at, place));
                    if self.stage == Stage::Run {
                        (self.stage, self.since) = (Stage::Closing, t);
                    }
                }
                Did::Out(far) => {
                    self.out.push((by, far));
                    news.push(News::Out(by, far));
                }
                Did::Last if self.plan.mode == Mode::Together => {
                    self.row += 1;
                    news.push(News::Row(self.row));
                    if self.row.is_multiple_of(ROW) {
                        news.push(News::Grip);
                    }
                }
                Did::Lost if self.plan.mode == Mode::Together && self.row > 0 => {
                    self.row = 0;
                    news.push(News::Row(0));
                }
                _ => {}
            }
        }
        let gone = |id: &u8| self.done.iter().any(|d| d.0 == *id) || self.out.iter().any(|o| o.0 == *id);
        let all = !here.is_empty() && here.iter().all(gone);
        let late = self.plan.mode == Mode::Race && self.stage == Stage::Closing && t - self.since > WAIT;
        if self.stage != Stage::Over && (all || late) {
            if here.len() > 1 {
                let order: Vec<u8> = if self.plan.mode == Mode::Overtime {
                    let mut o = self.out.clone();
                    o.sort_by(|a, b| b.1.total_cmp(&a.1));
                    o.iter().map(|o| o.0).collect()
                } else {
                    self.done.iter().map(|d| d.0).collect()
                };
                for (i, id) in order.iter().enumerate() {
                    let pay = PAYS[i.min(7)];
                    match self.points.iter_mut().find(|p| p.0 == *id) {
                        Some(p) => p.1 += pay,
                        None => self.points.push((*id, pay)),
                    }
                }
            }
            (self.stage, self.since) = (Stage::Over, t);
            news.push(News::Over);
        }
        news
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_one_in_starts_the_clock_and_the_slow_are_not_waited_for() {
        let mut race = Race::default();
        assert!(race.step(1.0, &[0, 1, 2], vec![]).is_empty());
        assert_eq!(race.step(40.0, &[0, 1, 2], vec![(1, Did::Done(39.5))]), vec![News::Done(1, 39.5, 0)]);
        // (One whose word came later, but who was quicker, is still first.)
        assert_eq!(race.step(41.0, &[0, 1, 2], vec![(0, Did::Done(39.0))]), vec![News::Done(0, 39.0, 0)]);
        assert!(race.step(60.0, &[0, 1, 2], vec![]).is_empty());
        assert_eq!(race.step(66.0, &[0, 1, 2], vec![]), vec![News::Over]);
        assert_eq!(race.points, vec![(0, 10), (1, 7)]);
    }

    #[test]
    fn together_one_row_belongs_to_all() {
        let mut race = Race { plan: Plan { mode: Mode::Together, level: 0 }, ..default() };
        let news = race.step(1.0, &[0, 1], (0..5).map(|i| (i % 2, Did::Last)).collect());
        assert!(news.contains(&News::Grip) && race.row == 5);
        race.step(2.0, &[0, 1], vec![(0, Did::Done(2.0))]);
        race.step(90.0, &[0, 1], vec![]);
        assert_eq!(race.stage, Stage::Closing, "nobody is left behind");
    }
}
