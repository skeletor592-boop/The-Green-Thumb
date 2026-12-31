//! The sounds of Sluice: drops, bells and water, made here from tones and noise.

use crate::{desk::Desk, options::Options};
use bevy::prelude::*;
use oz_core::{rng::Rng, synth::Clip};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fx {
    Move,
    Press,
    Back,
    Deny,
    Key,
    Copied,
    /// Files dropped into the room.
    Drop,
    Get,
    Erase,
    Heart,
    Sent,
    Said,
    Joined,
    Left,
    Offered,
    Done,
    AllDone,
    Trouble,
    Nudge,
    Knock,
    Enter,
}

pub const ALL: [Fx; 21] = [
    Fx::Move, Fx::Press, Fx::Back, Fx::Deny, Fx::Key, Fx::Copied, Fx::Drop, Fx::Get, Fx::Erase, Fx::Heart, Fx::Sent, Fx::Said, Fx::Joined, Fx::Left, Fx::Offered, Fx::Done, Fx::AllDone, Fx::Trouble, Fx::Nudge, Fx::Knock, Fx::Enter,
];

const RATE: f32 = 44_100.0;

struct Mix(Vec<f32>, Rng);

impl Mix {
    fn each(&mut self, from: f32, f: impl Fn(f32, f32) -> f32) {
        let start = (from * RATE) as usize;
        for (i, out) in self.0.iter_mut().enumerate().skip(start) {
            let noise = self.1.range(-1.0, 1.0);
            *out += f((i - start) as f32 / RATE, noise);
        }
    }

    /// A soft bell.
    fn bell(&mut self, from: f32, hz: f32, gain: f32, decay: f32) {
        self.each(from, |t, _| ((TAU * hz * t).sin() + 0.28 * (TAU * hz * 2.0 * t).sin() * (-t * decay).exp() + 0.12 * (TAU * hz * 3.01 * t).sin() * (-t * decay * 2.0).exp()) * gain * (-t * decay).exp() * (t * 400.0).min(1.0));
    }

    /// A drop of water: the tone of a bubble goes up as it closes.
    fn drop(&mut self, from: f32, hz: f32, gain: f32, up: f32, decay: f32) {
        self.each(from, |t, _| (TAU * hz * (t + up * t * t * 0.5)).sin() * gain * (-t * decay).exp() * (t * 900.0).min(1.0));
    }

    /// Water rushing by.
    fn rush(&mut self, gain: f32, from: f32, to: f32, long: f32) {
        let (mut low, mut band) = (0.0f32, 0.0f32);
        for i in 0..self.0.len() {
            let t = i as f32 / RATE;
            let k = (t / long).min(1.0);
            let f = 2.0 * (std::f32::consts::PI * (from + (to - from) * k) / RATE).sin();
            let high = self.1.range(-1.0, 1.0) - low - 0.9 * band;
            band += f * high;
            low += f * band;
            self.0[i] += band * gain * (k * std::f32::consts::PI).sin().max(0.0).powf(1.4);
        }
    }

    /// Knuckles on wood.
    fn knock(&mut self, from: f32, gain: f32) {
        self.each(from, |t, noise| ((TAU * 190.0 * t).sin() * (-t * 34.0).exp() + (TAU * 410.0 * t).sin() * 0.4 * (-t * 60.0).exp() + noise * 0.25 * (-t * 160.0).exp()) * gain * (t * 1_500.0).min(1.0));
    }
}

/// A WAV file.
pub fn clip(fx: Fx) -> Vec<u8> {
    let long = match fx {
        Fx::Move | Fx::Key => 0.09,
        Fx::Press | Fx::Back | Fx::Copied | Fx::Get | Fx::Erase | Fx::Sent | Fx::Said => 0.30,
        Fx::Deny | Fx::Heart | Fx::Offered | Fx::Left | Fx::Joined => 0.55,
        Fx::Drop | Fx::Done | Fx::Trouble | Fx::Nudge | Fx::Knock => 0.9,
        Fx::AllDone | Fx::Enter => 1.6,
    };
    let mut m = Mix(vec![0.0; (long * RATE) as usize], Rng::new(fx as u64 + 5));
    match fx {
        Fx::Move => m.drop(0.0, 720.0, 0.16, 5.0, 70.0),
        Fx::Key => m.drop(0.0, 980.0, 0.15, 3.0, 80.0),
        Fx::Press => {
            m.drop(0.0, 460.0, 0.32, 6.0, 26.0);
            m.drop(0.045, 760.0, 0.16, 6.0, 30.0);
        }
        Fx::Back => m.drop(0.0, 430.0, 0.30, -2.6, 24.0),
        Fx::Deny => {
            m.bell(0.0, 196.0, 0.30, 11.0);
            m.bell(0.10, 174.6, 0.30, 9.0);
        }
        Fx::Copied => {
            m.drop(0.0, 880.0, 0.20, 3.0, 30.0);
            m.drop(0.07, 1318.5, 0.20, 2.0, 24.0);
        }
        Fx::Drop => {
            m.rush(0.22, 500.0, 1_900.0, 0.5);
            m.drop(0.0, 300.0, 0.38, 7.0, 13.0);
            m.drop(0.13, 520.0, 0.24, 8.0, 17.0);
            m.drop(0.22, 840.0, 0.14, 8.0, 20.0);
        }
        Fx::Get => {
            m.drop(0.0, 620.0, 0.24, -2.0, 26.0);
            m.drop(0.06, 460.0, 0.24, -1.6, 22.0);
        }
        Fx::Erase => m.rush(0.30, 1_800.0, 350.0, 0.26),
        Fx::Heart => {
            m.bell(0.0, 659.3, 0.18, 11.0);
            m.bell(0.09, 880.0, 0.20, 9.0);
        }
        Fx::Sent => m.drop(0.0, 560.0, 0.24, 9.0, 22.0),
        Fx::Said => {
            m.drop(0.0, 700.0, 0.22, 4.0, 24.0);
            m.drop(0.08, 930.0, 0.18, 4.0, 26.0);
        }
        Fx::Joined => {
            m.bell(0.0, 523.3, 0.20, 8.0);
            m.bell(0.11, 784.0, 0.22, 7.0);
        }
        Fx::Left => {
            m.bell(0.0, 587.3, 0.18, 8.0);
            m.bell(0.11, 392.0, 0.20, 7.0);
        }
        Fx::Offered => {
            m.drop(0.0, 520.0, 0.24, 6.0, 20.0);
            m.bell(0.07, 987.8, 0.13, 9.0);
        }
        Fx::Done => {
            m.drop(0.0, 420.0, 0.22, 6.0, 18.0);
            m.bell(0.05, 659.3, 0.18, 6.0);
            m.bell(0.15, 987.8, 0.20, 5.0);
        }
        Fx::AllDone => {
            for (i, hz) in [523.3, 659.3, 784.0, 1046.5].into_iter().enumerate() {
                m.bell(i as f32 * 0.10, hz, 0.17, 3.6);
            }
        }
        Fx::Trouble => {
            m.bell(0.0, 233.1, 0.28, 6.0);
            m.bell(0.16, 164.8, 0.30, 5.0);
        }
        Fx::Nudge => {
            for k in 0..3 {
                m.bell(k as f32 * 0.13, if k == 1 { 987.8 } else { 740.0 }, 0.24, 8.0);
            }
        }
        Fx::Knock => {
            for at in [0.0, 0.17, 0.42] {
                m.knock(at, 0.55);
            }
        }
        Fx::Enter => {
            m.rush(0.16, 300.0, 1_400.0, 1.2);
            m.bell(0.05, 392.0, 0.15, 3.2);
            m.bell(0.17, 587.3, 0.16, 3.2);
            m.bell(0.30, 784.0, 0.16, 3.0);
        }
    }
    // Ends in silence, never on a cut.
    let n = m.0.len();
    let fade = (0.02 * RATE) as usize;
    for (i, s) in m.0.iter_mut().enumerate() {
        *s *= ((n - i) as f32 / fade as f32).min(1.0);
    }
    Clip { samples: m.0, rate: RATE as u32, channels: 1 }.wav()
}

#[cfg(feature = "audio")]
#[derive(Resource)]
struct Bank(std::collections::HashMap<Fx, Handle<AudioSource>>);

#[cfg(feature = "audio")]
fn play(mut commands: Commands, bank: Option<Res<Bank>>, mut sources: ResMut<Assets<AudioSource>>, mut desk: ResMut<Desk>, options: Res<Options>) {
    use bevy::audio::{PlaybackMode, Volume};
    if desk.heard.is_empty() {
        return;
    }
    let Some(bank) = bank else {
        // Made when the first is heard, which takes a moment nobody notices.
        commands.insert_resource(Bank(ALL.into_iter().map(|fx| (fx, sources.add(AudioSource { bytes: clip(fx).into() }))).collect()));
        return;
    };
    let level = if options.sound { options.shared.volume * 0.8 } else { 0.0 };
    for fx in std::mem::take(&mut desk.heard) {
        if level > 0.01
            && let Some(clip) = bank.0.get(&fx)
        {
            commands.spawn((AudioPlayer::new(clip.clone()), PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(level), ..default() }));
        }
    }
}

pub fn install(app: &mut App) {
    #[cfg(feature = "audio")]
    app.add_systems(PostUpdate, play);
    #[cfg(not(feature = "audio"))]
    app.add_systems(PostUpdate, |mut desk: ResMut<Desk>, _: Res<Options>| desk.heard.clear());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_heard_and_none_clips_or_ends_on_a_cut() {
        for fx in ALL {
            let wav = clip(fx);
            let samples: Vec<f32> = wav[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32_768.0).collect();
            let top = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!((0.08..0.95).contains(&top), "{fx:?}: {top}");
            assert!(samples[0].abs() < 0.05 && samples[samples.len() - 1].abs() < 0.01, "{fx:?}");
        }
    }
}
