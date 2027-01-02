//! Notifications at the side of the screen: they slide in, stay for a few seconds, and go. All of them
//! can be read later, on a page of their own (`books::Book::Notices`).

use super::{CLAY, CREAM, PLATE, QUIET, SHADOW, Says, Shows, words_of};
use crate::{game::Game, notices::{AT_ONCE, Shown, Toast}, settings::Tips};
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

/// A part of the bell, and how strong its colour is when it is fully there.
#[derive(Component)]
pub struct Bell(f32);

/// Seconds the bell stays if it is to fade away, and how long it takes to go.
const RINGS: f32 = 6.0;
const FADES: f32 = 0.6;

/// How much of the bell is there, so long after the last notification came.
fn rung(how: Tips, unread: usize, since: f32) -> f32 {
    match how {
        Tips::On => 1.0,
        Tips::Off => 0.0,
        Tips::Fade if unread == 0 => 0.0,
        Tips::Fade => (1.0 - (since - RINGS) / FADES).clamp(0.0, 1.0),
    }
}

/// The bell with the number of notifications that were not read yet, and the key that opens them.
fn bell(c: &mut ChildSpawnerCommands) {
    let at = |left: f32, top: f32, width: f32, height: f32| Node { position_type: PositionType::Absolute, left: px(left), top: px(top), width: px(width), height: px(height), ..default() };
    let part = |node: Node, colour: Color| (Bell(colour.alpha()), node, BackgroundColor(colour));
    let plate = Node { padding: UiRect::axes(px(10.0), px(6.0)), column_gap: px(7.0), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(9.0)), ..default() };
    c.spawn((Shows::Bell, part(plate, PLATE))).with_children(|c| {
        c.spawn((Bell(1.0), Says::BellKey, words_of(12.0, QUIET)));
        c.spawn(Node { width: px(26.0), height: px(26.0), ..default() }).with_children(|c| {
            // A knob, the dome, the rim and the clapper.
            c.spawn(part(Node { border_radius: BorderRadius::MAX, ..at(11.0, 1.0, 4.0, 5.0) }, CREAM));
            c.spawn(part(Node { border_radius: BorderRadius::top(px(8.0)), ..at(5.0, 4.0, 16.0, 14.0) }, CREAM));
            c.spawn(part(Node { border_radius: BorderRadius::MAX, ..at(2.0, 17.0, 22.0, 3.0) }, CREAM));
            c.spawn(part(Node { border_radius: BorderRadius::MAX, ..at(10.0, 21.0, 6.0, 4.0) }, CREAM));
        });
        let count = Node { min_width: px(24.0), height: px(22.0), padding: UiRect::axes(px(6.0), px(0.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::MAX, ..default() };
        c.spawn((Shows::BellCount, part(count, CLAY))).with_children(|c| { c.spawn((Bell(1.0), Says::BellCount, words_of(15.0, CREAM))); });
    });
}

/// Lets the bell come and go, as the player has set it.
pub fn ring(time: Res<Time>, game: Res<Game>, mut last: Local<(usize, f32)>, mut plates: Query<(&Bell, &mut BackgroundColor), Without<Text>>, mut inks: Query<(&Bell, &mut TextColor, &mut TextShadow)>) {
    let unread = game.play.notices.unread();
    last.1 += time.delta_secs();
    if unread > last.0 {
        last.1 = 0.0;
    }
    last.0 = unread;
    // (Who wants no notifications wants no number of them either.)
    let how = if game.settings.notices == Shown::None { Tips::Off } else { game.settings.bell };
    let there = rung(how, unread, last.1);
    for (part, mut colour) in &mut plates {
        colour.set_if_neq(BackgroundColor(colour.0.with_alpha(part.0 * there)));
    }
    for (part, mut ink, mut shadow) in &mut inks {
        ink.set_if_neq(TextColor(ink.0.with_alpha(part.0 * there)));
        if shadow.color.alpha() != SHADOW * there {
            shadow.color.set_alpha(SHADOW * there);
        }
    }
}

/// What everything in one is drawn with.
type Parts<'w, 's> = ParamSet<'w, 's, (
    Query<'static, 'static, (&'static Place, &'static mut Node, &'static mut BackgroundColor)>,
    Query<'static, 'static, (&'static Stripe, &'static mut BackgroundColor)>,
    Query<'static, 'static, (&'static Heading, &'static mut Text, &'static mut TextColor, &'static mut TextShadow)>,
    Query<'static, 'static, (&'static Words, &'static mut Text, &'static mut TextColor, &'static mut TextShadow)>,
)>;

pub fn build(c: &mut ChildSpawnerCommands) {
    c.spawn(Node { position_type: PositionType::Absolute, right: px(EDGE), top: px(10.0), align_items: AlignItems::FlexEnd, ..super::column(7.0) }).with_children(|c| {
        bell(c);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bell_is_there_as_it_is_set() {
        assert_eq!([0, 3].map(|n| rung(Tips::On, n, 99.0)), [1.0, 1.0]);
        assert_eq!([0, 3].map(|n| rung(Tips::Off, n, 0.0)), [0.0, 0.0]);
        assert_eq!([(0, 0.0), (3, 1.0), (3, 99.0)].map(|(n, since)| rung(Tips::Fade, n, since)), [0.0, 1.0, 0.0]);
    }
}
