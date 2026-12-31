//! Who is holding what: every control of the game, players' devices, and menu input. Built on
//! `oz_input`, like every game here.

use crate::save::Settings;
use bevy::{
    input::{gamepad::GamepadButton as G, mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll}},
    prelude::*,
};
use oz_input::{
    actions::{Action, Hands},
    bind::Bind,
    device::{Device, keyboard_touched, pad_touched},
    nav::{Repeater, UiNav},
    pad::Family,
    stick,
};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Forward,
    Back,
    Left,
    Right,
    Jump,
    Power,
    Checkpoint,
    Restart,
    LookBack,
    TurnLeft,
    TurnRight,
    Center,
    Pause,
    // The editor.
    Place,
    Grab,
    Delete,
    Turn,
    Raise,
    Lower,
    Shelf,
    NextPiece,
    LastPiece,
    Pick,
    Undo,
    Redo,
    Test,
    Tools,
    Fast,
    Focus,
    // Online.
    Talk,
}

impl Action for Do {
    const ALL: &'static [Self] = &[
        Do::Forward, Do::Back, Do::Left, Do::Right, Do::Jump, Do::Power, Do::Checkpoint, Do::Restart, Do::LookBack, Do::TurnLeft, Do::TurnRight, Do::Center, Do::Pause,
        Do::Place, Do::Grab, Do::Delete, Do::Turn, Do::Raise, Do::Lower, Do::Shelf, Do::NextPiece, Do::LastPiece, Do::Pick, Do::Undo, Do::Redo, Do::Test, Do::Tools, Do::Fast, Do::Focus, Do::Talk,
    ];

    fn id(self) -> &'static str {
        ["forward", "back", "left", "right", "jump", "power", "checkpoint", "restart", "look_back", "camera_left", "camera_right", "camera_center", "pause", "place", "grab", "delete", "turn", "raise", "lower", "shelf", "next", "last", "pick", "undo", "redo", "test", "tools", "fast", "focus", "talk"][self as usize]
    }

    fn title(self) -> &'static str {
        [
            "ROLL FORWARD", "ROLL BACK", "ROLL LEFT", "ROLL RIGHT", "JUMP", "USE POWER-UP", "BACK TO CHECKPOINT", "RESTART LEVEL", "LOOK BEHIND", "TURN CAMERA LEFT", "TURN CAMERA RIGHT", "CAMERA BEHIND ME", "PAUSE",
            "PLACE", "GRAB / SELECT", "DELETE", "ROTATE", "RAISE", "LOWER", "PIECE SHELF", "NEXT PIECE", "LAST PIECE", "COPY PIECE", "UNDO", "REDO", "TEST DRIVE", "TOOLS MENU", "MOVE FAST", "VIEW TO THE PART", "CHAT ONLINE",
        ][self as usize]
    }

    fn default_keys(self) -> [Option<Bind>; 2] {
        use KeyCode as K;
        let key = |k| Some(Bind::Key(k));
        let mouse = |b| Some(Bind::Mouse(b));
        match self {
            Do::Forward => [key(K::KeyW), key(K::ArrowUp)],
            Do::Back => [key(K::KeyS), key(K::ArrowDown)],
            Do::Left => [key(K::KeyA), key(K::ArrowLeft)],
            Do::Right => [key(K::KeyD), key(K::ArrowRight)],
            Do::Jump => [key(K::Space), None],
            Do::Power => [key(K::ShiftLeft), mouse(MouseButton::Left)],
            Do::Checkpoint => [key(K::KeyQ), None],
            Do::Restart => [key(K::KeyR), None],
            Do::LookBack => [key(K::KeyC), mouse(MouseButton::Middle)],
            Do::TurnLeft => [key(K::KeyZ), None],
            Do::TurnRight => [key(K::KeyX), None],
            Do::Center => [key(K::KeyV), None],
            Do::Pause => [key(K::Escape), key(K::KeyP)],
            Do::Place => [key(K::Space), mouse(MouseButton::Left)],
            Do::Grab => [key(K::KeyG), None],
            Do::Delete => [key(K::Delete), None],
            Do::Turn => [key(K::KeyE), None],
            Do::Raise => [key(K::PageUp), None],
            Do::Lower => [key(K::PageDown), None],
            Do::Shelf => [key(K::Tab), None],
            Do::NextPiece => [key(K::Period), None],
            Do::LastPiece => [key(K::Comma), None],
            Do::Pick => [key(K::KeyC), None],
            Do::Undo => [None, None],
            Do::Redo => [None, None],
            Do::Test => [key(K::F5), key(K::KeyT)],
            Do::Tools => [key(K::Escape), None],
            Do::Fast => [key(K::ShiftLeft), None],
            Do::Focus => [key(K::KeyF), None],
            Do::Talk => [key(K::KeyT), None],
        }
    }

    fn default_pad(self) -> Option<GamepadButton> {
        Some(match self {
            Do::Forward | Do::Back | Do::Left | Do::Right => return None,
            Do::Jump => G::South,
            Do::Power => G::West,
            Do::Checkpoint => G::East,
            Do::Restart => G::North,
            Do::LookBack => G::RightThumb,
            Do::TurnLeft => G::LeftTrigger,
            Do::TurnRight => G::RightTrigger,
            Do::Center => G::DPadDown,
            Do::Pause => G::Start,
            Do::Place => G::South,
            Do::Grab => G::West,
            Do::Delete => G::East,
            Do::Turn => G::North,
            Do::Raise => G::RightTrigger2,
            Do::Lower => G::LeftTrigger2,
            Do::NextPiece => G::RightTrigger,
            Do::LastPiece => G::LeftTrigger,
            Do::Shelf => G::Select,
            Do::Pick => G::RightThumb,
            Do::Undo => G::LeftThumb,
            Do::Tools => G::Start,
            Do::Talk => G::DPadUp,
            Do::Fast | Do::Redo | Do::Test | Do::Focus => return None,
        })
    }

    fn group(self) -> u8 {
        (self as u8 >= Do::Place as u8 && self != Do::Talk) as u8
    }
}

/// What one player holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Hold {
    /// Playing alone: whatever is picked up.
    #[default]
    Anything,
    Keyboard,
    /// Two players on one keyboard: WASD and space, or the arrows and enter.
    LeftKeys,
    RightKeys,
    Pad(Entity),
}

/// One frame of a player's hands.
#[derive(Clone, Copy, Debug, Default)]
pub struct Play {
    /// Stick or keys: right, forward.
    pub roll: Vec2,
    /// The mouse, in radians this frame: right, up.
    pub look: Vec2,
    /// The camera stick, in radians a second: right, up.
    pub turn: Vec2,
    /// The camera buttons: -1 left, 1 right; and whether that is news.
    pub swing: f32,
    pub swung: bool,
    pub center: bool,
    pub jump: bool,
    pub power: bool,
    pub checkpoint: bool,
    pub restart: bool,
    pub look_back: bool,
    pub pause: bool,
}

/// Menu input this frame, and how to talk about buttons.
#[derive(Resource, Default)]
pub struct Menu {
    pub nav: UiNav,
    /// West and North on a pad (F and R on a keyboard): extra actions a screen may offer.
    pub extra: bool,
    pub other: bool,
    pub device: Device,
    pub family: Family,
    /// The pad that pressed accept or start, for joining a split-screen game.
    pub from: Option<Hold>,
    pub start: bool,
    /// Some direction is held.
    pub pushing: bool,
    repeat: Repeater,
}

impl Menu {
    pub fn accept(&self) -> String {
        if self.device.is_pad() { self.family.label(G::South).into() } else { "ENTER".into() }
    }
    pub fn back(&self) -> String {
        if self.device.is_pad() { self.family.label(G::East).into() } else { "ESC".into() }
    }
    pub fn extra(&self) -> String {
        if self.device.is_pad() { self.family.label(G::West).into() } else { "F".into() }
    }
    pub fn other(&self) -> String {
        if self.device.is_pad() { self.family.label(G::North).into() } else { "R".into() }
    }
    pub fn tabs(&self) -> String {
        if self.device.is_pad() { format!("{} {}", self.family.label(G::LeftTrigger), self.family.label(G::RightTrigger)) } else { "Q E".into() }
    }
    /// The one before, the one after.
    pub fn turners(&self) -> (String, String) {
        if self.device.is_pad() { (self.family.label(G::LeftTrigger).into(), self.family.label(G::RightTrigger).into()) } else { ("Q".into(), "E".into()) }
    }
    pub fn prompt(&self, settings: &Settings, action: Do) -> String {
        settings.controls.prompt(action, self.device, self.family)
    }
}

/// Everything plugged in, gathered in one place for systems that read hands.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Inputs<'w, 's> {
    pub keys: Res<'w, ButtonInput<KeyCode>>,
    pub mouse: Res<'w, ButtonInput<MouseButton>>,
    pub motion: Res<'w, AccumulatedMouseMotion>,
    pub scroll: Res<'w, AccumulatedMouseScroll>,
    pub pads: Query<'w, 's, (Entity, &'static Gamepad, Option<&'static Name>)>,
}

impl Inputs<'_, '_> {
    pub fn with<T>(&self, hold: Hold, read: impl FnOnce(Hands) -> T) -> T {
        let pads: Vec<&Gamepad> = self.pads.iter().filter(|(e, ..)| matches!(hold, Hold::Anything) || hold == Hold::Pad(*e)).map(|(_, p, _)| p).collect();
        let keys = matches!(hold, Hold::Anything | Hold::Keyboard).then_some((&*self.keys, &*self.mouse));
        read(Hands { keys, pads: &pads })
    }

    /// A stick, whichever pad pushes hardest.
    pub fn stick(&self, hold: Hold, right: bool, settings: &Settings) -> Vec2 {
        let tuning = if right { stick::Tuning { deadzone: settings.look_deadzone, curve: settings.look_curve, ..settings.tuning } } else { settings.tuning };
        let right = right != settings.swap_sticks;
        self.with(hold, |h| h.pads.iter().map(|p| stick::shape(if right { p.right_stick() } else { p.left_stick() }, tuning)).max_by(|a, b| a.length().total_cmp(&b.length())).unwrap_or_default())
    }

    /// The camera stick, as fast and the way round the player wants it: right, up.
    pub fn turning(&self, hold: Hold, settings: &Settings) -> Vec2 {
        let way = |swapped: bool| if swapped { -1.0 } else { 1.0 };
        self.stick(hold, true, settings) * Vec2::new(3.4 * settings.look_x * way(settings.swap_x), 2.2 * settings.look_y * way(settings.swap_y))
    }

    pub fn play(&self, hold: Hold, settings: &Settings, dt: f32) -> Play {
        let map = &settings.controls;
        let (flip, mirror) = (if settings.mouse_swap_y { 1.0 } else { -1.0 }, if settings.mouse_swap_x { -1.0 } else { 1.0 });
        if matches!(hold, Hold::LeftKeys | Hold::RightKeys) {
            use KeyCode as K;
            let left = hold == Hold::LeftKeys;
            let k = |l: K, r: K| self.keys.pressed(if left { l } else { r });
            let axis = |a: bool, b: bool| a as i8 as f32 - b as i8 as f32;
            return Play {
                roll: Vec2::new(axis(k(K::KeyD, K::ArrowRight), k(K::KeyA, K::ArrowLeft)), axis(k(K::KeyW, K::ArrowUp), k(K::KeyS, K::ArrowDown))).normalize_or_zero(),
                turn: Vec2::ZERO,
                swing: 0.0,
                swung: false,
                center: false,
                look: Vec2::new(axis(k(K::KeyE, K::PageDown), k(K::KeyQ, K::Delete)), 0.0) * 2.6 * dt,
                jump: k(K::Space, K::Enter),
                power: k(K::ShiftLeft, K::ShiftRight),
                checkpoint: k(K::KeyF, K::Backspace),
                restart: self.keys.just_pressed(K::KeyR),
                look_back: k(K::KeyC, K::End),
                pause: self.keys.just_pressed(K::Escape),
            };
        }
        self.with(hold, |hands| {
            let keys = Vec2::new(map.axis(Do::Left, Do::Right, hands), map.axis(Do::Back, Do::Forward, hands)).normalize_or_zero();
            let push = self.stick(hold, false, settings);
            let mouse = if hands.keys.is_some() { self.motion.delta * Vec2::new(0.0026 * mirror, 0.0022 * flip) } else { Vec2::ZERO };
            Play {
                roll: if keys.length() > push.length() { keys } else { push },
                look: mouse * settings.camera_speed,
                turn: self.turning(hold, settings),
                swing: map.axis(Do::TurnLeft, Do::TurnRight, hands),
                swung: map.just_pressed(Do::TurnLeft, hands) || map.just_pressed(Do::TurnRight, hands),
                center: map.just_pressed(Do::Center, hands),
                jump: map.pressed(Do::Jump, hands) || hands.pads.iter().any(|p| p.pressed(G::RightTrigger2)),
                power: map.pressed(Do::Power, hands) || hands.pads.iter().any(|p| p.pressed(G::LeftTrigger2)),
                checkpoint: map.just_pressed(Do::Checkpoint, hands),
                restart: map.just_pressed(Do::Restart, hands),
                look_back: map.pressed(Do::LookBack, hands),
                pause: map.just_pressed(Do::Pause, hands),
            }
        })
    }

    /// Someone not playing yet asked to: what they are holding.
    pub fn newcomer(&self) -> Option<Hold> {
        if let Some((e, ..)) = self.pads.iter().find(|(_, p, _)| p.just_pressed(G::South) || p.just_pressed(G::Start)) {
            return Some(Hold::Pad(e));
        }
        if self.keys.just_pressed(KeyCode::Space) {
            return Some(Hold::LeftKeys);
        }
        self.keys.just_pressed(KeyCode::Enter).then_some(Hold::RightKeys)
    }
}

/// Reads menus' input and notices which device is in use.
pub fn read_menu(mut menu: ResMut<Menu>, inputs: Inputs, settings: Res<Settings>, time: Res<Time<Real>>, mut families: Local<HashMap<Entity, Family>>) {
    use KeyCode as K;
    let touched = inputs.pads.iter().find(|(_, p, _)| pad_touched(p));
    menu.device = menu.device.update(keyboard_touched(&inputs.keys, &inputs.mouse, inputs.motion.delta), touched.map(|(e, ..)| e));
    if let Some((e, pad, name)) = touched {
        let family = *families.entry(e).or_insert_with(|| Family::of(pad, name.map(|n| n.as_str())));
        menu.family = family;
    }
    let mut nav = UiNav::default();
    let pads = || inputs.pads.iter().map(|(_, p, _)| p);
    let digital = [(G::DPadUp, K::ArrowUp, K::KeyW), (G::DPadDown, K::ArrowDown, K::KeyS), (G::DPadLeft, K::ArrowLeft, K::KeyA), (G::DPadRight, K::ArrowRight, K::KeyD)].map(|(b, a, w)| pads().any(|p| p.pressed(b)) || inputs.keys.any_pressed([a, w]));
    let push = inputs.stick(Hold::Anything, false, &settings);
    menu.pushing = digital.contains(&true) || push.length() > 0.3;
    if let Some(direction) = menu.repeat.step(digital, push, time.delta_secs()) {
        nav.press(direction);
    }
    let just = |b: G| pads().any(|p| p.just_pressed(b));
    let shift = inputs.keys.any_pressed([K::ShiftLeft, K::ShiftRight]);
    nav.accept = just(G::South) || inputs.keys.any_just_pressed([K::Enter, K::Space, K::NumpadEnter]);
    nav.back = just(G::East) || inputs.keys.any_just_pressed([K::Escape, K::Backspace]);
    nav.tab_prev = just(G::LeftTrigger) || inputs.keys.any_just_pressed([K::KeyQ, K::PageUp]) || inputs.keys.just_pressed(K::Tab) && shift;
    nav.tab_next = just(G::RightTrigger) || inputs.keys.any_just_pressed([K::KeyE, K::PageDown]) || inputs.keys.just_pressed(K::Tab) && !shift;
    menu.extra = just(G::West) || inputs.keys.just_pressed(K::KeyF);
    menu.other = just(G::North) || inputs.keys.just_pressed(K::KeyR);
    menu.start = just(G::Start);
    menu.from = inputs.newcomer();
    menu.nav = nav;
}

#[cfg(test)]
mod tests {
    use super::*;
    use oz_input::actions::ActionMap;

    #[test]
    fn every_control_survives_the_settings_file() {
        let map = ActionMap::<Do>::default();
        let mut back = ActionMap::<Do>::default();
        for line in map.save_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            back.load_line(key, value);
        }
        for a in Do::ALL {
            assert_eq!((back.key(*a, 0), back.key(*a, 1), back.pad(*a)), (map.key(*a, 0), map.key(*a, 1), map.pad(*a)), "{a:?}");
        }
    }
}
