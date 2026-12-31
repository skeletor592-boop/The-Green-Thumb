//! Short rumble pulses.

use bevy::{
    input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest},
    prelude::*,
};
use std::time::Duration;

/// A pulse on one pad. `strength` 0..1 is scaled by the player's `setting` 0..1.
pub fn pulse(requests: &mut MessageWriter<GamepadRumbleRequest>, gamepad: Entity, strength: f32, setting: f32, seconds: f32) {
    let level = (strength * setting).clamp(0.0, 1.0);
    if level > 0.01 {
        requests.write(GamepadRumbleRequest::Add {
            gamepad,
            intensity: GamepadRumbleIntensity { strong_motor: level, weak_motor: level * 0.7 },
            duration: Duration::from_secs_f32(seconds),
        });
    }
}
