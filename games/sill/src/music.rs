//! Quiet music for behind the plants: three slow pieces made while the game runs, and whatever the
//! player puts into the folder for music. Made and read on a thread of its own; nothing waits for it.

use crate::{
    files,
    game::{Game, Rules},
    sound::wav,
};
use bevy::{audio::Volume, prelude::*};
use oz_sound::tone::{Tape, hertz, pluck, swell};
use std::{
    f32::consts::TAU,
    fs,
    io::Cursor,
    sync::{Mutex, mpsc::{Receiver, channel}},
};

/// The folder in the player's own, where their music goes, and what is read from it.
const FOLDER: &str = "music";
const KINDS: [&str; 2] = ["mp3", "wav"];
/// As many of them as the list in the menu can hold, and no larger than this, in bytes.
const MOST_OWN: usize = 8;
const LARGEST: u64 = 80_000_000;

/// Seconds without any between two pieces, and how long it takes to swell or to die away.
const REST: f32 = 8.0;
const FADE: f32 = 2.5;
/// How loud it is with every slider at its end.
const LOUD: f32 = 0.8;

/// A piece: chords that go round slowly, broken into single notes, with a tune over them now and then.
struct Piece {
    name: &'static str,
    /// Seconds from one beat to the next.
    beat: f32,
    /// The notes of each chord, from the bass up. (69 is the A everyone tunes to.)
    chords: &'static [[f32; 5]],
    /// What the tune is made of.
    scale: &'static [f32],
    /// How many times the chords go round.
    rounds: usize,
    seed: u32,
    voice: Voice,
}

/// What the single notes are played on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Voice {
    /// Felt over the strings of a piano.
    Felt,
    /// Small tongues of metal.
    Tongues,
    /// Strings of nylon.
    Nylon,
}

const PIECES: [Piece; 3] = [
    Piece {
        name: "FIRST LIGHT",
        beat: 0.92,
        chords: &[[41.0, 57.0, 60.0, 64.0, 67.0], [45.0, 55.0, 60.0, 64.0, 67.0], [38.0, 53.0, 57.0, 60.0, 64.0], [46.0, 53.0, 57.0, 60.0, 62.0], [41.0, 57.0, 60.0, 64.0, 65.0], [43.0, 58.0, 62.0, 65.0, 69.0], [46.0, 57.0, 62.0, 65.0, 69.0], [36.0, 55.0, 58.0, 62.0, 65.0]],
        scale: &[65.0, 67.0, 69.0, 72.0, 74.0, 77.0, 79.0],
        rounds: 3,
        seed: 11,
        voice: Voice::Felt,
    },
    Piece {
        name: "RAIN ON THE GLASS",
        beat: 0.78,
        chords: &[[38.0, 57.0, 61.0, 64.0, 66.0], [47.0, 57.0, 62.0, 64.0, 66.0], [43.0, 55.0, 59.0, 62.0, 66.0], [45.0, 55.0, 59.0, 62.0, 64.0]],
        scale: &[66.0, 69.0, 71.0, 74.0, 76.0, 78.0, 81.0],
        rounds: 6,
        seed: 29,
        voice: Voice::Tongues,
    },
    Piece {
        name: "THE LONG AFTERNOON",
        beat: 1.02,
        chords: &[[43.0, 55.0, 59.0, 62.0, 66.0], [40.0, 55.0, 59.0, 62.0, 67.0], [36.0, 55.0, 60.0, 64.0, 66.0], [38.0, 54.0, 57.0, 60.0, 64.0], [47.0, 54.0, 57.0, 62.0, 66.0], [48.0, 55.0, 59.0, 64.0, 67.0], [45.0, 55.0, 60.0, 64.0, 67.0], [38.0, 55.0, 57.0, 60.0, 62.0]],
        scale: &[62.0, 64.0, 67.0, 69.0, 71.0, 74.0, 76.0],
        rounds: 3,
        seed: 47,
        voice: Voice::Nylon,
    },
];
const BEATS: usize = 4;
/// Seconds that the last notes take to die away.
const TAIL: f32 = 7.0;

/// What is heard on the left and on the right.
struct Pair([Tape; 2]);

impl Pair {
    /// One sound, `side` from -1, left, to 1, right.
    fn put(&mut self, at: f32, long: f32, side: f32, f: impl Fn(f32) -> f32) {
        let turn = (side * 0.7 + 1.0) * TAU / 8.0;
        for (tape, loud) in self.0.iter_mut().zip([turn.cos(), turn.sin()]) {
            tape.put(at, long, |t, _| f(t) * loud);
        }
    }

    fn note(&mut self, voice: Voice, at: f32, note: f32, side: f32, loud: f32) {
        let hz = hertz(note);
        let part = move |t: f32, times: f32| (t * hz * times * TAU).sin();
        // High notes are gone sooner than low ones.
        let rings = (330.0 / hz).powf(0.45);
        match voice {
            Voice::Felt => self.put(at, 5.0, side, |t| loud * (pluck(t, 0.012, 0.85 * rings) * (part(t, 1.0) + 0.3 * part(t, 1.001)) + 0.22 * pluck(t, 0.008, 0.35 * rings) * part(t, 2.002) + 0.06 * pluck(t, 0.005, 0.15) * part(t, 3.01))),
            Voice::Tongues => self.put(at, 5.0, side, |t| loud * (pluck(t, 0.006, 0.9 * rings) * part(t, 1.0) + 0.16 * pluck(t, 0.004, 0.3) * part(t, 2.76) + 0.05 * pluck(t, 0.003, 0.08) * part(t, 5.4))),
            Voice::Nylon => self.put(at, 4.0, side, |t| loud * (pluck(t, 0.005, 0.55 * rings) * part(t, 1.0) + 0.4 * pluck(t, 0.004, 0.32 * rings) * part(t, 2.0) + 0.18 * pluck(t, 0.003, 0.18 * rings) * part(t, 3.0) + 0.07 * pluck(t, 0.003, 0.1) * part(t, 4.0))),
        }
    }

    /// A breath of sound under a whole chord.
    fn pad(&mut self, at: f32, long: f32, note: f32, side: f32, loud: f32) {
        let hz = hertz(note);
        self.put(at, long, side, |t| {
            let sway = 1.0 + 0.12 * (t * 0.31 * TAU).sin();
            // (Two that are not quite in tune, for warmth.)
            loud * sway * swell(t, long, long * 0.38, long * 0.42) * ((t * hz * TAU).sin() + 0.8 * (t * hz * 1.0035 * TAU).sin() + 0.18 * (t * hz * 2.001 * TAU).sin())
        });
    }
}

/// Which note of the chord follows which, in eighths; none is a rest.
const FIGURES: [[Option<usize>; BEATS * 2]; 3] = [
    [Some(1), None, Some(2), Some(3), None, Some(4), None, Some(2)],
    [Some(1), Some(3), None, Some(4), None, Some(3), Some(2), None],
    [None, Some(2), Some(4), None, Some(3), None, Some(1), None],
];

/// Two sides, one sample of each after the other.
fn compose(piece: &Piece) -> Vec<f32> {
    let bar = piece.beat * BEATS as f32;
    let bars = piece.chords.len() * piece.rounds;
    let long = bar * bars as f32 + TAIL;
    let mut out = Pair([Tape::new(long, piece.seed), Tape::new(long, piece.seed + 1)]);
    let mut dice = oz_sound::tone::Dice::new(piece.seed);
    // The tune: a few steps that come back, so that it is one.
    let mut at = piece.scale.len() / 2;
    let phrase: Vec<(f32, usize)> = [0.0, 1.5, 2.0, 4.0, 5.5, 6.0].into_iter().map(|beat| {
        at = (at as i32 + dice.range(-1.9, 2.0).round() as i32).clamp(0, piece.scale.len() as i32 - 1) as usize;
        (beat, at)
    }).collect();
    for b in 0..bars {
        let (round, from) = (b / piece.chords.len(), b as f32 * bar);
        let chord = piece.chords[b % piece.chords.len()];
        for (i, note) in chord.iter().enumerate().skip(1) {
            out.pad(from - 0.3, bar * 1.45, *note, i as f32 * 0.5 - 1.2, 0.020);
        }
        out.pad(from, bar * 1.15, chord[0], 0.0, 0.05);
        // It begins and ends with the chords alone.
        let last = b + 1 == bars;
        if b > 0 && !last {
            for (i, which) in FIGURES[(b + round) % FIGURES.len()].iter().enumerate() {
                let Some(which) = which else { continue };
                // (Nobody plays like a clock.)
                let late = dice.range(0.0, 0.028);
                out.note(piece.voice, from + i as f32 * piece.beat * 0.5 + late, chord[*which], dice.range(-0.5, 0.3), 0.055 * dice.range(0.7, 1.0));
            }
        }
        // Every other pair of bars sings, once the first round is over.
        if round > 0 && b % 4 == 0 && b + 2 < bars {
            for (beat, step) in &phrase {
                // The tune bends to the chord it is over.
                let wanted = piece.scale[(step + round) % piece.scale.len()];
                let over = piece.chords[(b + (*beat as usize) / BEATS) % piece.chords.len()];
                let clash = over[1..].iter().any(|n| ((n - wanted).rem_euclid(12.0) - 6.0).abs() == 5.0);
                let note = if clash { over[3] + 12.0 } else { wanted };
                out.note(piece.voice, from + beat * piece.beat + dice.range(0.0, 0.03), note, 0.35, 0.085 * dice.range(0.8, 1.0));
            }
        }
    }
    let mut sides = out.0.map(|mut tape| {
        tape.low(3_800.0).room(2.6, 0.16);
        tape.s
    });
    let most = sides.iter().flatten().fold(1e-6_f32, |m, x| m.max(x.abs()));
    const PEAK: f32 = 0.7;
    let n = sides[0].len();
    let ends = (TAIL * 0.4 * oz_sound::tone::RATE as f32) as usize;
    for side in &mut sides {
        for (i, x) in side.iter_mut().enumerate() {
            *x *= PEAK / most * ((n - 1 - i) as f32 / ends as f32).min(1.0);
        }
    }
    sides[0].iter().zip(&sides[1]).flat_map(|(l, r)| [*l, *r]).collect()
}

/// Something to play.
struct Song {
    name: String,
    own: bool,
    clip: Handle<AudioSource>,
}

/// What is ready so far, and what is on its way.
#[derive(Resource)]
struct Songs {
    all: Vec<Song>,
    coming: Mutex<Receiver<(String, bool, AudioSource)>>,
    last: Option<String>,
    /// Seconds until the next one, and how far the one that plays has swelled.
    rest: f32,
    up: f32,
}

/// The one that plays, by its name.
#[derive(Component)]
struct Plays(String);

/// The player's own music. What cannot be played is left out.
fn own() -> Vec<(String, AudioSource)> {
    let Some(dir) = files::folder().map(|dir| dir.join(FOLDER)) else { return Vec::new() };
    // (So that it is there to be found.)
    let _ = fs::create_dir_all(&dir);
    let Ok(all) = fs::read_dir(&dir) else { return Vec::new() };
    let mut paths: Vec<_> = all.flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| KINDS.contains(&e.to_ascii_lowercase().as_str()))).collect();
    paths.sort();
    let read = |path: &std::path::PathBuf| {
        let bytes = fs::metadata(path).ok().filter(|m| m.is_file() && m.len() <= LARGEST).and_then(|_| fs::read(path).ok())?;
        // Bevy would stop the game over a file that it cannot read, so it is tried here first.
        if let Err(e) = rodio::Decoder::new(Cursor::new(bytes.clone())) {
            warn!("{} cannot be played: {e}", path.display());
            return None;
        }
        let name = files::tidy(path.file_stem()?.to_str().unwrap_or("MY MUSIC"), NAME);
        Some((if name.is_empty() { "MY MUSIC".into() } else { name }, AudioSource { bytes: bytes.into() }))
    };
    paths.iter().filter_map(read).take(MOST_OWN).collect()
}
/// Letters of a name that the list in the menu has room for.
const NAME: usize = 22;

fn begin(mut commands: Commands) {
    let (send, coming) = channel();
    let work = move || {
        for (name, clip) in own() {
            if send.send((name, true, clip)).is_err() {
                return;
            }
        }
        for piece in &PIECES {
            // (Nobody listens any more: the game was left.)
            if send.send((piece.name.into(), false, wav(&compose(piece), 2))).is_err() {
                return;
            }
        }
    };
    if let Err(e) = std::thread::Builder::new().name("music".into()).spawn(work) {
        warn!("no music: {e}");
    }
    commands.insert_resource(Songs { all: Vec::new(), coming: Mutex::new(coming), last: None, rest: 1.0, up: 0.0 });
}

/// What comes after `last`. Asked for by name, always that one; else the player's own in turn if there
/// are any, or else the game's.
fn next<'a>(names: &[(&'a str, bool)], chosen: &str, last: Option<&str>) -> Option<&'a str> {
    if let Some(found) = names.iter().find(|n| n.0 == chosen) {
        return Some(found.0);
    }
    let own = names.iter().any(|n| n.1);
    let turn: Vec<&str> = names.iter().filter(|n| n.1 == own).map(|n| n.0).collect();
    let at = last.and_then(|l| turn.iter().position(|n| *n == l)).map_or(0, |i| i + 1);
    turn.get(at % turn.len().max(1)).copied()
}

fn play(
    mut commands: Commands,
    time: Res<Time<Real>>,
    windows: Query<&Window>,
    mut game: ResMut<Game>,
    mut songs: ResMut<Songs>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut on: Query<(Entity, &Plays, Option<&mut AudioSink>)>,
) {
    let songs = &mut *songs;
    let new: Vec<_> = songs.coming.lock().map(|c| c.try_iter().collect()).unwrap_or_default();
    for (name, own, clip) in new {
        game.songs.push(name.clone());
        songs.all.push(Song { name, own, clip: sources.add(clip) });
    }
    let dt = time.delta_secs().min(0.1);
    let awake = windows.iter().any(|w| w.focused);
    let chosen = game.settings.song.as_str();
    let loud = LOUD * game.shared.volume * game.settings.music;
    if let Some((e, plays, sink)) = on.iter_mut().next() {
        songs.rest = REST;
        // The film has a tune of its own, and another piece may have been chosen.
        let other = songs.all.iter().any(|s| s.name == chosen) && plays.0 != chosen;
        let goes = game.film.is_some() || other;
        songs.up = (songs.up + if goes { -dt } else if awake { dt } else { 0.0 } / FADE).clamp(0.0, 1.0);
        if goes && songs.up == 0.0 {
            commands.entity(e).despawn();
            songs.rest = 0.5;
        } else if let Some(mut sink) = sink {
            // Not while something else is in front, and not for nobody.
            if awake && loud > 0.0 { sink.play() } else { sink.pause() }
            sink.set_volume(Volume::Linear(loud * songs.up * songs.up));
        }
        return;
    }
    if game.film.is_some() || !awake || loud <= 0.0 {
        return;
    }
    songs.rest -= dt;
    if songs.rest > 0.0 {
        return;
    }
    let names: Vec<_> = songs.all.iter().map(|s| (s.name.as_str(), s.own)).collect();
    if let Some(song) = next(&names, chosen, songs.last.as_deref()).and_then(|name| songs.all.iter().find(|s| s.name == name)) {
        commands.spawn((Plays(song.name.clone()), AudioPlayer(song.clip.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.0))));
        (songs.last, songs.up) = (Some(song.name.clone()), 0.0);
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, begin).add_systems(Update, play.after(Rules));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_is_calm_from_beginning_to_end() {
        for piece in &PIECES {
            let all = compose(piece);
            let seconds = all.len() as f32 / 2.0 / oz_sound::tone::RATE as f32;
            assert!((60.0..150.0).contains(&seconds), "{}: {seconds} s", piece.name);
            assert!(all.iter().all(|x| x.is_finite() && x.abs() <= 0.701));
            // Silent at both ends, and never a click: no leap from one moment to the next.
            assert!(all[..2].iter().chain(&all[all.len() - 2..]).all(|x| x.abs() < 0.01), "{}", piece.name);
            let leap = all.windows(3).map(|w| (w[2] - w[0]).abs()).fold(0.0, f32::max);
            assert!(leap < 0.2, "{}: {leap}", piece.name);
            // Loud enough to be heard, and nowhere much louder than elsewhere.
            let each: Vec<f32> = all.chunks(64_000 * 5).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()).collect();
            let middle = &each[2..each.len() - 3];
            let (least, most) = middle.iter().fold((f32::MAX, 0.0_f32), |(a, b), x| (a.min(*x), b.max(*x)));
            assert!(least > 0.03 && most / least < 3.0, "{}: {least} to {most}", piece.name);
            // Not just as loud on both sides everywhere: it has some width.
            assert!(all.chunks(2).any(|c| (c[0] - c[1]).abs() > 0.05));
        }
    }

    /// Writes the pieces as files, to be listened to: `SILL_MUSIC=folder cargo test -p sill --lib written -- --ignored`.
    #[test]
    #[ignore]
    fn written() {
        let dir = std::path::PathBuf::from(std::env::var_os("SILL_MUSIC").expect("SILL_MUSIC: a folder"));
        for piece in &PIECES {
            fs::write(dir.join(format!("{}.wav", piece.name)), &wav(&compose(piece), 2).bytes).expect("written");
        }
    }

    #[test]
    fn they_take_turns_and_the_players_own_come_first() {
        let game = [("A", false), ("B", false)];
        assert_eq!([next(&game, "", None), next(&game, "", Some("A")), next(&game, "", Some("B"))], [Some("A"), Some("B"), Some("A")]);
        assert_eq!(next(&game, "B", Some("B")), Some("B"));
        let mixed = [("MINE", true), ("A", false)];
        assert_eq!([next(&mixed, "", None), next(&mixed, "", Some("A")), next(&mixed, "A", None), next(&mixed, "GONE", None)], [Some("MINE"), Some("MINE"), Some("A"), Some("MINE")]);
        assert_eq!(next(&[], "", None), None);
    }

    #[test]
    fn the_players_music_is_read_and_what_is_none_is_left_out() {
        let dir = files::folder().expect("a folder").join(FOLDER);
        fs::create_dir_all(&dir).expect("it");
        let tone = wav(&vec![0.1; 6_400], 2);
        fs::write(dir.join("My Song.WAV"), &tone.bytes).expect("written");
        fs::write(dir.join("broken.mp3"), b"this is no music").expect("written");
        fs::write(dir.join("notes.txt"), b"neither is this").expect("written");
        assert_eq!(own().into_iter().map(|o| o.0).collect::<Vec<_>>(), ["MY SONG"]);
    }
}
