//! What the weather does to what grows in the open, and what people are told of it in time.

use super::{Play, Pot, PotKind, Species};
use crate::{house::{House, Site}, notices::Kind, plants::Chapter, weather::{self, Now, Weather}};
use glam::Vec3;

/// Metres from which on a plant is tall enough for a storm to break it.
const TALL: f32 = 0.55;
/// The weather never takes more health from a plant than down to this: it only sets it back.
const SPARES: f32 = 0.3;
/// People are told of bad weather as many hours before.
const WARNS: f32 = 3.0;

/// What the weather does to one pot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Feels {
    pub dries: f32,
    /// How much wetter its soil gets in a day, and up to where.
    pub wets: f32,
    pub soaks: f32,
    pub grows: f32,
    /// Health that it costs in a day.
    pub hurts: f32,
}

impl Feels {
    const NOTHING: Feels = Feels { dries: 1.0, wets: 0.0, soaks: 0.0, grows: 1.0, hurts: 0.0 };

    /// What is left of some health after so much harm.
    pub fn harm(self, health: f32, days: f32) -> f32 {
        if health <= SPARES { health } else { (health - self.hurts * days).max(SPARES) }
    }

    /// How wet soil is after some of a day.
    pub fn rain_on(self, wet: f32, days: f32) -> f32 {
        if wet >= self.soaks { wet } else { (wet + self.wets * days).min(self.soaks) }
    }
}

impl Play {
    /// The weather over the house that somebody is at.
    pub fn weather(&self) -> Now {
        self.weather_at(self.site())
    }

    pub fn weather_at(&self, site: Site) -> Now {
        weather::at(self.sky, site, self.time)
    }

    /// Whether nothing is over a place, neither a roof nor glass nor cloth.
    pub fn in_the_open(&self, at: Vec3) -> bool {
        !Site::at(at).covers(at) && !self.shelves.iter().any(|s| s.keeps_moist(at) || s.shade().is_some_and(|c| c.covers(at)))
    }

    fn is_open(&self, p: &Pot) -> bool {
        !matches!(p.kind, PotKind::Ball | PotKind::Cup | PotKind::RootingJar | PotKind::CultureJar) && self.in_the_open(p.at + Vec3::Y * p.kind.def().height)
    }

    /// Where what falls from the sky comes to rest, for a place on the plan.
    pub fn falls_to(&self, house: &House, x: f32, z: f32) -> f32 {
        /// Above every roof, and where the roofs begin.
        const ABOVE: f32 = 12.0;
        const EAVES: f32 = 2.9;
        let from = Vec3::new(x, ABOVE, z);
        if Site::at(from).covers(from) {
            return EAVES;
        }
        self.cast(house, from, Vec3::NEG_Y, ABOVE * 2.0).map_or(f32::MIN, |h| h.at.y).max(house.ground(from))
    }

    /// The harm that some weather does in a day to what grows in a pot.
    fn harms(kind: Weather, pot: &Pot) -> f32 {
        let Some(p) = pot.plant.as_ref().filter(|p| !p.dead) else { return 0.0 };
        let def = kind.def();
        let breaks = if p.species.def().tall * p.age > TALL && !p.species.is_tree() { def.breaks } else { 0.0 };
        breaks + if bears_no_cold(p.species) { def.chills } else { 0.0 }
    }

    /// What the weather does to a pot where it stands.
    pub(super) fn feels(&self, pot: &Pot) -> Feels {
        if self.sky == 0 || !self.is_open(pot) {
            return Feels::NOTHING;
        }
        let now = self.weather_at(Site::at(pot.at));
        let def = now.kind.def();
        Feels { dries: now.blend(1.0, def.dries), wets: now.blend(0.0, def.wets), soaks: def.soaks, grows: now.blend(1.0, def.grows), hurts: now.blend(0.0, Self::harms(now.kind, pot)) }
    }

    /// What the weather does just now that is bad for it, in words, and what helps.
    pub(super) fn weathers(&self, pot: &Pot) -> Option<&'static str> {
        /// As much of it has to be there to be worth a word.
        const TELLS: f32 = 0.3;
        let now = self.weather_at(Site::at(pot.at));
        if now.strong < TELLS || pot.plant.is_none() || !self.is_open(pot) {
            return None;
        }
        match now.kind {
            Weather::Heat => Some("HEAT WAVE: IT DRIES TWICE AS FAST OUTSIDE"),
            Weather::Storm if Self::harms(now.kind, pot) > 0.0 => Some("THE STORM BREAKS IT: BRING IT INSIDE OR COVER IT"),
            Weather::Snow if Self::harms(now.kind, pot) > 0.0 => Some("IT BEARS NO COLD: BRING IT INSIDE OR COVER IT"),
            _ => None,
        }
    }

    /// Tells of a storm, heat or snow before it comes, wherever something stands that it is bad for.
    pub(super) fn forecast(&mut self) {
        if self.sky == 0 || self.creative() {
            return;
        }
        for site in Site::ALL {
            let Some((kind, turn, _)) = weather::next(self.sky, site, self.time).filter(|n| n.0.harms() && n.2 <= WARNS) else { continue };
            if self.foretold[site as usize] == turn {
                continue;
            }
            self.foretold[site as usize] = turn;
            let many = self.pots.iter().filter(|p| Site::at(p.at) == site && self.is_open(p) && p.plant.as_ref().is_some_and(|x| !x.dead) && (kind == Weather::Heat || Self::harms(kind, p) > 0.0)).count();
            if many == 0 {
                continue;
            }
            let (what, does) = match kind {
                Weather::Storm => ("A STORM IS", "COVER TALL PLANTS OR BRING THEM IN"),
                Weather::Snow => ("SNOW IS", "EXOTIC PLANTS AND SUCCULENTS HAVE TO COME IN"),
                _ => ("A HEAT WAVE IS", "WATER WHAT GROWS OUTSIDE"),
            };
            let who = if many == 1 { "1 PLANT IS".into() } else { format!("{many} PLANTS ARE") };
            self.slow_down();
            self.note(Kind::Weather, format!("{what} COMING TO THE {}, AND {who} IN THE OPEN: {does}", site.name()));
        }
    }
}

/// Plants from where it never freezes.
pub fn bears_no_cold(species: Species) -> bool {
    matches!(species.entry().chapter, Chapter::Exotic | Chapter::Succulents)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{play::Plant, shelves::{Shelf, ShelfKind}, testing};

    /// A time in the middle of some weather at a house.
    fn when(kind: Weather, site: Site) -> f32 {
        (20..40_000).map(|i| i as f32 / 24.0).find(|t| weather::at(9, site, *t) == Now { kind, strong: 1.0 }).expect("it comes at some time")
    }

    /// Pots on the lawn and one on a table inside, each with the same plant.
    fn garden(species: Species, kind: Weather) -> Play {
        let home = testing::home();
        let (house, light) = (&home.house, &home.light);
        let mut p = Play::garden_house(house, light).in_mode(crate::play::Mode::Free);
        p.pots.clear();
        p.sky = 9;
        for at in [Vec3::new(-4.0, 0.0, 18.0), Vec3::new(4.0, 0.0, 5.0)] {
            let pot = p.fresh(PotKind::LargeTerracotta, at);
            p.pots.push(Pot { soil: 1.0, wet: 0.5, light: 0.7, plant: Some(Plant::new(species, 0.9, 3)), ..pot });
        }
        p.time = when(kind, Site::House);
        p
    }

    fn healths(p: &Play) -> Vec<f32> {
        p.pots.iter().map(|x| x.plant.as_ref().unwrap().health).collect()
    }

    #[test]
    fn rain_waters_the_garden_and_heat_dries_it() {
        let mut p = garden(Species::Tomato, Weather::Rain);
        p.grow(0.08);
        assert!(p.pots[0].wet > 0.6 && p.pots[1].wet < 0.5, "{} {}", p.pots[0].wet, p.pots[1].wet);
        let mut p = garden(Species::Tomato, Weather::Heat);
        p.grow(0.08);
        assert!(0.5 - p.pots[0].wet > (0.5 - p.pots[1].wet) * 1.8, "{} {}", p.pots[0].wet, p.pots[1].wet);
        // And a soaked pot does not get wetter and wetter.
        let mut p = garden(Species::Tomato, Weather::Rain);
        for _ in 0..50 {
            p.grow(0.02);
            p.pots[0].plant.as_mut().unwrap().dead = false;
        }
        assert!(p.pots[0].wet <= 0.9);
    }

    #[test]
    fn storms_break_what_is_tall_and_snow_what_is_tender_but_never_kill() {
        let mut p = garden(Species::Tomato, Weather::Storm);
        assert!(p.wrong_with(&p.pots[0]).iter().any(|x| x.contains("STORM")) && !p.wrong_with(&p.pots[1]).iter().any(|x| x.contains("STORM")));
        p.grow(0.1);
        assert!(healths(&p)[0] < 0.95 && healths(&p)[1] > healths(&p)[0], "{:?}", healths(&p));
        // (Dry soil and wet feet kill, and not the wind.)
        let feels = p.feels(&p.pots[0]);
        assert_eq!((0..100).fold(1.0, |health, _| feels.harm(health, 0.1)), SPARES);
        // Herbs bear the snow, and a cactus does not.
        for (species, hurt) in [(Species::Basil, false), (Species::Anthurium, true)] {
            let mut p = garden(species, Weather::Snow);
            p.grow(0.05);
            assert_eq!(healths(&p)[0] < healths(&p)[1] - 0.02, hurt, "{species:?}");
        }
    }

    #[test]
    fn glass_and_cloth_keep_it_off() {
        let mut p = garden(Species::Tomato, Weather::Storm);
        let at = p.pots[0].at;
        assert!(p.in_the_open(at + Vec3::Y * 0.3));
        let shade = ShelfKind::ALL.into_iter().map(|kind| Shelf { id: 9, kind, at, turn: 0, tank: 0.0 }).find(|s| s.shade().is_some_and(|c| c.covers(at + Vec3::Y * 0.3))).expect("a parasol");
        p.shelves.push(shade);
        assert!(!p.in_the_open(at + Vec3::Y * 0.3) && p.feels(&p.pots[0]) == Feels::NOTHING);
    }

    #[test]
    fn people_are_told_in_time_once_and_only_if_it_matters() {
        for (out, told) in [(true, 1), (false, 0)] {
            let mut p = garden(Species::Tomato, Weather::Storm);
            if !out {
                p.pots.remove(0);
            }
            while p.weather_at(Site::House).kind == Weather::Storm {
                p.time -= 0.02;
            }
            let before = |p: &Play| p.notices.list.iter().filter(|n| n.kind == Kind::Weather).count();
            for _ in 0..10 {
                p.forecast();
                p.time += 0.002;
            }
            assert_eq!(before(&p), told);
        }
    }

    #[test]
    fn a_practice_house_has_no_weather() {
        let mut p = garden(Species::Tomato, Weather::Storm);
        p.sky = 0;
        assert!(p.feels(&p.pots[0]) == Feels::NOTHING && p.weather().kind == Weather::Clear);
    }

    #[test]
    fn rain_falls_on_the_lawn_and_not_into_the_rooms() {
        let home = testing::home();
        let (house, light) = (&home.house, &home.light);
        let p = Play::new(house, light);
        assert!(p.falls_to(house, 5.0, 5.0) > 2.5 && p.falls_to(house, -4.0, 18.0) < 0.5);
    }
}
