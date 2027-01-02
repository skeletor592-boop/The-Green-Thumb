//! What somebody looks like: all that can be chosen on the CHARACTER page. It is kept with the settings, and the
//! others in the house are told of it. How it is built is in `folk.rs`.

use crate::shape::Dice;

/// A list of kinds with the names that the menu has for them, and the colour of each if it is one.
macro_rules! kinds {
    ($(#[$about:meta])* $name:ident, $many:literal: $($kind:ident $says:literal $($colour:literal)?),+ $(,)?) => {
        $(#[$about])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($kind),+ }

        impl $name {
            pub const ALL: [Self; $many] = [$(Self::$kind),+];

            pub fn name(self) -> &'static str {
                match self { $(Self::$kind => $says),+ }
            }

            kinds!(@colours $($kind $($colour)?),+);
        }
    };
    (@colours $($kind:ident $colour:literal),+) => {
        pub fn colour(self) -> u32 {
            match self { $(Self::$kind => $colour),+ }
        }
    };
    (@colours $($kind:ident),+) => {};
}

kinds!(
    /// How somebody is built.
    Build, 2: Male "MALE", Female "FEMALE");
kinds!(Skin, 8: One "1" 0xf0c8a8, Two "2" 0xe0b090, Three "3" 0xc98f6c, Four "4" 0xb5804f, Five "5" 0xa9714c, Six "6" 0x8a5a3c, Seven "7" 0x6b4029, Eight "8" 0x4a2c1e);
kinds!(Hair, 8: None "NONE", Short "SHORT", Curly "CURLY", Long "LONG", Ponytail "PONYTAIL", Pigtails "PIGTAILS", Bun "BUN", Bob "BOB");
kinds!(HairColour, 10: Black "BLACK" 0x1c1614, DarkBrown "DARK BROWN" 0x3a2a1e, Brown "BROWN" 0x5c3c24, Chestnut "CHESTNUT" 0x7a4428, Ginger "GINGER" 0xa8562a, Blond "BLOND" 0xcfa45c, Grey "GREY" 0x8a8680, White "WHITE" 0xe2ded6, Pink "PINK" 0xd8789a, Teal "TEAL" 0x2f8f88);
kinds!(Face, 7: Plain "PLAIN", Freckles "FRECKLES", Glasses "GLASSES", Sunglasses "SUNGLASSES", Moustache "MOUSTACHE", Beard "BEARD", BeardAndGlasses "BEARD AND GLASSES");
kinds!(Hat, 6: None "NONE", Straw "STRAW HAT", Cap "CAP", Beanie "BEANIE", Bucket "BUCKET HAT", Flowers "FLOWER CROWN");
kinds!(
    /// The colours that clothes come in.
    Dye, 15: White "WHITE" 0xece8de, Sand "SAND" 0xc9a46a, Yellow "YELLOW" 0xdcb03a, Orange "ORANGE" 0xc9743a, Red "RED" 0xa83a30, Pink "PINK" 0xd58aa0, Purple "PURPLE" 0x6a4a7e, Blue "BLUE" 0x3f6a9a, Navy "NAVY" 0x2c3a54, Teal "TEAL" 0x2f7f7c, Green "GREEN" 0x4f7f6a, Moss "MOSS" 0x5b6b4a, Brown "BROWN" 0x5c4632, Grey "GREY" 0x77767a, Black "BLACK" 0x26262a);

/// What can be chosen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Skin,
    Hair,
    HairColour,
    Face,
    Hat,
    HatColour,
    Shirt,
    Apron,
    Trousers,
    Boots,
    Build,
}

impl Part {
    /// In the order in which they are kept: new ones go to the end, so that older files can still be read.
    pub const ALL: [Part; 11] = [Part::Skin, Part::Hair, Part::HairColour, Part::Face, Part::Hat, Part::HatColour, Part::Shirt, Part::Apron, Part::Trousers, Part::Boots, Part::Build];

    /// In the order of the page.
    pub const SHOWN: [Part; 11] = [Part::Build, Part::Skin, Part::Hair, Part::HairColour, Part::Face, Part::Hat, Part::HatColour, Part::Shirt, Part::Apron, Part::Trousers, Part::Boots];

    pub fn name(self) -> &'static str {
        match self {
            Part::Skin => "SKIN",
            Part::Hair => "HAIR",
            Part::HairColour => "HAIR COLOR",
            Part::Face => "FACE",
            Part::Hat => "HAT",
            Part::HatColour => "HAT COLOR",
            Part::Shirt => "SHIRT",
            Part::Apron => "APRON",
            Part::Trousers => "PANTS",
            Part::Boots => "BOOTS",
            Part::Build => "BODY",
        }
    }

    /// How many there are to choose from.
    pub fn many(self) -> usize {
        match self {
            Part::Build => Build::ALL.len(),
            Part::Skin => Skin::ALL.len(),
            Part::Hair => Hair::ALL.len(),
            Part::HairColour => HairColour::ALL.len(),
            Part::Face => Face::ALL.len(),
            Part::Hat => Hat::ALL.len(),
            // (One can go without.)
            Part::Apron => Dye::ALL.len() + 1,
            Part::HatColour | Part::Shirt | Part::Trousers | Part::Boots => Dye::ALL.len(),
        }
    }
}

/// Somebody from head to foot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Outfit {
    pub build: Build,
    pub skin: Skin,
    pub hair: Hair,
    pub hair_colour: HairColour,
    pub face: Face,
    pub hat: Hat,
    pub hat_colour: Dye,
    pub shirt: Dye,
    pub apron: Option<Dye>,
    pub trousers: Dye,
    pub boots: Dye,
}

impl Default for Outfit {
    fn default() -> Self {
        Self { build: Build::Male, skin: Skin::Three, hair: Hair::Short, hair_colour: HairColour::DarkBrown, face: Face::Plain, hat: Hat::Straw, hat_colour: Dye::Green, shirt: Dye::Green, apron: Some(Dye::Sand), trousers: Dye::Navy, boots: Dye::Moss }
    }
}

impl Outfit {
    /// Which one of a part it is, counted from nought. Of aprons the first is none.
    pub fn which(&self, part: Part) -> usize {
        match part {
            Part::Build => self.build as usize,
            Part::Skin => self.skin as usize,
            Part::Hair => self.hair as usize,
            Part::HairColour => self.hair_colour as usize,
            Part::Face => self.face as usize,
            Part::Hat => self.hat as usize,
            Part::HatColour => self.hat_colour as usize,
            Part::Shirt => self.shirt as usize,
            Part::Apron => self.apron.map_or(0, |d| d as usize + 1),
            Part::Trousers => self.trousers as usize,
            Part::Boots => self.boots as usize,
        }
    }

    /// With another one of a part. None if there is no such one.
    pub fn with(mut self, part: Part, i: usize) -> Option<Self> {
        let dye = Dye::ALL.get(i).copied();
        match part {
            Part::Build => self.build = *Build::ALL.get(i)?,
            Part::Skin => self.skin = *Skin::ALL.get(i)?,
            Part::Hair => self.hair = *Hair::ALL.get(i)?,
            Part::HairColour => self.hair_colour = *HairColour::ALL.get(i)?,
            Part::Face => self.face = *Face::ALL.get(i)?,
            Part::Hat => self.hat = *Hat::ALL.get(i)?,
            Part::HatColour => self.hat_colour = dye?,
            Part::Shirt => self.shirt = dye?,
            Part::Apron => self.apron = match i.checked_sub(1) {
                None => None,
                Some(i) => Some(*Dye::ALL.get(i)?),
            },
            Part::Trousers => self.trousers = dye?,
            Part::Boots => self.boots = dye?,
        }
        Some(self)
    }

    /// The next one of a part, or the one before, round and round.
    pub fn turned(self, part: Part, by: i32) -> Self {
        let to = (self.which(part) as i32 + by).rem_euclid(part.many() as i32);
        self.with(part, to as usize).unwrap_or(self)
    }

    /// What the one of a part is called.
    pub fn says(&self, part: Part) -> String {
        match part {
            Part::Build => self.build.name().into(),
            Part::Skin => format!("{} OF {}", self.skin.name(), Skin::ALL.len()),
            Part::Hair => self.hair.name().into(),
            Part::HairColour => self.hair_colour.name().into(),
            Part::Face => self.face.name().into(),
            Part::Hat => self.hat.name().into(),
            Part::HatColour => self.hat_colour.name().into(),
            Part::Shirt => self.shirt.name().into(),
            Part::Apron => self.apron.map_or("NONE", Dye::name).into(),
            Part::Trousers => self.trousers.name().into(),
            Part::Boots => self.boots.name().into(),
        }
    }

    /// Somebody put together by chance.
    pub fn rolled(seed: u32) -> Self {
        let mut dice = Dice::new(seed << 1 | 1);
        // (The first throws of seeds that are near one another are alike.)
        for _ in 0..4 {
            dice.roll();
        }
        Part::ALL.into_iter().fold(Self::default(), |o, part| o.with(part, (dice.roll() * part.many() as f32) as usize).unwrap_or(o))
    }

    /// For the file of settings: a number for each part.
    pub fn text(&self) -> String {
        Part::ALL.map(|p| self.which(p).to_string()).join(",")
    }

    /// Reads that again. What is odd in it stays as it usually is.
    pub fn parse(text: &str) -> Self {
        Part::ALL.into_iter().zip(text.split(',')).fold(Self::default(), |o, (part, i)| i.parse().ok().and_then(|i| o.with(part, i)).unwrap_or(o))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_can_be_chosen_and_is_kept() {
        for part in Part::ALL {
            let mut o = Outfit::default();
            let first = o;
            for _ in 0..part.many() {
                let next = o.turned(part, 1);
                assert!(next != o && next.turned(part, -1) == o && !next.says(part).is_empty());
                assert_eq!(Outfit::parse(&next.text()), next);
                o = next;
            }
            assert!(o == first && o.with(part, part.many()).is_none(), "round and round: {part:?}");
        }
        assert_eq!(Outfit::parse("99,x,-1"), Outfit::default());
        // From before there was a choice of bodies.
        let old = Outfit::parse("1,2,3,4,5,6,7,8,9,10");
        assert!(old.build == Build::Male && old.which(Part::Boots) == 10);
        assert!(Part::ALL.iter().all(|p| Part::SHOWN.contains(p)));
        let some: Vec<Outfit> = (1..9).map(Outfit::rolled).collect();
        assert!(some.windows(2).all(|w| w[0] != w[1]));
    }
}
