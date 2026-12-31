//! Parachutes: what everybody who jumps out of something high comes down under.

use super::*;
use crate::avatar::Rig;
use super::machines::Shop;
use oz_core::model::BlockModel;

/// The canopy above somebody, and how long it has been out (or, once they are down, folding up).
#[derive(Component)]
pub(super) struct Canopy {
    over: Entity,
    age: f32,
    down: f32,
}

/// Where the lines meet, up from the feet.
const HARNESS: f32 = 1.42;

/// A wing of cloth in nine cells, bowed over the jumper, and all its lines. (From the harness.)
fn canopy(team: u8) -> BlockModel {
    let (cloth, band) = (machines::coat(team), machines::mark(team));
    let mut m = BlockModel::new();
    let rib = |k: f32| {
        let a = (k / 9.0 - 0.5) * 1.5;
        Vec3::new(a.sin() * 4.6, a.cos() * 4.6 - 0.35, 0.0)
    };
    for k in 0..9 {
        let (a, b) = (rib(k as f32), rib(k as f32 + 1.0));
        let up = ((a + b) * 0.5).normalize() * 0.3;
        // Blunt and open in front, thin behind, each cell puffed up between its seams.
        let ends = [a, b].map(|p| [p + Vec3::new(0.0, 0.05, -1.25), p + up + Vec3::new(0.0, 0.0, -1.15), p + up * 1.05 + Vec3::Z * -0.4, p + Vec3::Z * 1.2]);
        let mut points: Vec<[f32; 3]> = ends.iter().flatten().map(|p| p.to_array()).collect();
        let mid = (a + b) * 0.5 + up * 1.3;
        points.extend([(mid + Vec3::Z * -0.95).to_array(), (mid + Vec3::Z * -0.3).to_array()]);
        m = m.hull_points(if matches!(k, 0 | 4 | 8) { band } else { cloth }, &points);
        let mouth = (a + b) * 0.5 + up * 0.55;
        m = m.slant(Paint::Dark, [mouth.x, mouth.y, -1.245], [0.5, 0.17, 0.02], [0.0, 0.0, -((a + b).x / (a + b).y).atan().to_degrees()]);
    }
    for k in 0..=9 {
        let p = rib(k as f32);
        let side = if k < 5 { -1.0 } else { 1.0 };
        for z in [-1.0, 0.7] {
            m = m.tube(Paint::Bone, [side * 0.24, 0.62, z * 0.05], [p.x, p.y + 0.02, z], 0.014);
        }
    }
    for s in [-1.0f32, 1.0] {
        m = m.tube(Paint::Canvas, [s * 0.2, 0.0, 0.0], [s * 0.24, 0.64, 0.0], 0.04);
    }
    m
}

/// One over everybody hanging, and none over anybody else.
#[allow(clippy::too_many_arguments)]
pub(super) fn fly(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut baked: Local<HashMap<u8, Baked>>,
    jumpers: Query<(Entity, &Rig, &Transform, &Player), Without<Canopy>>,
    mut canopies: Query<(Entity, &mut Canopy, &mut Transform), Without<Player>>,
    mut sounds: MessageWriter<PlaySfx>,
) {
    let (dt, t) = (time.delta_secs().min(0.05), time.elapsed_secs());
    for (entity, rig, at, player) in &jumpers {
        if rig.chute <= 0.0 || canopies.iter().any(|(_, c, _)| c.over == entity && c.down == 0.0) {
            continue;
        }
        let cloth = baked.entry(player.team).or_insert_with(|| art.bake(&canopy(player.team), &mut meshes)).clone();
        let root = commands.spawn((MatchEntity, Canopy { over: entity, age: 0.0, down: 0.0 }, Transform::from_translation(at.translation).with_scale(Vec3::splat(0.01)), Visibility::Inherited)).id();
        art.spawn(&mut commands, root, &cloth);
        sounds.write(PlaySfx::new(Sfx::ChuteOpen, Some(at.translation + Vec3::Y * 4.0)));
    }
    for (entity, mut c, mut place) in &mut canopies {
        c.age += dt;
        let over = jumpers.get(c.over).ok().filter(|(_, rig, ..)| rig.chute > 0.0 && c.down == 0.0);
        if let Some((_, _, at, _)) = over {
            // Streams out behind them first, then snaps open and breathes.
            let out = (c.age / 0.25).min(1.0);
            let open = ((c.age - 0.18) / 0.42).clamp(0.0, 1.0);
            let snap = 1.0 + 0.18 * (open * PI).sin() + 0.012 * (t * 2.6).sin();
            let wide = 0.08 + 0.92 * open * open * (3.0 - 2.0 * open);
            let swing = 0.07 * (1.0 + 1.6 * (-c.age * 0.8).exp());
            let sway = Quat::from_rotation_z((c.age * 1.5).sin() * swing) * Quat::from_rotation_x((c.age * 1.1).cos() * swing * 0.7);
            *place = Transform::from_translation(at.translation + Vec3::Y * HARNESS).with_rotation(at.rotation * sway).with_scale(Vec3::new(wide * snap, 0.3 + 0.7 * out, wide * snap));
            continue;
        }
        // Down: the air goes out of it and it settles over the ground.
        c.down += dt;
        let k = (c.down / 1.1).min(1.0);
        place.scale.y = (1.0 - k * k).max(0.02);
        place.translation.y -= dt * 0.9;
        let back = place.rotation * Vec3::Z;
        place.translation += back * dt * 1.6 * (1.0 - k);
        if c.down > 1.3 {
            commands.entity(entity).despawn();
        }
    }
}
