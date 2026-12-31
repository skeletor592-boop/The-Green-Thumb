//! What is chosen before a round, the page after it, and the book of keepers.

use crate::{
    hall::{Mode, Plan},
    plays::plays,
    round::Round,
    shards::Light,
};
use oz_arcade::prelude::*;

pub const RESULT: u8 = 0;
pub const BOOK: u8 = 1;

const MODES: [(Mode, &str, &str); 4] = [
    (Mode::Lamps, "THE LAMPS", "SIX HALLS: LESSER LIGHTS, THEN THEIR KEEPER, THEN A PANE OF GLASS TO CHOOSE."),
    (Mode::EveryOne, "EVERY ONE", "ALL EIGHTEEN KEEPERS, ONE AFTER ANOTHER."),
    (Mode::Endless, "ENDLESS", "THE HALLS AGAIN AND AGAIN, FASTER EACH TIME."),
    (Mode::Practice, "PRACTICE", "ANY KEEPER YOU HAVE MET. NO HEARTS ARE LOST."),
];
const HARD: [&str; 3] = ["CALM", "NORMAL", "SHARP"];
const ACTS: [&str; 3] = ["FIRST", "SECOND", "THIRD"];

fn mode(plan: &Plan) -> usize {
    MODES.iter().position(|m| m.0 == plan.mode).unwrap_or(0)
}

fn open_acts(profile: &Profile) -> u8 {
    (profile.get("acts") + 1).clamp(1, 3) as u8
}

fn met(profile: &Profile, k: u8) -> bool {
    k == 0 || profile.has(&format!("met{k}"))
}

fn clock(tenths: i64) -> String {
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

pub fn setup(world: &World) -> Vec<Item<Act>> {
    let plan = world.resource::<Plan>();
    let mut items = vec![Item::new("GAME", Act::Own(0)).turns(MODES[mode(plan)].1)];
    match plan.mode {
        Mode::Lamps => items.push(Item::new("ACT", Act::Own(1)).turns(ACTS[plan.act as usize % 3])),
        Mode::Practice => items.push(Item::new("KEEPER", Act::Own(2)).turns(plays()[plan.keeper as usize % 18].name)),
        _ => {}
    }
    items.push(Item::new("LEVEL", Act::Own(3)).turns(HARD[plan.hard as usize % 3]));
    items
}

pub fn brief(world: &World) -> Vec<Line> {
    let (plan, profile) = (world.resource::<Plan>(), world.resource::<Profile>());
    let accent = oz_arcade::game::game().accent;
    let mut out = vec![big(MODES[mode(plan)].1, 24.0, accent), line(MODES[mode(plan)].2), gap()];
    let best = |key: String| if profile.has(&key) { clock(profile.get(&key)) } else { "-".into() };
    match plan.mode {
        Mode::Lamps => {
            for p in &plays()[plan.act as usize % 3 * 6..][..6] {
                out.push(pair(p.name, if profile.has(&format!("beat{}", plays().iter().position(|q| q.key == p.key).unwrap_or(0))) { "BEATEN" } else { "" }).size(15.0));
            }
            out.extend([gap(), pair("BEST TIME", best(format!("act{}-{}", plan.act, plan.hard)))]);
            if open_acts(profile) < 3 {
                out.push(line("THE NEXT ACT OPENS WHEN THIS ONE IS WON.").size(14.0).color(Vec3::splat(0.6)));
            }
        }
        Mode::Practice => {
            let p = &plays()[plan.keeper as usize % 18];
            out.extend([big(p.name, 20.0, Vec3::ONE), line(p.about), line(p.hint).color(accent), gap(), pair("BEST TIME", best(format!("time{}-{}", plan.keeper, plan.hard)))]);
        }
        Mode::EveryOne => out.push(pair("BEST TIME", best(format!("every-{}", plan.hard)))),
        Mode::Endless => out.push(pair("MOST HALLS", profile.get(&format!("endless-{}", plan.hard)).to_string())),
    }
    out.extend([gap(), line(["SLOWER, WITH A LONG MOMENT FOR EACH PARRY.", "AS IT WAS MEANT.", "FASTER, AND YOU HAVE TO MEAN IT."][plan.hard as usize % 3]).size(15.0)]);
    out
}

pub fn act(world: &mut World, n: u16, by: i32) {
    let by = if by == 0 { 1 } else { by };
    if n == oz_arcade::shell::TAB_ACT {
        return;
    }
    let profile = world.resource::<Profile>().clone();
    let mut plan = world.resource_mut::<Plan>();
    match n {
        0 => plan.mode = MODES[(mode(&plan) as i32 + by).rem_euclid(4) as usize].0,
        1 => plan.act = (plan.act as i32 + by).rem_euclid(open_acts(&profile) as i32) as u8,
        2 => loop {
            plan.keeper = (plan.keeper as i32 + by).rem_euclid(18) as u8;
            if met(&profile, plan.keeper) {
                break;
            }
        },
        3 => plan.hard = (plan.hard as i32 + by).rem_euclid(3) as u8,
        _ => {}
    }
}

pub fn pack(world: &World) -> Vec<u8> {
    let p = world.resource::<Plan>();
    vec![mode(p) as u8, p.act, p.keeper, p.hard]
}

pub fn unpack(world: &mut World, bytes: &[u8]) {
    if let [m, act, keeper, hard] = *bytes {
        let plan = Plan { mode: MODES[m as usize % 4].0, act: act % 3, keeper: keeper % 18, hard: hard % 3 };
        if *world.resource::<Plan>() != plan {
            *world.resource_mut::<Plan>() = plan;
        }
    }
}

pub fn page(world: &World, n: u8) -> View<Act> {
    let accent = oz_arcade::game::game().accent;
    match n {
        RESULT => {
            let last = world.resource::<Round>().last.clone().unwrap_or_default();
            let room = world.resource::<Room>();
            let mut v = View::new(if last.won { "THE LAMPS ARE LIT" } else { "THE HALL IS DARK" }, accent);
            v.sub = if last.best { "THE BEST SO FAR!".into() } else if last.won { "WELL DONE".into() } else { format!("{} STILL HAS ITS LAMP", plays()[last.keeper as usize % 18].name) };
            v.clear = true;
            v.low = true;
            if room.hosting() {
                v.items.push(Item::new("AGAIN", Act::Begin));
            }
            v.items.push(Item::new(if room.online() { "BACK TO THE ROOM" } else { "CHOOSE ANOTHER" }, Act::Back));
            v.side = vec![big("HOW IT WENT", 22.0, accent), pair("HALLS", last.halls.to_string()), pair("TIME", clock((last.seconds * 10.0) as i64)), pair("PARRIES", last.parries.to_string()), pair("LONGEST RUN OF PARRIES", last.streak.to_string()), pair("TIMES HIT", last.hurts.to_string())];
            v
        }
        _ => {
            let profile = world.resource::<Profile>();
            let mut v = View::new("THE KEEPERS", accent);
            v.shape = oz_arcade::ui::Shape::Cards(3);
            v.items = plays().iter().enumerate().map(|(k, p)| {
                let known = met(profile, k as u8);
                Item::new(if known { p.name } else { "???" }, Act::None).value(match profile.get(&format!("beat{k}")) {
                    0 if known => "MET",
                    0 => "NOT MET",
                    1 => "BEATEN: CALM",
                    2 => "BEATEN",
                    _ => "BEATEN: SHARP",
                }).lock(!known)
            }).collect();
            v.side = vec![big("LESSER LIGHTS", 22.0, accent)];
            v.side.extend(Light::ALL.into_iter().flat_map(|l| [line(l.name()).color(accent), line(l.about()).size(14.0)]));
            v.side.extend([gap(), line("GOLD CAN BE SENT BACK. RED GOES THROUGH A WARD. A PARRY STOPS BOTH.")]);
            v
        }
    }
}
