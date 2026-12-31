//! A game's whole control scheme: for every action up to two keys (or mouse buttons) and a
//! pad button, all rebindable, saved as text, and named for prompts.

use crate::{
    bind::Bind,
    device::Device,
    pad::{Family, button_id, button_named},
};
use bevy::prelude::*;

/// Implement on a plain enum listing what a player can do.
pub trait Action: Copy + PartialEq + 'static {
    const ALL: &'static [Self];
    /// Name in the settings file.
    fn id(self) -> &'static str;
    /// Name on the controls screen.
    fn title(self) -> &'static str;
    fn default_keys(self) -> [Option<Bind>; 2];
    fn default_pad(self) -> Option<GamepadButton>;
    /// Actions in different groups are never used at the same time and may share buttons.
    fn group(self) -> u8 {
        0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Entry {
    keys: [Option<Bind>; 2],
    pad: Option<GamepadButton>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActionMap<A> {
    entries: Vec<Entry>,
    actions: std::marker::PhantomData<A>,
}

impl<A: Action> Default for ActionMap<A> {
    fn default() -> Self {
        Self { entries: A::ALL.iter().map(|a| Entry { keys: a.default_keys(), pad: a.default_pad() }).collect(), actions: default() }
    }
}

/// The devices one player is holding this frame. In split screen each player gets their own.
#[derive(Clone, Copy)]
pub struct Hands<'a> {
    pub keys: Option<(&'a ButtonInput<KeyCode>, &'a ButtonInput<MouseButton>)>,
    pub pads: &'a [&'a Gamepad],
}

impl<A: Action> ActionMap<A> {
    fn entry(&self, action: A) -> Entry {
        A::ALL.iter().position(|a| *a == action).map_or(Entry { keys: [None; 2], pad: None }, |i| self.entries[i])
    }

    pub fn pressed(&self, action: A, hands: Hands) -> bool {
        let entry = self.entry(action);
        hands.keys.is_some_and(|(k, m)| entry.keys.iter().flatten().any(|b| b.pressed(k, m))) || entry.pad.is_some_and(|b| hands.pads.iter().any(|p| p.pressed(b)))
    }

    pub fn just_pressed(&self, action: A, hands: Hands) -> bool {
        let entry = self.entry(action);
        hands.keys.is_some_and(|(k, m)| entry.keys.iter().flatten().any(|b| b.just_pressed(k, m))) || entry.pad.is_some_and(|b| hands.pads.iter().any(|p| p.just_pressed(b)))
    }

    /// -1..1 from two actions.
    pub fn axis(&self, negative: A, positive: A, hands: Hands) -> f32 {
        self.pressed(positive, hands) as i8 as f32 - self.pressed(negative, hands) as i8 as f32
    }

    pub fn key(&self, action: A, slot: usize) -> Option<Bind> {
        self.entry(action).keys[slot]
    }

    pub fn pad(&self, action: A) -> Option<GamepadButton> {
        self.entry(action).pad
    }

    /// What to press, in the words of the device in use.
    pub fn prompt(&self, action: A, device: Device, family: Family) -> String {
        let entry = self.entry(action);
        if device.is_pad() {
            entry.pad.map_or("-".into(), |b| family.label(b).into())
        } else {
            entry.keys.iter().flatten().next().map_or("-".into(), |b| b.name())
        }
    }

    /// Whatever held the key takes the old one, so nothing is left without a control.
    pub fn set_key(&mut self, action: A, slot: usize, bind: Bind) {
        let Some(at) = A::ALL.iter().position(|a| *a == action) else { return };
        let old = self.entries[at].keys[slot];
        for (other, entry) in A::ALL.iter().zip(&mut self.entries) {
            if other.group() == action.group() {
                entry.keys.iter_mut().filter(|k| **k == Some(bind)).for_each(|k| *k = old);
            }
        }
        self.entries[at].keys[slot] = Some(bind);
    }

    pub fn set_pad(&mut self, action: A, button: GamepadButton) {
        let Some(at) = A::ALL.iter().position(|a| *a == action) else { return };
        let old = self.entries[at].pad;
        for (other, entry) in A::ALL.iter().zip(&mut self.entries) {
            if other.group() == action.group() && entry.pad == Some(button) {
                entry.pad = old;
            }
        }
        self.entries[at].pad = Some(button);
    }

    /// `key.<id>=W,UP` and `pad.<id>=south` lines.
    pub fn save_lines(&self) -> String {
        let mut out = String::new();
        for (action, entry) in A::ALL.iter().zip(&self.entries) {
            // (A key can itself be a comma, so names are parted by a space.)
            let names: Vec<String> = entry.keys.iter().map(|k| k.map_or("-none-".into(), |b| b.name())).collect();
            out += &format!("key.{}={}\npad.{}={}\n", action.id(), names.join(" "), action.id(), entry.pad.map_or("none", button_id));
        }
        out
    }

    pub fn load_line(&mut self, key: &str, value: &str) {
        let Some((kind, id)) = key.split_once('.') else { return };
        let Some(at) = A::ALL.iter().position(|a| a.id() == id) else { return };
        match kind {
            "key" => {
                for (slot, name) in value.split(' ').take(2).enumerate() {
                    self.entries[at].keys[slot] = Bind::parse(name);
                }
            }
            "pad" => self.entries[at].pad = button_named(value),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Test {
        Jump,
        Use,
        Place,
    }

    impl Action for Test {
        const ALL: &'static [Self] = &[Test::Jump, Test::Use, Test::Place];
        fn id(self) -> &'static str {
            ["jump", "use", "place"][self as usize]
        }
        fn title(self) -> &'static str {
            self.id()
        }
        fn default_keys(self) -> [Option<Bind>; 2] {
            [Some(Bind::Key([KeyCode::Space, KeyCode::KeyE, KeyCode::Space][self as usize])), None]
        }
        fn default_pad(self) -> Option<GamepadButton> {
            Some([GamepadButton::South, GamepadButton::West, GamepadButton::South][self as usize])
        }
        fn group(self) -> u8 {
            (self == Test::Place) as u8
        }
    }

    #[test]
    fn maps_swap_within_a_group_and_survive_saving() {
        let mut map = ActionMap::<Test>::default();
        map.set_key(Test::Use, 0, Bind::Key(KeyCode::Space));
        map.set_key(Test::Use, 1, Bind::Key(KeyCode::Comma));
        map.set_pad(Test::Use, GamepadButton::South);
        assert_eq!(map.key(Test::Jump, 0), Some(Bind::Key(KeyCode::KeyE)));
        assert_eq!(map.pad(Test::Jump), Some(GamepadButton::West));
        assert_eq!(map.key(Test::Place, 0), Some(Bind::Key(KeyCode::Space)), "another group keeps its key");
        let mut loaded = ActionMap::<Test>::default();
        for line in map.save_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            loaded.load_line(key, value);
        }
        assert_eq!(loaded, map);
        assert_eq!(map.prompt(Test::Jump, Device::Pad(Entity::PLACEHOLDER), Family::PlayStation), "SQUARE");
    }
}
