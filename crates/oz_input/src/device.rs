//! Which device the player is using right now, for prompts, the cursor and rumble.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    #[default]
    Keyboard,
    Pad(Entity),
}

/// A stick has to be pushed this far, or the mouse moved this many pixels in a frame, to count
/// as picking the device up. A drifting stick or a nudged desk must not flip the prompts.
const PUSH: f32 = 0.45;
const NUDGE: f32 = 2.5;

/// Did the player deliberately touch this pad this frame?
pub fn pad_touched(pad: &Gamepad) -> bool {
    pad.get_just_pressed().next().is_some() || pad.left_stick().length() > PUSH || pad.right_stick().length() > PUSH
}

pub fn keyboard_touched(keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, motion: Vec2) -> bool {
    keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some() || motion.length() > NUDGE
}

impl Device {
    /// The device in use after this frame. The one in use wins a tie.
    pub fn update(self, keyboard: bool, touched_pad: Option<Entity>) -> Self {
        match (self, keyboard, touched_pad) {
            (Device::Keyboard, true, _) => self,
            (_, _, Some(pad)) => Device::Pad(pad),
            (_, true, None) => Device::Keyboard,
            _ => self,
        }
    }

    pub fn is_pad(self) -> bool {
        matches!(self, Device::Pad(_))
    }
}
