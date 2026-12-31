//! The numbers around the edge of a flight.

use crate::{
    battle::{Mode, News, Stage, WAVES},
    book::{BOSSES, Fit, SKIES},
    pilot::Fx,
    round::{FIRE, PULSE, ROLL, Round, SWAP},
    scene::{GOLD, THEIRS, ink},
};
use oz_arcade::{controls::Menu, prelude::*};

const GREY: Vec3 = Vec3::splat(0.72);
const BLUE: Vec3 = Vec3::new(0.4, 0.88, 1.0);

#[derive(Default)]
pub struct Memo {
    /// Big words in the middle: how long, what, what it says below, its color.
    card: (f32, String, String, Vec3),
    pop: (f32, String, Vec3),
    hurt: f32,
    /// What was tried so far, for the hints.
    tried: [bool; 4],
    flown: f32,
}

pub fn show(mut hud: ResMut<Hud>, r: Res<Round>, room: Res<Room>, easel: Res<Easel>, settings: Res<Settings>, menu: Res<Menu>, play: Res<Play>, time: Res<Time>, mut m: Local<Memo>) {
    if !room.playing() {
        *m = default();
        return;
    }
    let dt = time.delta_secs();
    let (me, b) = (&r.me, &r.battle);
    let color = room.color(room.me);
    // ---- The sight: near and far, so that the way between them can be read --------------------
    if me.live() && r.battle.stage != Stage::Won {
        for (far, size, alpha) in [(26.0, 15.0, 0.75), (62.0, 9.0, 0.95)] {
            if let Some(q) = hud.find(&easel.eye, easel.fov, me.here() + me.nose() * far) {
                let at = At::Share(q);
                if me.wide && far > 30.0 {
                    for x in [-1.0, 1.0] {
                        hud.tick(at, Vec2::new(x * 26.0, 0.0), Vec2::new(3.0, 20.0), color * 0.6 + 0.4, alpha, x * 0.3);
                    }
                }
                hud.disc(at, Vec2::ZERO, size, color * 0.6 + 0.4, alpha, 2.0);
                if far > 30.0 {
                    hud.disc(at, Vec2::ZERO, 1.8, Vec3::ONE, 0.9, 0.0);
                }
            }
        }
    }
    // ---- What is left of you ------------------------------------------------------------------
    let hull = me.book().hull.max(me.hull);
    m.hurt = (m.hurt - dt * 1.6).max(0.0);
    let last = me.hull <= 1 && me.live();
    for i in 0..hull {
        let on = i < me.hull;
        let ink = if !on { Vec3::splat(0.16) } else if last { THEIRS * (0.7 + 0.3 * (r.t * 8.0).sin()) } else { color };
        hud.plate(At::BottomLeft, Vec2::new(32.0 + i as f32 * 38.0, -58.0), Vec2::new(32.0, 13.0), ink, 0.95, 4.0);
    }
    hud.word(At::BottomLeft, Vec2::new(32.0, -76.0), 14.0, if last { THEIRS } else { GREY }, if last { "LAST HIT" } else { "HULL" });
    for i in 0..me.most() {
        let at = Vec2::new(44.0 + i as f32 * 30.0, -112.0);
        hud.disc(At::BottomLeft, at, 11.0, BLUE, if i < me.pulses { 0.95 } else { 0.25 }, if i < me.pulses { 0.0 } else { 2.0 });
    }
    let k = if me.pulses >= me.most() { 1.0 } else { me.grazes as f32 / me.cost() as f32 };
    hud.bar(At::BottomLeft, Vec2::new(32.0, -138.0), Vec2::new(150.0, 6.0), k, BLUE);
    hud.word(At::BottomLeft, Vec2::new(32.0, -154.0), 14.0, GREY, if me.pulses >= me.most() { "PULSES FULL".into() } else { format!("PULSE: {} MORE NEAR MISSES", me.cost().saturating_sub(me.grazes)) });
    // ---- What you have ------------------------------------------------------------------------
    let mut y = -72.0;
    for f in Fit::ALL.into_iter().filter(|f| me.fit(*f) > 0) {
        hud.word(At::BottomRight, Vec2::new(-32.0, y), 13.0, ink(f) * 0.7 + 0.2, if me.fit(f) > 1 { format!("{} II", f.name()) } else { f.name().into() });
        y -= 18.0;
    }
    hud.loud(At::TopRight, Vec2::new(-32.0, 34.0), 30.0, Vec3::ONE, me.score.to_string());
    let hot = (me.mult - 1.0) / 7.0;
    hud.loud(At::TopRight, Vec2::new(-32.0, 66.0), 20.0, GREY.lerp(GOLD, hot.clamp(0.0, 1.0)), format!("X{:.0}", me.mult.floor()));
    hud.bar(At::TopRight, Vec2::new(-150.0, 80.0), Vec2::new(118.0, 4.0), me.mult.fract().max((me.mult >= 8.0) as u8 as f32), GOLD);
    for (i, (id, p)) in r.others.iter().enumerate() {
        let y = 112.0 + i as f32 * 26.0;
        hud.word(At::TopRight, Vec2::new(-96.0, y), 16.0, room.color(*id), room.name(*id));
        if p.down() {
            hud.word(At::TopRight, Vec2::new(-32.0, y), 14.0, THEIRS, "POD");
        } else {
            for k in 0..p.hull.min(5) {
                hud.plate(At::TopRight, Vec2::new(-32.0 - k as f32 * 11.0, y), Vec2::new(8.0, 8.0), room.color(*id), 0.9, 2.0);
            }
        }
    }
    // ---- Where on the way ---------------------------------------------------------------------
    let name = SKIES[b.sky as usize % 10].name;
    hud.word(At::TopLeft, Vec2::new(32.0, 30.0), 17.0, Vec3::ONE, if b.plan.mode == Mode::Endless { format!("SKY {}: {name}", b.sky + 1) } else { format!("{} / 10  {name}", b.sky + 1) });
    if b.plan.mode != Mode::Bosses {
        for i in 0..=WAVES {
            let done = i < b.wave || matches!(b.stage, Stage::Broken | Stage::Won);
            let on = i == b.wave && !done;
            let at = Vec2::new(40.0 + i as f32 * 24.0, 56.0);
            let c = if i == WAVES { THEIRS } else { BLUE };
            hud.diamond(At::TopLeft, at, if i == WAVES { 9.0 } else { 6.5 }, if done || on { c } else { Vec3::splat(0.25) }, if on { 0.65 + 0.35 * (r.t * 5.0).sin() } else { 0.95 });
        }
    }
    if let Some(boss) = &b.boss {
        let guns = boss.guns();
        let w = 460.0;
        let head = boss.parts[guns] / boss.full(guns);
        hud.loud(At::Top, Vec2::new(0.0, 26.0), 20.0, if boss.phase == 2 { THEIRS } else { Vec3::ONE }, if boss.phase == 2 { format!("{} IS FURIOUS", boss.book().name) } else { boss.book().name.into() });
        hud.bar(At::Top, Vec2::new(-w * 0.5, 46.0), Vec2::new(w, 9.0), head, if boss.open() { GOLD } else { Vec3::new(0.8, 0.25, 0.2) });
        for n in 0..guns {
            let x = (n as f32 - (guns as f32 - 1.0) * 0.5) * 66.0;
            hud.bar(At::Top, Vec2::new(x - 28.0, 62.0), Vec2::new(56.0, 5.0), boss.parts[n] / boss.full(n), Vec3::new(1.0, 0.45, 0.25));
        }
        let tip = if boss.phase == 0 { "BREAK ITS GUNS" } else if boss.open() { "THE HEART IS OPEN" } else { "IT OPENS AFTER EACH ATTACK" };
        hud.word(At::Top, Vec2::new(0.0, 80.0), 14.0, if boss.open() { GOLD } else { GREY }, tip);
    }
    // ---- Gates --------------------------------------------------------------------------------
    for g in &me.gates {
        if g.at.z < -14.0 && g.at.z > -110.0
            && let Some(q) = hud.find(&easel.eye, easel.fov, g.at + Vec3::Y * 5.2)
        {
            let (name, what, more) = g.what.words();
            let have = me.fit(g.what) > 0;
            hud.write(At::Share(q), Vec2::new(0.0, -9.0), 17.0, ink(g.what) * 0.7 + 0.3, 1.0, if have { format!("{name} II") } else { name.into() }, true);
            hud.write(At::Share(q), Vec2::new(0.0, 9.0), 12.0, Vec3::ONE, 0.9, if have { more } else { what }, false);
        }
    }
    // ---- What just happened -------------------------------------------------------------------
    for n in &r.news {
        match n {
            News::Sky(k) => m.card = (4.0, SKIES[*k as usize % 10].name.into(), SKIES[*k as usize % 10].about.into(), Vec3::ONE),
            News::Wave(k) if *k > 0 => m.card = (1.8, format!("WAVE {}", k + 1), String::new(), BLUE),
            News::Boss(k) => m.card = (4.5, BOSSES[*k as usize % 10].name.into(), BOSSES[*k as usize % 10].about.into(), THEIRS),
            News::BossBroke(k, _) => m.card = (3.6, format!("{} IS BROKEN", BOSSES[*k as usize % 10].name), format!("+{}", (BOSSES[*k as usize % 10].worth as f32 * me.mult.floor()) as u32), GOLD),
            News::Turned(1) => m.pop = (1.6, "ITS HEART LIES OPEN".into(), GOLD),
            News::Turned(_) => m.pop = (1.6, "IT IS FURIOUS".into(), THEIRS),
            News::Patch if me.hull * 2 <= me.book().hull + 1 => m.pop = (1.4, "HULL PATCHED".into(), Vec3::new(0.4, 1.0, 0.55)),
            News::Gates(..) if me.live() => m.pop = (2.2, "THREE GATES. FLY THROUGH ONE".into(), GOLD),
            News::Down(id) if *id != room.me => hud.toast(format!("{} IS DOWN. FLY CLOSE TO THE POD", room.name(*id)), room.color(*id)),
            News::Up(id) if *id != room.me => hud.toast(format!("{} FLIES AGAIN", room.name(*id)), room.color(*id)),
            News::Over(true) => m.card = (5.0, "STARBREAK".into(), "THE STAR IS QUIET. COME HOME".into(), GOLD),
            News::Over(false) => m.card = (5.0, "SHOT DOWN".into(), format!("IN SKY {}: {name}", b.sky + 1), THEIRS),
            _ => {}
        }
    }
    for f in &r.fx {
        match f {
            Fx::Hurt => {
                m.hurt = 1.0;
                m.flown = m.flown.max(0.0);
            }
            Fx::Full => m.pop = (1.2, "A PULSE IS READY".into(), BLUE),
            Fx::Fitted(f) => {
                let (name, what, more) = f.words();
                m.card = (2.6, name.into(), if me.fit(*f) > 1 { more.into() } else { what.into() }, ink(*f));
            }
            Fx::Missed => m.pop = (1.0, "NO GATE".into(), GREY),
            _ => {}
        }
    }
    if m.hurt > 0.0 {
        hud.flash(THEIRS, m.hurt * 0.28);
    }
    if m.card.0 > 0.0 {
        m.card.0 -= dt;
        let a = m.card.0.min(1.0);
        hud.write(At::Middle, Vec2::new(0.0, -176.0), 46.0, m.card.3, a, m.card.1.clone(), true);
        hud.write(At::Middle, Vec2::new(0.0, -138.0), 17.0, Vec3::ONE, a * 0.9, m.card.2.clone(), false);
    }
    if m.pop.0 > 0.0 {
        m.pop.0 -= dt;
        hud.write(At::Middle, Vec2::new(0.0, 128.0), 21.0, m.pop.2, (m.pop.0 * 2.5).min(1.0), m.pop.1.clone(), true);
    }
    if r.t < 0.0 {
        hud.loud(At::Middle, Vec2::new(0.0, 30.0), 60.0, Vec3::ONE, format!("{:.0}", (-r.t).ceil()));
    }
    if let Some(d) = me.down {
        let text = if me.out { "YOU ARE BACK WITH THE NEXT SKY".into() } else { format!("IN THE POD. A FRIEND CAN PICK YOU UP: {:.0}", (crate::pilot::POD - d).max(0.0)) };
        if b.stage != Stage::Lost {
            hud.word(At::Bottom, Vec2::new(0.0, -110.0), 20.0, THEIRS * 0.6 + 0.4, text);
        }
    }
    // ---- Hints, until each was tried ----------------------------------------------------------
    for (i, d) in [FIRE, ROLL, PULSE, SWAP].into_iter().enumerate() {
        m.tried[i] |= play.hit(d);
    }
    m.flown += dt;
    if settings.on("show_tips") && me.live() && r.t > 0.0 && b.sky == b.plan.sky as u16 && b.stage != Stage::Boss {
        let p = |d| menu.prompt(&settings, d);
        let tip = if !m.tried[0] && !settings.on("auto") {
            Some(format!("HOLD {} TO FIRE. SHOTS GO WHERE THE SIGHT IS", p(FIRE)))
        } else if !m.tried[1] && m.flown > 6.0 {
            Some(format!("{} ROLLS: NOTHING TOUCHES YOU WHILE IT LASTS", p(ROLL)))
        } else if !m.tried[3] && m.flown > 14.0 {
            Some(format!("{} CHANGES BETWEEN A NARROW STREAM AND A FAN", p(SWAP)))
        } else if !m.tried[2] && me.pulses > 0 && m.flown > 24.0 {
            Some(format!("{} SETS OFF A PULSE: EVERY BOLT IS GONE", p(PULSE)))
        } else {
            None
        };
        if let Some(tip) = tip {
            hud.word(At::Bottom, Vec2::new(0.0, -34.0), 18.0, Vec3::ONE, tip);
        }
    }
    if settings.on("show_names") {
        for (id, p) in &r.others {
            if let Some(q) = hud.find(&easel.eye, easel.fov, p.at.extend(0.0) + Vec3::Y * 1.7) {
                hud.write(At::Share(q), Vec2::ZERO, 14.0, room.color(*id), 0.9, room.name(*id), false);
            }
        }
    }
}
