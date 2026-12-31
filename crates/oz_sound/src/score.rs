//! Music that is played as the game runs. A [`Piece`] says who plays, what they play, and how
//! much has to be going on before they come in; a [`Deck`] plays it, a little differently every
//! time, as notes for the [`crate::mixer`].

use crate::{band::Instrument, tone::Dice};

/// What a player does.
pub enum Plays {
    /// Holds this many notes of the chord, bar after bar.
    Pad(u8),
    /// One low note held under everything: which step of the scale.
    Under(i8),
    /// A bar of steps: 0 to 7 is a note of the chord from the bottom up, `-` holds, `.` rests.
    Turn(&'static str),
    /// A tune in steps of the scale, over this many bars. `'` is up and `,` down an octave.
    Tune(&'static str, u32),
    /// Now and then, a note of the scale, with nobody asking: how likely each beat.
    Stray(f32),
    /// A bar of blows: `X` hard, `x` soft, `o` hardly.
    Beat(&'static str),
    /// Once every so many bars, one note of the scale.
    Toll(u32, i8),
    /// Backwards, so that it arrives on the first beat of every so many bars.
    Into(u32),
}

/// One player's part in a [`Piece`]. Begin with [`play`] and say what is out of the ordinary.
pub struct Line {
    pub who: Instrument,
    /// How much has to be going on: it comes in at the first and is gone after the second.
    pub intensity: (f32, f32),
    pub gain: f32,
    pub pan: f32,
    pub octave: i8,
    /// Which stretches of eight bars it plays in, going round (`x.xx`); empty is all of them.
    pub when: &'static str,
    pub plays: Plays,
}

pub struct Piece {
    pub name: &'static str,
    /// Beats a minute.
    pub beat: f32,
    /// Beats in a bar.
    pub bar: u32,
    /// The note everything stands on (69 is the A everyone tunes to).
    pub root: i8,
    /// How far above the root each step of its scale is.
    pub mode: [i8; 7],
    /// One to a bar: how far above the root, and what is on it.
    pub chords: &'static [(i8, &'static [i8])],
    pub lines: &'static [Line],
    /// Begins at once, over whatever was there.
    pub sudden: bool,
}

/// Scales: how far each step is above the root.
pub const MINOR: [i8; 7] = [0, 2, 3, 5, 7, 8, 10];
pub const HARMONIC: [i8; 7] = [0, 2, 3, 5, 7, 8, 11];
pub const PHRYGIAN: [i8; 7] = [0, 1, 3, 5, 7, 8, 10];
pub const DORIAN: [i8; 7] = [0, 2, 3, 5, 7, 9, 10];
pub const LOCRIAN: [i8; 7] = [0, 1, 3, 5, 6, 8, 10];
pub const HUNGARIAN: [i8; 7] = [0, 2, 3, 6, 7, 8, 11];

/// Chords: the notes on top of a root, from the bottom up.
pub const MINOR_CHORD: &[i8] = &[0, 3, 7, 12];
pub const MAJOR_CHORD: &[i8] = &[0, 4, 7, 12];
pub const DIMINISHED: &[i8] = &[0, 3, 6, 9];
pub const SUSPENDED: &[i8] = &[0, 5, 7, 12];
pub const SECOND: &[i8] = &[0, 2, 7, 14];
pub const SEVENTH: &[i8] = &[0, 4, 7, 10];
pub const MINOR_NINTH: &[i8] = &[0, 3, 10, 14];
pub const MINOR_MAJOR_SEVENTH: &[i8] = &[0, 3, 7, 11];
pub const FLAT_SECOND: &[i8] = &[0, 1, 7, 13];
pub const FIFTH: &[i8] = &[0, 7, 12, 19];
pub const CLUSTER: &[i8] = &[0, 1, 6, 7];

/// Above any [`crate::mixer::Command::Intensity`]: for lines that never stop.
const ALWAYS: f32 = f32::MAX;

/// A line for `who`, in the middle, in the octave of the root, all the way through.
pub const fn play(who: Instrument, plays: Plays) -> Line {
    Line { who, intensity: (0.0, ALWAYS), gain: 0.2, pan: 0.0, octave: 0, when: "", plays }
}

impl Line {
    /// How loud; most are between 0.1 and 0.5.
    pub const fn gain(mut self, gain: f32) -> Self {
        self.gain = gain;
        self
    }
    /// -1 is the left ear, 1 the right.
    pub const fn pan(mut self, pan: f32) -> Self {
        self.pan = pan;
        self
    }
    pub const fn octave(mut self, octave: i8) -> Self {
        self.octave = octave;
        self
    }
    /// Which stretches of eight bars it plays in, going round: `x.xx` rests in the second.
    pub const fn when(mut self, when: &'static str) -> Self {
        self.when = when;
        self
    }
    /// Comes in once this much is going on.
    pub const fn from(mut self, intensity: f32) -> Self {
        self.intensity.0 = intensity;
        self
    }
    /// Goes quiet above this.
    pub const fn until(mut self, intensity: f32) -> Self {
        self.intensity.1 = intensity;
        self
    }
}

/// A piece in four at sixty beats a minute with nobody in it yet, to build others on.
pub const EMPTY: Piece = Piece { name: "", beat: 60.0, bar: 4, root: 38, mode: MINOR, chords: &[(0, MINOR_CHORD)], lines: &[], sudden: false };

/// A note about to be played.
pub struct Note {
    pub who: Instrument,
    pub note: f32,
    pub gain: f32,
    pub pan: f32,
    pub hold: f32,
    pub wait: f32,
    pub line: usize,
}

/// A step of a tune: where it falls and how long it lasts, in steps, and how far above the root.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stepped {
    at: u32,
    long: u32,
    up: f32,
}

/// Reads a [`Plays::Tune`]; also gives how many steps it has.
pub fn read_tune(tune: &str, mode: &[i8; 7]) -> (Vec<Stepped>, u32) {
    let mut out: Vec<Stepped> = Vec::new();
    let mut n = 0;
    let mut held = false;
    for word in tune.split_whitespace().filter(|w| *w != "|") {
        match word {
            "-" => if held && let Some(last) = out.last_mut() {
                last.long += 1;
            },
            "." => held = false,
            _ => {
                let mut up = 0.0;
                let mut step = 0;
                for c in word.chars() {
                    match c {
                        'b' => up -= 1.0,
                        '#' => up += 1.0,
                        '\'' => up += 12.0,
                        ',' => up -= 12.0,
                        c => step = c.to_digit(10).expect("a step of the scale") as usize - 1,
                    }
                }
                // A flat is only a flat if the scale has not made it one already.
                if word.starts_with('b') && matches!((step, mode[step]), (1, 1) | (2, 3) | (5, 8) | (6, 10)) {
                    up += 1.0;
                }
                out.push(Stepped { at: n, long: 1, up: up + f32::from(mode[step]) });
                held = true;
            }
        }
        n += 1;
    }
    (out, n)
}

/// A piece being played.
pub struct Deck {
    pub piece: &'static Piece,
    pub id: u32,
    pub ending: bool,
    pub gain: f32,
    /// How loud each line is, now.
    pub lines: Vec<f32>,
    tunes: Vec<(Vec<Stepped>, u32)>,
    dice: Dice,
    wait: f32,
    /// How far through it is, in beats.
    beat: f64,
}

impl Deck {
    pub fn new(piece: &'static Piece, seed: u32, id: u32, wait: f32) -> Self {
        let tunes = piece.lines.iter().map(|l| if let Plays::Tune(t, _) = l.plays { read_tune(t, &piece.mode) } else { (Vec::new(), 1) }).collect();
        Self { piece, id, ending: false, gain: 1.0, lines: vec![0.0; piece.lines.len()], tunes, dice: Dice::new(seed ^ id), wait, beat: 0.0 }
    }

    /// Goes on by this many seconds, and says what is to be played in them.
    pub fn step(&mut self, secs: f32, intensity: f32, out: &mut Vec<Note>) {
        for (now, l) in self.lines.iter_mut().zip(self.piece.lines) {
            let want = if l.intensity.0 <= 0.0 { 1.0 } else { ((intensity - l.intensity.0) / 0.25 + 1.0).clamp(0.0, 1.0) } * ((l.intensity.1 - intensity) / 0.25 + 1.0).clamp(0.0, 1.0);
            *now += (want - *now) * (secs * 2.4).min(1.0);
        }
        if self.ending {
            self.gain -= secs / 3.0 * (self.gain + 0.25);
            return;
        }
        if self.wait > 0.0 {
            self.wait -= secs;
            return;
        }
        let p = self.piece;
        let long = 60.0 / p.beat;
        let (from, to) = (self.beat, self.beat + f64::from(secs / long));
        self.beat = to;
        let bar_long = p.bar as f32 * long;
        // Whether a step falls in this block, and how soon; everyone is a little late, or early.
        let falls = |at: f64| (at >= from && at < to).then_some((at - from) as f32 * long);
        let bar = (from / f64::from(p.bar)) as u32;
        for (n, l) in p.lines.iter().enumerate() {
            if self.lines[n] < 0.01 && l.intensity.0 > 0.0 {
                continue;
            }
            for bar in [bar, bar + 1] {
                let start = f64::from(bar * p.bar);
                if start >= to {
                    continue;
                }
                let turn = bar / 8;
                let here = |b: u32| l.when.is_empty() || l.when.as_bytes()[(b / 8) as usize % l.when.len()] == b'x';
                let chord = p.chords[bar as usize % p.chords.len()];
                let base = f32::from(p.root) + f32::from(l.octave) * 12.0;
                let d = &mut self.dice;
                let mut play = |d: &mut Dice, wait: f32, up: f32, gain: f32, hold: f32, loose: f32| {
                    out.push(Note { who: l.who, note: base + up, gain: gain * l.gain * d.range(0.86, 1.08), pan: l.pan, hold, wait: wait + d.unit() * loose, line: n });
                };
                let steps = |s: &str| s.split_whitespace().count() as u32;
                match &l.plays {
                    Plays::Pad(many) if here(bar) => if let Some(w) = falls(start) {
                        let same = bar > 0 && bar % 8 != 0 && p.chords[(bar as usize - 1) % p.chords.len()].0 == chord.0;
                        // The same chord again is only leaned on.
                        for (i, up) in chord.1.iter().take(usize::from(*many)).enumerate() {
                            let mut up = f32::from(chord.0 + *up);
                            // Kept near the middle, so that the hands hardly move.
                            if up > 11.0 {
                                up -= 12.0;
                            }
                            play(d, w, up, if same { 0.8 } else { 1.0 } * (1.0 - i as f32 * 0.08), bar_long * 0.98, 0.05);
                        }
                    },
                    Plays::Under(step) if here(bar) => if let Some(w) = falls(start) {
                        play(d, w, f32::from(p.mode[(*step - 1) as usize]), 1.0, bar_long * 1.02, 0.02);
                    },
                    Plays::Turn(s) if here(bar) => {
                        let many = steps(s);
                        let one = f64::from(p.bar) / f64::from(many);
                        for (i, w) in s.split_whitespace().enumerate() {
                            let Some(k) = w.chars().next().and_then(|c| c.to_digit(10)) else { continue };
                            if let Some(wait) = falls(start + one * i as f64) {
                                let tie = s.split_whitespace().skip(i + 1).take_while(|w| *w == "-").count() as f32 + 1.0;
                                let up = f32::from(chord.0 + chord.1[k as usize % chord.1.len()]) + 12.0 * (k / 4) as f32;
                                play(d, wait, up, if i == 0 { 1.12 } else { 0.92 }, tie * one as f32 * long * 0.92, 0.010);
                            }
                        }
                    }
                    Plays::Tune(_, bars) => {
                        let (notes, many) = &self.tunes[n];
                        let one = f64::from(p.bar * bars) / f64::from((*many).max(1));
                        let lap = f64::from(bar / bars * bars * p.bar);
                        for s in notes {
                            let at = lap + one * f64::from(s.at);
                            if at < start || at >= start + f64::from(p.bar) || !here((at / f64::from(p.bar)) as u32) {
                                continue;
                            }
                            if let Some(w) = falls(at) {
                                play(d, w, s.up, 1.0, s.long as f32 * one as f32 * long * 0.97, 0.025);
                            }
                        }
                    }
                    Plays::Stray(odds) => for b in 0..p.bar {
                        if let Some(w) = falls(start + f64::from(b)) && d.unit() < *odds {
                            let up = f32::from(p.mode[(d.unit() * 6.99) as usize]);
                            let pan = l.pan * d.range(0.3, 1.0) * if d.unit() < 0.3 { -1.0 } else { 1.0 };
                            out.push(Note { who: l.who, note: if l.who.playing().tuned { base + up } else { (d.unit() * 3.0).floor() }, gain: l.gain * d.range(0.4, 1.0), pan, hold: 4.0, wait: w + d.unit() * long, line: n });
                        }
                    },
                    Plays::Beat(s) if here(bar) => {
                        let many = steps(s);
                        let one = f64::from(p.bar) / f64::from(many);
                        // The last bar of a stretch says that another is coming.
                        let fill = bar % 8 == 7 && matches!(l.who, Instrument::Taiko | Instrument::Frame);
                        for (i, w) in s.split_whitespace().enumerate() {
                            let Some(wait) = falls(start + one * i as f64) else { continue };
                            let g = match w { "X" => 1.0, "x" => 0.55, "o" => 0.28, _ if fill && i as u32 >= many * 3 / 4 => 0.6, _ => continue };
                            let how = if w == "X" { 0.0 } else { 1.0 + (d.unit() * 2.0).floor() };
                            out.push(Note { who: l.who, note: how, gain: g * l.gain * d.range(0.88, 1.08), pan: l.pan, hold: 9.0, wait: wait + d.unit() * 0.006, line: n });
                        }
                    }
                    Plays::Toll(every, step) if bar % every == 0 && here(bar) => if let Some(w) = falls(start) {
                        play(d, w, f32::from(p.mode[(*step - 1) as usize]), 1.0, bar_long, 0.01);
                    },
                    // It is three seconds long, and has to be over on the beat.
                    Plays::Into(every) if (bar + 1) % every == 0 && here(turn * 8) => if let Some(w) = falls(start + f64::from(p.bar) - f64::from((3.55 / long).min(p.bar as f32))) {
                        play(d, w, 0.0, 1.0, 9.0, 0.0);
                    },
                    _ => {}
                }
            }
        }
    }
}

/// Panics where a piece has a tune that does not fit its bars, is silent, or goes out of reach.
/// For the tests of games that bring their own music.
pub fn check(piece: &'static Piece) {
    let (name, bar) = (piece.name, piece.bar);
    for l in piece.lines {
        if let Plays::Tune(t, bars) = l.plays {
            let (notes, many) = read_tune(t, &piece.mode);
            assert!(!notes.is_empty(), "{name}");
            assert!(many % bars == 0 && many / bars % bar == 0, "{name}: {many} steps in {bars} bars of {bar}: {t}");
        }
        if let Plays::Turn(s) | Plays::Beat(s) = l.plays {
            let n = s.split_whitespace().count() as u32;
            assert!(n.is_multiple_of(bar) || bar % n == 0 || (2 * n).is_multiple_of(bar), "{name}: {n} in a bar of {bar}");
            assert!(s.split_whitespace().all(|w| w.len() == 1), "{name}: {s}");
        }
    }
    for intensity in [0.0, 1.0, 2.0] {
        let mut deck = Deck::new(piece, 3, 1, 0.0);
        let mut out = Vec::new();
        for _ in 0..4000 {
            deck.step(0.004, intensity, &mut out);
        }
        assert!(out.len() > 4, "{name} is silent at {intensity}");
        assert!(out.iter().filter(|n| n.who.playing().tuned).all(|n| (20.0..100.0).contains(&n.note)), "{name} goes out of reach");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tune_is_read_as_it_is_sung() {
        let (t, many) = read_tune("5 - 3 | b2 . 7,", &MINOR);
        assert_eq!(many, 6);
        assert_eq!(t, vec![Stepped { at: 0, long: 2, up: 7.0 }, Stepped { at: 2, long: 1, up: 3.0 }, Stepped { at: 3, long: 1, up: 1.0 }, Stepped { at: 5, long: 1, up: -2.0 }]);
        assert_eq!(read_tune("b2", &PHRYGIAN).0[0].up, 1.0);
    }
}
