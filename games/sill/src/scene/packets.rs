//! What is printed on the packets of seeds: the plant that comes out of them, and its name. Every plant has a little
//! picture already, for the boxes at the bottom (`face/bar.rs`), and it is the same one here.

use super::{InHand, Kit, mesh};
use crate::{face::Pictures, plants::Species, play::Tool, shape::{Look, Shape, hex}, stock::Item};
use bevy::{light::NotShadowCaster, prelude::*};

/// How wide and high the picture is, in metres, and how far before the middle of a packet in the hand.
pub const SIZE: f32 = 0.074;
const BEFORE: Vec3 = Vec3::new(0.0, 0.011, 0.0058);

/// The name is under the picture: the middle of it, seen from that of the picture, and the room there is for it.
const UNDER: Vec3 = Vec3::new(0.0, -0.0545, 0.0);
const ROOM: Vec2 = Vec2::new(0.078, 0.021);

/// The name of a plant in letters of little squares, on one line or on two, as large as there is room for.
fn name(species: Species) -> Shape {
    const INK: u32 = 0x3a3428;
    /// Dots of a line with the gap under it, and how large a dot is at most.
    const LINE: usize = 9;
    const DOT: f32 = 0.00125;
    let wide = |line: &str| line.chars().map(|c| oz_engine::typeface::rows(c).map_or(3, |r| r[0].len()) + 1).sum::<usize>().saturating_sub(1);
    let whole = species.def().name;
    // Parted at whichever gap leaves the shortest lines.
    let mut lines = vec![whole];
    for (i, _) in whole.match_indices(' ') {
        let two = vec![&whole[..i], &whole[i + 1..]];
        if two.iter().map(|l| wide(l)).max() < lines.iter().map(|l| wide(l)).max() {
            lines = two;
        }
    }
    let widest = lines.iter().map(|l| wide(l)).max().unwrap_or(1).max(1);
    let dot = (ROOM.x / widest as f32).min(ROOM.y / (lines.len() * LINE) as f32).min(DOT);
    let mut shape = Shape::default();
    for (i, line) in lines.iter().enumerate() {
        let top = ((lines.len() * LINE) as f32 * 0.5 - (i * LINE) as f32) * dot;
        let mut x = -(wide(line) as f32) * 0.5 * dot;
        for letter in line.chars() {
            let Some(rows) = oz_engine::typeface::rows(letter) else {
                x += 4.0 * dot;
                continue;
            };
            for (j, row) in rows.iter().enumerate() {
                for (k, _) in row.match_indices('#') {
                    let (a, b) = (x + k as f32 * dot, top - j as f32 * dot);
                    let c = [(a, b - dot), (a + dot, b - dot), (a + dot, b), (a, b)].map(|(x, y)| shape.point(Vec3::new(x, y, 0.0), Vec3::Z, Vec2::ZERO, Vec3::X, hex(INK)));
                    shape.quad(c[0], c[1], c[2], c[3]);
                }
            }
            x += (rows[0].len() + 1) as f32 * dot;
        }
    }
    shape
}

/// The names of all plants, as they stand on their packets.
pub fn names(meshes: &mut Assets<Mesh>) -> Vec<Handle<Mesh>> {
    Species::ALL.map(|s| meshes.add(mesh(name(s)))).into()
}

/// One material for each plant, on which nothing is seen until its picture is drawn.
pub fn labels(materials: &mut Assets<StandardMaterial>) -> Vec<Handle<StandardMaterial>> {
    Species::ALL.map(|_| materials.add(StandardMaterial { base_color: Color::NONE, perceptual_roughness: 0.6, alpha_mode: AlphaMode::Blend, ..default() })).into()
}

/// Sticks the picture and the name on a packet, at a place on something: that of the picture.
pub fn picture(commands: &mut Commands, kit: &Kit, species: usize, at: Vec3, on: Entity) {
    commands.spawn((Mesh3d(kit.label.clone()), MeshMaterial3d(kit.labels[species].clone()), Transform::from_translation(at), NotShadowCaster, ChildOf(on)));
    commands.spawn((Mesh3d(kit.names[species].clone()), MeshMaterial3d(kit.looks[&Look::Paint].clone()), Transform::from_translation(at + UNDER), NotShadowCaster, ChildOf(on)));
}

/// Sticks it on what somebody holds, if that is a packet.
pub fn stick(commands: &mut Commands, kit: &Kit, held: &InHand, root: Entity) {
    if held.0 == Tool::Seeds && held.1 < Species::ALL.len() {
        picture(commands, kit, held.1, BEFORE, root);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_room_on_its_packet() {
        for s in Species::ALL {
            let shape = name(s);
            assert!(!shape.is_empty() && shape.pos.iter().all(|p| p[0].abs() <= ROOM.x * 0.501 && p[1].abs() <= ROOM.y * 0.501), "{}", s.def().name);
        }
    }
}
