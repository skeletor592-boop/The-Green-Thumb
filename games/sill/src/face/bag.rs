//! How the bag looks (`crate::bag`), and what the pointer does in it: boxes with pictures of the
//! things, and beside them the chosen one with a few words about it. The ten boxes stay in sight below.

use super::{CLAY, CREAM, LEAF, QUIET, Says, Shows, TROUGH, field, bar::Pictures, books::APART, words};
use crate::{
    books::By,
    bag::{ACROSS, Press, ROWS, TABS},
    game::Game,
    sieve::Trait,
};
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, ui::FocusPolicy};
use oz_shell::fit::DRAWN_FOR;

/// How large a box is with the gap after it, its edge, and the picture in it.
const BOX: f32 = 76.0;
const GAP: f32 = 6.0;
const EDGE: f32 = 3.0;
const PICTURE: f32 = 58.0;
const PLATE_GAP: f32 = 8.0;
const PAD: f32 = 12.0;
/// (The pages stand in two rows.)
const HEAD: f32 = 120.0;
/// (In the middle of what the ten boxes leave free, as it grows.)
const TOP: f32 = 22.0;
/// The line under the boxes that says how many there are.
const MORE: f32 = 32.0;
const LIST: Vec2 = Vec2::new(ACROSS as f32 * (BOX + GAP) - GAP + PAD * 2.0, ROWS as f32 * (BOX + GAP) - GAP + PAD * 2.0 + MORE);
const SIDE: f32 = 312.0;
const WIDE: f32 = LIST.x + PLATE_GAP + SIDE;
const LARGE: f32 = 132.0;
/// How much room all of it takes in a window: as much over the middle as under it, where the ten boxes are.
pub const PAGE: Vec2 = Vec2::new(WIDE, DRAWN_FOR.y - TOP * 2.0);

const PAPER: Color = Color::srgba(0.085, 0.080, 0.058, 0.95);
const REST: Color = Color::srgba(0.95, 0.92, 0.82, 0.16);
/// Under what there is nothing left of, and its picture.
const OUT: Color = Color::srgba(0.36, 0.075, 0.05, 0.75);
const FAINT: Color = Color::srgba(1.0, 1.0, 1.0, 0.35);

/// What can be pressed. Boxes are counted from the first that is shown.
#[derive(Component)]
pub struct Presses(Press);
/// A row of the panel with the filters.
#[derive(Component)]
pub struct RowOf(Trait);
/// The picture in a box, and the large one beside them.
#[derive(Component)]
pub enum Picture {
    In(usize),
    Large,
}

fn plate(top: f32, wide: f32, high: f32, left: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(left - WIDE / 2.0), top: px(top - DRAWN_FOR.y / 2.0), width: px(wide), height: px(high), padding: UiRect::all(px(PAD)), border_radius: BorderRadius::all(px(10.0)), ..default() }
}

/// A small button of that width beside what is written on it.
fn button(beside: f32) -> Node {
    Node { padding: UiRect::axes(px(beside), px(5.0)), flex_shrink: 0.0, border_radius: BorderRadius::all(px(7.0)), ..default() }
}

fn picture(size: f32) -> Node {
    Node { width: px(size), height: px(size), display: Display::None, ..default() }
}

pub fn build(commands: &mut Commands) {
    let middle = Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: px(0.0), height: px(0.0), ..default() };
    commands.spawn((Shows::Bag, GlobalZIndex(1), middle)).with_children(|c| {
        c.spawn((Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, ..plate(TOP, WIDE, HEAD, 0.0) }, BackgroundColor(PAPER))).with_children(|c| {
            c.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|c| {
                words(c, Says::BagTitle, 24.0, CREAM);
                c.spawn((Presses(Press::Search), Interaction::None, FocusPolicy::Block, field(), BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BagFind, 16.0, CREAM));
                c.spawn((Presses(Press::Filter), Interaction::None, FocusPolicy::Block, button(12.0), BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BagFilter, 16.0, CREAM));
                words(c, Says::BagMoney, 17.0, LEAF);
            });
            c.spawn(Node { column_gap: px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                c.spawn(Node { margin: UiRect::right(px(APART)), ..default() }).with_children(|c| words(c, Says::BookLast, 14.0, QUIET));
                c.spawn(Node { flex_wrap: FlexWrap::Wrap, flex_grow: 1.0, flex_basis: px(0.0), column_gap: px(6.0), row_gap: px(2.0), ..default() }).with_children(|c| for i in 0..TABS.len() {
                    let tab = Node { padding: UiRect::axes(px(6.0), px(5.0)), flex_shrink: 0.0, border_radius: BorderRadius::all(px(7.0)), ..default() };
                    c.spawn((Presses(Press::Tab(i)), Interaction::None, FocusPolicy::Block, tab, BackgroundColor(Color::NONE))).with_children(|c| words(c, Says::BagTab(i), 15.0, CREAM));
                });
                c.spawn(Node { margin: UiRect::left(px(APART)), ..default() }).with_children(|c| words(c, Says::BookNext, 14.0, QUIET));
            });
        });
        let body = TOP + HEAD + PLATE_GAP;
        c.spawn((plate(body, LIST.x, LIST.y, 0.0), BackgroundColor(PAPER))).with_children(|c| {
            for i in 0..ACROSS * ROWS {
                let (x, y) = ((i % ACROSS) as f32, (i / ACROSS) as f32);
                let cell = Node { position_type: PositionType::Absolute, left: px(PAD + x * (BOX + GAP)), top: px(PAD + y * (BOX + GAP)), width: px(BOX), height: px(BOX), border: UiRect::all(px(EDGE)), border_radius: BorderRadius::all(px(9.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
                c.spawn((Shows::BagBox(i), Presses(Press::Thing(i)), Interaction::None, FocusPolicy::Block, cell, BackgroundColor(TROUGH), BorderColor::all(REST))).with_children(|c| {
                    c.spawn((Picture::In(i), ImageNode::default(), picture(PICTURE)));
                    c.spawn(Node { position_type: PositionType::Absolute, right: px(3.0), bottom: px(0.0), ..default() }).with_children(|c| words(c, Says::BagMany(i), 13.0, CREAM));
                });
            }
            let line = Node { position_type: PositionType::Absolute, left: px(PAD), right: px(PAD), bottom: px(7.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() };
            c.spawn(line).with_children(|c| {
                c.spawn((Shows::BagSorts, Node { column_gap: px(5.0), align_items: AlignItems::Center, ..default() })).with_children(|c| {
                    words(c, Says::BagSorts, 13.0, QUIET);
                    for by in By::ALL {
                        let node = Node { padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, border_radius: BorderRadius::all(px(6.0)), ..default() };
                        c.spawn((Shows::BagOrder(by), Presses(Press::Sort(by)), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BagOrder(by), 13.0, CREAM));
                    }
                });
                words(c, Says::BagMore, 13.0, QUIET);
            });
        });
        let side = || Node { flex_direction: FlexDirection::Column, row_gap: px(6.0), padding: UiRect::axes(px(16.0), px(PAD)), ..plate(body, SIDE, LIST.y, LIST.x + PLATE_GAP) };
        // What is left out is chosen beside the boxes, so that one sees what becomes of them.
        c.spawn((Shows::BagSieve, side(), BackgroundColor(PAPER))).with_children(|c| {
            for t in Trait::ALL {
                c.spawn((Shows::BagTrait(t), RowOf(t), Node { flex_direction: FlexDirection::Column, row_gap: px(4.0), padding: UiRect::axes(px(7.0), px(5.0)), border_radius: BorderRadius::all(px(8.0)), ..default() }, BackgroundColor(Color::NONE))).with_children(|c| {
                    words(c, Says::BagTrait(t), 13.0, QUIET);
                    c.spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(5.0), row_gap: px(4.0), ..default() }).with_children(|c| for i in 0..t.values().len() {
                        let node = Node { padding: UiRect::axes(px(7.0), px(4.0)), ..button(0.0) };
                        c.spawn((Presses(Press::Value(t, i)), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BagValue(t, i), 14.0, CREAM));
                    });
                });
            }
            c.spawn(Node { margin: UiRect::top(Val::Auto), width: Val::Percent(100.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|c| {
                words(c, Says::BagFits, 14.0, LEAF);
                c.spawn((Presses(Press::Clear), Interaction::None, FocusPolicy::Block, button(10.0), BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BagClear, 14.0, CREAM));
            });
        });
        c.spawn((Shows::BagTold, side(), BackgroundColor(PAPER))).with_children(|c| {
            c.spawn(Node { width: Val::Percent(100.0), height: px(LARGE), justify_content: JustifyContent::Center, ..default() }).with_children(|c| { c.spawn((Picture::Large, ImageNode::default(), picture(LARGE))); });
            words(c, Says::BagName, 21.0, CREAM);
            words(c, Says::BagSort, 14.0, QUIET);
            words(c, Says::BagLeft, 15.0, LEAF);
            words(c, Says::BagAbout, 15.0, CREAM);
        });
    });
}

/// The pointer chooses what it is moved over, and a press takes it.
pub fn point(mut game: ResMut<Game>, motion: Res<AccumulatedMouseMotion>, all: Query<(&Presses, Ref<Interaction>)>, mut was: Local<usize>) {
    if game.paused || game.asks.is_some() {
        return;
    }
    let game = &mut *game;
    let Some(bag) = &mut game.bag else { return };
    let many = bag.ready(&game.play);
    // One that lies still has nothing to say while keys choose, but the page may move under it.
    let moved = motion.delta != Vec2::ZERO || *was != bag.top;
    *was = bag.top;
    for (Presses(what), now) in &all {
        let what = match *what {
            Press::Thing(i) => Press::Thing(bag.top * ACROSS + i),
            other => other,
        };
        match (*now, what) {
            (Interaction::Hovered, Press::Thing(i)) if moved && i < many && !game.pad => bag.at = i,
            (Interaction::Pressed, _) if now.is_changed() && !matches!(what, Press::Thing(i) if i >= many) => game.pressed = Some(what),
            _ => {}
        }
    }
}

/// Lights up what is chosen, and puts the pictures in the boxes.
pub fn light(
    game: Res<Game>,
    mut pictures: ResMut<Pictures>,
    mut plates: Query<(&Presses, &Interaction, &mut BackgroundColor, Option<&mut BorderColor>)>,
    mut rows: Query<(&RowOf, &mut BackgroundColor), Without<Presses>>,
    mut images: Query<(&Picture, &mut ImageNode, &mut Node)>,
) {
    let Some(bag) = &game.bag else { return };
    let (things, ready) = (bag.things(&game.play), bag.ready(&game.play));
    let first = bag.top * ACROSS;
    let out = |i: usize| things.get(i).copied().flatten().is_some_and(|item| game.play.stock.count(item) == 0);
    for (Presses(what), now, mut ground, edge) in &mut plates {
        let on = *now != Interaction::None && !game.pad;
        let want = match what {
            Press::Search => if bag.search.typing || bag.search.on() { CLAY } else if on { CREAM.with_alpha(0.34) } else { TROUGH },
            Press::Filter if bag.sifts.is_some() || bag.sieved() > 0 => CLAY,
            Press::Value(t, i) if bag.sieve.value(*t) == *i => CLAY,
            Press::Filter | Press::Value(..) | Press::Clear => if on { CREAM.with_alpha(0.34) } else { TROUGH },
            Press::Tab(i) if *i == bag.tab && !bag.search.on() => CLAY,
            Press::Sort(by) if *by == bag.sort.by() => CLAY,
            Press::Sort(_) => if on { CREAM.with_alpha(0.34) } else { TROUGH },
            Press::Tab(_) => if on { TROUGH } else { Color::NONE },
            Press::Thing(i) if out(first + i) => OUT,
            Press::Thing(i) if first + i == bag.at && ready > 0 => CREAM.with_alpha(0.34),
            Press::Thing(_) => TROUGH.with_alpha(0.09),
        };
        ground.set_if_neq(BackgroundColor(want));
        if let (Some(mut edge), Press::Thing(i)) = (edge, what) {
            edge.set_if_neq(BorderColor::all(if first + i == bag.at && ready > 0 { CREAM } else { REST }));
        }
    }
    // (With the pointer there is no row to be at.)
    let row = bag.sifts.and_then(|i| bag.sifts_by().get(i).copied());
    for (RowOf(t), mut ground) in &mut rows {
        ground.set_if_neq(BackgroundColor(if Some(*t) == row { TROUGH } else { Color::NONE }));
    }
    for (which, mut image, mut node) in &mut images {
        let i = match which {
            Picture::In(i) => first + i,
            Picture::Large if ready == 0 => usize::MAX,
            Picture::Large => bag.at,
        };
        let shown = things.get(i).and_then(|what| pictures.of(*what));
        let display = if shown.is_some() { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let tint = if out(i) && matches!(which, Picture::In(_)) { FAINT } else { Color::WHITE };
        if let Some(shown) = shown && (image.image != shown || image.color != tint) {
            (image.image, image.color) = (shown, tint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::bar::UNDER, *};

    #[test]
    fn it_leaves_the_ten_boxes_in_sight() {
        const TEN: f32 = 56.0;
        const { assert!(TOP + HEAD + PLATE_GAP + LIST.y <= DRAWN_FOR.y - UNDER - TEN) };
        const { assert!(WIDE <= DRAWN_FOR.x - 40.0) };
    }
}
