//! How the box looks that asks before something is taken away. What it asks is in `crate::asks`.

use super::{CLAY, CREAM, QUIET, Says, Shows, TROUGH, column, words};
use crate::game::Game;
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, ui::FocusPolicy};

const WIDE: f32 = 590.0;
const BUTTON: Vec2 = Vec2::new(200.0, 44.0);
/// It has to be read before anything else: nothing shines through.
const PAPER: Color = Color::srgb(0.09, 0.085, 0.06);
const VEIL: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);

/// One of its two buttons: whether it says yes.
#[derive(Component)]
pub struct Answer(bool);

pub fn build(commands: &mut Commands) {
    let whole = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
    commands.spawn((Shows::Asks, GlobalZIndex(3), whole, BackgroundColor(VEIL))).with_children(|c| {
        let plate = Node { width: px(WIDE), padding: UiRect::all(px(24.0)), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(12.0)), ..column(14.0) };
        c.spawn((plate, BackgroundColor(PAPER))).with_children(|c| {
            words(c, Says::AsksTitle, 24.0, CREAM);
            words(c, Says::AsksText, 16.0, CREAM);
            c.spawn(Node { column_gap: px(16.0), margin: UiRect::top(px(8.0)), ..default() }).with_children(|c| {
                for yes in [true, false] {
                    let button = Node { width: px(BUTTON.x), height: px(BUTTON.y), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(8.0)), ..default() };
                    c.spawn((Answer(yes), Interaction::None, FocusPolicy::Block, button, BackgroundColor(TROUGH))).with_children(|c| words(c, Says::Answer(yes), 18.0, CREAM));
                }
            });
            words(c, Says::AsksHelp, 14.0, QUIET);
        });
    });
}

/// The pointer chooses a button, and presses it.
/// (While it lies still it chooses nothing: the box may have opened under it.)
pub fn point(mut game: ResMut<Game>, motion: Res<AccumulatedMouseMotion>, all: Query<(&Answer, &Interaction)>) {
    for (Answer(yes), now) in &all {
        match now {
            Interaction::None => {}
            Interaction::Hovered => {
                if motion.delta != Vec2::ZERO && let Some(asks) = &mut game.asks {
                    asks.yes = *yes;
                }
            }
            Interaction::Pressed => game.answered = game.asks.is_some().then_some(*yes),
        }
    }
}

pub fn light(game: Res<Game>, mut all: Query<(&Answer, &mut BackgroundColor)>) {
    let Some(asks) = &game.asks else { return };
    for (Answer(yes), mut colour) in &mut all {
        colour.set_if_neq(BackgroundColor(if *yes == asks.yes { CLAY } else { TROUGH }));
    }
}
