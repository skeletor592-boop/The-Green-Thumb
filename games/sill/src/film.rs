//! The intro and the cut scenes of the story (`film/tales.rs`). The intro is a short film of the game itself, played
//! in the cabin by the game's own rules of what is drawn. A pot is set out, filled, sown and watered, and the plant comes up.

mod tales;

use crate::{
    house::{CABIN, House},
    light::Light,
    plants::{PotKind, Species},
    play::{Ghost, Heard, Play, Plant, Pours, Tool},
    shape::{mix, smooth},
};
use glam::Vec3;

/// Seconds it waits in the dark, while the first pictures are got ready.
const DARK: f32 = 1.2;
/// Seconds a cut from one shot to the next takes to go dark, and to clear again.
const CUT: f32 = 0.35;

/// Where the pot of the film stands: the table under the south window.
const SPOT: Vec3 = v(1.45, 0.8, 5.5);
const POT: PotKind = PotKind::LargeTerracotta;
const PLANT: Species = Species::Sunflower;

/// The eye goes from one place to another, and so does what it looks at.
struct Shot {
    ends: f32,
    eye: [Vec3; 2],
    at: [Vec3; 2],
    /// The hour it is, at the beginning and at the end.
    hours: [f32; 2],
    says: &'static str,
}

/// A place in the cabin, from its corner.
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(CABIN.x + x, CABIN.y + y, CABIN.z + z)
}

/// Before the bench, as somebody who works there sees it.
const NEAR: Vec3 = v(1.75, 1.6, 4.5);
const ON_POT: Vec3 = v(1.45, 1.02, 5.5);

const SHOTS: [Shot; 7] = [
    Shot { ends: 5.5, eye: [v(10.6, 1.5, 16.0), v(8.6, 1.45, 14.4)], at: [v(4.0, 2.6, 4.0), v(3.8, 2.2, 4.0)], hours: [14.6, 15.0], says: "" },
    Shot { ends: 8.5, eye: [v(2.0, 1.66, 4.25), NEAR], at: [ON_POT, ON_POT], hours: [10.0, 10.1], says: "STAND A POT WHERE THE LIGHT IS GOOD" },
    Shot { ends: 11.5, eye: [NEAR, NEAR], at: [ON_POT, ON_POT], hours: [10.1, 10.2], says: "FILL IT WITH SOIL" },
    Shot { ends: 14.0, eye: [NEAR, NEAR], at: [ON_POT, ON_POT], hours: [10.2, 10.3], says: "SOW A SEED" },
    Shot { ends: 17.5, eye: [NEAR, NEAR], at: [ON_POT, ON_POT], hours: [10.3, 10.4], says: "GIVE IT WATER" },
    Shot { ends: 27.5, eye: [NEAR, v(2.5, 1.65, 4.2)], at: [ON_POT, v(1.45, 1.4, 5.5)], hours: [8.5, 16.5], says: "AND GIVE IT TIME" },
    Shot { ends: 33.5, eye: [v(4.5, 1.6, 2.3), v(4.1, 1.55, 2.6)], at: [v(0.8, 0.95, 4.7), v(0.7, 0.95, 4.5)], hours: [15.0, 15.3], says: "THE CABIN IS YOURS" },
];

/// Shots that follow one another without a cut: the hand goes on with the same pot.
const GOES_ON: [usize; 3] = [2, 3, 4];

/// When things are done with the pot, in seconds of the film.
const SHOWN: f32 = 5.9;
const SET_DOWN: f32 = 7.2;
const SOIL: [f32; 2] = [9.0, 11.1];
const SOWN: f32 = 13.0;
const WATER: [f32; 2] = [14.6, 17.0];
const GROWS: [f32; 2] = [17.7, 26.6];

/// Plants that have lived here for a while.
const HOUSEHOLD: [(PotKind, Vec3, Species); 9] = [
    (PotKind::Blue, v(0.455, 0.6, 2.6), Species::SnakePlant),
    (PotKind::Terracotta, v(0.455, 0.6, 3.1), Species::Basil),
    (PotKind::White, v(0.455, 0.6, 3.55), Species::Aloe),
    (PotKind::Blue, v(0.455, 0.6, 4.2), Species::Lavender),
    (PotKind::Hanging, v(0.95, 2.04, 4.6), Species::Pothos),
    (PotKind::White, v(0.75, 0.8, 5.5), Species::Strawberry),
    (PotKind::Terracotta, v(2.2, 0.8, 5.5), Species::Tomato),
    (PotKind::White, v(3.1, 0.74, 3.6), Species::Daisy),
    (PotKind::Terracotta, v(2.6, 0.9, 0.42), Species::Mint),
];

pub struct Film {
    /// Seconds since it began.
    at: f32,
    pot: u32,
    /// The chapter of the story that it tells, if it is not the intro.
    pub tells: Option<usize>,
    /// The player's own house, which waits meanwhile.
    pub kept: Play,
}

/// How dark it is that far after one cut and before the next.
fn smooth_cut(opens: f32, closes: f32) -> f32 {
    1.0 - smooth(opens.min(closes))
}

/// How far `t` is between two moments, 0 to 1.
fn part(t: f32, [from, to]: [f32; 2]) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

impl Film {
    pub fn length() -> f32 {
        SHOTS[SHOTS.len() - 1].ends
    }

    /// The scene before a letter, and the houses it plays in.
    pub fn tell(tale: usize, kept: Play, house: &House, light: &Light) -> (Self, Play) {
        let mut film = Self { at: -DARK, pot: 0, tells: Some(tale), kept };
        let mut stage = tales::stage(tale, house, light);
        film.advance(&mut stage, house, light, 0.0);
        (film, stage)
    }

    /// Whether a key may end it. (A scene begins in the middle of a game, where keys are pressed all the time.)
    pub fn can_be_skipped(&self) -> bool {
        self.tells.is_none() || self.at > 0.0
    }

    /// How loud its tune is, 0 to 1: it goes out with the last picture.
    pub fn loud(&self) -> f32 {
        const FADES: f32 = 1.6;
        let length = self.tells.map_or(Self::length(), tales::length);
        part(self.at, [length, length - FADES])
    }

    /// The film, and the house it plays in, to be shown in place of `kept`.
    pub fn begin(kept: Play, house: &House, light: &Light) -> (Self, Play) {
        let mut stage = Play::new(house, light);
        stage.pots.clear();
        for (i, (kind, at, species)) in HOUSEHOLD.into_iter().enumerate() {
            let mut pot = stage.fresh(kind, at);
            (pot.soil, pot.wet, pot.plant) = (1.0, 0.7, Some(Plant::new(species, 1.0, 11 + i as u32 * 5)));
            stage.stand(pot, house, light);
        }
        let mut film = Self { at: -DARK, pot: 0, tells: None, kept };
        film.advance(&mut stage, house, light, 0.0);
        (film, stage)
    }

    fn shot(&self) -> (usize, f32) {
        let i = SHOTS.iter().position(|s| self.at < s.ends).unwrap_or(SHOTS.len() - 1);
        let from = if i == 0 { 0.0 } else { SHOTS[i - 1].ends };
        (i, part(self.at, [from, SHOTS[i].ends]))
    }

    /// What is written under the picture.
    pub fn says(&self) -> &'static str {
        self.tells.map_or_else(|| SHOTS[self.shot().0].says, |tale| tales::says(tale, self.at))
    }

    /// What stands over the picture at the beginning: the name of the game, or of the chapter.
    pub fn title(&self) -> &'static str {
        match self.tells {
            Some(tale) => tales::title(tale, self.at),
            None if self.at > 0.6 && self.at < SHOTS[0].ends - 0.4 => crate::game::NAME_OF_GAME,
            None => "",
        }
    }

    /// How dark the picture is, 0 to 1: at every cut, and at both ends.
    pub fn dark(&self) -> f32 {
        if let Some(tale) = self.tells {
            return tales::dark(tale, self.at);
        }
        let (i, _) = self.shot();
        let from = if i == 0 { 0.0 } else { SHOTS[i - 1].ends };
        let (since, left) = (self.at - from, SHOTS[i].ends - self.at);
        let opens = if GOES_ON.contains(&i) { 1.0 } else { since / if i == 0 { CUT * 3.0 } else { CUT } };
        let closes = if GOES_ON.contains(&(i + 1)) { 1.0 } else { left / CUT };
        smooth_cut(opens, closes)
    }

    /// Goes on to a moment of it, to look at that.
    pub fn go(&mut self, to: f32, stage: &mut Play, house: &House, light: &Light) {
        const STEP: f32 = 0.05;
        while self.at < to && self.advance(stage, house, light, STEP) {}
    }

    /// Goes on by `dt` seconds. False once it is over.
    pub fn advance(&mut self, stage: &mut Play, house: &House, light: &Light, dt: f32) -> bool {
        let before = self.at;
        self.at += dt;
        let t = self.at;
        if let Some(tale) = self.tells {
            tales::show(tale, t, stage, self.kept.outfit, house);
            return t < tales::length(tale);
        }
        let now = |moment: f32| before < moment && t >= moment;
        stage.heard.clear();
        (stage.pours, stage.ghost, stage.aim, stage.tool) = (Pours::Nothing, None, Some(self.pot).filter(|id| *id != 0), Tool::Hands);

        let (i, along) = self.shot();
        let shot = &SHOTS[i];
        let k = smooth(along);
        let (eye, at) = (shot.eye[0].lerp(shot.eye[1], k), shot.at[0].lerp(shot.at[1], k));
        let way = (at - eye).normalize_or(Vec3::NEG_Z);
        (stage.lens, stage.feet) = (Some(eye), eye.with_y(0.0));
        (stage.yaw, stage.pitch) = ((-way.x).atan2(-way.z), way.y.asin());
        stage.time = 1.0 + mix(shot.hours[0], shot.hours[1], along) / 24.0;

        if (SHOWN..SET_DOWN).contains(&t) {
            stage.ghost = Some(Ghost { kind: POT, at: SPOT, turn: 0.0, fits: true });
        }
        if now(SET_DOWN) {
            let pot = stage.fresh(POT, SPOT);
            self.pot = pot.id;
            stage.stand(pot, house, light);
            // It would turn its back on us, and bloom for the garden.
            if let Some(pot) = stage.pots.last_mut() {
                pot.toward = Vec3::new(NEAR.x - SPOT.x, 0.0, NEAR.z - SPOT.z).normalize_or(Vec3::Z);
            }
            stage.heard.push(Heard::Thud);
        }
        stage.tool = match i {
            2 => Tool::Soil,
            3 => Tool::Seeds,
            4 => Tool::Water,
            _ => Tool::Hands,
        };
        stage.seed_kind = Species::ALL.iter().position(|s| *s == PLANT).unwrap_or(0);
        let Some(pot) = stage.pots.iter_mut().find(|p| p.id == self.pot) else { return t < Self::length() };
        pot.soil = part(t, SOIL);
        pot.wet = part(t, WATER) * 0.85;
        if now(SOWN) {
            pot.plant = Some(Plant::new(PLANT, 0.0, 8));
            stage.heard.push(Heard::Sow);
        }
        if let Some(plant) = &mut pot.plant {
            plant.age = part(t, GROWS);
        }
        if (SOIL[0]..SOIL[1]).contains(&t) {
            stage.pours = Pours::Soil;
        } else if (WATER[0]..WATER[1]).contains(&t) {
            stage.pours = Pours::Water;
        }
        t < Self::length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_becomes_a_flower_and_the_player_gets_their_house_back() {
        let house = House::new();
        let light = Light::bake(&house);
        let mut own = Play::garden_house(&house, &light);
        own.harvests = 42;
        let (mut film, mut stage) = Film::begin(own, &house, &light);
        assert!(film.dark() > 0.99, "it begins in the dark");
        let (mut frames, mut heard, mut poured) = (0, 0, [false; 2]);
        while film.advance(&mut stage, &house, &light, 1.0 / 60.0) {
            frames += 1;
            heard += stage.heard.len();
            poured[0] |= stage.pours == Pours::Soil;
            poured[1] |= stage.pours == Pours::Water;
            let eye = stage.eye();
            assert!(!house.solids.iter().any(|s| eye.cmpgt(s.lo).all() && eye.cmplt(s.hi).all()), "the eye is in something at {}", film.at);
            assert!((0.0..=1.0).contains(&film.dark()));
        }
        assert!((frames as f32 / 60.0 - Film::length() - DARK).abs() < 0.1);
        assert_eq!((heard, poured), (2, [true; 2]));
        let grown = stage.pot(film.pot).and_then(|p| p.plant.as_ref()).expect("the sunflower");
        assert!(grown.age >= 1.0 && grown.species == PLANT);
        assert!(film.dark() > 0.9, "and ends in the dark");
        assert_eq!(film.kept.harvests, 42);
    }

    #[test]
    fn everything_in_it_could_be_done_by_a_player() {
        let house = House::new();
        let light = Light::bake(&house);
        let mut stage = Play::garden_house(&house, &light);
        stage.pots.clear();
        for (kind, at, _) in HOUSEHOLD.into_iter().chain([(POT, SPOT, PLANT)]) {
            let to = stage.fits(kind, at, &house).unwrap_or_else(|why| panic!("{kind:?} at {at:?}: {why}"));
            assert!(to.distance(at) < 0.03, "{kind:?} at {at:?} belongs at {to:?}");
            let pot = stage.fresh(kind, at);
            stage.stand(pot, &house, &light);
        }
    }
}
