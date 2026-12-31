//! What each button does, and letting the player change it.

use crate::hands::{Bind, Devices};
use std::{fmt::Debug, marker::PhantomData};

/// A game's list of things a button can do.
pub trait Action: Copy + PartialEq + Debug + Send + Sync + 'static {
    /// Every action, in the order the settings screen lists them.
    fn all() -> &'static [Self];
    /// Key in the settings file. Never change one: old settings would lose it.
    fn id(self) -> &'static str;
    /// Shown on the settings screen.
    fn title(self) -> &'static str;
    /// Keyboard or mouse, then pad.
    fn defaults(self) -> [Option<Bind>; 2];
}

/// The two columns of bindings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Keys = 0,
    Pad = 1,
}

/// The current binding of every action: one on keyboard and mouse, one on the pad.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionMap<A: Action> {
    binds: Vec<[Option<Bind>; 2]>,
    of: PhantomData<A>,
}

impl<A: Action> Default for ActionMap<A> {
    fn default() -> Self {
        Self { binds: A::all().iter().map(|a| a.defaults()).collect(), of: PhantomData }
    }
}

impl<A: Action> ActionMap<A> {
    fn index(action: A) -> usize {
        A::all().iter().position(|a| *a == action).unwrap_or(0)
    }

    pub fn get(&self, action: A, slot: Slot) -> Option<Bind> {
        self.binds[Self::index(action)][slot as usize]
    }

    pub fn down(&self, d: &Devices, action: A) -> bool {
        self.binds[Self::index(action)].iter().flatten().any(|b| d.down(*b))
    }

    pub fn hit(&self, d: &Devices, action: A) -> bool {
        self.binds[Self::index(action)].iter().flatten().any(|b| d.hit(*b))
    }

    pub fn up(&self, d: &Devices, action: A) -> bool {
        self.binds[Self::index(action)].iter().flatten().any(|b| d.up(*b))
    }

    /// The button to show in a prompt, for the device in hand.
    pub fn prompt(&self, d: &Devices, action: A) -> String {
        let both = self.binds[Self::index(action)];
        let first = both[usize::from(d.is_pad())];
        first.or(both[0]).or(both[1]).map_or("-".into(), |b| d.label(b))
    }

    /// Binds `action`; whatever held that button takes the old one, so nothing is lost.
    pub fn set(&mut self, action: A, bind: Bind) {
        let slot = usize::from(bind.is_pad());
        let index = Self::index(action);
        let old = self.binds[index][slot];
        for pair in &mut self.binds {
            if pair[slot] == Some(bind) {
                pair[slot] = old;
            }
        }
        self.binds[index][slot] = Some(bind);
    }

    /// Reads one line of the settings file: `bind.jump=SPACE` or `pad.jump=PAD_SOUTH`.
    pub fn load_line(&mut self, key: &str, value: &str) {
        let (slot, id) = match (key.strip_prefix("bind."), key.strip_prefix("pad.")) {
            (Some(id), _) => (0, id),
            (_, Some(id)) => (1, id),
            _ => return,
        };
        let Some(index) = A::all().iter().position(|a| a.id() == id) else { return };
        if value.trim() == "NONE" {
            self.binds[index][slot] = None;
        } else if let Some(bind) = Bind::parse(value).filter(|b| usize::from(b.is_pad()) == slot) {
            self.binds[index][slot] = Some(bind);
        }
    }

    /// No button does two things: of any two that share one, the later goes back to its usual
    /// button if that is free, and to none if it is not. For settings edited by hand, or old.
    pub fn untangle(&mut self) {
        for slot in 0..2 {
            for i in 0..self.binds.len() {
                let taken = |binds: &[[Option<Bind>; 2]], b: Bind| binds.iter().enumerate().any(|(j, pair)| j != i && pair[slot] == Some(b));
                let Some(bind) = self.binds[i][slot] else { continue };
                if self.binds[..i].iter().any(|pair| pair[slot] == Some(bind)) {
                    self.binds[i][slot] = A::all()[i].defaults()[slot].filter(|b| !taken(&self.binds, *b));
                }
            }
        }
    }

    pub fn save_lines(&self) -> String {
        let name = |bind: Option<Bind>| bind.map_or("NONE".into(), Bind::name);
        A::all().iter().zip(&self.binds).map(|(a, [keys, pad])| format!("bind.{0}={1}\npad.{0}={2}\n", a.id(), name(*keys), name(*pad))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Do {
        Hit,
        Hop,
        Map,
    }

    impl Action for Do {
        fn all() -> &'static [Self] {
            &[Do::Hit, Do::Hop, Do::Map]
        }
        fn id(self) -> &'static str {
            ["hit", "hop", "map"][self as usize]
        }
        fn title(self) -> &'static str {
            self.id()
        }
        fn defaults(self) -> [Option<Bind>; 2] {
            match self {
                Do::Hit => [Some(Bind::Mouse(MouseButton::Left)), Some(Bind::Pad(GamepadButton::RightTrigger))],
                Do::Hop => [Some(Bind::Key(KeyCode::Space)), Some(Bind::Pad(GamepadButton::South))],
                Do::Map => [Some(Bind::Key(KeyCode::KeyM)), None],
            }
        }
    }

    #[test]
    fn rebinding_swaps_within_a_device_and_survives_the_file() {
        let mut map = ActionMap::<Do>::default();
        map.set(Do::Hit, Bind::Pad(GamepadButton::South));
        assert_eq!(map.get(Do::Hop, Slot::Pad), Some(Bind::Pad(GamepadButton::RightTrigger)));
        assert_eq!(map.get(Do::Hop, Slot::Keys), Some(Bind::Key(KeyCode::Space)));
        let mut read = ActionMap::<Do>::default();
        for line in map.save_lines().lines() {
            let (key, value) = line.split_once('=').unwrap();
            read.load_line(key, value);
        }
        assert_eq!(read, map);
        // A pad button never lands in the keyboard column.
        read.load_line("bind.hit", "PAD_SOUTH");
        assert_eq!(read, map);
    }

    #[test]
    fn prompts_follow_the_device_in_hand() {
        let map = ActionMap::<Do>::default();
        let mut d = Devices::default();
        assert_eq!(map.prompt(&d, Do::Hop), "SPACE");
        d.device = crate::hands::Device::Pad;
        assert_eq!(map.prompt(&d, Do::Hop), "A");
        d.family = crate::hands::PadFamily::PlayStation;
        assert_eq!(map.prompt(&d, Do::Hop), "CROSS");
        // Nothing on the pad for it: say the key.
        assert_eq!(map.prompt(&d, Do::Map), "M");
    }
}
