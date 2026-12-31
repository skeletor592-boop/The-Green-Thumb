//! The marks wheels and tracks press into soft ground. One mesh for all of them, rebuilt as they
//! grow and fade; plain black at little strength, so they darken whatever they lie on.

use crate::view::WorldCamera;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    platform::collections::HashMap,
    prelude::*,
    render::mesh::{Indices, PrimitiveTopology},
};
use oz_sim::{
    prelude::*,
    war::vehicle::{Kind, VehicleBody},
};
use std::collections::VecDeque;

/// Most pieces of track kept, seconds one lasts, and how long it takes to go.
const MOST: usize = 2600;
const LASTS: f32 = 80.0;
const FADE: f32 = 20.0;
/// How far from the camera they are left and drawn.
const REACH: f32 = 75.0;

struct Rut {
    corners: [Vec3; 4],
    strength: f32,
    born: f32,
}

#[derive(Resource, Default)]
pub struct Ruts {
    all: VecDeque<Rut>,
    /// The last edge laid by each side of each vehicle, and whether that was a cleat.
    last: HashMap<(u16, bool), ([Vec3; 2], bool)>,
    drawn: f32,
    grown: bool,
}

#[derive(Component)]
pub(super) struct RutMesh;

pub(super) fn setup(mut commands: Commands, mut ruts: ResMut<Ruts>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, old: Query<(), With<RutMesh>>) {
    // (An empty sheet to draw over the last match.)
    *ruts = Ruts { grown: true, ..default() };
    if !old.is_empty() {
        return;
    }
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, Vec::<[f32; 3]>::new()).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, Vec::<[f32; 4]>::new()).with_inserted_indices(Indices::U32(Vec::new()));
    let material = StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, fog_enabled: false, depth_bias: 40.0, ..default() };
    commands.spawn((RutMesh, Mesh3d(meshes.add(mesh)), MeshMaterial3d(materials.add(material)), Transform::IDENTITY, NoFrustumCulling, NotShadowCaster));
}

/// Half as wide as a wheel or a track is, how far out it runs, and how hard it presses.
fn tread(kind: Kind) -> Option<(f32, f32, f32)> {
    let out = kind.spec().half.x;
    match kind {
        Kind::Jeep => Some((0.13, out * 0.78, 0.3)),
        Kind::Carrier => Some((0.2, out * 0.82, 0.36)),
        Kind::Tank => Some((0.3, out * 0.8, 0.5)),
        _ => None,
    }
}

pub(super) fn press(
    time: Res<Time>,
    (map, statics): (Res<Map>, Res<Statics>),
    mut ruts: ResMut<Ruts>,
    mut meshes: ResMut<Assets<Mesh>>,
    bodies: Query<(&VehicleBody, &Transform)>,
    camera: Query<&Transform, With<WorldCamera>>,
    sheet: Query<&Mesh3d, With<RutMesh>>,
) {
    let (Ok(eye), Ok(sheet)) = (camera.single().map(|c| c.translation), sheet.single()) else { return };
    let now = time.elapsed_secs();
    let ruts = &mut *ruts;
    for (body, place) in &bodies {
        let Some((half, out, strength)) = tread(body.kind) else { continue };
        if place.translation.distance_squared(eye) > REACH * REACH || body.hp <= 0.0 {
            ruts.last.remove(&(body.id, false));
            ruts.last.remove(&(body.id, true));
            continue;
        }
        let tracks = body.kind == Kind::Tank;
        for right in [false, true] {
            let x = if right { out } else { -out };
            let back = body.kind.spec().half.z * 0.55;
            // The two edges of it, on the ground.
            let edge = [x - half, x + half].map(|x| {
                let p = place.transform_point(Vec3::new(x, 0.0, back));
                let soft = map.height(p.x, p.z);
                (Vec3::new(p.x, soft + 0.035, p.z), (p.y - soft).abs() < 0.45 && soft > map.water && statics.support(p.x, p.z, p.y + 0.4) < soft + 0.04)
            });
            let key = (body.id, right);
            if !edge[0].1 || !edge[1].1 {
                // On a road, a floor or a bridge, or off the ground.
                ruts.last.remove(&key);
                continue;
            }
            let edge = edge.map(|e| e.0);
            let Some((was, cleat)) = ruts.last.get(&key).copied() else {
                ruts.last.insert(key, (edge, false));
                continue;
            };
            let gone = (edge[0] + edge[1]).distance(was[0] + was[1]) * 0.5;
            if gone < if tracks { 0.2 } else { 0.5 } {
                continue;
            }
            if gone < 3.0 {
                // A track prints its links one by one.
                let strength = if tracks && cleat { strength * 0.45 } else { strength };
                ruts.all.push_back(Rut { corners: [was[0], was[1], edge[1], edge[0]], strength, born: now });
                ruts.grown = true;
            }
            ruts.last.insert(key, (edge, !cleat));
        }
    }
    while ruts.all.len() > MOST || ruts.all.front().is_some_and(|r| now - r.born > LASTS) {
        ruts.all.pop_front();
        ruts.grown = true;
    }
    // Growing ones as they grow; standing ones only fade.
    let due = if ruts.grown { 0.05 } else { 0.7 };
    if now - ruts.drawn < due || ruts.all.is_empty() && !ruts.grown {
        return;
    }
    (ruts.drawn, ruts.grown) = (now, false);
    let Some(mut mesh) = meshes.get_mut(&sheet.0) else { return };
    let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for rut in &ruts.all {
        let far = rut.corners[0].distance(eye);
        let k = rut.strength * ((LASTS - (now - rut.born)) / FADE).clamp(0.0, 1.0) * ((REACH - far) / 20.0).clamp(0.0, 1.0);
        if k < 0.01 {
            continue;
        }
        let base = positions.len() as u32;
        positions.extend(rut.corners.map(|c| c.to_array()));
        colors.extend([[0.0, 0.0, 0.0, k]; 4]);
        indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
}
