//! What LEDGE sounds like.

use crate::{
    race::{Mode, News, Stage, deadline},
    round::Round,
    runner::Fx,
};
use oz_arcade::{
    game::Noise,
    prelude::*,
    song::{Beat, DORIAN, Lead, MAJOR, MINOR, PLAIN, Pad, Song},
};
use std::f32::consts::{PI, TAU};

macro_rules! sounds {
    ($($name:ident: $seconds:expr, $wet:expr, $tail:expr, $make:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(usize)]
        #[derive(Clone, Copy)]
        pub enum S { $($name),* }
        pub static SOUNDS: &[Noise] = &[$(Noise { seconds: $seconds, make: $make, wet: $wet, tail: $tail }),*];
    };
}

sounds! {
    STEP_STONE: 0.12, 0.1, 0.2, |m| { m.sweep(0.0, |t| 0.5 * (-t * 55.0).exp(), |_| 900.0, 0.8); m.strike(0.0, 0.35, &[(95.0, 0.8, 45.0)]); };
    STEP_METAL: 0.16, 0.2, 0.4, |m| { m.strike(0.0, 0.35, &[(210.0, 0.7, 30.0), (587.0, 0.3, 38.0), (1330.0, 0.15, 50.0)]); m.sweep(0.0, |t| 0.25 * (-t * 60.0).exp(), |_| 2200.0, 0.7); };
    STEP_GLASS: 0.14, 0.25, 0.4, |m| { m.strike(0.0, 0.3, &[(160.0, 0.7, 40.0), (1900.0, 0.12, 40.0)]); m.sweep(0.0, |t| 0.3 * (-t * 70.0).exp(), |_| 3600.0, 0.6); };
    HOP: 0.22, 0.1, 0.3, |m| { m.sweep(0.0, |t| 0.4 * (-t * 18.0).exp(), |t| 600.0 + t * 3000.0, 0.7); m.strike(0.0, 0.3, &[(120.0, 0.6, 35.0)]); };
    LAND: 0.2, 0.15, 0.3, |m| { m.strike(0.0, 0.7, &[(70.0, 0.9, 24.0), (150.0, 0.5, 34.0)]); m.sweep(0.0, |t| 0.4 * (-t * 38.0).exp(), |_| 700.0, 0.8); };
    ROLL: 0.45, 0.15, 0.3, |m| for i in 0..3 { m.strike(i as f32 * 0.1, 0.5 - i as f32 * 0.1, &[(80.0 + i as f32 * 20.0, 0.8, 24.0)]); m.sweep(i as f32 * 0.1, |t| 0.3 * (-t * 25.0).exp(), |_| 600.0, 0.9); };
    BUMP: 0.35, 0.2, 0.4, |m| { m.strike(0.0, 1.0, &[(62.0, 0.9, 15.0), (118.0, 0.7, 20.0), (240.0, 0.3, 30.0)]); m.sweep(0.0, |t| 0.6 * (-t * 30.0).exp(), |_| 420.0, 0.8); };
    LAST: 0.5, 0.4, 1.0, |m| { m.bell(0.0, semis(0.0), 0.3, 9.0); m.bell(0.05, semis(7.0), 0.22, 9.0); };
    GRIP: 0.9, 0.5, 1.4, |m| for (i, n) in [0.0, 4.0, 7.0, 12.0].into_iter().enumerate() { m.bell(i as f32 * 0.06, semis(n), 0.22, 5.0); };
    CAUGHT: 0.5, 0.2, 0.5, |m| { m.strike(0.0, 0.9, &[(140.0, 0.8, 18.0), (260.0, 0.4, 24.0)]); m.sweep(0.12, |t| 0.4 * (-t * 14.0).exp(), |t| 500.0 + t * 900.0, 0.8); };
    THROW: 0.7, 0.3, 0.8, |m| { m.each(0.0, |t, _| (TAU * (110.0 * t + 420.0 * t * t)).sin() * 0.6 * (-t * 6.0).exp()); m.sweep(0.0, |t| 0.5 * (-t * 7.0).exp(), |t| 400.0 + t * 4000.0, 0.6); };
    CRACK: 0.5, 0.3, 0.7, |m| for i in 0..6 { let at = i as f32 * 0.045; m.sweep(at, |t| 0.6 * (-t * 60.0).exp(), |_| 800.0 + (i * 613 % 1400) as f32, 0.6); m.strike(at, 0.4, &[(90.0 + (i * 37 % 60) as f32, 0.7, 30.0)]); };
    FALL: 1.2, 0.3, 1.0, |m| m.sweep(0.0, |t| 0.7 * (t * 3.0).min(1.0) * (1.0 - t / 1.2).max(0.0), |t| 500.0 + t * 1300.0, 0.4);
    UP: 0.5, 0.3, 0.8, |m| { m.bell(0.0, semis(-5.0), 0.2, 9.0); m.bell(0.08, semis(0.0), 0.2, 9.0); };
    LOST: 0.3, 0.3, 0.5, |m| { m.bell(0.0, semis(-7.0), 0.16, 14.0); m.bell(0.06, semis(-12.0), 0.16, 12.0); };
    DOOR: 1.8, 0.6, 2.0, |m| for (i, n) in [0.0, 4.0, 7.0, 12.0, 16.0, 19.0].into_iter().enumerate() { m.bell(i as f32 * 0.09, semis(n), 0.22, 3.0); };
    BIRDS: 0.8, 0.2, 0.6, |m| for i in 0..12 { m.sweep(i as f32 * 0.055, |t| 0.3 * (PI * (t / 0.05)).sin().max(0.0) * (t < 0.05) as u8 as f32, |_| 1100.0 + (i * 331 % 700) as f32, 0.6); };
    TICK: 0.3, 0.3, 0.6, |m| m.bell(0.0, semis(-5.0), 0.3, 14.0);
    GO: 0.8, 0.4, 1.0, |m| { m.bell(0.0, semis(7.0), 0.3, 6.0); m.bell(0.0, semis(12.0), 0.25, 6.0); };
    OUT: 2.0, 0.6, 2.0, |m| { m.strike(0.0, 1.0, &[(46.0, 1.0, 2.6), (69.0, 0.6, 3.4)]); m.sweep(0.0, |t| 0.8 * (-t * 3.0).exp(), |t| 3000.0 * (-t * 3.0).exp() + 90.0, 0.7); m.bell(0.0, semis(-18.0), 0.3, 1.8); };
    THUNDER: 3.5, 0.6, 2.5, |m| { m.sweep(0.0, |t| 1.0 * (t * 9.0).min(1.0) * (-t * 1.3).exp(), |t| 260.0 * (-t).exp() + 60.0, 0.9); m.sweep(0.3, |t| 0.7 * (-t * 1.8).exp(), |t| 140.0 + (t * 9.0).sin() * 40.0, 0.8); };
    MOVE: 0.06, 0.1, 0.1, |m| m.bell(0.0, 1046.0, 0.14, 60.0);
    ACCEPT: 0.3, 0.2, 0.5, |m| { m.bell(0.0, semis(0.0), 0.2, 16.0); m.bell(0.05, semis(4.0), 0.2, 14.0); };
    BACK: 0.2, 0.2, 0.4, |m| m.bell(0.0, semis(-5.0), 0.2, 20.0);
    DENY: 0.2, 0.2, 0.3, |m| m.strike(0.0, 0.4, &[(155.0, 0.7, 20.0), (164.0, 0.7, 20.0)]);
}

pub static HUMS: &[Noise] = &[
    // Wind past the ears.
    Noise { seconds: 4.0, make: |m| m.sweep(0.0, |t| 0.6 + 0.2 * (t * TAU / 4.0).sin(), |t| 620.0 + 220.0 * (t * TAU / 2.0).sin() + 90.0 * (t * TAU * 1.25).sin(), 0.55), wet: 0.0, tail: 0.0 },
    // The city far below.
    Noise { seconds: 6.0, make: |m| { m.sweep(0.0, |t| 0.5 + 0.15 * (t * TAU / 6.0).sin(), |t| 150.0 + 40.0 * (t * TAU / 3.0).sin(), 0.8); m.each(0.0, |t, _| (TAU * 82.5 * t).sin() * 0.03 * (0.5 + 0.5 * (t * TAU / 6.0).sin())); }, wet: 0.0, tail: 0.0 },
    // Sliding.
    Noise { seconds: 2.0, make: |m| m.sweep(0.0, |_| 0.6, |t| 1500.0 + 300.0 * (t * TAU).sin(), 0.7), wet: 0.0, tail: 0.0 },
    // The deadline.
    Noise { seconds: 3.0, make: |m| m.each(0.0, |t, _| ((TAU * 55.0 * t).sin() + (TAU * 58.0 * t).sin() * 0.8 + (TAU * 110.0 * t).sin() * 0.4).tanh() * 0.4), wet: 0.0, tail: 0.0 },
    // Rain.
    Noise { seconds: 3.0, make: |m| m.sweep(0.0, |_| 0.4, |_| 5200.0, 0.95), wet: 0.0, tail: 0.0 },
];

pub static SONGS: &[Song] = &[
    Song {
        name: "BEFORE THE ALARM", bpm: 96.0, key: 48, scale: MAJOR, chords: [1, 6, 4, 5, 1, 6, 2, 5],
        tune: ["5---3-5-", "6---5---", "a---6-5-", "5-------", "5---3-5-", "c---b-a-", "6---a---", "7-------"],
        lead: Lead::Flute, arp: [0, 2, 4, 2, 5, 4, 2, 1], arp_voice: Lead::Marimba, beat: Beat::Half, grit: 0.15, seed: 51, pad: Pad::Warm, swing: 0.25, ..PLAIN
    },
    Song {
        name: "ONE STOP AHEAD", bpm: 138.0, key: 45, scale: MAJOR, chords: [1, 5, 6, 4, 1, 5, 4, 5],
        tune: ["5-a-c-a-", "b-a-5---", "a-c-e-c-", "d-c-a---", "5-a-c-e-", "d-b-g---", "f-e-d-c-", "b---5---"],
        lead: Lead::Pluck, arp: [0, 2, 4, 2, 3, 4, 2, 1], arp_voice: Lead::Marimba, beat: Beat::House, grit: 0.35, pump: true, seed: 52, pad: Pad::Warm,
        other: Some(([4, 5, 6, 1], ["f-a-c-a-", "g-b-d-b-", "e-c-a-c-", "a---5---"])), ..PLAIN
    },
    Song {
        name: "MIND THE GAP", bpm: 150.0, key: 43, scale: DORIAN, chords: [1, 4, 1, 7, 1, 4, 6, 7],
        tune: ["a.a.c.d.", "e---d-c-", "a.a.c.d.", "b---7---", "a.a.c.d.", "g---f-e-", "f-e-c-a-", "b-d-b---"],
        lead: Lead::Square, arp: [0, 1, 2, 4, 2, 1, 3, 2], arp_voice: Lead::Pluck, beat: Beat::Break, grit: 0.5, seed: 53, pad: Pad::Glass,
        other: Some(([6, 7, 1, 4], ["c-c-e-g-", "d-d-f-a-", "e---c---", "d-c-b---"])), ..PLAIN
    },
    Song {
        name: "HEAD OFFICE", bpm: 158.0, key: 41, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 4, 5],
        tune: ["a-e-c-e-", "f-e-c-a-", "g-e-c-b-", "d---b---", "a-e-c-e-", "f-g-a-f-", "d-f-a-f-", "e---b---"],
        lead: Lead::Brass, arp: [0, 2, 4, 5, 4, 2, 1, 2], arp_voice: Lead::Saw, beat: Beat::Wave, grit: 0.6, pump: true, seed: 54, pad: Pad::Organ,
        other: Some(([4, 7, 3, 6], ["f-a-f-d-", "g-b-g-e-", "e-g-e-c-", "f---c---"])), ..PLAIN
    },
    Song {
        name: "BY CLOSE OF DAY", bpm: 172.0, key: 40, scale: MINOR, chords: [1, 1, 7, 7, 6, 6, 5, 5],
        tune: ["a.a.e.a.", "c.a.e.c.", "b.b.g.b.", "d.b.g.d.", "c.c.f.c.", "a.c.f.a.", "b.b.e.b.", "g-e-b---"],
        lead: Lead::Saw, arp: [0, 0, 2, 0, 4, 0, 2, 1], arp_voice: Lead::Chip, beat: Beat::Factory, grit: 0.85, seed: 55, pad: Pad::Choir, ..PLAIN
    },
];

#[derive(Default)]
pub struct Ears {
    step: i32,
    count: i32,
    thunder: f32,
}

pub fn play(r: Res<Round>, room: Res<Room>, scene: Res<crate::scene::Scene>, mut speaker: ResMut<Speaker>, mut shakes: ResMut<oz_arcade::controls::Shakes>, time: Res<Time>, mut ears: Local<Ears>) {
    let one = |s: S| s as usize;
    speaker.carry = 12.0;
    let wet = scene.hour == 2;
    if !room.playing() {
        speaker.song = 0;
        speaker.quiet();
        speaker.hum(1, 0.5, 1.0);
        speaker.hum(4, if wet { 0.25 } else { 0.0 }, 1.0);
        return;
    }
    let me = &r.me;
    let district = r.way.roofs.get(me.last as usize).map_or(0, |r| r.district);
    speaker.song = if r.race.plan.mode == Mode::Overtime { 4 } else { 1 + district as usize / 2 };
    let speed = me.vel.length();
    speaker.drive = if r.t < 0.0 || r.race.stage == Stage::Over { 0.1 } else { (0.35 + (me.pace - 7.0) * 0.12).clamp(0.2, 1.0) };
    speaker.hum(0, ((speed - 4.0) * 0.055).clamp(0.02, 0.75), 0.7 + speed * 0.045);
    speaker.hum(1, 0.45, 1.0);
    speaker.hum(2, if me.sliding && me.on.is_some() { 0.6 } else { 0.0 }, 0.7 + speed * 0.03);
    let near = if r.race.plan.mode == Mode::Overtime { (1.0 - (me.s(&r.way) - deadline(r.t)) / 50.0).clamp(0.0, 1.0) } else { 0.0 };
    speaker.hum(3, near * 0.8, 0.9 + near * 0.4);
    speaker.hum(4, if wet { 0.4 } else { 0.0 }, 1.0);
    if wet {
        ears.thunder -= time.delta_secs();
        if ears.thunder <= 0.0 {
            ears.thunder = 17.0;
            speaker.play_as(one(S::THUNDER), 0.6, 1.0);
        }
    }
    let count = (-r.t).ceil() as i32;
    if count != ears.count {
        ears.count = count;
        if (1..=2).contains(&count) {
            speaker.play_as(one(S::TICK), 0.7, 1.0);
        } else if count == 0 {
            speaker.play_as(one(S::GO), 0.9, 1.0);
        }
    }
    let step = (me.stride * crate::scene::STRIDE / PI) as i32;
    if step != ears.step && me.on.is_some() && !me.sliding {
        let s = match district { 0 | 5 => S::STEP_GLASS, 1 | 4 => S::STEP_METAL, _ => S::STEP_STONE };
        speaker.play_as(one(s), 0.35, if step % 2 == 0 { 1.0 } else { 1.08 });
    }
    ears.step = step;
    if scene.birds {
        speaker.play_as(one(S::BIRDS), 0.5, 1.0);
    }
    for fx in &r.fx {
        let (s, v, p) = match *fx {
            Fx::Hop => (S::HOP, 0.5, 1.0),
            Fx::Last(n, _) => {
                shakes.0.push((0.3, 0.07));
                (S::LAST, 0.7, ([0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0][(n as usize - 1).min(7)] / 12.0f32).exp2() * 0.8)
            }
            Fx::Grip => (S::GRIP, 0.8, 1.0),
            Fx::Caught => {
                shakes.0.push((0.8, 0.2));
                (S::CAUGHT, 0.9, 1.0)
            }
            Fx::Land(k) => {
                shakes.0.push((0.15 + k * 0.7, 0.08 + k * 0.15));
                (S::LAND, 0.35 + k * 0.6, 1.1 - k * 0.3)
            }
            Fx::Roll => (S::ROLL, 0.8, 1.0),
            Fx::Bump => {
                shakes.0.push((1.0, 0.2));
                (S::BUMP, 1.0, 1.0)
            }
            Fx::Throw => {
                shakes.0.push((0.6, 0.2));
                (S::THROW, 0.9, 1.0)
            }
            Fx::Crack => (S::CRACK, 0.8, 1.0),
            Fx::Fall if r.out => (S::OUT, 1.0, 1.0),
            Fx::Fall => (S::FALL, 0.9, 1.0),
            Fx::Up => (S::UP, 0.6, 1.0),
            Fx::Lost => (S::LOST, 0.5, 1.0),
            Fx::Door => (S::DOOR, 1.0, 1.0),
            Fx::Step | Fx::Slide => continue,
        };
        speaker.play_as(one(s), v, p);
    }
    for n in &r.news {
        match n {
            News::Done(id, ..) if *id != room.me => speaker.play_as(one(S::DOOR), 0.5, 0.9),
            News::Out(id, _) if *id != room.me => speaker.play_as(one(S::OUT), 0.5, 1.1),
            _ => {}
        }
    }
}
