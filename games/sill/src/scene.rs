//! The picture: the house and its garden, sun and lamps, every pot, what is in the hand, and
//! the eye that sees it. The other people in it are in `scene/people.rs`.

mod packets;
mod mirror;
mod birds;
mod people;
mod ready;
mod things;
mod weather;
mod spigot;
mod water;
mod seat;
mod spray;
mod swarm;
mod stores;
mod fittings;

use crate::settings::Occlusion;
use bevy::tasks::{AsyncComputeTaskPool, Task, futures::check_ready};
use crate::{plants::Medium, young::{Gear, looks}};
use crate::{
    cans::CanKind,
    ails::{self, Ail, Cure},
    foods::Food,
    soils::Earth,
    game::{Game, Home, Rules},
    grain,
    house::{Room, Site, Tap},
    light::{Light, Sky},
    plants::{self, Pile, PotKind, Species, Support},
    play::{Deed, Pot, Pours, Tool, seen},
    shape::{Cut, Dice, Look, Shape, hex, mix, smooth},
};
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    mesh::{AttributeQuantization, MeshAttributeCompressionFlags, MeshCompressionArgs},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver},
    pbr::{DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    platform::collections::{HashMap, HashSet},
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        mesh::{Indices, PrimitiveTopology},
        view::{ColorGrading, Tonemapping},
    },
};

pub use birds::Flock;
pub use things::picture_of;
use people::Folk;
use std::f32::consts::{PI, TAU};

/// Illuminance of the noon sun, and what the sky gives.
use stores::{Idle, InUse};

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
    clouds: Handle<StandardMaterial>,
    sun: Handle<StandardMaterial>,
    drop: Handle<StandardMaterial>,
    /// What hangs in the air for a moment.
    mist: Handle<StandardMaterial>,
    /// Rain, flakes and leaves in the wind (`scene/weather.rs`).
    falls: Handle<StandardMaterial>,
    /// Flames add their light to what is behind them, and so need no order among themselves.
    flame: Handle<StandardMaterial>,
    /// What is printed on the packets of seeds, by their kinds, and on what shape.
    labels: Vec<Handle<StandardMaterial>>,
    label: Handle<Mesh>,
    names: Vec<Handle<Mesh>>,
    /// Grow lights, on and off, and the computer's screen.
    grow: Handle<StandardMaterial>,
    grow_off: Handle<StandardMaterial>,
    screen: Handle<StandardMaterial>,
    /// What things in a book are shown before.
    ground: Handle<StandardMaterial>,
}

impl Kit {
    /// Every one of them. (Taken apart, so that a new one cannot be forgotten.)
    fn all(&self) -> impl Iterator<Item = &Handle<StandardMaterial>> {
        let Self { looks, ghosts, bulb, sky, clouds, sun, drop, mist, flame, labels, label: _, names: _, grow, grow_off, screen, ground, falls } = self;
        looks.values().chain(ghosts).chain(labels.first()).chain([bulb, sky, clouds, sun, drop, mist, flame, grow, grow_off, screen, ground, falls])
    }
}

#[derive(Component)]
struct Sun;
#[derive(Component)]
struct SunDisc;
#[derive(Component)]
struct SkyDome;
/// The map one is in: the house and all that stands in and around it hangs from one root. The others are not there at all,
/// neither seen nor in memory, until one goes there.
#[derive(Resource)]
struct Places {
    /// None before the first one is built.
    site: Option<Site>,
    root: Entity,
}

impl Places {
    /// To be a part of the map.
    fn here(&self) -> ChildOf {
        ChildOf(self.root)
    }

    fn is(&self, site: Site) -> bool {
        self.site == Some(site)
    }

    /// Whether a place is on it.
    fn holds(&self, p: Vec3) -> bool {
        self.is(Site::at(p))
    }
}
/// The windows of the city that are lit, which are seen after dark.
#[derive(Component)]
struct Evening;

/// A lamp's light or its bulb.
#[derive(Component)]
struct LampOf(Room);
#[derive(Component)]
pub struct Eye;
/// Where a pot would stand.
#[derive(Component)]
struct GhostOf(PotKind);
/// What a tool looks like in the hand; seeds have a packet for each kind.
#[derive(Component, Clone, Copy, PartialEq)]
struct InHand(Tool, usize);

/// The hose, among the cans.
const HOSE_KIND: usize = CanKind::Hose as usize;
/// The water that stands in the can.
#[derive(Component)]
struct Level;
/// The water that runs from a tap.
#[derive(Component)]
struct Stream;
/// A crumb or a drop on its way down.
#[derive(Component)]
struct Falling {
    way: Vec3,
    left: f32,
    /// How much it is drawn down, with a drop of water at 1, and how many times larger it is a second later.
    heavy: f32,
    spreads: f32,
}

impl Falling {
    fn drop(way: Vec3, left: f32) -> Self {
        Self { way, left, heavy: 1.0, spreads: 1.0 }
    }
}

/// A pot as it was last drawn.
struct Drawn {
    root: Entity,
    soil: Option<Entity>,
    plant: Option<Entity>,
    /// How it was turned when it was lit, and how it is turned on the way to where it should be.
    turn: f32,
    turning: f32,
    /// Soil, water and mixture it was drawn with, in steps.
    was_soil: (i32, i32, [i32; crate::soils::SOILS], i32),
    was_plant: Option<Looks>,
    /// The plant as it is going to be, while another thread is at it.
    next: Option<Task<Vec<(Look, Mesh, Seen)>>>,
    /// Where it stood: its light, and what hangs from it, depend on that.
    at: Vec3,
    /// What it can climb up there.
    on: Option<Support>,
    /// It has just come into sight, and what grows in it was not seen yet.
    new: bool,
}

#[derive(Resource, Default)]
struct Pots(HashMap<u32, Drawn>);

pub(crate) fn mesh(shape: Shape) -> Mesh {
    // (Only the graphics card needs it. Kept here as well, a house full of plants would fill the memory.)
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, shape.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, shape.nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shape.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, shape.tan)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shape.col)
        .with_inserted_indices(Indices::U32(shape.idx))
}

/// The same in half the memory, for all there can be any number of: pots, plants and furniture.
fn packed(shape: Shape) -> Mesh {
    // (Colours keep more steps than a screen has: in eight bits dark leaves get patches.)
    // (Places stay whole: Bevy 0.20.1 forgets how large a mesh with packed ones is once it is on the graphics card alone,
    // and then draws nothing.)
    let packs = MeshAttributeCompressionFlags::all() - MeshAttributeCompressionFlags::COMPRESS_POSITION;
    let small = MeshCompressionArgs { compress_attributes: packs, quantize_attributes: vec![(Mesh::ATTRIBUTE_COLOR.id, AttributeQuantization::Float16)].into(), ..MeshCompressionArgs::regular() };
    mesh(shape).compressed_mesh(&small).unwrap_or_else(|(whole, _)| whole)
}

/// What the light of a day does to a colour there: far from the windows it is dimmer, and tinted by
/// what the light came by way of. The sun itself, and the lamps, are the engine's.
fn dimmed(light: &Light, p: Vec3, n: Vec3) -> Vec3 {
    let falls = light.falls(p, n);
    let level = falls.dot(Vec3::new(0.3, 0.55, 0.15)).max(1e-4);
    let tint = (falls / level).lerp(Vec3::ONE, 0.6);
    tint * level.sqrt().clamp(0.2, 1.05)
}

fn build(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let looks: HashMap<Look, Handle<StandardMaterial>> = Look::ALL.into_iter().map(|l| (l, materials.add(grain::material(l, &mut images)))).collect();
    let ghost = |c: Color| StandardMaterial { base_color: c, unlit: true, alpha_mode: AlphaMode::Blend, ..default() };
    let bright = |c: Vec3| StandardMaterial { base_color: Color::linear_rgb(c.x, c.y, c.z), unlit: true, cull_mode: None, fog_enabled: false, ..default() };
    let kit = Kit {
        ghosts: [materials.add(ghost(Color::srgba(0.95, 0.35, 0.25, 0.4))), materials.add(ghost(Color::srgba(0.65, 0.95, 0.5, 0.45)))],
        bulb: materials.add(bright(Vec3::new(9.0, 6.2, 3.6))),
        sky: materials.add(bright(Vec3::ONE)),
        clouds: materials.add(StandardMaterial { alpha_mode: AlphaMode::Blend, ..bright(Vec3::ONE) }),
        sun: materials.add(bright(Vec3::new(30.0, 27.0, 20.0))),
        grow: materials.add(bright(Vec3::new(5.2, 3.4, 4.9))),
        grow_off: materials.add(StandardMaterial { base_color: Color::srgb(0.85, 0.83, 0.88), perceptual_roughness: 0.35, ..default() }),
        screen: materials.add(bright(Vec3::splat(1.5))),
        ground: materials.add(bright(Vec3::new(0.020, 0.019, 0.014))),
        drop: materials.add(StandardMaterial { base_color: Color::srgba(0.8, 0.9, 0.95, 0.7), perceptual_roughness: 0.05, alpha_mode: AlphaMode::Blend, ..default() }),
        mist: materials.add(StandardMaterial { base_color: Color::srgba(0.95, 0.98, 1.0, 0.14), perceptual_roughness: 1.0, reflectance: 0.0, alpha_mode: AlphaMode::Blend, ..default() }),
        falls: materials.add(StandardMaterial { base_color: Color::srgba(0.8, 0.85, 0.9, 0.35), unlit: true, cull_mode: None, alpha_mode: AlphaMode::Blend, ..default() }),
        flame: materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, fog_enabled: false, alpha_mode: AlphaMode::Add, ..default() }),
        labels: packets::labels(&mut materials),
        label: meshes.add(Rectangle::new(packets::SIZE, packets::SIZE)),
        names: packets::names(&mut meshes),
        looks,
    };

    // The dome of the sky, and the sun on it.
    let mut dome = Shape::default();
    dome.ball(Vec3::ZERO, 1.0, Vec3::ONE, 128, 1.0);
    let clouds = dome.clone();
    for (p, c) in dome.pos.iter().zip(&mut dome.col) {
        let blue = grain::dome(Vec3::from_array(*p).normalize_or(Vec3::Y));
        *c = [blue.x, blue.y, blue.z, 1.0];
    }
    // (Clouds are a second one before it, which is seen through as long as there are none.)
    commands.spawn((SkyDome, Mesh3d(meshes.add(mesh(clouds))), MeshMaterial3d(kit.clouds.clone()), Transform::from_scale(Vec3::splat(DOME * 0.9)), NotShadowCaster, NotShadowReceiver));
    commands.spawn((SkyDome, Mesh3d(meshes.add(mesh(dome))), MeshMaterial3d(kit.sky.clone()), Transform::from_scale(Vec3::splat(DOME)), NotShadowCaster, NotShadowReceiver));
    let mut disc = Shape::default();
    disc.ball(Vec3::ZERO, 1.3, Vec3::ONE, 20, 1.0);
    commands.spawn((SunDisc, Mesh3d(meshes.add(mesh(disc))), MeshMaterial3d(kit.sun.clone()), Transform::default(), NotShadowCaster, NotShadowReceiver));
    commands.spawn((
        Sun,
        DirectionalLight { illuminance: SUN_LUX, shadow_maps_enabled: true, shadow_depth_bias: 0.02, shadow_normal_bias: 1.2, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 3, minimum_distance: 0.05, first_cascade_far_bound: 3.5, maximum_distance: 40.0, overlap_proportion: 0.2 }.build(),
        Transform::default(),
    ));

    for kind in PotKind::ALL.into_iter().chain(PotKind::ROOTED) {
        let root = commands.spawn((GhostOf(kind), Transform::default(), Visibility::Hidden)).id();
        // In a bed, a ring where the seed would go.
        let ring = || {
            let (wide, mut s) = (if kind == PotKind::Tree { kind.def().radius } else { 0.105 }, Shape::default());
            s.lathe(Vec3::ZERO, &[(wide - 0.025, 0.004), (wide - 0.025, 0.03), (wide, 0.03), (wide, 0.004)], Vec3::ONE, 48);
            Pile::from([(Look::Soil, s)])
        };
        outline(&mut commands, &mut meshes, &kit, root, if kind.in_earth() { ring() } else { plants::pot(kind) });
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
        corners(Occlusion::High).unwrap_or_default(),
        DistanceFog { color: Color::linear_rgb(0.66, 0.82, 0.98), falloff: FogFalloff::Linear { start: 22.0, end: 110.0 }, ..default() },
    )).id();
    for (held, pile) in tools() {
        let tool = held.0;
        let root = commands.spawn((held, Transform::default(), Visibility::Hidden, ChildOf(eye))).id();
        if tool == Tool::Water && held.1 != HOSE_KIND {
            commands.spawn((Level, Mesh3d(meshes.add(mesh(water_level()))), MeshMaterial3d(kit.looks[&Look::Glaze].clone()), Transform::default(), NotShadowCaster, ChildOf(root)));
        }
        shadowless(&mut commands, &mut meshes, &kit, root, pile);
        spray::trigger(&mut commands, &mut meshes, &kit, &held, None, root);
        packets::stick(&mut commands, &kit, &held, root);
    }
    things::make(&mut commands, &mut meshes, &kit, eye);
    stores::ghosts(&mut commands, &mut meshes, &kit);
    commands.spawn((Stream, Mesh3d(meshes.add(mesh(running()))), MeshMaterial3d(kit.drop.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster));
    commands.spawn(oz_engine::small::words(20));
    ready::rehearse(&mut commands, &mut meshes, &kit, eye);
    commands.insert_resource(kit);
    // (Nothing of a map yet: `maps` builds the one that is needed.)
    let root = commands.spawn_empty().id();
    commands.insert_resource(Places { site: None, root });
}

/// The walls of a house and all that always stands in it, and its roof.
fn walls(site: Site, home: &Home, kit: &Kit, meshes: &mut Assets<Mesh>) -> things::Parts {
    let h = &home.house;
    let (looks, roof) = match site {
        Site::Cabin => (&h.cabin.looks, &h.cabin.roof),
        Site::House => (&h.looks, &h.roof),
        Site::Apartment => (&h.flat.looks, &h.flat.roof),
    };
    let lit = looks.iter().map(|(look, shape)| {
        let mut shape = shape.clone();
        shape.lit(|p, n| dimmed(&home.light, p, n));
        (*look, shape)
    });
    lit.chain(roof.iter().map(|(look, shape)| (*look, shape.clone()))).map(|(look, shape)| (Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()))).collect()
}

/// Builds the map one comes to, and takes away the one that was left with all that stood in it. It is dark before the eyes
/// meanwhile.
#[allow(clippy::too_many_arguments)]
fn maps(mut commands: Commands, home: Res<Home>, game: Res<Game>, kit: Res<Kit>, mut places: ResMut<Places>, (mut drawn, mut fitted, mut ropes): (ResMut<Pots>, ResMut<stores::Fitted>, ResMut<water::Ropes>), mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let site = game.play.site();
    if places.is(site) {
        return;
    }
    commands.entity(places.root).despawn();
    // (They went with it.)
    drawn.0.clear();
    fitted.0.clear();
    ropes.0.clear();
    *places = Places { site: Some(site), root: commands.spawn((Transform::default(), Visibility::Inherited)).id() };
    let (places, h) = (&*places, &home.house);
    for part in walls(site, &home, &kit, &mut meshes) {
        commands.spawn((part, Transform::default(), places.here()));
    }
    let garden = match site {
        Site::Cabin => &h.cabin.garden,
        Site::House => &h.garden,
        Site::Apartment => &h.flat.garden,
    };
    for (look, shape) in garden {
        commands.spawn((Mesh3d(meshes.add(mesh(shape.clone()))), MeshMaterial3d(kit.looks[look].clone()), Transform::default(), places.here()));
    }
    if site == Site::Apartment {
        // (So far off that their shadows would fall on nothing that is looked at.)
        for (look, shape) in &h.city.houses {
            commands.spawn((Mesh3d(meshes.add(mesh(shape.clone()))), MeshMaterial3d(kit.looks[look].clone()), Transform::default(), places.here(), NotShadowCaster));
        }
        commands.spawn((Evening, Mesh3d(meshes.add(mesh(h.city.lit.clone()))), MeshMaterial3d(kit.screen.clone()), Transform::default(), Visibility::Hidden, places.here(), NotShadowCaster, NotShadowReceiver));
    }
    for (room, shape) in &h.bulbs {
        if room.lamp().is_some_and(|at| places.holds(at)) {
            commands.spawn((LampOf(*room), places.here(), Mesh3d(meshes.add(mesh(shape.clone()))), MeshMaterial3d(kit.bulb.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster, NotShadowReceiver));
        }
    }
    for room in Room::ALL {
        if let Some(at) = room.lamp().filter(|at| places.holds(*at)) {
            commands.spawn((LampOf(room), places.here(), PointLight { color: Color::srgb(1.0, 0.82, 0.62), intensity: LAMP_LUMENS, range: 9.0, radius: 0.06, shadow_maps_enabled: true, ..default() }, Transform::from_translation(at - Vec3::Y * 0.1), Visibility::Hidden));
        }
    }
    stores::screens(&mut commands, &mut meshes, &kit, &home, places);
    spigot::make(&mut commands, &mut meshes, &kit, &home, places);
    water::make(&mut commands, &mut meshes, &kit, &home, places);
    fittings::make(&mut commands, &mut meshes, &mut materials, &kit, &home, places);
}

/// The water that stands in a can.
fn water_level() -> Shape {
    let mut water = Shape::default();
    water.lathe(Vec3::ZERO, &[(0.071, 0.0), (0.0, 0.0)], Vec3::new(0.35, 0.5, 0.55), 32);
    water
}

/// How high it stands in one that is so full: from the bottom of the can to its shoulder.
fn stands(can: f32) -> f32 {
    const DEEP: [f32; 2] = [0.012, 0.128];
    mix(DEEP[0], DEEP[1], can)
}

/// What runs from a tap, a metre of it. It is as long as it has to be.
fn running() -> Shape {
    let mut run = Shape::default();
    run.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.0042, 0.0), (0.0055, 1.0), (0.0, 1.0)], Vec3::ONE, 12);
    run
}

/// Where that runs into a can that is so far down in the sink, and so full.
fn stream(tap: &Tap, sunk: f32, filling: bool, (can, size): (f32, f32), t: f32) -> Option<Transform> {
    // Only once the can is there to catch it.
    const THERE: f32 = 0.9;
    if !filling || sunk < THERE {
        return None;
    }
    let to = tap.stand.y + stands(can) * size;
    let quiver = 1.0 + (t * 31.0).sin() * 0.06;
    Some(Transform::from_xyz(tap.spout.x, to, tap.spout.z).with_scale(Vec3::new(quiver, tap.spout.y - to, quiver)))
}

/// The paper that the picture of a plant is printed on: its own colour, but so light that the plant is seen.
fn front(s: Species) -> Vec3 {
    hex(s.def().packet).lerp(Vec3::ONE, 0.55)
}

/// The can, the trowel and the packets.
fn tools() -> Vec<(InHand, Pile)> {
    let v = Vec3::new;
    let mut out = Vec::new();
    let steel = hex(0xb9bec0);
    out.extend(CanKind::ALL.into_iter().enumerate().map(|(i, k)| (InHand(Tool::Water, i), k.pile())));
    out.extend(Food::ALL.into_iter().enumerate().map(|(i, f)| (InHand(Tool::Food, i), f.pile())));
    out.extend(Cure::ALL.into_iter().enumerate().map(|(i, c)| (InHand(Tool::Care, i), if c.sprays() { c.package() } else { c.pile() })));

    let (mut handle, mut blade) = (Shape::default(), Shape::default());
    handle.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.012, 0.004), (0.015, 0.03), (0.011, 0.06), (0.014, 0.1), (0.01, 0.115), (0.0, 0.118)], hex(0x9c6b3e), 20);
    blade.tube(&[v(0.0, 0.115, 0.0), v(0.0, 0.135, 0.004), v(0.0, 0.155, 0.012)], 10, None, |_| 0.005, |_| steel);
    let scoop = Cut { droop: 0.12, fold: 0.45, pieces: 14, ..Cut::new(|t| if t < 0.55 { 1.0 } else { (1.0 - ((t - 0.55) / 0.45).powi(2)).max(0.0).sqrt() }) };
    // Seen from both sides.
    blade.leaf(v(0.0, 0.15, 0.012), std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 0.14, 0.036, scoop, |_, _| steel);
    blade.leaf(v(0.0, 0.15, 0.0135), -std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2, 0.14, 0.036, Cut { droop: -0.12, fold: -0.45, ..scoop }, |_, _| steel);
    for (kind, earth) in Earth::ALL.into_iter().enumerate() {
        let mut soil = Shape::default();
        for i in 0..16 {
            let k = i as f32;
            let colour = if i % 4 == 3 { earth.def().grain } else { earth.def().colour };
            soil.ball(v((k * 2.4).sin() * 0.018, 0.18 + k * 0.0052, 0.012 + (i % 3) as f32 * 0.008), 0.013, hex(colour) * 0.85, 8, 0.8);
        }
        out.push((InHand(Tool::Soil, kind), Pile::from([(Look::Wood, handle.clone()), (Look::Metal, blade.clone()), (Look::Soil, soil)])));
    }

    out.extend(Gear::ALL.into_iter().enumerate().map(|(i, g)| (InHand(Tool::Gear, i), g.pile())));
    out.push((InHand(Tool::Cuttings, 0), looks::sprig()));
    for (i, s) in Species::ALL.into_iter().enumerate() {
        let mut p = Shape::default();
        p.block(v(-0.042, -0.06, -0.004), v(0.042, 0.06, 0.004), hex(0xf0e6d0), 0.002, false);
        p.block(v(-0.036, -0.028, 0.0035), v(0.036, 0.05, 0.0052), front(s), 0.0, false);
        out.push((InHand(Tool::Seeds, i), Pile::from([(Look::Paint, p)])));
    }
    out
}

/// The hour that the sun is shown at, on its way to what the clock says. Its shadows glide: when a clock is put right
/// a little, as with every word from the host, they must not jump. A longer way, as after sleep, is gone at once.
fn sun_goes(shown: Option<f32>, clock: f32, dt: f32) -> f32 {
    const LEAP: f32 = 0.5;
    const CATCHES_UP: f32 = 3.0;
    let Some(shown) = shown else { return clock };
    let behind = (clock - shown + 12.0).rem_euclid(24.0) - 12.0;
    if behind.abs() > LEAP { clock } else { (shown + behind * (1.0 - (-CATCHES_UP * dt).exp())).rem_euclid(24.0) }
}

/// Sun, sky and lamps, by the clock.
fn day(
    time: Res<Time<Real>>,
    game: Res<Game>,
    kit: Res<Kit>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut disc: Query<&mut Transform, (With<SunDisc>, Without<Sun>, Without<SkyDome>)>,
    mut dome: Query<&mut Transform, (With<SkyDome>, Without<Sun>)>,
    mut lamps: Query<(&LampOf, &mut Visibility)>,
    mut evening: Query<&mut Visibility, (With<Evening>, Without<LampOf>)>,
    mut eyes: Query<(&mut EnvironmentMapLight, &mut DistanceFog), With<Eye>>,
    (mut last, mut shown_at): (Local<Option<(f32, Site, f32)>>, Local<Option<(f32, f32)>>),
) {
    let site = game.play.site();
    for (lamp, mut shown) in &mut lamps {
        shown.set_if_neq(visible(game.play.lamps.contains(&lamp.0)));
    }
    // The sun goes on with every frame: in steps, however small, one sees its shadows twitch.
    let hour = sun_goes(shown_at.map(|s| s.0), game.play.fine_hour(), time.delta_secs());
    let (weather, now) = (game.play.weather(), game.play.weather().kind.def());
    let (dims, thick) = (now.dims * weather.strong, now.thick * weather.strong);
    /// What the thickest clouds leave of the sun, and of the light of the sky.
    const SUN_LEFT: f32 = 0.06;
    const SKY_LEFT: f32 = 0.62;
    if *shown_at != Some((hour, dims)) {
        *shown_at = Some((hour, dims));
        let sky = Sky::at(hour);
        let strong = sky.sunlight.max_element();
        let colour = sky.sunlight / strong.max(1e-4);
        for (mut light, mut at) in &mut sun {
            light.color = Color::linear_rgb(colour.x, colour.y, colour.z);
            light.illuminance = SUN_LUX * strong / 6.2 * mix(1.0, SUN_LEFT, (dims * 1.3).min(1.0));
            *at = Transform::default().looking_to(-sky.sun, Vec3::Y);
        }
        for mut at in &mut disc {
            at.translation = site.middle() + sky.sun * DOME * 0.95;
        }
    }
    // The colours of the sky change so slowly that not every frame has to know.
    const OFTEN: f32 = 0.01;
    if last.is_some_and(|(l, there, air)| (l - hour).abs() < OFTEN && there == site && (air - dims - thick).abs() < OFTEN) {
        return;
    }
    *last = Some((hour, site, dims + thick));
    let sky = Sky::at(hour);
    /// As little daylight as this, and people turn their lamps on.
    const DUSK: f32 = 0.35;
    for mut shown in &mut evening {
        shown.set_if_neq(visible(sky.day * (1.0 - dims * 0.5) < DUSK));
    }
    let strong = sky.sunlight.max_element();
    let colour = sky.sunlight / strong.max(1e-4);
    for mut at in &mut disc {
        at.translation = site.middle() + sky.sun * DOME * 0.95;
    }
    for mut at in &mut dome {
        at.translation = site.middle();
    }
    let clouds = Vec3::new(0.66, 0.60, 0.56);
    let air = Vec3::splat(0.012).lerp(Vec3::ONE.lerp(Vec3::new(1.15, 0.62, 0.42), sky.dusk).lerp(clouds, dims), sky.day);
    if let Some(mut m) = materials.get_mut(&kit.sky) {
        m.base_color = Color::linear_rgb(air.x * 1.15, air.y * 1.15, air.z * 1.25);
    }
    if let Some(mut m) = materials.get_mut(&kit.clouds) {
        /// How little of the sky the thickest leave to be seen, and how light they are by day.
        const THICKEST: f32 = 0.97;
        const LIGHT: Vec3 = Vec3::new(0.80, 0.84, 0.90);
        let c = Vec3::splat(0.010).lerp(LIGHT * mix(1.0, 0.42, dims), sky.day);
        m.base_color = Color::linear_rgba(c.x, c.y, c.z, (dims * 1.45).min(1.0) * THICKEST);
    }
    if let Some(mut m) = materials.get_mut(&kit.sun) {
        let c = colour * if sky.day > 0.05 { 30.0 } else { 1.2 } * (1.0 - dims).powi(4);
        m.base_color = Color::linear_rgb(c.x, c.y, c.z);
    }
    for (mut fill, mut fog) in &mut eyes {
        fill.intensity = mix(NIGHT_FILL, SKY_FILL * mix(1.0, SKY_LEFT, dims), sky.day);
        // (Mist comes close.)
        fog.falloff = FogFalloff::Linear { start: mix(22.0, 1.5, thick), end: mix(110.0, 34.0, thick) };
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

/// Spawns meshes under `root`, with the light of the place on them, for something that is turned so.
#[allow(clippy::too_many_arguments)]
fn dress(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, light: &Light, at: Vec3, turn: f32, root: Entity, pile: Pile) -> Entity {
    put_on(commands, meshes, kit, 1.0, root, shaped(light, at, turn, pile, &[]))
}

/// From how many metres on plants are drawn more coarsely, and how large a cell then is in which corners are one: about
/// three points of a screen with 720 rows.
const AFAR: [(f32, f32); 3] = [(5.0, 0.014), (10.0, 0.03), (20.0, 0.06)];

/// From which step of [`AFAR`] on something is seen, and up to which; 0 is from close by.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Seen {
    from: usize,
    to: usize,
}

impl Seen {
    const ALWAYS: Seen = Seen { from: 0, to: AFAR.len() + 1 };

    /// In metres, on a screen with so many times the usual points.
    fn range(self, finer: f32) -> VisibilityRange {
        let metres = |step: usize| if step == 0 { 0.0 } else { AFAR.get(step - 1).map_or(f32::MAX, |x| x.0 * finer) };
        VisibilityRange::abrupt(metres(self.from), metres(self.to))
    }
}

/// How many times more points a metre has than on the screen that [`AFAR`] is for.
#[derive(Resource)]
struct Finer(f32);

/// Keeps to the window, and to how closely one looks.
fn finer(mut now: ResMut<Finer>, windows: Query<&Window, With<bevy::window::PrimaryWindow>>, game: Res<Game>, mut all: Query<(&Seen, &mut VisibilityRange)>) {
    /// Rows of the usual screen.
    const ROWS: f32 = 720.0;
    /// It goes in such steps, for the view widens gently and not every one of its frames matters.
    const STEP: f32 = 0.25;
    let Ok(window) = windows.single() else { return };
    let closer = (Game::NARROW.to_radians() * 0.5).tan() / (game.view.to_radians() * 0.5).tan();
    let wanted = ((window.physical_height() as f32 / ROWS * closer / STEP).round() * STEP).max(STEP);
    if !wanted.is_finite() || now.0 == wanted {
        return;
    }
    now.0 = wanted;
    for (seen, mut range) in &mut all {
        *range = seen.range(wanted);
    }
}

/// The most of the work for that, which another thread can do.
fn shaped(light: &Light, at: Vec3, turn: f32, pile: Pile, afar: &[(f32, f32)]) -> Vec<(Look, Mesh, Seen)> {
    let q = Quat::from_rotation_y(turn);
    let mut all = Vec::new();
    for (look, mut shape) in pile {
        shape.lit(|p, n| dimmed(light, at + q * p, q * n));
        // (Where a step saves too little, the one before it is seen there as well.)
        let mut from = 0;
        for (i, (_, cell)) in afar.iter().enumerate() {
            if let Some(less) = shape.coarser(*cell) {
                all.push((look, packed(std::mem::replace(&mut shape, less)), Seen { from, to: i + 1 }));
                from = i + 1;
            }
        }
        all.push((look, packed(shape), Seen { from, ..Seen::ALWAYS }));
    }
    all
}

fn put_on(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, finer: f32, root: Entity, all: Vec<(Look, Mesh, Seen)>) -> Entity {
    let part = commands.spawn((Transform::default(), Visibility::Inherited, ChildOf(root))).id();
    for (look, shape, seen) in all {
        let mut piece = commands.spawn((Mesh3d(meshes.add(shape)), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), ChildOf(part)));
        if seen != Seen::ALWAYS {
            piece.insert((seen, seen.range(finer)));
        }
        if look == Look::Glass {
            // (The sun comes through.)
            piece.insert(NotShadowCaster);
        }
    }
    part
}

/// Which plant it is, how old, how far it hangs, whether it is dead, and what is seen of what it has.
type Looks = (Species, f32, f32, bool, (Option<(Ail, u8)>, Option<Cure>), (i32, i32, u8));

/// Whether a plant has changed enough to be drawn again.
fn moved_on(was: &Option<Looks>, now: &Option<Looks>) -> bool {
    match (was, now) {
        (None, None) => false,
        (Some(a), Some(b)) => a.0 != b.0 || a.3 != b.3 || a.4 != b.4 || a.5 != b.5 || (a.1 - b.1).abs() > 0.0035 + b.1 * 0.004 || (a.2 - b.2).abs() > 0.035 || (b.1 >= 1.0) != (a.1 >= 1.0),
        _ => true,
    }
}

/// Every pot as it is now. Plants are drawn again a few in each frame, so that time can fly.
fn pots(
    mut commands: Commands,
    time: Res<Time>,
    home: Res<Home>,
    mut game: ResMut<Game>,
    kit: Res<Kit>,
    (folk, there, finer): (Res<Folk>, Res<Places>, Res<Finer>),
    mut drawn: ResMut<Pots>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut places: Query<&mut Transform>,
    mut turn: Local<usize>,
) {
    if std::mem::take(&mut game.fresh) {
        for (_, d) in drawn.0.drain() {
            commands.entity(d.root).despawn();
        }
    }
    /// Seconds of a frame that go to what was never drawn before, while it is dark on the way to another house. It stays
    /// dark until all of it is there.
    const FILLS: f32 = 0.03;
    let (begun, dark, mut waits) = (std::time::Instant::now(), game.play.asleep(), false);
    let p = &game.play;
    // What is carried shows where it would stand, or before the player.
    let mine = p.carried.as_ref().map(|c| Pot { at: p.ghost.filter(|g| g.fits && g.kind == c.pot.kind).map_or(p.eye() + p.ahead() * 0.75 - Vec3::Y * 0.35, |g| g.at), ..c.pot.clone() });
    // And what others carry is before them.
    let theirs = p.others.iter().filter_map(|o| Some(Pot { at: folk.0.get(&o.seat)?.before(), ..o.holds.clone()? }));
    let held: Vec<Pot> = mine.into_iter().chain(theirs).collect();
    // (What stands in the other houses grows there, and is drawn when one comes back.)
    let all: Vec<&Pot> = p.pots.iter().chain(&held).filter(|pot| there.holds(pot.at)).collect();
    let ids: HashSet<u32> = all.iter().map(|pot| pot.id).collect();
    drawn.0.retain(|id, d| {
        let there = ids.contains(id);
        if !there {
            commands.entity(d.root).despawn();
        }
        there
    });
    const EACH_FRAME: usize = 2;
    // (The trailer has time.)
    let hunted = game.play.chore.as_ref().filter(|c| matches!(c.work, crate::play::Work::Hunt(_))).map(|c| c.id);
    let mut left = if game.filmed { all.len() } else { EACH_FRAME };
    let many = all.len().max(1);
    *turn = (*turn + 1) % many;
    // Begins with another one each time, so that none waits for ever.
    for i in 0..all.len() {
        let pot = all[(i + *turn) % many];
        let held = held.iter().any(|h| h.id == pot.id);
        let light = &home.light;
        if dark && !drawn.0.contains_key(&pot.id) && begun.elapsed().as_secs_f32() > FILLS {
            waits = true;
            continue;
        }
        let d = drawn.0.entry(pot.id).or_insert_with(|| {
            let root = commands.spawn((Transform::from_translation(pot.at), Visibility::Inherited, there.here())).id();
            dress(&mut commands, &mut meshes, &kit, light, pot.at, pot.turn, root, plants::pot(pot.kind));
            Drawn { root, soil: None, plant: None, turn: pot.turn, turning: pot.turn, was_soil: Default::default(), was_plant: None, next: None, at: pot.at, on: None, new: true }
        });
        // A notch at a time, but not in jerks, and the short way round.
        d.turning += ((pot.turn - d.turning + PI).rem_euclid(TAU) - PI) * (1.0 - (-14.0 * time.delta_secs()).exp());
        // (Most stand still, and then nothing has to be worked out again for all that hangs on them.)
        if let Ok(mut at) = places.get_mut(d.root) {
            at.set_if_neq(Transform::from_translation(pot.at).with_rotation(Quat::from_rotation_y(d.turning)));
        }
        // Set down somewhere else, it is lit by what there is there.
        let settled = !held && (d.at != pot.at || d.turn != pot.turn);
        if settled {
            (d.at, d.turn) = (pot.at, pot.turn);
            commands.entity(d.root).despawn();
            d.root = commands.spawn((Transform::from_translation(pot.at).with_rotation(Quat::from_rotation_y(d.turning)), Visibility::Inherited, there.here())).id();
            dress(&mut commands, &mut meshes, &kit, light, pot.at, d.turn, d.root, plants::pot(pot.kind));
            (d.soil, d.plant, d.was_soil, d.was_plant, d.next) = (None, None, Default::default(), None, None);
        }
        let soil = ((pot.soil * 24.0).ceil() as i32, (pot.wet.min(1.0) * 12.0).round() as i32, pot.mix.soils().map(|x| (x * 20.0).round() as i32), (pot.mix.perlite * 50.0).round() as i32);
        if d.was_soil != soil {
            d.was_soil = soil;
            if let Some(old) = d.soil.take() {
                commands.entity(old).despawn();
            }
            if soil.0 > 0 {
                let pile = looks::filling(pot.kind, pot.soil, pot.wet, pot.mix, pot.id);
                d.soil = Some(dress(&mut commands, &mut meshes, &kit, light, d.at, d.turn, d.root, pile));
            }
        }
        // (While somebody is after its pests, those run about: `swarm.rs`.)
        let bare = (hunted == Some(pot.id)).then(|| {
            let mut pot = pot.clone();
            if let Some(x) = &mut pot.plant {
                x.sick = None;
            }
            pot
        });
        let pot = bare.as_ref().unwrap_or(pot);
        let now = pot.plant.as_ref().map(|x| (x.species, x.age, pot.wilt() + pot.brown(), x.dead, ails::step(x.sick, x.guard), (((x.over * 5.0) as i32) * 8 + (x.weeds * 4.0) as i32, x.young.map_or(0, |y| (y.far * 5.0) as i32), x.young.map_or(0, |y| y.left))));
        // What climbs looks about for something to climb, one of them in each frame: whatever stands there may be moved.
        if !held && (i == 0 || d.was_plant.is_none()) && pot.kind.medium() == Medium::Soil && pot.plant.as_ref().is_some_and(|x| x.species.climbs()) {
            let on = Support::near(home.house.solids.iter().chain(p.built.iter().map(|b| &b.1)), d.at, d.turn, pot.kind.soil_height(pot.soil));
            if d.on != on {
                (d.on, d.was_plant) = (on, None);
            }
        }
        // (What is planted in it later is there at once.)
        d.new &= now.is_some();
        // What was begun is finished first. Until then one sees the plant as it was.
        let ready = match &mut d.next {
            Some(task) => match check_ready(task) {
                Some(all) => Some(all),
                None if now.is_some() => continue,
                None => None,
            },
            None => None,
        };
        if ready.is_some() || now.is_none() {
            d.next = None;
        }
        if ready.is_none() {
            if !moved_on(&d.was_plant, &now) || (left == 0 && d.was_plant.is_some() && now.is_some()) {
                continue;
            }
            left = left.saturating_sub(1);
            d.was_plant = now;
            // One that changes is shaped beside the game, which goes on meanwhile: a plant that gets up again after it
            // was watered is shaped two dozen times within a second. (Pictures and films wait for nothing.)
            // So is one that was never seen before, as they all are after a house was loaded. (One that is only put down
            // somewhere else is there at once.)
            if (d.plant.is_some() || d.new && !held) && !dark && !game.filmed && let Some(plant) = pot.plant.clone() {
                let (home, pot, at, turn, on) = (Home::clone(&home), pot.clone(), d.at, d.turn, d.on);
                d.next = Some(AsyncComputeTaskPool::get().spawn(async move { shaped(&home.light, at, turn, looks::grown_in(&pot, &plant, at, turn, &home.house, on), &AFAR) }));
                continue;
            }
        }
        if let Some(old) = d.plant.take() {
            commands.entity(old).despawn();
        }
        if let Some(x) = &pot.plant {
            let swarm = x.sick.filter(|s| s.ail == Ail::Gnats).map_or(0, |s| (ails::GNATS as f32 * s.much).ceil() as usize);
            let high = pot.kind.soil_height(pot.soil);
            let all = ready.unwrap_or_else(|| shaped(light, d.at, d.turn, looks::grown_in(pot, x, d.at, d.turn, &home.house, d.on), &AFAR));
            d.new = false;
            d.plant = Some(put_on(&mut commands, &mut meshes, &kit, finer.0, d.root, all));
            if let (Some(under), 1..) = (d.plant, swarm) {
                let body = meshes.add(mesh(ails::gnat()));
                for i in 0..swarm {
                    commands.spawn((Gnat { i, high, wide: pot.kind.inside(high) }, Mesh3d(body.clone()), MeshMaterial3d(kit.looks[&Look::Fruit].clone()), Transform::default(), ChildOf(under), NotShadowCaster));
                }
            }
        }
    }
    game.play.settles = waits;
}

/// One of the gnats over a pot: which, and how high and wide the soil is.
#[derive(Component)]
struct Gnat {
    i: usize,
    high: f32,
    wide: f32,
}

fn gnats(time: Res<Time>, game: Res<Game>, mut all: Query<(&Gnat, &mut Transform)>, mut t: Local<f32>) {
    // (They hang still in the air while the time of the house does.)
    if !game.waits() {
        *t += time.delta_secs();
    }
    for (g, mut at) in &mut all {
        at.translation = Vec3::Y * g.high + ails::flies(g.i, *t, g.wide);
    }
}

fn ghosts(game: Res<Game>, kit: Res<Kit>, mut all: Query<(&GhostOf, &mut Transform, &mut Visibility, &Children)>, mut looks: Query<&mut MeshMaterial3d<StandardMaterial>>) {
    // What is carried is shown itself.
    let ghost = game.play.ghost.filter(|g| game.hands_free() && !(g.fits && game.play.carried.as_ref().is_some_and(|c| c.pot.kind == g.kind)));
    for (of, mut at, mut shown, parts) in &mut all {
        let Some(g) = ghost.filter(|g| g.kind == of.0) else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown.set_if_neq(Visibility::Inherited);
        *at = Transform::from_translation(g.at).with_rotation(Quat::from_rotation_y(g.turn));
        tint(&kit, g.fits, parts, &mut looks);
    }
}

/// The meshes of something that is before the eye, not in the house: they throw no shadow.
fn shadowless(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, root: Entity, pile: Pile) {
    for (look, shape) in pile {
        commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.looks[&look].clone()), Transform::default(), NotShadowCaster, ChildOf(root)));
    }
}

/// The same, as clear as glass, to show where it would go.
fn outline(commands: &mut Commands, meshes: &mut Assets<Mesh>, kit: &Kit, root: Entity, pile: Pile) {
    for shape in pile.into_values() {
        commands.spawn((Mesh3d(meshes.add(mesh(shape))), MeshMaterial3d(kit.ghosts[1].clone()), Transform::default(), NotShadowCaster, NotShadowReceiver, ChildOf(root)));
    }
}

/// For what is only there at times.
pub fn visible(yes: bool) -> Visibility {
    if yes { Visibility::Inherited } else { Visibility::Hidden }
}

/// Green if it fits there, and red if not.
fn tint(kit: &Kit, fits: bool, parts: &Children, looks: &mut Query<&mut MeshMaterial3d<StandardMaterial>>) {
    let want = &kit.ghosts[fits as usize];
    for part in parts.iter() {
        if let Ok(mut look) = looks.get_mut(part)
            && look.0 != *want
        {
            look.0 = want.clone();
        }
    }
}

/// Where a tool is held, and how it tips when it pours (`k`).
fn grip(tool: Tool, k: f32, shake: f32) -> Transform {
    match tool {
        Tool::Water => Transform::from_xyz(mix(0.25, 0.17, k), mix(-0.3, -0.2, k), mix(-0.52, -0.5, k)).with_rotation(Quat::from_rotation_y(mix(0.35, 0.2, k)) * Quat::from_rotation_x(-0.72 * k)),
        Tool::Soil => Transform::from_xyz(0.2, -0.29, -0.46).with_rotation(Quat::from_rotation_y(-0.25) * Quat::from_rotation_x(-0.95 - k * 0.35 + shake)),
        Tool::Food | Tool::Care => Transform::from_xyz(0.27, -0.33, -0.58).with_rotation(Quat::from_rotation_y(-0.28)),
        _ => Transform::from_xyz(0.2, -0.17, -0.42).with_rotation(Quat::from_rotation_y(-0.28) * Quat::from_rotation_x(-0.22)),
    }
}

/// How the shovel and the rake are held before the eye: their points away from the player and a little down. One dig
/// goes into the earth and comes up again; the rake is put out, and drawn back.
fn digs(deed: Deed, since: f32) -> Transform {
    let (dig, stroke) = match deed {
        Deed::Rake => (0.0, Deed::strokes(since)),
        _ => (Deed::reach(since), 0.0),
    };
    let rest = Vec3::new(0.19, -0.125, -0.42);
    let at = rest + Vec3::new(-0.06, -0.05, -0.15) * dig + Vec3::new(-0.07, -0.03, -0.2) * stroke;
    let tip = Gear::POINTS - 0.5 * dig + 0.12 * stroke;
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(0.05) * Quat::from_rotation_x(tip))
}

/// How much nearer to the eye than an arm is long the tools are drawn, and so much smaller. With it the longest of them
/// is not farther away than the nearest wall can be.
const CLOSE: f32 = 0.27;

/// How far a package is tipped to be shaken out, in radians.
const SHAKES_OUT: f32 = -1.9;

/// How far a movement of the hand has come.
#[derive(Default)]
struct Reach {
    /// The tool is tipped to pour.
    tipped: f32,
    /// The can stands in the sink, and in which.
    sunk: f32,
    tap: Option<Tap>,
}

/// The tool in the hand: it tips when it pours, and the can goes into the sink to be filled.
fn hand(
    time: Res<Time>,
    home: Res<Home>,
    game: Res<Game>,
    mut tools: Query<(&InHand, &mut Transform, &mut Visibility), (Without<Level>, Without<Stream>)>,
    mut level: Query<&mut Transform, (With<Level>, Without<Stream>)>,
    mut streams: Query<(&mut Transform, &mut Visibility), With<Stream>>,
    mut reach: Local<Reach>,
) {
    let (p, dt) = (&game.play, time.delta_secs());
    let filling = p.pours == Pours::Tap && !game.paused;
    if filling {
        reach.tap = p.at_tap(&home.house).copied();
    }
    let goes = |now: f32, there: bool, fast: f32| now + (there as u8 as f32 - now) * (1.0 - (-fast * dt).exp());
    reach.tipped = goes(reach.tipped, matches!(p.pours, Pours::Water | Pours::Soil), 10.0);
    reach.sunk = goes(reach.sunk, filling, 7.0);
    let shake = (time.elapsed_secs() * 9.0).sin() * 0.08 * reach.tipped;
    let sunk = smooth(reach.sunk);
    for mut at in &mut level {
        at.translation.y = stands(p.can);
    }
    let own = InHand(p.tool, p.kind_in_hand());
    let size = CanKind::ALL[p.can_kind].def().size;
    for (tool, mut at, mut shown) in &mut tools {
        let mine = game.hands_free() && game.seat <= 0.0 && p.carried.is_none() && own == *tool;
        shown.set_if_neq(visible(mine));
        if !mine {
            continue;
        }
        if *tool == InHand(Tool::Water, HOSE_KIND) {
            *at = water::grip(reach.tipped);
            continue;
        }
        if tool.0 == Tool::Gear && Gear::ALL.get(tool.1).is_some_and(|g| g.digs()) {
            *at = digs(p.deed, p.since_deed);
        } else if spray::is_one(tool) {
            *at = spray::grip(p.deed, p.since_deed);
        } else {
            *at = grip(tool.0, reach.tipped, shake);
            // What is done in a moment is done with the hand.
            if matches!(tool.0, Tool::Food | Tool::Care) {
                at.rotation *= Quat::from_rotation_x(SHAKES_OUT * Deed::reach(p.since_deed));
            }
            at.translation += Vec3::new(-0.05, 0.02, -0.09) * Deed::reach(p.since_deed);
            if let (Tool::Water, Some(tap)) = (tool.0, reach.tap) {
                under(&mut at, &Transform::from_translation(p.eye()).looking_to(p.ahead(), Vec3::Y), &tap, sunk);
            }
            if tool.0 == Tool::Water {
                at.scale = Vec3::splat(size);
            }
        }
        // Smaller and nearer it looks just the same, and does not go into the wall that one stands before. (Under a tap
        // the can is where the tap is.)
        let near = mix(CLOSE, 1.0, if tool.0 == Tool::Water { sunk } else { 0.0 });
        at.translation *= near;
        at.scale *= near;
    }
    for (mut at, mut shown) in &mut streams {
        let runs = reach.tap.and_then(|tap| spigot::dry(&tap, &game, stream(&tap, sunk, filling, (p.can, size), time.elapsed_secs())));
        shown.set_if_neq(visible(runs.is_some()));
        if let Some(to) = runs {
            *at = to;
        }
    }
}

/// Moves a can from the hand of whoever stands at `own` to its place under a tap: over the edge of the
/// sink, not through it.
fn under(at: &mut Transform, own: &Transform, tap: &Tap, sunk: f32) {
    const LIFT: f32 = 0.16;
    let back = own.rotation.inverse();
    let there = back * (tap.stand + beside(tap) - own.translation);
    at.translation = at.translation.lerp(there, sunk) + back * Vec3::Y * LIFT * (sunk * std::f32::consts::PI).sin();
    at.rotation = at.rotation.slerp(back * Quat::from_rotation_y(tap.turn), sunk);
}

/// How far the can stands beside the water's way, so that its handle is not in it.
fn beside(tap: &Tap) -> Vec3 {
    const ASIDE: f32 = 0.02;
    Vec3::new(tap.spout.x - tap.stand.x, 0.0, tap.spout.z - tap.stand.z) + Vec3::new(tap.turn.cos(), 0.0, -tap.turn.sin()) * ASIDE
}

/// Drops and crumbs from the hand into the pot.
#[allow(clippy::too_many_arguments)]
fn pour(
    mut commands: Commands,
    time: Res<Time>,
    folk: Res<Folk>,
    game: Res<Game>,
    kit: Res<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut falling: Query<(Entity, &mut Falling, &mut Transform)>,
    mut shapes: Local<Option<(Handle<Mesh>, [Handle<Mesh>; Earth::ALL.len()])>>,
    mut dice: Local<Option<Dice>>,
) {
    const GRAVITY: f32 = 9.8;
    let dt = time.delta_secs();
    for (e, mut f, mut at) in &mut falling {
        f.left -= dt;
        if f.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        f.way.y -= GRAVITY * f.heavy * dt;
        at.translation += f.way * dt;
        at.scale *= f.spreads.powf(dt);
        // (Air stops what is light.)
        let slows = (-(1.0 - f.heavy) * 5.0 * dt).exp();
        f.way *= slows;
    }
    let p = &game.play;
    if game.waits() {
        return;
    }
    // From the player's own hand, and from everybody else's: what falls from where, into which pot.
    let hand = Transform::from_translation(p.eye()).looking_to(p.ahead(), Vec3::Y);
    let mine = p.aimed().filter(|_| !game.paused && !p.hosing()).map(|pot| (p.pours, p.soil_kind, hand.transform_point(Vec3::new(0.1, -0.13, -0.72)), pot));
    // (What flies out of a hose is in `scene/water.rs`.)
    let theirs = p.others.iter().filter(|o| !water::has_hose(&o.body)).filter_map(|o| {
        let near = |x: &&Pot| x.at.distance_squared(o.body.onto);
        Some((o.body.pours, o.body.kind as usize, folk.0.get(&o.seat)?.spout, p.pots.iter().min_by(|a, b| near(a).total_cmp(&near(b)))?))
    });
    let (drop, crumbs) = shapes.get_or_insert_with(|| {
        let mut ball = |colour: Vec3, long: f32| {
            let mut s = Shape::default();
            s.ball(Vec3::ZERO, 1.0, colour, 8, long);
            meshes.add(mesh(s))
        };
        (ball(Vec3::ONE, 1.8), Earth::ALL.map(|e| ball(hex(e.def().colour) * 0.85, 0.8)))
    });
    let dice = dice.get_or_insert_with(|| Dice::new(31));
    // Earth that a rake turns over, for as long as a stroke goes through it.
    let rakes = |deed: Deed, since: f32| deed == Deed::Rake && since < Deed::RAKES * 0.7 && !game.paused;
    let own = rakes(p.deed, p.since_deed).then_some(p.onto);
    for onto in own.into_iter().chain(p.others.iter().filter(|o| folk.0.get(&o.seat).is_some_and(|f| rakes(o.body.deed, f.since))).map(|o| o.body.onto)) {
        for _ in 0..3 {
            let (a, q) = (dice.roll() * TAU, dice.roll().sqrt() * 0.22);
            let from = onto + Vec3::new(a.cos() * q, 0.03, a.sin() * q);
            let way = Vec3::new(a.cos() * 0.5, 0.9 + dice.roll() * 1.1, a.sin() * 0.5);
            commands.spawn((Falling::drop(way, 0.3), Mesh3d(crumbs[0].clone()), MeshMaterial3d(kit.looks[&Look::Soil].clone()), Transform::from_translation(from).with_scale(Vec3::splat(0.003 + dice.roll() * 0.006)), NotShadowCaster));
        }
    }
    for (pours, kind, spout, pot) in mine.into_iter().chain(theirs) {
        let (water, many) = match pours {
            Pours::Water => (true, 4),
            Pours::Soil => (false, 3),
            _ => continue,
        };
        let high = pot.kind.soil_height(pot.soil.max(0.05));
        let wide = pot.kind.inside(high) * 0.7;
        for _ in 0..many {
            let (a, q) = (dice.roll() * TAU, dice.roll().sqrt() * wide);
            let to = pot.at + Vec3::new(a.cos() * q, high, a.sin() * q);
            let mut near = || (dice.roll() - 0.5) * 0.03;
            let from = if water { spout + hand.right() * near() } else { to + Vec3::new(near(), 0.2, near()) };
            let left = if water { 0.34 } else { 0.2 };
            let way = (to - from) / left + Vec3::Y * GRAVITY * 0.5 * left;
            let size = if water { 0.0022 } else { 0.002 + dice.roll() * 0.004 };
            let look = if water { kit.drop.clone() } else { kit.looks[&Look::Soil].clone() };
            commands.spawn((Falling::drop(way, left), Mesh3d(if water { drop.clone() } else { crumbs[kind.min(crumbs.len() - 1)].clone() }), MeshMaterial3d(look), Transform::from_translation(from).with_scale(Vec3::splat(size)), NotShadowCaster));
        }
    }
}

fn keep_smooth(game: Res<Game>, windows: Query<&Window, With<bevy::window::PrimaryWindow>>, mut share: ResMut<oz_engine::small::Share>) {
    let Ok(window) = windows.single() else { return };
    let p = &game.settings.picture;
    share.set_if_neq(oz_engine::small::Share { chosen: game.share_of((window.physical_width(), window.physical_height())), auto: p.smooth });
}

/// How wide the eye sees. It narrows gently when a book is opened, and widens again after.
fn widen(time: Res<Time>, mut game: ResMut<Game>, mut eyes: Query<&mut Projection, With<Eye>>) {
    /// The part of the way that is left after a second.
    const LEFT: f32 = 0.0002;
    const NEAR: f32 = 0.05;
    let wanted = game.view_wanted();
    // (At once where the picture changes anyhow, and while the slider is moved.)
    let off = if game.fresh || game.paused { 0.0 } else { (game.view - wanted) * LEFT.powf(time.delta_secs()) };
    let view = if off.abs() < NEAR { wanted } else { wanted + off };
    if game.view != view {
        game.view = view;
    }
    for mut lens in &mut eyes {
        if matches!(&*lens, Projection::Perspective(l) if l.fov != view.to_radians())
            && let Projection::Perspective(lens) = &mut *lens
        {
            lens.fov = view.to_radians();
        }
    }
}

/// How much bright things shine beyond their edges.
const GLOW: f32 = 0.12;

/// The shade where things meet.
fn corners(how: Occlusion) -> Option<ScreenSpaceAmbientOcclusion> {
    use ScreenSpaceAmbientOcclusionQualityLevel as Level;
    match how {
        Occlusion::Off => None,
        Occlusion::Low => Some(ScreenSpaceAmbientOcclusion { quality_level: Level::Low, constant_object_thickness: 0.12, ..default() }),
        Occlusion::High => Some(ScreenSpaceAmbientOcclusion { quality_level: Level::High, radius: 1.1, constant_object_thickness: 0.3 }),
    }
}

/// Settings of the picture, as they are changed.
fn picture(
    mut commands: Commands,
    game: Res<Game>,
    mut eyes: Query<(Entity, &mut Bloom), With<Eye>>,
    mut maps: ResMut<DirectionalLightShadowMap>,
    mut last: Local<Option<crate::settings::Look>>,
) {
    let now = &game.settings.picture;
    if last.as_ref() == Some(now) {
        return;
    }
    let was = last.replace(now.clone());
    if maps.size != now.shadows.size() {
        maps.size = now.shadows.size();
    }
    for (e, mut bloom) in &mut eyes {
        bloom.intensity = if now.glow { GLOW } else { 0.0 };
        let mut eye = commands.entity(e);
        if was.as_ref().is_none_or(|w| w.corners != now.corners) {
            match corners(now.corners) {
                Some(how) => eye.insert(how),
                None => eye.remove::<ScreenSpaceAmbientOcclusion>(),
            };
        }
        if was.as_ref().is_none_or(|w| w.edges != now.edges) {
            if now.edges { eye.insert(Fxaa::default()); } else { eye.remove::<Fxaa>(); }
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Pots>()
        .init_resource::<Folk>()
        .init_resource::<Flock>()
        .init_resource::<water::Ropes>()
        .init_resource::<stores::Fitted>()
        .insert_resource(Finer(1.0))
        .insert_resource(GlobalAmbientLight::NONE)
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, (build, weather::build).chain())
        .add_systems(Update, ((maps, picture, widen).chain(), day, look, seat::sit, stores::shelves, stores::parcels, stores::storage, stores::grow_lights, (fittings::shows, fittings::flames, fittings::waters, fittings::doors), people::people, (birds::fly, weather::fall), mirror::mirror, (pots, swarm::crawl), ghosts, stores::ghost, hand, (things::model, things::show).chain(), pour, spray::pull, (spray::mist, water::hoses, spigot::hang, water::spray, water::sprinklers, water::drippers).chain()).chain().after(Rules))
        .add_systems(Update, (ready::dismiss, gnats, packets::print, finer))
        .add_systems(Update, (keep_smooth, oz_engine::small::keep_pace.run_if(|game: Res<Game>| !game.paused)).chain());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::Plant;

    /// How long the two halves of drawing a plant take: the first is done beside the game.
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_plant_takes() {
        let home = crate::testing::home();
        let mut p = crate::play::Play::garden_house(&home.house, &home.light);
        let at = Vec3::new(10.6, 0.62, 0.5);
        let mut all: Vec<(u128, Species)> = Species::ALL.into_iter().map(|s| {
            let mut pot = p.fresh(PotKind::Terracotta, at);
            (pot.soil, pot.wet) = (1.0, 0.1);
            let x = Plant::new(s, 1.0, 3);
            pot.plant = Some(x.clone());
            let t = std::time::Instant::now();
            std::hint::black_box(shaped(&home.light, at, 0.0, looks::grown_in(&pot, &x, at, 0.0, &home.house, None), &AFAR));
            (t.elapsed().as_micros(), s)
        }).collect();
        all.sort_by_key(|x| std::cmp::Reverse(x.0));
        println!("SLOWEST {:?}, MIDDLE {:?}", &all[..6], all[all.len() / 2]);
    }

    /// From further off a plant is far fewer triangles, and still as large and of the same colour.
    #[test]
    fn plants_far_off_are_few_triangles() {
        let home = crate::testing::home();
        let mut p = crate::play::Play::garden_house(&home.house, &home.light);
        let at = Vec3::new(10.6, 0.62, 0.5);
        let mut sums = [0; AFAR.len() + 1];
        for s in Species::ALL {
            let mut pot = p.fresh(PotKind::Terracotta, at);
            (pot.soil, pot.wet) = (1.0, 0.7);
            let x = Plant::new(s, 1.0, 3);
            pot.plant = Some(x.clone());
            for (_, shape) in looks::grown_in(&pot, &x, at, 0.0, &home.house, None) {
                sums[0] += shape.idx.len() / 3;
                let mut finer = shape.idx.len() / 3;
                for (i, (_, cell)) in AFAR.into_iter().enumerate() {
                    let box_of = |s: &Shape| s.pos.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(Vec3::from_array(*p)), b.1.max(Vec3::from_array(*p))));
                    if let Some(less) = shape.coarser(cell) {
                        let (a, b) = (box_of(&shape), box_of(&less));
                        assert!(a.0.distance(b.0) < cell * 3.0 && a.1.distance(b.1) < cell * 3.0, "{s:?} {a:?} {b:?}");
                        finer = less.idx.len() / 3;
                    }
                    sums[i + 1] += finer;
                }
            }
        }
        println!("a plant has {:?} triangles, near and far", sums.map(|n| n / Species::ALL.len()));
        assert!(sums[1] * 2 < sums[0] && sums[2] * 5 < sums[0], "{sums:?}");
    }

    #[test]
    fn the_sun_glides() {
        const FRAME: f32 = 1.0 / 60.0;
        // An hour a minute, and a clock that is put right by two minutes now and then.
        let step = FRAME / 60.0;
        let (mut shown, mut clock) = (Some(9.0), 9.0);
        for frame in 1..3000 {
            clock += step + if frame % 300 == 0 { 2.0 / 60.0 } else { 0.0 };
            let next = sun_goes(shown, clock, FRAME);
            let moved = next - shown.unwrap_or_default();
            assert!(moved > 0.0 && moved < step * 9.0, "{frame}: {moved}");
            shown = Some(next);
        }
        // Not the long way round at midnight, and at once after a night's sleep.
        assert!(sun_goes(Some(23.95), 0.05, FRAME) > 23.95);
        assert_eq!(sun_goes(Some(22.0), 7.0, FRAME), 7.0);
    }

    /// Late in a long game a frame is less than the clock can tell apart.
    #[test]
    fn the_hour_goes_on_with_every_frame() {
        let home = crate::testing::home();
        let mut p = crate::play::Play::garden_house(&home.house, &home.light);
        p.time = 1000.4;
        for _ in 0..200 {
            let before = p.fine_hour();
            p.step(&crate::play::Wish::default(), &home.house, &home.light, 1.0 / 60.0);
            assert!((p.fine_hour() - before - 1.0 / 3600.0).abs() < 1e-4, "{} {before}", p.fine_hour());
        }
    }
}
