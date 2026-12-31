//! Writes sounds to WAV files for listening to and looking at:
//! `cargo run --release -p oz_core --example sounds -- DIR` (every sound in every place it is
//! made for, and a drive in each vehicle as the game mixes it).

use oz_core::synth::{Clip, Sfx, Space, engines, engines::SAMPLE_RATE, render_in};

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let save = |name: &str, samples: &[f32]| std::fs::write(format!("{dir}/{name}.wav"), Clip { samples: samples.to_vec(), rate: SAMPLE_RATE, channels: 1 }.wav()).expect("written");
    let (mut bytes, since) = (0, std::time::Instant::now());
    for sfx in Sfx::all() {
        for space in sfx.spaces() {
            for take in 0..sfx.takes(*space) {
                let wav = render_in(sfx, take, *space).wav();
                bytes += wav.len();
                std::fs::write(format!("{dir}/{sfx:?}_{space:?}{take}.wav").replace(['(', ')'], ""), wav).expect("written");
            }
        }
    }
    println!("{} MB in {:.1?}", bytes / 1_000_000, since.elapsed());
    for (name, sfx, start, gears) in [("jeep", Sfx::EngineLight, Sfx::StartLight, 5), ("carrier", Sfx::EngineDiesel, Sfx::StartHeavy, 5), ("tank", Sfx::EngineTank, Sfx::StartHeavy, 4)] {
        let rig = engines::rig(sfx);
        let takes = [0, 1, 2].map(|take| render_in(sfx, take, Space::Open).samples);
        let (starter, tracks) = (render_in(start, 0, Space::Open).samples, render_in(Sfx::Tracks, 0, Space::Open).samples);
        let mut gears_at = engines::Gearbox::new(&rig);
        let (mut at, mut clatter) = ([0.0f32; 3], 0.0f32);
        let play = |clip: &[f32], at: &mut f32, speed: f32| {
            *at = (*at + speed) % clip.len() as f32;
            let i = *at as usize;
            clip[i] + (clip[(i + 1) % clip.len()] - clip[i]) * at.fract()
        };
        let dt = 1.0 / SAMPLE_RATE as f32;
        let out: Vec<f32> = (0..SAMPLE_RATE * 20)
            .map(|i| {
                let t = i as f32 * dt;
                // Start, tick over, off to full speed, along, and back to a stand.
                let (k, push) = if t < 4.0 { (0.0, 0.0) } else if t < 11.0 { ((t - 4.0) / 7.0, 0.8) } else if t < 14.0 { (1.0, 0.0) } else { ((1.0 - (t - 14.0) / 3.5).max(0.0), 0.0) };
                gears_at.step(&rig, gears, k, push, 0.0, dt);
                let blend = rig.blend(gears_at.rpm);
                let engine: f32 = (0..3).map(|n| play(&takes[n], &mut at[n], blend[n].0) * blend[n].1).sum();
                let mut x = engine * (0.5 + 0.5 * gears_at.load) * ((t - 0.7) / 0.9).clamp(0.0, 1.0) + starter.get(i as usize).copied().unwrap_or(0.0) * 0.8;
                if name == "tank" {
                    x += play(&tracks, &mut clatter, 0.65 + 0.6 * k) * (k * 2.0).min(1.0) * 0.5;
                }
                (x * 0.8).tanh()
            })
            .collect();
        save(&format!("drive_{name}"), &out);
    }
}
