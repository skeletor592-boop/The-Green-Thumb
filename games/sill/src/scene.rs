//! The picture: the house and its garden, sun and lamps, every pot, what is in the hand, and
//! the eye that sees it.

use crate::{
    folk::{self, Piece},
    game::{Game, Home, Rules},
    grain,
    house::Room,
    light::{Light, Sky},
    plants::{self, Pile, PotKind, Species, State},
    play::{Pot, Pours, Tool, seen},
    shape::{Cut, Dice, Look, Shape, Stand, hex, mix},
};
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::RenderAssetUsages,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver},
    pbr::{DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    platform::collections::HashMap,
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        mesh::{Indices, PrimitiveTopology},
        view::{ColorGrading, Tonemapping},
    },
};

use std::f32::consts::{PI, TAU};

/// Illuminance of the noon sun, and what the sky gives.
const SUN_LUX: f32 = 11_000.0;
const SKY_FILL: f32 = 640.0;
/// So that a night without lamps is not black.
const NIGHT_FILL: f32 = 26.0;
const LAMP_LUMENS: f32 = 190_000.0;
const DOME: f32 = 90.0;

/// The materials, made once.
#[derive(Resource)]
struct Kit {
    looks: HashMap<Look, Handle<StandardMaterial>>,
    /// What shows where a pot would stand: it fits, or it does not.
    ghosts: [Handle<StandardMaterial>; 2],
    bulb: Handle<StandardMaterial>,
    sky: Handle<StandardMaterial>,
    sun: Handle<StandardMaterial>,
    drop: Handle<StandardMaterial>,
}

#[derive(Component)]
struct Sun;
#[derive(Component)]
struct SunDisc;
/// A lamp's light or its bulb.
#[derive(Component)]
struct LampOf(Room);
#[derive(Component)]
pub struct Eye;
/// Where a pot would stand.
#[derive(Component)]
struct GhostOf(PotKind);
/// What a tool looks like in the hand; seeds have a packet for each kind.
#[derive(Component)]
struct InHand(Tool, usize);
/// A crumb or a drop on its way down.
#[derive(Component)]
struct Falling {
    way: Vec3,
    left: f32,
}

/// A pot as it was last drawn.
struct Drawn {
    root: Entity,
    soil: Option<Entity>,
    plant: Option<Entity>,
    /// Soil and water it was drawn with, in steps.
    was_soil: (i32, i32),
    was_plant: Option<(Species, f32, f32, bool)>,
    /// Where it stood: its light, and what hangs from it, depend on that.
    at: Vec3,
}

#[derive(Resource, Default)]
struct Pots(HashMap<u32, Drawn>);

fn mesh(shape: Shape) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, shape.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, shape.nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shape.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, shape.tan)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shape.col)
        .with_inserted_indices(Indices::U32(shape.idx))
}

/// What the light of a day does to a colour there: far from the windows it is dimmer, and tinted by
/// what the light came by way of. The sun itself, and the lamps, are the engine's.
fn dimmed(light: &Light, p: Vec3, n: Vec3) -> Vec3 {
    let falls = light.falls(p, n);
    let level = falls.dot(Vec3::new(0.3, 0.55, 0.15)).max(1e-4);
    let tint = (falls / level).lerp(Vec3::ONE, 0.6);
    tint * level.sqrt().clamp(0.2, 1.05)
}

fn build(mut commands: Commands, home: Res<Home>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let looks: HashMap<Look, Handle<StandardMaterial>> = Look::ALL.into_iter().map(|l| (l, materials.add(grain::material(l, &mut images)))).collect();
    let ghost = |c: Color| StandardMaterial { base_color: c, unlit: true, alpha_mode: AlphaMode::Blend, ..default() };
    let bright = |c: Vec3| StandardMaterial { base_color: Color::linear_rgb(c.x, c.y, c.z), unlit: true, cull_mode: None, fog_enabled: false, ..default() };
    let kit = Kit {
        ghosts: [materials.add(ghost(Color::srgba(0.95, 0.35, 0.25, 0.4))), materials.add(ghost(Color::srgba(0.65, 0.95, 0.5, 0.45)))],
        bulb: materials.add(bright(Vec3::new(9.0, 6.2, 3.6))),
        sky: materials.add(bright(Vec3::ONE)),
        sun: materials.add(bright(Vec3::new(30.0, 27.0, 20.0))),
        drop: materials.add(StandardMaterial { base_color: Color::srgba(0.8, 0.9, 0.95, 0.7), perceptual_roughness: 0.05, alpha_mode: AlphaMode::Blend, ..default() }),
        looks,
    };

    for (look, shape) in &home.house.looks {
        let mut shape = shape.clone();
        shape.lit(|p, n| dimmed(&home.light, p, n));
        commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[look].clone()), Transform::default()));
    }
    for (look, shape) in &home.house.garden {
        commands.spawn((Mesh3d(meshes.add(mesh(shape.clone()))), MeshMaterial3d(kit.looks[look].clone()), Transform::default()));
    }
    for (room, shape) in &home.house.bulbs {
        commands.spawn((LampOf(*room), Mesh3d(meshes.add(mesh(shape.clone()))), MeshMaterial3d(kit.bulb.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster, NotShadowReceiver));
    }
    for room in Room::ALL {
        if let Some(at) = room.lamp() {
            commands.spawn((LampOf(room), PointLight { color: Color::srgb(1.0, 0.82, 0.62), intensity: LAMP_LUMENS, range: 9.0, radius: 0.06, shadow_maps_enabled: true, ..default() }, Transform::from_translation(at - Vec3::Y * 0.1), Visibility::Hidden));
        }
    }

    // The dome of the sky, and the sun on it.
    let mut dome = Shape::default();
    dome.ball(Vec3::ZERO, 1.0, Vec3::ONE, 128, 1.0);
    for (p, c) in dome.pos.iter().zip(&mut dome.col) {
        let blue = grain::dome(Vec3::from_array(*p).normalize_or(Vec3::Y));
        *c = [blue.x, blue.y, blue.z, 1.0];
    }
    let far = Vec3::new(6.5, 0.0, 6.0);
    commands.spawn((Mesh3d(meshes.add(mesh(dome))), MeshMaterial3d(kit.sky.clone()), Transform::from_translation(far).with_scale(Vec3::splat(DOME)), NotShadowCaster, NotShadowReceiver));
    let mut disc = Shape::default();
    disc.ball(Vec3::ZERO, 1.3, Vec3::ONE, 20, 1.0);
    commands.spawn((SunDisc, Mesh3d(meshes.add(mesh(disc))), MeshMaterial3d(kit.sun.clone()), Transform::default(), NotShadowCaster, NotShadowReceiver));
    commands.spawn((
        Sun,
        DirectionalLight { illuminance: SUN_LUX, shadow_maps_enabled: true, shadow_depth_bias: 0.02, shadow_normal_bias: 1.2, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 3, minimum_distance: 0.05, first_cascade_far_bound: 3.5, maximum_distance: 40.0, overlap_proportion: 0.2 }.build(),
        Transform::default(),
    ));

    for kind in PotKind::ALL {
        let root = commands.spawn((GhostOf(kind), Transform::default(), Visibility::Hidden)).id();
        for (_, shape) in plants::pot(kind) {
            commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.ghosts[1].clone()), Transform::default(), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
        }
    }

    // The eye, and what the hand before it holds.
    let (dull, shiny) = grain::surroundings();
    let eye = commands.spawn((
        Eye,
        oz_engine::small::Small,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: 1.06, near: 0.04, far: DOME * 3.0, ..default() }),
        Transform::default(),
        (bevy::camera::Hdr, Tonemapping::AcesFitted, oz_engine::swift::glow(GLOW), ColorGrading::default(), Msaa::Off, Fxaa::default()),
        EnvironmentMapLight { diffuse_map: images.add(dull), specular_map: images.add(shiny), intensity: SKY_FILL, ..default() },
        corners(),
        DistanceFog { color: Color::linear_rgb(0.66, 0.82, 0.98), falloff: FogFalloff::Linear { start: 22.0, end: 110.0 }, ..default() },
    )).id();
    for (held, pile) in tools() {
        let root = commands.spawn((held, Transform::default(), Visibility::Hidden, ChildOf(eye))).id();
        for (look, shape) in pile {
            commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), NotShadowCaster, ChildOf(root)));
        }
    }
    commands.spawn(oz_engine::small::words(20));
    commands.insert_resource(kit);
}

/// The can, the trowel and the packets.
fn tools() -> Vec<(InHand, Pile)> {
    let v = Vec3::new;
    let mut out = Vec::new();
    let (green, brass, steel) = (hex(0x5e7f78), hex(0xb08a4e), hex(0xb9bec0));
    let mut can = Shape::default();
    can.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.07, 0.0), (0.076, 0.006), (0.076, 0.13), (0.07, 0.142), (0.045, 0.15), (0.045, 0.156), (0.041, 0.156), (0.041, 0.148)], green, 40);
    can.tube(&[v(0.0, 0.03, -0.07), v(0.0, 0.075, -0.14), v(0.0, 0.15, -0.215)], 14, None, |t| 0.014 - 0.006 * t, |_| green);
    can.tube(&[v(0.0, 0.135, 0.066), v(0.0, 0.17, 0.1), v(0.0, 0.15, 0.14), v(0.0, 0.09, 0.145), v(0.0, 0.03, 0.075)], 10, None, |_| 0.007, |_| brass);
    can.tube(&[v(0.0, 0.15, -0.035), v(0.0, 0.2, -0.02), v(0.0, 0.2, 0.03), v(0.0, 0.15, 0.045)], 10, None, |_| 0.006, |_| brass);
    can.stand = Stand::along(v(0.0, 0.152, -0.218), v(0.0, 0.7, -0.7));
    can.lathe(Vec3::ZERO, &[(0.006, -0.02), (0.024, 0.004), (0.024, 0.01), (0.0, 0.013)], brass, 24);
    out.push((InHand(Tool::Water, 0), Pile::from([(Look::Metal, can)])));

    let (mut handle, mut blade, mut soil) = (Shape::default(), Shape::default(), Shape::default());
    handle.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.012, 0.004), (0.015, 0.03), (0.011, 0.06), (0.014, 0.1), (0.01, 0.115), (0.0, 0.118)], hex(0x9c6b3e), 20);
    blade.tube(&[v(0.0, 0.115, 0.0), v(0.0, 0.135, 0.004), v(0.0, 0.155, 0.012)], 10, None, |_| 0.005, |_| steel);
    let scoop = Cut { droop: 0.12, fold: 0.45, pieces: 14, ..Cut::new(|t| if t < 0.55 { 1.0 } else { (1.0 - ((t - 0.55) / 0.45).powi(2)).max(0.0).sqrt() }) };
    // Seen from both sides.
    blade.leaf(v(0.0, 0.15, 0.012), std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 0.14, 0.036, scoop, |_, _| steel);
    blade.leaf(v(0.0, 0.15, 0.0135), -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 0.14, 0.036, Cut { droop: -0.12, fold: -0.45, ..scoop }, |_, _| steel);
    for i in 0..16 {
        let k = i as f32;
        soil.ball(v((k * 2.4).sin() * 0.018, 0.18 + k * 0.0052, 0.012 + (i % 3) as f32 * 0.008), 0.013, hex(0x4a3426), 8, 0.8);
    }
    out.push((InHand(Tool::Soil, 0), Pile::from([(Look::Wood, handle), (Look::Metal, blade), (Look::Soil, soil)])));

    for (i, s) in Species::ALL.into_iter().enumerate() {
        let mut p = Shape::default();
        p.block(v(-0.042, -0.06, -0.004), v(0.042, 0.06, 0.004), hex(0xf0e6d0), 0.002, false);
        p.block(v(-0.036, -0.028, 0.0035), v(0.036, 0.05, 0.0052), hex(s.def().packet), 0.0, false);
        p.block(v(-0.03, -0.046, 0.0035), v(0.03, -0.041, 0.0048), hex(0x4a4436), 0.0, false);
        p.block(v(-0.022, -0.053, 0.0035), v(0.022, -0.05, 0.0048), hex(0x8a8270), 0.0, false);
        // A sprig on the front.
        for k in 0..7 {
            let (sin, cos) = (0.25 + k as f32 * 0.44).sin_cos();
            p.tube(&[v(0.0, -0.02, 0.006), v(cos * 0.016, sin * 0.016 - 0.014, 0.0064), v(cos * 0.028, sin * 0.04 - 0.012, 0.0064)], 6, None, |t| 0.003 * (0.35 + t * 2.6).sin(), |_| hex(0xf5eed8));
        }
        out.push((InHand(Tool::Seeds, i), Pile::from([(Look::Paint, p)])));
    }
    out
}

/// Sun, sky and lamps, by the clock.
fn day(
    game: Res<Game>,
    kit: Res<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut disc: Query<&mut Transform, (With<SunDisc>, Without<Sun>)>,
    mut lamps: Query<(&LampOf, &mut Visibility)>,
    mut eyes: Query<(&mut EnvironmentMapLight, &mut DistanceFog), With<Eye>>,
    mut last: Local<Option<f32>>,
) {
    for (lamp, mut shown) in &mut lamps {
        shown.set_if_neq(if game.play.lamps.contains(&lamp.0) { Visibility::Inherited } else { Visibility::Hidden });
    }
    // The sun moves so slowly that not every frame has to know.
    const OFTEN: f32 = 0.01;
    let hour = game.play.hour();
    if last.is_some_and(|l| (l - hour).abs() < OFTEN) {
        return;
    }
    *last = Some(hour);
    let sky = Sky::at(hour);
    let strong = sky.sunlight.max_element();
    let colour = sky.sunlight / strong.max(1e-4);
    for (mut light, mut at) in &mut sun {
        light.color = Color::linear_rgb(colour.x, colour.y, colour.z);
        light.illuminance = SUN_LUX * strong / 6.2;
        *at = Transform::default().looking_to(-sky.sun, Vec3::Y);
    }
    for mut at in &mut disc {
        at.translation = Vec3::new(6.5, 0.0, 6.0) + sky.sun * DOME * 0.95;
    }
    let air = Vec3::splat(0.012).lerp(Vec3::ONE.lerp(Vec3::new(1.15, 0.62, 0.42), sky.dusk), sky.day);
    if let Some(mut m) = materials.get_mut(&kit.sky) {
        m.base_color = Color::linear_rgb(air.x * 1.15, air.y * 1.15, air.z * 1.25);
    }
    if let Some(mut m) = materials.get_mut(&kit.sun) {
        let c = colour * if sky.day > 0.05 { 30.0 } else { 1.2 };
        m.base_color = Color::linear_rgb(c.x, c.y, c.z);
    }
    for (mut fill, mut fog) in &mut eyes {
        fill.intensity = mix(NIGHT_FILL, SKY_FILL, sky.day);
        fog.color = Color::linear_rgb(air.x * 0.66, air.y * 0.82, air.z * 0.98);
    }
}

/// The eye goes where the player is, and gets used to the light as eyes do.
fn look(time: Res<Time>, home: Res<Home>, game: Res<Game>, mut eyes: Query<(&mut Transform, &mut ColorGrading), With<Eye>>, mut used_to: Local<Option<(f32, Vec3)>>) {
    let p = &game.play;
    let Ok((mut at, mut grade)) = eyes.single_mut() else { return };
    let (eye, ahead) = (p.eye(), p.ahead());
    *at = Transform::from_translation(eye).looking_to(ahead, Vec3::Y);
    let day = Sky::at(p.hour()).day;
    let lit = Room::at(p.feet).is_some_and(|r| p.lamps.contains(&r));
    // How much brighter the picture has to be, in a photographer's steps.
    let indoors = -(0.3 + 0.7 * seen(&home.light, eye, ahead).clamp(0.0, 1.0).sqrt()).log2() * 0.8;
    let night = (1.0 - day) * if lit { 0.0 } else { 1.8 };
    let want = indoors + night;
    // Somewhere else all at once, as at a cut in the film, there is nothing to get used to.
    const LEAP: f32 = 1.5;
    let now = used_to.filter(|(_, from)| from.distance(eye) < LEAP).map_or(want, |(now, _)| now + (want - now) * (1.0 - (-1.6 * time.delta_secs()).exp()));
    *used_to = Some((now, eye));
    grade.global.exposure = now + game.settings.picture.brightness;
}

/// Spawns meshes under `root`, with the light of the place on them.
fn dress(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, light: &Light, at: Vec3, root: Entity, pile: Pile) -> Entity {
    let part = commands.spawn((Transform::default(), Visibility::Inherited, ChildOf(root))).id();
    for (look, mut shape) in pile {
        shape.lit(|p, n| dimmed(light, at + p, n));
        commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), ChildOf(part)));
    }
    part
}

/// Whether a plant has changed enough to be drawn again.
fn moved_on(was: &Option<(Species, f32, f32, bool)>, now: &Option<(Species, f32, f32, bool)>) -> bool {
    match (was, now) {
        (None, None) => false,
        (Some(a), Some(b)) => a.0 != b.0 || a.3 != b.3 || (a.1 - b.1).abs() > 0.0035 + b.1 * 0.004 || (a.2 - b.2).abs() > 0.035 || (b.1 >= 1.0) != (a.1 >= 1.0),
        _ => true,
    }
}

/// Every pot as it is now. Plants are drawn again a few in each frame, so that time can fly.
fn pots(mut commands: Commands, home: Res<Home>, mut game: ResMut<Game>, kit: Res<Kit>, folk: Res<Folk>, mut drawn: ResMut<Pots>, mut meshes: ResMut<Assets<Mesh>>, mut places: Query<&mut Transform>, mut turn: Local<usize>) {
    if std::mem::take(&mut game.fresh) {
        for (_, d) in drawn.0.drain() {
            commands.entity(d.root).despawn();
        }
    }
    let p = &game.play;
    // What is carried shows where it would stand, or before the player.
    let mine = p.carried.as_ref().map(|c| Pot { at: p.ghost.filter(|g| g.fits).map_or(p.eye() + p.ahead() * 0.75 - Vec3::Y * 0.35, |g| g.at), ..c.pot.clone() });
    // And what others carry is before them.
    let theirs = p.others.iter().filter_map(|o| Some(Pot { at: folk.0.get(&o.seat)?.before(), ..o.holds.clone()? }));
    let held: Vec<Pot> = mine.into_iter().chain(theirs).collect();
    let all: Vec<&Pot> = p.pots.iter().chain(&held).collect();
    drawn.0.retain(|id, d| {
        let there = all.iter().any(|pot| pot.id == *id);
        if !there {
            commands.entity(d.root).despawn();
        }
        there
    });
    const EACH_FRAME: usize = 2;
    let mut left = EACH_FRAME;
    let many = all.len().max(1);
    *turn = (*turn + 1) % many;
    // Begins with another one each time, so that none waits for ever.
    for i in 0..all.len() {
        let pot = all[(i + *turn) % many];
        let held = held.iter().any(|h| h.id == pot.id);
        let light = &home.light;
        let d = drawn.0.entry(pot.id).or_insert_with(|| {
            let root = commands.spawn((Transform::from_translation(pot.at), Visibility::Inherited)).id();
            dress(&mut commands, &mut meshes, &kit, light, pot.at, root, plants::pot(pot.kind));
            Drawn { root, soil: None, plant: None, was_soil: (0, 0), was_plant: None, at: pot.at }
        });
        if let Ok(mut at) = places.get_mut(d.root) {
            at.translation = pot.at;
        }
        // Set down somewhere else, it is lit by what there is there.
        let settled = !held && d.at != pot.at;
        if settled {
            d.at = pot.at;
            commands.entity(d.root).despawn();
            d.root = commands.spawn((Transform::from_translation(pot.at), Visibility::Inherited)).id();
            dress(&mut commands, &mut meshes, &kit, light, pot.at, d.root, plants::pot(pot.kind));
            (d.soil, d.plant, d.was_soil, d.was_plant) = (None, None, (0, 0), None);
        }
        let soil = ((pot.soil * 24.0).ceil() as i32, (pot.wet.min(1.0) * 12.0).round() as i32);
        if d.was_soil != soil {
            d.was_soil = soil;
            if let Some(old) = d.soil.take() {
                commands.entity(old).despawn();
            }
            if soil.0 > 0 {
                let pile = Pile::from([(Look::Soil, plants::soil(pot.kind, pot.soil, pot.wet, pot.id))]);
                d.soil = Some(dress(&mut commands, &mut meshes, &kit, light, d.at, d.root, pile));
            }
        }
        let now = pot.plant.as_ref().map(|x| (x.species, x.age, pot.wilt(), x.dead));
        if !moved_on(&d.was_plant, &now) || (left == 0 && d.was_plant.is_some() && now.is_some()) {
            continue;
        }
        left = left.saturating_sub(1);
        d.was_plant = now;
        if let Some(old) = d.plant.take() {
            commands.entity(old).despawn();
        }
        if let Some(x) = &pot.plant {
            let high = pot.kind.soil_height(pot.soil);
            let ground = |q: Vec3| crate::house::cast(&home.house.solids, d.at + q + Vec3::Y * 0.02, Vec3::NEG_Y, 3.0).map_or(-3.0, |h| h.at.y - d.at.y);
            let pile = plants::plant(&State { species: x.species, age: x.age, seed: x.seed, wilt: pot.wilt(), leggy: x.leggy, dead: x.dead, soil: high, rim: pot.kind.def().height, wide: pot.kind.inside(high), toward: pot.toward, ground: &ground });
            d.plant = Some(dress(&mut commands, &mut meshes, &kit, light, d.at, d.root, pile));
        }
    }
}

/// Somebody else in the house, as they are drawn: a little behind what is heard of them, so that
/// they walk and do not hop.
struct Figure {
    root: Entity,
    feet: Vec3,
    yaw: f32,
    pitch: f32,
    low: f32,
    /// How fast they go, and how far along in their stride.
    pace: f32,
    stride: f32,
}

impl Figure {
    fn ahead(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos())
    }

    /// Where they hold what they carry.
    fn before(&self) -> Vec3 {
        self.feet + self.ahead() * 0.42 + Vec3::Y * (0.92 - 0.4 * self.low)
    }
}

/// By their seats.
#[derive(Resource, Default)]
struct Folk(HashMap<u8, Figure>);

#[derive(Component)]
struct PieceOf(u8, Piece);
/// A tool in somebody's hand.
#[derive(Component)]
struct TheirTool(u8, Tool);

/// The others, walking about.
fn people(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    kit: Res<Kit>,
    mut folk: ResMut<Folk>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut places: Query<&mut Transform, Without<PieceOf>>,
    mut pieces: Query<(&PieceOf, &mut Transform)>,
    mut in_hand: Query<(&TheirTool, &mut Visibility)>,
) {
    let others = &game.play.others;
    folk.0.retain(|seat, f| {
        let there = others.iter().any(|o| o.seat == *seat);
        if !there {
            commands.entity(f.root).despawn();
        }
        there
    });
    let dt = time.delta_secs();
    let soon = 1.0 - (-11.0 * dt).exp();
    for o in others {
        let b = &o.body;
        let f = folk.0.entry(o.seat).or_insert_with(|| {
            let root = commands.spawn((Transform::from_translation(b.feet), Visibility::Inherited)).id();
            // Clothes and skin take the light as walls do, a little under the open sky's.
            let shade = |shape: &mut Shape| shape.lit(|_, _| Vec3::splat(0.72));
            let mut hand = None;
            for which in Piece::ALL {
                let part = commands.spawn((PieceOf(o.seat, which), Transform::from_translation(which.at()), Visibility::Inherited, ChildOf(root))).id();
                for (look, mut shape) in folk::piece(which, o.seat) {
                    shade(&mut shape);
                    commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), ChildOf(part)));
                }
                if which == Piece::ArmRight {
                    hand = Some(part);
                }
            }
            for (InHand(tool, kind), pile) in tools() {
                // One packet of seeds is as good as another from afar.
                let Some(hand) = hand.filter(|_| kind == 0) else { continue };
                let held = commands.spawn((TheirTool(o.seat, tool), Transform::from_translation(folk::HAND + Vec3::new(0.0, -0.09, -0.05)).with_rotation(Quat::from_rotation_x(-0.6)), Visibility::Hidden, ChildOf(hand))).id();
                for (look, mut shape) in pile {
                    shade(&mut shape);
                    commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), ChildOf(held)));
                }
            }
            Figure { root, feet: b.feet, yaw: b.yaw, pitch: b.pitch, low: 0.0, pace: 0.0, stride: 0.0 }
        });
        // Out of reach of a walk, they are simply there.
        const LEAP: f32 = 2.5;
        let was = f.feet;
        f.feet = if was.distance(b.feet) > LEAP { b.feet } else { was + (b.feet - was) * soon };
        // The short way round.
        f.yaw += ((b.yaw - f.yaw + PI).rem_euclid(TAU) - PI) * soon;
        f.pitch += (b.pitch - f.pitch) * soon;
        f.low += (b.crouched as u8 as f32 - f.low) * soon;
        let pace = if dt > 0.0 { (was.distance(f.feet) / dt).min(4.0) } else { 0.0 };
        f.pace += (pace - f.pace) * soon;
        f.stride += f.pace * dt * 5.2;
        if let Ok(mut at) = places.get_mut(f.root) {
            *at = Transform::from_translation(f.feet).with_rotation(Quat::from_rotation_y(f.yaw));
        }
    }
    for (PieceOf(seat, which), mut at) in &mut pieces {
        let (Some(f), Some(o)) = (folk.0.get(seat), others.iter().find(|o| o.seat == *seat)) else { continue };
        // Down on the haunches: hips lower, knees out before, the back bent.
        let (swing, step, low) = (f.stride.sin(), (f.pace / 2.0).min(1.0), f.low);
        let mut place = which.at();
        let turn = match which {
            Piece::LegLeft => swing * 0.55 * step,
            Piece::LegRight => -swing * 0.55 * step,
            Piece::ArmLeft if o.holds.is_some() => 1.0,
            Piece::ArmRight if o.holds.is_some() => 1.0,
            Piece::ArmLeft => -swing * 0.45 * step,
            Piece::ArmRight if o.body.pours != Pours::Nothing => 1.25,
            Piece::ArmRight if o.body.tool != Tool::Hands => 0.55 + swing * 0.12 * step,
            Piece::ArmRight => swing * 0.45 * step,
            Piece::Trunk => -0.03 * step,
            Piece::Head => f.pitch * 0.6,
        };
        let leg = matches!(which, Piece::LegLeft | Piece::LegRight);
        place.y -= if leg { 0.38 } else { 0.42 } * low;
        let size = if leg { Vec3::new(1.0, 1.0 - 0.43 * low, 1.0) } else { Vec3::ONE };
        *at = Transform::from_translation(place).with_rotation(Quat::from_rotation_x(turn)).with_scale(size);
    }
    for (TheirTool(seat, tool), mut shown) in &mut in_hand {
        let yes = others.iter().any(|o| o.seat == *seat && o.body.tool == *tool && o.holds.is_none());
        shown.set_if_neq(if yes { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn ghosts(game: Res<Game>, kit: Res<Kit>, mut all: Query<(&GhostOf, &mut Transform, &mut Visibility, &Children)>, mut looks: Query<&mut MeshMaterial3d<StandardMaterial>>) {
    // What is carried is shown itself.
    let ghost = game.play.ghost.filter(|g| !game.paused && !(g.fits && game.play.carried.is_some()));
    for (of, mut at, mut shown, parts) in &mut all {
        let Some(g) = ghost.filter(|g| g.kind == of.0) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown.set_if_neq(Visibility::Inherited);
        at.translation = g.at;
        for part in parts.iter() {
            if let Ok(mut look) = looks.get_mut(part) {
                let want = &kit.ghosts[g.fits as usize];
                if look.0 != *want {
                    look.0 = want.clone();
                }
            }
        }
    }
}

/// The tool in the hand tips when it pours.
fn hand(time: Res<Time>, game: Res<Game>, mut tools: Query<(&InHand, &mut Transform, &mut Visibility)>, mut tipped: Local<f32>) {
    let p = &game.play;
    let want = if p.pours == Pours::Nothing { 0.0 } else { 1.0 };
    *tipped += (want - *tipped) * (1.0 - (-10.0 * time.delta_secs()).exp());
    let k = *tipped;
    for (tool, mut at, mut shown) in &mut tools {
        let mine = !game.paused && p.carried.is_none() && p.tool == tool.0 && (tool.0 != Tool::Seeds || tool.1 == p.seed_kind);
        shown.set_if_neq(if mine { Visibility::Inherited } else { Visibility::Hidden });
        if !mine {
            continue;
        }
        let shake = (time.elapsed_secs() * 9.0).sin() * 0.08 * k;
        *at = match tool.0 {
            Tool::Water => Transform::from_xyz(mix(0.25, 0.17, k), mix(-0.3, -0.2, k), mix(-0.52, -0.5, k)).with_rotation(Quat::from_rotation_y(mix(0.35, 0.2, k)) * Quat::from_rotation_x(-0.72 * k)),
            Tool::Soil => Transform::from_xyz(0.2, -0.29, -0.46).with_rotation(Quat::from_rotation_y(-0.25) * Quat::from_rotation_x(-0.95 - k * 0.35 + shake)),
            _ => Transform::from_xyz(0.2, -0.17, -0.42).with_rotation(Quat::from_rotation_y(-0.28) * Quat::from_rotation_x(-0.22)),
        };
    }
}

/// Drops and crumbs from the hand into the pot.
fn pour(mut commands: Commands, time: Res<Time>, game: Res<Game>, kit: Res<Kit>, mut meshes: ResMut<Assets<Mesh>>, mut falling: Query<(Entity, &mut Falling, &mut Transform)>, mut shapes: Local<Option<[Handle<Mesh>; 2]>>, mut dice: Local<Option<Dice>>) {
    const GRAVITY: f32 = 9.8;
    let dt = time.delta_secs();
    for (e, mut f, mut at) in &mut falling {
        f.left -= dt;
        if f.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        f.way.y -= GRAVITY * dt;
        at.translation += f.way * dt;
    }
    let p = &game.play;
    let (Some(pot), true) = (p.aimed(), matches!(p.pours, Pours::Water | Pours::Soil) && !game.paused) else { return };
    let water = p.pours == Pours::Water;
    let [drop, crumb] = shapes.get_or_insert_with(|| [(Look::Fruit, 1.8), (Look::Soil, 0.8)].map(|(_, long)| {
        let mut s = Shape::default();
        s.ball(Vec3::ZERO, 1.0, if long > 1.0 { Vec3::ONE } else { hex(0x4a3426) }, 8, long);
        meshes.add(mesh(s))
    }));
    let dice = dice.get_or_insert_with(|| Dice::new(31));
    let high = pot.kind.soil_height(pot.soil.max(0.05));
    let wide = pot.kind.inside(high) * 0.7;
    let hand = Transform::from_translation(p.eye()).looking_to(p.ahead(), Vec3::Y);
    for _ in 0..if water { 4 } else { 3 } {
        let (a, q) = (dice.roll() * std::f32::consts::TAU, dice.roll().sqrt() * wide);
        let to = pot.at + Vec3::new(a.cos() * q, high, a.sin() * q);
        let from = if water { hand.transform_point(Vec3::new(0.1 + (dice.roll() - 0.5) * 0.02, -0.13, -0.72)) } else { to + Vec3::new((dice.roll() - 0.5) * 0.03, 0.2, (dice.roll() - 0.5) * 0.03) };
        let left = if water { 0.34 } else { 0.2 };
        let way = (to - from) / left + Vec3::Y * GRAVITY * 0.5 * left;
        let size = if water { 0.0022 } else { 0.002 + dice.roll() * 0.004 };
        let look = if water { kit.drop.clone() } else { kit.looks[&Look::Soil].clone() };
        commands.spawn((Falling { way, left }, Mesh3d(if water { drop.clone() } else { crumb.clone() }), MeshMaterial3d(look), Transform::from_translation(from).with_scale(Vec3::splat(size)), NotShadowCaster));
    }
}

fn keep_smooth(game: Res<Game>, windows: Query<&Window, With<bevy::window::PrimaryWindow>>, mut share: ResMut<oz_engine::small::Share>) {
    let Ok(window) = windows.single() else { return };
    let p = &game.settings.picture;
    share.set_if_neq(oz_engine::small::Share { chosen: game.share_of((window.physical_width(), window.physical_height())), auto: p.smooth });
}

/// How much bright things shine beyond their edges.
const GLOW: f32 = 0.12;

/// The shade where things meet.
fn corners() -> ScreenSpaceAmbientOcclusion {
    ScreenSpaceAmbientOcclusion { quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Low, constant_object_thickness: 0.12, ..default() }
}

/// Settings of the picture, as they are changed.
fn picture(mut commands: Commands, game: Res<Game>, mut eyes: Query<(Entity, &mut Projection, &mut Bloom), With<Eye>>, mut maps: ResMut<DirectionalLightShadowMap>, mut last: Local<Option<crate::game::Look>>) {
    let now = game.settings.picture;
    if *last == Some(now) {
        return;
    }
    let was = last.replace(now);
    if maps.size != now.shadows.size() {
        maps.size = now.shadows.size();
    }
    for (e, mut lens, mut bloom) in &mut eyes {
        if let Projection::Perspective(lens) = &mut *lens {
            lens.fov = now.view.to_radians();
        }
        bloom.intensity = if now.glow { GLOW } else { 0.0 };
        let mut eye = commands.entity(e);
        if was.is_none_or(|w| w.corners != now.corners) {
            if now.corners { eye.insert(corners()); } else { eye.remove::<ScreenSpaceAmbientOcclusion>(); }
        }
        if was.is_none_or(|w| w.edges != now.edges) {
            if now.edges { eye.insert(Fxaa::default()); } else { eye.remove::<Fxaa>(); }
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Pots>()
        .init_resource::<Folk>()
        .insert_resource(GlobalAmbientLight::NONE)
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, build)
        .add_systems(Update, (picture, day, look, people, pots, ghosts, hand, pour).chain().after(Rules))
        .add_systems(Update, (keep_smooth, oz_engine::small::keep_pace.run_if(|game: Res<Game>| !game.paused)).chain());
}
