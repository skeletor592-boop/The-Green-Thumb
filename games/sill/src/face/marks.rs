//! The signs over what is pointed out (`play/marks.rs`): a plant from the notifications, and whatever friends point at.
//! They are seen through walls, and wait at the edge of the screen for whoever looks elsewhere.

use super::{CREAM, LEAF, PLATE};
use crate::{folk, game::Game, play::marks::LASTS};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_4, TAU};

/// The sign of a mark, by its place among them.
#[derive(Component)]
pub struct Sign(usize);
#[derive(Component)]
pub struct Point(usize);
#[derive(Component)]
pub struct Plate(usize);

const WIDE: f32 = 240.0;
const POINT: f32 = 22.0;
/// The sign stands over its place by that, with its name on top.
const HIGH: f32 = 58.0;
/// How near to the edge of the window it comes, as a part of half of it.
const EDGE: Vec2 = Vec2::new(0.9, 0.8);

/// Where on the window something is, from -1 to 1 both ways, and whether that is really where it is: what is beside
/// or behind the eye is held at the edge, on the side to turn to.
fn on_window(seen: Vec4) -> (Vec2, bool) {
    let at = seen.truncate().truncate() / seen.w.abs().max(1e-4);
    if seen.w > 0.0 && at.abs().cmple(EDGE).all() {
        return (at, true);
    }
    // (What is right behind has no side of its own.)
    let way = if at.length() < 1e-3 { Vec2::NEG_Y } else { at };
    let over = (way.abs() / EDGE).max_element();
    (way / over, false)
}

type Parts<'w, 's> = (
    Query<'w, 's, (Entity, &'static Sign, &'static mut Node)>,
    Query<'w, 's, (&'static Point, &'static mut BackgroundColor, &'static mut UiTransform)>,
    Query<'w, 's, (&'static Plate, &'static mut BackgroundColor, &'static Children), Without<Point>>,
    Query<'w, 's, (&'static mut Text, &'static mut TextColor)>,
);

pub fn show(mut commands: Commands, game: Res<Game>, eye: Query<(&Camera, &Transform), With<crate::scene::Eye>>, scale: Res<UiScale>, parts: Parts) {
    /// Seconds to come and to go, and how often it bobs.
    const COMES: f32 = 0.2;
    const GOES: f32 = 0.6;
    const BOBS: f32 = 1.1;
    let (mut signs, mut points, mut plates, mut words) = parts;
    let p = &game.play;
    let Ok((camera, from)) = eye.single() else { return };
    let Some(window) = camera.logical_viewport_size() else { return };
    let marks = if game.paused || game.book.is_some() || p.asleep() { &[][..] } else { &p.marks[..] };
    let inverse = from.to_matrix().inverse();
    let mut there = 0;
    for (e, sign, mut node) in &mut signs {
        there = there.max(sign.0 + 1);
        let Some(mark) = marks.get(sign.0) else {
            commands.entity(e).despawn();
            continue;
        };
        let Some(at) = p.marked_at(mark) else {
            node.display = Display::None;
            continue;
        };
        let (on, real) = on_window(camera.clip_from_view() * inverse * at.extend(1.0));
        let middle = window * (Vec2::new(on.x, -on.y) * 0.5 + 0.5) / scale.0;
        let bob = if real { (mark.since * TAU * BOBS).sin() * 5.0 } else { 0.0 };
        (node.display, node.left, node.top) = (Display::Flex, px((middle.x - WIDE * 0.5).round()), px((middle.y - if real { HIGH } else { HIGH * 0.5 } + bob).round()));
    }
    let shown = |mark: &crate::play::Mark| (mark.since / COMES).min((LASTS - mark.since) / GOES).clamp(0.0, 1.0);
    let colour = |mark: &crate::play::Mark| mark.seat.map_or(LEAF, |seat| { let c = folk::colour(seat); Color::linear_rgb(c.x, c.y, c.z) });
    for (point, mut ink, mut turn) in &mut points {
        let Some(mark) = marks.get(point.0) else { continue };
        ink.set_if_neq(BackgroundColor(colour(mark).with_alpha(shown(mark))));
        let size = 1.0 + 0.5 * (1.0 - (mark.since / 0.35).min(1.0));
        turn.set_if_neq(UiTransform { rotation: Rot2::radians(FRAC_PI_4), scale: Vec2::splat(size), ..default() });
    }
    for (plate, mut back, inside) in &mut plates {
        let Some(mark) = marks.get(plate.0) else { continue };
        back.set_if_neq(BackgroundColor(PLATE.with_alpha(PLATE.alpha() * shown(mark))));
        let name = match mark.seat {
            None => p.marked_plant(mark).unwrap_or("HERE").to_string(),
            Some(seat) if seat == p.seat => "YOUR PING".into(),
            Some(seat) => p.others.iter().find(|o| o.seat == seat).map_or("PING".into(), |o| o.name.clone()),
        };
        for w in inside.iter() {
            let Ok((mut text, mut ink)) = words.get_mut(w) else { continue };
            if text.0 != name {
                text.0.clone_from(&name);
            }
            ink.set_if_neq(TextColor(CREAM.with_alpha(shown(mark))));
        }
    }
    for i in there..marks.len() {
        let node = Node { position_type: PositionType::Absolute, width: px(WIDE), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(9.0), display: Display::None, ..default() };
        commands.spawn((Sign(i), node)).with_children(|c| {
            let plate = Node { padding: UiRect::axes(px(9.0), px(3.0)), border_radius: BorderRadius::all(px(7.0)), ..default() };
            c.spawn((Plate(i), plate, BackgroundColor(Color::NONE))).with_children(|c| {
                c.spawn((Text::new(""), TextFont::from_font_size(15.0), TextColor(CREAM)));
            });
            let point = Node { width: px(POINT), height: px(POINT), border: UiRect::all(px(3.0)), border_radius: BorderRadius::all(px(4.0)), ..default() };
            c.spawn((Point(i), point, BackgroundColor(Color::NONE), BorderColor::all(CREAM), UiTransform::from_rotation(Rot2::radians(FRAC_PI_4))));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_in_sight_waits_at_the_side_to_turn_to() {
        assert_eq!(on_window(Vec4::new(0.4, -0.2, 0.0, 2.0)), (Vec2::new(0.2, -0.1), true));
        let (right, real) = on_window(Vec4::new(9.0, 0.0, 0.0, 2.0));
        assert!(!real && (right.x - EDGE.x).abs() < 1e-4);
        let (behind, real) = on_window(Vec4::new(-0.5, 0.01, 0.0, -2.0));
        assert!(!real && (behind.x + EDGE.x).abs() < 1e-4, "behind and to the left: {behind}");
        assert!(on_window(Vec4::new(0.0, 0.0, 0.0, -1.0)).0.is_finite());
    }
}
