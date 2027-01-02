//! The panel of the two small games: a shoot that the shears slide along, and a leaf with bugs or spots on it.

use super::{CLAY, CREAM, LEAF, PLATE, QUIET, Says, TROUGH, bar::Pictures, column, words};
use crate::{
    game::Game,
    play::{Chore, FIELD, PESTS, PUFF, SHOOTS, Work},
    stock::Item,
    young::Gear,
};
use bevy::prelude::*;

const WIDE: f32 = 620.0;
/// How high the field with the bugs is; the shoot lies in the middle of one as high.
const HIGH: f32 = WIDE / FIELD;
const SHEARS: f32 = 84.0;
const BUG: f32 = 30.0;
const GOOD: Color = Color::srgb(0.45, 0.70, 0.28);
const STEM: Color = Color::srgb(0.30, 0.42, 0.17);
const BLADE: Color = Color::srgb(0.16, 0.27, 0.11);
const VEIN: Color = Color::srgba(0.75, 0.86, 0.55, 0.28);
const MIST: Color = Color::srgb(0.86, 0.94, 1.0);

/// Each thing in it that moves or changes.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Piece {
    Panel,
    /// What belongs to the one game, or to the other.
    Trim,
    Treat,
    Good,
    Shears,
    /// The line at which they cut.
    Edge,
    Cut(usize),
    Pest(usize),
    Aim,
    Puff,
}

fn at(left: f32, top: f32, wide: f32, high: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(left), top: px(top), width: px(wide), height: px(high), ..default() }
}

fn round(node: Node) -> Node {
    Node { border_radius: BorderRadius::MAX, ..node }
}

pub fn build(c: &mut ChildSpawnerCommands) {
    let middle = Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), top: px(0.0), bottom: px(0.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, display: Display::None, ..default() };
    c.spawn((Piece::Panel, middle)).with_children(|c| {
        c.spawn((Node { padding: UiRect::all(px(18.0)), border_radius: BorderRadius::all(px(12.0)), ..column(10.0) }, BackgroundColor(PLATE.with_alpha(0.97)))).with_children(|c| {
            c.spawn(Node { width: px(WIDE), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|c| {
                words(c, Says::ChoreTitle, 24.0, CREAM);
                words(c, Says::ChoreScore, 18.0, LEAF);
            });
            c.spawn(Node { width: px(WIDE), height: px(HIGH), overflow: Overflow::clip(), ..default() }).with_children(|c| {
                c.spawn((Piece::Trim, at(0.0, 0.0, WIDE, HIGH))).with_children(|c| {
                    let y = HIGH * 0.5;
                    c.spawn((round(at(0.0, y - 5.0, WIDE, 10.0)), BackgroundColor(STEM)));
                    for i in 0..9 {
                        // Leaves on both sides of it.
                        let up = i % 2 == 0;
                        let leaf = Node { border_radius: if up { BorderRadius::new(px(40.0), px(4.0), px(40.0), px(4.0)) } else { BorderRadius::new(px(4.0), px(40.0), px(4.0), px(40.0)) }, ..at(20.0 + i as f32 * 66.0, if up { y - 44.0 } else { y + 6.0 }, 52.0, 38.0) };
                        c.spawn((leaf, BackgroundColor(STEM.lighter(0.06))));
                    }
                    c.spawn((Piece::Good, Node { border_radius: BorderRadius::all(px(6.0)), border: UiRect::all(px(2.0)), ..at(0.0, y - 62.0, 10.0, 124.0) }, BackgroundColor(GOOD.with_alpha(0.45)), BorderColor::all(GOOD)));
                    c.spawn((Piece::Edge, at(0.0, y - 74.0, 4.0, 148.0), BackgroundColor(CREAM)));
                    c.spawn((Piece::Shears, ImageNode::default(), at(0.0, y + 78.0, SHEARS, SHEARS)));
                    for i in 0..SHOOTS {
                        c.spawn((Piece::Cut(i), round(at(WIDE * 0.5 + (i as f32 - (SHOOTS - 1) as f32 * 0.5) * 34.0 - 10.0, 14.0, 20.0, 20.0)), BackgroundColor(TROUGH)));
                    }
                });
                c.spawn((Piece::Treat, at(0.0, 0.0, WIDE, HIGH))).with_children(|c| {
                    c.spawn((Node { border_radius: BorderRadius::new(px(170.0), px(40.0), px(170.0), px(40.0)), ..at(0.0, 0.0, WIDE, HIGH) }, BackgroundColor(BLADE)));
                    c.spawn((round(at(0.0, HIGH * 0.5 - 3.0, WIDE, 6.0)), BackgroundColor(VEIN)));
                    for i in 1..8 {
                        c.spawn((round(at(i as f32 * WIDE / 8.0, 18.0, 3.0, HIGH - 36.0)), BackgroundColor(VEIN)));
                    }
                    for i in 0..PESTS {
                        c.spawn((Piece::Pest(i), Node { border: UiRect::all(px(3.0)), ..round(at(0.0, 0.0, BUG, BUG)) }, BackgroundColor(Color::NONE), BorderColor::all(CREAM)));
                    }
                    let reach = PUFF * HIGH * 2.0;
                    c.spawn((Piece::Puff, round(at(0.0, 0.0, reach, reach)), BackgroundColor(Color::NONE)));
                    c.spawn((Piece::Aim, Node { border: UiRect::all(px(3.0)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..round(at(0.0, 0.0, reach, reach)) }, BorderColor::all(CREAM))).with_children(|c| {
                        c.spawn((Node { width: px(6.0), height: px(6.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(CREAM)));
                    });
                });
            });
            c.spawn(Node { width: px(WIDE), ..default() }).with_children(|c| words(c, Says::ChoreSays, 15.0, QUIET));
        });
    });
}

/// How a game stands: what is over it, at its right, and under it.
pub fn says(says: Says, chore: &Chore, press: &str, leave: &str) -> String {
    let (done, of) = chore.score();
    match (says, &chore.work) {
        (Says::ChoreTitle, Work::Trim { .. }) => if chore.over.is_none() { "TRIM THE LONG SHOOTS".into() } else if done == of { "PERFECT".into() } else { "TIDY AGAIN".into() },
        (Says::ChoreTitle, Work::Treat { ail, .. }) => if chore.over.is_none() { format!("GET THE {}", ail.def().name) } else if done == of { "GOT ALL OF IT".into() } else { "THAT HELPS".into() },
        (Says::ChoreScore, Work::Trim { .. }) => format!("{done} CLEAN CUTS"),
        (Says::ChoreScore, Work::Treat { puffs, left, .. }) => format!("{done} OF {of}   {puffs} PUFFS   {:.0} S", left.max(0.0).ceil()),
        (_, Work::Trim { .. }) => format!("[{press}]  CUT WHEN THE LINE IS IN THE GREEN    [{leave}]  LEAVE IT"),
        (_, Work::Treat { ail, .. }) => format!("[{press}]  {}    [{leave}]  LEAVE IT", if ail.def().bug { "AIM AND HIT THE BUGS" } else { "AIM AND TREAT THE SPOTS" }),
    }
}

type Drawn<'a> = (&'a Piece, &'a mut Node, Option<&'a mut BackgroundColor>, Option<&'a mut BorderColor>, Option<&'a mut ImageNode>);

pub fn show(game: Res<Game>, pictures: Option<ResMut<Pictures>>, mut all: Query<Drawn>) {
    let chore = game.play.chore.as_ref().filter(|_| !game.paused);
    let shears = pictures.and_then(|mut p| p.of(Some(Item::Gear(Gear::Shears))));
    for (piece, mut node, colour, edge, image) in &mut all {
        if *piece == Piece::Panel {
            let display = if chore.is_some() { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }
        let Some(chore) = chore else { continue };
        let paint = |to: Color| if let Some(mut c) = colour { c.set_if_neq(BackgroundColor(to)); };
        match (&chore.work, *piece) {
            (work, Piece::Trim | Piece::Treat) => node.display = if matches!(work, Work::Trim { .. }) == (*piece == Piece::Trim) { Display::Flex } else { Display::None },
            (Work::Trim { good, half, .. }, Piece::Good) => (node.left, node.width) = (px((good - half) * WIDE), px(half * 2.0 * WIDE)),
            (Work::Trim { at, .. }, Piece::Edge) => node.left = px(at * WIDE - 2.0),
            (Work::Trim { at, .. }, Piece::Shears) => {
                node.left = px(at * WIDE - SHEARS * 0.5);
                if let (Some(mut image), Some(shears)) = (image, &shears) && image.image != *shears {
                    image.image = shears.clone();
                }
            }
            (Work::Trim { cuts, .. }, Piece::Cut(i)) => paint(match cuts.get(i) {
                Some(true) => GOOD,
                Some(false) => CLAY,
                None => TROUGH,
            }),
            (Work::Treat { pests, ail, .. }, Piece::Pest(i)) => if let Some(p) = pests.get(i) {
                (node.left, node.top) = (px(p.at.x * HIGH - BUG * 0.5), px(p.at.y * HIGH - BUG * 0.5));
                // (A light edge, so that even what is dark is seen on the leaf.)
                paint(if p.hit { Color::NONE } else if ail.def().bug { Color::srgb(0.13, 0.08, 0.05) } else { Color::srgb(0.62, 0.38, 0.12) });
                if let Some(mut edge) = edge {
                    edge.set_if_neq(BorderColor::all(if p.hit { GOOD.with_alpha(0.5) } else { CREAM }));
                }
            },
            (Work::Treat { aim, puffed, .. }, Piece::Aim | Piece::Puff) => {
                (node.left, node.top) = (px((aim.x - PUFF) * HIGH), px((aim.y - PUFF) * HIGH));
                if *piece == Piece::Puff {
                    const HANGS: f32 = 0.45;
                    paint(MIST.with_alpha((1.0 - puffed / HANGS).clamp(0.0, 1.0) * 0.6));
                }
            }
            _ => {}
        }
    }
}
