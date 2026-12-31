//! A camera for the world that looks after itself. Spawn [`WorldEye`] and turn it as you like:
//! its picture is made, kept the right size and shown by [`crate::present`]; how much detail
//! there is follows what the machine can manage ([`crate::pace`]), and what cannot be seen from
//! it is not drawn ([`crate::lod`]).
//!
//! HUSH and the shooters have settings of their own for all of this and do it by hand.

use crate::{
    lod::Looked,
    pace::Worth,
    present::{Picture, fit, resize, target_image},
    retro::Retro,
};
use bevy::{camera::RenderTarget, core_pipeline::tonemapping::Tonemapping, prelude::*, window::PrimaryWindow};

/// The camera the world is seen through. There may be one.
#[derive(Component)]
#[require(Camera3d, Msaa::Off, Tonemapping::Reinhard, Retro)]
pub struct WorldEye {
    /// About how many rows of pixels to draw; 0 is as many as the window has.
    pub rows: u32,
    /// How much detail, 0 to 2, if the player has chosen. Otherwise it is found out.
    pub detail: Option<usize>,
}

impl Default for WorldEye {
    fn default() -> Self {
        Self { rows: 360, detail: None }
    }
}

/// How much coarser what is drawn may be at each level of detail before it is noticed.
const FORGIVES: [f32; 3] = [2.0, 1.4, 1.0];
/// How much of its reach each thing is given at each level of detail.
const REACH: [f32; 3] = [0.6, 0.85, 1.0];

pub struct EyePlugin;

impl Plugin for EyePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Picture>().init_resource::<Worth>().add_observer(open).add_systems(Update, keep);
    }
}

fn open(eye: On<Add<WorldEye>>, mut commands: Commands, mut images: ResMut<Assets<Image>>, mut picture: ResMut<Picture>) {
    let image = images.add(target_image(640, 360));
    picture.world = image.clone();
    commands.entity(eye.entity).insert(RenderTarget::Image(image.into()));
}

#[allow(clippy::too_many_arguments)]
fn keep(
    time: Res<Time<Real>>,
    eyes: Query<(&WorldEye, &GlobalTransform, &Projection, Option<&DistanceFog>)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    screens: Query<&bevy::window::Monitor>,
    mut images: ResMut<Assets<Image>>,
    mut picture: ResMut<Picture>,
    mut looked: ResMut<Looked>,
    mut worth: ResMut<Worth>,
) {
    let (Ok((eye, at, lens, fog)), Ok(window)) = (eyes.single(), windows.single()) else { return };
    worth.screens(screens.iter());
    worth.watch(eye.detail, time.delta_secs());
    let (each, size) = fit(window.physical_size(), eye.rows, worth.coarser());
    picture.each = each;
    resize(&mut images, &picture.world, size);
    let Projection::Perspective(lens) = lens else { return };
    // Nothing is seen beyond the fog.
    let end = match fog.map(|f| &f.falloff) {
        Some(FogFalloff::Linear { end, .. }) => end.min(lens.far),
        _ => lens.far,
    };
    *looked = Looked { at: at.translation(), pixel: 2.0 * (lens.fov * 0.5).tan() / size.y as f32 * FORGIVES[worth.level], end, reach: REACH[worth.level], ..default() };
}
