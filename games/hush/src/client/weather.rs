//! What hangs in the air: haloes round the lamps, mist along the ground, and a rain so
//! thin that nobody in Lowmarch would call it that.

use super::{Play, eye::Eye, scene::{Stage, v3}, actors::Shines, options::{Options, Set}};
use crate::{data::regions::{Layout, REGIONS}, sim::map::Tile};
use bevy::{
    asset::RenderAssetUsages,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::PrimitiveTopology,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use oz_core::noise::{hash3, value3};

#[derive(Component)]
pub struct Halo(usize);
#[derive(Component)]
pub struct Mist(usize);
#[derive(Component)]
pub struct Rain(f32);

const HALOES: usize = 14;
const MISTS: usize = 22;
/// How tall the box of rain is, which then comes round again.
const FALL: f32 = 9.0;

/// A soft round nothing; `ragged` makes smoke of it.
fn puff(images: &mut Assets<Image>, ragged: f32) -> Handle<Image> {
    const N: i32 = 48;
    let mut data = Vec::new();
    for y in 0..N {
        for x in 0..N {
            let p = (Vec2::new(x as f32, y as f32) + 0.5) / N as f32 * 2.0 - 1.0;
            let q = Vec3::new(p.x * 1.7, p.y * 2.6, ragged * 9.0);
            let torn = 1.0 - ragged * (0.55 - 0.75 * (value3(q) + 0.5 * value3(q * 2.3)));
            let k = ((1.0 - p.length()).clamp(0.0, 1.0).powf(1.7) * torn).clamp(0.0, 1.0);
            data.extend([255, 255, 255, (k * 255.0) as u8]);
        }
    }
    images.add(Image::new(Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD))
}

pub fn set_up(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let card = meshes.add(Rectangle::new(1.0, 1.0));
    let (round, torn) = (puff(&mut images, 0.0), puff(&mut images, 1.0));
    let none = || (NotShadowCaster, NotShadowReceiver, Visibility::Hidden);
    for i in 0..HALOES {
        let m = materials.add(StandardMaterial { base_color: Color::NONE, base_color_texture: Some(round.clone()), unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Add, cull_mode: None, ..default() });
        commands.spawn((Halo(i), Mesh3d(card.clone()), MeshMaterial3d(m), Transform::default(), none()));
    }
    for i in 0..MISTS {
        let m = materials.add(StandardMaterial { base_color: Color::NONE, base_color_texture: Some(torn.clone()), unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
        commands.spawn((Mist(i), Mesh3d(card.clone()), MeshMaterial3d(m), Transform::default(), none()));
    }
    let mut at = Vec::new();
    for i in 0..620 {
        let p = Vec3::new(hash3(i, 1, 300) - 0.5, hash3(i, 2, 300), hash3(i, 3, 300) - 0.5) * Vec3::new(18.0, FALL, 18.0);
        if p.xz().length() < 0.8 {
            continue;
        }
        let side = Vec3::new(-p.z, 0.0, p.x).normalize() * 0.0045;
        let down = Vec3::new(0.05, -0.34, 0.02);
        at.extend([p - side, p + side, p + down].map(|p| p.to_array()));
    }
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; at.len()]).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at);
    let (mesh, wet) = (meshes.add(mesh), materials.add(StandardMaterial { base_color: Color::srgba(0.55, 0.62, 0.68, 0.30), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() }));
    for i in 0..2 {
        commands.spawn((Rain(i as f32), super::lod::AsItIs, Mesh3d(mesh.clone()), MeshMaterial3d(wet.clone()), Transform::default(), none(), bevy::camera::visibility::NoFrustumCulling));
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn blow(
    worth: Res<super::lod::Worth>,
    time: Res<Time>, play: Res<Play>, o: Res<Options>, eye: Res<Eye>, stage: Res<Stage>, extra: Res<Shines>, mut materials: ResMut<Assets<StandardMaterial>>,
    mut haloes: Query<(&Halo, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), (Without<Mist>, Without<Rain>)>,
    mut mists: Query<(&Mist, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), (Without<Halo>, Without<Rain>)>,
    mut rain: Query<(&Rain, &mut Transform, &mut Visibility), (Without<Halo>, Without<Mist>)>,
) {
    let Some(floor) = play.floor() else { return };
    let (now, from) = (time.elapsed_secs(), eye.at);
    let ink = |materials: &mut Assets<StandardMaterial>, h: &MeshMaterial3d<StandardMaterial>, c: Color| {
        // A change is a trip to the graphics card, so one nobody could see is not made.
        let c = c.to_srgba();
        let c = Srgba::new(c.red, c.green, c.blue, (c.alpha * 96.0).round() / 96.0);
        if materials.get(&h.0).is_some_and(|m| m.base_color.to_srgba() != c) && let Some(mut m) = materials.get_mut(&h.0) {
            m.base_color = Color::Srgba(c);
        }
    };
    let mut near: Vec<_> = stage.lamps.iter().chain(&extra.0).filter(|l| l.power > 0.05).map(|l| (l.at.distance(from), *l)).filter(|(d, l)| *d < 48.0 && (floor.number == 0 || floor.sees(from.xz(), l.at.xz()))).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let town = floor.number == 0;
    for (h, mut t, mut v, m) in &mut haloes {
        let Some((far, l)) = near.get(h.0) else {
            v.set_if_neq(Visibility::Hidden);
            continue;
        };
        v.set_if_neq(Visibility::Inherited);
        let live = super::scene::flicker(l, now, o.on(Set::Flash));
        // Thicker air, wider halo; close to, one looks through it.
        let size = (0.8 + 2.6 * l.power) * if town { 1.35 } else { 0.9 };
        *t = Transform::from_translation(l.at).with_rotation(eye.turn).with_scale(Vec3::splat(size * (0.94 + 0.06 * live)));
        let k = 0.34 * live * ((far - 0.7) / 2.6).clamp(0.0, 1.0) * ((48.0 - far) / 14.0).clamp(0.0, 1.0);
        ink(&mut materials, m, Color::srgba(l.color[0], l.color[1], l.color[2], k));
    }
    let region = &REGIONS[floor.region];
    let wild = town || matches!(region.layout, Layout::Wood | Layout::Streets | Layout::Islands | Layout::Halls | Layout::Mirror | Layout::Snow | Layout::Fair | Layout::Flesh);
    let tone = if town { Vec3::new(0.24, 0.275, 0.285) } else { Vec3::from(region.fog) * 1.7 + 0.025 };
    for (m, mut t, mut v, h) in &mut mists {
        // Each keeps to its own patch of ground, and comes round again far ahead.
        let i = m.0 as i32;
        const SPAN: f32 = 52.0;
        let wind = Vec2::new(0.42, 0.16) * now * (0.5 + hash3(i, 4, 301));
        let home = Vec2::new(hash3(i, 1, 301), hash3(i, 2, 301)) * SPAN + wind;
        let at = home - ((home - from.xz()) / SPAN).round() * SPAN;
        let gap = at.distance(from.xz());
        let open = floor.tile_at(at) != Tile::House && (town || floor.tile_at(at).sees());
        if !wild || !open || m.0 >= worth.mist() {
            v.set_if_neq(Visibility::Hidden);
            continue;
        }
        let wide = 9.0 + hash3(i, 5, 301) * 9.0;
        let face = Quat::from_rotation_y((from.x - at.x).atan2(from.z - at.y));
        *t = Transform::from_translation(v3(at, 0.55 + hash3(i, 6, 301) * 0.8)).with_rotation(face).with_scale(Vec3::new(wide, 2.4 + hash3(i, 7, 301) * 1.8, 1.0));
        let k = 0.38 * ((gap - 2.5) / 6.0).clamp(0.0, 1.0) * ((26.0 - gap) / 7.0).clamp(0.0, 1.0);
        if k < 0.006 {
            v.set_if_neq(Visibility::Hidden);
            continue;
        }
        v.set_if_neq(Visibility::Inherited);
        ink(&mut materials, h, Color::srgba(tone.x, tone.y, tone.z, k));
    }
    for (r, mut t, mut v) in &mut rain {
        v.set_if_neq(if town { Visibility::Inherited } else { Visibility::Hidden });
        // Two boxes, one over the other, going down past each other's place for ever.
        let down = (now * 7.5 + r.0 * FALL).rem_euclid(FALL * 2.0);
        t.translation = Vec3::new(from.x, from.y - 4.0 + FALL - down, from.z);
    }
}
