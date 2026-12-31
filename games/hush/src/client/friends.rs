//! The others who came down: how they are built, how they carry themselves, and their lamps.

use super::{
    actors::{Bits, Flesh, Shines},
    beings::{self, Outfit}, manner, signs,
    scene::{Lamp, v3},
};
use crate::{
    data::{arms::Path, foes::{Body, Omen}, people::Gesture, words::{Sign, sign_of}},
    sim::{Game, hero::Do, map::{toward, turn}, party::Soul, works::ART_WIND},
};
use bevy::{mesh::skinning::SkinnedMeshInverseBindposes, prelude::*};
use oz_engine::art::Art;
use std::{collections::HashMap, f32::consts::{PI, TAU}, sync::{Arc, LazyLock, Mutex}};
use oz_core::noise::smooth;
use oz_engine::skeleton::{hide, ARM, CHEST, HEAD, HEM, HEM2, HIPS, Hide, JAW, NECK, Pose, Puppet, WAIST, sprint, stride};

type Made = Option<Arc<oz_engine::rig::Rig>>;
/// Dressed so far, and those being dressed: that takes a moment, so another thread does it.
static DRESSED: LazyLock<Mutex<HashMap<Outfit, Made>>> = LazyLock::new(Mutex::default);

pub fn dressed(fit: Outfit) -> Made {
    let mut all = DRESSED.lock().ok()?;
    if let Some(made) = all.get(&fit) {
        return made.clone();
    }
    // A long time at the mirror is a great many faces.
    if all.len() > 40 {
        all.retain(|_, made| made.is_none());
    }
    all.insert(fit, None);
    std::thread::spawn(move || {
        let rig = Arc::new(beings::delver(&fit));
        if let Ok(mut all) = DRESSED.lock() {
            all.insert(fit, Some(rig));
        }
    });
    None
}

struct Friend {
    fit: Outfit,
    doll: Puppet,
    glide: super::Glide,
    at: Vec2,
    yaw: f32,
    phase: f32,
    speed: f32,
    ahead: f32,
    side: f32,
    /// How hard they are turning, and gathering speed: they lean with both.
    bank: Vec2,
    hurt: f32,
    drip: f32,
    /// How far into a run they were when they threw themselves down.
    slid: f32,
    ran: f32,
    /// What they are saying with their hands, for how long, and at what.
    says: Option<(Sign, f32, Vec2, f32)>,
}

/// How near one of them has to be for friends to carry their weapons as if they meant it.
const READY_WITHIN: f32 = 14.0;

#[derive(Resource, Default)]
pub struct Friends {
    here: HashMap<u8, Friend>,
    hides: HashMap<Outfit, Hide>,
}

#[allow(clippy::too_many_arguments)]
pub fn walk(
    mut commands: Commands, time: Res<Time>, play: Res<super::Play>, mut friends: ResMut<Friends>, art: Res<Art>, skin: Res<Flesh>, mut meshes: ResMut<Assets<Mesh>>, mut bones: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut shines: ResMut<Shines>, mut bits: ResMut<Bits>, mut at: Query<&mut Transform>,
) {
    let friends = &mut *friends;
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    let others: &[Soul] = play.game.as_ref().map_or(&[], |g: &Game| &g.others);
    friends.here.retain(|id, f| {
        let here = others.iter().any(|o| o.id == *id);
        if !here {
            commands.entity(f.doll.root).despawn();
        }
        here
    });
    if others.is_empty() {
        return;
    }
    for o in others {
        let fit = Outfit::of(&o.save, o.id);
        // Dressed anew behind the curtain: until it is done they keep what they have on.
        if friends.here.get(&o.id).is_none_or(|f| f.fit != fit) && let Some(rig) = dressed(fit) {
            let hide = friends.hides.entry(fit).or_insert_with(|| hide(&rig, Body::Man, &mut meshes, &mut bones));
            let mut doll = Puppet::new(&mut commands, hide, &skin.0, &art);
            commands.entity(doll.root).insert((Visibility::Inherited, Transform::from_translation(v3(o.body.at, 0.0)).with_scale(Vec3::splat(doll.scale))));
            match friends.here.get_mut(&o.id) {
                Some(f) => {
                    commands.entity(f.doll.root).despawn();
                    doll.like(&f.doll);
                    (f.doll, f.fit) = (doll, fit);
                }
                None => {
                    friends.here.insert(o.id, Friend { fit, doll, glide: super::Glide::at(o.body.at), at: o.body.at, yaw: o.body.yaw, phase: 0.0, speed: 0.0, ahead: 0.0, side: 0.0, bank: Vec2::ZERO, hurt: 9.0, drip: 0.0, slid: 0.0, ran: 0.0, says: None });
                }
            }
            // What nobody wears any more is put away.
            let Friends { here, hides, .. } = &mut *friends;
            hides.retain(|fit, _| here.values().any(|f| f.fit == *fit));
            continue;
        }
        let Some(f) = friends.here.get_mut(&o.id) else { continue };
        let jump = o.body.at.distance(f.at) > 3.0;
        let k = if jump { 1.0 } else { 1.0 - (-50.0 * dt).exp() };
        let before = f.at;
        let to = f.glide.to(o.body.at, play.steps, play.between);
        f.at = f.at.lerp(if jump { o.body.at } else { to }, k);
        let turned = turn(f.yaw, o.body.yaw) * (1.0 - (-24.0 * dt).exp());
        f.yaw += turned;
        let step = if jump || dt <= 0.0 { Vec2::ZERO } else { f.at - before };
        if jump {
            bits.puff(v3(before, 0.8), [0.10, 0.09, 0.14], 12);
            bits.puff(v3(f.at, 0.8), [0.10, 0.09, 0.14], 12);
        }
        let ease = 1.0 - (-10.0 * dt).exp();
        let front = Vec2::new(-f.yaw.sin(), -f.yaw.cos());
        let pace = step / dt.max(1e-3);
        f.speed += (pace.length() - f.speed) * ease;
        let more = (pace.dot(front) - f.ahead) * ease;
        f.ahead += more;
        if dt > 0.0 {
            let to = Vec2::new((more / dt * 0.012).clamp(-0.12, 0.12), (turned / dt * f.speed * 0.010).clamp(-0.22, 0.22));
            f.bank += (to - f.bank) * (1.0 - (-6.0 * dt).exp());
        }
        f.side += (pace.dot(Vec2::new(-front.y, front.x)) - f.side) * ease;
        for fx in &play.fx {
            if let crate::sim::Fx::Ping { who, at, high, word } = fx && *who == o.id {
                f.says = Some((sign_of(word), 0.0, *at, *high));
            }
        }
        f.says = f.says.map(|(s, t, at, high)| (s, t + dt, at, high)).filter(|s| s.1 < signs::SIGN);
        let ready = play.game.as_ref().is_some_and(|g| g.foes.iter().any(|e| e.awake() && e.alive() && !e.ally && e.at.distance(f.at) < READY_WITHIN));
        let want = pose(f, o, ready, step.length(), now);
        // Struck: it goes through them.
        if o.body.since_hurt < f.hurt && o.body.since_hurt < 0.2 {
            let r = (now * 17.0).sin();
            f.doll.kick(CHEST, Vec3::new(5.0, r * 5.0, 3.0 * r));
            f.doll.kick(HEAD, Vec3::new(7.0, -r * 6.0, 4.0 * r));
            for a in ARM {
                f.doll.kick(a, Vec3::new(5.0, 0.0, 3.0 * r));
            }
        }
        f.hurt = o.body.since_hurt;
        f.doll.drive(&want, dt, |e, to, turn| {
            if let Ok(mut t) = at.get_mut(e) {
                *t = Transform::from_translation(to).with_rotation(turn);
            }
        });
        if let Ok(mut t) = at.get_mut(f.doll.root) {
            *t = Transform::from_translation(v3(f.at, 0.0)).with_rotation(Quat::from_rotation_y(f.yaw) * f.doll.lean()).with_scale(Vec3::splat(f.doll.scale));
        }
        if fit.lit {
            // Two lamps side by side are not twice as bright to eyes that are used to one.
            let gap = play.game.as_ref().map_or(9.0, |g| g.body.at.distance(f.at));
            let hand = f.at + front * 0.35 - Vec2::new(-front.y, front.x) * 0.25;
            let flicker = 1.0 + (now * 11.0 + f32::from(o.id)).sin() * 0.04 + (now * 6.3).sin() * 0.03;
            shines.0.push(Lamp { at: v3(hand, if o.down.is_some() { 0.45 } else { 1.15 }), color: [1.0, 0.66, 0.32], power: 0.42 * flicker * (0.35 + 0.65 * smooth((gap - 1.0) / 4.0)), reach: 11.0 });
        }
        f.drip += dt;
        if f.drip > 0.12 {
            f.drip = 0.0;
            let around = v3(f.at, 0.4 + (now * 7.0).sin().abs() * 1.1);
            if let Some((_, does)) = fit.weapon {
                let hand = f.at + front * 0.62 + Vec2::new(-front.y, front.x) * 0.30;
                bits.touch(does, v3(hand, 0.95 + (now * 13.0).sin() * 0.22), 1.0);
            }
            if o.body.burning > 0.0 {
                bits.ember(around);
            }
            if o.body.ward > 0.0 {
                bits.push(super::actors::Bit { at: around + Vec3::new((now * 9.0).sin() * 0.4, 0.0, (now * 9.0).cos() * 0.4), pace: Vec3::Y * 0.5, life: 0.5, size: 0.04, color: [0.5, 0.75, 1.0], ..default() });
            }
        }
    }
}

/// The body gathering what it is about to let go of (`gather`, 0..1), and letting go of it.
fn art_pose(p: &mut Pose, how: Gesture, gather: f32, said: bool, out: f32, now: f32) {
    let shake = if said { 0.0 } else { (now * 41.0).sin() * 0.04 * gather };
    let k = gather * (1.0 - out);
    match how {
        Gesture::Slam => {
            // Both arms up over the head, and then the floor.
            p.arm(0, 2.75 * k + 0.95 * out + shake, 0.0, 0.22, 0.45 * k + 0.15, 0.2);
            p.arm(1, 2.75 * k + 0.95 * out - shake, 0.0, 0.22, 0.45 * k + 0.15, 0.2);
            p.add(WAIST, 0.22 * k - 0.70 * out, 0.0, 0.0);
            p.add(CHEST, 0.28 * k - 0.45 * out, 0.0, 0.0);
            p.leg(0, 0.75 * out, 1.15 * out + 0.15, -0.16);
            p.leg(1, 0.25 * out, 1.30 * out + 0.15, 0.18);
        }
        Gesture::Spread => {
            p.arm(0, 0.55 + 0.75 * out, 0.2 * k, -0.15 + 1.25 * out, 1.9 * k + 0.1, -0.4 * out + shake);
            p.arm(1, 0.55 + 0.75 * out, 0.2 * k, -0.15 + 1.25 * out, 1.9 * k + 0.1, -0.4 * out - shake);
            p.add(CHEST, -0.42 * k + 0.38 * out, 0.0, 0.0);
            p.add(HEAD, -0.30 * k + 0.55 * out, 0.0, 0.0);
            p.leg(0, 0.15, 0.40 * k + 0.1, -0.20);
            p.leg(1, 0.10, 0.45 * k + 0.1, 0.20);
        }
        Gesture::Kneel => {
            let down = gather;
            p.leg(0, 1.30 * down, 1.55 * down, -0.10);
            p.leg(1, -0.15 * down, 1.65 * down, 0.12);
            p.add(WAIST, -0.45 * k + 0.12 * out, 0.0, 0.0);
            p.add(CHEST, -0.30 * k + 0.34 * out, 0.0, 0.0);
            p.add(HEAD, -0.35 * k + 0.50 * out, 0.0, 0.0);
            p.arm(0, 0.95 + 0.70 * out + shake, 0.0, 0.10 + 0.75 * out, 0.50 * k, 0.3);
            p.arm(1, 0.60 + 0.80 * out - shake, 0.0, 0.20 + 0.75 * out, 1.30 * k, 0.3);
        }
        Gesture::Charge => {
            p.add(WAIST, -0.45 * gather, 0.55 * k - 0.5 * out, 0.0);
            p.add(CHEST, -0.35 * gather, 0.50 * k - 0.55 * out, 0.0);
            p.arm(0, 1.10 * k + 0.45 * out, 0.4 * k, 0.05, 1.7 * k + 0.4, 0.0);
            p.arm(1, -0.55 * k + 1.60 * out + shake, 0.0, 0.25, 1.3 * k + 0.15, 0.1);
            p.leg(0, 1.05 * gather, 1.15 * gather, -0.10);
            p.leg(1, -0.65 * gather, 0.45 * gather + 0.1, 0.12);
        }
        Gesture::Veil => {
            p.arm(0, 1.65 * k + 0.6 * out, -0.75 * k, 0.15 + 0.9 * out, 1.75 * k + 0.2, 0.0);
            p.arm(1, 0.35 * k + 1.35 * out, 0.9 * k - 0.5 * out, 0.1 + 0.9 * out, 1.5 * k + 0.1, shake);
            p.add(WAIST, -0.30 * k, -0.7 * k + 0.6 * out, 0.0);
            p.add(CHEST, -0.18 * k, -0.6 * k + 0.6 * out, 0.0);
            p.add(HEAD, -0.22 * k, 0.8 * k - 0.4 * out, 0.0);
            p.leg(0, 0.55 * gather, 0.80 * gather, -0.18);
            p.leg(1, 0.05, 0.75 * gather, 0.18);
        }
    }
    (p.plant, p.fast, p.firm) = (true, if said { 46.0 } else { 18.0 }, 0.8);
}

fn pose(f: &mut Friend, o: &Soul, ready: bool, gone: f32, now: f32) -> Pose {
    let b = &o.body;
    let seed = f32::from(o.id) * 1.9;
    let pace = (f.speed / 2.2).min(1.0);
    let run = ((f.speed - 3.2) / 2.6).clamp(0.0, 1.0);
    let swing = 0.26 + 0.20 * pace + 0.22 * run;
    // Going back, the legs go the other way round.
    let way = if f.ahead < -0.4 { -1.0 } else { 1.0 };
    // Running, each step carries farther than the legs are long.
    let step = (2.0 * 0.82 * f.doll.scale * swing.sin()).max(0.05) * (1.0 - run) + 1.42 * f.doll.scale * run;
    f.phase = (f.phase + way * gone * PI / step).rem_euclid(TAU * 100.0);
    let (sin, cos) = f.phase.sin_cos();
    let breath = (now * 1.8 + seed).sin();
    let side = (f.side / 3.5).clamp(-1.0, 1.0);
    let mut p = Pose::default();
    stride(&mut p, f.phase, swing * pace.max(0.02), 0.70 * pace, 0.12);
    sprint(&mut p, f.phase, run);
    // Facing one way and going another: the hips go where the feet do.
    // The shoulders go against the hips, and the head stays where it looks.
    let (hip, chest) = (sin * (0.12 * pace + 0.14 * run), sin * (0.15 * pace + 0.22 * run));
    p.set(HIPS, -run * 0.08, -hip - side * 0.45, cos * 0.05 * pace);
    p.set(WAIST, -0.05 - 0.09 * pace - run * 0.10, side * 0.22 + hip + chest * 0.4, -cos * 0.04 * pace);
    p.set(CHEST, -0.05 + breath * 0.025 - run * (0.10 + cos * cos * 0.05), side * 0.22 + chest * 0.6, 0.0);
    p.set(NECK, 0.05 + b.pitch * 0.35 + run * 0.20, -chest * 0.5, 0.0);
    p.set(HEAD, 0.05 + b.pitch * 0.45 + run * 0.16, (now * 0.5 + seed).sin() * 0.12 * (1.0 - pace) - chest * 0.5, 0.0);
    p.tip = Vec2::new(-0.10 * run - f.bank.x, f.bank.y);
    // Arms go with the other leg.
    let (la, ra) = (-sin * 0.20 * pace, sin * 0.26 * pace);
    // The lamp held a little out, the iron held low and ready.
    p.arm(0, if f.fit.lit && f.fit.off.is_none() { 0.62 } else { 0.34 } + la * 0.6 + breath * 0.02, 0.0, -0.14, 0.92 + la.max(0.0) * 0.4 + run * 0.3, 0.0);
    p.arm(1, 0.36 + ra + breath * 0.03, 0.0, 0.14, 0.95 + ra.max(0.0) * 0.4 + run * 0.3, -0.10);
    if run > 0.0 {
        // Elbows bent and driving; the lamp is kept from the worst of it, and the iron is carried low.
        let steady = if f.fit.lit && f.fit.off.is_none() { 0.45 } else { 1.0 };
        let (l, r) = (-sin * 0.85 * steady, sin * 0.70);
        let mut full = Pose::default();
        full.arm(0, 0.12 + (1.0 - steady) * 0.65 + l, 0.30 * l, -0.16, 1.45 - l * 0.35, 0.0);
        full.arm(1, 0.02 + r, 0.30 * r.min(0.0), 0.18, 1.30 - r * 0.35, -0.25);
        for a in ARM {
            for j in a..a + 3 {
                p.turn[j] = p.turn[j].lerp(full.turn[j], run);
            }
        }
    }
    if let Some((weapon, _)) = f.fit.weapon {
        signs::carry(&mut p, weapon, f.fit.off.is_none() && !f.fit.lit, ready, breath, run);
    }
    if let Some((sign, t, at, high)) = f.says.filter(|_| matches!(b.now, Do::Stand)) {
        let to = at - f.at;
        signs::sign(&mut p, sign, t, turn(f.yaw, toward(to)).clamp(-1.6, 1.6), f32::atan2(high - 1.3, to.length().max(1.0)));
    }
    // What they had when they threw themselves down.
    if !matches!(b.now, Do::Dodge { .. }) {
        f.ran += (run - f.ran) * 0.3;
        f.slid = 0.0;
    } else if f.slid == 0.0 {
        f.slid = f.ran.max(0.01);
    }
    // Quick enough that the legs are where they should be and not where they were.
    p.fast = 15.0 + run * 23.0;

    if o.down.is_some() {
        // On the knees and one hand, and not getting up by themselves.
        let heave = (now * 2.4 + seed).sin();
        p = Pose { fast: 6.0, firm: 0.8, plant: true, ..Pose::default() };
        p.set(HIPS, -0.35, 0.0, 0.10);
        p.set(WAIST, -0.45 + heave * 0.03, 0.0, 0.08);
        p.set(CHEST, -0.45 + heave * 0.06, 0.15, 0.05);
        p.set(NECK, -0.25, 0.0, 0.1);
        p.set(HEAD, -0.25 + heave * 0.05, 0.1, 0.15);
        p.arm(0, 1.15, 0.0, -0.20, 0.25, 0.4);
        p.arm(1, 0.75, 0.0, 0.15, 0.9, 0.5);
        p.leg(0, 0.35, 1.75, -0.12);
        p.leg(1, 0.20, 1.65, 0.14);
        p.set(HEM, 0.4, 0.0, 0.0);
        return p;
    }
    if b.blocking {
        if f.fit.off.is_some() {
            p.arm(0, 1.20, -0.55, 0.10, 1.35, -0.2);
        } else {
            p.arm(0, 1.25, -0.35, 0.15, 1.30, -0.3);
            p.arm(1, 1.35, 0.75, 0.0, 1.35, 0.2);
        }
        p.add(CHEST, -0.10, -0.25, 0.0);
        p.fast = 24.0;
    }
    match b.now {
        Do::Strike { blow, heavy, .. } => {
            let made = o.save.swing(blow, heavy);
            let (w, mv) = (made.weapon.facts(), made.blow);
            let wind = (w.wind * mv.wind).max(0.06);
            let rest = (w.rest * mv.rest).max(0.08);
            let back = smooth(b.t / (wind * 0.62));
            let through = smooth((b.t - wind * 0.55) / (wind * 0.45));
            let after = smooth((b.t - wind - rest * 0.45) / (rest * 0.7));
            let (omen, which) = match mv.path {
                Path::Thrust => (Omen::Diamond, 0),
                Path::Over | Path::Slam => (Omen::Triangle, 0),
                Path::Shot => (Omen::Dart, 0),
                Path::Right | Path::Spin => (Omen::Ring, 1),
                Path::Left => (Omen::Ring, 2),
                Path::Up => (Omen::Ring, 4),
            };
            let guard = p.clone();
            manner::strike(&mut p, Body::Man, omen, which, back, through);
            if mv.path == Path::Spin {
                p.add(HIPS, 0.0, -through * (1.0 - after) * TAU * 0.9, 0.0);
            }
            p.blend(&guard, after);
            (p.fast, p.firm) = (42.0, 0.85);
        }
        Do::Dodge { .. } if f.slid > 0.6 => {
            // Out of a run: down on one hip, the other foot first, under whatever it was.
            let k = smooth(b.t / 0.09) * (1.0 - smooth((b.t - crate::sim::hero::DODGE * 0.72) / (crate::sim::hero::DODGE * 0.28)));
            let mut q = Pose { fast: 30.0, plant: true, ..Pose::default() };
            q.leg(0, 1.55, 0.12, -0.10);
            q.leg(1, 1.15, 2.05, 0.35);
            q.set(HIPS, 0.42, -0.35, 0.10);
            q.set(WAIST, 0.12, 0.15, 0.0);
            q.set(CHEST, -0.20, 0.25, 0.0);
            q.set(NECK, -0.25, 0.0, 0.0);
            q.set(HEAD, -0.20, 0.0, 0.0);
            q.arm(0, -0.75, 0.0, -0.45, 0.25, 0.6);
            q.arm(1, 1.25, 0.0, 0.55, 0.60, -0.3);
            p.blend(&q, k);
            (p.plant, p.fast) = (true, 30.0);
        }
        Do::Dodge { way } => {
            // Low, and the way they are going.
            let low = (b.t / crate::sim::hero::DODGE * PI).clamp(0.0, PI).sin();
            let turned = Vec2::new(way.dot(Vec2::new(f.yaw.cos(), -f.yaw.sin())), way.dot(Vec2::new(-f.yaw.sin(), -f.yaw.cos())));
            p.leg(0, 0.35 + low * 0.7, 0.5 + low * 1.0, -0.15 - turned.x.min(0.0).abs() * 0.4);
            p.leg(1, 0.15 + low * 0.4, 0.5 + low * 1.1, 0.15 + turned.x.max(0.0) * 0.4);
            p.add(WAIST, -0.45 * low * turned.y.max(0.2), 0.0, -0.35 * low * turned.x);
            p.add(CHEST, -0.30 * low, 0.0, -0.25 * low * turned.x);
            p.tip = Vec2::new(-0.16 * turned.y, -0.22 * turned.x) * low;
            (p.plant, p.fast) = (true, 26.0);
        }
        Do::Cast { said, .. } => {
            let k = if said { 1.0 } else { 0.4 + 0.1 * (now * 30.0).sin() };
            p.arm(0, 1.0 + 0.55 * k, 0.15, -0.30 + 0.3 * k, 1.1 * (1.0 - k), -0.5 * k);
            p.add(CHEST, 0.10 - 0.25 * k, -0.25 + 0.5 * k, 0.0);
            p.fast = 24.0;
        }
        Do::Art { said } => {
            let k = smooth(b.t / ART_WIND);
            art_pose(&mut p, o.save.calling().art.gesture, k, said, smooth((b.t - ART_WIND) / 0.10), now);
        }
        Do::Drink { .. } => {
            p.arm(0, 1.15, -0.25, 0.05, 2.05, 0.3);
            p.add(HEAD, 0.35, 0.0, 0.0);
            p.fast = 14.0;
        }
        Do::Stagger { .. } => {
            p.add(WAIST, 0.25, 0.0, 0.1);
            p.add(CHEST, 0.32, 0.2, -0.1);
            p.add(HEAD, -0.3, 0.0, 0.0);
            p.arm(1, 0.5, 0.0, 0.7, 0.7, 0.3);
            (p.fast, p.firm) = (16.0, 0.5);
        }
        Do::Stand => {}
    }
    // Hurt badly, they carry themselves so.
    let worn = (1.0 - b.life / b.max_life.max(1.0) * 2.6).clamp(0.0, 1.0);
    p.add(WAIST, -0.16 * worn, 0.0, 0.05 * worn);
    p.add(NECK, -0.12 * worn, 0.0, 0.0);
    p.set(JAW, -0.10 * worn - 0.06 * run, 0.0, 0.0);
    let drag = (f.speed * 0.09).min(0.5) * if way < 0.0 { -0.6 } else { 1.0 };
    let flutter = (now * 5.7 + seed).sin() * 0.03;
    p.set(HEM, -drag - p.turn[HIPS].x * 0.8 + flutter, 0.0, -side * 0.2);
    p.set(HEM2, -drag * 0.7 + flutter * 1.6, 0.0, -side * 0.2);
    p
}
