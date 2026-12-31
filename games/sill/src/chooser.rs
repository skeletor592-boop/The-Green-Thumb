//! Choosing what to have in the hand: one button, and everything there is branches out before the
//! player. Pots and seeds are branches of their own, with each kind on a twig.
//!
//! This is where the twigs are and which is chosen; `scene/twigs.rs` draws them.

use crate::{plants::{PotKind, Species}, play::{DRY, Pick, Play, SOIL_FOR_SEED, Tool}};
use glam::Vec2;
use std::f32::consts::PI;

/// How far the pointer has to move away from the middle to mean something.
const MEANT: f32 = 0.3;

/// What branches out just now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Chooser {
    /// The tool whose kinds are shown; none on the first branches.
    pub of: Option<Tool>,
    /// Which twig is chosen, from the left.
    pub at: usize,
    /// Where the pointer is, up and right of the middle.
    pointer: Vec2,
}

/// How many kinds of a tool there are to choose from; none if there is only the tool.
pub fn kinds(of: Tool) -> Option<usize> {
    match of {
        Tool::Pots => Some(PotKind::ALL.len()),
        Tool::Seeds => Some(Species::ALL.len()),
        _ => None,
    }
}

/// Where twig `i` of `many` ends: a fan about the middle, half as high as it is wide.
pub fn twig(i: usize, many: usize) -> Vec2 {
    /// As much of the half circle is left free at either side.
    const EDGE: f32 = 0.05;
    let t = if many < 2 { 0.5 } else { i as f32 / (many - 1) as f32 };
    let turn = PI * (1.0 - EDGE - t * (1.0 - 2.0 * EDGE));
    Vec2::new(turn.cos() * 1.35, turn.sin())
}

impl Chooser {
    /// Opens on what suits the pot that is looked at.
    pub fn open(p: &Play) -> Self {
        let tool = match p.aimed() {
            Some(pot) => match &pot.plant {
                Some(plant) if !plant.dead && pot.wet < DRY * 2.0 => Tool::Water,
                Some(_) => Tool::Hands,
                None if pot.soil < SOIL_FOR_SEED => Tool::Soil,
                None => Tool::Seeds,
            },
            None => p.tool,
        };
        Self { of: None, at: Tool::ALL.iter().position(|t| *t == tool).unwrap_or(0), pointer: Vec2::ZERO }
    }

    pub fn many(&self) -> usize {
        self.of.and_then(kinds).unwrap_or(Tool::ALL.len())
    }

    /// What the chosen twig holds.
    pub fn pick(&self) -> Pick {
        match self.of {
            Some(tool) => Pick { tool, kind: Some(self.at) },
            None => Pick { tool: Tool::ALL[self.at.min(Tool::ALL.len() - 1)], kind: None },
        }
    }

    /// Moves the pointer. The twig nearest to where it points is chosen.
    pub fn point(&mut self, by: Vec2) {
        self.pointer = (self.pointer + by).clamp_length_max(1.0);
        if self.pointer.length() < MEANT {
            return;
        }
        let way = self.pointer.normalize_or_zero();
        let near = |i: usize| twig(i, self.many()).normalize_or_zero().dot(way);
        self.at = (0..self.many()).max_by(|a, b| near(*a).total_cmp(&near(*b))).unwrap_or(self.at);
    }

    /// A stick points for itself, without going there bit by bit.
    pub fn stick(&mut self, at: Vec2) {
        if at.length() > MEANT {
            self.pointer = Vec2::ZERO;
            self.point(at);
        }
    }

    pub fn step(&mut self, by: i32) {
        self.at = (self.at as i32 + by).rem_euclid(self.many() as i32) as usize;
        self.pointer = Vec2::ZERO;
    }

    /// Takes what is chosen. Nothing yet, if that branches out itself.
    pub fn take(&mut self, p: &Play) -> Option<Pick> {
        let pick = self.pick();
        if self.of.is_none() && kinds(pick.tool).is_some() {
            let now = if pick.tool == Tool::Pots { p.pot_kind } else { p.seed_kind };
            *self = Self { of: Some(pick.tool), at: now, pointer: Vec2::ZERO };
            return None;
        }
        Some(pick)
    }

    /// Back to the first branches. False from there: then it closes.
    pub fn back(&mut self) -> bool {
        let Some(tool) = self.of.take() else { return false };
        self.step(0);
        self.at = Tool::ALL.iter().position(|t| *t == tool).unwrap_or(0);
        true
    }

    /// The name of what is chosen, and a few words about it.
    pub fn says(&self, p: &Play) -> (String, String) {
        let of = |a: &str, b: String| (a.to_string(), b);
        match self.pick() {
            Pick { tool: Tool::Pots, kind: Some(i) } => {
                let kind = PotKind::ALL[i];
                let d = kind.def();
                let size = if d.radius < 0.075 { "SMALL" } else if d.radius < 0.13 { "MEDIUM" } else { "LARGE" };
                of(d.name, if kind.hangs() { "HANGS FROM THE CEILING".into() } else { size.into() })
            }
            Pick { tool: Tool::Seeds, kind: Some(i) } => {
                let s = Species::ALL[i].def();
                of(s.name, format!("{}.  ABOUT {} DAYS", s.likes, s.days))
            }
            Pick { tool: Tool::Pots, .. } => of("POTS", format!("{} KINDS TO SET OUT", PotKind::ALL.len())),
            Pick { tool: Tool::Seeds, .. } => of("SEEDS", format!("{} PLANTS TO GROW", Species::ALL.len())),
            Pick { tool: Tool::Soil, .. } => of("SOIL", "TO FILL A POT WITH".into()),
            Pick { tool: Tool::Water, .. } => of("WATERING CAN", format!("{:.0}% FULL", p.can * 100.0)),
            Pick { tool: Tool::Hands, .. } => of("HANDS", "TO MOVE A POT".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Home, testing::{home, look_from}};
    use glam::Vec3;

    #[test]
    fn everything_can_be_had_by_pointing_at_it() {
        let Home { house, light } = home();
        let p = Play::new(house, light);
        let mut had = Vec::new();
        for i in 0..Tool::ALL.len() {
            let mut c = Chooser::open(&p);
            c.stick(twig(i, c.many()).normalize());
            assert_eq!(c.at, i);
            match c.take(&p) {
                Some(pick) => had.push(pick),
                None => {
                    for k in 0..c.many() {
                        // With the mouse it is a way, not a leap.
                        c.pointer = Vec2::ZERO;
                        for _ in 0..12 {
                            c.point(twig(k, c.many()).normalize() * 0.1);
                        }
                        assert_eq!(c.at, k);
                        had.push(c.take(&p).expect("a kind"));
                    }
                    assert!(c.back() && c.at == i && !c.back());
                }
            }
        }
        assert_eq!(had.len(), 3 + PotKind::ALL.len() + Species::ALL.len());
    }

    #[test]
    fn it_opens_on_what_the_pot_needs() {
        let Home { house, light } = home();
        let mut p = Play::new(house, light);
        look_from(&mut p, Vec3::new(9.0, 0.0, 1.9), Vec3::new(9.0, 0.92, 3.2));
        p.step(&crate::play::Wish { pick: Some(Pick { tool: Tool::Hands, kind: None }), ..Default::default() }, house, light, 0.01);
        assert!(p.aimed().is_some());
        let opens = |p: &Play| Chooser::open(p).pick().tool;
        assert_eq!(opens(&p), Tool::Soil);
        let id = p.aimed().expect("the empty pot").id;
        let pot = p.pots.iter_mut().find(|x| x.id == id).expect("it");
        pot.soil = 1.0;
        assert_eq!(opens(&p), Tool::Seeds);
    }

    #[test]
    fn it_goes_round_and_says_something_of_everything() {
        let Home { house, light } = home();
        let p = Play::new(house, light);
        for of in [None, Some(Tool::Pots), Some(Tool::Seeds)] {
            let mut c = Chooser { of, at: 0, pointer: Vec2::ZERO };
            for _ in 0..c.many() {
                let (name, about) = c.says(&p);
                assert!(!name.is_empty() && !about.is_empty());
                c.step(1);
            }
            assert_eq!(c.at, 0);
        }
    }
}
