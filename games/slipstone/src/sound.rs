//! Sound effects and playback. Every sound is made here, from decaying tones and noise.

use crate::{
    level::Skin,
    music::{self, RATE, wav},
    save::Settings,
};
use bevy::prelude::*;
#[cfg(feature = "audio")]
use bevy::audio::{AudioSinkPlayback, PlaybackMode, Volume};
use oz_arcade::sfx::{Mix, semis, space};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fx {
    Jump,
    Knock,
    Gem,
    AllGems,
    Check,
    Finish,
    Fall,
    Boost,
    Spring,
    Cannon,
    Zap,
    Bumper,
    Took,
    Used,
    Switch,
    Warp,
    Relic,
    Clock,
    Locked,
    Count,
    Go,
    Medal,
    Unlock,
    Crack,
    Move,
    Accept,
    Back,
    Deny,
    Place,
    Erase,
    Turn,
    Knob,
    Smash,
    Stomp,
    /// Coming down from a height.
    Land,
    KnockWood,
    KnockMetal,
    KnockSoft,
    KnockGlass,
    /// Something is right behind you.
    Heart,
    /// Turning hard.
    Skid,
    /// Through the gate into the next stretch.
    Stretch,
    /// A round number of metres.
    Mark,
    Record,
}

const ALL: [Fx; 44] = [
    Fx::Jump, Fx::Knock, Fx::Gem, Fx::AllGems, Fx::Check, Fx::Finish, Fx::Fall, Fx::Boost, Fx::Spring, Fx::Cannon, Fx::Zap, Fx::Bumper, Fx::Took, Fx::Used, Fx::Switch, Fx::Warp,
    Fx::Relic, Fx::Clock, Fx::Locked, Fx::Count, Fx::Go, Fx::Medal, Fx::Unlock, Fx::Crack, Fx::Move, Fx::Accept, Fx::Back, Fx::Deny, Fx::Place, Fx::Erase, Fx::Turn, Fx::Knob, Fx::Smash, Fx::Stomp,
    Fx::Land, Fx::KnockWood, Fx::KnockMetal, Fx::KnockSoft, Fx::KnockGlass, Fx::Heart, Fx::Skid, Fx::Stretch, Fx::Mark, Fx::Record,
];

/// How big a place each sound is heard in: how much of it comes back, and for how long.
fn place(fx: Fx) -> (f32, f32) {
    match fx {
        Fx::Move | Fx::Knob | Fx::Turn | Fx::Erase | Fx::Place | Fx::Deny | Fx::Locked => (0.10, 0.12),
        Fx::Accept | Fx::Back | Fx::Count | Fx::Skid | Fx::KnockSoft | Fx::Heart => (0.18, 0.25),
        Fx::Gem | Fx::Check | Fx::Mark | Fx::Clock | Fx::Took => (0.45, 0.9),
        Fx::AllGems | Fx::Relic | Fx::Finish | Fx::Unlock | Fx::Medal | Fx::Record | Fx::Stretch | Fx::Warp | Fx::Go => (0.55, 1.5),
        Fx::Cannon | Fx::Smash | Fx::Stomp | Fx::Crack => (0.50, 1.2),
        _ => (0.32, 0.5),
    }
}

fn render(fx: Fx) -> Vec<f32> {
    let mut m = Mix::new(match fx {
        Fx::Finish | Fx::Unlock | Fx::Relic | Fx::Cannon | Fx::AllGems => 2.2,
        Fx::Record | Fx::Stretch => 1.8,
        Fx::Fall | Fx::Warp | Fx::Boost | Fx::Medal | Fx::Check | Fx::Gem | Fx::Clock | Fx::Bumper => 1.1,
        _ => 0.45,
    });
    match fx {
        Fx::Jump => {
            m.each(0.0, |t, _| (TAU * (190.0 * t + 620.0 * t * t)).sin() * 0.45 * (-t * 13.0).exp());
            m.sweep(0.0, |t| 0.5 * (-t * 24.0).exp(), |t| 900.0 + 5_000.0 * t, 0.8);
        }
        // Glass on stone.
        Fx::Knock => {
            m.strike(0.0, 0.5, &[(118.0, 1.0, 26.0), (1_730.0, 0.42, 46.0), (2_980.0, 0.32, 58.0), (4_610.0, 0.20, 80.0), (640.0, 0.4, 40.0)]);
            m.sweep(0.0, |t| 0.5 * (-t * 160.0).exp(), |_| 2_600.0, 0.7);
        }
        Fx::KnockWood => {
            m.strike(0.0, 0.55, &[(196.0, 1.0, 30.0), (527.0, 0.55, 42.0), (1_038.0, 0.30, 60.0), (1_690.0, 0.14, 85.0)]);
            m.sweep(0.0, |t| 0.35 * (-t * 190.0).exp(), |_| 1_500.0, 0.8);
        }
        Fx::KnockMetal => {
            m.strike(0.0, 0.34, &[(163.0, 1.0, 14.0), (449.0, 0.7, 9.0), (1_237.0, 0.55, 10.0), (2_421.0, 0.38, 12.0), (3_998.0, 0.24, 15.0), (5_970.0, 0.14, 21.0)]);
            m.sweep(0.0, |t| 0.4 * (-t * 220.0).exp(), |_| 4_200.0, 0.6);
        }
        Fx::KnockSoft => {
            m.strike(0.0, 0.7, &[(84.0, 1.0, 24.0), (141.0, 0.4, 34.0)]);
            m.sweep(0.0, |t| 0.45 * (-t * 55.0).exp(), |_| 480.0, 0.9);
        }
        Fx::KnockGlass => {
            m.strike(0.0, 0.34, &[(140.0, 0.6, 30.0), (1_870.0, 0.8, 11.0), (3_120.0, 0.5, 14.0), (5_230.0, 0.3, 19.0), (7_410.0, 0.15, 26.0)]);
            m.sweep(0.0, |t| 0.3 * (-t * 260.0).exp(), |_| 6_000.0, 0.6);
        }
        Fx::Land => {
            m.each(0.0, |t, _| (TAU * (52.0 * t + 2.4 * (1.0 - (-t * 26.0).exp()))).sin() * 0.9 * (-t * 15.0).exp());
            m.sweep(0.0, |t| 0.5 * (-t * 32.0).exp(), |t| 1_300.0 * (-t * 20.0).exp() + 220.0, 0.8);
            // Grit thrown up, coming down.
            m.sweep(0.03, |t| 0.14 * (t * 40.0).min(1.0) * (-t * 13.0).exp(), |_| 3_400.0, 0.7);
        }
        Fx::Heart => {
            for (at, k) in [(0.0, 1.0), (0.17, 0.7)] {
                m.each(at, |t, _| (TAU * (40.0 * t + 1.6 * (1.0 - (-t * 30.0).exp()))).sin() * 0.95 * k * (t * 300.0).min(1.0) * (-t * 17.0).exp());
            }
        }
        Fx::Skid => {
            m.sweep(0.0, |t| 0.40 * (t * 30.0).min(1.0) * (-t * 9.0).exp() * (0.7 + 0.3 * (TAU * 33.0 * t).sin()), |t| 1_500.0 - 1_400.0 * t, 0.35);
        }
        Fx::Stretch => {
            m.sweep(0.0, |t| 0.6 * (t * 5.0).min(1.0) * (-t * 2.6).exp(), |t| 350.0 + 6_500.0 * (1.0 - (-t * 3.0).exp()), 0.35);
            for (i, n) in [-12.0, 0.0, 7.0, 14.0, 19.0].into_iter().enumerate() {
                m.bell(0.05 + i as f32 * 0.05, semis(n), 0.17, 2.2);
            }
            m.strike(0.0, 0.5, &[(58.0, 1.0, 6.0)]);
        }
        Fx::Mark => {
            m.bell(0.0, semis(7.0), 0.22, 8.0);
            m.bell(0.07, semis(12.0), 0.24, 6.0);
        }
        Fx::Record => {
            for (i, n) in [0.0, 4.0, 7.0, 12.0, 11.0, 14.0, 19.0].into_iter().enumerate() {
                let at = [0.0, 0.08, 0.16, 0.24, 0.42, 0.42, 0.50][i];
                m.bell(at, semis(n), 0.19, 2.6);
                m.each(at, |t, _| ((semis(n - 12.0) * t).fract() * 2.0 - 1.0) * 0.05 * (t * 50.0).min(1.0) * (-t * 3.4).exp());
            }
            m.strike(0.42, 0.6, &[(65.0, 1.0, 5.0)]);
            m.sweep(0.42, |t| 0.18 * (-t * 3.5).exp(), |_| 7_500.0, 0.9);
        }
        // Two notes of glass, a sparkle over them and a touch of weight below.
        Fx::Gem => {
            m.bell(0.0, semis(12.0), 0.30, 6.0);
            m.bell(0.055, semis(19.0), 0.26, 5.0);
            m.bell(0.0, semis(24.0), 0.09, 9.0);
            m.bell(0.11, semis(31.0), 0.07, 7.0);
            m.sweep(0.0, |t| 0.10 * (-t * 16.0).exp(), |t| 6_000.0 + 3_000.0 * t, 0.3);
            m.strike(0.0, 0.16, &[(semis(-12.0), 1.0, 22.0)]);
        }
        Fx::AllGems => [0.0, 4.0, 7.0, 11.0, 14.0, 19.0].iter().enumerate().for_each(|(i, n)| m.bell(i as f32 * 0.07, semis(12.0 + n), 0.22, 3.0)),
        Fx::Check => {
            m.sweep(0.0, |t| 0.30 * (t * 30.0).min(1.0) * (-t * 7.0).exp(), |t| 700.0 + 4_500.0 * t, 0.35);
            m.bell(0.0, semis(7.0), 0.26, 4.5);
            m.bell(0.09, semis(14.0), 0.28, 4.0);
        }
        Fx::Finish => {
            for (at, notes) in [(0.0, [0.0, 4.0, 7.0]), (0.16, [2.0, 7.0, 11.0]), (0.32, [7.0, 12.0, 16.0])] {
                for n in notes {
                    m.bell(at, semis(n), 0.17, if at > 0.3 { 1.8 } else { 6.0 });
                    m.each(at, |t, _| {
                        let p = (semis(n - 12.0) * t).fract() * 2.0 - 1.0;
                        p * 0.07 * (t * 60.0).min(1.0) * (-t * if at > 0.3 { 1.9 } else { 7.0 }).exp()
                    });
                }
            }
            m.strike(0.32, 0.6, &[(62.0, 1.0, 5.0)]);
            m.sweep(0.32, |t| 0.25 * (-t * 3.0).exp(), |_| 7_000.0, 0.9);
        }
        Fx::Fall => {
            m.each(0.0, |t, _| (TAU * (640.0 * t - 270.0 * t * t)).sin() * 0.30 * (-t * 2.6).exp() * (t * 40.0).min(1.0));
            m.sweep(0.0, |t| 0.5 * (t * 9.0).min(1.0) * (-t * 3.4).exp(), |t| 2_600.0 * (-t * 2.4).exp() + 160.0, 0.4);
        }
        Fx::Boost => {
            m.sweep(0.0, |t| 0.75 * (t * 50.0).min(1.0) * (-t * 4.0).exp(), |t| 300.0 + 5_500.0 * (1.0 - (-t * 6.0).exp()), 0.3);
            m.each(0.0, |t, _| {
                let f = 70.0 + 240.0 * (1.0 - (-t * 5.0).exp());
                ((f * t).fract() * 2.0 - 1.0) * 0.20 * (-t * 5.0).exp()
            });
        }
        Fx::Spring => {
            m.each(0.0, |t, _| {
                let f = 170.0 + 260.0 * t * 2.0 + 60.0 * (TAU * 24.0 * t).sin() * (-t * 8.0).exp();
                (TAU * f * t).sin() * 0.5 * (-t * 8.0).exp()
            });
            m.strike(0.0, 0.3, &[(1_250.0, 0.6, 30.0), (2_100.0, 0.4, 36.0)]);
        }
        Fx::Cannon => {
            m.each(0.0, |t, n| ((TAU * (38.0 * t + 4.5 * (1.0 - (-t * 18.0).exp()))).sin() * 1.3 + n * (-t * 22.0).exp()) .tanh() * 0.9 * (-t * 3.4).exp());
            m.sweep(0.0, |t| 0.9 * (-t * 5.0).exp(), |t| 1_800.0 * (-t * 5.0).exp() + 120.0, 0.6);
        }
        Fx::Zap => m.each(0.0, |t, n| {
            let buzz = if (118.0 * t).fract() < 0.3 { 1.0 } else { -0.4 };
            (buzz * 0.4 + n * 0.35 * if (t * 61.0).fract() < 0.5 { 1.0 } else { 0.2 }) * (-t * 9.0).exp()
        }),
        Fx::Bumper => {
            m.strike(0.0, 0.45, &[(92.0, 1.0, 16.0), (880.0, 0.5, 9.0), (1_322.0, 0.35, 10.0), (2_640.0, 0.2, 14.0)]);
            m.sweep(0.0, |t| 0.4 * (-t * 70.0).exp(), |_| 1_800.0, 0.6);
        }
        Fx::Took => [0.0, 7.0, 12.0].iter().enumerate().for_each(|(i, n)| m.each(i as f32 * 0.05, |t, _| (TAU * semis(*n) * t).sin().signum() * 0.09 * (-t * 14.0).exp() + (TAU * semis(*n) * t).sin() * 0.16 * (-t * 10.0).exp())),
        Fx::Used => {
            m.sweep(0.0, |t| 0.8 * (-t * 8.0).exp(), |t| 500.0 + 7_000.0 * t, 0.3);
            m.each(0.0, |t, _| (TAU * (260.0 * t + 700.0 * t * t)).sin() * 0.35 * (-t * 7.0).exp());
        }
        Fx::Switch => {
            m.strike(0.0, 0.5, &[(210.0, 0.8, 50.0), (1_900.0, 0.4, 90.0)]);
            m.bell(0.07, semis(5.0), 0.25, 8.0);
        }
        Fx::Warp => {
            m.each(0.0, |t, _| {
                let f = 180.0 + 900.0 * (TAU * 1.3 * t).sin().abs();
                (TAU * f * t + 3.0 * (TAU * 31.0 * t).sin()).sin() * 0.30 * (t * 20.0).min(1.0) * (-t * 3.8).exp()
            });
            m.sweep(0.0, |t| 0.4 * (-t * 4.0).exp(), |t| 900.0 + 3_500.0 * (TAU * 2.0 * t).sin().abs(), 0.25);
        }
        Fx::Relic => [0.0, 2.0, 7.0, 9.0, 14.0, 19.0, 21.0, 26.0].iter().enumerate().for_each(|(i, n)| m.bell(i as f32 * 0.085, semis(*n), 0.17, 2.4)),
        Fx::Clock => {
            for i in 0..3 {
                m.strike(i as f32 * 0.08, 0.35, &[(2_400.0 - 500.0 * (i % 2) as f32, 1.0, 90.0)]);
            }
            m.bell(0.22, semis(16.0), 0.28, 5.0);
        }
        Fx::Locked | Fx::Deny => m.each(0.0, |t, _| ((TAU * 146.0 * t).sin() + (TAU * 155.0 * t).sin()) * 0.24 * if t < 0.09 || (0.13..0.28).contains(&t) { 1.0 } else { 0.0 }),
        Fx::Count => m.each(0.0, |t, _| (TAU * 523.0 * t).sin() * 0.4 * (-t * 9.0).exp()),
        Fx::Go => [0.0, 7.0, 12.0].iter().for_each(|n| m.each(0.0, |t, _| (TAU * semis(n + 0.0) * t).sin() * 0.20 * (-t * 5.0).exp())),
        Fx::Medal => {
            m.strike(0.0, 0.40, &[(1_046.0, 0.8, 5.0), (2_093.0, 0.4, 6.0), (3_322.0, 0.3, 8.0), (5_100.0, 0.15, 11.0)]);
        }
        Fx::Unlock => {
            [0.0, 4.0, 7.0, 12.0, 16.0, 19.0, 24.0].iter().enumerate().for_each(|(i, n)| m.bell(i as f32 * 0.06, semis(*n), 0.16, 2.0));
            m.sweep(0.0, |t| 0.22 * (t * 2.0).min(1.0) * (-t * 2.0).exp(), |t| 3_000.0 + 5_000.0 * t, 0.4);
        }
        Fx::Smash => {
            m.sweep(0.0, |t| 1.1 * (-t * 16.0).exp(), |_| 5_200.0, 0.4);
            m.strike(0.0, 0.5, &[(120.0, 1.0, 20.0)]);
            // Bits of glass landing.
            for i in 0..14 {
                let at = 0.03 + i as f32 * 0.038 + (i as f32 * 1.7).sin().abs() * 0.03;
                let hz = 2_300.0 + (i as f32 * 2.9).sin().abs() * 4_200.0;
                m.strike(at, 0.13 * (1.0 - i as f32 * 0.05), &[(hz, 1.0, 30.0), (hz * 1.51, 0.6, 42.0)]);
            }
        }
        Fx::Stomp => {
            m.each(0.0, |t, n| ((TAU * (34.0 * t + 5.5 * (1.0 - (-t * 14.0).exp()))).sin() * 1.5 + n * 0.8 * (-t * 26.0).exp()).tanh() * (-t * 5.0).exp());
            m.sweep(0.02, |t| 0.5 * (-t * 6.0).exp(), |t| 900.0 * (-t * 7.0).exp() + 90.0, 0.5);
        }
        Fx::Crack => {
            m.sweep(0.0, |t| 0.8 * (-t * 18.0).exp() * if (t * 47.0).fract() < 0.55 { 1.0 } else { 0.25 }, |_| 1_100.0, 0.5);
            m.strike(0.0, 0.4, &[(150.0, 1.0, 22.0)]);
        }
        Fx::Move => m.strike(0.0, 0.20, &[(1_560.0, 0.8, 90.0), (780.0, 0.6, 70.0)]),
        Fx::Accept => {
            m.bell(0.0, semis(7.0), 0.20, 16.0);
            m.bell(0.055, semis(12.0), 0.22, 13.0);
        }
        Fx::Back => {
            m.bell(0.0, semis(7.0), 0.18, 18.0);
            m.bell(0.055, semis(2.0), 0.20, 15.0);
        }
        Fx::Place => {
            m.strike(0.0, 0.5, &[(160.0, 1.0, 34.0), (420.0, 0.5, 44.0), (1_350.0, 0.25, 80.0)]);
            m.bell(0.02, semis(12.0), 0.10, 16.0);
        }
        Fx::Erase => m.sweep(0.0, |t| 0.6 * (-t * 14.0).exp(), |t| 2_400.0 * (-t * 9.0).exp() + 200.0, 0.4),
        Fx::Turn => m.strike(0.0, 0.32, &[(980.0, 0.7, 60.0), (1_470.0, 0.4, 70.0)]),
        Fx::Knob => m.strike(0.0, 0.16, &[(2_100.0, 0.8, 130.0)]),
    }
    let n = m.out.len();
    let fade = RATE as usize / 100;
    m.out.iter_mut().enumerate().for_each(|(i, v)| *v = v.clamp(-1.0, 1.0) * ((n - i) as f32 / fade as f32).min(1.0));
    m.out
}

const HUMS: usize = 6;

/// Sounds under a rolling marble, looping: stone, ice, the wind of speed, wood, metal, and soft ground.
fn rolling(kind: usize) -> Vec<f32> {
    let seconds = 3.0;
    let n = (seconds * RATE as f32) as usize;
    let mut m = Mix::new(seconds * 1.25);
    match kind {
        0 => {
            m.sweep(0.0, |t| 0.8 * (0.75 + 0.25 * (TAU * 7.0 * t).sin() * (TAU * 1.0 * t).sin()), |_| 170.0, 0.55);
            m.sweep(0.0, |_| 0.20, |t| 700.0 + 160.0 * (TAU * 3.0 * t).sin(), 0.5);
        }
        1 => {
            m.sweep(0.0, |_| 0.22, |t| 3_600.0 + 700.0 * (TAU * 2.0 * t).sin(), 0.22);
            m.sweep(0.0, |_| 0.35, |_| 420.0, 0.6);
        }
        3 => {
            // Hollow, with the joints of the boards going by.
            m.sweep(0.0, |t| 0.75 * (0.8 + 0.2 * (TAU * 5.0 * t).sin()), |_| 235.0, 0.35);
            for i in 0..23 {
                m.strike(i as f32 * 0.163, 0.13, &[(210.0, 1.0, 40.0), (560.0, 0.5, 60.0)]);
            }
        }
        4 => {
            m.sweep(0.0, |_| 0.45, |_| 210.0, 0.5);
            m.sweep(0.0, |t| 0.20 * (0.8 + 0.2 * (TAU * 9.0 * t).sin()), |_| 1_240.0, 0.06);
            m.sweep(0.0, |_| 0.10, |_| 2_430.0, 0.05);
        }
        5 => {
            m.sweep(0.0, |_| 0.55, |_| 130.0, 0.8);
            m.sweep(0.0, |t| 0.16 * (0.6 + 0.4 * (TAU * 4.0 * t).sin() * (TAU * 7.0 * t).sin()), |_| 2_600.0, 0.9);
        }
        _ => m.sweep(0.0, |t| 0.6 + 0.2 * (TAU * t).sin(), |t| 520.0 + 130.0 * (TAU * 2.0 * t / 3.0).sin(), 0.4),
    }
    // The end blends into the beginning.
    let over = m.out.len() - n;
    (0..n).map(|i| if i < over { let k = i as f32 / over as f32; m.out[i] * k.sqrt() + m.out[n + i] * (1.0 - k).sqrt() } else { m.out[i] }).collect()
}

/// One effect as a WAV file, room and all, for whoever plays it without this game's [`Speaker`].
pub fn clip(fx: Fx) -> Vec<u8> {
    let (wet, tail) = place(fx);
    wav(&space(&render(fx), wet, tail), 2)
}

/// Ask for sounds here; they play at the end of the frame.
#[derive(Resource, Default)]
pub struct Speaker {
    queue: Vec<(Fx, f32, f32)>,
    /// The fastest marble rolling on something: speed, surface.
    pub roll: Option<(f32, Skin)>,
    /// And through the air.
    pub wind: f32,
    /// Which song, and how much of its drive to let in (0..1).
    pub song: usize,
    /// Seconds since it changed.
    pub since: f32,
    pub drive: f32,
    /// Quieter under menus.
    pub hush: bool,
    /// Another window is in front.
    pub away: bool,
}

impl Speaker {
    #[cfg(feature = "audio")]
    fn awake(&self) -> f32 {
        !self.away as u8 as f32
    }

    pub fn play(&mut self, fx: Fx) {
        self.play_as(fx, 1.0, 1.0);
    }

    pub fn play_as(&mut self, fx: Fx, volume: f32, pitch: f32) {
        if self.queue.len() < 24 {
            self.queue.push((fx, volume, pitch));
        }
    }
}

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Speaker>();
        #[cfg(feature = "audio")]
        app.init_resource::<Jukebox>().add_systems(Startup, load).add_systems(PostUpdate, (play, hum, jukebox));
        #[cfg(not(feature = "audio"))]
        app.add_systems(PostUpdate, |mut speaker: ResMut<Speaker>| speaker.queue.clear());
    }
}

#[cfg(feature = "audio")]
#[derive(Resource)]
struct Bank(std::collections::HashMap<Fx, Handle<AudioSource>>);

#[cfg(feature = "audio")]
#[derive(Component)]
struct Hum(usize);

#[cfg(feature = "audio")]
#[derive(Component)]
struct Playing {
    song: usize,
    layer: usize,
    level: f32,
}

#[cfg(feature = "audio")]
#[derive(Resource, Default)]
struct Jukebox {
    songs: std::collections::HashMap<usize, [Handle<AudioSource>; 2]>,
    /// On a thread of its own: the engine's helpers also ready what is to be drawn, and a song in
    /// their way leaves the screen black until it is written.
    making: Option<(usize, std::sync::Arc<std::sync::Mutex<Option<[Vec<u8>; 2]>>>)>,
}

#[cfg(feature = "audio")]
fn load(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let made: Vec<(Fx, Vec<u8>)> = std::thread::scope(|scope| {
        let hands: Vec<_> = ALL.chunks(11).map(|set| scope.spawn(move || set.iter().map(|fx| (*fx, clip(*fx))).collect::<Vec<_>>())).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    commands.insert_resource(Bank(made.into_iter().map(|(fx, bytes)| (fx, sources.add(AudioSource { bytes: bytes.into() }))).collect()));
    for i in 0..HUMS {
        commands.spawn((Hum(i), AudioPlayer::new(sources.add(AudioSource { bytes: wav(&rolling(i), 1).into() })), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0))));
    }
}

#[cfg(feature = "audio")]
fn play(mut commands: Commands, bank: Res<Bank>, mut speaker: ResMut<Speaker>, settings: Res<Settings>) {
    for (fx, volume, pitch) in std::mem::take(&mut speaker.queue) {
        let level = volume * settings.volume * settings.sound * speaker.awake();
        if level > 0.01
            && let Some(clip) = bank.0.get(&fx)
        {
            commands.spawn((AudioPlayer::new(clip.clone()), PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(level), speed: pitch.clamp(0.3, 3.0), ..default() }));
        }
    }
}

#[cfg(feature = "audio")]
fn hum(speaker: Res<Speaker>, settings: Res<Settings>, time: Res<Time<Real>>, mut hums: Query<(&Hum, &mut AudioSink)>, mut now: Local<[f32; HUMS]>) {
    let (speed, skin) = speaker.roll.unwrap_or((0.0, Skin::Track));
    let k = (speed / 26.0).clamp(0.0, 1.3);
    let ground = match skin {
        Skin::Ice | Skin::Glass => 1,
        Skin::Wood => 3,
        Skin::Metal => 4,
        Skin::Grass | Skin::Sand | Skin::Grip | Skin::Bouncy => 5,
        _ => 0,
    };
    let mut want = [0.0; HUMS];
    want[ground] = 0.75 * k;
    want[2] = (speaker.wind / 34.0).clamp(0.0, 1.0).powi(2) * 0.8;
    for (hum, mut sink) in &mut hums {
        let level = &mut now[hum.0];
        *level += (want[hum.0] - *level) * (time.delta_secs() * 14.0).min(1.0);
        sink.set_volume(Volume::Linear(*level * settings.volume * settings.sound * settings.rolling * 1.2 * speaker.awake()));
        sink.set_speed(if hum.0 == 2 { 0.7 + speaker.wind / 40.0 } else { 0.55 + k * 0.95 });
    }
}

/// Fades to the song wanted, making it first if it has never been played.
#[cfg(feature = "audio")]
fn jukebox(
    mut commands: Commands,
    mut box_: ResMut<Jukebox>,
    mut sources: ResMut<Assets<AudioSource>>,
    speaker: Res<Speaker>,
    settings: Res<Settings>,
    time: Res<Time<Real>>,
    // (Without a sound card there is never a sink.)
    mut playing: Query<(Entity, &mut Playing, Option<&mut AudioSink>)>,
) {
    let done = box_.making.as_ref().and_then(|(song, desk)| Some((*song, desk.try_lock().ok()?.take()?)));
    if let Some((song, layers)) = done {
        box_.songs.insert(song, layers.map(|bytes| sources.add(AudioSource { bytes: bytes.into() })));
        box_.making = None;
    }
    let want = speaker.song;
    // Two songs at most are kept: they are big, and a weak machine has little room.
    if box_.songs.len() > 2 {
        let old: Vec<usize> = box_.songs.keys().copied().filter(|s| *s != want && !playing.iter().any(|(_, p, _)| p.song == *s)).collect();
        for song in old {
            box_.songs.remove(&song);
        }
    }
    if !box_.songs.contains_key(&want) && box_.making.is_none() && settings.music > 0.0 {
        let desk = std::sync::Arc::default();
        box_.making = Some((want, std::sync::Arc::clone(&desk)));
        std::thread::spawn(move || {
            let layers = music::render(want).map(|s| wav(&s, 2));
            *desk.lock().unwrap_or_else(|e| e.into_inner()) = Some(layers);
        });
    }
    if settings.music > 0.0
        && !playing.iter().any(|(_, p, _)| p.song == want)
        && let Some(layers) = box_.songs.get(&want)
    {
        for (layer, source) in layers.iter().enumerate() {
            commands.spawn((Playing { song: want, layer, level: 0.0 }, AudioPlayer::new(source.clone()), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0))));
        }
    }
    let dt = time.delta_secs();
    for (e, mut p, sink) in &mut playing {
        let on = p.song == want && settings.music > 0.0;
        let target = if !on { 0.0 } else { (if p.layer == 0 { 1.0 } else { speaker.drive.clamp(0.0, 1.0) }) * if speaker.hush { 0.55 } else { 1.0 } };
        p.level += (target - p.level).clamp(-dt * 0.9, dt * 0.7);
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(p.level * settings.volume * settings.music * 0.62 * speaker.awake()));
        }
        if !on && p.level <= 0.001 {
            commands.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_heard_and_none_blows_up() {
        for (i, fx) in ALL.into_iter().enumerate() {
            assert_eq!(fx as usize, i);
            let s = render(fx);
            let peak = s.iter().fold(0.0f32, |p, v| p.max(v.abs()));
            assert!(s.iter().all(|v| v.is_finite()) && peak > 0.05, "{fx:?} peaks at {peak}");
            let (wet, tail) = place(fx);
            let heard = space(&s, wet, tail);
            let end = heard[heard.len() - 200..].iter().fold(0.0f32, |p, v| p.max(v.abs()));
            assert!(heard.iter().all(|v| v.is_finite() && v.abs() < 1.0) && end < 0.02, "{fx:?} does not die away: {end}");
            if let Some(dir) = std::env::var_os("SONGS") {
                std::fs::write(std::path::Path::new(&dir).join(format!("fx-{fx:?}.wav")), wav(&heard, 2)).unwrap();
            }
        }
        for i in 0..HUMS {
            let s = rolling(i);
            let peak = s.iter().fold(0.0f32, |p, v| p.max(v.abs()));
            assert!(s.iter().all(|v| v.is_finite()) && (0.05..4.0).contains(&peak), "hum {i} peaks at {peak}");
        }
    }
}
