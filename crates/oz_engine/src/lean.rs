//! The light on everything, for as little as it can be had.
//!
//! Bevy's own shader can do glass, clear coats and brushed metal, and asks every pixel about all
//! of them. Nothing here is made of those, and on a small graphics card the light is most of a
//! frame. So `lean.wesl` works out what is left, the same to look at, and takes the place of
//! Bevy's under every `StandardMaterial` ([`LeanPlugin`]) and under [`crate::surfaces`].
//! A material of one's own imports `oz_engine::lean::painted` for its light.
//!
//! A lamp's `radius` is how soft its middle is: nothing nearer than that gets much brighter.
//!
//! What it leaves out: normal, roughness, glow and occlusion pictures on a `StandardMaterial`,
//! transmission, clear coat, anisotropy, light maps and environment maps. Irradiance volumes it has.

use bevy::{light::ShadowFilteringMethod, prelude::*, shader::load_shader_library};

/// Where Bevy keeps the shader of every `StandardMaterial`.
const STANDARD: &str = "embedded://bevy_pbr/render/pbr.wesl";

pub struct LeanPlugin;

impl Plugin for LeanPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "lean.wesl");
        app.add_systems(PreUpdate, take_the_place.after(bevy::asset::AssetTrackingSystems).run_if(run_once_there)).add_systems(PostUpdate, soften);
    }
}

/// Bevy's own shader has just come in, and nothing has been drawn with it yet.
fn run_once_there(assets: Res<AssetServer>, mut shader: Local<Option<Handle<Shader>>>, mut done: Local<bool>) -> bool {
    let there = !*done && assets.is_loaded(shader.get_or_insert_with(|| assets.load(STANDARD)));
    *done |= there;
    there
}

fn take_the_place(assets: Res<AssetServer>, mut shaders: ResMut<Assets<Shader>>) {
    let place = assets.load::<Shader>(STANDARD);
    if shaders.insert(&place, Shader::from_wesl(include_str!("standard.wesl"), STANDARD)).is_err() {
        warn!("the lean light could not take the place of Bevy's own");
    }
}

/// The edges of shadows: softened by many looks where there is time for it, by one where not.
fn soften(mut commands: Commands, worth: Option<Res<crate::pace::Worth>>, cameras: Query<(Entity, Option<&ShadowFilteringMethod>), With<Camera3d>>) {
    let want = if worth.is_some_and(|w| w.level < 2) { ShadowFilteringMethod::Hardware2x2 } else { ShadowFilteringMethod::Gaussian };
    for (e, now) in &cameras {
        if now != Some(&want) {
            commands.entity(e).insert(want);
        }
    }
}
