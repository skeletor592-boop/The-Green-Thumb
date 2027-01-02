//! The panel of the small games: a shoot that the shears slide along, a leaf with bugs or spots on it, a bed with
//! weeds among seedlings, flowers that light up, and a pan over a flame.

use super::{CLAY, CREAM, LEAF, PLATE, QUIET, Says, TROUGH, bar::Pictures, column, words};
use crate::{
    game::Game,
    play::{COOKS, Chore, FIELD, FLOWER, FLOWERS, GRASP, PESTS, PUFF, SEEDLINGS, SHOOTS, WEEDS, Work},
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
const EARTH: Color = Color::srgb(0.20, 0.13, 0.09);
const LAWN: Color = Color::srgb(0.13, 0.24, 0.12);
const PETAL: Color = Color::srgb(0.72, 0.52, 0.80);
const BRIGHT: Color = Color::srgb(1.0, 0.88, 0.30);
const IRON: Color = Color::srgb(0.13, 0.13, 0.14);
/// What lies in the pan: raw, as it should be, and burnt.
const RAW: Color = Color::srgb(0.85, 0.62, 0.45);
const DONE: Color = Color::srgb(0.80, 0.45, 0.16);
const BURNT: Color = Color::srgb(0.16, 0.09, 0.06);
/// The scale that shows how hot the pan is: from the left, from the top, how wide and how high.
const SCALE: [f32; 4] = [500.0, 24.0, 56.0, HIGH - 74.0];
const MIST: Color = Color::srgb(0.86, 0.94, 1.0);

/// Each thing in it that moves or changes.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Piece {
    Panel,
    /// What belongs to the one game, or to the other.
    Trim,
    Treat,
    Weed,
    Flowers,
    Cook,
    /// Something in the bed, and its leaves if it is a weed or one that is to stay.
    Sprout(usize),
    Wild(usize),
    Tame(usize),
    /// How far out the one is that is held.
    Pull,
    /// A flower, its petals and its middle.
    Petal(usize),
    Heart(usize),
    /// How hot the pan is, what is right, what lies in it, and how long it has been there.
    Heat,
    Right,
    Food(usize),
    Cooked,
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
                c.spawn((Piece::Weed, at(0.0, 0.0, WIDE, HIGH))).with_children(|c| {
                    c.spawn((Node { border_radius: BorderRadius::all(px(14.0)), ..at(0.0, 0.0, WIDE, HIGH) }, BackgroundColor(EARTH)));
                    for i in 0..4 {
                        c.spawn((round(at(20.0, 52.0 + i as f32 * 84.0, WIDE - 40.0, 5.0)), BackgroundColor(EARTH.lighter(0.05))));
                    }
                    for i in 0..WEEDS + SEEDLINGS {
                        const SIDE: f32 = 64.0;
                        c.spawn((Piece::Sprout(i), at(0.0, 0.0, SIDE, SIDE))).with_children(|c| {
                            // A weed is a tuft of thin dark blades. What is to stay has two round light leaves.
                            c.spawn((Piece::Wild(i), at(0.0, 0.0, SIDE, SIDE))).with_children(|c| {
                                for (left, top, high) in [(8.0, 22.0, 30.0), (19.0, 8.0, 46.0), (30.0, 0.0, 56.0), (41.0, 10.0, 44.0), (52.0, 24.0, 28.0)] {
                                    c.spawn((Node { border_radius: BorderRadius::top(px(5.0)), ..at(left, top, 6.0, high) }, BackgroundColor(Color::srgb(0.52, 0.56, 0.22))));
                                }
                            });
                            c.spawn((Piece::Tame(i), at(0.0, 0.0, SIDE, SIDE))).with_children(|c| {
                                let leaf = Color::srgb(0.50, 0.86, 0.42);
                                c.spawn((at(29.0, 22.0, 6.0, 34.0), BackgroundColor(leaf.darker(0.15))));
                                c.spawn((Node { border_radius: BorderRadius::new(px(22.0), px(4.0), px(22.0), px(22.0)), ..at(2.0, 6.0, 28.0, 24.0) }, BackgroundColor(leaf)));
                                c.spawn((Node { border_radius: BorderRadius::new(px(4.0), px(22.0), px(22.0), px(22.0)), ..at(34.0, 6.0, 28.0, 24.0) }, BackgroundColor(leaf)));
                            });
                        });
                    }
                });
                c.spawn((Piece::Flowers, at(0.0, 0.0, WIDE, HIGH))).with_children(|c| {
                    c.spawn((Node { border_radius: BorderRadius::all(px(14.0)), ..at(0.0, 0.0, WIDE, HIGH) }, BackgroundColor(LAWN)));
                    for (i, flower) in FLOWERS.into_iter().enumerate() {
                        let (r, middle) = (FLOWER * HIGH, flower * HIGH);
                        let (petal, heart) = (r * 0.92, r * 0.72);
                        for k in 0..6 {
                            let (sin, cos) = (k as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
                            c.spawn((Piece::Petal(i), round(at(middle.x + cos * r * 0.58 - petal * 0.5, middle.y + sin * r * 0.58 - petal * 0.5, petal, petal)), BackgroundColor(PETAL)));
                        }
                        c.spawn((Piece::Heart(i), round(at(middle.x - heart * 0.5, middle.y - heart * 0.5, heart, heart)), BackgroundColor(BRIGHT.darker(0.25))));
                    }
                });
                c.spawn((Piece::Cook, at(0.0, 0.0, WIDE, HIGH))).with_children(|c| {
                    // A pan from above, with its handle.
                    let (x, y, r) = (200.0, HIGH * 0.5, 150.0);
                    c.spawn((Node { border_radius: BorderRadius::right(px(16.0)), ..at(x + r - 12.0, y - 16.0, 130.0, 32.0) }, BackgroundColor(IRON.lighter(0.04))));
                    c.spawn((round(at(x - r, y - r, r * 2.0, r * 2.0)), BackgroundColor(IRON.lighter(0.08))));
                    c.spawn((round(at(x - r + 14.0, y - r + 14.0, r * 2.0 - 28.0, r * 2.0 - 28.0)), BackgroundColor(IRON)));
                    for i in 0..IN_PAN {
                        let (sin, cos) = (i as f32 * 2.4).sin_cos();
                        let far = 22.0 + 30.0 * (i as f32).sqrt();
                        c.spawn((Piece::Food(i), round(at(x + cos * far - 22.0, y + sin * far - 20.0, 44.0, 40.0)), BackgroundColor(RAW)));
                    }
                    let [left, top, wide, high] = SCALE;
                    c.spawn((Node { border_radius: BorderRadius::all(px(8.0)), ..at(left, top, wide, high) }, BackgroundColor(TROUGH)));
                    c.spawn((Piece::Right, Node { border: UiRect::all(px(2.0)), border_radius: BorderRadius::all(px(6.0)), ..at(left, top, wide, 10.0) }, BackgroundColor(GOOD.with_alpha(0.55)), BorderColor::all(GOOD)));
                    c.spawn((Piece::Heat, Node { border_radius: BorderRadius::MAX, ..at(left - 10.0, top, wide + 20.0, 8.0) }, BackgroundColor(CREAM)));
                    c.spawn((round(at(0.0, HIGH - 10.0, WIDE, 8.0)), BackgroundColor(TROUGH)));
                    c.spawn((Piece::Cooked, round(at(0.0, HIGH - 10.0, 0.0, 8.0)), BackgroundColor(GOOD)));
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
                });
                c.spawn((Piece::Aim, Node { border: UiRect::all(px(3.0)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..round(at(0.0, 0.0, 0.0, 0.0)) }, BorderColor::all(CREAM))).with_children(|c| {
                    c.spawn((Node { width: px(6.0), height: px(6.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(CREAM)));
                });
                c.spawn((Piece::Pull, round(at(0.0, 0.0, 0.0, 8.0)), BackgroundColor(BRIGHT)));
            });
            c.spawn(Node { width: px(WIDE), ..default() }).with_children(|c| words(c, Says::ChoreSays, 15.0, QUIET));
        });
    });
}

/// Things that lie in the pan.
const IN_PAN: usize = 7;

/// How far around where one points something is done.
fn reach(work: &Work) -> f32 {
    match work {
        Work::Weed { .. } => GRASP,
        Work::Pollinate { .. } => 0.06,
        _ => PUFF,
    }
}

/// How a game stands: what is over it, at its right, and under it.
pub fn says(says: Says, chore: &Chore, press: &str, leave: &str) -> String {
    let (done, of) = chore.score();
    match (says, &chore.work) {
        (Says::ChoreTitle, Work::Trim { .. }) => if chore.over.is_none() { "TRIM THE LONG SHOOTS".into() } else if done == of { "PERFECT".into() } else { "TIDY AGAIN".into() },
        (Says::ChoreTitle, Work::Treat { ail, .. }) => if chore.over.is_none() { format!("GET THE {}", ail.def().name) } else if done == of { "GOT ALL OF IT".into() } else { "THAT HELPS".into() },
        (Says::ChoreTitle, Work::Weed { .. }) => if chore.over.is_none() { "PULL ONLY THE WEEDS".into() } else if done == of { "ALL GONE".into() } else { "BETTER THAN BEFORE".into() },
        (Says::ChoreTitle, Work::Pollinate { .. }) => match (chore.over.is_none(), chore.work.watches(), done) {
            (true, true, _) => "WATCH THE FLOWERS".into(),
            (true, false, _) => "NOW IN THE SAME ORDER".into(),
            (false, _, 0) => "NO POLLEN WAS LEFT".into(),
            (false, _, n) => if n == of { "AS GOOD AS A BEE".into() } else { "POLLINATED".into() },
        },
        (Says::ChoreTitle, Work::Cook { heat, good, .. }) => if chore.over.is_some() { if done == of { "PERFECT".into() } else { "READY".into() } } else if (heat - good).abs() <= Work::HALF { "JUST RIGHT".into() } else if heat < good { "TOO COLD".into() } else { "TOO HOT".into() },
        (Says::ChoreScore, Work::Weed { left, .. }) => format!("{done} OF {of}   {:.0} S", left.max(0.0).ceil()),
        (Says::ChoreScore, Work::Pollinate { order, touched, .. }) => format!("{touched} OF {}   {done} ROUNDS WON", order.len()),
        (Says::ChoreScore, Work::Cook { left, .. }) => format!("{done} OF {of}   {:.0} S", left.max(0.0).ceil()),
        (Says::ChoreScore, Work::Trim { .. }) => format!("{done} CLEAN CUTS"),
        (Says::ChoreScore, Work::Treat { puffs, left, .. }) => format!("{done} OF {of}   {puffs} PUFFS   {:.0} S", left.max(0.0).ceil()),
        (_, Work::Weed { .. }) => format!("[{press}]  HOLD ON A WEED UNTIL IT IS OUT    [{leave}]  LEAVE IT"),
        (_, Work::Pollinate { .. }) => format!("[{press}]  TOUCH THE FLOWERS AS THEY LIT UP    [{leave}]  LEAVE IT"),
        (_, Work::Cook { .. }) => format!("[{press}]  HOLD FOR MORE FLAME, LET GO FOR LESS    [{leave}]  LEAVE IT"),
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
            (work, Piece::Trim | Piece::Treat | Piece::Weed | Piece::Flowers | Piece::Cook) => {
                let its = match work {
                    Work::Trim { .. } => Piece::Trim,
                    Work::Treat { .. } => Piece::Treat,
                    Work::Weed { .. } => Piece::Weed,
                    Work::Pollinate { .. } => Piece::Flowers,
                    Work::Cook { .. } => Piece::Cook,
                };
                node.display = if *piece == its { Display::Flex } else { Display::None };
            }
            (work, Piece::Aim) => {
                let Some(aim) = work.aim() else {
                    node.display = Display::None;
                    continue;
                };
                let r = reach(work);
                (node.display, node.left, node.top, node.width, node.height) = (Display::Flex, px((aim.x - r) * HIGH), px((aim.y - r) * HIGH), px(r * 2.0 * HIGH), px(r * 2.0 * HIGH));
            }
            (Work::Weed { aim, pulled, .. }, Piece::Pull) => {
                const LONG: f32 = 80.0;
                (node.display, node.left, node.top, node.width) = (Display::Flex, px(aim.x * HIGH - LONG * 0.5), px((aim.y + GRASP) * HIGH + 8.0), px(LONG * pulled.min(1.0)));
            }
            (_, Piece::Pull) => node.display = Display::None,
            (Work::Weed { sprouts, on, pulled, .. }, Piece::Sprout(i)) => if let Some(s) = sprouts.get(i) {
                const SIDE: f32 = 64.0;
                // (It gives a little before it comes.)
                let up = if *on == Some(i) { pulled * 16.0 } else { 0.0 };
                (node.display, node.left, node.top) = (if s.out { Display::None } else { Display::Flex }, px(s.at.x * HIGH - SIDE * 0.5), px(s.at.y * HIGH - SIDE * 0.5 - up));
            },
            (Work::Weed { sprouts, .. }, Piece::Wild(i) | Piece::Tame(i)) => if let Some(s) = sprouts.get(i) {
                node.display = if s.weed == matches!(piece, Piece::Wild(_)) { Display::Flex } else { Display::None };
            },
            (Work::Pollinate { last, .. }, Piece::Petal(i) | Piece::Heart(i)) => {
                /// Seconds that one sees whether it was the right one.
                const ANSWERS: f32 = 0.35;
                let told = last.filter(|(f, _, since)| *f == i && *since < ANSWERS).map(|(_, right, _)| if right { GOOD } else { CLAY });
                let lit = chore.work.lit() == Some(i);
                paint(match (piece, told) {
                    (Piece::Petal(_), Some(c)) => c,
                    (Piece::Petal(_), _) if lit => Color::WHITE,
                    (Piece::Petal(_), _) => PETAL.darker(0.18),
                    _ if lit => BRIGHT,
                    _ => BRIGHT.darker(0.3),
                });
            }
            (Work::Cook { heat, .. }, Piece::Heat) => node.top = px(SCALE[1] + (1.0 - heat) * SCALE[3] - 4.0),
            (Work::Cook { good, .. }, Piece::Right) => (node.top, node.height) = (px(SCALE[1] + (1.0 - good - Work::HALF).max(0.0) * SCALE[3]), px(Work::HALF * 2.0 * SCALE[3])),
            (Work::Cook { left, .. }, Piece::Cooked) => node.width = px((1.0 - left.max(0.0) / COOKS) * WIDE),
            (Work::Cook { heat, good, left, .. }, Piece::Food(i)) => {
                let done = ((1.0 - left.max(0.0) / COOKS) * 1.3 - i as f32 * 0.04).clamp(0.0, 1.0);
                let burns = ((heat - good - Work::HALF) * 4.0).clamp(0.0, 0.8);
                paint(RAW.mix(&DONE, done).mix(&BURNT, burns));
            }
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
            (Work::Treat { aim, puffed, .. }, Piece::Puff) => {
                const HANGS: f32 = 0.45;
                (node.left, node.top) = (px((aim.x - PUFF) * HIGH), px((aim.y - PUFF) * HIGH));
                paint(MIST.with_alpha((1.0 - puffed / HANGS).clamp(0.0, 1.0) * 0.6));
            }
            _ => {}
        }
    }
}
