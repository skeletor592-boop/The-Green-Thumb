//! The panel of the small games: a shoot that the shears slide along, a leaf with spots on it, a pan over
//! a flame, and the sheets that are drawn anew in each frame (`sheets.rs`). Bugs on a real plant need no panel: for
//! them there is a line at the top, and a ring where one points.

use super::{CLAY, CREAM, LEAF, PLATE, QUIET, Says, TROUGH, bar::Pictures, sheets, column, words};
use crate::{
    game::Game,
    play::{COOKS, Chore, FIELD, HUNT_PUFF, PESTS, PUFF, ROUNDS, SHOOTS, Work},
    stock::Item,
    young::Gear,
};
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use oz_engine::canvas::Canvas;

const WIDE: f32 = 620.0;
/// How high the field with the bugs is; the shoot lies in the middle of one as high.
const HIGH: f32 = WIDE / FIELD;
const SHEARS: f32 = 84.0;
const BUG: f32 = 30.0;
const GOOD: Color = Color::srgb(0.45, 0.70, 0.28);
const STEM: Color = Color::srgb(0.30, 0.42, 0.17);
const BLADE: Color = Color::srgb(0.16, 0.27, 0.11);
const VEIN: Color = Color::srgba(0.75, 0.86, 0.55, 0.28);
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
    /// The plate in it, and the room for the picture of a game. Where the game is out in the world there is none.
    Plate,
    Field,
    /// Where one points out there.
    Reticle,
    /// What belongs to the one game, or to the other.
    Trim,
    Treat,
    /// What is drawn anew in each frame (`sheets.rs`).
    Sheet,
    Cook,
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
        let ring = Node { border: UiRect::all(px(3.0)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..round(at(0.0, 0.0, 0.0, 0.0)) };
        c.spawn((Piece::Reticle, ring, BorderColor::all(CREAM))).with_children(|c| {
            c.spawn((Node { width: px(6.0), height: px(6.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(CREAM)));
        });
        c.spawn((Piece::Plate, Node { padding: UiRect::all(px(18.0)), border_radius: BorderRadius::all(px(12.0)), ..column(10.0) }, BackgroundColor(PLATE.with_alpha(0.97)))).with_children(|c| {
            c.spawn(Node { width: px(WIDE), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|c| {
                words(c, Says::ChoreTitle, 24.0, CREAM);
                words(c, Says::ChoreScore, 18.0, LEAF);
            });
            c.spawn((Piece::Field, Node { width: px(WIDE), height: px(HIGH), overflow: Overflow::clip(), ..default() })).with_children(|c| {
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
                c.spawn((Piece::Sheet, ImageNode::default(), Node { border_radius: BorderRadius::all(px(10.0)), ..at(0.0, 0.0, WIDE, HIGH) }));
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
        Work::Hunt(_) => HUNT_PUFF,
        _ => PUFF,
    }
}

/// How a game stands: what is over it, at its right, and under it.
pub fn says(says: Says, chore: &Chore, press: &str, sides: &str, leave: &str) -> String {
    let (done, of) = chore.score();
    match (says, &chore.work) {
        (Says::ChoreTitle, Work::Trim { .. }) => if chore.over.is_none() { "TRIM THE LONG SHOOTS".into() } else if done == of { "PERFECT".into() } else { "TIDY AGAIN".into() },
        (Says::ChoreTitle, Work::Treat { ail, .. }) => if chore.over.is_none() { format!("GET THE {}", ail.def().name) } else if done == of { "GOT ALL OF IT".into() } else { "THAT HELPS".into() },
        (Says::ChoreTitle, Work::Hunt(h)) => if chore.over.is_none() { format!("SPRAY THE {}", h.ail.def().name) } else if done == of { "NOT ONE IS LEFT".into() } else { "THAT HELPS".into() },
        (Says::ChoreTitle, Work::Wipe(_)) => if chore.over.is_none() { "OIL THE WHOLE LEAF".into() } else if done == of { "IT SHINES".into() } else { "THAT HELPS".into() },
        (Says::ChoreTitle, Work::Swat(_)) => if chore.over.is_none() { "CATCH THE GNATS".into() } else if done == of { "NOT ONE IS LEFT".into() } else { "THAT HELPS".into() },
        (Says::ChoreTitle, Work::Fly(x)) => match (chore.over.is_none(), x.stars()) {
            (true, _) if x.held > 0.0 => "CAUGHT IN A WEB".into(),
            (true, _) => "FLY FROM FLOWER TO FLOWER".into(),
            (false, 0) => "HARDLY ANY POLLEN".into(),
            (false, n) => if n == ROUNDS { "BUSY AS A BEE".into() } else { "POLLINATED".into() },
        },
        (Says::ChoreTitle, Work::Cook { heat, good, .. }) => if chore.over.is_some() { if done == of { "PERFECT".into() } else { "READY".into() } } else if (heat - good).abs() <= Work::HALF { "JUST RIGHT".into() } else if heat < good { "TOO COLD".into() } else { "TOO HOT".into() },
        (Says::ChoreScore, Work::Hunt(h)) => format!("{done} OF {of}   {} PUFFS   {:.0} S", h.puffs, h.left.max(0.0).ceil()),
        (Says::ChoreScore, Work::Wipe(x)) => format!("{done}%   {:.0} S", x.left.max(0.0).ceil()),
        (Says::ChoreScore, Work::Swat(x)) => format!("{done} OF {of}   {:.0} S", x.left.max(0.0).ceil()),
        (Says::ChoreScore, Work::Fly(x)) => if x.row > 1 { format!("POLLEN {done} OF {of}   {} IN A ROW", x.row) } else { format!("POLLEN {done} OF {of}") },
        (Says::ChoreScore, Work::Cook { left, .. }) => format!("{done} OF {of}   {:.0} S", left.max(0.0).ceil()),
        (Says::ChoreScore, Work::Trim { .. }) => format!("{done} CLEAN CUTS"),
        (Says::ChoreScore, Work::Treat { puffs, left, .. }) => format!("{done} OF {of}   {puffs} PUFFS   {:.0} S", left.max(0.0).ceil()),
        (_, Work::Hunt(_)) => format!("[{press}]  SPRAY    [{sides}]  GO ROUND THE PLANT    [{leave}]  LEAVE IT"),
        (_, Work::Wipe(_)) => format!("[{press}]  HOLD AND WIPE, LET GO FOR NEW OIL    [{leave}]  LEAVE IT"),
        (_, Work::Swat(_)) => format!("HOLD IT STILL: THEY COME. MOVE FAST: THEY FLEE    [{leave}]  LEAVE IT"),
        (_, Work::Fly(_)) => format!("STEER TO THE FLOWERS, ROUND THE WEBS    [{leave}]  LEAVE IT"),
        (_, Work::Cook { .. }) => format!("[{press}]  HOLD FOR MORE FLAME, LET GO FOR LESS    [{leave}]  LEAVE IT"),
        (_, Work::Trim { .. }) => format!("[{press}]  CUT WHEN THE LINE IS IN THE GREEN    [{leave}]  LEAVE IT"),
        (_, Work::Treat { ail, .. }) => format!("[{press}]  {}    [{leave}]  LEAVE IT", if ail.def().bug { "AIM AND HIT THE BUGS" } else { "AIM AND TREAT THE SPOTS" }),
    }
}

type Drawn<'a> = (&'a Piece, &'a mut Node, Option<&'a mut BackgroundColor>, Option<&'a mut BorderColor>, Option<&'a mut ImageNode>);

/// The sheet that some are drawn on, and the picture of it.
#[derive(Default)]
pub struct Sheet(Canvas, Option<Handle<Image>>);

/// Draws the game that goes on, if it is one of those.
fn drawn(work: &Work, t: f32, sheet: &mut Sheet, images: &mut Assets<Image>) {
    if !matches!(work, Work::Wipe(_) | Work::Swat(_) | Work::Fly(_)) {
        return;
    }
    sheets::draw(&mut sheet.0, work, t);
    if let Some(mut image) = sheet.1.as_ref().and_then(|on| images.get_mut(on)) {
        image.data.get_or_insert_default().clone_from(&sheet.0.data);
        return;
    }
    let size = Extent3d { width: sheet.0.w as u32, height: sheet.0.h as u32, depth_or_array_layers: 1 };
    sheet.1 = Some(images.add(Image::new(size, TextureDimension::D2, sheet.0.data.clone(), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default())));
}

pub fn show(
    game: Res<Game>,
    time: Res<Time>,
    pictures: Option<ResMut<Pictures>>,
    mut images: ResMut<Assets<Image>>,
    (eye, scale): (Query<(&Camera, &Transform), With<crate::scene::Eye>>, Res<UiScale>),
    mut all: Query<Drawn>,
    mut sheet: Local<Sheet>,
) {
    let chore = game.play.chore.as_ref().filter(|_| !game.paused);
    let shears = pictures.and_then(|mut p| p.of(Some(Item::Gear(Gear::Shears))));
    if let Some(chore) = chore {
        drawn(&chore.work, time.elapsed_secs(), &mut sheet, &mut images);
    }
    let sheet = sheet.1.clone().unwrap_or_default();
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
            (work, Piece::Trim | Piece::Treat | Piece::Sheet | Piece::Cook) => {
                let its = match work {
                    Work::Trim { .. } => Piece::Trim,
                    Work::Treat { .. } => Piece::Treat,
                    Work::Cook { .. } => Piece::Cook,
                    Work::Hunt(_) | Work::Wipe(_) | Work::Swat(_) | Work::Fly(_) => Piece::Sheet,
                };
                if *piece == Piece::Sheet && let Some(mut image) = image && image.image != sheet {
                    image.image = sheet.clone();
                }
                node.display = if *piece == its { Display::Flex } else { Display::None };
            }
            // Out in the world: a line at the top, and a ring where one points.
            (work, Piece::Panel) => node.align_items = if matches!(work, Work::Hunt(_)) { AlignItems::FlexStart } else { AlignItems::Center },
            (work, Piece::Plate) => node.margin = if matches!(work, Work::Hunt(_)) { UiRect::top(px(14.0)) } else { UiRect::ZERO },
            (work, Piece::Field) => node.display = if matches!(work, Work::Hunt(_)) { Display::None } else { Display::Flex },
            (Work::Hunt(h), Piece::Reticle) => {
                let Ok((camera, from)) = eye.single() else { continue };
                let (Some(window), at) = (camera.logical_viewport_size(), from.to_matrix().inverse().transform_point3(h.points_at())) else { continue };
                let seen = camera.clip_from_view() * at.extend(1.0);
                let on = Vec2::new(seen.x, -seen.y) / seen.w.max(1e-3);
                let middle = window * (on * 0.5 + 0.5) / scale.0;
                // (How high the field is on the window.)
                let high = h.high * camera.clip_from_view().y_axis.y / seen.w.max(1e-3) * 0.5 * window.y / scale.0;
                let r = HUNT_PUFF * high;
                (node.display, node.left, node.top, node.width, node.height) = (Display::Flex, px(middle.x - r), px(middle.y - r), px(r * 2.0), px(r * 2.0));
            }
            (_, Piece::Reticle) => node.display = Display::None,
            (work, Piece::Aim) => {
                let Some(aim) = work.aim().filter(|_| matches!(work, Work::Treat { .. })) else {
                    node.display = Display::None;
                    continue;
                };
                let r = reach(work);
                (node.display, node.left, node.top, node.width, node.height) = (Display::Flex, px((aim.x - r) * HIGH), px((aim.y - r) * HIGH), px(r * 2.0 * HIGH), px(r * 2.0 * HIGH));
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
