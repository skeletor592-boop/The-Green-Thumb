//! What pots are filled with: soils that keep water or let it go, and perlite to mix into them.

/// How much of what is in a pot can be perlite.
pub const MOST_PERLITE: f32 = 0.4;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Earth {
    #[default]
    Potting,
    Cactus,
    Compost,
    Coir,
    /// Not a soil of its own: it is mixed into one.
    Perlite,
}

/// All there is to know of one.
pub struct EarthDef {
    /// What a save calls it. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    /// In a few words, for the ring.
    pub about: &'static str,
    /// And in a few more, for the shop.
    pub more: &'static str,
    /// Dollars for a bag.
    pub price: u32,
    pub colour: u32,
    /// The grains in it, and how many of them there are.
    pub grain: u32,
    pub grains: u32,
    /// What its bag is printed in.
    pub bag: u32,
    /// How fast it dries, with potting soil at 1.
    pub dries: f32,
    /// How fast plants grow in it, with potting soil at 1.
    pub feeds: f32,
    /// How well roots breathe in it when it is soaked: 0 not at all, 1 as if it were not.
    pub airy: f32,
}

impl Earth {
    pub const ALL: [Earth; 5] = [Earth::Potting, Earth::Cactus, Earth::Compost, Earth::Coir, Earth::Perlite];

    pub fn def(self) -> &'static EarthDef {
        match self {
            Earth::Potting => &EarthDef { id: "potting", name: "POTTING SOIL", about: "GOOD FOR EVERYTHING", more: "GOOD FOR EVERY PLANT, AND CHEAP.", price: 5, colour: 0x5a4030, grain: 0xc9c2b4, grains: 6, bag: 0x3f6b46, dries: 1.0, feeds: 1.0, airy: 0.0 },
            Earth::Cactus => &EarthDef { id: "cactus", name: "CACTUS MIX", about: "DRIES FAST: FOR CACTUS, ALOE AND THE LIKE", more: "GRIT AND SAND. DRIES FAST, AND ROOTS DO NOT ROT SO SOON: FOR PLANTS THAT WANT LITTLE WATER.", price: 7, colour: 0x8a6f4e, grain: 0xd8c8a4, grains: 46, bag: 0xb9793a, dries: 1.6, feeds: 1.0, airy: 0.6 },
            Earth::Compost => &EarthDef { id: "compost", name: "RICH COMPOST", about: "PLANTS GROW A QUARTER FASTER", more: "FULL OF FOOD: PLANTS GROW A QUARTER FASTER IN IT.", price: 11, colour: 0x33241a, grain: 0x7a5a34, grains: 20, bag: 0x5a3d28, dries: 0.9, feeds: 1.25, airy: 0.0 },
            Earth::Coir => &EarthDef { id: "coir", name: "COCONUT COIR", about: "STAYS DAMP NEARLY TWICE AS LONG", more: "FIBRES OF COCONUT. STAYS DAMP NEARLY TWICE AS LONG: FOR THIRSTY PLANTS AND DAYS AWAY.", price: 8, colour: 0x7d4a2c, grain: 0xa8713f, grains: 34, bag: 0x2f7f86, dries: 0.55, feeds: 1.0, airy: 0.15 },
            Earth::Perlite => &EarthDef { id: "perlite", name: "PERLITE", about: "MIX IT INTO SOIL: MORE AIR FOR ROOTS", more: "WHITE GRAINS TO MIX INTO SOIL. ROOTS GET AIR: PLANTS GROW FASTER AND STAND TOO MUCH WATER BETTER, BUT IT DRIES SOONER.", price: 6, colour: 0xe9e6de, grain: 0xffffff, grains: 40, bag: 0xd9dfe2, dries: 1.0, feeds: 1.0, airy: 0.0 },
        }
    }
}

/// What a pot is filled with: a soil, and how much of it is perlite (0 to [`MOST_PERLITE`]).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Mix {
    pub earth: Earth,
    pub perlite: f32,
}

impl Mix {
    pub fn dries(self) -> f32 {
        self.earth.def().dries * (1.0 + self.perlite)
    }

    pub fn feeds(self) -> f32 {
        self.earth.def().feeds * (1.0 + self.perlite * 0.4)
    }

    pub fn airy(self) -> f32 {
        (self.earth.def().airy + self.perlite * 1.5).min(0.85)
    }

    pub fn name(self) -> String {
        /// Less than that is not worth a word.
        const SOME: f32 = 0.03;
        format!("{}{}", self.earth.def().name, if self.perlite > SOME { " + PERLITE" } else { "" })
    }

    /// Numbers from outside, made to be possible.
    pub fn sane(self) -> Self {
        Self { earth: if self.earth == Earth::Perlite { Earth::Potting } else { self.earth }, perlite: if self.perlite.is_finite() { self.perlite.clamp(0.0, MOST_PERLITE) } else { 0.0 } }
    }
}
