//! Which device the player is using, and whose pad it is.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    #[default]
    Keyboard,
    Pad,
}

/// Whose names to use for the buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PadFamily {
    #[default]
    Xbox,
    PlayStation,
    Nintendo,
}

impl PadFamily {
    /// By USB vendor, or by name where the driver hides that.
    pub fn of(vendor: Option<u16>, name: &str) -> Self {
        let name = name.to_ascii_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| name.contains(word));
        match vendor {
            Some(0x054c) => Self::PlayStation,
            Some(0x057e) => Self::Nintendo,
            _ if has(&["playstation", "dualsense", "dualshock", "ps3", "ps4", "ps5", "sony"]) => Self::PlayStation,
            _ if has(&["nintendo", "switch", "joy-con", "joycon"]) => Self::Nintendo,
            _ => Self::Xbox,
        }
    }

    /// Puts this pad's names into a hint written for an Xbox pad: `(A) SELECT   LB / RB TABS`.
    /// Face buttons go in brackets, since A is also a word.
    pub fn hint(self, text: &str) -> String {
        const SHOULDERS: [&str; 6] = ["LB", "RB", "LT", "RT", "L3", "R3"];
        let mut out = String::with_capacity(text.len());
        let mut word = String::new();
        let mut opened = false;
        let flush = |word: &mut String, out: &mut String, bracketed: bool| {
            let name = (bracketed || SHOULDERS.contains(&word.as_str())).then(|| crate::hands::bind::xbox_named(word)).flatten();
            out.push_str(&name.map_or_else(|| word.clone(), |bind| bind.label(self)));
            word.clear();
        };
        for c in text.chars() {
            if c.is_ascii_alphanumeric() {
                word.push(c);
                continue;
            }
            flush(&mut word, &mut out, opened && c == ')');
            opened = c == '(';
            out.push(c);
        }
        flush(&mut word, &mut out, false);
        out
    }
}

/// A stick this far out is a hand on it, not drift.
pub const STICK_WAKES: f32 = 0.4;
/// Mouse counts within a moment that are a hand on the mouse, not a bumped desk.
const MOUSE_WAKES: f32 = 24.0;

/// Decides when the player has really changed device.
#[derive(Default)]
pub struct Watch {
    nudges: f32,
}

impl Watch {
    pub fn judge(&mut self, now: Device, typed: bool, mouse: Vec2, pad: bool, dt: f32) -> Device {
        if pad {
            self.nudges = 0.0;
            return Device::Pad;
        }
        self.nudges = (self.nudges - 120.0 * dt).max(0.0) + mouse.length();
        if typed || self.nudges > MOUSE_WAKES { Device::Keyboard } else { now }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bumped_desk_keeps_the_pad_prompts() {
        let mut watch = Watch::default();
        let dt = 1.0 / 60.0;
        let mut now = watch.judge(Device::Keyboard, false, Vec2::ZERO, true, dt);
        assert_eq!(now, Device::Pad);
        for _ in 0..200 {
            now = watch.judge(now, false, Vec2::splat(1.0), false, dt);
        }
        assert_eq!(now, Device::Pad);
        now = watch.judge(now, false, Vec2::new(40.0, 0.0), false, dt);
        assert_eq!(now, Device::Keyboard);
        assert_eq!(watch.judge(Device::Pad, true, Vec2::ZERO, false, dt), Device::Keyboard);
    }

    #[test]
    fn pads_are_known_by_vendor_or_name() {
        assert_eq!(PadFamily::of(Some(0x054c), ""), PadFamily::PlayStation);
        assert_eq!(PadFamily::of(None, "Nintendo Switch Pro Controller"), PadFamily::Nintendo);
        assert_eq!(PadFamily::of(Some(0x045e), "Xbox Series X Controller"), PadFamily::Xbox);
        assert_eq!(PadFamily::of(None, "8BitDo Something"), PadFamily::Xbox);
    }

    #[test]
    fn hints_speak_the_language_of_the_pad() {
        let text = "(A) SPAWN WITH A CLASS    (B) CLOSE    LB / RB NEXT";
        assert_eq!(PadFamily::Xbox.hint(text), text);
        assert_eq!(PadFamily::PlayStation.hint(text), "(CROSS) SPAWN WITH A CLASS    (CIRCLE) CLOSE    L1 / R1 NEXT");
    }
}
