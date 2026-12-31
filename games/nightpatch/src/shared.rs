//! Things several people sit down at: the studio computer and the games table. Who sits there
//! and in which order, whose turn it is, and what is on the screen or the board. All of it is
//! plain data that only [`Say`]s change, so everybody sees the same.

use crate::{
    cabinet::{Cab, Stage},
    tables::{Game, Move},
};
use oz_rack::score::{BAR, FULL, Lane, MOST_LANES, MOST_NOTES, PATTERNS, Part, Pattern, REST, Row, STEPS, Song, TRACKS, Tone, Track};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shared {
    /// Who sits here. At the computer the first has the mouse; at a table they are the players.
    pub queue: Vec<u8>,
    pub what: What,
    /// Goes up with every change, for whoever draws it.
    pub rev: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum What {
    Song(Box<Song>, View),
    Game(Box<Game>),
    /// An arcade machine, and what each player holds down.
    Arcade(Box<Cab>, [u8; 2]),
}

/// What the computer's screen shows: the same for everybody who looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct View {
    /// 0: notes, 1: the song, 2: tracks.
    pub tab: u8,
    pub track: u8,
    pub pattern: u8,
    /// How many bars are in sight, and which of these pages.
    pub zoom: u8,
    pub page: u8,
    /// The lowest note in sight.
    pub low: u8,
    /// Only notes of the scale.
    pub fold: bool,
    /// The other tracks shine through.
    pub ghosts: bool,
    /// 0: how hard; from 1 on the knobs.
    pub lane: u8,
    /// Pen, picker, rubber.
    pub tool: u8,
    /// The grid notes keep to: which of `computer::SNAPS`.
    pub snap: u8,
    /// What a new note is: how long in ticks, how hard, and which chord it brings along.
    pub long: u16,
    pub vel: u8,
    pub chord: u8,
    pub row: u8,
    pub rec: bool,
    /// Which knobs of what is plugged in are in sight.
    pub panel: u8,
    /// Where the pointer is, in thousandths.
    pub mouse: [u16; 2],
}

impl Default for View {
    fn default() -> Self {
        Self { tab: 0, track: 0, pattern: 0, zoom: 2, page: 0, low: 48, fold: false, ghosts: true, lane: 0, tool: 0, snap: 2, long: 24, vel: 100, chord: 0, row: 0, rec: false, panel: 0, mouse: [500, 500] }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Say {
    Sit(u8),
    Leave(u8),
    /// The mouse goes to whoever waits longest.
    Pass,
    View(View),
    Song(Edit),
    /// `seat`: which player moves.
    Play { seat: u8, go: Move },
    /// How the game in an arcade machine stands, from whoever runs it: the first who came.
    Frame(Box<Cab>),
    /// What a player at an arcade machine holds down now.
    Hands { seat: u8, bits: u8 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Edit {
    /// Notes put in; one that is at the same place already is replaced.
    Add { pattern: u8, track: u8, notes: Vec<Tone> },
    Cut { pattern: u8, track: u8, notes: Vec<(u16, u8)> },
    Part { pattern: u8, track: u8, part: Part },
    Step { pattern: u8, track: u8, lane: u8, step: u8, value: u8 },
    /// A knob is moved by this part from now on, or no longer.
    Knob { pattern: u8, track: u8, knob: String, on: bool },
    Pattern { to: u8, pattern: Box<Pattern> },
    Bars { pattern: u8, bars: u8 },
    /// Its name, and everything done to it on the way out.
    Track { track: u8, to: Track },
    Rows(Vec<Row>),
    Set { again: bool, swing: u8, key: u8, scale: u8 },
    Cue { song: bool, from: u16, bar: u32, now: u32 },
    All(Box<Song>),
}

/// What something has on it when it is new, if people sit down at it.
pub fn new(key: &str) -> Option<Box<Shared>> {
    let what = match key {
        "computer" => What::Song(Box::default(), View::default()),
        "games_table" => What::Game(Box::default()),
        "dartboard" => What::Game(Box::new(Game::darts())),
        "pinball" => What::Arcade(Box::new(Cab::pinball()), [0; 2]),
        k if crate::arcade::is_arcade(k) => What::Arcade(Box::default(), [0; 2]),
        _ => return None,
    };
    Some(Box::new(Shared { queue: vec![], what, rev: 0 }))
}

impl Shared {
    /// From outside: whatever is wrong with it is put right.
    pub fn fixed(mut self, key: &str) -> Option<Self> {
        self.queue.truncate(crate::session::MOST);
        self.what = match (key, self.what) {
            ("computer", What::Song(s, v)) => What::Song(Box::new(s.fixed()), v.fixed()),
            ("games_table" | "dartboard", What::Game(g)) => What::Game(Box::new(g.fixed()?)),
            (k, What::Arcade(c, h)) if crate::arcade::is_arcade(k) => What::Arcade(Box::new(c.fixed()?), h),
            _ => return new(key).map(|s| *s),
        };
        Some(self)
    }

    pub fn song(&self) -> Option<(&Song, View)> {
        match &self.what { What::Song(s, v) => Some((s, *v)), _ => None }
    }

    pub fn game(&self) -> Option<&Game> {
        match &self.what { What::Game(g) => Some(g), _ => None }
    }

    pub fn arcade(&self) -> Option<(&Cab, &[u8; 2])> {
        match &self.what { What::Arcade(c, h) => Some((c, h)), _ => None }
    }

    pub fn seat(&self, who: u8) -> Option<usize> {
        self.queue.iter().position(|w| *w == who)
    }

    /// Whether `who` may say that. The host (0) moves for players who are not people, and can
    /// take the mouse from somebody who fell asleep.
    pub fn allows(&self, who: u8, say: &Say) -> bool {
        match say {
            Say::Sit(w) => *w == who,
            Say::Leave(w) => *w == who || who == 0,
            Say::Pass => self.seat(who) == Some(0) || who == 0,
            Say::View(_) | Say::Song(_) | Say::Frame(_) => self.seat(who) == Some(0),
            Say::Hands { seat, .. } => self.seat(who) == Some(*seat as usize),
            Say::Play { seat, go } => match go {
                // (Another game, or the same again: anybody who sits there.)
                Move::New { .. } => self.seat(who).is_some(),
                _ => self.queue.get(*seat as usize).map_or(who == 0, |w| *w == who),
            },
        }
    }

    pub fn apply(&mut self, say: &Say) -> bool {
        let done = match (say, &mut self.what) {
            (Say::Sit(who), _) if self.queue.contains(who) || self.queue.len() >= crate::session::MOST => false,
            (Say::Sit(who), _) => {
                self.queue.push(*who);
                true
            }
            (Say::Leave(who), _) => {
                let n = self.queue.len();
                self.queue.retain(|w| w != who);
                if let What::Arcade(cab, hands) = &mut self.what {
                    *hands = [0; 2];
                    if self.queue.is_empty() { cab.stage = Stage::Choose }
                }
                n != self.queue.len()
            }
            (Say::Pass, What::Song(..)) if self.queue.len() > 1 => {
                self.queue.rotate_left(1);
                true
            }
            (Say::View(v), What::Song(_, view)) => {
                *view = v.fixed();
                true
            }
            (Say::Song(edit), What::Song(song, _)) => edit.apply(song),
            (Say::Play { seat, go }, What::Game(g)) => g.play(*seat as usize, *go),
            (Say::Frame(new), What::Arcade(cab, _)) => match (**new).clone().fixed() {
                // (A pinball table stays one.)
                Some(new) if (new.game == crate::cabinet::Kind::Pinball) == (cab.game == crate::cabinet::Kind::Pinball) => {
                    **cab = new;
                    true
                }
                _ => false,
            },
            (Say::Hands { seat, bits }, What::Arcade(_, hands)) if *seat < 2 => {
                hands[*seat as usize] = *bits;
                true
            }
            _ => false,
        };
        if done {
            self.rev = self.rev.wrapping_add(1);
        }
        done
    }

    pub fn undo(&self, say: &Say) -> Option<Say> {
        match (say, &self.what) {
            (Say::Song(edit), What::Song(song, _)) => edit.undo(song).map(Say::Song),
            _ => None,
        }
    }
}

impl View {
    pub fn fixed(mut self) -> Self {
        self.track = self.track.min(TRACKS as u8 - 1);
        self.pattern = self.pattern.min(PATTERNS as u8 - 1);
        self.zoom = if matches!(self.zoom, 1 | 2 | 4 | 8) { self.zoom } else { 2 };
        self.page = self.page.min(8 / self.zoom - 1);
        (self.tab, self.tool, self.snap, self.chord) = (self.tab.min(2), self.tool.min(2), self.snap.min(7), self.chord.min(7));
        self.vel = self.vel.clamp(1, 127);
        self.low = self.low.min(104);
        self.lane = self.lane.min(MOST_LANES as u8);
        self.long = self.long.clamp(1, 1536);
        self.mouse = self.mouse.map(|m| m.min(1000));
        self
    }
}

impl Edit {
    fn part<'a>(&self, song: &'a mut Song) -> Option<&'a mut Part> {
        let (p, t) = self.place()?;
        song.patterns.get_mut(p as usize)?.parts.get_mut(t as usize)
    }

    fn place(&self) -> Option<(u8, u8)> {
        match self {
            Edit::Add { pattern, track, .. } | Edit::Cut { pattern, track, .. } | Edit::Part { pattern, track, .. } | Edit::Step { pattern, track, .. } | Edit::Knob { pattern, track, .. } => Some((*pattern, *track)),
            _ => None,
        }
    }

    pub fn apply(&self, song: &mut Song) -> bool {
        match self {
            Edit::Add { notes, .. } => {
                let Some(p) = self.part(song) else { return false };
                for n in notes {
                    p.notes.retain(|o| (o.at, o.note) != (n.at, n.note));
                    if p.notes.len() < MOST_NOTES {
                        p.notes.push(*n);
                    }
                }
                p.notes.sort_by_key(|n| (n.at, n.note));
                p.fix();
                true
            }
            Edit::Cut { notes, .. } => {
                let Some(p) = self.part(song) else { return false };
                let n = p.notes.len();
                p.notes.retain(|o| !notes.contains(&(o.at, o.note)));
                n != p.notes.len()
            }
            Edit::Part { part, .. } => {
                let Some(p) = self.part(song) else { return false };
                p.clone_from(part);
                p.fix();
                true
            }
            Edit::Step { lane, step, value, .. } => {
                let Some(v) = self.part(song).and_then(|p| p.lanes.get_mut(*lane as usize)?.steps.get_mut(*step as usize)) else { return false };
                *v = if *value == REST { REST } else { (*value).min(FULL) };
                true
            }
            Edit::Knob { knob, on, .. } => {
                let Some(p) = self.part(song) else { return false };
                let there = p.lanes.iter().position(|l| l.knob == *knob);
                match (there, on) {
                    (None, true) if p.lanes.len() < MOST_LANES => p.lanes.push(Lane { knob: knob.clone(), at: 0, steps: vec![] }),
                    (Some(n), false) => drop(p.lanes.remove(n)),
                    _ => return false,
                }
                p.fix();
                true
            }
            Edit::Pattern { to, pattern } => {
                let Some(p) = song.patterns.get_mut(*to as usize) else { return false };
                p.clone_from(pattern);
                *song = std::mem::take(song).fixed();
                true
            }
            Edit::Bars { pattern, bars } => song.patterns.get_mut(*pattern as usize).map(|p| p.bars = (*bars).clamp(1, oz_rack::score::MOST_BARS)).is_some(),
            Edit::Track { track, to } => {
                let Some(t) = song.tracks.get_mut(*track as usize) else { return false };
                t.clone_from(to);
                *song = std::mem::take(song).fixed();
                true
            }
            Edit::Rows(rows) => {
                song.rows.clone_from(rows);
                *song = std::mem::take(song).fixed();
                true
            }
            Edit::Set { again, swing, key, scale } => {
                (song.again, song.swing, song.key, song.scale) = (*again, *swing, *key, *scale);
                *song = std::mem::take(song).fixed();
                true
            }
            Edit::Cue { song: whole, from, bar, now } => {
                song.send(*whole, *from, *bar, *now);
                true
            }
            Edit::All(all) => {
                *song = (**all).clone().fixed();
                true
            }
        }
    }

    pub fn undo(&self, song: &Song) -> Option<Edit> {
        Some(match self {
            Edit::Pattern { to, .. } => Edit::Pattern { to: *to, pattern: Box::new(song.patterns.get(*to as usize)?.clone()) },
            Edit::Bars { pattern, .. } => Edit::Bars { pattern: *pattern, bars: song.patterns.get(*pattern as usize)?.bars },
            Edit::Track { track, .. } => Edit::Track { track: *track, to: song.tracks.get(*track as usize)?.clone() },
            Edit::Rows(_) => Edit::Rows(song.rows.clone()),
            Edit::Set { .. } => Edit::Set { again: song.again, swing: song.swing, key: song.key, scale: song.scale },
            Edit::Cue { .. } => return None,
            Edit::All(_) => Edit::All(Box::new(song.clone())),
            _ => {
                let (pattern, track) = self.place()?;
                Edit::Part { pattern, track, part: song.patterns.get(pattern as usize)?.parts.get(track as usize)?.clone() }
            }
        })
    }
}

/// The bar the music is in after so many beats.
pub fn bar_of(beat: f64) -> u32 {
    (tick_of(beat) / BAR) as u32
}

pub fn tick_of(beat: f64) -> u64 {
    (beat.max(0.0) * (BAR / 4) as f64 + 1e-6) as u64
}

/// Steps in a pattern.
pub fn steps(p: &Pattern) -> u32 {
    p.bars as u32 * STEPS
}
