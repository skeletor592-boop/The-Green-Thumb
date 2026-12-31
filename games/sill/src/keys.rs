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
    NextTool,
    LastTool,
    NextKind,
    LastKind,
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
            Do::Pots => ("pots", "TOOL: POTS", [key(K::Digit1), None], None),
            Do::Soil => ("soil", "TOOL: SOIL", [key(K::Digit2), None], None),
            Do::Seeds => ("seeds", "TOOL: SEEDS", [key(K::Digit3), None], None),
            Do::Water => ("water", "TOOL: WATER", [key(K::Digit4), None], None),
            Do::Hands => ("hands", "TOOL: HANDS", [key(K::Digit5), None], None),
            Do::NextTool => ("next_tool", "NEXT TOOL", [key(K::KeyR), None], Some(B::RightTrigger)),
            Do::LastTool => ("last_tool", "LAST TOOL", [key(K::KeyQ), None], Some(B::LeftTrigger)),
            Do::NextKind => ("next_kind", "NEXT POT OR SEED", [key(K::BracketRight), None], Some(B::DPadRight)),
            Do::LastKind => ("last_kind", "LAST POT OR SEED", [key(K::BracketLeft), None], Some(B::DPadLeft)),
            Do::Lamp => ("lamp", "ROOM LAMP", [key(K::KeyF), None], Some(B::DPadUp)),
            Do::Faster => ("faster", "SPEED UP TIME", [key(K::KeyT), None], Some(B::DPadDown)),
            Do::Sleep => ("sleep", "SLEEP", [key(K::KeyN), None], Some(B::Select)),
        }
    }
}

impl Action for Do {
    const ALL: &'static [Self] = &[
        Do::Forward, Do::Back, Do::Left, Do::Right, Do::Hurry, Do::Crouch, Do::Use, Do::Harvest, Do::Remove, Do::Undo, Do::Pots,
        Do::Soil, Do::Seeds, Do::Water, Do::Hands, Do::NextTool, Do::LastTool, Do::NextKind, Do::LastKind, Do::Lamp, Do::Faster, Do::Sleep,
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
