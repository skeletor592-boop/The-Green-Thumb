//! New plants from old ones: how each kind is propagated, how long its pieces take to get roots, and the
//! small plants that come out of a culture jar. Also the two tools for it.

use crate::plants::{Chapter, Species};

pub mod looks;

/// How old a cutting is as a plant, and one that comes out of a culture jar: both have a head start on a seed.
pub const HEAD_START: f32 = 0.22;
/// How old a plant has to be to have a piece to spare, and how far that sets it back.
pub const OLD_ENOUGH: f32 = 0.55;
pub const SETS_BACK: f32 = 0.08;
/// And how well it has to be.
pub const WELL_ENOUGH: f32 = 0.5;
/// Plantlets that come of one piece in a culture jar.
pub const PLANTLETS: u8 = 3;
/// Days from a clean piece to those.
const MULTIPLIES: f32 = 3.5;
/// Days until a plantlet is used to the open air, where that is moist, and where it is dry.
const HARDENS: f32 = 1.5;
const HARDENS_DRY: f32 = 3.0;
/// How much faster roots come where it is warm and moist, and with rooting powder.
pub const MOIST_HELPS: f32 = 2.0;
pub const POWDER_HELPS: f32 = 2.0;
/// More light than that burns a plantlet that has just left its jar.
pub const HARSH: f32 = 0.62;

/// How more of a plant are made.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// A tip with a few leaves, cut under a knot.
    Stem,
    /// A single leaf.
    Leaf,
    /// A small one at the foot of the old one, which has a few roots already.
    Offset,
    /// A small one at the end of a runner or a flower stem.
    Plantlet,
    /// A part of the clump, with its roots.
    Division,
    /// Only from seed.
    Seed,
}

impl Way {
    pub fn name(self) -> &'static str {
        match self {
            Way::Stem => "STEM CUTTING",
            Way::Leaf => "LEAF CUTTING",
            Way::Offset => "OFFSET",
            Way::Plantlet => "PLANTLET",
            Way::Division => "DIVISION",
            Way::Seed => "SEED",
        }
    }

    /// Days until it has roots, in soil or water of middling warmth.
    fn days(self) -> f32 {
        match self {
            Way::Stem => 2.0,
            Way::Leaf => 3.0,
            Way::Offset | Way::Plantlet | Way::Division | Way::Seed => 1.0,
        }
    }

    /// For the encyclopedia.
    fn how(self, water: bool) -> &'static str {
        match self {
            Way::Stem if water => "CUT A TIP WITH THE SHEARS. IT ROOTS IN A JAR OF WATER OR IN DAMP SOIL.",
            Way::Stem => "CUT A PIECE WITH THE SHEARS. IT ROOTS IN DAMP SOIL AND ROTS IN WATER.",
            Way::Leaf => "CUT A LEAF WITH THE SHEARS. IT TAKES ITS TIME TO ROOT IN DAMP SOIL.",
            Way::Offset => "CUT OFF A PUP FROM ITS FOOT. IT SOON ROOTS IN DAMP SOIL.",
            Way::Plantlet => "CUT OFF A BABY PLANT. IT SOON ROOTS IN A JAR OF WATER OR IN DAMP SOIL.",
            Way::Division => "DIVIDE IT: A PART WITH ITS OWN ROOTS SOON GROWS ON IN DAMP SOIL.",
            Way::Seed => "ONLY FROM SEED.",
        }
    }
}

impl Species {
    /// How more of them are made.
    pub fn way(self) -> Way {
        use Species::*;
        match self {
            Parsley | Cilantro | Dill | Chili | Sunflower | Daisy | Marigold | Poppy | Zinnia | Pansy | Cosmos | MorningGlory | LivingStones | Pine | Palm | Ginkgo | GoldenBarrel | Foxglove => Way::Seed,
            SnakePlant | Moonshine | Jade | TricolorJade | Echeveria => Way::Leaf,
            Aloe | Haworthia | Agave | Bromeliad | StaghornFern => Way::Offset,
            SpiderPlant | Strawberry | MothOrchid => Way::Plantlet,
            Chives | Calathea | Alocasia | WhiteAlocasia | Anthurium | BatFlower | PrayerPlant | Stromanthe | PitcherPlant | VenusFlytrap | BirdOfParadise | CorpseFlower | Peony => Way::Division,
            other => match other.entry().chapter {
                Chapter::Vegetables => Way::Seed,
                Chapter::Grasses | Chapter::Bulbs | Chapter::Ferns => Way::Division,
                _ => Way::Stem,
            },
        }
    }

    /// Whether its pieces get roots in plain water. (Those that store water rot in it.)
    pub fn roots_in_water(self) -> bool {
        matches!(self.way(), Way::Stem | Way::Plantlet) && self.entry().chapter != Chapter::Succulents && self != Species::DragonFruit
    }

    /// How it is done, for the encyclopedia.
    pub fn how_to_propagate(self) -> &'static str {
        self.way().how(self.roots_in_water())
    }

    /// Whether it gets untidy if nobody trims it: not trees, and nothing that stays as it is for years.
    pub fn gets_untidy(self) -> bool {
        !self.is_tree() && self.entry().chapter != Chapter::Succulents
    }
}

/// What a new plant is at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// A piece of another plant that is getting roots.
    Cutting,
    /// A clean piece in a culture jar, which becomes several.
    Culture,
    /// Out of that jar, and not used to dry air and sun yet.
    Soft,
}

impl Stage {
    /// (Their order goes over the wire and into saves. New ones go last.)
    pub const ALL: [Stage; 3] = [Stage::Cutting, Stage::Culture, Stage::Soft];
}

/// A plant that does not grow yet, for it has something else to do first.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Young {
    pub stage: Stage,
    /// 0 at the beginning, 1 when that is done.
    pub far: f32,
    /// Plantlets in a culture jar.
    pub left: u8,
}

/// What it is like where a young plant stands.
#[derive(Clone, Copy, Debug)]
pub struct Cradle {
    /// Warm and moist: in a greenhouse or a propagator.
    pub moist: bool,
    pub powder: bool,
    /// Its soil or its jar has water.
    pub wet: bool,
    pub light: f32,
}

impl Young {
    pub fn new(stage: Stage) -> Self {
        Self { stage, far: 0.0, left: if stage == Stage::Culture { PLANTLETS } else { 1 } }
    }

    /// What it becomes in so many days.
    pub fn after(self, species: Species, days: f32, at: Cradle) -> Self {
        let warm = if at.moist { MOIST_HELPS } else { 1.0 };
        let rate = match self.stage {
            _ if !at.wet => 0.0,
            Stage::Cutting => warm * if at.powder { POWDER_HELPS } else { 1.0 } / species.way().days(),
            Stage::Culture => 1.0 / MULTIPLIES,
            Stage::Soft => 1.0 / if at.moist { HARDENS } else { HARDENS_DRY },
        };
        Self { far: (self.far + days * rate).min(1.0), ..self }
    }

    /// What its health loses in a day because of where it stands.
    pub fn hurts(self, at: Cradle) -> f32 {
        const DRY_AIR: f32 = 0.14;
        const BURNS: f32 = 0.25;
        if self.stage != Stage::Soft || at.moist {
            return 0.0;
        }
        DRY_AIR * (1.0 - self.far) + if at.light > HARSH { BURNS } else { 0.0 }
    }

    pub fn ready(self) -> bool {
        self.far >= 1.0
    }

    /// For the card of the plant.
    pub fn says(self, species: Species) -> String {
        let part = (self.far * 100.0).floor();
        match self.stage {
            Stage::Cutting if self.ready() => "HAS ROOTS: DIG IT OUT AND POT IT".into(),
            Stage::Cutting => format!("{}, {part:.0}% ROOTED", species.way().name()),
            Stage::Culture if self.ready() => format!("{} PLANTLET{} READY", self.left, if self.left == 1 { "" } else { "S" }),
            Stage::Culture => format!("MULTIPLYING, {part:.0}%"),
            Stage::Soft => format!("PLANTLET, {part:.0}% HARDENED OFF"),
        }
    }

    /// Numbers from outside, made to be possible.
    pub fn sane(self) -> Option<Self> {
        self.far.is_finite().then_some(Self { far: self.far.clamp(0.0, 1.0), left: self.left.clamp(1, PLANTLETS), ..self })
    }
}

/// Tools that one always has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gear {
    /// Moves plants from one place to another.
    Shovel,
    /// Takes cuttings, and trims what is overgrown.
    Shears,
    /// Nothing: what is in the hand is put away. It is among the tools so that it can lie in a box like them.
    Hands,
    /// Takes the weeds out of a bed.
    Rake,
}

impl Gear {
    /// Radians that what goes into the earth is tipped forward in the hand: level, and a little towards the ground.
    pub const POINTS: f32 = -(std::f32::consts::FRAC_PI_2 + 0.22);

    /// Whether it goes into the earth, and so is held with its point away from whoever has it.
    pub fn digs(self) -> bool {
        matches!(self, Gear::Shovel | Gear::Rake)
    }

    /// (Their order goes over the wire. New ones go last.)
    pub const ALL: [Gear; 4] = [Gear::Shovel, Gear::Shears, Gear::Hands, Gear::Rake];

    /// What a save calls it. Never change one.
    pub fn id(self) -> &'static str {
        match self {
            Gear::Shovel => "shovel",
            Gear::Shears => "shears",
            Gear::Hands => "hands",
            Gear::Rake => "rake",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Gear::Shovel => "HAND SHOVEL",
            Gear::Shears => "SHEARS",
            Gear::Hands => "HANDS",
            Gear::Rake => "RAKE",
        }
    }

    /// For the bag.
    pub fn about(self) -> &'static str {
        match self {
            Gear::Shovel => "DIGS UP A PLANT WITH ITS ROOTS, TO MOVE IT TO ANOTHER POT OR BED",
            Gear::Shears => "TAKES CUTTINGS, AND TRIMS WHAT IS OVERGROWN",
            Gear::Hands => "MOVE POTS AND SHELVES, HARVEST, AND OPEN THINGS",
            Gear::Rake => "TAKES THE WEEDS OUT OF FLOWER BEDS",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warmth_and_powder_make_roots_come_sooner() {
        let at = Cradle { moist: false, powder: false, wet: true, light: 0.5 };
        let days = |at: Cradle| {
            let (mut y, mut n) = (Young::new(Stage::Cutting), 0);
            while !y.ready() && n < 1000 {
                (y, n) = (y.after(Species::Pothos, 0.05, at), n + 1);
            }
            n
        };
        let plain = days(at);
        let helped = [Cradle { moist: true, ..at }, Cradle { powder: true, ..at }, Cradle { moist: true, powder: true, ..at }].map(days);
        assert!(helped[0] < plain && helped[1] < plain && helped[2] < helped[0]);
        assert_eq!(days(Cradle { wet: false, ..at }), 1000, "nothing roots in dust");
    }

    #[test]
    fn a_plantlet_fresh_out_of_its_jar_minds_dry_air_and_sun() {
        let soft = Young::new(Stage::Soft);
        let dry = Cradle { moist: false, powder: false, wet: true, light: 0.4 };
        assert!(soft.hurts(dry) > 0.0 && soft.hurts(Cradle { light: 0.9, ..dry }) > soft.hurts(dry));
        assert_eq!(soft.hurts(Cradle { moist: true, ..dry }), 0.0);
    }

    #[test]
    fn what_stores_water_does_not_root_in_it() {
        for s in Species::ALL {
            assert!(!s.roots_in_water() || matches!(s.way(), Way::Stem | Way::Plantlet), "{s:?}");
            assert!(!s.how_to_propagate().is_empty());
        }
        assert!(!Species::Cactus.roots_in_water() && Species::Pothos.roots_in_water());
    }
}
