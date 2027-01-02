//! What stands on the shelf of all the games: a potting table with what grows in this one, made
//! from the same pots, soil, plants and watering can as are in the house.

use crate::{
    cans::CanKind,
    grain,
    plants::{self, Pile, PotKind, Species, State},
    scene,
    shape::{Look, Shape, hex},
    soils::Mix,
};
use bevy::{platform::collections::HashMap, prelude::*};

/// How much larger than life it all stands here, to be seen from the shelf.
const SIZE: f32 = 3.4;
/// How high the top of the table is, in metres of the shelf.
const TABLE: f32 = 0.62;

/// What grows on the table: the plant, its pot, and where that stands (across and towards the
/// front, metres of the shelf) on the table or, if not, on the floor beside it.
const GROWN: [(Species, PotKind, [f32; 2], bool); 5] = [
    (Species::Sunflower, PotKind::Stone, [-2.15, -0.55], false),
    (Species::Tomato, PotKind::LargeTerracotta, [-0.75, -0.2], true),
    (Species::Basil, PotKind::Terracotta, [0.25, 0.45], true),
    (Species::Lavender, PotKind::White, [0.95, -0.35], true),
    (Species::Monstera, PotKind::Blue, [2.2, 0.15], false),
];

/// Where the watering can stands on the table.
const CAN: Vec3 = Vec3::new(1.05, TABLE, 0.5);

/// The table: its top and its four legs.
fn table() -> Shape {
    let (wood, dark) = (hex(0x9c6b3e), hex(0x6f4a2c));
    let mut s = Shape::default();
    s.block(Vec3::new(-1.5, TABLE - 0.12, -0.75), Vec3::new(1.5, TABLE, 0.85), wood, 0.03, false);
    for (x, z) in [(-1.35, -0.62), (-1.35, 0.72), (1.35, -0.62), (1.35, 0.72)] {
        // (Up into the top, so that no two faces meet.)
        s.block(Vec3::new(x - 0.08, 0.0, z - 0.08), Vec3::new(x + 0.08, TABLE - 0.08, z + 0.08), dark, 0.02, false);
    }
    s
}

/// The first watering can.
fn can() -> Pile {
    CanKind::ALL[0].pile()
}

/// A pot, its soil and what grows in it, about the foot of the pot, as large as in the house.
fn potted(species: Species, kind: PotKind, seed: u32) -> Vec<Pile> {
    /// How full of soil, and how wet.
    const FULL: f32 = 0.9;
    const WET: f32 = 0.5;
    let high = kind.soil_height(FULL);
    let plant = plants::plant(&State { species, age: 1.0, seed, wilt: 0.0, leggy: 0.0, dead: false, soil: high, rim: kind.def().height, wide: kind.inside(high), toward: Vec3::Z, ground: &|_| 0.0, spread: 1.0, trunk: 0.0, over: 0.0, brown: 0.0, on: None });
    vec![plants::pot(kind), Pile::from([(Look::Soil, plants::soil(kind, FULL, WET, Mix::default(), seed))]), plant]
}

/// Builds the scene, about six metres across, standing on `y = 0` and facing `+Z`.
pub fn scene(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, root: Entity) {
    let mut looks = HashMap::<Look, Handle<StandardMaterial>>::default();
    let mut put = |pile: Pile, at: Transform| {
        for (look, shape) in pile {
            let material = looks.entry(look).or_insert_with(|| materials.add(grain::material(look, images))).clone();
            commands.spawn((Mesh3d(meshes.add(scene::mesh(shape))), MeshMaterial3d(material), at, ChildOf(root)));
        }
    };
    put(Pile::from([(Look::Wood, table())]), Transform::IDENTITY);
    let size = Vec3::splat(SIZE);
    for (seed, (species, kind, [x, z], up)) in GROWN.into_iter().enumerate() {
        let at = Transform::from_xyz(x, if up { TABLE } else { 0.0 }, z).with_scale(size);
        for pile in potted(species, kind, seed as u32 + 3) {
            put(pile, at);
        }
    }
    // Its spout towards the middle.
    put(can(), Transform::from_translation(CAN).with_rotation(Quat::from_rotation_y(1.1)).with_scale(size));
}

/// The sound of picking the game, a WAV file: a seed going into the soil.
pub fn call() -> Vec<u8> {
    include_bytes!("../sounds/sow.wav").to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_on_the_shelf_is_there_and_on_its_floor() {
        for (seed, (species, kind, ..)) in GROWN.into_iter().enumerate() {
            let piles = potted(species, kind, seed as u32 + 3);
            assert!(piles.iter().all(|p| !p.is_empty()), "{species:?}");
            assert!(piles[0].values().flat_map(|s| &s.pos).all(|p| p[1] > -0.001), "{species:?} stands in the floor");
        }
        assert!(!can().is_empty() && !table().is_empty());
        assert!(call().starts_with(b"RIFF"));
    }
}
