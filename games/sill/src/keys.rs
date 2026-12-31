//! Everything a player can do, and the keys and buttons for it. All of them can be changed.

use bevy::prelude::*;
use oz_input::{actions::Action, bind::Bind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Do {
    Forward,
    Back,
    Left,
    Right,
    Hurry,
    Crouch,
    Use,
    Harvest,
    Remove,
    Undo,
    Pots,
    Soil,
    Seeds,
    Water,
    Hands,
    Shelves,
    Guide,
    Choose,
    NextKind,
    LastKind,
    Snap,
    Lamp,
    Faster,
    Sleep,
}

/// All about one action: its name in the file and on the screen, two keys, and a button.
type About = (&'static str, &'static str, [Option<Bind>; 2], Option<GamepadButton>);

const fn key(k: KeyCode) -> Option<Bind> {
    Some(Bind::Key(k))
}

impl Do {
    fn about(self) -> About {
        use GamepadButton as B;
        use KeyCode as K;
        match self {
            Do::Forward => ("forward", "WALK FORWARD", [key(K::KeyW), key(K::ArrowUp)], None),
            Do::Back => ("back", "WALK BACK", [key(K::KeyS), key(K::ArrowDown)], None),
            Do::Left => ("left", "WALK LEFT", [key(K::KeyA), key(K::ArrowLeft)], None),
            Do::Right => ("right", "WALK RIGHT", [key(K::KeyD), key(K::ArrowRight)], None),
            Do::Hurry => ("hurry", "HURRY", [key(K::ShiftLeft), None], Some(B::LeftThumb)),
            Do::Crouch => ("crouch", "CROUCH", [key(K::KeyC), key(K::ControlLeft)], Some(B::RightThumb)),
            Do::Use => ("use", "USE TOOL", [Some(Bind::Mouse(MouseButton::Left)), key(K::KeyE)], Some(B::RightTrigger2)),
            Do::Harvest => ("harvest", "HARVEST", [key(K::KeyH), None], Some(B::West)),
            Do::Remove => ("remove", "REMOVE", [key(K::KeyX), None], Some(B::North)),
            Do::Undo => ("undo", "UNDO", [key(K::KeyZ), None], Some(B::East)),
            Do::Pots => ("pots", "STRAIGHT TO POTS", [key(K::Digit1), None], None),
            Do::Soil => ("soil", "STRAIGHT TO SOIL", [key(K::Digit2), None], None),
            Do::Seeds => ("seeds", "STRAIGHT TO SEEDS", [key(K::Digit3), None], None),
            Do::Water => ("water", "STRAIGHT TO CAN", [key(K::Digit4), None], None),
            Do::Hands => ("hands", "STRAIGHT TO HANDS", [key(K::Digit5), None], None),
            Do::Shelves => ("shelves", "STRAIGHT TO SHELVES", [key(K::Digit6), None], None),
            Do::Guide => ("guide", "PLANT ENCYCLOPEDIA", [key(K::KeyG), key(K::Tab)], Some(B::RightTrigger)),
            Do::Choose => ("choose", "TOOL RING", [Some(Bind::Mouse(MouseButton::Right)), key(K::KeyQ)], Some(B::LeftTrigger)),
            Do::NextKind => ("next_kind", "NEXT KIND, OR TURN POT", [key(K::BracketRight), None], Some(B::DPadRight)),
            Do::LastKind => ("last_kind", "LAST KIND, OR TURN POT", [key(K::BracketLeft), None], Some(B::DPadLeft)),
            Do::Snap => ("snap", "SNAP INTO ROWS", [key(K::KeyV), None], Some(B::South)),
            Do::Lamp => ("lamp", "ROOM LAMP", [key(K::KeyF), None], Some(B::DPadUp)),
            Do::Faster => ("faster", "SPEED UP TIME", [key(K::KeyT), None], Some(B::DPadDown)),
            Do::Sleep => ("sleep", "SLEEP", [key(K::KeyN), None], Some(B::Select)),
        }
    }
}

impl Action for Do {
    const ALL: &'static [Self] = &[
        Do::Forward, Do::Back, Do::Left, Do::Right, Do::Hurry, Do::Crouch, Do::Use, Do::Harvest, Do::Remove, Do::Undo, Do::Pots,
        Do::Soil, Do::Seeds, Do::Water, Do::Hands, Do::Shelves, Do::Guide, Do::Choose, Do::NextKind, Do::LastKind, Do::Snap, Do::Lamp, Do::Faster, Do::Sleep,
    ];
    fn id(self) -> &'static str {
        self.about().0
    }
    fn title(self) -> &'static str {
        self.about().1
    }
    fn default_keys(self) -> [Option<Bind>; 2] {
        self.about().2
    }
    fn default_pad(self) -> Option<GamepadButton> {
        self.about().3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_actions_share_a_key() {
        let mut keys: Vec<Bind> = Do::ALL.iter().flat_map(|d| d.default_keys()).flatten().collect();
        let many = keys.len();
        keys.dedup_by(|a, b| a == b);
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[i + 1..].contains(k), "{} is there twice", k.name());
            assert_eq!(Bind::parse(&k.name()), Some(*k), "it can be saved");
        }
        assert_eq!(keys.len(), many);
        assert!(Do::ALL.iter().all(|d| Do::ALL.iter().filter(|e| e.id() == d.id()).count() == 1));
    }
}
