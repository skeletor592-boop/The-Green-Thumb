//! How the menu looks, and what the pointer does in it. What stands in it, and what happens when it
//! is pressed, is in `crate::menu`.

use super::{CLAY, CREAM, LEAF, PLATE, QUIET, Says, Shows, TROUGH, column, words};
use crate::{game::Game, menu::{MOST_PICKS, MOST_ROWS, Page, Row}};
use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, ui::{FocusPolicy, RelativeCursorPosition}, window::PrimaryWindow};

/// How high a row of the menu is, and the gap under it.
const ROW: f32 = 30.0;
const ROW_GAP: f32 = 4.0;
const ROW_WIDE: f32 = 580.0;
const ROW_PAD: f32 = 14.0;
/// Where save files are listed, with what is in each of them in columns.
const FILES_WIDE: f32 = 650.0;
/// What is left over a row with which something else begins.
const APART: f32 = 12.0;
/// What a list drops down from, and how high each line of it is.
const FIELD: f32 = 290.0;
const PICK: f32 = 30.0;
const PICK_PAD: f32 = 5.0;
const SLIDER: f32 = 220.0;
const KNOB: f32 = 16.0;
const BAR_HIGH: f32 = 6.0;
/// How wide the line is that shows where one is in the rows.
const RAIL: f32 = 6.0;

/// A row of the menu that was clicked, or a line of the list that is open.
#[derive(Resource, Default)]
pub struct Pressed {
    pub row: Option<Row>,
    pub pick: Option<usize>,
}

/// What lies over the house while the menu is up.
const VEIL: Color = Color::srgba(0.05, 0.047, 0.03, 0.80);
/// The same beside the plate with the rows, where the house may be seen.
const THIN: Color = Color::srgba(0.05, 0.047, 0.03, 0.35);
/// How wide the main menu is.
const SIDE: f32 = 510.0;
const TITLE_ROW: f32 = 400.0;
/// The same of every other page. On the one where one is dressed the figure stands beside it.
pub const DRESSING_SIDE: f32 = 672.0;
/// How far the page is from the window's left edge.
const MARGIN: f32 = 64.0;
/// How large the letters of a title are.
const TITLE: f32 = 48.0;
/// And the build number from its lower edge.
const BUILD_LOW: f32 = 16.0;
/// How wide the note under the title may be there: longer ones go on in a second line.
const TITLE_NOTE: f32 = SIDE - MARGIN - 24.0;
/// Room for two lines of it is always kept, so that the rows stay where they are when it changes.
const NOTE_HIGH: f32 = 40.0;

#[derive(Component)]
pub struct MenuVeil;

/// The plate under the rows where the page has no veil.
#[derive(Component)]
pub struct MenuSide;

/// Around the note under the title.
#[derive(Component)]
pub struct NoteRoom;

/// What the rows are seen through, and the plate with all of them that moves behind it.
#[derive(Component)]
pub struct Opening;
#[derive(Component)]
pub struct Rows;
/// Shows how long the rows go on, and where one is.
#[derive(Component)]
pub struct Rail;
#[derive(Component)]
pub struct RailThumb;

/// Which rows are seen: the first of them, and how many at once. All of them, unless everything is drawn so large
/// that there is no room.
#[derive(Resource)]
pub struct Reach {
    top: usize,
    many: usize,
    /// The row that was chosen last, and frames in which a pointer that lies still chooses none because the rows moved.
    last: usize,
    still: u8,
}

impl Default for Reach {
    fn default() -> Self {
        Self { top: 0, many: MOST_ROWS, last: 0, still: 0 }
    }
}

/// How many rows there is room for in a window so high.
fn room_for(high: f32, apart: f32) -> usize {
    /// What stands over them and under them: the title, the note, and the edges.
    const REST: f32 = 232.0;
    const LEAST: usize = 4;
    (((high - REST - apart) / (ROW + ROW_GAP)) as usize).clamp(LEAST, MOST_ROWS)
}

/// How far under the first row another is, with what is left between them.
fn down_to(game: &Game, rows: &[Row], i: usize) -> f32 {
    i as f32 * (ROW + ROW_GAP) + apart(game, &rows[..(i + 1).min(rows.len())])
}

/// What is left over some rows in all.
fn apart(game: &Game, rows: &[Row]) -> f32 {
    rows.iter().filter(|r| game.sets_apart(**r)).count() as f32 * APART
}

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

/// How far a list may reach over the first row.
const OVER_ROWS: f32 = 60.0;
/// How high the line is that says a new key is waited for.
const LISTENS: f32 = 18.0;

/// The page over the house: a title, a note, and the rows.
pub fn build(commands: &mut Commands, whole: Node) {
    let page = Node { padding: UiRect::axes(px(MARGIN), px(30.0)), row_gap: px(6.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::FlexStart, ..whole };
    // The main menu has its rows on a plate of their own, and the pictures are clear beside it.
    let side = Node { position_type: PositionType::Absolute, left: px(0.0), top: px(0.0), width: px(SIDE), height: Val::Percent(100.0), ..default() };
    commands.spawn((Shows::Side, MenuSide, GlobalZIndex(1), side, BackgroundColor(VEIL)));
    commands.spawn((Shows::Menu, GlobalZIndex(2), page, MenuVeil, BackgroundColor(VEIL))).with_children(|c| {
        words(c, Says::MenuTitle, TITLE, CREAM);
        c.spawn(Node { position_type: PositionType::Absolute, left: px(MARGIN), bottom: px(BUILD_LOW), ..default() }).with_children(|c| words(c, Says::MenuBuild, 14.0, QUIET));
        c.spawn((NoteRoom, Node { min_height: px(NOTE_HIGH), ..default() })).with_children(|c| words(c, Says::MenuNote, 16.0, QUIET));
        let opening = Node { height: px(MOST_ROWS as f32 * (ROW + ROW_GAP)), flex_shrink: 0.0, margin: UiRect { top: px(14.0), bottom: px(8.0), ..default() }, ..default() };
        c.spawn((Opening, opening)).with_children(|c| {
            c.spawn((Rows, ScrollPosition::default(), Node { height: Val::Percent(100.0), overflow: Overflow::scroll_y(), ..column(ROW_GAP) })).with_children(|c| {
            for i in 0..MOST_ROWS {
                let row = Node { width: px(ROW_WIDE), height: px(ROW), flex_shrink: 0.0, padding: UiRect::axes(px(ROW_PAD), px(0.0)), column_gap: px(12.0), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, border_radius: BorderRadius::all(px(8.0)), ..default() };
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
            });
            let rail = Node { position_type: PositionType::Absolute, right: px(-RAIL * 2.0), width: px(RAIL), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() };
            c.spawn((Rail, rail, Visibility::Hidden, BackgroundColor(TROUGH))).with_children(|c| {
                c.spawn((RailThumb, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(QUIET)));
            });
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
pub(super) fn veil(game: Res<Game>, mut all: Query<&mut BackgroundColor, With<MenuVeil>>, mut rows: Query<(&MenuPlate, &mut Node), With<Shows>>, mut notes: Query<&mut Node, (With<NoteRoom>, Without<MenuPlate>)>, mut sides: Query<&mut Node, (With<MenuSide>, Without<MenuPlate>, Without<NoteRoom>)>) {
    let clear = game.title.is_some() && game.page == Page::Main;
    let bright = clear || game.page == Page::Character;
    let files = matches!(game.page, Page::Files(_) | Page::Names(_) | Page::Delete(_));
    for mut colour in &mut all {
        colour.set_if_neq(BackgroundColor(if bright { Color::NONE } else if game.page.pictured() { VEIL } else { THIN }));
    }
    let side = px(if clear { SIDE } else if files { DRESSING_SIDE + FILES_WIDE - ROW_WIDE } else { DRESSING_SIDE });
    for mut plate in &mut sides {
        if plate.width != side {
            plate.width = side;
        }
    }
    let wide = px(if clear { TITLE_ROW } else if files { FILES_WIDE } else { ROW_WIDE });
    let all = game.rows();
    for (i, mut row) in &mut rows {
        let over = px(if all.get(i.0).is_some_and(|r| game.sets_apart(*r)) { APART } else { 0.0 });
        if (row.width, row.margin.top) != (wide, over) {
            (row.width, row.margin.top) = (wide, over);
        }
    }
    let room = px(if clear { TITLE_NOTE } else { ROW_WIDE });
    for mut note in &mut notes {
        if note.max_width != room {
            note.max_width = room;
        }
    }
}

/// Moves the rows so that the chosen one is seen, or with the wheel, if there are more than there is room for.
#[allow(clippy::type_complexity)]
pub fn scroll(
    game: Res<Game>,
    wheel: Res<AccumulatedMouseScroll>,
    scale: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut reach: ResMut<Reach>,
    mut openings: Query<&mut Node, With<Opening>>,
    mut rows: Query<&mut ScrollPosition, With<Rows>>,
    mut rails: Query<&mut Visibility, With<Rail>>,
    mut thumbs: Query<&mut Node, (With<RailThumb>, Without<Opening>)>,
) {
    let Ok(window) = windows.single() else { return };
    let rows_now = game.rows();
    let between = apart(&game, &rows_now);
    let (all, many) = (rows_now.len(), room_for(window.height() / scale.0, between));
    let was = reach.top;
    if reach.many != many || reach.last != game.row {
        // (From the top there is also what stands over the first row.)
        reach.top = reach.top.clamp((game.row + 1).saturating_sub(many), game.row);
    } else if game.paused && game.drop.is_none() && wheel.delta.y != 0.0 {
        reach.top = if wheel.delta.y < 0.0 { reach.top + 1 } else { reach.top.saturating_sub(1) };
    }
    reach.top = reach.top.min(all.saturating_sub(many));
    (reach.many, reach.last) = (many, game.row);
    /// Frames until the pointer has been told what it is on now.
    const SETTLES: u8 = 3;
    reach.still = if reach.top != was { SETTLES } else { reach.still.saturating_sub(1) };
    let step = ROW + ROW_GAP;
    let high = px(many as f32 * step + between);
    for mut node in &mut openings {
        if node.height != high {
            node.height = high;
        }
    }
    for mut at in &mut rows {
        let to = Vec2::new(0.0, if reach.top == 0 { 0.0 } else { down_to(&game, &rows_now, reach.top) });
        if at.0 != to {
            at.0 = to;
        }
    }
    for mut shown in &mut rails {
        // (Labels about a picture are all seen at once: there is nothing to move.)
        shown.set_if_neq(if all > many && !game.page.pictured() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let share = |n: usize| Val::Percent(n as f32 / all.max(1) as f32 * 100.0);
    for mut node in &mut thumbs {
        if (node.top, node.height) != (share(reach.top), share(many)) {
            (node.top, node.height) = (share(reach.top), share(many));
        }
    }
}

/// The list where it belongs, sliders as far as they are, and plates under what can be opened.
pub fn arrange(
    game: Res<Game>,
    reach: Res<Reach>,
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
        let first = if reach.top == 0 { 0.0 } else { down_to(&game, &rows, reach.top) };
        let down = down_to(&game, &rows, i) - first;
        let (under, over) = (down + step, down - ROW_GAP - high);
        // (Where there is room neither over nor under it, it lies over the row itself.)
        let lowest = reach.many as f32 * step + apart(&game, &rows) - high;
        let top = px(if under <= lowest { under } else if over >= 0.0 { over } else { lowest.min(under).max(-OVER_ROWS) });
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
    reach: Res<Reach>,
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
            Interaction::Hovered => if reach.still == 0 && game.row != row.0 && game.drop.is_none() && row.0 < all.len() { game.row = row.0 },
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::Why;

    /// The name of the game stands on the narrower panel that leaves more of the picture.
    #[test]
    fn titles_stay_on_their_panel() {
        /// How wide a letter is, as a part of its height.
        const LETTER: f32 = 0.6;
        let fits = |page: Page, wide: f32| assert!(MARGIN + page.title().len() as f32 * LETTER * TITLE <= wide, "{}", page.title());
        fits(Page::Main, SIDE);
        for page in [Page::Modes, Page::Files(Why::New), Page::Files(Why::Save), Page::Files(Why::Load), Page::Names(Why::Load), Page::Delete(Why::Load), Page::Coop, Page::Stats, Page::Character, Page::Graphics, Page::Sound, Page::Interface] {
            fits(page, DRESSING_SIDE);
        }
    }
}
