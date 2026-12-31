//! What flies about for a moment: dust, splashes, flames and confetti. Also the ropes and belts
//! of a driving machine, which are stretched into place every frame.

use crate::{game::{Game, Screen, Snd}, play::Play, scene::{Kit, Moves, Stage}, shapes::Shape};
use bevy::{light::{NotShadowCaster, NotShadowReceiver}, prelude::*};
use oz_brick::{level::Ground, part::{Device, Rim}, sim::Pose};
use oz_core::rng::Rng;

#[derive(Component)]
pub struct Bit {
    fly: Vec3,
    turn: Vec3,
    left: f32,
    life: f32,
    size: f32,
    /// Studs a second, every second.
    fall: f32,
    drag: f32,
}

#[derive(Resource)]
pub struct Dust {
    rng: Rng,
    cube: Handle<Mesh>,
    looks: Vec<Handle<StandardMaterial>>,
    since: f32,
}

const DUST: usize = 0;
const WATER: usize = 1;
const FIRE: usize = 2;
const SMOKE: usize = 3;
/// From here on: paper of many colours.
const SPARK: usize = 4;
const BOLT: usize = 5;
const PAPER: usize = 6;
const MOST: usize = 400;

impl FromWorld for Dust {
    fn from_world(w: &mut World) -> Self {
        let cube = w.resource_mut::<Assets<Mesh>>().add(Cuboid::from_length(1.0));
        let mut m = w.resource_mut::<Assets<StandardMaterial>>();
        let soft = |c: Color| StandardMaterial { base_color: c, alpha_mode: AlphaMode::Blend, perceptual_roughness: 1.0, ..default() };
        let mut looks = vec![
            m.add(soft(Color::srgba(0.86, 0.80, 0.70, 0.55))), m.add(StandardMaterial { perceptual_roughness: 0.1, ..soft(Color::srgba(0.75, 0.92, 1.0, 0.75)) }),
            m.add(StandardMaterial { emissive: LinearRgba::rgb(9.0, 3.4, 0.6), ..soft(Color::srgb(1.0, 0.6, 0.15)) }), m.add(soft(Color::srgba(0.8, 0.8, 0.82, 0.35))),
            m.add(StandardMaterial { emissive: LinearRgba::rgb(14.0, 9.0, 2.6), ..soft(Color::srgb(1.0, 0.9, 0.5)) }), m.add(StandardMaterial { emissive: LinearRgba::rgb(5.0, 4.0, 16.0), ..soft(Color::srgb(0.8, 0.8, 1.0)) }),
        ];
        for c in [0xe2_3b_2e, 0xf5_c5_2a, 0x1f_7a_c8, 0x2f_9e_58, 0xf0_7c_1e, 0xe9_5a_9c, 0xff_ff_ff_u32] { looks.push(m.add(StandardMaterial { base_color: crate::scene::hex(c).into(), perceptual_roughness: 0.5, cull_mode: None, ..default() })) }
        Self { rng: Rng::new(5), cube, looks, since: 0.0 }
    }
}

pub fn plugin(app: &mut App) {
    if crate::shots::wanted().is_some() { return }
    app.init_resource::<Dust>().add_message::<Glare>().add_systems(Update, (warm, spray, glare, fly, strings).chain().after(crate::drive::drive));
}

/// One speck of everything while the curtain is down, so that nothing is drawn for the first
/// time (and black, until its shader is ready) in the middle of a win.
fn warm(mut commands: Commands, d: Res<Dust>, v: Res<crate::drive::View>, eye: Query<&Transform, With<Camera3d>>, there: Query<(), With<Bit>>) {
    let Ok(eye) = eye.single() else { return };
    if v.cover < 0.95 || !there.is_empty() { return }
    for (i, look) in d.looks.iter().enumerate() {
        let at = eye.translation + eye.forward() * 20.0 + eye.right() * (i as f32 - 5.0) * 0.5;
        let bit = Bit { fly: Vec3::ZERO, turn: Vec3::ZERO, left: 1.0, life: 1.0, size: 0.1, fall: 0.0, drag: 0.0 };
        commands.spawn((Stage, bit, Mesh3d(d.cube.clone()), MeshMaterial3d(look.clone()), Transform::from_translation(at).with_scale(Vec3::splat(0.1)), NotShadowCaster, NotShadowReceiver));
    }
}

/// Turns what was heard into something to see, before the speakers take it.
pub fn spray(mut commands: Commands, mut d: ResMut<Dust>, game: Res<Game>, time: Res<Time>, there: Query<(), With<Bit>>, mut flashes: MessageWriter<Glare>) {
    let d = &mut *d;
    let calm = game.settings.calm;
    let mut room = MOST.saturating_sub(there.iter().count());
    let mut toss = |d: &mut Dust, n: usize, look: usize, at: Vec3, push: Vec3, spread: f32, size: f32, life: f32, fall: f32, drag: f32| {
        let n = if calm { n / 3 } else { n }.min(room);
        room -= n;
        for _ in 0..n {
            let r = &mut d.rng;
            let way = vec3(r.range(-1.0, 1.0), r.range(-0.3, 1.0), r.range(-1.0, 1.0)) * spread;
            let look = if look == PAPER { PAPER + r.below(7) } else { look };
            let life = life * r.range(0.6, 1.2);
            let size = size * r.range(0.6, 1.3);
            commands.spawn((
                Stage, Bit { fly: push + way, turn: vec3(r.range(-6.0, 6.0), r.range(-6.0, 6.0), r.range(-6.0, 6.0)), left: life, life, size, fall, drag },
                Mesh3d(d.cube.clone()), MeshMaterial3d(d.looks[look].clone()), Transform::from_translation(at + way * 0.05).with_scale(Vec3::ZERO), NotShadowCaster, NotShadowReceiver,
            ));
        }
    };
    let Some(p) = game.play.as_ref().filter(|_| matches!(game.screen(), Screen::Drive | Screen::Results)) else { return };
    let mut lit: Vec<(Vec3, f32)> = Vec::new();
    let mut flash = |at: Vec3, bright: f32| if !calm { lit.push((at, bright)) };
    for (s, at) in &game.sounds {
        match (s, at) {
            (Snd::Hit(f), Some(at)) if *f > 14.0 => toss(d, ((f * 0.2) as usize).min(14), DUST, *at, Vec3::Y * 2.0, 4.0, 0.34, 0.6, 6.0, 3.0),
            (Snd::Splash, Some(at)) => toss(d, 34, WATER, *at, Vec3::Y * 13.0, 7.0, 0.34, 0.9, 38.0, 0.2),
            (Snd::Kick, Some(at)) => toss(d, 10, SMOKE, *at, Vec3::ZERO, 8.0, 0.6, 0.5, 0.0, 4.0),
            (Snd::Hook, Some(at)) => toss(d, 6, FIRE, *at, Vec3::Y * 3.0, 6.0, 0.14, 0.4, 30.0, 0.0),
            (Snd::Spark(f), Some(at)) => toss(d, ((f * 0.5) as usize).clamp(2, 9), SPARK, *at, Vec3::Y * 5.0, 13.0, 0.17, 0.35, 34.0, 0.5),
            (Snd::Break, Some(at)) => {
                flash(*at, 9e5);
                toss(d, 20, SPARK, *at, Vec3::Y * 9.0, 20.0, 0.26, 0.7, 34.0, 0.4);
                toss(d, 10, SMOKE, *at, Vec3::Y * 3.0, 5.0, 0.9, 0.8, -3.0, 2.0);
                // Studs and splinters.
                toss(d, 14, PAPER, *at, Vec3::Y * 11.0, 13.0, 0.42, 1.3, 32.0, 0.2);
            }
            (Snd::Out, Some(at)) => {
                flash(*at, 4e6);
                toss(d, 34, FIRE, *at, Vec3::Y * 9.0, 17.0, 1.1, 0.6, 0.0, 2.6);
                toss(d, 24, SMOKE, *at, Vec3::Y * 9.0, 8.0, 1.8, 1.7, -5.0, 1.4);
                toss(d, 30, PAPER, *at, Vec3::Y * 20.0, 17.0, 0.5, 1.7, 32.0, 0.2);
                // A ring that runs out over the ground.
                for k in 0..30 { let t = k as f32 * std::f32::consts::TAU / 30.0; toss(d, 1, SPARK, *at, vec3(t.cos(), 0.04, t.sin()) * 34.0, 0.6, 0.4, 0.45, 0.0, 1.5) }
            }
            (Snd::Shot(to) | Snd::Zap(to), Some(at)) => {
                let bolt = matches!(s, Snd::Zap(_));
                flash(*at, 5e5);
                let n = (at.distance(*to) / 0.9).ceil().min(60.0);
                for k in 0..n as usize { let p = at.lerp(*to, k as f32 / n); let off = if bolt { vec3(0.0, (k as f32 * 2.3).sin(), (k as f32 * 3.1).cos()) * 0.45 } else { Vec3::ZERO }; toss(d, 1, if bolt { BOLT } else { SPARK }, p + off, Vec3::ZERO, 0.0, if bolt { 0.36 } else { 0.22 }, if bolt { 0.4 } else { 0.16 }, 0.0, 0.0) }
                if !bolt { let far = at.distance(*to); toss(d, 1, DUST, *at, (*to - *at) / (far / 170.0).max(0.05), 0.0, 0.9, (far / 170.0).max(0.05), 0.0, 0.0) }
                toss(d, 5, SMOKE, *at, (*to - *at).normalize_or_zero() * 8.0, 3.0, 0.6, 0.5, -2.0, 3.0);
            }
            (Snd::Boost, Some(at)) => { flash(*at, 6e5); toss(d, 16, BOLT, *at - Vec3::Y, Vec3::Y * 3.0, 9.0, 0.3, 0.45, 6.0, 1.0) }
            (Snd::Goal, _) => for m in 0..p.builds.len() { toss(d, 40, PAPER, p.focus(m) + Vec3::Y * 8.0, Vec3::Y * 18.0, 14.0, 0.5, 2.4, 22.0, 1.3) },
            (Snd::Win, _) if p.is_battle() || p.is_contest() => toss(d, 120, PAPER, p.focus(p.me) + Vec3::Y * 4.0, Vec3::Y * 24.0, 15.0, 0.5, 2.8, 22.0, 1.3),
            (Snd::Win, _) => {
                let goal = (p.course.goal.lo + p.course.goal.hi) * 0.5;
                for z in [-9.0, 9.0] { toss(d, 90, PAPER, vec3(goal.x, p.course.goal.lo.y + 1.0, goal.z + z), vec3(0.0, 26.0, -z * 0.7), 9.0, 0.5, 2.8, 22.0, 1.3) }
            }
            _ => {}
        }
    }
    for (at, bright) in lit.into_iter().take(3) { flashes.write(Glare(at, bright)); }
    // Rockets and fans that are on blow all the time.
    d.since += time.delta_secs();
    if d.since < 0.03 || p.paused { return }
    // As thick on a slow computer: what a long frame missed is already on its way.
    let puffs = ((d.since / 0.03) as usize).min(8);
    d.since = 0.0;
    for (m, health) in p.now.health.iter().enumerate() {
        if *health < 0.45 && d.rng.range(0.0, 1.0) > *health * 1.6 { toss(d, 1, SMOKE, p.focus(m) + Vec3::Y * 1.5, Vec3::Y * 7.0, 2.0, if *health <= 0.0 { 1.5 } else { 0.9 }, 1.3, -3.0, 1.0) }
    }
    for (m, b) in p.builds.iter().enumerate() {
        for (i, part) in b.parts.iter().enumerate() {
            let fire = match part.def().device { Some(Device::Rocket { .. } | Device::Torch { .. }) => true, Some(Device::Fan { water: true, .. }) => false, _ => continue };
            let push = p.now.inputs.get(m).and_then(|v| v.get(i)).copied().unwrap_or(0.0);
            if push.abs() < 0.1 { continue }
            let Some(body) = p.body_of.get(m).and_then(|b| b.get(i)).map(|b| p.body(m, b[0])) else { continue };
            let torch = matches!(part.def().device, Some(Device::Torch { .. }));
            let back = body.rot * part.orient().applyf(if torch { Vec3::X } else { Vec3::NEG_X }) * push.signum();
            let at = body.at + body.rot * part.centre() + back * 1.2;
            if fire {
                for k in 0..puffs {
                    let gone = back * k as f32 * 0.5;
                    toss(d, 3, FIRE, at + gone, back * 16.0, 2.5, 0.5, 0.3, 0.0, 2.0);
                    toss(d, 1, SMOKE, at + back + gone * 1.5, back * 9.0 + Vec3::Y * 2.0, 2.0, 0.7, 0.9, -2.0, 1.5);
                }
            }
            else if p.course.water.iter().any(|w| at.cmpge(w.lo).all() && at.cmple(w.hi + Vec3::Y).all()) { toss(d, puffs, WATER, at, back * 8.0 + Vec3::Y * 5.0, 3.0, 0.28, 0.5, 30.0, 0.5) }
        }
    }
}

/// A short, bright light at a place.
#[derive(Message)]
pub struct Glare(Vec3, f32);
#[derive(Component)]
struct Lit(f32, f32);

fn glare(mut commands: Commands, time: Res<Time>, mut new: MessageReader<Glare>, mut old: Query<(Entity, &mut Lit, &mut PointLight)>) {
    for (e, mut l, mut light) in &mut old {
        l.0 -= time.delta_secs() * 5.0;
        if l.0 <= 0.0 { commands.entity(e).despawn(); continue }
        light.intensity = l.1 * l.0 * l.0;
    }
    for g in new.read() {
        commands.spawn((Stage, Lit(1.0, g.1), PointLight { color: Color::srgb(1.0, 0.75, 0.4), intensity: g.1, range: 60.0, ..default() }, Transform::from_translation(g.0 + Vec3::Y * 3.0)));
    }
}

fn fly(mut commands: Commands, time: Res<Time>, mut bits: Query<(Entity, &mut Bit, &mut Transform)>) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut b, mut at) in &mut bits {
        b.left -= dt;
        if b.left <= 0.0 { commands.entity(e).despawn(); continue }
        let (fall, drag) = (b.fall, b.drag);
        b.fly.y -= fall * dt;
        b.fly *= (-drag * dt).exp();
        at.translation += b.fly * dt;
        at.rotate(Quat::from_scaled_axis(b.turn * dt));
        let k = (b.left / b.life).min((b.life - b.left) * 14.0).clamp(0.0, 1.0);
        let thin = if b.life > 1.5 { 0.12 } else { 1.0 };
        at.scale = vec3(b.size, b.size * thin, b.size) * k.sqrt();
    }
}

/// A stretch of rope or belt: which machine, and which of its lines.
#[derive(Component)]
pub struct Line(usize);

/// Ends of everything that is tied, now.
fn lines(p: &Play) -> Vec<(Vec3, Vec3, f32, u32)> {
    let mut out = Vec::new();
    let (was, now, mix) = (&p.before, &p.now, p.mix);
    for (m, ropes) in now.ropes.iter().enumerate() {
        for (i, r) in ropes.iter().enumerate() {
            let old = was.ropes.get(m).and_then(|o| o.get(i)).unwrap_or(r);
            let (a, b) = (old.a.lerp(r.a, mix), old.b.lerp(r.b, mix));
            let colour = if r.bungee { 0xe0563c } else { 0xe8d9b0 };
            // A slack rope hangs down in the middle.
            let spare = (r.length - a.distance(b)).max(0.0);
            let sag = (spare * a.distance(b) * 0.3).sqrt().min(5.0);
            let at = |t: f32| a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
            let n = 6;
            for k in 0..n { out.push((at(k as f32 / n as f32), at((k + 1) as f32 / n as f32), 0.12, colour)) }
        }
        let Some(b) = p.builds.get(m) else { continue };
        for t in &b.belts {
            let (Some(i), Some(j)) = (b.index(t.a), b.index(t.b)) else { continue };
            let r = |i: usize| match b.parts[i].def().rim { Some(Rim::Pulley(r) | Rim::Gear(r)) => r, _ => 0.5 };
            let seat = |i: usize| -> Option<(Vec3, Pose)> { let body = p.body(m, *p.body_of.get(m)?.get(i)?.first()?); Some((body.at + body.rot * b.parts[i].at.as_vec3(), body)) };
            let (Some((pa, body)), Some((pb, _))) = (seat(i), seat(j)) else { continue };
            // The pulley itself goes round, but its shaft always points the same way.
            let axis = body.rot * b.parts[i].orient().applyf(Vec3::X);
            let up = axis.cross((pb - pa).normalize_or_zero()).normalize_or_zero();
            for side in [1.0, -1.0] { out.push((pa + up * r(i) * side, pb + up * r(j) * side, 0.13, 0x2a2c30)) }
        }
    }
    out
}

fn strings(mut commands: Commands, game: Res<Game>, mut kit: ResMut<Kit>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut old: Query<(Entity, &Line, &mut Transform, &mut Visibility)>, mut stick: Local<Option<Handle<Mesh>>>, set: Query<(), With<Moves>>) {
    let all = if set.is_empty() { Vec::new() } else { game.play.as_ref().map(lines).unwrap_or_default() };
    let seat = |a: Vec3, b: Vec3, r: f32| Transform::from_translation((a + b) * 0.5).with_rotation(Quat::from_rotation_arc(Vec3::X, (b - a).normalize_or(Vec3::X))).with_scale(vec3(a.distance(b) + r, r * 2.0, r * 2.0));
    let mut have = 0;
    for (e, l, mut at, mut see) in &mut old {
        have = have.max(l.0 + 1);
        match all.get(l.0) {
            Some((a, b, r, _)) => { *at = seat(*a, *b, *r); see.set_if_neq(Visibility::Inherited); }
            None if all.is_empty() => commands.entity(e).despawn(),
            None => { see.set_if_neq(Visibility::Hidden); }
        }
    }
    for (i, (a, b, r, colour)) in all.iter().enumerate().skip(have) {
        let mesh = stick.get_or_insert_with(|| { let mut s = Shape::new(); s.at(Transform::IDENTITY).disc(0.5, 1.0); meshes.add(s.textured_mesh()) }).clone();
        let look = kit.surface(&mut crate::scene::Bench { meshes: &mut meshes, materials: &mut materials, images: &mut images }, if *colour == 0x2a2c30 { Ground::Rubber } else { Ground::Fabric }, *colour, 0.0);
        commands.spawn((Stage, Line(i), Mesh3d(mesh), MeshMaterial3d(look), seat(*a, *b, *r)));
    }
}
