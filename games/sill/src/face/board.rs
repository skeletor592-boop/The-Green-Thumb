//! How the two pages of the controls look: a keyboard and a mouse, or a controller, with a label for
//! every action and a line from it to its key. Where everything is, is in `crate::board`.

use super::{CLAY, CREAM, LEAF, PLATE, Says, Shows, TROUGH, column, menu::MenuPlate, words};
use crate::{
    board::{Label, MOST_LABELS, MOUSE, Part, caps, labels, parts},
    game::Game,
    menu::{Page, Row},
};
use bevy::{prelude::*, ui::FocusPolicy};
use oz_input::pad::Family;

/// Keys that do something are a little lighter than the rest.
const BOUND: Color = Color::srgb(0.36, 0.35, 0.25);
const IDLE: Color = Color::srgb(0.15, 0.145, 0.115);
const SHELL: Color = Color::srgb(0.085, 0.082, 0.066);
const LINE: Color = Color::srgba(0.72, 0.80, 0.50, 0.62);
const CHOSEN: Color = Color::srgb(0.98, 0.66, 0.42);
/// How thick lines are, in pixels, and how large the dot at their end.
const THIN: f32 = 1.5;
const THICK: f32 = 3.0;
const DOT: f32 = 7.0;

/// A key of the keyboard or the mouse, by its place among all caps.
#[derive(Component)]
pub struct Key(usize);
/// A part of the controller, and the writing on it.
#[derive(Component)]
pub struct Piece(Part);
#[derive(Component)]
pub struct PieceName(GamepadButton);
#[derive(Component)]
pub struct Tag(usize);
/// The part of it that is only writing.
#[derive(Component)]
pub struct Written;
/// The line of a label to one of its keys, and the dot at the end of that.
#[derive(Component)]
pub struct Line(usize, usize);
#[derive(Component)]
pub struct Dot(usize, usize);

/// A node that lies where a rectangle about the middle is.
fn lies(at: Rect) -> Node {
    Node { position_type: PositionType::Absolute, left: px(at.min.x), top: px(at.min.y), width: px(at.width()), height: px(at.height()), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }
}

fn round(at: Rect, corner: f32) -> Node {
    Node { border_radius: BorderRadius::all(px(corner)), ..lies(at) }
}

fn small(name: &str) -> impl Bundle {
    (Text::new(name), TextFont::from_font_size(13.0), TextColor(CREAM), TextShadow { offset: Vec2::splat(1.0), color: Color::BLACK })
}

pub fn build(commands: &mut Commands) {
    let middle = || Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: px(0.0), height: px(0.0), ..default() };
    commands.spawn((Shows::Board, GlobalZIndex(3), middle())).with_children(|c| {
        c.spawn((Shows::Keyboard, middle())).with_children(|c| {
            let all = caps();
            let keyboard = all.iter().filter(|k| matches!(k.bind, oz_input::bind::Bind::Key(_))).fold(all[0].at, |a, k| a.union(k.at));
            c.spawn((round(keyboard.inflate(10.0), 12.0), BackgroundColor(SHELL)));
            c.spawn((round(MOUSE, 46.0), BackgroundColor(SHELL)));
            for (i, cap) in all.iter().enumerate() {
                c.spawn((Key(i), round(cap.at, 6.0), BackgroundColor(IDLE)));
            }
        });
        c.spawn((Shows::Controller, middle())).with_children(|c| {
            let at = |x: f32, y: f32, wide: f32, high: f32| Rect::from_center_size(Vec2::new(x, y), Vec2::new(wide, high));
            for side in [-1.0_f32, 1.0] {
                c.spawn((round(at(side * 172.0, 52.0, 104.0, 220.0), 52.0), UiTransform::from_rotation(Rot2::radians(-side * 0.27)), BackgroundColor(SHELL)));
            }
            c.spawn((round(at(0.0, -8.0, 410.0, 196.0), 84.0), BackgroundColor(SHELL)));
            for (part, rect, corner) in parts(Family::Xbox) {
                c.spawn((Piece(part), round(rect, corner), BackgroundColor(IDLE)));
            }
        });
        for i in 0..MOST_LABELS {
            for k in 0..2 {
                c.spawn((Line(i, k), Node { height: px(THIN), ..lies(Rect::default()) }, UiTransform::default(), BackgroundColor(LINE), Visibility::Hidden));
                c.spawn((Dot(i, k), round(Rect::default(), DOT), BackgroundColor(LINE), Visibility::Hidden));
            }
        }
        // What is written on the keys lies over the lines, to be read in any case.
        c.spawn((Shows::Keyboard, middle())).with_children(|c| {
            for cap in caps() {
                c.spawn(lies(cap.at)).with_child(small(cap.name));
            }
        });
        c.spawn((Shows::Controller, middle())).with_children(|c| {
            for (part, rect, corner) in parts(Family::Xbox) {
                if let Part::Button(button) = part {
                    c.spawn((Piece(part), round(rect, corner), BackgroundColor(Color::NONE), Written)).with_child((PieceName(button), small("")));
                }
            }
        });
        for i in 0..MOST_LABELS {
            c.spawn((Tag(i), round(Rect::default(), 8.0), BackgroundColor(PLATE), Visibility::Hidden)).with_children(|c| {
                let whole = Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(8.0)), ..column(0.0) };
                c.spawn((MenuPlate(i), Interaction::None, FocusPolicy::Block, whole, BackgroundColor(Color::NONE))).with_children(|c| {
                    words(c, Says::BoardName(i), 13.0, CREAM);
                    words(c, Says::BoardKey(i), 13.0, LEAF);
                });
            });
        }
    });
}

fn seen(yes: bool) -> Visibility {
    if yes { Visibility::Inherited } else { Visibility::Hidden }
}

/// Puts labels and lines where they belong.
pub fn arrange(
    game: Res<Game>,
    mut tags: Query<(&Tag, &mut Node, &mut Visibility)>,
    mut lines: Query<(&Line, &mut Node, &mut UiTransform, &mut Visibility, &mut BackgroundColor), Without<Tag>>,
    mut dots: Query<(&Dot, &mut Node, &mut Visibility, &mut BackgroundColor), (Without<Tag>, Without<Line>)>,
    mut pieces: Query<(&Piece, &mut Node), (Without<Tag>, Without<Line>, Without<Dot>)>,
    mut was: Local<Option<Family>>,
) {
    if !game.paused || !game.page.pictured() {
        return;
    }
    let rows = game.rows();
    let all = labels(&rows, &game);
    let put = |node: &mut Mut<Node>, at: Rect| {
        if node.left != px(at.min.x) || node.top != px(at.min.y) || node.width != px(at.width()) || node.height != px(at.height()) {
            (node.left, node.top, node.width, node.height) = (px(at.min.x), px(at.min.y), px(at.width()), px(at.height()));
        }
    };
    for (Tag(i), mut node, mut shown) in &mut tags {
        shown.set_if_neq(seen(*i < all.len()));
        if let Some(label) = all.get(*i) {
            put(&mut node, label.at);
        }
    }
    // Every action has its line. The one to its second key is only drawn while it is chosen.
    let runs = |i: usize, k: usize| {
        let label: &Label = all.get(i).filter(|_| k == 0 || i == game.row)?;
        label.line(k)
    };
    let colour = |i: usize| BackgroundColor(if i == game.row { CHOSEN } else { LINE });
    for (Line(i, k), mut node, mut turned, mut shown, mut back) in &mut lines {
        let run = runs(*i, *k);
        shown.set_if_neq(seen(run.is_some()));
        if let Some((from, to)) = run {
            let thick = if *i == game.row { THICK } else { THIN };
            put(&mut node, Rect::from_center_size((from + to) * 0.5, Vec2::new(from.distance(to), thick)));
            turned.set_if_neq(UiTransform::from_rotation(Rot2::radians((to - from).to_angle())));
            back.set_if_neq(colour(*i));
        }
    }
    for (Dot(i, k), mut node, mut shown, mut back) in &mut dots {
        let run = runs(*i, *k);
        shown.set_if_neq(seen(run.is_some()));
        if let Some((_, to)) = run {
            put(&mut node, Rect::from_center_size(to, Vec2::splat(DOT)));
            back.set_if_neq(colour(*i));
        }
    }
    if *was != Some(game.family) {
        *was = Some(game.family);
        for (piece, mut node) in &mut pieces {
            if let Some((_, at, _)) = parts(game.family).into_iter().find(|p| p.0 == piece.0) {
                put(&mut node, at);
            }
        }
    }
}

/// Lights up the keys that do something, and most of all those of the chosen row.
pub fn light(
    game: Res<Game>,
    mut keys: Query<(&Key, &mut BackgroundColor), Without<Piece>>,
    mut pieces: Query<(&Piece, &mut BackgroundColor), (Without<Key>, Without<Written>)>,
    mut names: Query<(&PieceName, &mut Text)>,
) {
    if !game.paused || !game.page.pictured() {
        return;
    }
    let rows = game.rows();
    let all = labels(&rows, &game);
    let shade = |at: Rect| {
        let own = |l: &Label| l.to.iter().any(|to| at.contains(*to));
        BackgroundColor(if all.get(game.row).is_some_and(own) { CLAY } else if all.iter().any(own) { BOUND } else { IDLE })
    };
    if game.page == Page::Controls {
        let caps = caps();
        for (Key(i), mut back) in &mut keys {
            back.set_if_neq(shade(caps[*i].at));
        }
        return;
    }
    let parts = parts(game.family);
    for (piece, mut back) in &mut pieces {
        let Some((_, at, _)) = parts.iter().find(|p| p.0 == piece.0) else { continue };
        let ring = matches!(piece.0, Part::LeftStick | Part::RightStick);
        back.set_if_neq(if ring && shade(*at).0 == IDLE { BackgroundColor(TROUGH) } else { shade(*at) });
    }
    for (PieceName(button), mut text) in &mut names {
        // (What is too long for its button stands in the label.)
        const FITS: usize = 2;
        let name = game.family.label(*button);
        let name = if name.len() <= FITS { name } else { "" };
        if text.0 != name {
            text.0 = name.into();
        }
    }
}

/// What a label says under its name.
pub fn value(row: Row, g: &Game) -> String {
    match row {
        // (Their labels are short.)
        Row::Bind(crate::keys::Do::Box(_)) if row.is_heard(g) => "...".into(),
        Row::Bind(_) | Row::Always(_) if g.page == Page::Pad => row.pad_value(g),
        _ => row.value(g),
    }
}
