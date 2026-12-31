//! Suits: what those who went down before had on, piece by piece. Each says what it is made
//! of, how much it weighs, how every piece of it is shaped, and what enough of it together does.

use super::{
    gear::Slot,
    perks::{Perk::{self, *}, Perks},
};
use serde::{Deserialize, Serialize};

/// How heavy one piece is to have on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Light,
    Middling,
    Heavy,
}

impl Weight {
    pub fn name(self) -> &'static str {
        match self {
            Weight::Light => "LIGHT",
            Weight::Middling => "MIDDLING",
            Weight::Heavy => "HEAVY",
        }
    }

    /// What one piece adds to [`Burden`].
    pub fn stones(self) -> u8 {
        match self {
            Weight::Light => 1,
            Weight::Middling => 2,
            Weight::Heavy => 3,
        }
    }

    /// What every piece of this weight does, whichever place it is for.
    pub fn perks(self) -> Perks {
        match self {
            Weight::Light => &[(Nimble, 2)],
            Weight::Middling => &[(Ease, 1)],
            Weight::Heavy => &[(Armour, 1)],
        }
    }
}

/// How heavily somebody is dressed, all of it together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Burden {
    /// Up to ten stones.
    Quick,
    /// From eleven.
    Steady,
    /// From twenty.
    Ironclad,
}

impl Burden {
    pub const ALL: [Burden; 3] = [Burden::Quick, Burden::Steady, Burden::Ironclad];
    /// The most that can be had on: nine places, all of them heavy.
    pub const MOST: u8 = 27;
    const STEADY_FROM: u8 = 11;
    const IRONCLAD_FROM: u8 = 20;

    pub fn of(stones: u8) -> Self {
        match stones {
            Self::IRONCLAD_FROM.. => Burden::Ironclad,
            Self::STEADY_FROM.. => Burden::Steady,
            _ => Burden::Quick,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Burden::Quick => "QUICK",
            Burden::Steady => "STEADY",
            Burden::Ironclad => "IRONCLAD",
        }
    }

    pub fn perks(self) -> Perks {
        match self {
            Burden::Quick => &[(Stride, 5), (Nimble, 10)],
            Burden::Steady => &[(Ease, 6), (Lungs, 10)],
            Burden::Ironclad => &[(Armour, 8), (Bulwark, 15), (Shake, 10), (Stride, -5), (Nimble, -15)],
        }
    }
}

/// A colour, and how filthy it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dye {
    pub hex: u32,
    pub filth: f32,
}

const fn dye(hex: u32, filth: f32) -> Dye {
    Dye { hex, filth }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Helm { Kettle, Slit, Brim, Fishjaw, Cage, Antlers, Horned, Hood, Halo, Noose, Crown, HornedSkull, Sack, Crow, Bell, Winged, Rag, Pot }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mask { Jaw, Grille, Beak, Dial, Skull, Veil, Porcelain, Stitched, Lamps }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shoulders { Lames, Slabs, Capelet, Scales, Cogs, Fur, Cracked, Candles, Splinters, Coils, Spikes, Skulls, Hooks, Feathers, Bells, Wings, Rags, Planks }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chest { Tabard, Cuirass, Longcoat, Scales, Clockwork, Furs, Cracked, Robe, Bound, Spiked, Ribs, Apron, Sacking, Planks }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cloak { Half, Torn, Weed, Fur, Long, Train, Chains, Feathers }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gloves { Plate, Claws, Wraps, Fur, Bones }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Belt { Pouches, Keys, Tails, Shells, Cogs, Skulls, Embers, Candles, Rope, Chains, Hooks, Bells }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Legs { Mail, Tassets, Trousers, Fur, Skirts, Bones, Spiked }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boots { Sabatons, High, Fur, Wraps, Bones, Spiked }

/// How each piece of a suit is shaped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shapes {
    pub helm: Helm,
    pub mask: Mask,
    pub shoulders: Shoulders,
    pub chest: Chest,
    pub cloak: Cloak,
    pub gloves: Gloves,
    pub belt: Belt,
    pub legs: Legs,
    pub boots: Boots,
}

/// What a suit does once this many pieces of it are on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Together {
    pub pieces: u8,
    pub perks: Perks,
}

const fn at(pieces: u8, perks: Perks) -> Together {
    Together { pieces, perks }
}

pub struct SuitFacts {
    pub name: &'static str,
    pub about: &'static str,
    pub weight: Weight,
    /// The first region it is found in, and the last.
    pub from: u8,
    pub until: u8,
    /// What is hard in it, what is soft, and what its edges are picked out in.
    pub metal: Dye,
    pub cloth: Dye,
    pub edge: Dye,
    /// What burns in it, if anything does.
    pub glow: Option<u32>,
    pub shapes: Shapes,
    /// What its pieces are called, by [`PLACES`].
    pub pieces: [&'static str; PLACES.len()],
    pub together: [Together; 3],
}

/// Where a piece of a suit can go.
pub const PLACES: [Slot; 9] = [Slot::Cap, Slot::Mask, Slot::Shoulders, Slot::Coat, Slot::Cloak, Slot::Gloves, Slot::Belt, Slot::Legs, Slot::Boots];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Suit {
    Watch,
    Gravewarden,
    Ratcatcher,
    Drowned,
    Clockman,
    Stag,
    Kilnborn,
    Mourner,
    Saint,
    Hanged,
    Quiet,
    Ossuary,
    Butcher,
    Crowfather,
    Bellfounder,
    Redhand,
    Beggar,
    Scrap,
}

impl Suit {
    pub const ALL: [Suit; 18] = [
        Suit::Watch, Suit::Gravewarden, Suit::Ratcatcher, Suit::Drowned, Suit::Clockman, Suit::Stag, Suit::Kilnborn, Suit::Mourner, Suit::Saint, Suit::Hanged, Suit::Quiet, Suit::Ossuary, Suit::Butcher,
        Suit::Crowfather, Suit::Bellfounder, Suit::Redhand, Suit::Beggar, Suit::Scrap,
    ];

    pub fn facts(self) -> &'static SuitFacts {
        &SUITS[self as usize]
    }

    /// What the piece for this place is called.
    pub fn piece(self, slot: Slot) -> &'static str {
        PLACES.iter().position(|p| *p == slot).map_or("", |i| self.facts().pieces[i])
    }
}

/// What a piece for this place is worth by itself, whoever's it was, with so much of it left.
pub fn worth(slot: Slot, weight: Weight, tier: i32, share: f32) -> Vec<(Perk, i32)> {
    let mut all: Vec<(Perk, i32)> = slot.worth(tier).into_iter().map(|(p, n)| (p, (n as f32 * share).round() as i32)).filter(|(_, n)| *n > 0).collect();
    all.extend_from_slice(weight.perks());
    all
}

/// As far down as there is a down.
const EVER_AFTER: u8 = u8::MAX;
/// Rubbish is left lying near the top. Nobody carried it any further.
const SOON_ENOUGH: u8 = 3;

pub static SUITS: [SuitFacts; 18] = [
    SuitFacts {
        name: "TOWN WATCH", about: "FORTY OF THEM WENT DOWN TOGETHER, IN STEP. THE STEP STILL COMES UP THE STAIR SOME NIGHTS.",
        weight: Weight::Middling, from: 1, until: EVER_AFTER, metal: dye(0x6a_6e_76, 0.34), cloth: dye(0x2c_44_66, 0.36), edge: dye(0xb0_8a_44, 0.20), glow: None,
        shapes: Shapes { helm: Helm::Kettle, mask: Mask::Jaw, shoulders: Shoulders::Lames, chest: Chest::Tabard, cloak: Cloak::Half, gloves: Gloves::Plate, belt: Belt::Pouches, legs: Legs::Mail, boots: Boots::High },
        pieces: ["WATCH KETTLE", "WATCH BEVOR", "WATCH LAMES", "WATCH TABARD", "WATCH HALF-CAPE", "WATCH GAUNTLETS", "WATCH BELT", "WATCH MAIL", "WATCH MARCHERS"],
        together: [at(2, &[(Life, 12)]), at(4, &[(Guard, 8), (Vigil, 12)]), at(7, &[(Kin, 20), (Shelter, 12), (Life, 20)])],
    },
    SuitFacts {
        name: "GRAVEWARDEN", about: "THEY KEPT THE GATE OF THE YARD, AND FACED IN.",
        weight: Weight::Heavy, from: 1, until: EVER_AFTER, metal: dye(0x4a_4e_54, 0.42), cloth: dye(0x24_24_2a, 0.40), edge: dye(0x86_8a_8c, 0.30), glow: Some(0x8c_c8_e8),
        shapes: Shapes { helm: Helm::Slit, mask: Mask::Grille, shoulders: Shoulders::Slabs, chest: Chest::Cuirass, cloak: Cloak::Torn, gloves: Gloves::Plate, belt: Belt::Keys, legs: Legs::Tassets, boots: Boots::Sabatons },
        pieces: ["GRAVEWARDEN'S HELM", "GRAVEWARDEN'S GRILLE", "HEADSTONES", "GRAVEWARDEN'S PLATE", "GRAVEWARDEN'S SHROUD", "GRAVEWARDEN'S HANDS", "KEYS TO THE YARD", "GRAVEWARDEN'S TASSETS", "GRAVEWARDEN'S SABATONS"],
        together: [at(2, &[(Armour, 5)]), at(4, &[(Bulwark, 25), (Guard, 8)]), at(7, &[(Marrow, 12), (Shake, 25)])],
    },
    SuitFacts {
        name: "RATCATCHER", about: "PAID BY THE TAIL. TOWARD THE END HE WAS PAID A GREAT DEAL.",
        weight: Weight::Light, from: 1, until: EVER_AFTER, metal: dye(0x5c_4c_34, 0.42), cloth: dye(0x36_2a_1e, 0.46), edge: dye(0x8c_74_4c, 0.36), glow: Some(0x9c_c0_4c),
        shapes: Shapes { helm: Helm::Brim, mask: Mask::Beak, shoulders: Shoulders::Capelet, chest: Chest::Longcoat, cloak: Cloak::Torn, gloves: Gloves::Wraps, belt: Belt::Tails, legs: Legs::Trousers, boots: Boots::High },
        pieces: ["RATCATCHER'S HAT", "RATCATCHER'S BEAK", "RATCATCHER'S CAPELET", "RATCATCHER'S LONGCOAT", "RATCATCHER'S SACKCLOTH", "RATCATCHER'S WRAPS", "NINE TAILS", "RATCATCHER'S BREECHES", "RATCATCHER'S WADERS"],
        together: [at(2, &[(Backstab, 20)]), at(4, &[(Softfoot, 1), (Gold, 25)]), at(7, &[(Bleed, 4), (Backstab, 35), (CleanAir, 1)])],
    },
    SuitFacts {
        name: "DROWNED GUARD", about: "IT HAS BEEN DOWN THERE SO LONG THAT THINGS HAVE MOVED IN.",
        weight: Weight::Middling, from: 2, until: EVER_AFTER, metal: dye(0x2c_54_50, 0.36), cloth: dye(0x1e_30_2a, 0.44), edge: dye(0x9c_b0_98, 0.30), glow: Some(0x58_d8_c0),
        shapes: Shapes { helm: Helm::Fishjaw, mask: Mask::Grille, shoulders: Shoulders::Scales, chest: Chest::Scales, cloak: Cloak::Weed, gloves: Gloves::Claws, belt: Belt::Shells, legs: Legs::Mail, boots: Boots::High },
        pieces: ["DROWNED JAWS", "DROWNED GILLS", "DROWNED FINS", "DROWNED SCALE", "DROWNED WEED", "DROWNED CLAWS", "DROWNED SHELLS", "DROWNED GREAVES", "DROWNED TREADERS"],
        together: [at(2, &[(Mending, 4)]), at(4, &[(Chill, 3), (Life, 15)]), at(7, &[(Undertow, 1), (Chill, 3), (Leech, 2)])],
    },
    SuitFacts {
        name: "CLOCKMAN", about: "HE WOUND THEM ALL, EVERY NIGHT, UNTIL ONE OF THEM WOUND HIM.",
        weight: Weight::Middling, from: 3, until: EVER_AFTER, metal: dye(0x94_6a_2c, 0.26), cloth: dye(0x34_24_20, 0.36), edge: dye(0xd4_a8_54, 0.10), glow: Some(0xff_b8_50),
        shapes: Shapes { helm: Helm::Cage, mask: Mask::Dial, shoulders: Shoulders::Cogs, chest: Chest::Clockwork, cloak: Cloak::Half, gloves: Gloves::Plate, belt: Belt::Cogs, legs: Legs::Tassets, boots: Boots::Sabatons },
        pieces: ["CLOCKMAN'S CAGE", "CLOCKMAN'S FACE", "CLOCKMAN'S WHEELS", "CLOCKMAN'S WORKS", "CLOCKMAN'S PENNANT", "CLOCKMAN'S HANDS", "CLOCKMAN'S TRAIN", "CLOCKMAN'S PLATES", "CLOCKMAN'S TREAD"],
        together: [at(2, &[(Haste, 5)]), at(4, &[(Parry, 20), (Quicktongue, 12)]), at(7, &[(Ninth, 1), (Haste, 10)])],
    },
    SuitFacts {
        name: "HOLLOW STAG", about: "SHE DID NOT HUNT IT. IT CAME TO HER DOOR AND LAY DOWN.",
        weight: Weight::Middling, from: 4, until: EVER_AFTER, metal: dye(0x9c_8c_6c, 0.40), cloth: dye(0x40_2e_20, 0.46), edge: dye(0xc8_b8_90, 0.34), glow: Some(0xb8_e0_70),
        shapes: Shapes { helm: Helm::Antlers, mask: Mask::Skull, shoulders: Shoulders::Fur, chest: Chest::Furs, cloak: Cloak::Fur, gloves: Gloves::Fur, belt: Belt::Skulls, legs: Legs::Fur, boots: Boots::Fur },
        pieces: ["STAG'S ANTLERS", "STAG'S SKULL", "STAG'S MANE", "STAG'S HIDE", "STAG'S PELT", "STAG'S FOREPAWS", "STAG'S TROPHIES", "STAG'S HAUNCHES", "STAG'S HOOVES"],
        together: [at(2, &[(Stride, 6)]), at(4, &[(Backstab, 25), (Breath, 20)]), at(7, &[(Feast, 6), (Execute, 25), (Lungs, 20)])],
    },
    SuitFacts {
        name: "KILNBORN", about: "IT WAS TAKEN OUT OF THE FIRE. NOBODY HAS TOLD IT.",
        weight: Weight::Heavy, from: 5, until: EVER_AFTER, metal: dye(0x22_1c_1c, 0.30), cloth: dye(0x3a_1c_12, 0.40), edge: dye(0x6a_38_22, 0.30), glow: Some(0xff_60_14),
        shapes: Shapes { helm: Helm::Horned, mask: Mask::Lamps, shoulders: Shoulders::Cracked, chest: Chest::Cracked, cloak: Cloak::Torn, gloves: Gloves::Claws, belt: Belt::Embers, legs: Legs::Tassets, boots: Boots::Spiked },
        pieces: ["KILNBORN HORNS", "KILNBORN EYES", "KILNBORN CRUST", "KILNBORN PLATE", "KILNBORN ASHCLOTH", "KILNBORN CLAWS", "KILNBORN COALS", "KILNBORN SLAG", "KILNBORN STAMPERS"],
        together: [at(2, &[(Burn, 2)]), at(4, &[(Thorns, 80), (Armour, 5)]), at(7, &[(Pyre, 1), (Burn, 4), (Wildfire, 1)])],
    },
    SuitFacts {
        name: "MOURNER", about: "PAID TO WEEP. SHE WENT ON AFTER THE MONEY STOPPED.",
        weight: Weight::Light, from: 2, until: EVER_AFTER, metal: dye(0x3c_36_40, 0.26), cloth: dye(0x14_12_18, 0.24), edge: dye(0x70_60_7c, 0.24), glow: Some(0xff_c0_60),
        shapes: Shapes { helm: Helm::Hood, mask: Mask::Veil, shoulders: Shoulders::Candles, chest: Chest::Robe, cloak: Cloak::Train, gloves: Gloves::Wraps, belt: Belt::Candles, legs: Legs::Skirts, boots: Boots::Wraps },
        pieces: ["MOURNER'S HOOD", "MOURNER'S VEIL", "MOURNER'S CANDLES", "MOURNER'S GOWN", "MOURNER'S TRAIN", "MOURNER'S GLOVES", "MOURNER'S WAX", "MOURNER'S SKIRTS", "MOURNER'S SLIPPERS"],
        together: [at(2, &[(Spirit, 6)]), at(4, &[(Lore, 15), (Thrift, 10)]), at(7, &[(Twin, 1), (Lore, 20)])],
    },
    SuitFacts {
        name: "SALT SAINT", about: "THEY PRAYED AT IT FOR AN AGE. IT NEVER ONCE SAID IT WAS NOT LISTENING.",
        weight: Weight::Middling, from: 7, until: EVER_AFTER, metal: dye(0xb8_b8_b0, 0.24), cloth: dye(0xa0_9c_90, 0.30), edge: dye(0xd0_a8_50, 0.10), glow: Some(0xf4_ec_c0),
        shapes: Shapes { helm: Helm::Halo, mask: Mask::Porcelain, shoulders: Shoulders::Splinters, chest: Chest::Robe, cloak: Cloak::Long, gloves: Gloves::Plate, belt: Belt::Candles, legs: Legs::Skirts, boots: Boots::Sabatons },
        pieces: ["SAINT'S HALO", "SAINT'S FACE", "SAINT'S SPLINTERS", "SAINT'S VESTMENT", "SAINT'S MANTLE", "SAINT'S HANDS", "SAINT'S OFFERINGS", "SAINT'S HEM", "SAINT'S TREAD"],
        together: [at(2, &[(Mending, 6)]), at(4, &[(Spirit, 12), (Tonic, 30)]), at(7, &[(Halo, 1), (SecondWind, 1), (Beacon, 12)])],
    },
    SuitFacts {
        name: "HANGED MAN", about: "CUT DOWN NINE TIMES. HE KEPT ALL THE ROPES.",
        weight: Weight::Light, from: 8, until: EVER_AFTER, metal: dye(0x5c_54_48, 0.40), cloth: dye(0x6c_58_3a, 0.44), edge: dye(0x9c_84_58, 0.40), glow: None,
        shapes: Shapes { helm: Helm::Noose, mask: Mask::Stitched, shoulders: Shoulders::Coils, chest: Chest::Bound, cloak: Cloak::Torn, gloves: Gloves::Wraps, belt: Belt::Rope, legs: Legs::Trousers, boots: Boots::Wraps },
        pieces: ["HANGED MAN'S COLLAR", "HANGED MAN'S SMILE", "HANGED MAN'S COILS", "HANGED MAN'S BINDINGS", "HANGED MAN'S SHEET", "HANGED MAN'S WRAPS", "HANGED MAN'S KNOTS", "HANGED MAN'S RAGS", "HANGED MAN'S TOES"],
        together: [at(2, &[(Nimble, 15)]), at(4, &[(Unheld, 1), (Clean, 20)]), at(7, &[(Longshadow, 1), (Flow, 1), (Nimble, 20)])],
    },
    SuitFacts {
        name: "THE QUIET", about: "THERE WAS NOTHING IN IT WHEN IT KNELT, AND NOTHING IN IT WHEN IT STOOD UP.",
        weight: Weight::Heavy, from: 9, until: EVER_AFTER, metal: dye(0x12_12_18, 0.14), cloth: dye(0x0c_0a_12, 0.14), edge: dye(0x4c_44_60, 0.12), glow: Some(0xa8_70_ff),
        shapes: Shapes { helm: Helm::Crown, mask: Mask::Lamps, shoulders: Shoulders::Spikes, chest: Chest::Spiked, cloak: Cloak::Long, gloves: Gloves::Claws, belt: Belt::Chains, legs: Legs::Spiked, boots: Boots::Spiked },
        pieces: ["QUIET CROWN", "QUIET FACE", "QUIET SPIRES", "QUIET PLATE", "QUIET MANTLE", "QUIET CLAWS", "QUIET CHAINS", "QUIET GREAVES", "QUIET SPURS"],
        together: [at(2, &[(Might, 8)]), at(4, &[(Execute, 30), (Softfoot, 1)]), at(7, &[(Reaper, 1), (Might, 18), (Heavy, 25)])],
    },
    SuitFacts {
        name: "OSSUARY", about: "ELEVEN PEOPLE. ALL OF THEM AGREED.",
        weight: Weight::Heavy, from: 3, until: EVER_AFTER, metal: dye(0xa8_98_78, 0.44), cloth: dye(0x2c_20_1a, 0.44), edge: dye(0xcc_c0_a0, 0.36), glow: Some(0x70_e8_90),
        shapes: Shapes { helm: Helm::HornedSkull, mask: Mask::Skull, shoulders: Shoulders::Skulls, chest: Chest::Ribs, cloak: Cloak::Torn, gloves: Gloves::Bones, belt: Belt::Skulls, legs: Legs::Bones, boots: Boots::Bones },
        pieces: ["OSSUARY CROWN", "OSSUARY GRIN", "OSSUARY WITNESSES", "OSSUARY CAGE", "OSSUARY WINDING-SHEET", "OSSUARY FINGERS", "OSSUARY HEADS", "OSSUARY SHANKS", "OSSUARY TOES"],
        together: [at(2, &[(Feast, 4)]), at(4, &[(Marrow, 8), (Life, 20)]), at(7, &[(Leech, 3), (Marrow, 10), (Feast, 5)])],
    },
    SuitFacts {
        name: "BUTCHER", about: "THE MEAT CAME TO HIM. HE ONLY EVER ASKED IT TO WAIT ITS TURN.",
        weight: Weight::Middling, from: 6, until: EVER_AFTER, metal: dye(0x5a_54_50, 0.44), cloth: dye(0x5c_30_26, 0.50), edge: dye(0x8c_80_74, 0.36), glow: None,
        shapes: Shapes { helm: Helm::Sack, mask: Mask::Stitched, shoulders: Shoulders::Hooks, chest: Chest::Apron, cloak: Cloak::Chains, gloves: Gloves::Wraps, belt: Belt::Hooks, legs: Legs::Trousers, boots: Boots::High },
        pieces: ["BUTCHER'S SACK", "BUTCHER'S STITCHES", "BUTCHER'S HOOKS", "BUTCHER'S APRON", "BUTCHER'S CHAINS", "BUTCHER'S SLEEVES", "BUTCHER'S TOOLS", "BUTCHER'S LEATHERS", "BUTCHER'S CLOGS"],
        together: [at(2, &[(Bleed, 2)]), at(4, &[(Execute, 25), (Heavy, 15)]), at(7, &[(Thirst, 3), (Bleed, 5), (Spite, 15)])],
    },
    SuitFacts {
        name: "CROWFATHER", about: "THEY BROUGHT HIM THINGS. SHINY ONES FIRST, THEN USEFUL ONES, THEN THESE.",
        weight: Weight::Light, from: 4, until: EVER_AFTER, metal: dye(0x28_28_30, 0.22), cloth: dye(0x18_18_20, 0.22), edge: dye(0x54_5c_78, 0.18), glow: Some(0xe8_48_30),
        shapes: Shapes { helm: Helm::Crow, mask: Mask::Beak, shoulders: Shoulders::Feathers, chest: Chest::Longcoat, cloak: Cloak::Feathers, gloves: Gloves::Claws, belt: Belt::Keys, legs: Legs::Trousers, boots: Boots::Fur },
        pieces: ["CROWFATHER'S HEAD", "CROWFATHER'S BEAK", "CROWFATHER'S MANTLE", "CROWFATHER'S BREAST", "CROWFATHER'S WINGS", "CROWFATHER'S TALONS", "CROWFATHER'S GIFTS", "CROWFATHER'S BREECHES", "CROWFATHER'S PERCHES"],
        together: [at(2, &[(Riposte, 20)]), at(4, &[(Clean, 20), (Haste, 6)]), at(7, &[(Burst, 1), (Rhythm, 1), (Riposte, 40)])],
    },
    SuitFacts {
        name: "BELLFOUNDER", about: "WHAT WAS LEFT IN THE LADLE AFTER THE NINTH. HE WOULD NOT SEE IT WASTED.",
        weight: Weight::Heavy, from: 5, until: EVER_AFTER, metal: dye(0x7c_58_2a, 0.30), cloth: dye(0x2c_2a_1e, 0.40), edge: dye(0xcc_9c_48, 0.12), glow: Some(0xff_c8_58),
        shapes: Shapes { helm: Helm::Bell, mask: Mask::Grille, shoulders: Shoulders::Bells, chest: Chest::Cuirass, cloak: Cloak::Chains, gloves: Gloves::Plate, belt: Belt::Bells, legs: Legs::Tassets, boots: Boots::Sabatons },
        pieces: ["FOUNDER'S BELL", "FOUNDER'S LOUVRES", "FOUNDER'S PEAL", "FOUNDER'S BRONZE", "FOUNDER'S PULLS", "FOUNDER'S MITTS", "FOUNDER'S CHIMES", "FOUNDER'S APRON-PLATES", "FOUNDER'S FEET"],
        together: [at(2, &[(Shake, 15)]), at(4, &[(Toll, 3), (Guard, 8)]), at(7, &[(Knellborn, 1), (Toll, 4), (Echo, 1)])],
    },
    SuitFacts {
        name: "REDHAND", about: "ONCE A YEAR SOMEBODY HAS TO. THEY DREW LOTS. IT WAS ALWAYS THE SAME LOT.",
        weight: Weight::Heavy, from: 7, until: EVER_AFTER, metal: dye(0x5c_16_16, 0.24), cloth: dye(0x6c_10_10, 0.24), edge: dye(0xb8_80_34, 0.14), glow: Some(0xff_30_20),
        shapes: Shapes { helm: Helm::Winged, mask: Mask::Jaw, shoulders: Shoulders::Wings, chest: Chest::Cuirass, cloak: Cloak::Long, gloves: Gloves::Plate, belt: Belt::Chains, legs: Legs::Tassets, boots: Boots::Sabatons },
        pieces: ["REDHAND'S WINGS", "REDHAND'S JAW", "REDHAND'S PINIONS", "REDHAND'S PLATE", "REDHAND'S CAPE", "RED RIGHT HAND", "REDHAND'S CHAINS", "REDHAND'S FAULDS", "REDHAND'S STRIDE"],
        together: [at(2, &[(Life, 15)]), at(4, &[(Wrath, 1), (Spite, 15)]), at(7, &[(Lastblood, 1), (Encore, 1), (Might, 12)])],
    },
    SuitFacts {
        name: "BEGGAR", about: "HE SAT BY THE WELL. EVERYBODY GAVE HIM SOMETHING, AND NOBODY GAVE HIM ANYTHING GOOD.",
        weight: Weight::Light, from: 1, until: SOON_ENOUGH, metal: dye(0x4a_3c_2c, 0.55), cloth: dye(0x4c_42_30, 0.60), edge: dye(0x6a_5a_40, 0.50), glow: None,
        shapes: Shapes { helm: Helm::Rag, mask: Mask::Stitched, shoulders: Shoulders::Rags, chest: Chest::Sacking, cloak: Cloak::Torn, gloves: Gloves::Wraps, belt: Belt::Rope, legs: Legs::Trousers, boots: Boots::Wraps },
        pieces: ["BEGGAR'S HEADCLOTH", "BEGGAR'S SCARF", "BEGGAR'S SHAWL", "BEGGAR'S SACK", "BEGGAR'S BLANKET", "BEGGAR'S BANDAGES", "BEGGAR'S STRING", "BEGGAR'S TROUSERS", "BEGGAR'S FOOTCLOTHS"],
        together: [at(2, &[(Gold, 20)]), at(4, &[(Find, 1), (Gold, 30)]), at(7, &[(Find, 2), (Softfoot, 1), (Lesson, 15)])],
    },
    SuitFacts {
        name: "SCRAP", about: "A POT, SOME OF A DOOR, AND A GREAT DEAL OF HOPE.",
        weight: Weight::Middling, from: 1, until: SOON_ENOUGH, metal: dye(0x5c_46_36, 0.58), cloth: dye(0x40_38_2e, 0.56), edge: dye(0x74_50_34, 0.50), glow: None,
        shapes: Shapes { helm: Helm::Pot, mask: Mask::Grille, shoulders: Shoulders::Planks, chest: Chest::Planks, cloak: Cloak::Torn, gloves: Gloves::Wraps, belt: Belt::Pouches, legs: Legs::Mail, boots: Boots::High },
        pieces: ["SOUP POT", "GRATE OFF A STOVE", "FENCE BOARDS", "HALF A DOOR", "CURTAIN", "OVEN MITTS", "TOOL BELT", "CHICKEN WIRE", "SOMEBODY'S BOOTS"],
        together: [at(2, &[(Life, 8)]), at(4, &[(Armour, 4), (Breath, 12)]), at(7, &[(Riposte, 40), (Armour, 6), (Lesson, 20)])],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_suit_says_all_there_is_to_know_of_it() {
        let mut names = Vec::new();
        for suit in Suit::ALL {
            let f = suit.facts();
            assert!((1..=9).contains(&f.from) && f.from <= f.until, "{}", f.name);
            assert!(f.together.windows(2).all(|w| w[0].pieces < w[1].pieces) && usize::from(f.together[2].pieces) <= PLACES.len());
            names.extend(PLACES.map(|p| suit.piece(p)));
        }
        let all = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all, "two pieces have one name");
    }

    #[test]
    fn a_whole_suit_is_as_heavy_as_it_says() {
        for (weight, burden) in [(Weight::Light, Burden::Quick), (Weight::Middling, Burden::Steady), (Weight::Heavy, Burden::Ironclad)] {
            assert_eq!(Burden::of(weight.stones() * PLACES.len() as u8), burden);
        }
        assert_eq!(Weight::Heavy.stones() * PLACES.len() as u8, Burden::MOST);
    }
}
