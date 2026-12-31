//! How much is left of each thing, written on its tile while the ring to choose from is open.

use super::{CREAM, words_node};
use crate::{game::Game, chooser::{ARC, tile, way}, scene::SEEN_RIM, stock::Item};
use bevy::prelude::*;

/// More tiles than any group has.
const MOST: usize = 24;
/// A label is so large, and stands so far beyond the inner edge of its tile, as a part of the whole.
const WIDE: f32 = 60.0;
const HIGH: f32 = 18.0;
const INWARD: f32 = 0.045;
const SIDEWAYS: f32 = 0.04;
const NONE_LEFT: Color = Color::srgb(1.0, 0.72, 0.64);

/// The label of a tile, by its place in the arc.
#[derive(Component)]
pub struct Left(usize);

/// Where the mouse points in the ring.
#[derive(Component)]
pub struct Pointer;
const POINTER: f32 = 15.0;

pub fn build(commands: &mut Commands) {
    let dot = Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: px(POINTER), height: px(POINTER), border: UiRect::all(px(3.0)), border_radius: BorderRadius::MAX, ..default() };
    commands.spawn((Pointer, GlobalZIndex(1), dot, BackgroundColor(CREAM), BorderColor::all(Color::srgb(0.70, 0.33, 0.19)), Visibility::Hidden));
    for i in 0..MOST {
        let node = Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: px(WIDE), height: px(HIGH), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
        commands.spawn((Left(i), node, Visibility::Hidden)).with_children(|c| {
            // (On a plate of its own: some of what it lies on is white.)
            c.spawn((words_node(13.0, CREAM), BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6))));
        });
    }
}

pub fn show(game: Res<Game>, windows: Query<&Window, With<bevy::window::PrimaryWindow>>, scale: Res<UiScale>, mut all: Query<(&Left, &mut Node, &mut Visibility, &Children)>, mut texts: Query<(&mut Text, &mut TextColor)>) {
    let Ok(window) = windows.single() else { return };
    let open = game.chooser.filter(|_| !game.paused);
    let items = open.map_or(Vec::new(), |c| c.group.items());
    let half = window.height() * 0.5 / scale.0.max(0.01);
    for (Left(i), mut node, mut seen, parts) in &mut all {
        let (Some(c), Some(item)) = (open, items.get(*i)) else {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        seen.set_if_neq(Visibility::Inherited);
        let at = way(tile(c.group.at(), *i, items.len()).0);
        // Beside the ring words need more room than above and below it.
        let at = at * (ARC + INWARD + SIDEWAYS * at.x.abs()) * SEEN_RIM * half;
        let edges = UiRect { left: px(at.x - WIDE * 0.5), top: px(-at.y - HIGH * 0.5), ..default() };
        if node.margin != edges {
            node.margin = edges;
        }
        let p = &game.play;
        let none = p.stock.count(*item) == 0;
        let says = match item {
            _ if none => "NONE".into(),
            Item::Can(k) => format!("{:.0}%", p.full(*k) * 100.0),
            _ => p.stock.amount(*item),
        };
        for part in parts {
            if let Ok((mut text, mut colour)) = texts.get_mut(*part) {
                if text.0 != says {
                    text.0.clone_from(&says);
                }
                colour.set_if_neq(TextColor(if none { NONE_LEFT } else { CREAM }));
            }
        }
    }
}

/// The pointer goes where the mouse pushes it. (A controller has none.)
pub fn point(game: Res<Game>, windows: Query<&Window, With<bevy::window::PrimaryWindow>>, scale: Res<UiScale>, mut all: Query<(&mut Node, &mut Visibility), With<Pointer>>) {
    let Ok(window) = windows.single() else { return };
    let open = game.chooser.filter(|_| !game.paused && !game.pad);
    // At rest it would lie on the name in the middle.
    const RESTS: f32 = 0.06;
    for (mut node, mut seen) in &mut all {
        seen.set_if_neq(crate::scene::visible(open.is_some_and(|c| c.pointer().length() > RESTS)));
        let Some(c) = open else { continue };
        let at = c.pointer() * SEEN_RIM * window.height() * 0.5 / scale.0.max(0.01);
        let edges = UiRect { left: px(at.x - POINTER * 0.5), top: px(-at.y - POINTER * 0.5), ..default() };
        if node.margin != edges {
            node.margin = edges;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chooser::Group;

    #[test]
    fn there_is_a_label_for_every_tile() {
        assert!(Group::ALL.iter().all(|g| g.items().len() <= MOST));
    }
}
