//! Songs as the studio computer keeps them: eight tracks, sixteen patterns, and the order the
//! patterns come in. Where in a song the music is follows from the shared clock alone, so
//! everybody in a studio is always at the same note.

use serde::{Deserialize, Serialize};

pub const TRACKS: usize = 8;
pub const PATTERNS: usize = 16;
/// Fine enough for triplets and for playing that is not quite on the grid.
pub const TICKS: u32 = 24;
pub const STEPS: u32 = 16;
/// Ticks in a bar.
pub const BAR: u64 = (TICKS * STEPS) as u64;
pub const MOST_BARS: u8 = 8;
pub const MOST_NOTES: usize = 512;
pub const MOST_ROWS: usize = 64;
pub const MOST_LANES: usize = 4;
/// A step of a lane that says nothing.
pub const REST: u8 = 255;
/// The top of a lane.
pub const FULL: u8 = 250;
/// Where a lane goes that is not a knob: out of the MOTION jack.
pub const VOLTS: u16 = u16::MAX;
/// Where a lane goes whose knob is not plugged in.
pub const NOWHERE: u16 = u16::MAX - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Tone {
    /// Ticks from the start of the pattern.
    pub at: u16,
    pub long: u16,
    pub note: u8,
    /// 1 to 127.
    pub vel: u8,
}

/// A knob moved by the song, a value for every step.
#[derive(Clone, Debug, PartialEq, Hash, Serialize, Deserialize)]
pub struct Lane {
    pub knob: String,
    /// Which setting that is on what is plugged in; worked out anew whenever cables change.
    #[serde(default)]
    pub at: u16,
    pub steps: Vec<u8>,
}

/// What one track plays in one pattern.
#[derive(Clone, Debug, Default, PartialEq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    pub notes: Vec<Tone>,
    pub lanes: Vec<Lane>,
}

impl Part {
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty() && self.lanes.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Pattern {
    pub bars: u8,
    pub parts: Vec<Part>,
}

impl Default for Pattern {
    fn default() -> Self {
        Self { bars: 1, parts: vec![Part::default(); TRACKS] }
    }
}

/// A track, and what is done to its notes on their way out. Nothing in the patterns changes.
#[derive(Clone, Debug, PartialEq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Track {
    pub name: String,
    pub mute: bool,
    /// While any track is solo, only those are heard.
    pub solo: bool,
    /// How hard, in percent.
    pub level: u8,
    /// Semitones up or down.
    pub shift: i8,
    /// How long notes are, in percent of what is written.
    pub gate: u8,
    /// Ticks late, or early.
    pub late: i8,
    /// 0 is a machine, 100 is a friend after midnight.
    pub loose: u8,
    /// How likely a note is played, in percent.
    pub chance: u8,
    /// Repeats that die away, and how many steps apart.
    pub echo: u8,
    pub gap: u8,
    /// A held chord is broken up: see [`ARPS`].
    pub arp: u8,
    /// Which of [`RATES`].
    pub rate: u8,
    /// Over how many octaves.
    pub span: u8,
}

impl Default for Track {
    fn default() -> Self {
        Self { name: String::new(), mute: false, solo: false, level: 100, shift: 0, gate: 100, late: 0, loose: 0, chance: 100, echo: 0, gap: 3, arp: 0, rate: 1, span: 1 }
    }
}

pub const ARPS: [&str; 6] = ["OFF", "UP", "DOWN", "UP DOWN", "RANDOM", "CHORDS"];
/// How fast a chord is broken up, in ticks.
pub const RATES: [(&str, u32); 6] = [("1/8", 48), ("1/16", 24), ("1/32", 12), ("1/8T", 32), ("1/16T", 16), ("1/4", 96)];

/// The same number for the same things, everywhere, 0 to 1.
fn dice(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca77);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    ((h ^ h >> 15) & 0xffff) as f32 / 65536.0
}

impl Track {
    fn fixed(mut self) -> Self {
        self.name = name(&self.name);
        self.level = self.level.min(200);
        self.shift = self.shift.clamp(-36, 36);
        self.gate = self.gate.clamp(5, 250);
        self.late = self.late.clamp(-12, 12);
        (self.loose, self.chance) = (self.loose.min(100), self.chance.min(100));
        (self.echo, self.gap) = (self.echo.min(6), self.gap.clamp(1, 16));
        (self.arp, self.rate, self.span) = (self.arp % ARPS.len() as u8, self.rate % RATES.len() as u8, self.span.clamp(1, 4));
        self
    }

    fn sent(&self, note: i32, vel: f32, long: f32) -> (u8, u8, u32) {
        let long = (long * self.gate as f32 / 100.0).max(1.0) as u32;
        ((note + self.shift as i32).clamp(0, 127) as u8, (vel * self.level as f32 / 100.0).round().clamp(0.0, 127.0) as u8, long)
    }
}

impl Song {
    /// Every note a track starts at this moment: which, how hard, for how many ticks.
    pub fn starts(&self, track: usize, at: &At, mut start: impl FnMut(u8, u8, u32)) {
        let (Some(pattern), Some(t)) = (self.patterns.get(at.pattern), self.tracks.get(track)) else { return };
        let Some(part) = pattern.parts.get(track) else { return };
        let quiet = at.mutes >> track & 1 == 1 || t.mute || !t.solo && self.tracks.iter().any(|t| t.solo);
        if quiet || t.level == 0 {
            return;
        }
        let all = pattern.bars.max(1) as i32 * BAR as i32;
        let here = at.tick as i32;
        let lucky = |n: u32| t.chance >= 100 || dice(n, at.turn as u32 + 77 * track as u32) * 100.0 < t.chance as f32;
        if t.arp > 0 {
            let rate = RATES[t.rate as usize % RATES.len()].1;
            if !at.tick.is_multiple_of(rate) || !lucky(at.tick) {
                return;
            }
            // What is held here, lowest first.
            let mut held = [(0u8, 0u8); 16];
            let mut n = 0;
            for o in part.notes.iter().filter(|o| (o.at as u32..o.at as u32 + o.long as u32).contains(&at.tick)) {
                if n < held.len() { held[n] = (o.note, o.vel); n += 1 }
            }
            if n == 0 {
                return;
            }
            held[..n].sort_unstable();
            let many = n * t.span as usize;
            let k = (at.tick / rate) as usize;
            let which = match t.arp {
                1 => k % many,
                2 => many - 1 - k % many,
                3 => { let round = (many * 2).saturating_sub(2).max(1); let q = k % round; if q < many { q } else { round - q } }
                4 => (dice(k as u32, at.turn as u32) * many as f32) as usize,
                _ => many,
            };
            for q in 0..many {
                if q == which || which == many && q < n {
                    let (note, vel) = held[q % n];
                    let (note, vel, long) = t.sent(note as i32 + 12 * (q / n) as i32, vel as f32, rate as f32 * 0.8);
                    if vel > 0 { start(note, vel, long) }
                }
            }
            return;
        }
        for n in &part.notes {
            let r = n.at as u32 * 131 + n.note as u32;
            let loose = t.loose as f32 / 100.0;
            let first = self.swung(n.at) as i32 + t.late as i32 + ((dice(r, at.turn as u32) - 0.3) * loose * 10.0) as i32;
            for e in 0..=t.echo as i32 {
                if (first + e * t.gap as i32 * TICKS as i32).rem_euclid(all) != here || !lucky(r) {
                    continue;
                }
                let vel = n.vel as f32 * 0.62f32.powi(e) * (1.0 - loose * 0.5 * dice(r + 9, at.turn as u32));
                let (note, vel, long) = t.sent(n.note as i32, vel, n.long as f32);
                if vel > 0 { start(note, vel, long) }
            }
        }
    }
}

/// A stretch of the song.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Row {
    pub pattern: u8,
    /// How often; 0: over and over until somebody says go on.
    pub times: u8,
    /// Tracks that are silent in it, a bit each.
    pub mutes: u8,
}

/// Where the music has been sent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cue {
    pub song: bool,
    /// The pattern, or the row of the song.
    pub from: u16,
    /// Since this bar.
    pub since: u32,
    /// What comes from which bar on: song or pattern, which one, when.
    pub next: Option<(bool, u16, u32)>,
}

#[derive(Clone, Debug, PartialEq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Song {
    pub tracks: Vec<Track>,
    pub patterns: Vec<Pattern>,
    pub rows: Vec<Row>,
    /// After the end, from the top.
    pub again: bool,
    /// 0 to 100.
    pub swing: u8,
    /// 0 is C.
    pub key: u8,
    pub scale: u8,
    pub cue: Cue,
}

impl Default for Song {
    fn default() -> Self {
        Self { tracks: vec![Track::default(); TRACKS], patterns: vec![Pattern::default(); PATTERNS], rows: vec![], again: true, swing: 0, key: 0, scale: 0, cue: Cue::default() }
    }
}

pub const SCALES: [(&str, &[u8]); 8] = [
    ("MINOR", &[0, 2, 3, 5, 7, 8, 10]),
    ("MAJOR", &[0, 2, 4, 5, 7, 9, 11]),
    ("PENTA MINOR", &[0, 3, 5, 7, 10]),
    ("PENTA MAJOR", &[0, 2, 4, 7, 9]),
    ("DORIAN", &[0, 2, 3, 5, 7, 9, 10]),
    ("BLUES", &[0, 3, 5, 6, 7, 10]),
    ("HARMONIC", &[0, 2, 3, 5, 7, 8, 11]),
    ("ALL NOTES", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
];

/// Where the music is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    pub pattern: usize,
    pub row: Option<usize>,
    /// Within the pattern.
    pub tick: u32,
    pub mutes: u8,
    /// How often this row has come round already.
    pub turn: u64,
    /// The bar this time round the pattern ends.
    pub end: u32,
}

impl Song {
    /// Whatever came in from outside, made fit to play.
    pub fn fixed(mut self) -> Self {
        self.tracks.resize(TRACKS, Track::default());
        self.patterns.resize(PATTERNS, Pattern::default());
        self.tracks = self.tracks.into_iter().map(Track::fixed).collect();
        for p in &mut self.patterns {
            p.bars = p.bars.clamp(1, MOST_BARS);
            p.parts.resize(TRACKS, Part::default());
            p.parts.iter_mut().for_each(Part::fix);
        }
        self.rows.truncate(MOST_ROWS);
        self.rows.iter_mut().for_each(|r| r.pattern %= PATTERNS as u8);
        self.swing = self.swing.min(100);
        self.key %= 12;
        self.scale %= SCALES.len() as u8;
        self
    }

    fn long(&self, pattern: usize) -> u64 {
        self.patterns.get(pattern).map_or(1, |p| p.bars.clamp(1, MOST_BARS) as u64) * BAR
    }

    /// What plays at a tick since the start.
    pub fn at(&self, tick: u64) -> Option<At> {
        let bar = tick / BAR;
        let (song, from, since) = match self.cue.next {
            Some(n) if bar >= n.2 as u64 => n,
            _ => (self.cue.song, self.cue.from, self.cue.since),
        };
        // (A clock that was set back starts over from there.)
        let since = if since as u64 > bar { 0 } else { since as u64 };
        let mut t = tick - since * BAR;
        let here = |pattern: usize, row: Option<usize>, t: u64, mutes: u8| {
            let long = self.long(pattern);
            At { pattern, row, tick: (t % long) as u32, mutes, turn: t / long, end: ((tick - t % long + long) / BAR) as u32 }
        };
        if !song {
            return Some(here((from as usize).min(PATTERNS - 1), None, t, 0));
        }
        let mut first = from as usize;
        for round in 0..2 {
            for (n, r) in self.rows.iter().enumerate().skip(first) {
                let long = self.long(r.pattern as usize) * r.times as u64;
                if r.times == 0 || t < long {
                    return Some(here(r.pattern as usize, Some(n), t, r.mutes));
                }
                t -= long;
            }
            let all: u64 = self.rows.iter().map(|r| self.long(r.pattern as usize) * r.times as u64).sum();
            if !self.again || self.rows.is_empty() {
                return None;
            }
            if round == 0 && self.rows.iter().all(|r| r.times > 0) {
                t %= all.max(1);
            }
            first = 0;
        }
        None
    }

    /// Sends the music somewhere else from `bar` on; it is `now` now.
    pub fn send(&mut self, song: bool, from: u16, bar: u32, now: u32) {
        if let Some(n) = self.cue.next.take_if(|n| n.2 <= now) {
            (self.cue.song, self.cue.from, self.cue.since) = n;
        }
        self.cue.next = Some((song, from, bar.max(now)));
    }

    /// Back to the start of what was playing, as when play is pressed.
    pub fn rewind(&mut self) {
        if let Some(n) = self.cue.next.take() {
            (self.cue.song, self.cue.from) = (n.0, n.1);
        }
        self.cue.since = 0;
        if self.cue.song {
            self.cue.from = 0;
        }
    }

    /// When a note sounds: every second step is late when it swings.
    pub fn swung(&self, at: u16) -> u32 {
        let at = at as u32;
        if (at / TICKS) % 2 == 1 { at + self.swing as u32 * TICKS * 2 / 300 } else { at }
    }

    pub fn in_scale(&self, note: u8) -> bool {
        SCALES[self.scale as usize % SCALES.len()].1.contains(&((note + 12 - self.key % 12) % 12))
    }
}

impl Part {
    pub fn fix(&mut self) {
        let most = MOST_BARS as u32 * STEPS * TICKS;
        self.notes.truncate(MOST_NOTES);
        for n in &mut self.notes {
            n.note = n.note.min(127);
            n.vel = n.vel.clamp(1, 127);
            n.at = n.at.min(most as u16 - 1);
            n.long = n.long.clamp(1, most as u16);
        }
        self.lanes.truncate(MOST_LANES);
        for l in &mut self.lanes {
            l.knob = l.knob.chars().filter(|c| !c.is_control()).take(24).collect();
            l.steps.resize(MOST_BARS as usize * STEPS as usize, REST);
            l.steps.iter_mut().for_each(|v| if *v != REST { *v = (*v).min(FULL) });
        }
    }
}

fn name(words: &str) -> String {
    words.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(12).collect::<String>().to_ascii_uppercase()
}

// ---- Down a cable --------------------------------------------------------------------------

/// What a MIDI cable carries, one of these a frame. (Plugged into a loudspeaker it crackles.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Off(u8),
    On(u8, u8),
    /// A setting by number, and how far round, 0 to [`FULL`].
    Knob(u8, u8),
    /// The setting is its owner's again.
    Free(u8),
}

/// All of it fits what a sample can hold exactly.
const SMALL: f32 = 1.0 / (1 << 21) as f32;

impl Event {
    pub fn pack(self) -> f32 {
        let (kind, a, b) = match self {
            Event::Off(n) => (1u32, n, 0),
            Event::On(n, v) => (2, n, v),
            Event::Knob(n, v) => (3, n, v),
            Event::Free(n) => (4, n, 0),
        };
        (kind << 16 | (a as u32) << 8 | b as u32) as f32 * SMALL
    }

    pub fn unpack(v: f32) -> Option<Self> {
        let k = v / SMALL;
        if !(65536.0..327_680.0).contains(&k) || k.fract() != 0.0 {
            return None;
        }
        let k = k as u32;
        let (a, b) = ((k >> 8) as u8, k as u8);
        Some(match k >> 16 {
            1 => Event::Off(a & 127),
            2 => Event::On(a & 127, b.min(127)),
            3 => Event::Knob(a, b.min(FULL)),
            _ => Event::Free(a),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cable_carries_it_all_exactly() {
        for a in 0..=255u8 {
            for e in [Event::Off(a & 127), Event::On(a & 127, 100), Event::Knob(a, 250), Event::Free(a)] {
                assert_eq!(Event::unpack(e.pack()), Some(e));
            }
        }
        for v in [0.0, 1.0, -0.1, 0.0312, f32::NAN, 8.0] {
            assert_eq!(Event::unpack(v), None, "{v}");
        }
    }

    #[test]
    fn a_track_changes_what_it_sends() {
        let mut s = Song::default();
        let tone = |at: u32, note: u8| Tone { at: (at * TICKS) as u16, long: 96, note, vel: 100 };
        s.patterns[0].parts[0].notes = vec![tone(0, 60), tone(0, 64), tone(0, 67), tone(8, 60)];
        let all = |s: &Song| (0..BAR).flat_map(|t| { let mut v = vec![]; s.starts(0, &s.at(t).unwrap(), |n, h, l| v.push((t, n, h, l))); v }).collect::<Vec<_>>();
        assert_eq!(all(&s).len(), 4);
        s.tracks[0].shift = 12;
        s.tracks[0].level = 50;
        assert_eq!(all(&s)[0], (0, 72, 50, 96));
        s.tracks[0] = Track { echo: 2, gap: 2, ..Track::default() };
        assert_eq!(all(&s).len(), 12);
        s.tracks[0] = Track { arp: 1, ..Track::default() };
        assert_eq!(all(&s).iter().map(|n| (n.0 / TICKS as u64, n.1)).collect::<Vec<_>>(), [(0, 60), (1, 64), (2, 67), (3, 60), (8, 60), (9, 60), (10, 60), (11, 60)]);
        s.tracks[0] = Track { late: -6, ..Track::default() };
        assert_eq!(all(&s)[3].0, BAR - 6);
        s.tracks[0] = Track { chance: 0, ..Track::default() };
        assert!(all(&s).is_empty());
        s.tracks[0] = Track::default();
        s.tracks[1].solo = true;
        assert!(all(&s).is_empty());
    }

    #[test]
    fn a_song_goes_where_it_says() {
        let mut s = Song::default();
        s.patterns[1].bars = 2;
        s.rows = vec![Row { pattern: 0, times: 2, mutes: 0 }, Row { pattern: 1, times: 1, mutes: 4 }];
        s.cue.song = true;
        let at = |s: &Song, bar: u64| s.at(bar * BAR + 5).map(|a| (a.pattern, a.row, a.tick, a.end));
        assert_eq!(at(&s, 0), Some((0, Some(0), 5, 1)));
        assert_eq!(at(&s, 1), Some((0, Some(0), 5, 2)));
        assert_eq!(at(&s, 3), Some((1, Some(1), BAR as u32 + 5, 4)));
        assert_eq!(at(&s, 4), Some((0, Some(0), 5, 5)), "from the top");
        assert_eq!(at(&s, 4_000_003), Some((1, Some(1), BAR as u32 + 5, 4_000_004)));
        s.again = false;
        assert_eq!(at(&s, 4), None);
        // Waiting for somebody to say go.
        s.rows[0].times = 0;
        assert_eq!(at(&s, 900), Some((0, Some(0), 5, 901)));
        s.send(true, 1, 901, 900);
        assert_eq!(at(&s, 900), Some((0, Some(0), 5, 901)));
        assert_eq!(at(&s, 902), Some((1, Some(1), BAR as u32 + 5, 903)));
        assert_eq!(at(&s, 903), None);
        s.send(false, 3, 910, 905);
        assert_eq!(s.cue.since, 901);
        assert_eq!(at(&s, 911), Some((3, None, 5, 912)));
        s.rewind();
        assert_eq!(at(&s, 0), Some((3, None, 5, 1)));
        s.rows.clear();
        s.cue = Cue { song: true, ..Cue::default() };
        s.again = true;
        assert_eq!(at(&s, 0), None);
    }
}
