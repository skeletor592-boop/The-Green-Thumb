//! What STARBREAK sounds like.

use crate::{
    battle::{News, Stage},
    book::Hull,
    pilot::Fx,
    round::Round,
};
use oz_arcade::{
    game::Noise,
    prelude::*,
    song::{Beat, DORIAN, LYDIAN, Lead, MINOR, PLAIN, Pad, Song},
};
use std::f32::consts::TAU;

macro_rules! sounds {
    ($($name:ident: $seconds:expr, $wet:expr, $tail:expr, $make:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(usize)]
        #[derive(Clone, Copy)]
        pub enum S { $($name),* }
        pub static SOUNDS: &[Noise] = &[$(Noise { seconds: $seconds, make: $make, wet: $wet, tail: $tail }),*];
    };
}

/// A tone that slides from one pitch to another.
fn slip(m: &mut Mix, from: f32, a: f32, b: f32, fall: f32, gain: f32, decay: f32) {
    m.each(from, move |t, _| {
        let turns = b * t + (a - b) * (1.0 - (-t * fall).exp()) / fall;
        ((TAU * turns).sin() + (TAU * turns * 2.0).sin() * 0.3) * gain * (-t * decay).exp() * (t * 400.0).min(1.0)
    });
}

sounds! {
    SHOT: 0.14, 0.12, 0.25, |m| { slip(m, 0.0, 1500.0, 260.0, 30.0, 0.4, 26.0); m.sweep(0.0, |t| 0.3 * (-t * 60.0).exp(), |t| 3400.0 * (-t * 22.0).exp() + 500.0, 0.6); };
    FAN: 0.16, 0.12, 0.25, |m| { slip(m, 0.0, 980.0, 200.0, 26.0, 0.4, 22.0); m.sweep(0.0, |t| 0.4 * (-t * 45.0).exp(), |t| 2400.0 * (-t * 20.0).exp() + 400.0, 0.7); };
    TICK: 0.06, 0.0, 0.0, |m| m.strike(0.0, 0.35, &[(1250.0, 0.6, 70.0), (2140.0, 0.3, 90.0)]);
    PING: 0.25, 0.2, 0.4, |m| m.strike(0.0, 0.3, &[(1900.0, 0.5, 22.0), (3170.0, 0.4, 28.0), (4400.0, 0.2, 40.0)]);
    THEIRS: 0.3, 0.3, 0.5, |m| { slip(m, 0.0, 420.0, 130.0, 14.0, 0.5, 12.0); m.sweep(0.0, |t| 0.25 * (-t * 25.0).exp(), |_| 900.0, 0.6); };
    RAIL: 0.7, 0.4, 0.8, |m| { slip(m, 0.0, 2200.0, 90.0, 12.0, 0.5, 6.0); m.sweep(0.0, |t| 0.6 * (-t * 9.0).exp(), |t| 5000.0 * (-t * 9.0).exp() + 200.0, 0.5); };
    GRAZE: 0.22, 0.3, 0.4, |m| { m.sweep(0.0, |t| 0.5 * (t * 60.0).min(1.0) * (-t * 20.0).exp(), |t| 1400.0 + t * 9000.0, 0.35); m.bell(0.0, 1760.0, 0.08, 26.0); };
    FULL: 0.9, 0.5, 1.2, |m| for (i, n) in [0.0, 7.0, 12.0, 19.0].into_iter().enumerate() { m.bell(i as f32 * 0.06, semis(n + 3.0), 0.2, 5.0); };
    HURT: 0.9, 0.3, 0.8, |m| { m.strike(0.0, 1.0, &[(58.0, 1.0, 8.0), (131.0, 0.6, 14.0), (277.0, 0.4, 20.0)]); m.sweep(0.0, |t| 0.9 * (-t * 11.0).exp(), |t| 2400.0 * (-t * 10.0).exp() + 160.0, 0.8); for i in 0..3 { m.bell(0.2 + i as f32 * 0.14, 622.0, 0.13, 22.0); } };
    DOWN: 2.2, 0.6, 2.0, |m| { slip(m, 0.0, 700.0, 50.0, 1.7, 0.5, 1.4); m.sweep(0.0, |t| 1.0 * (-t * 2.4).exp(), |t| 1800.0 * (-t * 2.0).exp() + 70.0, 0.9); };
    UP: 1.0, 0.5, 1.2, |m| for (i, n) in [-5.0, 0.0, 4.0, 7.0, 12.0].into_iter().enumerate() { m.bell(i as f32 * 0.07, semis(n), 0.2, 5.0); };
    ROLL: 0.5, 0.2, 0.4, |m| m.sweep(0.0, |t| 0.8 * (t * 14.0).min(1.0) * (-t * 7.0).exp(), |t| 500.0 + (t * 12.0).sin().abs() * 1700.0, 0.5);
    PULSE: 2.4, 0.7, 2.5, |m| { slip(m, 0.0, 900.0, 34.0, 5.0, 0.9, 2.0); m.sweep(0.0, |t| 0.9 * (-t * 3.0).exp(), |t| 200.0 + 5000.0 * (-t * 4.0).exp(), 0.6); for (i, n) in [0.0, 7.0, 12.0].into_iter().enumerate() { m.bell(i as f32 * 0.03, semis(n - 12.0), 0.25, 2.0); } };
    SWAP: 0.18, 0.1, 0.2, |m| { m.strike(0.0, 0.5, &[(320.0, 0.6, 40.0), (870.0, 0.4, 50.0)]); m.strike(0.07, 0.5, &[(480.0, 0.6, 40.0), (1190.0, 0.4, 50.0)]); };
    BREAK: 0.6, 0.3, 0.7, |m| { m.sweep(0.0, |t| 1.0 * (-t * 11.0).exp(), |t| 2600.0 * (-t * 12.0).exp() + 140.0, 0.8); m.strike(0.0, 0.7, &[(85.0, 1.0, 13.0), (170.0, 0.4, 18.0)]); };
    BIG: 1.3, 0.5, 1.4, |m| { m.sweep(0.0, |t| 1.2 * (-t * 5.0).exp(), |t| 1700.0 * (-t * 6.0).exp() + 90.0, 0.8); m.strike(0.0, 1.0, &[(48.0, 1.0, 5.0), (76.0, 0.7, 7.0)]); for i in 0..5 { m.sweep(0.1 + i as f32 * 0.09, |t| 0.4 * (-t * 25.0).exp(), |_| 500.0 + (i * 377 % 900) as f32, 0.7); } };
    ALARM: 1.6, 0.4, 1.0, |m| for i in 0..4 { let at = i as f32 * 0.36; m.each(at, |t, _| if t < 0.24 { ((TAU * 311.0 * t).sin() + (TAU * 622.0 * t).sin() * 0.4).tanh() * 0.45 * (t * 80.0).min(1.0) * ((0.24 - t) * 60.0).min(1.0) } else { 0.0 }); };
    WARN: 0.5, 0.2, 0.4, |m| { m.bell(0.0, 932.0, 0.18, 14.0); m.bell(0.12, 932.0, 0.18, 14.0); };
    CHARGE: 1.3, 0.2, 0.4, |m| m.each(0.0, |t, _| { let f = 90.0 * t + 190.0 * t * t; ((TAU * f).sin() + (TAU * f * 1.51).sin() * 0.5).tanh() * 0.4 * (t / 1.3).min(1.0).powi(2) });
    SHEET: 1.0, 0.4, 1.0, |m| { m.each(0.0, |t, _| ((TAU * 98.0 * t).sin() + (TAU * 147.5 * t).sin() + (TAU * 49.0 * t).sin()).tanh() * 0.5 * (-t * 3.0).exp()); m.sweep(0.0, |t| 0.6 * (-t * 5.0).exp(), |t| 3800.0 * (-t * 2.0).exp() + 300.0, 0.4); };
    RUSH: 1.4, 0.4, 1.0, |m| { m.sweep(0.0, |t| 0.9 * (t * 1.6).min(1.0) * (-(t - 0.6).max(0.0) * 5.0).exp(), |t| 180.0 + t * 700.0, 0.8); m.each(0.0, |t, _| (TAU * (40.0 * t + 25.0 * t * t)).sin() * 0.5 * (t * 2.0).min(1.0) * (-(t - 0.6).max(0.0) * 4.0).exp()); };
    GUN: 1.6, 0.5, 1.5, |m| { m.sweep(0.0, |t| 1.1 * (-t * 4.0).exp(), |t| 2200.0 * (-t * 5.0).exp() + 100.0, 0.8); m.strike(0.0, 0.8, &[(62.0, 1.0, 5.0), (214.0, 0.5, 9.0), (463.0, 0.3, 12.0)]); m.bell(0.05, semis(7.0), 0.2, 4.0); };
    OPEN: 1.4, 0.5, 1.2, |m| { slip(m, 0.0, 80.0, 330.0, 3.0, 0.4, 2.0); m.strike(0.0, 0.6, &[(110.0, 0.8, 6.0), (331.0, 0.4, 9.0)]); };
    FURY: 2.2, 0.6, 2.0, |m| m.each(0.0, |t, _| { let f = 70.0 * t - 9.0 * t * t; let s = (TAU * f).sin() + (TAU * f * 1.06).sin() + (TAU * f * 2.02).sin() * 0.7; (s * 2.4).tanh() * 0.55 * (t * 12.0).min(1.0) * (-t * 1.5).exp() });
    BOSS_BREAKS: 4.5, 0.8, 3.5, |m| { for i in 0..9 { let at = i as f32 * 0.17 + (i % 3) as f32 * 0.05; m.sweep(at, |t| 0.6 * (-t * 7.0).exp(), |t| (1200.0 + (i * 701 % 1500) as f32) * (-t * 8.0).exp() + 90.0, 0.8); } m.sweep(1.6, |t| 1.4 * (-t * 1.7).exp(), |t| 3000.0 * (-t * 2.5).exp() + 60.0, 0.9); m.strike(1.6, 1.3, &[(36.0, 1.0, 1.3), (55.0, 0.8, 1.7), (73.0, 0.5, 2.4)]); };
    GATES: 1.0, 0.6, 1.5, |m| for (i, n) in [12.0, 16.0, 19.0].into_iter().enumerate() { m.bell(i as f32 * 0.11, semis(n), 0.18, 4.0); };
    FITTED: 1.2, 0.5, 1.5, |m| { for (i, n) in [0.0, 5.0, 12.0, 17.0].into_iter().enumerate() { m.bell(i as f32 * 0.05, semis(n), 0.22, 4.5); } m.strike(0.0, 0.5, &[(130.0, 0.8, 12.0), (390.0, 0.4, 16.0)]); };
    SKY: 3.0, 0.8, 2.5, |m| { m.sweep(0.0, |t| 0.7 * (t * 1.2).min(1.0) * (-(t - 1.0).max(0.0) * 1.6).exp(), |t| 300.0 + 900.0 * t, 0.5); for (i, n) in [-12.0, -5.0, 0.0, 7.0].into_iter().enumerate() { m.bell(0.7 + i as f32 * 0.05, semis(n), 0.2, 1.6); } };
    MOVE: 0.06, 0.1, 0.1, |m| m.bell(0.0, 1318.0, 0.12, 60.0);
    ACCEPT: 0.35, 0.3, 0.5, |m| { m.bell(0.0, semis(0.0), 0.2, 14.0); m.bell(0.05, semis(7.0), 0.2, 12.0); };
    BACK: 0.2, 0.2, 0.4, |m| m.bell(0.0, semis(-7.0), 0.2, 20.0);
    DENY: 0.2, 0.2, 0.3, |m| m.strike(0.0, 0.4, &[(146.0, 0.7, 20.0), (155.0, 0.7, 20.0)]);
}

pub static HUMS: &[Noise] = &[
    // Your own engine.
    Noise { seconds: 2.0, make: |m| m.each(0.0, |t, _| ((TAU * 74.0 * t).sin() + (TAU * 111.0 * t).sin() * 0.5 + (TAU * 148.5 * t).sin() * 0.4).tanh() * 0.3), wet: 0.0, tail: 0.0 },
    // Air and dust going by.
    Noise { seconds: 5.0, make: |m| m.sweep(0.0, |t| 0.5 + 0.15 * (t * TAU / 5.0).sin(), |t| 340.0 + 120.0 * (t * TAU / 2.5).sin(), 0.7), wet: 0.0, tail: 0.0 },
    // A boss is near.
    Noise { seconds: 4.0, make: |m| m.each(0.0, |t, _| ((TAU * 41.0 * t).sin() + (TAU * 41.5 * t).sin() + (TAU * 82.25 * t).sin() * 0.5) * 0.25), wet: 0.0, tail: 0.0 },
    // Light that burns.
    Noise { seconds: 2.0, make: |m| m.each(0.0, |t, _| ((TAU * 97.0 * t).sin() * 1.5 + (TAU * 194.5 * t).sin() + (TAU * 13.0 * t).sin()).tanh() * 0.4), wet: 0.0, tail: 0.0 },
];

pub static SONGS: &[Song] = &[
    Song {
        name: "HANGAR LIGHTS", bpm: 88.0, key: 45, scale: LYDIAN, chords: [1, 2, 6, 5, 1, 2, 4, 5],
        tune: ["5-------", "6---d---", "c---a---", "b---5---", "e---d-c-", "d---6---", "a---c---", "b-------"],
        lead: Lead::Flute, arp: [0, 2, 4, 6, 4, 2, 3, 1], arp_voice: Lead::Bell, beat: Beat::Soft, grit: 0.15, seed: 61, pad: Pad::Glass, ..PLAIN
    },
    // DEPARTURE and STRATOSPHERE.
    Song {
        name: "LIFTS AT NIGHT", bpm: 126.0, key: 45, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 4, 7],
        tune: ["a---e---", "f-e-c---", "g---e---", "d-b-g---", "a---c-e-", "f---e-c-", "d-f-a---", "g-f-e-d-"],
        lead: Lead::Saw, arp: [0, 2, 4, 2, 5, 2, 4, 2], arp_voice: Lead::Pluck, beat: Beat::Wave, grit: 0.4, pump: true, seed: 62, pad: Pad::Warm,
        other: Some(([4, 6, 1, 7], ["d-f-a-f-", "c---a---", "e-c-a-c-", "b---d---"])), ..PLAIN
    },
    // SHIPGRAVE and THE BELT.
    Song {
        name: "HULKS", bpm: 134.0, key: 40, scale: MINOR, chords: [1, 1, 6, 7, 1, 1, 4, 5],
        tune: ["a.a.c.a.", "e---d-c-", "f.f.a.f.", "g---f-e-", "a.a.c.e.", "a---g-e-", "d.d.f.a.", "e---b---"],
        lead: Lead::Square, arp: [0, 0, 4, 0, 2, 0, 4, 1], arp_voice: Lead::Chip, beat: Beat::Factory, grit: 0.65, seed: 63, pad: Pad::Organ, ..PLAIN
    },
    // BLOOM and FROSTLINE.
    Song {
        name: "SEED AND ICE", bpm: 142.0, key: 43, scale: DORIAN, chords: [1, 4, 7, 1, 6, 4, 5, 5],
        tune: ["e-d-c-a-", "f---c---", "d-b-g-b-", "c---a---", "f-e-c-f-", "a---f-c-", "b-d-e-d-", "e-------"],
        lead: Lead::Bell, arp: [0, 1, 2, 4, 5, 4, 2, 1], arp_voice: Lead::Pluck, beat: Beat::Break, grit: 0.45, seed: 64, pad: Pad::Glass,
        other: Some(([6, 7, 1, 1], ["a-c-f-a-", "b-d-g-b-", "e---c-e-", "a-------"])), ..PLAIN
    },
    // FOUNDRY and BLACKWATER.
    Song {
        name: "SLAG AND INK", bpm: 138.0, key: 38, scale: MINOR, chords: [1, 7, 6, 5, 1, 7, 4, 5],
        tune: ["a-----e-", "d---b---", "c-----a-", "b---e---", "a---e-c-", "g---d-b-", "f-a-d-f-", "e---b---"],
        lead: Lead::Brass, arp: [0, 4, 2, 4, 0, 5, 2, 4], arp_voice: Lead::Saw, beat: Beat::Half, grit: 0.8, pump: true, seed: 65, pad: Pad::Choir, ..PLAIN
    },
    // CITADEL and STARBREAK.
    Song {
        name: "THE LAST WALL", bpm: 154.0, key: 42, scale: MINOR, chords: [1, 6, 7, 5, 1, 6, 4, 5],
        tune: ["a-c-e-a-", "a---f-c-", "b-d-g-d-", "e---b---", "e-c-a-e-", "f-a-c-f-", "f-e-d-f-", "e-g-b---"],
        lead: Lead::Saw, arp: [0, 2, 4, 5, 6, 5, 4, 2], arp_voice: Lead::Square, beat: Beat::Trance, grit: 0.7, pump: true, seed: 66, pad: Pad::Choir,
        other: Some(([6, 7, 1, 3], ["f---a-f-", "g---b-g-", "a---e-c-", "g---e---"])), ..PLAIN
    },
    // Bosses.
    Song {
        name: "ALL GUNS", bpm: 162.0, key: 40, scale: MINOR, chords: [1, 1, 6, 5, 1, 1, 7, 5],
        tune: ["a.e.a.e.", "c.a.c.e.", "f.c.f.a.", "e.b.e.g.", "a.e.c.e.", "a.c.e.a.", "g.d.b.d.", "e-g-b-e-"],
        lead: Lead::Square, arp: [0, 0, 1, 0, 2, 0, 1, 0], arp_voice: Lead::Saw, beat: Beat::Factory, grit: 0.95, pump: true, seed: 67, pad: Pad::Organ, ..PLAIN
    },
    // HELIOS.
    Song {
        name: "HELIOS", bpm: 170.0, key: 41, scale: MINOR, chords: [1, 6, 4, 5, 1, 3, 6, 5],
        tune: ["a---e-a-", "c---a-f-", "d-f-a-d-", "e---g-b-", "a-e-c-e-", "g-e-c-g-", "f-a-c-a-", "b---e---"],
        lead: Lead::Brass, arp: [0, 2, 4, 6, 4, 6, 4, 2], arp_voice: Lead::Saw, beat: Beat::Drums, grit: 1.0, pump: true, seed: 68, pad: Pad::Choir,
        other: Some(([4, 5, 1, 1], ["d---f-a-", "e---g-b-", "c-e-a-e-", "a-------"])), ..PLAIN
    },
];

#[derive(Default)]
pub struct Ears {
    count: i32,
    tick: f32,
    /// When the attack that was last heard began, and whether it was heard to strike.
    act: (f32, bool),
}

pub fn play(r: Res<Round>, room: Res<Room>, mut speaker: ResMut<Speaker>, mut shakes: ResMut<oz_arcade::controls::Shakes>, time: Res<Time>, mut ears: Local<Ears>) {
    let one = |s: S| s as usize;
    speaker.carry = 60.0;
    if !room.playing() {
        speaker.song = 0;
        speaker.quiet();
        speaker.hum(1, 0.25, 0.8);
        return;
    }
    let (me, b) = (&r.me, &r.battle);
    speaker.song = match &b.boss {
        Some(x) if x.kind == 9 => 7,
        Some(_) => 6,
        None => 1 + (b.sky as usize % 10) / 2,
    };
    speaker.drive = match b.stage {
        _ if r.t < 0.0 => 0.1,
        Stage::Wave => 0.45 + b.wave as f32 * 0.15 + (b.foes.len() as f32 * 0.02).min(0.2),
        Stage::Calm | Stage::Broken => 0.25,
        Stage::Boss => if b.boss.as_ref().is_some_and(|x| x.phase == 2) { 1.0 } else { 0.8 },
        Stage::Won | Stage::Lost => 0.1,
    };
    let speed = me.vel.length() / 25.0;
    speaker.hum(0, if me.live() { 0.22 + speed * 0.2 } else { 0.0 }, 0.9 + speed * 0.25 + if me.roll < 1.0 { 0.3 } else { 0.0 });
    speaker.hum(1, 0.35, 1.0 + speed * 0.2);
    speaker.hum(2, if b.boss.is_some() { 0.5 } else { 0.0 }, 1.0);
    let act = b.boss.as_ref().and_then(|x| x.act);
    speaker.hum(3, if act.is_some_and(|a| a.burns(r.t) && (a.what.sheets() || a.what == crate::book::Move::Sweep)) { 0.7 } else { 0.0 }, 1.0);
    if let Some(a) = act {
        if ears.act.0 != a.from {
            ears.act = (a.from, false);
            let s = if a.what.warning() > 1.0 { S::CHARGE } else { S::WARN };
            speaker.play_as(one(s), 0.55, 1.3 / a.what.warning().max(1.0));
        } else if !ears.act.1 && r.t >= a.strikes {
            ears.act.1 = true;
            if a.what.sheets() {
                shakes.0.push((0.4, 0.3));
                speaker.play_as(one(S::SHEET), 0.8, 1.0);
            } else if a.what == crate::book::Move::Ram {
                speaker.play_as(one(S::RUSH), 0.9, 1.0);
            }
        }
    }
    let count = (-r.t).ceil() as i32;
    if count != ears.count {
        if (0..=2).contains(&count) {
            speaker.play_as(one(if count == 0 { S::ACCEPT } else { S::MOVE }), 1.0, 1.0);
        }
        ears.count = count;
    }
    ears.tick -= time.delta_secs();
    for fx in &r.fx {
        let (s, v, p) = match *fx {
            Fx::Shot => (if me.wide { S::FAN } else { S::SHOT }, 0.26, 1.0),
            // (A stream of hits is one rattle, not a hundred.)
            Fx::Tick(_) | Fx::Ping(_) if ears.tick > 0.0 => continue,
            Fx::Tick(_) => {
                ears.tick = 0.05;
                (S::TICK, 0.4, 1.0)
            }
            Fx::Ping(_) => {
                ears.tick = 0.08;
                (S::PING, 0.3, 1.0)
            }
            Fx::Graze(_) => (S::GRAZE, 0.4, 0.85 + me.mult * 0.07),
            Fx::Full => (S::FULL, 0.8, 1.0),
            Fx::Hurt => {
                shakes.0.push((1.0, 0.35));
                (S::HURT, 1.0, 1.0)
            }
            Fx::Down => (S::DOWN, 1.0, 1.0),
            Fx::Up => (S::UP, 0.9, 1.0),
            Fx::Roll => (S::ROLL, 0.6, 1.0),
            Fx::Pulse(_) => {
                shakes.0.push((0.9, 0.5));
                (S::PULSE, 1.0, 1.0)
            }
            Fx::Fitted(_) => (S::FITTED, 0.9, 1.0),
            Fx::Ram(_) => (S::BREAK, 0.9, 0.8),
            Fx::Wide(w) => (S::SWAP, 0.6, if w { 0.8 } else { 1.1 }),
            Fx::Turned(_) => (S::PING, 0.6, 0.7),
            Fx::Missed => (S::BACK, 0.5, 1.0),
        };
        speaker.play_as(one(s), v, p);
    }
    for n in &r.news {
        match n {
            News::Bolts(_, whose, bolts) => {
                let at = bolts.first().map_or(Vec3::ZERO, |b| b.0);
                let s = if *whose == Hull::Railship as u8 { S::RAIL } else { S::THEIRS };
                speaker.at(one(s), at, if *whose >= 100 { 0.75 } else { 0.5 }, if *whose >= 100 { 0.8 } else { 1.0 + (*whose % 5) as f32 * 0.07 });
            }
            News::Broke(_, hull, at, ..) => speaker.at(one(if hull.small() { S::BREAK } else { S::BIG }), *at, 0.9, 1.1 - hull.nature().size * 0.08),
            News::Gun(_, at, _) => {
                shakes.0.push((0.6, 0.3));
                speaker.at(one(S::GUN), *at, 1.3, 1.0);
            }
            News::Turned(p) => speaker.play_as(one(if *p == 1 { S::OPEN } else { S::FURY }), 0.9, 1.0),
            News::Boss(_) => speaker.play_as(one(S::ALARM), 0.7, 1.0),
            News::BossBroke(..) => {
                shakes.0.push((1.0, 1.2));
                speaker.play_as(one(S::BOSS_BREAKS), 1.0, 1.0);
            }
            News::Gates(..) => speaker.play_as(one(S::GATES), 0.7, 1.0),
            News::Sky(_) => speaker.play_as(one(S::SKY), 0.8, 1.0),
            News::Pulse(id, _) if *id != room.me => speaker.play_as(one(S::PULSE), 0.6, 1.1),
            News::Down(id) if *id != room.me => speaker.play_as(one(S::DOWN), 0.5, 1.2),
            News::Up(id) if *id != room.me => speaker.play_as(one(S::UP), 0.6, 1.0),
            _ => {}
        }
    }
}
