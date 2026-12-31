//! What Bevy hands to the graphics card that these games are better off without.
//!
//! Sorting lights into clusters and culling meshes on the graphics card pays for itself with
//! hundreds of lights and tens of thousands of meshes. With a few dozen of the one and a few
//! hundred of the other it is work for the weakest part of a weak machine, and the processor
//! does both in a fraction of a millisecond.

use bevy::{
    light::cluster::GlobalClusterSettings,
    pbr::PbrPlugin,
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport},
        init_gpu_resource,
    },
};

pub struct FrugalPlugin;

impl Plugin for FrugalPlugin {
    fn build(&self, app: &mut App) {
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            // Bevy finds out what the card can do each time it starts, or is started again.
            render.add_systems(RenderStartup, draw_directly.after(init_gpu_resource::<GpuPreprocessingSupport>));
        }
    }

    fn finish(&self, app: &mut App) {
        if let Some(mut clusters) = app.world_mut().get_resource_mut::<GlobalClusterSettings>() {
            clusters.gpu_clustering = None;
        }
    }
}

/// Every draw is said out loud, and none is left for the graphics card to work out.
fn draw_directly(mut support: ResMut<GpuPreprocessingSupport>) {
    support.max_supported_mode = support.min(GpuPreprocessingMode::PreprocessingOnly);
}

/// Bevy's meshes, as [`crate::start::EnginePlugin`] adds them.
pub fn meshes() -> PbrPlugin {
    PbrPlugin::default()
}
