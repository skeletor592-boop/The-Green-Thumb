//! What friends write to each other, over the lower left corner, and the field that one writes in.

use super::{CREAM, LEAF, PLATE, QUIET, SHADOW, column, words_of};
use crate::{chat::MOST_LINES, game::Game};
use bevy::prelude::*;

/// Over the boxes at the bottom, and how wide the widest line is.
const OVER: f32 = 92.0;
const WIDE: f32 = 400.0;
/// The names of the four who can be in a house, by where they sit.
const NAMES: [Color; 4] = [Color::srgb(0.95, 0.78, 0.38), Color::srgb(0.56, 0.84, 0.95), Color::srgb(0.95, 0.62, 0.62), Color::srgb(0.68, 0.90, 0.50)];

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Part {
    /// A line, from the top, with the name in it and what was written.
    Line(usize),
    Name(usize),
    Text(usize),
    /// What is written into, and what stands there.
    Field,
    Writes,
    Helps,
}

pub fn build(c: &mut ChildSpawnerCommands) {
    c.spawn(Node { position_type: PositionType::Absolute, left: px(12.0), bottom: px(OVER), width: px(WIDE), align_items: AlignItems::FlexStart, ..column(4.0) }).with_children(|c| {
        let plate = Node { padding: UiRect::axes(px(10.0), px(5.0)), column_gap: px(8.0), max_width: px(WIDE), border_radius: BorderRadius::all(px(7.0)), display: Display::None, ..default() };
        for i in 0..MOST_LINES {
            c.spawn((Part::Line(i), plate.clone(), BackgroundColor(PLATE))).with_children(|c| {
                c.spawn(Node { flex_shrink: 0.0, ..default() }).with_children(|c| { c.spawn((Part::Name(i), words_of(15.0, CREAM))); });
                c.spawn(Node { flex_shrink: 1.0, ..default() }).with_children(|c| { c.spawn((Part::Text(i), words_of(15.0, CREAM))); });
            });
        }
        let field = Node { width: px(WIDE), border: UiRect::all(px(2.0)), ..column(3.0) };
        c.spawn((Part::Field, Node { display: Display::None, ..Node { padding: plate.padding, border_radius: plate.border_radius, ..field } }, BackgroundColor(PLATE.with_alpha(0.97)), BorderColor::all(LEAF))).with_children(|c| {
            c.spawn((Part::Writes, words_of(16.0, CREAM)));
            c.spawn((Part::Helps, words_of(12.0, QUIET)));
        });
    });
}

/// What is under what one writes: how to send it, and where the ready words are.
fn helps(game: &Game) -> String {
    use GamepadButton as B;
    if game.pad {
        let key = |b: B| game.family.label(b);
        format!("{} {} READY WORDS    {} SEND    D-PAD LETTERS", key(B::LeftTrigger), key(B::RightTrigger), key(B::South))
    } else {
        "ENTER SENDS IT TO EVERYBODY    TAB READY WORDS".into()
    }
}

pub fn show(game: Res<Game>, mut plates: Query<(&Part, &mut Node, &mut BackgroundColor)>, mut inks: Query<(&Part, &mut Text, &mut TextColor, &mut TextShadow)>) {
    let chat = &game.coop.chat;
    let seen = game.coop.together() && !game.paused && game.film.is_none() && game.bag.is_none() && game.reads().is_none();
    let line = |i: usize| chat.lines.get(i).map(|l| (l, chat.there(l))).filter(|(_, there)| seen && *there > 0.0);
    for (part, mut node, mut plate) in &mut plates {
        let there = match *part {
            Part::Line(i) | Part::Name(i) | Part::Text(i) => line(i).map(|l| l.1),
            Part::Field | Part::Writes | Part::Helps => (seen && chat.writing.is_some()).then_some(1.0),
        };
        let display = if there.is_some() { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        if let (Part::Line(_), Some(there)) = (part, there) {
            plate.set_if_neq(BackgroundColor(PLATE.with_alpha(PLATE.alpha() * there)));
        }
    }
    for (part, mut text, mut ink, mut shadow) in &mut inks {
        let (now, colour, there) = match *part {
            Part::Name(i) => match line(i) {
                Some((l, there)) => (l.name.clone(), NAMES[l.seat as usize % NAMES.len()], there),
                None => continue,
            },
            Part::Text(i) => match line(i) {
                Some((l, there)) => (l.text.clone(), CREAM, there),
                None => continue,
            },
            Part::Writes => match &chat.writing {
                Some(w) => (format!("{w}_"), CREAM, 1.0),
                None => continue,
            },
            Part::Helps => (helps(&game), QUIET, 1.0),
            Part::Line(_) | Part::Field => continue,
        };
        if text.0 != now {
            text.0 = now;
        }
        ink.set_if_neq(TextColor(colour.with_alpha(there)));
        if shadow.color.alpha() != SHADOW * there {
            shadow.color.set_alpha(SHADOW * there);
        }
    }
}
