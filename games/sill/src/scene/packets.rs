//! What is printed on the packets of seeds: the plant that comes out of them. Every plant has a little
//! picture already, for the boxes at the bottom (`face/bar.rs`), and it is the same one here.

use super::{InHand, Kit};
use crate::{face::Pictures, plants::Species, play::Tool, stock::Item};
use bevy::{light::NotShadowCaster, prelude::*};

/// How wide and high the picture is, in metres, and how far before the middle of a packet in the hand.
pub const SIZE: f32 = 0.074;
const BEFORE: Vec3 = Vec3::new(0.0, 0.011, 0.0058);

/// One material for each plant, on which nothing is seen until its picture is drawn.
pub fn labels(materials: &mut Assets<StandardMaterial>) -> Vec<Handle<StandardMaterial>> {
    Species::ALL.map(|_| materials.add(StandardMaterial { base_color: Color::NONE, perceptual_roughness: 0.6, alpha_mode: AlphaMode::Blend, ..default() })).into()
}

/// The picture on a packet: what is spawned for it, at a place on something.
pub fn picture(kit: &Kit, species: usize, at: Vec3) -> impl Bundle {
    (Mesh3d(kit.label.clone()), MeshMaterial3d(kit.labels[species].clone()), Transform::from_translation(at), NotShadowCaster)
}

/// Sticks it on what somebody holds, if that is a packet.
pub fn stick(commands: &mut Commands, kit: &Kit, held: &InHand, root: Entity) {
    if held.0 == Tool::Seeds && held.1 < Species::ALL.len() {
        commands.spawn((picture(kit, held.1, BEFORE), ChildOf(root)));
    }
}

/// Prints the pictures as they are drawn.
pub fn print(kit: Res<Kit>, pictures: Res<Pictures>, mut materials: ResMut<Assets<StandardMaterial>>, mut done: Local<Vec<bool>>) {
    done.resize(Species::ALL.len(), false);
    for (i, species) in Species::ALL.into_iter().enumerate().filter(|(i, _)| !done[*i]).collect::<Vec<_>>() {
        if let Some(image) = pictures.drawn(Some(Item::Seeds(species)))
            && let Some(mut label) = materials.get_mut(&kit.labels[i])
        {
            (label.base_color, label.base_color_texture) = (Color::WHITE, Some(image));
            done[i] = true;
        }
    }
}
