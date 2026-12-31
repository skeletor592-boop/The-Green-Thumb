//! Everything heard. The sounds of the house are recordings that anybody may use for anything:
//! `sounds/SOURCES.md` says whose they are. The tune under the film is made when the game starts.

use crate::{game::{Game, Rules}, play::{Floor, Heard, Pours}, shape::Dice};
use bevy::{audio::Volume, prelude::*};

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
    lamp: Takes,
    refuse: Takes,
    boards: Takes,
    tiles: Takes,
    rug: Takes,
    drop: Takes,
    bird: Takes,
    tune: Handle<AudioSource>,
    /// Until the next bird, in seconds.
    quiet: f32,
    /// Seconds until the last drops fall from a can that is no longer tipped.
    drops: Vec<f32>,
    dice: Dice,
}

/// The tune under the film.
#[derive(Component)]
struct Tune;

/// A sound that goes on for ever, and is only turned up and down.
#[derive(Component)]
struct Goes {
    with: Pours,
    loud: f32,
    /// How far it has swelled, 0 to 1.
    up: f32,
}

/// One step of swelling or dying away.
fn swell(up: f32, wanted: bool, dt: f32) -> f32 {
    (up + if wanted { dt / SWELL } else { -dt / DIE_AWAY }).clamp(0.0, 1.0)
}

/// Slow at both ends, so that neither is heard as an edge.
fn eased(up: f32) -> f32 {
    up * up * (3.0 - 2.0 * up)
}

fn wav(samples: &[f32]) -> AudioSource {
    let size = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    // Sixteen bytes about the format: plain samples, one side.
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    out.extend((RATE as u32).to_le_bytes());
    out.extend((RATE as u32 * 2).to_le_bytes());
    out.extend(2_u16.to_le_bytes());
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
        lamp: takes!(sources, "lamp"),
        refuse: takes!(sources, "refuse"),
        boards: takes!(sources, "boards1", "boards2", "boards3", "boards4", "boards5", "boards6"),
        tiles: takes!(sources, "tiles1", "tiles2", "tiles3", "tiles4", "tiles5", "tiles6"),
        rug: takes!(sources, "rug1", "rug2", "rug3", "rug4", "rug5", "rug6"),
        drop: takes!(sources, "drop1", "drop2", "drop3"),
        bird: takes!(sources, "bird1", "bird2", "bird3", "bird4", "bird5"),
        tune: sources.add(wav(&tune())),
        quiet: 3.0,
        drops: Vec::new(),
        dice: Dice::new(77),
    };
    commands.insert_resource(clips);
    let endless = [(Pours::Water, takes!(sources, "water"), 0.55), (Pours::Tap, takes!(sources, "tap"), 0.6), (Pours::Soil, takes!(sources, "soil"), 0.5), (Pours::Nothing, takes!(sources, "air"), 0.16)];
    for (with, clip, loud) in endless {
        commands.spawn((Goes { with, loud, up: 0.0 }, AudioPlayer(clip.all[0].clone()), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0))));
    }
}

fn sing(mut commands: Commands, time: Res<Time>, windows: Query<&Window>, game: Res<Game>, mut clips: ResMut<Clips>, mut on: Query<(&mut Goes, &mut AudioSink)>) {
    let clips = &mut *clips;
    // Not while something else is in front.
    let awake = !game.paused && windows.iter().any(|w| w.focused);
    let master = game.shared.volume;
    let (effects, nature) = (master * game.settings.effects, master * game.settings.nature);
    let dt = time.delta_secs();
    for (mut goes, mut sink) in &mut on {
        let air = goes.with == Pours::Nothing;
        let wanted = awake && (air || goes.with == game.play.pours);
        let was = goes.up;
        goes.up = swell(was, wanted, dt);
        // A can that has been tipped a while drips when it is set upright.
        const TIPPED: f32 = 0.6;
        if goes.with == Pours::Water && awake && !wanted && was > TIPPED && goes.up <= TIPPED {
            clips.drops = vec![0.25 + clips.dice.roll() * 0.15, 0.7 + clips.dice.roll() * 0.4];
        }
        sink.set_volume(Volume::Linear(eased(goes.up) * goes.loud * if air { nature } else { effects }));
    }
    if !awake {
        clips.drops.clear();
        return;
    }
    let mut once = |clip: Handle<AudioSource>, loud: f32, fast: f32| {
        commands.spawn((AudioPlayer(clip), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(loud)).with_speed(fast)));
    };
    let dice = &mut clips.dice;
    for heard in &game.play.heard {
        let (takes, loud) = match heard {
            Heard::Thud => (&mut clips.set_down, 0.40),
            Heard::Lift => (&mut clips.lift, 0.35),
            Heard::Choose => (&mut clips.choose, 0.16),
            Heard::Sow => (&mut clips.sow, 0.35),
            Heard::Harvest => (&mut clips.harvest, 0.45),
            Heard::Lamp => (&mut clips.lamp, 0.40),
            Heard::Refuse => (&mut clips.refuse, 0.30),
            Heard::Step(Floor::Boards) => (&mut clips.boards, 0.42),
            Heard::Step(Floor::Tiles) => (&mut clips.tiles, 0.42),
            Heard::Step(Floor::Rug) => (&mut clips.rug, 0.36),
        };
        // No two are quite as loud, or as high.
        let (more, fast) = (0.75 + dice.roll() * 0.35, 0.94 + dice.roll() * 0.12);
        once(takes.next(dice), loud * more * effects, fast);
    }
    for left in &mut clips.drops {
        *left -= dt;
    }
    while let Some(i) = clips.drops.iter().position(|left| *left <= 0.0) {
        clips.drops.swap_remove(i);
        once(clips.drop.next(dice), 0.16 * effects, 0.85 + dice.roll() * 0.3);
    }
    clips.quiet -= dt;
    if clips.quiet <= 0.0 {
        clips.quiet = 7.0 + dice.roll() * 14.0;
        if (6.0..19.0).contains(&game.play.hour()) {
            once(clips.bird.next(dice), (0.14 + dice.roll() * 0.14) * nature, 0.96 + dice.roll() * 0.08);
        }
    }
}

/// Plays while the film does, and stops with it.
fn score(mut commands: Commands, game: Res<Game>, clips: Res<Clips>, on: Query<Entity, With<Tune>>) {
    if game.film.is_some() {
        if on.is_empty() {
            commands.spawn((Tune, AudioPlayer(clips.tune.clone()), PlaybackSettings::ONCE.with_volume(Volume::Linear(0.6 * game.shared.volume))));
        }
    } else {
        for e in &on {
            commands.entity(e).despawn();
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, make).add_systems(Update, (sing, score).after(Rules));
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
