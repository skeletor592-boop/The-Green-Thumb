//! What the encyclopedia says of each plant.

use super::Species;

/// Which part of the encyclopedia a plant is in: what sort of plant it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chapter {
    Trees,
    Shrubs,
    Herbs,
    Vegetables,
    Flowers,
    Climbers,
    Creepers,
    Succulents,
    Ferns,
}

impl Chapter {
    pub const ALL: [Chapter; 9] = [Chapter::Trees, Chapter::Shrubs, Chapter::Herbs, Chapter::Vegetables, Chapter::Flowers, Chapter::Climbers, Chapter::Creepers, Chapter::Succulents, Chapter::Ferns];

    pub fn name(self) -> &'static str {
        match self {
            Chapter::Trees => "TREES",
            Chapter::Shrubs => "SHRUBS",
            Chapter::Herbs => "HERBS",
            Chapter::Vegetables => "VEGETABLES",
            Chapter::Flowers => "FLOWERS",
            Chapter::Climbers => "CLIMBERS",
            Chapter::Creepers => "CREEPERS",
            Chapter::Succulents => "SUCCULENTS",
            Chapter::Ferns => "FERNS",
        }
    }

    /// Its plants, by their names.
    pub fn plants(self) -> Vec<Species> {
        let mut all: Vec<Species> = Species::ALL.into_iter().filter(|s| s.entry().chapter == self).collect();
        all.sort_by_key(|s| s.def().name);
        all
    }
}

pub struct Entry {
    pub chapter: Chapter,
    /// What botanists call it, and where it grows by itself.
    pub latin: &'static str,
    pub home: &'static str,
    pub about: &'static str,
    /// How to do well with it in this house.
    pub tip: &'static str,
}

impl Species {
    pub fn entry(self) -> Entry {
        use Chapter::*;
        let (chapter, latin, home, about, tip) = match self {
            Species::Basil => (Herbs, "OCIMUM BASILICUM", "TROPICAL ASIA AND AFRICA", "AN HERB THAT LOVES WARMTH. THE SMELL COMES FROM OIL IN TINY GLANDS ON ITS LEAVES.", "PICK IT OFTEN: IT GROWS BACK BUSHIER EVERY TIME."),
            Species::Tomato => (Vegetables, "SOLANUM LYCOPERSICUM", "WESTERN SOUTH AMERICA", "BOTANISTS CALL ITS FRUIT A BERRY. IN EUROPE IT WAS GROWN FOR SHOW LONG BEFORE ANYBODY DARED TO EAT IT.", "THIRSTY AND FOND OF SUN: A LARGE POT BY A SOUTH WINDOW, OR OUT ON THE DECK."),
            Species::Mint => (Herbs, "MENTHA", "EUROPE AND ASIA", "MINT SPREADS BY RUNNERS UNDER THE SOIL AND TAKES OVER ANY BED IT IS LET INTO. IN A POT IT BEHAVES.", "LESS SUN THAN OTHER HERBS WILL DO, BUT NEVER LET IT DRY OUT."),
            Species::Lettuce => (Vegetables, "LACTUCA SATIVA", "THE MEDITERRANEAN", "PEOPLE HAVE GROWN IT SINCE ANCIENT EGYPT. THE OUTER LEAVES ARE THE OLDEST, THE HEART IS THE YOUNGEST.", "THE CHEAPEST SEED AND QUICK TO SELL: GOOD FOR A FIRST DOLLAR."),
            Species::Carrot => (Vegetables, "DAUCUS CAROTA", "CENTRAL ASIA", "THE ROOT IS THE PLANT'S STORE OF SUGAR. THE FIRST ONES THAT WERE GROWN WERE PURPLE AND YELLOW, NOT ORANGE.", "HARVESTING TAKES THE WHOLE ROOT, SO IT BEGINS ALMOST FROM THE START AGAIN."),
            Species::Strawberry => (Creepers, "FRAGARIA", "EUROPE AND THE AMERICAS", "THE RED PART IS NOT THE FRUIT: THOSE ARE THE LITTLE SEEDS ON THE OUTSIDE, AROUND TWO HUNDRED OF THEM.", "LOVELY IN A HANGING POT, WHERE THE BERRIES HANG OVER THE RIM."),
            Species::Chili => (Shrubs, "CAPSICUM ANNUUM", "MEXICO", "THE HEAT KEEPS ANIMALS WITH TEETH AWAY. BIRDS CANNOT TASTE IT, AND CARRY THE SEEDS ABROAD.", "NEEDS ALMOST AS MUCH SUN AS A LEMON. A GROW LIGHT SAVES IT IN A DIM ROOM."),
            Species::Lemon => (Trees, "CITRUS LIMON", "ASIA", "A SMALL TREE THAT IS NEVER QUITE BARE: FLOWERS AND FRUIT CAN HANG ON IT AT THE SAME TIME.", "SLOW, BUT NOTHING SELLS FOR MORE. ONCE IT IS GROWN IT BEARS AGAIN AND AGAIN."),
            Species::Sunflower => (Flowers, "HELIANTHUS ANNUUS", "NORTH AMERICA", "YOUNG BUDS FOLLOW THE SUN FROM EAST TO WEST. A FLOWER THAT IS OPEN STAYS FACING EAST.", "TALL: LEAVE ROOM ABOVE IT, SO THE FLOOR IS BETTER THAN A SHELF."),
            Species::Lavender => (Shrubs, "LAVANDULA", "THE MEDITERRANEAN", "IT GROWS ON DRY, STONY HILLS. THE LEAVES ARE SILVERY TO KEEP THE SUN OFF.", "WATER IT SELDOM. MORE LAVENDER DIES OF WET FEET THAN OF THIRST."),
            Species::Daisy => (Flowers, "LEUCANTHEMUM", "EUROPE", "EVERY DAISY IS HUNDREDS OF FLOWERS: THE YELLOW MIDDLE IS FULL OF THEM, AND EACH WHITE PETAL IS ONE TOO.", "CUT THE BUNCH AND NEW FLOWERS COME WITHIN TWO DAYS OR SO."),
            Species::Tulip => (Flowers, "TULIPA", "CENTRAL ASIA", "IN HOLLAND IN 1637 A SINGLE BULB COULD COST AS MUCH AS A HOUSE. THEN NOBODY WANTED THEM ANY MORE.", "FIVE GROW IN ONE POT. SELL THEM IN FLOWER: THEY ARE NOT FOR PICKING."),
            Species::Rose => (Shrubs, "ROSA", "MOSTLY ASIA", "THE THORNS ARE REALLY PRICKLES: THEY GROW ON THE SKIN AND SNAP OFF. THE OLDEST ROSE BUSH IS SAID TO BE OVER 700 YEARS OLD.", "THE SUNNIEST SPOT THERE IS, AND EVEN WATER. ROSES PAY WELL."),
            Species::Monstera => (Climbers, "MONSTERA DELICIOSA", "MEXICO TO PANAMA", "YOUNG LEAVES ARE WHOLE. THE HOLES COME WITH AGE AND LET LIGHT THROUGH TO THE LEAVES BELOW.", "MEDIUM LIGHT IS PLENTY. GIVE IT A LARGE POT AND SPACE ALL ROUND."),
            Species::SnakePlant => (Succulents, "DRACAENA TRIFASCIATA", "WEST AFRICA", "IT OPENS ITS PORES AT NIGHT, SO AS NOT TO LOSE WATER IN THE HEAT OF THE DAY.", "THE ONE FOR A DARK CORNER. FORGET TO WATER IT AND IT WILL NOT MIND."),
            Species::Aloe => (Succulents, "ALOE VERA", "ARABIA", "ITS THICK LEAVES ARE FULL OF A JELLY THAT HOLDS WATER THROUGH MONTHS WITHOUT RAIN.", "BRIGHT LIGHT AND VERY LITTLE WATER. LET THE SOIL DRY IN BETWEEN."),
            Species::Pothos => (Climbers, "EPIPREMNUM AUREUM", "THE SOCIETY ISLANDS", "IN THE WILD IT CLIMBS TREES AND GROWS LEAVES AS LONG AS AN ARM. INDOORS THEY STAY SMALL.", "HANG IT FROM A HOOK AND LET IT TRAIL. IT PUTS UP WITH ANY LIGHT."),
            Species::Fern => (Ferns, "NEPHROLEPIS EXALTATA", "TROPICAL FORESTS", "FERNS ARE OLDER THAN FLOWERS, AND OLDER THAN DINOSAURS. THEY SPREAD BY SPORES AS FINE AS DUST.", "SHADE AND DAMP SOIL. THE BATHROOM SUITS IT WELL."),
            Species::SpiderPlant => (Creepers, "CHLOROPHYTUM COMOSUM", "SOUTHERN AFRICA", "IT SENDS OUT LITTLE COPIES OF ITSELF ON LONG STALKS. WHERE ONE TOUCHES SOIL IT TAKES ROOT.", "HARD TO KILL, AND BEST ON A HIGH SHELF OR A HOOK."),
            Species::Cactus => (Succulents, "PARODIA", "SOUTH AMERICA", "THE SPINES ARE LEAVES THAT GAVE UP ON BEING GREEN. THEY SHADE THE STEM AND KEEP THIRSTY ANIMALS OFF.", "FULL SUN, AND ALMOST NO WATER. PATIENCE BRINGS A RING OF PINK FLOWERS."),
        };
        Entry { chapter, latin, home, about, tip }
    }
}
