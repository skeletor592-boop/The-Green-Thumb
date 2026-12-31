//! What each marble is like to roll: heavier, springier, quicker, and some with a power of their
//! own that comes back after a while. In the order of [`crate::marbles::DESIGNS`].

use crate::physics::Power;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    pub role: &'static str,
    pub about: &'static str,
    /// Times the usual: speed of rolling, how quickly it gets there, height of a jump, hold on the
    /// ground, pull of the ground.
    pub top: f32,
    pub push: f32,
    pub jump: f32,
    pub grip: f32,
    pub weight: f32,
    /// Times the usual: how quickly it stops with the stick let go, and steering in the air.
    pub stop: f32,
    pub air: f32,
    /// Added to what the ground gives back.
    pub bounce: f32,
    /// Times how close a gem must be to be taken.
    pub reach: f32,
    /// Times how fast it must go to break through things.
    pub smash: f32,
    /// Rolls on ice as on stone.
    pub sure: bool,
    /// Lasers and blades do nothing to it.
    pub proof: bool,
    /// Times what a clock takes off.
    pub clocks: f32,
    /// A power it always has, and the seconds until it has it again.
    pub own: Option<(Power, f32)>,
}

pub const PLAIN: Nature = Nature { role: "ALL-ROUNDER", about: "NO TRICKS. JUST YOU", top: 1.0, push: 1.0, jump: 1.0, grip: 1.0, weight: 1.0, stop: 1.0, air: 1.0, bounce: 0.0, reach: 1.0, smash: 1.0, sure: false, proof: false, clocks: 1.0, own: None };

const fn own(role: &'static str, about: &'static str, power: Power, seconds: f32) -> Nature {
    Nature { role, about, own: Some((power, seconds)), ..PLAIN }
}

pub const NATURES: [Nature; 32] = [
    PLAIN,
    Nature { role: "NIMBLE", about: "TURNS AND STOPS QUICKER THAN ANY OTHER", push: 1.25, grip: 1.3, top: 0.95, ..PLAIN },
    Nature { role: "HEAVYWEIGHT", about: "HARD TO STOP. BREAKS GLASS AT HALF THE SPEED", weight: 1.25, top: 1.12, push: 0.9, jump: 1.05, smash: 0.5, ..PLAIN },
    Nature { role: "FLOATER", about: "LIGHT AS AIR AND BOUNCES LIKE YOU WOULD THINK", weight: 0.68, bounce: 0.45, push: 0.95, ..PLAIN },
    Nature { role: "GRIPPER", about: "HOLDS THE ROAD IN EVERY TURN", grip: 1.6, push: 1.15, ..PLAIN },
    Nature { smash: 0.7, ..own("STUBBORN", "STOMPS THE GROUND, AND WHATEVER IS ON IT", Power::Stomp, 5.0) },
    Nature { role: "BREAKER", about: "GOES THROUGH GLASS AS IF IT WERE NOT THERE", smash: 0.25, top: 1.06, weight: 1.1, ..PLAIN },
    Nature { role: "PLANET", about: "SMALL GRAVITY OF ITS OWN: GEMS COME TO IT", reach: 2.2, weight: 0.88, ..PLAIN },
    Nature { role: "BOUNCER", about: "NEVER LANDS ONLY ONCE", bounce: 0.6, jump: 1.12, ..PLAIN },
    Nature { role: "SPRINTER", about: "AT FULL SPEED BEFORE THE OTHERS HAVE STARTED", push: 1.5, ..PLAIN },
    own("RACER", "A SURGE FORWARD, AGAIN AND AGAIN", Power::Surge, 9.0),
    own("HOPPER", "A HUGE LEAP WHEREVER YOU ARE, EVEN IN THE AIR", Power::Leap, 8.0),
    Nature { role: "ICE-BORN", about: "ICE HOLDS IT LIKE STONE", sure: true, push: 1.1, ..PLAIN },
    Nature { role: "BOULDER", about: "SLOW TO WAKE, THEN NOTHING CATCHES IT", weight: 1.3, top: 1.25, push: 0.7, jump: 1.1, smash: 0.4, ..PLAIN },
    Nature { role: "WATCHER", about: "SEES GEMS AND TAKES THEM FROM AFAR", reach: 3.0, ..PLAIN },
    own("DANCER", "HERE, THEN SUDDENLY THERE", Power::Blink, 9.0),
    Nature { role: "FIREPROOF", about: "LASERS AND BLADES DO NOT EVEN TICKLE", proof: true, push: 1.05, ..PLAIN },
    Nature { push: 1.1, ..own("SHORT CIRCUIT", "BLINKS AHEAD MORE OFTEN THAN MOST", Power::Blink, 6.5) },
    Nature { weight: 0.8, ..own("DRIFTER", "FALLS AS SLOWLY AS IT LIKES", Power::Feather, 7.0) },
    Nature { role: "TIMEKEEPER", about: "CLOCKS TAKE OFF TWICE AS MUCH", clocks: 2.0, push: 1.08, ..PLAIN },
    own("WALL CRAWLER", "UP WALLS AND ALONG CEILINGS", Power::Climb, 12.0),
    Nature { bounce: 0.2, ..own("SMASHER", "STOMPS AS OFTEN AS IT LIKES", Power::Stomp, 2.0) },
    Nature { role: "GIANT", about: "THE FASTEST ROLLER OF THEM ALL. GOOD LUCK STOPPING", weight: 1.2, top: 1.4, push: 0.85, jump: 1.05, ..PLAIN },
    Nature { jump: 1.1, ..own("GLIDER", "ONE LONG GLIDE AFTER ANOTHER", Power::Feather, 5.0) },
    Nature { role: "MIDAS", about: "TAKES EVERYTHING WITHIN REACH, AND CLOCKS LOVE IT", reach: 2.5, clocks: 1.5, top: 1.08, ..PLAIN },
    Nature { proof: true, ..own("LIVE WIRE", "CLINGS TO ANYTHING. LASERS FEED IT", Power::Climb, 9.0) },
    Nature { role: "CHAMPION", about: "A LITTLE BETTER AT EVERYTHING", top: 1.1, push: 1.15, jump: 1.1, grip: 1.2, reach: 1.5, ..PLAIN },
    Nature { proof: true, ..own("PHANTOM", "NOT QUITE THERE: BLINKS, AND LASERS MISS", Power::Blink, 6.0) },
    Nature { top: 1.15, ..own("THOROUGHBRED", "FAST, AND THEN IT SURGES", Power::Surge, 7.0) },
    own("ROCKET", "LIFTS OFF ON ITS OWN FIRE", Power::Jet, 9.0),
    Nature { weight: 1.12, top: 1.15, smash: 0.3, reach: 4.0, ..own("DEVOURER", "PULLS IN EVERY GEM NEARBY. STOMPS LIKE A FALLING STAR", Power::Stomp, 3.0) },
    Nature { push: 1.2, jump: 1.1, grip: 1.2, ..own("LEGEND", "JETS, AND IS BETTER AT EVERYTHING BESIDES", Power::Jet, 6.5) },
];

pub fn nature(design: u8) -> Nature {
    NATURES[design as usize % NATURES.len()]
}

impl Nature {
    /// The marble as the player has set it up for themselves.
    pub fn own_feel(s: &crate::save::Settings) -> Self {
        Self { weight: s.feel_weight, push: s.feel_push, stop: s.feel_stop, air: s.feel_air, grip: s.feel_grip, ..PLAIN }
    }

    /// For the garage: what is not as usual.
    pub fn traits(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (what, k) in [("TOP SPEED", self.top), ("PICK-UP", self.push), ("JUMP", self.jump), ("GRIP", self.grip), ("WEIGHT", self.weight), ("BOUNCE", 1.0 + self.bounce)] {
            let by = ((k - 1.0) * 100.0).round() as i32;
            if by != 0 {
                out.push(format!("{by:+}% {what}"));
            }
        }
        for (what, is) in [("BREAKS THINGS EASILY", self.smash < 1.0), ("GEMS FROM AFAR", self.reach > 1.0), ("HOLDS ON ICE", self.sure), ("LASER PROOF", self.proof), ("BETTER CLOCKS", self.clocks > 1.0)] {
            if is {
                out.push(what.into());
            }
        }
        out
    }

    pub fn plain(&self) -> bool {
        *self == PLAIN
    }
}
