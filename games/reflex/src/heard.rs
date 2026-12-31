//! What REFLEX sounds like: its sounds, its songs, and when each is played.

use crate::{
    hall::{Mark, News, Stage, State},
    plays::{CALLS, Hue},
    round::Round,
    shards::{Light, Who, move_of},
    warden::Fx,
};
use oz_arcade::{
    game::Noise,
    prelude::*,
    song::{Beat, DORIAN, HARMONIC, Lead, MINOR, PHRYGIAN, PLAIN, Pad, Song},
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

sounds! {
    PARRY: 0.7, 0.5, 1.6, |m| { m.bell(0.0, 1760.0, 0.42, 7.0); m.bell(0.0, 2637.0, 0.26, 9.0); m.strike(0.0, 0.6, &[(880.0, 0.5, 22.0), (3520.0, 0.35, 30.0)]); m.sweep(0.0, |t| 0.5 * (-t * 60.0).exp(), |_| 6000.0, 0.6); };
    WARD: 0.35, 0.4, 0.8, |m| { m.bell(0.0, 1318.0, 0.3, 14.0); m.strike(0.0, 0.3, &[(660.0, 0.5, 26.0)]); };
    THROUGH: 0.35, 0.3, 0.6, |m| m.sweep(0.0, |t| 0.8 * (-t * 14.0).exp(), |t| 2600.0 - t * 5000.0, 0.5);
    MISS: 0.18, 0.2, 0.3, |m| { m.sweep(0.0, |t| 0.4 * (-t * 28.0).exp(), |_| 700.0, 0.9); m.strike(0.0, 0.25, &[(180.0, 0.8, 30.0)]); };
    BROKEN: 0.9, 0.5, 1.2, |m| for i in 0..9 { let at = i as f32 * 0.028; m.bell(at, 1900.0 + (i * 733 % 1500) as f32, 0.2, 9.0); m.sweep(at, |t| 0.3 * (-t * 40.0).exp(), |_| 5200.0, 0.5); };
    HURT: 0.5, 0.3, 0.8, |m| { m.strike(0.0, 0.9, &[(92.0, 0.9, 9.0), (147.0, 0.5, 13.0)]); m.sweep(0.0, |t| 0.8 * (-t * 16.0).exp(), |t| 1200.0 - t * 1600.0, 0.7); };
    FELL: 1.6, 0.6, 2.0, |m| for (i, n) in [0.0, -3.0, -7.0, -12.0].into_iter().enumerate() { m.bell(i as f32 * 0.2, semis(n - 12.0), 0.35, 3.0); };
    DASH: 0.3, 0.3, 0.5, |m| m.sweep(0.0, |t| 0.7 * (t * 40.0).min(1.0) * (-t * 13.0).exp(), |t| 900.0 + t * 9000.0, 0.7);
    JUMP: 0.16, 0.1, 0.2, |m| m.sweep(0.0, |t| 0.3 * (-t * 22.0).exp(), |t| 500.0 + t * 2500.0, 0.9);
    LAND: 0.16, 0.2, 0.3, |m| m.strike(0.0, 0.5, &[(75.0, 0.9, 30.0), (140.0, 0.4, 45.0)]);
    FLARE: 1.6, 0.7, 2.4, |m| { for (i, n) in [0.0, 4.0, 7.0, 12.0, 16.0].into_iter().enumerate() { m.bell(i as f32 * 0.035, semis(n), 0.26, 2.6); } m.sweep(0.0, |t| 0.7 * (-t * 3.5).exp(), |t| 7000.0 * (-t * 2.2).exp() + 300.0, 0.6); m.strike(0.0, 0.8, &[(55.0, 1.0, 4.0)]); };
    READY: 0.7, 0.5, 1.2, |m| for (i, n) in [7.0, 12.0].into_iter().enumerate() { m.bell(i as f32 * 0.09, semis(n), 0.28, 6.0); };
    WHIZ: 0.22, 0.1, 0.2, |m| m.sweep(0.0, |t| 0.5 * (std::f32::consts::PI * (t / 0.22)).sin().max(0.0), |t| 3800.0 - t * 12000.0, 0.35);
    STRUCK: 0.3, 0.3, 0.6, |m| { m.strike(0.0, 0.6, &[(420.0, 0.6, 24.0), (633.0, 0.4, 28.0)]); m.sweep(0.0, |t| 0.4 * (-t * 45.0).exp(), |_| 3000.0, 0.7); };
    STRUCK_BIG: 0.7, 0.5, 1.2, |m| { m.strike(0.0, 0.9, &[(110.0, 0.9, 10.0), (440.0, 0.5, 14.0), (1108.0, 0.3, 18.0)]); m.sweep(0.0, |t| 0.7 * (-t * 22.0).exp(), |t| 4200.0 - t * 5000.0, 0.6); };
    OUT: 0.8, 0.5, 1.4, |m| { for (i, n) in [12.0, 7.0, 3.0].into_iter().enumerate() { m.bell(i as f32 * 0.05, semis(n), 0.24, 7.0); } m.sweep(0.0, |t| 0.6 * (-t * 9.0).exp(), |t| 2600.0 * (-t * 5.0).exp() + 200.0, 0.8); };
    GOLD: 0.45, 0.5, 1.0, |m| { m.bell(0.0, 1174.0, 0.2, 12.0); m.bell(0.03, 1568.0, 0.14, 12.0); };
    RED: 0.3, 0.35, 0.7, |m| { m.sweep(0.0, |t| 0.45 * (-t * 17.0).exp(), |t| 1500.0 - t * 2600.0, 0.45); m.strike(0.0, 0.3, &[(196.0, 0.7, 18.0)]); };
    TICK: 0.5, 0.5, 1.0, |m| for i in 0..3 { m.strike(i as f32 * 0.13, 0.5, &[(1900.0, 0.5, 60.0), (950.0, 0.4, 50.0)]); };
    STEP: 0.7, 0.5, 1.0, |m| for i in 0..3 { m.strike(i as f32 * 0.19, 0.6, &[(110.0 + i as f32 * 30.0, 0.8, 16.0)]); };
    RISE: 0.7, 0.5, 1.0, |m| m.each(0.0, |t, _| (TAU * (220.0 * t + 260.0 * t * t)).sin() * 0.35 * (t * 8.0).min(1.0) * (1.0 - t / 0.7).max(0.0));
    OPENING: 0.9, 0.6, 1.4, |m| { m.bell(0.0, semis(-12.0), 0.3, 3.0); m.bell(0.0, semis(-5.0), 0.22, 3.4); };
    TECHNIQUE: 0.8, 0.5, 1.2, |m| for (i, n) in [-12.0, -9.0, -5.0, 0.0].into_iter().enumerate() { m.bell(i as f32 * 0.09, semis(n), 0.22, 7.0); };
    DRILL: 0.8, 0.4, 1.0, |m| m.each(0.0, |t, _| ((TAU * 130.0 * t).sin() * (TAU * 19.0 * t).sin().signum()).tanh() * 0.4 * (t * 9.0).min(1.0) * (1.0 - t / 0.8).max(0.0));
    OMEN: 1.3, 0.7, 2.2, |m| { m.bell(0.0, semis(-24.0), 0.5, 1.9); m.bell(0.0, semis(-23.0), 0.3, 2.2); m.sweep(0.0, |t| 0.2 * (t * 1.4).min(1.0) * (1.0 - t / 1.3).max(0.0), |t| 300.0 + t * 900.0, 0.4); };
    CHARGE: 0.75, 0.4, 0.9, |m| m.sweep(0.0, |t| 0.8 * (t / 0.7).powi(2) * (1.0 - (t - 0.7).max(0.0) * 20.0).max(0.0), |t| 200.0 + t * 2200.0, 0.4);
    PHASE: 2.0, 0.8, 2.8, |m| { m.strike(0.0, 1.0, &[(48.0, 1.0, 3.0), (72.0, 0.6, 4.0)]); m.bell(0.0, semis(-17.0), 0.3, 1.6); m.bell(0.0, semis(-10.0), 0.22, 1.8); m.sweep(0.0, |t| 0.8 * (-t * 5.0).exp(), |t| 5000.0 * (-t * 3.0).exp() + 120.0, 0.7); };
    REEL: 1.0, 0.5, 1.4, |m| for i in 0..6 { m.bell(i as f32 * 0.08, semis(if i % 2 == 0 { 7.0 } else { 0.0 } - i as f32), 0.24, 8.0); };
    KEEPER_OUT: 3.0, 0.9, 3.5, |m| { m.strike(0.0, 1.0, &[(41.0, 1.0, 1.6), (62.0, 0.7, 2.2)]); for (i, n) in [-12.0, -5.0, 0.0, 4.0, 7.0, 12.0].into_iter().enumerate() { m.bell(0.25 + i as f32 * 0.13, semis(n), 0.24, 1.7); } m.sweep(0.0, |t| 1.0 * (-t * 2.2).exp(), |t| 6000.0 * (-t * 1.8).exp() + 90.0, 0.7); };
    UP: 1.0, 0.6, 1.6, |m| for (i, n) in [0.0, 5.0, 9.0, 12.0].into_iter().enumerate() { m.bell(i as f32 * 0.08, semis(n), 0.22, 5.0); };
    HALL: 1.8, 0.8, 2.6, |m| { m.bell(0.0, semis(-12.0), 0.4, 1.8); m.bell(0.4, semis(-5.0), 0.3, 2.0); };
    TURNED: 0.6, 0.5, 1.2, |m| { m.bell(0.0, 988.0, 0.4, 8.0); m.bell(0.0, 1397.0, 0.3, 9.0); };
    SPLASH: 0.35, 0.4, 0.6, |m| m.sweep(0.0, |t| 0.6 * (-t * 13.0).exp(), |t| 900.0 + (t * 90.0).sin() * 400.0, 0.4);
    MOVE: 0.06, 0.1, 0.1, |m| m.bell(0.0, 1318.0, 0.14, 60.0);
    ACCEPT: 0.3, 0.3, 0.6, |m| { m.bell(0.0, semis(0.0), 0.2, 16.0); m.bell(0.05, semis(7.0), 0.2, 14.0); };
    BACK: 0.2, 0.2, 0.4, |m| m.bell(0.0, semis(-5.0), 0.2, 20.0);
    DENY: 0.2, 0.2, 0.3, |m| m.strike(0.0, 0.4, &[(155.0, 0.7, 20.0), (164.0, 0.7, 20.0)]);
}

pub static HUMS: &[Noise] = &[
    // The room itself.
    Noise { seconds: 6.0, make: |m| { m.sweep(0.0, |t| 0.5 + 0.2 * (t * TAU / 6.0).sin(), |t| 210.0 + 60.0 * (t * TAU / 3.0).sin(), 0.35); m.each(0.0, |t, _| (TAU * 55.0 * t).sin() * 0.05); }, wet: 0.0, tail: 0.0 },
    // Red in the air near you.
    Noise { seconds: 2.0, make: |m| m.sweep(0.0, |t| 0.35 + 0.15 * (t * TAU * 3.0).sin(), |t| 1900.0 + 500.0 * (t * TAU * 2.0).sin(), 0.3), wet: 0.0, tail: 0.0 },
    // The ward, held.
    Noise { seconds: 2.0, make: |m| m.each(0.0, |t, _| ((TAU * 330.0 * t).sin() * 0.12 + (TAU * 495.0 * t).sin() * 0.09 + (TAU * 660.5 * t).sin() * 0.05) * (0.8 + 0.2 * (TAU * 5.0 * t).sin())), wet: 0.0, tail: 0.0 },
];

pub static SONGS: &[Song] = &[
    Song {
        name: "ONE LAMP LEFT", bpm: 84.0, key: 45, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 4, 5],
        tune: ["5---a---", "c-----a-", "b---5---", "7-------", "a---c---", "e---d-c-", "d---a---", "b-------"],
        lead: Lead::Bell, arp: [0, 2, 4, 2, 5, 4, 2, 1], arp_voice: Lead::String, beat: Beat::Soft, grit: 0.1, seed: 31, pad: Pad::Choir, ..PLAIN
    },
    Song {
        name: "WHAT THE LIGHT DRAWS", bpm: 128.0, key: 43, scale: MINOR, chords: [1, 1, 6, 7, 1, 1, 4, 5],
        tune: ["a-5-a-c-", "b-a-5---", "c-a-c-f-", "d-c-b---", "a-5-a-e-", "d-c-a---", "d-f-d-a-", "b---7---"],
        lead: Lead::Pluck, arp: [0, 2, 1, 2, 4, 2, 3, 2], arp_voice: Lead::Bell, beat: Beat::Wave, grit: 0.4, pump: true, seed: 32, pad: Pad::Glass,
        other: Some(([6, 7, 1, 5], ["c---a-c-", "d---b-d-", "e---c-a-", "b-------"])), ..PLAIN
    },
    Song {
        name: "THE CHOIR UPSTAIRS", bpm: 136.0, key: 41, scale: HARMONIC, chords: [1, 4, 1, 5, 6, 4, 2, 5],
        tune: ["a---e---", "d-c-a---", "e---c-e-", "d-b-g---", "f---c---", "d---a---", "b-d-f-d-", "b---g---"],
        lead: Lead::Organ, arp: [0, 1, 2, 4, 2, 1, 3, 2], arp_voice: Lead::Pluck, beat: Beat::Break, grit: 0.5, seed: 33, pad: Pad::Organ,
        other: Some(([1, 6, 4, 5], ["a-c-e-a-", "f-c-a---", "d-f-a-f-", "g---b---"])), ..PLAIN
    },
    Song {
        name: "TO THE HILT", bpm: 148.0, key: 40, scale: PHRYGIAN, chords: [1, 2, 1, 7, 1, 2, 6, 5],
        tune: ["a.a.c.a.", "b.b.d.b.", "a.a.e.d.", "c-b-7---", "a.a.c.e.", "f.e.d.b.", "c.c.f.c.", "b-------"],
        lead: Lead::Saw, arp: [0, 0, 3, 0, 2, 0, 4, 1], arp_voice: Lead::Square, beat: Beat::Factory, grit: 0.8, seed: 34, pad: Pad::Choir,
        other: Some(([6, 7, 1, 1], ["c---f---", "d---g---", "e---c-e-", "a-------"])), ..PLAIN
    },
    Song {
        name: "PAINTED GLASS", bpm: 72.0, key: 50, scale: DORIAN, chords: [1, 4, 3, 7, 1, 4, 6, 7],
        tune: ["a-----c-", "b---6---", "5---7---", "a-------", "e-----c-", "d---b---", "c---a---", "b-------"],
        lead: Lead::Flute, arp: [0, 2, 1, 3, 2, 4, 3, 1], arp_voice: Lead::Bell, beat: Beat::Soft, grit: 0.05, seed: 35, pad: Pad::Glass, ..PLAIN
    },
];

pub fn play(r: Res<Round>, room: Res<Room>, mut speaker: ResMut<Speaker>, mut shakes: ResMut<oz_arcade::controls::Shakes>, mut rate: Local<f32>) {
    speaker.carry = 14.0;
    if !room.playing() {
        speaker.song = 0;
        speaker.quiet();
        speaker.hum(0, 0.4, 1.0);
        return;
    }
    let hall = &r.hall;
    speaker.song = match hall.stage {
        Stage::Quiet | Stage::Won | Stage::Lost => 4,
        _ => 1 + hall.keeper as usize / 6,
    };
    speaker.drive = match hall.stage {
        Stage::Keeper if hall.boss.state == State::Gone => 0.0,
        Stage::Keeper => 0.55 + hall.boss.phase as f32 * 0.15,
        Stage::Lights => 0.25,
        _ => 0.0,
    };
    let near = r.me.flying.iter().filter(|(s, p)| s.tone == crate::shards::Tone::Red && p.distance(r.me.eye()) < 5.0).count() as f32;
    speaker.hum(0, 0.5, 0.9 + hall.keeper as f32 * 0.02);
    speaker.hum(1, (near * 0.06).min(0.4), 1.0);
    speaker.hum(2, if r.me.ward { 0.6 } else { 0.0 }, 0.6 + r.me.light * 0.006);
    *rate = (*rate - 0.05).max(0.0);
    let one = |s: S| s as usize;
    for fx in &r.fx {
        match *fx {
            Fx::Parry(..) => {
                // A run of them climbs.
                let up = [0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0, 12.0][(r.me.streak.saturating_sub(1) as usize).min(7)];
                speaker.play_as(one(S::PARRY), 0.8, (up / 12.0f32).exp2() * 0.8);
                shakes.0.push((0.5, 0.09));
            }
            Fx::Ward(_) => {
                speaker.play_as(one(S::WARD), 0.6, 1.0);
                shakes.0.push((0.2, 0.05));
            }
            Fx::Through(_) => speaker.play_as(one(S::THROUGH), 0.7, 1.0),
            Fx::Miss => speaker.play_as(one(S::MISS), 0.6, 1.0),
            Fx::Broken => speaker.play_as(one(S::BROKEN), 0.9, 1.0),
            Fx::Hurt => {
                speaker.play_as(one(S::HURT), 1.0, 1.0);
                shakes.0.push((1.0, 0.25));
            }
            Fx::Fell => speaker.play_as(one(S::FELL), 0.9, 1.0),
            Fx::Dash => speaker.play_as(one(S::DASH), 0.6, 1.0),
            Fx::Jump => speaker.play_as(one(S::JUMP), 0.4, 1.0),
            Fx::Land => speaker.play_as(one(S::LAND), 0.4, 1.0),
            Fx::Flare(_) => {
                speaker.play_as(one(S::FLARE), 1.0, 1.0);
                shakes.0.push((0.9, 0.4));
            }
            Fx::Ready => speaker.play_as(one(S::READY), 0.7, 1.0),
            Fx::Whiz(p) => speaker.at(one(S::WHIZ), p, 0.6, 1.0),
            Fx::Struck(p, big) => speaker.at(if big { one(S::STRUCK_BIG) } else { one(S::STRUCK) }, p, 0.8, 1.0),
            Fx::Cut(p) => speaker.at(one(S::STRUCK_BIG), p, 0.8, 1.4),
            Fx::Burst(p) => speaker.at(one(S::RED), p, 0.8, 1.6),
            Fx::Splash(p) => speaker.at(one(S::SPLASH), p, 0.8, 1.0),
            Fx::Up => speaker.play_as(one(S::UP), 0.8, 1.0),
        }
    }
    for n in &r.news {
        match n {
            News::Beat(b) => {
                let gold = match b.who {
                    Who::Light(l) => l != Light::Spinner || b.beat % 3 == 0,
                    Who::Keeper(k, p, m, v) => move_of(k, p, m).and_then(|m| m.voices.get(v as usize)).is_some_and(|v| v.hue == Hue::Gold || matches!((v.hue, b.beat % 2), (Hue::Turns, 0))),
                };
                // (Fast ones are many: they are heard more softly.)
                *rate += 0.5;
                let loud = 0.7 / (1.0 + *rate * 0.5);
                let at = b.from.first().map_or(Vec3::Y, |p| Vec3::new(p.x, 1.4, p.y));
                speaker.at(if gold { one(S::GOLD) } else { one(S::RED) }, at, loud, 0.95 + (b.beat % 4) as f32 * 0.04);
            }
            News::Call(p, m) => {
                if let Some(m) = move_of(hall.keeper, *p, *m) {
                    let calls = [S::TICK, S::STEP, S::RISE, S::OPENING, S::TECHNIQUE, S::DRILL, S::OMEN, S::CHARGE];
                    let n = CALLS.iter().position(|c| *c == m.call).unwrap_or(0);
                    let at = hall.boss.place(r.now);
                    speaker.at(calls[n] as usize, Vec3::new(at.x, 1.8, at.y), 1.0, 1.0);
                }
            }
            News::Rush(from, ..) => speaker.at(one(S::DASH), Vec3::new(from.x, 1.5, from.y), 1.0, 0.6),
            News::Phase(_) => {
                speaker.play_as(one(S::PHASE), 1.0, 1.0);
                shakes.0.push((0.8, 0.5));
            }
            News::Reel => speaker.play_as(one(S::REEL), 0.9, 1.0),
            News::Out { what: Mark::Keeper, .. } => speaker.play_as(one(S::KEEPER_OUT), 1.0, 1.0),
            News::Out { at, .. } => speaker.at(one(S::OUT), Vec3::new(at.x, 1.4, at.y), 0.9, 1.0),
            News::Turned(at) => speaker.at(one(S::TURNED), Vec3::new(at.x, 1.8, at.y), 0.9, 1.0),
            News::Up(..) => speaker.play_as(one(S::UP), 0.8, 1.0),
            News::Fell(id) if *id != room.me => speaker.play_as(one(S::FELL), 0.6, 1.0),
            News::Flare(id, at) if *id != room.me => speaker.at(one(S::FLARE), *at, 0.7, 1.0),
            News::Took { by, at, back: true, .. } if *by != room.me => speaker.at(one(S::PARRY), *at, 0.5, 0.9),
            News::Stage(Stage::Lights | Stage::Quiet) => speaker.play_as(one(S::HALL), 0.8, 1.0),
            News::Stage(Stage::Won) => speaker.play_as(one(S::UP), 1.0, 0.75),
            _ => {}
        }
    }
}
