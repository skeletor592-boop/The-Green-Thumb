//! The cut scenes of the story: one before each letter, a few shots in the houses it tells of, with the people who
//! are named in it.

use super::{CUT, part, smooth_cut};
use crate::{
    coop::Person,
    gallery,
    house::{CABIN, House, Site, fittings::Fitting},
    light::Light,
    outfit::{Build, Dye, Face, Hair, HairColour, Hat, Outfit, Skin},
    plants::{PotKind, Species},
    play::{Body, Play, Plant, Pours, STORY, Tool},
    shape::{mix, smooth},
};
use glam::Vec3;
use std::f32::consts::PI;

/// Who is seen in them.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Who {
    Ida,
    Wren,
    Tomas,
    Rosa,
    /// Whoever plays.
    You,
}

impl Who {
    fn wears(self, own: Outfit) -> Outfit {
        let of = Outfit { build: Build::Female, face: Face::Plain, ..Outfit::default() };
        match self {
            Who::You => own,
            Who::Ida => Outfit { skin: Skin::Two, hair: Hair::Bob, hair_colour: HairColour::Grey, hat: Hat::None, shirt: Dye::Blue, apron: None, trousers: Dye::Brown, boots: Dye::Brown, ..of },
            Who::Wren => Outfit { skin: Skin::Four, hair: Hair::Bun, hair_colour: HairColour::White, face: Face::Glasses, hat: Hat::Straw, hat_colour: Dye::Purple, shirt: Dye::Purple, apron: Some(Dye::Moss), ..of },
            Who::Tomas => Outfit { build: Build::Male, skin: Skin::Five, hair: Hair::Short, hair_colour: HairColour::Black, face: Face::Beard, hat: Hat::Cap, hat_colour: Dye::Red, shirt: Dye::Red, apron: None, ..of },
            Who::Rosa => Outfit { skin: Skin::Six, hair: Hair::Long, hair_colour: HairColour::DarkBrown, hat: Hat::None, shirt: Dye::Yellow, apron: None, trousers: Dye::Teal, ..of },
        }
    }
}

enum Does {
    /// Goes from where they are to there, or stands if that is the same.
    Goes(Vec3),
    /// On the seat that is nearest.
    Sits,
    Waters,
}

/// Somebody in a shot: where they begin, and what they look at.
struct Folk(Who, Vec3, Does, Vec3);

/// The eye goes from one place to another, and so does what it looks at.
struct Shot {
    seconds: f32,
    eye: [Vec3; 2],
    at: [Vec3; 2],
    hour: f32,
    says: &'static str,
    lamps: bool,
    on: &'static [Fitting],
    folk: &'static [Folk],
}

/// How much grows where a scene plays.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Green {
    Nothing,
    /// A few pots in the cabin.
    Few,
    /// The cabin is full.
    Cabin,
    /// That, and the roof in the city.
    Roof,
    /// Everything.
    All,
}

struct Scene {
    green: Green,
    shots: &'static [Shot],
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
/// A place at the cabin and one at the apartment, from their corners.
const fn c(x: f32, y: f32, z: f32) -> Vec3 {
    v(CABIN.x + x, y, z)
}
const fn a(x: f32, y: f32, z: f32) -> Vec3 {
    v(x - 100.0, y, z)
}

/// The fire outside the cabin, and the one on the roof.
const FIRE: Vec3 = c(5.9, 0.4, 13.8);
const BOWL: Vec3 = a(7.5, 0.5, 13.3);
/// The plants at the cabin's west window, and where one stands to water them.
const SILL: Vec3 = c(0.455, 0.75, 3.45);
const BESIDE: Vec3 = c(1.25, 0.0, 3.45);

const SCENES: [Scene; 8] = {
    use {Does::*, Fitting::*, Who::*};
    [
        // The cold stove.
        Scene { green: Green::Nothing, shots: &[
            Shot { seconds: 5.5, eye: [c(-4.6, 2.6, 15.6), c(-3.4, 2.2, 14.6)], at: [c(4.5, 1.9, 4.0), c(4.5, 1.7, 4.0)], hour: 6.9, says: "", lamps: false, on: &[], folk: &[] },
            Shot { seconds: 4.5, eye: [c(4.5, 1.5, 4.6), c(3.9, 1.45, 4.0)], at: [c(0.6, 0.9, 1.4), c(0.6, 0.7, 0.9)], hour: 7.6, says: "NOBODY HAS LIT THIS STOVE SINCE WREN WENT AWAY", lamps: false, on: &[], folk: &[] },
            Shot { seconds: 5.5, eye: [c(8.4, 1.3, 10.6), c(8.0, 1.3, 10.2)], at: [c(4.6, 0.9, 12.4), c(4.2, 1.0, 8.6)], hour: 9.4, says: "BUT TODAY THERE IS A LETTER AT THE DOOR", lamps: false, on: &[], folk: &[Folk(Ida, c(4.4, 0.0, 13.2), Goes(c(4.2, 0.0, 9.0)), c(4.2, 1.2, 6.0))] },
        ] },
        // Market day.
        Scene { green: Green::Few, shots: &[
            Shot { seconds: 5.5, eye: [c(-3.0, 1.5, 12.6), c(-2.4, 1.6, 12.0)], at: [c(2.5, 3.4, 3.0), c(2.0, 3.9, 2.4)], hour: 8.2, says: "", lamps: true, on: &[WoodStove], folk: &[] },
            Shot { seconds: 4.5, eye: [c(7.6, 1.6, 16.0), c(7.2, 1.6, 15.6)], at: [c(4.8, 1.1, 11.6), c(4.6, 1.2, 11.0)], hour: 8.6, says: "SMOKE FROM THE CHIMNEY. IDA SAW IT FROM ACROSS THE LAKE", lamps: true, on: &[WoodStove], folk: &[Folk(Ida, c(4.9, 0.0, 12.4), Goes(c(4.9, 0.0, 12.4)), c(3.0, 3.0, 4.0))] },
            Shot { seconds: 4.5, eye: [c(4.1, 1.5, 2.9), c(3.5, 1.45, 3.2)], at: [c(1.4, 0.95, 5.3), c(1.3, 0.95, 5.3)], hour: 11.0, says: "AND THERE IS GREEN IN THE WINDOW AGAIN", lamps: false, on: &[WoodStove], folk: &[] },
        ] },
        // Wren's notebook.
        Scene { green: Green::Cabin, shots: &[
            Shot { seconds: 5.5, eye: [c(4.3, 1.6, 2.0), c(3.7, 1.55, 2.2)], at: [c(0.9, 1.0, 3.8), c(0.9, 1.0, 3.7)], hour: 15.6, says: "", lamps: false, on: &[WoodStove], folk: &[Folk(Wren, BESIDE, Waters, SILL)] },
            Shot { seconds: 5.0, eye: [c(2.3, 1.4, 1.9), c(2.1, 1.4, 2.1)], at: [c(1.0, 1.25, 3.5), c(0.9, 1.25, 3.5)], hour: 16.4, says: "WREN TALKED TO THEM, MANY YEARS AGO. AND LISTENED", lamps: false, on: &[WoodStove], folk: &[Folk(Wren, BESIDE, Goes(BESIDE), SILL)] },
            Shot { seconds: 4.5, eye: [c(4.6, 1.6, 5.6), c(4.3, 1.55, 5.3)], at: [c(0.9, 1.0, 1.6), c(0.9, 1.0, 1.4)], hour: 21.2, says: "AND WROTE DOWN WHAT THEY SAID, EVERY NIGHT", lamps: true, on: &[WoodStove], folk: &[] },
        ] },
        // A fire by the lake.
        Scene { green: Green::Cabin, shots: &[
            Shot { seconds: 5.5, eye: [c(9.8, 1.7, 15.2), c(9.2, 1.6, 14.8)], at: [c(4.0, 1.2, 7.0), c(3.8, 1.2, 7.0)], hour: 17.2, says: "", lamps: false, on: &[WoodStove], folk: &[] },
            Shot { seconds: 5.0, eye: [c(1.0, 1.5, 15.8), c(1.3, 1.5, 15.6)], at: [c(5.4, 0.9, 12.3), c(4.6, 0.9, 12.3)], hour: 17.6, says: "\"DO YOU SMELL THAT, IDA? THAT IS BASIL\"", lamps: false, on: &[WoodStove], folk: &[Folk(Tomas, c(8.0, 0.0, 12.0), Goes(c(4.6, 0.0, 12.0)), FIRE), Folk(Ida, c(8.5, 0.0, 12.5), Goes(c(5.2, 0.0, 12.5)), FIRE)] },
            Shot { seconds: 4.5, eye: [c(8.2, 1.3, 15.9), c(7.9, 1.2, 15.6)], at: [FIRE, FIRE], hour: 18.3, says: "\"AND THE FIRE IS STILL COLD. WE WILL COME BACK WHEN IT BURNS\"", lamps: true, on: &[WoodStove], folk: &[] },
        ] },
        // A garden on the roof.
        Scene { green: Green::Cabin, shots: &[
            Shot { seconds: 6.0, eye: [c(9.0, 1.5, 16.2), c(8.4, 1.4, 16.0)], at: [c(5.6, 0.7, 13.4), c(5.6, 0.7, 13.4)], hour: 20.4, says: "", lamps: true, on: &[WoodStove, FirePit], folk: &[Folk(Ida, c(4.0, 0.0, 13.8), Sits, FIRE), Folk(Tomas, c(5.9, 0.0, 12.0), Goes(c(5.9, 0.0, 12.0)), FIRE), Folk(You, c(5.9, 0.0, 15.6), Sits, FIRE)] },
            Shot { seconds: 4.5, eye: [c(7.6, 1.5, 14.0), c(7.3, 1.5, 13.8)], at: [c(5.9, 1.25, 12.0), c(5.9, 1.3, 12.0)], hour: 20.8, says: "TOMAS SANG. NOBODY COULD STOP IT", lamps: true, on: &[WoodStove, FirePit], folk: &[Folk(Tomas, c(5.9, 0.0, 12.0), Goes(c(5.9, 0.0, 12.0)), FIRE), Folk(Ida, c(4.0, 0.0, 13.8), Sits, FIRE)] },
            Shot { seconds: 5.5, eye: [a(10.6, 1.7, 9.4), a(9.8, 1.6, 9.8)], at: [a(4.5, 0.4, 14.5), a(5.0, 0.6, 15.5)], hour: 17.9, says: "FAR AWAY, A ROOF WHERE NOTHING GROWS ANY MORE", lamps: false, on: &[], folk: &[Folk(Rosa, a(6.0, 0.0, 15.2), Goes(a(6.0, 0.0, 15.2)), a(6.0, 1.0, 30.0))] },
        ] },
        // The house in the valley.
        Scene { green: Green::Roof, shots: &[
            Shot { seconds: 5.5, eye: [a(1.0, 1.5, 11.6), a(1.6, 1.5, 11.8)], at: [a(8.5, 0.9, 13.0), a(8.5, 0.9, 13.4)], hour: 19.4, says: "", lamps: true, on: &[FireBowl], folk: &[Folk(Rosa, a(6.3, 0.0, 12.6), Goes(a(6.3, 0.0, 12.6)), BOWL)] },
            Shot { seconds: 5.0, eye: [v(7.5, 6.5, 24.0), v(7.2, 5.6, 22.5)], at: [v(6.5, 1.6, 8.0), v(6.5, 1.6, 8.0)], hour: 6.9, says: "THERE WAS ANOTHER HOUSE ONCE, DOWN IN THE VALLEY", lamps: false, on: &[], folk: &[] },
            Shot { seconds: 5.0, eye: [v(9.4, 1.4, 21.4), v(9.0, 1.3, 21.0)], at: [v(6.5, 0.5, 19.4), v(6.5, 0.5, 19.4)], hour: 7.4, says: "ITS FOUNTAIN HAS BEEN DRY FOR TWENTY YEARS", lamps: false, on: &[], folk: &[] },
        ] },
        // Wren's garden.
        Scene { green: Green::Nothing, shots: &[
            Shot { seconds: 5.0, eye: [v(4.3, 1.5, 19.6), v(4.3, 1.5, 18.8)], at: [v(6.5, 1.5, 8.0), v(6.5, 1.5, 8.0)], hour: 19.6, says: "", lamps: true, on: &[], folk: &[] },
            Shot { seconds: 4.5, eye: [v(5.9, 1.55, 9.0), v(5.5, 1.5, 8.7)], at: [v(1.0, 0.9, 5.9), v(1.0, 0.9, 6.3)], hour: 20.2, says: "THE LIGHTS ARE ON. THE ROOMS ARE STILL EMPTY", lamps: true, on: &[], folk: &[Folk(You, v(3.9, 0.0, 6.2), Goes(v(3.0, 0.0, 6.2)), v(1.0, 0.8, 6.2))] },
            Shot { seconds: 4.5, eye: [v(7.9, 1.6, 5.7), v(8.2, 1.55, 6.0)], at: [v(10.4, 1.0, 9.4), v(10.4, 1.0, 9.4)], hour: 7.6, says: "EVEN WREN'S KETTLE WAITS ON THE STOVE", lamps: false, on: &[], folk: &[] },
        ] },
        // The green thumb.
        Scene { green: Green::All, shots: &[
            Shot { seconds: 5.5, eye: [v(9.6, 1.7, 22.0), v(9.0, 1.6, 21.6)], at: [v(5.6, 1.0, 15.0), v(5.6, 1.0, 15.0)], hour: 17.4, says: "", lamps: false, on: &[Fountain], folk: &[] },
            Shot { seconds: 5.0, eye: [v(6.3, 1.55, 6.0), v(5.8, 1.5, 6.2)], at: [v(1.5, 0.85, 8.9), v(1.5, 0.85, 8.6)], hour: 15.6, says: "ROOM BY ROOM, IT CAME BACK TO LIFE", lamps: false, on: &[Fountain], folk: &[Folk(You, v(3.6, 0.0, 8.4), Waters, v(2.3, 0.5, 7.4))] },
            Shot { seconds: 5.5, eye: [v(3.2, 1.5, 18.4), v(3.4, 1.5, 18.0)], at: [v(4.6, 0.9, 15.6), v(4.6, 0.9, 15.6)], hour: 18.2, says: "AND EVERYBODY CAME TO SEE IT", lamps: true, on: &[Fountain], folk: &[Folk(Ida, v(4.3, 0.0, 15.6), Goes(v(4.3, 0.0, 15.6)), v(5.4, 1.2, 15.6)), Folk(You, v(5.6, 0.0, 15.7), Goes(v(5.6, 0.0, 15.7)), v(4.3, 1.2, 15.6)), Folk(Tomas, v(6.8, 0.0, 15.2), Goes(v(6.4, 0.0, 15.3)), v(4.3, 1.2, 15.4)), Folk(Rosa, v(3.2, 0.0, 15.3), Goes(v(3.2, 0.0, 15.3)), v(5.0, 1.2, 15.4))] },
            Shot { seconds: 6.0, eye: [v(4.3, 1.55, 17.0), v(4.4, 2.1, 18.2)], at: [v(1.7, 0.15, 13.6), v(3.4, 0.9, 12.6)], hour: 18.5, says: "THERE IS NO GREEN THUMB. ONLY SOMEBODY WHO COMES BACK EVERY DAY", lamps: true, on: &[Fountain], folk: &[] },
        ] },
    ]
};

/// What stands on the roof once somebody looks after it.
const ROOF: [(PotKind, Vec3, Species); 8] = [
    (PotKind::Barrel, a(5.6, 0.0, 11.9), Species::Lemon),
    (PotKind::LargeTerracotta, a(4.6, 0.0, 12.0), Species::Lavender),
    (PotKind::Stone, a(9.4, 0.0, 12.0), Species::Olive),
    (PotKind::LargeTerracotta, a(9.6, 0.0, 13.2), Species::Sunflower),
    (PotKind::Stone, a(9.5, 0.0, 14.4), Species::FountainGrass),
    (PotKind::LargeTerracotta, a(5.4, 0.0, 14.6), Species::Rosemary),
    (PotKind::Barrel, a(7.5, 0.0, 15.0), Species::Maple),
    (PotKind::White, a(3.6, 0.0, 12.1), Species::Hydrangea),
];

/// Seconds that a scene takes.
pub fn length(tale: usize) -> f32 {
    SCENES[tale].shots.iter().map(|s| s.seconds).sum()
}

/// Which shot it is at a moment, how long it has been going, and how long it will.
fn shot(tale: usize, t: f32) -> (&'static Shot, usize, f32, f32) {
    let mut from = 0.0;
    let shots = SCENES[tale].shots;
    for (i, s) in shots.iter().enumerate() {
        if t < from + s.seconds || i + 1 == shots.len() {
            return (s, i, t - from, from + s.seconds - t);
        }
        from += s.seconds;
    }
    unreachable!("every scene has a shot")
}

pub fn says(tale: usize, t: f32) -> &'static str {
    shot(tale, t).0.says
}

/// What the chapter is called, over the first picture.
pub fn title(tale: usize, t: f32) -> &'static str {
    let (_, i, since, left) = shot(tale, t);
    if i == 0 && since > CUT * 2.0 && left > CUT { STORY[tale].title } else { "" }
}

/// How dark it is at a moment.
pub fn dark(tale: usize, t: f32) -> f32 {
    let (_, i, since, left) = shot(tale, t);
    smooth_cut(since / if i == 0 { CUT * 3.0 } else { CUT }, left / CUT)
}

/// The houses as they are in a scene.
pub fn stage(tale: usize, house: &House, light: &Light) -> Play {
    let mut stage = Play::garden_house(house, light);
    stage.pots.clear();
    let green = SCENES[tale].green;
    let mut seed = 40;
    let mut stand = |stage: &mut Play, kind, at, species| {
        seed += 7;
        let mut pot = stage.fresh(kind, at);
        (pot.soil, pot.wet, pot.plant) = (1.0, 0.7, Some(Plant::new(species, 1.0, seed)));
        stage.stand(pot, house, light);
    };
    if green == Green::Few {
        for (kind, at, species) in super::HOUSEHOLD {
            stand(&mut stage, kind, at, species);
        }
    }
    if matches!(green, Green::Roof | Green::All) {
        for (kind, at, species) in ROOF {
            let at = at.with_y(house.ground(at));
            stand(&mut stage, kind, at, species);
        }
    }
    if matches!(green, Green::Cabin | Green::All) {
        gallery::furnish(&mut stage, house, light, |at| green == Green::All || Site::at(at) == Site::Cabin);
    }
    stage
}

/// Sets up the moment `t` of a scene. `own` is what whoever plays wears.
pub fn show(tale: usize, t: f32, stage: &mut Play, own: Outfit, house: &House) {
    let (shot, _, since, left) = shot(tale, t.max(0.0));
    let along = part(since, [0.0, since + left]);
    let k = smooth(along);
    let (eye, at) = (shot.eye[0].lerp(shot.eye[1], k), shot.at[0].lerp(shot.at[1], k));
    let way = (at - eye).normalize_or(Vec3::NEG_Z);
    (stage.lens, stage.feet) = (Some(eye), eye.with_y(0.0));
    (stage.yaw, stage.pitch) = ((-way.x).atan2(-way.z), way.y.asin());
    /// Hours that go by in a shot, so that the light is never quite still.
    const PASSES: f32 = 0.12;
    stage.time = 1.0 + mix(shot.hour, shot.hour + PASSES, along) / 24.0;
    (stage.tool, stage.aim, stage.pours) = (Tool::Hands, None, Pours::Nothing);
    stage.heard.clear();
    if stage.on != shot.on {
        stage.on = shot.on.to_vec();
    }
    if shot.lamps == stage.lamps.is_empty() {
        stage.lamps = if shot.lamps { crate::house::Room::ALL.to_vec() } else { Vec::new() };
    }
    let still = Body { crouched: false, tool: Tool::Hands, pours: Pours::Nothing, typing: false, sits: false, deed: Default::default(), deeds: 0, can: 0.7, ..stage.body() };
    stage.others = shot.folk.iter().enumerate().map(|(i, Folk(who, from, does, looks))| {
        let to = if let Does::Goes(to) = does { *to } else { *from };
        let at = from.lerp(to, along);
        let feet = at.with_y(house.ground(at));
        // Whoever walks looks where they go.
        let looks = if from.distance(to) > 0.1 { to + (to - *from).normalize() + Vec3::Y * 1.3 } else { *looks };
        let way = looks - (feet + Vec3::Y * 1.5);
        let mut body = Body { feet, yaw: (-way.x).atan2(-way.z), pitch: way.y.atan2(way.with_y(0.0).length()).clamp(-PI / 4.0, PI / 5.0), outfit: who.wears(own), ..still.clone() };
        match does {
            Does::Goes(_) => {}
            Does::Waters => (body.tool, body.pours, body.onto) = (Tool::Water, Pours::Water, looks),
            Does::Sits => if let Some(seat) = house.seats.iter().min_by(|a, b| a.at.distance(*from).total_cmp(&b.at.distance(*from))) {
                (body.feet, body.yaw, body.sits) = (seat.at, seat.yaw, true);
            },
        }
        Person { seat: i as u8 + 1, name: String::new(), body, holds: None }
    }).collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    /// Nobody stands in a wall, the eye looks out of none, and every line fits under the picture.
    #[test]
    fn every_scene_can_be_seen() {
        let (house, light) = (&home().house, &home().light);
        let mut wrong = Vec::new();
        let inside = |p: Vec3| house.solids.iter().any(|s| p.cmpgt(s.lo).all() && p.cmplt(s.hi).all());
        assert_eq!(SCENES.len(), STORY.len());
        for tale in 0..SCENES.len() {
            let mut stage = stage(tale, house, light);
            let mut t = 0.0;
            while t < length(tale) {
                show(tale, t, &mut stage, Outfit::default(), house);
                if inside(stage.eye()) {
                    wrong.push(format!("{tale} at {t:.1}: the eye is in something"));
                }
                for (o, folk) in stage.others.iter().zip(shot(tale, t).0.folk) {
                    if !o.body.sits && [0.25, 0.9, 1.5].iter().any(|up| inside(o.body.feet + Vec3::Y * *up)) {
                        wrong.push(format!("{tale} at {t:.1}: {:?} is in something", folk.0));
                    }
                }
                /// Letters that fit in a line, in the size they have there.
                const LINE: usize = 66;
                assert!(says(tale, t).len() <= LINE, "{}", says(tale, t));
                t += 0.5;
            }
            assert!(dark(tale, 0.0) > 0.99 && dark(tale, length(tale)) > 0.99);
        }
        let mut stage = Play::garden_house(house, light);
        stage.pots.clear();
        for (kind, at, _) in ROOF {
            match stage.fits(kind, at.with_y(house.ground(at)), house) {
                Ok(to) if to.with_y(0.0).distance(at.with_y(0.0)) < 0.03 => {}
                other => wrong.push(format!("{kind:?} at {at:?}: {other:?}")),
            }
            let pot = stage.fresh(kind, at);
            stage.stand(pot, house, light);
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
