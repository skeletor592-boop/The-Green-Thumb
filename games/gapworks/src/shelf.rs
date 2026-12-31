//! What stands on the shelf of all the games: a machine half way over the gap between two desks.

use crate::{play::Snap, scene::{Bench, Kit, hex, place}, shapes::Shape, tunes::{self, Clip}};
use bevy::prelude::*;
use oz_brick::{designs::{Design, Rover}, level::{Block, Ground, Level, Place}, sim::Sim};

/// From studs to the metres of the shelf.
const SIZE: f32 = 0.135;

/// Builds the scene, about six metres across, standing on `y = 0`. The gold stud over the gap
/// is given back, for whoever knows how to make it turn.
pub fn scene(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, root: Entity) -> Entity {
    let (mut kit, mut b) = (Kit::default(), Bench { meshes, materials, images });
    let (level, build, snap) = moment();
    // The gap is in the middle, and the desks' feet on the ground.
    let all = commands.spawn((Transform::from_xyz(0.0, HIGH * SIZE, 0.0).with_scale(Vec3::splat(SIZE)), Visibility::default(), ChildOf(root))).id();
    for block in &level.blocks {
        let (mut shape, look) = (Shape::new(), kit.surface(&mut b, block.ground, block.colour, 0.0));
        shape.block(block.size, 0.12);
        commands.spawn((Mesh3d(b.meshes.add(shape.mesh())), MeshMaterial3d(look), Transform::from_translation(block.at), ChildOf(all)));
    }
    let skeleton = build.skeleton();
    let bodies: Vec<Entity> = snap.bodies[0].iter().map(|p| commands.spawn((place(p), Visibility::default(), ChildOf(all))).id()).collect();
    for (p, part) in build.parts.iter().enumerate() {
        let at = Transform::from_translation(part.at.as_vec3()).with_rotation(part.orient().quat());
        for node in 0..part.def().nodes {
            for (s, mesh) in kit.part(&mut b, part.kind, node) {
                let look = kit.skin(&mut b, s, part.colour, part.material, part.finish);
                commands.spawn((Mesh3d(mesh), MeshMaterial3d(look), at, ChildOf(bodies[skeleton.body[p][node as usize]])));
            }
        }
    }
    let mut stud = Shape::new();
    stud.disc(2.2, 0.9).disc(1.4, 1.3);
    let gold = b.materials.add(StandardMaterial { base_color: hex(0xffc21e).into(), metallic: 0.9, perceptual_roughness: 0.25, emissive: LinearRgba::rgb(0.35, 0.18, 0.01), ..default() });
    commands.spawn((Mesh3d(b.meshes.add(stud.mesh())), MeshMaterial3d(gold), Transform::from_xyz(0.0, 9.5, 0.0), ChildOf(all))).id()
}

/// How high the desks are, in studs.
const HIGH: f32 = 9.0;

fn moment() -> (Level, oz_brick::build::Build, Snap) {
    let mut level = Level::new("", Place::Bedroom, "", "");
    for (side, colour, cloth) in [(-1.0, 0xb98a54, 0xc8452e), (1.0, 0x8a5f3a, 0x2f6fb0)] {
        let mut slab = |at: Vec3, size: Vec3, ground, colour| level.blocks.push(Block::span(at - size * 0.5, at + size * 0.5, ground, colour));
        slab(vec3(side * 11.5, -0.6, 0.0), vec3(17.0, 1.2, 18.0), Ground::Wood, colour);
        for (x, z) in [(4.4, -7.6), (4.4, 7.6), (18.6, -7.6), (18.6, 7.6)] { slab(vec3(side * x, -0.6 - HIGH * 0.5, z), vec3(1.4, HIGH - 1.2, 1.4), Ground::Wood, 0x5a3a22) }
        // Books to look at behind it.
        for (i, (wide, tall)) in [(2.0, 6.0), (1.4, 5.2), (1.8, 6.8)].into_iter().enumerate() {
            slab(vec3(side * (12.5 + i as f32 * 2.2), tall * 0.5, -6.6), vec3(wide, tall, 4.4), Ground::Paper, [cloth, 0xf2b632, 0x3f8a58][i]);
        }
    }
    // It stands there with its nose already over the other side.
    level.start = vec3(0.0, 0.0, 1.5);
    let rover = Design::Rover(Rover { len: 16, axles: vec![(1, "wheel_m", Some("motor")), (7, "wheel_m", None), (14, "wheel_m", Some("motor"))], receiver: 8, weights: vec![], batteries: 1 });
    let mut build = rover.build(20);
    crate::game::dress(&mut build, 11);
    let mut sim = Sim::new(level.clone());
    let m = sim.add_machine(build.clone(), 0.0);
    if let Some(at) = sim.receiver_at(m) { sim.teleport(m, vec3(-at.x, 0.0, 0.0)) }
    for _ in 0..50 { sim.step() }
    let snap = Snap::of(&sim);
    (level, build, snap)
}

/// The sound of picking the game, a WAV file.
pub fn call() -> Vec<u8> {
    tunes::wav(&[&tunes::clip(Clip::Unlock)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_machine_stands_across_the_gap() {
        let (_, build, snap) = moment();
        let (lo, hi) = snap.bodies[0].iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.at.y), h.max(p.at.y)));
        assert!(lo > 0.0 && hi < 8.0 && build.parts.len() > 8, "{lo} {hi}");
        assert!(call().starts_with(b"RIFF"));
    }
}
