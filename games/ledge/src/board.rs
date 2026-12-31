//! The numbers around the edge of a run.

use crate::{
    pages::clock,
    race::{Mode, News, Stage, deadline, medals, title},
    round::{BACK, JUMP, Round, SLIDE, places},
    runner::Fx,
    way::{BRINGS, DISTRICTS, What},
};
use oz_arcade::{controls::Menu, prelude::*};

const GOLD: Vec3 = Vec3::new(1.0, 0.8, 0.3);
const RED: Vec3 = Vec3::new(1.0, 0.2, 0.15);
const GREY: Vec3 = Vec3::splat(0.75);

#[derive(Default)]
pub struct Memo {
    district: u8,
    sign: f32,
    pop: (f32, String, Vec3),
    from: u32,
}

pub fn show(mut hud: ResMut<Hud>, r: Res<Round>, room: Res<Room>, easel: Res<Easel>, settings: Res<Settings>, menu: Res<Menu>, time: Res<Time>, mut m: Local<Memo>) {
    if !room.playing() {
        *m = default();
        return;
    }
    let dt = time.delta_secs();
    let me = &r.me;
    let race = &r.race;
    let s = me.s(&r.way);
    let late = race.plan.mode == Mode::Overtime;
    let here = &r.way.roofs[me.last as usize];
    // The clock, or how far the deadline is.
    if late {
        hud.loud(At::Top, Vec2::new(0.0, 30.0), 40.0, Vec3::ONE, format!("{:.0} M", s.max(0.0)));
        let gap = s - deadline(r.t.max(0.0));
        if !r.out {
            hud.word(At::Top, Vec2::new(0.0, 66.0), 17.0, if gap < 15.0 { RED } else { GREY }, format!("THE DEADLINE IS {gap:.0} M BEHIND"));
        }
    } else {
        let t = me.done.unwrap_or(r.t.max(0.0));
        let m = medals(r.way.length, race.spec().hard);
        let ink = if t <= m[0] { GOLD } else if t <= m[1] { Vec3::new(0.85, 0.9, 1.0) } else if t <= m[2] { Vec3::new(0.95, 0.6, 0.35) } else { Vec3::ONE };
        hud.loud(At::Top, Vec2::new(0.0, 30.0), 40.0, ink, clock(t));
        // The way, and who is where on it.
        let w = 420.0;
        hud.bar(At::Top, Vec2::new(-w * 0.5, 62.0), Vec2::new(w, 6.0), s / r.way.length, GOLD);
        for (id, p) in &r.others {
            hud.diamond(At::Top, Vec2::new((p.s / r.way.length).clamp(0.0, 1.0) * w - w * 0.5, 65.0), 6.0, room.color(*id), 1.0);
        }
    }
    let name = if late { "OVERTIME".into() } else { title(race.plan.level) };
    hud.word(At::TopLeft, Vec2::new(28.0, 28.0), 17.0, GREY, name);
    if room.seats().len() > 1 {
        for (i, (id, far)) in places(&r, &room).iter().enumerate() {
            let y = 34.0 + i as f32 * 25.0;
            let what = if race.done.iter().any(|d| d.0 == *id) { "AT WORK".into() } else if race.out.iter().any(|o| o.0 == *id) { "OUT".into() } else if *id == room.me { format!("{far:.0} M") } else { format!("{:+.0} M", far - s) };
            hud.word(At::TopRight, Vec2::new(-120.0, y), 17.0, room.color(*id), format!("{}. {}", i + 1, room.name(*id)));
            hud.word(At::TopRight, Vec2::new(-28.0, y), 15.0, GREY, what);
        }
    }
    // The row, the grip, the pace.
    let row = if race.plan.mode == Mode::Together { race.row } else { me.row };
    for i in 0..5 {
        let on = row > 0 && (i < row % 5 || row % 5 == 0);
        hud.diamond(At::BottomLeft, Vec2::new(44.0 + i as f32 * 26.0, -74.0), if on { 10.0 } else { 7.0 }, if on { GOLD } else { Vec3::splat(0.2) }, 0.95);
    }
    hud.word(At::BottomLeft, Vec2::new(30.0, -46.0), 15.0, if row > 0 { GOLD } else { GREY }, if row > 0 { format!("{row} IN A ROW") } else { "LAST STEPS".into() });
    if me.grip {
        hud.loud(At::BottomLeft, Vec2::new(30.0, -106.0), 22.0, Vec3::new(0.5, 1.0, 0.7), "GRIP");
    }
    let fast = ((me.vel.xz().length() - 3.0) / 9.0).clamp(0.0, 1.0);
    hud.bar(At::BottomRight, Vec2::new(-210.0, -44.0), Vec2::new(180.0, 8.0), fast, if me.pace >= 11.0 { GOLD } else { Vec3::new(0.6, 0.85, 1.0) });
    hud.word(At::BottomRight, Vec2::new(-30.0, -64.0), 15.0, GREY, if me.pace >= 11.0 { "IN STRIDE" } else { "PACE" });
    hud.disc(At::Middle, Vec2::ZERO, 2.0, Vec3::ONE, 0.6, 0.0);
    for fx in &r.fx {
        match fx {
            Fx::Last(n, paid) => m.pop = (1.0, if *n > 1 { format!("LAST STEP X{n}  +{paid}") } else { format!("LAST STEP  +{paid}") }, GOLD),
            Fx::Grip => hud.toast("A GRIP: YOUR HANDS CATCH THE NEXT LEDGE YOU MISS", Vec3::new(0.5, 1.0, 0.7)),
            Fx::Caught => m.pop = (1.2, "CAUGHT IT".into(), Vec3::new(0.5, 1.0, 0.7)),
            Fx::Roll => m.pop = (0.8, "ROLLED".into(), Vec3::ONE),
            Fx::Fall if r.out => hud.toast("THE DEADLINE HAS YOU", RED),
            Fx::Door => hud.toast(if me.falls == 0 { "AT WORK, AND NOT A SCRATCH ON YOU" } else { "AT WORK" }, GOLD),
            _ => {}
        }
    }
    for n in &r.news {
        match n {
            News::Done(id, t, place) if *id != room.me => hud.toast(format!("{} IS AT WORK: {}, {}", room.name(*id), clock(*t), ["FIRST", "SECOND", "THIRD"].get(*place as usize).unwrap_or(&"LATER")), room.color(*id)),
            News::Out(id, far) if *id != room.me => hud.toast(format!("THE DEADLINE TOOK {} AT {far:.0} M", room.name(*id)), room.color(*id)),
            _ => {}
        }
    }
    if m.pop.0 > 0.0 {
        m.pop.0 -= dt;
        hud.write(At::Middle, Vec2::new(0.0, 90.0 - (1.0 - m.pop.0) * 20.0), 26.0, m.pop.2, (m.pop.0 * 2.0).min(1.0), m.pop.1.clone(), true);
    }
    // A new district says what it brings.
    if m.district != here.district + 1 {
        (m.district, m.sign, m.from) = (here.district + 1, 5.0, me.falls);
    }
    if m.sign > 0.0 {
        m.sign -= dt;
        let a = m.sign.min(1.0);
        hud.write(At::Middle, Vec2::new(0.0, -170.0), 46.0, Vec3::ONE, a, DISTRICTS[here.district as usize % 6], true);
        hud.write(At::Middle, Vec2::new(0.0, -130.0), 18.0, GOLD, a, BRINGS[here.district as usize % 6], false);
    }
    if r.t < 0.0 {
        hud.loud(At::Middle, Vec2::new(0.0, 40.0), 64.0, Vec3::ONE, format!("{:.0}", (-r.t).ceil()));
    } else if r.t < 0.8 {
        hud.loud(At::Middle, Vec2::new(0.0, 40.0), 64.0, GOLD, "RUN");
    }
    if race.stage == Stage::Closing && me.done.is_none() && race.plan.mode == Mode::Race {
        hud.word(At::Top, Vec2::new(0.0, 92.0), 18.0, RED, format!("{:.0} SECONDS LEFT", (crate::race::WAIT - (r.t - race.since)).max(0.0)));
    }
    if (r.out || me.done.is_some()) && race.stage != Stage::Over && room.seats().len() > 1 {
        hud.word(At::Bottom, Vec2::new(0.0, -100.0), 18.0, GREY, "WAITING FOR THE OTHERS");
    }
    // What to press, on the first morning.
    if settings.on("show_tips") && race.plan.level == 0 && !late && me.done.is_none() {
        let (jump, slide, back) = (menu.prompt(&settings, JUMP), menu.prompt(&settings, SLIDE), menu.prompt(&settings, BACK));
        let ahead = |w: What| here.thing(w).map(|z| z - here.local(me.at.xz()).y).is_some_and(|d| d > 0.0 && d < 14.0);
        let tip = if me.falls > m.from { format!("{back} PUTS YOU BACK ON THE LAST ROOF") } else if ahead(What::Girder) { format!("HOLD {slide} TO SLIDE UNDER THE GIRDER") } else if ahead(What::Vent) { format!("TAP {jump} TO HOP THE VENT") } else if me.lasts < 4 { format!("TAP {jump} FOR A HOP, HOLD IT FOR A LEAP. THE LATER YOU JUMP, THE BETTER IT PAYS") } else if s < 160.0 { "GOLD PAPER MARKS THE NEXT ROOF".into() } else { String::new() };
        hud.word(At::Bottom, Vec2::new(0.0, -100.0), 19.0, Vec3::ONE, tip);
    }
    if settings.on("show_names") {
        for (id, p) in &r.others {
            if let Some(q) = hud.find(&easel.eye, easel.fov, p.at + Vec3::Y * 2.3) {
                hud.write(At::Share(q), Vec2::ZERO, 15.0, room.color(*id), 0.9, room.name(*id), false);
            }
        }
    }
}
