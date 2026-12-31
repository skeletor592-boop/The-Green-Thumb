//! HOW TO PLAY: what every key does, for whichever device is in your hands, and what the
//! mode you are in wants from you. F1 opens and closes it from anywhere (menus or mid-match);
//! it is also on the main menu and the pause menu. Keys are read from the player's own
//! bindings, so it is never out of date.

use crate::{
    ClientSet,
    bindings::{Action, Bindings},
    input::Controls,
    settings::Settings,
    ui::{self, Act, Order, Screen, UiDirty},
};
use bevy::{ecs::hierarchy::ChildSpawnerCommands, prelude::*};
use oz_sim::prelude::*;

pub struct HelpPlugin;

impl Plugin for HelpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HelpBack>()
            .add_systems(Update, toggle.in_set(ClientSet::Input).after(crate::input::ReadDevices).before(ui::UiInteract))
            .add_systems(Update, build_help.in_set(crate::menu::BuildScreens).in_set(ClientSet::Present).after(ui::clear_screen).before(ui::finish_rebuild));
    }
}

/// The screen HOW TO PLAY was opened from.
#[derive(Resource, Default)]
pub struct HelpBack(pub Screen);

fn toggle(keys: Res<ButtonInput<KeyCode>>, mut screen: ResMut<Screen>, mut back: ResMut<HelpBack>, capture: Option<Res<crate::bindings::Capture>>) {
    if !keys.just_pressed(KeyCode::F1) || capture.is_some_and(|c| c.action.is_some()) {
        return;
    }
    match *screen {
        Screen::Help => *screen = back.0.clone(),
        Screen::Name | Screen::Chat | Screen::Comms | Screen::Theater => {}
        _ => {
            back.0 = screen.clone();
            *screen = Screen::Help;
        }
    }
}

/// One line of help: the keys to press and what they do.
pub type Line = (Vec<String>, &'static str);

/// Every control, grouped, named for the device in use.
pub fn controls_help(binds: &Bindings, gamepad: bool) -> Vec<(&'static str, Vec<Line>)> {
    let pad = |keys: &[&str], what: &'static str| (keys.iter().map(|k| k.to_string()).collect::<Vec<_>>(), what);
    if gamepad {
        return vec![
            ("MOVE", vec![pad(&["L STICK"], "MOVE"), pad(&["R STICK"], "LOOK"), pad(&["CLICK L"], "SPRINT / HOLD BREATH SCOPED"), pad(&["A"], "JUMP / VAULT"), pad(&["B"], "CROUCH  (HOLD: PRONE)"), pad(&["LB"], "TAKE COVER NEAR A WALL")]),
            ("FIGHT", vec![pad(&["RT"], "FIRE"), pad(&["LT"], "AIM"), pad(&["X"], "RELOAD  (SCOPED: ZOOM)"), pad(&["Y"], "SWAP WEAPON"), pad(&["RB"], "GEAR  (HOLD TO COOK)"), pad(&["CLICK R"], "MELEE")]),
            ("USE", vec![pad(&["X"], "USE / PICK UP / REVIVE"), pad(&["D-PAD RIGHT"], "KILLSTREAK"), pad(&["D-PAD LEFT"], "PING  (HOLD: COMMS)"), pad(&["D-PAD DOWN"], "SUPPRESSOR  (HOLD: LIGHT)"), pad(&["D-PAD UP"], "INSPECT WEAPON"), pad(&["BACK"], "SCOREBOARD"), pad(&["START"], "PAUSE")]),
        ];
    }
    let key = |actions: &[Action], what: &'static str| (actions.iter().map(|a| binds.label(*a)).collect::<Vec<_>>(), what);
    use Action as A;
    vec![
        ("MOVE", vec![
            key(&[A::Forward, A::Left, A::Back, A::Right], "MOVE"),
            pad(&["MOUSE"], "LOOK"),
            key(&[A::Sprint], "SPRINT / HOLD BREATH SCOPED"),
            key(&[A::Jump], "JUMP / VAULT"),
            key(&[A::Crouch], "CROUCH  (HOLD: PRONE)"),
            key(&[A::Prone], "PRONE"),
            key(&[A::Cover], "TAKE COVER NEAR A WALL"),
        ]),
        ("FIGHT", vec![
            key(&[A::Fire], "FIRE"),
            key(&[A::Aim], "AIM"),
            key(&[A::Reload], "RELOAD"),
            pad(&["1", "2", "WHEEL"], "SWAP WEAPON"),
            key(&[A::Gear], "GEAR  (HOLD TO COOK, LET GO TO THROW)"),
            key(&[A::Melee], "MELEE"),
            key(&[A::ScopeZoom], "SCOPE ZOOM"),
            key(&[A::Suppressor], "SUPPRESSOR ON / OFF"),
        ]),
        ("USE", vec![
            key(&[A::Interact], "USE / PICK UP / REVIVE"),
            key(&[A::Killstreak], "KILLSTREAK"),
            key(&[A::TeamComms], "PING  (HOLD: COMMS)"),
            key(&[A::Flashlight], "FLASHLIGHT"),
            key(&[A::Field], "FIELD MENU  (BATTLEFIELD)"),
            key(&[A::Loadout], "CHANGE CLASS"),
            key(&[A::Scoreboard], "SCOREBOARD"),
            key(&[A::Chat], "CHAT"),
            pad(&["ESC"], "PAUSE"),
        ]),
    ]
}

/// A few lines of advice for every mode.
const TIPS: [&str; 5] = [
    "AIM BEFORE YOU SHOOT: HIP FIRE SPREADS WIDE.",
    "CROUCH OR GO PRONE TO STEADY A LONG SHOT.",
    "WALLS OF WOOD AND THIN METAL DO NOT STOP BULLETS.",
    "KILLS IN A ROW EARN A KILLSTREAK: WATCH THE BOTTOM OF THE SCREEN.",
    "BUSHES HIDE YOU, BUT THEY RUSTLE.",
];

fn build_help(mut commands: Commands, dirty: Res<UiDirty>, screen: Res<Screen>, settings: Res<Settings>, controls: Res<Controls>, phase: Res<State<MatchPhase>>, modes: Res<Modes>, rules: Option<Res<Rules>>) {
    if !dirty.0 || *screen != Screen::Help {
        return;
    }
    let mut order = Order::default();
    let in_match = *phase.get() == MatchPhase::Active;
    let now = rules.filter(|_| in_match).and_then(|rules| modes.0.get(rules.mode as usize).map(|mode| (mode.name, mode.blurb)));
    ui::root(&mut commands, if in_match { 0.72 } else { 0.55 }).with_children(|root| {
        ui::label(root, "HOW TO PLAY", 34.0, ui::TEXT);
        root.spawn(ui::panel(1180.0)).with_children(|panel| {
            match now {
                Some((name, blurb)) => {
                    ui::label(panel, name, 18.0, ui::ACCENT);
                    ui::label(panel, blurb, 14.0, ui::TEXT);
                }
                None => ui::label(panel, "PLAY SOLO WITH BOTS, OR HOST A LOBBY AND GIVE YOUR FRIENDS THE JOIN CODE. PICK THE MODE AND MAP IN THE LOBBY.", 14.0, ui::TEXT),
            }
            panel.spawn(Node { column_gap: Val::Px(26.0), margin: UiRect::vertical(Val::Px(8.0)), ..default() }).with_children(|columns| {
                for (title, lines) in controls_help(&settings.bindings, controls.gamepad) {
                    columns.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(7.0), flex_basis: Val::Px(0.0), flex_grow: 1.0, ..default() }).with_children(|column| {
                        ui::label(column, title, 16.0, ui::ACCENT);
                        for (keys, what) in lines {
                            key_line(column, &keys, what);
                        }
                    });
                }
            });
            ui::label(panel, "GOOD TO KNOW", 16.0, ui::ACCENT);
            for tip in TIPS {
                ui::label(panel, tip, 13.0, ui::DIM);
            }
        });
        root.spawn(ui::row(10.0)).with_children(|row| {
            ui::sized_button(row, &mut order, "GOT IT", Act::Back, None, Val::Px(180.0));
            ui::sized_button(row, &mut order, "CHANGE KEYS", Act::Go(Screen::Controls), None, Val::Px(180.0));
        });
    });
}

/// `[KEY] [KEY]  WHAT IT DOES`
pub fn key_line(parent: &mut ChildSpawnerCommands, keys: &[String], what: &str) {
    parent.spawn(Node { column_gap: Val::Px(5.0), align_items: AlignItems::Center, ..default() }).with_children(|line| {
        for key in keys {
            ui::keycap(line, key, 13.0);
        }
        line.spawn(Node { margin: UiRect::left(Val::Px(5.0)), ..default() }).with_children(|cell| ui::label(cell, what, 13.0, ui::TEXT));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing a player can press is left out of the help.
    #[test]
    fn every_action_is_explained() {
        let binds = Bindings::default();
        let shown: Vec<String> = controls_help(&binds, false).into_iter().flat_map(|(_, lines)| lines).flat_map(|(keys, _)| keys).collect();
        for action in Action::ALL {
            if action != Action::Inspect {
                assert!(shown.contains(&binds.label(action)), "{action:?}");
            }
        }
    }
}
