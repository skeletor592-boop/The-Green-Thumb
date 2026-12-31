//! The water behind everything. It stands higher the further the downloads are, and runs faster
//! the faster files come and go; with nothing going on it lies still and costs nothing.

use bevy::{
    asset::{load_internal_asset, uuid_handle},
    prelude::*,
    reflect::TypePath,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

const SHADER: Handle<Shader> = uuid_handle!("5c1a6f5e-3d0c-4a53-9a7b-51c1ce5a7e11");

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct Water {
    /// How far it has run, how high it stands (0 to 1), how rough it is, width over height.
    #[uniform(0)]
    pub how: Vec4,
}

impl UiMaterial for Water {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// What the water should be like.
#[derive(Resource, Default)]
pub struct Flow {
    pub level: f32,
    pub rush: f32,
    run: f32,
    now: Vec2,
}

pub fn pour(id: In<Entity>, mut commands: Commands, mut waters: ResMut<Assets<Water>>) {
    commands.entity(*id).insert(MaterialNode(waters.add(Water { how: Vec4::new(0.0, 0.0, 0.0, 1.0) })));
}

fn run(time: Res<Time<Real>>, calm: Res<crate::draw::Calm>, mut moving: ResMut<crate::draw::Moving>, mut flow: ResMut<Flow>, mut waters: ResMut<Assets<Water>>, nodes: Query<(&MaterialNode<Water>, &ComputedNode)>) {
    let dt = time.delta_secs().min(0.1);
    let want = Vec2::new(flow.level, if calm.0 { 0.0 } else { flow.rush });
    let gap = want - flow.now;
    let still = gap.abs().max_element() < 0.002;
    if still {
        flow.now = want;
    } else {
        flow.now += gap * (1.0 - (-dt * 1.6).exp());
    }
    flow.run = (flow.run + dt * flow.now.y * 1.3) % 1_000.0;
    moving.0 |= !still || flow.now.y > 0.02;
    for (node, size) in &nodes {
        let how = Vec4::new(flow.run, flow.now.x, flow.now.y, size.size().x / size.size().y.max(1.0));
        if waters.get(&node.0).is_some_and(|w| w.how != how)
            && let Some(mut water) = waters.get_mut(&node.0)
        {
            water.how = how;
        }
    }
}

pub fn install(app: &mut App) {
    load_internal_asset!(app, SHADER, "water.wesl", Shader::from_wesl);
    app.add_plugins(UiMaterialPlugin::<Water>::default()).init_resource::<Flow>().add_systems(PostUpdate, run);
}
