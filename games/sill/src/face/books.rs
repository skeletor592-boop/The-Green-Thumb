//! How the computer, the list of the storage room and the encyclopedia look, and what the pointer
//! does in them. What stands in them is in `crate::books`.
//!
//! The page is several plates with a window between them, where the thing itself turns
//! (`scene/things.rs` draws it there).

use super::{CLAY, CREAM, LEAF, QUIET, Says, Shows, TROUGH, column, field, words};
use crate::{books::{Book, By, SHOWN}, game::{Click, Game}};
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, ui::{FocusPolicy, RelativeCursorPosition}};
use oz_shell::fit::DRAWN_FOR;

/// Tabs there may be.
pub const MOST_TABS: usize = 17;
/// Where the page is, in pixels of a window of the size it is drawn for.
const LEFT: f32 = 140.0;
const TOP: f32 = 40.0;
const WIDE: f32 = DRAWN_FOR.x - LEFT * 2.0;
const HIGH: f32 = 640.0;
/// How large it is: it has to fit on the computer's screen (`scene/seat.rs`).
pub const PAGE: Vec2 = Vec2::new(WIDE, HIGH);
const GAP: f32 = 8.0;
const HEAD: f32 = 96.0;
const LIST: f32 = 540.0;
const WINDOW: f32 = 156.0;
const LINE: f32 = 36.0;
/// How large the names of the tabs are, and what is beside and between them.
const TAB: f32 = 13.0;
const TAB_PAD: f32 = 4.0;
const TAB_GAP: f32 = 1.5;
/// The row that says what the shop is in the order of.
const SORTS: f32 = 30.0;
/// Between the tabs and the keys that turn to the last and the next.
pub(super) const APART: f32 = 14.0;
/// How wide the bar is that scrolls the list: wide enough to be caught with the pointer.
const SCROLL: f32 = 14.0;

const PAPER: Color = Color::srgba(0.085, 0.080, 0.058, 0.96);

const BODY: f32 = TOP + HEAD + GAP;
const SIDE: f32 = LEFT + LIST + GAP;

/// The window for the thing itself, from the middle of the screen: right and down.
pub const PICTURE: Rect = Rect { min: Vec2::new(SIDE - DRAWN_FOR.x / 2.0, BODY - DRAWN_FOR.y / 2.0), max: Vec2::new(LEFT + WIDE - DRAWN_FOR.x / 2.0, BODY + WINDOW - DRAWN_FOR.y / 2.0) };

/// What can be pressed with the pointer. Lines are counted from the first that is shown.
#[derive(Component)]
pub struct Presses(Click);

/// What the list is scrolled with: the whole way, and the part of it that is seen.
#[derive(Component)]
pub struct ScrollTrack;
#[derive(Component)]
pub struct ScrollThumb;
/// The dot before a notification, in the colour of what it is about: full while it is new, and only a ring once it was read.
#[derive(Component)]
pub struct Mark(usize);

fn plate(left: f32, top: f32, wide: f32, high: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(left - DRAWN_FOR.x / 2.0), top: px(top - DRAWN_FOR.y / 2.0), width: px(wide), height: px(high), padding: UiRect::axes(px(18.0), px(12.0)), border_radius: BorderRadius::all(px(10.0)), ..default() }
}

fn button(c: &mut ChildSpawnerCommands, click: Click, shows: Shows, says: Says) {
    let node = Node { padding: UiRect::axes(px(16.0), px(8.0)), border_radius: BorderRadius::all(px(8.0)), ..default() };
    c.spawn((shows, Presses(click), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, says, 16.0, CREAM));
}

/// A small button beside a line: one less, or one more.
fn step(c: &mut ChildSpawnerCommands, shows: Shows, click: Click, says: Says) {
    let node = Node { width: px(30.0), height: px(28.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(6.0)), ..default() };
    c.spawn((shows, Presses(click), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, says, 18.0, CREAM));
}

/// Words that never go on in a second line.
fn in_a_line(c: &mut ChildSpawnerCommands, says: Says) {
    c.spawn((says, Text::new(""), TextLayout::no_wrap(), TextFont::from_font_size(16.0), TextColor(CREAM)));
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
            c.spawn(Node { column_gap: px(TAB_GAP), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                c.spawn(Node { margin: UiRect::right(px(APART)), ..default() }).with_children(|c| words(c, Says::BookLast, 14.0, QUIET));
                for i in 0..MOST_TABS {
                    let tab = Node { padding: UiRect::axes(px(TAB_PAD), px(5.0)), flex_shrink: 0.0, border_radius: BorderRadius::all(px(7.0)), ..default() };
                    c.spawn((Shows::BookTab(i), Presses(Click::Tab(i)), Interaction::None, FocusPolicy::Block, tab, BackgroundColor(Color::NONE))).with_children(|c| words(c, Says::BookTab(i), TAB, CREAM));
                }
                c.spawn(Node { margin: UiRect::left(px(APART)), ..default() }).with_children(|c| words(c, Says::BookNext, 14.0, QUIET));
            });
        });
        let body = HIGH - HEAD - GAP;
        c.spawn((Node { padding: UiRect::axes(px(10.0), px(10.0)), ..plate(LEFT, BODY, LIST, body) }, BackgroundColor(PAPER))).with_children(|c| {
            c.spawn(Node { width: Val::Percent(100.0), ..column(0.0) }).with_children(|c| {
                c.spawn((Shows::BookSort, Node { height: px(SORTS), padding: UiRect { left: px(10.0), bottom: px(4.0), ..default() }, column_gap: px(5.0), align_items: AlignItems::Center, ..default() })).with_children(|c| {
                    words(c, Says::BookSorts, 13.0, QUIET);
                    for by in By::ALL {
                        let node = Node { padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, border_radius: BorderRadius::all(px(6.0)), ..default() };
                        c.spawn((Shows::Order(by), Presses(Click::Sort(Some(by))), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BookSort(by), 13.0, CREAM));
                    }
                });
                // The lines, and beside them the bar that shows which of them are seen.
                c.spawn(Node { width: Val::Percent(100.0), column_gap: px(6.0), ..default() }).with_children(|c| {
                    c.spawn(Node { flex_grow: 1.0, ..column(0.0) }).with_children(|c| {
                        for i in 0..SHOWN {
                            let line = between(Node { width: Val::Percent(100.0), height: px(LINE), padding: UiRect::axes(px(10.0), px(0.0)), border_radius: BorderRadius::all(px(7.0)), ..default() });
                            c.spawn((Shows::BookLine(i), Presses(Click::Line(i)), Interaction::None, FocusPolicy::Block, line, BackgroundColor(Color::NONE))).with_children(|c| {
                                c.spawn(Node { align_items: AlignItems::Center, ..default() }).with_children(|c| {
                                    const DOT: f32 = 11.0;
                                    let dot = Node { width: px(DOT), height: px(DOT), margin: UiRect::right(px(10.0)), border: UiRect::all(px(2.0)), border_radius: BorderRadius::MAX, flex_shrink: 0.0, ..default() };
                                    c.spawn((Shows::BookMark(i), Mark(i), dot, BackgroundColor(Color::NONE), BorderColor::all(Color::NONE)));
                                    in_a_line(c, Says::BookLine(i));
                                });
                                c.spawn(Node { column_gap: px(12.0), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                                    in_a_line(c, Says::BookPrice(i));
                                    c.spawn((Shows::BookSteps(i), Node { column_gap: px(4.0), align_items: AlignItems::Center, ..default() })).with_children(|c| {
                                        step(c, Shows::BookFewer(i), Click::Fewer(i), Says::BookLess);
                                        c.spawn(Node { width: px(24.0), justify_content: JustifyContent::Center, ..default() }).with_children(|c| words(c, Says::BookWant(i), 16.0, CREAM));
                                        step(c, Shows::BookMore(i), Click::More(i), Says::BookMoreOf);
                                    });
                                });
                            });
                        }
                        // After the last of them, for what is done with all.
                        let node = Node { padding: UiRect::axes(px(14.0), px(6.0)), margin: UiRect { left: px(10.0), top: px(6.0), ..default() }, align_self: AlignSelf::FlexStart, border_radius: BorderRadius::all(px(8.0)), ..default() };
                        c.spawn((Shows::BookSellAll, Presses(Click::SellAll), Interaction::None, FocusPolicy::Block, node, BackgroundColor(TROUGH))).with_children(|c| words(c, Says::BookSellAll, 15.0, CREAM));
                    });
                    let track = Node { width: px(SCROLL), height: px(SHOWN as f32 * LINE), border_radius: BorderRadius::MAX, flex_shrink: 0.0, ..default() };
                    c.spawn((ScrollTrack, Interaction::None, RelativeCursorPosition::default(), FocusPolicy::Block, track, Visibility::Hidden, BackgroundColor(TROUGH))).with_children(|c| {
                        let thumb = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() };
                        c.spawn((ScrollThumb, thumb, BackgroundColor(QUIET)));
                    });
                });
                c.spawn(Node { padding: UiRect::axes(px(7.0), px(5.0)), ..default() }).with_children(|c| words(c, Says::BookMore, 13.0, QUIET));
            });
        });
        let under = BODY + WINDOW + GAP;
        c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(7.0), ..plate(SIDE, under, WIDE - LIST - GAP, body - WINDOW - GAP) }, BackgroundColor(PAPER))).with_children(|c| {
            words(c, Says::BookName, 22.0, CREAM);
            words(c, Says::BookUnder, 15.0, LEAF);
            words(c, Says::BookText, 15.0, CREAM);
            c.spawn(Node { position_type: PositionType::Absolute, left: px(18.0), right: px(18.0), bottom: px(14.0), align_items: AlignItems::FlexStart, ..column(10.0) }).with_children(|c| {
                words(c, Says::BookSaid, 15.0, LEAF);
                button(c, Click::Does, Shows::BookDoes, Says::BookDoes);
            });
        });
    });
}

/// The pointer chooses lines, and presses them, tabs and buttons.
pub fn point(mut game: ResMut<Game>, motion: Res<AccumulatedMouseMotion>, all: Query<(&Presses, Ref<Interaction>)>) {
    if game.paused {
        return;
    }
    let game = &mut *game;
    let Some(book) = &mut game.book else { return };
    let many = book.lines(&game.play, &game.cart).len();
    for (Presses(what), now) in &all {
        // (Whatever lies under a pointer that nobody moves has not been looked at.)
        if let Click::Line(i) = what && *now == Interaction::Hovered && motion.delta != Vec2::ZERO && !game.pad {
            book.hovers(book.top + i, &mut game.play, &game.cart);
        }
        if !now.is_changed() {
            continue;
        }
        let what = match *what {
            Click::Line(i) => Click::Line(book.top + i),
            Click::Fewer(i) => Click::Fewer(book.top + i),
            Click::More(i) => Click::More(book.top + i),
            other => other,
        };
        match *now {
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

/// Drags the list by its bar, and shows there how long it is and where one is in it.
pub fn scroll(mut game: ResMut<Game>, mut tracks: Query<(&Interaction, &RelativeCursorPosition, &mut Visibility), With<ScrollTrack>>, mut thumbs: Query<(&mut Node, &mut BackgroundColor), With<ScrollThumb>>) {
    let (many, top) = match game.reads() {
        Some(book) => (book.lines(&game.play, &game.cart).len(), book.top),
        None => (0, 0),
    };
    let long = many > SHOWN;
    let seen = SHOWN as f32 / many.max(1) as f32;
    let mut held = false;
    for (now, at, mut shown) in &mut tracks {
        shown.set_if_neq(if long { Visibility::Inherited } else { Visibility::Hidden });
        if long && *now == Interaction::Pressed && let Some(at) = at.normalized {
            held = true;
            // (Counted from the middle, and the thumb is held by its own.)
            let share = (at.y + 0.5 - seen * 0.5) / (1.0 - seen);
            if let Some(book) = &mut game.bypass_change_detection().book {
                book.scroll_to(share, many);
            }
        }
        held |= *now == Interaction::Hovered;
    }
    let top = game.book.as_ref().map_or(top, |b| b.top);
    for (mut node, mut colour) in &mut thumbs {
        let (high, down) = (Val::Percent(seen.min(1.0) * 100.0), Val::Percent(top as f32 / many.max(1) as f32 * 100.0));
        if (node.height, node.top) != (high, down) {
            (node.height, node.top) = (high, down);
        }
        colour.set_if_neq(BackgroundColor(if held { CLAY } else { QUIET }));
    }
}

/// Tells new notifications from those that were read.
pub fn mark(game: Res<Game>, mut all: Query<(&Mark, &mut BackgroundColor, &mut BorderColor)>) {
    let Some(book) = game.book.as_ref().filter(|b| b.book == Book::Notices) else { return };
    let lines = book.lines(&game.play, &game.cart);
    for (Mark(i), mut full, mut ring) in &mut all {
        let Some(n) = book.notice(book.top + i, &game.play, &lines) else { continue };
        let [_, r, g, b] = n.kind.colour().to_be_bytes();
        let colour = Color::srgb_u8(r, g, b);
        full.set_if_neq(BackgroundColor(if n.read { Color::NONE } else { colour }));
        ring.set_if_neq(BorderColor::all(if n.read { colour.with_alpha(0.45) } else { colour }));
    }
}

/// Lights up what is chosen, and what the pointer is on.
pub fn light(game: Res<Game>, mut all: Query<(&Presses, &Interaction, &mut BackgroundColor)>, mut inks: Query<(&Says, &mut TextColor)>) {
    /// How much is seen of a button that has nothing to do yet.
    const GRAY: f32 = 0.4;
    let Some(book) = &game.book else { return };
    let ready = book.ready(&game.play, &game.cart);
    for (says, mut ink) in &mut inks {
        if *says == Says::BookDoes {
            ink.set_if_neq(TextColor(if ready { CREAM } else { QUIET.with_alpha(GRAY) }));
        }
    }
    for (Presses(what), now, mut colour) in &mut all {
        let on = *now != Interaction::None && !game.pad;
        let want = match what {
            Click::Line(i) if book.top + i == book.row => CLAY,
            Click::Search => if book.search.typing || book.search.on() { CLAY } else if on { LEAF.with_alpha(0.5) } else { TROUGH },
            Click::Tab(i) if *i == book.tab && !book.search.on() => CLAY,
            Click::Sort(Some(by)) if *by == book.sort.by() => CLAY,
            Click::Does if !ready => TROUGH.with_alpha(TROUGH.alpha() * GRAY),
            Click::SellAll if book.sure || on => CLAY,
            Click::SellAll => LEAF.with_alpha(0.3),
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

    #[test]
    fn everything_has_its_place_on_the_page() {
        let body = HIGH - HEAD - GAP;
        assert!(SORTS + SHOWN as f32 * LINE + 20.0 + 24.0 <= body, "their order, the lines, and that there are more");
        assert!(PICTURE.max.x <= DRAWN_FOR.x / 2.0 && PICTURE.width() > 300.0);
        assert!([Book::Computer, Book::Storage, Book::Guide, Book::Notices].iter().all(|b| b.tabs().len() <= MOST_TABS));
    }

    /// Even with much in the cart and orders to send.
    #[test]
    fn the_tabs_stay_inside_the_page() {
        /// How wide a letter is, as a part of its height; those of the two keys beside the tabs are larger.
        const LETTER: f32 = 0.62;
        let home = crate::testing::home();
        let p = crate::play::Play::garden_house(&home.house, &home.light);
        let cart = vec![(crate::stock::Item::Seeds(crate::plants::Species::Basil), 99)];
        for book in [Book::Computer, Book::Storage, Book::Guide, Book::Notices] {
            let tabs = book.tabs();
            let more = if book == Book::Computer { " 4".len() } else { 0 };
            let letters = tabs.iter().map(|t| t.name(&p, &cart).len()).sum::<usize>() + more;
            let wide = letters as f32 * LETTER * TAB + tabs.len() as f32 * (TAB_PAD * 2.0 + TAB_GAP) + 2.0 * (APART + LETTER * 14.0) + TAB_GAP;
            assert!(wide <= WIDE - 36.0, "{}: {wide}", tabs.len());
        }
    }
}
