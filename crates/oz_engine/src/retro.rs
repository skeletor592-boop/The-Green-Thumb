//! Full-screen ordered colour quantisation, after tonemapping and before UI.
//!
//! The world camera renders to a low-resolution target (see `view`), so this
//! pass runs on very few pixels and the chunky look is nearly free.

#![allow(dead_code)] // The `ShaderType` derive emits helper functions that are never called.

use bevy::{
    asset::{embedded_asset, load_embedded_asset},
    core_pipeline::{Core3d, Core3dSystems, FullscreenShader, tonemapping::tonemapping},
    platform::collections::HashMap,
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin},
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::{
            binding_types::{sampler, texture_2d, texture_3d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        view::ViewTarget,
    },
};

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
    /// How many of `palette` are in use; none leaves the even steps of `levels`.
    pub colours: f32,
    /// How closely it keeps to them, 0..1.
    pub keep: f32,
    /// Brightness, 1 being as it was made.
    pub lift: f32,
    pub _pad: Vec3,
}

/// The only colours the picture may have (`0xRRGGBB`), while [`Retro::colours`] is not nothing.
/// Dithered between, like an old card. One palette for all cameras.
#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(RenderApp)]
pub struct Palette(pub &'static [u32]);

/// How finely the nearest colours are looked up: this many steps each of red, green and blue.
const STEPS: u32 = 64;

impl Default for Retro {
    fn default() -> Self {
        Self { enabled: 1.0, levels: 8.0, strength: 0.85, aberration: 0.0, edge_r: 0.0, edge_g: 0.0, edge_b: 0.0, edge_a: 0.0, shadows: Vec3::ONE, saturation: 1.0, highlights: Vec3::ONE, contrast: 1.0, grain: 0.0, time: 0.0, colours: 0.0, keep: 1.0, lift: 1.0, _pad: Vec3::ZERO }
    }
}

pub struct RetroPlugin;

impl Plugin for RetroPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "retro.wesl");
        app.init_resource::<Palette>().add_plugins(ExtractResourcePlugin::<Palette>::default());
        app.add_plugins((ExtractComponentPlugin::<Retro>::default(), UniformComponentPlugin::<Retro>::default()));
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .init_resource::<Nearest>()
                .add_systems(RenderStartup, make_pipelines)
                .add_systems(Render, (look_up.in_set(RenderSystems::PrepareResources), choose.in_set(RenderSystems::Prepare).run_if(resource_exists::<RetroPipeline>)))
                .add_systems(Core3d, repaint.after(tonemapping).in_set(Core3dSystems::PostProcess).run_if(resource_exists::<RetroPipeline>));
        }
    }
}

/// The nearest colour of the [`Palette`] to every other.
#[derive(Resource, Default)]
struct Nearest(Option<TextureView>);

/// The nearest of `colours` to each of [`STEPS`]³, red first.
fn nearest(colours: &[u32]) -> Vec<u8> {
    let all: Vec<Vec3> = colours.iter().map(|c| Vec3::new((c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32) / 255.0).collect();
    let step = |i: u32| i as f32 / (STEPS - 1) as f32;
    let mut out = Vec::with_capacity((STEPS * STEPS * STEPS * 4) as usize);
    for i in 0..STEPS * STEPS * STEPS {
        let want = Vec3::new(step(i % STEPS), step(i / STEPS % STEPS), step(i / STEPS / STEPS));
        // Brightness tells more to the eye than hue does.
        let far = |c: &Vec3| {
            let d = want - *c;
            (d * d).dot(Vec3::new(0.35, 0.45, 0.30)) + d.dot(Vec3::new(0.299, 0.587, 0.114)).powi(2) * 1.4
        };
        let best = all.iter().min_by(|a, b| far(a).total_cmp(&far(b))).copied().unwrap_or(want);
        out.extend((best * 255.0).round().to_array().map(|c| c as u8));
        out.push(255);
    }
    out
}

fn look_up(palette: Res<Palette>, device: Res<RenderDevice>, queue: Res<RenderQueue>, mut to: ResMut<Nearest>) {
    if to.0.is_some() && !palette.is_changed() {
        return;
    }
    // With no palette nobody looks, but there has to be something to look at.
    let steps = if palette.0.is_empty() { 1 } else { STEPS };
    let data = if palette.0.is_empty() { vec![255; 4] } else { nearest(palette.0) };
    let texture = device.create_texture_with_data(&queue, &TextureDescriptor {
        label: Some("retro-nearest"), size: Extent3d { width: steps, height: steps, depth_or_array_layers: steps }, mip_level_count: 1, sample_count: 1,
        dimension: TextureDimension::D3, format: TextureFormat::Rgba8Unorm, usage: TextureUsages::TEXTURE_BINDING, view_formats: &[],
    }, TextureDataOrder::default(), &data);
    to.0 = Some(texture.create_view(&TextureViewDescriptor::default()));
}

#[derive(Resource)]
struct RetroPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    shader: Handle<Shader>,
    vertex: VertexState,
    /// One for each kind of picture there is to paint on: a screen's, or a brighter one's (bloom on).
    kinds: HashMap<TextureFormat, CachedRenderPipelineId>,
}

fn make_pipelines(mut commands: Commands, device: Res<RenderDevice>, assets: Res<AssetServer>, whole: Res<FullscreenShader>) {
    let layout = BindGroupLayoutDescriptor::new(
        "retro-layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering), uniform_buffer::<Retro>(true), texture_3d(TextureSampleType::Float { filterable: false })),
        ),
    );
    let sampler = device.create_sampler(&SamplerDescriptor::default());
    commands.insert_resource(RetroPipeline { layout, sampler, shader: load_embedded_asset!(&*assets, "retro.wesl"), vertex: whole.to_vertex_state(), kinds: default() });
}

fn choose(mut all: ResMut<RetroPipeline>, cache: Res<PipelineCache>, views: Query<&ViewTarget, With<DynamicUniformIndex<Retro>>>) {
    for view in &views {
        let format = view.main_texture_format();
        if !all.kinds.contains_key(&format) {
            let id = cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some("retro".into()),
                layout: vec![all.layout.clone()],
                vertex: all.vertex.clone(),
                fragment: Some(FragmentState { shader: all.shader.clone(), targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
                ..default()
            });
            all.kinds.insert(format, id);
        }
    }
}

fn repaint(view: ViewQuery<(&ViewTarget, &DynamicUniformIndex<Retro>)>, data: Res<RetroPipeline>, cache: Res<PipelineCache>, uniforms: Res<ComponentUniforms<Retro>>, nearest: Res<Nearest>, mut ctx: RenderContext) {
    let (target, index) = view.into_inner();
    let Some(pipeline) = data.kinds.get(&target.main_texture_format()).and_then(|id| cache.get_render_pipeline(*id)) else { return };
    let (Some(uniform), Some(nearest)) = (uniforms.uniforms().binding(), &nearest.0) else { return };
    let buffers = target.post_process_write();
    let bindings = ctx.render_device().create_bind_group("retro-bindings", &cache.get_bind_group_layout(&data.layout), &BindGroupEntries::sequential((buffers.source, &data.sampler, uniform.clone(), nearest)));
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("retro-pass"),
        color_attachments: &[Some(RenderPassColorAttachment { view: buffers.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        ..default()
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &bindings, &[index.index()]);
    pass.draw(0..3, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colour_finds_its_nearest() {
        let table = nearest(&[0x000000, 0xff0000, 0xffffff]);
        let at = |r: u32, g: u32, b: u32| &table[((b * STEPS + g) * STEPS + r) as usize * 4..][..3];
        assert_eq!(at(3, 2, 1), [0, 0, 0]);
        assert_eq!(at(60, 4, 4), [255, 0, 0]);
        assert_eq!(at(62, 60, 58), [255, 255, 255]);
    }
}
