//! Weapons: what each blow of each string does, in seconds and metres.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Element {
    #[default]
    None,
    Fire,
    Frost,
    /// Sound: it fills a foe's head until it reels.
    Toll,
    Blood,
    /// What lamps and moths are made of.
    Light,
}

impl Element {
    pub fn name(self) -> &'static str {
        ["IRON", "FIRE", "FROST", "THE TOLL", "BLEEDING", "LIGHT"][self as usize]
    }
}

/// How a blow travels: what the hands show and what it can reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Path {
    Left,
    Right,
    Over,
    Up,
    Thrust,
    Spin,
    Slam,
    Shot,
}

/// What the last blow of a string, or a heavy one, does besides harm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Special {
    None,
    /// Hits all round.
    Round,
    /// Throws a small foe back.
    Shove,
    /// Goes through everything in a line.
    Pierce,
    /// Leaves an open wound.
    Wound,
    /// Shakes the ground: hits what stands near, wherever it stands.
    Ground,
    /// Sends the blow on as a wave.
    Wave,
    /// Drags the foe closer.
    Hook,
    /// Three at once.
    Fan,
    /// Sets the ground on fire.
    Embers,
    /// Rings: every foe near takes toll.
    Ring,
}

#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub path: Path,
    /// Of the weapon's own harm.
    pub harm: f32,
    /// Of the weapon's own wind-up and rest.
    pub wind: f32,
    pub rest: f32,
    /// Metres it carries the hands forward.
    pub step: f32,
    pub special: Special,
}

/// A blow along that way through the air: as long, as hard and as slow as is usual for its weapon,
/// but for what is said after it.
const fn blow(path: Path) -> Blow {
    Blow { path, harm: 1.0, wind: 1.0, rest: 1.0, step: 0.0, special: Special::None }
}

impl Blow {
    /// Times the weapon's own harm.
    const fn harm(self, harm: f32) -> Self {
        Self { harm, ..self }
    }
    /// Times the weapon's own seconds before it lands.
    const fn wind(self, wind: f32) -> Self {
        Self { wind, ..self }
    }
    /// Times the weapon's own seconds after it.
    const fn rest(self, rest: f32) -> Self {
        Self { rest, ..self }
    }
    /// Metres forward with it.
    const fn step(self, step: f32) -> Self {
        Self { step, ..self }
    }
    const fn does(self, special: Special) -> Self {
        Self { special, ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Weapon {
    Dagger,
    Sword,
    Axe,
    Spear,
    Mace,
    Bow,
    Staff,
    Handbell,
    Greatblade,
    Scythe,
    Hooks,
    Lantern,
    Shortsword,
    Rapier,
    Flail,
    Maul,
    Crossbow,
    Halberd,
}

pub struct Facts {
    pub name: &'static str,
    pub about: &'static str,
    pub harm: f32,
    /// How much of a stance one blow breaks.
    pub shake: f32,
    pub breath: f32,
    /// Seconds from the press to the blow, and from the blow to the next.
    pub wind: f32,
    pub rest: f32,
    pub reach: f32,
    /// Degrees to each side.
    pub arc: f32,
    pub element: Element,
    /// It shoots: metres a second.
    pub shot: f32,
    pub two_hands: bool,
    pub string: &'static [Blow],
    pub heavy: Blow,
}

use Path::*;

impl Weapon {
    pub const ALL: [Weapon; 18] = [
        Weapon::Dagger, Weapon::Sword, Weapon::Axe, Weapon::Spear, Weapon::Mace, Weapon::Bow,
        Weapon::Staff, Weapon::Handbell, Weapon::Greatblade, Weapon::Scythe, Weapon::Hooks, Weapon::Lantern,
        Weapon::Shortsword, Weapon::Rapier, Weapon::Flail, Weapon::Maul, Weapon::Crossbow, Weapon::Halberd,
    ];

    pub fn facts(self) -> &'static Facts {
        &FACTS[self as usize]
    }
}

const PLAIN: Facts = Facts {
    name: "", about: "", harm: 10.0, shake: 1.0, breath: 10.0, wind: 0.16, rest: 0.26, reach: 2.4, arc: 55.0,
    element: Element::None, shot: 0.0, two_hands: false, string: &[], heavy: blow(Over).harm(2.0).wind(2.0).rest(1.6).step(0.6),
};

static FACTS: [Facts; 18] = [
    Facts {
        name: "DAGGER", about: "FOUR QUICK CUTS. ANSWERS A CLEAN DODGE BEST OF ALL, AND LOVES A TURNED BACK.",
        harm: 5.5, shake: 0.6, breath: 6.0, wind: 0.09, rest: 0.15, reach: 2.0, arc: 45.0,
        string: &[blow(Right).harm(0.9).step(0.3), blow(Left).harm(0.9).wind(0.9).step(0.3), blow(Right).wind(0.9).step(0.3), blow(Thrust).harm(1.7).wind(1.5).rest(1.7).step(0.7).does(Special::Wound)],
        heavy: blow(Thrust).harm(2.6).wind(2.6).rest(2.0).step(1.5).does(Special::Wound), ..PLAIN
    },
    Facts {
        name: "SWORD", about: "HONEST AND EVEN. THREE BLOWS, THE LAST ALL THE WAY ROUND.",
        harm: 9.5, shake: 1.2, breath: 10.0, wind: 0.15, rest: 0.24, reach: 2.5, arc: 58.0,
        string: &[blow(Right).step(0.4), blow(Left).wind(0.9).step(0.4), blow(Spin).harm(1.5).wind(1.4).rest(1.5).step(0.3).does(Special::Round)],
        heavy: blow(Over).harm(2.3).wind(2.2).rest(1.6).step(0.9), ..PLAIN
    },
    Facts {
        name: "AXE", about: "SLOW, AND NOTHING STAYS STANDING. SPEND YOUR BREATH WELL.",
        harm: 16.0, shake: 3.0, breath: 17.0, wind: 0.28, rest: 0.36, reach: 2.4, arc: 60.0,
        string: &[blow(Right).step(0.5), blow(Over).harm(1.6).wind(1.2).rest(1.4).step(0.5).does(Special::Ground)],
        heavy: blow(Slam).harm(2.3).wind(2.0).rest(1.6).step(0.6).does(Special::Ground), ..PLAIN
    },
    Facts {
        name: "SPEAR", about: "KEEPS THE DARK AT ARM'S LENGTH. THE LAST THRUST GOES THROUGH.",
        harm: 9.5, shake: 1.1, breath: 10.0, wind: 0.17, rest: 0.26, reach: 3.7, arc: 18.0, two_hands: true,
        string: &[blow(Thrust).step(0.2), blow(Thrust).wind(0.9).step(0.2), blow(Thrust).harm(1.6).wind(1.5).rest(1.5).step(0.9).does(Special::Pierce)],
        heavy: blow(Spin).harm(1.9).wind(2.0).rest(1.5).does(Special::Round), ..PLAIN
    },
    Facts {
        name: "MACE", about: "MADE FOR THINGS THAT WEAR SHELLS. THE LAST BLOW THROWS THEM BACK.",
        harm: 11.5, shake: 3.2, breath: 14.0, wind: 0.22, rest: 0.32, reach: 2.2, arc: 50.0,
        string: &[blow(Right).step(0.4), blow(Left).step(0.4), blow(Up).harm(1.5).wind(1.4).rest(1.5).step(0.5).does(Special::Shove)],
        heavy: blow(Slam).harm(2.0).wind(2.1).rest(1.7).step(0.5).does(Special::Ground), ..PLAIN
    },
    Facts {
        name: "BOW", about: "ONE ARROW, THEN ANOTHER, THEN THREE. HOLD FOR ONE THAT GOES THROUGH.",
        harm: 8.5, shake: 0.7, breath: 8.0, wind: 0.24, rest: 0.26, reach: 26.0, arc: 4.0, shot: 26.0, two_hands: true,
        string: &[blow(Shot), blow(Shot).wind(0.9), blow(Shot).harm(0.8).wind(1.5).rest(1.6).does(Special::Fan)],
        heavy: blow(Shot).harm(2.6).wind(2.8).rest(1.6).does(Special::Pierce), ..PLAIN
    },
    Facts {
        name: "STAFF", about: "THROWS LITTLE LIGHTS, AND EVERY THIRD ONE BREAKS OPEN. SPELLS LIKE IT.",
        harm: 7.0, shake: 0.7, breath: 6.0, wind: 0.17, rest: 0.26, reach: 20.0, arc: 5.0, shot: 17.0, element: Element::Light, two_hands: true,
        string: &[blow(Shot), blow(Shot), blow(Shot).harm(1.7).wind(1.6).rest(1.6).does(Special::Ring)],
        heavy: blow(Slam).harm(2.2).wind(2.4).rest(1.6).does(Special::Wave)
    },
    Facts {
        name: "HAND BELL", about: "LITTLE HARM AND A GREAT DEAL OF NOISE. WHAT HEARS IT CANNOT KEEP ITS FEET.",
        harm: 6.5, shake: 2.2, breath: 9.0, wind: 0.17, rest: 0.27, reach: 2.6, arc: 75.0, element: Element::Toll,
        string: &[blow(Right).step(0.3), blow(Left).step(0.3), blow(Up).harm(1.6).wind(1.5).rest(1.7).does(Special::Ring)],
        heavy: blow(Slam).harm(2.0).wind(2.2).rest(1.7).does(Special::Ring), ..PLAIN
    },
    Facts {
        name: "PARISH BLADE", about: "TALLER THAN A CHILD. EVERY SWING IS A DECISION.",
        harm: 19.0, shake: 3.4, breath: 20.0, wind: 0.36, rest: 0.40, reach: 3.2, arc: 72.0, two_hands: true,
        string: &[blow(Right).step(0.7), blow(Left).harm(1.05).wind(0.85).step(0.7), blow(Over).harm(1.7).wind(1.2).rest(1.4).step(0.8).does(Special::Wave)],
        heavy: blow(Spin).harm(2.0).wind(1.7).rest(1.6).step(0.5).does(Special::Round), ..PLAIN
    },
    Facts {
        name: "SCYTHE", about: "WIDE AND LOW. IT WAS FOR WHEAT. IT FINDS A WAY PAST ANY SHIELD.",
        harm: 12.0, shake: 1.6, breath: 13.0, wind: 0.25, rest: 0.29, reach: 3.0, arc: 85.0, element: Element::Blood, two_hands: true,
        string: &[blow(Right).step(0.4), blow(Left).wind(0.9).step(0.4), blow(Spin).harm(1.4).wind(1.3).rest(1.4).step(0.6).does(Special::Wound)],
        heavy: blow(Left).harm(2.0).wind(2.0).rest(1.5).step(0.4).does(Special::Hook), ..PLAIN
    },
    Facts {
        name: "TWIN HOOKS", about: "FIVE BLOWS IN A BREATH AND A HALF. THE LAST ONE BRINGS THEM TO YOU.",
        harm: 6.8, shake: 0.9, breath: 7.5, wind: 0.11, rest: 0.16, reach: 2.2, arc: 60.0, two_hands: true,
        string: &[blow(Right).harm(0.9).step(0.4), blow(Left).harm(0.9).wind(0.8).rest(0.9).step(0.4), blow(Right).harm(0.9).wind(0.8).rest(0.9).step(0.4), blow(Left).harm(0.9).wind(0.8).step(0.4), blow(Over).harm(1.8).wind(1.7).rest(1.8).step(0.4).does(Special::Hook)],
        heavy: blow(Spin).harm(2.2).wind(2.4).rest(1.8).step(1.0).does(Special::Round), ..PLAIN
    },
    Facts {
        name: "CHAIN LANTERN", about: "THE OLD LAMPLIGHTERS SWUNG THEIRS. WHAT IT TOUCHES STAYS LIT.",
        harm: 9.0, shake: 1.5, breath: 12.0, wind: 0.24, rest: 0.28, reach: 3.5, arc: 65.0, element: Element::Fire,
        string: &[blow(Right).step(0.2), blow(Left).step(0.2), blow(Over).harm(1.5).wind(1.3).rest(1.5).step(0.2).does(Special::Embers)],
        heavy: blow(Spin).harm(1.8).wind(2.0).rest(1.6).does(Special::Embers), ..PLAIN
    },
    Facts {
        name: "SHORT SWORD", about: "SHORT ENOUGH TO USE IN A STAIRWELL. AT HOME IN EITHER HAND, AND BEST IN BOTH.",
        harm: 7.4, shake: 0.9, breath: 7.5, wind: 0.11, rest: 0.18, reach: 2.2, arc: 52.0,
        string: &[blow(Left).harm(0.95).step(0.4), blow(Right).harm(0.95).wind(0.9).step(0.4), blow(Left).wind(0.9).step(0.4), blow(Thrust).harm(1.6).wind(1.4).rest(1.5).step(0.8).does(Special::Pierce)],
        heavy: blow(Thrust).harm(2.2).wind(2.0).rest(1.6).step(1.4).does(Special::Shove), ..PLAIN
    },
    Facts {
        name: "RAPIER", about: "THIN, LONG AND RUDE. IT GOES THROUGH THE SMALL HOLE IN THE BIG THING.",
        harm: 7.8, shake: 0.7, breath: 7.5, wind: 0.12, rest: 0.20, reach: 3.0, arc: 20.0,
        string: &[blow(Thrust).step(0.4), blow(Thrust).wind(0.8).rest(0.9).step(0.4), blow(Thrust).harm(1.8).wind(1.5).rest(1.6).step(1.3).does(Special::Pierce)],
        heavy: blow(Thrust).harm(2.8).wind(2.6).rest(1.9).step(2.2).does(Special::Wound), ..PLAIN
    },
    Facts {
        name: "FLAIL", about: "NOBODY KNOWS WHERE THE BALL WILL BE. IT GOES ROUND THE SIDES OF A GUARD.",
        harm: 12.0, shake: 2.6, breath: 13.0, wind: 0.26, rest: 0.28, reach: 2.8, arc: 80.0,
        string: &[blow(Left).rest(0.9).step(0.4), blow(Right).wind(0.7).rest(0.9).step(0.4), blow(Over).harm(1.7).wind(1.1).rest(1.5).step(0.5).does(Special::Ground)],
        heavy: blow(Spin).harm(1.9).wind(1.9).rest(1.6).step(0.4).does(Special::Round), ..PLAIN
    },
    Facts {
        name: "GRAVE MAUL", about: "FOR DRIVING IN THE CORNER POSTS. LIFT WITH THE KNEES.",
        harm: 23.0, shake: 5.0, breath: 24.0, wind: 0.44, rest: 0.46, reach: 2.8, arc: 60.0, two_hands: true,
        string: &[blow(Right).step(0.6), blow(Slam).harm(1.7).wind(1.1).rest(1.4).step(0.6).does(Special::Ground)],
        heavy: blow(Slam).harm(2.4).wind(1.8).rest(1.6).step(0.8).does(Special::Wave), ..PLAIN
    },
    Facts {
        name: "HAND CROSSBOW", about: "A BOLT BETWEEN TWO BLOWS. PUT IT IN THE OTHER HAND AND SEE THEIR FACES.",
        harm: 7.6, shake: 1.0, breath: 7.0, wind: 0.13, rest: 0.42, reach: 18.0, arc: 5.0, shot: 30.0,
        string: &[blow(Shot), blow(Shot).harm(1.3).wind(1.3).rest(1.2).does(Special::Pierce)],
        heavy: blow(Shot).harm(0.9).wind(2.4).rest(1.4).does(Special::Fan), ..PLAIN
    },
    Facts {
        name: "HALBERD", about: "AN AXE FOR THOSE WHO HAVE MET WHAT IS DOWN HERE AND WOULD RATHER NOT AGAIN.",
        harm: 14.0, shake: 2.2, breath: 15.0, wind: 0.29, rest: 0.32, reach: 3.9, arc: 48.0, two_hands: true,
        string: &[blow(Thrust).harm(0.9).wind(0.9).rest(0.9).step(0.3), blow(Right).harm(1.1).step(0.4), blow(Over).harm(1.7).wind(1.2).rest(1.4).step(0.6).does(Special::Hook)],
        heavy: blow(Spin).harm(1.9).wind(2.0).rest(1.6).step(0.2).does(Special::Round), ..PLAIN
    },
];
