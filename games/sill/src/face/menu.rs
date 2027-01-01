//! How the menu looks, and what the pointer does in it. What stands in it, and what happens when it
//! is pressed, is in `crate::menu`.

use super::{CLAY, CREAM, LEAF, PLATE, QUIET, Says, Shows, TROUGH, column, words};
use crate::{game::Game, menu::{MOST_PICKS, MOST_ROWS, Page, Row}};
use bevy::{prelude::*, ui::{FocusPolicy, RelativeCursorPosition}};

/// How high a row of the menu is, and the gap under it.
const ROW: f32 = 30.0;
const ROW_GAP: f32 = 4.0;
const ROW_WIDE: f32 = 580.0;
const ROW_PAD: f32 = 14.0;
/// What a list drops down from, and how high each line of it is.
const FIELD: f32 = 290.0;
const PICK: f32 = 30.0;
const PICK_PAD: f32 = 5.0;
const SLIDER: f32 = 220.0;
const KNOB: f32 = 16.0;
const BAR_HIGH: f32 = 6.0;

/// A row of the menu that was clicked, or a line of the list that is open.
#[derive(Resource, Default)]
pub struct Pressed {
    pub row: Option<Row>,
    pub pick: Option<usize>,
}

/// What lies over the house while the menu is up.
const VEIL: Color = Color::srgba(0.05, 0.047, 0.03, 0.80);
/// How wide the main menu is.
const SIDE: f32 = 510.0;
const TITLE_ROW: f32 = 400.0;
/// How far the page is from the window's left edge.
const MARGIN: f32 = 64.0;
/// And the build number from its lower edge.
const BUILD_LOW: f32 = 16.0;
/// How wide the note under the title may be there: longer ones go on in a second line.
const TITLE_NOTE: f32 = SIDE - MARGIN - 24.0;

#[derive(Component)]
pub struct MenuVeil;

/// Around the note under the title.
#[derive(Component)]
pub struct NoteRoom;

#[derive(Component)]
pub struct MenuPlate(pub usize);

/// What a row is set to: a plate of its own if it opens a list or is typed in.
#[derive(Component)]
pub struct Field(usize);

#[derive(Component)]
pub struct PickPlate(usize);

#[derive(Component)]
pub struct PickList;

/// A slider: where it can be pressed, how far it is full, and what is dragged.
#[derive(Component)]
pub struct Track(usize);

#[derive(Component)]
pub struct Full(usize);

#[derive(Component)]
pub struct Knob(usize);

/// How high the line is that says a new key is waited for.
const LISTENS: f32 = 18.0;

/// The page over the house: a title, a note, and the rows.
pub fn build(commands: &mut Commands, whole: Node) {
    let page = Node { padding: UiRect::axes(px(MARGIN), px(30.0)), row_gap: px(6.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::FlexStart, ..whole };
    // The main menu has its rows on a plate of their own, and the pictures are clear beside it.
    let side = Node { position_type: PositionType::Absolute, left: px(0.0), top: px(0.0), width: px(SIDE), height: Val::Percent(100.0), ..default() };
    commands.spawn((Shows::Title, GlobalZIndex(1), side, BackgroundColor(VEIL)));
    commands.spawn((Shows::Menu, GlobalZIndex(2), page, MenuVeil, BackgroundColor(VEIL))).with_children(|c| {
        words(c, Says::MenuTitle, 48.0, CREAM);
        c.spawn(Node { position_type: PositionType::Absolute, left: px(MARGIN), bottom: px(BUILD_LOW), ..default() }).with_children(|c| words(c, Says::MenuBuild, 14.0, QUIET));
        c.spawn((NoteRoom, Node::default())).with_children(|c| words(c, Says::MenuNote, 16.0, QUIET));
        let rows = Node { height: px(MOST_ROWS as f32 * (ROW + ROW_GAP)), margin: UiRect { top: px(14.0), bottom: px(8.0), ..default() }, ..column(ROW_GAP) };
        c.spawn(rows).with_children(|c| {
            for i in 0..MOST_ROWS {
                let row = Node { width: px(ROW_WIDE), height: px(ROW), padding: UiRect::axes(px(ROW_PAD), px(0.0)), column_gap: px(12.0), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, border_radius: BorderRadius::all(px(8.0)), ..default() };
                c.spawn((Shows::MenuRow(i), MenuPlate(i), Interaction::None, FocusPolicy::Block, row, BackgroundColor(Color::NONE))).with_children(|c| {
                    words(c, Says::MenuRow(i), 18.0, CREAM);
                    c.spawn(Node { align_items: AlignItems::Center, column_gap: px(16.0), ..default() }).with_children(|c| {
                        slider(c, i);
                        c.spawn((Field(i), Node { align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, column_gap: px(10.0), border_radius: BorderRadius::all(px(6.0)), ..default() }, BackgroundColor(Color::NONE))).with_children(|c| {
                            words(c, Says::MenuValue(i), 18.0, CREAM);
                            words(c, Says::MenuArrow(i), 16.0, QUIET);
                        });
                    });
                });
            }
            // The list that drops down, over the other rows.
            let list = Node { position_type: PositionType::Absolute, left: px(ROW_WIDE - ROW_PAD - FIELD), width: px(FIELD), padding: UiRect::axes(px(PICK_PAD), px(PICK_PAD)), border_radius: BorderRadius::all(px(8.0)), ..column(0.0) };
            c.spawn((PickList, Shows::Picks, GlobalZIndex(4), FocusPolicy::Block, list, BackgroundColor(Color::srgb(0.13, 0.12, 0.09)))).with_children(|c| {
                for i in 0..MOST_PICKS {
                    let line = Node { height: px(PICK), padding: UiRect::axes(px(9.0), px(0.0)), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(6.0)), ..default() };
                    c.spawn((Shows::Pick(i), PickPlate(i), Interaction::None, FocusPolicy::Block, line, BackgroundColor(Color::NONE))).with_children(|c| words(c, Says::Pick(i), 18.0, CREAM));
                }
            });
        });
        // (Its place is kept, so that nothing moves when it appears.)
        c.spawn(Node { height: px(LISTENS), ..default() }).with_children(|c| words(c, Says::MenuListens, 14.0, QUIET));
    });
}

fn slider(c: &mut ChildSpawnerCommands, i: usize) {
    // Higher than it looks, so that it is easily caught.
    let track = Node { width: px(SLIDER), height: px(ROW), align_items: AlignItems::Center, ..default() };
    c.spawn((Shows::Slider(i), Track(i), Interaction::None, RelativeCursorPosition::default(), FocusPolicy::Block, track)).with_children(|c| {
        c.spawn((Node { width: Val::Percent(100.0), height: px(BAR_HIGH), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(TROUGH))).with_children(|c| {
            c.spawn((Full(i), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(LEAF)));
            let knob = Node { position_type: PositionType::Absolute, left: Val::Percent(0.0), top: px((BAR_HIGH - KNOB) / 2.0), width: px(KNOB), height: px(KNOB), margin: UiRect { left: px(-KNOB / 2.0), ..default() }, border_radius: BorderRadius::MAX, ..default() };
            c.spawn((Knob(i), knob, BackgroundColor(CREAM)));
        });
    });
}

/// No veil over the pictures of the main menu, and shorter rows, so that there is more to be seen of them.
pub fn veil(game: Res<Game>, mut all: Query<&mut BackgroundColor, With<MenuVeil>>, mut rows: Query<&mut Node, With<MenuPlate>>, mut notes: Query<&mut Node, (With<NoteRoom>, Without<MenuPlate>)>) {
    let clear = game.title.is_some() && game.page == Page::Main;
    for mut colour in &mut all {
        colour.set_if_neq(BackgroundColor(if clear { Color::NONE } else { VEIL }));
    }
    let wide = px(if clear { TITLE_ROW } else { ROW_WIDE });
    for mut row in &mut rows {
        if row.width != wide {
            row.width = wide;
        }
    }
    let room = if clear { px(TITLE_NOTE) } else { Val::Auto };
    for mut note in &mut notes {
        if note.max_width != room {
            note.max_width = room;
        }
    }
}

/// The list where it belongs, sliders as far as they are, and plates under what can be opened.
pub fn arrange(
    game: Res<Game>,
    mut list: Query<&mut Node, With<PickList>>,
    mut picks: Query<(&PickPlate, &mut BackgroundColor), Without<Field>>,
    mut fields: Query<(&Field, &mut Node, &mut BackgroundColor), Without<PickList>>,
    mut fulls: Query<(&Full, &mut Node), (Without<PickList>, Without<Field>)>,
    mut knobs: Query<(&Knob, &mut Node), (Without<PickList>, Without<Field>, Without<Full>)>,
) {
    let rows = game.rows();
    if let Some((row, at)) = game.drop
        && let (Some(i), Some((all, _)), Ok(mut node)) = (rows.iter().position(|r| *r == row), game.picks(row), list.single_mut())
    {
        // Down from its row, or up if there is no room under it.
        let high = all.len() as f32 * PICK + PICK_PAD * 2.0;
        let step = ROW + ROW_GAP;
        let under = (i + 1) as f32 * step;
        let top = px(if under + high <= MOST_ROWS as f32 * step { under } else { i as f32 * step - ROW_GAP - high });
        if node.top != top {
            node.top = top;
        }
        for (pick, mut colour) in &mut picks {
            colour.set_if_neq(BackgroundColor(if pick.0 == at { CLAY } else { Color::NONE }));
        }
    }
    for (field, mut node, mut colour) in &mut fields {
        let plate = rows.get(field.0).is_some_and(|r| r.typed() || game.typing == Some(*r) || game.picks(*r).is_some());
        // (Beside a slider as wide as its longest word, so that sliders stand in line.)
        const PERCENT: f32 = 52.0;
        let (wide, pad) = match rows.get(field.0) {
            _ if plate => (px(FIELD), UiRect::axes(px(10.0), px(3.0))),
            Some(r) if r.slides() => (px(PERCENT), UiRect::default()),
            _ => (Val::Auto, UiRect::default()),
        };
        if node.width != wide {
            (node.width, node.padding) = (wide, pad);
        }
        colour.set_if_neq(BackgroundColor(if plate { PLATE } else { Color::NONE }));
    }
    let share = |i: usize| rows.get(i).filter(|r| r.slides()).map(|r| Val::Percent((game.slider(*r) * 100.0).round()));
    for (full, mut node) in &mut fulls {
        if let Some(wide) = share(full.0).filter(|w| node.width != *w) {
            node.width = wide;
        }
    }
    for (knob, mut node) in &mut knobs {
        if let Some(left) = share(knob.0).filter(|l| node.left != *l) {
            node.left = left;
        }
    }
}

/// The pointer chooses rows of the menu, presses them, and drags sliders.
pub fn point(
    mut game: ResMut<Game>,
    mut pressed: ResMut<Pressed>,
    rows: Query<(&MenuPlate, &Interaction), Changed<Interaction>>,
    picks: Query<(&PickPlate, &Interaction), Changed<Interaction>>,
    tracks: Query<(&Track, &Interaction, &RelativeCursorPosition)>,
) {
    if !game.paused || game.listening.is_some() || game.asks.is_some() {
        return;
    }
    let all = game.rows();
    for (row, now) in &rows {
        match now {
            Interaction::None => {}
            Interaction::Hovered => if game.row != row.0 && game.drop.is_none() && row.0 < all.len() { game.row = row.0 },
            Interaction::Pressed => pressed.row = all.get(row.0).copied(),
        }
    }
    for (pick, now) in &picks {
        match now {
            Interaction::None => {}
            Interaction::Hovered => game.drop = game.drop.map(|(row, _)| (row, pick.0)),
            Interaction::Pressed => pressed.pick = Some(pick.0),
        }
    }
    let mut dragged = false;
    for (track, now, at) in &tracks {
        if *now == Interaction::Pressed && let (Some(row), Some(at)) = (all.get(track.0).filter(|r| r.slides()), at.normalized) {
            // (Counted from the middle.)
            game.slide(*row, at.x + 0.5);
            (game.row, dragged) = (track.0, true);
        }
    }
    if game.slid && !dragged {
        game.slid = false;
        game.keep_settings();
    }
}
