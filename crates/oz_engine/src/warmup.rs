//! Whether the renderer has everything it needs. Bevy compiles its pipelines on other
//! threads and draws nothing with one that is not finished, so for the first moments (longer
//! on a slow machine) the picture is black or has holes in it.
//!
//! Add [`WarmupPlugin`] and ask [`Warmup::is_done`] before a loading screen goes away, a
//! picture is taken or a frame is timed.

use bevy::{
    prelude::*,
    render::{Render, RenderApp, RenderSystems, render_resource::PipelineCache},
};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

/// Frames in a row without a pipeline being made before the picture counts as whole: the
/// first pipelines ask for others.
const QUIET_FRAMES: u32 = 3;

/// Shared between the game and the renderer, which runs on its own schedule.
#[derive(Resource, Clone, Default)]
pub struct Warmup {
    quiet_frames: Arc<AtomicU32>,
}

impl Warmup {
    /// Everything asked for so far can be drawn.
    pub fn is_done(&self) -> bool {
        self.quiet_frames.load(Ordering::Relaxed) >= QUIET_FRAMES
    }
}

pub struct WarmupPlugin;

impl Plugin for WarmupPlugin {
    fn build(&self, app: &mut App) {
        let warmup = Warmup::default();
        app.insert_resource(warmup.clone());
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(warmup).add_systems(Render, count_quiet_frames.in_set(RenderSystems::Cleanup));
        }
    }
}

fn count_quiet_frames(warmup: Res<Warmup>, pipelines: Res<PipelineCache>) {
    let made_any = pipelines.pipelines().next().is_some();
    if made_any && pipelines.waiting_pipelines().next().is_none() {
        warmup.quiet_frames.fetch_add(1, Ordering::Relaxed);
    } else {
        warmup.quiet_frames.store(0, Ordering::Relaxed);
    }
}
