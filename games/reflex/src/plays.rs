//! Reads the keepers' plays ([`crate::book`]): eighteen keepers, their phases, moves and voices.
//!
//! ```text
//! keeper  key           name, about, hint, life, reach
//! phase / stand         its name
//! move    name | pose | call | steps: warning, making it, standing open
//! does    rush N, summon KIND N, webs N, decoys N, marks N, swap AT, rewind AT or order N
//! again   a move of an earlier phase, with so many times the shots
//! voice   words in any order:
//!   from     me, moon, all, posts, top, floor, left, right, round RADIUS, trail, drops
//!   shape    ring N, fan N STEP, spokes N LONG, row GAP, rain N
//!   towards  aimed, held, down, up, spin; tilt and turn (a beat) in radians
//!   beat     wait N, every N, times N        pace  speed, gain (a beat)
//!   color    red, gold, door HALF, turns, nth N
//!   way out  hole HALF, slide STEP (a beat)
//!   flight   straight, sway, curl TURN, rebound, fuse N, back N, hang N N, thaw N N, gather GROWTH
//!   petals   petals N DEPTH
//! ```

use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum From {
    Me,
    Moon,
    All,
    Posts,
    Top,
    Floor,
    Left,
    Right,
    Round(f32),
    Trail,
    Drops,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Ring(u16),
    Fan(u16, f32),
    Spokes(u16, u16),
    Row(f32),
    Rain(u16),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Towards {
    /// At where they are now.
    Aimed,
    /// At where they were as the move began.
    Held,
    Spin,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hue {
    Red,
    Gold,
    /// Red, but gold this near to the player.
    Door(f32),
    /// One beat gold, the next red.
    Turns,
    Nth(u16),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Straight,
    Sway,
    Curl(f32),
    Rebound,
    Fuse(f32),
    Back(f32),
    Hang(f32, f32),
    Thaw(f32, f32),
    Gather(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Voice {
    pub from: From,
    pub shape: Shape,
    pub towards: Towards,
    pub tilt: f32,
    pub turn: f32,
    pub wait: u16,
    pub every: u16,
    pub times: u16,
    pub speed: f32,
    pub gain: f32,
    pub hue: Hue,
    pub hole: f32,
    pub slide: f32,
    pub way: Way,
    pub petals: (f32, f32),
}

const VOICE: Voice = Voice { from: From::Me, shape: Shape::Fan(1, 0.0), towards: Towards::Aimed, tilt: 0.0, turn: 0.0, wait: 0, every: 30, times: 1, speed: 1.0, gain: 0.0, hue: Hue::Red, hole: 0.0, slide: 0.0, way: Way::Straight, petals: (0.0, 0.0) };

impl Voice {
    /// The beats this voice has between two moments of a move.
    pub fn beats(&self, from: u16, to: u16) -> impl Iterator<Item = u16> {
        let (wait, every) = (self.wait, self.every.max(1));
        (0..self.times).filter(move |n| (from..to).contains(&(wait + n * every)))
    }

    /// The same with so many times the shots.
    pub fn thicker(&self, k: f32) -> Voice {
        let n = |c: u16| if c < 3 { c } else { (c as f32 * k).round() as u16 };
        let shape = match self.shape {
            Shape::Ring(c) => Shape::Ring(n(c)),
            Shape::Fan(c, step) => Shape::Fan(n(c), step * c as f32 / n(c).max(1) as f32),
            Shape::Spokes(c, long) => Shape::Spokes(n(c), long),
            Shape::Row(gap) => Shape::Row((gap / k).max(9.0)),
            Shape::Rain(c) => Shape::Rain(n(c)),
        };
        // Turning arms come quicker instead, so that they stay arms.
        Voice { shape, ..*self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    Nothing,
    Rush(u8),
    Summon(u8),
    Webs(u8),
    Decoys(u8),
    Marks(u8),
    Swap(u16),
    Rewind(u16),
    Order(u8),
}

#[derive(Clone, Debug)]
pub struct Move {
    pub name: &'static str,
    pub pose: &'static str,
    pub call: &'static str,
    pub windup: u16,
    pub steps: u16,
    pub open: u16,
    pub does: Does,
    pub voices: Vec<Voice>,
}

#[derive(Clone, Debug)]
pub struct Phase {
    pub name: &'static str,
    pub moves: Vec<Move>,
}

#[derive(Clone, Debug, Default)]
pub struct Play {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub hint: &'static str,
    pub life: f32,
    pub reach: f32,
    pub phases: Vec<Phase>,
}

/// All eighteen, in the order they come.
pub fn plays() -> &'static [Play] {
    static PLAYS: OnceLock<Vec<Play>> = OnceLock::new();
    PLAYS.get_or_init(|| match parse(crate::book::BOOK) {
        Ok(plays) => plays,
        Err(why) => panic!("the keepers' plays: {why}"),
    })
}

pub const POSES: [&str; 23] = ["shiver", "breathe", "beat", "draw", "coil", "flat", "swing", "sway", "shake", "hop", "droop", "rise", "stretch", "quarter", "lean", "spin", "sweep", "bow", "shrink", "lunge", "step", "still", "tilt"];
pub const CALLS: [&str; 8] = ["tick", "step", "jump", "open", "technique", "drill", "fail", "fire"];

pub fn parse(text: &'static str) -> Result<Vec<Play>, String> {
    let mut plays: Vec<Play> = Vec::new();
    for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let fail = |what: &str| format!("line {}: {what}: {line}", n + 1);
        let (word, rest) = line.trim().split_once(char::is_whitespace).unwrap_or((line, ""));
        let rest = rest.trim();
        if word == "keeper" {
            plays.push(Play { key: rest, ..Play::default() });
            continue;
        }
        let play = plays.last_mut().ok_or_else(|| fail("no keeper yet"))?;
        let number = |s: &str| s.parse::<f32>().map_err(|_| fail("not a number"));
        match word {
            "name" => play.name = rest,
            "about" => play.about = rest,
            "hint" => play.hint = rest,
            "life" => play.life = number(rest)?,
            "reach" => play.reach = number(rest)?,
            "phase" | "stand" => play.phases.push(Phase { name: rest, moves: Vec::new() }),
            "again" => {
                let (name, times) = rest.rsplit_once(' ').ok_or_else(|| fail("how much?"))?;
                let k = number(times)?;
                let mut again = play.phases.iter().flat_map(|p| &p.moves).find(|m| m.name == name).cloned().ok_or_else(|| fail("no such move"))?;
                again.voices.iter_mut().for_each(|v| *v = v.thicker(k));
                play.phases.last_mut().ok_or_else(|| fail("no phase"))?.moves.push(again);
            }
            "move" => {
                let parts: Vec<&str> = rest.split('|').map(str::trim).collect();
                let [name, pose, call, steps] = parts[..] else { return Err(fail("four parts")) };
                let steps: Vec<u16> = steps.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let [windup, steps, open] = steps[..] else { return Err(fail("three times")) };
                if !POSES.contains(&pose) || !CALLS.contains(&call) {
                    return Err(fail("no such pose or call"));
                }
                play.phases.last_mut().ok_or_else(|| fail("no phase"))?.moves.push(Move { name, pose, call, windup, steps, open, does: Does::Nothing, voices: Vec::new() });
            }
            "does" | "voice" => {
                let m = play.phases.last_mut().and_then(|p| p.moves.last_mut()).ok_or_else(|| fail("no move"))?;
                let mut words = rest.split_whitespace();
                if word == "voice" {
                    m.voices.push(voice(&mut words).ok_or_else(|| fail("what is this"))?);
                } else {
                    let what = words.next().unwrap_or("");
                    let n = words.next_back().and_then(|s| s.parse::<u16>().ok()).ok_or_else(|| fail("how many"))?;
                    m.does = match what {
                        "rush" => Does::Rush(n as u8),
                        "summon" => Does::Summon(n as u8),
                        "webs" => Does::Webs(n as u8),
                        "decoys" => Does::Decoys(n as u8),
                        "marks" => Does::Marks(n as u8),
                        "order" => Does::Order(n as u8),
                        "swap" => Does::Swap(n),
                        "rewind" => Does::Rewind(n),
                        _ => return Err(fail("does what")),
                    };
                }
            }
            _ => return Err(fail("what is this")),
        }
    }
    Ok(plays)
}

fn voice<'a>(words: &mut impl Iterator<Item = &'a str>) -> Option<Voice> {
    let mut v = VOICE;
    while let Some(word) = words.next() {
        let mut n = || words.next()?.parse::<f32>().ok();
        match word {
            "ring" => v.shape = Shape::Ring(n()? as u16),
            "fan" => v.shape = Shape::Fan(n()? as u16, n()?),
            "spokes" => v.shape = Shape::Spokes(n()? as u16, n()? as u16),
            "row" => v.shape = Shape::Row(n()?),
            "rain" => v.shape = Shape::Rain(n()? as u16),
            "aimed" => v.towards = Towards::Aimed,
            "held" | "down" | "up" => v.towards = Towards::Held,
            "spin" => v.towards = Towards::Spin,
            "tilt" => v.tilt = n()?,
            "turn" => v.turn = n()?,
            "wait" => v.wait = n()? as u16,
            "every" => v.every = n()? as u16,
            "times" => v.times = n()? as u16,
            "speed" => v.speed = n()?,
            "gain" => v.gain = n()?,
            "red" => v.hue = Hue::Red,
            "gold" => v.hue = Hue::Gold,
            "door" => v.hue = Hue::Door(n()?),
            "turns" => v.hue = Hue::Turns,
            "nth" => v.hue = Hue::Nth(n()? as u16),
            "hole" => v.hole = n()?,
            "slide" => v.slide = n()?,
            "straight" => v.way = Way::Straight,
            "sway" => v.way = Way::Sway,
            "curl" => v.way = Way::Curl(n()?),
            "rebound" => v.way = Way::Rebound,
            "fuse" => v.way = Way::Fuse(n()?),
            "back" => v.way = Way::Back(n()?),
            "hang" => v.way = Way::Hang(n()?, n()?),
            "thaw" => v.way = Way::Thaw(n()?, n()?),
            "gather" => v.way = Way::Gather(n()?),
            "petals" => v.petals = (n()?, n()?),
            "from" => {
                v.from = match words.next()? {
                    "me" => From::Me,
                    "moon" => From::Moon,
                    "all" => From::All,
                    "posts" => From::Posts,
                    "top" => From::Top,
                    "floor" => From::Floor,
                    "left" => From::Left,
                    "right" => From::Right,
                    "round" => From::Round(words.next()?.parse().ok()?),
                    "trail" => From::Trail,
                    "drops" => From::Drops,
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_of_the_book_is_read_and_every_move_throws_something() {
        let plays = plays();
        assert_eq!(plays.len(), 18);
        for p in plays {
            assert!(!p.name.is_empty() && !p.hint.is_empty() && p.life > 50.0 && p.phases.len() == 4, "{}", p.key);
            for m in p.phases.iter().flat_map(|p| &p.moves) {
                assert!(!m.voices.is_empty() && m.windup >= 30 && m.open >= 38, "{} {}", p.name, m.name);
                for v in &m.voices {
                    let last = v.wait + v.every * (v.times - 1);
                    assert!(last < m.steps || matches!(m.does, Does::Rush(_)), "{} {}: a beat at {last} of {}", p.name, m.name, m.steps);
                    assert_eq!(v.beats(0, 1000).count(), v.times as usize);
                }
            }
        }
    }
}
