//! What is behind the main menu: pictures of the house as it could be, full of grown plants, one after
//! the other. They are taken by the game itself, of a house that is made for them, so they are as sharp
//! as the window and show what can really be grown.

use crate::{
    house::{CABIN, House, LOW, Room, fittings::Fitting},
    light::Light,
    plants::{PotKind, Species},
    play::{Plant, Play, Tool},
    shape::smooth,
};
use glam::Vec3;

/// Seconds that a picture stays, and how long it takes to go dark or to clear again.
const STAYS: f32 = 9.0;
const TURNS: f32 = 0.7;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A place in the cabin, from its corner.
const fn c(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(CABIN.x + x, y, z)
}

/// How high the soil in the beds of the yards is.
const SOWN: f32 = LOW + 0.21;

/// One picture: from where, of what, at which hour, and whether the lamps are on.
struct View {
    eye: Vec3,
    at: Vec3,
    hour: f32,
    lamps: bool,
}

/// What matters is on the right in each: the menu is on the left.
const VIEWS: [View; 8] = [
    View { eye: c(9.6, LOW + 1.5, 14.6), at: c(5.4, 1.7, 7.0), hour: 15.2, lamps: false },
    View { eye: c(4.4, 1.6, 2.6), at: c(1.1, 0.8, 4.9), hour: 14.2, lamps: false },
    View { eye: v(6.3, 1.55, 6.0), at: v(1.5, 0.85, 8.9), hour: 15.6, lamps: false },
    View { eye: v(12.6, 1.6, 3.6), at: v(8.9, 0.85, 0.2), hour: 10.2, lamps: false },
    View { eye: v(7.9, 1.65, 5.7), at: v(10.6, 0.95, 8.7), hour: 12.5, lamps: false },
    View { eye: v(4.3, LOW + 1.55, 17.0), at: v(1.7, 0.15, 13.6), hour: 14.6, lamps: false },
    View { eye: v(4.5, 1.6, 3.3), at: v(1.3, 0.75, 0.5), hour: 9.2, lamps: false },
    View { eye: v(5.9, 1.55, 9.2), at: v(1.0, 1.0, 5.9), hour: 20.8, lamps: true },
];

/// Some pots in a row, each with its plant, evenly from the first place to the last.
struct Rows(Vec3, Vec3, &'static [(PotKind, Species)]);

const fn alone(at: Vec3, what: &'static [(PotKind, Species)]) -> Rows {
    Rows(at, at, what)
}

const PLANTS: &[Rows] = {
    use {PotKind::*, Species::*};
    &[
        // The cabin: the chest and the table at its windows, the kitchen, and the beds before the porch.
        Rows(c(0.455, 0.6, 2.5), c(0.455, 0.6, 4.4), &[(Blue, SnakePlant), (White, Hydrangea), (Sage, Rosemary), (Sunny, Tulip), (White, Azalea)]),
        Rows(c(0.65, 0.8, 5.5), c(2.25, 0.8, 5.5), &[(Terracotta, Tomato), (White, Lavender), (Terracotta, Strawberry), (Copper, Daisy)]),
        Rows(c(2.85, 0.74, 3.55), c(3.35, 0.74, 3.55), &[(Bowl, Echeveria), (White, Amaryllis)]),
        Rows(c(1.8, 0.9, 0.42), c(2.6, 0.9, 0.42), &[(Terracotta, Basil), (Sage, Species::Mint), (Terracotta, Chives)]),
        alone(c(0.95, 2.04, 4.85), &[(Hanging, Pothos)]),
        alone(c(2.3, 2.04, 5.1), &[(DarkHanging, Ivy)]),
        Rows(c(0.9, 0.7, 6.68), c(1.8, 0.7, 6.68), &[(Terracotta, Chili), (White, Rosemary)]),
        Rows(c(6.7, 0.45, 6.46), c(8.0, 0.45, 6.46), &[(Terracotta, Lavender), (Copper, Daisy), (Sage, Azalea)]),
        Rows(c(5.12, SOWN, 9.12), c(6.27, SOWN, 9.12), &[(Ground, Species::Rose), (Ground, Hydrangea), (Ground, Lavender)]),
        Rows(c(5.40, SOWN, 9.48), c(6.00, SOWN, 9.48), &[(Ground, Tulip), (Ground, Daisy)]),
        Rows(c(6.72, SOWN, 9.12), c(7.88, SOWN, 9.12), &[(Ground, Sunflower), (Ground, Species::Rose), (Ground, Lavender)]),
        Rows(c(7.00, SOWN, 9.48), c(7.60, SOWN, 9.48), &[(Ground, Daffodil), (Ground, Tulip)]),
        Rows(c(8.32, SOWN, 9.12), c(9.48, SOWN, 9.12), &[(Ground, Hydrangea), (Ground, Sunflower), (Ground, Species::Rose)]),
        Rows(c(8.60, SOWN, 9.48), c(9.20, SOWN, 9.48), &[(Ground, Daisy), (Ground, Daffodil)]),
        Rows(c(0.37, SOWN, 9.12), c(1.53, SOWN, 9.12), &[(Ground, FountainGrass), (Ground, Lavender), (Ground, Sunflower)]),
        Rows(c(0.65, SOWN, 9.48), c(1.25, SOWN, 9.48), &[(Ground, Daisy), (Ground, Tulip)]),
        // The living room of the house: the cabinet under the window, tables, corners, and over the bookcase.
        Rows(v(0.455, 0.6, 5.9), v(0.455, 0.6, 8.1), &[(Blue, SnakePlant), (Sage, Rosemary), (White, Hydrangea), (Sunny, Hyacinth), (Blue, Jasmine), (White, Echeveria)]),
        Rows(v(1.85, 0.4, 7.4), v(2.65, 0.4, 7.25), &[(Bowl, Echeveria), (White, Azalea)]),
        alone(v(0.83, 0.55, 5.42), &[(Sage, Fern)]),
        alone(v(0.42, 0.0, 4.6), &[(Stone, Monstera)]),
        alone(v(0.45, 0.45, 9.45), &[(Blue, Palm)]),
        alone(v(1.15, 0.0, 9.3), &[(Stone, Olive)]),
        alone(v(1.9, 0.5, 9.6), &[(White, Caladium)]),
        alone(v(2.7, 0.0, 9.45), &[(Tall, Bamboo)]),
        alone(v(4.95, 0.0, 9.35), &[(LargeTerracotta, Lemon)]),
        Rows(v(0.95, 1.95, 4.29), v(1.75, 1.95, 4.29), &[(White, Pothos), (Sage, Ivy)]),
        Rows(v(2.4, 0.0, 4.5), v(3.3, 0.0, 4.5), &[(Tall, Palm), (Stone, Maple)]),
        alone(v(2.2, 2.04, 9.2), &[(Hanging, StringOfPearls)]),
        alone(v(3.2, 2.04, 9.2), &[(DarkHanging, Pothos)]),
        alone(v(0.7, 2.04, 7.9), &[(Hanging, Ivy)]),
        // The sunroom.
        Rows(v(10.08, 0.62, 0.51), v(11.22, 0.62, 0.51), &[(Terracotta, Tomato), (Sunny, Chili), (White, Amaryllis), (Terracotta, Strawberry)]),
        Rows(v(8.28, 1.5, 0.65), v(8.28, 1.5, 2.05), &[(White, CreepingJenny), (Sage, Jade), (White, StringOfPearls), (Terracotta, Ivy)]),
        alone(v(9.05, 0.0, 0.55), &[(Barrel, Lemon)]),
        alone(v(9.6, 0.0, 1.3), &[(LargeTerracotta, PricklyPear)]),
        alone(v(10.65, 0.0, 1.15), &[(Stone, Papyrus)]),
        Rows(v(12.15, 0.26, 1.55), v(12.5, 0.26, 1.55), &[(Terracotta, Basil), (Terracotta, Parsley)]),
        Rows(v(12.15, 0.52, 1.13), v(12.5, 0.52, 1.13), &[(Terracotta, Chives), (Terracotta, Thyme)]),
        Rows(v(12.15, 0.78, 0.71), v(12.5, 0.78, 0.71), &[(Terracotta, Aloe), (Terracotta, Cactus)]),
        alone(v(9.5, 2.1, 1.1), &[(Hanging, Pothos)]),
        alone(v(11.5, 2.1, 0.9), &[(DarkHanging, CreepingJenny)]),
        Rows(v(8.45, 0.86, 3.2), v(9.1, 0.86, 3.2), &[(Terracotta, Lavender), (Copper, Daisy)]),
        // The kitchen: the table, the worktop under the window, and beside the door.
        Rows(v(9.4, 0.75, 6.6), v(10.9, 0.75, 6.8), &[(Copper, Species::Mint), (Blue, Tulip), (White, Azalea), (Bowl, Echeveria)]),
        Rows(v(7.4, 0.9, 9.565), v(8.7, 0.9, 9.565), &[(Terracotta, Basil), (Sage, Rosemary), (Sunny, Parsley)]),
        Rows(v(10.86, 0.9, 9.6), v(11.76, 0.9, 9.6), &[(White, Hyacinth), (Copper, Chives), (Sunny, Daffodil), (Terracotta, Chili)]),
        alone(v(12.4, 0.0, 8.7), &[(Barrel, Apple)]),
        alone(v(11.8, 0.0, 8.2), &[(LargeTerracotta, Fern)]),
        alone(v(9.8, 2.04, 9.0), &[(Hanging, SpiderPlant)]),
        alone(v(11.2, 2.04, 9.0), &[(DarkHanging, Ivy)]),
        // The bedroom.
        alone(v(1.26, 0.5, 0.51), &[(White, Jasmine)]),
        alone(v(3.73, 0.5, 0.51), &[(Sage, Boxwood)]),
        alone(v(0.45, 0.0, 0.5), &[(Stone, Palm)]),
        alone(v(0.45, 0.0, 1.3), &[(LargeTerracotta, SnakePlant)]),
        alone(v(0.45, 0.0, 2.1), &[(Blue, Caladium)]),
        alone(v(0.75, 2.04, 1.6), &[(Hanging, Fern)]),
        alone(v(4.3, 0.0, 0.5), &[(Tall, Bamboo)]),
        // The deck, and the beds before it.
        Rows(v(0.5, 0.0, 12.9), v(4.9, 0.0, 12.9), &[(LargeTerracotta, Olive), (Stone, Boxwood), (LargeTerracotta, FountainGrass), (Barrel, Maple), (LargeTerracotta, Rosemary), (Stone, Pine)]),
        Rows(v(0.72, SOWN, 14.17), v(1.88, SOWN, 14.17), &[(Ground, Hydrangea), (Ground, Sunflower), (Ground, Lavender)]),
        Rows(v(1.00, SOWN, 14.53), v(1.60, SOWN, 14.53), &[(Ground, Tulip), (Ground, Daffodil)]),
        Rows(v(2.32, SOWN, 14.17), v(3.48, SOWN, 14.17), &[(Ground, Species::Rose), (Ground, Lavender), (Ground, Blueberry)]),
        Rows(v(2.60, SOWN, 14.53), v(3.20, SOWN, 14.53), &[(Ground, BlueFescue), (Ground, Tulip)]),
        Rows(v(3.92, SOWN, 14.17), v(5.08, SOWN, 14.17), &[(Ground, Sunflower), (Ground, FountainGrass), (Ground, Hydrangea)]),
        Rows(v(4.20, SOWN, 14.53), v(4.80, SOWN, 14.53), &[(Ground, Daisy), (Ground, BlueFescue)]),
    ]
};

/// The pictures while they are shown. `Game::play` is the house they are taken of.
pub struct Gallery {
    /// Seconds since the first, and which of them is there.
    at: f32,
    pub kept: Play,
}

/// Stands the plants of the pictures up in their houses, wherever they are wanted.
pub fn furnish(stage: &mut Play, house: &House, light: &Light, wanted: impl Fn(Vec3) -> bool) {
    let mut seed = 5;
    for Rows(from, to, all) in PLANTS.iter().filter(|r| wanted(r.0)) {
        for (i, (kind, species)) in all.iter().enumerate() {
            let at = from.lerp(*to, i as f32 / (all.len() - 1).max(1) as f32);
            seed += 7;
            let mut pot = stage.fresh(*kind, at);
            (pot.soil, pot.wet, pot.plant) = (1.0, 0.7, Some(Plant::new(*species, 1.0, seed)));
            stage.stand(pot, house, light);
        }
    }
}

impl Gallery {
    /// The pictures, and the house they are of, to be shown in place of `kept`.
    pub fn open(kept: Play, house: &House, light: &Light) -> (Self, Play) {
        let mut stage = Play::garden_house(house, light);
        stage.pots.clear();
        furnish(&mut stage, house, light, |_| true);
        let gallery = Self { at: 0.0, kept };
        gallery.hang(&mut stage);
        (gallery, stage)
    }

    fn view(&self) -> usize {
        (self.at / STAYS) as usize % VIEWS.len()
    }

    /// How dark it is, 0 to 1, between two pictures and at the very first.
    pub fn dark(&self) -> f32 {
        let since = self.at % STAYS;
        1.0 - smooth((since.min(STAYS - since) / TURNS).min(1.0))
    }

    /// Goes on by `dt` seconds.
    pub fn advance(&mut self, stage: &mut Play, dt: f32) {
        self.at += dt;
        self.hang(stage);
    }

    /// Goes to one of them, to look at it.
    pub fn go(&mut self, view: usize, stage: &mut Play) {
        self.at = (view as f32 + 0.5) * STAYS;
        self.hang(stage);
    }

    fn hang(&self, stage: &mut Play) {
        let view = &VIEWS[self.view()];
        let way = (view.at - view.eye).normalize_or(Vec3::NEG_Z);
        (stage.lens, stage.feet) = (Some(view.eye), v(view.eye.x, 0.0, view.eye.z));
        (stage.yaw, stage.pitch) = ((-way.x).atan2(-way.z), way.y.asin());
        stage.time = 1.0 + view.hour / 24.0;
        (stage.tool, stage.aim) = (Tool::Hands, None);
        if view.lamps == stage.lamps.is_empty() {
            stage.lamps = if view.lamps { Room::ALL.to_vec() } else { Vec::new() };
        }
        if stage.on.is_empty() {
            stage.on = vec![Fitting::WoodStove, Fitting::Fountain];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    #[test]
    fn a_player_could_have_put_all_of_it_there() {
        let (house, light) = (&home().house, &home().light);
        let mut stage = Play::garden_house(house, light);
        stage.pots.clear();
        let mut wrong = Vec::new();
        for Rows(from, to, all) in PLANTS {
            for (i, (kind, species)) in all.iter().enumerate() {
                let at = from.lerp(*to, i as f32 / (all.len() - 1).max(1) as f32);
                match stage.fits(*kind, at, house) {
                    Ok(there) if there.distance(at) < 0.03 => {}
                    other => wrong.push(format!("{species:?} in {kind:?} at {at:?}: {other:?}")),
                }
                let pot = stage.fresh(*kind, at);
                stage.stand(pot, house, light);
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn one_picture_follows_the_other_and_the_own_house_waits() {
        let (house, light) = (&home().house, &home().light);
        let mut own = Play::garden_house(house, light);
        own.harvests = 42;
        let (mut g, mut stage) = Gallery::open(own, house, light);
        assert!(g.dark() > 0.99 && stage.pots.iter().all(|p| p.plant.as_ref().is_some_and(|x| x.age >= 1.0)));
        let mut seen = Vec::new();
        for _ in 0..(STAYS * VIEWS.len() as f32 * 10.0) as usize {
            let was = g.view();
            g.advance(&mut stage, 0.1);
            // Never from one to the next in the light.
            assert!(g.view() == was || g.dark() > 0.9);
            if !seen.contains(&g.view()) {
                seen.push(g.view());
            }
            let eye = stage.eye();
            assert!(!house.solids.iter().any(|s| eye.cmpgt(s.lo).all() && eye.cmplt(s.hi).all()), "the eye is in something");
        }
        assert_eq!((seen.len(), g.kept.harvests), (VIEWS.len(), 42));
    }
}
