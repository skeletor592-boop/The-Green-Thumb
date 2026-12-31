//! What a delver looks like, as numbers small enough to send to friends: every knob of the
//! mirror, what it is called, and how far it goes.

use serde::{Deserialize, Serialize};

/// The pages of the mirror.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Body,
    Face,
    Eyes,
    Hair,
    Marks,
    Clothes,
}

impl Part {
    pub const ALL: [Part; 6] = [Part::Body, Part::Face, Part::Eyes, Part::Hair, Part::Marks, Part::Clothes];
    pub fn name(self) -> &'static str {
        ["BODY", "FACE", "EYES", "HAIR", "MARKS", "CLOTHES"][self as usize]
    }
}

/// How a knob is read: so much of something, one of these colours, or one of these kinds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    /// From nought to ten, five being most people.
    Much,
    Ink(&'static [(u32, &'static str)]),
    Kind(&'static [&'static str]),
}

impl Sort {
    pub fn many(self) -> u8 {
        match self {
            Sort::Much => 11,
            Sort::Ink(all) => all.len() as u8,
            Sort::Kind(all) => all.len() as u8,
        }
    }
}

pub const SKINS: &[(u32, &str)] = &[
    (0xb4_92_7e, "CHALK"), (0xa4_7e_68, "FAIR"), (0x90_74_60, "WHEAT"), (0x86_66_50, "SAND"), (0x74_5a_48, "CLAY"), (0x6e_4a_34, "COPPER"), (0x5c_40_30, "UMBER"), (0x46_2e_22, "PEAT"), (0x32_22_1a, "NIGHT"),
    (0x6e_70_6c, "DROWNED"), (0x7c_7a_60, "WAX"), (0x5e_5a_66, "ASH"),
];
pub const DYES: &[(u32, &str)] = &[
    (0x14_10_10, "BLACK"), (0x24_18_10, "PEAT"), (0x3a_2a_1c, "BROWN"), (0x5a_3c_22, "CHESTNUT"), (0x4a_22_14, "RUST"), (0x7a_34_18, "FOX"), (0x7a_5c_30, "STRAW"), (0x9c_86_5c, "FLAX"), (0x5c_5a_5a, "IRON"), (0x9a_98_94, "WHITE"),
    (0x1c_2c_4c, "INK"), (0x1e_40_34, "MOSS"), (0x4c_16_22, "WINE"), (0x3a_20_4c, "VIOLET"),
];
pub const IRISES: &[(u32, &str)] = &[
    (0x3c_4a_4c, "RAIN"), (0x38_26_18, "BROWN"), (0x34_40_2c, "MOSS"), (0x4a_40_2a, "HAZEL"), (0x2a_4a_74, "BLUE"), (0x74_7c_80, "GREY"), (0x8a_5a_18, "AMBER"), (0x74_18_18, "RED"), (0xb0_b0_ac, "MILK"), (0x50_2c_70, "VIOLET"),
];
pub const CLOTHS: &[(u32, &str)] = &[
    (0x38_30_2a, "MUD"), (0x28_32_38, "SLATE"), (0x2e_34_26, "MOSS"), (0x3a_28_30, "PLUM"), (0x20_1e_22, "SOOT"), (0x4c_1c_1c, "OXBLOOD"), (0x20_2c_4a, "NAVY"), (0x5a_4c_34, "SAND"), (0x5c_58_54, "PALE"), (0x50_38_18, "OCHRE"),
];
pub const SCARVES: &[(u32, &str)] = &[
    (0x8a_5a_1c, "AMBER"), (0x2c_66_78, "TEAL"), (0x5c_70_2c, "LEAF"), (0x86_2c_30, "RED"), (0x7a_74_68, "LINEN"), (0x5a_30_70, "VIOLET"), (0x2c_44_84, "BLUE"), (0x8a_44_58, "ROSE"), (0x1c_1a_1e, "BLACK"),
];
pub const PAINTS: &[(u32, &str)] = &[(0x10_0e_10, "BLACK"), (0x5a_10_12, "BLOOD"), (0x8a_86_7c, "CHALK"), (0x1c_38_58, "WOAD"), (0x7a_58_18, "OCHRE"), (0x24_48_2c, "GREEN")];

macro_rules! knobs {
    ($($name:ident, $part:ident, $words:literal, $sort:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Knob { $($name),* }
        impl Knob {
            pub const ALL: [Knob; KNOBS] = [$(Knob::$name),*];
            pub fn part(self) -> Part { match self { $(Knob::$name => Part::$part),* } }
            pub fn name(self) -> &'static str { match self { $(Knob::$name => $words),* } }
            pub fn sort(self) -> Sort { match self { $(Knob::$name => $sort),* } }
        }
    };
}

pub const KNOBS: usize = 34;
knobs! {
    Skin, Body, "SKIN", Sort::Ink(SKINS);
    Tall, Body, "HEIGHT", Sort::Much;
    Broad, Body, "SHOULDERS", Sort::Much;
    Stout, Body, "BUILD", Sort::Much;
    Age, Body, "YEARS", Sort::Much;
    Wide, Face, "WIDTH OF THE FACE", Sort::Much;
    Jaw, Face, "JAW", Sort::Much;
    Chin, Face, "CHIN", Sort::Much;
    Cheek, Face, "CHEEKBONES", Sort::Much;
    Nose, Face, "NOSE, HOW LONG", Sort::Much;
    NoseWide, Face, "NOSE, HOW WIDE", Sort::Much;
    Lips, Face, "LIPS", Sort::Much;
    Mouth, Face, "MOUTH", Sort::Much;
    Ears, Face, "EARS", Sort::Much;
    Iris, Eyes, "COLOUR", Sort::Ink(IRISES);
    EyeBig, Eyes, "SIZE", Sort::Much;
    EyeApart, Eyes, "HOW FAR APART", Sort::Much;
    EyeOpen, Eyes, "HOW OPEN", Sort::Much;
    Sunken, Eyes, "HOW DEEP", Sort::Much;
    Brow, Eyes, "BROWS", Sort::Much;
    Cut, Hair, "CUT", Sort::Kind(&["NONE", "CROPPED", "SHORT", "LOOSE", "LONG", "TIED BACK", "TOPKNOT", "ONE BRAID", "TWO BRAIDS", "CREST", "SWEPT", "RINGLETS"]);
    Long, Hair, "HOW LONG", Sort::Much;
    Thick, Hair, "HOW THICK", Sort::Much;
    Dye, Hair, "COLOUR", Sort::Ink(DYES);
    Beard, Hair, "BEARD", Sort::Kind(&["NONE", "STUBBLE", "SHORT", "FULL", "LONG", "MOUSTACHE", "GOATEE", "BRAIDED"]);
    BeardDye, Hair, "BEARD COLOUR", Sort::Ink(DYES);
    Scar, Marks, "SCAR", Sort::Kind(&["NONE", "OVER THE EYE", "CHEEK", "LIP", "BROW", "THROAT", "CLAWED"]);
    Paint, Marks, "PAINT", Sort::Kind(&["NONE", "BAND", "TEARS", "HALF", "STRIPES", "THE BELL", "CHIN LINES"]);
    PaintInk, Marks, "PAINT COLOUR", Sort::Ink(PAINTS);
    Patch, Marks, "EYEPATCH", Sort::Kind(&["NONE", "LEFT", "RIGHT"]);
    Ring, Marks, "EARRINGS", Sort::Kind(&["NONE", "LEFT", "RIGHT", "BOTH"]);
    Cloth, Clothes, "COAT", Sort::Ink(CLOTHS);
    Scarf, Clothes, "SCARF", Sort::Ink(SCARVES);
    Hood, Clothes, "HOOD", Sort::Kind(&["DOWN", "UP"]);
}

/// Somebody's looks. All noughts are those of nobody yet: whoever was made before there was a
/// mirror, who goes by their seat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Looks {
    pub made: bool,
    a: [u8; 17],
    b: [u8; 17],
}

impl Looks {
    pub fn get(&self, k: Knob) -> u8 {
        let i = k as usize;
        // It may have come from anywhere.
        (if i < 17 { self.a[i] } else { self.b[i - 17] }).min(k.sort().many() - 1)
    }
    pub fn put(&mut self, k: Knob, to: u8) {
        let i = k as usize;
        *(if i < 17 { &mut self.a[i] } else { &mut self.b[i - 17] }) = to.min(k.sort().many() - 1);
    }
    /// From -1 to 1, nought being most people.
    pub fn much(&self, k: Knob) -> f32 {
        f32::from(self.get(k)) / 5.0 - 1.0
    }
    pub fn ink(&self, k: Knob) -> u32 {
        match k.sort() {
            Sort::Ink(all) => all[usize::from(self.get(k))].0,
            _ => 0,
        }
    }
    /// What the mirror writes beside a knob.
    pub fn says(&self, k: Knob) -> String {
        match k.sort() {
            Sort::Much => (i32::from(self.get(k)) - 5).to_string().replace('-', "- "),
            Sort::Ink(all) => all[usize::from(self.get(k))].1.into(),
            Sort::Kind(all) => all[usize::from(self.get(k))].into(),
        }
    }
    pub fn turn(&mut self, k: Knob, by: i32) {
        let many = i32::from(k.sort().many());
        let now = i32::from(self.get(k)) + by;
        // An amount has two ends; a row of kinds goes round.
        self.put(k, if k.sort() == Sort::Much { now.clamp(0, many - 1) } else { now.rem_euclid(many) } as u8);
    }

    /// The four who came before there was a mirror.
    pub fn of_seat(seat: u8) -> Self {
        let n = usize::from(seat) % 4;
        let mut l = Self { made: true, ..Self::default() };
        for k in Knob::ALL {
            l.put(k, if k.sort() == Sort::Much { 5 } else { 0 });
        }
        for (k, to) in [
            (Knob::Skin, [3, 6, 2, 4]), (Knob::Tall, [6, 4, 8, 2]), (Knob::Age, [4, 2, 5, 3]), (Knob::Jaw, [6, 4, 7, 5]), (Knob::Nose, [5, 4, 7, 5]), (Knob::Cut, [3, 5, 2, 1]), (Knob::Dye, [1, 0, 2, 4]),
            (Knob::Iris, [0, 1, 2, 3]), (Knob::Beard, [2, 0, 2, 0]), (Knob::BeardDye, [1, 0, 2, 4]), (Knob::Cloth, [0, 1, 2, 3]), (Knob::Scarf, [0, 1, 2, 3]), (Knob::Hood, [0, 0, 1, 0]),
        ] {
            l.put(k, to[n]);
        }
        l
    }

    /// Somebody nobody has met. Most of any face is in the middle; strange colours are rare.
    pub fn anybody(rng: &mut oz_core::rng::Rng) -> Self {
        let mut l = Self { made: true, ..Self::default() };
        let mut upto = |n: f32| rng.range(0.0, n - 0.001);
        for k in Knob::ALL {
            let to = match k.sort() {
                Sort::Much => (upto(5.5) + upto(5.5)) as u8,
                Sort::Ink(all) => upto(all.len() as f32) as u8,
                Sort::Kind(all) => upto(all.len() as f32) as u8,
            };
            l.put(k, to);
        }
        if upto(1.0) < 0.85 {
            l.put(Knob::Skin, upto(9.0) as u8);
            l.put(Knob::Dye, upto(10.0) as u8);
            l.put(Knob::Iris, upto(7.0) as u8);
        }
        l.put(Knob::BeardDye, l.get(Knob::Dye));
        for (k, odds) in [(Knob::Beard, 0.45), (Knob::Scar, 0.35), (Knob::Paint, 0.25), (Knob::Patch, 0.10), (Knob::Ring, 0.35), (Knob::Hood, 0.25)] {
            if upto(1.0) > odds {
                l.put(k, 0);
            }
        }
        l
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_knob_turns_and_stays_in_its_place() {
        let mut rng = oz_core::rng::Rng::new(4);
        for _ in 0..50 {
            let mut l = Looks::anybody(&mut rng);
            for k in Knob::ALL {
                let was = l;
                l.turn(k, 1);
                l.turn(k, -1);
                assert!(l == was || k.sort() == Sort::Much && was.get(k) == 10, "{k:?}");
                l.put(k, 255);
                assert_eq!(l.get(k), k.sort().many() - 1);
                assert!(!l.says(k).is_empty());
            }
        }
        assert!(Part::ALL.iter().all(|p| Knob::ALL.iter().any(|k| k.part() == *p)));
        let bad: Looks = bincode::deserialize(&[1; 35]).unwrap();
        assert!(bad.made);
    }
}
