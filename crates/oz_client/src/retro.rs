//! Full-screen ordered colour quantisation, after tonemapping and before UI.
//!
//! The quantisation is the optional retro look (`Retro::enabled`); the colour grade,
//! vignette and hit effects always apply.

#![allow(dead_code)] // The `ShaderType` derive emits helper functions that are never called.

use bevy::{
    asset::{load_internal_asset, uuid_handle},
    core_pipeline::{Core3dSystems, FullscreenShader, schedule::Core3d, tonemapping::tonemapping},
    platform::collections::HashMap,
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin},
        render_resource::{
            binding_types::{sampler, texture_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        view::{ExtractedView, ViewTarget},
    },
};

const RETRO_SHADER: Handle<Shader> = uuid_handle!("5c3b3c5e-8f2a-4f4e-9a57-0d1f6f1e7a21");

/// Add to a 3D camera to enable the retro pass.
#[derive(Component, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub struct Retro {
    pub enabled: f32,
    pub levels: f32,
    pub strength: f32,
    /// Colour fringing at the screen edges, 0..1 (a big hit or a blast nearby; see `punch`).
    pub aberration: f32,
    /// A coloured glow washing in from the screen edges (`edge_a` = strength).
    pub edge_r: f32,
    pub edge_g: f32,
    pub edge_b: f32,
    pub edge_a: f32,
    /// The colour grade (see `oz_core::lighting::Grade`): shadow and highlight tints,
    /// saturation, contrast, film grain, and the clock that moves the grain.
    pub shadows: Vec3,
    pub saturation: f32,
    pub highlights: Vec3,
    pub contrast: f32,
    pub grain: f32,
    pub time: f32,
    pub _pad: Vec2,
}

impl Default for Retro {
    fn default() -> Self {
        Self { enabled: 1.0, levels: 8.0, strength: 0.85, aberration: 0.0, edge_r: 0.0, edge_g: 0.0, edge_b: 0.0, edge_a: 0.0, shadows: Vec3::ONE, saturation: 1.0, highlights: Vec3::ONE, contrast: 1.0, grain: 0.0, time: 0.0, _pad: Vec2::ZERO }
    }
}

pub struct RetroPlugin;

impl Plugin for RetroPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, RETRO_SHADER, "retro.wesl", Shader::from_wesl);
        app.add_plugins((ExtractComponentPlugin::<Retro>::default(), UniformComponentPlugin::<Retro>::default()));
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .add_systems(RenderStartup, setup)
                .add_systems(Render, prepare.in_set(RenderSystems::Prepare))
                .add_systems(Core3d, retro.after(tonemapping).after(bevy::anti_alias::fxaa::fxaa).in_set(Core3dSystems::PostProcess));
        }
    }
}

#[derive(Resource)]
struct RetroPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    vertex: VertexState,
    /// One per kind of picture: an HDR camera (bloom on) draws into a float texture, others do not.
    ids: HashMap<TextureFormat, CachedRenderPipelineId>,
}

fn setup(mut commands: Commands, device: Res<RenderDevice>, fullscreen: Res<FullscreenShader>) {
    let layout = BindGroupLayoutDescriptor::new(
        "retro-layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering), uniform_buffer::<Retro>(true)),
        ),
    );
    commands.insert_resource(RetroPipeline { layout, sampler: device.create_sampler(&SamplerDescriptor::default()), vertex: fullscreen.to_vertex_state(), ids: HashMap::default() });
}

/// Has a pipeline built for every kind of picture in use.
fn prepare(pipeline: Option<ResMut<RetroPipeline>>, cache: Res<PipelineCache>, views: Query<&ExtractedView, With<DynamicUniformIndex<Retro>>>) {
    let Some(mut data) = pipeline else { return };
    for view in &views {
        let format = view.target_format;
        if data.ids.contains_key(&format) {
            continue;
        }
        let id = cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("retro".into()),
            layout: vec![data.layout.clone()],
            vertex: data.vertex.clone(),
            fragment: Some(FragmentState { shader: RETRO_SHADER, entry_point: Some("fragment".into()), targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
            ..default()
        });
        data.ids.insert(format, id);
    }
}

fn retro(
    view: ViewQuery<(&ViewTarget, &ExtractedView, &DynamicUniformIndex<Retro>)>,
    data: Option<Res<RetroPipeline>>,
    cache: Res<PipelineCache>,
    uniforms: Res<ComponentUniforms<Retro>>,
    mut ctx: RenderContext,
) {
    let (target, view, index) = view.into_inner();
    let Some(data) = data else { return };
    let Some(pipeline) = data.ids.get(&view.target_format).and_then(|id| cache.get_render_pipeline(*id)) else { return };
    let Some(uniform) = uniforms.uniforms().binding() else { return };
    let buffers = target.post_process_write();
    let bindings = ctx.render_device().create_bind_group("retro-bindings", &cache.get_bind_group_layout(&data.layout), &BindGroupEntries::sequential((buffers.source, &data.sampler, uniform.clone())));
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("retro-pass"),
        color_attachments: &[Some(RenderPassColorAttachment { view: buffers.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &bindings, &[index.index()]);
    pass.draw(0..3, 0..1);
}
