//! Fertilizer: what each kind does for a plant, for how long, and how it looks. One package is for one pot.

use crate::{plants::Pile, shape::{Look, Shape, hex}};
use glam::Vec3;

/// The longest that any of them works, in days.
pub const MOST_DAYS: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Food {
    Plain,
    Bloom,
    Pellets,
    Seaweed,
    Castings,
    /// For cuttings alone.
    Rooting,
}

/// What it comes in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Package {
    Bottle,
    Carton,
}

/// All there is to know of one.
pub struct FoodDef {
    /// What a save calls it. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    /// In a few words, for the bag.
    pub about: &'static str,
    /// And in a few more, for the shop.
    pub more: &'static str,
    pub price: u32,
    /// How long it works.
    pub days: f32,
    /// How fast a plant grows with it, with none at 1.
    pub feeds: f32,
    /// Health it gives back in a day, of which there is 1.
    pub heals: f32,
    /// How fast the pot dries, with none at 1.
    pub dries: f32,
    /// How many harvests are picked at once.
    pub picks: u16,
    package: Package,
    colour: u32,
    label: u32,
}

impl Food {
    /// (Their order goes over the wire. New ones go last.)
    pub const ALL: [Food; 6] = [Food::Plain, Food::Bloom, Food::Pellets, Food::Seaweed, Food::Castings, Food::Rooting];

    pub fn def(self) -> &'static FoodDef {
        match self {
            Food::Plain => &FoodDef { id: "plain", name: "PLANT FOOD", about: "GROWS A THIRD FASTER, FOR 3 DAYS", more: "GOOD FOR EVERY PLANT: IT GROWS A THIRD FASTER.", price: 2, days: 3.0, feeds: 1.33, heals: 0.0, dries: 1.0, picks: 1, package: Package::Bottle, colour: 0x3f8a4a, label: 0xf4efdc },
            Food::Bloom => &FoodDef { id: "bloom", name: "BLOOM BOOSTER", about: "HARVESTS ARE TWICE AS LARGE, FOR 4 DAYS", more: "FOR FLOWERS AND FRUIT: WHATEVER IS PICKED WHILE IT WORKS IS TWICE AS MUCH.", price: 5, days: 4.0, feeds: 1.0, heals: 0.0, dries: 1.0, picks: 2, package: Package::Bottle, colour: 0xc2477f, label: 0xffe9a8 },
            Food::Pellets => &FoodDef { id: "pellets", name: "SLOW PELLETS", about: "GROWS A FIFTH FASTER, FOR 12 DAYS", more: "MELT INTO THE SOIL BIT BY BIT: A PLANT GROWS A FIFTH FASTER FOR A LONG TIME.", price: 6, days: MOST_DAYS, feeds: 1.2, heals: 0.0, dries: 1.0, picks: 1, package: Package::Carton, colour: 0xe0a13a, label: 0x3d5a80 },
            Food::Seaweed => &FoodDef { id: "seaweed", name: "SEAWEED TONIC", about: "MAKES A SICK PLANT WELL, FOR 3 DAYS", more: "FOR PLANTS THAT HAVE SUFFERED: THEY GET WELL MORE THAN TWICE AS FAST.", price: 4, days: 3.0, feeds: 1.0, heals: 0.6, dries: 1.0, picks: 1, package: Package::Bottle, colour: 0x2b6f78, label: 0xd6ecdf },
            Food::Rooting => &FoodDef { id: "rooting", name: "ROOTING POWDER", about: "CUTTINGS GET ROOTS TWICE AS FAST", more: "FOR CUTTINGS ONLY: THEY GET THEIR ROOTS IN HALF THE TIME.", price: 4, days: 6.0, feeds: 1.0, heals: 0.0, dries: 1.0, picks: 1, package: Package::Bottle, colour: 0xf2efe6, label: 0xb06a9c },
            Food::Castings => &FoodDef { id: "castings", name: "WORM CASTINGS", about: "GROWS FASTER AND STAYS DAMP, FOR 6 DAYS", more: "GENTLE AND RICH: A PLANT GROWS A SIXTH FASTER, AND ITS SOIL DRIES MORE SLOWLY.", price: 5, days: 6.0, feeds: 1.17, heals: 0.0, dries: 0.7, picks: 1, package: Package::Carton, colour: 0x7a5236, label: 0xe9dcc0 },
        }
    }

    /// Its package, standing.
    pub fn pile(self) -> Pile {
        let v = Vec3::new;
        let d = self.def();
        let (body, label, green) = (hex(d.colour), hex(d.label), hex(0x4f8a2f));
        let mut s = Shape::default();
        // How far before the middle the front is.
        let front = match d.package {
            Package::Bottle => {
                s.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.034, 0.0), (0.038, 0.006), (0.038, 0.115), (0.033, 0.135), (0.015, 0.152), (0.015, 0.162), (0.0, 0.162)], body, 32);
                s.lathe(Vec3::ZERO, &[(0.0385, 0.03), (0.0388, 0.031), (0.0388, 0.104), (0.0385, 0.105)], label, 32);
                s.lathe(Vec3::ZERO, &[(0.0, 0.158), (0.018, 0.158), (0.018, 0.182), (0.016, 0.185), (0.0, 0.185)], label, 24);
                0.0385
            }
            Package::Carton => {
                s.block(v(-0.052, 0.0, -0.024), v(0.052, 0.16, 0.024), body, 0.003, false);
                s.block(v(-0.044, 0.03, 0.0235), v(0.044, 0.125, 0.0246), label, 0.0, false);
                0.0245
            }
        };
        // A sprig on the label.
        s.block(v(-0.0025, 0.044, front - 0.001), v(0.0025, 0.082, front + 0.0015), green, 0.0, false);
        for (x, y) in [(-0.009, 0.074), (0.009, 0.082), (0.0, 0.092)] {
            s.ball(v(x, y, front - 0.002), 0.0085, green, 12, 0.8);
        }
        Pile::from([(Look::Glaze, s)])
    }
}

/// What a pot was given, and for how many more days it works.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fed {
    pub food: Food,
    pub left: f32,
}

impl Fed {
    pub fn new(food: Food) -> Self {
        Self { food, left: food.def().days }
    }

    /// Lets time go by. Nothing is left once it is used up.
    pub fn after(self, days: f32) -> Option<Self> {
        Some(Self { left: self.left - days, ..self }).filter(|f| f.left > 0.0)
    }

    /// Numbers from outside, made to be possible.
    pub fn sane(self) -> Option<Self> {
        (self.left.is_finite() && self.left > 0.0).then_some(Self { left: self.left.min(self.food.def().days), ..self })
    }
}
