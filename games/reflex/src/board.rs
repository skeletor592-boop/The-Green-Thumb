//! The numbers around the edge of a round, and the marks that say what comes from behind.

use crate::{
    hall::{Stage, State, halls},
    plays::plays,
    round::{DASH, FLARE, Round, WARD},
    scene::{Board, GOLD, MODE_NAMES, PHASE_LINES, RED, color_of, threats},
    shards::Tone,
};
use oz_arcade::{controls::Menu, prelude::*};

const PALE: Vec3 = Vec3::new(0.6, 0.82, 1.0);

#[allow(clippy::too_many_arguments)]
pub fn show(b: Board, r: &Round, room: &Room, hud: &mut Hud, settings: &Settings, menu: &Menu, easel: &Easel, looked: Option<usize>) {
    let (me, hall) = (&r.me, &r.hall);
    let grey = Vec3::splat(0.7);
    // Hearts, light, dashes, flare.
    for i in 0..me.most {
        let on = i < me.hearts;
        let beat = if me.hearts == 1 && on { 1.0 + (b.time * 9.0).sin() * 0.15 } else { 1.0 };
        hud.diamond(At::Bottom, Vec2::new((i as f32 - (me.most as f32 - 1.0) * 0.5) * 34.0, -84.0), 14.0 * beat, if on { Vec3::new(1.0, 0.22, 0.2) } else { Vec3::splat(0.12) }, if on { 1.0 } else { 0.7 });
    }
    hud.bar(At::Bottom, Vec2::new(-370.0, -41.0), Vec2::new(230.0, 10.0), me.light / 100.0, if me.broken { RED } else { PALE });
    hud.word(At::Bottom, Vec2::new(-255.0, -58.0), 13.0, grey, if me.broken { "BROKEN" } else { "WARD" });
    for i in 0..me.most_dashes() as u8 {
        let k = (me.dashes - i as f32).clamp(0.0, 1.0);
        hud.bar(At::Bottom, Vec2::new(140.0 + i as f32 * 60.0, -39.0), Vec2::new(50.0, 6.0), k, if k >= 1.0 { Vec3::new(0.5, 1.0, 0.7) } else { Vec3::splat(0.35) });
    }
    hud.word(At::Bottom, Vec2::new(135.0 + me.most_dashes() * 30.0, -58.0), 13.0, grey, "DASH");
    let ready = me.glint >= me.full();
    hud.bar(At::Bottom, Vec2::new(-120.0, -40.0), Vec2::new(240.0, 8.0), me.glint / me.full(), if ready { GOLD * (0.8 + (b.time * 10.0).sin() * 0.2) } else { GOLD * 0.55 });
    hud.word(At::Bottom, Vec2::new(0.0, -58.0), if ready { 18.0 } else { 13.0 }, if ready { GOLD } else { grey }, if ready { format!("FLARE IS READY: {}", menu.prompt(settings, FLARE)) } else { "FLARE".into() });
    if me.streak > 2 {
        hud.loud(At::Bottom, Vec2::new(if settings.on("hand") { -480.0 } else { 480.0 }, -80.0), 30.0 + b.parry * 10.0, GOLD, format!("{} IN A ROW", me.streak));
    }
    // The middle of what you look at.
    let c = if b.parry > 0.3 { PALE } else { Vec3::ONE };
    hud.disc(At::Middle, Vec2::ZERO, 3.0 + b.parry * 5.0, c, 0.85, if b.parry > 0.0 { 2.0 } else { 0.0 });
    // What comes from where you do not look.
    for (side, near, tone) in threats(r).into_iter().filter(|_| settings.on("threats")) {
        let way = Vec2::new(-side.sin(), -side.cos());
        let at = way * Vec2::new(250.0, 210.0);
        let ink = if tone == Tone::Gold { GOLD } else { RED };
        hud.tick(At::Middle, at, Vec2::new(34.0 + near * 40.0, 7.0 + near * 7.0), ink, 0.35 + near * 0.6, -side);
    }
    if b.hurt > 0.0 {
        let k = b.hurt * settings.get("flash");
        let a = hud.area;
        for (at, size) in [(Vec2::ZERO, Vec2::new(a.x, 26.0)), (Vec2::new(0.0, a.y - 26.0), Vec2::new(a.x, 26.0)), (Vec2::ZERO, Vec2::new(26.0, a.y)), (Vec2::new(a.x - 26.0, 0.0), Vec2::new(26.0, a.y))] {
            hud.plate(At::TopLeft, at, size, RED, 0.55 * k, 0.0);
        }
    }
    // The keeper.
    let play = &plays()[hall.keeper as usize % 18];
    if hall.stage == Stage::Keeper && hall.boss.most > 0.0 {
        let w = 560.0;
        let (at, k) = (Vec2::new(-w * 0.5, 44.0), hall.boss.life / hall.boss.most);
        hud.loud(At::Top, Vec2::new(0.0, 24.0), 22.0, Vec3::ONE, play.name);
        hud.bar(At::Top, at, Vec2::new(w, 12.0), k, if hall.boss.open() { GOLD } else { color_of(hall.keeper) * 0.9 });
        for l in &PHASE_LINES[1..] {
            hud.plate(At::Top, at + Vec2::new(w * l - 1.0, -3.0), Vec2::new(2.0, 18.0), Vec3::ONE, 0.8, 0.0);
        }
        let need = 6.0 * (0.5 + 0.5 * room.seats().len().max(1) as f32);
        for i in 0..need as u8 {
            hud.diamond(At::Top, Vec2::new((i as f32 - (need - 1.0) * 0.5) * 16.0, 70.0), 4.5, if (i as f32) < hall.boss.poise { PALE } else { Vec3::splat(0.25) }, 0.9);
        }
        match hall.boss.state {
            State::Open => hud.loud(At::Top, Vec2::new(0.0, 96.0), 22.0, GOLD, "IT STANDS OPEN"),
            State::Windup => hud.word(At::Top, Vec2::new(0.0, 94.0), 15.0, grey, crate::shards::move_of(hall.keeper, hall.boss.phase, hall.boss.play).map_or("", |m| m.name)),
            _ => {}
        }
        if settings.on("show_tips") && hall.boss.phase == 0 && matches!(hall.boss.state, State::Arrive | State::Windup) {
            hud.word(At::Bottom, Vec2::new(0.0, -120.0), 18.0, Vec3::ONE, play.hint);
        }
    } else if hall.stage == Stage::Lights {
        hud.word(At::Top, Vec2::new(0.0, 28.0), 18.0, grey, format!("LIGHTS LEFT: {}", hall.left as usize + hall.foes.len()));
    }
    let of = halls(hall.plan);
    hud.word(At::TopLeft, Vec2::new(28.0, 26.0), 16.0, grey, MODE_NAMES(hall.plan.mode));
    if of > 1 {
        hud.word(At::TopLeft, Vec2::new(28.0, 48.0), 16.0, grey, if of == u8::MAX { format!("HALL {}", hall.no + 1) } else { format!("HALL {} OF {of}", hall.no + 1) });
    }
    // Friends and their hearts.
    for (i, s) in room.seats().iter().filter(|s| s.id != room.me).enumerate() {
        let y = 34.0 + i as f32 * 26.0;
        hud.word(At::TopRight, Vec2::new(-30.0, y), 17.0, room.color(s.id), s.name.clone());
        if let Some((_, p)) = r.others.iter().find(|o| o.0 == s.id) {
            for h in 0..p.hearts {
                hud.diamond(At::TopRight, Vec2::new(-200.0 - h as f32 * 15.0, y), 5.0, Vec3::new(1.0, 0.22, 0.2), 1.0);
            }
        }
    }
    if settings.on("show_names") {
        for (id, p) in &r.others {
            if let Some(q) = hud.find(&easel.eye, easel.fov, p.at + Vec3::Y * 2.2) {
                hud.write(At::Share(q), Vec2::ZERO, 15.0, room.color(*id), 0.9, room.name(*id), false);
            }
        }
    }
    for (p, left, text, ink) in b.marks.iter().filter(|_| settings.on("numbers")) {
        if let Some(q) = hud.find(&easel.eye, easel.fov, *p) {
            hud.write(At::Share(q), Vec2::ZERO, 22.0, *ink, (left * 2.0).min(1.0), text.clone(), true);
        }
    }
    if let Some((name, about, left)) = b.title {
        let a = left.min(1.0);
        hud.write(At::Middle, Vec2::new(0.0, -150.0), 54.0, Vec3::ONE, a, name.clone(), true);
        hud.write(At::Middle, Vec2::new(0.0, -104.0), 19.0, color_of(hall.keeper), a, about.clone(), false);
    }
    if r.steps < 0.0 {
        hud.loud(At::Middle, Vec2::new(0.0, 60.0), 40.0, Vec3::ONE, "READY");
    }
    if let Some(p) = looked.and_then(|n| me.offer.get(n)) {
        let (name, about) = p.told();
        hud.plate(At::Bottom, Vec2::new(-330.0, -210.0), Vec2::new(660.0, 84.0), Vec3::ZERO, 0.65, 10.0);
        hud.loud(At::Bottom, Vec2::new(0.0, -186.0), 26.0, GOLD, name);
        hud.word(At::Bottom, Vec2::new(0.0, -156.0), 18.0, Vec3::ONE, about);
        hud.word(At::Bottom, Vec2::new(0.0, -110.0), 15.0, grey, format!("{} TAKES IT", menu.prompt(settings, WARD)));
    } else if hall.stage == Stage::Quiet && me.offer.is_empty() {
        hud.word(At::Bottom, Vec2::new(0.0, -120.0), 18.0, grey, format!("WAITING FOR THE OTHERS: {} OF {}", hall.chosen.len(), room.seats().len()));
    }
    if me.down {
        hud.loud(At::Middle, Vec2::new(0.0, 40.0), 30.0, RED, if room.seats().len() > 1 { "A FRIEND CAN GET YOU UP" } else { "" });
    }
    if settings.on("show_tips") && r.steps > 0.0 && hall.no == 0 && hall.stage == Stage::Lights && me.parries < 3 {
        hud.word(At::Bottom, Vec2::new(0.0, -150.0), 18.0, Vec3::ONE, format!("{}: TAP IT JUST AS A SHARD REACHES YOU TO SEND IT BACK. HOLD IT TO WARD OFF GOLD", menu.prompt(settings, WARD)));
        hud.word(At::Bottom, Vec2::new(0.0, -122.0), 16.0, grey, format!("RED GOES THROUGH A WARD. {} DASHES THROUGH ANYTHING", menu.prompt(settings, DASH)));
    }
}
