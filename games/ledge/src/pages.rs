//! What is chosen before a run, and the page after it.

use crate::{
    race::{COMMUTES, LEVELS, Mode, Plan, TODAY, WHOLE, day, medals, spec, title},
    round::Round,
    way::{BRINGS, lay},
};
use oz_arcade::prelude::*;

pub const RESULT: u8 = 0;

const MODES: [(Mode, &str, &str); 3] = [
    (Mode::Race, "RACE", "FIRST TO THE OFFICE. ALONE: AGAINST THE CLOCK."),
    (Mode::Together, "TOGETHER", "ONE CLOCK AND ONE ROW FOR ALL: EVERY LAST STEP OF ANYBODY COUNTS. IT ENDS WHEN ALL ARE AT WORK."),
    (Mode::Overtime, "OVERTIME", "ROOFS WITHOUT END, AND THE DEADLINE COMES AFTER YOU. IT ONLY GETS FASTER."),
];
const MEDALS: [(&str, Vec3); 4] = [("NO MEDAL", Vec3::splat(0.5)), ("BRONZE", Vec3::new(0.85, 0.5, 0.25)), ("SILVER", Vec3::new(0.8, 0.85, 0.9)), ("GOLD", Vec3::new(1.0, 0.78, 0.25))];

pub fn clock(seconds: f32) -> String {
    let c = (seconds * 100.0) as i64;
    format!("{}:{:02}.{:02}", c / 6000, c / 100 % 60, c % 100)
}

fn mode(plan: &Plan) -> usize {
    MODES.iter().position(|m| m.0 == plan.mode).unwrap_or(0)
}

/// Commutes that are open: every one finished, and the next.
fn open(profile: &Profile) -> u8 {
    (0..COMMUTES).filter(|n| profile.has(&format!("time{n}"))).max().map_or(1, |n| (n + 2).min(COMMUTES))
}
fn is_open(profile: &Profile, level: u8) -> bool {
    level < open(profile) || level == TODAY || (level == WHOLE && open(profile) == COMMUTES && profile.has(&format!("time{}", COMMUTES - 1)))
}

pub fn setup(world: &World) -> Vec<Item<Act>> {
    let plan = world.resource::<Plan>();
    let mut items = vec![Item::new("GAME", Act::Own(0)).turns(MODES[mode(plan)].1)];
    if plan.mode != Mode::Overtime {
        items.push(Item::new("THE WAY", Act::Own(1)).turns(title(plan.level)));
    }
    items
}

pub fn brief(world: &World) -> Vec<Line> {
    let (plan, profile) = (world.resource::<Plan>(), world.resource::<Profile>());
    let accent = oz_arcade::game::game().accent;
    let mut out = vec![big(MODES[mode(plan)].1, 24.0, accent), line(MODES[mode(plan)].2), gap()];
    if plan.mode == Mode::Overtime {
        out.push(pair("FARTHEST", format!("{} M", profile.get("far"))));
        return out;
    }
    let spec = spec(plan.level, day());
    let length = lay(spec).length;
    out.push(big(title(plan.level), 20.0, Vec3::ONE));
    match plan.level {
        WHOLE => out.push(line("ALL SIX DISTRICTS IN ONE RUN.")),
        TODAY => out.push(line("A NEW WAY EVERY DAY, THE SAME FOR EVERYBODY.")),
        n => out.push(line(format!("HERE COMES {}", BRINGS[n as usize / 3 % 6]))),
    }
    out.extend([gap(), pair("LENGTH", format!("{length:.0} M"))]);
    for (i, m) in medals(length, spec.hard).iter().enumerate() {
        let (name, ink) = MEDALS[3 - i];
        out.push(pair(name, clock(*m)).color(ink));
    }
    let key = if plan.level == TODAY { format!("today{}", day()) } else { format!("time{}", plan.level) };
    out.push(pair("YOUR BEST", if profile.has(&key) { clock(profile.get(&key) as f32 / 100.0) } else { "-".into() }));
    if open(profile) < COMMUTES {
        out.extend([gap(), line("GET TO WORK ONCE TO OPEN THE NEXT WAY.").size(14.0).color(Vec3::splat(0.6))]);
    }
    out
}

pub fn act(world: &mut World, n: u16, by: i32) {
    let by = if by == 0 { 1 } else { by.signum() };
    let profile = world.resource::<Profile>().clone();
    let mut plan = world.resource_mut::<Plan>();
    match n {
        0 => plan.mode = MODES[(mode(&plan) as i32 + by).rem_euclid(3) as usize].0,
        1 => loop {
            plan.level = (plan.level as i32 + by).rem_euclid(LEVELS as i32) as u8;
            if is_open(&profile, plan.level) {
                break;
            }
        },
        2 => {
            // The next way, straight from the result.
            let next = plan.level + 1;
            if is_open(&profile, next) {
                plan.level = next;
            }
            world.resource_mut::<Shell>().back();
        }
        _ => {}
    }
}

pub fn pack(world: &World) -> Vec<u8> {
    let p = world.resource::<Plan>();
    vec![mode(p) as u8, p.level]
}

pub fn unpack(world: &mut World, bytes: &[u8]) {
    if let [m, level] = *bytes {
        let plan = Plan { mode: MODES[m as usize % 3].0, level: level % LEVELS };
        if *world.resource::<Plan>() != plan {
            *world.resource_mut::<Plan>() = plan;
        }
    }
}

pub fn page(world: &World, _: u8) -> View<Act> {
    let accent = oz_arcade::game::game().accent;
    let last = world.resource::<Round>().last.clone().unwrap_or_default();
    let room = world.resource::<Room>();
    let late = last.plan.mode == Mode::Overtime;
    let mut v = View::new(if late { "THE DEADLINE" } else if last.mine.is_some() { "AT WORK" } else { "TOO LATE" }, accent);
    v.sub = if last.best { "YOUR BEST SO FAR!".into() } else if late { "EVERYBODY MEETS IT IN THE END".into() } else { title(last.plan.level) };
    v.clear = true;
    v.low = true;
    if room.hosting() {
        v.items.push(Item::new("AGAIN", Act::Begin));
        if !late && last.mine.is_some() && last.plan.level < WHOLE {
            v.items.push(Item::new("THE NEXT WAY", Act::Own(2)));
        }
    }
    v.items.push(Item::new(if room.online() { "BACK TO THE ROOM" } else { "CHOOSE ANOTHER" }, Act::Back));
    let tell = |x: f32| if late { format!("{x:.0} M") } else { clock(x) };
    if last.rows.len() > 1 {
        v.side.push(big("WHO WAS FIRST", 22.0, accent));
        for (i, (name, ink, time, points)) in last.rows.iter().enumerate() {
            v.side.push(pair(format!("{}. {name}", i + 1), format!("{}   {points} P", time.map_or("NOT IN YET".into(), tell))).color(*ink));
        }
        v.side.push(gap());
    }
    v.side.push(big("YOUR RUN", 22.0, accent));
    if let Some(x) = last.mine {
        v.side.push(pair(if late { "FAR" } else { "TIME" }, tell(x)));
        if !late {
            let (name, ink) = MEDALS[last.medal as usize % 4];
            v.side.push(pair("MEDAL", name).color(ink));
        }
    }
    v.side.extend([pair("LAST STEPS", last.lasts.to_string()), pair("LONGEST ROW", last.row.to_string()), pair("POINTS FOR STYLE", last.points.to_string()), pair("FALLS", last.falls.to_string())]);
    v
}
