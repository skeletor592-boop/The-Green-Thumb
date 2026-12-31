//! The WARDEN: the small flying drone a builder is in Forge. A one-eyed ball with a ring of
//! lights round it, two fins and four thrusters that burn harder the faster it goes.

use crate::{
    art::{Art, Baked},
    avatar::{Rig, team_light},
};
use bevy::prelude::*;
use oz_core::model::{Anim, BlockModel, Paint};
use oz_sim::{forge::form, player::stance, prelude::*};

/// How fast it turns and leans into where it is going.
const EASE: f32 = 9.0;

fn body(light: Paint) -> BlockModel {
    let mut m = BlockModel::new()
        // The shell: a faceted ball in two halves with a dark seam.
        .cylinder(Paint::Bone, [0.0, 0.1, 0.0], [0.5, 0.2, 0.5])
        .cone(Paint::Bone, [0.0, 0.27, 0.0], [0.46, 0.16, 0.46])
        .cylinder(Paint::Dark, [0.0, 0.0, 0.0], [0.54, 0.05, 0.54])
        .cylinder(Paint::Steel, [0.0, -0.1, 0.0], [0.48, 0.18, 0.48])
        .cone(Paint::Steel, [0.0, -0.26, 0.0], [0.4, 0.16, 0.4])
        .rotated([180.0, 0.0, 0.0])
        // The eye, deep in its socket.
        .cylinder(Paint::Dark, [0.0, 0.02, -0.22], [0.34, 0.14, 0.34])
        .rotated([90.0, 0.0, 0.0])
        .cylinder(Paint::Screen, [0.0, 0.02, -0.3], [0.27, 0.03, 0.27])
        .rotated([90.0, 0.0, 0.0])
        .cylinder(light, [0.0, 0.02, -0.325], [0.15, 0.02, 0.15])
        .rotated([90.0, 0.0, 0.0])
        .cylinder(Paint::White, [0.045, 0.065, -0.34], [0.035, 0.01, 0.035])
        .rotated([90.0, 0.0, 0.0])
        // An aerial with a light on top, and the brow over the eye.
        .segment(Paint::Metal, [0.0, 0.33, 0.06], [0.0, 0.52, 0.1], 0.02)
        .shard(light, [0.0, 0.54, 0.1], [0.035, 0.035, 0.035])
        .anim(Anim::Pulse)
        .cube(Paint::Gold, [0.0, 0.2, -0.24], [0.26, 0.035, 0.1]);
    for side in [-1.0, 1.0] {
        m = m
            .segment(Paint::Metal, [0.24 * side, 0.0, 0.04], [0.42 * side, 0.02, 0.08], 0.05)
            .plate(Paint::Bone, 0.45 * side, [-0.02, -0.16], [0.1, 0.22], 0.2, 0.04)
            .cube(light, [0.475 * side, 0.02, 0.04], [0.01, 0.04, 0.24]);
        for back in [-1.0, 1.0] {
            m = m.cylinder(Paint::Dark, [0.17 * side, -0.24, 0.15 * back], [0.1, 0.1, 0.1]).cylinder(light, [0.17 * side, -0.295, 0.15 * back], [0.07, 0.015, 0.07]);
        }
    }
    m
}

/// A ring that turns round it.
fn ring(light: Paint) -> BlockModel {
    let mut m = BlockModel::new();
    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        m = m.cube(if i % 3 == 0 { light } else { Paint::Steel }, [c * 0.4, 0.0, s * 0.4], [0.05, 0.03, 0.2]).rotated([0.0, -a.to_degrees(), 0.0]);
    }
    m
}

/// The parts for each colour.
#[derive(Resource)]
pub struct Parts(Vec<(Baked, Baked, Baked)>);

pub fn bake(mut commands: Commands, art: Res<Art>, mut meshes: ResMut<Assets<Mesh>>) {
    let one = |team: u8, meshes: &mut Assets<Mesh>| {
        let light = team_light(team);
        let flame = BlockModel::new().cone(light, [0.0, -0.5, 0.0], [1.0, 1.0, 1.0]).rotated([180.0, 0.0, 0.0]);
        (art.bake(&body(light), meshes), art.bake(&ring(light), meshes), art.bake(&flame, meshes))
    };
    let parts = (0..3).map(|team| one(team, &mut meshes)).collect();
    commands.insert_resource(Parts(parts));
}

/// A drone in place of a robot's body.
#[derive(Component)]
pub struct Drone {
    owner: Entity,
    ring: Entity,
    flames: [Entity; 4],
    /// Which way it leans, and how fast it was going.
    lean: Vec2,
    last: Vec3,
    burn: f32,
}

/// Gives everyone who flies a drone's body, and takes it away when they walk.
#[allow(clippy::type_complexity)]
pub fn dress(
    time: Res<Time>,
    mut commands: Commands,
    art: Res<Art>,
    parts: Res<Parts>,
    players: Query<(Entity, &Player, &Transform, &PlayerInput), (With<Rig>, Without<Drone>)>,
    mut drones: Query<(Entity, &mut Drone, &mut Transform)>,
    mut parts_at: Query<&mut Transform, (Without<Drone>, Without<Player>)>,
) {
    let (t, dt) = (time.elapsed_secs(), time.delta_secs().max(1e-4));
    for (entity, drone, _) in &drones {
        if !players.get(drone.owner).is_ok_and(|(_, p, ..)| p.form == form::WARDEN) {
            commands.entity(entity).try_despawn();
        }
    }
    for (owner, player, body, _) in &players {
        if player.form != form::WARDEN || drones.iter().any(|(_, d, _)| d.owner == owner) {
            continue;
        }
        let (shell, ring, flame) = &parts.0[player.team.min(2) as usize];
        let root = commands.spawn((Transform::from_translation(Vec3::Y * stance::eye(stance::STAND)), Visibility::Inherited, ChildOf(owner))).id();
        art.spawn(&mut commands, root, shell);
        let ring_at = commands.spawn((Transform::from_xyz(0.0, -0.02, 0.0), ChildOf(root))).id();
        art.spawn(&mut commands, ring_at, ring);
        let flames = std::array::from_fn(|i| {
            let (x, z) = ([-0.17, 0.17][i % 2], [-0.15, 0.15][i / 2]);
            let at = commands.spawn((Transform::from_xyz(x, -0.3, z).with_scale(Vec3::splat(0.01)), ChildOf(root))).id();
            art.spawn(&mut commands, at, flame);
            at
        });
        let [r, g, b] = oz_core::lighting::light_colour(team_light(player.team));
        commands.entity(root).with_child((PointLight { color: Color::srgb(r, g, b), intensity: 9_000.0, range: 9.0, ..default() }, Transform::from_xyz(0.0, 0.0, -0.7)));
        commands.entity(root).insert(Drone { owner, ring: ring_at, flames, lean: Vec2::ZERO, last: body.translation, burn: 0.0 });
    }
    let k = 1.0 - (-dt * EASE).exp();
    for (_, mut drone, mut transform) in &mut drones {
        let Ok((_, player, body, input)) = players.get(drone.owner) else { continue };
        let moved = (body.translation - drone.last) / dt;
        drone.last = body.translation;
        let local = Quat::from_rotation_y(-input.yaw) * moved;
        let want = Vec2::new(local.x, local.z).clamp_length_max(30.0) / 30.0;
        drone.lean = drone.lean.lerp(want, k);
        drone.burn += ((moved.length() / 20.0).min(1.0) - drone.burn) * k;
        // Hanging in the air is never quite still.
        let phase = t * 1.7 + player.id as f32 * 2.1;
        transform.translation = Vec3::new(0.0, stance::eye(stance::STAND) + phase.sin() * 0.05, 0.0);
        transform.rotation = Quat::from_rotation_x(input.pitch + drone.lean.y * 0.5) * Quat::from_rotation_z(-drone.lean.x * 0.7 + (phase * 0.7).sin() * 0.03);
        if let Ok(mut ring) = parts_at.get_mut(drone.ring) {
            ring.rotation = Quat::from_rotation_z((phase * 0.5).sin() * 0.18) * Quat::from_rotation_y(t * (0.8 + drone.burn * 5.0));
        }
        for (i, flame) in drone.flames.iter().enumerate() {
            if let Ok(mut flame) = parts_at.get_mut(*flame) {
                let flick = 0.85 + 0.15 * (t * 37.0 + i as f32 * 1.9).sin();
                flame.scale = Vec3::new(0.05, (0.08 + drone.burn * 0.3) * flick, 0.05);
            }
        }
    }
}
