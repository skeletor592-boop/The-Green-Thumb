//! Drawing by asking. Games build shapes once ([`Sculpt`]), then say each frame what stands
//! where ([`Easel::put`]) and what shines ([`Easel::lamp`]); entities are reused behind it.
//! What does not move is built into the scene once ([`Easel::build`]). The one camera is
//! [`Eye`], and [`Easel::air`] says what sky, sun and haze it looks through.

use crate::{
    app::playing,
    save::Settings,
    sky::{SkyMaps, color, sky_maps, with_mips},
};
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::RenderAssetUsages,
    camera::Hdr,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver, ShadowFilteringMethod, Skybox},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    core_pipeline::prepass::{DepthPrepass, NormalPrepass},
    pbr::{ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    post_process::bloom::Bloom,
    prelude::*,
    render::{
        render_resource::{Face, TextureFormat},
        view::{ColorGrading, Tonemapping},
    },
    window::PrimaryWindow,
};
pub use oz_core::texture::Surface;
use oz_engine::{frugal::FrugalPlugin, small::{Share, Small, SmallPlugin, keep_pace}, swift::{SwiftPlugin, glow}};
use std::{
    collections::HashMap,
    f32::consts::{PI, TAU},
    sync::{Arc, Mutex},
};

// ---- Shapes -------------------------------------------------------------------------------

/// What a mesh is made of: the layer of its [`Surface`], that and [`WET`], or one of these.
const SHINES: u32 = 99;
const MIST: u32 = 98;
const WET: u32 = 200;

/// Whether it is light rather than a thing.
fn airy(layer: u32) -> bool {
    layer == SHINES || layer == MIST
}

#[derive(Default, Clone)]
struct Skin {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// A shape put together from simple ones, each with a color, a surface, or its own light.
#[derive(Clone)]
pub struct Sculpt {
    /// By surface; the shining parts by themselves.
    solid: HashMap<u32, (Surface, Skin)>,
    shine: Skin,
    /// Light that lies on things or hangs in the air.
    mist: Skin,
    surface: Surface,
    wet: bool,
    glow: f32,
    /// Everything added is placed in here first.
    pub at: Transform,
}

impl Default for Sculpt {
    fn default() -> Self {
        Self { solid: HashMap::new(), shine: Skin::default(), mist: Skin::default(), surface: Surface::Plain, wet: false, glow: 0.0, at: Transform::IDENTITY }
    }
}

impl Sculpt {
    pub fn new() -> Self {
        Self::default()
    }

    /// What follows is made of this.
    pub fn of(&mut self, surface: Surface) -> &mut Self {
        (self.surface, self.glow, self.wet) = (surface, 0.0, false);
        self
    }
    /// The same, but wet, or polished: lamps are mirrored in it.
    pub fn wet(&mut self, surface: Surface) -> &mut Self {
        self.of(surface).wet = true;
        self
    }
    /// What follows shines this many times as bright as white.
    pub fn glow(&mut self, power: f32) -> &mut Self {
        self.glow = power;
        self
    }
    /// What follows is plain and does not shine.
    pub fn plain(&mut self) -> &mut Self {
        self.of(Surface::Plain)
    }

    pub fn add(&mut self, mesh: Mesh, at: Transform, tint: Vec3) -> &mut Self {
        let m = self.at.to_matrix() * at.to_matrix();
        let turn = Mat3::from_mat4(m).inverse().transpose();
        let skin = if self.glow > 0.0 { &mut self.shine } else { &mut self.solid.entry(self.surface.layer() + if self.wet { WET } else { 0 }).or_insert_with(|| (self.surface, Skin::default())).1 };
        let (Some(VertexAttributeValues::Float32x3(p)), Some(VertexAttributeValues::Float32x3(n))) = (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.attribute(Mesh::ATTRIBUTE_NORMAL)) else { return self };
        let first = skin.positions.len() as u32;
        skin.positions.extend(p.iter().map(|v| m.transform_point3(Vec3::from(*v)).to_array()));
        skin.normals.extend(n.iter().map(|v| (turn * Vec3::from(*v)).normalize_or(Vec3::Y).to_array()));
        let c = if self.glow > 0.0 { deep(tint * self.glow) } else { tint };
        skin.colors.resize(skin.positions.len(), [c.x, c.y, c.z, 1.0]);
        let start = skin.indices.len();
        match mesh.indices() {
            Some(i) => skin.indices.extend(i.iter().map(|i| i as u32 + first)),
            None => skin.indices.extend(first..skin.positions.len() as u32),
        }
        if m.determinant() < 0.0 {
            skin.indices[start..].as_chunks_mut::<3>().0.iter_mut().for_each(|t| t.swap(1, 2));
        }
        self
    }

    /// A soft patch of light on something: bright in the middle, nothing at the edge. It lies
    /// across `normal`, and is `long` in one direction and `wide` in the other.
    pub fn pool(&mut self, centre: Vec3, normal: Vec3, long: Vec3, wide: f32, tint: Vec3) -> &mut Self {
        let side = normal.cross(long).normalize_or(Vec3::X) * wide;
        const ROUND: usize = 20;
        const STEPS: usize = 5;
        let at = |step: usize, i: usize| {
            let (r, a) = (step as f32 / STEPS as f32, i as f32 / ROUND as f32 * TAU);
            (centre + (long * a.cos() + side * a.sin()) * r, tint * (1.0 - r).powi(2) * (1.0 + r * 2.0))
        };
        for step in 0..STEPS {
            for i in 0..ROUND {
                self.lit([at(step, i), at(step + 1, i), at(step + 1, i + 1), at(step, i + 1)]);
            }
        }
        self
    }
    /// The light one sees in the air under a lamp, fading on its way.
    pub fn shaft(&mut self, from: Vec3, to: Vec3, r0: f32, r1: f32, tint: Vec3) -> &mut Self {
        let along = Quat::from_rotation_arc(Vec3::Y, (to - from).normalize_or(Vec3::Y));
        const ROUND: usize = 14;
        const STEPS: usize = 4;
        let at = |step: usize, i: usize| {
            let (k, a) = (step as f32 / STEPS as f32, i as f32 / ROUND as f32 * TAU);
            (from.lerp(to, k) + along * Vec3::new(a.cos(), 0.0, a.sin()) * (r0 + (r1 - r0) * k), tint * (1.0 - k).powi(2))
        };
        for step in 0..STEPS {
            for i in 0..ROUND {
                self.lit([at(step, i), at(step + 1, i), at(step + 1, i + 1), at(step, i + 1)]);
            }
        }
        self
    }
    /// A four-cornered piece of light, each corner as bright as it says.
    pub fn lit(&mut self, corners: [(Vec3, Vec3); 4]) -> &mut Self {
        let first = self.mist.positions.len() as u32;
        for (p, c) in corners {
            self.mist.positions.push(self.at.transform_point(p).to_array());
            self.mist.normals.push([0.0, 1.0, 0.0]);
            self.mist.colors.push([c.x, c.y, c.z, 1.0]);
        }
        self.mist.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        self
    }

    pub fn block(&mut self, centre: Vec3, size: Vec3, tint: Vec3) -> &mut Self {
        self.add(Cuboid::from_size(size).into(), Transform::from_translation(centre), tint)
    }
    pub fn block_at(&mut self, at: Transform, size: Vec3, tint: Vec3) -> &mut Self {
        self.add(Cuboid::from_size(size).into(), at, tint)
    }
    pub fn ball(&mut self, centre: Vec3, radii: Vec3, tint: Vec3) -> &mut Self {
        self.add(Sphere::new(1.0).mesh().uv(20, 12), Transform::from_translation(centre).with_scale(radii), tint)
    }
    /// Few corners, for things that are small or far.
    pub fn gem(&mut self, centre: Vec3, radii: Vec3, tint: Vec3) -> &mut Self {
        let (r, t) = (radii, centre);
        let tips = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z];
        let mut mesh = (Vec::new(), Vec::new());
        for i in 0..4 {
            for up in [Vec3::Y, Vec3::NEG_Y] {
                let (a, b) = if up.y > 0.0 { (tips[(i + 1) % 4], tips[i]) } else { (tips[i], tips[(i + 1) % 4]) };
                let n = ((a + b + up) / r).normalize();
                for v in [a, b, up] {
                    mesh.0.push((v * r).to_array());
                    mesh.1.push(n.to_array());
                }
            }
        }
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, mesh.0).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, mesh.1);
        self.add(mesh, Transform::from_translation(t), tint)
    }
    /// A round bar from one point to another, as thick at each end as said.
    pub fn rod(&mut self, from: Vec3, to: Vec3, r0: f32, r1: f32, tint: Vec3) -> &mut Self {
        let along = to - from;
        let at = Transform::from_translation((from + to) * 0.5).with_rotation(Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y)));
        let mesh = ConicalFrustum { radius_top: r1.max(1e-3), radius_bottom: r0.max(1e-3), height: along.length() }.mesh().resolution(if r0.max(r1) > 3.0 { 48 } else if r0.max(r1) > 0.45 { 36 } else { 16 }).build();
        self.add(mesh, at, tint)
    }
    pub fn ring(&mut self, centre: Vec3, axis: Vec3, radius: f32, thick: f32, tint: Vec3) -> &mut Self {
        let mesh = Torus { minor_radius: thick, major_radius: radius }.mesh().minor_resolution(8).major_resolution(if radius > 3.0 { 72 } else if radius > 0.7 { 56 } else { 28 }).build();
        self.add(mesh, Transform::from_translation(centre).with_rotation(Quat::from_rotation_arc(Vec3::Y, axis.normalize_or(Vec3::Y))), tint)
    }
    /// Parts painted the way Opnix Zone's other games paint them.
    pub fn parts<'a>(&mut self, parts: impl IntoIterator<Item = &'a oz_core::model::Part>) -> &mut Self {
        use oz_core::model::Shape;
        for p in parts {
            let c = Color::srgb_from_array(p.paint.rgb()).to_linear();
            let c = Vec3::new(c.red, c.green, c.blue);
            if p.paint.unlit() {
                self.glow(1.0);
            } else {
                self.of(p.paint.surface());
            }
            let at = Transform { translation: p.pos, rotation: p.rot, scale: p.size };
            match p.shape {
                Shape::Cube => self.add(Cuboid::from_length(1.0).into(), at, c),
                Shape::Shard => self.add(Sphere::new(1.0).mesh().uv(10, 6), at, c),
                Shape::Cylinder => self.add(Cylinder::new(0.5, 1.0).mesh().resolution(14).build(), at, c),
                Shape::Cone => self.add(Cone { radius: 0.5, height: 1.0 }.mesh().resolution(14).build(), at, c),
            };
        }
        self.plain()
    }
    /// A flat plate in the plane of these corners, seen from both sides.
    pub fn plate(&mut self, corners: &[Vec3], tint: Vec3) -> &mut Self {
        let n = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or(Vec3::Y);
        let (mut p, mut norm, mut i) = (Vec::new(), Vec::new(), Vec::new());
        for n in [n, -n] {
            let first = p.len() as u32;
            p.extend(corners.iter().map(|c| (*c + n * 0.002).to_array()));
            norm.extend(corners.iter().map(|_| n.to_array()));
            for k in 1..corners.len() as u32 - 1 {
                i.extend(if first == 0 { [first, first + k, first + k + 1] } else { [first, first + k + 1, first + k] });
            }
        }
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, norm).with_inserted_indices(Indices::U32(i));
        self.add(mesh, Transform::IDENTITY, tint)
    }
    /// The same shape on the other side of the YZ plane too.
    pub fn both(&mut self, make: impl Fn(&mut Sculpt)) -> &mut Self {
        make(self);
        let was = self.at;
        self.at = was * Transform::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        make(self);
        self.at = was;
        self
    }

    fn meshes(self) -> Vec<(u32, Mesh)> {
        let mut out: Vec<_> = self.solid.into_iter().map(|(layer, (s, skin))| (layer, skin.mesh(s))).collect();
        for (layer, skin) in [(SHINES, self.shine), (MIST, self.mist)] {
            if !skin.positions.is_empty() {
                out.push((layer, skin.mesh(Surface::Plain)));
            }
        }
        out
    }
}

impl Skin {
    /// Textures are laid on from whichever side a face looks to, in metres.
    fn mesh(self, surface: Surface) -> Mesh {
        let (mut uv, mut tangents) = (Vec::new(), Vec::new());
        let tile = surface.tile();
        for (p, n) in self.positions.iter().zip(&self.normals) {
            let (a, p) = (Vec3::from(*n).abs(), Vec3::from(*p));
            let (u, v, t) = if a.y > a.x && a.y > a.z { (p.x, p.z, Vec3::X) } else if a.x > a.z { (p.z, -p.y, Vec3::Z) } else { (p.x, -p.y, Vec3::X) };
            uv.push([u / tile, v / tile]);
            let t = t.reject_from(Vec3::from(*n)).normalize_or(Vec3::X);
            tangents.push([t.x, t.y, t.z, 1.0]);
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

// ---- Paint --------------------------------------------------------------------------------

/// How a shape is colored when it is put somewhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    /// As it was made.
    Own,
    /// As it was made, times this; above 1 it burns.
    Tint(Vec3),
    /// All of it this light, seen from any side.
    Light(Vec3),
    /// Light you can see through.
    Haze(Vec3),
    /// Like polished metal.
    Metal(Vec3),
}

type Key = (u8, [i16; 3], u32);

impl Paint {
    /// Colors are rounded so that few materials do for everything.
    fn key(self, layer: u32) -> Key {
        let q = |v: Vec3| v.to_array().map(|c| if c < 1.0 { (c * 24.0).round() as i16 } else { 24 + ((c - 1.0) * 5.0).round().min(600.0) as i16 });
        match self {
            _ if layer == MIST => (0, [24; 3], layer),
            Paint::Own => (0, [24; 3], layer),
            Paint::Tint(c) => (0, q(c), layer),
            Paint::Light(c) => (1, q(deep(c)), 0),
            Paint::Haze(c) => (2, q(deep(c)), 0),
            Paint::Metal(c) => (3, q(c), layer),
        }
    }
}

fn color_of(key: Key) -> Vec3 {
    let f = |i: i16| if i < 24 { i as f32 / 24.0 } else { 1.0 + (i - 24) as f32 / 5.0 };
    Vec3::new(f(key.1[0]), f(key.1[1]), f(key.1[2]))
}

/// The color light needs to still look like `c` on the screen: what is bright washes out, so it
/// starts out deeper, and very bright light is held back a little.
pub fn deep(c: Vec3) -> Vec3 {
    let top = c.max_element();
    if top <= 0.0 {
        return Vec3::ZERO;
    }
    (c / top).powf(2.1) * if top > 1.0 { top.powf(0.75) } else { top }
}

fn linear(c: Vec3) -> Color {
    Color::LinearRgba(LinearRgba::rgb(c.x, c.y, c.z))
}

// ---- The easel ----------------------------------------------------------------------------

/// What the world is seen through and lit by.
#[derive(Clone)]
pub struct Air {
    /// Two airs with the same name are the same; skies are kept by it.
    pub name: String,
    pub sky: fn(Vec3) -> Vec3,
    pub sun_from: Vec3,
    pub sun: Vec3,
    pub lux: f32,
    /// How much light comes from all of the sky.
    pub fill: f32,
    pub fog: Vec3,
    pub fog_far: f32,
    pub shadow_far: f32,
}

#[derive(Component)]
pub struct Eye;

/// Whatever belongs to the place being played in; goes when a new one is built.
#[derive(Component)]
pub struct Built;

#[derive(Component)]
struct Drawn(Key);

#[derive(Component)]
struct Lamp;

#[derive(Component)]
struct Beamer;

#[derive(Component)]
struct Sun;

struct Lit {
    at: Vec3,
    color: Vec3,
    power: f32,
    reach: f32,
}

type Shapes = Vec<(u32, Handle<Mesh>)>;

/// Skies being made on another thread, and those that are ready.
type Desk = Arc<Mutex<Option<(String, SkyMaps)>>>;

#[derive(Resource, Default)]
pub struct Easel {
    shapes: HashMap<String, Shapes>,
    fresh: Vec<(String, Sculpt)>,
    queue: Vec<(String, Transform, Paint, bool)>,
    lamps: Vec<Lit>,
    spots: Vec<(Lit, Vec3, f32)>,
    /// Darkens corners and where things touch, at the highest quality.
    pub corners: bool,
    building: Vec<Sculpt>,
    clearing: bool,
    materials: HashMap<Key, Handle<StandardMaterial>>,
    grains: HashMap<u32, (Handle<Image>, Handle<Image>)>,
    pub air: Option<Air>,
    skies: HashMap<String, [Handle<Image>; 3]>,
    making: Option<Desk>,
    wearing: Option<String>,
    /// Where the camera is.
    pub eye: Transform,
    /// Sideways, in degrees; from the settings unless a game widens it.
    pub wider: f32,
    /// How tall the view is now, in radians.
    pub fov: f32,
    /// 0..1: brightness of the picture, for fades.
    pub dim: f32,
}

impl Easel {
    /// Gives a shape a name. Do this once.
    pub fn shape(&mut self, name: impl Into<String>, sculpt: Sculpt) {
        self.fresh.push((name.into(), sculpt));
    }
    pub fn knows(&self, name: &str) -> bool {
        self.shapes.contains_key(name) || self.fresh.iter().any(|(n, _)| n == name)
    }
    /// This frame, that shape stands here.
    pub fn put(&mut self, name: &str, at: Transform, paint: Paint) {
        self.queue.push((name.into(), at, paint, true));
    }
    /// The same without a shadow, for small or bright things.
    pub fn put_light(&mut self, name: &str, at: Transform, paint: Paint) {
        self.queue.push((name.into(), at, paint, false));
    }
    /// A bar of light between two points.
    pub fn beam(&mut self, from: Vec3, to: Vec3, thick: f32, paint: Paint) {
        let along = to - from;
        self.put_light("rod", Transform::from_translation((from + to) * 0.5).with_rotation(Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y))).with_scale(Vec3::new(thick, along.length().max(1e-3), thick)), paint);
    }
    /// This frame, light comes from here. The strongest near the camera are kept.
    pub fn lamp(&mut self, at: Vec3, color: Vec3, power: f32, reach: f32) {
        self.lamps.push(Lit { at, color, power, reach });
    }
    /// A floodlight that throws shadows, from here to there, `wide` in radians. The first two asked
    /// for are lit.
    pub fn spot(&mut self, at: Vec3, to: Vec3, color: Vec3, power: f32, reach: f32, wide: f32) {
        self.spots.push((Lit { at, color, power, reach }, to, wide));
    }
    /// Takes down what was built before.
    pub fn clear(&mut self) {
        self.clearing = true;
        self.building.clear();
    }
    /// Puts something up to stay.
    pub fn build(&mut self, sculpt: Sculpt) {
        self.building.push(sculpt);
    }
    pub fn sky_ready(&self) -> bool {
        self.air.as_ref().is_none_or(|a| self.wearing.as_ref() == Some(&a.name))
    }

    fn material(&mut self, key: Key, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Handle<StandardMaterial> {
        if let Some(m) = self.materials.get(&key) {
            return m.clone();
        }
        let c = color_of(key);
        let grain = Surface::ALL.get(key.2 as usize % WET as usize).filter(|s| **s != Surface::Plain).map(|s| {
            self.grains
                .entry(key.2)
                .or_insert_with(|| {
                    let maps = oz_core::texture::generate(*s);
                    let flat = |v: Vec<[u8; 4]>| v.into_flattened();
                    let opaque = maps.detail.iter().map(|p| [p[0], p[1], p[2], 255]).collect();
                    (images.add(with_mips(flat(opaque), oz_core::texture::SIZE, TextureFormat::Rgba8UnormSrgb)), images.add(with_mips(flat(maps.normal), oz_core::texture::SIZE, TextureFormat::Rgba8Unorm)))
                })
                .clone()
        });
        let shiny = matches!(Surface::ALL.get(key.2 as usize % WET as usize), Some(Surface::Tiles | Surface::Panel | Surface::Lino | Surface::Sheet | Surface::Tread | Surface::Asphalt));
        let base = StandardMaterial { base_color: linear(c), base_color_texture: grain.as_ref().map(|g| g.0.clone()), normal_map_texture: grain.map(|g| g.1), perceptual_roughness: if key.2 >= WET { 0.16 } else if shiny { 0.38 } else { 0.72 }, reflectance: if key.2 >= WET { 0.75 } else { 0.35 }, ..default() };
        let m = materials.add(match (key.0, key.2) {
            (_, MIST) => StandardMaterial { unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Add, cull_mode: None, ..default() },
            (0, SHINES) | (1, _) => StandardMaterial { base_color: linear(c), unlit: true, fog_enabled: false, ..default() },
            (2, _) => StandardMaterial { base_color: linear(c), unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Add, cull_mode: None, ..default() },
            (3, _) => StandardMaterial { metallic: 0.85, perceptual_roughness: 0.28, ..base },
            _ => StandardMaterial { cull_mode: Some(Face::Back), ..base },
        });
        self.materials.insert(key, m.clone());
        m
    }
}

fn hang(commands: &mut Commands, easel: &mut Easel, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, old: &Query<Entity, With<Built>>) {
    if std::mem::take(&mut easel.clearing) {
        for e in old {
            commands.entity(e).despawn();
        }
    }
    for sculpt in std::mem::take(&mut easel.building) {
        for (surface, mesh) in sculpt.meshes() {
            let material = easel.material(Paint::Own.key(surface), materials, images);
            let mut e = commands.spawn((Built, Mesh3d(meshes.add(mesh)), MeshMaterial3d(material), Transform::default()));
            if airy(surface) {
                e.insert((NotShadowCaster, NotShadowReceiver));
            }
        }
    }
    for (name, sculpt) in std::mem::take(&mut easel.fresh) {
        let shapes = sculpt.meshes().into_iter().map(|(s, m)| (s, meshes.add(m))).collect();
        easel.shapes.insert(name, shapes);
    }
}

/// Turns what was asked for this frame into things on the screen.
fn paint(
    mut commands: Commands,
    mut easel: ResMut<Easel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    old: Query<Entity, With<Built>>,
    mut drawn: Query<(Entity, &Drawn, &Mesh3d, &mut Transform, &mut Visibility), (Without<Lamp>, Without<Eye>, Without<Beamer>)>,
    mut lamps: Query<(&mut PointLight, &mut Transform), (With<Lamp>, Without<Eye>, Without<Beamer>)>,
    mut beamers: Query<(&mut SpotLight, &mut Transform), (With<Beamer>, Without<Eye>)>,
    settings: Res<Settings>,
    mut eyes: Query<&mut Transform, With<Eye>>,
) {
    hang(&mut commands, &mut easel, &mut meshes, &mut materials, &mut images, &old);
    let mut free: HashMap<(AssetId<Mesh>, Key), Vec<Entity>> = HashMap::new();
    for (e, d, mesh, ..) in &drawn {
        free.entry((mesh.0.id(), d.0)).or_default().push(e);
    }
    for (name, at, how, shadow) in std::mem::take(&mut easel.queue) {
        let Some(shapes) = easel.shapes.get(&name).cloned() else { continue };
        if !at.is_finite() {
            continue;
        }
        for (surface, mesh) in shapes {
            let mut key = how.key(surface);
            if !shadow {
                key.0 |= 128;
            }
            if let Some(e) = free.get_mut(&(mesh.id(), key)).and_then(Vec::pop) {
                if let Ok((.., mut t, mut seen)) = drawn.get_mut(e) {
                    t.set_if_neq(at);
                    seen.set_if_neq(Visibility::Inherited);
                }
                continue;
            }
            let material = easel.material((key.0 & 127, key.1, key.2), &mut materials, &mut images);
            let mut e = commands.spawn((Drawn(key), Mesh3d(mesh), MeshMaterial3d(material), at));
            if !shadow || airy(surface) || matches!(how, Paint::Light(_) | Paint::Haze(_)) {
                e.insert((NotShadowCaster, NotShadowReceiver));
            }
        }
    }
    // Those left over wait out of sight; when there are many, they go.
    for spare in free.into_values() {
        for (i, e) in spare.into_iter().enumerate() {
            if i > 24 {
                commands.entity(e).despawn();
            } else if let Ok((.., mut seen)) = drawn.get_mut(e) {
                seen.set_if_neq(Visibility::Hidden);
            }
        }
    }
    let eye = easel.eye;
    for mut t in &mut eyes {
        t.set_if_neq(eye);
    }
    let mut lit = std::mem::take(&mut easel.lamps);
    let worth = |l: &Lit| l.power * l.color.max_element() / (4.0 + l.at.distance_squared(eye.translation + eye.forward() * 4.0));
    lit.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
    let mut lit = lit.into_iter();
    for (mut light, mut at) in &mut lamps {
        match lit.next() {
            Some(l) => {
                at.translation = l.at;
                (light.color, light.intensity, light.range) = (linear(l.color), l.power * 1000.0, l.reach);
            }
            None if light.intensity > 0.0 => light.intensity = 0.0,
            None => {}
        }
    }
    let shadows = settings.on("shadows") && settings.pick("quality") > 1;
    let mut spots = std::mem::take(&mut easel.spots).into_iter();
    for (mut light, mut at) in &mut beamers {
        match spots.next() {
            Some((l, to, wide)) => {
                *at = facing(l.at, to - l.at);
                (light.color, light.intensity, light.range) = (linear(l.color), l.power * 1000.0, l.reach);
                (light.outer_angle, light.inner_angle) = (wide, wide * 0.7);
                if light.shadow_maps_enabled != shadows {
                    light.shadow_maps_enabled = shadows;
                }
            }
            None if light.intensity > 0.0 => (light.intensity, light.shadow_maps_enabled) = (0.0, false),
            None => {}
        }
    }
}

const LAMPS: usize = 14;
/// Lights that throw shadows, besides the sun.
const BEAMERS: usize = 2;

/// Shapes every game has.
fn basics(easel: &mut Easel) {
    let one = |f: &dyn Fn(&mut Sculpt)| {
        let mut s = Sculpt::new();
        f(&mut s);
        s
    };
    easel.shape("cube", one(&|s| { s.block(Vec3::ZERO, Vec3::ONE, Vec3::ONE); }));
    easel.shape("ball", one(&|s| { s.ball(Vec3::ZERO, Vec3::ONE, Vec3::ONE); }));
    easel.shape("gem", one(&|s| { s.gem(Vec3::ZERO, Vec3::ONE, Vec3::ONE); }));
    easel.shape("rod", one(&|s| { s.rod(Vec3::NEG_Y * 0.5, Vec3::Y * 0.5, 1.0, 1.0, Vec3::ONE); }));
    easel.shape("cone", one(&|s| { s.rod(Vec3::NEG_Y * 0.5, Vec3::Y * 0.5, 1.0, 0.01, Vec3::ONE); }));
    easel.shape("ring", one(&|s| { s.ring(Vec3::ZERO, Vec3::Y, 1.0, 0.04, Vec3::ONE); }));
    easel.shape("hoop", one(&|s| { s.ring(Vec3::ZERO, Vec3::Y, 1.0, 0.16, Vec3::ONE); }));
}

/// Stands up what `draw` puts, once and for good, under `root`: for a look at a game's own things
/// from outside of the game.
pub fn still(draw: impl FnOnce(&mut Easel), root: Entity, commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    let mut easel = Easel::default();
    basics(&mut easel);
    draw(&mut easel);
    let queue = std::mem::take(&mut easel.queue);
    for (name, sculpt) in std::mem::take(&mut easel.fresh) {
        if queue.iter().any(|q| q.0 == name) {
            let shapes = sculpt.meshes().into_iter().map(|(s, m)| (s, meshes.add(m))).collect();
            easel.shapes.insert(name, shapes);
        }
    }
    for (name, at, how, shadow) in queue {
        for (surface, mesh) in easel.shapes.get(&name).cloned().unwrap_or_default() {
            let material = easel.material(how.key(surface), materials, images);
            let mut e = commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), at, ChildOf(root)));
            if !shadow || airy(surface) || matches!(how, Paint::Light(_) | Paint::Haze(_)) {
                e.insert((NotShadowCaster, NotShadowReceiver));
            }
        }
    }
}

fn set_up(mut commands: Commands, mut easel: ResMut<Easel>) {
    easel.dim = 1.0;
    easel.eye = Transform::from_xyz(0.0, 2.0, 8.0);
    basics(&mut easel);
    commands.spawn((
        Eye,
        Small,
        Camera3d::default(),
        bevy::core_pipeline::prepass::DepthPrepass,
        Msaa::Off,
        Hdr,
        Projection::Perspective(PerspectiveProjection { near: 0.05, far: 4_000.0, ..default() }),
        Tonemapping::AcesFitted,
        ColorGrading::default(),
        Transform::default(),
        #[cfg(feature = "audio")]
        SpatialListener::new(0.35),
    ));
    commands.spawn((Sun, DirectionalLight { shadow_depth_bias: 0.03, shadow_normal_bias: 1.4, illuminance: 0.0, ..default() }, Transform::default()));
    for _ in 0..LAMPS {
        commands.spawn((Lamp, PointLight { intensity: 0.0, radius: 0.1, ..default() }, Transform::default()));
    }
    for _ in 0..BEAMERS {
        commands.spawn((Beamer, SpotLight { intensity: 0.0, radius: 0.1, shadow_depth_bias: 0.02, ..default() }, Transform::default()));
    }
}

/// Wears the sky that was asked for as soon as it is made.
fn breathe(
    mut commands: Commands,
    mut easel: ResMut<Easel>,
    mut images: ResMut<Assets<Image>>,
    settings: Res<Settings>,
    eyes: Query<Entity, With<Eye>>,
    mut suns: Query<(Entity, &mut DirectionalLight, &mut Transform), With<Sun>>,
    mut had: Local<Option<(String, bool)>>,
) {
    let done = easel.making.as_ref().and_then(|d| d.try_lock().ok()?.take());
    if let Some((name, maps)) = done {
        easel.skies.insert(name, [images.add(maps.sky), images.add(maps.specular), images.add(maps.diffuse)]);
        easel.making = None;
    }
    let Some(air) = easel.air.clone() else { return };
    if !easel.skies.contains_key(&air.name) {
        if easel.making.is_none() {
            let desk = Desk::default();
            easel.making = Some(desk.clone());
            let (name, sky) = (air.name.clone(), air.sky);
            std::thread::spawn(move || {
                let maps = sky_maps(&sky, 320);
                *desk.lock().unwrap_or_else(|e| e.into_inner()) = Some((name, maps));
            });
        }
        return;
    }
    let shadows = settings.on("shadows") && settings.pick("quality") > 0;
    if had.as_ref() == Some(&(air.name.clone(), shadows)) {
        return;
    }
    *had = Some((air.name.clone(), shadows));
    easel.wearing = Some(air.name.clone());
    let [sky, specular, diffuse] = easel.skies[&air.name].clone();
    for e in &eyes {
        commands.entity(e).insert((
            Skybox { image: Some(sky.clone()), brightness: 850.0, rotation: Quat::IDENTITY },
            EnvironmentMapLight { diffuse_map: diffuse.clone(), specular_map: specular.clone(), intensity: 700.0 * air.fill, ..default() },
            DistanceFog { color: color(air.fog), directional_light_color: color(air.sun * 0.3), directional_light_exponent: 20.0, falloff: FogFalloff::Exponential { density: 1.0 / air.fog_far } },
        ));
    }
    for (e, mut light, mut at) in &mut suns {
        (light.color, light.illuminance, light.shadow_maps_enabled) = (color(air.sun), air.lux, shadows && air.lux > 50.0);
        *at = Transform::default().looking_to(-air.sun_from, if air.sun_from.y.abs() > 0.99 { Vec3::X } else { Vec3::Y });
        let fine = settings.pick("quality") > 2;
        commands.entity(e).insert(CascadeShadowConfigBuilder { num_cascades: if fine { 3 } else { 1 }, minimum_distance: 0.1, maximum_distance: if fine { air.shadow_far } else { air.shadow_far * 0.4 }, first_cascade_far_bound: if fine { air.shadow_far * 0.12 } else { air.shadow_far * 0.4 }, overlap_proportion: 0.2 }.build());
    }
}

/// The picture settings, as they are changed.
fn develop(
    mut commands: Commands,
    settings: Res<Settings>,
    mut easel: ResMut<Easel>,
    mut eyes: Query<(Entity, &mut Projection, &mut ColorGrading), With<Eye>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut map: ResMut<DirectionalLightShadowMap>,
    mut had: Local<Option<bool>>,
) {
    let Ok(window) = windows.single() else { return };
    for (e, mut projection, mut grade) in &mut eyes {
        if let Projection::Perspective(p) = &mut *projection {
            // The setting is how wide a 16:9 screen sees; wider screens see more, not less.
            let wide = (settings.get("fov") + easel.wider).clamp(30.0, 140.0).to_radians();
            let tall = 2.0 * ((wide * 0.5).tan() * 9.0 / 16.0).atan();
            let tall = if window.width() < window.height() { 2.0 * ((wide * 0.5).tan() * window.height() / window.width() * 0.8).atan().min(1.2) } else { tall };
            easel.fov = tall;
            if (p.fov - tall).abs() > 1e-4 {
                p.fov = tall;
            }
        }
        let light = (settings.get("brightness").log2() + (easel.dim.max(0.001)).log2() * 1.4).max(-12.0);
        if grade.global.exposure != light {
            grade.global.exposure = light;
        }
        if settings.is_changed() || *had != Some(easel.corners) {
            *had = Some(easel.corners);
            let q = settings.pick("quality");
            grade.global.post_saturation = 1.1 * settings.get("color");
            if q > 0 {
                commands.entity(e).insert(Hdr);
            } else {
                commands.entity(e).remove::<Hdr>();
            }
            commands.entity(e).insert(if q > 1 { ShadowFilteringMethod::Gaussian } else { ShadowFilteringMethod::Hardware2x2 });
            // (Corners are darkened from what is seen, at the best quality only.)
            let corners = easel.corners && q == 3;
            commands.entity(e).insert(Fxaa { enabled: q > 0, ..default() });
            if corners {
                commands.entity(e).insert(ScreenSpaceAmbientOcclusion { quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium, ..default() });
            } else {
                commands.entity(e).remove::<(ScreenSpaceAmbientOcclusion, DepthPrepass, NormalPrepass)>();
            }
            if q > 0 && settings.get("bloom") > 0.0 {
                commands.entity(e).insert(glow(0.17 * settings.get("bloom")));
            } else {
                commands.entity(e).remove::<Bloom>();
            }
            map.size = if q == 3 { 2048 } else { 1024 };
        }
    }
}

/// How many pixels the world gets: SHARPNESS as it is set, and fewer while there is no time for them.
fn pixels(settings: Res<Settings>, mut share: ResMut<Share>) {
    share.set_if_neq(Share { chosen: settings.get("sharpness"), auto: settings.on("smooth") });
}

/// Points around a circle, for building round things.
pub fn around(n: usize) -> impl Iterator<Item = (f32, Vec3)> {
    (0..n).map(move |i| {
        let a = i as f32 / n as f32 * TAU;
        (a, Vec3::new(a.sin(), 0.0, a.cos()))
    })
}

/// Turned to face along a direction (-Z forward, as cameras do).
pub fn facing(at: Vec3, way: Vec3) -> Transform {
    let up = if way.normalize_or(Vec3::NEG_Z).y.abs() > 0.98 { Vec3::Z } else { Vec3::Y };
    Transform::from_translation(at).looking_to(way.normalize_or(Vec3::NEG_Z), up)
}

/// The shorter way round from one angle to another.
pub fn turn(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

pub struct EaselPlugin;

impl Plugin for EaselPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Easel>()
            .insert_resource(GlobalAmbientLight::NONE)
            .add_systems(Startup, set_up)
            .add_plugins((SwiftPlugin, SmallPlugin, FrugalPlugin))
            .add_systems(PreUpdate, (pixels, keep_pace.run_if(playing)))
            .add_systems(PostUpdate, (breathe, develop, paint).before(TransformSystems::Propagate).before(bevy::asset::AssetEventSystems));
    }
}
