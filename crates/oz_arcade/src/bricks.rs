//! Walls of blocks: big shapes whose faces each show one of many small pictures, and that carry
//! their own light. What lamps give is worked out beforehand, corner by corner, and so is how much
//! of the sky gets there: a cave is dark although the sun shines above it. The sun and the lamps of
//! the [`Easel`](crate::easel::Easel) come on top, as everywhere.

use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
    shader::ShaderRef,
};

/// Small pictures of one size, by number. Number 0 stands for a plain color, see [`Bricks::plain`].
#[derive(Clone, Debug, PartialEq)]
pub struct Sheets {
    /// Pixels along each side; a power of two.
    pub side: usize,
    /// Each from its upper left corner, as on the screen; what is not opaque is not there.
    pub sheets: Vec<Vec<[u8; 4]>>,
}

/// How a wall is seen through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Through {
    /// Not at all.
    Solid,
    /// Where its pictures have holes.
    Holes,
    /// All of it, a little: water, glass.
    Sheer,
}

impl Through {
    /// All of them.
    pub const ALL: [Through; 3] = [Through::Solid, Through::Holes, Through::Sheer];
}

/// The faces of a wall.
#[derive(Clone, Debug, Default)]
pub struct Bricks {
    places: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    sheet: Vec<[f32; 2]>,
    light: Vec<[f32; 4]>,
    index: Vec<u32>,
}

/// One corner of a face.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    /// Where it is.
    pub at: Vec3,
    /// Where it is on the picture, from its upper left corner.
    pub uv: Vec2,
    /// How dark it is for sitting in a corner, 1 is not at all; above 1 it shines by itself.
    pub shade: f32,
    /// What lamps give it.
    pub lamps: Vec3,
    /// How much of the sky gets there, 0 to 1.
    pub sky: f32,
}

impl Bricks {
    /// Whether there is nothing.
    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
    /// How many triangles there are.
    pub fn triangles(&self) -> usize {
        self.index.len() / 3
    }
    /// Where on picture 0 a plain color is.
    pub fn plain(color: Vec3) -> Vec2 {
        // (Two colors in one number, in the middle of a step so that nothing is rounded over an edge.)
        let c = color.clamp(Vec3::ZERO, Vec3::ONE).map(|v| (v.sqrt() * 255.0).round());
        Vec2::new(c.x * 256.0 + c.y + 0.5, c.z + 0.5)
    }
    /// A face with four corners, against the clock, that looks this way.
    pub fn face(&mut self, sheet: usize, normal: Vec3, corners: [Corner; 4]) {
        let first = self.places.len() as u32;
        self.corners(sheet, normal, &corners);
        // Cut along the lighter pair, or shade runs across it the wrong way.
        let worth = |c: &Corner| c.shade + c.sky + c.lamps.element_sum();
        let turned = worth(&corners[0]) + worth(&corners[2]) < worth(&corners[1]) + worth(&corners[3]);
        self.index.extend(if turned { [1, 2, 3, 1, 3, 0] } else { [0, 1, 2, 0, 2, 3] }.map(|i| first + i));
    }
    /// Three corners.
    pub fn triangle(&mut self, sheet: usize, normal: Vec3, corners: [Corner; 3]) {
        let first = self.places.len() as u32;
        self.corners(sheet, normal, &corners);
        self.index.extend([0, 1, 2].map(|i| first + i));
    }
    fn corners(&mut self, sheet: usize, normal: Vec3, corners: &[Corner]) {
        for c in corners {
            self.places.push(c.at.to_array());
            self.normals.push(normal.to_array());
            self.uv.push(c.uv.to_array());
            self.sheet.push([sheet as f32, c.shade]);
            self.light.push([c.lamps.x, c.lamps.y, c.lamps.z, c.sky]);
        }
    }
    pub(crate) fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.sheet)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.light)
            .with_inserted_indices(Indices::U32(self.index))
    }
}

/// What walls are made of.
pub type BrickMaterial = ExtendedMaterial<StandardMaterial, BrickSheets>;

/// The pictures of a wall.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct BrickSheets {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    sheets: Handle<Image>,
    /// How strong the light of lamps is that was worked out beforehand, and how much there is in
    /// the deepest dark, both against what the sun does on white.
    #[uniform(102)]
    strength: Vec4,
}

impl MaterialExtension for BrickSheets {
    fn fragment_shader() -> ShaderRef {
        "embedded://oz_arcade/bricks.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://oz_arcade/bricks_shadow.wesl".into()
    }
}

/// How strong baked light is; and what is left where none gets to.
const LAMPS: f32 = 0.95;
const DARK: f32 = 0.006;

pub(crate) fn material(sheets: &Handle<Image>, through: Through, tint: Vec3, veil: f32) -> BrickMaterial {
    let sheer = through == Through::Sheer || veil > 0.0;
    BrickMaterial {
        base: StandardMaterial {
            base_color: Color::LinearRgba(LinearRgba::new(tint.x, tint.y, tint.z, 1.0 - veil)),
            perceptual_roughness: if through == Through::Sheer { 0.12 } else { 0.9 },
            reflectance: if through == Through::Sheer { 0.5 } else { 0.18 },
            alpha_mode: if sheer { AlphaMode::Blend } else if through == Through::Holes { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque },
            ..default()
        },
        extension: BrickSheets { sheets: sheets.clone(), strength: Vec4::new(LAMPS, DARK, 0.0, 0.0) },
    }
}

/// The pictures one after another, each with all of its smaller ones.
pub(crate) fn image(all: &Sheets) -> Image {
    let side = all.side.max(1);
    let levels = side.trailing_zeros() + 1;
    let mut data = Vec::new();
    for sheet in &all.sheets {
        let mut level = sheet.clone();
        level.resize(side * side, [0; 4]);
        // What is not there gets the color of what is: it would bleed into the smaller pictures.
        let (sum, many) = level.iter().filter(|p| p[3] > 0).fold(([0u32; 3], 0u32), |(s, n), p| ([s[0] + p[0] as u32, s[1] + p[1] as u32, s[2] + p[2] as u32], n + 1));
        let usual = sum.map(|s| (s / many.max(1)) as u8);
        level.iter_mut().filter(|p| p[3] == 0).for_each(|p| *p = [usual[0], usual[1], usual[2], 0]);
        let mut now = side;
        for _ in 0..levels {
            data.extend(level.iter().flatten());
            level = oz_core::texture::downsample(&level, now, false);
            now = (now / 2).max(1);
        }
    }
    let layers = all.sheets.len().max(1) as u32;
    let size = Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: layers };
    let mut image = Image::new_uninit(size, TextureDimension::D2, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    // Crisp up close, calm far away.
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

pub(crate) struct BricksPlugin;

impl Plugin for BricksPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "bricks.wesl");
        embedded_asset!(app, "bricks_shadow.wesl");
        app.add_plugins(MaterialPlugin::<BrickMaterial>::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_color_can_be_read_back() {
        let at = Bricks::plain(Vec3::new(0.25, 1.0, 0.0));
        assert_eq!(((at.x / 256.0).floor(), (at.x % 256.0).floor(), at.y.floor()), (128.0, 255.0, 0.0));
    }

    #[test]
    fn pictures_have_all_of_their_smaller_ones() {
        let i = image(&Sheets { side: 16, sheets: vec![vec![[9, 9, 9, 255]; 256], vec![[200, 0, 0, 0]; 256]] });
        assert_eq!(i.data.map(|d| d.len()), Some(2 * 4 * (256 + 64 + 16 + 4 + 1)));
    }
}
