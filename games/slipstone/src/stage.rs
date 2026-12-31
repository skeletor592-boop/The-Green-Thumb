//! The level on show: builds everything you see from a [`Level`] and keeps its machines moving.
//! The race, the editor and the menus' backdrop all put their level here.

use crate::{
    geometry::{self, Patch},
    level::{Kind, Level, Piece, Skin, TINTS},
    look::{self, Look, color, look},
    physics::{BUMPER_HEIGHT, CRUMBLE_BACK, Course, Moving, saw_at, swing, POWER_BACK, World as CourseWorld, laser_on},
};
use bevy::{
    light::{CascadeShadowConfigBuilder, NotShadowCaster, NotShadowReceiver, Skybox},
    prelude::*,
    camera::visibility::RenderLayers,
};
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
    sync::Arc,
};

/// Seats get a layer each, for what only they see (their own gems, their own ghost).
pub fn all_layers() -> RenderLayers {
    RenderLayers::from_layers(&[0, 1, 2, 3, 4, 5])
}

pub const MAX_SEATS: usize = 4;

/// What one player has already picked up, so it can vanish for them alone.
#[derive(Clone, Default)]
pub struct Taken {
    pub gems: Vec<bool>,
    pub relic: bool,
    pub keys: u16,
    pub clocks: Vec<usize>,
    pub check: Option<usize>,
}

#[derive(Resource)]
pub struct Stage {
    pub course: Arc<Course>,
    pub world: CourseWorld,
    /// Seconds into the run, between ticks, for drawing.
    pub time: f32,
    pub taken: Vec<Taken>,
    /// Bump to rebuild what is on show.
    pub version: u32,
    /// Also draw what players never see: starts, warp ends, field outlines.
    pub editing: bool,
}

impl Stage {
    pub fn new(level: &Level) -> Self {
        Self { course: Arc::new(Course::new(level)), world: CourseWorld::default(), time: 0.0, taken: vec![Taken::default()], version: 0, editing: false }
    }

    pub fn show(&mut self, level: &Level, seats: usize, editing: bool) {
        self.course = Arc::new(Course::new(level));
        self.world = CourseWorld::default();
        self.time = 0.0;
        self.taken = vec![Taken { gems: vec![false; level.pieces.len()], ..default() }; seats];
        self.version += 1;
        self.editing = editing;
    }
}

#[derive(Component)]
pub struct SceneRoot;

/// Belongs to this world look; the sky, sun and scenery stay up between levels that share it.
#[derive(Component)]
pub struct Backdrop(u8, Vec3);

/// A box of a moving piece: which piece, which box.
#[derive(Component)]
pub struct Part(usize, usize);

/// A thing that moves by itself.
#[derive(Component, Clone, Copy)]
pub enum Alive {
    /// Turns, seconds per round, and bobs.
    Spin(f32),
    Turn(Vec3, f32),
    Pulse(f32),
    /// (piece, layer of the seat it is for)
    Gem(usize, usize),
    Relic(usize, usize),
    Clock(usize, usize),
    Power(usize),
    Beam(usize),
    Switch(usize),
    Check(usize),
    Goal,
    Spring(usize),
    /// The sheet of a trampoline.
    Sheet(usize),
    /// A saw's blade.
    Saw(usize),
    /// The ropes of a swing.
    Swing(usize),
    /// A key, until this seat has it.
    Key(usize, usize),
    Drift(f32, Vec3),
}

#[derive(Resource, Default)]
pub struct Skies {
    ready: HashMap<u8, (Handle<Image>, Handle<Image>, Handle<Image>)>,
}

/// Meshes and materials everything shares.
#[derive(Resource)]
pub struct Kit {
    /// For sparks and snow, too small to be round.
    pub crumb: Handle<Mesh>,
    grain: bool,
    pub cube: Handle<Mesh>,
    pub ball: Handle<Mesh>,
    pub rough_ball: Handle<Mesh>,
    pub torus: Handle<Mesh>,
    pub thin_torus: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    /// The same with fewer sides, for what is small.
    twig: Handle<Mesh>,
    ring: Handle<Mesh>,
    thin_ring: Handle<Mesh>,
    /// The leaves of a round tree one metre high.
    pub crown: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub gem: Handle<Mesh>,
    pub plane: Handle<Mesh>,
    pub disc: Handle<Mesh>,
    pub star: Handle<Mesh>,
    pub arrows: Handle<StandardMaterial>,
    pub belt: Handle<StandardMaterial>,
    surfaces: HashMap<Skin, [Handle<Image>; 3]>,
    cache: HashMap<String, Handle<StandardMaterial>>,
    built: HashMap<(u8, Skin, u8), Handle<StandardMaterial>>,
    pub soft: Handle<Image>,
}

pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Skies>()
            .init_resource::<Sprung>()
            .insert_resource(Stage::new(&Level::default()))
            .add_systems(PreStartup, make_kit)
            // (What is new must be there before the engine looks for new things to draw, or it stumbles over them.)
            .add_systems(PostUpdate, (rebuild, (move_parts, move_models, animate, scroll).after(rebuild), dress_cameras).before(TransformSystems::Propagate).before(bevy::asset::AssetEventSystems));
    }
}

fn six_sided() -> Mesh {
    // A cut stone: table, belt and point.
    let mut p = Patch::new(Skin::Trim);
    const N: usize = 8;
    let ring = |r: f32, y: f32, i: usize| Vec3::new((i as f32 / N as f32 * TAU).cos() * r, y, -(i as f32 / N as f32 * TAU).sin() * r);
    for i in 0..N {
        for (r0, y0, r1, y1) in [(0.0, -0.42, 0.36, 0.08), (0.36, 0.08, 0.23, 0.27), (0.23, 0.27, 0.0, 0.27)] {
            let c = [ring(r0, y0, i), ring(r0, y0, i + 1), ring(r1, y1, i + 1), ring(r1, y1, i)];
            let n = (c[2] - c[0]).cross(c[3] - c[1]).normalize();
            p.quad(c.map(|v| (v, n, Vec2::new(v.x, v.z))));
        }
    }
    p.mesh()
}

fn star() -> Mesh {
    let mut p = Patch::new(Skin::Trim);
    let at = |i: usize| {
        let r = if i % 2 == 0 { 0.42 } else { 0.18 };
        let a = i as f32 / 10.0 * TAU + FRAC_PI_2;
        Vec3::new(a.cos() * r, a.sin() * r, 0.0)
    };
    for i in 0..10 {
        for side in [1.0, -1.0] {
            let (a, b) = if side > 0.0 { (at(i), at(i + 1)) } else { (at(i + 1), at(i)) };
            let tip = Vec3::Z * 0.13 * side;
            let n = (a - tip).cross(b - tip).normalize();
            p.quad([(tip, n, Vec2::ZERO), (a, n, Vec2::X), (b, n, Vec2::Y), (tip, n, Vec2::ZERO)]);
        }
    }
    p.mesh()
}

/// A picture of arrows pointing up the texture, glowing on black.
fn arrows(n: usize, thin: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32);
            let t = (v - (u - 0.5).abs() * if thin { 0.5 } else { 0.9 } + 0.2).rem_euclid(1.0);
            let k = if thin { ((0.12 - (t - 0.5).abs()) * 20.0).clamp(0.0, 1.0) } else { ((0.22 - (t - 0.5).abs()) * 14.0).clamp(0.0, 1.0) * (0.35 + t) };
            let edge = ((0.5 - (u - 0.5).abs()) * 12.0).clamp(0.0, 1.0);
            let c = (k * edge * 255.0) as u8;
            out.extend([c, c, c, 255]);
        }
    }
    out
}

pub fn make_kit(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    use bevy::render::render_resource::TextureFormat;
    let surfaces = Skin::ALL
        .into_iter()
        .map(|skin| {
            let maps = look::surface_maps(skin);
            (skin, [images.add(maps.color), images.add(maps.normal), images.add(maps.rough)])
        })
        .collect();
    let mut soft = Vec::new();
    for y in 0..64 {
        for x in 0..64 {
            let r = Vec2::new(x as f32 - 31.5, y as f32 - 31.5).length() / 31.5;
            let k = (1.0 - r).clamp(0.0, 1.0);
            soft.extend([255, 255, 255, (k * k * (3.0 - 2.0 * k) * 255.0) as u8]);
        }
    }
    let soft = images.add(look::with_mips(soft, 64, TextureFormat::Rgba8UnormSrgb));
    let mut pad = |thin: bool, glow: Vec3| {
        let map = images.add(look::with_mips(arrows(128, thin), 128, TextureFormat::Rgba8UnormSrgb));
        materials.add(StandardMaterial { base_color: Color::linear_rgb(0.01, 0.01, 0.015), emissive: LinearRgba::rgb(glow.x, glow.y, glow.z), emissive_texture: Some(map), perceptual_roughness: 0.3, ..default() })
    };
    let (arrows, belt) = (pad(false, Vec3::new(9.0, 3.6, 0.5)), pad(true, Vec3::new(0.7, 0.75, 0.9)));
    commands.insert_resource(Kit {
        cube: meshes.add(Cuboid::from_length(1.0)),
        ball: meshes.add(Sphere::new(0.5).mesh().ico(4).unwrap()),
        rough_ball: meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
        torus: meshes.add(Torus { minor_radius: 0.09, major_radius: 1.0 }.mesh().minor_resolution(12).major_resolution(48)),
        thin_torus: meshes.add(Torus { minor_radius: 0.03, major_radius: 1.0 }.mesh().minor_resolution(6).major_resolution(48)),
        ring: meshes.add(Torus { minor_radius: 0.09, major_radius: 1.0 }.mesh().minor_resolution(6).major_resolution(30)),
        thin_ring: meshes.add(Torus { minor_radius: 0.03, major_radius: 1.0 }.mesh().minor_resolution(5).major_resolution(30)),
        crown: meshes.add(crate::scenery::crown().mesh()),
        cylinder: meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(32)),
        twig: meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(10)),
        cone: meshes.add(Cone { radius: 0.5, height: 1.0 }.mesh().resolution(10)),
        gem: meshes.add(six_sided()),
        plane: meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(0.5))),
        disc: meshes.add(Circle::new(0.5).mesh().resolution(40)),
        star: meshes.add(star()),
        arrows,
        belt,
        surfaces,
        cache: HashMap::new(),
        built: HashMap::new(),
        soft,
        grain: true,
        crumb: meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap()),
    });
}

impl Kit {
    /// With or without the fine relief of surfaces.
    pub fn set_grain(&mut self, materials: &mut Assets<StandardMaterial>, grain: bool) {
        if std::mem::replace(&mut self.grain, grain) == grain {
            return;
        }
        for ((_, skin, _), handle) in &self.built {
            if let (Some([_, normal, _]), Some(mut m), false) = (self.surfaces.get(skin), materials.get_mut(handle), *skin == Skin::Trim) {
                m.normal_map_texture = grain.then(|| normal.clone());
            }
        }
    }

    /// Whether this is a surface that may have grain, which needs more to its mesh than others.
    pub fn grained(&self, paint: &Handle<StandardMaterial>) -> bool {
        self.built.iter().any(|((_, skin, _), h)| h == paint && *skin != Skin::Trim)
    }

    fn cached(&mut self, materials: &mut Assets<StandardMaterial>, key: String, make: impl FnOnce() -> StandardMaterial) -> Handle<StandardMaterial> {
        self.cache.entry(key).or_insert_with(|| materials.add(make())).clone()
    }

    pub fn cached_public(&mut self, materials: &mut Assets<StandardMaterial>, key: &str, make: impl FnOnce() -> StandardMaterial) -> Handle<StandardMaterial> {
        self.cached(materials, key.into(), make)
    }

    /// Shines by itself.
    pub fn glow(&mut self, materials: &mut Assets<StandardMaterial>, c: Vec3, strength: f32) -> Handle<StandardMaterial> {
        self.cached(materials, format!("glow{c}{strength}"), || {
            let e = c * strength;
            StandardMaterial { base_color: color(c * 0.6), emissive: LinearRgba::rgb(e.x, e.y, e.z), perceptual_roughness: 0.4, ..default() }
        })
    }

    /// Seen through everything in front of it, for handles.
    pub fn on_top(&mut self, materials: &mut Assets<StandardMaterial>, c: Vec3) -> Handle<StandardMaterial> {
        self.cached(materials, format!("top{c}"), || StandardMaterial { base_color: color(c), unlit: true, fog_enabled: false, depth_bias: 1.0e8, ..default() })
    }

    pub fn paint(&mut self, materials: &mut Assets<StandardMaterial>, c: Vec3, metal: f32, rough: f32) -> Handle<StandardMaterial> {
        self.cached(materials, format!("paint{c}{metal}{rough}"), || StandardMaterial { base_color: color(c), metallic: metal, perceptual_roughness: rough, ..default() })
    }

    /// See-through and shining, for fields and curtains.
    pub fn veil(&mut self, materials: &mut Assets<StandardMaterial>, c: Vec3, alpha: f32) -> Handle<StandardMaterial> {
        self.cached(materials, format!("veil{c}{alpha}"), || StandardMaterial {
            base_color: Color::linear_rgba(c.x, c.y, c.z, alpha),
            emissive: LinearRgba::rgb(c.x * alpha * 2.0, c.y * alpha * 2.0, c.z * alpha * 2.0),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        })
    }

    /// What a surface is drawn with in a world.
    pub fn surface(&mut self, materials: &mut Assets<StandardMaterial>, world: u8, skin: Skin, tint: u8) -> Handle<StandardMaterial> {
        let l = look(world);
        let (surfaces, grain) = (&self.surfaces, self.grain);
        self.built
            .entry((world, skin, tint))
            .or_insert_with(|| {
                let paint = Vec3::from(TINTS[tint as usize].1);
                if skin == Skin::Trim {
                    let c = if tint == 0 { l.trim } else { paint } * l.trim_glow;
                    return materials.add(StandardMaterial { base_color: color(c * 0.05), emissive: LinearRgba::rgb(c.x, c.y, c.z), perceptual_roughness: 0.5, ..default() });
                }
                let [map, normal, rough] = &surfaces[&skin];
                let own = match skin {
                    Skin::Track => l.track,
                    Skin::Accent => l.accent,
                    Skin::Wall => l.wall,
                    Skin::Ice => Vec3::new(0.62, 0.84, 0.98),
                    Skin::Grip => Vec3::new(0.17, 0.17, 0.19),
                    Skin::Wood => Vec3::new(0.62, 0.36, 0.17),
                    Skin::Stone => Vec3::new(0.55, 0.52, 0.49),
                    Skin::Grass => Vec3::new(0.22, 0.56, 0.13),
                    Skin::Sand => Vec3::new(0.90, 0.70, 0.42),
                    Skin::Metal => Vec3::new(0.66, 0.69, 0.74),
                    Skin::Glass => Vec3::new(0.60, 0.88, 1.0),
                    Skin::Candy => Vec3::new(1.0, 0.24, 0.34),
                    Skin::Neon => Vec3::new(0.1, 0.8, 1.0),
                    Skin::Honey => Vec3::new(1.0, 0.56, 0.06),
                    _ => Vec3::new(0.95, 0.22, 0.42),
                };
                let base = match (tint, skin) {
                    (0, _) => own,
                    (_, Skin::Ice) => paint * 0.5 + 0.45,
                    _ => paint * 0.8,
                };
                let (metal, r) = match skin {
                    Skin::Ice => (0.1, 0.9),
                    Skin::Grip => (0.85, 0.8),
                    Skin::Bouncy => (0.0, 0.7),
                    Skin::Metal => (1.0, 0.8),
                    Skin::Wood | Skin::Stone | Skin::Grass | Skin::Sand => (0.0, 0.95),
                    Skin::Glass | Skin::Candy | Skin::Honey => (0.0, 0.6),
                    Skin::Neon => (0.3, 0.6),
                    _ => (l.metal, l.rough * 1.4),
                };
                let glow = match skin {
                    Skin::Ice => base * 0.06,
                    Skin::Honey => base * 0.12,
                    Skin::Neon => base * 5.0,
                    _ => Vec3::ZERO,
                };
                let clear = skin == Skin::Glass;
                materials.add(StandardMaterial {
                    base_color: if clear { color(base).with_alpha(0.34) } else { color(base) },
                    alpha_mode: if clear { AlphaMode::Blend } else { AlphaMode::Opaque },
                    emissive_texture: (skin == Skin::Neon).then(|| map.clone()),
                    base_color_texture: Some(map.clone()),
                    normal_map_texture: grain.then(|| normal.clone()),
                    metallic_roughness_texture: Some(rough.clone()),
                    metallic: metal,
                    perceptual_roughness: r,
                    reflectance: if matches!(skin, Skin::Ice | Skin::Glass | Skin::Honey | Skin::Candy) { 0.8 } else { 0.5 },
                    emissive: LinearRgba::rgb(glow.x, glow.y, glow.z),
                    ..default()
                })
            })
            .clone()
    }
}

/// Channel colors: a switch and its gates match.
pub fn channel(n: i16) -> Vec3 {
    if n == 0 { Vec3::new(0.95, 0.95, 1.0) } else { Vec3::from(TINTS[[1, 7, 3, 9, 5, 10, 2, 6, 8][(n - 1) as usize % 9]].1) }
}

pub fn power_color(n: i16) -> Vec3 {
    [Vec3::new(1.0, 0.45, 0.05), Vec3::new(0.25, 1.0, 0.35), Vec3::new(0.45, 0.65, 1.0), Vec3::new(0.75, 0.3, 1.0), Vec3::new(1.0, 0.15, 0.2), Vec3::new(1.0, 0.7, 0.05), Vec3::new(0.2, 0.95, 1.0)][n.clamp(0, 6) as usize]
}

/// Everything needed to put things on stage.
pub struct Builder<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub kit: &'a mut Kit,
    pub meshes: &'a mut Assets<Mesh>,
    pub materials: &'a mut Assets<StandardMaterial>,
    pub images: &'a mut Assets<Image>,
    pub root: Entity,
}

impl Builder<'_, '_, '_> {
    pub fn add(&mut self, mesh: &Handle<Mesh>, material: Handle<StandardMaterial>, at: Transform) -> Entity {
        let root = self.root;
        // Nobody can count the sides of a small thing.
        let (wide, kit) = (at.scale.x.abs().max(at.scale.z.abs()), &*self.kit);
        let mesh = if *mesh == kit.cylinder && wide < 0.4 {
            &kit.twig
        } else if *mesh == kit.torus && wide < 2.6 {
            &kit.ring
        } else if *mesh == kit.thin_torus && wide < 2.6 {
            &kit.thin_ring
        } else {
            mesh
        };
        self.commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material), at, ChildOf(root))).id()
    }

    pub fn glow(&mut self, c: Vec3, s: f32) -> Handle<StandardMaterial> {
        self.kit.glow(self.materials, c, s)
    }

    pub fn paint(&mut self, c: Vec3, metal: f32, rough: f32) -> Handle<StandardMaterial> {
        self.kit.paint(self.materials, c, metal, rough)
    }

    pub fn veil(&mut self, c: Vec3, a: f32) -> Handle<StandardMaterial> {
        self.kit.veil(self.materials, c, a)
    }

    pub fn light(&mut self, at: Vec3, c: Vec3, power: f32, range: f32) -> Entity {
        let root = self.root;
        self.commands.spawn((PointLight { color: color(c), intensity: power, range, radius: 0.2, shadow_maps_enabled: false, ..default() }, Transform::from_translation(at), all_layers(), ChildOf(root))).id()
    }

    pub fn holder(&mut self, at: Transform) -> Entity {
        let root = self.root;
        self.commands.spawn((at, Visibility::default(), ChildOf(root))).id()
    }

    /// Builds under another parent for a while.
    pub fn within(&mut self, parent: Entity, build: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.root, parent);
        build(self);
        self.root = before;
    }
}

pub fn size(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_scale(Vec3::new(x, y, z))
}

pub fn put(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x, y, z)
}

pub fn rebuild(
    mut commands: Commands,
    stage: Res<Stage>,
    mut kit: ResMut<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<SceneRoot>>,
    backdrops: Query<(Entity, &Backdrop)>,
    mut shown: Local<Option<u32>>,
) {
    if *shown == Some(stage.version) {
        return;
    }
    *shown = Some(stage.version);
    for root in &roots {
        commands.entity(root).despawn();
    }
    let level = &stage.course.level;
    let root = commands.spawn((SceneRoot, Transform::default(), Visibility::default())).id();
    // The course itself: one mesh per surface.
    let mut merged: HashMap<(Skin, u8), Patch> = HashMap::new();
    for piece in &level.pieces {
        for patch in geometry::build(piece) {
            merged.entry((patch.skin, patch.tint)).or_insert_with(|| Patch::new(patch.skin)).append(&patch);
        }
    }
    let mut b = Builder { commands: &mut commands, kit: &mut kit, meshes: &mut meshes, materials: &mut materials, images: &mut images, root };
    for ((skin, tint), patch) in merged {
        let mesh = b.meshes.add(patch.mesh());
        let material = b.kit.surface(b.materials, level.world, skin, tint);
        let e = b.add(&mesh, material, Transform::default());
        if skin == Skin::Trim {
            b.commands.entity(e).insert(NotShadowCaster);
        }
    }
    let mut lights = 0;
    for (index, piece) in level.pieces.iter().enumerate() {
        dress(&mut b, piece, index, &stage, &mut lights);
    }
    for (i, m) in stage.course.moving.iter().enumerate() {
        machine(&mut b, i, m.index, &m.piece, level.world);
    }
    let centre = stage.course.centre.with_y(stage.course.floor);
    // (While editing the course grows all the time; the scenery stays where it was.)
    let place = level.world + if stage.editing { 100 } else { 0 };
    if !backdrops.iter().any(|(_, w)| w.0 == place && (stage.editing || w.1 == centre)) {
        for (e, _) in &backdrops {
            commands.entity(e).despawn();
        }
        let root = commands.spawn((Backdrop(place, centre), Transform::default(), Visibility::default())).id();
        let mut b = Builder { commands: &mut commands, kit: &mut kit, meshes: &mut meshes, materials: &mut materials, images: &mut images, root };
        crate::scenery::backdrop(&mut b, &stage.course, stage.editing);
        let l = look(level.world);
        commands.spawn((
            DirectionalLight { color: color(l.sun), illuminance: l.lux, shadow_maps_enabled: true, shadow_depth_bias: 0.03, shadow_normal_bias: 1.4, ..default() },
            CascadeShadowConfigBuilder { num_cascades: 3, minimum_distance: 0.1, maximum_distance: 130.0, first_cascade_far_bound: 16.0, overlap_proportion: 0.2 }.build(),
            Transform::default().looking_to(-l.sun_dir, Vec3::Y),
            all_layers(),
            ChildOf(root),
        ));
    }
}

/// Sky, light from the sky, and fog on every 3D camera, matching the level.
fn dress_cameras(
    mut commands: Commands,
    stage: Res<Stage>,
    mut skies: ResMut<Skies>,
    mut images: ResMut<Assets<Image>>,
    cameras: Query<(Entity, Has<EnvironmentMapLight>, Has<Portrait>), With<Camera3d>>,
    mut last: Local<Option<u8>>,
) {
    let world = stage.course.level.world;
    let fresh = *last != Some(world);
    *last = Some(world);
    for (camera, lit, portrait) in &cameras {
        if lit && !fresh {
            continue;
        }
        let maps = skies.ready.entry(world).or_insert_with(|| {
            let maps = look::sky_maps(world, 384);
            (images.add(maps.sky), images.add(maps.specular), images.add(maps.diffuse))
        });
        let l: &Look = look(world);
        let light = EnvironmentMapLight { diffuse_map: maps.2.clone(), specular_map: maps.1.clone(), intensity: 700.0 * l.sky_light, ..default() };
        if portrait {
            commands.entity(camera).insert(light);
            continue;
        }
        commands.entity(camera).insert((
            light,
            Skybox { image: Some(maps.0.clone()), brightness: 850.0, rotation: Quat::IDENTITY },
            DistanceFog {
                color: color(l.fog),
                directional_light_color: color(l.sun * 0.35),
                directional_light_exponent: 24.0,
                falloff: FogFalloff::Exponential { density: 1.0 / l.fog_far },
            },
        ));
    }
}

/// A camera taking a picture of one thing: no sky behind it.
#[derive(Component)]
pub struct Portrait;

/// A piece on its own, off the course; its moving parts still move.
#[derive(Component)]
pub struct Model(Moving);

pub fn model(b: &mut Builder, p: &Piece, stage: &Stage, lights: &mut usize) {
    let holder = b.holder(Transform::default());
    b.commands.entity(holder).insert(Model(Moving { piece: *p, index: usize::MAX }));
    b.within(holder, |b| {
        let world = stage.course.level.world;
        for patch in geometry::build(p) {
            let material = b.kit.surface(b.materials, world, patch.skin, patch.tint);
            let mesh = b.meshes.add(patch.mesh());
            b.add(&mesh, material, Transform::default());
        }
        dress(b, p, usize::MAX, stage, lights);
        if p.kind.moving() {
            machine(b, usize::MAX, usize::MAX, p, world);
        }
    });
}

fn move_models(stage: Res<Stage>, models: Query<&Model>, mut parts: Query<(&Part, &ChildOf, &mut Transform, &mut Visibility)>) {
    for (Part(_, n), parent, mut at, mut seen) in &mut parts {
        let Ok(Model(m)) = models.get(parent.parent()) else { continue };
        // (Blinking tiles are always shown: gone is no way to look at one.)
        let time = if m.piece.kind == Kind::Blinker { 0.0 } else { stage.time };
        let boxes = m.boxes(&CourseWorld::default(), time);
        if let Some((_, pose)) = boxes.get(*n).or(boxes.first()) {
            *at = *pose;
            seen.set_if_neq(Visibility::Inherited);
        }
    }
}

pub fn dress(b: &mut Builder, p: &Piece, index: usize, stage: &Stage, lights: &mut usize) {
    let at = p.transform();
    let home = b.root;
    let world = stage.course.level.world;
    let l = look(world);
    // (Only so many lamps: each costs a little everywhere it reaches.)
    let mut lamp = |b: &mut Builder, at: Vec3, c: Vec3, power: f32, range: f32| {
        if *lights < 90 {
            *lights += 1;
            b.light(at, c, power, range);
        }
    };
    match p.kind {
        Kind::Boost => {
            let mut patch = Patch::new(Skin::Trim);
            let (w, l) = (p.m(0) * 0.5, p.m(1) * 0.5);
            let c = |x: f32, z: f32| (Vec3::new(x, 0.02, z), Vec3::Y, Vec2::new((x + w) / (2.0 * w) * (w).round().max(1.0), z * 0.5));
            patch.quad([c(-w, l), c(w, l), c(w, -l), c(-w, -l)]);
            let mesh = b.meshes.add(patch.mesh());
            let arrows = b.kit.arrows.clone();
            let e = b.add(&mesh, arrows, at);
            b.commands.entity(e).insert(NotShadowCaster);
            let cube = b.kit.cube.clone();
            let edge = b.glow(Vec3::new(1.0, 0.45, 0.06), 6.0);
            for s in [-1.0, 1.0] {
                b.add(&cube, edge.clone(), at * put(s * w, 0.04, 0.0) * size(0.08, 0.10, l * 2.0));
            }
            lamp(b, at * Vec3::new(0.0, 0.8, 0.0), Vec3::new(1.0, 0.42, 0.06), 60_000.0, 9.0);
        }
        Kind::Belt => {
            let mut patch = Patch::new(Skin::Trim);
            let (w, l) = (p.m(0) * 0.5 - 0.15, p.m(1) * 0.5);
            let way = if p.p[2] < 0 { -1.0 } else { 1.0 };
            let c = |x: f32, z: f32| (Vec3::new(x, 0.015, z), Vec3::Y, Vec2::new((x + w) / (2.0 * w) * w.round().max(1.0), z * 0.5 * way));
            patch.quad([c(-w, l), c(w, l), c(w, -l), c(-w, -l)]);
            let mesh = b.meshes.add(patch.mesh());
            let belt = b.kit.belt.clone();
            let e = b.add(&mesh, belt, at);
            b.commands.entity(e).insert(NotShadowCaster);
        }
        Kind::Turntable => {
            // Spokes, so you can see it turn.
            let r = p.m(0);
            let round = p.s(2).max(0.5) * if p.p[3] == 1 { -1.0 } else { 1.0 };
            let hub = b.holder(at);
            b.commands.entity(hub).insert(Alive::Turn(Vec3::Y, round));
            let (cube, torus) = (b.kit.cube.clone(), b.kit.thin_torus.clone());
            let glow = b.glow(l.trim, 2.5);
            b.within(hub, |b| {
                for i in 0..6 {
                    b.add(&cube, glow.clone(), Transform::from_rotation(Quat::from_rotation_y(i as f32 * TAU / 6.0)) * put(0.0, 0.005, r * 0.6) * size(0.12, 0.03, r * 0.6));
                }
                b.add(&torus, glow.clone(), put(0.0, 0.0, 0.0) * size(r * 0.3, 0.5, r * 0.3));
            });
        }
        Kind::Hoop => {
            let r = p.m(0);
            let (torus, thin) = (b.kit.torus.clone(), b.kit.thin_torus.clone());
            let glow = b.glow(Vec3::new(1.0, 0.45, 0.06), 9.0);
            let up = at * put(0.0, r, 0.0) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2));
            b.add(&torus, glow.clone(), up * size(r, r, r));
            for i in 1..4 {
                let k = r * (1.0 - 0.2 * i as f32);
                let e = b.add(&thin, glow.clone(), up * put(0.0, -0.25 * i as f32, 0.0) * size(k, k, k));
                b.commands.entity(e).insert((Alive::Pulse(i as f32 * 0.7), NotShadowCaster));
            }
            lamp(b, at * Vec3::Y * r, Vec3::new(1.0, 0.42, 0.06), 120_000.0, 14.0);
        }
        Kind::Spring => {
            let base = b.holder(at);
            let (torus, cylinder) = (b.kit.torus.clone(), b.kit.cylinder.clone());
            let coil = b.paint(Vec3::new(0.75, 0.75, 0.8), 1.0, 0.25);
            let cap = b.glow(Vec3::new(0.25, 1.0, 0.35), 3.0);
            b.within(base, |b| {
                for i in 0..4 {
                    b.add(&torus, coil.clone(), put(0.0, 0.05 + i as f32 * 0.09, 0.0) * size(0.5, 0.6, 0.5));
                }
                let e = b.add(&cylinder, cap, put(0.0, 0.42, 0.0) * size(1.3, 0.10, 1.3));
                b.commands.entity(e).insert(Alive::Spring(index));
            });
            lamp(b, at * Vec3::Y, Vec3::new(0.25, 1.0, 0.35), 40_000.0, 7.0);
        }
        Kind::Trampoline => {
            let (w, l) = (p.m(0), p.m(1));
            let (cube, cylinder) = (b.kit.cube.clone(), b.kit.cylinder.clone());
            let frame = b.paint(Vec3::new(0.10, 0.11, 0.16), 0.8, 0.35);
            let sheet = b.kit.surface(b.materials, stage.course.level.world, Skin::Candy, if p.tint == 0 { 7 } else { p.tint });
            let glow = b.glow(Vec3::new(0.25, 1.0, 0.55), 4.0);
            for s in [-1.0, 1.0] {
                b.add(&cube, frame.clone(), at * put(s * (w * 0.5 - 0.1), -0.06, 0.0) * size(0.24, 0.24, l));
                b.add(&cube, frame.clone(), at * put(0.0, -0.06, s * (l * 0.5 - 0.1)) * size(w, 0.24, 0.24));
                b.add(&cube, glow.clone(), at * put(s * (w * 0.5 + 0.03), -0.06, 0.0) * size(0.04, 0.08, l));
                b.add(&cube, glow.clone(), at * put(0.0, -0.06, s * (l * 0.5 + 0.03)) * size(w, 0.08, 0.04));
                for t in [-1.0, 1.0] {
                    b.add(&cylinder, frame.clone(), at * put(s * (w * 0.5 - 0.12), -0.6, t * (l * 0.5 - 0.12)) * size(0.18, 1.0, 0.18));
                }
            }
            let holder = b.holder(at);
            b.within(holder, |b| {
                let e = b.add(&cube, sheet, size(w - 0.4, 0.06, l - 0.4));
                b.commands.entity(e).insert(Alive::Sheet(index));
            });
            lamp(b, at * Vec3::Y, Vec3::new(0.25, 1.0, 0.55), 40_000.0, 8.0);
        }
        Kind::Saw => {
            let (r, run) = (p.m(0), p.m(1));
            let (cube, cylinder, cone) = (b.kit.cube.clone(), b.kit.cylinder.clone(), b.kit.cone.clone());
            let steel = b.paint(Vec3::new(0.72, 0.74, 0.78), 1.0, 0.22);
            let dark = b.paint(Vec3::new(0.03, 0.03, 0.04), 0.4, 0.7);
            let glow = b.glow(Vec3::new(1.0, 0.18, 0.06), 5.0);
            // The slot it runs in.
            b.add(&cube, dark.clone(), at * put(0.0, 0.012, 0.0) * size(0.26, 0.03, run + r * 1.6));
            for s in [-1.0, 1.0] {
                b.add(&cube, glow.clone(), at * put(s * 0.17, 0.014, 0.0) * size(0.05, 0.03, run + r * 1.6));
            }
            let blade = b.holder(at);
            b.commands.entity(blade).insert(Alive::Saw(index));
            b.within(blade, |b| {
                let flat = Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2));
                b.add(&cylinder, steel.clone(), flat * size(r * 1.84, 0.09, r * 1.84));
                b.add(&cylinder, glow, flat * size(r * 0.8, 0.12, r * 0.8));
                b.add(&cylinder, dark, flat * size(r * 0.45, 0.20, r * 0.45));
                let teeth = (r * 14.0).round().clamp(10.0, 40.0) as i32;
                for i in 0..teeth {
                    let turned = Transform::from_rotation(Quat::from_rotation_x(i as f32 / teeth as f32 * TAU));
                    b.add(&cone, steel.clone(), turned * put(0.0, r * 0.95, 0.0) * Transform::from_rotation(Quat::from_rotation_x(-0.5)) * size(0.09, r * 0.24, r * 0.26));
                }
            });
        }
        Kind::Key => {
            let c = channel(p.p[0]);
            let (torus, cube) = (b.kit.torus.clone(), b.kit.cube.clone());
            let glow = b.glow(c, 3.5);
            for seat in 0..stage.taken.len().max(1) {
                let holder = b.holder(at);
                b.commands.entity(holder).insert(Alive::Key(index, seat));
                let layer = if stage.taken.len() <= 1 { RenderLayers::layer(0) } else { RenderLayers::layer(seat + 1) };
                b.within(holder, |b| {
                    let parts = [
                    b.add(&torus, glow.clone(), put(0.0, 0.26, 0.0) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(0.24, 1.0, 0.24)),
                    b.add(&cube, glow.clone(), put(0.0, -0.20, 0.0) * size(0.10, 0.62, 0.10)),
                    b.add(&cube, glow.clone(), put(0.13, -0.44, 0.0) * size(0.20, 0.10, 0.09)),
                    b.add(&cube, glow.clone(), put(0.11, -0.26, 0.0) * size(0.15, 0.09, 0.09)),
                    ];
                    for e in parts {
                        b.commands.entity(e).insert(layer.clone());
                    }
                });
            }
            lamp(b, at * Vec3::Y * 1.2, c, 60_000.0, 8.0);
        }
        Kind::Cannon => {
            let angle = (p.p[1] as f32).to_radians();
            let (cylinder, torus, ball) = (b.kit.cylinder.clone(), b.kit.torus.clone(), b.kit.ball.clone());
            let iron = b.paint(Vec3::new(0.12, 0.12, 0.15), 0.9, 0.35);
            let gold = b.paint(Vec3::new(1.0, 0.68, 0.22), 1.0, 0.25);
            let hot = b.glow(Vec3::new(1.0, 0.35, 0.05), 7.0);
            let barrel = at * put(0.0, 0.75, 0.0) * Transform::from_rotation(Quat::from_rotation_x(angle - FRAC_PI_2));
            b.add(&ball, iron.clone(), at * put(0.0, 0.6, 0.0) * size(1.8, 1.8, 1.8));
            b.add(&cylinder, iron, barrel * put(0.0, 0.9, 0.0) * size(1.45, 1.9, 1.45));
            b.add(&torus, gold.clone(), barrel * put(0.0, 1.85, 0.0) * size(0.74, 1.6, 0.74));
            b.add(&torus, gold, barrel * put(0.0, 0.6, 0.0) * size(0.74, 1.0, 0.74));
            let disc = b.kit.disc.clone();
            b.add(&disc, hot, barrel * put(0.0, 1.87, 0.0) * Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)) * size(1.3, 1.3, 1.0));
            // A door to roll in by.
            let veil = b.veil(Vec3::new(1.0, 0.45, 0.1), 0.35);
            b.add(&torus, veil, at * put(0.0, 0.6, 0.7) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(0.7, 0.7, 0.7));
            lamp(b, at * Vec3::Y * 2.0, Vec3::new(1.0, 0.4, 0.08), 80_000.0, 10.0);
        }
        Kind::Fan => {
            let (w, l) = (p.m(0), p.m(1));
            let along = p.p[4] == 1;
            let dark = b.paint(Vec3::new(0.10, 0.12, 0.15), 0.8, 0.4);
            let (cube, torus) = (b.kit.cube.clone(), b.kit.torus.clone());
            let blue = b.glow(Vec3::new(0.35, 0.8, 1.0), 3.0);
            let r = w.min(l) * 0.42;
            let hub = if along {
                b.holder(at * put(0.0, 1.6, 0.2) * Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)))
            } else {
                b.add(&cube, dark.clone(), at * put(0.0, -0.35, 0.0) * size(w, 0.3, l));
                b.holder(at)
            };
            let r = if along { 1.5 } else { r };
            b.within(hub, |b| {
                b.add(&torus, blue.clone(), size(r, 1.0, r));
                let blades = b.holder(Transform::default());
                b.commands.entity(blades).insert(Alive::Turn(Vec3::Y, 0.5));
                b.within(blades, |b| {
                    for i in 0..5 {
                        b.add(&cube, dark.clone(), Transform::from_rotation(Quat::from_rotation_y(i as f32 * TAU / 5.0)) * put(0.0, 0.0, r * 0.5) * Transform::from_rotation(Quat::from_rotation_z(0.5)) * size(r * 0.35, 0.05, r * 0.9));
                    }
                });
            });
            let veil = b.veil(Vec3::new(0.35, 0.75, 1.0), 0.05);
            let reach = p.m(2);
            let e = if along { b.add(&cube, veil, at * put(0.0, 1.4, -reach * 0.5) * size(w, 2.8, reach)) } else { b.add(&cube, veil, at * put(0.0, reach * 0.5, 0.0) * size(w, reach, l)) };
            b.commands.entity(e).insert((NotShadowCaster, NotShadowReceiver));
            // Streaks carried on the wind.
            let streak = b.veil(Vec3::new(0.6, 0.9, 1.0), 0.45);
            for i in 0..14 {
                let f = |n: u32| look::noise(Vec3::new(i as f32 * 3.7 + 0.5, n as f32 * 9.1, index as f32 + 0.5), 3) - 0.5;
                let (from, way, shape) = if along {
                    (Vec3::new(f(1) * w, 0.5 + (f(2) + 0.5) * 2.2, 0.0), Vec3::NEG_Z * reach, size(0.035, 0.035, 1.1))
                } else {
                    (Vec3::new(f(1) * w, 0.0, f(2) * l), Vec3::Y * reach, size(0.035, 1.1, 0.035))
                };
                let holder = b.holder(at * Transform::from_translation(from));
                b.within(holder, |b| {
                    let e = b.add(&cube, streak.clone(), shape);
                    b.commands.entity(e).insert((Alive::Drift(i as f32 / 14.0, way), NotShadowCaster));
                });
            }
        }
        Kind::Gravity | Kind::Slow | Kind::Magnet => {
            let c = match p.kind {
                Kind::Gravity if p.p[3] < 100 => Vec3::new(0.55, 0.25, 1.0),
                Kind::Gravity => Vec3::new(1.0, 0.25, 0.25),
                Kind::Slow => Vec3::new(0.75, 0.55, 0.15),
                _ if p.p[1] >= 0 => Vec3::new(1.0, 0.2, 0.3),
                _ => Vec3::new(0.2, 0.4, 1.0),
            };
            if p.kind == Kind::Magnet {
                let (torus, thin) = (b.kit.torus.clone(), b.kit.thin_torus.clone());
                let glow = b.glow(c, 5.0);
                let hub = b.holder(at * put(0.0, 0.8, 0.0));
                b.within(hub, |b| {
                    b.add(&b.kit.rough_ball.clone(), glow.clone(), size(0.7, 0.7, 0.7));
                    for i in 0..3 {
                        let e = b.add(&torus, glow.clone(), size(0.6, 0.6, 0.6));
                        b.commands.entity(e).insert(Alive::Turn(Vec3::new((i as f32 * 2.1).sin(), 0.4, (i as f32 * 2.1).cos()).normalize(), 1.4 + i as f32 * 0.6));
                    }
                    let veil = b.veil(c, 0.10);
                    let e = b.add(&thin, veil, size(p.m(0), 1.0, p.m(0)));
                    b.commands.entity(e).insert((Alive::Pulse(0.0), NotShadowCaster));
                });
                lamp(b, at * Vec3::Y * 1.2, c, 90_000.0, 11.0);
            } else {
                let (w, l, h) = (p.m(0), p.m(1), p.m(2));
                let veil = b.veil(c, 0.07);
                let cube = b.kit.cube.clone();
                let e = b.add(&cube, veil, at * put(0.0, h * 0.5, 0.0) * size(w - 0.02, h, l - 0.02));
                b.commands.entity(e).insert((NotShadowCaster, NotShadowReceiver));
                let edge = b.veil(c, 0.5);
                for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let e = b.add(&cube, edge.clone(), at * put(x * w * 0.5, h * 0.5, z * l * 0.5) * size(0.05, h, 0.05));
                    b.commands.entity(e).insert(NotShadowCaster);
                }
                let mote = b.veil(c, 0.8);
                let way = Vec3::Y * h * if p.kind == Kind::Gravity && p.p[3] < 100 { 1.0 } else { -1.0 };
                for i in 0..20 {
                    let f = |n: u32| look::noise(Vec3::new(i as f32 * 3.7 + 0.5, n as f32 * 9.1, index as f32 + 0.5), 4) - 0.5;
                    let holder = b.holder(at * put(f(1) * w * 1.4, if way.y < 0.0 { h } else { 0.0 }, f(2) * l * 1.4));
                    b.within(holder, |b| {
                        let e = b.add(&b.kit.crumb.clone(), mote.clone(), size(0.09, 0.09, 0.09));
                        b.commands.entity(e).insert((Alive::Drift(i as f32 / 20.0, way * 0.98), NotShadowCaster));
                    });
                }
            }
        }
        Kind::Laser => {
            let (w, h) = (p.m(0) * 0.5, 0.35 + p.m(1));
            let (cube, cylinder) = (b.kit.cube.clone(), b.kit.cylinder.clone());
            let dark = b.paint(Vec3::new(0.10, 0.10, 0.12), 0.8, 0.4);
            let red = b.glow(Vec3::new(1.0, 0.06, 0.10), 14.0);
            for s in [-1.0, 1.0] {
                b.add(&cube, dark.clone(), at * put(s * (w + 0.2), h * 0.5, 0.0) * size(0.3, h + 0.35, 0.4));
                b.add(&b.kit.rough_ball.clone(), red.clone(), at * put(s * (w + 0.04), h, 0.0) * size(0.22, 0.22, 0.22));
            }
            let e = b.add(&cylinder, red, at * put(0.0, h, 0.0) * Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)) * size(0.09, w * 2.0, 0.09));
            b.commands.entity(e).insert((Alive::Beam(index), NotShadowCaster));
        }
        Kind::Switch => {
            let c = channel(p.p[0]);
            let (cylinder, torus) = (b.kit.cylinder.clone(), b.kit.torus.clone());
            let dark = b.paint(Vec3::new(0.12, 0.12, 0.14), 0.7, 0.4);
            let glow = b.glow(c, 5.0);
            b.add(&cylinder, dark, at * put(0.0, 0.03, 0.0) * size(1.9, 0.10, 1.9));
            b.add(&torus, glow.clone(), at * put(0.0, 0.07, 0.0) * size(0.88, 0.6, 0.88));
            let holder = b.holder(at);
            b.within(holder, |b| {
                let e = b.add(&cylinder, glow, put(0.0, 0.16, 0.0) * size(1.15, 0.22, 1.15));
                b.commands.entity(e).insert(Alive::Switch(p.p[0] as usize));
            });
            lamp(b, at * Vec3::Y * 1.2, c, 60_000.0, 9.0);
        }
        Kind::Warp => {
            let turned = p.p[3] as f32 * FRAC_PI_2;
            portal(b, at, Vec3::new(0.65, 0.30, 1.0));
            let to = at * put(p.m(0), p.m(1), -p.m(2)) * Transform::from_rotation(Quat::from_rotation_y(turned));
            let c = Vec3::new(0.30, 0.75, 1.0);
            let (torus, disc) = (b.kit.thin_torus.clone(), b.kit.disc.clone());
            let glow = b.glow(c, 6.0);
            let veil = b.veil(c, 0.18);
            b.add(&torus, glow, to * put(0.0, 0.03, 0.0) * size(1.1, 1.0, 1.1));
            b.add(&disc, veil, to * put(0.0, 0.03, 0.0) * Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)) * size(2.2, 2.2, 1.0));
            lamp(b, at * Vec3::Y * 1.0, Vec3::new(0.65, 0.3, 1.0), 90_000.0, 11.0);
        }
        Kind::Check | Kind::Goal => {
            let goal = p.kind == Kind::Goal;
            let (w, h) = (p.m(0) * 0.5, if goal { 3.6 } else { 2.7 });
            let c = if goal { Vec3::new(1.0, 0.75, 0.25) } else { Vec3::new(0.30, 0.95, 1.0) };
            let (cube, torus) = (b.kit.cube.clone(), b.kit.thin_torus.clone());
            let frame = b.paint(Vec3::new(0.16, 0.17, 0.20), 0.85, 0.3);
            let glow = b.glow(c, 6.0);
            for s in [-1.0, 1.0] {
                b.add(&cube, frame.clone(), at * put(s * (w + 0.12), h * 0.5, 0.0) * size(0.35, h, 0.45));
                b.add(&cube, glow.clone(), at * put(s * (w - 0.07), h * 0.5, 0.0) * size(0.06, h * 0.96, 0.12));
            }
            b.add(&cube, frame.clone(), at * put(0.0, h, 0.0) * size(w * 2.0 + 0.6, 0.4, 0.5));
            b.add(&cube, glow.clone(), at * put(0.0, h - 0.24, 0.0) * size(w * 2.0, 0.06, 0.12));
            let veil = b.veil(c, if goal { 0.16 } else { 0.10 });
            let e = b.add(&cube, veil, at * put(0.0, h * 0.5, 0.0) * size(w * 2.0, h - 0.4, 0.02));
            b.commands.entity(e).insert((NotShadowCaster, if goal { Alive::Goal } else { Alive::Check(index) }));
            if goal {
                // Squares over the door, and rings rising from it.
                let (white, black) = (b.paint(Vec3::splat(0.9), 0.0, 0.5), b.paint(Vec3::splat(0.02), 0.0, 0.5));
                let n = (w * 4.0) as i32;
                for i in 0..n {
                    for j in 0..2 {
                        let m = if (i + j) % 2 == 0 { white.clone() } else { black.clone() };
                        b.add(&cube, m, at * put(-w + (i as f32 + 0.5) * 0.5, h + 0.45 + j as f32 * 0.5, 0.0) * size(0.5, 0.5, 0.16));
                    }
                }
                let ring = b.veil(c, 0.5);
                for i in 0..3 {
                    let holder = b.holder(at * put(0.0, 0.1, 0.0));
                    b.within(holder, |b| {
                        let e = b.add(&torus, ring.clone(), size(w * 0.8, 1.0, w * 0.8));
                        b.commands.entity(e).insert((Alive::Drift(i as f32 / 3.0, Vec3::Y * 9.0), NotShadowCaster));
                    });
                }
                lamp(b, at * Vec3::new(0.0, 2.5, 1.0), c, 260_000.0, 20.0);
            } else {
                lamp(b, at * Vec3::new(0.0, 2.0, 0.0), c, 70_000.0, 11.0);
            }
        }
        Kind::Gem | Kind::Relic | Kind::Clock => {
            for seat in 0..stage.taken.len() {
                let layer = if stage.taken.len() == 1 { RenderLayers::layer(0) } else { RenderLayers::layer(seat + 1) };
                let holder = b.holder(at * put(0.0, 0.9, 0.0));
                b.within(holder, |b| {
                    let mut parts = Vec::new();
                    let alive = match p.kind {
                        Kind::Gem => {
                            let hue = Vec3::from(TINTS[[1, 7, 5, 10, 3, 6][index % 6]].1);
                            let (gem, m) = (b.kit.gem.clone(), b.glow(hue, 1.6));
                            parts.push(b.add(&gem, m, size(1.25, 1.25, 1.25)));
                            Alive::Gem(index, seat)
                        }
                        Kind::Relic => {
                            let (star, torus) = (b.kit.star.clone(), b.kit.thin_torus.clone());
                            let gold = b.glow(Vec3::new(1.0, 0.62, 0.12), 2.4);
                            parts.push(b.add(&star, gold.clone(), size(1.5, 1.5, 1.5)));
                            parts.push(b.add(&torus, gold, Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(0.75, 0.75, 0.75)));
                            Alive::Relic(index, seat)
                        }
                        _ => {
                            let (torus, disc, cube) = (b.kit.torus.clone(), b.kit.cylinder.clone(), b.kit.cube.clone());
                            let (rim, face, hand) = (b.glow(Vec3::new(0.2, 1.0, 0.75), 3.0), b.paint(Vec3::splat(0.9), 0.0, 0.4), b.paint(Vec3::splat(0.02), 0.0, 0.5));
                            let flat = Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2));
                            parts.push(b.add(&torus, rim, flat * size(0.45, 0.6, 0.45)));
                            parts.push(b.add(&disc, face, flat * size(0.86, 0.06, 0.86)));
                            parts.push(b.add(&cube, hand.clone(), put(0.0, 0.14, 0.0) * size(0.05, 0.3, 0.12)));
                            parts.push(b.add(&cube, hand, put(0.09, 0.0, 0.0) * size(0.2, 0.05, 0.12)));
                            Alive::Clock(index, seat)
                        }
                    };
                    for e in parts {
                        b.commands.entity(e).insert(layer.clone());
                    }
                    let holder = b.root;
                    b.commands.entity(holder).insert(alive);
                });
            }
        }
        Kind::Power => {
            let c = power_color(p.p[0]);
            let holder = b.holder(at * put(0.0, 0.9, 0.0));
            b.commands.entity(holder).insert(Alive::Power(index));
            let glow = b.glow(c, 4.0);
            let (ball, torus, cone, cube, cylinder) = (b.kit.ball.clone(), b.kit.thin_torus.clone(), b.kit.cone.clone(), b.kit.cube.clone(), b.kit.cylinder.clone());
            let veil = b.veil(c, 0.12);
            b.within(holder, |b| {
                b.add(&ball, veil, size(1.2, 1.2, 1.2));
                b.add(&torus, glow.clone(), Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(0.62, 0.62, 0.62));
                match p.p[0] {
                    // Surge: an arrow. Leap: the same, up. Feather: a wing.
                    0 | 1 => {
                        let turned = Transform::from_rotation(Quat::from_rotation_z(if p.p[0] == 0 { -FRAC_PI_2 } else { 0.0 }));
                        b.add(&cone, glow.clone(), turned * put(0.0, 0.14, 0.0) * size(0.5, 0.36, 0.5));
                        b.add(&cube, glow, turned * put(0.0, -0.18, 0.0) * size(0.16, 0.34, 0.16));
                    }
                    // Blink: two halves apart. Stomp: an arrow down. Climb: a hook. Jet: a flame.
                    3 => {
                        for s in [-1.0, 1.0] {
                            b.add(&b.kit.rough_ball.clone(), glow.clone(), put(s * 0.24, 0.0, 0.0) * size(0.24, 0.46, 0.24));
                        }
                        b.add(&cube, glow, size(0.5, 0.04, 0.04));
                    }
                    4 => {
                        b.add(&cone, glow.clone(), Transform::from_rotation(Quat::from_rotation_x(PI)) * put(0.0, 0.08, 0.0) * size(0.56, 0.4, 0.56));
                        b.add(&cube, glow, put(0.0, 0.28, 0.0) * size(0.5, 0.08, 0.5));
                    }
                    5 => {
                        for i in 0..3 {
                            b.add(&cube, glow.clone(), put(-0.24 + i as f32 * 0.24, -0.24 + i as f32 * 0.24, 0.0) * size(0.26, 0.09, 0.22));
                            b.add(&cube, glow.clone(), put(-0.14 + i as f32 * 0.24, -0.14 + i as f32 * 0.24, 0.0) * size(0.08, 0.26, 0.22));
                        }
                    }
                    6 => {
                        b.add(&cylinder, glow.clone(), put(0.0, 0.16, 0.0) * size(0.24, 0.34, 0.24));
                        b.add(&cone, glow, Transform::from_rotation(Quat::from_rotation_x(PI)) * put(0.0, 0.2, 0.0) * size(0.36, 0.36, 0.36));
                    }
                    _ => {
                        for i in 0..5 {
                            b.add(&cube, glow.clone(), Transform::from_rotation(Quat::from_rotation_z(0.9 - i as f32 * 0.25)) * put(0.0, 0.14, 0.0) * size(0.07, 0.42 - i as f32 * 0.04, 0.04));
                        }
                    }
                }
            });
            lamp(b, at * Vec3::Y, c, 50_000.0, 8.0);
        }
        Kind::Start => {
            let (torus, disc) = (b.kit.thin_torus.clone(), b.kit.disc.clone());
            let glow = b.glow(l.trim, 4.0);
            let e = b.add(&torus, glow, at * put(0.0, 0.02, 0.0) * size(1.0, 0.5, 1.0));
            b.commands.entity(e).insert(NotShadowCaster);
            if stage.editing {
                let veil = b.veil(Vec3::new(0.3, 1.0, 0.4), 0.3);
                let (cone, m) = (b.kit.cone.clone(), b.glow(Vec3::new(0.3, 1.0, 0.4), 2.0));
                b.add(&disc, veil, at * put(0.0, 0.03, 0.0) * Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)) * size(2.0, 2.0, 1.0));
                b.add(&cone, m, at * put(0.0, 0.3, -1.3) * Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)) * size(0.7, 0.9, 0.7));
            }
        }
        Kind::Decor => crate::scenery::decor(b, p),
        Kind::Light => {
            let c = Vec3::from(TINTS[(p.p[0] + 1).min(12) as usize].1);
            let c = if p.p[0] == 0 { Vec3::new(1.0, 0.86, 0.66) } else { c };
            let h = p.m(3);
            let cylinder = b.kit.cylinder.clone();
            let glow = b.glow(c, 10.0);
            b.add(&b.kit.rough_ball.clone(), glow, at * put(0.0, h, 0.0) * size(0.45, 0.45, 0.45));
            if h > 0.6 {
                let dark = b.paint(Vec3::new(0.08, 0.08, 0.10), 0.8, 0.4);
                b.add(&cylinder, dark.clone(), at * put(0.0, h * 0.5, 0.0) * size(0.12, h, 0.12));
                b.add(&cylinder, dark, at * put(0.0, 0.05, 0.0) * size(0.6, 0.1, 0.6));
            }
            lamp(b, at * Vec3::Y * (h - 0.1).max(0.3), c, p.p[1] as f32 * 60_000.0, p.m(2));
        }
        _ => {}
    }
    b.root = home;
}

fn portal(b: &mut Builder, at: Transform, c: Vec3) {
    let holder = b.holder(at * put(0.0, 0.95, 0.0));
    let (torus, thin, disc) = (b.kit.torus.clone(), b.kit.thin_torus.clone(), b.kit.disc.clone());
    let (glow, veil) = (b.glow(c, 7.0), b.veil(c, 0.35));
    b.within(holder, |b| {
        let flat = Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2));
        b.add(&torus, glow.clone(), flat * size(1.05, 1.2, 1.05));
        b.add(&disc, veil, size(2.0, 2.0, 1.0));
        for i in 0..4 {
            let k = 0.85 - i as f32 * 0.2;
            let arm = b.holder(Transform::default());
            b.commands.entity(arm).insert(Alive::Turn(Vec3::Z, 1.6 - i as f32 * 0.3));
            b.within(arm, |b| {
                b.add(&thin, glow.clone(), put(0.12 * k, 0.0, 0.05 * i as f32) * flat * size(k, 0.8, k));
            });
        }
    });
}

fn machine(b: &mut Builder, i: usize, index: usize, p: &Piece, world: u8) {
    let at = p.transform();
    let l = look(world);
    let world_box = |b: &mut Builder, n: usize, size: Vec3, skin: Skin, tint: u8| {
        for patch in geometry::block(size, skin, tint) {
            let material = b.kit.surface(b.materials, world, patch.skin, patch.tint);
            let mesh = b.meshes.add(patch.mesh());
            let e = b.add(&mesh, material, at);
            b.commands.entity(e).insert(Part(i, n));
        }
    };
    let (cube, ball, cylinder, torus) = (b.kit.cube.clone(), b.kit.ball.clone(), b.kit.cylinder.clone(), b.kit.torus.clone());
    let dark = b.paint(Vec3::new(0.10, 0.10, 0.12), 0.85, 0.35);
    match p.kind {
        Kind::Mover => {
            world_box(b, 0, Vec3::new(p.m(0), 0.5, p.m(1)), p.skin, p.tint);
            // The line it runs along.
            let reach = Vec3::new(p.m(2), p.m(3), -p.m(4));
            if reach.length() > 0.5 {
                let rail = b.veil(l.trim, 0.12);
                let e = b.add(&cube, rail, at * put(0.0, -0.6, 0.0) * Transform::from_translation(reach * 0.5).looking_to(reach.normalize(), if reach.x.abs() + reach.z.abs() < 0.01 { Vec3::X } else { Vec3::Y }) * size(0.12, 0.12, reach.length()));
                b.commands.entity(e).insert(NotShadowCaster);
            }
        }
        Kind::Pillar => world_box(b, 0, Vec3::new(p.m(0), p.m(3), p.m(1)), p.skin, p.tint),
        Kind::Lift => {
            world_box(b, 0, Vec3::new(p.m(0), 0.5, p.m(1)), p.skin, p.tint);
            let (w, d, rise) = (p.m(0), p.m(1), p.m(2));
            let c = if p.p[5] > 0 { channel(p.p[5]) } else { l.trim };
            let (rail, glow) = (b.veil(c, 0.16), b.glow(c, 4.0));
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let e = b.add(&cube, rail.clone(), at * put(x * w * 0.5, rise * 0.5, z * d * 0.5) * size(0.08, rise.abs() + 0.5, 0.08));
                b.commands.entity(e).insert(NotShadowCaster);
                for y in [-0.5, rise] {
                    b.add(&b.kit.rough_ball.clone(), glow.clone(), at * put(x * w * 0.5, y, z * d * 0.5) * size(0.22, 0.22, 0.22));
                }
            }
        }
        Kind::Carousel => {
            let r = p.m(0);
            for n in 0..p.p[3].max(1) as usize {
                world_box(b, n, Vec3::new(p.m(1), 0.4, p.m(2)), p.skin, p.tint);
            }
            let steel = b.paint(Vec3::new(0.45, 0.46, 0.5), 1.0, 0.3);
            let glow = b.glow(l.trim, 4.0);
            b.add(&cylinder, dark.clone(), at * put(0.0, -0.9, 0.0) * size(1.4, 1.6, 1.4));
            b.add(&ball, glow, at * put(0.0, 0.0, 0.0) * size(0.9, 0.6, 0.9));
            let hub = b.holder(at * put(0.0, -0.75, 0.0));
            b.commands.entity(hub).insert(Alive::Turn(Vec3::Y, p.s(4) * if p.p[5] == 1 { -1.0 } else { 1.0 }));
            b.within(hub, |b| {
                b.add(&torus, steel.clone(), size(r, 1.2, r));
                for k in 0..p.p[3].max(1) {
                    b.add(&cube, steel.clone(), Transform::from_rotation(Quat::from_rotation_y(k as f32 * TAU / p.p[3].max(1) as f32)) * put(0.0, 0.0, r * 0.5) * size(0.2, 0.2, r));
                }
            });
        }
        Kind::Flipper => {
            world_box(b, 0, Vec3::new(p.m(0), 0.4, p.m(1)), p.skin, if p.tint == 0 { 9 } else { p.tint });
            for s in [-1.0, 1.0] {
                b.add(&cylinder, dark.clone(), at * put(0.0, -0.2, s * (p.m(1) * 0.5 + 0.15)) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(0.36, 0.3, 0.36));
            }
        }
        Kind::Swing => {
            let (w, d, rope) = (p.m(0), p.m(1), p.m(2));
            world_box(b, 0, Vec3::new(w, 0.4, d), p.skin, p.tint);
            let cord = b.paint(Vec3::new(0.75, 0.62, 0.42), 0.0, 0.9);
            let glow = b.glow(l.trim, 4.0);
            let hang = b.holder(at * put(0.0, rope, 0.0));
            b.commands.entity(hang).insert(Alive::Swing(index));
            b.within(hang, |b| {
                for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let foot = Vec3::new(x * (w * 0.5 - 0.08), -rope, z * (d * 0.5 - 0.08));
                    b.add(&cylinder, cord.clone(), Transform::from_translation(foot * 0.5).with_rotation(Quat::from_rotation_arc(Vec3::NEG_Y, foot.normalize())) * size(0.09, foot.length(), 0.09));
                }
                b.add(&b.kit.rough_ball.clone(), glow, size(0.7, 0.7, 0.7));
            });
            b.add(&cube, dark.clone(), at * put(0.0, rope + 0.35, 0.0) * if p.p[6] == 1 { size(0.3, 0.3, d + 3.0) } else { size(w + 3.0, 0.3, 0.3) });
        }
        Kind::Pusher => {
            let (w, h, reach) = (p.m(0), p.m(1), p.m(2));
            world_box(b, 0, Vec3::new(w, h, 1.0), Skin::Metal, 0);
            let warn = b.glow(Vec3::new(1.0, 0.55, 0.05), 3.0);
            let holder = b.holder(at);
            b.commands.entity(holder).insert(Part(i, 0));
            let shaft = b.paint(Vec3::new(0.6, 0.6, 0.65), 1.0, 0.25);
            b.within(holder, |b| {
                for y in [-0.36, 0.36] {
                    b.add(&cube, warn.clone(), put(0.0, y * h, -0.5) * size(w * 0.94, h * 0.07, 0.05));
                }
                b.add(&cylinder, shaft, put(0.0, 0.0, 0.5 + reach * 0.5) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(h * 0.4, reach, h * 0.4));
            });
            b.add(&cube, dark.clone(), at * put(0.0, h * 0.5, 1.0 + reach * 0.5) * size(w + 0.4, h + 0.4, reach.max(1.0)));
        }
        Kind::Piano => {
            for n in 0..p.p[2].max(2) as usize {
                world_box(b, n, Vec3::new(p.m(0), 0.5 + p.m(3), p.m(1) / p.p[2].max(2) as f32 - 0.04), if n % 2 == 0 { p.skin } else { Skin::Accent }, p.tint);
            }
        }
        Kind::Roller => {
            let (r, long) = (p.m(0), p.m(1));
            let side = p.p[3] == 1;
            let mut log = Patch::new(p.skin);
            log.tint = p.tint;
            geometry::round(&mut log, &[(0.0, -long * 0.5, Vec2::NEG_Y), (r, -long * 0.5, Vec2::NEG_Y)], None);
            geometry::round(&mut log, &[(r, -long * 0.5, Vec2::X), (r, long * 0.5, Vec2::X)], Some(long * 0.5));
            let mesh = b.meshes.add(log.mesh());
            let skin = b.kit.surface(b.materials, world, p.skin, p.tint);
            let glow = b.glow(l.trim, 4.0);
            let lay = if side { Transform::from_rotation(Quat::from_rotation_z(-FRAC_PI_2)) } else { Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) };
            let axle = b.holder(at * put(0.0, -r, 0.0) * lay);
            b.within(axle, |b| {
                let turning = b.holder(Transform::default());
                // (Round its own axis; the way its top runs is what the speed says.)
                b.commands.entity(turning).insert(Alive::Turn(Vec3::Y, -TAU * r / if p.p[2] == 0 { 0.001 } else { p.p[2] as f32 }));
                b.within(turning, |b| {
                    b.add(&mesh, skin, Transform::default());
                    for s in [-1.0, 1.0] {
                        for k in 0..6 {
                            b.add(&b.kit.rough_ball.clone(), glow.clone(), Transform::from_rotation(Quat::from_rotation_y(k as f32 / 6.0 * TAU)) * put(r * 0.75, s * long * 0.5, 0.0) * size(0.2, 0.08, 0.2));
                        }
                    }
                });
                for s in [-1.0, 1.0] {
                    b.add(&cylinder, dark.clone(), put(0.0, s * (long * 0.5 + 0.25), 0.0) * size(r * 0.6, 0.5, r * 0.6));
                }
            });
        }
        Kind::Door => {
            let (w, h) = (p.m(0), p.m(1));
            let c = channel(p.p[2]);
            world_box(b, 0, Vec3::new(w, h, 0.5), Skin::Wood, 0);
            let holder = b.holder(at);
            b.commands.entity(holder).insert(Part(i, 0));
            let glow = b.glow(c, 4.5);
            let iron = b.paint(Vec3::new(0.14, 0.14, 0.17), 0.9, 0.35);
            b.within(holder, |b| {
                for y in [-0.36, 0.36] {
                    b.add(&cube, iron.clone(), put(0.0, y * h, 0.0) * size(w, h * 0.09, 0.6));
                }
                for s in [-1.0, 1.0] {
                    // A keyhole, both sides.
                    b.add(&cylinder, iron.clone(), put(0.0, 0.0, s * 0.27) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(1.3, 0.08, 1.3));
                    b.add(&cylinder, glow.clone(), put(0.0, 0.14, s * 0.31) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(0.46, 0.06, 0.46));
                    b.add(&cube, glow.clone(), put(0.0, -0.18, s * 0.31) * size(0.18, 0.5, 0.06));
                }
            });
            for s in [-1.0, 1.0] {
                b.add(&cube, dark.clone(), at * put(s * (w * 0.5 + 0.25), h * 0.5, 0.0) * size(0.5, h + 0.5, 0.9));
                b.add(&cube, glow.clone(), at * put(s * (w * 0.5 + 0.25), h * 0.5, 0.0) * size(0.12, h * 0.9, 0.94));
            }
            b.light(at * put(0.0, h * 0.5, 0.9).translation, c, 60_000.0, 9.0);
        }
        Kind::Smash => {
            let flat = p.p[3] == 1;
            world_box(b, 0, if flat { Vec3::new(p.m(0), 0.3, p.m(1)) } else { Vec3::new(p.m(0), p.m(1), 0.3) }, Skin::Glass, if p.tint == 0 { 6 } else { p.tint });
            // Cracks already waiting.
            let holder = b.holder(at);
            b.commands.entity(holder).insert(Part(i, 0));
            let glow = b.glow(Vec3::new(0.6, 0.95, 1.0), 2.5);
            b.within(holder, |b| {
                let lie = if flat { Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) } else { Transform::default() };
                for k in 0..9 {
                    let a = k as f32 * 2.399;
                    let long = p.m(0).min(p.m(1)) * (0.22 + 0.2 * (k as f32 * 1.7).sin().abs());
                    b.add(&cube, glow.clone(), lie * Transform::from_rotation(Quat::from_rotation_z(a)) * put(0.0, long * 0.5, 0.0) * size(0.03, long, 0.34));
                }
            });
        }
        Kind::Blinker => world_box(b, 0, Vec3::new(p.m(0), 0.4, p.m(1)), p.skin, if p.tint == 0 { 6 } else { p.tint }),
        Kind::Crumble => world_box(b, 0, Vec3::new(p.m(0), 0.4, p.m(1)), Skin::Accent, 2),
        Kind::Wheel => {
            for n in 0..p.p[3].max(1) as usize {
                world_box(b, n, Vec3::new(p.m(1), 0.4, p.m(2)), p.skin, p.tint);
            }
            let r = p.m(0);
            let steel = b.paint(Vec3::new(0.45, 0.46, 0.5), 1.0, 0.3);
            let hub = b.holder(at * put(0.0, r, 0.0));
            let way = if p.p[5] == 1 { 1.0 } else { -1.0 };
            b.commands.entity(hub).insert(Alive::Turn(Vec3::X, p.s(4) * -way));
            b.within(hub, |b| {
                for s in [-1.0, 1.0] {
                    let x = s * (p.m(1) * 0.5 + 0.25);
                    b.add(&torus, steel.clone(), put(x, 0.0, 0.0) * Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)) * size(r, 1.2, r));
                    for k in 0..p.p[3].max(2) {
                        b.add(&cube, steel.clone(), put(x, 0.0, 0.0) * Transform::from_rotation(Quat::from_rotation_x(k as f32 * TAU / p.p[3].max(2) as f32)) * put(0.0, 0.0, -r * 0.5) * size(0.12, 0.12, r));
                    }
                }
                b.add(&cylinder, steel, Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)) * size(0.4, p.m(1) + 0.8, 0.4));
            });
        }
        Kind::Drum => {
            let holder = b.holder(at);
            b.commands.entity(holder).insert(Part(i, 0));
            let [one, two, rim] = crate::twist::Drum::new(p).build(p.skin, p.tint);
            let glow = b.glow(l.trim, 4.0);
            b.within(holder, |b| {
                for patch in [one, two] {
                    let material = b.kit.surface(b.materials, world, patch.skin, patch.tint);
                    let mesh = b.meshes.add(patch.mesh());
                    b.add(&mesh, material, Transform::default());
                }
                let mesh = b.meshes.add(rim.mesh());
                b.add(&mesh, glow, Transform::default());
            });
        }
        Kind::Sieve => {
            let s = crate::twist::Sieve::new(p);
            let holder = b.holder(at);
            b.commands.entity(holder).insert(Part(i, 0));
            let ring = b.kit.thin_torus.clone();
            let [one, two, hot, rim] = s.build(p.skin, p.tint);
            let (glow, heat) = (b.glow(l.trim, 4.0), b.glow(Vec3::new(1.0, 0.04, 0.03), 1.6));
            b.within(holder, |b| {
                for patch in [one, two] {
                    let material = b.kit.surface(b.materials, world, patch.skin, patch.tint);
                    let mesh = b.meshes.add(patch.mesh());
                    b.add(&mesh, material, Transform::default());
                }
                b.add(&ring, glow.clone(), size(s.radius, 1.0, s.radius));
                for (patch, material) in [(hot, heat), (rim, glow.clone())] {
                    if !patch.positions.is_empty() {
                        let mesh = b.meshes.add(patch.mesh());
                        b.add(&mesh, material, Transform::default());
                    }
                }
            });
            if s.wall > 0.0 {
                let glass = b.veil(Vec3::new(0.6, 0.85, 1.0), 0.14);
                let mesh = b.meshes.add(s.glass().mesh());
                let e = b.add(&mesh, glass, at);
                b.commands.entity(e).insert(NotShadowCaster);
                b.add(&cylinder, dark, at * put(0.0, s.wall * 0.5, 0.0) * size(crate::twist::POST * 2.0, s.wall, crate::twist::POST * 2.0));
                b.add(&cylinder, glow, at * put(0.0, s.wall * 0.5, 0.0) * size(crate::twist::POST * 2.04, 0.2, crate::twist::POST * 2.04));
            }
        }
        Kind::Spinner => {
            let glow = b.glow(Vec3::new(1.0, 0.16, 0.08), 5.0);
            b.add(&cylinder, dark.clone(), at * put(0.0, 0.5, 0.0) * size(1.1, 1.0, 1.1));
            b.add(&ball, glow.clone(), at * put(0.0, 1.05, 0.0) * size(0.6, 0.5, 0.6));
            for n in 0..p.p[2].max(1) as usize {
                let arm = b.holder(at);
                b.commands.entity(arm).insert(Part(i, n));
                let (dark, glow) = (dark.clone(), glow.clone());
                b.within(arm, |b| {
                    b.add(&cube, dark, size(0.52, 0.52, p.m(0)));
                    for s in [-1.0, 1.0] {
                        b.add(&cube, glow.clone(), put(s * 0.27, 0.0, 0.0) * size(0.05, 0.16, p.m(0) * 0.96));
                    }
                    b.add(&ball, glow, put(0.0, 0.0, -p.m(0) * 0.5) * size(0.62, 0.62, 0.62));
                });
            }
        }
        Kind::Crusher => {
            let (w, h, d, lift) = (p.m(0), p.m(1), p.m(2), p.m(3));
            let head = b.holder(at);
            b.commands.entity(head).insert(Part(i, 0));
            let steel = b.kit.surface(b.materials, world, Skin::Wall, 0);
            let warn = b.glow(Vec3::new(1.0, 0.55, 0.05), 3.0);
            let mesh = b.meshes.add({
                let mut p = Patch::new(Skin::Wall);
                p.cuboid(Vec3::ZERO, Vec3::new(w, h, d) * 0.5);
                p.mesh()
            });
            let shaft = dark.clone();
            b.within(head, |b| {
                b.add(&mesh, steel, Transform::default());
                b.add(&cube, warn, put(0.0, -h * 0.5 + 0.12, 0.0) * size(w + 0.06, 0.14, d + 0.06));
                b.add(&cylinder, shaft, put(0.0, h * 0.5 + lift * 0.5, 0.0) * size(w.min(d) * 0.35, lift, w.min(d) * 0.35));
            });
            let top = h + lift + 0.4;
            for s in [-1.0, 1.0] {
                b.add(&cube, dark.clone(), at * put(s * (w * 0.5 + 0.35), top * 0.5, 0.0) * size(0.35, top, 0.5));
            }
            b.add(&cube, dark, at * put(0.0, top, 0.0) * size(w + 1.1, 0.5, 0.8));
        }
        Kind::Hammer => {
            let (arm, head) = (p.m(0), p.m(1));
            let pivot = arm + head * 0.5 + 0.1;
            let holder = b.holder(at);
            b.commands.entity(holder).insert(Part(i, 0));
            let steel = b.paint(Vec3::new(0.40, 0.41, 0.45), 1.0, 0.3);
            let glow = b.glow(Vec3::new(1.0, 0.16, 0.08), 5.0);
            b.within(holder, |b| {
                b.add(&cylinder, steel.clone(), Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)) * size(head, head * 1.4, head));
                for s in [-1.0, 1.0] {
                    b.add(&cylinder, glow.clone(), put(s * head * 0.7, 0.0, 0.0) * Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)) * size(head * 0.8, 0.08, head * 0.8));
                }
                b.add(&cube, steel, put(0.0, arm * 0.5, 0.0) * size(0.16, arm, 0.16));
            });
            // The gallows it hangs from, clear of the way.
            for s in [-1.0, 1.0] {
                b.add(&cube, dark.clone(), at * put(0.0, pivot, s * (head * 0.5 + 0.5)) * size(0.5, 0.5, 0.3));
            }
            b.add(&cylinder, dark.clone(), at * put(0.0, pivot, 0.0) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)) * size(0.4, head + 1.3, 0.4));
            let post = (arm * (p.p[2] as f32).to_radians().sin().max(0.2) + head).max(5.4);
            for s in [-1.0, 1.0] {
                b.add(&cube, dark.clone(), at * put(s * post * 0.5, pivot, 0.0) * size(post, 0.24, 0.24));
                b.add(&cube, dark.clone(), at * put(s * post, pivot * 0.5 - 1.0, 0.0) * size(0.3, pivot + 2.0, 0.3));
            }
        }
        Kind::Bumper => {
            let r = p.m(0);
            let glow = b.glow(Vec3::new(1.0, 0.2, 0.6), 6.0);
            let holder = b.holder(at);
            b.commands.entity(holder).insert(Bumped(p.pos(), 0.0));
            b.within(holder, |b| {
                b.add(&cylinder, dark.clone(), put(0.0, BUMPER_HEIGHT * 0.5, 0.0) * size(r * 1.7, BUMPER_HEIGHT, r * 1.7));
                for y in [0.3, 0.62, 0.94] {
                    b.add(&torus, glow.clone(), put(0.0, y, 0.0) * size(r * 0.92, 1.2, r * 0.92));
                }
                b.add(&cylinder, glow, put(0.0, BUMPER_HEIGHT, 0.0) * size(r * 1.1, 0.12, r * 1.1));
            });
            b.light(at * Vec3::Y * 1.6, Vec3::new(1.0, 0.2, 0.6), 60_000.0, 7.0);
        }
        Kind::Gate => {
            let (w, h) = (p.m(0), p.m(1));
            let c = channel(p.p[2]);
            let holder = b.holder(at);
            b.commands.entity(holder).insert(Part(i, 0));
            let (glow, veil) = (b.glow(c, 5.0), b.veil(c, 0.18));
            b.within(holder, |b| {
                let n = (w / 0.7).round().max(2.0) as i32;
                for k in 0..=n {
                    b.add(&cube, dark.clone(), put((k as f32 / n as f32 - 0.5) * (w - 0.2), 0.0, 0.0) * size(0.16, h, 0.3));
                }
                for y in [-0.42, 0.0, 0.42] {
                    b.add(&cube, glow.clone(), put(0.0, y * h, 0.0) * size(w, 0.10, 0.36));
                }
                let e = b.add(&cube, veil, size(w, h, 0.05));
                b.commands.entity(e).insert(NotShadowCaster);
            });
            for s in [-1.0, 1.0] {
                b.add(&cube, dark.clone(), at * put(s * (w * 0.5 + 0.2), h * 0.5, 0.0) * size(0.4, h + 0.4, 0.7));
                b.add(&b.kit.rough_ball.clone(), glow.clone(), at * put(s * (w * 0.5 + 0.2), h + 0.35, 0.0) * size(0.45, 0.45, 0.45));
            }
            b.light(at * put(0.0, h * 0.5, 0.8).translation, c, 60_000.0, 9.0);
        }
        _ => {}
    }
}

/// A bumper, where it stands, and how recently it was hit (1 = now).
#[derive(Component)]
pub struct Bumped(pub Vec3, pub f32);

/// When a spring last threw someone, by piece.
#[derive(Resource, Default)]
pub struct Sprung(pub HashMap<usize, f32>);

fn move_parts(stage: Res<Stage>, racers: Query<&crate::race::Racer>, mut parts: Query<(&Part, &mut Transform, &mut Visibility)>, mut bumped: Query<(&mut Bumped, &mut Transform), Without<Part>>, time: Res<Time>) {
    for (Part(i, n), mut at, mut seen) in &mut parts {
        let Some(m) = stage.course.moving.get(*i) else { continue };
        // Falling tiles and blinking ones are drawn for a moment after they stop being there.
        let mut boxes = m.boxes(&stage.world, stage.time);
        let mut size = 1.0;
        if m.piece.kind == Kind::Crumble {
            let home = Transform { translation: m.piece.transform() * (Vec3::Y * -0.2), ..m.piece.transform() };
            match m.crumbled(&stage.world, stage.time) {
                Some(t) if t < 0.0 => {
                    let shake = Vec3::new((stage.time * 71.0).sin(), (stage.time * 59.0).cos(), (stage.time * 83.0).sin()) * 0.05;
                    boxes[0].1.translation += shake;
                }
                Some(t) if t < 1.4 => boxes = vec![(Vec3::ONE, Transform { translation: home.translation - Vec3::Y * 11.0 * t * t, rotation: home.rotation * Quat::from_rotation_x(t * 0.9) * Quat::from_rotation_z(t * 0.6), scale: Vec3::ONE })],
                Some(t) if t > CRUMBLE_BACK - 0.35 => {
                    size = ((t - CRUMBLE_BACK) / 0.35 + 1.0).clamp(0.01, 1.0);
                    boxes = vec![(Vec3::ONE, home)];
                }
                _ => {}
            }
        }
        if m.piece.kind == Kind::Blinker {
            let left = m.blink(stage.time);
            if left > 0.0 {
                // Flickers before it goes.
                size = if left < 0.6 && (left * 12.0).fract() < 0.4 { 0.94 } else { 1.0 };
            } else if left > -0.25 {
                size = (left + 0.25) * 4.0;
                boxes = vec![(Vec3::ONE, Transform { translation: m.piece.transform() * (Vec3::Y * -0.2), ..m.piece.transform() })];
            }
        }
        if m.piece.kind == Kind::Sieve {
            // Floors everybody here has dropped through are out of the camera's way.
            let near = |r: &&crate::race::Racer| r.seat.is_some() && r.run.pos.xz().distance(m.piece.pos().xz()) < m.piece.m(0) + 7.0;
            let mut here = racers.iter().filter(near).peekable();
            let passed = here.peek().is_some() && here.all(|r| r.run.pos.y < m.piece.pos().y - 0.5);
            let step = time.delta_secs() * 6.0;
            size = if passed { at.scale.x - step } else { at.scale.x + step }.clamp(0.0, 1.0);
        }
        match boxes.get(*n) {
            Some(_) if size <= 0.0 => {
                at.scale = Vec3::splat(0.001);
                seen.set_if_neq(Visibility::Hidden);
            }
            Some((_, pose)) => {
                *at = pose.with_scale(Vec3::splat(size.max(0.001)));
                seen.set_if_neq(Visibility::Inherited);
            }
            None => *seen = Visibility::Hidden,
        }
    }
    for (mut hit, mut at) in &mut bumped {
        hit.1 = (hit.1 - time.delta_secs() * 4.0).max(0.0);
        let k = hit.1 * (hit.1 * 9.0).sin().abs();
        at.scale = Vec3::new(1.0 + 0.28 * k, 1.0 - 0.1 * k, 1.0 + 0.28 * k);
    }
}

fn animate(stage: Res<Stage>, racers: Query<&crate::race::Racer>, time: Res<Time>, sprung: Res<Sprung>, mut things: Query<(&Alive, &mut Transform, &mut Visibility)>) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    let level = &stage.course.level;
    // Through it, the camera looks back from behind the curtain in the goal: gone, then, or all is pale.
    let through = racers.iter().any(|r| r.seat.is_some()) && racers.iter().filter(|r| r.seat.is_some()).all(|r| r.run.finished.is_some());
    let show = |on: bool| if on { Visibility::Inherited } else { Visibility::Hidden };
    let float = |at: &mut Transform, index: usize| {
        let base = level.pieces.get(index).map_or(Vec3::ZERO, |p| p.pos());
        at.translation = base + Vec3::Y * (0.95 + 0.12 * (now * 2.2 + index as f32).sin());
        at.rotation = Quat::from_rotation_y(now * 1.8 + index as f32);
    };
    for (alive, mut at, mut seen) in &mut things {
        match *alive {
            Alive::Spin(round) => at.rotate_y(dt * TAU / round),
            Alive::Turn(axis, round) => at.rotation = Quat::from_axis_angle(axis, if stage.time > 0.0 { stage.time } else { now } * TAU / round),
            Alive::Pulse(phase) => at.translation += Vec3::Y * (now * 3.0 + phase).sin() * dt * 0.06,
            Alive::Gem(index, seat) => {
                float(&mut at, index);
                seen.set_if_neq(show(!stage.taken.get(seat).is_some_and(|t| t.gems.get(index) == Some(&true))));
            }
            Alive::Relic(index, seat) => {
                float(&mut at, index);
                seen.set_if_neq(show(!stage.taken.get(seat).is_some_and(|t| t.relic)));
            }
            Alive::Clock(index, seat) => {
                float(&mut at, index);
                seen.set_if_neq(show(!stage.taken.get(seat).is_some_and(|t| t.clocks.contains(&index))));
            }
            Alive::Power(index) => {
                float(&mut at, index);
                seen.set_if_neq(show(stage.world.there(index, POWER_BACK)));
            }
            Alive::Beam(index) => *seen = show(level.pieces.get(index).is_some_and(|p| laser_on(p, stage.time))),
            Alive::Switch(n) => {
                let open = stage.world.opened(n, stage.time);
                at.translation.y = 0.16 - 0.12 * open;
            }
            Alive::Check(index) => {
                let passed = stage.taken.iter().all(|t| t.check == Some(index)) && !stage.taken.is_empty();
                seen.set_if_neq(show(!passed));
            }
            Alive::Goal => {
                let locked = stage.course.gems > 0 && !stage.taken.iter().any(|t| t.gems.iter().filter(|g| **g).count() == stage.course.gems);
                seen.set_if_neq(show(!through && (!locked || (now * 2.0).fract() < 0.5)));
            }
            Alive::Spring(index) => {
                let t = sprung.0.get(&index).map_or(9.0, |t| now - t);
                at.translation.y = 0.42 + 0.7 * (-t * 7.0).exp() * (t * 22.0).cos().abs();
            }
            Alive::Sheet(index) => {
                let t = sprung.0.get(&index).map_or(9.0, |t| now - t);
                at.translation.y = 0.02 - 0.55 * (-t * 6.0).exp() * (t * 26.0).cos();
            }
            Alive::Saw(index) => {
                if let Some(p) = level.pieces.get(index) {
                    at.translation = p.transform() * saw_at(p, stage.time);
                    at.rotation = p.turn() * Quat::from_rotation_x(now * -14.0);
                }
            }
            Alive::Swing(index) => {
                if let Some(p) = level.pieces.get(index) {
                    at.rotation = p.turn() * swing(p, stage.time).1;
                }
            }
            Alive::Key(index, seat) => {
                float(&mut at, index);
                let bit = level.pieces.get(index).map_or(0, |p| p.p[0]);
                seen.set_if_neq(show(stage.taken.get(seat).is_none_or(|t| t.keys >> bit & 1 == 0)));
            }
            Alive::Drift(phase, way) => {
                let k = (now * 0.42 + phase).fract();
                at.translation = way * k;
                let fade = (k * 5.0).min((1.0 - k) * 4.0).clamp(0.01, 1.0);
                let _ = fade;
                seen.set_if_neq(show(k > 0.03 && k < 0.97));
            }
        }
    }
}

/// Arrows run along pads and belts.
fn scroll(kit: Res<Kit>, time: Res<Time>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let t = time.elapsed_secs();
    for (pad, speed) in [(&kit.arrows, 1.6), (&kit.belt, 1.0)] {
        if let Some(mut m) = materials.get_mut(pad) {
            m.uv_transform = bevy::math::Affine2::from_translation(Vec2::new(0.0, (t * speed).fract()));
        }
    }
}

pub const HALF_TURN: f32 = PI;
