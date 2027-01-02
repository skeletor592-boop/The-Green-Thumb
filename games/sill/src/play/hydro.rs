//! Plants without soil: hydroponic systems, the net cups in them, and the tank that feeds them.

use super::{Act, FRESH_EARTH, Ghost, Heard, Item, Play, Plant, Pours, Wish, rounded};
use crate::{house::{House, called}, light::Light, notices::{Kind, News}, plants::{PotKind, Species}, shelves::{Family, Shelf}};
use glam::Vec3;

/// How many times faster than in soil they grow: water and food are always there.
pub(super) const HURRIES: f32 = 1.6;
/// How moist the roots are as long as there is water in the tank.
pub(super) const FLOATS: f32 = 0.8;
/// Litres that a plant of middling thirst drinks in a day.
pub(super) const DRINKS: f32 = 0.25;
/// What goes into the air from an open tank in a day, as a part of a full one, whether anything grows in it or not.
pub(super) const EVAPORATES: f32 = 0.08;
/// Under this it is said that a tank gets empty, as a part of a full one.
const LOW_TANK: f32 = 0.15;
/// Litres that come out of the first can in a second.
const FLOWS: f32 = 0.85;
/// Two places are the same if they are no further apart.
const SAME: f32 = 0.03;

impl Play {
    /// The system that a net cup is in.
    pub(super) fn system_at(&self, at: Vec3) -> Option<usize> {
        self.shelves.iter().position(|s| s.sites().any(|site| site.distance(at) < SAME))
    }

    /// The system that is looked at: itself, or one of its plants.
    pub fn aimed_system(&self) -> Option<&Shelf> {
        let by_cup = || self.aimed().filter(|p| p.kind == PotKind::Cup).and_then(|p| self.system_at(p.at)).map(|i| &self.shelves[i]);
        self.shelves.iter().find(|s| Some(s.id) == self.aim_shelf && s.kind.def().family == Family::Hydro).or_else(by_cup)
    }

    /// Whether a net cup can go there: into a hole of a system that is free.
    pub(super) fn cup_fits(&self, at: Vec3) -> Result<Vec3, &'static str> {
        if self.system_at(at).is_none() {
            return Err("IT GOES INTO A WATER SYSTEM");
        }
        if self.pots.iter().any(|p| p.kind == PotKind::Cup && p.at.distance(at) < SAME) { Err("SOMETHING GROWS THERE ALREADY") } else { Ok(at) }
    }

    /// Seeds go into the free hole nearest to where one looks. False if no system is looked at.
    pub(super) fn sow_in_water(&mut self, species: Species, w: &Wish, house: &House, light: &Light) -> bool {
        let Some(system) = self.aimed_system() else { return false };
        let (kind, name) = (PotKind::Cup, species.def().name);
        let (eye, way, full) = (self.eye(), self.ahead(), system.tank);
        let off = |p: Vec3| (eye + way * (p - eye).dot(way).max(0.0)).distance(p);
        let at = system.sites().map(rounded).filter(|p| self.cup_fits(*p).is_ok()).min_by(|a, b| off(*a).total_cmp(&off(*b)));
        let seeds = self.stock.count(Item::Seeds(species));
        let place = match at {
            _ if !species.likes_water() => Err(format!("{name} WANTS SOIL. HERBS, GREENS AND SMALL FRUIT GROW IN WATER")),
            _ if seeds == 0 => Err(format!("NO {name} SEEDS LEFT: ORDER SOME ON THE COMPUTER")),
            None => Err("EVERY PLACE IN IT IS TAKEN".into()),
            Some(at) => Ok(at),
        };
        if let Some(at) = at {
            self.ghost = Some(Ghost { kind, at, turn: 0.0, fits: place.is_ok() });
        }
        self.hint = match &place {
            Ok(_) => format!("SOW {name} HERE{}", self.stock.left(Item::Seeds(species))),
            Err(why) => why.clone(),
        };
        if !w.used {
            return true;
        }
        let Ok(at) = place else {
            self.heard.push(Heard::Refuse);
            return true;
        };
        self.sow_at(kind, species, at, if full > 0.0 { FLOATS } else { FRESH_EARTH }, house, light);
        self.tell(if full > 0.0 { format!("{name} SOWN") } else { format!("{name} SOWN. FILL THE TANK WITH WATER") });
        true
    }

    /// Sets a seed out in a place of its own, without a pot.
    pub(super) fn sow_at(&mut self, kind: PotKind, species: Species, at: Vec3, wet: f32, house: &House, light: &Light) {
        let mut pot = self.fresh(kind, at);
        let seed = pot.id.wrapping_mul(977) + (self.time * 1000.0) as u32 % 9973;
        (pot.soil, pot.wet, pot.plant) = (1.0, wet, Some(Plant::new(species, 0.0, seed)));
        self.acts.push(Act::Put { id: pot.id, kind, at: rounded(at), turn: 0.0 });
        self.acts.push(Act::Sow { id: pot.id, species, seed });
        self.sown();
        self.stock.take(Item::Seeds(species));
        self.stand(pot, house, light);
        self.does(super::Deed::Sow, at);
        self.heard.push(Heard::Sow);
    }

    /// Water from a can or a hose into the tank of what is looked at. False if that is no system.
    pub(super) fn fill_tank(&mut self, w: &Wish, pours: f32, holds: Option<f32>, dt: f32) -> bool {
        let Some(system) = self.aimed_system() else { return false };
        let (id, full, holds_all, onto) = (system.id, system.tank, system.kind.def().tank, self.aimed().map_or(system.at + Vec3::Y * 0.3 + crate::shelves::front(system.turn) * system.kind.def().size.z, |p| p.at));
        if holds.is_some() && self.can <= 0.0 {
            self.hint = "THE CAN IS EMPTY: FILL IT AT A TAP".into();
            return true;
        }
        self.hint = if full >= 1.0 { "THE TANK IS FULL".into() } else { format!("HOLD TO FILL THE TANK. {:.0}% FULL", full * 100.0) };
        if w.using && full < 1.0 {
            let by = dt * FLOWS * pours / holds_all;
            self.pour_in(id, by);
            self.acts.push(Act::Water { id, by });
            if let Some(holds) = holds {
                self.can = (self.can - dt * super::EMPTIES * pours / holds).max(0.0);
            }
            (self.pours, self.onto) = (Pours::Water, onto);
        }
        true
    }

    /// Adds to a tank, as a part of what it holds. The meter runs.
    pub(super) fn pour_in(&mut self, id: u32, by: f32) {
        if let Some(s) = self.shelves.iter_mut().find(|s| s.id == id && s.kind.def().tank > 0.0) {
            let full = (s.tank + by).clamp(0.0, 1.0);
            self.water.run((full - s.tank).max(0.0) * s.kind.def().tank);
            s.tank = full;
        }
    }

    /// Takes what the plants drank out of the tanks, litres for each shelf, and what went into the air.
    pub(super) fn drain(&mut self, drunk: &[f32], days: f32) {
        let mut told = Vec::new();
        for (s, litres) in self.shelves.iter_mut().zip(drunk).filter(|x| x.0.tank > 0.0) {
            let (d, before) = (s.kind.def(), s.tank);
            s.tank = (before - litres / d.tank - EVAPORATES * days).max(0.0);
            // (With nothing in it nobody has to hurry.)
            if *litres > 0.0 && before >= LOW_TANK && s.tank < LOW_TANK {
                // (What is pointed out is one of the plants in it.)
                let sites: Vec<Vec3> = s.sites().collect();
                let plant = self.pots.iter().filter(|p| sites.iter().any(|at| at.distance(p.at) < SAME)).find_map(|p| Some(p.plant.as_ref()?.seed));
                told.push(News { about: plant, ..News::of(Kind::Thirst, format!("THE {} IN THE {} NEEDS WATER: ITS TANK IS NEARLY EMPTY", d.name, called(s.at))) });
            }
        }
        for news in told {
            self.slow_down();
            self.announce(news);
        }
    }
}
