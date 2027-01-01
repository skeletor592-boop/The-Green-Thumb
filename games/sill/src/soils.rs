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
    /// In a few words, for the bag.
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

/// The soils that can be mixed with one another: all but perlite, which comes last.
pub const SOILS: usize = Earth::ALL.len() - 1;

/// What a pot is filled with: one soil or several, and how much of it all is perlite (0 to [`MOST_PERLITE`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mix {
    /// The part of each soil, in the order of [`Earth::ALL`]. Together they are 1.
    soils: [f32; SOILS],
    pub perlite: f32,
}

impl Default for Mix {
    fn default() -> Self {
        Self::of(Earth::default(), 0.0)
    }
}

impl Mix {
    /// Less than that is not worth a word, and nothing that could still be mixed in.
    pub const SOME: f32 = 0.02;

    /// One soil, and perlite.
    pub fn of(earth: Earth, perlite: f32) -> Self {
        Self { soils: std::array::from_fn(|i| (Earth::ALL[i] == earth) as u8 as f32), perlite }.sane()
    }

    /// So much of each soil, of whatever they are counted in.
    pub fn with(soils: [f32; SOILS], perlite: f32) -> Self {
        Self { soils, perlite }.sane()
    }

    pub fn soils(self) -> [f32; SOILS] {
        self.soils
    }

    /// The part of one soil among the soils. None of perlite, which is counted by itself.
    pub fn share(self, earth: Earth) -> f32 {
        Earth::ALL.iter().zip(self.soils).find(|x| *x.0 == earth).map_or(0.0, |x| x.1)
    }

    /// Mixes in so much more of a soil that it has that part of all.
    pub fn raise(&mut self, earth: Earth, to: f32) {
        let (was, to) = (self.share(earth), to.clamp(0.0, 1.0));
        for (e, part) in Earth::ALL.iter().zip(&mut self.soils) {
            // (Of the others there is less, each by as much as it had.)
            *part = if *e == earth { to } else if was < 1.0 { *part * (1.0 - to) / (1.0 - was) } else { 0.0 };
        }
        *self = self.sane();
    }

    /// Everything that is in it, perlite too, the most first, with its part of all.
    pub fn parts(self) -> Vec<(Earth, f32)> {
        let soils = Earth::ALL.into_iter().zip(self.soils).map(|(e, part)| (e, part * (1.0 - self.perlite)));
        let mut all: Vec<_> = soils.chain([(Earth::Perlite, self.perlite)]).filter(|x| x.1 > Self::SOME).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all
    }

    /// What its soils are like together.
    fn mean(self, of: impl Fn(&EarthDef) -> f32) -> f32 {
        Earth::ALL.iter().zip(self.soils).map(|(e, part)| of(e.def()) * part).sum()
    }

    pub fn dries(self) -> f32 {
        self.mean(|e| e.dries) * (1.0 + self.perlite)
    }

    pub fn feeds(self) -> f32 {
        self.mean(|e| e.feeds) * (1.0 + self.perlite * 0.4)
    }

    pub fn airy(self) -> f32 {
        (self.mean(|e| e.airy) + self.perlite * 1.5).min(0.85)
    }

    /// The soil, if there is only one.
    pub fn name(self) -> &'static str {
        let mut soils = self.parts().into_iter().filter(|x| x.0 != Earth::Perlite);
        match (soils.next(), soils.next()) {
            (Some((only, _)), None) => only.def().name,
            _ => "MIXED SOIL",
        }
    }

    /// Everything in it, a line for each, with how much of it there is if there are several.
    pub fn lines(self) -> Vec<String> {
        let parts = self.parts();
        let one = parts.len() == 1;
        parts.into_iter().map(|(e, part)| if one { e.def().name.into() } else { format!("{:.0}% {}", part * 100.0, e.def().name) }).collect()
    }

    /// Numbers from outside, made to be possible.
    pub fn sane(self) -> Self {
        let soils = self.soils.map(|x| if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 });
        let all: f32 = soils.iter().sum();
        let perlite = if self.perlite.is_finite() { self.perlite.clamp(0.0, MOST_PERLITE) } else { 0.0 };
        // (What is made of nothing is potting soil.)
        if all <= 0.0 { Self::of(Earth::Potting, perlite) } else { Self { soils: soils.map(|x| x / all), perlite } }
    }

    /// As a save has it: `potting,0.2`, or `potting:0.6/compost:0.4,0.2`.
    pub fn text(self) -> String {
        let soils: Vec<_> = Earth::ALL.iter().zip(self.soils).filter(|x| x.1 > 0.0).collect();
        let named: Vec<String> = soils.iter().map(|(e, part)| if soils.len() == 1 { e.def().id.into() } else { format!("{}:{part}", e.def().id) }).collect();
        format!("{},{}", named.join("/"), self.perlite)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let (named, perlite) = text.split_once(',')?;
        let mut soils = [0.0; SOILS];
        for one in named.split('/') {
            let (id, part) = one.split_once(':').unwrap_or((one, "1"));
            if let Some(to) = Earth::ALL.iter().position(|e| e.def().id == id).and_then(|i| soils.get_mut(i)) {
                *to = part.parse().unwrap_or(0.0);
            }
        }
        Some(Self::with(soils, perlite.parse().unwrap_or(0.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soils_mix() {
        let mut m = Mix::of(Earth::Potting, 0.2);
        m.raise(Earth::Compost, 0.5);
        m.raise(Earth::Coir, 0.5);
        assert!([(Earth::Potting, 0.25), (Earth::Compost, 0.25), (Earth::Coir, 0.5), (Earth::Cactus, 0.0)].iter().all(|(e, part)| (m.share(*e) - part).abs() < 1e-5), "{m:?}");
        assert_eq!(m.lines(), ["40% COCONUT COIR", "20% POTTING SOIL", "20% RICH COMPOST", "20% PERLITE"]);
        assert!((m.parts().iter().map(|x| x.1).sum::<f32>() - 1.0).abs() < 1e-5 && m.name() == "MIXED SOIL");
        // It is between what it is made of.
        assert!(m.dries() < Mix::of(Earth::Potting, 0.2).dries() && m.dries() > Mix::of(Earth::Coir, 0.2).dries() && m.feeds() > Mix::of(Earth::Coir, 0.2).feeds());
        let back = Mix::parse(&m.text()).expect("it");
        assert!(Earth::ALL.iter().all(|e| (back.share(*e) - m.share(*e)).abs() < 1e-5) && back.perlite == m.perlite);
    }

    /// As it was written before soils could be mixed, and what nobody wrote.
    #[test]
    fn a_mix_is_read_from_any_save() {
        assert_eq!(Mix::parse("cactus,0.4"), Some(Mix::of(Earth::Cactus, 0.4)));
        assert_eq!((Mix::of(Earth::Cactus, 0.4).text().as_str(), Mix::of(Earth::Cactus, 0.4).lines()), ("cactus,0.4", vec!["60% CACTUS MIX".into(), "40% PERLITE".into()]));
        for odd in ["perlite,9", "what:NaN/x,inf", "potting:-1,0"] {
            let m = Mix::parse(odd).expect("something");
            assert!(m.share(Earth::Potting) == 1.0 && (0.0..=MOST_PERLITE).contains(&m.perlite), "{odd} {m:?}");
        }
        assert_eq!(Mix::parse("potting"), None);
    }
}
