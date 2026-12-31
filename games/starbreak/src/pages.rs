//! What is chosen before a flight, the hangar, and the page after it.

use crate::{
    battle::{Mode, Plan},
    book::{BOSSES, Hull, SHIPS, SKIES},
    round::{Round, is_open, ship},
};
use oz_arcade::prelude::*;

pub const RESULT: u8 = 0;
pub const HANGAR: u8 = 1;
pub const BOOK: u8 = 2;

const MODES: [(Mode, &str, &str); 3] = [
    (Mode::Way, "THE WAY", "TEN SKIES, EACH WITH THREE WAVES AND A BOSS, TO THE STAR ITSELF. ABOUT TWENTY MINUTES."),
    (Mode::Bosses, "BOSS RUN", "ALL TEN BOSSES, ONE AFTER ANOTHER."),
    (Mode::Endless, "ENDLESS", "ROUND AND ROUND. BOSSES LEARN FROM EACH OTHER, AND NOBODY COMES BACK."),
];
const HARD: [(&str, &str); 3] = [("CADET", "SLOWER BOLTS, FEWER OF THEM"), ("PILOT", "AS IT IS MEANT"), ("ACE", "FASTER, SOONER, TOUGHER")];

fn mode(p: &Plan) -> usize {
    MODES.iter().position(|m| m.0 == p.mode).unwrap_or(0)
}
fn reached(profile: &Profile) -> u8 {
    profile.get("sky").clamp(0, 9) as u8
}

pub fn setup(world: &World) -> Vec<Item<Act>> {
    let plan = world.resource::<Plan>();
    let mut items = vec![Item::new("FLIGHT", Act::Own(0)).turns(MODES[mode(plan)].1), Item::new("PILOTS ARE", Act::Own(1)).turns(HARD[plan.hard as usize % 3].0)];
    if plan.mode == Mode::Way {
        items.push(Item::new("FROM", Act::Own(2)).turns(SKIES[plan.sky as usize % 10].name));
    }
    items
}

pub fn own(world: &World) -> Vec<Item<Act>> {
    let n = ship(world.resource::<Profile>());
    vec![Item::new("YOUR SHIP", Act::Own(3)).turns(SHIPS[n as usize].name)]
}

pub fn brief(world: &World) -> Vec<Line> {
    let (plan, profile) = (world.resource::<Plan>(), world.resource::<Profile>());
    let accent = oz_arcade::game::game().accent;
    let mut out = vec![big(MODES[mode(plan)].1, 24.0, accent), line(MODES[mode(plan)].2), gap(), pair(HARD[plan.hard as usize % 3].0, "").color(accent), line(HARD[plan.hard as usize % 3].1).size(15.0)];
    let (best, far) = (profile.get(&format!("best{}{}", plan.mode as u8, plan.hard)), profile.get(&format!("far{}{}", plan.mode as u8, plan.hard)));
    out.push(pair("YOUR BEST", if best > 0 { best.to_string() } else { "-".into() }));
    out.push(pair("FARTHEST SKY", if far > 0 { far.to_string() } else { "-".into() }));
    if plan.mode == Mode::Way {
        let s = &SKIES[plan.sky as usize % 10];
        out.extend([gap(), big(s.name, 20.0, Vec3::ONE), line(s.about)]);
        if plan.sky > 0 {
            out.push(line("YOU START WITH WHAT YOU WOULD HAVE FOUND ON THE WAY.").size(14.0).color(Vec3::splat(0.6)));
        }
    }
    let s = &SHIPS[ship(profile) as usize];
    out.extend([gap(), big(s.name, 20.0, Vec3::ONE), line(s.about)]);
    if let Some(next) = SHIPS.iter().find(|s| s.opens > profile.get("bosses")) {
        out.push(line(format!("THE {} OPENS AFTER {} MORE BOSSES.", next.name, next.opens - profile.get("bosses"))).size(14.0).color(Vec3::splat(0.6)));
    }
    out
}

pub fn act(world: &mut World, n: u16, by: i32) {
    let by = if by == 0 { 1 } else { by.signum() };
    let profile = world.resource::<Profile>().clone();
    let turn = |v: u8, of: i32| (v as i32 + by).rem_euclid(of) as u8;
    let mut plan = world.resource_mut::<Plan>();
    match n {
        0 => {
            plan.mode = MODES[turn(mode(&plan) as u8, 3) as usize].0;
            plan.sky = 0;
        }
        1 => plan.hard = turn(plan.hard, 3),
        2 => plan.sky = turn(plan.sky.min(reached(&profile)), reached(&profile) as i32 + 1),
        3 => {
            let mut k = ship(&profile);
            loop {
                k = turn(k, SHIPS.len() as i32);
                if is_open(&profile, k) {
                    break;
                }
            }
            wear(world, k);
        }
        10..=13 if is_open(&profile, n as u8 - 10) => wear(world, n as u8 - 10),
        _ => {}
    }
}

fn wear(world: &mut World, k: u8) {
    let mut p = world.resource_mut::<Profile>();
    p.set("ship", k as i64);
    p.save();
}

pub fn pack(world: &World) -> Vec<u8> {
    let p = world.resource::<Plan>();
    vec![mode(p) as u8, p.sky, p.hard]
}

pub fn unpack(world: &mut World, bytes: &[u8]) {
    if let [m, sky, hard] = *bytes {
        let plan = Plan { mode: MODES[m as usize % 3].0, sky: sky % 10, hard: hard % 3 };
        if *world.resource::<Plan>() != plan {
            *world.resource_mut::<Plan>() = plan;
        }
    }
}

pub fn page(world: &World, n: u8) -> View<Act> {
    match n {
        RESULT => result(world),
        HANGAR => hangar(world),
        _ => book(),
    }
}

fn hangar(world: &World) -> View<Act> {
    let profile = world.resource::<Profile>();
    let accent = oz_arcade::game::game().accent;
    let mut v = View::new("THE HANGAR", accent);
    v.sub = format!("{} BOSSES BROKEN SO FAR", profile.get("bosses"));
    v.clear = true;
    v.low = true;
    let on = ship(profile);
    for (i, s) in SHIPS.iter().enumerate() {
        let open = is_open(profile, i as u8);
        let mut it = Item::new(s.name, Act::Own(10 + i as u16)).lock(!open).mark(open && i as u8 == on);
        it.value = if open { if i as u8 == on { "YOURS".into() } else { String::new() } } else { format!("AT {} BOSSES", s.opens) };
        v.items.push(it);
    }
    v.items.push(Item::new("BACK", Act::Back));
    let s = &SHIPS[on as usize];
    v.side.extend([big(s.name, 24.0, accent), line(s.about), gap()]);
    for (what, k) in [("SPEED", (s.speed - 18.0) / 10.0), ("TURNS", s.quick / 15.0), ("HULL", s.hull as f32 / 5.0), ("DANGER RING", s.graze / 3.6), ("ROLL HIDES", s.hides / 0.8)] {
        v.side.extend([line(what).size(14.0), bar(k, accent)]);
    }
    v
}

fn book() -> View<Act> {
    let accent = oz_arcade::game::game().accent;
    let mut v = View::new("WHO COMES", accent);
    v.sub = "WHAT RED IS THEIRS. ONLY THE BRIGHT DOT OF YOUR SHIP CAN BE HIT".into();
    v.items.push(Item::new("BACK", Act::Back));
    for b in &BOSSES {
        v.items.push(Item::new(b.name, Act::None).value(b.about));
    }
    v.side.push(big("SHIPS", 22.0, accent));
    v.side.extend(Hull::ALL.map(|h| pair(h.nature().name, h.nature().about).size(15.0)));
    v
}

fn result(world: &World) -> View<Act> {
    let last = world.resource::<Round>().last.clone().unwrap_or_default();
    let room = world.resource::<Room>();
    let accent = oz_arcade::game::game().accent;
    let mut v = View::new(if last.won { "THE STAR IS QUIET" } else { "SHOT DOWN" }, accent);
    v.sub = if last.best { "YOUR BEST SO FAR!".into() } else { format!("{} - SKY {}: {}", MODES[mode(&last.plan)].1, last.sky + 1, SKIES[last.sky as usize % 10].name) };
    v.clear = true;
    v.low = true;
    if room.hosting() {
        v.items.push(Item::new("AGAIN", Act::Begin));
    }
    v.items.push(Item::new(if room.online() { "BACK TO THE ROOM" } else { "CHOOSE ANOTHER" }, Act::Back));
    v.items.push(Item::new("THE HANGAR", Act::Go(Page::Game(HANGAR))));
    v.side.push(big(if last.rows.len() > 1 { "THE SQUADRON" } else { "YOUR FLIGHT" }, 22.0, accent));
    if last.rows.len() > 1 {
        for (i, (name, ink, score, kills)) in last.rows.iter().enumerate() {
            v.side.push(pair(format!("{}. {name}", i + 1), format!("{score}   {kills} DOWN")).color(*ink));
        }
        v.side.push(gap());
    }
    v.side.extend([pair("SCORE", last.score.to_string()), pair("BOSSES BROKEN", last.broken.to_string()), pair("SKY", format!("{} OF 10", last.sky as usize % 10 + 1))]);
    for s in &last.opened {
        v.side.push(big(format!("THE {s} IS YOURS NOW"), 19.0, Vec3::new(1.0, 0.8, 0.3)));
    }
    if !last.fits.is_empty() {
        v.side.push(gap());
        v.side.push(line("FITTED").size(14.0).color(Vec3::splat(0.6)));
        v.side.push(line(last.fits.iter().map(|(f, n)| if *n > 1 { format!("{} II", f.name()) } else { f.name().into() }).collect::<Vec<_>>().join(", ")).size(15.0));
    }
    v
}
