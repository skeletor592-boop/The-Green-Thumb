//! Takes a small picture of every part, for the editor's shelves. Each one is really built, far
//! from the course, and photographed; so a new part has its picture without anyone drawing it.

use crate::{
    editor::Editor,
    geometry,
    level::{Kind, Piece},
    race::Scene,
    stage::{Builder, Kit, Portrait, Stage, model},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
        view::Tonemapping,
    },
};
use std::collections::HashMap;

pub const WIDTH: u32 = 208;
pub const HEIGHT: u32 = 124;
/// Frames each part sits for; the shaders of a new material need a moment.
const POSE: u32 = 6;
const FAR_AWAY: Vec3 = Vec3::new(0.0, 4_000.0, 0.0);

#[derive(Resource, Default)]
pub struct Studio {
    /// The picture, and how often it was taken.
    shots: HashMap<(u8, Kind), (Handle<Image>, u8)>,
    sitting: Option<(Entity, Entity, u32)>,
    /// Goes up when a new picture hangs.
    pub hung: u32,
}

impl Studio {
    pub fn picture(&self, world: u8, kind: Kind) -> Option<Handle<Image>> {
        self.shots.get(&(world, kind)).map(|s| s.0.clone())
    }
}

/// What a part looks its best as.
fn posed(kind: Kind) -> Piece {
    let mut p = Piece::new(kind, IVec3::ZERO);
    match kind {
        Kind::Box => p.p[..3].copy_from_slice(&[8, 2, 8]),
        Kind::Ramp | Kind::Hill => p.p[..3].copy_from_slice(&[7, 5, 12]),
        Kind::Rails => p.p[..3].copy_from_slice(&[12, 3, 3]),
        Kind::Wave => p.p[..5].copy_from_slice(&[7, 0, 20, 2, 3]),
        Kind::Stairs => p.p[..4].copy_from_slice(&[7, 6, 12, 5]),
        Kind::Piano => p.p[..5].copy_from_slice(&[8, 20, 5, 6, 40]),
        Kind::Roller => p.p[..3].copy_from_slice(&[4, 14, 6]),
        Kind::Mover => p.p[..5].copy_from_slice(&[7, 7, 0, 0, 8]),
        Kind::Pillar => p.p[..4].copy_from_slice(&[7, 7, 0, 10]),
        Kind::Lift => p.p[..4].copy_from_slice(&[7, 7, 7, 25]),
        Kind::Boost => p.p[..2].copy_from_slice(&[5, 7]),
        Kind::Fan => p.p[..3].copy_from_slice(&[7, 7, 6]),
        Kind::Gravity | Kind::Slow => p.p[..3].copy_from_slice(&[6, 6, 6]),
        Kind::Corkscrew => p.p[..3].copy_from_slice(&[6, 5, 26]),
        Kind::Light => p.p[3] = 3,
        Kind::Swing => p.p[2] = 9,
        _ => {}
    }
    p
}

#[allow(clippy::too_many_arguments)]
pub fn photograph(
    mut commands: Commands,
    mut studio: ResMut<Studio>,
    editor: Res<Editor>,
    scene: Res<Scene>,
    stage: Res<Stage>,
    mut kit: ResMut<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if let Some((root, camera, left)) = &mut studio.sitting {
        if *left > 0 {
            *left -= 1;
            return;
        }
        for e in [*root, *camera] {
            commands.entity(e).despawn();
        }
        studio.sitting = None;
        studio.hung += 1;
    }
    let world = editor.level.world;
    if *scene != Scene::Edit || stage.course.level.world != world {
        return;
    }
    // The open shelf first, then the rest; then everything once more, now that all is warm.
    let next = (0..2u8).find_map(|round| {
        let open = Kind::SHELVES[editor.shelf()].1.iter();
        open.chain(Kind::SHELVES.iter().flat_map(|(_, kinds)| kinds.iter())).copied().find(|k| studio.shots.get(&(world, *k)).is_none_or(|s| s.1 <= round))
    });
    // The first ones of a world were taken before anything was warm: again, soon.
    let taken = studio.shots.iter().filter(|((w, _), _)| *w == world).map(|s| s.1).map(|s| s.1 as u32).sum::<u32>();
    let next = if taken == 3 || taken == 4 { studio.shots.keys().find(|(w, k)| *w == world && Some(k) == Kind::SHELVES[editor.shelf()].1.get(taken as usize - 3)).map(|(_, k)| *k).or(next) } else { next };
    let Some(kind) = next else { return };
    let p = posed(kind);
    let root = commands.spawn((Transform::from_translation(FAR_AWAY), Visibility::default())).id();
    let mut b = Builder { commands: &mut commands, kit: &mut kit, meshes: &mut meshes, materials: &mut materials, images: &mut images, root };
    model(&mut b, &p, &stage, &mut 80);
    let (mut mid, mut half) = geometry::bounds(&p);
    match kind {
        Kind::Swing => (mid, half) = (Vec3::Y * 2.2, Vec3::new(2.2, 2.7, 2.2)),
        Kind::Pillar => (mid, half) = (Vec3::NEG_Y * 2.0, Vec3::new(2.0, 2.6, 2.0)),
        Kind::Lift => (mid, half) = (Vec3::Y * 1.6, Vec3::new(2.0, 2.0, 2.0)),
        Kind::Warp | Kind::Gem | Kind::Relic | Kind::Clock | Kind::Power | Kind::Key => (mid, half) = (Vec3::Y * 0.95, Vec3::splat(0.72)),
        Kind::Piano => mid = Vec3::new(0.0, 0.8, -5.0),
        Kind::Pusher => (mid, half) = (Vec3::new(0.0, 1.2, 0.6), Vec3::new(1.8, 1.6, 2.6)),
        Kind::Saw => half = Vec3::new(0.6, 1.0, 3.2),
        _ => {}
    }
    // (Always a new one: once on the graphics card, a camera can no longer be pointed at it.)
    let image = {
        let mut image = Image::new_fill(Extent3d { width: WIDTH, height: HEIGHT, depth_or_array_layers: 1 }, TextureDimension::D2, &[0; 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
        image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
        images.add(image)
    };
    let shot = studio.shots.entry((world, kind)).or_insert((image.clone(), 0));
    *shot = (image.clone(), shot.1 + 1);
    const FOV: f32 = 0.42;
    // Seen from behind and a little to the left, the way you would come at it.
    let from = Vec3::new(-0.62, 0.58, 1.0).normalize();
    let far = half.length() * 0.86 / (FOV * 0.5).tan();
    let camera = commands
        .spawn((
            Portrait,
            Camera3d::default(),
            RenderTarget::Image(image.into()),
            Camera { order: -5, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() },
            Projection::Perspective(PerspectiveProjection { fov: FOV, far: 900.0, ..default() }),
            Tonemapping::AcesFitted,
            Msaa::Sample4,
            Transform::from_translation(FAR_AWAY + mid + from * far).looking_at(FAR_AWAY + mid, Vec3::Y),
        ))
        .id();
    studio.sitting = Some((root, camera, POSE));
}
