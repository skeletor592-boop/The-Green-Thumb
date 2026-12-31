//! A round as this machine sees it: the hall, its own player, and what just happened.

use crate::{
    hall::{Body, Did, Hall, Host, Mode, News, Plan, Stage, clock, heard, keeper_of},
    warden::{Bot, Fx, Hands, Pose, Warden},
};
use oz_arcade::prelude::*;

pub const WARD: Do = Do::first(0);
pub const DASH: Do = Do::first(1);
pub const FLARE: Do = Do::first(2);
pub const JUMP: Do = Do::first(3);

/// How the last round went, for the page after it.
#[derive(Clone, Debug, Default)]
pub struct Last {
    pub won: bool,
    pub halls: u8,
    pub seconds: f32,
    pub parries: u32,
    pub hurts: u32,
    pub streak: u32,
    pub keeper: u8,
    pub best: bool,
}

#[derive(Resource)]
pub struct Round {
    pub no: u32,
    pub host: Option<Host>,
    pub hall: Hall,
    pub me: Warden,
    pub bot: Option<Bot>,
    pub fx: Vec<Fx>,
    pub news: Vec<News>,
    pub others: Vec<(u8, Pose)>,
    /// The hall's own clock, and steps since the round began.
    pub now: f32,
    pub steps: f32,
    pub last: Option<Last>,
    pub counted: bool,
}

impl Default for Round {
    fn default() -> Self {
        let plan = Plan::default();
        Self { no: 0, host: None, hall: Host::new(plan, 1).hall, me: Warden::new(1, false, 0, 1), bot: None, fx: Vec::new(), news: Vec::new(), others: Vec::new(), now: 0.0, steps: 0.0, last: None, counted: false }
    }
}

pub fn run(mut r: ResMut<Round>, mut room: ResMut<Room>, plan: Res<Plan>, play: Res<Play>, settings: Res<Settings>, menu: Res<oz_arcade::controls::Menu>, mut profile: ResMut<Profile>, time: Res<Time>) {
    let r = &mut *r;
    if r.no != room.round() {
        let bot = r.bot.take();
        *r = Round { no: room.round(), last: r.last.take(), bot, ..default() };
        let seed = room.round() as u64 * 77 + std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs());
        let host = Host::new(*plan, seed);
        r.hall = host.hall.clone();
        r.host = room.hosting().then_some(host);
        r.me = Warden::new(plan.hard, plan.mode == Mode::Practice, room.me, seed ^ room.me as u64);
    }
    let dt = time.delta_secs().min(0.05);
    r.fx.clear();
    r.steps = (room.time() * 60.0) as f32;
    r.others = room.others();
    let ready = r.steps >= 0.0;
    if ready && let Some(host) = &mut r.host {
        let mut bodies = vec![Body { id: room.me, at: r.me.at.xz(), up: !r.me.down }];
        bodies.extend(r.others.iter().map(|(id, p)| Body { id: *id, at: p.at.xz(), up: !p.down }));
        bodies.sort_by_key(|b| b.id);
        let dids: Vec<(u8, Did)> = room.hear();
        for n in host.step(r.steps, &bodies, dids) {
            room.tell(&n);
        }
        r.hall = host.hall.clone();
        room.publish(|| host.hall.clone());
    } else if let Some((_, hall)) = room.learn::<Hall>() {
        r.hall = hall;
    }
    r.now = clock(r.hall.keeper, r.steps.max(0.0));
    r.news = room.news();
    let mut fx = std::mem::take(&mut r.fx);
    for n in &r.news {
        if r.host.is_none() {
            heard(&mut r.hall, n, r.now);
        }
        r.me.hear(n, room.me, &r.hall, &mut fx);
        if let News::Stage(Stage::Won | Stage::Lost) = n {
            finish(&mut r.last, &r.hall, &r.me, r.steps, &mut profile);
        }
        if let News::Stage(Stage::Keeper) = n {
            profile.most(&format!("met{}", r.hall.keeper), 1);
        }
        if let News::Out { what: crate::hall::Mark::Keeper, .. } = n {
            profile.most(&format!("beat{}", r.hall.keeper), r.hall.plan.hard as i64 + 1);
        }
    }
    let help = if menu.device.is_pad() { settings.get("aim_help") } else { 0.25 };
    let mut hands = Hands { step: play.step, look: play.look, ward: play.held(WARD), parry: play.hit(WARD), dash: play.hit(DASH), flare: play.hit(FLARE), jump: play.hit(JUMP), help };
    if let Some(bot) = &mut r.bot {
        hands = bot.hands(&r.me, &r.hall, r.steps, dt);
        if r.me.offer.len() == 3 && r.now - r.hall.since > 150.0 && r.me.choose(1) {
            room.say(&Did::Chose);
        }
    }
    // Before it begins there is only looking around.
    if !ready {
        r.me.yaw -= hands.look.x;
        r.me.pitch = (r.me.pitch + hands.look.y).clamp(-1.4, 1.4);
    } else {
        if hands.parry && !r.me.offer.is_empty() && r.now - r.hall.since > 30.0 && let Some(n) = pointed(r) {
            hands.parry = false;
            r.me.choose(n);
            fx.push(Fx::Up);
            room.say(&Did::Chose);
        }
        let (did, more) = r.me.step(&hands, &r.hall, r.steps, dt);
        fx.extend(more);
        for d in did {
            room.say(&d);
        }
    }
    room.pose(&r.me.pose());
    r.fx = fx;
    // Everyone sees how it ended, and then it is back to the room.
    if matches!(r.hall.stage, Stage::Won | Stage::Lost) && r.now - r.hall.since > 260.0 && room.hosting() && !r.counted {
        r.counted = true;
        room.finish();
    }
}

fn finish(last: &mut Option<Last>, hall: &Hall, me: &Warden, steps: f32, profile: &mut Profile) {
    let won = hall.stage == Stage::Won;
    let (plan, seconds) = (hall.plan, steps / 60.0);
    let mut best = false;
    if won {
        match plan.mode {
            Mode::Lamps => {
                profile.most("acts", plan.act as i64 + 1);
                best = profile.least(&format!("act{}-{}", plan.act, plan.hard), (seconds * 10.0) as i64);
            }
            Mode::EveryOne => best = profile.least(&format!("every-{}", plan.hard), (seconds * 10.0) as i64),
            Mode::Practice => best = profile.least(&format!("time{}-{}", plan.keeper, plan.hard), (seconds * 10.0) as i64),
            Mode::Endless => {}
        }
    }
    if plan.mode == Mode::Endless {
        best = profile.most(&format!("endless-{}", plan.hard), hall.no as i64);
    }
    profile.most("streak", me.best as i64);
    profile.save();
    *last = Some(Last { won, halls: hall.no + won as u8, seconds, parries: me.parries, hurts: me.hurts, streak: me.best, keeper: hall.keeper, best });
}

/// The page with the result comes up once the round is over.
pub fn after(r: Res<Round>, room: Res<Room>, mut shell: ResMut<Shell>) {
    let over = room.playing() && r.last.is_some() && matches!(r.hall.stage, Stage::Won | Stage::Lost);
    if over && shell.results.is_none() {
        shell.results = Some(crate::pages::RESULT);
    }
}

/// Where the three panes stand.
pub fn panes_at(n: usize) -> Vec3 {
    let a = (n as f32 - 1.0) * 0.62;
    Vec3::new(a.sin() * 6.0, 1.7, -a.cos() * 6.0)
}

/// The pane this player looks at.
pub fn pointed(r: &Round) -> Option<usize> {
    let (eye, aim) = (r.me.eye(), r.me.aim());
    (0..r.me.offer.len()).map(|n| (n, (panes_at(n) - eye).angle_between(aim))).filter(|(_, a)| *a < 0.3).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(n, _)| n)
}

/// What is over there when nobody is playing: some hall, by the hour.
pub fn idle_keeper(seconds: f32) -> u8 {
    keeper_of(Plan { mode: Mode::Endless, ..default() }, ((seconds / 24.0) as u32 % 18) as u8)
}
