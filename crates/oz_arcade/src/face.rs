//! The lettering of the arcade games: strokes on a small grid, thickened and leaned over in code.

use bevy::prelude::*;
use oz_core::strokes::build;

#[derive(Resource, Clone)]
pub struct Faces {
    pub text: Handle<Font>,
    /// Heavy and leaning: titles and clocks.
    pub loud: Handle<Font>,
}

/// The weight of the strokes of the plain and of the loud letters.
const PLAIN: f32 = 84.0;
const LOUD: f32 = 142.0;

/// How wide words are in one of the two faces, when they are this tall.
pub fn long(text: &str, tall: f32, loud: bool) -> f32 {
    oz_core::strokes::long(text, if loud { LOUD } else { PLAIN }) * tall
}

pub fn install(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let mut add = |bytes: Vec<u8>| fonts.add(Font::from_bytes(bytes));
    let faces = Faces { text: add(build("Arcade", PLAIN, 0.0)), loud: add(build("Arcade Loud", LOUD, 0.2)) };
    app.insert_resource(faces);
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_faces_are_valid_fonts() {
        for bytes in [super::build("A", 84.0, 0.0), super::build("B", 142.0, 0.2)] {
            let mut fonts = bevy::text::FontCx::default();
            let families = fonts.collection.register_fonts(bytes.into(), None);
            assert!(families.len() == 1 && !families[0].1.is_empty());
        }
    }
}
