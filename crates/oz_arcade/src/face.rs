//! The lettering of the arcade games: strokes on a small grid, thickened and leaned over in code.

use bevy::prelude::*;
use oz_core::strokes::build;

#[derive(Resource, Clone)]
pub struct Faces {
    pub text: Handle<Font>,
    /// Heavy and leaning: titles and clocks.
    pub loud: Handle<Font>,
}

pub fn install(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let mut add = |bytes: Vec<u8>| fonts.add(Font::from_bytes(bytes));
    let faces = Faces { text: add(build("Arcade", 84.0, 0.0)), loud: add(build("Arcade Loud", 142.0, 0.2)) };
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
