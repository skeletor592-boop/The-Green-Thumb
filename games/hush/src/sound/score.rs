//! The music. Nothing here is a recording: `oz_sound::score` plays it as you go, and the more
//! frightened you must be, the more of them come in. One tune runs under all of it: what they
//! sang to Wren.

use oz_sound::{band::Instrument::*, score::{Plays::*, *}};

/// What they sang to her. Eight bars of three.
const SONG: &str = "5 - 3 | 4 - 2 | 3 2 1 | 2 - - | 5 - 3 | 6 - 5 | 4 3 2 | 1 - -";
/// The other half of it, which almost nobody remembers.
const REST: &str = "5 - 1' | 7 - 5 | 6 5 4 | 5 - - | 3 - 5 | 4 - 2 | 3 2 7, | 1 - -";
/// The same in fours, for those who march.
const SONG4: &str = "5 - - 3 | 4 - - 2 | 3 - 2 1 | 2 - - - | 5 - - 3 | 6 - - 5 | 4 - 3 2 | 1 - - -";

/// A line that goes no further than this keeps out of a fight.
const CALM: f32 = 1.3;


// ---- above ground ---

pub static TITLE: Piece = Piece {
    name: "WHAT THEY SANG", beat: 63.0, bar: 3, root: 38, chords: &[(0, MINOR_CHORD), (5, MINOR_CHORD), (8, MAJOR_CHORD), (7, SUSPENDED), (0, MINOR_CHORD), (8, MAJOR_CHORD), (10, MAJOR_CHORD), (0, MINOR_CHORD)],
    lines: &[
        play(Drone, Under(1)).gain(0.30),
        play(Box, Tune(SONG, 8)).gain(0.36).pan(0.15).octave(3).when("x.x."),
        play(Box, Tune(REST, 8)).gain(0.30).pan(0.15).octave(3).when(".x.."),
        play(Child, Tune(SONG, 8)).gain(0.20).pan(-0.1).octave(3).when("...x"),
        play(Strings, Pad(3)).gain(0.15).pan(-0.35).octave(1).when(".xxx"),
        play(Cello, Tune("1 - - | - 5, 1 | 3 - - | 2 - - | 1 - - | 6, - - | 7, - - | 1 - -", 8)).gain(0.20).pan(0.35).octave(1).when("..xx"),
        play(Bell, Toll(8, 1)).gain(0.22).pan(0.5),
        play(Wail, Stray(0.03)).gain(0.10).pan(-0.7).octave(2),
        play(Rise, Into(8)).gain(0.16).when(".x.x"),
    ], ..EMPTY
};
pub static HOME: Piece = Piece {
    name: "LOWMARCH", beat: 72.0, bar: 3, root: 45, mode: DORIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (10, MAJOR_CHORD), (0, MINOR_CHORD), (3, MAJOR_CHORD), (10, MAJOR_CHORD), (5, MINOR_CHORD), (7, MINOR_CHORD)],
    lines: &[
        play(Reed, Pad(2)).gain(0.13).pan(-0.3).when("x.xx"),
        play(Lute, Turn("0 . 2 . 1 .")).gain(0.28).pan(0.35),
        play(Reed, Tune("1 - 2 | 3 - 5 | 4 - 2 | 1 - - | 5 - 4 | 3 - 2 | 1 2 7, | 1 - -", 8)).gain(0.17).pan(-0.2).octave(1).when(".x.x"),
        play(Cello, Tune("1 - - | 5, - - | 7, - - | 1 - - | 3 - - | 2 - - | 4, - - | 5, - -", 8)).gain(0.16).pan(0.2).when("..xx"),
        play(Lute, Tune(SONG, 8)).gain(0.22).pan(0.5).octave(1).when("...x"),
        play(Frame, Beat("x . . o . o")).gain(0.10).when(".xxx"),
        play(Drone, Under(1)).gain(0.12),
        play(Bell, Toll(16, 1)).gain(0.10).pan(-0.6),
    ], ..EMPTY
};
/// The same street when fewer lamps are lit. They have begun to forget how it goes.
pub static HOME_LATE: Piece = Piece {
    name: "FEWER LAMPS", beat: 56.0, bar: 3, root: 43, mode: MINOR, chords: &[(0, MINOR_CHORD), (0, MINOR_NINTH), (8, MAJOR_CHORD), (8, MAJOR_CHORD), (5, MINOR_CHORD), (0, MINOR_CHORD), (7, SUSPENDED), (7, MINOR_CHORD)],
    lines: &[
        play(Reed, Pad(2)).gain(0.12).pan(-0.3).when("x.x."),
        play(Lute, Turn("0 . . . 1 .")).gain(0.22).pan(0.35).when(".xxx"),
        play(Piano, Tune("5 - 3 | 4 - . | . . . | 2 - - | 5 - 3 | . . . | 4 . . | . . .", 8)).gain(0.24).pan(0.1).octave(1),
        play(Viol, Tune("5 - - | - - - | 6 - - | - - - | 5 - - | 4 - - | 2 - - | - - -", 8)).gain(0.08).pan(-0.5).octave(2).when(".x.x"),
        play(Drone, Under(1)).gain(0.18),
        play(Bell, Toll(16, 1)).gain(0.13).pan(-0.6),
        play(Wail, Stray(0.03)).gain(0.07).pan(0.7).octave(1),
    ], ..EMPTY
};

// ---- the way down: quiet until it isn't ---

pub static CRYPT: Piece = Piece {
    name: "WHERE THE RINGERS ARE KEPT", beat: 66.0, root: 38, mode: PHRYGIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (1, MAJOR_CHORD), (0, MINOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (1, MAJOR_CHORD), (0, FIFTH)],
    lines: &[
        play(Drone, Under(1)).gain(0.34),
        play(Men, Pad(2)).gain(0.15).pan(-0.2).when(".xx."),
        play(Bell, Toll(4, 1)).gain(0.13).pan(0.5).octave(1).until(CALM),
        play(Piano, Tune("1 - - 2 | b3 - - - | 2 - 1 - | - - - - | 5 - - 4 | 6 - 5 - | 2 - - - | 1 - - -", 8)).gain(0.20).pan(0.2).octave(1).when("x..x").until(CALM),
        play(Bones, Stray(0.07)).gain(0.10).pan(-0.6),
        play(Bass, Turn("0 - 0 - . . 0 0")).gain(0.30).from(0.6),
        play(Shiver, Pad(2)).gain(0.13).pan(-0.5).octave(1).from(0.7),
        play(Frame, Beat("X . . x . . x .")).gain(0.22).pan(0.2).from(0.6),
        play(Cello, Turn("0 0 2 0 1 0 2 1 0 0 2 0 3 2 1 0")).gain(0.32).pan(0.3).octave(1).from(1.4),
        play(Taiko, Beat("X . . X . . X . X . . x X . x x")).gain(0.52).from(1.4),
        play(Bones, Beat(". . X . . . X . . . X . . x X x")).gain(0.24).pan(0.5).from(1.4),
        play(Brass, Tune("1 - - - | - - - - | b2 - - - | 1 - - - | 1 - - - | 6 - - - | b2 - - - | 1 - - -", 8)).gain(0.20).pan(-0.2).when(".x").from(1.5),
        play(Men, Turn("0 - . . 0 - . .")).gain(0.26).octave(1).when("x.").from(1.5),
        play(Rise, Into(4)).gain(0.20).from(1.0),
    ], ..EMPTY
};
pub static DROWNED: Piece = Piece {
    name: "THE WATER CAME IN ONE NIGHT", beat: 54.0, root: 36, mode: MINOR, chords: &[(0, MINOR_NINTH), (0, MINOR_NINTH), (8, MINOR_MAJOR_SEVENTH), (8, MINOR_MAJOR_SEVENTH), (3, MINOR_MAJOR_SEVENTH), (3, MINOR_MAJOR_SEVENTH), (5, MINOR_NINTH), (7, SUSPENDED)],
    lines: &[
        play(Drone, Under(1)).gain(0.30),
        play(Glass, Pad(3)).gain(0.16).pan(-0.4).octave(2),
        play(Harp, Turn("0 . 1 . 2 . 3 . 2 . 1 . . . . .")).gain(0.22).pan(0.4).octave(2).when("xx.x").until(CALM),
        play(Choir, Tune("5 - - - | - - 4 - | 3 - - - | - - - - | 7, - - - | 2 - - - | 1 - - - | - - - -", 8)).gain(0.10).octave(2).when("..xx"),
        play(Drip, Stray(0.16)).gain(0.12).pan(0.7),
        play(Wail, Stray(0.05)).gain(0.10).pan(-0.7).octave(1),
        play(Bass, Turn("0 - - - . 0 - -")).gain(0.32).from(0.6),
        play(Heart, Beat("X . . .")).gain(0.40).from(0.6),
        play(Shiver, Turn("0 - 1 - 2 - 1 - 0 - 1 - 3 - 2 -")).gain(0.20).pan(0.3).octave(1).from(1.3),
        play(Taiko, Beat("X . . . . . x . X . . . x . x .")).gain(0.55).from(1.3),
        play(Cello, Turn("0 1 2 1 0 1 2 1 0 1 2 1 3 1 2 1")).gain(0.30).pan(-0.3).octave(1).from(1.3),
        play(Brass, Turn("0 - - - - - . . 0 - - - . . . .")).gain(0.22).pan(0.2).from(1.5),
        play(Rise, Into(4)).gain(0.20).from(0.9),
    ], ..EMPTY
};
pub static CLOCKS: Piece = Piece {
    name: "THE SAME MINUTE", beat: 84.0, bar: 5, root: 40, mode: HARMONIC, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (7, SEVENTH), (0, MINOR_CHORD), (0, MINOR_MAJOR_SEVENTH), (11, DIMINISHED), (7, SEVENTH)],
    lines: &[
        play(Tick, Beat("X x x x x")).gain(0.13).pan(0.5),
        play(Tick, Beat(". o . o . o . o . o")).gain(0.07).pan(-0.6),
        play(Drone, Under(1)).gain(0.24),
        play(Box, Turn("0 . 2 . 1 . 3 . 2 .")).gain(0.24).pan(0.2).octave(2).when("x.xx").until(CALM),
        play(Piano, Tune("1 - - 3 - | 2 - - 1 - | 6, - - 1 - | 7, - - - - | 1 - - 3 - | 5 - - 4 - | 3 - 2 - 7, | 1 - - - -", 8)).gain(0.22).pan(-0.2).octave(1).when(".x.x").until(CALM),
        play(Strings, Pad(3)).gain(0.10).pan(-0.4).octave(1).when("..xx"),
        play(Bell, Toll(8, 1)).gain(0.12).pan(-0.5).octave(1),
        play(Bass, Turn("0 . 0 . . 0 . 0 . .")).gain(0.32).from(0.6),
        play(Anvil, Beat(". . x . .")).gain(0.07).pan(0.6).from(0.7),
        play(Shiver, Turn("0 1 2 1 3 2 1 2 1 0")).gain(0.20).pan(0.3).octave(1).from(1.3),
        play(Taiko, Beat("X . . x . X . . X x")).gain(0.52).from(1.3),
        play(Anvil, Beat(". . X . . . . X . x")).gain(0.13).pan(-0.5).from(1.4),
        play(Brass, Turn("0 - . 0 . 1 - . 0 .")).gain(0.22).pan(-0.2).when(".x").from(1.5),
        play(Rise, Into(4)).gain(0.20).from(1.0),
    ], ..EMPTY
};
pub static MOTHWOOD: Piece = Piece {
    name: "UNDER A SKY THAT IS NOT ONE", beat: 60.0, bar: 3, root: 41, mode: [0, 2, 3, 6, 7, 9, 10], chords: &[(0, MINOR_CHORD), (2, MAJOR_CHORD), (0, MINOR_CHORD), (2, MAJOR_CHORD), (10, MAJOR_CHORD), (3, MAJOR_CHORD), (2, MAJOR_CHORD), (0, MINOR_CHORD)],
    lines: &[
        play(Glass, Pad(3)).gain(0.14).pan(0.4).octave(2),
        play(Drone, Under(1)).gain(0.22),
        play(Viol, Tune("5 - - | 4 - 3 | 2 - - | - - - | 1 - 2 | 3 - - | 4 - 2 | 1 - -", 8)).gain(0.13).pan(-0.3).octave(2).when("x.x.").until(CALM),
        play(Harp, Turn("0 . 1 2 . 3")).gain(0.18).pan(0.5).octave(1).when(".xxx"),
        play(Child, Tune("5 - 3 | 4 - 2 | . . . | . . . | 5 - 3 | . . . | . . . | . . .", 8)).gain(0.13).pan(-0.6).octave(2).when("...x").until(CALM),
        play(Breath, Stray(0.04)).gain(0.09).pan(0.8),
        play(Creak, Stray(0.04)).gain(0.10).pan(-0.8),
        play(Frame, Beat("X . x . x .")).gain(0.24).pan(0.1).from(0.6),
        play(Bass, Turn("0 - . 0 . 0")).gain(0.28).from(0.6),
        play(Shiver, Pad(2)).gain(0.13).pan(-0.4).octave(1).from(0.8),
        play(Lute, Turn("0 1 2 0 3 1 2 1 0 2 1 2")).gain(0.34).pan(0.4).from(1.3),
        play(Taiko, Beat("X . . x X . X . x x X x")).gain(0.52).from(1.3),
        play(Viol, Tune("5 4 3 | 4 - 2 | 3 2 1 | 2 - - | 5 4 3 | 6 - 5 | 4 3 2 | 1 - -", 8)).gain(0.22).pan(-0.3).octave(2).from(1.4),
        play(Stick, Beat(". x . x . x . x x x . x")).gain(0.20).pan(0.6).from(1.4),
        play(Rise, Into(4)).gain(0.18).from(0.9),
    ], ..EMPTY
};
pub static KILNS: Piece = Piece {
    name: "WHERE THE BELLS WERE POURED", beat: 78.0, root: 33, mode: PHRYGIAN, chords: &[(0, FIFTH), (0, FIFTH), (0, FIFTH), (1, FIFTH), (0, FIFTH), (0, FIFTH), (8, FIFTH), (7, CLUSTER)],
    lines: &[
        play(Drone, Under(1)).gain(0.36),
        play(Anvil, Beat("X . . . . . x .")).gain(0.09).pan(0.5),
        play(Boom, Toll(2, 1)).gain(0.30).until(CALM),
        play(Chain, Stray(0.06)).gain(0.09).pan(-0.7),
        play(Men, Tune("1 - - - | - - - - | 1 - - - | b2 - - - | 1 - - - | - - - - | 6, - - - | 5, - - -", 8)).gain(0.17).pan(-0.2).when(".x.x"),
        play(Cello, Tune("1 - - - | b2 - 1 - | - - - - | 4 - 3 - | 1 - - - | - - - - | b2 - - - | 1 - - -", 8)).gain(0.18).pan(0.3).octave(1).when("..xx").until(CALM),
        play(Saw, Turn("0 0 . 0 0 . 0 .")).gain(0.16).from(0.7),
        play(Taiko, Beat("X . . . X . . .")).gain(0.34).from(0.7),
        play(Saw, Turn("0 0 . 0 0 0 . 0 1 1 . 0 0 0 . 0")).gain(0.22).pan(0.2).from(1.4),
        play(Taiko, Beat("X . x . X . . x X . x x X . x .")).gain(0.58).from(1.4),
        play(Anvil, Beat(". . . . X . . . . . x . X . . x")).gain(0.20).pan(-0.4).from(1.4),
        play(Brass, Tune("1 - - - | 1 - b2 - | 1 - - - | b2 - - - | 4 - 3 - | b2 - 1 - | 6, - - - | 5, - - -", 8)).gain(0.28).pan(-0.1).from(1.4),
        play(Rise, Into(4)).gain(0.22).from(1.0),
    ], ..EMPTY
};
/// The tune from the town, and something wrong with every third note of it.
pub static BELOW: Piece = Piece {
    name: "YOU KNOW THIS STREET", beat: 58.0, bar: 3, root: 45, mode: LOCRIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (10, MINOR_CHORD), (0, MINOR_CHORD), (1, MAJOR_CHORD), (10, MINOR_CHORD), (6, DIMINISHED), (6, DIMINISHED)],
    lines: &[
        play(Reed, Pad(2)).gain(0.10).pan(-0.5).when("x.xx"),
        play(Lute, Turn("0 . 2 . 1 .")).gain(0.20).pan(0.4).until(CALM),
        play(Reed, Tune("1 - 2 | 3 - 5 | 4 - 2 | 1 - - | 5 - 4 | 3 - 2 | 1 2 7, | . . .", 8)).gain(0.13).pan(-0.4).octave(1).when(".x.x").until(CALM),
        play(Drone, Under(1)).gain(0.30).octave(-1),
        play(Child, Tune(SONG, 8)).gain(0.10).pan(0.8).octave(1).when("...x"),
        play(Tick, Beat("x . .")).gain(0.06).pan(0.6),
        play(Wail, Stray(0.05)).gain(0.09).pan(0.7).octave(1),
        play(Creak, Stray(0.04)).gain(0.08).pan(-0.7),
        play(Bass, Turn("0 - 0 - . 0")).gain(0.32).from(0.6),
        play(Heart, Beat("X . .")).gain(0.42).from(0.6),
        play(Shiver, Pad(3)).gain(0.18).pan(0.3).octave(1).from(0.9),
        play(Cello, Turn("0 1 0 2 0 1 0 1 0 2 3 2")).gain(0.32).pan(-0.3).octave(1).from(1.3),
        play(Taiko, Beat("X . x . . x X . . x x .")).gain(0.52).from(1.3),
        play(Reed, Tune("1 1 2 | 3 - 5 | 4 4 2 | 1 - - | 5 5 4 | 3 - 2 | 1 2 7, | 1 - -", 8)).gain(0.24).pan(0.2).octave(1).from(1.4),
        play(Rise, Into(4)).gain(0.18).from(1.0),
    ], ..EMPTY
};
pub static SALT: Piece = Piece {
    name: "THEY SANG SO LONG THEY SET", beat: 50.0, root: 38, mode: MINOR, chords: &[(0, MINOR_CHORD), (8, MAJOR_CHORD), (5, MINOR_CHORD), (7, MAJOR_CHORD), (0, MINOR_CHORD), (3, MAJOR_CHORD), (1, MAJOR_CHORD), (7, MAJOR_CHORD)],
    lines: &[
        play(Organ, Pad(3)).gain(0.15),
        play(Choir, Pad(3)).gain(0.17).pan(-0.2).octave(1).when(".xxx"),
        play(Child, Tune(SONG4, 8)).gain(0.17).pan(0.3).octave(2).when("..x.").until(CALM),
        play(Men, Under(1)).gain(0.16).pan(0.2).when("...x"),
        play(Bell, Toll(8, 5)).gain(0.13).pan(0.6).octave(1),
        play(Breath, Stray(0.05)).gain(0.08).pan(-0.8),
        play(Organ, Under(1)).gain(0.20).octave(-1).from(0.7),
        play(Taiko, Beat("X . . . x . . .")).gain(0.32).from(0.8),
        play(Shiver, Turn("0 1 2 3 2 1 0 1 2 3 2 1 0 1 2 1")).gain(0.20).pan(-0.4).octave(1).from(1.2),
        play(Choir, Turn("0 - . 0 - . 2 - 0 - . 1 - . 0 -")).gain(0.32).octave(1).from(1.4),
        play(Organ, Turn("0 2 1 3 2 1 0 2 1 3 2 0 1 2 1 0")).gain(0.24).pan(0.3).octave(1).from(1.4),
        play(Taiko, Beat("X . . x X . x . X . . x X x x x")).gain(0.58).from(1.4),
        play(Rise, Into(4)).gain(0.20).from(1.0),
    ], ..EMPTY
};
pub static TOWER: Piece = Piece {
    name: "YOU ARE CLIMBING", beat: 74.0, root: 35, mode: HUNGARIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (7, MAJOR_CHORD), (0, MINOR_CHORD), (6, DIMINISHED), (8, MAJOR_CHORD), (7, MAJOR_CHORD)],
    lines: &[
        play(Drone, Under(1)).gain(0.32),
        play(Bell, Toll(2, 1)).gain(0.15).pan(-0.5).octave(1),
        play(Bell, Toll(4, 6)).gain(0.11).pan(0.5).octave(1).when(".x"),
        play(Strings, Pad(3)).gain(0.13).pan(-0.3).octave(1).when("x.xx"),
        play(Viol, Tune("1 - - 2 | 3 - - - | 6, - - - | 7, - - - | 1 - 2 3 | 4 - - - | 3 - 2 - | 7, - - -", 8)).gain(0.13).pan(0.4).octave(2).when(".x.x").until(CALM),
        play(Creak, Stray(0.05)).gain(0.12).pan(0.8),
        play(Chain, Stray(0.04)).gain(0.07).pan(-0.8),
        play(Bass, Turn("0 . 0 0 . 0 0 .")).gain(0.32).from(0.6),
        play(Stick, Beat("x . o x . o x .")).gain(0.14).pan(0.5).from(0.7),
        play(Cello, Turn("0 0 1 0 2 0 1 0 0 0 1 0 3 2 1 0")).gain(0.34).pan(0.3).octave(1).from(1.3),
        play(Shiver, Turn("0 - - - 1 - - - 2 - - - 1 - - -")).gain(0.20).pan(-0.4).octave(2).from(1.3),
        play(Taiko, Beat("X . X . . X . X X . X . . X x x")).gain(0.56).from(1.3),
        play(Brass, Tune("1 - - 2 | 3 - - - | 6, - - - | 7, - - - | 1 - 2 3 | 4 - - - | 6 - 5 - | 7, - - -", 8)).gain(0.26).pan(-0.1).when(".x").from(1.5),
        play(Rise, Into(4)).gain(0.20).from(1.0),
    ], ..EMPTY
};
/// Hardly there. What there is of it is hers.
pub static HUSH: Piece = Piece {
    name: "THE HUSH", beat: 44.0, root: 33, mode: MINOR, chords: &[(0, FLAT_SECOND), (0, FLAT_SECOND), (8, MINOR_MAJOR_SEVENTH), (8, MINOR_MAJOR_SEVENTH), (1, FLAT_SECOND), (1, FLAT_SECOND), (0, CLUSTER), (0, SECOND)],
    lines: &[
        play(Drone, Under(1)).gain(0.34),
        play(Glass, Pad(3)).gain(0.10).pan(0.6).octave(2).when(".x.x"),
        play(Box, Tune("5 - - 3 | 4 - - - | . . . . | . . . . | 5 - - . | . . . . | . . . . | . . . .", 8)).gain(0.13).pan(-0.7).octave(3).when("x...").until(CALM),
        play(Child, Tune("5 - - 3 | 4 - - 2 | . . . . | . . . . | . . . . | . . . . | . . . . | . . . .", 8)).gain(0.09).pan(0.8).octave(3).when("..x.").until(CALM),
        play(Breath, Stray(0.07)).gain(0.11).pan(-0.9),
        play(Wail, Stray(0.06)).gain(0.11).pan(0.7).octave(1),
        play(Heart, Beat("X . X .")).gain(0.46).from(0.5),
        play(Shiver, Pad(3)).gain(0.16).pan(-0.4).octave(2).from(0.8),
        play(Boom, Toll(2, 1)).gain(0.45).from(0.9),
        play(Taiko, Beat("X . . X . . X . . X . . X . X X")).gain(0.58).from(1.3),
        play(Saw, Turn("0 . 0 . 0 . 1 . 0 . 0 . 0 . 1 1")).gain(0.18).from(1.4),
        play(Choir, Turn("0 - - - - - 1 - 0 - - - - - - -")).gain(0.24).octave(2).from(1.4),
        play(Rise, Into(2)).gain(0.22).from(0.8),
    ], ..EMPTY
};

// ---- guardians: 0 is the first part of the fight, 1 the second, 2 the last ---

const LORD: Piece = Piece { sudden: true, ..EMPTY };

pub static CHOIRLESS: Piece = Piece {
    name: "HE KEEPS TIME", beat: 96.0, root: 38, mode: PHRYGIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (1, MAJOR_CHORD), (0, MINOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (1, MAJOR_CHORD), (0, MINOR_CHORD)],
    lines: &[
        play(Men, Turn("0 - . . 0 - . .")).gain(0.32).pan(-0.2).octave(1),
        play(Taiko, Beat("X . . . X . . x X . . . X . x x")).gain(0.58),
        play(Bass, Turn("0 . 0 . 0 . 0 0")).gain(0.36),
        play(Bell, Toll(2, 1)).gain(0.26).pan(0.4).octave(1),
        play(Bones, Beat(". . X . . . X x")).gain(0.20).pan(0.5),
        play(Brass, Tune("1 - - - | - - b2 - | - - - - | 1 - - - | 5 - - - | 6 - 5 - | b2 - - - | 1 - - -", 8)).gain(0.24).pan(0.1).when(".xx"),
        play(Cello, Turn("0 0 2 0 1 0 2 1 0 0 2 0 3 2 1 0")).gain(0.34).pan(0.3).octave(1).from(0.7),
        play(Choir, Pad(3)).gain(0.24).octave(2).from(0.8),
        play(Shiver, Turn("0 1 2 3 2 1 0 1 2 3 2 1 3 2 1 0")).gain(0.26).pan(-0.4).octave(2).from(1.6),
        play(Anvil, Beat(". . . . X . . . . . . . X . . .")).gain(0.12).pan(-0.6).from(1.6),
        play(Rise, Into(4)).gain(0.22),
    ], ..LORD
};
pub static FERRYWIFE: Piece = Piece {
    name: "THE CROSSING", beat: 104.0, bar: 6, root: 36, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (3, MAJOR_CHORD), (5, MINOR_CHORD), (0, MINOR_CHORD), (7, SUSPENDED), (7, MAJOR_CHORD)],
    lines: &[
        play(Cello, Turn("0 1 2 3 2 1")).gain(0.34).pan(0.3).octave(1),
        play(Bass, Turn("0 - - 0 - .")).gain(0.36),
        play(Taiko, Beat("X . . x . x")).gain(0.55),
        play(Choir, Tune("5 - - - - - | 4 - - 3 - - | 3 - - - - - | 5 - - - - - | 4 - - 3 - - | 1 - - - - - | 2 - - - - - | 7, - - - - -", 8)).gain(0.20).pan(-0.2).octave(2).when(".xxx"),
        play(Wail, Stray(0.05)).gain(0.13).pan(0.7).octave(1),
        play(Harp, Turn("0 1 2 3 2 1 0 1 2 3 2 1")).gain(0.28).pan(-0.4).octave(2).from(0.7),
        play(Brass, Pad(2)).gain(0.24).from(0.8),
        play(Taiko, Beat(". . x . x x . x . x x x")).gain(0.40).pan(0.2).from(1.6),
        play(Shiver, Turn("0 - 1 - 2 - 3 - 2 - 1 -")).gain(0.28).pan(-0.3).octave(2).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};
pub static HOURWARDEN: Piece = Piece {
    name: "WOUND", beat: 112.0, bar: 5, root: 40, mode: HARMONIC, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (7, SEVENTH), (0, MINOR_CHORD), (11, DIMINISHED), (8, MAJOR_CHORD), (7, SEVENTH)],
    lines: &[
        play(Tick, Beat("X x x X x")).gain(0.26).pan(0.4),
        play(Bass, Turn("0 . . 0 . . 0 . 0 .")).gain(0.36),
        play(Taiko, Beat("X . . X . . X . X .")).gain(0.56),
        play(Anvil, Beat(". . . . X . . . . x")).gain(0.15).pan(-0.5),
        play(Shiver, Turn("0 1 2 1 0 2 3 2 1 2")).gain(0.22).pan(0.3).octave(1).when(".xxx"),
        play(Bell, Toll(4, 1)).gain(0.22).pan(0.5).octave(1),
        play(Box, Turn("0 2 1 3 2 1 0 2 1 3")).gain(0.30).pan(-0.3).octave(2).from(0.7),
        play(Brass, Tune("1 - - 3 - | 2 - - 1 - | 6, - - 1 - | 7, - - - - | 1 - - 3 - | 4 - - 6 - | 5 - 4 - 3 | 2 - 7, - -", 8)).gain(0.28).from(0.7),
        play(Cello, Turn("0 0 1 0 0 2 0 0 3 0")).gain(0.36).pan(0.2).octave(1).from(1.6),
        play(Tick, Beat("x x x x x x x x x x x x x x x x x x x x")).gain(0.22).pan(-0.6).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};
pub static STAG: Piece = Piece {
    name: "FACE THE LIGHT", beat: 132.0, bar: 6, root: 41, mode: [0, 2, 3, 6, 7, 9, 10], chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (2, MAJOR_CHORD), (2, MAJOR_CHORD), (3, MAJOR_CHORD), (10, MAJOR_CHORD), (2, MAJOR_CHORD), (0, MINOR_CHORD)],
    lines: &[
        play(Frame, Beat("X . x X x x")).gain(0.40).pan(0.2),
        play(Taiko, Beat("X . . X . .")).gain(0.55),
        play(Bass, Turn("0 - 0 0 - .")).gain(0.34),
        play(Lute, Turn("0 2 1 3 2 1")).gain(0.36).pan(0.5),
        play(Brass, Tune("1 - - 5 - - | - - - - - - | 4 - - 2 - - | - - - - - - | 3 - - 5 - - | 4 - - 2 - - | 2 - - 4 - - | 1 - - - - -", 8)).gain(0.26).pan(-0.2).when(".xx"),
        play(Viol, Tune("5 4 3 4 - 2 | 3 2 1 2 - - | 4 - 3 4 5 6 | 4 - - - - - | 5 4 3 5 - 7 | 6 - 5 4 - 2 | 4 3 2 4 - 2 | 1 - - - - -", 8)).gain(0.24).pan(-0.4).octave(2).from(0.7),
        play(Glass, Pad(3)).gain(0.12).pan(0.6).octave(2).from(0.7),
        play(Stick, Beat("x x x x x x x x x x x x")).gain(0.24).pan(0.6).from(1.6),
        play(Choir, Pad(3)).gain(0.26).octave(2).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};
pub static BELLFOUNDER: Piece = Piece {
    name: "STILL WARM", beat: 88.0, root: 33, mode: PHRYGIAN, chords: &[(0, FIFTH), (0, FIFTH), (1, FIFTH), (0, FIFTH), (0, FIFTH), (3, FIFTH), (1, FIFTH), (0, FIFTH)],
    lines: &[
        play(Saw, Turn("0 0 . 0 0 0 . 0 0 . 0 . 1 . 0 .")).gain(0.26),
        play(Taiko, Beat("X . . . X . x . X . . x X . . .")).gain(0.62),
        play(Anvil, Beat(". . . . X . . . . . . . X . . x")).gain(0.28).pan(0.4),
        play(Men, Turn("0 - - - . . 0 - 0 - - - . . . .")).gain(0.30).pan(-0.2).octave(1),
        play(Boom, Toll(4, 1)).gain(0.45),
        play(Brass, Tune("1 - - 1 | b2 - 1 - | 4 - - 3 | 1 - - - | 1 - - 5 | 4 - 3 - | b2 - - - | 1 - - -", 8)).gain(0.32).pan(0.1).from(0.7),
        play(Chain, Beat("x . . . . . . .")).gain(0.22).pan(-0.6).from(0.7),
        play(Bell, Toll(1, 1)).gain(0.34).octave(1).from(1.6),
        play(Taiko, Beat(". x x . . x . x . x x . . x x x")).gain(0.42).pan(0.2).from(1.6),
        play(Rise, Into(4)).gain(0.22),
    ], ..LORD
};
pub static OTHER: Piece = Piece {
    name: "WHATEVER IS IN YOUR HAND", beat: 108.0, bar: 3, root: 45, mode: HARMONIC, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (7, SEVENTH), (7, SEVENTH), (0, MINOR_CHORD), (5, MINOR_CHORD), (7, SEVENTH), (0, MINOR_CHORD)],
    lines: &[
        play(Reed, Tune("1 - 2 | 3 - 5 | 4 - 2 | 7, - - | 5 - 4 | 3 - 6 | 5 2 7, | 1 - -", 8)).gain(0.28).pan(-0.3).octave(1),
        play(Lute, Turn("0 2 1 2 3 2")).gain(0.36).pan(0.4),
        play(Bass, Turn("0 . 0 . 0 .")).gain(0.38).octave(-1),
        play(Taiko, Beat("X . x . x .")).gain(0.52),
        play(Stick, Beat(". . X . X x")).gain(0.18).pan(0.5),
        play(Cello, Turn("0 1 2 3 2 1 0 1 2 3 2 1")).gain(0.36).pan(0.2).from(0.7),
        play(Strings, Pad(3)).gain(0.20).pan(-0.4).octave(1).from(0.7),
        play(Shiver, Tune("1 1 2 | 3 3 5 | 4 4 2 | 7, - - | 5 5 4 | 3 3 6 | 5 2 7, | 1 - -", 8)).gain(0.28).octave(2).from(1.6),
        play(Taiko, Beat(". x . x x x . x . x x x")).gain(0.40).pan(0.1).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};
pub static CHOIRMOTHER: Piece = Piece {
    name: "LIVE IN THE BREATH", beat: 76.0, root: 38, chords: &[(0, MINOR_CHORD), (8, MAJOR_CHORD), (5, MINOR_CHORD), (7, MAJOR_CHORD), (0, MINOR_CHORD), (3, MAJOR_CHORD), (1, MAJOR_CHORD), (7, MAJOR_CHORD)],
    lines: &[
        play(Choir, Turn("0 - 1 - 2 - . .")).gain(0.38).octave(1),
        play(Organ, Pad(3)).gain(0.26),
        play(Organ, Under(1)).gain(0.24).octave(-1),
        play(Taiko, Beat("X . . x X . . . X . x . X . . .")).gain(0.55),
        play(Breath, Toll(1, 1)).gain(0.28),
        play(Child, Tune(SONG4, 8)).gain(0.30).pan(0.4).octave(2).from(0.7),
        play(Shiver, Turn("0 1 2 3 2 1 0 1 2 3 2 1 0 1 2 1")).gain(0.22).pan(-0.4).octave(1).from(0.7),
        play(Brass, Pad(3)).gain(0.30).from(1.6),
        play(Organ, Turn("0 1 2 3 2 1 2 3 0 1 2 3 2 1 0 1")).gain(0.26).pan(0.3).octave(2).from(1.6),
        play(Taiko, Beat("x x . x x x . x x x . x x x x x")).gain(0.42).pan(0.2).from(1.6),
        play(Rise, Into(4)).gain(0.22),
    ], ..LORD
};
/// Her mother's daughter's song, by someone who is crying and will not stop.
pub static MAE: Piece = Piece {
    name: "SHE TAUGHT YOU THAT", beat: 116.0, bar: 3, root: 40, chords: &[(0, MINOR_CHORD), (5, MINOR_CHORD), (8, MAJOR_CHORD), (7, SUSPENDED), (0, MINOR_CHORD), (8, MAJOR_CHORD), (10, MAJOR_CHORD), (0, MINOR_CHORD)],
    lines: &[
        play(Piano, Turn("0 1 2 3 2 1")).gain(0.36).octave(1),
        play(Cello, Tune(SONG, 8)).gain(0.38).pan(0.3).octave(1),
        play(Bass, Turn("0 - - 0 - .")).gain(0.34),
        play(Taiko, Beat("X . . x . x")).gain(0.46),
        play(Strings, Pad(3)).gain(0.20).pan(-0.4).octave(1).when(".x"),
        play(Viol, Tune(REST, 8)).gain(0.28).pan(-0.3).octave(2).from(0.7),
        play(Shiver, Turn("0 1 2 1 3 2")).gain(0.22).pan(0.4).octave(1).from(0.7),
        play(Choir, Tune(SONG, 8)).gain(0.30).octave(2).from(1.6),
        play(Taiko, Beat(". x x . x x . x . x x x")).gain(0.42).pan(0.1).from(1.6),
        play(Bell, Toll(4, 1)).gain(0.26).pan(0.5).octave(1).from(1.6),
        play(Rise, Into(8)).gain(0.20),
    ], ..LORD
};
/// First a child, then a town, then a silence.
pub static SLEEPER: Piece = Piece {
    name: "WREN", beat: 80.0, bar: 3, root: 38, chords: &[(0, MINOR_CHORD), (5, MINOR_CHORD), (8, MAJOR_CHORD), (7, SUSPENDED), (0, MINOR_CHORD), (8, MAJOR_CHORD), (10, MAJOR_CHORD), (0, MINOR_CHORD)],
    lines: &[
        play(Box, Tune(SONG, 8)).gain(0.40).pan(0.2).octave(3).until(0.7),
        play(Child, Tune(REST, 8)).gain(0.24).pan(-0.2).octave(3).when(".x").until(1.7),
        play(Drone, Under(1)).gain(0.32),
        play(Heart, Beat("X . .")).gain(0.48),
        play(Shiver, Pad(3)).gain(0.20).pan(-0.4).octave(1).until(1.7),
        play(Reed, Tune(SONG, 8)).gain(0.26).pan(-0.3).octave(1).from(0.7).until(1.7),
        play(Bell, Toll(1, 1)).gain(0.30).pan(0.4).octave(1).from(0.7).until(1.7),
        play(Taiko, Beat("X . x X . x X . x x X x")).gain(0.60).from(0.7).until(1.7),
        play(Choir, Pad(3)).gain(0.30).octave(2).from(0.7).until(1.7),
        play(Bass, Turn("0 0 . 0 . 0")).gain(0.36).from(0.7).until(1.7),
        // And then it is only her.
        play(Child, Tune("5 - 3 | 4 - 2 | . . . | . . . | 5 - 3 | 6 - 5 | . . . | . . .", 8)).gain(0.22).octave(3).from(1.75),
        play(Boom, Toll(4, 1)).gain(0.40).from(1.75),
    ], ..LORD
};
pub static MIREMAW: Piece = Piece {
    name: "THE LONG ONE FIRST", beat: 68.0, root: 28, mode: LOCRIAN, chords: &[(0, FIFTH), (0, CLUSTER), (1, FIFTH), (0, CLUSTER)],
    lines: &[
        play(Saw, Turn("0 - - - - 0 - . 0 - - - 1 - 0 -")).gain(0.30),
        play(Taiko, Beat("X . . . . X . . X . . . . . X x")).gain(0.64),
        play(Boom, Toll(2, 1)).gain(0.45),
        play(Wail, Stray(0.12)).gain(0.18).pan(0.6).octave(2),
        play(Drip, Stray(0.3)).gain(0.16).pan(-0.6),
        play(Brass, Turn("0 - - - - - - - 2 - - - - - - -")).gain(0.32).from(0.7),
        play(Men, Pad(3)).gain(0.30).pan(-0.2).octave(1).from(0.7),
        play(Shiver, Turn("0 1 0 1 2 1 2 1 3 2 3 2 1 0 1 0")).gain(0.28).pan(0.3).octave(3).from(1.6),
        play(Rise, Into(2)).gain(0.22),
    ], ..LORD
};
pub static FIFTH_DELVER: Piece = Piece {
    name: "EVERYTHING YOU KNEW", beat: 124.0, root: 37, mode: HARMONIC, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (7, SEVENTH), (0, MINOR_CHORD), (5, MINOR_CHORD), (11, DIMINISHED), (7, SEVENTH)],
    lines: &[
        play(Cello, Turn("0 0 1 0 2 0 1 0 0 0 1 0 3 0 2 1")).gain(0.36).pan(0.3).octave(1),
        play(Bass, Turn("0 . 0 . 0 . 0 0")).gain(0.36),
        play(Taiko, Beat("X . . x . . X . X . . x . x x .")).gain(0.55),
        play(Piano, Turn("3 . 2 . 1 . 2 . 3 . 2 . 1 . 0 .")).gain(0.30).pan(-0.3).octave(1).when(".x"),
        play(Viol, Tune("1 - 2 3 | 5 - - 4 | 3 - - 1 | 7, - - - | 1 - 2 3 | 6 - - 5 | 4 - 2 - | 7, - - -", 8)).gain(0.24).pan(-0.3).octave(2).from(0.7),
        play(Stick, Beat("x . x x . x x .")).gain(0.20).pan(0.6).from(0.7),
        play(Brass, Pad(2)).gain(0.30).from(1.6),
        play(Shiver, Turn("0 1 2 1 0 1 2 1 0 1 2 1 3 2 1 0")).gain(0.28).pan(0.3).octave(2).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};
pub static STRAW_KING: Piece = Piece {
    name: "ALL AT ONCE", beat: 138.0, bar: 6, root: 38, mode: HUNGARIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (7, MAJOR_CHORD), (0, MINOR_CHORD), (6, DIMINISHED), (0, MINOR_CHORD), (8, MAJOR_CHORD), (7, MAJOR_CHORD)],
    lines: &[
        play(Viol, Tune("1 2 3 4 3 2 | 1 - 5 - - - | 7 6 5 4 5 6 | 5 - - - - - | 4 5 4 3 2 3 | 1 - 3 - 5 - | 6 5 4 3 2 1 | 7, - - - - -", 8)).gain(0.26).pan(-0.3).octave(2),
        play(Lute, Turn("0 2 1 0 2 1")).gain(0.38).pan(0.4),
        play(Bass, Turn("0 . . 0 . .")).gain(0.36),
        play(Taiko, Beat("X . x X . x")).gain(0.56),
        play(Stick, Beat("X x x X x x")).gain(0.24).pan(0.6),
        play(Reed, Turn("0 . . 1 . 2 3 . . 2 . 1")).gain(0.26).pan(-0.1).octave(1).from(0.7),
        play(Brass, Turn("0 - - 0 - .")).gain(0.28).pan(0.1).from(0.7),
        play(Shiver, Turn("0 1 2 3 2 1 0 1 2 3 2 1")).gain(0.28).octave(2).from(1.6),
        play(Anvil, Beat(". . . X . x")).gain(0.15).pan(-0.6).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};

// ---- off to the side ---

/// Three notes, and a great deal of snow between them.
pub static WINTER: Piece = Piece {
    name: "NO MORE WOOD", beat: 50.0, bar: 3, root: 41, mode: DORIAN, chords: &[(0, MINOR_NINTH), (0, MINOR_NINTH), (5, MINOR_CHORD), (5, MINOR_CHORD), (10, MAJOR_CHORD), (3, MAJOR_CHORD), (0, SECOND), (0, MINOR_CHORD)],
    lines: &[
        play(Drone, Under(1)).gain(0.24),
        play(Glass, Pad(2)).gain(0.18).pan(0.4).octave(2),
        play(Box, Tune(SONG, 8)).gain(0.24).pan(-0.3).octave(3).when("x..x").until(CALM),
        play(Piano, Turn("0 - 2 1 - .")).gain(0.22).pan(0.2).octave(1).when(".xx.").until(CALM),
        play(Breath, Stray(0.10)).gain(0.16).pan(0.5),
        play(Wail, Stray(0.05)).gain(0.08).pan(-0.7).octave(2),
        play(Bass, Turn("0 - - 0 - .")).gain(0.32).from(0.6),
        play(Heart, Beat("X . x")).gain(0.40).from(0.6),
        play(Shiver, Turn("0 1 2 1 2 3")).gain(0.22).pan(-0.3).octave(2).from(1.3),
        play(Taiko, Beat("X . . x . x")).gain(0.55).from(1.3),
        play(Cello, Turn("0 - 1 2 - 1")).gain(0.30).pan(0.3).octave(1).from(1.3),
        play(Rise, Into(4)).gain(0.20).from(0.9),
    ], ..EMPTY
};
/// It breathes, and swallows on the fourth beat.
pub static THROAT: Piece = Piece {
    name: "WHAT WAS DONE WITH THEM", beat: 58.0, root: 30, mode: LOCRIAN, chords: &[(0, CLUSTER), (0, CLUSTER), (1, FIFTH), (0, FLAT_SECOND)],
    lines: &[
        play(Heart, Beat("X x . . X x . .")).gain(0.44),
        play(Drone, Under(1)).gain(0.34),
        play(Breath, Toll(2, 1)).gain(0.30),
        play(Men, Pad(2)).gain(0.14).pan(-0.4).when(".x"),
        play(Drip, Stray(0.28)).gain(0.18).pan(0.6),
        play(Child, Tune("5 - 3 - | . . . . | 4 - 2 - | . . . .", 4)).gain(0.12).pan(0.3).octave(2).when("...x").until(CALM),
        play(Saw, Turn("0 - - - - - 1 - 0 - - - - - - .")).gain(0.22).from(0.6),
        play(Taiko, Beat("X . . X . . X . X . . X . x X x")).gain(0.60).from(1.3),
        play(Shiver, Turn("0 1 0 1 2 1 0 1 0 1 0 1 3 2 1 0")).gain(0.24).pan(0.3).octave(2).from(1.3),
        play(Brass, Turn("0 - - - . . 1 - 0 - - - . . . .")).gain(0.26).from(1.5),
        play(Rise, Into(4)).gain(0.24).from(0.9),
    ], ..EMPTY
};
/// Somebody turning pages, looking for one.
pub static STACKS: Piece = Piece {
    name: "IN ORDER", beat: 76.0, root: 40, mode: HARMONIC, chords: &[(0, MINOR_CHORD), (5, MINOR_CHORD), (7, SEVENTH), (0, MINOR_MAJOR_SEVENTH), (8, MAJOR_CHORD), (5, MINOR_CHORD), (11, DIMINISHED), (7, SEVENTH)],
    lines: &[
        play(Tick, Beat("x . x .")).gain(0.08).pan(0.5),
        play(Harp, Turn("0 1 2 3 . . 2 . 1 . . . . . . .")).gain(0.22).pan(-0.3).octave(1).when("xx.x").until(CALM),
        play(Reed, Tune("1 - - 2 | 3 - 2 1 | 7, - - - | 5, - - - | 6, - - 1 | 4 - 3 2 | 1 - 7, - | 1 - - -", 8)).gain(0.18).pan(0.3).octave(1).when(".x.x").until(CALM),
        play(Drone, Under(1)).gain(0.22),
        play(Strings, Pad(3)).gain(0.10).octave(1).when("..xx"),
        play(Breath, Stray(0.08)).gain(0.14).pan(-0.6),
        play(Bass, Turn("0 . . 0 . . 0 .")).gain(0.32).from(0.6),
        play(Stick, Beat(". . x . . x x .")).gain(0.16).pan(0.6).from(0.7),
        play(Shiver, Turn("0 1 2 3 2 1 2 1 0 1 2 3 2 1 0 1")).gain(0.22).pan(-0.3).octave(1).from(1.3),
        play(Taiko, Beat("X . . x . . X . X . . x . x x .")).gain(0.54).from(1.3),
        play(Organ, Pad(3)).gain(0.22).from(1.5),
        play(Rise, Into(4)).gain(0.20).from(0.9),
    ], ..EMPTY
};
/// Heard through a wall, by somebody in bed.
pub static FAIR: Piece = Piece {
    name: "ONCE A YEAR", beat: 92.0, bar: 3, root: 43, mode: HUNGARIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (7, SEVENTH), (7, SEVENTH), (5, MINOR_CHORD), (0, MINOR_CHORD), (6, DIMINISHED), (7, SEVENTH)],
    lines: &[
        play(Organ, Tune("5 - 5 | 3 4 5 | 7 - 6 | 5 - - | 4 5 4 | 3 - 1 | 4 3 2 | 5, - -", 8)).gain(0.20).pan(0.3).octave(2).when("xx.x").until(CALM),
        play(Organ, Turn(". . 1 . 2 .")).gain(0.12).pan(-0.3).octave(1),
        play(Bass, Turn("0 . . . . .")).gain(0.22),
        play(Box, Tune(SONG, 8)).gain(0.16).pan(-0.5).octave(3).when("..x.").until(CALM),
        play(Wail, Stray(0.05)).gain(0.08).pan(0.7).octave(1),
        play(Bell, Toll(8, 1)).gain(0.10).pan(0.5).octave(1),
        play(Heart, Beat("X . .")).gain(0.40).from(0.6),
        play(Viol, Turn("0 1 2 3 2 1")).gain(0.22).pan(-0.2).octave(2).from(0.7),
        play(Taiko, Beat("X . x x . x")).gain(0.55).from(1.3),
        play(Stick, Beat("X x x X x x")).gain(0.20).pan(0.6).from(1.3),
        play(Brass, Turn("0 - 1 - 0 .")).gain(0.24).from(1.5),
        play(Rise, Into(4)).gain(0.20).from(0.9),
    ], ..EMPTY
};
pub static NURSE: Piece = Piece {
    name: "FED THE FIRE AT FOUR", beat: 88.0, bar: 3, root: 41, mode: DORIAN, chords: &[(0, MINOR_CHORD), (5, MINOR_CHORD), (10, MAJOR_CHORD), (0, MINOR_CHORD), (3, MAJOR_CHORD), (5, MINOR_CHORD), (7, SUSPENDED), (0, MINOR_NINTH)],
    lines: &[
        play(Glass, Turn("0 1 2 3 2 1")).gain(0.26).pan(0.4).octave(2),
        play(Cello, Turn("0 - 1 0 - .")).gain(0.36).pan(-0.2),
        play(Taiko, Beat("X . . X . x")).gain(0.58),
        play(Breath, Toll(2, 1)).gain(0.24),
        play(Viol, Tune(SONG, 8)).gain(0.28).pan(0.2).octave(2).from(0.7),
        play(Shiver, Turn("0 1 2 1 0 1 2 3 2 1 2 1")).gain(0.22).pan(-0.4).octave(1).from(0.7),
        play(Choir, Pad(3)).gain(0.30).octave(2).from(1.6),
        play(Bell, Toll(2, 1)).gain(0.24).pan(0.5).octave(1).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};
pub static WORD: Piece = Piece {
    name: "MAMA", beat: 72.0, root: 30, mode: LOCRIAN, chords: &[(0, FIFTH), (0, FLAT_SECOND), (1, FIFTH), (0, CLUSTER)],
    lines: &[
        play(Saw, Turn("0 - - 0 - - 1 - 0 - - 0 - - . .")).gain(0.32),
        play(Heart, Beat("X x . . X x . .")).gain(0.50),
        play(Taiko, Beat("X . . X . . X . X . . X . x . x")).gain(0.62),
        play(Child, Tune("5 - 3 - | . . . . | 4 - 2 - | . . . .", 4)).gain(0.26).pan(0.4).octave(2),
        play(Men, Pad(3)).gain(0.32).pan(-0.2).from(0.7),
        play(Shiver, Turn("0 1 0 1 2 1 0 1 0 1 0 1 3 2 1 0")).gain(0.24).pan(0.3).octave(2).from(0.7),
        play(Brass, Turn("0 - 1 - 0 - . . 2 - 1 - 0 - . .")).gain(0.32).from(1.6),
        play(Wail, Stray(0.3)).gain(0.22).pan(-0.5).octave(2).from(1.6),
        play(Rise, Into(2)).gain(0.24),
    ], ..LORD
};
pub static KEEPER: Piece = Piece {
    name: "ALL IN FAVOUR", beat: 128.0, root: 40, mode: HARMONIC, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (5, MINOR_CHORD), (7, SEVENTH), (8, MAJOR_CHORD), (5, MINOR_CHORD), (11, DIMINISHED), (7, SEVENTH)],
    lines: &[
        play(Harp, Turn("0 1 2 3 2 1 0 1 2 3 2 1 0 1 2 1")).gain(0.30).pan(0.4).octave(1),
        play(Organ, Pad(3)).gain(0.24).pan(-0.2).octave(1),
        play(Bass, Turn("0 . 0 . 0 . 0 0 0 . 0 . 0 . 0 .")).gain(0.36),
        play(Taiko, Beat("X . . x X . . . X . x . X . . x")).gain(0.56),
        play(Stick, Beat("x x X x x x X x")).gain(0.22).pan(0.6),
        play(Viol, Tune("1 2 3 5 | 4 - 3 2 | 1 7, 1 2 | 7, - 5, - | 6 5 4 3 | 4 - 2 - | 7, 1 2 4 | 3 - 1 -", 8)).gain(0.28).pan(-0.3).octave(2).from(0.7),
        play(Tick, Beat("X x X x")).gain(0.18).pan(0.5).from(0.7),
        play(Brass, Turn("0 - . 0 . 0 1 - 0 - . . 2 - 1 -")).gain(0.30).from(1.6),
        play(Choir, Pad(3)).gain(0.26).octave(2).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};
pub static RINGMASTER: Piece = Piece {
    name: "THE FALLING ONES", beat: 168.0, bar: 3, root: 43, mode: HUNGARIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (7, SEVENTH), (7, SEVENTH), (5, MINOR_CHORD), (0, MINOR_CHORD), (6, DIMINISHED), (7, SEVENTH)],
    lines: &[
        play(Organ, Tune("5 - 5 | 3 4 5 | 7 - 6 | 5 - - | 4 5 4 | 3 - 1 | 4 3 2 | 5, - -", 8)).gain(0.30).pan(0.3).octave(2),
        play(Organ, Turn(". 1 2")).gain(0.18).pan(-0.3).octave(1),
        play(Bass, Turn("0 . .")).gain(0.36),
        play(Taiko, Beat("X . .  X x x")).gain(0.56),
        play(Stick, Beat(". X X")).gain(0.24).pan(0.6),
        play(Brass, Turn("0 - 1 2 - .")).gain(0.30).from(0.7),
        play(Viol, Turn("0 1 2 3 2 1")).gain(0.26).pan(-0.4).octave(2).from(0.7),
        play(Shiver, Turn("0 1 2 3 2 1 3 2 1 0 1 2")).gain(0.28).pan(0.2).octave(2).from(1.6),
        play(Anvil, Beat("X . . . x x")).gain(0.16).pan(0.5).from(1.6),
        play(Rise, Into(4)).gain(0.20),
    ], ..LORD
};
/// Something has come to find you.
pub static HUNTED: Piece = Piece {
    name: "ROOM FOR ONE MORE", beat: 110.0, root: 33, mode: PHRYGIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (1, MAJOR_CHORD), (0, FLAT_SECOND), (0, MINOR_CHORD), (8, MAJOR_CHORD), (1, MAJOR_CHORD), (0, FIFTH)],
    lines: &[
        play(Boom, Toll(1, 1)).gain(0.46),
        play(Saw, Turn("0 . 0 . 0 . 1 . 0 . 0 . 3 . 1 .")).gain(0.26),
        play(Taiko, Beat("X . x . X . x x X . x . X x X x")).gain(0.60),
        play(Bell, Toll(2, 1)).gain(0.28).pan(0.5),
        play(Shiver, Turn("0 1 0 1 2 1 0 1 0 1 0 1 3 2 1 0")).gain(0.22).pan(-0.4).octave(2),
        play(Men, Tune("1 - - - | 2 - 1 - | 1 - - - | 7, - - -", 4)).gain(0.30).from(0.7),
        play(Brass, Turn("0 - . . 0 - 1 - 0 - . . 3 - 1 -")).gain(0.32).pan(0.2).from(0.7),
        play(Anvil, Beat("X . . x . . X .")).gain(0.18).pan(0.6).from(1.6),
        play(Choir, Pad(3)).gain(0.28).octave(2).from(1.6),
        play(Rise, Into(4)).gain(0.22),
    ], ..LORD
};

// ---- further down ---
//
// The middle floor of each place has a song of its own.

pub static CRYPT_DEEP: Piece = Piece {
    name: "EVERY SHELF IS TAKEN", beat: 56.0, bar: 3, root: 36, mode: LOCRIAN, chords: &[(0, MINOR_CHORD), (1, MAJOR_CHORD), (0, MINOR_CHORD), (6, DIMINISHED), (0, FLAT_SECOND), (8, MAJOR_CHORD), (1, MAJOR_CHORD), (0, CLUSTER)],
    lines: &[
        play(Drone, Under(1)).gain(0.34),
        play(Cello, Tune("1 - - | b2 - 1 | 4 - 3 | 1 - - | 5 - 4 | 6 - - | 2 - - | 1 - -", 8)).gain(0.22).pan(-0.3).octave(1).when("x.xx").until(CALM),
        play(Bones, Stray(0.12)).gain(0.12).pan(0.6),
        play(Bell, Toll(4, 1)).gain(0.12).pan(0.4),
        play(Men, Pad(2)).gain(0.13).pan(0.1).when("..xx"),
        play(Creak, Stray(0.05)).gain(0.11).pan(-0.8),
        play(Bass, Turn("0 - 0 . 0 -")).gain(0.32).from(0.6),
        play(Frame, Beat("X . x")).gain(0.24).pan(0.2).from(0.6),
        play(Shiver, Turn("0 1 0 2 1 0 0 1 0 3 2 1")).gain(0.22).pan(-0.4).octave(1).from(1.3),
        play(Taiko, Beat("X . X x . x X . . X x x")).gain(0.56).from(1.3),
        play(Bones, Beat("x X x x X X")).gain(0.22).pan(0.5).from(1.4),
        play(Brass, Turn("0 - 0 1 - .")).gain(0.24).pan(0.1).from(1.5),
        play(Rise, Into(4)).gain(0.20).from(1.0),
    ], ..EMPTY
};
pub static DROWNED_DEEP: Piece = Piece {
    name: "THE STOPPED FERRY", beat: 62.0, bar: 6, root: 33, mode: DORIAN, chords: &[(0, MINOR_NINTH), (5, MINOR_CHORD), (0, MINOR_NINTH), (10, MAJOR_CHORD), (3, MINOR_MAJOR_SEVENTH), (5, MINOR_CHORD), (8, MINOR_MAJOR_SEVENTH), (7, SUSPENDED)],
    lines: &[
        play(Drone, Under(1)).gain(0.30),
        play(Piano, Turn("0 1 2 3 2 1 0 1 2 3 2 1")).gain(0.24).pan(0.2).octave(1).when("xx.x").until(CALM),
        play(Viol, Tune("5 - - 4 - 3 | 4 - - - - - | 3 - - 2 - 1 | 2 - - - - - | 7, - - 1 - 2 | 4 - - 3 - - | 2 - - 1 - 7, | 1 - - - - -", 8)).gain(0.14).pan(-0.4).octave(2).when(".xx.").until(CALM),
        play(Glass, Pad(2)).gain(0.12).pan(0.5).octave(2),
        play(Drip, Stray(0.18)).gain(0.14).pan(-0.7),
        play(Bell, Toll(4, 5)).gain(0.10).pan(0.7).octave(1).when("..xx"),
        play(Bass, Turn("0 - - 0 - .")).gain(0.32).from(0.6),
        play(Heart, Beat("X . . x . .")).gain(0.42).from(0.6),
        play(Shiver, Turn("0 1 2 1 2 3 2 1 2 1 0 1")).gain(0.22).pan(0.3).octave(1).from(1.3),
        play(Taiko, Beat("X . . x . x X . x . x .")).gain(0.56).from(1.3),
        play(Men, Tune("1 - - 1 - 2 | 1 - - - - - | 1 - - 3 - 2 | 1 - - 7, - -", 4)).gain(0.28).from(1.4),
        play(Rise, Into(2)).gain(0.20).from(0.9),
    ], ..EMPTY
};
pub static CLOCKS_DEEP: Piece = Piece {
    name: "SEVEN TO THE HOUR", beat: 104.0, bar: 7, root: 38, mode: HUNGARIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (0, MINOR_MAJOR_SEVENTH), (6, DIMINISHED), (7, SEVENTH), (8, MAJOR_CHORD), (7, SEVENTH)],
    lines: &[
        play(Tick, Beat("X x x X x X x")).gain(0.12).pan(-0.5),
        play(Drone, Under(1)).gain(0.24),
        play(Harp, Turn("0 . 1 2 . 3 .")).gain(0.22).pan(0.3).octave(1).when("x.xx").until(CALM),
        play(Box, Turn("3 . . 2 . 1 .")).gain(0.18).pan(-0.3).octave(2).when(".x.x").until(CALM),
        play(Glass, Pad(2)).gain(0.10).pan(0.6).octave(2),
        play(Chain, Stray(0.03)).gain(0.07).pan(0.8),
        play(Bass, Turn("0 . 0 0 . 0 .")).gain(0.32).from(0.6),
        play(Stick, Beat("x . o x . x .")).gain(0.14).pan(0.5).from(0.7),
        play(Viol, Turn("0 1 2 3 2 1 2")).gain(0.24).pan(-0.3).octave(2).from(1.3),
        play(Taiko, Beat("X . . X . X x")).gain(0.54).from(1.3),
        play(Anvil, Beat(". . . X . . x")).gain(0.14).pan(0.4).from(1.4),
        play(Brass, Turn("0 - . 1 - 0 .")).gain(0.24).from(1.5),
        play(Rise, Into(2)).gain(0.20).from(1.0),
    ], ..EMPTY
};
pub static WOOD_DEEP: Piece = Piece {
    name: "WALK BEHIND THE LANTERN", beat: 72.0, root: 38, mode: DORIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (10, MAJOR_CHORD), (5, MAJOR_CHORD), (0, MINOR_CHORD), (3, MAJOR_CHORD), (10, MAJOR_CHORD), (0, SECOND)],
    lines: &[
        play(Drone, Under(1)).gain(0.24),
        play(Lute, Turn("0 . 2 1 . 3 2 .")).gain(0.26).pan(0.3).when("xx.x").until(CALM),
        play(Reed, Tune("5 - 4 3 | 4 - - - | 2 - 3 4 | 3 - 1 - | 5 - 7 5 | 4 - 3 - | 2 - 7, - | 1 - - -", 8)).gain(0.14).pan(-0.3).octave(1).when(".x.x").until(CALM),
        play(Wail, Stray(0.05)).gain(0.09).pan(0.7).octave(1),
        play(Creak, Stray(0.06)).gain(0.10).pan(-0.8),
        play(Choir, Pad(2)).gain(0.09).octave(2).when("..xx"),
        play(Frame, Beat("X . . x X . x .")).gain(0.26).pan(0.1).from(0.5),
        play(Bass, Turn("0 . . 0 . . 0 .")).gain(0.30).from(0.6),
        play(Lute, Turn("0 1 2 1 3 1 2 1 0 1 2 1 3 2 1 0")).gain(0.34).pan(0.4).from(1.3),
        play(Taiko, Beat("X . . X . . X . X . x X . x X x")).gain(0.54).from(1.3),
        play(Viol, Tune("5 5 4 3 | 4 - 2 - | 2 2 3 4 | 3 - 1 - | 5 5 7 5 | 4 - 3 - | 2 1 7, 2 | 1 - - -", 8)).gain(0.24).pan(-0.3).octave(2).from(1.4),
        play(Rise, Into(4)).gain(0.18).from(0.9),
    ], ..EMPTY
};
pub static KILNS_DEEP: Piece = Piece {
    name: "IT WANTS MORE TIN", beat: 92.0, root: 31, mode: PHRYGIAN, chords: &[(0, FIFTH), (0, FIFTH), (1, FIFTH), (0, FIFTH), (3, FIFTH), (1, FIFTH), (0, CLUSTER), (0, FIFTH)],
    lines: &[
        play(Drone, Under(1)).gain(0.34),
        play(Anvil, Beat("X . x . . X . .")).gain(0.10).pan(-0.5),
        play(Chain, Stray(0.07)).gain(0.10).pan(0.7),
        play(Boom, Toll(2, 1)).gain(0.30),
        play(Organ, Tune("1 - - - | - - b2 - | 1 - - - | - - - - | 4 - - - | 3 - b2 - | 1 - - - | - - - -", 8)).gain(0.14).pan(0.2).octave(1).when(".xx.").until(CALM),
        play(Saw, Turn("0 . 0 . 0 0 . 0")).gain(0.18).from(0.6),
        play(Taiko, Beat("X . x . X . . .")).gain(0.38).from(0.7),
        play(Saw, Turn("0 0 0 . 0 0 1 . 0 0 0 . 1 1 0 .")).gain(0.24).pan(0.1).from(1.3),
        play(Taiko, Beat("X . x X . x X . X . x X . X x x")).gain(0.60).from(1.3),
        play(Anvil, Beat(". . X . . . X . . . X . . X . x")).gain(0.20).pan(0.5).from(1.4),
        play(Men, Turn("0 - . . 0 - . . 1 - . . 0 - . .")).gain(0.30).from(1.4),
        play(Rise, Into(4)).gain(0.22).from(1.0),
    ], ..EMPTY
};
pub static BELOW_DEEP: Piece = Piece {
    name: "WHOSE WINDOW IS LIT", beat: 52.0, root: 40, mode: MINOR, chords: &[(0, MINOR_MAJOR_SEVENTH), (8, MINOR_MAJOR_SEVENTH), (5, MINOR_NINTH), (1, MAJOR_CHORD), (0, MINOR_MAJOR_SEVENTH), (3, MINOR_MAJOR_SEVENTH), (6, DIMINISHED), (7, SUSPENDED)],
    lines: &[
        play(Drone, Under(1)).gain(0.30).octave(-1),
        play(Piano, Tune(SONG4, 8)).gain(0.24).pan(-0.2).octave(1).when("x.xx").until(CALM),
        play(Strings, Pad(3)).gain(0.10).pan(0.3).octave(1).when(".xxx"),
        play(Shiver, Pad(2)).gain(0.06).pan(-0.6).octave(2).when("..x.").until(CALM),
        play(Creak, Stray(0.07)).gain(0.11).pan(0.7),
        play(Tick, Beat("x . x .")).gain(0.05).pan(-0.5),
        play(Bass, Turn("0 - . 0 0 - . .")).gain(0.32).from(0.6),
        play(Heart, Beat("X x . .")).gain(0.44).from(0.6),
        play(Cello, Turn("0 1 2 1 0 1 3 1 0 1 2 1 3 2 1 0")).gain(0.34).pan(0.3).octave(1).from(1.3),
        play(Taiko, Beat("X . . X . x . . X . . X . x X x")).gain(0.54).from(1.3),
        play(Child, Tune(SONG4, 8)).gain(0.16).pan(0.6).octave(2).from(1.4),
        play(Rise, Into(4)).gain(0.20).from(1.0),
    ], ..EMPTY
};
pub static SALT_DEEP: Piece = Piece {
    name: "KEEP YOUR MOUTH SHUT", beat: 60.0, bar: 3, root: 35, mode: HARMONIC, chords: &[(0, MINOR_CHORD), (5, MINOR_CHORD), (0, MINOR_CHORD), (7, SEVENTH), (8, MAJOR_CHORD), (5, MINOR_CHORD), (11, DIMINISHED), (0, MINOR_CHORD)],
    lines: &[
        play(Men, Pad(2)).gain(0.20).pan(-0.2),
        play(Choir, Tune("1 - - | 2 - 3 | 1 - - | 7, - - | 6, - 1 | 4 - 3 | 2 - 7, | 1 - -", 8)).gain(0.14).pan(0.2).octave(1).when(".x.x"),
        play(Organ, Pad(3)).gain(0.12).when("..xx"),
        play(Breath, Stray(0.08)).gain(0.12).pan(0.8),
        play(Bell, Toll(4, 1)).gain(0.12).pan(-0.6).octave(1),
        play(Organ, Under(1)).gain(0.20).octave(-1).from(0.6),
        play(Heart, Beat("X . .")).gain(0.38).from(0.6),
        play(Organ, Turn("0 1 2 3 2 1 0 2 1 3 2 1")).gain(0.26).pan(0.3).octave(1).from(1.3),
        play(Taiko, Beat("X . x X . . X . x X x x")).gain(0.58).from(1.3),
        play(Choir, Turn("0 - 0 1 - .")).gain(0.32).octave(1).from(1.4),
        play(Rise, Into(4)).gain(0.20).from(1.0),
    ], ..EMPTY
};
pub static TOWER_DEEP: Piece = Piece {
    name: "THE ROPE GOES UP", beat: 86.0, bar: 5, root: 33, mode: MINOR, chords: &[(0, MINOR_CHORD), (8, MAJOR_CHORD), (3, MAJOR_CHORD), (10, MAJOR_CHORD), (0, MINOR_CHORD), (5, MINOR_CHORD), (6, DIMINISHED), (7, MAJOR_CHORD)],
    lines: &[
        play(Drone, Under(1)).gain(0.30),
        play(Bell, Toll(2, 1)).gain(0.16).pan(0.4).octave(1),
        play(Bell, Toll(4, 3)).gain(0.10).pan(-0.5).octave(1).when(".xxx"),
        play(Cello, Tune("1 - 2 3 - | 5 - - 4 - | 3 - - 2 - | 2 - - - - | 1 - 2 3 - | 4 - - 6 - | 5 - 4 2 - | 1 - - - -", 8)).gain(0.22).pan(-0.2).octave(1).when("x.xx").until(CALM),
        play(Creak, Stray(0.05)).gain(0.12).pan(0.8),
        play(Bass, Turn("0 . 0 . 0")).gain(0.32).from(0.6),
        play(Stick, Beat("x . x o x")).gain(0.16).pan(-0.5).from(0.7),
        play(Strings, Turn("0 1 2 3 2 1 2 3 2 1")).gain(0.24).pan(0.3).octave(1).from(1.3),
        play(Taiko, Beat("X . x . X . X . x x")).gain(0.56).from(1.3),
        play(Brass, Tune("1 - 2 3 - | 5 - - 4 - | 3 - - 2 - | 2 - - - - | 1 - 2 3 - | 4 - - 6 - | 5 - 4 2 - | 1 - - - -", 8)).gain(0.28).from(1.5),
        play(Rise, Into(4)).gain(0.20).from(1.0),
    ], ..EMPTY
};
/// For the places where nothing keeps warm.
pub static COLD_ROOMS: Piece = Piece {
    name: "SOMEBODY COUNTED THE BEDS", beat: 48.0, root: 38, mode: MINOR, chords: &[(0, SECOND), (8, MINOR_MAJOR_SEVENTH), (0, SECOND), (6, DIMINISHED), (5, MINOR_NINTH), (8, MINOR_MAJOR_SEVENTH), (1, MAJOR_CHORD), (0, SUSPENDED)],
    lines: &[
        play(Drone, Under(1)).gain(0.28),
        play(Glass, Pad(3)).gain(0.16).pan(-0.4).octave(2),
        play(Piano, Tune("1 - - - | 3 - - - | 2 - - - | . . . . | 4 - - - | 3 - - - | 2 - - - | 1 - - -", 8)).gain(0.20).pan(0.3).octave(1).when("x.x.").until(CALM),
        play(Breath, Stray(0.09)).gain(0.15).pan(0.7),
        play(Wail, Stray(0.05)).gain(0.09).pan(-0.8).octave(1),
        play(Heart, Beat("X . x .")).gain(0.44).from(0.6),
        play(Bass, Turn("0 - - 0 - - 0 -")).gain(0.32).from(0.6),
        play(Shiver, Turn("0 1 0 1 2 1 2 1 0 1 0 1 3 2 1 0")).gain(0.24).pan(0.3).octave(2).from(1.3),
        play(Taiko, Beat("X . . . X . x . X . . x X . x x")).gain(0.56).from(1.3),
        play(Rise, Into(4)).gain(0.20).from(0.9),
    ], ..EMPTY
};
/// And for those that are warmer than they should be.
pub static WARM_ROOMS: Piece = Piece {
    name: "IT IS PLEASED TO SEE YOU", beat: 66.0, bar: 3, root: 32, mode: LOCRIAN, chords: &[(0, CLUSTER), (1, MAJOR_CHORD), (0, FLAT_SECOND), (6, DIMINISHED)],
    lines: &[
        play(Heart, Beat("X x .")).gain(0.42),
        play(Drone, Under(1)).gain(0.32),
        play(Box, Tune("5 - 3 | 4 - b2 | 3 b2 1 | b2 - -", 4)).gain(0.16).pan(0.5).octave(3).when("x.x.").until(CALM),
        play(Reed, Pad(2)).gain(0.11).pan(-0.4).when(".x.x"),
        play(Drip, Stray(0.18)).gain(0.15).pan(0.7),
        play(Breath, Stray(0.10)).gain(0.18).pan(-0.6),
        play(Saw, Turn("0 - 0 1 - .")).gain(0.20).from(0.6),
        play(Taiko, Beat("X . x X x . X . X x x x")).gain(0.58).from(1.3),
        play(Shiver, Turn("0 1 0 1 2 1 0 1 0 3 2 1")).gain(0.24).pan(0.3).octave(2).from(1.3),
        play(Brass, Turn("0 - - 1 - 0")).gain(0.26).from(1.5),
        play(Rise, Into(4)).gain(0.22).from(0.9),
    ], ..EMPTY
};
/// One of those that have been down here longest, and have been given a name.
pub static NAMED: Piece = Piece {
    name: "IT HAS A NAME", beat: 132.0, root: 38, mode: PHRYGIAN, chords: &[(0, MINOR_CHORD), (0, MINOR_CHORD), (1, MAJOR_CHORD), (0, MINOR_CHORD), (8, MAJOR_CHORD), (10, MAJOR_CHORD), (1, MAJOR_CHORD), (0, FIFTH)],
    lines: &[
        play(Taiko, Beat("X . x X . x X . X . x X . X x x")).gain(0.60),
        play(Saw, Turn("0 0 . 0 0 . 0 . 0 0 . 0 1 . 1 .")).gain(0.24),
        play(Cello, Turn("0 1 0 2 0 1 0 3 0 1 0 2 3 2 1 0")).gain(0.32).pan(0.3).octave(1),
        play(Bones, Beat(". . X . . X . x")).gain(0.20).pan(-0.5),
        play(Brass, Tune("1 - - b2 | 1 - - - | 4 - 3 b2 | 1 - - - | 6 - 5 4 | 5 - - - | 4 - 3 b2 | 1 - - -", 8)).gain(0.30).pan(-0.1).when(".x"),
        play(Men, Turn("0 - . . 0 - . . 0 - . 0 1 - . .")).gain(0.28).octave(1).when("x."),
        play(Bell, Toll(4, 1)).gain(0.20).pan(0.5),
        play(Rise, Into(4)).gain(0.22),
    ], ..LORD
};
/// The town, when somebody has come to it with you.
pub static TOGETHER: Piece = Piece {
    name: "MORE THAN ONE LAMP", beat: 74.0, bar: 3, root: 38, mode: DORIAN, chords: &[(0, MINOR_CHORD), (5, MAJOR_CHORD), (10, MAJOR_CHORD), (0, MINOR_CHORD), (3, MAJOR_CHORD), (10, MAJOR_CHORD), (5, MAJOR_CHORD), (0, MINOR_CHORD)],
    lines: &[
        play(Lute, Turn("0 1 2 3 2 1")).gain(0.30).pan(0.3),
        play(Bass, Turn("0 - 0")).gain(0.26),
        play(Reed, Tune("1 - 2 | 3 - 5 | 4 - 2 | 1 - - | 5 - 7 | 6 - 4 | 3 - 2 | 1 - -", 8)).gain(0.18).pan(-0.3).octave(1).when("x.x."),
        play(Viol, Tune(SONG, 8)).gain(0.16).pan(-0.4).octave(2).when(".xx."),
        play(Cello, Tune(REST, 8)).gain(0.18).pan(0.3).octave(1).when("..xx"),
        play(Frame, Beat("X . x")).gain(0.18).pan(0.2).when(".xxx"),
        play(Harp, Turn("0 1 2")).gain(0.14).pan(0.5).octave(1).when("...x"),
        play(Strings, Pad(3)).gain(0.10).octave(1).when("..xx"),
    ], ..EMPTY
};

// ---- ends ---

pub static FALLEN: Piece = Piece {
    name: "SOMEONE CARRIES YOU", beat: 46.0, bar: 3, root: 38, chords: &[(0, MINOR_CHORD), (8, MAJOR_CHORD), (5, MINOR_CHORD), (7, SUSPENDED)],
    lines: &[
        play(Drone, Under(1)).gain(0.34),
        play(Piano, Tune("5 - 3 | 4 - 2 | . . . | . . .", 4)).gain(0.28).octave(1),
        play(Bell, Toll(2, 1)).gain(0.22).pan(0.3),
        play(Men, Pad(2)).gain(0.14),
    ], ..LORD
};
/// All of it, at last, with the half nobody remembered.
pub static SUNG: Piece = Piece {
    name: "ALL OF IT", beat: 66.0, bar: 3, root: 38, chords: &[(0, MINOR_CHORD), (5, MINOR_CHORD), (8, MAJOR_CHORD), (7, SUSPENDED), (0, MINOR_CHORD), (8, MAJOR_CHORD), (10, MAJOR_CHORD), (3, MAJOR_CHORD)],
    lines: &[
        play(Child, Tune(SONG, 8)).gain(0.30).octave(3).when("x..."),
        play(Child, Tune(REST, 8)).gain(0.30).octave(3).when(".x.."),
        play(Choir, Tune(SONG, 8)).gain(0.26).pan(-0.1).octave(2).when("..x."),
        play(Choir, Tune(REST, 8)).gain(0.26).pan(-0.1).octave(2).when("...x"),
        play(Piano, Turn("0 1 2 3 2 1")).gain(0.30).pan(0.1).octave(1).when(".xxx"),
        play(Strings, Pad(4)).gain(0.18).pan(-0.4).octave(1).when("..xx"),
        play(Cello, Tune("1 - - | 4 - - | 6 - - | 5 - - | 1 - - | 6, - - | 7, - - | 3 - -", 8)).gain(0.26).pan(0.4).when(".xxx"),
        play(Bell, Toll(4, 1)).gain(0.24).pan(0.5).octave(1).when("..xx"),
        play(Drone, Under(1)).gain(0.20),
    ], ..EMPTY
};

#[cfg(test)]
pub static EVERY: [&Piece; 47] = [
    &TITLE, &HOME, &HOME_LATE, &CRYPT, &DROWNED, &CLOCKS, &MOTHWOOD, &KILNS, &BELOW, &SALT, &TOWER, &HUSH, &CHOIRLESS, &FERRYWIFE, &HOURWARDEN, &STAG, &BELLFOUNDER, &OTHER,
    &CHOIRMOTHER, &MAE, &SLEEPER, &MIREMAW, &FIFTH_DELVER, &STRAW_KING, &WINTER, &THROAT, &STACKS, &FAIR, &NURSE, &WORD, &KEEPER, &RINGMASTER, &HUNTED, &FALLEN, &SUNG,
    &CRYPT_DEEP, &DROWNED_DEEP, &CLOCKS_DEEP, &WOOD_DEEP, &KILNS_DEEP, &BELOW_DEEP, &SALT_DEEP, &TOWER_DEEP, &COLD_ROOMS, &WARM_ROOMS, &NAMED, &TOGETHER,
];

#[cfg(test)]
mod tests {
    #[test]
    fn every_piece_can_be_played() {
        super::EVERY.iter().for_each(|piece| oz_sound::score::check(piece));
    }
}
