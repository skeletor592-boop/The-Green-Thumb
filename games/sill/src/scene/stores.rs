//! What the player puts up and what is ordered, as it is seen: shelves and grow lights with
//! their shine, parcels before the door, what lies in the storage room, and the computer's screen.

use super::{Kit, Places, dimmed, dress, mesh};
use crate::{
    cans::CanKind,
    ails::Cure,
    foods::Food,
    soils::Earth,
    game::{Game, Home},
    house::Site,
    plants::{self, Pile, PotKind, Species},
    play::PARCEL,
    shape::{Look, Shape, hex, mix, smooth},
    shelves::{Family, Glow, ShelfKind},
    stock::{CLEARED, Item, OPENS, Stock},
};
use bevy::{light::{NotShadowCaster, NotShadowReceiver}, platform::collections::{HashMap, HashSet}, prelude::*};
use std::f32::consts::FRAC_PI_2;

const CARDBOARD: u32 = 0xb58a58;
const TAPE: u32 = 0xd9b98a;

/// A shelf as it is drawn, by its number.
#[derive(Resource, Default)]
pub struct Fitted(pub(super) HashMap<u32, Entity>);

/// The shop on the computer's screen while nobody here uses it, and what is there while they do.
#[derive(Component)]
pub struct Idle;
#[derive(Component)]
pub struct InUse;

/// What shines on a grow light, and changes with its timer.
#[derive(Component)]
pub struct Shine;
/// What a grow light throws on all that is under it: one for each of them.
#[derive(Component)]
pub struct GrowSpot;
/// Where a shelf would go.
#[derive(Component)]
pub struct ShelfGhostOf(ShelfKind);
/// A parcel, by its number and before which door, and one of its flaps: which side it is on.
#[derive(Component)]
pub struct Parcelled(u32, Site);
#[derive(Component)]
pub struct Flap(u32, f32);
/// What lies on the racks.
#[derive(Component)]
pub struct Lying(Part);

/// Metres further than it helps plants that the light of a lamp is seen. (Short, for there can be any number of them.)
const SPILLS: f32 = 1.2;
/// In lumens.
const GROW_LUMENS: f32 = 90_000.0;

/// A bag of soil, lying flat.
pub fn bag(earth: Earth) -> Pile {
    let v = Vec3::new;
    let mut bag = Shape::default();
    bag.block(v(-0.3, 0.0, -0.19), v(0.3, 0.125, 0.19), hex(earth.def().bag), 0.05, true);
    bag.block(v(-0.17, 0.12, -0.12), v(0.17, 0.127, 0.12), hex(0xeee5cf), 0.002, false);
    bag.block(v(-0.12, 0.125, -0.05), v(0.12, 0.129, 0.0), hex(earth.def().colour) * 0.9, 0.001, false);
    bag.block(v(-0.12, 0.125, 0.03), v(0.06, 0.129, 0.05), hex(0x8a8270), 0.001, false);
    Pile::from([(Look::Paint, bag)])
}

/// What shows where furniture would stand.
pub fn ghosts(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit) {
    for kind in ShelfKind::ALL {
        let root = commands.spawn((ShelfGhostOf(kind), Transform::default(), Visibility::Hidden)).id();
        super::outline(commands, meshes, kit, root, kind.pile(0));
    }
}

/// The computer of the map.
pub fn screens(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, home: &Home, places: &Places) {
    for screen in home.house.screens.iter().filter(|s| s.pos.first().is_some_and(|p| places.holds(Vec3::from_array(*p)))) {
        shop_window(commands, meshes, kit, screen.clone(), places);
    }
}

/// A shop window on a computer's screen, seen from across the room.
fn shop_window(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, mut screen: Shape, places: &Places) {
    let (lo, hi) = screen.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(Vec3::from_array(*p)), hi.max(Vec3::from_array(*p))));
    screen.col.fill([0.16, 0.30, 0.22, 1.0]);
    // Each layer a little before the one behind it: in one plane they would flicker through each other.
    const LAYER: f32 = 0.0012;
    let mut idle = Shape::default();
    let mut tile = |layer: u8, x: [f32; 2], y: [f32; 2], colour: u32| {
        // (It looks north, so its left is in the east.)
        let at = |x: f32, y: f32, z: f32| Vec3::new(mix(hi.x, lo.x, x), mix(hi.y, lo.y, y), lo.z - z);
        let (a, b) = (at(x[0], y[0], LAYER * layer as f32), at(x[1], y[1], LAYER * (layer - 1) as f32));
        idle.block(a.min(b), a.max(b), hex(colour), 0.0, false);
    };
    tile(1, [0.0, 1.0], [0.0, 0.14], 0xf2ead6);
    tile(2, [0.03, 0.3], [0.04, 0.10], 0x3f6b46);
    for i in 0..8 {
        let (x, y) = (0.04 + (i % 4) as f32 * 0.24, 0.2 + (i / 4) as f32 * 0.39);
        tile(1, [x, x + 0.2], [y, y + 0.34], 0xf7f2e6);
        tile(2, [x + 0.05, x + 0.15], [y + 0.05, y + 0.2], Species::ALL[i * 2].def().packet);
        tile(2, [x + 0.03, x + 0.13], [y + 0.25, y + 0.29], 0x8a8270);
    }
    let mut lit = |shape: Shape| (Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.screen.clone()), Transform::default(), NotShadowCaster, NotShadowReceiver, places.here());
    commands.spawn(lit(screen));
    commands.spawn((Idle, lit(idle)));
    // What is behind the page while somebody sits before it: darker, not to dazzle.
    let mut desk = Shape::default();
    desk.block(Vec3::new(lo.x, lo.y, lo.z - LAYER), Vec3::new(hi.x, hi.y, lo.z), Vec3::new(0.035, 0.075, 0.052), 0.0, false);
    commands.spawn((InUse, lit(desk), Visibility::Hidden));
}

/// Shelves and lights that have been put up on this map.
pub fn shelves(mut commands: Commands, home: Res<Home>, game: Res<Game>, kit: Res<Kit>, places: Res<Places>, mut fitted: ResMut<Fitted>, mut meshes: ResMut<Assets<Mesh>>) {
    let ids: HashSet<u32> = game.play.shelves.iter().filter(|s| places.holds(s.at)).map(|s| s.id).collect();
    fitted.0.retain(|id, root| {
        let there = !game.fresh && ids.contains(id);
        if !there {
            commands.entity(*root).despawn();
        }
        there
    });
    for s in game.play.shelves.iter().filter(|s| places.holds(s.at)) {
        fitted.0.entry(s.id).or_insert_with(|| {
            let root = commands.spawn((Transform::from_translation(s.at), Visibility::Inherited, places.here())).id();
            dress(&mut commands, &mut meshes, &kit, &home.light, s.at, 0.0, root, s.kind.pile(s.turn));
            if let Some(shine) = s.kind.shine(s.turn) {
                commands.spawn((Shine, Mesh3d(meshes.add(mesh(shine))), MeshMaterial3d(kit.grow_off.clone()), Transform::default(), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
            }
            if let Some(glow) = s.glow() {
                let light = SpotLight { color: Color::srgb(1.0, 0.78, 0.95), intensity: GROW_LUMENS, range: glow.reach + SPILLS, radius: 0.1, inner_angle: 0.5, outer_angle: 1.25, shadow_maps_enabled: false, ..default() };
                commands.spawn((GrowSpot, light, Transform::from_translation(glow.at - s.at - Vec3::Y * 0.02).looking_to(Vec3::NEG_Y, Vec3::Z), Visibility::Hidden, ChildOf(root)));
            }
            root
        });
    }
}

/// Grow lights go on and off by their timers.
pub fn grow_lights(game: Res<Game>, kit: Res<Kit>, mut shines: Query<&mut MeshMaterial3d<StandardMaterial>, With<Shine>>, mut spots: Query<&mut Visibility, With<GrowSpot>>) {
    let on = Glow::ON.contains(&game.play.hour());
    let want = if on { &kit.grow } else { &kit.grow_off };
    for mut m in &mut shines {
        if m.0 != *want {
            m.0 = want.clone();
        }
    }
    for mut shown in &mut spots {
        shown.set_if_neq(super::visible(on));
    }
}

/// The shelf in the hand, where it would go.
pub fn ghost(game: Res<Game>, kit: Res<Kit>, mut all: Query<(&ShelfGhostOf, &mut Transform, &mut Visibility, &Children)>, mut looks: Query<&mut MeshMaterial3d<StandardMaterial>>) {
    let ghost = game.play.shelf_ghost.filter(|_| game.hands_free());
    for (of, mut at, mut shown, parts) in &mut all {
        let Some(g) = ghost.filter(|g| g.kind == of.0) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown.set_if_neq(Visibility::Inherited);
        *at = Transform::from_translation(g.at).with_rotation(Quat::from_rotation_y(g.turn as f32 * FRAC_PI_2));
        super::tint(&kit, g.fits, parts, &mut looks);
    }
}

/// A box without its flaps, about the middle of its foot.
fn cardboard() -> Pile {
    let v = Vec3::new;
    let (h, t) = (PARCEL, 0.006);
    let high = h.y * 2.0;
    let mut s = Shape::default();
    let c = hex(CARDBOARD);
    s.block(v(-h.x, 0.0, -h.z), v(h.x, t, h.z), c, 0.0, false);
    for side in [-1.0_f32, 1.0] {
        let (a, b) = (side * h.x, side * (h.x - t));
        s.block(v(a.min(b), 0.0, -h.z), v(a.max(b), high, h.z), c, 0.0, false);
        let (a, b) = (side * h.z, side * (h.z - t));
        s.block(v(-h.x, 0.0, a.min(b)), v(h.x, high, a.max(b)), c, 0.0, false);
        // Tape down both ends, and a label with a leaf on it.
        let x = side * h.x;
        s.block(v(x.min(x + side * 0.001), high - 0.08, -0.025), v(x.max(x + side * 0.001), high, 0.025), hex(TAPE), 0.0, false);
    }
    s.block(v(-h.x - 0.002, 0.08, -0.12), v(-h.x, 0.2, -0.04), hex(0xf3efe4), 0.0, false);
    s.block(v(-h.x - 0.003, 0.15, -0.11), v(-h.x, 0.185, -0.075), hex(0x4f8a2f), 0.0, false);
    for i in 0..3 {
        let y = 0.095 + i as f32 * 0.016;
        s.block(v(-h.x - 0.003, y, -0.11), v(-h.x, y + 0.006, -0.055), hex(0x4a4436), 0.0, false);
    }
    // Paper to keep things from knocking.
    let mut paper = Shape::default();
    for i in 0..14 {
        let k = i as f32;
        paper.ball(v((k * 2.1).sin() * (h.x - 0.06), high * 0.62 + (k * 1.3).sin() * 0.02, (k * 3.7).cos() * (h.z - 0.06)), 0.055, hex(if i % 3 == 0 { 0xd8e2b8 } else { 0xc6d69c }), 8, 0.7);
    }
    Pile::from([(Look::Paint, s), (Look::Cloth, paper)])
}

/// Parcels stand before the door, open, and are cleared away.
pub fn parcels(
    mut commands: Commands,
    home: Res<Home>,
    game: Res<Game>,
    kit: Res<Kit>,
    places: Res<Places>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut boxes: Query<(Entity, &Parcelled, &mut Transform), Without<Flap>>,
    mut flaps: Query<(&Flap, &mut Transform)>,
) {
    let (all, site) = (&game.play.parcels, game.play.site());
    for (e, of, mut at) in &mut boxes {
        match all.iter().find(|p| p.id == of.0) {
            Some(p) if !game.fresh && of.1 == site => {
                const FOLDS: f32 = 0.35;
                let left = p.open.map_or(1.0, |t| ((CLEARED - t) / FOLDS).clamp(0.0, 1.0));
                at.scale = Vec3::splat(smooth(left).max(0.001));
            }
            _ => commands.entity(e).despawn(),
        }
    }
    for (Flap(id, side), mut at) in &mut flaps {
        let open = all.iter().find(|p| p.id == *id).and_then(|p| p.open).map_or(0.0, |t| smooth(t / OPENS));
        at.rotation = Quat::from_rotation_x(side * open * 2.35);
    }
    for p in all {
        let Some(at) = p.at(site).filter(|_| game.fresh || !boxes.iter().any(|b| b.1.0 == p.id && b.1.1 == site)) else { continue };
        let root = commands.spawn((Parcelled(p.id, site), Transform::from_translation(at), Visibility::Inherited, places.here())).id();
        dress(&mut commands, &mut meshes, &kit, &home.light, at, 0.0, root, cardboard());
        for side in [-1.0_f32, 1.0] {
            // Turned about the edge that it hangs on.
            let hinge = commands.spawn((Flap(p.id, side), Transform::from_xyz(0.0, PARCEL.y * 2.0, side * PARCEL.z), Visibility::Inherited, ChildOf(root))).id();
            let mut lid = Shape::default();
            let z = -side * (PARCEL.z - 0.001);
            lid.block(Vec3::new(-PARCEL.x, 0.0, z.min(0.0)), Vec3::new(PARCEL.x, 0.005, z.max(0.0)), hex(CARDBOARD), 0.0, false);
            lid.block(Vec3::new(-PARCEL.x, 0.0, z.min(z + side * 0.025)), Vec3::new(PARCEL.x, 0.0062, z.max(z + side * 0.025)), hex(TAPE), 0.0, false);
            lid.lit(|q, n| dimmed(&home.light, at + q + Vec3::Y * PARCEL.y * 2.0, n));
            commands.spawn((Mesh3d(meshes.add(mesh(lid))), MeshMaterial3d(kit.looks[&Look::Paint].clone()), Transform::default(), ChildOf(hinge)));
        }
    }
}

/// What can be told apart of the stock on the racks: more than that is not drawn.
const PACKETS: u32 = 5;
/// How much higher than its tray a packet stands, so that the name on it can be read.
const STANDS_OUT: f32 = 0.026;
const NESTED: u32 = 4;
const FLAT_PACKS: u32 = 3;
const BAGS: u32 = 8;
const PACKAGES: u32 = 2;
const PICKED: u32 = 6;
/// Two racks and a pallet in each house.
const RACKS: usize = 3;

/// What lies together in the storage room, and is drawn again together when there is more or less of it. All at once
/// would take so long that one would see it at every harvest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Seeds,
    Pots,
    /// Cans, fertilizer and remedies.
    Cans,
    Flat,
    Picked,
    Soil,
}

impl Part {
    pub const ALL: [Part; 6] = [Part::Seeds, Part::Pots, Part::Cans, Part::Flat, Part::Picked, Part::Soil];

    fn of(item: Item) -> Self {
        match item {
            Item::Seeds(_) => Part::Seeds,
            Item::Pot(_) => Part::Pots,
            // (Cuttings and tools are never in there.)
            Item::Can(_) | Item::Food(_) | Item::Cure(_) | Item::Cutting(_) | Item::Gear(_) => Part::Cans,
            Item::Shelf(_) => Part::Flat,
            Item::Soil(_) => Part::Soil,
        }
    }
}

/// How much is seen of everything in a part, and in which house.
#[derive(PartialEq, Clone)]
pub struct Seen(Site, Vec<u32>);

fn seen(s: &Stock, part: Part, site: Site) -> Seen {
    let most = |item: Item| match item {
        Item::Seeds(_) => PACKETS,
        Item::Pot(_) => NESTED,
        Item::Soil(_) => BAGS,
        Item::Can(_) => 1,
        Item::Cutting(_) | Item::Gear(_) => 0,
        Item::Shelf(_) => FLAT_PACKS,
        Item::Food(_) | Item::Cure(_) => PACKAGES,
    };
    Seen(site, if part == Part::Picked { s.goods.iter().map(|n| (*n as u32).min(PICKED)).collect() } else { Item::all().filter(|i| Part::of(*i) == part).map(|i| s.count(i).min(most(i))).collect() })
}

/// Adds a pile to another, moved and turned.
fn lay(all: &mut Pile, pile: Pile, at: Vec3, turn: f32) {
    let q = Quat::from_rotation_y(turn);
    for (look, mut shape) in pile {
        for p in &mut shape.pos {
            *p = (q * Vec3::from_array(*p) + at).to_array();
        }
        for n in &mut shape.nor {
            *n = (q * Vec3::from_array(*n)).to_array();
        }
        for t in &mut shape.tan {
            let along = q * Vec3::new(t[0], t[1], t[2]);
            *t = [along.x, along.y, along.z, t[3]];
        }
        all.entry(look).or_default().join(shape);
    }
}

/// Trays for seeds.
const TRAYS: usize = 20;

/// The seeds that lie in them.
fn in_trays(s: &Stock) -> Vec<Species> {
    Species::ALL.into_iter().filter(|x| s.count(Item::Seeds(*x)) > 0).take(TRAYS).collect()
}

/// Where one of them stands on its rack: the middle of its front, on the board.
fn tray(rack: &(Vec3, Vec3), i: usize) -> Vec3 {
    let (col, row) = (i % 10, i / 10);
    Vec3::new(rack.0.x + 0.12 + col as f32 * 0.184, board(rack, 4, 3 - row), rack.1.z - 0.02)
}

/// How high the board with a number is, of so many. (As high as the boards of `House::shelves` are.)
fn board(rack: &(Vec3, Vec3), many: usize, i: usize) -> f32 {
    0.108 + i as f32 * (rack.1.y - 0.11) / many as f32
}

/// A part of the storage room, one thing beside the other.
fn laid_out(s: &Stock, racks: &[(Vec3, Vec3)], part: Part) -> Pile {
    let mut all = match (part, racks) {
        (Part::Seeds, [wide, ..]) => seeds_laid_out(s, wide),
        (Part::Pots, [wide, ..]) => pots_laid_out(s, wide),
        (Part::Cans, [_, side, _]) => cans_laid_out(s, side),
        (Part::Flat, [_, side, _]) => flat_laid_out(s, side),
        (Part::Picked, [_, side, _]) => picked_laid_out(s, side),
        (Part::Soil, [_, _, pallet]) => soil_laid_out(s, pallet),
        _ => Pile::new(),
    };
    all.retain(|_, s| !s.is_empty());
    all
}

fn seeds_laid_out(s: &Stock, wide: &(Vec3, Vec3)) -> Pile {
    let v = Vec3::new;
    let mut paint = Shape::default();
    // Seeds: trays with packets standing in them, on the two boards at eye level. There are more kinds
    // than trays, so they are for those there are any of.
    let kept = in_trays(s);
    for i in 0..TRAYS {
        let Vec3 { x, y, .. } = tray(wide, i);
        paint.block(v(x - 0.055, y, wide.1.z - 0.2), v(x + 0.055, y + 0.05, wide.1.z - 0.02), hex(0x8f6a45), 0.002, false);
        let Some(species) = kept.get(i).copied() else { continue };
        for n in 0..s.count(Item::Seeds(species)).min(PACKETS) {
            let z = wide.1.z - 0.05 - n as f32 * 0.03;
            paint.block(v(x - 0.042, y + 0.012, z - 0.003), v(x + 0.042, y + 0.15 + STANDS_OUT, z + 0.003), hex(0xf0e6d0), 0.001, false);
            paint.block(v(x - 0.034, y + 0.06 + STANDS_OUT, z + 0.003), v(x + 0.034, y + 0.14 + STANDS_OUT, z + 0.0042), super::front(species), 0.0, false);
        }
    }
    Pile::from([(Look::Paint, paint)])
}

/// Pots, one in the other, side by side on the two boards under the seeds, and what finds no place there on the top.
fn pots_laid_out(s: &Stock, wide: &(Vec3, Vec3)) -> Pile {
    let v = Vec3::new;
    let mut all = Pile::new();
    const SIDE_OF: f32 = 0.05;
    const APART: f32 = 0.012;
    const UNDER: [usize; 3] = [1, 0, 4];
    let (mut row, mut x) = (0, wide.0.x + SIDE_OF);
    for kind in PotKind::ALL.into_iter().filter(|k| s.count(Item::Pot(*k)) > 0) {
        let d = kind.def();
        if x + d.radius * 2.0 > wide.1.x - SIDE_OF {
            if row + 1 == UNDER.len() {
                // (The rest is behind them.)
                continue;
            }
            (row, x) = (row + 1, wide.0.x + SIDE_OF);
        }
        let at = v(x + d.radius, board(wide, 4, UNDER[row]), (wide.0.z + wide.1.z) * 0.5);
        x += d.radius * 2.0 + APART;
        // As many as fit under the board above.
        let step = (d.height * 0.28).max(0.03);
        let room = (((wide.1.y - 0.11) / 4.0 - 0.05 - d.height) / step).max(0.0) as u32 + 1;
        for n in 0..s.count(Item::Pot(kind)).min(NESTED).min(room) {
            let mut pot = plants::pot(kind);
            if kind.hangs() {
                // (Their cords are rolled up inside.)
                pot.remove(&Look::Metal);
                pot.remove(&Look::Stem);
            }
            lay(&mut all, pot, at + Vec3::Y * n as f32 * step, n as f32 * 0.4);
        }
    }
    all
}

fn cans_laid_out(s: &Stock, side: &(Vec3, Vec3)) -> Pile {
    let v = Vec3::new;
    let mut all = Pile::new();
    // Cans, on top of the other rack. (The hose is out in the yard.)
    for (i, kind) in CanKind::ALL.into_iter().enumerate().filter(|(_, k)| *k != CanKind::Hose && s.count(Item::Can(*k)) > 0) {
        lay(&mut all, kind.pile(), v((side.0.x + side.1.x) * 0.5 + 0.06, board(side, 3, 3), side.0.z + 0.24 + i as f32 * 0.37), std::f32::consts::FRAC_PI_2);
    }
    // Fertilizer between them, one package behind the other.
    for (i, food) in Food::ALL.into_iter().enumerate() {
        for n in 0..s.count(Item::Food(food)).min(PACKAGES) {
            lay(&mut all, food.pile(), v(side.0.x + 0.07 + n as f32 * 0.09, board(side, 3, 3), side.0.z + 0.055 + ((i + 1) % Food::ALL.len()) as f32 * 0.37), -std::f32::consts::FRAC_PI_2);
        }
    }
    // Remedies behind it, and one before the first can.
    for (i, cure) in Cure::ALL.into_iter().enumerate() {
        for n in 0..s.count(Item::Cure(cure)).min(PACKAGES) {
            lay(&mut all, cure.pile(), v(side.0.x + 0.26 + n as f32 * 0.09, board(side, 3, 3), side.0.z + 0.055 + i as f32 * 0.37), -std::f32::consts::FRAC_PI_2);
        }
    }
    all
}

/// Shelves and lights, flat in their boxes, on the two upper boards of the other rack.
fn flat_laid_out(s: &Stock, side: &(Vec3, Vec3)) -> Pile {
    let v = Vec3::new;
    let mut paint = Shape::default();
    const FLAT: usize = 14;
    for (i, kind) in ShelfKind::ALL.into_iter().filter(|k| s.count(Item::Shelf(*k)) > 0).take(FLAT).enumerate() {
        let (col, row) = (i % 7, i / 7);
        let z = side.0.z + 0.17 + col as f32 * 0.277;
        for n in 0..s.count(Item::Shelf(kind)).min(FLAT_PACKS) {
            let y = board(side, 3, 1 + row) + n as f32 * 0.055;
            let stripe = match kind.def().family { Family::Shelves => 0x6e4a30, Family::Hooks => 0x4a4c4e, Family::Lights => 0xc46aa8, Family::Beds => 0x5f8a44, Family::Hydro => 0x3f8fa8, Family::Shades => 0xc8704a, Family::Glass => 0x9cc8bc };
            paint.block(v(side.0.x + 0.04, y, z - 0.115), v(side.1.x - 0.03, y + 0.05, z + 0.115), hex(CARDBOARD), 0.003, false);
            paint.block(v(side.0.x + 0.038, y + 0.012, z - 0.07), v(side.0.x + 0.042, y + 0.038, z + 0.07), hex(stripe), 0.0, false);
        }
    }
    Pile::from([(Look::Paint, paint)])
}

/// What was picked, in baskets on its lowest board.
fn picked_laid_out(s: &Stock, side: &(Vec3, Vec3)) -> Pile {
    let v = Vec3::new;
    let mut basket = Shape::default();
    let mut fruit = Shape::default();
    let picked: Vec<(Species, u32)> = Species::ALL.into_iter().zip(s.goods).filter(|x| x.1 > 0).map(|x| (x.0, x.1 as u32)).collect();
    const BASKETS: usize = 7;
    for (i, (species, n)) in picked.into_iter().take(BASKETS).enumerate() {
        let at = v((side.0.x + side.1.x) * 0.5, board(side, 3, 0), side.0.z + 0.17 + i as f32 * 0.277);
        basket.lathe(at, &[(0.0, 0.004), (0.09, 0.004), (0.12, 0.1), (0.126, 0.1), (0.096, 0.0), (0.0, 0.0)], hex(0xb08a54), 20);
        for k in 0..n.min(PICKED) * 3 {
            let a = k as f32 * 2.4;
            let r = 0.075 * ((k % 6) as f32 / 6.0).sqrt();
            fruit.ball(at + v(a.cos() * r, 0.055 + (k / 6) as f32 * 0.022, a.sin() * r), 0.026, hex(species.def().packet), 8, 0.9);
        }
    }
    Pile::from([(Look::Wood, basket), (Look::Leaf, fruit)])
}

/// Bags of soil on the pallet: one of each kind first, and then the next ones.
fn soil_laid_out(s: &Stock, pallet: &(Vec3, Vec3)) -> Pile {
    let v = Vec3::new;
    let mut all = Pile::new();
    let bags = (0..BAGS).flat_map(|n| Earth::ALL.into_iter().filter(move |e| s.count(Item::Soil(*e)) > n));
    for (n, earth) in bags.take(BAGS as usize).enumerate() {
        let (col, row) = (n % 2, n / 2);
        lay(&mut all, bag(earth), v(pallet.0.x + 0.37 + col as f32 * 0.66, 0.11 + row as f32 * 0.12, (pallet.0.z + pallet.1.z) * 0.5), if row % 2 == 0 { 0.02 } else { -0.03 });
    }
    all
}

/// The racks as full as they are, in the house where the player is: a part in each frame.
#[allow(clippy::too_many_arguments)]
pub fn storage(mut commands: Commands, home: Res<Home>, game: Res<Game>, kit: Res<Kit>, places: Res<Places>, mut meshes: ResMut<Assets<Mesh>>, old: Query<(Entity, &Lying)>, mut was: Local<[Option<Seen>; Part::ALL.len()]>) {
    let (stock, site) = (&game.play.stock, game.play.site());
    let Some(racks) = home.house.racks.chunks(RACKS).find(|r| Site::at(r[0].0) == site) else { return };
    // (What lay there went with the map that was left.)
    if places.is_changed() {
        *was = Default::default();
    }
    /// Metres from the racks within which everything on them is as it is.
    const NEAR: f32 = 6.0;
    let far = !game.filmed && game.play.eye().distance((racks[0].0 + racks[0].1) * 0.5) > NEAR;
    for (part, was) in Part::ALL.into_iter().zip(was.iter_mut()) {
        let now = seen(stock, part, site);
        // (Pots and cans take long enough to be felt. Nobody sees them from further off.)
        let later = far && matches!(part, Part::Pots | Part::Cans) && was.as_ref().is_some_and(|w| w.0 == site);
        if later || was.as_ref() == Some(&now) {
            continue;
        }
        *was = Some(now);
        for (e, _) in old.iter().filter(|(_, l)| l.0 == part) {
            commands.entity(e).despawn();
        }
        let root = commands.spawn((Lying(part), Transform::default(), Visibility::Inherited, places.here())).id();
        dress(&mut commands, &mut meshes, &kit, &home.light, Vec3::ZERO, 0.0, root, laid_out(stock, racks, part));
        if part == Part::Seeds {
            // The foremost packet in each tray shows what it is.
            for (i, species) in in_trays(stock).into_iter().enumerate() {
                let at = tray(&racks[0], i) + Vec3::new(0.0, 0.1 + STANDS_OUT, -0.03 + 0.0046);
                super::packets::picture(&mut commands, &kit, species as usize, at, root);
            }
        }
        // (A picture has to have all of it at once.)
        if !game.filmed {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    #[test]
    fn what_there_is_lies_on_the_racks() {
        assert_eq!(home().house.racks.len(), RACKS * Site::ALL.len());
        for racks in home().house.racks.chunks(RACKS) {
            lies_on(racks);
        }
    }

    fn lies_on(racks: &[(Vec3, Vec3)]) {
        let whole = |s: &Stock| -> Vec<Shape> { Part::ALL.into_iter().flat_map(|part| laid_out(s, racks, part).into_values()).collect() };
        let empty = whole(&Stock::EMPTY);
        let mut full = Stock::plenty();
        full.goods = [9; Species::ALL.len()];
        let all = whole(&full);
        assert!(all.iter().map(|s| s.pos.len()).sum::<usize>() > 4 * empty.iter().map(|s| s.pos.len()).sum::<usize>());
        let (lo, hi) = racks.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), r| (lo.min(r.0), hi.max(r.1)));
        for p in all.iter().flat_map(|s| &s.pos) {
            let p = Vec3::from_array(*p);
            assert!(p.cmpge(lo - 0.2).all() && p.cmple(hi + Vec3::new(0.12, 0.45, 0.05)).all(), "{p}");
        }
    }

    /// A harvest changes the baskets and nothing else, and they are soon made.
    #[test]
    fn a_harvest_draws_only_the_baskets_again() {
        let (mut s, site) = (Stock::plenty(), Site::House);
        let was = Part::ALL.map(|part| seen(&s, part, site));
        *s.goods_of(Species::Tomato) += 1;
        let again: Vec<Part> = Part::ALL.into_iter().zip(was).filter(|(part, was)| seen(&s, *part, site) != *was).map(|x| x.0).collect();
        assert_eq!(again, [Part::Picked]);
        let racks = home().house.racks.chunks(RACKS).next().expect("racks");
        for part in Part::ALL {
            let began = std::time::Instant::now();
            let points: usize = laid_out(&s, racks, part).into_values().map(|mut shape| { shape.lit(|p, n| dimmed(&home().light, p, n)); shape.pos.len() }).sum();
            println!("{part:?}: {points} points in {:?}", began.elapsed());
        }
    }
}
