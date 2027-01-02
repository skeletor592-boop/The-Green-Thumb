//! Gamepad buttons: their names on the pad in hand, and remapping.

use bevy::prelude::*;

/// Whose names are printed on the buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Family {
    #[default]
    Xbox,
    PlayStation,
    Nintendo,
}

impl Family {
    /// From the USB vendor, or failing that the pad's reported name.
    pub fn of(pad: &Gamepad, name: Option<&str>) -> Self {
        let name = name.unwrap_or_default().to_ascii_lowercase();
        let named = |words: &[&str]| words.iter().any(|w| name.contains(w));
        match pad.vendor_id() {
            Some(0x054c) => Self::PlayStation,
            Some(0x057e) => Self::Nintendo,
            Some(0x045e | 0x28de) => Self::Xbox,
            _ if named(&["dualsense", "dualshock", "playstation", "ps4", "ps5", "wireless controller"]) => Self::PlayStation,
            _ if named(&["nintendo", "switch", "joy-con"]) => Self::Nintendo,
            _ => Self::Xbox,
        }
    }

    /// The face buttons are named by *place*: South is A on an Xbox pad, B on a Nintendo one.
    pub fn label(self, button: GamepadButton) -> &'static str {
        use GamepadButton as B;
        let pick = |names: [&'static str; 3]| names[self as usize];
        match button {
            B::South => pick(["A", "CROSS", "B"]),
            B::East => pick(["B", "CIRCLE", "A"]),
            B::West => pick(["X", "SQUARE", "Y"]),
            B::North => pick(["Y", "TRIANGLE", "X"]),
            B::LeftTrigger => pick(["LB", "L1", "L"]),
            B::RightTrigger => pick(["RB", "R1", "R"]),
            B::LeftTrigger2 => pick(["LT", "L2", "ZL"]),
            B::RightTrigger2 => pick(["RT", "R2", "ZR"]),
            B::LeftThumb => "L3",
            B::RightThumb => "R3",
            B::Start => pick(["MENU", "OPTIONS", "+"]),
            B::Select => pick(["VIEW", "SHARE", "-"]),
            B::DPadUp => "D-PAD UP",
            B::DPadDown => "D-PAD DOWN",
            B::DPadLeft => "D-PAD LEFT",
            B::DPadRight => "D-PAD RIGHT",
            _ => "?",
        }
    }
}

/// Every button a player can move, with its name in settings files.
pub const BUTTONS: [(GamepadButton, &str); 16] = [
    (GamepadButton::South, "south"),
    (GamepadButton::East, "east"),
    (GamepadButton::West, "west"),
    (GamepadButton::North, "north"),
    (GamepadButton::LeftTrigger, "l1"),
    (GamepadButton::RightTrigger, "r1"),
    (GamepadButton::LeftTrigger2, "l2"),
    (GamepadButton::RightTrigger2, "r2"),
    (GamepadButton::LeftThumb, "l3"),
    (GamepadButton::RightThumb, "r3"),
    (GamepadButton::DPadUp, "up"),
    (GamepadButton::DPadDown, "down"),
    (GamepadButton::DPadLeft, "left"),
    (GamepadButton::DPadRight, "right"),
    (GamepadButton::Start, "start"),
    (GamepadButton::Select, "select"),
];

fn index(button: GamepadButton) -> Option<usize> {
    BUTTONS.iter().position(|(b, _)| *b == button)
}

/// Longer names for some of them, as people write them who make games, and those from above.
const ALSO: [(&str, &str); 10] = [
    ("left_shoulder", "l1"), ("right_shoulder", "r1"), ("left_trigger", "l2"), ("right_trigger", "r2"), ("left_stick", "l3"), ("right_stick", "r3"), ("dpad_up", "up"), ("dpad_down", "down"), ("dpad_left", "left"), ("dpad_right", "right"),
];

/// The button of that name, or of one of the longer names (`right_trigger`).
pub fn button_named(name: &str) -> Option<GamepadButton> {
    let name = ALSO.iter().find(|(also, _)| *also == name).map_or(name, |(_, short)| short);
    BUTTONS.iter().find(|(_, n)| *n == name).map(|(b, _)| *b)
}

pub fn button_id(button: GamepadButton) -> &'static str {
    index(button).map_or("?", |i| BUTTONS[i].1)
}

/// Moves buttons around underneath a game: it goes on asking for "South" and is answered by
/// whichever button the player put there. Changing one swaps two, so nothing is ever lost.
///
/// Gameplay reads through this. Menus read the real pad, so a strange mapping can never lock
/// a player out of the screen that fixes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remap {
    physical: [GamepadButton; BUTTONS.len()],
    pub swap_sticks: bool,
}

impl Default for Remap {
    fn default() -> Self {
        Self { physical: BUTTONS.map(|(b, _)| b), swap_sticks: false }
    }
}

impl Remap {
    /// The real button that does the job of `role`.
    pub fn physical(&self, role: GamepadButton) -> GamepadButton {
        index(role).map_or(role, |i| self.physical[i])
    }

    pub fn set(&mut self, role: GamepadButton, button: GamepadButton) {
        let (Some(at), Some(from)) = (index(role), self.physical.iter().position(|b| *b == button)) else { return };
        self.physical.swap(at, from);
    }

    pub fn pressed(&self, pad: &Gamepad, role: GamepadButton) -> bool {
        pad.pressed(self.physical(role))
    }

    pub fn just_pressed(&self, pad: &Gamepad, role: GamepadButton) -> bool {
        pad.just_pressed(self.physical(role))
    }

    /// (movement, look)
    pub fn sticks(&self, pad: &Gamepad) -> (Vec2, Vec2) {
        let sticks = (pad.left_stick(), pad.right_stick());
        if self.swap_sticks { (sticks.1, sticks.0) } else { sticks }
    }

    /// `pad.<role>=<button>` lines, only for what was changed.
    pub fn save_lines(&self) -> String {
        let moved = BUTTONS.iter().zip(self.physical).filter(|((role, _), b)| role != b);
        moved.map(|((_, name), b)| format!("pad.{name}={}\n", button_id(b))).collect::<String>() + &format!("pad.swap_sticks={}\n", self.swap_sticks)
    }

    pub fn load_line(&mut self, key: &str, value: &str) {
        match key.strip_prefix("pad.") {
            Some("swap_sticks") => self.swap_sticks = value == "true",
            Some(role) => {
                if let (Some(role), Some(button)) = (button_named(role), button_named(value)) {
                    self.set(role, button);
                }
            }
            None => {}
        }
    }
}

/// What to call buttons in prompts: the remap and the kind of pad together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Names {
    pub remap: Remap,
    pub family: Family,
}

impl Names {
    pub fn label(&self, role: GamepadButton) -> &'static str {
        self.family.label(self.remap.physical(role))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use GamepadButton as B;

    #[test]
    fn remapping_swaps_and_survives_saving() {
        let mut map = Remap::default();
        map.set(B::South, B::RightTrigger);
        map.set(B::West, B::LeftThumb);
        map.set(B::South, B::LeftThumb);
        map.swap_sticks = true;
        // Always a permutation: every button still does something.
        let mut all: Vec<_> = BUTTONS.iter().map(|(b, _)| button_id(map.physical(*b))).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), BUTTONS.len());
        assert_eq!(map.physical(B::South), B::LeftThumb);
        let mut loaded = Remap::default();
        for line in map.save_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            loaded.load_line(key, value);
        }
        assert_eq!(loaded, map);
        assert_eq!(Names { remap: map, family: Family::PlayStation }.label(B::South), "L3");
    }

    #[test]
    fn face_buttons_are_named_by_place() {
        assert_eq!([Family::Xbox, Family::PlayStation, Family::Nintendo].map(|f| f.label(B::South)), ["A", "CROSS", "B"]);
    }
}
