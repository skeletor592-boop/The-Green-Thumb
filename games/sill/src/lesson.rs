//! The tutorial: an empty house to practise in, and one thing to do at a time. Each step is over
//! when the player has done it, however they went about it. Their own house waits meanwhile.

use crate::{
    house::House,
    keys::Do,
    light::Light,
    plants::Species,
    play::{Heard, Play, Plant, Pours, SPEEDS, Tool},
};
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Look,
    Walk,
    Place,
    Fill,
    Sow,
    Water,
    Card,
    Carry,
    Refill,
    Lamp,
    Time,
    Harvest,
    Over,
}

impl Step {
    pub const ALL: [Step; 13] = [Step::Look, Step::Walk, Step::Place, Step::Fill, Step::Sow, Step::Water, Step::Card, Step::Carry, Step::Refill, Step::Lamp, Step::Time, Step::Harvest, Step::Over];

    pub fn title(self) -> &'static str {
        match self {
            Step::Look => "LOOK AROUND",
            Step::Walk => "WALK",
            Step::Place => "SET OUT A POT",
            Step::Fill => "FILL IT WITH SOIL",
            Step::Sow => "SOW A SEED",
            Step::Water => "WATER IT",
            Step::Card => "SEE HOW IT IS DOING",
            Step::Carry => "MOVE THE POT",
            Step::Refill => "FILL THE WATERING CAN",
            Step::Lamp => "LIGHT A LAMP",
            Step::Time => "LET TIME PASS",
            Step::Harvest => "HARVEST",
            Step::Over => "THAT IS ALL THERE IS TO IT",
        }
    }

    /// What to do. `key` says what to press for something, on the device that is in use.
    pub fn says(self, key: impl Fn(Do) -> String, pad: bool) -> String {
        // With a controller, tools come one after the other.
        let tool = |what: Do| if pad { format!("PRESS {} OR {} UNTIL THE TOOL IS CHOSEN", key(Do::LastTool), key(Do::NextTool)) } else { format!("PRESS {}", key(what)) };
        let kinds = if pad { format!("{} AND {}", key(Do::LastKind), key(Do::NextKind)) } else { "THE MOUSE WHEEL".into() };
        let used = key(Do::Use);
        match self {
            Step::Look => format!("MOVE {} TO LOOK AROUND THE HOUSE.", if pad { "THE RIGHT STICK" } else { "THE MOUSE" }),
            Step::Walk if pad => format!("WALK WITH THE LEFT STICK. PRESS {} TO HURRY.", key(Do::Hurry)),
            Step::Walk => format!("WALK WITH {} {} {} {}. HOLD {} TO HURRY.", key(Do::Forward), key(Do::Left), key(Do::Back), key(Do::Right), key(Do::Hurry)),
            Step::Place => format!("{} FOR POTS. LOOK AT A TABLE, A SHELF OR THE FLOOR AND PRESS {used}. GREEN MEANS THAT IT FITS. {kinds} CHOOSES ANOTHER POT.", tool(Do::Pots)),
            Step::Fill => format!("{} FOR SOIL. LOOK AT THE POT AND HOLD {used} UNTIL IT IS FULL.", tool(Do::Soil)),
            Step::Sow => format!("{} FOR SEEDS. CHOOSE A PLANT WITH {kinds}, LOOK AT THE POT AND PRESS {used}. EACH SAYS WHAT LIGHT IT LIKES.", tool(Do::Seeds)),
            Step::Water => format!("{} FOR THE CAN. LOOK AT THE POT AND HOLD {used}. STOP BEFORE THE SOIL IS SOAKED: ROOTS NEED AIR TOO.", tool(Do::Water)),
            Step::Card => "KEEP LOOKING AT THE POT. THE CARD BESIDE IT SHOWS WATER, LIGHT AND HEALTH. DRY OR DARK FOR LONG, A PLANT SUFFERS.".into(),
            Step::Carry => format!("{} FOR YOUR HANDS. PRESS {used} TO PICK THE POT UP, AND AGAIN TO SET IT DOWN. BRIGHT PLACES ARE BY THE WINDOWS.", tool(Do::Hands)),
            Step::Refill => format!("THE CAN IS NEARLY EMPTY. TAKE IT TO THE KITCHEN OR BATHROOM SINK, LOOK AT THE TAP AND HOLD {used}."),
            Step::Lamp => format!("PRESS {} INSIDE A ROOM FOR ITS LAMP. THE ONE IN THE SUNROOM HELPS PLANTS GROW.", key(Do::Lamp)),
            Step::Time => format!("PRESS {} FOR FASTER TIME, AND WATCH THE SEED COME UP. {} SLEEPS UNTIL MORNING.", key(Do::Faster), key(Do::Sleep)),
            Step::Harvest => format!("SOME DAYS LATER IT IS RIPE. LOOK AT THE PLANT AND PRESS {}. IT WILL GROW BACK.", key(Do::Harvest)),
            Step::Over => format!("{} TAKES A PLANT OR A POT AWAY, AND {} BRINGS IT BACK. PRESS {used} TO GO TO THE MENU AND BEGIN YOUR OWN HOUSE.", key(Do::Remove), key(Do::Undo)),
        }
    }
}

/// Soil that will do, and water that will.
const FULL: f32 = 0.97;
const DAMP: f32 = 0.45;
/// How long somebody looks at the card, and how long "well done" stands there, in seconds.
const READING: f32 = 4.0;
const PRAISE: f32 = 1.3;

pub struct Lesson {
    at: usize,
    /// Since the step was done; nothing before that.
    done: Option<f32>,
    /// How far they have turned and walked in this step, and for how long they have read.
    turned: f32,
    walked: f32,
    read: f32,
    /// A pot was picked up in this step.
    lifted: bool,
    was: (f32, f32, Vec3, usize, u32),
}

fn marks(p: &Play) -> (f32, f32, Vec3, usize, u32) {
    (p.yaw, p.pitch, p.feet, p.lamps.len(), p.harvests)
}

impl Lesson {
    /// The house to practise in: bright, and with nothing in it.
    pub fn begin(house: &House, light: &Light) -> (Self, Play) {
        let mut play = Play::new(house, light);
        play.pots.clear();
        play.tool = Tool::Hands;
        (Self { at: 0, done: None, turned: 0.0, walked: 0.0, read: 0.0, lifted: false, was: marks(&play) }, play)
    }

    pub fn step(&self) -> Step {
        Step::ALL[self.at]
    }

    /// Which step it is, of how many.
    pub fn number(&self) -> (usize, usize) {
        (self.at + 1, Step::ALL.len())
    }

    pub fn praised(&self) -> bool {
        self.done.is_some()
    }

    /// The next step, whether or not this one was done.
    pub fn skip(&mut self, play: &mut Play) {
        self.go(self.at + 1, play);
    }

    fn go(&mut self, to: usize, play: &mut Play) {
        *self = Self { at: to.min(Step::ALL.len() - 1), done: None, turned: 0.0, walked: 0.0, read: 0.0, lifted: false, was: marks(play) };
        match self.step() {
            Step::Refill => play.can = play.can.min(0.15),
            Step::Harvest => {
                // Not everything that can be sown bears something: then it is a tomato.
                play.speed = 0;
                if let Some(pot) = play.pots.iter_mut().find(|p| p.plant.is_some()) {
                    let was = pot.plant.as_ref().map_or(Species::Tomato, |p| p.species);
                    pot.plant = Some(Plant::new(if was.def().harvest.is_some() { was } else { Species::Tomato }, 1.0, 5));
                    pot.wet = pot.wet.max(DAMP);
                }
            }
            Step::Over => play.speed = 0,
            _ => {}
        }
    }

    /// Looks at what the player did in this frame. False once they are through.
    pub fn watch(&mut self, play: &mut Play, used: bool, dt: f32) -> bool {
        let now = marks(play);
        self.turned += (now.0 - self.was.0).abs() + (now.1 - self.was.1).abs();
        self.walked += now.2.distance(self.was.2);
        (self.was.0, self.was.1, self.was.2) = (now.0, now.1, now.2);
        self.lifted |= play.carried.is_some();
        if let Some(since) = &mut self.done {
            *since += dt;
            if *since > PRAISE {
                self.go(self.at + 1, play);
            }
            return true;
        }
        // Whoever has taken the pot or the plant away again begins again there.
        let (step, held) = (self.step(), play.carried.as_ref().map(|c| &c.pot));
        let pots = || play.pots.iter().chain(held);
        let planted = pots().any(|p| p.plant.as_ref().is_some_and(|x| !x.dead));
        let needs = match step {
            Step::Fill | Step::Sow if pots().next().is_none() => Some(Step::Place),
            Step::Sow if pots().all(|p| p.soil < FULL) => Some(Step::Fill),
            Step::Water | Step::Card | Step::Carry | Step::Time | Step::Harvest if !planted => Some(if pots().next().is_none() { Step::Place } else if pots().all(|p| p.soil < FULL) { Step::Fill } else { Step::Sow }),
            _ => None,
        };
        if let Some(to) = needs.and_then(|n| Step::ALL.iter().position(|s| *s == n)) {
            self.go(to, play);
            return true;
        }
        const TURN: f32 = 1.6;
        const WAY: f32 = 2.5;
        const SPROUT: f32 = 0.12;
        self.read = if play.aimed().is_some() { self.read + dt } else { 0.0 };
        let through = match step {
            Step::Look => self.turned > TURN,
            Step::Walk => self.walked > WAY,
            Step::Place => !play.pots.is_empty(),
            Step::Fill => play.pots.iter().any(|p| p.soil >= FULL),
            Step::Sow => planted,
            Step::Water => play.pots.iter().any(|p| p.plant.is_some() && p.wet >= DAMP) && play.pours == Pours::Nothing,
            Step::Card => self.read > READING,
            Step::Carry => self.lifted && play.carried.is_none(),
            Step::Refill => play.can > 0.95,
            Step::Lamp => now.3 != self.was.3,
            Step::Time => play.speed > 0 && play.speed < SPEEDS.len() && play.pots.iter().any(|p| p.plant.as_ref().is_some_and(|x| x.age > SPROUT)),
            Step::Harvest => now.4 > self.was.4,
            Step::Over => return !used,
        };
        if through {
            self.done = Some(0.0);
            play.heard.push(Heard::Choose);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::Wish;

    const FRAME: f32 = 1.0 / 60.0;

    fn look(p: &mut Play, from: Vec3, at: Vec3) {
        p.feet = from;
        let d = (at - p.eye()).normalize();
        (p.yaw, p.pitch) = ((-d.x).atan2(-d.z), d.y.asin());
    }

    #[test]
    fn somebody_who_does_as_they_are_told_gets_through() {
        let house = House::new();
        let light = Light::bake(&house);
        let (mut lesson, mut p) = Lesson::begin(&house, &light);
        let (from, spot) = (Vec3::new(10.5, 0.0, 1.5), Vec3::new(10.6, 0.62, 0.5));
        let mut seen = Vec::new();
        let mut frames = 0;
        let mut on = true;
        while on {
            let step = lesson.step();
            let fresh = seen.last() != Some(&step);
            if fresh {
                seen.push(step);
            }
            let hold = Wish { using: true, used: fresh, ..Wish::default() };
            let pot = p.pots.first().map_or(spot, |x| x.at) + Vec3::Y * 0.08;
            let mut w = Wish::default();
            if !lesson.praised() {
                match step {
                    Step::Look => w.turn.x = 0.05,
                    Step::Walk => w.walk.y = if frames / 60 % 2 == 0 { 1.0 } else { -1.0 },
                    Step::Card => look(&mut p, from, pot),
                    Step::Lamp => w.lamp = fresh,
                    Step::Time => w.faster = p.speed < 2,
                    Step::Harvest => { look(&mut p, from, pot); w.harvest = true }
                    Step::Over => w.used = true,
                    Step::Refill => {
                        let tap = (house.taps[0].0 + house.taps[0].1) * 0.5;
                        p.tool = Tool::Water;
                        look(&mut p, Vec3::new(tap.x, 0.0, tap.z - 1.0), tap);
                        w = hold;
                    }
                    _ => {
                        let tool = match step { Step::Place => Tool::Pots, Step::Fill => Tool::Soil, Step::Sow => Tool::Seeds, Step::Water => Tool::Water, _ => Tool::Hands };
                        if p.tool != tool { p.tool = tool }
                        let at = if step == Step::Place || p.pots.is_empty() { spot } else { pot };
                        look(&mut p, from, at);
                        w = Wish { used: frames % 30 == 0, ..hold };
                        w.using = step != Step::Water || p.pots.iter().all(|x| x.wet < 0.6);
                    }
                }
            }
            p.step(&w, &house, &light, FRAME);
            on = lesson.watch(&mut p, w.used, FRAME);
            frames += 1;
            assert!(frames < 60 * 180, "stuck at {step:?}");
        }
        assert_eq!(seen, Step::ALL);
    }

    #[test]
    fn a_pot_that_is_taken_away_is_asked_for_again() {
        let house = House::new();
        let light = Light::bake(&house);
        let (mut lesson, mut p) = Lesson::begin(&house, &light);
        lesson.go(5, &mut p);
        assert_eq!(lesson.step(), Step::Water);
        assert!(lesson.watch(&mut p, false, FRAME));
        assert_eq!(lesson.step(), Step::Place);
        for _ in 0..30 {
            lesson.skip(&mut p);
        }
        assert_eq!(lesson.step(), Step::Over);
        assert!(!lesson.watch(&mut p, true, FRAME));
    }

    #[test]
    fn every_step_says_what_to_press() {
        for step in Step::ALL {
            for pad in [false, true] {
                let says = step.says(|d| format!("<{d:?}>"), pad);
                assert!(!says.is_empty() && says.len() < 215 && !step.title().is_empty(), "{step:?} {}", says.len());
            }
        }
    }
}
