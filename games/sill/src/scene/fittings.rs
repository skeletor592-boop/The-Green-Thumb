//! What fires, the kitchen stove, the fountain, the bath and the fridge do while they are on: flames that
//! light what is around them, sparks, steam, water, and a door that swings.

use super::{Kit, Places, dress, mesh, visible};
use crate::{
    game::{Game, Home},
    house::{LOW, fittings::{BATH, BATH_SPOUT, FILLS, FRIDGE, FRIDGE_WALL, FIRE_BOWL, Fitting, KETTLE, OVEN, PANE, RINGS, SHOWER_HEAD, SPOUT}},
    plants::Pile,
    shape::{Dice, Look, Shape, hex, smooth},
};
use bevy::{light::{NotShadowCaster, NotShadowReceiver}, prelude::*};
use std::f32::consts::{PI, TAU};

/// Everything that is only there while something is on.
#[derive(Component)]
pub struct Runs(Fitting);

/// A light that flickers, and how bright it is at its brightest.
#[derive(Component)]
pub struct Flickers(f32);

/// How something of a fire moves.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// A tongue of flame, which licks and sways.
    Licks,
    /// A ring of small flames, which only trembles.
    Trembles,
    /// A spark, which flies up and goes out.
    Flies,
    /// Smoke or steam, which rises and spreads. It goes so far up.
    Rises(f32),
}

/// A moving part: which way, where its foot is, how large it is, and when it began.
#[derive(Component)]
pub struct Part {
    way: Way,
    at: Vec3,
    size: Vec3,
    phase: f32,
}

/// The water in the bath, what runs into it, and what falls in the fountain.
#[derive(Component)]
pub enum Water {
    Bath,
    Runs,
    Falls,
    Showers,
}

/// The door of a fridge, and how far it is open, 0 to 1.
#[derive(Component)]
pub struct Door(Fitting, f32);

const FIRE: Color = Color::srgb(1.0, 0.50, 0.18);
/// How bright fires are, in the lumens that the lamps of the rooms are told in.
const STOVE_LUMENS: f32 = 75_000.0;
const PIT_LUMENS: f32 = 230_000.0;
const OVEN_LUMENS: f32 = 9_000.0;
const FRIDGE_LUMENS: f32 = 26_000.0;

/// A tongue of flame, one metre high and one wide, as three skins in one another: what is seen through more of
/// them is brighter, so it is hot in the middle and has no edge.
fn tongue(foot: Vec3, tip: Vec3) -> Shape {
    let mut s = Shape::default();
    for skin in [1.0, 0.72, 0.42] {
        let profile: Vec<(f32, f32)> = (0..=14).map(|i| {
            let t = i as f32 / 14.0;
            (0.5 * skin * (t * PI).sin().max(0.0).powf(0.8) * (1.0 - t * 0.55), t * (0.55 + 0.45 * skin))
        }).collect();
        s.lathe(Vec3::ZERO, &profile, Vec3::ONE, 14);
    }
    for (p, c) in s.pos.iter().zip(&mut s.col) {
        // (It fades in over its foot, and out towards its tip.)
        let t = p[1].clamp(0.0, 1.0);
        let colour = foot.lerp(tip, smooth(t * 1.1)) * smooth(t / 0.16) * (1.0 - t).powf(0.8);
        *c = [colour.x, colour.y, colour.z, 1.0];
    }
    s
}

/// The small blue flames around a ring of the kitchen stove.
fn ring() -> Shape {
    const FLAMES: usize = 18;
    let mut s = Shape::default();
    for i in 0..FLAMES {
        let (sin, cos) = (i as f32 / FLAMES as f32 * TAU).sin_cos();
        let foot = Vec3::new(cos * 0.036, 0.0, sin * 0.036);
        let way = [foot, foot + Vec3::new(cos * 0.013, 0.006, sin * 0.013), foot + Vec3::new(cos * 0.019, 0.022, sin * 0.019)];
        s.tube(&way, 7, None, |t| 0.0048 * (1.0 - t).max(0.05), |t| Vec3::new(0.12, 0.45, 2.6) * (1.0 - t * 0.75) + Vec3::new(0.5, 0.35, 0.1) * t * 0.5);
    }
    s
}

/// What glows under a fire of wood.
fn embers(wide: f32, many: usize, flat: f32) -> Shape {
    let mut s = Shape::default();
    let mut dice = Dice::new(6);
    for _ in 0..many {
        let (a, r) = (dice.roll() * TAU, dice.roll().sqrt() * wide);
        s.ball(Vec3::new(a.cos() * r, dice.roll() * 0.03, a.sin() * r * flat), 0.012 + dice.roll() * 0.022, Vec3::new(1.0, 0.26, 0.06) * (0.5 + dice.roll() * 2.0), 8, 0.7);
    }
    s
}

/// Water that is thrown up by the fountain and falls in its bowl, in threads around it.
fn threads() -> Shape {
    const THREADS: usize = 26;
    let mut s = Shape::default();
    let mut dice = Dice::new(15);
    for i in 0..THREADS {
        let a = i as f32 / THREADS as f32 * TAU;
        let far = 0.30 + dice.roll() * 0.14;
        let way: Vec<Vec3> = (0..=12).map(|k| {
            let t = k as f32 / 12.0;
            // From the top of the stone up a little, over, and down to the water in the bowl.
            let high = 1.1 + t * 0.62 - t * t * 0.96;
            Vec3::new(a.cos() * far * t, high, a.sin() * far * t)
        }).collect();
        s.tube(&way, 5, None, |t| 0.0035 + 0.0035 * (t * 23.0 + i as f32).sin().abs() * t, |_| Vec3::ONE);
    }
    s
}

/// What comes out of the head of a shower, so far down: many thin threads, broken here and there.
fn rain(long: f32) -> Shape {
    const THREADS: usize = 34;
    let mut s = Shape::default();
    for i in 0..THREADS {
        let (sin, cos) = (i as f32 * 2.4).sin_cos();
        let far = (i as f32 / THREADS as f32).sqrt() * 0.095;
        let way = |t: f32| Vec3::new(cos * far * (1.0 + t * 0.9), -t * long, sin * far * (1.0 + t * 0.9));
        s.tube(&(0..=14).map(|k| way(k as f32 / 14.0)).collect::<Vec<_>>(), 5, None, |t| 0.0012 + 0.0022 * (t * 29.0 + i as f32 * 1.7).sin().max(0.0), |_| Vec3::ONE);
    }
    s
}

pub fn make(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, kit: &Kit, home: &Home, places: &Places) {
    let (flame, coal) = (&kit.flame, materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, fog_enabled: false, ..default() }));
    let smoke = materials.add(StandardMaterial { base_color: Color::srgba(0.72, 0.72, 0.74, 0.05), perceptual_roughness: 1.0, reflectance: 0.0, alpha_mode: AlphaMode::Blend, ..default() });
    let lick = meshes.add(mesh(tongue(Vec3::new(1.5, 0.75, 0.22), Vec3::new(1.1, 0.16, 0.02))));
    let spark = { let mut s = Shape::default(); s.ball(Vec3::ZERO, 0.006, Vec3::new(7.0, 2.6, 0.6), 6, 1.0); meshes.add(mesh(s)) };
    let puff = { let mut s = Shape::default(); s.ball(Vec3::ZERO, 1.0, Vec3::ONE, 20, 1.0); meshes.add(mesh(s)) };
    let mut dice = Dice::new(29);
    for what in Fitting::ALL.into_iter().filter(|w| places.is(w.site())) {
        let root = commands.spawn((Runs(what), Transform::default(), Visibility::Hidden, places.here())).id();
        let origin = what.moved();
        let moves = |commands: &mut Commands, shape: &Handle<Mesh>, look: &Handle<StandardMaterial>, part: Part| {
            commands.spawn((Transform::from_translation(part.at).with_scale(part.size), part, Mesh3d(shape.clone()), MeshMaterial3d(look.clone()), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
        };
        match what {
            Fitting::WoodStove => {
                // Flat before the dark pane, as one sees a fire behind glass.
                let (lo, hi) = (PANE[0] + origin, PANE[1] + origin);
                for i in 0..7 {
                    let x = lo.x + 0.05 + (hi.x - lo.x - 0.1) * i as f32 / 6.0;
                    let high = 0.13 + dice.roll() * 0.13;
                    moves(commands, &lick, flame, Part { way: Way::Licks, at: Vec3::new(x, lo.y + 0.015, lo.z + 0.006), size: Vec3::new(0.075, high, 0.008), phase: dice.roll() * 9.0 });
                }
                let bed = Vec3::new((lo.x + hi.x) * 0.5, lo.y + 0.018, lo.z + 0.004);
                commands.spawn((Mesh3d(meshes.add(mesh(embers(0.13, 26, 0.03)))), MeshMaterial3d(coal.clone()), Transform::from_translation(bed), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
                let at = Vec3::new(bed.x, lo.y + 0.16, lo.z + 0.32);
                commands.spawn((Flickers(STOVE_LUMENS), PointLight { color: FIRE, intensity: STOVE_LUMENS, range: 6.0, radius: 0.08, shadow_maps_enabled: true, ..default() }, Transform::from_translation(at), ChildOf(root)));
            }
            Fitting::FirePit | Fitting::FireBowl => {
                // (In the bowl it is a smaller one.)
                let (foot, big) = if what == Fitting::FirePit { (Vec3::new(5.9, LOW + 0.05, 13.8) + origin, 1.0) } else { (FIRE_BOWL + origin, 0.72) };
                for i in 0..13 {
                    let (a, far) = (i as f32 * 2.4, 0.035 * i as f32 * 0.55);
                    let high = (0.72 - far * 1.1) * (0.7 + dice.roll() * 0.5) * big;
                    moves(commands, &lick, flame, Part { way: Way::Licks, at: foot + Vec3::new(a.cos() * far, 0.0, a.sin() * far), size: Vec3::new(0.2 * big, high, 0.2 * big), phase: dice.roll() * 9.0 });
                }
                for _ in 0..16 {
                    let (a, far) = (dice.roll() * TAU, dice.roll() * 0.16);
                    moves(commands, &spark, &coal, Part { way: Way::Flies, at: foot + Vec3::new(a.cos() * far, 0.3, a.sin() * far), size: Vec3::splat(0.8 + dice.roll() * 0.7), phase: dice.roll() });
                }
                for i in 0..9 {
                    moves(commands, &puff, &smoke, Part { way: Way::Rises(2.6), at: foot + Vec3::Y * 0.7, size: Vec3::splat(0.34), phase: i as f32 / 9.0 });
                }
                commands.spawn((Mesh3d(meshes.add(mesh(embers(0.27, 70, 1.0)))), MeshMaterial3d(coal.clone()), Transform::from_translation(foot), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
                let at = foot + Vec3::Y * 0.5;
                commands.spawn((Flickers(PIT_LUMENS), PointLight { color: FIRE, intensity: PIT_LUMENS, range: 11.0, radius: 0.15, shadow_maps_enabled: true, ..default() }, Transform::from_translation(at), ChildOf(root)));
            }
            Fitting::Stove | Fitting::FlatStove => {
                let blue = meshes.add(mesh(ring()));
                for at in [RINGS[KETTLE], RINGS[0]] {
                    moves(commands, &blue, flame, Part { way: Way::Trembles, at: at + origin, size: Vec3::ONE, phase: at.x * 7.0 });
                }
                for i in 0..6 {
                    moves(commands, &puff, &smoke, Part { way: Way::Rises(0.5), at: SPOUT + origin, size: Vec3::splat(0.07), phase: i as f32 / 6.0 });
                }
                // The oven is warm behind its window.
                let mut pane = Shape::default();
                pane.block(OVEN[0] + Vec3::new(0.03, 0.03, -0.002), OVEN[1].with_z(OVEN[0].z) - Vec3::new(0.03, 0.03, 0.0), Vec3::ONE, 0.0, false);
                for (p, c) in pane.pos.iter().zip(&mut pane.col) {
                    let t = (p[1] - OVEN[0].y) / (OVEN[1].y - OVEN[0].y);
                    let warm = Vec3::new(0.34, 0.10, 0.018) * (0.25 + 0.9 * t);
                    *c = [warm.x, warm.y, warm.z, 1.0];
                }
                commands.spawn((Mesh3d(meshes.add(mesh(pane))), MeshMaterial3d(coal.clone()), Transform::from_translation(origin), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
                let at = Vec3::new(10.41, 0.45, 9.08) + origin;
                commands.spawn((PointLight { color: FIRE, intensity: OVEN_LUMENS, range: 2.2, radius: 0.1, shadow_maps_enabled: false, ..default() }, Transform::from_translation(at), ChildOf(root)));
            }
            Fitting::Fountain => {
                let foot = Vec3::new(6.5, LOW, 19.4);
                commands.spawn((Water::Falls, Mesh3d(meshes.add(mesh(threads()))), MeshMaterial3d(kit.drop.clone()), Transform::from_translation(foot), NotShadowCaster, ChildOf(root)));
                for i in 0..4 {
                    moves(commands, &puff, &kit.mist, Part { way: Way::Rises(0.2), at: foot + Vec3::Y * 0.84, size: Vec3::splat(0.3), phase: i as f32 / 4.0 });
                }
            }
            Fitting::Shower => {
                let head = SHOWER_HEAD + origin;
                commands.spawn((Water::Showers, Mesh3d(meshes.add(mesh(rain(head.y - 0.06)))), MeshMaterial3d(kit.drop.clone()), Transform::from_translation(head), NotShadowCaster, ChildOf(root)));
            }
            // (Its water is there for a while after the tap is turned off.)
            Fitting::Bath => {
                /// How much of the light of the room gets down to the water.
                const IN_THE_ROOM: f32 = 0.42;
                let [lo, hi] = BATH;
                let size = hi - lo;
                let mut sheet = Shape::default();
                sheet.block(Vec3::new(-0.5, -0.004, -0.5), Vec3::new(0.5, 0.0, 0.5), hex(0xa9c6c6) * IN_THE_ROOM, 0.0, false);
                commands.spawn((Water::Bath, places.here(), Mesh3d(meshes.add(mesh(sheet))), MeshMaterial3d(kit.looks[&Look::Glaze].clone()), Transform::from_translation((lo + hi) * 0.5).with_scale(size.with_y(1.0)), Visibility::Hidden, NotShadowCaster));
                let mut run = Shape::default();
                run.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.009, 0.0), (0.008, 1.0), (0.0, 1.0)], Vec3::ONE, 12);
                commands.spawn((Water::Runs, Mesh3d(meshes.add(mesh(run))), MeshMaterial3d(kit.drop.clone()), Transform::from_translation(BATH_SPOUT), NotShadowCaster, ChildOf(root)));
            }
            Fitting::Fridge | Fitting::FlatFridge => {
                let [lo, hi] = FRIDGE.map(|p| p + origin);
                let at = Vec3::new((lo.x + hi.x) * 0.5, hi.y - 0.12, lo.z + 0.16);
                let mut bulb = Shape::default();
                bulb.ball(at + Vec3::new(0.0, 0.05, 0.3), 0.02, Vec3::new(3.0, 3.2, 3.4), 14, 0.8);
                commands.spawn((Mesh3d(meshes.add(mesh(bulb))), MeshMaterial3d(coal.clone()), Transform::default(), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
                commands.spawn((PointLight { color: Color::srgb(0.86, 0.94, 1.0), intensity: FRIDGE_LUMENS, range: 3.0, radius: 0.05, shadow_maps_enabled: false, ..default() }, Transform::from_translation(at), ChildOf(root)));
                // The door turns on its east side.
                let hinge = Vec3::new(hi.x, 0.0, lo.z + FRIDGE_WALL);
                let wide = hi.x - lo.x;
                let mut pile = Pile::new();
                let door = pile.entry(Look::Paint).or_default();
                door.block(Vec3::new(-wide, 0.02, -FRIDGE_WALL), Vec3::new(0.0, hi.y, -0.002), hex(0xe4e3de), 0.016, true);
                for y in [0.35, 0.85, 1.35] {
                    door.block(Vec3::new(-wide + 0.1, y, 0.0), Vec3::new(-0.1, y + 0.07, 0.07), hex(0xf0f0ec), 0.008, false);
                }
                pile.entry(Look::Metal).or_default().tube(&[Vec3::new(-wide + 0.08, 0.7, -0.05), Vec3::new(-wide + 0.08, 0.7, -0.085), Vec3::new(-wide + 0.08, 1.25, -0.085), Vec3::new(-wide + 0.08, 1.25, -0.05)], 10, None, |_| 0.009, |_| hex(0xc9cbcc));
                let door = commands.spawn((Door(what, 0.0), places.here(), Transform::from_translation(hinge), Visibility::Inherited)).id();
                dress(commands, meshes, kit, &home.light, hinge - Vec3::Z * 0.1, 0.0, door, pile);
            }
        }
    }
}

/// Shows what is on.
pub fn shows(game: Res<Game>, mut all: Query<(&Runs, &mut Visibility)>) {
    for (runs, mut shown) in &mut all {
        shown.set_if_neq(visible(game.play.on.contains(&runs.0)));
    }
}

/// Several waves of unlike lengths: never twice the same, between -1 and 1.
fn restless(t: f32) -> f32 {
    ((t * 7.3).sin() + (t * 12.7 + 1.3).sin() * 0.7 + (t * 21.1 + 4.0).sin() * 0.45) / 2.15
}

/// Fires go on burning, also while the clock stands: only a menu stops them.
pub fn flames(time: Res<Time>, game: Res<Game>, mut parts: Query<(&Part, &mut Transform)>, mut lights: Query<(&Flickers, &mut PointLight)>) {
    if game.play.on.is_empty() || game.waits() {
        return;
    }
    let t = time.elapsed_secs_wrapped();
    for (part, mut at) in &mut parts {
        let (foot, size, p) = (part.at, part.size, part.phase);
        *at = match part.way {
            Way::Licks => {
                let (high, lean) = (0.82 + 0.3 * restless(t * 0.8 + p), restless(t * 0.45 + p * 3.0) * 0.16);
                let wide = 1.0 - 0.18 * restless(t * 0.9 + p * 2.0);
                Transform::from_translation(foot).with_rotation(Quat::from_rotation_z(lean * 0.8)).with_scale(Vec3::new(size.x * wide, size.y * high, size.z * if size.z < size.x { 1.0 } else { wide }))
            }
            Way::Trembles => Transform::from_translation(foot).with_scale(Vec3::new(1.0, 1.0 + 0.16 * restless(t * 3.0 + p), 1.0)),
            Way::Flies => {
                /// Seconds from one to the next out of the same place.
                const LASTS: f32 = 2.3;
                let life = (t / LASTS + p).fract();
                let drift = Vec3::new(restless(t * 0.3 + p * 20.0) * 0.16, 1.5, restless(t * 0.27 + p * 31.0) * 0.16);
                // (Most of the time there is none.)
                Transform::from_translation(foot + drift * life).with_scale(size * smooth((0.75 - life) / 0.3))
            }
            Way::Rises(up) => {
                const LASTS: f32 = 3.6;
                let life = (t / LASTS + p).fract();
                let sway = Vec3::new(restless(t * 0.11 + p * 9.0), 0.0, restless(t * 0.13 + p * 5.0)) * life * up * 0.12;
                let grows = smooth(life / 0.25) * smooth((1.0 - life) / 0.35);
                Transform::from_translation(foot + Vec3::Y * up * life + sway).with_scale((size * grows * (0.45 + life)).max(Vec3::splat(1e-4)))
            }
        };
    }
    // (They stay where they are: a lamp that moves has all its shadows drawn anew in every frame.)
    for (Flickers(most), mut light) in &mut lights {
        light.intensity = most * (0.84 + 0.16 * restless(t * 0.7));
    }
}

/// The bath fills and empties, and the fountain falls.
pub fn waters(time: Res<Time>, game: Res<Game>, mut all: Query<(&Water, &mut Transform, &mut Visibility)>) {
    let (p, t) = (&game.play, time.elapsed_secs_wrapped());
    let [lo, hi] = BATH;
    let level = lo.y + 0.01 + (hi.y - lo.y) * p.bath;
    for (water, mut at, mut shown) in &mut all {
        match water {
            Water::Bath => {
                shown.set_if_neq(visible(p.bath > 0.0));
                // (It trembles while something runs into it.)
                let runs = p.on.contains(&Fitting::Bath) && p.bath < 1.0;
                at.translation.y = level + if runs { (t * 9.0).sin() * 0.0015 } else { 0.0 };
            }
            Water::Runs => {
                // The last of it runs a moment after the bath is full.
                let on = p.bath < 1.0 - 0.1 / FILLS;
                shown.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
                let long = (BATH_SPOUT.y - level).max(0.01);
                let quiver = 1.0 + (t * 31.0).sin() * 0.06;
                *at = Transform::from_translation(BATH_SPOUT.with_y(level)).with_scale(Vec3::new(quiver, long, quiver));
            }
            Water::Showers => at.rotation = Quat::from_rotation_y((t * 23.0).sin() * 0.05 + t * 0.9),
            Water::Falls => {
                let swell = 1.0 + 0.025 * restless(t * 0.6);
                (at.rotation, at.scale) = (Quat::from_rotation_y(t * 1.7), Vec3::new(swell, 1.0, swell));
            }
        }
    }
}

/// The fridges open and shut.
pub fn doors(time: Res<Time>, game: Res<Game>, mut all: Query<(&mut Door, &mut Transform)>) {
    /// Seconds it takes, and how far it goes.
    const TAKES: f32 = 0.55;
    const WIDE: f32 = 1.9;
    for (mut door, mut at) in &mut all {
        let on = game.play.on.contains(&door.0);
        let to = (door.1 + if on { time.delta_secs() } else { -time.delta_secs() } / TAKES).clamp(0.0, 1.0);
        if to != door.1 {
            door.1 = to;
            at.rotation = Quat::from_rotation_y(-smooth(to) * WIDE);
        }
    }
}
