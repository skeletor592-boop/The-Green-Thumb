//! The smallest whole game: somebody walks about a floor by lamplight, on a keyboard or a pad.
//! Copy it to `games/<name>/src/main.rs` and go on from there.
//!
//! `cargo run -p oz_engine --example first_game`

use bevy::{mesh::skinning::SkinnedMeshInverseBindposes, prelude::*};
use oz_core::{body::Body, model::{BlockModel, Paint}};
use oz_engine::{
    art::Art,
    canvas::{AMBER, Canvas, DIM},
    eye::WorldEye,
    present::{Picture, PresentPlugin, fit},
    rig::{Limb, Rig},
    sculpt::{Clay, Shape, Stain, v},
    skeleton::{ARM, Hide, Pose, Puppet, hide, stride},
    start::EnginePlugin,
};
use oz_input::{hands::{Devices, InputPlugin}, stick::{Tuning, shape}};
use std::f32::consts::{PI, TAU};

/// How our walker goes. All that can be tuned is here, and says what it is.
struct Gait {
    metres_per_second: f32,
    steps_per_second: f32,
    /// Radians the legs and the arms swing at full speed.
    leg_swing: f32,
    arm_swing: f32,
}

const WALK: Gait = Gait { metres_per_second: 1.9, steps_per_second: 1.7, leg_swing: 0.5, arm_swing: 0.4 };

const CLOTH: Stain = Stain(0x3a_34_30, 0.6);
const SKIN: Stain = Stain(0x8a_6a_54, 0.5);

/// How far the floor goes, in tiles of two metres.
const FLOOR: i32 = 6;
const TILE: f32 = 2.0;
/// About how many rows of letters' pixels fit on the screen.
const WORD_ROWS: u32 = 270;

/// The rules' side of it: where the walker is. Nothing here knows how it is drawn.
#[derive(Resource, Default)]
struct Walker {
    at: Vec2,
    facing: f32,
    /// 0 standing, 1 walking as fast as it can.
    effort: f32,
    /// Where in its stride it is, in radians.
    phase: f32,
}

/// The picture's side of it.
#[derive(Resource)]
struct Doll(Puppet);

fn main() {
    App::new()
        .add_plugins((EnginePlugin::new("FIRST GAME"), PresentPlugin, InputPlugin))
        .init_resource::<Walker>()
        .add_systems(Startup, set_up)
        .add_systems(Update, (walk, animate, write).chain())
        .run();
}

fn set_up(
    mut commands: Commands,
    art: Res<Art>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bones: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    commands.spawn((WorldEye::default(), Transform::from_xyz(0.0, 3.2, 5.5).looking_at(Vec3::Y * 0.8, Vec3::Y)));
    commands.insert_resource(GlobalAmbientLight { brightness: 140.0, ..default() });
    commands.spawn((PointLight { color: Color::srgb(1.0, 0.7, 0.4), intensity: 700_000.0, range: 14.0, shadow_maps_enabled: true, ..default() }, Transform::from_xyz(1.5, 3.0, 1.0)));

    let slab = art.bake(&BlockModel::new().cube(Paint::Slate, [0.0, -0.1, 0.0], [TILE * 0.98, 0.2, TILE * 0.98]), &mut meshes);
    for (x, z) in (-FLOOR..=FLOOR).flat_map(|x| (-FLOOR..=FLOOR).map(move |z| (x, z))) {
        let tile = commands.spawn((Transform::from_xyz(x as f32 * TILE, 0.0, z as f32 * TILE), Visibility::Inherited)).id();
        art.spawn(&mut commands, tile, &slab);
    }

    let skin = materials.add(StandardMaterial { perceptual_roughness: 0.7, ..default() });
    let body: Hide = hide(&someone(), Body::Man, &mut meshes, &mut bones);
    let doll = Doll(Puppet::new(&mut commands, &body, &skin, &art));
    commands.entity(doll.0.root).insert(Visibility::Inherited);
    commands.insert_resource(doll);
}

/// Somebody in six pieces, each drawn about the joint it hangs from, looking toward -z.
fn someone() -> Rig {
    let piece = |at: Vec3, build: &dyn Fn(&mut Clay)| {
        let (mut clay, mut shape) = (Clay::new(0.05, 0.0), Shape::default());
        build(&mut clay);
        clay.fire(0.035, &mut shape);
        Limb { at, shape }
    };
    let arm = |side: f32| piece(v(0.21 * side, 1.40, 0.0), &|c| {
        c.bone(Vec3::ZERO, v(0.04 * side, -0.30, 0.0), 0.055, 0.045, CLOTH).bone(v(0.04 * side, -0.30, 0.0), v(0.04 * side, -0.58, -0.02), 0.042, 0.032, SKIN);
    });
    let leg = |side: f32| piece(v(0.10 * side, 0.88, 0.0), &|c| {
        c.bone(Vec3::ZERO, v(0.0, -0.42, 0.0), 0.085, 0.06, CLOTH).bone(v(0.0, -0.42, 0.0), v(0.0, -0.80, 0.0), 0.058, 0.045, CLOTH).ball(v(0.0, -0.84, -0.06), v(0.05, 0.04, 0.12), CLOTH);
    });
    let trunk = piece(Vec3::ZERO, &|c| {
        c.bone(v(0.0, 0.92, 0.0), v(0.0, 1.36, 0.0), 0.15, 0.17, CLOTH).bone(v(0.0, 1.40, 0.0), v(0.0, 1.54, 0.0), 0.06, 0.05, SKIN);
    });
    let head = piece(v(0.0, 1.56, 0.0), &|c| {
        c.ball(v(0.0, 0.10, -0.02), v(0.095, 0.125, 0.11), SKIN).ball(v(0.0, 0.16, 0.02), v(0.105, 0.09, 0.115), CLOTH);
    });
    Rig { parts: [trunk, head, arm(-1.0), arm(1.0), leg(-1.0), leg(1.0)], scale: 1.0 }
}

/// Which way the stick and the keys push, at most one long.
fn push(d: &Devices) -> Vec2 {
    let held = |key: KeyCode, way: Vec2| if d.key(key) { way } else { Vec2::ZERO };
    let keys = held(KeyCode::KeyW, Vec2::NEG_Y) + held(KeyCode::KeyS, Vec2::Y) + held(KeyCode::KeyA, Vec2::NEG_X) + held(KeyCode::KeyD, Vec2::X);
    (keys + shape(d.left, Tuning::default()) * Vec2::new(1.0, -1.0)).clamp_length_max(1.0)
}

fn walk(time: Res<Time>, devices: Res<Devices>, mut walker: ResMut<Walker>) {
    let (dt, push) = (time.delta_secs(), push(&devices));
    let edge = Vec2::splat(FLOOR as f32 * TILE);
    walker.effort += (push.length() - walker.effort) * (1.0 - (-10.0 * dt).exp());
    walker.at = (walker.at + push * WALK.metres_per_second * dt).clamp(-edge, edge);
    walker.phase = (walker.phase + walker.effort * WALK.steps_per_second * PI * dt) % TAU;
    if push != Vec2::ZERO {
        let off = (f32::atan2(-push.x, -push.y) - walker.facing + PI).rem_euclid(TAU) - PI;
        walker.facing += off * (1.0 - (-12.0 * dt).exp());
    }
}

fn animate(time: Res<Time>, walker: Res<Walker>, mut doll: ResMut<Doll>, mut places: Query<&mut Transform>) {
    let mut pose = Pose::default();
    stride(&mut pose, walker.phase, WALK.leg_swing * walker.effort, walker.effort, 0.0);
    for (side, shoulder) in ARM.into_iter().enumerate() {
        let swing = (walker.phase + PI * (side as f32 + 1.0)).sin() * WALK.arm_swing * walker.effort;
        pose.set(shoulder, swing, 0.0, 0.0);
    }
    let doll = &mut doll.0;
    doll.drive(&pose, time.delta_secs(), |joint, at, turn| {
        if let Ok(mut place) = places.get_mut(joint) {
            *place = Transform::from_translation(at).with_rotation(turn);
        }
    });
    if let Ok(mut place) = places.get_mut(doll.root) {
        *place = Transform::from_xyz(walker.at.x, 0.0, walker.at.y).with_rotation(Quat::from_rotation_y(walker.facing));
    }
}

/// Words are drawn in real pixels on a sheet that is laid over the world.
fn write(walker: Res<Walker>, devices: Res<Devices>, windows: Query<&Window>, mut sheet: Local<Canvas>, mut picture: ResMut<Picture>) {
    let Ok(window) = windows.single() else { return };
    let (each, size) = fit(window.physical_size(), WORD_ROWS, 0);
    sheet.fit(size.x as i32, size.y as i32);
    sheet.text(10, 10, 2, AMBER, "FIRST GAME");
    sheet.text(10, 32, 1, DIM, if devices.is_pad() { "LEFT STICK TO WALK" } else { "W A S D TO WALK" });
    sheet.text(10, 44, 1, DIM, &format!("{:.0} {:.0}", walker.at.x, walker.at.y));
    picture.sheet_each = each;
    picture.lay(sheet.w as u32, &sheet.data);
}
