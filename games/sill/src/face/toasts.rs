//! Notifications at the side of the screen: they slide in, stay for a few seconds, and go. All of them
//! can be read later, on a page of their own (`books::Book::Notices`).

use super::{CREAM, PLATE, SHADOW, words_of};
use crate::{game::Game, notices::{AT_ONCE, Toast}};
use bevy::prelude::*;

/// One of the places for them, from the top.
#[derive(Component)]
pub struct Place(usize);
/// The stripe that says what it is about, and what is written beside it.
#[derive(Component)]
pub struct Stripe(usize);
#[derive(Component)]
pub struct Heading(usize);
#[derive(Component)]
pub struct Words(usize);

/// Pixels from the edge, how wide one is, and how far it slides.
const EDGE: f32 = 12.0;
const WIDE: f32 = 300.0;
const SLIDES: f32 = 46.0;

/// What everything in one is drawn with.
type Parts<'w, 's> = ParamSet<'w, 's, (
    Query<'static, 'static, (&'static Place, &'static mut Node, &'static mut BackgroundColor)>,
    Query<'static, 'static, (&'static Stripe, &'static mut BackgroundColor)>,
    Query<'static, 'static, (&'static Heading, &'static mut Text, &'static mut TextColor, &'static mut TextShadow)>,
    Query<'static, 'static, (&'static Words, &'static mut Text, &'static mut TextColor, &'static mut TextShadow)>,
)>;

pub fn build(c: &mut ChildSpawnerCommands) {
    c.spawn(Node { position_type: PositionType::Absolute, right: px(EDGE), top: px(10.0), align_items: AlignItems::FlexEnd, ..super::column(7.0) }).with_children(|c| {
        for i in 0..AT_ONCE {
            let node = Node { width: px(WIDE), column_gap: px(10.0), padding: UiRect::axes(px(9.0), px(8.0)), border_radius: BorderRadius::all(px(9.0)), display: Display::None, ..default() };
            c.spawn((Place(i), node, BackgroundColor(PLATE))).with_children(|c| {
                c.spawn((Stripe(i), Node { width: px(4.0), flex_shrink: 0.0, border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(CREAM)));
                c.spawn(Node { flex_shrink: 1.0, ..super::column(2.0) }).with_children(|c| {
                    c.spawn((Heading(i), words_of(12.0, CREAM)));
                    c.spawn((Words(i), words_of(15.0, CREAM)));
                });
            });
        }
    });
}

pub fn show(game: Res<Game>, mut parts: Parts) {
    // The newest on top. The one that has waited longest is lowest, and goes first.
    let all: Vec<&Toast> = game.play.notices.toasts.iter().rev().filter(|t| game.settings.notices.shows(t.kind)).collect();
    let colour = |t: &Toast| Color::srgb_u8((t.kind.colour() >> 16) as u8, (t.kind.colour() >> 8) as u8, t.kind.colour() as u8).with_alpha(t.there());
    for (place, mut node, mut plate) in &mut parts.p0() {
        let toast = all.get(place.0);
        let display = if toast.is_some() { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        if let Some(t) = toast {
            let left = px(((1.0 - t.there()) * SLIDES).round());
            if node.left != left {
                node.left = left;
            }
            plate.set_if_neq(BackgroundColor(PLATE.with_alpha(PLATE.alpha() * t.there())));
        }
    }
    for (stripe, mut plate) in &mut parts.p1() {
        if let Some(t) = all.get(stripe.0) {
            plate.set_if_neq(BackgroundColor(colour(t)));
        }
    }
    let write = |t: &Toast, now: String, to: Color, text: &mut Mut<Text>, ink: &mut Mut<TextColor>, shadow: &mut Mut<TextShadow>| {
        if text.0 != now {
            text.0 = now;
        }
        ink.set_if_neq(TextColor(to));
        let dark = SHADOW * t.there();
        if shadow.color.alpha() != dark {
            shadow.color.set_alpha(dark);
        }
    };
    for (heading, mut text, mut ink, mut shadow) in &mut parts.p2() {
        if let Some(t) = all.get(heading.0) {
            write(t, t.kind.name().into(), colour(t), &mut text, &mut ink, &mut shadow);
        }
    }
    for (words, mut text, mut ink, mut shadow) in &mut parts.p3() {
        if let Some(t) = all.get(words.0) {
            write(t, t.text.clone(), CREAM.with_alpha(t.there()), &mut text, &mut ink, &mut shadow);
        }
    }
}
