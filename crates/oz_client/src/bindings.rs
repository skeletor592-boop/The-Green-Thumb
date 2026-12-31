//! Remappable keyboard, mouse and gamepad controls.
//!
//! Every gameplay action reads its key through [`Bindings`], which lives in
//! the settings file as `bind.<action>=<key>` lines. The CONTROLS screen
//! (from SETTINGS) lists them; pick one and press the new key or mouse
//! button. A key already used elsewhere swaps places, so nothing is lost.
//! Weapon number keys, Escape and the menu keys stay fixed.

use crate::{
    ClientSet,
    input::Controls,
    settings::Settings,
    ui::{self, Act, ActEvent, Order, Screen, UiDirty},
};
use bevy::prelude::*;
use oz_sim::prelude::MatchPhase;

pub use oz_input::bind::{Bind, KEYS};

/// Everything a player can rebind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    Fire,
    Aim,
    Reload,
    Interact,
    Jump,
    Sprint,
    Crouch,
    Prone,
    Cover,
    Gear,
    Inspect,
    Loadout,
    Scoreboard,
    Chat,
    Killstreak,
    TeamComms,
    Melee,
    Suppressor,
    Flashlight,
    ScopeZoom,
    Field,
}

impl Action {
    pub const ALL: [Action; 25] = [
        Action::Forward,
        Action::Back,
        Action::Left,
        Action::Right,
        Action::Fire,
        Action::Aim,
        Action::Reload,
        Action::Interact,
        Action::Jump,
        Action::Sprint,
        Action::Crouch,
        Action::Prone,
        Action::Cover,
        Action::Gear,
        Action::Inspect,
        Action::Loadout,
        Action::Scoreboard,
        Action::Chat,
        Action::Killstreak,
        Action::TeamComms,
        Action::Melee,
        Action::Suppressor,
        Action::Flashlight,
        Action::ScopeZoom,
        Action::Field,
    ];

    /// Shown on the controls screen.
    pub fn title(self) -> &'static str {
        match self {
            Action::Forward => "MOVE FORWARD",
            Action::Back => "MOVE BACK",
            Action::Left => "MOVE LEFT",
            Action::Right => "MOVE RIGHT",
            Action::Fire => "FIRE",
            Action::Aim => "AIM",
            Action::Reload => "RELOAD",
            Action::Interact => "USE",
            Action::Jump => "JUMP / VAULT",
            Action::Sprint => "SPRINT / STABILIZE",
            Action::Crouch => "CROUCH (HOLD: PRONE)",
            Action::Prone => "PRONE",
            Action::Melee => "MELEE",
            Action::Suppressor => "SUPPRESSOR ON / OFF",
            Action::Flashlight => "FLASHLIGHT",
            Action::ScopeZoom => "CYCLE SCOPE ZOOM",
            Action::Field => "BUILD / BUY / MAP (BATTLEFIELD)",
            Action::Cover => "TAKE COVER",
            Action::Killstreak => "KILLSTREAK",
            Action::TeamComms => "TEAM PING / HOLD FOR COMMS",
            Action::Gear => "THROW GEAR",
            Action::Inspect => "INSPECT WEAPON",
            Action::Loadout => "CHANGE CLASS",
            Action::Scoreboard => "SCOREBOARD",
            Action::Chat => "CHAT",
        }
    }

    /// Key in the settings file.
    fn id(self) -> &'static str {
        match self {
            Action::Forward => "forward",
            Action::Back => "back",
            Action::Left => "left",
            Action::Right => "right",
            Action::Fire => "fire",
            Action::Aim => "aim",
            Action::Reload => "reload",
            Action::Interact => "use",
            Action::Jump => "jump",
            Action::Sprint => "sprint",
            Action::Crouch => "crouch",
            Action::Prone => "prone",
            Action::Melee => "melee",
            Action::Suppressor => "suppressor",
            Action::Flashlight => "flashlight",
            Action::ScopeZoom => "scope_zoom",
            Action::Field => "field_menu",
            Action::Cover => "cover",
            Action::Killstreak => "killstreak",
            Action::TeamComms => "team_comms",
            Action::Gear => "gear",
            Action::Inspect => "inspect",
            Action::Loadout => "loadout",
            Action::Scoreboard => "scoreboard",
            Action::Chat => "chat",
        }
    }

    fn default_bind(self) -> Bind {
        use KeyCode as K;
        match self {
            Action::Forward => Bind::Key(K::KeyW),
            Action::Back => Bind::Key(K::KeyS),
            Action::Left => Bind::Key(K::KeyA),
            Action::Right => Bind::Key(K::KeyD),
            Action::Fire => Bind::Mouse(MouseButton::Left),
            Action::Aim => Bind::Mouse(MouseButton::Right),
            Action::Reload => Bind::Key(K::KeyR),
            Action::Interact => Bind::Key(K::KeyF),
            Action::Jump => Bind::Key(K::Space),
            Action::Sprint => Bind::Key(K::ShiftLeft),
            Action::Crouch => Bind::Key(K::KeyC),
            Action::Prone => Bind::Key(K::KeyZ),
            Action::Cover => Bind::Key(K::KeyQ),
            Action::Killstreak => Bind::Key(K::Digit8),
            Action::Gear => Bind::Key(K::KeyG),
            Action::Inspect => Bind::Key(K::KeyI),
            Action::Loadout => Bind::Key(K::KeyL),
            Action::Scoreboard => Bind::Key(K::Tab),
            Action::Chat => Bind::Key(K::KeyT),
            Action::Melee => Bind::Key(K::KeyE),
            Action::Suppressor => Bind::Key(K::KeyU),
            Action::Flashlight => Bind::Key(K::KeyH),
            Action::TeamComms => Bind::Key(K::KeyN),
            Action::ScopeZoom => Bind::Key(K::KeyX),
            Action::Field => Bind::Key(K::KeyB),
        }
    }
}

/// The current key for every [`Action`], in [`Action::ALL`] order.
#[derive(Clone, Debug, PartialEq)]
pub struct Bindings(pub [Bind; Action::ALL.len()]);

impl Default for Bindings {
    fn default() -> Self {
        Self(Action::ALL.map(Action::default_bind))
    }
}

impl Bindings {
    pub fn get(&self, action: Action) -> Bind {
        self.0[action as usize]
    }

    /// Short name of an action's key, for on-screen prompts.
    pub fn label(&self, action: Action) -> String {
        self.get(action).name()
    }

    /// Binds `action` to `bind`; whatever held that key takes the old one.
    pub fn set(&mut self, action: Action, bind: Bind) {
        let old = self.0[action as usize];
        for slot in self.0.iter_mut() {
            if *slot == bind {
                *slot = old;
            }
        }
        self.0[action as usize] = bind;
    }

    /// Reads a `bind.<id>` line from the settings file.
    pub fn load_line(&mut self, key: &str, value: &str) {
        let Some(id) = key.strip_prefix("bind.") else {
            return;
        };
        if let (Some(action), Some(bind)) = (Action::ALL.iter().find(|a| a.id() == id), Bind::parse(value)) {
            self.0[*action as usize] = bind;
        }
    }

    pub fn save_lines(&self) -> String {
        Action::ALL.iter().map(|a| format!("bind.{}={}\n", a.id(), self.get(*a).name())).collect()
    }

    // Older preferences could bind X to another action before zoom was added.
    pub(crate) fn keep_scope_binding_unique(&mut self) {
        let taken = |key| Action::ALL.iter().any(|&action| action != Action::ScopeZoom && self.get(action) == key);
        if taken(self.get(Action::ScopeZoom)) {
            let keys = [KeyCode::KeyO, KeyCode::KeyP].into_iter().chain(KEYS.iter().map(|&(key, _)| key));
            if let Some(free) = keys.map(Bind::Key).find(|&key| !taken(key)) {
                self.0[Action::ScopeZoom as usize] = free;
            }
        }
    }
}

/// The action waiting for a new key, if any.
#[derive(Resource, Default)]
pub struct Capture {
    pub action: Option<Action>,
    /// The gamepad job waiting for a new button (index into [`PAD_ROLES`]).
    pub pad: Option<usize>,
    /// The gamepad page is open.
    pub pad_page: bool,
    /// Becomes true once every button from the click that started the capture is released.
    armed: bool,
}

/// What each gamepad button does, by its place on an untouched pad.
pub const PAD_ROLES: [(GamepadButton, &str); 14] = [
    (GamepadButton::RightTrigger2, "FIRE"),
    (GamepadButton::LeftTrigger2, "AIM"),
    (GamepadButton::South, "JUMP / VAULT"),
    (GamepadButton::East, "CROUCH / PRONE"),
    (GamepadButton::West, "RELOAD / USE"),
    (GamepadButton::North, "NEXT WEAPON"),
    (GamepadButton::LeftTrigger, "TAKE COVER"),
    (GamepadButton::RightTrigger, "THROW GEAR"),
    (GamepadButton::LeftThumb, "SPRINT / STABILIZE"),
    (GamepadButton::RightThumb, "MELEE"),
    (GamepadButton::DPadUp, "INSPECT / FIELD MENU"),
    (GamepadButton::DPadDown, "SUPPRESSOR / LIGHT"),
    (GamepadButton::DPadLeft, "TEAM PING / COMMS"),
    (GamepadButton::DPadRight, "KILLSTREAK"),
];

pub struct BindingsPlugin;

impl Plugin for BindingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Capture>().add_systems(Update, (capture, binding_actions).chain().in_set(ClientSet::Input).after(crate::input::ReadDevices).before(crate::menu::MenuActions));
    }
}

fn capture(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut capture: ResMut<Capture>,
    mut settings: ResMut<Settings>,
    mut controls: ResMut<Controls>,
    mut dirty: ResMut<UiDirty>,
    screen: Res<Screen>,
    buttons: Query<(&Interaction, &ui::Clickable)>,
    pads: Query<&Gamepad>,
) {
    if *screen != Screen::Controls {
        capture.pad = None;
    }
    if let Some(role) = capture.pad {
        controls.ui = default();
        if !capture.armed {
            capture.armed = pads.iter().all(|pad| pad.get_pressed().next().is_none()) && keys.get_pressed().next().is_none();
            return;
        }
        let button = pads.iter().find_map(|pad| pad.get_just_pressed().next().copied());
        if button.is_none() && !keys.just_pressed(KeyCode::Escape) {
            return;
        }
        capture.pad = None;
        dirty.0 = true;
        // Menu opens the pause menu and always will: it cancels here.
        if let Some(button) = button.filter(|b| !matches!(b, GamepadButton::Start | GamepadButton::Select)) {
            settings.pad.set(PAD_ROLES[role].0, button);
            settings.save();
        }
        return;
    }
    let Some(action) = capture.action else { return };
    if *screen != Screen::Controls {
        capture.action = None;
        return;
    }
    if mouse.just_pressed(MouseButton::Left)
        && buttons.iter().any(|(interaction, button)| *interaction == Interaction::Pressed && button.act == Act::Back)
    {
        capture.action = None;
        return;
    }
    // Nothing else in the menus reacts while a key is being chosen.
    controls.ui = default();
    if !capture.armed {
        capture.armed = keys.get_pressed().next().is_none() && mouse.get_pressed().next().is_none();
        return;
    }
    let pressed = keys.get_just_pressed().next().map(|k| Bind::Key(*k)).or_else(|| mouse.get_just_pressed().next().map(|m| Bind::Mouse(*m)));
    let Some(bind) = pressed else { return };
    capture.action = None;
    dirty.0 = true;
    if bind == Bind::Key(KeyCode::Escape) {
        return;
    }
    if bind.name() != "?" {
        settings.bindings.set(action, bind);
        settings.save();
    }
}

fn binding_actions(mut events: MessageReader<ActEvent>, mut capture: ResMut<Capture>, mut settings: ResMut<Settings>, mut dirty: ResMut<UiDirty>) {
    for ActEvent(act) in events.read() {
        match act {
            Act::Rebind(index) => {
                if let Some(action) = Action::ALL.get(*index as usize) {
                    *capture = Capture { action: Some(*action), ..default() };
                    dirty.0 = true;
                }
            }
            Act::ResetBindings => {
                if capture.pad_page {
                    settings.pad = default();
                } else {
                    settings.bindings = Bindings::default();
                }
                settings.save();
                dirty.0 = true;
            }
            Act::PadPage(open) => {
                *capture = Capture { pad_page: *open, ..default() };
                dirty.0 = true;
            }
            Act::RebindPad(index) => {
                *capture = Capture { pad: Some((*index as usize).min(PAD_ROLES.len() - 1)), pad_page: true, ..default() };
                dirty.0 = true;
            }
            Act::SwapSticks => {
                settings.pad.swap_sticks = !settings.pad.swap_sticks;
                settings.save();
                dirty.0 = true;
            }
            _ => {}
        }
    }
}

/// The CONTROLS screen: two columns of actions and their keys.
pub fn build_controls(mut commands: Commands, dirty: Res<UiDirty>, screen: Res<Screen>, settings: Res<Settings>, capture: Res<Capture>, controls: Res<Controls>, phase: Res<State<MatchPhase>>) {
    if *screen != Screen::Controls || !dirty.0 {
        return;
    }
    let mut order = Order::default();
    let order = &mut order;
    let in_match = *phase.get() == MatchPhase::Active;
    let mut root = if in_match { ui::root(&mut commands, 0.75) } else { ui::root_left(&mut commands, 0.0) };
    root.with_children(|root| {
        ui::label(root, "KEY BINDINGS", 34.0, ui::TEXT);
        ui::settings_tabs(root, controls.gamepad, &screen);
        root.spawn(ui::panel(700.0)).with_children(|panel| {
            panel.spawn(ui::row(8.0)).with_children(|tabs| {
                ui::chip(tabs, order, "KEYBOARD AND MOUSE", Act::PadPage(false), !capture.pad_page, Val::Px(320.0));
                ui::chip(tabs, order, "GAMEPAD", Act::PadPage(true), capture.pad_page, Val::Px(320.0));
            });
            if capture.pad_page {
                panel.spawn(ui::row(4.0)).with_children(|grid| {
                    for (index, (role, title)) in PAD_ROLES.iter().enumerate() {
                        let button = if capture.pad == Some(index) { "PRESS BUTTON".to_string() } else { controls.pad(*role) };
                        ui::key_row(grid, order, title, &button, Act::RebindPad(index as u8), capture.pad == Some(index), Val::Px(328.0));
                    }
                });
                let waiting = capture.pad.is_some();
                let hint = if waiting { "PRESS A BUTTON ON THE GAMEPAD.  MENU OR ESC CANCELS." } else { "PICK A JOB, THEN PRESS ITS NEW BUTTON. THE TWO SWAP PLACES. MENUS NEVER CHANGE." };
                ui::label(panel, hint, 13.0, if waiting { ui::GOOD } else { ui::DIM });
                let sticks = if settings.pad.swap_sticks { "STICKS   RIGHT MOVES, LEFT LOOKS" } else { "STICKS   LEFT MOVES, RIGHT LOOKS" };
                ui::sized_button(panel, order, sticks, Act::SwapSticks, None, Val::Px(420.0));
                ui::sized_button(panel, order, "RESET TO DEFAULTS", Act::ResetBindings, None, Val::Px(320.0));
                return;
            }
            panel.spawn(ui::row(4.0)).with_children(|grid| {
                for (index, action) in Action::ALL.iter().enumerate() {
                    let key = if capture.action == Some(*action) { "PRESS KEY".to_string() } else { settings.bindings.label(*action) };
                    ui::key_row(grid, order, action.title(), &key, Act::Rebind(index as u8), capture.action == Some(*action), Val::Px(328.0));
                }
            });
            let hint = if capture.action.is_some() { "PRESS ANY KEY OR MOUSE BUTTON.  ESC CANCELS." } else { "CLICK AN ACTION, THEN PRESS ITS NEW KEY. A KEY IN USE SWAPS PLACES." };
            ui::label(panel, hint, 13.0, if capture.action.is_some() { ui::GOOD } else { ui::DIM });
            ui::label(panel, "ALWAYS: 1-9 / WHEEL WEAPONS, ESC PAUSE, F1 HOW TO PLAY.", 13.0, ui::DIM);
            ui::sized_button(panel, order, "RESET TO DEFAULTS", Act::ResetBindings, None, Val::Px(320.0));
        });
        ui::footer(root, controls.gamepad, &[]);
        ui::back_button(root, order);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_rebinding_swaps() {
        for (code, _) in KEYS {
            assert_eq!(Bind::parse(&Bind::Key(*code).name()), Some(Bind::Key(*code)));
        }
        for button in [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::Back, MouseButton::Forward, MouseButton::Other(3)] {
            assert_eq!(Bind::parse(&Bind::Mouse(button).name()), Some(Bind::Mouse(button)));
        }
        let mut binds = Bindings::default();
        binds.set(Action::Jump, Bind::Key(KeyCode::KeyC));
        assert_eq!(binds.get(Action::Jump), Bind::Key(KeyCode::KeyC));
        assert_eq!(binds.get(Action::Crouch), Bind::Key(KeyCode::Space));
        let mut loaded = Bindings::default();
        for line in binds.save_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            loaded.load_line(key, value);
        }
        assert_eq!(loaded, binds);
    }

    #[test]
    fn a_saved_x_binding_survives_introducing_scope_zoom() {
        let mut binds = Bindings::default();
        binds.load_line("bind.killstreak", "X");
        binds.keep_scope_binding_unique();
        assert_eq!(binds.get(Action::Killstreak), Bind::Key(KeyCode::KeyX));
        assert_eq!(binds.get(Action::ScopeZoom), Bind::Key(KeyCode::KeyO));
    }
}
