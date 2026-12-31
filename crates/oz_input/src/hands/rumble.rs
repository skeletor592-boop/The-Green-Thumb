//! Pad rumble. Games ask for it by strength and length; the strongest going wins.

use crate::hands::Devices;
use bevy::{
    input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest},
    prelude::*,
};
use std::time::Duration;

#[derive(Resource, Debug)]
pub struct Rumble {
    /// The player's setting, 0..1.
    pub level: f32,
    wanted: Option<(f32, f32, f32)>,
    playing: (f32, f32),
}

impl Default for Rumble {
    fn default() -> Self {
        Self { level: 0.6, wanted: None, playing: (0.0, 0.0) }
    }
}

impl Rumble {
    /// `heavy` is the slow motor (a blow landing), `light` the quick one (a blade, a click).
    pub fn kick(&mut self, heavy: f32, light: f32, seconds: f32) {
        let stronger = self.wanted.is_none_or(|(h, l, _)| heavy + light > h + l);
        if stronger {
            self.wanted = Some((heavy.clamp(0.0, 1.0), light.clamp(0.0, 1.0), seconds));
        }
    }

    /// What to send now, if it is worth more than what is still playing.
    fn next(&mut self, dt: f32) -> Option<(f32, f32, f32)> {
        self.playing.1 -= dt;
        let (heavy, light, seconds) = self.wanted.take()?;
        let strength = heavy + light;
        if self.level <= 0.0 || self.playing.1 > 0.0 && strength < self.playing.0 {
            return None;
        }
        self.playing = (strength, seconds);
        Some((heavy * self.level, light * self.level, seconds))
    }
}

pub(crate) fn play(time: Res<Time<Real>>, devices: Res<Devices>, mut rumble: ResMut<Rumble>, mut requests: MessageWriter<GamepadRumbleRequest>) {
    let Some((heavy, light, seconds)) = rumble.next(time.delta_secs()) else { return };
    let Some(gamepad) = devices.pad.filter(|_| devices.is_pad()) else { return };
    requests.write(GamepadRumbleRequest::Stop { gamepad });
    requests.write(GamepadRumbleRequest::Add {
        gamepad,
        intensity: GamepadRumbleIntensity { strong_motor: heavy, weak_motor: light },
        duration: Duration::from_secs_f32(seconds.clamp(0.02, 1.5)),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tick_never_cuts_a_big_hit_short() {
        let mut r = Rumble { level: 1.0, ..default() };
        r.kick(0.9, 0.5, 0.3);
        r.kick(0.1, 0.1, 0.05);
        assert_eq!(r.next(0.016), Some((0.9, 0.5, 0.3)));
        r.kick(0.1, 0.1, 0.05);
        assert_eq!(r.next(0.016), None);
        r.kick(0.1, 0.1, 0.05);
        assert!(r.next(0.5).is_some());
        r.level = 0.0;
        r.kick(1.0, 1.0, 1.0);
        assert_eq!(r.next(0.5), None);
    }
}
