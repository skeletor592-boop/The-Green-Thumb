//! Everything heard. The sounds of the house are recordings that anybody may use for anything:
//! `sounds/SOURCES.md` says whose they are. The tune under the film is made when the game starts.

use crate::{weather::Weather, game::{Game, Home, Rules}, house::{House, Site, fittings::Fitting}, menu::Page, notices::Kind, play::{Deed, Floor, Heard, Pours}, shape::{Dice, smooth}};
use oz_shell::speaker::Speaker;
use bevy::{audio::Volume, platform::collections::HashMap, prelude::*};

const RATE: usize = 32_000;

/// Seconds in which water or soil swells to its full loudness, and dies away again.
const SWELL: f32 = 0.55;
const DIE_AWAY: f32 = 0.8;

/// Several takes of one sound, so that it is never twice the same.
struct Takes {
    all: Vec<Handle<AudioSource>>,
    last: usize,
}

impl Takes {
    fn next(&mut self, dice: &mut Dice) -> Handle<AudioSource> {
        self.last = another(self.last, self.all.len(), dice.roll());
        self.all[self.last].clone()
    }
}

/// Any of `many` but the last one.
fn another(last: usize, many: usize, roll: f32) -> usize {
    if many < 2 { 0 } else { (last + 1 + (roll * (many - 1) as f32) as usize % (many - 1)) % many }
}

#[derive(Resource)]
struct Clips {
    set_down: Takes,
    lift: Takes,
    choose: Takes,
    sow: Takes,
    harvest: Takes,
    snip: Takes,
    lamp: Takes,
    light: Takes,
    put_out: Takes,
    refuse: Takes,
    boards: Takes,
    tiles: Takes,
    rug: Takes,
    drop: Takes,
    bird: Takes,
    bell: Takes,
    open: Takes,
    till: Takes,
    /// Something came up that can wait, and something that cannot.
    notice: Takes,
    chat: Takes,
    ping: Takes,
    thunder: Takes,
    rake: Takes,
    buzz: Takes,
    wipe: Takes,
    sizzle: Takes,
    urgent: Takes,
    spray: Takes,
    sit: Takes,
    grass: Takes,
    tune: Handle<AudioSource>,
    /// Until the next bird, in seconds.
    quiet: f32,
    /// Until it thunders again, while there is a storm.
    calm: f32,
    /// Seconds until the last drops fall from a can that is no longer tipped.
    drops: Vec<f32>,
    dice: Dice,
    /// How many deeds of everybody else have been heard, by their seats.
    deeds: HashMap<u8, u8>,
}

/// The tune under the film.
#[derive(Component)]
struct Tune;

/// What a sound comes with that goes on.
#[derive(Clone, Copy, PartialEq)]
enum Goer {
    Pours(Pours),
    /// The sprinklers in the yard.
    Sprinklers,
    /// Rain on leaves and roofs, and the wind.
    Rain,
    Wind,
    /// A fire, a fountain and so on.
    Fitting(Fitting),
}

/// A sound that goes on for ever, and is only turned up and down.
#[derive(Component)]
struct Goes {
    with: Goer,
    loud: f32,
    /// How far it has swelled, 0 to 1.
    up: f32,
    /// How near the nearest who does it is: 1 for the player's own hand.
    near: f32,
}

/// One step of swelling or dying away.
fn swell(up: f32, wanted: bool, dt: f32) -> f32 {
    (up + if wanted { dt / SWELL } else { -dt / DIE_AWAY }).clamp(0.0, 1.0)
}

fn was_silent(up: f32) -> bool {
    up <= 0.0
}

/// Slow at both ends, so that neither is heard as an edge.
fn eased(up: f32) -> f32 {
    up * up * (3.0 - 2.0 * up)
}

/// Samples as a file that can be played; with more than one side, one of each after the other.
pub fn wav(samples: &[f32], sides: u16) -> AudioSource {
    let size = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    // Sixteen bytes about the format: plain samples.
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0");
    out.extend(sides.to_le_bytes());
    out.extend((RATE as u32).to_le_bytes());
    out.extend((RATE as u32 * 2 * sides as u32).to_le_bytes());
    out.extend((2 * sides).to_le_bytes());
    out.extend(16_u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for s in samples {
        out.extend(((s.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    AudioSource { bytes: out.into() }
}

/// A slow, plucked tune as long as the film: four chords that go round, a note at a time.
fn tune() -> Vec<f32> {
    /// Seconds from one note to the next.
    const BEAT: f32 = 0.42;
    /// Half steps over the A below middle C.
    const CHORDS: [[i32; 5]; 4] = [[-9, 3, 7, 10, 15], [-5, 2, 7, 11, 14], [-12, 0, 3, 7, 12], [-4, 3, 8, 12, 15]];
    const ORDER: [usize; 8] = [0, 2, 3, 4, 1, 3, 4, 2];
    let long = crate::film::Film::length() + 1.2;
    let n = (long * RATE as f32) as usize;
    let mut out = vec![0.0_f32; n];
    let notes = ((long - 3.5) / BEAT) as usize;
    for i in 0..notes {
        let chord = CHORDS[i / 8 % CHORDS.len()];
        let hertz = 220.0 * 2.0_f32.powf(chord[ORDER[i % 8]] as f32 / 12.0);
        let (start, low) = ((i as f32 * BEAT + 0.8) * RATE as f32, i % 8 == 0);
        let (loud, rings) = if low { (0.17, 1.5) } else { (0.10, 0.75) };
        for (j, x) in out.iter_mut().skip(start as usize).take(RATE * 4).enumerate() {
            let t = j as f32 / RATE as f32;
            let a = t * hertz * std::f32::consts::TAU;
            // Its overtones are gone sooner than the note itself, as with a plucked tongue of metal.
            *x += loud * (t * 220.0).min(1.0) * (a.sin() * (-t / rings).exp() + 0.35 * (a * 2.0).sin() * (-t / rings * 2.6).exp() + 0.12 * (a * 5.4).sin() * (-t * 14.0).exp());
        }
    }
    for (i, x) in out.iter_mut().enumerate() {
        *x *= ((n - i) as f32 / RATE as f32 / 2.5).min(1.0);
    }
    out
}

/// Struck metal: overtones that do not fit one another, the higher the sooner gone.
fn strike(out: &mut [f32], start: f32, hertz: f32, loud: f32, rings: f32) {
    const TONES: [(f32, f32); 4] = [(1.0, 1.0), (2.76, 0.45), (5.4, 0.22), (8.93, 0.1)];
    for (i, x) in out.iter_mut().enumerate().skip((start * RATE as f32) as usize) {
        let t = i as f32 / RATE as f32 - start;
        let swell = (t * 700.0).min(1.0);
        *x += loud * swell * TONES.iter().map(|(by, much)| much * (t * hertz * by * std::f32::consts::TAU).sin() * (-t * by.sqrt() / rings).exp()).sum::<f32>();
    }
}

/// A mallet on a bar of wood: one clear tone that is gone at once, and a short tick two octaves over it.
fn knock(out: &mut [f32], start: f32, hertz: f32, loud: f32) {
    const RINGS: f32 = 0.055;
    const TICKS: f32 = 0.012;
    for (i, x) in out.iter_mut().enumerate().skip((start * RATE as f32) as usize) {
        let t = i as f32 / RATE as f32 - start;
        let tone = |by: f32, rings: f32| (t * hertz * by * std::f32::consts::TAU).sin() * (-t / rings).exp();
        *x += loud * (t * 900.0).min(1.0) * (tone(1.0, RINGS) + 0.35 * tone(4.0, TICKS));
    }
}

/// Seconds of silence to fill, and no click at the end of them.
fn blank(seconds: f32) -> Vec<f32> {
    vec![0.0; (seconds * RATE as f32) as usize]
}

fn faded(mut out: Vec<f32>) -> Vec<f32> {
    const FADES: f32 = 0.05;
    let n = out.len();
    for (i, x) in out.iter_mut().enumerate() {
        *x *= ((n - i) as f32 / RATE as f32 / FADES).min(1.0);
    }
    out
}

/// The doorbell: ding, dong.
fn bell() -> Vec<f32> {
    let mut out = blank(2.2);
    strike(&mut out, 0.0, 659.3, 0.42, 0.55);
    strike(&mut out, 0.42, 523.3, 0.42, 0.75);
    faded(out)
}

/// A till: a spring, and a small bright bell.
fn till() -> Vec<f32> {
    let mut out = blank(1.1);
    let mut dice = Dice::new(9);
    for (i, x) in out.iter_mut().enumerate().take(RATE / 12) {
        let t = i as f32 / RATE as f32;
        *x += (dice.roll() - 0.5) * 0.35 * (t * 900.0).min(1.0) * (-t * 60.0).exp();
    }
    strike(&mut out, 0.07, 1568.0, 0.30, 0.22);
    strike(&mut out, 0.13, 2093.0, 0.26, 0.28);
    faded(out)
}

/// Shears: two blades that slide along each other, and the click as they meet.
fn snip(seed: u32) -> Vec<f32> {
    const MEET: f32 = 0.075;
    let mut out = blank(0.35);
    let (mut dice, mut low) = (Dice::new(seed), 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.35;
        // (What is high in the noise is the steel.)
        let slides = (t / MEET).min(1.0).powi(2) * (-(t - MEET).max(0.0) * 90.0).exp();
        *x = (noise - low) * 0.22 * slides;
    }
    strike(&mut out, MEET, 2900.0 + dice.roll() * 300.0, 0.16, 0.03);
    strike(&mut out, MEET + 0.004, 4100.0, 0.08, 0.02);
    faded(out)
}

/// Two soft knocks on a bar of wood, short and close together, so that nobody takes them for the doorbell: upward
/// for what is only to be known, twice the same and lower for what should be seen to.
fn chime(urgent: bool) -> Vec<f32> {
    let mut out = blank(0.5);
    let (first, second) = if urgent { (392.0, 392.0) } else { (587.3, 880.0) };
    knock(&mut out, 0.0, first, 0.42);
    knock(&mut out, 0.085, second, 0.46);
    faded(out)
}

/// Somebody points at something: two clear high notes, the second of which rings on.
fn ping() -> Vec<f32> {
    let mut out = blank(0.9);
    strike(&mut out, 0.0, 1174.7, 0.24, 0.16);
    strike(&mut out, 0.11, 1760.0, 0.26, 0.34);
    faded(out)
}

/// A bee's wings, for as long as it takes until they are heard again: each goes over into the next.
fn buzz(seed: u32) -> Vec<f32> {
    let mut out = blank(0.48);
    let (mut dice, mut turn) = (Dice::new(seed), 0.0_f32);
    let (pitch, bend) = (176.0 + dice.roll() * 16.0, 9.0 + dice.roll() * 9.0);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        turn += (pitch + (t * 13.0).sin() * bend) / RATE as f32;
        let a = turn * std::f32::consts::TAU;
        let swells = (std::f32::consts::PI * (t / 0.48)).sin().max(0.0).sqrt();
        *x = (a.sin() * 0.5 + (a * 2.0).sin() * 0.28 + (a * 3.0).sin() * 0.16 + (a * 5.0).sin() * 0.06) * 0.5 * swells;
    }
    faded(out)
}

/// A wet cloth on a leaf: one soft stroke.
fn wipe(seed: u32) -> Vec<f32> {
    let mut out = blank(0.34);
    let (mut dice, mut low, mut lower) = (Dice::new(seed), 0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.5;
        lower += (low - lower) * 0.16;
        *x = (low - lower) * 0.34 * (std::f32::consts::PI * t / 0.34).sin().max(0.0);
    }
    faded(out)
}

/// A rake drawn through earth: its teeth one after the other, and the crumbs that they turn over.
fn rake(seed: u32) -> Vec<f32> {
    const DRAWS: f32 = 0.34;
    let mut out = blank(0.5);
    let (mut dice, mut low, mut lower) = (Dice::new(seed), 0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.28;
        lower += (low - lower) * 0.05;
        let pull = (t / 0.06).min(1.0) * (1.0 - ((t - DRAWS) / 0.14).clamp(0.0, 1.0));
        // (The teeth jump a little from crumb to crumb.)
        let teeth = 0.6 + 0.4 * (t * 190.0 + (t * 31.0).sin() * 3.0).sin();
        *x = (low - lower) * 0.55 * pull * teeth;
    }
    faded(out)
}

/// Something in a hot pan: a soft hiss with small cracks in it. Each goes over into the next.
fn sizzle(seed: u32) -> Vec<f32> {
    let mut out = blank(0.75);
    let mut dice = Dice::new(seed);
    let (mut low, mut crack) = (0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.35;
        crack = if dice.roll() > 0.9994 { 1.0 } else { crack * 0.985 };
        // (Highest notes only: the lower ones are wind.)
        *x = ((noise - low) * 0.16 + noise * crack * 0.3) * smooth(t / 0.15) * smooth((0.75 - t) / 0.3);
    }
    faded(out)
}

/// Something was written: one small drop of a sound, that goes up.
fn blip() -> Vec<f32> {
    let mut out = blank(0.3);
    knock(&mut out, 0.0, 740.0, 0.3);
    knock(&mut out, 0.045, 1108.7, 0.34);
    faded(out)
}

/// Tape torn from cardboard, and the flaps knocking open.
fn tear(seed: u32) -> Vec<f32> {
    let mut out = blank(0.75);
    let mut dice = Dice::new(seed);
    let (mut slow, mut last) = (0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        // Thin and ragged at first, then dull.
        let rough = 0.6 + 0.4 * (t * 310.0 + (t * 23.0).sin() * 3.0).sin();
        let rip = (noise - last) * rough * (t * 60.0).min(1.0) * smooth((0.34 - t) / 0.1);
        last = noise;
        slow += (noise - slow) * 0.045;
        let knock = |at: f32| if t < at { 0.0 } else { slow * 3.2 * ((t - at) * 500.0).min(1.0) * (-(t - at) * 38.0).exp() };
        *x = rip * 0.22 + knock(0.36) + knock(0.47) * 0.8;
    }
    faded(out)
}

/// A foot set down in grass: a soft tread, and blades that give under it.
fn rustle(seed: u32) -> Vec<f32> {
    let mut out = blank(0.34);
    let mut dice = Dice::new(seed);
    let (mut low, mut mid, mut last) = (0.0_f32, 0.0_f32, 0.0_f32);
    let (first, second) = (0.02 + dice.roll() * 0.02, 0.11 + dice.roll() * 0.04);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.02;
        mid += (noise - mid) * 0.35;
        let blades = mid - last;
        last = mid;
        let bump = |at: f32, wide: f32| (-((t - at) / wide).powi(2)).exp();
        *x = low * 2.4 * bump(first + 0.03, 0.03) + blades * 0.5 * (bump(first + 0.02, 0.028) + 0.6 * bump(second, 0.04));
    }
    faded(out)
}

/// Two short puffs out of a spray bottle, when they are seen.
fn puffs(seed: u32) -> Vec<f32> {
    let [first, second] = Deed::PUFFS;
    let mut out = blank(second + 0.4);
    let mut dice = Dice::new(seed);
    let (mut low, mut high) = (0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        // Between a hiss and a breath.
        low += (noise - low) * 0.5;
        high += (low - high) * 0.12;
        let puff = |at: f32| if t < at { 0.0 } else { ((t - at) / 0.012).min(1.0) * (-(t - at) * 17.0).exp() };
        *x = (low - high) * 0.5 * (puff(first) + 0.8 * puff(second));
    }
    faded(out)
}

/// The office chair takes somebody's weight: a soft cushion, and its spring.
fn creak(seed: u32) -> Vec<f32> {
    let mut out = blank(0.6);
    let mut dice = Dice::new(seed);
    let (mut slow, mut turn) = (0.0_f32, 0.0_f32);
    let pitch = 150.0 + dice.roll() * 40.0;
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        slow += (dice.roll() * 2.0 - 1.0 - slow) * 0.03;
        let cushion = slow * 2.6 * (t * 40.0).min(1.0) * (-t * 9.0).exp();
        // It slips and catches, a little higher as the spring gives.
        turn += pitch * (1.0 + 0.5 * t) / RATE as f32;
        let slips = (1.0 - turn.fract() * 2.0) * (0.5 + 0.5 * (t * 95.0).sin());
        let spring = slips * 0.05 * smooth((t - 0.10) / 0.06) * smooth((0.42 - t) / 0.2);
        *x = cushion + spring;
    }
    faded(out)
}

/// Seconds of the sounds that go on, before they begin again.
const ROUND: f32 = 7.0;

/// A sound that ends as it begins, out of one that is a little longer than it has to be.
fn round(mut long: Vec<f32>) -> Vec<f32> {
    /// Seconds in which the end goes over into the beginning.
    const OVER: f32 = 0.5;
    let over = (OVER * RATE as f32) as usize;
    let n = long.len() - over;
    for i in 0..over {
        let t = i as f32 / over as f32;
        // (As loud in the middle as before and after: it is noise.)
        long[i] = long[i] * t.sqrt() + long[n + i] * (1.0 - t).sqrt();
    }
    long.truncate(n);
    long
}

/// Rain: a soft wide hiss, and drops that are heard one by one in it.
fn rain(seed: u32) -> Vec<f32> {
    let mut out = blank(ROUND + 0.5);
    let (mut dice, mut low, mut lower) = (Dice::new(seed), 0.0_f32, 0.0_f32);
    let mut drop = (0.0_f32, 0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.35;
        lower += (low - lower) * 0.03;
        if dice.roll() < 130.0 / RATE as f32 {
            drop = (0.05 + dice.roll() * 0.16, 900.0 + dice.roll() * 2400.0, t);
        }
        let since = t - drop.2;
        *x = (low - lower) * 0.34 + (since * drop.1 * std::f32::consts::TAU).sin() * drop.0 * (-since * 160.0).exp();
    }
    round(out)
}

/// Wind: it swells and falls, and gets higher as it does.
fn wind(seed: u32) -> Vec<f32> {
    let mut out = blank(ROUND + 0.5);
    let (mut dice, mut low, mut lower) = (Dice::new(seed), 0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        // (Whole waves in one round, so that it goes over into the next.)
        let t = i as f32 / RATE as f32 / ROUND * std::f32::consts::TAU;
        let gust = 0.55 + 0.28 * (t * 2.0).sin() + 0.17 * (t * 5.0 + 1.0).sin();
        low += (dice.roll() * 2.0 - 1.0 - low) * (0.02 + 0.05 * gust);
        lower += (low - lower) * 0.006;
        *x = (low - lower) * 2.6 * gust;
    }
    round(out)
}

/// Thunder a few miles off: a crack that is hardly one any more, and a long roll.
fn thunder(seed: u32) -> Vec<f32> {
    let mut out = blank(5.5);
    let (mut dice, mut low, mut lower) = (Dice::new(seed), 0.0_f32, 0.0_f32);
    let rolls: Vec<(f32, f32)> = (0..5).map(|i| (0.1 + i as f32 * 0.55 + dice.roll() * 0.4, 1.0 - i as f32 * 0.16)).collect();
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let loud: f32 = rolls.iter().filter(|r| t > r.0).map(|r| ((t - r.0) / 0.09).min(1.0) * (-(t - r.0) * 1.5).exp() * r.1).sum();
        low += (dice.roll() * 2.0 - 1.0 - low) * 0.02;
        lower += (low - lower) * 0.12;
        *x = (lower * 5.0 * loud).tanh() * 0.9;
    }
    faded(out)
}

/// Wood that burns: it breathes, and cracks now and then. Out in the open it is wider and cracks more.
fn crackle(seed: u32, open: bool) -> Vec<f32> {
    let mut out = blank(ROUND + 0.5);
    let mut dice = Dice::new(seed);
    let (mut low, mut mid) = (0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.012;
        mid += (noise - mid) * 0.12;
        let breath = 0.75 + 0.25 * (t * 2.3).sin() * (t * 0.9 + 1.0).sin();
        *x = low * breath * if open { 1.5 } else { 1.9 } + mid * if open { 0.05 } else { 0.02 };
    }
    let cracks = if open { 95 } else { 60 };
    for _ in 0..cracks {
        let start = (dice.roll() * (ROUND + 0.4) * RATE as f32) as usize;
        // Most are small; a few are heard across the room.
        let (loud, dies) = (0.05 + dice.roll().powi(5) * 0.6, 260.0 + dice.roll() * 900.0);
        let (mut was, soft) = (0.0_f32, 0.25 + dice.roll() * 0.5);
        for (j, x) in out.iter_mut().skip(start).take(RATE / 20).enumerate() {
            let t = j as f32 / RATE as f32;
            was += (dice.roll() * 2.0 - 1.0 - was) * soft;
            *x += was * loud * (-t * dies).exp();
        }
    }
    round(out)
}

/// Gas that burns, and water that simmers over it.
fn simmer() -> Vec<f32> {
    let mut out = blank(ROUND + 0.5);
    let mut dice = Dice::new(71);
    let (mut low, mut high) = (0.0_f32, 0.0_f32);
    for x in out.iter_mut() {
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.16;
        high += (low - high) * 0.03;
        *x = (low - high) * 0.28;
    }
    for _ in 0..90 {
        let start = (dice.roll() * (ROUND + 0.4) * RATE as f32) as usize;
        let (hertz, loud) = (240.0 + dice.roll() * 380.0, 0.02 + dice.roll() * 0.05);
        for (j, x) in out.iter_mut().skip(start).take(RATE / 12).enumerate() {
            let t = j as f32 / RATE as f32;
            // A bubble goes up in pitch as it comes up.
            *x += (std::f32::consts::TAU * hertz * (1.0 + 4.0 * t) * t).sin() * loud * (t * 400.0).min(1.0) * (-t * 55.0).exp();
        }
    }
    round(out)
}

/// A fridge that stands open.
fn hum() -> Vec<f32> {
    let mut out = blank(ROUND + 0.5);
    let mut dice = Dice::new(81);
    let mut low = 0.0_f32;
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        low += (dice.roll() * 2.0 - 1.0 - low) * 0.05;
        let tone = |hertz: f32| (std::f32::consts::TAU * hertz * t).sin();
        *x = (tone(100.0) * 0.12 + tone(200.0) * 0.07 + tone(300.0) * 0.03) * (0.9 + 0.1 * tone(0.5)) + low * 0.12;
    }
    round(out)
}

/// A match, and what it is held to catches fire.
fn flares(seed: u32) -> Vec<f32> {
    let mut out = blank(1.1);
    let mut dice = Dice::new(seed);
    let (mut low, mut mid) = (0.0_f32, 0.0_f32);
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * 0.03;
        mid += (noise - mid) * 0.4;
        let scratch = mid * 0.35 * smooth(t / 0.02) * smooth((0.16 - t) / 0.05);
        let whoosh = low * 3.0 * smooth((t - 0.14) / 0.16) * (-(t - 0.3).max(0.0) * 4.5).exp();
        *x = scratch + whoosh;
    }
    faded(out)
}

/// A fire that is put out.
fn hiss(seed: u32) -> Vec<f32> {
    let mut out = blank(1.0);
    let mut dice = Dice::new(seed);
    let mut low = 0.0_f32;
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let noise = dice.roll() * 2.0 - 1.0;
        low += (noise - low) * (0.5 - 0.35 * t);
        *x = low * 0.45 * smooth(t / 0.03) * (-t * 4.2).exp();
    }
    faded(out)
}

/// What is left of a sound from the yard in the house.
const WALLS: f32 = 0.3;

/// How much of what is done there gets to an ear here.
fn from_afar(far: f32) -> f32 {
    /// Metres at which it is half as loud, and those beyond which nothing is heard.
    const HALF: f32 = 2.5;
    const GONE: f32 = 14.0;
    if far > GONE { 0.0 } else { (1.0 - far / GONE) / (1.0 + far / HALF) }
}

/// The recordings of these names.
macro_rules! takes {
    ($sources:ident, $($name:literal),+) => {
        Takes { all: vec![$($sources.add(AudioSource { bytes: include_bytes!(concat!("../sounds/", $name, ".wav")).as_slice().into() })),+], last: 0 }
    };
}

fn make(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let clips = Clips {
        set_down: takes!(sources, "set1", "set2", "set3"),
        lift: takes!(sources, "pick"),
        choose: takes!(sources, "choose"),
        sow: takes!(sources, "sow"),
        harvest: takes!(sources, "leaf"),
        snip: Takes { all: (61..64).map(|seed| sources.add(wav(&snip(seed), 1))).collect(), last: 0 },
        lamp: takes!(sources, "lamp"),
        light: Takes { all: vec![sources.add(wav(&flares(41), 1)), sources.add(wav(&flares(42), 1))], last: 0 },
        put_out: Takes { all: vec![sources.add(wav(&hiss(51), 1)), sources.add(wav(&hiss(52), 1))], last: 0 },
        refuse: takes!(sources, "refuse"),
        boards: takes!(sources, "boards1", "boards2", "boards3", "boards4", "boards5", "boards6"),
        tiles: takes!(sources, "tiles1", "tiles2", "tiles3", "tiles4", "tiles5", "tiles6"),
        rug: takes!(sources, "rug1", "rug2", "rug3", "rug4", "rug5", "rug6"),
        drop: takes!(sources, "drop1", "drop2", "drop3"),
        bird: takes!(sources, "bird1", "bird2", "bird3", "bird4", "bird5"),
        tune: sources.add(wav(&tune(), 1)),
        quiet: 3.0,
        calm: 4.0,
        thunder: Takes { all: (0..3).map(|i| sources.add(wav(&thunder(50 + i), 1))).collect(), last: 0 },
        drops: Vec::new(),
        dice: Dice::new(77),
        deeds: HashMap::default(),
        bell: Takes { all: vec![sources.add(wav(&bell(), 1))], last: 0 },
        open: Takes { all: vec![sources.add(wav(&tear(5), 1)), sources.add(wav(&tear(6), 1))], last: 0 },
        grass: Takes { all: (0..5).map(|i| sources.add(wav(&rustle(20 + i), 1))).collect(), last: 0 },
        spray: Takes { all: vec![sources.add(wav(&puffs(31), 1)), sources.add(wav(&puffs(32), 1))], last: 0 },
        sit: Takes { all: vec![sources.add(wav(&creak(3), 1)), sources.add(wav(&creak(8), 1))], last: 0 },
        till: Takes { all: vec![sources.add(wav(&till(), 1))], last: 0 },
        sizzle: Takes { all: (0..3).map(|i| sources.add(wav(&sizzle(40 + i), 1))).collect(), last: 0 },
        ping: Takes { all: vec![sources.add(wav(&ping(), 1))], last: 0 },
        rake: Takes { all: (0..3).map(|i| sources.add(wav(&rake(60 + i), 1))).collect(), last: 0 },
        buzz: Takes { all: (0..3).map(|i| sources.add(wav(&buzz(80 + i), 1))).collect(), last: 0 },
        wipe: Takes { all: (0..3).map(|i| sources.add(wav(&wipe(90 + i), 1))).collect(), last: 0 },
        chat: Takes { all: vec![sources.add(wav(&blip(), 1))], last: 0 },
        notice: Takes { all: vec![sources.add(wav(&chime(false), 1))], last: 0 },
        urgent: Takes { all: vec![sources.add(wav(&chime(true), 1))], last: 0 },
    };
    commands.insert_resource(clips);
    let endless = [(Pours::Water, takes!(sources, "water"), 0.55), (Pours::Tap, takes!(sources, "tap"), 0.6), (Pours::Soil, takes!(sources, "soil"), 0.5), (Pours::Nothing, takes!(sources, "air"), 0.16)].map(|(with, clip, loud)| (Goer::Pours(with), clip, loud));
    let mut made = |samples: Vec<f32>| Takes { all: vec![sources.add(wav(&samples, 1))], last: 0 };
    let skies = [(Goer::Rain, made(rain(71)), 0.5), (Goer::Wind, made(wind(72)), 0.55)];
    let fires = [(Fitting::WoodStove, made(crackle(61, false)), 0.5), (Fitting::FirePit, made(crackle(62, true)), 0.75), (Fitting::Stove, made(simmer()), 0.4), (Fitting::Fridge, made(hum()), 0.25), (Fitting::FlatStove, made(simmer()), 0.4), (Fitting::FlatFridge, made(hum()), 0.25), (Fitting::FireBowl, made(crackle(63, true)), 0.6)];
    let waters = [(Fitting::Fountain, takes!(sources, "water"), 0.5), (Fitting::Bath, takes!(sources, "tap"), 0.6), (Fitting::Shower, takes!(sources, "water"), 0.6)];
    let fittings = fires.into_iter().chain(waters).map(|(with, clip, loud)| (Goer::Fitting(with), clip, loud));
    for (with, clip, loud) in endless.into_iter().chain([(Goer::Sprinklers, takes!(sources, "water"), 0.7)]).chain(skies).chain(fittings) {
        commands.spawn((Goes { with, loud, up: 0.0, near: 1.0 }, AudioPlayer(clip.all[0].clone()), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0))));
    }
}

fn sing(mut commands: Commands, time: Res<Time>, windows: Query<&Window>, home: Res<Home>, game: Res<Game>, mut clips: ResMut<Clips>, mut on: Query<(&mut Goes, &mut AudioSink)>) {
    let clips = &mut *clips;
    // Not while something else is in front.
    let awake = !game.paused && windows.iter().any(|w| w.focused);
    let master = game.shared.volume;
    let (effects, nature) = (master * game.settings.effects, master * game.settings.nature);
    let dt = time.delta_secs();
    /// What a roof leaves of the weather.
    const ROOF: f32 = 0.38;
    let covered = Site::at(game.play.feet).covers(game.play.feet);
    for (mut goes, mut sink) in &mut on {
        let air = goes.with == Goer::Pours(Pours::Nothing);
        let natural = air || matches!(goes.with, Goer::Rain | Goer::Wind);
        // Whoever pours is heard, the nearer the louder.
        let ear = game.play.eye();
        let near = match goes.with {
            Goer::Rain | Goer::Wind => {
                let now = game.play.weather();
                let much = match (goes.with, now.kind) {
                    (Goer::Rain, Weather::Storm) => 1.0,
                    (Goer::Rain, Weather::Rain) => 0.6,
                    (Goer::Wind, kind) => kind.def().blows,
                    _ => 0.0,
                } * now.strong;
                if covered { much * ROOF } else { much }
            }
            Goer::Sprinklers if !game.play.sprinkling(game.play.site()) => 0.0,
            Goer::Sprinklers => {
                let near = home.house.sprinklers.iter().map(|at| from_afar(at.distance(ear))).fold(0.0, f32::max);
                if House::indoors(ear) { near * WALLS } else { near }
            }
            // (A bath is only heard until it is full.)
            Goer::Fitting(what) if !game.play.on.contains(&what) || what == Fitting::Bath && game.play.bath >= 1.0 => 0.0,
            Goer::Fitting(what) => {
                let near = from_afar(what.at().distance(ear));
                if House::indoors(ear) != House::indoors(what.at()) { near * WALLS } else { near }
            }
            Goer::Pours(with) if air || with == game.play.pours => 1.0,
            Goer::Pours(with) => game.play.others.iter().filter(|o| o.body.pours == with).map(|o| from_afar(o.body.onto.distance(ear))).fold(0.0, f32::max),
        };
        let wanted = awake && near > 0.0;
        if wanted {
            goes.near = if was_silent(goes.up) { near } else { goes.near + (near - goes.near) * (1.0 - (-8.0 * dt).exp()) };
        }
        let was = goes.up;
        goes.up = swell(was, wanted, dt);
        // A can that has been tipped a while drips when it is set upright.
        const TIPPED: f32 = 0.6;
        if goes.with == Goer::Pours(Pours::Water) && awake && !wanted && was > TIPPED && goes.up <= TIPPED {
            clips.drops = vec![0.25 + clips.dice.roll() * 0.15, 0.7 + clips.dice.roll() * 0.4];
        }
        sink.set_volume(Volume::Linear(eased(goes.up) * goes.near * goes.loud * if natural { nature } else { effects }));
    }
    if !awake {
        clips.drops.clear();
        return;
    }
    let mut once = |clip: Handle<AudioSource>, loud: f32, fast: f32| {
        commands.spawn((AudioPlayer(clip), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(loud)).with_speed(fast)));
    };
    // What the others have done since, as loud as it is near.
    clips.deeds.retain(|seat, _| game.play.others.iter().any(|o| o.seat == *seat));
    let mut afar = Vec::new();
    for o in &game.play.others {
        let known = clips.deeds.insert(o.seat, o.body.deeds);
        if known.is_some_and(|n| n != o.body.deeds) {
            afar.extend(o.body.deed.heard().map(|h| (h, from_afar(o.body.onto.distance(game.play.eye())))));
        }
    }
    let dice = &mut clips.dice;
    for (heard, near) in game.play.heard.iter().map(|h| (*h, 1.0)).chain(afar) {
        let (takes, loud) = match heard {
            // (A parcel has a bell of its own.)
            Heard::Notice(kind) if kind == Kind::Parcel || !game.settings.notices.shows(kind) => continue,
            Heard::Sizzle => (&mut clips.sizzle, 0.3),
            Heard::Chat => (&mut clips.chat, 0.3),
            Heard::Ping => (&mut clips.ping, 0.34),
            Heard::Rake => (&mut clips.rake, 0.42),
            Heard::Buzz => (&mut clips.buzz, 0.16),
            Heard::Wipe => (&mut clips.wipe, 0.3),
            Heard::Notice(kind) => (if kind.urgent() { &mut clips.urgent } else { &mut clips.notice }, 0.32),
            Heard::Thud => (&mut clips.set_down, 0.40),
            Heard::Lift => (&mut clips.lift, 0.35),
            Heard::Choose => (&mut clips.choose, 0.16),
            Heard::Sow => (&mut clips.sow, 0.35),
            Heard::Spray => (&mut clips.spray, 0.4),
            Heard::Snip => (&mut clips.snip, 0.4),
            Heard::Harvest => (&mut clips.harvest, 0.45),
            Heard::Lamp => (&mut clips.lamp, 0.40),
            Heard::Light => (&mut clips.light, 0.5),
            Heard::PutOut => (&mut clips.put_out, 0.4),
            Heard::Refuse => (&mut clips.refuse, 0.30),
            Heard::Bell => (&mut clips.bell, 0.45),
            Heard::Open => (&mut clips.open, 0.55),
            Heard::Sit => (&mut clips.sit, 0.45),
            Heard::Till => (&mut clips.till, 0.40),
            Heard::Step(Floor::Boards) => (&mut clips.boards, 0.42),
            Heard::Step(Floor::Tiles) => (&mut clips.tiles, 0.42),
            Heard::Step(Floor::Grass) => (&mut clips.grass, 0.5),
            Heard::Step(Floor::Rug) => (&mut clips.rug, 0.36),
        };
        // No two are quite as loud, or as high.
        let (more, fast) = (0.75 + dice.roll() * 0.35, 0.94 + dice.roll() * 0.12);
        once(takes.next(dice), loud * more * near * effects, fast);
    }
    for left in &mut clips.drops {
        *left -= dt;
    }
    while let Some(i) = clips.drops.iter().position(|left| *left <= 0.0) {
        clips.drops.swap_remove(i);
        once(clips.drop.next(dice), 0.16 * effects, 0.85 + dice.roll() * 0.3);
    }
    let now = game.play.weather();
    // (Birds wait under the leaves until the rain is over.)
    let wet = now.strong > 0.2 && matches!(now.kind, Weather::Rain | Weather::Storm | Weather::Snow);
    if now.kind == Weather::Storm && now.strong > 0.5 {
        clips.calm -= dt;
        if clips.calm <= 0.0 {
            clips.calm = 9.0 + dice.roll() * 16.0;
            once(clips.thunder.next(dice), (0.3 + dice.roll() * 0.3) * nature * if covered { 0.6 } else { 1.0 }, 0.85 + dice.roll() * 0.25);
        }
    }
    clips.quiet -= dt;
    if clips.quiet <= 0.0 {
        clips.quiet = 7.0 + dice.roll() * 14.0;
        if (6.0..19.0).contains(&game.play.hour()) && !wet {
            once(clips.bird.next(dice), (0.14 + dice.roll() * 0.14) * nature, 0.96 + dice.roll() * 0.08);
        }
    }
}

/// Plays while the film does, and stops with it. (Elsewhere there is `music.rs`.)
fn score(mut commands: Commands, game: Res<Game>, clips: Res<Clips>, mut on: Query<(Entity, Option<&mut AudioSink>), With<Tune>>) {
    if let Some(film) = &game.film {
        let loud = 0.6 * game.shared.volume * game.settings.music.sqrt();
        for sink in on.iter_mut().filter_map(|t| t.1) {
            sink.into_inner().set_volume(Volume::Linear(loud * film.loud()));
        }
        if on.is_empty() {
            commands.spawn((Tune, AudioPlayer(clips.tune.clone()), PlaybackSettings::ONCE.with_volume(Volume::Linear(loud))));
        }
    } else {
        for (e, _) in &on {
            commands.entity(e).despawn();
        }
    }
}

/// What was chosen in the menu is opened, and what there is is shown there.
fn device(mut game: ResMut<Game>, mut speaker: ResMut<Speaker>, mut open: Local<bool>) {
    // (Asked for whenever the page is opened: something may have been plugged in.)
    let now = game.paused && game.page == Page::Sound;
    if now && !std::mem::replace(&mut *open, now) {
        speaker.look();
    }
    *open = now;
    if !speaker.all.is_empty() && game.speakers != speaker.all {
        game.speakers = speaker.all.clone();
    }
    if speaker.chosen != game.shared.speaker {
        speaker.chosen = game.shared.speaker.clone();
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, make).add_systems(Update, (device, sing, score).after(Rules));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pouring_has_no_edges() {
        const FRAME: f32 = 1.0 / 60.0;
        let (mut up, mut last) = (0.0, 0.0);
        // Tipped for a second, and set upright again.
        for i in 0..150 {
            up = swell(up, i < 60, FRAME);
            let now = eased(up);
            assert!((now - last).abs() < 0.05, "{i}: {last} {now}");
            last = now;
            assert!(i != 59 || now == 1.0);
        }
        assert_eq!(last, 0.0);
    }

    #[test]
    fn made_sounds_begin_and_end_in_silence_and_do_not_clip() {
        for (name, s) in [("bell", bell()), ("chime", chime(false)), ("urgent", chime(true)), ("blip", blip()), ("sizzle", sizzle(40)), ("ping", ping()), ("rake", rake(60)), ("buzz", buzz(80)), ("wipe", wipe(90)), ("thunder", thunder(50)), ("till", till()), ("tear", tear(5))] {
            let most = s.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
            assert!(most > 0.1 && most < 1.0, "{name}: {most}");
            assert!(s[0].abs() < 0.02 && s[s.len() - 1].abs() < 0.01, "{name}");
        }
        // (What goes on does not begin in silence, but it does not clip either.)
        for (name, s) in [("rain", rain(71)), ("wind", wind(72))] {
            let most = s.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
            assert!(most > 0.1 && most < 1.0, "{name}: {most}");
        }
        assert!(from_afar(0.0) == 1.0 && from_afar(4.0) < 0.5 && from_afar(20.0) == 0.0);
    }

    /// The doorbell rings on, and a notification is over at once.
    #[test]
    fn nobody_takes_a_notification_for_the_doorbell() {
        let loud = |s: &[f32], from: f32| s.iter().skip((from * RATE as f32) as usize).fold(0.0_f32, |m, x| m.max(x.abs()));
        for urgent in [false, true] {
            let s = chime(urgent);
            assert!(loud(&s, 0.3) < 0.02 * loud(&s, 0.0) && loud(&bell(), 0.6) > 0.2, "{urgent}");
        }
    }

    #[test]
    fn no_take_comes_twice_in_a_row() {
        let mut dice = Dice::new(3);
        let mut last = 0;
        let mut seen = [false; 6];
        for _ in 0..200 {
            let next = another(last, 6, dice.roll());
            assert!(next != last && next < 6);
            (last, seen[next]) = (next, true);
        }
        assert!(seen.iter().all(|s| *s) && another(0, 1, 0.9) == 0);
    }
}
