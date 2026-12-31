//! Choosing what to have in the hand: a ring opens around the middle of the view, cut into a wedge for
//! each group of things. What a group holds stands in an arc outside of its wedge.
//!
//! This is where everything is and which is chosen; `scene/ring.rs` draws it.

use crate::{cans::CanKind, foods::Food, soils::Earth};
use crate::{
    plants::{PotKind, Species},
    play::{DRY, Pick, Play, SOIL_FOR_SEED, Tool},
    shelves::{Family, ShelfKind},
    stock::Item,
};
use glam::Vec2;
use std::f32::consts::TAU;

/// The wedges, from the top on clockwise.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Pots,
    Soil,
    Seeds,
    Water,
    Food,
    Hands,
    Shelves,
    Hooks,
    Lights,
}

impl Group {
    pub const ALL: [Group; 9] = [Group::Pots, Group::Soil, Group::Seeds, Group::Water, Group::Food, Group::Hands, Group::Shelves, Group::Hooks, Group::Lights];

    pub fn tool(self) -> Tool {
        match self {
            Group::Pots => Tool::Pots,
            Group::Soil => Tool::Soil,
            Group::Seeds => Tool::Seeds,
            Group::Water => Tool::Water,
            Group::Food => Tool::Food,
            Group::Hands => Tool::Hands,
            Group::Shelves | Group::Hooks | Group::Lights => Tool::Shelves,
        }
    }

    /// What it holds. Nothing if it is only the one thing.
    pub fn items(self) -> Vec<Item> {
        let fittings = |f: Family| f.kinds().map(|i| Item::Shelf(ShelfKind::ALL[i])).collect();
        match self {
            Group::Pots => PotKind::ALL.map(Item::Pot).to_vec(),
            Group::Seeds => Species::ALL.map(Item::Seeds).to_vec(),
            Group::Shelves => fittings(Family::Shelves),
            Group::Hooks => fittings(Family::Hooks),
            Group::Lights => fittings(Family::Lights),
            Group::Soil => Earth::ALL.map(Item::Soil).to_vec(),
            Group::Water => CanKind::ALL.map(Item::Can).to_vec(),
            Group::Food => Food::ALL.map(Item::Food).to_vec(),
            Group::Hands => Vec::new(),
        }
    }

    /// Whether there is nothing left of all it holds.
    pub fn is_out(self, p: &Play) -> bool {
        let items = self.items();
        !items.is_empty() && items.iter().all(|i| p.stock.count(*i) == 0)
    }

    pub fn at(self) -> usize {
        Self::ALL.iter().position(|g| *g == self).unwrap_or(0)
    }

    /// The group that what is in the hand belongs to.
    fn of(p: &Play) -> Self {
        match p.tool {
            Tool::Pots => Group::Pots,
            Tool::Soil => Group::Soil,
            Tool::Seeds => Group::Seeds,
            Tool::Water => Group::Water,
            Tool::Food => Group::Food,
            Tool::Hands => Group::Hands,
            Tool::Shelves => match ShelfKind::ALL[p.shelf_kind].def().family {
                Family::Shelves => Group::Shelves,
                Family::Hooks => Group::Hooks,
                Family::Lights => Group::Lights,
            },
        }
    }
}

/// How far out everything is, as parts of the whole: the hole ends, the wedges end, the arc begins.
pub const HOLE: f32 = 0.36;
pub const WEDGES: f32 = 0.67;
pub const ARC: f32 = 0.70;
/// The pointer goes over from the wedges to the arc, and back a good deal further in, so that it can go
/// along the arc without falling out of it.
const OUT: f32 = 0.70;
const BACK: f32 = 0.52;
/// Whoever moves outward at least so steeply (1 is straight) is on the way to the arc, and keeps their
/// wedge though they may cross another.
const OUTWARD: f32 = 0.55;
/// How far past the edge of a tile its neighbour is chosen, as a part of its width: between two of them
/// nothing flickers.
const HOLDS: f32 = 0.14;
/// Radians a wedge is wide, and at most one thing in the arc.
pub const WEDGE: f32 = TAU / Group::ALL.len() as f32;
const TILE: f32 = 0.297;

/// The way an angle points: 0 is up, and it grows clockwise.
pub fn way(angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    Vec2::new(sin, cos)
}

pub fn wedge(group: usize) -> f32 {
    group as f32 * WEDGE
}

/// The middle of a tile of the arc, and how wide each is, for so many beside a wedge.
pub fn tile(group: usize, at: usize, many: usize) -> (f32, f32) {
    let wide = TILE.min(TAU / many.max(1) as f32);
    (wedge(group) + (at as f32 - (many as f32 - 1.0) * 0.5) * wide, wide)
}

/// What is open just now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Chooser {
    pub group: Group,
    /// Which thing in its arc is chosen; none while it is still about the wedges.
    pub inside: Option<usize>,
    /// Where the pointer is, right and up of the middle. The arc ends at 1.
    pointer: Vec2,
}

impl Chooser {
    /// Opens on what suits the pot that is looked at.
    pub fn open(p: &Play) -> Self {
        let group = match p.aimed() {
            Some(pot) => match &pot.plant {
                Some(plant) if !plant.dead && pot.wet < DRY * 2.0 => Group::Water,
                Some(_) => Group::Hands,
                None if pot.soil < SOIL_FOR_SEED => Group::Soil,
                None => Group::Seeds,
            },
            None => Group::of(p),
        };
        Self { group, inside: None, pointer: Vec2::ZERO }
    }

    /// Where in its arc what was last used of a group is.
    fn last(group: Group, p: &Play) -> usize {
        let now = match group {
            Group::Pots => Item::Pot(PotKind::ALL[p.pot_kind]),
            Group::Seeds => Item::Seeds(Species::ALL[p.seed_kind]),
            Group::Soil => Item::Soil(Earth::ALL[p.soil_kind]),
            Group::Water => Item::Can(CanKind::ALL[p.can_kind]),
            Group::Food => Item::Food(Food::ALL[p.food_kind]),
            _ => Item::Shelf(ShelfKind::ALL[p.shelf_kind]),
        };
        group.items().iter().position(|i| *i == now).unwrap_or(0)
    }

    /// The thing that is chosen, if it is one of several.
    pub fn item(&self) -> Option<Item> {
        self.group.items().get(self.inside?).copied()
    }

    fn pick(&self) -> Pick {
        let kind = self.item().and_then(|item| match item {
            Item::Pot(k) => PotKind::ALL.iter().position(|x| *x == k),
            Item::Seeds(s) => Species::ALL.iter().position(|x| *x == s),
            Item::Shelf(k) => ShelfKind::ALL.iter().position(|x| *x == k),
            Item::Soil(e) => Earth::ALL.iter().position(|x| *x == e),
            Item::Can(k) => CanKind::ALL.iter().position(|x| *x == k),
            Item::Food(f) => Food::ALL.iter().position(|x| *x == f),
        });
        Pick { tool: self.group.tool(), kind }
    }

    /// Moves the pointer. In the ring it chooses a wedge; further out, a thing in the arc of that one.
    pub fn point(&mut self, by: Vec2) {
        // (A mouse that lies still has nothing to say while a stick or the keys choose.)
        if by == Vec2::ZERO {
            return;
        }
        let was = self.pointer;
        self.pointer = (was + by).clamp_length_max(1.0);
        let far = self.pointer.length();
        let heads_out = was.length() >= HOLE && by.normalize().dot(was.normalize_or_zero()) > OUTWARD;
        if self.inside.is_some() && far < BACK {
            self.inside = None;
        }
        if self.inside.is_none() {
            if far < HOLE {
                return;
            }
            if !heads_out {
                self.group = nearest(self.pointer, Group::ALL.len(), wedge).map_or(self.group, |i| Group::ALL[i]);
            }
        }
        if far > OUT {
            self.aim(self.pointer);
        }
    }

    /// Chooses in the arc by the way it lies.
    fn aim(&mut self, at: Vec2) {
        let many = self.group.items().len();
        let stays = |i: usize| {
            let (angle, wide) = tile(self.group.at(), i, many);
            way(angle).dot(at.normalize_or_zero()) > (wide * (0.5 + HOLDS)).cos()
        };
        if many > 0 && !self.inside.is_some_and(stays) {
            self.inside = nearest(at, many, |i| tile(self.group.at(), i, many).0);
        }
    }

    /// Where the pointer is, right and up of the middle.
    pub fn pointer(&self) -> Vec2 {
        self.pointer
    }

    /// Whether the pointer has come to something that can be had at once.
    pub fn is_on_a_thing(&self) -> bool {
        self.inside.is_some() || self.group.items().is_empty() && self.pointer.length() >= HOLE
    }

    /// A stick points for itself, without going there bit by bit. It stays where it is, in the ring
    /// or in the arc: a press leads from one to the other.
    pub fn stick(&mut self, at: Vec2) {
        /// How far a stick has to be pushed to mean something.
        const MEANT: f32 = 0.45;
        if at.length() < MEANT {
            return;
        }
        self.pointer = Vec2::ZERO;
        match self.inside {
            Some(_) => self.aim(at),
            None => self.group = nearest(at, Group::ALL.len(), wedge).map_or(self.group, |i| Group::ALL[i]),
        }
    }

    pub fn step(&mut self, by: i32) {
        let round = |at: usize, many: usize| (at as i32 + by).rem_euclid(many as i32) as usize;
        match self.inside {
            Some(at) => {
                let at = round(at, self.group.items().len());
                self.inside = Some(at);
                // The pointer goes with it, or the next small movement would leap back.
                self.pointer = way(tile(self.group.at(), at, self.group.items().len()).0) * 0.85;
            }
            None => (self.group, self.pointer) = (Group::ALL[round(self.group.at(), Group::ALL.len())], Vec2::ZERO),
        }
    }

    /// Takes what is chosen. Nothing yet, if that is a group of several.
    pub fn take(&mut self, p: &Play) -> Option<Pick> {
        if self.inside.is_none() && !self.group.items().is_empty() {
            self.inside = Some(Self::last(self.group, p));
            self.step(0);
            return None;
        }
        Some(self.pick())
    }

    /// Back to the wedges. False from there: then it closes.
    pub fn back(&mut self) -> bool {
        self.pointer = Vec2::ZERO;
        self.inside.take().is_some()
    }

    /// The name of what is chosen, and a few words about it.
    pub fn says(&self, p: &Play) -> (String, String) {
        let Some(item) = self.item() else {
            let (name, about) = match self.group {
                Group::Pots => ("POTS", "SET ONE OUT, THEN FILL IT WITH SOIL".into()),
                Group::Soil => ("SOIL", "SOILS TO FILL A POT WITH, AND PERLITE TO MIX IN".into()),
                Group::Seeds => ("SEEDS", format!("{} PLANTS TO GROW", Species::ALL.len())),
                Group::Water => ("WATERING CANS", "FILL THEM AT A TAP, INSIDE OR IN THE YARD".into()),
                Group::Food => ("FERTILIZER", "HELPS A PLANT FOR SOME DAYS. ONE PACKAGE FEEDS ONE POT".into()),
                Group::Hands => ("HANDS", "MOVE POTS AND SHELVES, HARVEST".into()),
                Group::Shelves => ("SHELVES", "TO STAND POTS ON".into()),
                Group::Hooks => ("HOOKS", "TO HANG POTS FROM, INSIDE".into()),
                Group::Lights => ("GROW LIGHTS", "MAKE A DARK CORNER BRIGHT FOR PLANTS".into()),
            };
            return (name.into(), about);
        };
        let left = match p.stock.count(item) {
            0 => "NONE LEFT: ORDER MORE ON THE COMPUTER".to_string(),
            _ if matches!(item, Item::Soil(_)) => format!("{} LEFT", p.stock.amount(item)),
            _ if matches!(item, Item::Can(_)) => format!("{:.0}% FULL", if let Item::Can(k) = item { p.full(k) * 100.0 } else { 0.0 }),
            n => format!("{n} LEFT"),
        };
        let (name, about) = match item {
            Item::Pot(k) => {
                let d = k.def();
                let size = if d.radius < 0.075 { "SMALL" } else if d.radius < 0.13 { "MEDIUM" } else { "LARGE" };
                (d.name, if k.hangs() { "HANGS FROM A HOOK".into() } else { size.to_string() })
            }
            Item::Seeds(s) => (s.def().name, format!("{}.  ABOUT {} DAYS", s.def().likes, s.def().days)),
            Item::Shelf(k) => (k.def().name, k.def().about.into()),
            Item::Soil(e) => (e.def().name, e.def().about.into()),
            Item::Can(k) => (k.def().name, k.def().about.into()),
            Item::Food(f) => (f.def().name, f.def().about.into()),
        };
        (name.into(), format!("{left}.  {about}"))
    }
}

/// Which of several angles a point lies nearest to.
fn nearest(at: Vec2, many: usize, angle: impl Fn(usize) -> f32) -> Option<usize> {
    let at = at.try_normalize()?;
    (0..many).max_by(|a, b| way(angle(*a)).dot(at).total_cmp(&way(angle(*b)).dot(at)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Home, testing::{home, look_from}};
    use glam::Vec3;

    const ALL_THERE_IS: usize = 1 + Food::ALL.len() + Earth::ALL.len() + CanKind::ALL.len() + PotKind::ALL.len() + Species::ALL.len() + ShelfKind::ALL.len();

    /// Straight to a thing: with the mouse out through its wedge, and with a stick by way of a press.
    #[test]
    fn everything_can_be_had_by_pointing_at_it() {
        let Home { house, light } = home();
        let p = Play::new(house, light);
        for mouse in [true, false] {
            let mut had = Vec::new();
            for (g, group) in Group::ALL.into_iter().enumerate() {
                let many = group.items().len();
                for k in 0..many.max(1) {
                    let mut c = Chooser::open(&p);
                    if mouse {
                        for _ in 0..5 {
                            c.point(way(wedge(g)) * 0.1);
                        }
                        assert_eq!((c.group, c.inside), (group, None));
                        // Out into the arc, and along it to the tile.
                        for _ in 0..5 {
                            c.point(way(wedge(g)) * 0.1);
                        }
                        if many > 0 {
                            assert!(c.inside.is_some());
                            for _ in 0..2 * many {
                                let at = c.inside.expect("in the arc");
                                let to = way(tile(g, if at < k { at + 1 } else if at > k { at - 1 } else { k }, many).0);
                                c.point(to * 0.95 - c.pointer);
                            }
                        }
                    } else {
                        c.stick(way(wedge(g)));
                        assert_eq!((c.group, c.inside), (group, None));
                        if many > 0 {
                            assert!(c.take(&p).is_none());
                            c.stick(way(tile(g, k, many).0));
                            c.point(Vec2::ZERO);
                        }
                    }
                    let pick = c.take(&p).expect("a thing");
                    assert_eq!(pick.tool, group.tool());
                    assert!(!had.contains(&pick), "{pick:?} twice");
                    had.push(pick);
                    assert!(c.back() == (many > 0) && !c.back());
                }
            }
            assert_eq!(had.len(), ALL_THERE_IS);
        }
    }

    /// The way to a tile at the end of an arc leads over the next wedge.
    #[test]
    fn a_short_cut_to_a_tile_keeps_its_group() {
        let Home { house, light } = home();
        let mut c = Chooser::open(&Play::new(house, light));
        let g = Group::Soil.at();
        let to = way(tile(g, 4, 5).0) * 0.85;
        c.point(way(wedge(g)) * (HOLE + 0.02));
        assert!(!c.is_on_a_thing());
        for left in (1..=20).rev() {
            c.point((to - c.pointer()) / left as f32);
        }
        assert_eq!((c.group, c.inside), (Group::Soil, Some(4)));
        // But round the ring, each wedge is chosen as it is come to.
        c.point(way(wedge(g)) * 0.45 - c.pointer());
        for i in 1..=20 {
            c.point(way(wedge(g) + WEDGE * i as f32 / 20.0) * 0.45 - c.pointer());
        }
        assert_eq!((c.group, c.inside), (Group::Seeds, None));
    }

    #[test]
    fn no_tile_lies_on_another() {
        for (g, group) in Group::ALL.into_iter().enumerate() {
            let many = group.items().len();
            assert!(many as f32 * TILE <= TAU + 0.001, "{group:?}: {many}");
            if many > 1 {
                assert!((tile(g, 1, many).0 - tile(g, 0, many).0 - tile(g, 0, many).1).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn it_opens_on_what_the_pot_needs() {
        let Home { house, light } = home();
        let mut p = Play::new(house, light);
        look_from(&mut p, Vec3::new(9.0, 0.0, 1.9), Vec3::new(9.0, 0.92, 3.2));
        p.step(&crate::play::Wish { pick: Some(Pick { tool: Tool::Hands, kind: None }), ..Default::default() }, house, light, 0.01);
        assert!(p.aimed().is_some());
        assert_eq!(Chooser::open(&p).group, Group::Soil);
        let id = p.aimed().expect("the empty pot").id;
        let pot = p.pots.iter_mut().find(|x| x.id == id).expect("it");
        pot.soil = 1.0;
        assert_eq!(Chooser::open(&p).group, Group::Seeds);
    }

    #[test]
    fn it_goes_round_and_says_something_of_everything() {
        let Home { house, light } = home();
        let p = Play::new(house, light);
        for group in Group::ALL {
            for inside in std::iter::once(None).chain((0..group.items().len()).map(Some)) {
                let c = Chooser { group, inside, pointer: Vec2::ZERO };
                let (name, about) = c.says(&p);
                assert!(!name.is_empty() && !about.is_empty() && about.len() < 110, "{about}");
                let mut round = c;
                for _ in 0..if inside.is_some() { group.items().len() } else { Group::ALL.len() } {
                    round.step(1);
                }
                assert_eq!((round.group, round.inside), (c.group, c.inside));
            }
        }
    }
}
