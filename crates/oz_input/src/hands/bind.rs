//! One physical button: a key, a mouse button or a pad button, with a name for the
//! settings file and one for the screen.

use crate::hands::PadFamily;
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bind {
    Key(KeyCode),
    Mouse(MouseButton),
    Pad(GamepadButton),
}

/// Pad buttons: the name in the settings file, then on Xbox, PlayStation and Nintendo pads.
/// They are named by where they sit, so a layout learned on one pad works on every other.
const PAD: [(GamepadButton, &str, [&str; 3]); 17] = [
    (GamepadButton::South, "PAD_SOUTH", ["A", "CROSS", "B"]),
    (GamepadButton::East, "PAD_EAST", ["B", "CIRCLE", "A"]),
    (GamepadButton::West, "PAD_WEST", ["X", "SQUARE", "Y"]),
    (GamepadButton::North, "PAD_NORTH", ["Y", "TRIANGLE", "X"]),
    (GamepadButton::LeftTrigger, "PAD_LB", ["LB", "L1", "L"]),
    (GamepadButton::RightTrigger, "PAD_RB", ["RB", "R1", "R"]),
    (GamepadButton::LeftTrigger2, "PAD_LT", ["LT", "L2", "ZL"]),
    (GamepadButton::RightTrigger2, "PAD_RT", ["RT", "R2", "ZR"]),
    (GamepadButton::LeftThumb, "PAD_L3", ["L3", "L3", "L STICK"]),
    (GamepadButton::RightThumb, "PAD_R3", ["R3", "R3", "R STICK"]),
    (GamepadButton::DPadUp, "PAD_UP", ["D-PAD UP"; 3]),
    (GamepadButton::DPadDown, "PAD_DOWN", ["D-PAD DOWN"; 3]),
    (GamepadButton::DPadLeft, "PAD_LEFT", ["D-PAD <"; 3]),
    (GamepadButton::DPadRight, "PAD_RIGHT", ["D-PAD >"; 3]),
    (GamepadButton::Select, "PAD_BACK", ["BACK", "SHARE", "-"]),
    (GamepadButton::Start, "PAD_START", ["START", "OPTIONS", "+"]),
    (GamepadButton::Mode, "PAD_MODE", ["GUIDE", "PS", "HOME"]),
];

/// The button an Xbox pad calls this.
pub(crate) fn xbox_named(name: &str) -> Option<Bind> {
    PAD.iter().find(|(_, _, names)| names[0] == name).map(|(button, ..)| Bind::Pad(*button))
}

impl Bind {
    pub fn is_pad(self) -> bool {
        matches!(self, Bind::Pad(_))
    }

    /// Short name for the settings file, the same on every machine.
    pub fn name(self) -> String {
        match self {
            Bind::Mouse(MouseButton::Left) => "MOUSE1".into(),
            Bind::Mouse(MouseButton::Right) => "MOUSE2".into(),
            Bind::Mouse(MouseButton::Middle) => "MOUSE3".into(),
            Bind::Mouse(MouseButton::Back) => "MOUSE4".into(),
            Bind::Mouse(MouseButton::Forward) => "MOUSE5".into(),
            Bind::Mouse(MouseButton::Other(n)) => format!("MOUSE{}", n as u32 + 6),
            Bind::Key(key) => KEYS.iter().find(|(code, _)| *code == key).map_or("?".into(), |(_, name)| (*name).into()),
            Bind::Pad(button) => PAD.iter().find(|(b, ..)| *b == button).map_or("?".into(), |(_, name, _)| (*name).into()),
        }
    }

    /// What to call it on screen.
    pub fn label(self, family: PadFamily) -> String {
        match self {
            Bind::Pad(button) => PAD.iter().find(|(b, ..)| *b == button).map_or("?".into(), |(_, _, names)| names[family as usize].into()),
            other => other.name(),
        }
    }

    pub fn parse(text: &str) -> Option<Bind> {
        let text = text.trim();
        if let Some(n) = text.strip_prefix("MOUSE").and_then(|n| n.parse::<u16>().ok()) {
            return Some(Bind::Mouse(match n {
                1 => MouseButton::Left,
                2 => MouseButton::Right,
                3 => MouseButton::Middle,
                4 => MouseButton::Back,
                5 => MouseButton::Forward,
                n => MouseButton::Other(n.saturating_sub(6)),
            }));
        }
        if let Some((button, ..)) = PAD.iter().find(|(_, name, _)| *name == text) {
            return Some(Bind::Pad(*button));
        }
        KEYS.iter().find(|(_, name)| *name == text).map(|(code, _)| Bind::Key(*code))
    }
}

/// Keys that can be bound, with their names.
pub const KEYS: &[(KeyCode, &str)] = &[
    (KeyCode::KeyA, "A"),
    (KeyCode::KeyB, "B"),
    (KeyCode::KeyC, "C"),
    (KeyCode::KeyD, "D"),
    (KeyCode::KeyE, "E"),
    (KeyCode::KeyF, "F"),
    (KeyCode::KeyG, "G"),
    (KeyCode::KeyH, "H"),
    (KeyCode::KeyI, "I"),
    (KeyCode::KeyJ, "J"),
    (KeyCode::KeyK, "K"),
    (KeyCode::KeyL, "L"),
    (KeyCode::KeyM, "M"),
    (KeyCode::KeyN, "N"),
    (KeyCode::KeyO, "O"),
    (KeyCode::KeyP, "P"),
    (KeyCode::KeyQ, "Q"),
    (KeyCode::KeyR, "R"),
    (KeyCode::KeyS, "S"),
    (KeyCode::KeyT, "T"),
    (KeyCode::KeyU, "U"),
    (KeyCode::KeyV, "V"),
    (KeyCode::KeyW, "W"),
    (KeyCode::KeyX, "X"),
    (KeyCode::KeyY, "Y"),
    (KeyCode::KeyZ, "Z"),
    (KeyCode::Digit0, "0"),
    (KeyCode::Digit1, "1"),
    (KeyCode::Digit2, "2"),
    (KeyCode::Digit3, "3"),
    (KeyCode::Digit4, "4"),
    (KeyCode::Digit5, "5"),
    (KeyCode::Digit6, "6"),
    (KeyCode::Digit7, "7"),
    (KeyCode::Digit8, "8"),
    (KeyCode::Digit9, "9"),
    (KeyCode::F1, "F1"),
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F5, "F5"),
    (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"),
    (KeyCode::F8, "F8"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
    (KeyCode::F11, "F11"),
    (KeyCode::F12, "F12"),
    (KeyCode::Space, "SPACE"),
    (KeyCode::Tab, "TAB"),
    (KeyCode::CapsLock, "CAPS"),
    (KeyCode::Enter, "ENTER"),
    (KeyCode::Backspace, "BACKSPACE"),
    (KeyCode::ShiftLeft, "LSHIFT"),
    (KeyCode::ShiftRight, "RSHIFT"),
    (KeyCode::ControlLeft, "LCTRL"),
    (KeyCode::ControlRight, "RCTRL"),
    (KeyCode::AltLeft, "LALT"),
    (KeyCode::AltRight, "RALT"),
    (KeyCode::ArrowUp, "UP"),
    (KeyCode::ArrowDown, "DOWN"),
    (KeyCode::ArrowLeft, "LEFT"),
    (KeyCode::ArrowRight, "RIGHT"),
    (KeyCode::Backquote, "`"),
    (KeyCode::Minus, "-"),
    (KeyCode::Equal, "="),
    (KeyCode::BracketLeft, "["),
    (KeyCode::BracketRight, "]"),
    (KeyCode::Semicolon, ";"),
    (KeyCode::Quote, "'"),
    (KeyCode::Comma, ","),
    (KeyCode::Period, "."),
    (KeyCode::Slash, "/"),
    (KeyCode::Backslash, "\\"),
    (KeyCode::Insert, "INSERT"),
    (KeyCode::Delete, "DELETE"),
    (KeyCode::Home, "HOME"),
    (KeyCode::End, "END"),
    (KeyCode::PageUp, "PGUP"),
    (KeyCode::PageDown, "PGDN"),
    (KeyCode::Numpad0, "NUM0"),
    (KeyCode::Numpad1, "NUM1"),
    (KeyCode::Numpad2, "NUM2"),
    (KeyCode::Numpad3, "NUM3"),
    (KeyCode::Numpad4, "NUM4"),
    (KeyCode::Numpad5, "NUM5"),
    (KeyCode::Numpad6, "NUM6"),
    (KeyCode::Numpad7, "NUM7"),
    (KeyCode::Numpad8, "NUM8"),
    (KeyCode::Numpad9, "NUM9"),
    (KeyCode::NumpadAdd, "NUM+"),
    (KeyCode::NumpadSubtract, "NUM-"),
    (KeyCode::NumpadMultiply, "NUM*"),
    (KeyCode::NumpadDivide, "NUM/"),
    (KeyCode::NumpadDecimal, "NUM."),
    (KeyCode::NumpadEnter, "NUMENTER"),
    // The one beside the left shift on European keyboards.
    (KeyCode::IntlBackslash, "<>"),
    (KeyCode::Escape, "ESC"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_reads_back() {
        let mice = [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::Back, MouseButton::Forward, MouseButton::Other(3)];
        let all = KEYS.iter().map(|(k, _)| Bind::Key(*k)).chain(mice.map(Bind::Mouse)).chain(PAD.iter().map(|(b, ..)| Bind::Pad(*b)));
        for bind in all {
            assert_eq!(Bind::parse(&bind.name()), Some(bind));
        }
        assert_eq!(Bind::parse("NONSENSE"), None);
    }

    #[test]
    fn a_button_is_called_what_its_pad_calls_it() {
        let south = Bind::Pad(GamepadButton::South);
        assert_eq!([PadFamily::Xbox, PadFamily::PlayStation, PadFamily::Nintendo].map(|f| south.label(f)), ["A", "CROSS", "B"]);
    }
}
