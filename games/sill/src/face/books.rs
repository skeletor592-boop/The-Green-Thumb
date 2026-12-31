//! How the computer, the list of the storage room and the encyclopedia look, and what the pointer
//! does in them. What stands in them is in `crate::books`.
//!
//! The page is several plates with a window between them, where the thing itself turns
//! (`scene/things.rs` draws it there).

use super::{CLAY, CREAM, LEAF, QUIET, Says, Shows, TROUGH, column, field, words};
use crate::{books::{By, SHOWN}, game::{Click, Game}};
use bevy::{prelude::*, ui::FocusPolicy};
use oz_shell::fit::DRAWN_FOR;

/// Tabs there may be.
pub const MOST_TABS: usize = 11;
/// Where the page is, in pixels of a window of the size it is drawn for.
const LEFT: f32 = 140.0;
const TOP: f32 = 40.0;
const WIDE: f32 = DRAWN_FOR.x - LEFT * 2.0;
const HIGH: f32 = 640.0;
/// How large it is: it has to fit on the computer's screen (`scene/seat.rs`).
#[cfg(test)]
pub const PAGE: Vec2 = Vec2::new(WIDE, HIGH);
const GAP: f32 = 8.0;
const HEAD: f32 = 96.0;
const FOOT: f32 = 48.0;
const LIST: f32 = 540.0;
const WINDOW: f32 = 156.0;
const LINE: f32 = 36.0;
/// The row that says what the shop is in the order of.
const SORTS: f32 = 30.0;

const PAPER: Color = Color::srgba(0.085, 0.080, 0.058, 0.96);

const BODY: f32 = TOP + HEAD + GAP;
const SIDE: f32 = LEFT + LIST + GAP;

/// The window for the thing itself, from the middle of the screen: right and down.
pub const PICTURE: Rect = Rect { min: Vec2::new(SIDE - DRAWN_FOR.x / 2.0, BODY - DRAWN_FOR.y / 2.0), max: Vec2::new(LEFT + WIDE - DRAWN_FOR.x / 2.0, BODY + WINDOW - DRAWN_FOR.y / 2.0) };

/// What can be pressed with the pointer. Lines are counted from the first that is shown.
#[derive(Component)]
pub struct Presses(Click);

fn plate(left: f32, top: f32, wide: f32, high: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(left - DRAWN_FOR.x / 2.0), top: px(top - DRAWN_FOR.y / 2.0), width: px(wide), height: px(high), padding: UiRect::axes(px(18.0), px(12.0)), border_radius: BorderRadius::all(px(10.0)), ..default() }
}

fn button(c: &mut ChildSpawnerCommands, click: Click, shows: Shows, says: Says) {
    let node = Node { padding: UiRect::axes(px(16.0), px(8.0)), border_radius: BorderRadius::all(px(8.0)), ..default() };
    c.spawn((shows, Presses(click), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, says, 16.0, CREAM));
}

/// A small button beside a line: one less, or one more.
fn step(c: &mut ChildSpawnerCommands, click: Click, says: Says) {
    let node = Node { width: px(30.0), height: px(28.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(6.0)), ..default() };
    c.spawn((Presses(click), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, says, 18.0, CREAM));
}

pub fn build(commands: &mut Commands) {
    // Everything is placed from the middle, so that it fits windows of any shape.
    let middle = Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: px(0.0), height: px(0.0), ..default() };
    commands.spawn((Shows::Book, GlobalZIndex(1), middle)).with_children(|c| {
        let between = |node: Node| Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..node };
        c.spawn((Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, ..plate(LEFT, TOP, WIDE, HEAD) }, BackgroundColor(PAPER))).with_children(|c| {
            c.spawn(between(Node { width: Val::Percent(100.0), ..default() })).with_children(|c| {
                words(c, Says::BookTitle, 26.0, CREAM);
                c.spawn((Presses(Click::Search), Interaction::None, FocusPolicy::Block, field(), BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BookFind, 16.0, CREAM));
                words(c, Says::BookMoney, 18.0, LEAF);
            });
            c.spawn(Node { column_gap: px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                words(c, Says::BookLast, 14.0, QUIET);
                for i in 0..MOST_TABS {
                    let tab = Node { padding: UiRect::axes(px(7.0), px(5.0)), border_radius: BorderRadius::all(px(7.0)), ..default() };
                    c.spawn((Shows::BookTab(i), Presses(Click::Tab(i)), Interaction::None, FocusPolicy::Block, tab, BackgroundColor(Color::NONE))).with_children(|c| words(c, Says::BookTab(i), 15.0, CREAM));
                }
                words(c, Says::BookNext, 14.0, QUIET);
            });
        });
        let body = HIGH - HEAD - FOOT - GAP * 2.0;
        c.spawn((Node { padding: UiRect::axes(px(10.0), px(10.0)), ..plate(LEFT, BODY, LIST, body) }, BackgroundColor(PAPER))).with_children(|c| {
            c.spawn(Node { width: Val::Percent(100.0), ..column(0.0) }).with_children(|c| {
                c.spawn((Shows::BookSort, Node { height: px(SORTS), padding: UiRect { left: px(10.0), bottom: px(4.0), ..default() }, column_gap: px(5.0), align_items: AlignItems::Center, ..default() })).with_children(|c| {
                    words(c, Says::BookSorts, 13.0, QUIET);
                    for by in By::ALL {
                        let node = Node { padding: UiRect::axes(px(9.0), px(4.0)), border_radius: BorderRadius::all(px(6.0)), ..default() };
                        c.spawn((Presses(Click::Sort(Some(by))), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BookSort(by), 13.0, CREAM));
                    }
                });
                for i in 0..SHOWN {
                    let line = between(Node { width: Val::Percent(100.0), height: px(LINE), padding: UiRect::axes(px(10.0), px(0.0)), border_radius: BorderRadius::all(px(7.0)), ..default() });
                    c.spawn((Shows::BookLine(i), Presses(Click::Line(i)), Interaction::None, FocusPolicy::Block, line, BackgroundColor(Color::NONE))).with_children(|c| {
                        words(c, Says::BookLine(i), 16.0, CREAM);
                        c.spawn(Node { column_gap: px(12.0), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                            words(c, Says::BookPrice(i), 16.0, CREAM);
                            c.spawn((Shows::BookSteps(i), Node { column_gap: px(4.0), align_items: AlignItems::Center, ..default() })).with_children(|c| {
                                step(c, Click::Fewer(i), Says::BookLess);
                                c.spawn(Node { width: px(24.0), justify_content: JustifyContent::Center, ..default() }).with_children(|c| words(c, Says::BookWant(i), 16.0, CREAM));
                                step(c, Click::More(i), Says::BookMoreOf);
                            });
                        });
                    });
                }
                c.spawn(Node { padding: UiRect::axes(px(7.0), px(5.0)), ..default() }).with_children(|c| words(c, Says::BookMore, 13.0, QUIET));
            });
        });
        let under = BODY + WINDOW + GAP;
        c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(7.0), ..plate(SIDE, under, WIDE - LIST - GAP, body - WINDOW - GAP) }, BackgroundColor(PAPER))).with_children(|c| {
            words(c, Says::BookName, 22.0, CREAM);
            words(c, Says::BookUnder, 15.0, LEAF);
            words(c, Says::BookText, 15.0, CREAM);
            c.spawn(Node { position_type: PositionType::Absolute, left: px(18.0), bottom: px(14.0), column_gap: px(10.0), ..default() }).with_children(|c| {
                button(c, Click::Does, Shows::BookDoes, Says::BookDoes);
            });
        });
        c.spawn((between(plate(LEFT, TOP + HIGH - FOOT, WIDE, FOOT)), BackgroundColor(PAPER))).with_children(|c| {
            words(c, Says::BookSaid, 16.0, LEAF);
            words(c, Says::BookHelp, 14.0, QUIET);
        });
    });
}

/// The pointer chooses lines, and presses them, tabs and buttons.
pub fn point(mut game: ResMut<Game>, all: Query<(&Presses, &Interaction), Changed<Interaction>>) {
    if game.paused {
        return;
    }
    let game = &mut *game;
    let Some(book) = &mut game.book else { return };
    let many = book.lines(&game.play, &game.cart).len();
    for (Presses(what), now) in &all {
        let what = match *what {
            Click::Line(i) => Click::Line(book.top + i),
            Click::Fewer(i) => Click::Fewer(book.top + i),
            Click::More(i) => Click::More(book.top + i),
            other => other,
        };
        match now {
            Interaction::None => {}
            Interaction::Hovered => {
                if let Click::Line(i) | Click::Fewer(i) | Click::More(i) = what && i < many && !game.pad {
                    book.choose(i);
                }
            }
            Interaction::Pressed => game.click = Some(what),
        }
    }
}

/// Lights up what is chosen, and what the pointer is on.
pub fn light(game: Res<Game>, mut all: Query<(&Presses, &Interaction, &mut BackgroundColor)>) {
    let Some(book) = &game.book else { return };
    for (Presses(what), now, mut colour) in &mut all {
        let on = *now != Interaction::None && !game.pad;
        let want = match what {
            Click::Line(i) if book.top + i == book.row => CLAY,
            Click::Search => if book.search.typing || book.search.on() { CLAY } else if on { LEAF.with_alpha(0.5) } else { TROUGH },
            Click::Tab(i) if *i == book.tab && !book.search.on() => CLAY,
            Click::Sort(Some(by)) if *by == book.sort.by() => CLAY,
            Click::Does if on => CLAY,
            // (On the line that is chosen they would not be seen in its colour.)
            Click::Fewer(_) | Click::More(_) if on => LEAF.with_alpha(0.75),
            Click::Does | Click::Fewer(_) | Click::More(_) => TROUGH,
            Click::Sort(_) if on => LEAF.with_alpha(0.5),
            Click::Sort(_) => TROUGH,
            _ if on => TROUGH,
            _ => Color::NONE,
        };
        colour.set_if_neq(BackgroundColor(want));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::Book;

    #[test]
    fn everything_has_its_place_on_the_page() {
        let body = HIGH - HEAD - FOOT - GAP * 2.0;
        assert!(SORTS + SHOWN as f32 * LINE + 20.0 + 24.0 <= body, "their order, the lines, and that there are more");
        assert!(PICTURE.max.x <= DRAWN_FOR.x / 2.0 && PICTURE.width() > 300.0);
        assert!([Book::Computer, Book::Storage, Book::Guide].iter().all(|b| b.tabs().len() <= MOST_TABS));
    }
}
