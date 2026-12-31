//! What a flight looks like: the sky going by, ships, bolts, light, and what breaks.

use crate::{
    battle::{Attack, Battle, HIGH, LANE, LIGHT, Mode, News, Plan, SHEET, Stage, WIDE},
    book::{Fit, Hull, Move, SHIPS},
    models,
    pilot::{Bolt, Fx, GATE, Pilot, Pose, Shot, Solo, wing},
    round::{Round, ship},
    skies,
};
use bevy::math::Vec3Swizzles;
use oz_arcade::{
    easel::{around, facing},
    prelude::*,
    sparks::Spark,
};
use std::f32::consts::{PI, TAU};

pub const THEIRS: Vec3 = Vec3::new(1.0, 0.10, 0.10);
pub const GOLD: Vec3 = Vec3::new(1.0, 0.78, 0.28);
const FIRE: Vec3 = Vec3::new(1.0, 0.42, 0.12);
/// What each fit is painted in, on its gate.
pub fn ink(f: Fit) -> Vec3 {
    match f {
        Fit::Patch => Vec3::new(0.35, 1.0, 0.5),
        Fit::Cell | Fit::Split | Fit::Tide | Fit::Mirror => Vec3::new(0.4, 0.85, 1.0),
        Fit::Ram | Fit::Last | Fit::Heavy => Vec3::new(1.0, 0.6, 0.25),
        Fit::Darts | Fit::Wing | Fit::Needles => Vec3::new(0.75, 0.55, 1.0),
        _ => GOLD,
    }
}

/// Something that broke and still tumbles on.
struct Wreck {
    shape: String,
    at: Vec3,
    vel: Vec3,
    turn: Vec3,
    age: f32,
    lasts: f32,
    size: f32,
    pops: f32,
}

#[derive(Resource, Default)]
pub struct Scene {
    made: bool,
    /// The skies whose shapes are made, and the one that is up.
    known: [bool; 10],
    pub sky: Option<usize>,
    /// Between two skies: fades out, then in.
    veil: f32,
    pub gone: f32,
    pub time: f32,
    /// Metres a second the world goes by.
    pace: f32,
    shake: f32,
    kick: Vec2,
    demo: Option<(Plan, Solo)>,
    wrecks: Vec<Wreck>,
    cam: Vec3,
    look: Vec2,
    bank: f32,
    lids: f32,
    /// When each foe was last hit, to flash.
    struck: Vec<(Vec3, f32)>,
}

/// A frame around a square hole, and what else is easiest made here.
fn shapes(easel: &mut Easel) {
    let mut s = Sculpt::new();
    s.glow(1.0).rod(Vec3::ZERO, Vec3::Z, 0.0, 1.0, Vec3::ONE);
    easel.shape("cone_out", s);
    let mut s = Sculpt::new();
    s.of(oz_arcade::easel::Surface::Panel).block(Vec3::ZERO, Vec3::ONE, Vec3::new(0.30, 0.26, 0.30));
    easel.shape("wall", s);
    let mut s = Sculpt::new();
    s.ring(Vec3::ZERO, Vec3::Y, 1.0, 0.014, Vec3::ONE);
    easel.shape("thin", s);
}

pub fn draw(mut s: ResMut<Scene>, r: Res<Round>, plan: Res<Plan>, room: Res<Room>, profile: Res<Profile>, mut easel: ResMut<Easel>, mut sparks: ResMut<Sparks>, mut hud: ResMut<Hud>, settings: Res<Settings>, time: Res<Time>) {
    let (s, easel, sparks) = (&mut *s, &mut *easel, &mut *sparks);
    let dt = time.delta_secs().min(0.1);
    if !s.made {
        s.made = true;
        shapes(easel);
        models::shapes(easel);
    }
    let still = room.playing() && !room.online() && room.paused;
    let dt = if still { 0.0 } else { dt };
    s.time += dt;
    // Nobody plays: bots do, to be looked at, in the ship that is chosen.
    let playing = room.playing();
    if playing {
        if s.demo.take().is_some() {
            s.cam = Vec3::ZERO;
        }
    } else {
        let mine = ship(&profile);
        if s.demo.as_ref().is_none_or(|d| d.0 != *plan || d.1.over() || d.1.pilots[0].ship != mine) {
            s.demo = Some((*plan, Solo::new(Plan { mode: Mode::Way, sky: if plan.mode == Mode::Way { plan.sky } else { 9 }, hard: 1 }, &[mine], 11)));
            // A cut, not a flight through the ship.
            s.cam = Vec3::ZERO;
        }
    }
    let mut demo = s.demo.take();
    if let Some((_, d)) = &mut demo {
        d.step(dt.max(1e-4));
        d.pilots[0].hull = d.pilots[0].hull.max(3);
    }
    let (b, me, t, fx, news): (&Battle, &Pilot, f32, &[Fx], &[News]) = match &demo {
        Some((_, d)) => (&d.battle, &d.pilots[0], d.t, &d.fx, &d.news),
        None => (&r.battle, &r.me, r.t, &r.fx, &r.news),
    };
    let color = if playing { room.color(room.me) } else { oz_arcade::game::game().colors[settings.color as usize % 8] };
    let motion = settings.get("motion");
    // ---- The sky ------------------------------------------------------------------------------
    let want = b.sky as usize % 10;
    if s.sky != Some(want) {
        s.veil += dt.max(1.0 / 60.0) * 1.6;
        if s.veil >= 1.0 || s.sky.is_none() {
            if !s.known[want] {
                s.known[want] = true;
                skies::shapes(easel, want);
            }
            (s.sky, s.veil) = (Some(want), 1.0);
            easel.air = Some(skies::air(want));
            s.wrecks.clear();
            sparks.clear();
        }
    } else if easel.sky_ready() {
        s.veil = (s.veil - dt * 0.9).max(0.0);
    }
    easel.dim = 1.0 - s.veil * 0.96;
    let sky = s.sky.unwrap_or(0);
    // Between fights it goes faster.
    let pace = match b.stage {
        Stage::Boss => 46.0,
        Stage::Broken | Stage::Won => 150.0,
        Stage::Calm => 95.0,
        _ => 64.0,
    };
    s.pace += (pace - s.pace) * (dt * 1.3).min(1.0);
    s.gone += s.pace * dt;
    skies::pass(easel, sky, s.gone, [0.35, 0.6, 1.0, 1.0][settings.pick("quality").min(3)]);
    let warm = skies::paint(sky, 7) * 0.6 + 0.25;
    for _ in 0..if still { 0 } else { 1 + (s.pace > 100.0) as usize * 3 } {
        let a = sparks.rng.unit() * TAU;
        let far = sparks.rng.range(6.0, 34.0);
        let at = Vec3::new(a.cos() * far, a.sin() * far * 0.6, -90.0);
        sparks.add(Spark { at, vel: Vec3::Z * s.pace * 2.2, color: warm * 0.35, size: 0.035, life: 0.9, drag: 0.0, tail: 0.02 * (1.0 + s.pace * 0.012), ..default() });
    }
    // ---- Theirs --------------------------------------------------------------------------------
    s.struck.iter_mut().for_each(|k| k.1 -= dt);
    s.struck.retain(|k| k.1 > 0.0);
    for f in fx {
        happen(s, *f, me, color, sparks);
    }
    for n in news {
        tell(s, n, b, sparks, &mut hud);
    }
    let tint = (skies::paint(sky, 7) * 1.2 + 0.9) * 1.35;
    for f in b.foes.iter().filter(|f| t >= f.born && f.life > 0.0) {
        let (p, bank) = f.place(t);
        let to = f.at(t + 0.06) - f.at(t - 0.06);
        let nature = f.hull.nature();
        let spin = matches!(f.hull, Hull::Mine | Hull::Pulsar);
        let mut q = Quat::from_rotation_z(bank);
        if f.hull == Hull::Raider {
            // It flies past with its tail to you, then turns.
            q = Quat::from_rotation_y(bank);
        } else if !spin && f.hull != Hull::Diver {
            q = Quat::from_rotation_arc(Vec3::Z, Vec3::new(to.x * 0.5, to.y * 0.5, 4.0).normalize()) * q;
        }
        let hit = s.struck.iter().any(|k| k.0.distance_squared(p) < (nature.size + 1.0).powi(2));
        let place = Transform::from_translation(p).with_rotation(q).with_scale(Vec3::splat(1.25));
        easel.put(nature.name, place, Paint::Tint(if hit { Vec3::splat(3.0) } else { tint }));
        // Its engine, behind it.
        let tail = place.transform_point(if f.hull == Hull::Diver { Vec3::Y * -1.7 } else { Vec3::Z * -nature.size * 0.7 });
        if !spin {
            let k = 0.8 + 0.2 * (s.time * 40.0 + f.id as f32).sin();
            easel.put_light("cone_out", facing(tail, if f.hull == Hull::Diver { p - tail } else { q * Vec3::Z }).with_scale(Vec3::new(0.22, 0.22, 1.5 * k) * nature.size * 0.6), Paint::Haze(FIRE * 1.2));
        }
        if f.gold {
            easel.put_light("hoop", Transform::from_translation(p).with_rotation(Quat::from_rotation_x(PI / 2.0) * Quat::from_rotation_y(s.time * 2.0)).with_scale(Vec3::splat(nature.size * 1.5)), Paint::Light(GOLD * 2.2));
            easel.lamp(p, GOLD, 260.0, 16.0);
        }
        if f.shield > 0 {
            easel.put_light("ball", Transform::from_translation(p + Vec3::Z * 0.6).with_scale(Vec3::splat(nature.size * 1.15)), Paint::Haze(Vec3::new(0.10, 0.16, 0.30) * (0.35 + f.shield as f32 * 0.14)));
        }
        let warns = f.hull.warns();
        if warns > 0.0 && f.fires - t < warns && f.fires > t && p.z < -24.0 {
            let k = 1.0 - (f.fires - t) / warns;
            sparks.flash(p + Vec3::Z * nature.size, THEIRS * (1.0 + k * 2.0), 0.4 + k * 1.1, 0.05);
            if f.hull == Hull::Railship {
                sparks.line(p + Vec3::Z * 5.0, me.here().lerp(p, -0.3), THEIRS * (0.3 + k), 0.03 + k * 0.05);
            }
        }
    }
    if let Some(boss) = &b.boss {
        foul(s, boss, t, tint, me, easel, sparks);
    }
    bolts(&me.bolts, me, t, settings.on("rings"), easel, sparks);
    // ---- Walls ---------------------------------------------------------------------------------
    for w in &b.walls {
        let z = w.z(t);
        let (l, r) = (w.hole.x - w.wide, w.hole.x + w.wide);
        let (d, u) = (w.hole.y - w.wide, w.hole.y + w.wide);
        let (bx, by) = (WIDE + 9.0, HIGH + 8.0);
        for (x0, x1, y0, y1) in [(-bx, l, -by, by), (r, bx, -by, by), (l, r, -by, d), (l, r, u, by)] {
            if x1 > x0 && y1 > y0 {
                easel.put("wall", Transform::from_xyz((x0 + x1) * 0.5, (y0 + y1) * 0.5, z).with_scale(Vec3::new(x1 - x0, y1 - y0, 2.2)), Paint::Tint(tint));
            }
        }
        let ink = Paint::Light(GOLD * (1.6 + 0.8 * (s.time * 7.0).sin()));
        for (from, to) in [((l, d), (r, d)), ((r, d), (r, u)), ((r, u), (l, u)), ((l, u), (l, d))] {
            easel.beam(Vec3::new(from.0, from.1, z + 1.2), Vec3::new(to.0, to.1, z + 1.2), 0.16, ink);
        }
        easel.lamp(w.hole.extend(z + 3.0), GOLD, 700.0, 30.0);
    }
    // ---- Ours ----------------------------------------------------------------------------------
    let pose = me.pose();
    if !me.out {
        fly(easel, sparks, &pose, color, t, s.time, me.live() && dt > 0.0);
    }
    shots(&me.shots, color, sparks);
    if me.live() {
        // Only this can be hit; the ring is where a bolt counts as near.
        let near = me.bolts.iter().any(|b| b.at.z > -26.0 && b.at.xy().distance(me.at) < me.book().graze * 2.5);
        easel.put_light("ball", Transform::from_translation(me.here() + Vec3::Y * 0.1).with_scale(Vec3::splat(0.17)), Paint::Light(Vec3::new(1.0, 1.0, 1.0) * if near { 6.0 } else { 2.5 }));
        if near {
            easel.put_light("thin", Transform::from_translation(me.here()).with_rotation(Quat::from_rotation_x(PI / 2.0)).with_scale(Vec3::splat(me.book().graze)), Paint::Haze(color * 0.5));
        }
    }
    for (id, p) in &r.others {
        if playing {
            fly(easel, sparks, p, room.color(*id), t, s.time, dt > 0.0);
            // Their fire is only for show here: each machine counts its own.
            if p.firing() && (t * 14.0).fract() < 14.0 * dt {
                let nose = Vec3::new(p.aim.x, p.aim.y, -1.0).normalize();
                for x in if p.wide() { vec![-0.12, -0.04, 0.04, 0.12] } else { vec![0.0] } {
                    sparks.add(Spark { at: p.at.extend(-1.8), vel: (nose + Vec3::X * x) * 150.0, color: room.color(*id) * 1.3, size: 0.07, life: 0.55, drag: 0.0, tail: 0.03, ..default() });
                }
            }
        }
    }
    for g in &me.gates {
        let c = ink(g.what);
        easel.put("gate", Transform::from_translation(g.at).with_rotation(Quat::from_rotation_z(s.time * 0.8)).with_scale(Vec3::splat(GATE / 3.6)), Paint::Own);
        easel.put_light("cube", Transform::from_translation(g.at).with_scale(Vec3::new(4.6, 4.6, 0.02)), Paint::Haze(c * 0.12));
        easel.put_light("gem", Transform::from_translation(g.at).with_rotation(Quat::from_rotation_y(s.time * 1.7)).with_scale(Vec3::new(0.8, 1.1, 0.8)), Paint::Light(c * 1.6));
        easel.lamp(g.at, c, 300.0, 18.0);
    }
    wrecks(s, dt, easel, sparks);
    // ---- The eye -------------------------------------------------------------------------------
    if demo.is_some() {
        // Around the ship, slowly.
        let a = 2.5 + (s.time * 0.13).sin() * 0.55;
        let ship = me.here();
        let from = ship * 0.75 + Vec3::new(a.sin() * -7.2, 1.7 + (s.time * 0.21).sin() * 0.8, -a.cos() * 7.2);
        s.cam = if s.cam == Vec3::ZERO { from } else { s.cam.lerp(from, (dt * 2.0).min(1.0)) };
        easel.eye = Transform::from_translation(s.cam).looking_at(ship + Vec3::new(-1.6, 0.4, -9.0), Vec3::Y);
        easel.wider = 0.0;
    } else {
        eye(s, easel, me, &r, &settings, motion, dt);
    }
    s.demo = demo;
}

fn eye(s: &mut Scene, easel: &mut Easel, me: &Pilot, r: &Round, settings: &Settings, motion: f32, dt: f32) {
    s.shake = (s.shake - dt * 1.8).max(0.0);
    s.kick *= 1.0 - (dt * 9.0).min(1.0);
    // Shot down for good: look over the shoulder of whoever still flies.
    let friend = me.out.then(|| r.others.iter().find(|o| !o.1.down()).map(|o| o.1)).flatten();
    let (at, vel, aim) = friend.map_or((me.at, me.vel, me.aim), |f| (f.at, f.vel, f.aim));
    let back = settings.get("back");
    let from = Vec3::new(at.x * 0.86, at.y * 0.84 + 1.6 + back * 0.13, back);
    s.cam = if s.cam == Vec3::ZERO || s.cam.distance(from) > 40.0 { from } else { s.cam.lerp(from, (dt * 9.0).min(1.0)) };
    s.look += (aim - s.look) * (dt * 10.0).min(1.0);
    s.bank += ((-vel.x * 0.0042).clamp(-0.12, 0.12) - s.bank) * (dt * 5.0).min(1.0);
    let shake = s.shake * s.shake * settings.get("shake") * 0.05;
    let way = Vec3::new(s.look.x * 0.62, s.look.y * 0.55 - 0.085, -1.0) + Vec3::new((s.time * 61.0).sin(), (s.time * 73.0).cos(), 0.0) * shake;
    easel.eye = facing(s.cam + s.kick.extend(0.0) * motion, way);
    easel.eye.rotation *= Quat::from_rotation_z(s.bank * motion);
    let wide = ((s.pace - 70.0) * 0.12).clamp(0.0, 11.0) * motion;
    easel.wider += (wide - easel.wider) * (dt * 3.0).min(1.0);
}

/// One of ours, wherever it is.
fn fly(easel: &mut Easel, sparks: &mut Sparks, p: &Pose, color: Vec3, t: f32, time: f32, live: bool) {
    let at = p.at.extend(0.0);
    if p.down() {
        let q = Quat::from_euler(EulerRot::XYZ, time * 0.9, time * 0.7, 0.0);
        easel.put("pod", Transform::from_translation(at).with_rotation(q), Paint::Own);
        let k = (time * 5.0).sin() * 0.5 + 0.5;
        easel.put_light("thin", Transform::from_translation(at).with_rotation(Quat::from_rotation_x(PI / 2.0)).with_scale(Vec3::splat(4.5)), Paint::Haze(color * (0.3 + k * 0.5)));
        easel.lamp(at, color, 200.0 + 400.0 * k, 14.0);
        return;
    }
    let speed = SHIPS[p.ship as usize % SHIPS.len()].speed;
    let lean = p.vel / speed;
    let turn = (p.roll.abs() < 1.0) as u8 as f32 * -p.roll * TAU;
    let q = Quat::from_euler(EulerRot::YXZ, -p.aim.x * 0.75 - lean.x * 0.10, p.aim.y * 0.75 + lean.y * 0.20, -lean.x * 0.62 + turn);
    let place = Transform::from_translation(at).with_rotation(q);
    // It blinks while nothing can touch it.
    if p.guarded() && (time * 18.0).sin() > 0.35 {
        easel.put_light("ball", Transform::from_translation(at).with_scale(Vec3::new(2.4, 1.2, 2.2)), Paint::Haze(color * 0.18));
    } else {
        easel.put(&format!("ship{}", p.ship), place, Paint::Own);
        easel.put(&format!("trim{}", p.ship), place, Paint::Tint(color * 1.2));
    }
    let flick = 0.85 + 0.15 * (time * 57.0).sin();
    let long = (1.5 - lean.y.abs() * 0.2 + lean.length() * 0.5) * flick;
    for x in match p.ship { 1 => [-0.3, 0.3], 2 => [-0.45, 0.45], 3 => [-0.12, 0.12], _ => [-0.42, 0.42] } {
        let from = place.transform_point(Vec3::new(x, 0.0, 1.45 - (p.ship == 3) as u8 as f32 * 0.8));
        let flame = Transform::from_translation(from + q * Vec3::Z * long).with_rotation(q * Quat::from_rotation_y(PI));
        easel.put_light("cone_out", flame.with_scale(Vec3::new(0.2, 0.2, long)), Paint::Haze(color * 1.1 + 0.25));
        easel.put_light("cone_out", flame.with_translation(from + q * Vec3::Z * long * 0.5).with_scale(Vec3::new(0.1, 0.1, long * 0.5)), Paint::Light(color + 1.6));
    }
    easel.lamp(at + Vec3::new(0.0, 0.6, 2.4), color * 0.6 + 0.4, 160.0, 9.0);
    if live {
        // Trails from its wing tips.
        for x in [-2.2, 2.2] {
            let tip = place.transform_point(Vec3::new(x, -0.05, 1.1));
            sparks.add(Spark { at: tip, vel: Vec3::Z * 34.0, color: color * (0.18 + lean.length() * 0.35), size: 0.035, life: 0.22, drag: 0.0, tail: 0.03, ..default() });
        }
    }
    for n in 0..p.wings {
        easel.put("drone", Transform::from_translation(at + wing(n, t)).with_rotation(q).with_scale(Vec3::splat(0.62)), Paint::Own);
        if p.wings > 2 {
            break;
        }
    }
    if p.firing() && live {
        easel.lamp(place.transform_point(Vec3::Z * -2.4), color, 130.0 * flick, 9.0);
    }
}

fn shots(list: &[Shot], color: Vec3, sparks: &mut Sparks) {
    for s in list {
        let way = s.vel.normalize_or(Vec3::NEG_Z);
        let (long, wide) = if s.seeks { (1.1, 0.05) } else { (3.0, 0.055 + s.hurt * 0.014) };
        let c = if s.seeks { Vec3::new(0.75, 0.5, 1.0) * 1.8 } else { color * 1.5 + 0.35 };
        sparks.line(s.at - way * long, s.at, c, wide);
    }
}

fn bolts(list: &[Bolt], me: &Pilot, t: f32, rings: bool, easel: &mut Easel, sparks: &mut Sparks) {
    for b in list {
        // Once past you it is nobody's business: it must not fill the view.
        let gone = (1.0 - b.at.z / 4.0).clamp(0.0, 1.0);
        if gone <= 0.0 {
            continue;
        }
        let beat = (1.0 + 0.12 * (t * 30.0 + b.at.x).sin()) * gone;
        easel.put_light("bolt", Transform::from_translation(b.at).with_scale(Vec3::splat(1.25 * beat)), Paint::Own);
        easel.put_light("ball", Transform::from_translation(b.at).with_scale(Vec3::splat(0.52 * beat)), Paint::Haze(THEIRS * 1.1));
        sparks.line(b.at - b.vel * 0.055, b.at, THEIRS * 0.8 * gone, 0.10);
        // Where it goes through the plane you fly in.
        let left = -b.at.z / b.vel.z.max(1.0);
        if rings && me.live() && (0.0..0.95).contains(&left) {
            let there = b.at.xy() + b.vel.xy() * left;
            let off = there.distance(me.at);
            if off < 5.0 {
                let k = (1.0 - left / 0.95) * (1.0 - off / 5.0).min(0.8);
                easel.put_light("thin", Transform::from_translation(there.extend(0.0)).with_rotation(Quat::from_rotation_x(PI / 2.0)).with_scale(Vec3::splat(0.45 + left * 1.7)), Paint::Haze(THEIRS * k * 1.1));
            }
        }
    }
}

/// The boss: its hull, what is on it, and what it is about to do.
fn foul(s: &mut Scene, boss: &crate::battle::Foul, t: f32, tint: Vec3, me: &Pilot, easel: &mut Easel, sparks: &mut Sparks) {
    let at = boss.at(t);
    let age = t - boss.born;
    let q = match boss.kind {
        // Wheels turn; ships sway.
        2 => Quat::from_rotation_z(age * if boss.phase == 2 { 1.5 } else { 0.8 }),
        6 => Quat::from_rotation_z(age * 0.7),
        9 => Quat::from_rotation_z((age * 0.4).sin() * 0.05),
        _ => Quat::from_euler(EulerRot::XYZ, (age * 0.7).sin() * 0.035, (age * 0.5).sin() * 0.06, (age * 0.31).cos() * -0.05),
    };
    let fury = if boss.phase == 2 { Vec3::new(0.35, 0.02, 0.0) * (0.6 + 0.4 * (t * 9.0).sin()) } else { Vec3::ZERO };
    easel.put(&format!("boss{}", boss.kind), Transform::from_translation(at).with_rotation(q), Paint::Tint(tint * 0.85 + fury));
    let guns = boss.guns();
    let hot = |p: Vec3, near: f32| s.struck.iter().any(|k| k.0.distance_squared(p) < near * near);
    for n in 0..guns {
        let p = boss.part(n, t);
        if boss.parts[n] > 0.0 {
            // It looks where you are.
            let look = facing(p, p - me.here());
            easel.put("gun", look, Paint::Tint(if hot(p, 4.2) { Vec3::splat(2.6) } else { tint }));
            easel.lamp(p + Vec3::Z * 4.0, THEIRS, 220.0, 12.0);
        } else {
            easel.put("stump", Transform::from_translation(p), Paint::Own);
            if (t * 9.0 + n as f32 * 0.37).fract() < 0.16 {
                sparks.add(Spark { at: p + Vec3::Z, vel: Vec3::new(0.0, 2.0, 14.0), color: Vec3::splat(0.05), size: 0.9, grow: 2.0, life: 1.0, smoke: true, ..default() });
                sparks.flash(p + Vec3::Z, FIRE, 0.8, 0.12);
            }
        }
    }
    // The heart: shut, or open and burning.
    let p = boss.part(guns, t);
    let want = if boss.phase > 0 { if boss.open() { 1.0 } else { 0.3 } } else { 0.0 };
    s.lids += (want - s.lids) * 0.12;
    let beat = 1.0 + 0.10 * (t * if boss.phase == 2 { 13.0 } else { 6.0 }).sin();
    easel.put("cradle", Transform::from_translation(p), Paint::Tint(tint));
    easel.put_light("heart", Transform::from_translation(p).with_scale(Vec3::splat(beat)).with_rotation(Quat::from_rotation_z(t)), Paint::Tint(if hot(p, 4.2) { Vec3::splat(2.0) } else { Vec3::splat(0.35 + s.lids * 0.8) }));
    for up in [0.0, PI] {
        let turned = Quat::from_rotation_z(up);
        easel.put("lid", Transform::from_translation(p + turned * Vec3::Y * s.lids * 2.9).with_rotation(turned), Paint::Tint(tint));
    }
    easel.lamp(p + Vec3::Z * 4.0, FIRE, 500.0 + 2200.0 * s.lids, 34.0);
    let life = boss.parts[guns] / boss.full(guns);
    if life < 0.6 && (t * 6.0).fract() < 0.1 {
        let off = Vec3::new(sparks.rng.range(-8.0, 8.0), sparks.rng.range(-5.0, 6.0), sparks.rng.range(-3.0, 3.0));
        sparks.blast(at + off, FIRE, 1.2 * (1.2 - life));
    }
    if let Some(a) = &boss.act {
        attack(a, boss, t, me, easel, sparks);
    }
}

/// What comes is drawn before it comes, and burns when it does.
fn attack(a: &Attack, boss: &crate::battle::Foul, t: f32, me: &Pilot, easel: &mut Easel, sparks: &mut Sparks) {
    let k = ((t - a.from) / (a.strikes - a.from)).clamp(0.0, 1.0);
    let burns = a.burns(t);
    let heart = boss.part(boss.guns(), t);
    let ring = |easel: &mut Easel, at: Vec2, size: f32, c: Vec3| easel.put_light("ring", Transform::from_translation(at.extend(0.0)).with_rotation(Quat::from_rotation_x(PI / 2.0)).with_scale(Vec3::splat(size)), Paint::Haze(c));
    let far = -heart.z + 14.0;
    for (row, at) in a.sheets() {
        let (mid, wide) = if row { (Vec3::new(0.0, at, 14.0 - far * 0.5), Vec3::new(WIDE * 2.6, 1.0, far)) } else { (Vec3::new(at, 0.0, 14.0 - far * 0.5), Vec3::new(1.0, HIGH * 2.8, far)) };
        let thick = |x: f32| if row { Vec3::new(1.0, x, 1.0) } else { Vec3::new(x, 1.0, 1.0) };
        if burns {
            let f = 0.9 + 0.1 * (t * 70.0).sin();
            easel.put_light("cube", Transform::from_translation(mid).with_scale(wide * thick(SHEET * 2.0 * f)), Paint::Haze(THEIRS * 0.5));
            easel.put_light("cube", Transform::from_translation(mid).with_scale(wide * thick(SHEET * 0.7 * f)), Paint::Haze(Vec3::new(1.0, 0.45, 0.35) * 1.4));
            for _ in 0..3 {
                let p = mid + Vec3::new(sparks.rng.range(-0.5, 0.5), sparks.rng.range(-0.5, 0.5), sparks.rng.range(-0.5, 0.5)) * wide * thick(SHEET * 2.0);
                sparks.add(Spark { at: p, vel: Vec3::Z * 40.0, color: Vec3::new(1.0, 0.4, 0.3) * 2.0, size: 0.08, life: 0.3, tail: 0.04, ..default() });
            }
            easel.lamp(Vec3::new(if row { me.at.x } else { at }, if row { at } else { me.at.y }, -4.0), THEIRS, 1800.0, 26.0);
        } else {
            // A thin sheet, and the edges it will have.
            let blink = 0.55 + 0.45 * (k * k * 40.0).sin();
            easel.put_light("cube", Transform::from_translation(mid).with_scale(wide * thick(0.04)), Paint::Haze(THEIRS * (0.10 + 0.22 * k) * blink));
            for e in [-SHEET, SHEET] {
                let (from, to) = if row { (Vec3::new(-WIDE * 1.3, at + e, -1.0), Vec3::new(WIDE * 1.3, at + e, -1.0)) } else { (Vec3::new(at + e, -HIGH * 1.4, -1.0), Vec3::new(at + e, HIGH * 1.4, -1.0)) };
                sparks.line(from, to, THEIRS * (0.5 + k * 1.4), 0.05 + 0.05 * k);
            }
        }
    }
    if matches!(a.what, Move::Fork | Move::Cage) {
        // The lane that stays clear.
        for x in [-1.0, 1.0] {
            sparks.line(Vec3::new(-WIDE, a.mark.y + x * (LANE - SHEET) * 0.8, -1.0), Vec3::new(WIDE, a.mark.y + x * (LANE - SHEET) * 0.8, -1.0), Vec3::new(0.2, 0.9, 1.0) * 0.35, 0.05);
        }
    }
    match a.what {
        Move::Sweep => {
            let p = a.light(t.max(a.strikes));
            let to = p.extend(0.0);
            if burns {
                let along = to - heart;
                let q = Quat::from_rotation_arc(Vec3::Z, along.normalize());
                easel.put_light("cone_out", Transform::from_translation(heart).with_rotation(q).with_scale(Vec3::new(LIGHT, LIGHT, along.length()) * 1.25), Paint::Haze(Vec3::new(1.0, 0.42, 0.28) * 0.55));
                easel.put_light("cone_out", Transform::from_translation(heart).with_rotation(q).with_scale(Vec3::new(LIGHT * 0.5, LIGHT * 0.5, along.length()) * 1.25), Paint::Haze(Vec3::new(1.0, 0.75, 0.5) * 0.8));
                ring(easel, p, LIGHT, THEIRS * 2.0);
                easel.lamp(to, Vec3::new(1.0, 0.5, 0.3), 2500.0, 22.0);
            } else {
                // Where it starts, and the way it takes.
                ring(easel, p, LIGHT + (1.0 - k) * 6.0, THEIRS * (0.5 + k));
                let mut last = p;
                for i in 1..=12 {
                    let q = a.light(a.strikes + (a.ends - a.strikes) * i as f32 / 12.0);
                    sparks.line(last.extend(-0.5), q.extend(-0.5), THEIRS * 0.5 * k, 0.06);
                    last = q;
                }
            }
        }
        Move::Ram if t < a.strikes + 0.7 => {
            ring(easel, a.mark, boss.book().wide * (1.0 + (1.0 - k) * 0.5), THEIRS * (0.5 + k * 1.2));
            for i in 0..3 {
                let z = -((t * 1.6 + i as f32 / 3.0).fract()) * 40.0;
                easel.put_light("ring", Transform::from_translation(a.mark.extend(-40.0 - z)).with_rotation(Quat::from_rotation_x(PI / 2.0)).with_scale(Vec3::splat(boss.book().wide)), Paint::Haze(THEIRS * 0.35));
            }
        }
        Move::Pincer | Move::Volley => {
            let left = 1.0 - ((t - a.from) / (a.ends - a.from)).clamp(0.0, 1.0);
            ring(easel, a.mark, 3.2 + left * 3.0, THEIRS * 0.9);
            for (_, d) in around(4) {
                let r = Vec2::new(d.x + d.z, d.z - d.x) * std::f32::consts::FRAC_1_SQRT_2;
                sparks.line((a.mark + r * (3.4 + left * 4.0)).extend(0.0), (a.mark + r * (5.4 + left * 4.0)).extend(0.0), THEIRS * 1.4, 0.08);
            }
        }
        _ => {}
    }
    if !burns {
        // It gathers light where it will fire from.
        let from = match a.what {
            Move::Aimed(_) | Move::Pincer | Move::Burst(_) => (0..boss.guns()).filter(|n| boss.parts[*n] > 0.0).map(|n| boss.part(n, t) + Vec3::Z * 4.0).collect::<Vec<_>>(),
            _ => vec![heart + Vec3::Z * 3.0],
        };
        for p in from {
            let way = sparks.way();
            sparks.add(Spark { at: p + way * 4.0 * (1.2 - k), vel: way * -9.0, color: THEIRS * 2.0, size: 0.1, life: 0.35, tail: 0.05, drag: 0.0, ..default() });
            sparks.flash(p, THEIRS * (0.8 + k * 1.6), 0.6 + k * 1.4, 0.05);
        }
    }
}

fn happen(s: &mut Scene, f: Fx, me: &Pilot, color: Vec3, sparks: &mut Sparks) {
    let here = me.here();
    match f {
        Fx::Shot => {
            let nose = here + me.nose() * 2.4;
            sparks.flash(nose, color * 1.6 + 0.4, 0.34, 0.05);
            s.kick += Vec2::new(0.0, 0.012);
        }
        Fx::Tick(p) => {
            s.struck.push((p, 0.06));
            sparks.spray(p, Vec3::Z, Vec3::new(1.0, 0.8, 0.5) * 1.6, 3, 16.0, 0.8);
            sparks.flash(p, Vec3::new(1.0, 0.8, 0.5) * 1.3, 0.5, 0.06);
        }
        Fx::Ping(p) => {
            sparks.spray(p, Vec3::Z, Vec3::new(0.5, 0.7, 1.0) * 1.5, 3, 22.0, 1.2);
            sparks.hoop(p, Vec3::Z, Vec3::new(0.35, 0.6, 1.0), 1.6, 0.2);
        }
        Fx::Graze(p) => {
            sparks.line(here, p, color * 2.0, 0.06);
            sparks.hoop(here, Vec3::Z, color * 0.9, me.book().graze, 0.18);
            sparks.spray(p, Vec3::Z, Vec3::new(1.0, 0.9, 0.9) * 1.6, 4, 12.0, 0.6);
        }
        Fx::Hurt => {
            s.shake = 1.0;
            sparks.blast(here, FIRE, 0.9);
            sparks.burst(here, color * 1.6, 30, 16.0);
        }
        Fx::Down => {
            s.shake = 1.3;
            sparks.blast(here, FIRE, 2.6);
            sparks.hoop(here, Vec3::Z, FIRE * 1.6, 12.0, 0.7);
            let v = me.vel.extend(6.0);
            s.wrecks.push(Wreck { shape: format!("ship{}", me.ship), at: here, vel: v + Vec3::new(3.0, -4.0, 0.0), turn: Vec3::new(2.0, 1.0, 5.0), age: 0.0, lasts: 1.8, size: 1.0, pops: 0.1 });
        }
        Fx::Up => {
            for i in 0..3 {
                sparks.hoop(here, Vec3::Z, color * 1.4, 3.0 + i as f32 * 2.0, 0.4 + i as f32 * 0.15);
            }
        }
        Fx::Roll => sparks.hoop(here, Vec3::Z, color * 0.7, 3.4, 0.3),
        Fx::Fitted(f) => {
            let c = ink(f);
            sparks.hoop(here, Vec3::Z, c * 1.6, 7.0, 0.5);
            sparks.burst(here, c * 1.8, 50, 20.0);
            sparks.flash(here, c * 1.4, 2.6, 0.18);
        }
        Fx::Full => sparks.hoop(here, Vec3::Z, Vec3::new(0.5, 0.95, 1.0) * 1.3, 5.0, 0.5),
        Fx::Ram(p) => {
            s.shake = s.shake.max(0.5);
            sparks.burst(p, FIRE * 2.0, 40, 24.0);
        }
        Fx::Turned(p) => sparks.flash(p, Vec3::new(0.5, 0.9, 1.0) * 1.6, 0.8, 0.12),
        Fx::Pulse(_) | Fx::Missed | Fx::Wide(_) => {}
    }
}

fn tell(s: &mut Scene, n: &News, b: &Battle, sparks: &mut Sparks, hud: &mut Hud) {
    match n {
        News::Bolts(_, _, list) => {
            for (p, _) in list {
                sparks.flash(*p + Vec3::Z, THEIRS * 1.8, 0.9, 0.09);
            }
        }
        News::Broke(_, hull, p, _, gold) => {
            let size = hull.nature().size;
            sparks.blast(*p, if *gold { GOLD } else { FIRE }, size * 0.9);
            sparks.hoop(*p, Vec3::Z, FIRE, size * 3.2, 0.35);
            let turn = sparks.way() * 5.0;
            s.wrecks.push(Wreck { shape: hull.nature().name.into(), at: *p, vel: sparks.way() * 6.0 + Vec3::new(0.0, -5.0, 10.0), turn, age: 0.0, lasts: if hull.small() { 0.45 } else { 1.3 }, size: 1.25, pops: if hull.small() { 0.12 } else { 0.05 } });
            s.shake = s.shake.max(if p.z > -20.0 { 0.45 } else { 0.0 });
        }
        News::Gun(_, p, _) => {
            s.shake = s.shake.max(0.6);
            sparks.blast(*p, FIRE, 3.2);
            sparks.hoop(*p, Vec3::Z, FIRE * 1.4, 9.0, 0.5);
        }
        News::Turned(_) => {
            if let Some(b) = &b.boss {
                let p = b.at(b.next - 3.0);
                for i in 0..4 {
                    sparks.hoop(p, Vec3::Z, THEIRS * 1.3, 9.0 + i as f32 * 6.0, 0.4 + i as f32 * 0.18);
                }
            }
            s.shake = s.shake.max(0.5);
        }
        News::BossBroke(kind, p) => {
            s.shake = 1.4;
            hud.flash(Vec3::new(1.0, 0.8, 0.6), 0.55);
            for i in 0..5 {
                let off = sparks.way() * 9.0;
                sparks.blast(*p + off, FIRE, 3.0 + i as f32 * 0.6);
            }
            for i in 0..4 {
                sparks.hoop(*p, if i % 2 == 0 { Vec3::Z } else { Vec3::Y }, Vec3::new(1.0, 0.6, 0.3) * 1.5, 24.0 + i as f32 * 16.0, 0.8 + i as f32 * 0.25);
            }
            s.wrecks.push(Wreck { shape: format!("boss{kind}"), at: *p, vel: Vec3::new(1.5, -7.0, 13.0), turn: Vec3::new(0.25, 0.12, 0.35), age: 0.0, lasts: 4.6, size: 1.0, pops: 0.09 });
        }
        News::Pulse(_, at) => {
            let p = at.extend(0.0);
            hud.flash(Vec3::new(0.6, 0.9, 1.0), 0.35);
            s.shake = s.shake.max(0.7);
            let c = Vec3::new(0.35, 0.85, 1.0);
            for i in 0..6 {
                sparks.hoop(p + Vec3::Z * -(i as f32) * 9.0, Vec3::Z, c * 1.5, 16.0 + i as f32 * 7.0, 0.45 + i as f32 * 0.12);
            }
            sparks.hoop(p, Vec3::Y, c * 1.2, 46.0, 0.8);
            sparks.burst(p, c * 1.8, 90, 60.0);
            sparks.flash(p, c * 1.5, 5.0, 0.2);
        }
        _ => {}
    }
}

fn wrecks(s: &mut Scene, dt: f32, easel: &mut Easel, sparks: &mut Sparks) {
    for w in &mut s.wrecks {
        w.age += dt;
        w.at += w.vel * dt;
        w.vel.y -= 5.0 * dt;
        let k = 1.0 - w.age / w.lasts;
        easel.put(&w.shape, Transform::from_translation(w.at).with_rotation(Quat::from_euler(EulerRot::XYZ, w.turn.x * w.age, w.turn.y * w.age, w.turn.z * w.age)).with_scale(Vec3::splat(w.size * k.clamp(0.0, 0.25) * 4.0)), Paint::Tint(Vec3::new(0.30, 0.22, 0.20) + FIRE * k.max(0.0) * 0.7));
        w.pops -= dt;
        if w.pops < 0.0 {
            let big = w.shape.starts_with("boss");
            w.pops = if big { 0.07 } else { 0.09 };
            let off = sparks.way() * if big { 9.0 } else { 0.5 };
            if big {
                sparks.blast(w.at + off, FIRE, 1.6 + (1.0 - k) * 2.2);
            } else {
                sparks.add(Spark { at: w.at + off, vel: Vec3::Z * 6.0, color: FIRE * 1.6, size: 0.7, grow: 1.0, life: 0.3, ..default() });
                sparks.add(Spark { at: w.at + off, vel: Vec3::Z * 9.0, color: Vec3::splat(0.04), size: 0.7, grow: 2.0, life: 0.8, smoke: true, ..default() });
            }
        }
    }
    s.wrecks.retain(|w| w.age < w.lasts);
}

/// The LARK, for the shelf with all the games. Nose to -Z.
pub fn portrait(easel: &mut Easel) {
    crate::models::shapes(easel);
    easel.put("ship0", Transform::default(), Paint::Own);
    easel.put("trim0", Transform::default(), Paint::Tint(Vec3::new(0.35, 0.8, 1.0)));
}

/// One of theirs, for the same shelf.
pub fn foe_portrait(easel: &mut Easel) {
    crate::models::shapes(easel);
    easel.put(crate::book::Hull::ALL[0].nature().name, Transform::default(), Paint::Own);
}
