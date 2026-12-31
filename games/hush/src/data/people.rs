//! Who goes down: the peoples of Lowmarch and the callings one can have.

use super::{
    suits::Suit,
    arms::{Element, Weapon},
    gear::{Held, Slot, What},
    magic::{Spell, Work},
    perks::{Perk::*, Perks},
    skills::Branch,
};

pub struct People {
    pub name: &'static str,
    pub about: &'static str,
    pub perks: Perks,
}

pub static PEOPLES: [People; 6] = [
    People { name: "LOWMARCHER", about: "NOBODY SPECIAL, AND QUICK TO LEARN.", perks: &[(Lesson, 15), (Gold, 10)] },
    People { name: "BELLWRIGHT", about: "THEY HEAR A BLOW COMING.", perks: &[(Life, 8), (Parry, 35), (Spirit, -2)] },
    People { name: "MARSHBORN", about: "SLIPPERY. NOTHING HOLDS THEM LONG.", perks: &[(Life, 4), (Unheld, 1), (CleanAir, 1)] },
    People { name: "HOLLOWED", about: "THEY WOKE UP WITH LESS IN THEM. THE DEAD NOTICE THEM LATE.", perks: &[(Life, -8), (Spirit, 8), (Softfoot, 1)] },
    People { name: "MOTHKIN", about: "THEY SEE WHERE THERE IS NOTHING TO SEE BY.", perks: &[(Life, -6), (NightEye, 1), (Nimble, 15)] },
    People { name: "COGLING", about: "WOUND UP, NOT BORN. TONICS RUN STRAIGHT THROUGH.", perks: &[(Life, 6), (Lungs, 35), (Tonic, -30)] },
];

/// How the body shows what it is about to let go of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// Both arms up, and down into the floor.
    Slam,
    /// Arms flung wide, the head back.
    Spread,
    /// A knee and a hand on the ground.
    Kneel,
    /// The shoulder down, and through.
    Charge,
    /// An arm across, and gone behind it.
    Veil,
}

/// The one great thing a calling can do. It fills by fighting well, and is spent at once.
pub struct Art {
    pub name: &'static str,
    pub about: &'static str,
    /// Said over it when it is let go.
    pub cry: &'static str,
    pub element: Element,
    pub gesture: Gesture,
    /// What comes of it, one after another.
    pub works: &'static [Work],
}

pub struct Calling {
    pub name: &'static str,
    pub about: &'static str,
    pub perks: Perks,
    pub arms: [Weapon; 2],
    /// What the other hand holds.
    pub off: What,
    /// Whose old things they come in: two pieces of it, in no state to be proud of.
    pub suit: Suit,
    pub spells: &'static [Spell],
    pub branch: Branch,
    pub art: Art,
}

const SHIELD: What = What::Worn(Slot::Shield);

pub static CALLINGS: [Calling; 12] = [
    Calling {
        name: "BULWARK", about: "SWORD, MACE AND SHIELD. STANDS THERE. THAT IS THE TRICK OF IT.",
        perks: &[(Life, 12), (Guard, 15)], arms: [Weapon::Sword, Weapon::Mace], off: SHIELD, suit: Suit::Watch, spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Steel,
        art: Art {
            name: "THE DOOR IS SHUT", about: "EVERYTHING NEAR IS THROWN BACK AND COMES FOR YOU ALONE, THROUGH A THICK WARD.", cry: "THE DOOR IS SHUT.", element: Element::None, gesture: Gesture::Slam,
            works: &[Work::Nova { harm: 20.0, radius: 6.0, shove: 2.4 }, Work::Ward(70.0), Work::Taunt { reach: 14.0, secs: 8.0 }],
        },
    },
    Calling {
        name: "KNAVE", about: "TWO BLADES AND A BOW. NOT WHERE THE BLOW LANDS.",
        perks: &[(Clean, 25), (Backstab, 15)], arms: [Weapon::Dagger, Weapon::Bow], off: What::Arm(Weapon::Shortsword), suit: Suit::Ratcatcher, spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Shadow,
        art: Art {
            name: "ELSEWHERE", about: "A FAN OF KNIVES, AND YOU ARE GONE. FOR A FEW SECONDS NOTHING SEES YOU AND EVERYTHING FEELS YOU.", cry: "NOT HERE.", element: Element::Blood, gesture: Gesture::Veil,
            works: &[Work::Bolt { harm: 13.0, count: 9, speed: 26.0, blast: 0.0, pierce: true }, Work::Blink(5.0), Work::Unseen(4.0), Work::Fury { might: 60.0, secs: 6.0 }],
        },
    },
    Calling {
        name: "MAGUS", about: "STAFF, DAGGER AND THE BOOK OF FROST. READS WHILE WALKING.",
        perks: &[(Life, -6), (Spirit, 8), (Sip, 1)], arms: [Weapon::Staff, Weapon::Dagger], off: What::Held(Held::Book), suit: Suit::Quiet, spells: &[Spell::EMBER, Spell::MEND, Spell::FROST], branch: Branch::Lore,
        art: Art {
            name: "THE WHOLE PAGE", about: "COLD GOES FROM ONE TO THE NEXT TO THE NEXT, AND THE FLOOR FREEZES WHERE YOU LOOK.", cry: "READ ALOUD.", element: Element::Frost, gesture: Gesture::Spread,
            works: &[Work::Chain { harm: 30.0, leaps: 9 }, Work::Field { harm: 7.0, radius: 4.5, secs: 7.0 }],
        },
    },
    Calling {
        name: "RINGER", about: "HAND BELL, SPEAR AND THE KNELL. SOMEONE HAS TO RING IT.",
        perks: &[(Life, 4), (Spirit, 3), (Coda, 1)], arms: [Weapon::Handbell, Weapon::Spear], off: SHIELD, suit: Suit::Bellfounder, spells: &[Spell::KNELL, Spell::MEND], branch: Branch::Bell,
        art: Art {
            name: "THE HOUR", about: "ONE NOTE THAT FILLS THE ROOM. EVERYTHING IN IT IS TOLLED, AND TIME GOES SLOWLY AFTER.", cry: "THE HOUR.", element: Element::Toll, gesture: Gesture::Slam,
            works: &[Work::Nova { harm: 26.0, radius: 11.0, shove: 1.0 }, Work::Slow { share: 0.40, secs: 6.0 }],
        },
    },
    Calling {
        name: "SEXTON", about: "SCYTHE AND A STEADY HAND. HAS BURIED EVERYONE THEY KNOW.",
        perks: &[(Feast, 3), (Execute, 10)], arms: [Weapon::Scythe, Weapon::Dagger], off: What::Held(Held::Relic), suit: Suit::Gravewarden, spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Shadow,
        art: Art {
            name: "GOOD NIGHT", about: "ONE ROUND OF THE SCYTHE, THROUGH EVERYTHING. WHAT IT TAKES FROM THEM IS YOURS.", cry: "GOOD NIGHT.", element: Element::Blood, gesture: Gesture::Spread,
            works: &[Work::Nova { harm: 44.0, radius: 5.0, shove: 0.4 }, Work::Heal(0.30)],
        },
    },
    Calling {
        name: "LAMPLIGHTER", about: "CHAIN LANTERN AND A FOLDED WARD. STILL DOES THE ROUNDS.",
        perks: &[(Oil, 60), (Burn, 2)], arms: [Weapon::Lantern, Weapon::Sword], off: What::Held(Held::Buckler), suit: Suit::Kilnborn, spells: &[Spell::EMBER, Spell::WARD, Spell::MEND], branch: Branch::Lore,
        art: Art {
            name: "ALL THE LAMPS", about: "EVERY LAMP YOU EVER LIT, AT ONCE. IT BURNS WHAT IS AHEAD, AND THE FLOOR UNDER IT.", cry: "ALL THE LAMPS.", element: Element::Fire, gesture: Gesture::Spread,
            works: &[Work::Cone { harm: 30.0, reach: 10.0, arc: 62.0 }, Work::Field { harm: 7.0, radius: 4.5, secs: 8.0 }],
        },
    },
    Calling {
        name: "BUTCHER", about: "AN AXE, A MAUL, AN APRON. SHUT ON SUNDAYS. IT IS NOT SUNDAY.",
        perks: &[(Life, 16), (Heavy, 12), (Spirit, -3)], arms: [Weapon::Axe, Weapon::Maul], off: What::Held(Held::Torch), suit: Suit::Butcher, spells: &[Spell::EMBER], branch: Branch::Red,
        art: Art {
            name: "THROUGH", about: "YOU GO THROUGH THEM. ALL OF THEM, IN A STRAIGHT LINE. THEN YOU TURN ROUND.", cry: "THROUGH!", element: Element::Blood, gesture: Gesture::Charge,
            works: &[Work::Rush { harm: 34.0, reach: 9.0, wide: 1.5 }, Work::Fury { might: 40.0, secs: 8.0 }],
        },
    },
    Calling {
        name: "PENITENT", about: "FLAIL AND RELIC. IT WAS THEIR FAULT. THEY WILL TELL YOU ABOUT IT.",
        perks: &[(Might, 8), (Leech, 1), (Life, 4)], arms: [Weapon::Flail, Weapon::Rapier], off: What::Held(Held::Relic), suit: Suit::Redhand, spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Red,
        art: Art {
            name: "MY FAULT", about: "A FIFTH OF YOUR LIFE, GIVEN. FAR MORE THAN THAT, TAKEN FROM ALL AROUND.", cry: "MY FAULT.", element: Element::Blood, gesture: Gesture::Kneel,
            works: &[Work::Pay(0.20), Work::Nova { harm: 58.0, radius: 7.0, shove: 1.6 }],
        },
    },
    Calling {
        name: "MIDWIFE", about: "SHORT SWORD, STAFF AND WARM HANDS. WAS THERE AT THE START OF MOST OF THEM.",
        perks: &[(Tonic, 25), (Mending, 3), (Warmhand, 20)], arms: [Weapon::Shortsword, Weapon::Staff], off: What::Held(Held::Buckler), suit: Suit::Saint, spells: &[Spell::MEND, Spell::EMBER], branch: Branch::Kin,
        art: Art {
            name: "BREATHE", about: "THE FALLEN GET UP. EVERYONE NEAR IS HALF MENDED AT ONCE, AND GOES ON MENDING.", cry: "BREATHE. AND AGAIN.", element: Element::Light, gesture: Gesture::Kneel,
            works: &[Work::Raise(16.0), Work::Share(0.45), Work::Balm(0.30), Work::Nova { harm: 12.0, radius: 6.0, shove: 2.0 }],
        },
    },
    Calling {
        name: "WARRENER", about: "CROSSBOW, HATCHET AND PATIENCE. KNOWS WHERE THEY WILL COME OUT.",
        perks: &[(Stride, 5), (Bleed, 2), (Find, 1)], arms: [Weapon::Crossbow, Weapon::Axe], off: What::Held(Held::Buckler), suit: Suit::Stag, spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Shadow,
        art: Art {
            name: "OPEN SEASON", about: "EVERY BOLT YOU HAVE, AND EVERYTHING THEY HIT IS TOO SLOW TO SEE THE NEXT.", cry: "OUT YOU COME.", element: Element::None, gesture: Gesture::Charge,
            works: &[Work::Slow { share: 0.45, secs: 6.0 }, Work::Bolt { harm: 15.0, count: 13, speed: 30.0, blast: 0.0, pierce: true }],
        },
    },
    Calling {
        name: "TOLLMAN", about: "RAPIER, HOOKS AND A COIN WITH TWO HEADS. SOMEBODY HAS TO PAY.",
        perks: &[(Gold, 40), (Riposte, 15), (Life, -4)], arms: [Weapon::Rapier, Weapon::Hooks], off: What::Arm(Weapon::Dagger), suit: Suit::Hanged, spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Wick,
        art: Art {
            name: "HEADS", about: "THE COIN GOES UP. IT MAY BE RUIN, A KNIFE, A FRIEND OR A SECOND LIFE. IT IS NEVER NOTHING.", cry: "CALL IT.", element: Element::Light, gesture: Gesture::Veil,
            works: &[Work::Chance(&[
                Work::Nova { harm: 70.0, radius: 9.0, shove: 1.0 },
                Work::Heal(1.0),
                Work::Fury { might: 120.0, secs: 9.0 },
                Work::Friend { secs: 40.0 },
                Work::Chain { harm: 55.0, leaps: 8 },
            ])],
        },
    },
    Calling {
        name: "BEEKEEPER", about: "HALBERD, SMOKE AND A HIVE THAT CAME DOWN WITH THEM. THE BEES ARE FINE. THE BEES ARE TOO FINE.",
        perks: &[(Thorns, 25), (Spirit, 4), (Burn, 1)], arms: [Weapon::Halberd, Weapon::Lantern], off: What::Held(Held::Torch), suit: Suit::Mourner, spells: &[Spell::EMBER, Spell::MEND], branch: Branch::Wick,
        art: Art {
            name: "TELL THE BEES", about: "THE HIVE OPENS. A SWARM WHERE YOU LOOK, AND ONE THAT STAYS WITH YOU.", cry: "TELL THE BEES.", element: Element::Light, gesture: Gesture::Spread,
            works: &[Work::Field { harm: 9.0, radius: 4.0, secs: 8.0 }, Work::Friend { secs: 25.0 }, Work::Ward(25.0)],
        },
    },
];
