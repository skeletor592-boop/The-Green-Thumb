//! Everything a player can do, and the keys and buttons for it. All of them can be changed.

use crate::bar::BOXES;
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
    Jump,
    Use,
    Harvest,
    Remove,
    Undo,
    /// One of the boxes at the bottom, from 0.
    Box(u8),
    Guide,
    /// The list of all notifications.
    Notices,
    /// Writes to friends.
    Chat,
    /// Points something out to friends.
    Ping,
    Choose,
    NextKind,
    LastKind,
    Snap,
    /// Turns what is about to be put down.
    Rotate,
    Lamp,
    Faster,
}

/// All about one action: its name in the file and on the screen, two keys, and a button.
type About = (&'static str, &'static str, [Option<Bind>; 2], Option<GamepadButton>);

const fn key(k: KeyCode) -> Option<Bind> {
    Some(Bind::Key(k))
}

/// The boxes at the bottom of the screen, along the row of numbers.
const BOXED: [About; BOXES] = {
    use KeyCode as K;
    [
        ("box1", "BOX 1", [key(K::Digit1), None], None),
        ("box2", "BOX 2", [key(K::Digit2), None], None),
        ("box3", "BOX 3", [key(K::Digit3), None], None),
        ("box4", "BOX 4", [key(K::Digit4), None], None),
        ("box5", "BOX 5", [key(K::Digit5), None], None),
        ("box6", "BOX 6", [key(K::Digit6), None], None),
        ("box7", "BOX 7", [key(K::Digit7), None], None),
        ("box8", "BOX 8", [key(K::Digit8), None], None),
        ("box9", "BOX 9", [key(K::Digit9), None], None),
        ("box10", "BOX 10", [key(K::Digit0), None], None),
    ]
};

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
            Do::Jump => ("jump", "JUMP", [key(K::Space), None], Some(B::LeftTrigger2)),
            Do::Use => ("use", "USE TOOL", [Some(Bind::Mouse(MouseButton::Left)), key(K::KeyE)], Some(B::RightTrigger2)),
            Do::Harvest => ("harvest", "HARVEST", [key(K::KeyH), None], Some(B::West)),
            Do::Remove => ("remove", "REMOVE", [key(K::KeyX), None], Some(B::North)),
            Do::Undo => ("undo", "UNDO", [key(K::KeyZ), None], Some(B::East)),
            Do::Box(i) => BOXED[i as usize % BOXES],
            Do::Guide => ("guide", "PLANT ENCYCLOPEDIA", [key(K::KeyG), None], Some(B::RightTrigger)),
            // (On a controller it is in the menu: all of its buttons do something already.)
            Do::Notices => ("notices", "NOTIFICATIONS", [key(K::KeyN), None], None),
            // (So is this.)
            Do::Chat => ("chat", "CHAT WITH FRIENDS", [key(K::Enter), key(K::KeyY)], None),
            Do::Ping => ("ping", "PING FOR FRIENDS", [key(K::KeyQ), None], Some(B::Select)),
            Do::Choose => ("choose", "BAG", [Some(Bind::Mouse(MouseButton::Right)), key(K::Tab)], Some(B::LeftTrigger)),
            Do::NextKind => ("next_kind", "NEXT BOX, OR TURN POT", [key(K::BracketRight), None], Some(B::DPadRight)),
            Do::LastKind => ("last_kind", "LAST BOX, OR TURN POT", [key(K::BracketLeft), None], Some(B::DPadLeft)),
            Do::Snap => ("snap", "SNAP INTO ROWS", [key(K::KeyV), None], Some(B::South)),
            // (It shares its button with removing: that is not done while something is being put down.)
            Do::Rotate => ("rotate", "ROTATE WHAT YOU PLACE", [key(K::KeyR), None], Some(B::North)),
            Do::Lamp => ("lamp", "ROOM LAMP", [key(K::KeyF), None], Some(B::DPadUp)),
            Do::Faster => ("faster", "SPEED UP TIME", [key(K::KeyT), None], Some(B::DPadDown)),
        }
    }
}

impl Action for Do {
    const ALL: &'static [Self] = &[
        Do::Forward, Do::Back, Do::Left, Do::Right, Do::Hurry, Do::Crouch, Do::Jump, Do::Use, Do::Harvest, Do::Remove, Do::Undo,
        Do::Box(0), Do::Box(1), Do::Box(2), Do::Box(3), Do::Box(4), Do::Box(5), Do::Box(6), Do::Box(7), Do::Box(8), Do::Box(9),
        Do::Guide, Do::Notices, Do::Chat, Do::Ping, Do::Choose, Do::NextKind, Do::LastKind, Do::Snap, Do::Rotate, Do::Lamp, Do::Faster,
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
