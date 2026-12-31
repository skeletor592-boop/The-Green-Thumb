//! Spells: what each costs, how long it takes to say, and what comes of it.

use super::arms::Element;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Work {
    /// Things that fly: harm each, how many, metres a second, blast radius, goes through.
    Bolt { harm: f32, count: u8, speed: f32, blast: f32, pierce: bool },
    /// Everything within the radius.
    Nova { harm: f32, radius: f32, shove: f32 },
    /// Everything ahead in a cone.
    Cone { harm: f32, reach: f32, arc: f32 },
    /// Straight to the nearest foe ahead, then on to others.
    Chain { harm: f32, leaps: u8 },
    /// Percent of all life.
    Heal(f32),
    /// Heals this much over ten seconds.
    Balm(f32),
    /// Heals this share of life, one's own and every friend's near.
    Share(f32),
    /// Takes this much harm away before life is touched.
    Ward(f32),
    /// Harm drawn from the foe ahead, and the share of it that becomes life.
    Drain { harm: f32, share: f32 },
    /// A place on the floor that keeps working: harm each half second, metres, seconds.
    Field { harm: f32, radius: f32, secs: f32 },
    /// A step through the dark, in metres.
    Blink(f32),
    /// Percent more harm for so many seconds.
    Fury { might: f32, secs: f32 },
    /// Foes move at this share of their speed.
    Slow { share: f32, secs: f32 },
    /// Someone to fight beside you, for so many seconds.
    Friend { secs: f32 },
    /// Pulls everything ahead closer.
    Pull(f32),
    /// Foes lose sight of you.
    Unseen(f32),
    /// Shows the floor's map and what is hidden near.
    Sight,
    /// Straight ahead for so many metres, through everything as wide as this to each side.
    Rush { harm: f32, reach: f32, wide: f32 },
    /// Friends who are down within these metres get up.
    Raise(f32),
    /// Everything within reach comes for this delver, and lets the others be.
    Taunt { reach: f32, secs: f32 },
    /// Takes this share of what life is left, first.
    Pay(f32),
    /// One of these, by chance.
    Chance(&'static [Work]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Spell(pub u8);

pub struct Facts {
    pub name: &'static str,
    pub about: &'static str,
    pub cost: f32,
    pub say: f32,
    pub element: Element,
    pub work: Work,
    /// The first region its book is found in.
    pub from: u8,
}

const fn spell(name: &'static str, cost: f32, say: f32, element: Element, from: u8, work: Work, about: &'static str) -> Facts {
    Facts { name, about, cost, say, element, work, from }
}

use Element as E;

pub static SPELLS: [Facts; 34] = [
    spell("EMBER", 4.0, 0.26, E::Fire, 0, Work::Bolt { harm: 18.0, count: 1, speed: 19.0, blast: 0.0, pierce: false }, "A COAL FROM NO FIRE. IT KEEPS BURNING WHERE IT LANDS."),
    spell("MEND", 8.0, 0.60, E::None, 0, Work::Heal(0.34), "WHAT WAS CUT REMEMBERS BEING WHOLE."),
    spell("FROST", 5.0, 0.34, E::Frost, 0, Work::Cone { harm: 14.0, reach: 6.0, arc: 38.0 }, "A BREATH OF THE SEVENTH WINTER. THEY SLOW, AND SO DO THEIR BLOWS."),
    spell("KNELL", 6.0, 0.40, E::Toll, 0, Work::Nova { harm: 10.0, radius: 5.5, shove: 1.0 }, "ONE NOTE, WITH NO BELL. EVERYTHING NEAR LOSES ITS FEET."),
    spell("LANTERN WARD", 7.0, 0.35, E::Light, 1, Work::Ward(30.0), "LIGHT, FOLDED OVER UNTIL IT IS THICK."),
    spell("GRAVE STEP", 4.0, 0.08, E::None, 1, Work::Blink(7.0), "YOU WERE THERE. NOW YOU WERE NOT."),
    spell("SPLINTERS", 6.0, 0.30, E::None, 1, Work::Bolt { harm: 9.0, count: 5, speed: 22.0, blast: 0.0, pierce: false }, "BONE, ASKED POLITELY TO LEAVE."),
    spell("UNDERTOW", 5.0, 0.30, E::Frost, 2, Work::Pull(9.0), "THE WATER WANTS THEM CLOSER. OBLIGE IT."),
    spell("BLACK WATER", 8.0, 0.45, E::Frost, 2, Work::Field { harm: 7.0, radius: 3.2, secs: 8.0 }, "A PUDDLE WITH NO BOTTOM."),
    spell("LEECH SONG", 6.0, 0.50, E::Blood, 2, Work::Drain { harm: 20.0, share: 0.5 }, "THEY HUM IT IN THE DROWNED HALLS, TO KEEP WARM."),
    spell("STOPPED CLOCK", 10.0, 0.40, E::None, 3, Work::Slow { share: 0.45, secs: 6.0 }, "NINE MINUTES, BORROWED."),
    spell("ARC", 7.0, 0.28, E::Light, 3, Work::Chain { harm: 16.0, leaps: 4 }, "BRASS TALKS TO BRASS."),
    spell("WOUND SPRING", 8.0, 0.30, E::None, 3, Work::Fury { might: 35.0, secs: 10.0 }, "TURN THE KEY. DO NOT ASK WHERE THE KEY IS."),
    spell("MOTH FRIEND", 9.0, 0.60, E::Light, 4, Work::Friend { secs: 20.0 }, "IT COMES TO THE LAMP. IT STAYS FOR YOU."),
    spell("THICKET", 9.0, 0.50, E::Blood, 4, Work::Field { harm: 9.0, radius: 4.0, secs: 7.0 }, "ROOTS THAT NEVER HEARD ABOUT SPRING."),
    spell("SLOW GREEN", 9.0, 0.50, E::None, 4, Work::Balm(0.55), "YOU HEAL THE WAY A FIELD DOES."),
    spell("CRUCIBLE", 11.0, 0.55, E::Fire, 5, Work::Bolt { harm: 38.0, count: 1, speed: 15.0, blast: 3.4, pierce: false }, "A THIMBLE OF WHAT THE BELLS WERE POURED FROM."),
    spell("KILN BREATH", 9.0, 0.35, E::Fire, 5, Work::Cone { harm: 28.0, reach: 7.0, arc: 34.0 }, "OPEN THE DOOR. STAND BEHIND IT."),
    spell("SOMEONE ELSE", 7.0, 0.35, E::None, 6, Work::Unseen(7.0), "FOR A WHILE YOU ARE NOBODY THEY KNOW."),
    spell("SALT HYMN", 12.0, 0.65, E::Toll, 7, Work::Nova { harm: 34.0, radius: 7.5, shove: 3.0 }, "THE LAST VERSE. THEY NEVER REACHED IT."),
    spell("PILLAR LIGHT", 10.0, 0.45, E::Light, 7, Work::Bolt { harm: 30.0, count: 1, speed: 34.0, blast: 0.0, pierce: true }, "A LINE OF WHITE WITH NOTHING ON THE OTHER SIDE OF IT."),
    spell("TONGUELESS WORD", 12.0, 0.40, E::Toll, 8, Work::Chain { harm: 30.0, leaps: 6 }, "SAID ONCE. HEARD NINE TIMES."),
    spell("LULLABY", 14.0, 0.80, E::None, 9, Work::Slow { share: 0.2, secs: 6.0 }, "SHE SINGS IT TO HERSELF. NOBODY ELSE WILL."),
    spell("LAST CANDLE", 5.0, 0.40, E::Light, 1, Work::Sight, "HELD UP IN THE DARK, IT SHOWS WHERE THE DARK STOPS."),
    // Found later.
    spell("GRAVE HANDS", 8.0, 0.45, E::Toll, 1, Work::Field { harm: 6.0, radius: 3.8, secs: 10.0 }, "THE FLOOR REMEMBERS HOW TO HOLD."),
    spell("HOLD MY HAND", 11.0, 0.55, E::None, 1, Work::Share(0.26), "NOBODY GOES DOWN ALONE. YOU HEAL, AND SO DO THOSE BESIDE YOU."),
    spell("HOARFROST", 9.0, 0.40, E::Frost, 2, Work::Nova { harm: 20.0, radius: 6.0, shove: 0.4 }, "IT GROWS OUTWARD FROM WHERE YOU STOPPED BREATHING."),
    spell("BLEED THE CANDLE", 10.0, 0.45, E::Blood, 3, Work::Drain { harm: 40.0, share: 0.35 }, "SOMEBODY'S LIGHT GOES DOWN. YOURS GOES UP."),
    spell("ANTLERS", 9.0, 0.38, E::None, 4, Work::Cone { harm: 30.0, reach: 5.0, arc: 52.0 }, "FOR ONE MOMENT YOU HAVE THEM. DO NOT TOUCH YOUR HEAD."),
    spell("COALS FOR SUPPER", 10.0, 0.42, E::Fire, 5, Work::Bolt { harm: 11.0, count: 7, speed: 17.0, blast: 0.0, pierce: false }, "A HANDFUL. A MOUTHFUL."),
    spell("BORROWED SKIN", 12.0, 0.50, E::None, 6, Work::Ward(70.0), "IT IS A LITTLE BIG ON YOU. IT WAS A LITTLE BIG ON THEM."),
    spell("TABLE KNIVES", 9.0, 0.30, E::None, 6, Work::Bolt { harm: 16.0, count: 3, speed: 31.0, blast: 0.0, pierce: true }, "FORKS ON THE LEFT."),
    spell("DROWN", 14.0, 0.60, E::Frost, 8, Work::Field { harm: 17.0, radius: 4.6, secs: 8.0 }, "WATER WITH NO ROOM ROUND IT."),
    spell("CALL THEM IN", 20.0, 0.90, E::Toll, 9, Work::Nova { harm: 62.0, radius: 10.0, shove: 4.0 }, "SUPPER, SAID ONCE, FROM A LIT DOOR, TO EVERYTHING THAT EVER PLAYED OUT TOO LATE."),
];

impl Spell {
    pub const EMBER: Spell = Spell(0);
    pub const MEND: Spell = Spell(1);
    pub const FROST: Spell = Spell(2);
    pub const KNELL: Spell = Spell(3);
    pub const WARD: Spell = Spell(4);

    pub fn all() -> impl Iterator<Item = Spell> {
        (0..SPELLS.len() as u8).map(Spell)
    }

    pub fn facts(self) -> &'static Facts {
        &SPELLS[usize::from(self.0) % SPELLS.len()]
    }
}
