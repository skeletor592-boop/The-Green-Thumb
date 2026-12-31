//! A flight as this machine sees it: the battle, its own ship, and what just happened.

use crate::{
    battle::{Battle, Did, Mode, News, Plan, Seen, Stage},
    book::{Fit, SHIPS},
    pilot::{Bot, Fx, Hands, Pilot, Pose},
};
use oz_arcade::prelude::*;
use oz_core::rng::Rng;

pub const FIRE: Do = Do::first(0);
pub const ROLL: Do = Do::first(1);
pub const PULSE: Do = Do::first(2);
pub const SWAP: Do = Do::first(3);

/// How the last flight went, for the page after it.
#[derive(Clone, Debug, Default)]
pub struct Last {
    pub plan: Plan,
    pub won: bool,
    pub sky: u16,
    pub broken: u16,
    /// Name, color, score, kills.
    pub rows: Vec<(String, Vec3, u32, u16)>,
    pub score: u32,
    pub best: bool,
    /// Ships that opened by this flight.
    pub opened: Vec<&'static str>,
    pub fits: Vec<(Fit, u8)>,
}

#[derive(Resource)]
pub struct Round {
    pub no: u32,
    pub battle: Battle,
    pub me: Pilot,
    pub bot: Option<Bot>,
    pub fx: Vec<Fx>,
    pub news: Vec<News>,
    pub others: Vec<(u8, Pose)>,
    /// Seconds since the start; below 0 before it.
    pub t: f32,
    pub last: Option<Last>,
    pub over: bool,
    pub told: bool,
    /// Bosses this pilot saw break.
    pub broken: u16,
}

impl Default for Round {
    fn default() -> Self {
        Self { no: 0, battle: Battle::default(), me: Pilot::new(0, 0, 1), bot: None, fx: Vec::new(), news: Vec::new(), others: Vec::new(), t: 0.0, last: None, over: false, told: false, broken: 0 }
    }
}

/// The ship this pilot flies.
pub fn ship(profile: &Profile) -> u8 {
    let n = profile.get("ship").clamp(0, SHIPS.len() as i64 - 1) as u8;
    if is_open(profile, n) { n } else { 0 }
}
pub fn is_open(profile: &Profile, ship: u8) -> bool {
    profile.get("bosses") >= SHIPS[ship as usize % SHIPS.len()].opens
}

pub fn run(mut r: ResMut<Round>, mut room: ResMut<Room>, plan: Res<Plan>, play: Res<Play>, menu: Res<oz_arcade::controls::Menu>, settings: Res<Settings>, mut profile: ResMut<Profile>, time: Res<Time>, mut shell: Option<ResMut<Shell>>) {
    let r = &mut *r;
    if r.no != room.round() {
        let (bot, last) = (r.bot.take(), r.last.take());
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_micros() as u64);
        let mut me = Pilot::new(ship(&profile), room.me, seed);
        // Who starts far along the way has found something on it.
        let mut rng = Rng::new(seed ^ 77);
        for _ in 0..if plan.mode == Mode::Bosses { 2 } else { plan.sky as usize * 3 / 2 } {
            me.put_on(Fit::ALL[rng.below(Fit::ALL.len())]);
        }
        *r = Round { no: room.round(), last, bot, me, battle: Battle::new(*plan, seed), ..default() };
    }
    let dt = time.delta_secs().min(0.05);
    r.fx.clear();
    r.news.clear();
    r.t = room.time() as f32;
    r.others = room.others();
    if r.t < 0.0 {
        // Not yet: only the sight moves.
        r.me.aim = (r.me.aim + play.look).clamp(Vec2::new(-0.72, -0.44), Vec2::new(0.72, 0.44));
        room.pose(&r.me.pose());
        return;
    }
    if room.hosting() {
        let (here, dids): (Vec<u8>, Vec<(u8, Did)>) = (room.here().collect(), room.hear());
        let mut seen: Vec<Seen> = r.others.iter().filter(|o| !o.1.down()).map(|(id, p)| Seen { id: *id, at: p.at, vel: p.vel }).collect();
        if r.me.live() {
            seen.push(Seen { id: room.me, at: r.me.at, vel: r.me.vel });
        }
        for n in r.battle.step(r.t, &seen, &here, dids) {
            room.tell(&n);
        }
        room.publish(|| r.battle.clone());
    } else if let Some((_, battle)) = room.learn::<Battle>() {
        r.battle = battle;
    }
    for n in room.news::<News>() {
        r.me.hear(&n, room.me, r.t, &mut r.fx);
        match &n {
            News::BossBroke(..) => {
                r.broken += 1;
                let had = profile.get("bosses");
                profile.set("bosses", had + 1);
                profile.save();
            }
            News::Sky(k) if r.battle.plan.mode == Mode::Way => {
                profile.most("sky", *k as i64);
            }
            // (Gone at once; what the host keeps comes a moment later.)
            News::Broke(id, ..) => r.battle.foes.retain(|f| f.id != *id),
            _ => {}
        }
        r.news.push(n);
    }
    if matches!(r.battle.stage, Stage::Won | Stage::Lost) {
        if !r.told {
            r.told = true;
            finish(r, &room, &mut profile);
            if let Some(shell) = &mut shell {
                shell.results = Some(crate::pages::RESULT);
            }
        }
        if r.t - r.battle.since > 5.0 && room.hosting() && !r.over {
            r.over = true;
            room.finish();
        }
    }
    let mut hands = Hands {
        step: play.step,
        look: play.look,
        fire: play.held(FIRE) != settings.on("auto"),
        roll: play.hit(ROLL),
        pulse: play.hit(PULSE),
        wide: play.hit(SWAP),
        at: None,
        chase: settings.on("chase"),
        keeps: !menu.device.is_pad(),
        help: settings.get("aim_help") * 1.6,
    };
    if let Some(bot) = &mut r.bot {
        let others: Vec<_> = r.others.iter().map(|(_, p)| (p.at, p.down())).collect();
        hands = bot.hands(&r.me, &r.battle, &others, r.t);
    }
    if r.battle.stage == Stage::Won {
        (hands.fire, hands.pulse) = (false, false);
    }
    let live: Vec<Vec2> = r.others.iter().filter(|o| !o.1.down()).map(|o| o.1.at).collect();
    let (fx, dids) = r.me.step(&hands, &r.battle, &live, r.t, dt);
    r.fx.extend(fx);
    for d in dids {
        room.say(&d);
    }
    room.pose(&r.me.pose());
}

fn finish(r: &mut Round, room: &Room, profile: &mut Profile) {
    let b = &r.battle;
    let mut rows: Vec<_> = room
        .seats()
        .iter()
        .map(|s| {
            let (score, kills) = if s.id == room.me { (r.me.score, r.me.kills) } else { r.others.iter().find(|o| o.0 == s.id).map_or((0, 0), |o| (o.1.score, o.1.kills)) };
            (s.name.clone(), room.color(s.id), score, kills)
        })
        .collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.2));
    let had = profile.get("bosses") - r.broken as i64;
    let opened = SHIPS.iter().filter(|s| s.opens > had && s.opens <= profile.get("bosses")).map(|s| s.name).collect();
    let best = profile.most(&format!("best{}{}", b.plan.mode as u8, b.plan.hard), r.me.score as i64);
    profile.most(&format!("far{}{}", b.plan.mode as u8, b.plan.hard), b.sky as i64 + 1);
    if b.stage == Stage::Won {
        profile.most(&format!("won{}", b.plan.mode as u8), b.plan.hard as i64 + 1);
    }
    profile.save();
    let fits = Fit::ALL.into_iter().filter(|f| r.me.fit(*f) > 0).map(|f| (f, r.me.fit(f))).collect();
    r.last = Some(Last { plan: b.plan, won: b.stage == Stage::Won, sky: b.sky, broken: b.broken, rows, score: r.me.score, best, opened, fits });
}
