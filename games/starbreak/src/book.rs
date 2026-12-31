//! What there is: ten skies, twelve hulls, ten bosses, four ships and fourteen things to fit.

use bevy::math::Vec3;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

// ---- Skies --------------------------------------------------------------------------------

pub struct Sky {
    pub name: &'static str,
    pub about: &'static str,
    /// Who comes, each with its share of a hundred.
    pub foes: &'static [(Hull, u32)],
}

pub const SKIES: [Sky; 10] = {
    use Hull::*;
    [
        Sky { name: "DEPARTURE", about: "TEAL NIGHT OVER THE ORBITAL LIFTS", foes: &[(Kite, 55), (Wasp, 33), (Gunship, 12)] },
        Sky { name: "STRATOSPHERE", about: "ABOVE THE LAST CLOUDS, UNDER A RINGED WORLD", foes: &[(Kite, 32), (Wasp, 30), (Diver, 16), (Raider, 12), (Gunship, 10)] },
        Sky { name: "SHIPGRAVE", about: "THE HULKS OF AN OLD WAR", foes: &[(Wasp, 26), (Raider, 22), (Hornet, 20), (Talon, 18), (Gunship, 14)] },
        Sky { name: "THE BELT", about: "UMBER DUST AND TURNING ROCK", foes: &[(Mine, 30), (Kite, 24), (Talon, 18), (Diver, 14), (Bulwark, 14)] },
        Sky { name: "BLOOM", about: "THE GREEN LIGHT OF THE SEED PODS", foes: &[(Hornet, 26), (Skater, 24), (Pulsar, 16), (Diver, 18), (Wasp, 16)] },
        Sky { name: "FROSTLINE", about: "ICE TO THE EDGE OF THE WORLD", foes: &[(Bulwark, 24), (Skater, 24), (Raider, 20), (Talon, 20), (Gunship, 12)] },
        Sky { name: "FOUNDRY", about: "SOOT AND POURED SLAG", foes: &[(Railship, 18), (Mine, 24), (Hornet, 22), (Wasp, 20), (Gunship, 16)] },
        Sky { name: "BLACKWATER", about: "INK VIOLET, ALMOST NO LIGHT", foes: &[(Skater, 26), (Pulsar, 20), (Raider, 22), (Diver, 20), (Bulwark, 12)] },
        Sky { name: "CITADEL", about: "THE STEEL OF THE OUTER WALL", foes: &[(Railship, 22), (Bulwark, 22), (Talon, 24), (Pulsar, 14), (Gunship, 18)] },
        Sky { name: "STARBREAK", about: "THE STAR ITSELF", foes: &[(Hornet, 22), (Railship, 16), (Pulsar, 18), (Talon, 22), (Skater, 22)] },
    ]
};

// ---- Hulls --------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Hull {
    Kite,
    Wasp,
    Gunship,
    Mine,
    Railship,
    Hornet,
    Bulwark,
    Raider,
    Diver,
    Talon,
    Skater,
    Pulsar,
}

pub struct Nature {
    pub name: &'static str,
    pub about: &'static str,
    pub life: f32,
    /// How near a shot must come, in metres.
    pub size: f32,
    pub squad: u8,
    pub worth: u32,
    /// Seconds to its first volley, and between volleys.
    pub fires: (f32, f32),
}

impl Hull {
    pub const ALL: [Self; 12] = [Self::Kite, Self::Wasp, Self::Gunship, Self::Mine, Self::Railship, Self::Hornet, Self::Bulwark, Self::Raider, Self::Diver, Self::Talon, Self::Skater, Self::Pulsar];

    pub const fn nature(self) -> Nature {
        let (name, about, life, size, squad, worth, fires) = match self {
            Self::Kite => ("KITE", "SWAYS, IN ROWS", 3.0, 1.7, 4, 20, (2.2, 9.0)),
            Self::Wasp => ("WASP", "ONE QUICK BOLT", 3.0, 1.6, 2, 30, (2.4, 1.7)),
            Self::Gunship => ("GUNSHIP", "THREE WIDE", 16.0, 3.0, 1, 120, (2.8, 2.0)),
            Self::Mine => ("MINE", "A FAN OF BOLTS", 6.0, 2.0, 1, 50, (2.5, 2.6)),
            Self::Railship => ("RAILSHIP", "ONE LINE, AND IT IS FAST", 20.0, 3.2, 1, 150, (3.0, 2.8)),
            Self::Hornet => ("HORNET", "FLIES RIGHT AT YOU", 2.0, 1.4, 3, 30, (99.0, 99.0)),
            Self::Bulwark => ("BULWARK", "A SHIELD: FOUR HITS OF ANY SIZE", 13.0, 2.6, 1, 110, (3.0, 2.4)),
            Self::Raider => ("RAIDER", "FROM BEHIND", 6.0, 1.8, 1, 60, (3.0, 1.9)),
            Self::Diver => ("DIVER", "FROM ABOVE AND BELOW", 4.0, 1.7, 2, 50, (1.5, 1.2)),
            Self::Talon => ("TALON", "TWIN GUNS", 6.0, 1.9, 2, 60, (2.6, 2.1)),
            Self::Skater => ("SKATER", "SWINGS WIDE", 4.0, 1.8, 2, 50, (2.0, 1.5)),
            Self::Pulsar => ("PULSAR", "TURNING ARMS", 14.0, 2.3, 1, 120, (2.8, 1.5)),
        };
        Nature { name, about, life, size, squad, worth, fires }
    }
    /// Those a RAM PROW breaks.
    pub fn small(self) -> bool {
        self.nature().size < 2.0
    }
    /// How long its volley is drawn before it comes.
    pub fn warns(self) -> f32 {
        match self {
            Self::Railship => 0.9,
            Self::Mine | Self::Pulsar | Self::Talon | Self::Gunship => 0.5,
            _ => 0.0,
        }
    }
}

// ---- Bosses -------------------------------------------------------------------------------

/// One attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Move {
    /// Every gun fires so many aimed bolts, one after another.
    Aimed(u8),
    /// Every gun fires at one marked place.
    Pincer,
    /// Two sheets of light with a safe lane between them.
    Fork,
    /// A fan, and two more beside it.
    Volley,
    /// A spiral that turns back halfway.
    Rewind(u8),
    /// A fork, and a sheet through the marked column.
    Cage,
    /// The hull comes at you and goes back.
    Ram,
    /// A ring of bolts with a gap.
    Ring(u8),
    /// An aimed fan, so many bolts each side.
    Fan(u8),
    /// A spiral of so many arms.
    Spiral(u8),
    /// A searchlight sweeps through your place.
    Sweep,
    /// A sheet of light along your row.
    Beam,
    /// Along your row and your column.
    Cross,
    /// Escorts, from behind and from above and below.
    Launch(u8),
    Mines(u8),
    /// Every gun fires so many bolts outward.
    Burst(u8),
}

impl Move {
    /// Seconds of warning.
    pub fn warning(self) -> f32 {
        match self {
            Self::Aimed(_) | Self::Fan(_) | Self::Burst(_) | Self::Launch(_) | Self::Mines(_) => 0.7,
            Self::Pincer | Self::Volley | Self::Ring(_) => 0.8,
            Self::Rewind(_) | Self::Spiral(_) => 0.9,
            Self::Fork | Self::Cage | Self::Ram | Self::Sweep | Self::Beam | Self::Cross => 1.35,
        }
    }
    /// Seconds it lasts once it strikes.
    pub fn lasts(self) -> f32 {
        match self {
            Self::Aimed(n) => n as f32 * 0.32,
            Self::Pincer | Self::Volley => 0.95,
            Self::Fork | Self::Cage | Self::Beam | Self::Cross => 0.75,
            Self::Rewind(_) | Self::Spiral(_) => 3.4,
            Self::Ram => 1.7,
            Self::Sweep => 1.8,
            Self::Burst(_) => 0.6,
            Self::Ring(_) | Self::Fan(_) | Self::Launch(_) | Self::Mines(_) => 0.3,
        }
    }
    pub fn sheets(self) -> bool {
        matches!(self, Self::Fork | Self::Cage | Self::Beam | Self::Cross)
    }
}

pub struct Boss {
    pub name: &'static str,
    pub about: &'static str,
    pub worth: u32,
    /// Its guns: where, and their life. It looks along +Z, at you.
    pub guns: &'static [(Vec3, f32)],
    pub heart: (Vec3, f32),
    /// The attack that is its own, which others learn later.
    pub habit: Move,
    pub script: [&'static [Move]; 3],
    /// How near its hull comes when it rams.
    pub wide: f32,
}

pub const ORRERY: usize = 2;
/// How far out the ORRERY's pods turn.
pub const ORBIT: f32 = 11.0;

pub const BOSSES: [Boss; 10] = {
    use Move::*;
    [
        Boss { name: "FORTRESS", about: "IT RAMS DOWN YOUR ROW. LEAVE THE ROW.", worth: 400, guns: &[(v(-12.0, 4.0, 2.0), 40.0), (v(12.0, 4.0, 2.0), 40.0), (v(0.0, -7.5, 5.0), 30.0)], heart: (v(0.0, 1.0, 7.0), 100.0), habit: Ram, script: [&[Aimed(3), Ram, Aimed(2), Mines(3)], &[Ring(14), Ram, Fan(2)], &[Ram, Ring(18), Fan(3), Ram, Mines(4)]], wide: 6.5 },
        Boss { name: "DREADNOUGHT", about: "A SEARCHLIGHT SWEEPS THROUGH YOUR PLACE. BE WHERE IT WAS.", worth: 600, guns: &[(v(-8.0, 5.0, 4.0), 27.0), (v(8.0, 5.0, 4.0), 27.0), (v(-8.0, -4.0, 4.0), 27.0), (v(8.0, -4.0, 4.0), 27.0)], heart: (v(0.0, 0.5, 9.0), 112.0), habit: Sweep, script: [&[Aimed(2), Spiral(2), Aimed(3), Launch(2)], &[Sweep, Spiral(3), Fan(3)], &[Sweep, Spiral(4), Beam, Launch(3)]], wide: 6.0 },
        Boss { name: "ORRERY", about: "FOUR PODS ROUND A RING. SHEETS OF LIGHT CROSS ON YOU.", worth: 800, guns: &[(v(ORBIT, 0.0, 0.0), 26.0), (v(0.0, ORBIT, 0.0), 26.0), (v(-ORBIT, 0.0, 0.0), 26.0), (v(0.0, -ORBIT, 0.0), 26.0)], heart: (v(0.0, 0.0, 3.0), 116.0), habit: Cross, script: [&[Burst(3), Launch(2), Aimed(2), Cross], &[Ring(16), Cross, Spiral(3)], &[Ring(20), Cross, Spiral(5), Launch(3)]], wide: 6.0 },
        Boss { name: "PIKE", about: "ALL GUNS CLOSE ON ONE MARKED PLACE. LEAVE IT.", worth: 1_000, guns: &[(v(-9.0, 3.5, 1.0), 26.0), (v(9.0, 3.5, 1.0), 26.0), (v(-5.5, -4.0, 4.0), 26.0), (v(5.5, -4.0, 4.0), 26.0)], heart: (v(0.0, 0.0, 11.0), 118.0), habit: Pincer, script: [&[Pincer, Ram, Aimed(2)], &[Fan(3), Pincer, Beam], &[Pincer, Ram, Ring(16), Pincer]], wide: 5.0 },
        Boss { name: "LOOM", about: "TWO SHEETS WITH A LANE BETWEEN. HOLD THE LANE.", worth: 1_200, guns: &[(v(-13.0, 7.5, 1.0), 27.0), (v(13.0, 7.5, 1.0), 27.0), (v(-13.0, -7.5, 1.0), 27.0), (v(13.0, -7.5, 1.0), 27.0)], heart: (v(0.0, 0.0, 3.0), 120.0), habit: Fork, script: [&[Fork, Mines(3), Aimed(3)], &[Fork, Spiral(3), Launch(2)], &[Sweep, Fork, Fan(4), Cross]], wide: 7.0 },
        Boss { name: "HARRIER", about: "THREE FANS, EACH BESIDE THE LAST. KEEP MOVING.", worth: 1_400, guns: &[(v(-7.0, -0.5, 5.0), 27.0), (v(7.0, -0.5, 5.0), 27.0), (v(-15.0, 2.0, -3.0), 27.0), (v(15.0, 2.0, -3.0), 27.0)], heart: (v(0.0, 1.0, 7.0), 122.0), habit: Volley, script: [&[Volley, Launch(3), Ram], &[Ring(18), Volley, Sweep], &[Volley, Cross, Launch(3), Pincer]], wide: 6.0 },
        Boss { name: "GYRE", about: "ITS SPIRAL TURNS BACK HALFWAY. SO MUST YOU.", worth: 1_600, guns: &[(v(-8.5, 8.5, 1.0), 27.0), (v(8.5, 8.5, 1.0), 27.0), (v(-8.5, -8.5, 1.0), 27.0), (v(8.5, -8.5, 1.0), 27.0)], heart: (v(0.0, 0.0, 4.0), 124.0), habit: Rewind(4), script: [&[Rewind(3), Burst(3), Fork], &[Rewind(4), Beam, Mines(4)], &[Rewind(5), Sweep, Pincer, Ring(18)]], wide: 7.0 },
        Boss { name: "ECLIPSE", about: "A LANE, AND YOUR COLUMN BURNS TOO. SLIDE ALONG.", worth: 1_800, guns: &[(v(-14.0, 2.0, 0.0), 20.0), (v(14.0, 2.0, 0.0), 20.0), (v(-11.0, 9.0, 0.0), 20.0), (v(11.0, 9.0, 0.0), 20.0), (v(-10.0, -7.0, 2.0), 20.0), (v(10.0, -7.0, 2.0), 20.0)], heart: (v(0.0, 0.0, 6.0), 126.0), habit: Cage, script: [&[Cage, Aimed(2), Volley, Launch(2)], &[Rewind(4), Cage, Pincer, Sweep], &[Cage, Rewind(5), Volley, Cross, Ram]], wide: 7.0 },
        Boss { name: "IMPERATOR", about: "DODGE THE PINCER, THEN LEAVE THE MARKED ROW.", worth: 2_200, guns: &[(v(-13.0, 6.0, 2.0), 32.0), (v(13.0, 6.0, 2.0), 32.0), (v(-8.0, -6.0, 5.0), 27.0), (v(8.0, -6.0, 5.0), 27.0)], heart: (v(0.0, 2.0, 8.0), 132.0), habit: Pincer, script: [&[Launch(2), Pincer, Ram], &[Fork, Volley, Mines(3)], &[Cage, Ram, Pincer, Launch(3)]], wide: 7.0 },
        Boss { name: "HELIOS", about: "THE STAR'S OWN SHIP. TURN WITH IT, THEN SLIP THE CAGE.", worth: 2_600, guns: &[(v(-10.0, 0.0, 2.0), 30.0), (v(10.0, 0.0, 2.0), 30.0), (v(0.0, 9.0, 2.0), 30.0), (v(0.0, -9.0, 2.0), 30.0)], heart: (v(0.0, 0.0, 6.0), 145.0), habit: Rewind(5), script: [&[Sweep, Rewind(3), Aimed(2)], &[Spiral(4), Fork, Volley], &[Rewind(5), Cage, Sweep, Ring(18)]], wide: 7.0 },
    ]
};

// ---- Fits and ships -----------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fit {
    Fork,
    Lance,
    Cell,
    Burst,
    Quick,
    Darts,
    Wing,
    Mirror,
    Tide,
    Ram,
    Split,
    Needles,
    Heavy,
    Last,
    /// Not a fit: a patch for the hull.
    Patch,
}

impl Fit {
    pub const ALL: [Self; 14] = [Self::Fork, Self::Lance, Self::Cell, Self::Burst, Self::Quick, Self::Darts, Self::Wing, Self::Mirror, Self::Tide, Self::Ram, Self::Split, Self::Needles, Self::Heavy, Self::Last];
    pub fn name(self) -> &'static str {
        self.words().0
    }
    /// Its name, what it does, and what a second one adds.
    pub fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Fork => ("FORK CANNON", "TWO MORE BARRELS", "AND TWO MORE"),
            Self::Lance => ("PHASE LANCE", "SHOTS GO THROUGH WHAT THEY HIT", "AND THROUGH SHIELDS"),
            Self::Cell => ("PULSE CELL", "A PULSE FOR FEWER GRAZES, AND ONE MORE HELD", "FEWER STILL"),
            Self::Burst => ("CHAIN BURST", "WHAT BREAKS HURTS WHAT IS NEAR", "WIDER AND HARDER"),
            Self::Quick => ("QUICK LOAD", "FIRES FASTER", "FASTER STILL"),
            Self::Darts => ("SEEKER DARTS", "EVERY GRAZE SENDS A DART", "TWO DARTS"),
            Self::Wing => ("WINGMAN", "A DRONE FLIES BESIDE YOU AND FIRES", "ONE ON EACH SIDE"),
            Self::Mirror => ("MIRROR SKIN", "A ROLL SENDS BOLTS NEAR YOU BACK", "FROM FARTHER OFF"),
            Self::Tide => ("TIDE ENGINE", "BOLTS NEAR YOU SLOW DOWN", "SLOWER STILL"),
            Self::Ram => ("RAM PROW", "SMALL SHIPS BREAK ON YOU, NOT YOU ON THEM", "BIG ONES FEEL IT TOO"),
            Self::Split => ("SPLIT PULSE", "A PULSE GOES OFF TWICE", "AND HITS HARDER"),
            Self::Needles => ("NEEDLE RAIN", "EVERY SIXTH VOLLEY ADDS SEEKING NEEDLES", "EVERY FOURTH"),
            Self::Heavy => ("HEAVY WATER", "SHOTS HIT HARDER, A LITTLE SLOWER", "HARDER STILL"),
            Self::Last => ("LAST LIGHT", "ON YOUR LAST HIT, YOUR SHOTS COUNT DOUBLE", "ON YOUR LAST TWO"),
            Self::Patch => ("PATCH", "ONE HIT OF HULL BACK", ""),
        }
    }
}

pub struct Ship {
    pub name: &'static str,
    pub about: &'static str,
    /// Bosses broken in all flights before it opens.
    pub opens: i64,
    pub hull: u8,
    /// Metres a second, and how fast it gets there (1/s).
    pub speed: f32,
    pub quick: f32,
    /// How near a bolt must pass to count.
    pub graze: f32,
    pub fit: Option<Fit>,
    /// Seconds nothing can touch it in a roll.
    pub hides: f32,
}

pub const SHIPS: [Ship; 4] = [
    Ship { name: "LARK", about: "TURNS THE MOMENT YOU DO. STARTS WITH A FORK CANNON.", opens: 0, hull: 4, speed: 25.0, quick: 14.0, graze: 2.3, fit: Some(Fit::Fork), hides: 0.42 },
    Ship { name: "HERON", about: "A WIDER DANGER RING, AND SEEKER DARTS FOR EACH GRAZE.", opens: 2, hull: 4, speed: 23.0, quick: 9.0, graze: 3.4, fit: Some(Fit::Darts), hides: 0.42 },
    Ship { name: "ANVIL", about: "HEAVY. IT DRIFTS, BUT SMALL SHIPS BREAK ON ITS RAM PROW.", opens: 5, hull: 5, speed: 22.0, quick: 4.0, graze: 2.5, fit: Some(Fit::Ram), hides: 0.40 },
    Ship { name: "WRAITH", about: "ONE HIT LESS, A PULSE AT EVERY NEW SKY, AND ITS ROLL HIDES IT LONGER.", opens: 10, hull: 3, speed: 27.0, quick: 12.0, graze: 2.3, fit: None, hides: 0.75 },
];
