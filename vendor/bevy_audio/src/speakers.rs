//! Opnix Zone: the device that is heard can be changed while everything goes on playing.
//!
//! All sounds go into one mixer that stays. Whatever device is open pulls from it, so a change of
//! device, or one that is unplugged, stops nothing and starts nothing anew.

use alloc::{string::String, sync::Arc, vec::Vec};
use bevy_ecs::prelude::*;
use core::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use rodio::{
    ChannelCount, DeviceSinkBuilder, MixerDeviceSink, Sample, SampleRate, Source,
    cpal::{
        self, StreamError,
        traits::{DeviceTrait, HostTrait},
    },
    mixer::{self, Mixer, MixerSource},
};
use std::sync::{Mutex, PoisonError};
use tracing::warn;

/// Plays audio on the device that was chosen, or on the system's own.
#[derive(Resource)]
pub struct AudioOutput {
    mixer: Mixer,
    mixed: Arc<Mutex<MixerSource>>,
    stream: Option<MixerDeviceSink>,
    lost: Arc<AtomicBool>,
}

/// What a device pulls: the mixer, and silence where nothing plays.
struct Pulls(Arc<Mutex<MixerSource>>, ChannelCount, SampleRate);

impl Iterator for Pulls {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        let mut mixed = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        Some(mixed.next().unwrap_or(0.0))
    }
}

impl Source for Pulls {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        self.1
    }
    fn sample_rate(&self) -> SampleRate {
        self.2
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

impl Default for AudioOutput {
    fn default() -> Self {
        const STEREO: ChannelCount = ChannelCount::new(2).unwrap();
        const USUAL: SampleRate = SampleRate::new(48_000).unwrap();
        // As the first device likes it, so that most have nothing to convert.
        let rate = cpal::default_host()
            .default_output_device()
            .and_then(|d| SampleRate::new(d.default_output_config().ok()?.sample_rate()))
            .unwrap_or(USUAL);
        let (mixer, mixed) = mixer::mixer(STEREO, rate);
        let mut output = Self {
            mixer,
            mixed: Arc::new(Mutex::new(mixed)),
            stream: None,
            lost: Arc::default(),
        };
        output.open("");
        output
    }
}

impl AudioOutput {
    /// Opens the device of that name (see [`output_names`]), or the system's own for an empty name and
    /// where there is none such. False if nothing can be heard.
    pub fn open(&mut self, name: &str) -> bool {
        // (First the old one is closed: some can only be open once.)
        self.stream = None;
        self.lost = Arc::default();
        let lost = self.lost.clone();
        let gone = move |error: StreamError| {
            if matches!(error, StreamError::DeviceNotAvailable | StreamError::StreamInvalidated) {
                lost.store(true, Ordering::Relaxed);
            }
        };
        let open = |device: cpal::Device| {
            DeviceSinkBuilder::from_device(device)
                .and_then(|b| b.with_error_callback(gone.clone()).open_sink_or_fallback())
                .ok()
        };
        let named = (!name.is_empty())
            .then(|| devices().into_iter().find(|(n, _)| n == name))
            .flatten()
            .and_then(|(_, device)| open(device));
        let stream = named
            .or_else(|| cpal::default_host().default_output_device().and_then(open))
            .or_else(|| DeviceSinkBuilder::open_default_sink().ok());
        match stream {
            Some(mut stream) => {
                stream.log_on_drop(false);
                let (channels, rate) = {
                    let mixed = self.mixed.lock().unwrap_or_else(PoisonError::into_inner);
                    (mixed.channels(), mixed.sample_rate())
                };
                stream.mixer().add(Pulls(self.mixed.clone(), channels, rate));
                self.stream = Some(stream);
            }
            None => warn!("No audio device found."),
        }
        self.is_open()
    }

    /// Whether there is a device that plays.
    pub fn is_open(&self) -> bool {
        self.stream.is_some()
    }

    /// Whether the device went away, as headphones do that are unplugged.
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    pub(crate) fn mixer(&self) -> &Mixer {
        &self.mixer
    }
}

/// The devices that sound can come from, each with a name of its own.
fn devices() -> Vec<(String, cpal::Device)> {
    let mut all: Vec<(String, cpal::Device)> = Vec::new();
    let Ok(found) = cpal::default_host().output_devices() else {
        return all;
    };
    for device in found {
        // On Linux each of them is listed in a dozen ways. These are the ones for programs.
        #[cfg(target_os = "linux")]
        if !device.id().is_ok_and(|id| {
            ["pipewire", "pulse", "jack", "sysdefault:"].iter().any(|way| id.1.starts_with(way))
        }) {
            continue;
        }
        let Ok(is) = device.description() else {
            continue;
        };
        let name = is.name().trim();
        let same = |n: &String| all.iter().any(|(other, _)| other == n);
        // Two that are called the same are told apart by a number.
        let name = (1..)
            .map(|i| if i == 1 { name.into() } else { alloc::format!("{name} ({i})") })
            .find(|n| !same(n));
        if let Some(name) = name.filter(|n: &String| !n.is_empty()) {
            all.push((name, device));
        }
    }
    all
}

/// The names of all devices that sound can come from. It may take a while to ask for them.
pub fn output_names() -> Vec<String> {
    devices().into_iter().map(|(name, _)| name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;

    #[test]
    fn a_sound_goes_on_where_it_was_on_the_next_device() {
        let (channels, rate) = (ChannelCount::MIN, SampleRate::new(48_000).unwrap());
        let (mixer, mixed) = mixer::mixer(channels, rate);
        let mixed = Arc::new(Mutex::new(mixed));
        mixer.add(SamplesBuffer::new(channels, rate, [0.1, 0.2, 0.3]));
        let mut first = Pulls(mixed.clone(), channels, rate);
        assert_eq!(first.next(), Some(0.1));
        drop(first);
        let mut second = Pulls(mixed, channels, rate);
        assert_eq!([second.next(), second.next()], [Some(0.2), Some(0.3)]);
        // Silence, and no end.
        assert_eq!([second.next(), second.next()], [Some(0.0), Some(0.0)]);
    }
}
