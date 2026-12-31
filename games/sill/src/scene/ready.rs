//! Everything is drawn once behind the loading screen. A shader is made the first time something needs
//! it, which stops the picture for a moment: better there than when a lamp or the ring first opens.

use super::{Kit, mesh};
use crate::shape::Shape;
use bevy::{light::NotShadowCaster, prelude::*};
use oz_shell::curtain::Curtain;

/// What stands before the eye only while the game loads.
#[derive(Component)]
pub struct Rehearsal;

/// Puts a crumb of every material before the eye, and a lamp with shadows beside them.
pub fn rehearse(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, eye: Entity) {
    /// Metres from the eye, and between the crumbs.
    const AHEAD: f32 = 0.6;
    const APART: f32 = 0.03;
    /// How many stand in a row.
    const ROW: usize = 8;
    let mut crumb = Shape::default();
    crumb.ball(Vec3::ZERO, 0.01, Vec3::ONE, 6, 1.0);
    let crumb = meshes.add(mesh(crumb));
    let stand = commands.spawn((Rehearsal, Transform::from_xyz(0.0, 0.0, -AHEAD), Visibility::Inherited, ChildOf(eye))).id();
    for (i, material) in kit.all().enumerate() {
        let at = Vec3::new((i % ROW) as f32 - ROW as f32 * 0.5, (i / ROW) as f32 - 2.0, 0.0) * APART;
        commands.spawn((Mesh3d(crumb.clone()), MeshMaterial3d(material.clone()), Transform::from_translation(at), ChildOf(stand)));
        // And one that throws no shadow, a little behind.
        commands.spawn((Mesh3d(crumb.clone()), MeshMaterial3d(material.clone()), Transform::from_translation(at - Vec3::Z * APART), NotShadowCaster, ChildOf(stand)));
    }
    let lamp = PointLight { intensity: 100.0, range: 2.0, shadow_maps_enabled: true, ..default() };
    commands.spawn((lamp, Transform::from_xyz(0.1, 0.1, 0.3), ChildOf(stand)));
    let spot = SpotLight { intensity: 100.0, range: 2.0, shadow_maps_enabled: false, ..default() };
    commands.spawn((spot, Transform::from_xyz(0.0, 0.0, 0.4), ChildOf(stand)));
}

/// Takes it away before anybody can see it.
pub fn dismiss(mut commands: Commands, curtain: Res<Curtain>, all: Query<Entity, With<Rehearsal>>) {
    if !curtain.closed() {
        for stand in &all {
            commands.entity(stand).despawn();
        }
    }
}
