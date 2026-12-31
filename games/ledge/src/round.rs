//! A round as this machine sees it: the way, its own runner, and what just happened.

use crate::{
    race::{Did, Mode, News, Plan, Race, Stage, TODAY, day, deadline, medal},
    runner::{Bot, Fx, Hands, Pose, Runner},
    way::{Spec, Way, lay},
};
use oz_arcade::prelude::*;

pub const JUMP: Do = Do::first(0);
pub const SLIDE: Do = Do::first(1);
pub const BACK: Do = Do::first(2);

/// How the last round went, for the page after it.
#[derive(Clone, Debug, Default)]
pub struct Last {
    pub plan: Plan,
    /// Name, color, seconds or metres, points so far.
    pub rows: Vec<(String, Vec3, Option<f32>, u32)>,
    pub mine: Option<f32>,
    pub medal: u8,
    pub best: bool,
    pub lasts: u32,
    pub row: u32,
    pub falls: u32,
    pub points: u32,
}

#[derive(Resource)]
pub struct Round {
    pub no: u32,
    pub race: Race,
    pub way: Way,
    /// What the way was laid from.
    pub made: Option<Spec>,
    pub me: Runner,
    pub bot: Option<Bot>,
    pub fx: Vec<Fx>,
    pub news: Vec<News>,
    pub others: Vec<(u8, Pose)>,
    /// Seconds since the start; below 0 before it.
    pub t: f32,
    /// The deadline has him.
    pub out: bool,
    pub last: Option<Last>,
    pub over: bool,
    /// The page about it is written.
    pub told: bool,
}

impl Default for Round {
    fn default() -> Self {
        let way = lay(crate::race::spec(0, 0));
        Self { no: 0, race: Race::default(), me: Runner::new(&way, 0), way, made: None, bot: None, fx: Vec::new(), news: Vec::new(), others: Vec::new(), t: 0.0, out: false, last: None, over: false, told: false }
    }
}

pub fn run(mut r: ResMut<Round>, mut room: ResMut<Room>, plan: Res<Plan>, play: Res<Play>, settings: Res<Settings>, mut profile: ResMut<Profile>, time: Res<Time>, mut shell: Option<ResMut<Shell>>) {
    let r = &mut *r;
    if r.no != room.round() {
        let (bot, last, points) = (r.bot.take(), r.last.take(), std::mem::take(&mut r.race.points));
        *r = Round { no: room.round(), last, bot, ..default() };
        if room.hosting() {
            let seed = if plan.level == TODAY && plan.mode != Mode::Overtime { day() } else { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_micros() as u64) };
            r.race = Race { plan: *plan, seed, points, ..default() };
        }
    }
    let dt = time.delta_secs().min(0.05);
    r.fx.clear();
    r.news.clear();
    r.t = room.time() as f32;
    r.others = room.others();
    if room.hosting() {
        let (here, dids): (Vec<u8>, Vec<(u8, Did)>) = (room.here().collect(), room.hear());
        for n in r.race.step(r.t, &here, dids) {
            room.tell(&n);
        }
        room.publish(|| r.race.clone());
    } else if let Some((_, race)) = room.learn::<Race>() {
        r.race = race;
    } else if r.made.is_none() {
        // Nothing to run on yet.
        return;
    }
    let spec = r.race.spec();
    if r.made != Some(spec) {
        r.way = lay(spec);
        r.me = Runner::new(&r.way, room.me);
        r.made = Some(spec);
    }
    for n in room.news::<News>() {
        if n == News::Grip {
            r.me.grip = true;
            r.fx.push(Fx::Grip);
        }
        r.news.push(n);
    }
    // (By its own standings, not the news: a guest hears that it is over before it has them all.)
    if r.race.stage == Stage::Over && !r.told {
        r.told = true;
        finish(r, &room, &mut profile);
        if let Some(shell) = &mut shell {
            shell.results = Some(crate::pages::RESULT);
        }
    }
    if r.t >= 0.0 && !r.out {
        let mut hands = Hands { step: play.step, look: play.look, jump: play.hit(JUMP), jumping: play.held(JUMP), slide: play.held(SLIDE), back: play.hit(BACK), himself: settings.on("himself") };
        if let Some(bot) = &mut r.bot {
            hands = bot.hands(&r.me, &r.way, r.t);
        }
        for fx in r.me.step(&hands, &r.way, r.t, dt) {
            match fx {
                Fx::Door => room.say(&Did::Done(r.t)),
                Fx::Last(..) => room.say(&Did::Last),
                Fx::Lost => room.say(&Did::Lost),
                _ => {}
            }
            r.fx.push(fx);
        }
        if r.race.plan.mode == Mode::Overtime && r.me.s(&r.way) < deadline(r.t) {
            r.out = true;
            r.fx.push(Fx::Fall);
            room.say(&Did::Out(r.me.s(&r.way)));
        }
    } else if !r.out {
        r.me.yaw -= play.look.x;
        r.me.pitch = (r.me.pitch + play.look.y).clamp(-1.35, 1.35);
    }
    room.pose(&r.me.pose(&r.way));
    if r.race.stage == Stage::Over && r.t - r.race.since > 4.5 && room.hosting() && !r.over {
        r.over = true;
        room.finish();
    }
}

fn finish(r: &mut Round, room: &Room, profile: &mut Profile) {
    let plan = r.race.plan;
    let late = plan.mode == Mode::Overtime;
    let list = if late { &r.race.out } else { &r.race.done };
    let mut rows: Vec<_> = room
        .seats()
        .iter()
        .map(|s| (s.name.clone(), room.color(s.id), list.iter().find(|d| d.0 == s.id).map(|d| d.1), r.race.points.iter().find(|p| p.0 == s.id).map_or(0, |p| p.1)))
        .collect();
    rows.sort_by(|a, b| match (a.2, b.2) {
        (Some(x), Some(y)) => if late { y.total_cmp(&x) } else { x.total_cmp(&y) },
        (x, y) => y.is_some().cmp(&x.is_some()),
    });
    let mine = list.iter().find(|d| d.0 == room.me).map(|d| d.1);
    let mut last = Last { plan, rows, mine, lasts: r.me.lasts, row: r.me.best, falls: r.me.falls, points: r.me.points, ..default() };
    if let Some(v) = mine {
        if late {
            last.best = profile.most("far", v as i64);
        } else {
            last.medal = medal(v, r.way.length, r.race.spec().hard);
            // (The way of the day is another one tomorrow.)
            let key = if plan.level == TODAY { format!("today{}", r.race.seed) } else { format!("time{}", plan.level) };
            last.best = profile.least(&key, (v * 100.0) as i64);
            profile.most(&format!("medal{}", plan.level), last.medal as i64);
        }
    }
    profile.most("row", r.me.best as i64);
    profile.save();
    r.last = Some(last);
}

/// Where the others are ahead of or behind this one, in metres.
pub fn places(r: &Round, room: &Room) -> Vec<(u8, f32)> {
    let mut all: Vec<(u8, f32)> = r.others.iter().map(|(id, p)| (*id, if p.does == 5 { r.way.length + 100.0 - r.race.done.iter().position(|d| d.0 == *id).unwrap_or(9) as f32 } else { p.s })).collect();
    all.push((room.me, if r.me.done.is_some() { r.way.length + 100.0 - r.race.done.iter().position(|d| d.0 == room.me).unwrap_or(9) as f32 } else { r.me.s(&r.way) }));
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all
}
