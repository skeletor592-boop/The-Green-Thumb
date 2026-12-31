//! Bugs and diseases: where each comes from, what it does to a plant and how it looks, and the remedies.
//! For each there is something to buy and something that costs nothing.

use crate::{
    plants::{Pile, SpeciesDef},
    shape::{Dice, Look, Shape, hex},
};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ail {
    Aphids,
    Mites,
    Mealybugs,
    Gnats,
    Mildew,
    LeafSpot,
    RootRot,
}

/// What helps against one and costs nothing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Free {
    /// Water from the can washes them off.
    Washing,
    /// The sick leaves are picked off.
    Picking,
    /// It goes by itself once the soil is no wetter than this.
    Drying(f32),
}

/// All there is to know of one.
pub struct AilDef {
    /// What a save calls it. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    /// An animal, and not an illness.
    pub bug: bool,
    pub looks: &'static str,
    /// Where it comes from.
    pub from: &'static str,
    /// What to do about it, in a line.
    pub fix: &'static str,
    pub free: Free,
    /// Health it takes in a day at its worst, of which there is 1.
    pub hurts: f32,
    /// How gladly it goes to the plants beside it: 0 never, 1 most.
    pub spreads: f32,
}

/// How much of it there is when it is first seen, and how much more each day, of 1.
const FIRST: f32 = 0.2;
const MORE: f32 = 0.3;
/// How much goes in a day by a remedy, and by dry soil alone.
const REMEDY: f32 = 2.4;
const DRIED: f32 = 0.8;
/// How much a whole pot full of water washes off, and one round of picking takes away, and what that
/// costs the plant in health.
const WASHED: f32 = 0.6;
const PICKED: f32 = 0.4;
pub const PICKING_COSTS: f32 = 0.06;
/// How much slower a plant grows at the worst.
const SLOWS: f32 = 0.6;

/// How often in a day it is seen whether something comes.
pub const LOOKS: f32 = 4.0;
/// Nothing comes to a new house before this day, nor to plants younger than this.
pub const FIRST_DAY: f32 = 3.0;
pub const YOUNGEST: f32 = 0.15;
/// Metres it goes from plant to plant, and how likely the one that spreads most is to do so at one look.
pub const REACHES: f32 = 1.3;
const SPREADS: f32 = 0.12;

/// What a plant lives with.
pub struct Place {
    pub wet: f32,
    pub light: f32,
    pub health: f32,
    /// How much air is in the soil, of 1.
    pub airy: f32,
}

impl Ail {
    /// (Their order goes over the wire. New ones go last.)
    pub const ALL: [Ail; 7] = [Ail::Aphids, Ail::Mites, Ail::Mealybugs, Ail::Gnats, Ail::Mildew, Ail::LeafSpot, Ail::RootRot];

    pub fn def(self) -> &'static AilDef {
        match self {
            Ail::Aphids => &AilDef { id: "aphids", name: "APHIDS", bug: true, looks: "SMALL PALE GREEN BUGS IN CLUSTERS ON THE LEAVES. THEY DRINK THE SAP.", from: "THEY FLY IN AT ANY TIME, AND GO FROM PLANT TO PLANT QUICKLY.", fix: "INSECT SOAP OR LADYBUGS HELP. WATERING WASHES SOME OFF", free: Free::Washing, hurts: 0.3, spreads: 1.0 },
            Ail::Mites => &AilDef { id: "mites", name: "SPIDER MITES", bug: true, looks: "RUST RED DOTS AND FINE WEBS BETWEEN THE LEAVES.", from: "THEY LOVE PLANTS THAT STAND DRY.", fix: "INSECT SOAP, NEEM OIL OR LADYBUGS HELP. WATERING WASHES SOME OFF", free: Free::Washing, hurts: 0.38, spreads: 0.8 },
            Ail::Mealybugs => &AilDef { id: "mealybugs", name: "MEALYBUGS", bug: true, looks: "WHITE TUFTS LIKE COTTON ON LEAVES AND STEMS.", from: "THEY LIKE SUCCULENTS AND OTHER PLANTS THAT DRINK LITTLE.", fix: "INSECT SOAP, NEEM OIL OR LADYBUGS HELP", free: Free::Picking, hurts: 0.3, spreads: 0.5 },
            Ail::Gnats => &AilDef { id: "gnats", name: "FUNGUS GNATS", bug: true, looks: "TINY BLACK FLIES OVER THE SOIL. THEIR YOUNG EAT THE ROOTS.", from: "THEY COME TO SOIL THAT IS ALWAYS WET.", fix: "STICKY TRAPS HELP. SO DOES LETTING THE SOIL DRY OUT", free: Free::Drying(0.35), hurts: 0.15, spreads: 0.7 },
            Ail::Mildew => &AilDef { id: "mildew", name: "POWDERY MILDEW", bug: false, looks: "WHITE PATCHES ON THE LEAVES, LIKE FLOUR.", from: "IT GROWS WHERE THERE IS TOO LITTLE LIGHT.", fix: "NEEM OIL OR COPPER SPRAY HELPS", free: Free::Picking, hurts: 0.25, spreads: 0.6 },
            Ail::LeafSpot => &AilDef { id: "leafspot", name: "LEAF SPOT", bug: false, looks: "BROWN SPOTS WITH YELLOW EDGES ON THE LEAVES.", from: "IT COMES WHERE PLANTS ARE KEPT VERY WET.", fix: "COPPER SPRAY HELPS", free: Free::Picking, hurts: 0.28, spreads: 0.5 },
            Ail::RootRot => &AilDef { id: "rootrot", name: "ROOT ROT", bug: false, looks: "THE PLANT HANGS THOUGH ITS SOIL IS WET, AND ITS FOOT TURNS BROWN.", from: "IT COMES WHEN WATER STANDS IN THE POT. PERLITE IN THE SOIL HELPS TO KEEP IT AWAY.", fix: "ROOT RESCUE HELPS. SO DOES LETTING THE SOIL DRY", free: Free::Drying(0.5), hurts: 0.55, spreads: 0.0 },
        }
    }

    /// The remedies that work against it.
    pub fn cures(self) -> impl Iterator<Item = Cure> {
        Cure::ALL.into_iter().filter(move |c| c.def().against.contains(&self))
    }

    /// What helps for nothing, in a sentence.
    pub fn for_free(self) -> &'static str {
        match self.def().free {
            Free::Washing => "WATER THE PLANT: EACH TIME SOME ARE WASHED OFF.",
            Free::Picking => "PICK OFF THE SICK LEAVES WITH THE HARVEST KEY. IT COSTS A LITTLE HEALTH.",
            Free::Drying(_) => "DO NOT WATER IT UNTIL THE SOIL IS NEARLY DRY.",
        }
    }

    /// How likely it is to come at one look to a plant that is kept so.
    fn comes(self, s: &SpeciesDef, at: &Place) -> f32 {
        /// Plants that drink less store water.
        const STORES: f32 = 0.5;
        let when = |yes: bool, then: f32, or: f32| if yes { then } else { or };
        let chance = match self {
            Ail::Aphids => 0.005,
            Ail::Mites => when(at.wet < 0.25 && s.drinks >= STORES, 0.03, 0.001),
            Ail::Mealybugs => when(s.drinks < STORES, 0.006, 0.0015),
            Ail::Gnats => when(at.wet > 0.92, 0.02, 0.0),
            Ail::Mildew => when(at.light < s.light.0 * 0.8, 0.025, 0.001),
            Ail::LeafSpot => when(at.wet > 0.85, 0.01, 0.0005),
            Ail::RootRot => when(at.wet > crate::play::SWAMP, 0.12, 0.0) * (1.0 - at.airy),
        };
        // A weak one catches things more easily.
        chance * when(at.health < 0.6, 1.6, 1.0)
    }
}

/// What a plant has, and how badly: 0 gone, 1 the worst.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sick {
    pub ail: Ail,
    pub much: f32,
}

impl Sick {
    pub fn new(ail: Ail) -> Self {
        Self { ail, much: FIRST }
    }

    /// Numbers from outside, made to be possible.
    pub fn sane(self) -> Option<Self> {
        (self.much.is_finite() && self.much > 0.0).then_some(Self { much: self.much.min(1.0), ..self })
    }

    fn less(self, by: f32) -> Option<Self> {
        Some(Self { much: self.much - by, ..self }).filter(|s| s.much > 0.0)
    }

    /// Lets time go by. Nothing is left once it is over.
    pub fn after(self, days: f32, guard: Option<Guard>, wet: f32) -> Option<Self> {
        if guard.is_some_and(|g| g.cure.helps(self.ail)) {
            return self.less(days * REMEDY);
        }
        if matches!(self.ail.def().free, Free::Drying(to) if wet <= to) {
            return self.less(days * DRIED);
        }
        Some(Self { much: (self.much + days * MORE).min(1.0), ..self })
    }

    /// After so much water, as a part of a full pot.
    pub fn watered(self, by: f32) -> Option<Self> {
        if self.ail.def().free == Free::Washing { self.less(by * WASHED) } else { Some(self) }
    }

    /// After the worst leaves were taken off.
    pub fn picked(self) -> Option<Self> {
        self.less(PICKED)
    }

    /// Whether picking off leaves helps.
    pub fn can_pick(self) -> bool {
        self.ail.def().free == Free::Picking
    }

    /// Health it takes in a day, and how fast the plant still grows.
    pub fn hurts(self) -> f32 {
        self.ail.def().hurts * self.much
    }
    pub fn slows(self) -> f32 {
        1.0 - SLOWS * self.much
    }
}

/// Something against them. One package is for one pot, but for ladybugs, which go to its neighbours too.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cure {
    Soap,
    Neem,
    Traps,
    Copper,
    Rescue,
    Ladybugs,
}

/// What it comes in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Package {
    Spray,
    Cards,
    Bottle,
    Jar,
}

pub struct CureDef {
    /// What a save calls it. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    /// In a few words, for the bag.
    pub about: &'static str,
    /// And in a few more, for the shop.
    pub more: &'static str,
    pub price: u32,
    pub against: &'static [Ail],
    /// How long nothing of that kind comes back.
    pub days: f32,
    /// Metres it also works around the plant.
    pub reach: f32,
    package: Package,
    colour: u32,
    label: u32,
}

/// The longest that any of them works, in days.
pub const MOST_DAYS: f32 = 10.0;

impl Cure {
    /// (Their order goes over the wire. New ones go last.)
    pub const ALL: [Cure; 6] = [Cure::Soap, Cure::Neem, Cure::Traps, Cure::Copper, Cure::Rescue, Cure::Ladybugs];

    pub fn def(self) -> &'static CureDef {
        match self {
            Cure::Soap => &CureDef { id: "soap", name: "INSECT SOAP", about: "AGAINST APHIDS, SPIDER MITES AND MEALYBUGS", more: "A MILD SPRAY AGAINST BUGS THAT SIT ON THE LEAVES: APHIDS, SPIDER MITES AND MEALYBUGS.", price: 2, against: &[Ail::Aphids, Ail::Mites, Ail::Mealybugs], days: 4.0, reach: 0.0, package: Package::Spray, colour: 0xe9f1f2, label: 0x4aa3b8 },
            Cure::Neem => &CureDef { id: "neem", name: "NEEM OIL", about: "AGAINST SPIDER MITES, MEALYBUGS AND MILDEW", more: "OIL FROM THE SEEDS OF A TREE. IT HELPS AGAINST SPIDER MITES, MEALYBUGS AND POWDERY MILDEW.", price: 4, against: &[Ail::Mites, Ail::Mealybugs, Ail::Mildew], days: 7.0, reach: 0.0, package: Package::Spray, colour: 0xb7842b, label: 0xf2e6b8 },
            Cure::Traps => &CureDef { id: "traps", name: "STICKY TRAPS", about: "AGAINST FUNGUS GNATS", more: "A YELLOW CARD THAT STANDS IN THE SOIL. FUNGUS GNATS FLY TO IT AND STAY THERE.", price: 3, against: &[Ail::Gnats], days: MOST_DAYS, reach: 0.0, package: Package::Cards, colour: 0xf0c419, label: 0x3b3b34 },
            Cure::Copper => &CureDef { id: "copper", name: "COPPER SPRAY", about: "AGAINST MILDEW AND LEAF SPOT", more: "STOPS WHAT GROWS ON LEAVES: POWDERY MILDEW AND LEAF SPOT.", price: 4, against: &[Ail::Mildew, Ail::LeafSpot], days: 7.0, reach: 0.0, package: Package::Spray, colour: 0x3a78a8, label: 0xe08a4a },
            Cure::Rescue => &CureDef { id: "rescue", name: "ROOT RESCUE", about: "AGAINST ROOT ROT", more: "GOOD MICROBES THAT EAT WHAT EATS THE ROOTS. FOR PLANTS THAT STOOD IN WATER.", price: 5, against: &[Ail::RootRot], days: 8.0, reach: 0.0, package: Package::Bottle, colour: 0x7b3f52, label: 0xf3ead2 },
            Cure::Ladybugs => &CureDef { id: "ladybugs", name: "LADYBUGS", about: "THEY EAT APHIDS, MITES AND MEALYBUGS, ALSO ON PLANTS NEARBY", more: "A JAR OF THEM. THEY EAT APHIDS, SPIDER MITES AND MEALYBUGS, AND FLY TO THE PLANTS AROUND AS WELL.", price: 7, against: &[Ail::Aphids, Ail::Mites, Ail::Mealybugs], days: 8.0, reach: 1.5, package: Package::Jar, colour: 0xcfe3e0, label: 0xc8261c },
        }
    }

    /// Whether it is heard when it is used.
    pub fn sprays(self) -> bool {
        self.def().package == Package::Spray
    }

    pub fn helps(self, ail: Ail) -> bool {
        self.def().against.contains(&ail)
    }

    /// Where the mist leaves a spray bottle, and what its trigger turns about.
    pub const NOZZLE: Vec3 = Vec3::new(0.0, 0.163, 0.042);
    pub const HINGE: Vec3 = Vec3::new(0.0, 0.15, 0.022);

    /// The trigger of a spray bottle, hanging from its hinge.
    pub fn trigger(self) -> Shape {
        let v = Vec3::new;
        let mut s = Shape::default();
        s.block(v(-0.004, -0.04, 0.0), v(0.004, 0.004, 0.007), hex(self.def().label), 0.002, false);
        s.block(v(-0.004, -0.046, 0.003), v(0.004, -0.036, 0.012), hex(self.def().label), 0.002, false);
        s
    }

    /// Its package, standing.
    pub fn pile(self) -> Pile {
        let mut pile = self.package();
        if self.sprays() {
            let mut trigger = self.trigger();
            for p in &mut trigger.pos {
                *p = (Vec3::from_array(*p) + Self::HINGE).to_array();
            }
            pile.entry(Look::Glaze).or_default().join(trigger);
        }
        pile
    }

    /// The same without the trigger, which moves in a hand.
    pub fn package(self) -> Pile {
        let v = Vec3::new;
        let d = self.def();
        let (body, label) = (hex(d.colour), hex(d.label));
        let mut s = Shape::default();
        match d.package {
            Package::Spray => {
                s.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.032, 0.0), (0.036, 0.006), (0.036, 0.1), (0.028, 0.125), (0.013, 0.14), (0.013, 0.15), (0.0, 0.15)], body, 32);
                s.lathe(Vec3::ZERO, &[(0.0365, 0.025), (0.0368, 0.026), (0.0368, 0.09), (0.0365, 0.091)], label, 32);
                // The head and its nozzle.
                let grey = hex(0x3d4448);
                s.block(v(-0.012, 0.148, -0.03), v(0.012, 0.176, 0.026), grey, 0.004, false);
                s.block(v(-0.005, 0.156, 0.024), v(0.005, 0.17, 0.04), label, 0.002, false);
            }
            Package::Cards => {
                for (i, lean) in [-0.012, 0.0, 0.012].into_iter().enumerate() {
                    let z = lean * 1.2;
                    s.block(v(-0.036 + lean, 0.05, z - 0.001), v(0.036 + lean, 0.16 + i as f32 * 0.008, z + 0.001), body, 0.0, false);
                }
                s.block(v(-0.05, 0.0, -0.022), v(0.05, 0.075, 0.022), label, 0.003, false);
                s.block(v(-0.036, 0.02, 0.0215), v(0.036, 0.055, 0.023), body, 0.0, false);
            }
            Package::Bottle => {
                s.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.036, 0.0), (0.04, 0.006), (0.04, 0.09), (0.034, 0.108), (0.016, 0.118), (0.016, 0.128), (0.0, 0.128)], body, 32);
                s.lathe(Vec3::ZERO, &[(0.0405, 0.022), (0.0408, 0.023), (0.0408, 0.08), (0.0405, 0.081)], label, 32);
                s.lathe(Vec3::ZERO, &[(0.0, 0.124), (0.02, 0.124), (0.02, 0.146), (0.0, 0.148)], hex(0x2f3a33), 24);
            }
            Package::Jar => {
                s.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.036, 0.0), (0.04, 0.006), (0.04, 0.085), (0.034, 0.098), (0.0, 0.098)], body, 32);
                s.lathe(Vec3::ZERO, &[(0.0, 0.096), (0.037, 0.096), (0.037, 0.115), (0.0, 0.117)], hex(0x6b5a3c), 32);
                for i in 0..14 {
                    let (a, y) = (i as f32 * 2.4, 0.014 + (i * 5 % 14) as f32 * 0.0055);
                    let out = v(a.cos(), 0.0, a.sin());
                    ladybug(&mut s, out * 0.0395 + Vec3::Y * y, out, 0.0075);
                }
            }
        }
        Pile::from([(Look::Glaze, s)])
    }
}

/// The remedy a plant was given, and for how many more days it works.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Guard {
    pub cure: Cure,
    pub left: f32,
}

impl Guard {
    pub fn new(cure: Cure) -> Self {
        Self { cure, left: cure.def().days }
    }

    pub fn after(self, days: f32) -> Option<Self> {
        Some(Self { left: self.left - days, ..self }).filter(|g| g.left > 0.0)
    }

    /// Numbers from outside, made to be possible.
    pub fn sane(self) -> Option<Self> {
        (self.left.is_finite() && self.left > 0.0).then_some(Self { left: self.left.min(self.cure.def().days), ..self })
    }
}

/// What comes to a plant at one look: always the same for the same plant at the same time.
pub fn comes(s: &SpeciesDef, at: &Place, guard: Option<Guard>, seed: u32, look: u32) -> Option<Ail> {
    let mut dice = Dice::new(seed.wrapping_mul(31).wrapping_add(look.wrapping_mul(7_919)) | 1);
    // (The first throws are too much like the number it began with.)
    (0..4).for_each(|_| { dice.roll(); });
    Ail::ALL.into_iter().filter(|a| dice.roll() < a.comes(s, at)).find(|a| guard.is_none_or(|g| !g.cure.helps(*a)))
}

/// Whether it goes to a plant beside it at one look.
pub fn spreads(sick: Sick, seed: u32, look: u32) -> bool {
    let mut dice = Dice::new(seed.wrapping_mul(131).wrapping_add(look.wrapping_mul(104_729)) | 1);
    (0..4).for_each(|_| { dice.roll(); });
    dice.roll() < SPREADS * sick.ail.def().spreads * sick.much
}

/// What is seen of it, in steps: more than that is not drawn anew.
pub fn step(sick: Option<Sick>, guard: Option<Guard>) -> (Option<(Ail, u8)>, Option<Cure>) {
    const STEPS: f32 = 6.0;
    (sick.map(|s| (s.ail, (s.much * STEPS).ceil() as u8)), guard.map(|g| g.cure))
}

fn ladybug(s: &mut Shape, at: Vec3, up: Vec3, r: f32) {
    let side = up.any_orthonormal_vector();
    s.ball(at, r, hex(0xc8261c), 10, 0.75);
    s.ball(at + side * r * 0.8, r * 0.5, hex(0x17130f), 8, 0.8);
    for k in [-0.4, 0.45] {
        s.ball(at + up * r * 0.62 + side.cross(up) * r * k, r * 0.26, hex(0x17130f), 6, 0.8);
    }
}

/// A flat spot on a leaf, seen from both sides.
fn spot(s: &mut Shape, at: Vec3, up: Vec3, r: f32, colour: Vec3, dice: &mut Dice) {
    const CORNERS: usize = 9;
    /// So far off the leaf that the two do not flicker through one another.
    const OFF: f32 = 0.0012;
    let (x, y) = (up.any_orthonormal_vector(), up.cross(up.any_orthonormal_vector()));
    let edge: Vec<Vec3> = (0..CORNERS).map(|i| { let a = i as f32 * TAU / CORNERS as f32; (x * a.cos() + y * a.sin()) * r * (0.7 + dice.roll() * 0.4) }).collect();
    for up in [up, -up] {
        let mut put = |p: Vec3| s.point(at + p + up * OFF * (1.0 + r * 60.0), up, Vec2::ZERO, x, colour);
        let middle = put(Vec3::ZERO);
        let all: Vec<u32> = edge.iter().map(|p| put(*p)).collect();
        for i in 0..CORNERS {
            s.tri(middle, all[i], all[(i + 1) % CORNERS]);
        }
    }
}

/// Places on the leaves, or on the stems of what has none, and which way each looks.
fn places(pile: &Pile, many: usize, dice: &mut Dice) -> Vec<(Vec3, Vec3)> {
    let Some(shape) = [Look::Leaf, Look::Stem, Look::Petal, Look::Fruit].iter().filter_map(|l| pile.get(l)).find(|s| !s.is_empty()) else { return Vec::new() };
    let corners = |t: usize| [0, 1, 2].map(|k| shape.idx[t * 3 + k] as usize);
    let size = |t: usize| { let [a, b, c] = corners(t).map(|i| Vec3::from_array(shape.pos[i])); (b - a).cross(c - a).length() };
    let faces = shape.idx.len() / 3;
    (0..many).map(|_| {
        // The largest of a few, for there is more room on it.
        let t = (0..4).map(|_| ((dice.roll() * faces as f32) as usize).min(faces - 1)).max_by(|a, b| size(*a).total_cmp(&size(*b))).unwrap_or(0);
        let all = corners(t);
        let mean = |of: &[[f32; 3]]| all.iter().map(|i| Vec3::from_array(of[*i])).sum::<Vec3>() / 3.0;
        (mean(&shape.pos), mean(&shape.nor).normalize_or(Vec3::Y))
    }).collect()
}

/// Puts what is seen of it on a plant that is drawn already. The soil is `high` above the foot of the pot
/// and `wide` from its middle to its edge.
pub fn mark(pile: &mut Pile, sick: Option<Sick>, guard: Option<Guard>, seed: u32, high: f32, wide: f32) {
    let mut dice = Dice::new(seed.wrapping_add(977));
    let (mut bodies, mut flat) = (Shape::default(), Shape::default());
    if let Some(Sick { ail, much }) = sick {
        let many = |least: f32, most: f32| (least + (most - least) * much) as usize;
        match ail {
            Ail::Aphids => for (at, up) in places(pile, many(12.0, 70.0), &mut dice) {
                let side = up.any_orthonormal_vector();
                for k in 0..4 {
                    let a = k as f32 * 1.7 + dice.roll();
                    let r = 0.0038 + dice.roll() * 0.002;
                    bodies.ball(at + up * r * 0.6 + (side * a.cos() + side.cross(up) * a.sin()) * 0.0095 * (k as f32 * 0.4 + 0.2), r, hex(if k == 3 { 0x5d6b1f } else { 0xc9dc5a }), 6, 0.8);
                }
            },
            Ail::Mites => {
                let all = places(pile, many(40.0, 170.0), &mut dice);
                for (at, up) in &all {
                    bodies.ball(*at + *up * 0.002, 0.0034, hex(0xb0341a), 6, 0.8);
                }
                // Threads between leaves that are near one another.
                const SPAN: std::ops::Range<f32> = 0.02..0.09;
                let pairs = all.iter().enumerate().flat_map(|(i, a)| all[i + 1..].iter().map(move |b| (a.0, b.0))).filter(|(a, b)| SPAN.contains(&a.distance(*b)));
                for (a, b) in pairs.take(many(20.0, 150.0)) {
                    let sag = (a + b) * 0.5 - Vec3::Y * a.distance(b) * 0.06;
                    bodies.tube(&[a, sag, b], 4, None, |_| 0.0006, |_| hex(0xe6e6e0));
                }
            }
            Ail::Mealybugs => for (at, up) in places(pile, many(10.0, 55.0), &mut dice) {
                for _ in 0..4 {
                    let r = 0.004 + dice.roll() * 0.0035;
                    let about = Vec3::new(dice.roll() - 0.5, dice.roll() - 0.5, dice.roll() - 0.5) * 0.009;
                    flat.ball(at + up * r * 0.5 + about, r, hex(0xf6f4ee), 6, 0.8);
                }
            },
            // (They fly: `scene.rs` moves them.)
            Ail::Gnats => {}
            Ail::Mildew => for (at, up) in places(pile, many(24.0, 130.0), &mut dice) {
                spot(&mut flat, at, up, 0.006 + dice.roll() * 0.009, hex(0xe9ebe4), &mut dice);
            },
            Ail::LeafSpot => for (at, up) in places(pile, many(18.0, 90.0), &mut dice) {
                let r = 0.004 + dice.roll() * 0.006;
                spot(&mut flat, at, up, r * 1.5, hex(0xd9b93a), &mut dice);
                spot(&mut flat, at + up * 0.0007, up, r, hex(0x5a3418), &mut dice);
                spot(&mut flat, at - up * 0.0007, up, r, hex(0x5a3418), &mut dice);
            },
            Ail::RootRot => for i in 0..many(6.0, 16.0) {
                let (a, r) = (i as f32 * 2.4, wide.min(0.09) * 0.55 * dice.roll());
                spot(&mut flat, Vec3::new(a.cos() * r, high + 0.006, a.sin() * r), Vec3::Y, 0.008 + dice.roll() * 0.012, hex(if i % 3 == 0 { 0xb9b79a } else { 0x3a2413 }), &mut dice);
            },
        }
    }
    // All of them make the leaves pale and yellow, which is seen from across the room.
    if let (Some(s), Some(leaves)) = (sick, pile.get_mut(&Look::Leaf)) {
        const PALES: f32 = 0.45;
        let (to, by) = (hex(0xc4b84e), PALES * s.much);
        for c in &mut leaves.col {
            for (x, to) in c.iter_mut().zip(to.to_array()) {
                *x += (to - *x) * by;
            }
        }
    }
    match guard.map(|g| g.cure) {
        Some(Cure::Ladybugs) => for (at, up) in places(pile, 5, &mut dice) {
            ladybug(&mut bodies, at + up * 0.003, up, 0.006);
        },
        Some(Cure::Traps) => {
            let at = Vec3::new(wide * 0.62, high, wide * 0.3);
            bodies.block(at + Vec3::new(-0.0015, -0.01, -0.0015), at + Vec3::new(0.0015, 0.06, 0.0015), hex(0x4b4a42), 0.0, false);
            bodies.block(at + Vec3::new(-0.022, 0.03, -0.001), at + Vec3::new(0.022, 0.085, 0.001), hex(0xf0c419), 0.0, false);
            for _ in 0..9 {
                bodies.ball(at + Vec3::new((dice.roll() - 0.5) * 0.036, 0.036 + dice.roll() * 0.044, 0.0012), 0.0016, hex(0x17130f), 6, 0.8);
            }
        }
        _ => {}
    }
    for (look, shape) in [(Look::Fruit, bodies), (Look::Petal, flat)] {
        if !shape.is_empty() {
            pile.entry(look).or_default().join(shape);
        }
    }
}

/// One of the gnats, as large as the eye needs it.
pub fn gnat() -> Shape {
    let mut s = Shape::default();
    s.ball(Vec3::ZERO, 0.0034, hex(0x14110e), 6, 0.8);
    s.ball(Vec3::new(0.0, 0.0018, -0.002), 0.0022, hex(0x5a5a56), 6, 0.3);
    s
}

/// How many there are over a pot, at most; and where one is at a time, from the middle of the soil.
pub const GNATS: usize = 9;
pub fn flies(i: usize, t: f32, wide: f32) -> Vec3 {
    let k = i as f32;
    let (a, b) = (t * (1.3 + k * 0.17) + k * 2.1, t * (2.1 + k * 0.11) + k * 1.3);
    let r = wide * (0.5 + 0.4 * (b * 0.7).sin());
    Vec3::new(a.cos() * r, 0.05 + 0.035 * (b * 1.3).sin() + k * 0.006, (a * 1.21).sin() * r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plants::Species;

    #[test]
    fn each_has_a_remedy_and_a_name_of_its_own() {
        for a in Ail::ALL {
            assert!(a.cures().count() > 0, "{a:?}");
            assert!(a.cures().all(|c| a.def().fix.contains(c.def().name)), "{a:?}");
            assert_eq!(Ail::ALL.iter().filter(|b| b.def().id == a.def().id).count(), 1);
        }
        for c in Cure::ALL {
            assert!(c.def().days <= MOST_DAYS && !c.def().against.is_empty());
            assert_eq!(Cure::ALL.iter().filter(|b| b.def().id == c.def().id).count(), 1);
            assert!(!c.pile().is_empty());
        }
    }

    /// How many come to a hundred plants in ten days.
    fn many(at: Place, s: Species, what: Option<Ail>, guard: Option<Guard>) -> usize {
        (0..100).flat_map(|seed| (0..40).map(move |look| (seed, look))).filter_map(|(seed, look)| comes(s.def(), &at, guard, seed, look)).filter(|a| what.is_none_or(|w| w == *a)).count()
    }

    #[test]
    fn good_care_keeps_most_of_them_away() {
        let good = || Place { wet: 0.6, light: 0.8, health: 1.0, airy: 0.0 };
        let cared = many(good(), Species::Basil, None, None);
        // About one plant in ten has something within three days.
        assert!((15..90).contains(&cared), "{cared}");
        assert!(many(Place { wet: 1.2, ..good() }, Species::Basil, Some(Ail::RootRot), None) > 200);
        assert!(many(Place { wet: 1.2, airy: 1.0, ..good() }, Species::Basil, Some(Ail::RootRot), None) == 0);
        assert!(many(Place { wet: 0.1, ..good() }, Species::Basil, Some(Ail::Mites), None) > 60);
        assert!(many(Place { light: 0.1, ..good() }, Species::Basil, Some(Ail::Mildew), None) > 50);
        assert_eq!(many(good(), Species::Basil, Some(Ail::Aphids), Some(Guard::new(Cure::Soap))), 0);
    }

    #[test]
    fn all_of_them_are_seen_on_every_kind_of_plant() {
        for s in Species::ALL {
            let clean = crate::plants::sample(s);
            for ail in Ail::ALL {
                let mut sick = crate::plants::sample(s);
                mark(&mut sick, Some(Sick { ail, much: 1.0 }), None, 3, 0.1, 0.08);
                let size = |p: &Pile| p.values().map(|s| s.idx.len()).sum::<usize>();
                assert!(size(&sick) > size(&clean) || ail == Ail::Gnats, "{ail:?} on {s:?}");
                assert!(sick.values().flat_map(|s| &s.pos).flatten().all(|x| x.is_finite()));
            }
        }
    }
}
