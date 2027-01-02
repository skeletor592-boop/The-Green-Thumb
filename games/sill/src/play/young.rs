//! Cuttings, culture jars, and the shovel that moves plants from one place to another.

use super::{Act, BESIDE_STONES, Carried, Deed, FRESH_EARTH, Ghost, Heard, Item, Play, Plant, Pot, REACH, SOIL_FOR_SEED, Wish, rounded};
use crate::{
    foods::Food,
    house::{House, called},
    light::Light,
    notices::{Kind, News},
    plants::{Medium, PotKind, SAPLING, Species},
    soils::Mix,
    young::{Cradle, Gear, HEAD_START, OLD_ENOUGH, PLANTLETS, SETS_BACK, Stage, WELL_ENOUGH, Way, Young},
};
use glam::Vec3;

/// Litres around the roots of a plant that is dug out of a bed.
const OUT_OF_A_BED: f32 = 3.0;
/// At least that full is a pot after something was moved into it.
const LEAST_SOIL: f32 = 0.6;
/// How near two places are that are the same.
const SAME: f32 = 0.03;

impl Plant {
    /// A piece of another plant.
    pub(crate) fn piece(species: Species, seed: u32, stage: Stage) -> Self {
        Self { young: Some(Young::new(stage)), ..Self::new(species, HEAD_START, seed) }
    }
}

impl Pot {
    /// How a new one is filled: a jar for cuttings wants water, and one for cultures comes ready.
    pub(crate) fn begins(kind: PotKind) -> (f32, f32) {
        match kind.medium() {
            _ if kind.rooted() => (1.0, FRESH_EARTH),
            Medium::Soil => (0.0, 0.0),
            Medium::Water => (1.0, 0.0),
            Medium::Gel => (1.0, 1.0),
        }
    }

    /// Whether there is a piece of its plant to spare, or why not.
    pub fn gives_cutting(&self) -> Result<Species, String> {
        let Some(p) = &self.plant else { return Err("NOTHING GROWS IN IT".into()) };
        let name = p.species.def().name;
        match p {
            _ if p.dead => Err("DEAD: CLEAR IT AWAY".into()),
            _ if p.young.is_some() => Err("IT IS STILL A CUTTING ITSELF".into()),
            _ if p.species.way() == Way::Seed => Err(format!("{name} ONLY GROWS FROM SEED")),
            _ if p.sick.is_some() => Err("TAKE CUTTINGS FROM A HEALTHY PLANT: CURE IT FIRST".into()),
            _ if p.health < WELL_ENOUGH => Err("TOO WEAK TO TAKE A CUTTING FROM".into()),
            _ if p.age < OLD_ENOUGH => Err("TOO YOUNG TO TAKE A CUTTING FROM".into()),
            _ => Ok(p.species),
        }
    }

    /// Whether a cutting can be put into it, or why not.
    pub fn takes_cutting(&self, species: Species) -> Result<(), String> {
        match self.kind.medium() {
            _ if self.plant.is_some() => Err("SOMETHING GROWS IN IT ALREADY".into()),
            _ if self.kind.rooted() => Err("START IT IN A POT OR A JAR".into()),
            Medium::Water if !species.roots_in_water() => Err(format!("{} ROTS IN WATER: PUT IT IN DAMP SOIL", species.def().name)),
            Medium::Water if self.wet < super::DRY => Err("FILL THE JAR WITH WATER FIRST".into()),
            Medium::Soil if self.soil < SOIL_FOR_SEED => Err("IT NEEDS MORE SOIL FIRST".into()),
            _ => Ok(()),
        }
    }

    /// Whether what grows in it can be dug up, or why not.
    pub fn digs(&self) -> Result<(), String> {
        let Some(p) = &self.plant else { return Err("NOTHING GROWS IN IT".into()) };
        match p.young {
            _ if p.dead => Err("DEAD: CLEAR IT AWAY".into()),
            Some(y) if y.stage == Stage::Cutting && !y.ready() => Err("IT HAS NO ROOTS YET: LEAVE IT FOR A WHILE".into()),
            Some(y) if y.stage == Stage::Culture && !y.ready() => Err("STILL MULTIPLYING: LEAVE THE JAR SHUT".into()),
            _ => Ok(()),
        }
    }

    /// Whether what was dug up can go into it, or why not.
    fn takes_ball(&self, ball: &Pot) -> Result<(), String> {
        let bare = ball.soil <= 0.0;
        match self.kind.medium() {
            _ if self.plant.is_some() => Err("SOMETHING GROWS IN IT ALREADY: AIM AT AN EMPTY POT".into()),
            Medium::Water | Medium::Gel => Err("JARS ARE FOR CUTTINGS: AIM AT A POT OR A BED".into()),
            Medium::Soil if bare && self.soil < SOIL_FOR_SEED => Err("ITS ROOTS ARE BARE: PUT SOIL IN THE POT FIRST".into()),
            Medium::Soil if ball.plant.as_ref().is_some_and(|p| p.species.is_tree() && p.age > SAPLING) => Err("TOO LARGE FOR A POT: PLANT IT IN A BED OR THE LAWN".into()),
            Medium::Soil => Ok(()),
        }
    }

    /// Takes the plant out, with the soil around its roots. What stays behind is an empty pot.
    fn dig(&mut self, ball: u32) -> Option<Pot> {
        let (medium, bare) = (self.kind.medium(), self.kind == PotKind::Cup);
        let (soil, plant) = match medium {
            Medium::Gel => {
                let (culture, seed) = (self.plant.as_mut()?, self.id);
                let young = culture.young.as_mut()?;
                young.left = young.left.saturating_sub(1);
                let (left, species) = (young.left, culture.species);
                let small = Plant::piece(species, culture.seed.wrapping_add(seed).wrapping_add(left as u32 * 131), Stage::Soft);
                if left == 0 {
                    self.plant = None;
                }
                (0.0, small)
            }
            Medium::Water => (0.0, self.plant.take()?),
            Medium::Soil => {
                let litres = if bare { 0.0 } else if self.kind.in_earth() { OUT_OF_A_BED } else { self.kind.litres() * self.soil };
                (litres / PotKind::MOST_IN_A_BALL, self.plant.take()?)
            }
        };
        /// Roots out of water or gel are as moist as that.
        const MOIST: f32 = 0.6;
        let out = Pot { id: ball, kind: PotKind::Ball, soil: soil.min(1.0), wet: if soil > 0.0 { self.wet } else { MOIST }, mix: self.mix, fed: self.fed.take(), plant: Some(plant), ..self.clone() };
        if medium == Medium::Soil {
            (self.soil, self.wet, self.mix) = (0.0, 0.0, Mix::default());
        }
        Some(out)
    }

    /// Puts what was dug up into it, with the soil it brings if there is none.
    fn settle(&mut self, ball: Pot) {
        if self.soil < SOIL_FOR_SEED {
            let brings = ball.soil * PotKind::MOST_IN_A_BALL / self.kind.litres();
            (self.soil, self.mix, self.wet) = (brings.clamp(LEAST_SOIL, 1.0), ball.mix, ball.wet);
        } else {
            self.wet = (self.wet + ball.wet) * 0.5;
        }
        self.fed = ball.fed.or(self.fed);
        self.plant = ball.plant.map(|p| Plant { young: p.young.filter(|y| y.stage == Stage::Soft), ..p });
    }

    /// What it is like for a young plant in it.
    pub(super) fn cradle(&self, moist: bool, light: f32) -> Cradle {
        Cradle { moist, powder: self.fed.is_some_and(|f| f.food == Food::Rooting), wet: self.wet >= super::DRY, light }
    }

    /// Lets a young plant get further. Gives what there is to tell of it.
    pub(super) fn bring_up(&mut self, days: f32, at: Cradle) -> Option<News> {
        let (kind, place) = (self.kind.medium(), called(self.at));
        let p = self.plant.as_mut().filter(|p| !p.dead)?;
        let was = p.young?;
        let now = was.after(p.species, days, at);
        p.young = Some(now);
        if was.ready() || !now.ready() {
            return None;
        }
        let name = p.species.def().name;
        let seed = p.seed;
        Some(News::on(seed, Kind::Rooted, match now.stage {
            Stage::Culture => format!("{} {name} PLANTLETS IN THE {place} ARE READY: TAKE THEM OUT WITH THE SHOVEL", now.left),
            Stage::Cutting if kind == Medium::Water => format!("THE {name} CUTTING IN THE {place} HAS ROOTS: MOVE IT INTO SOIL WITH THE SHOVEL"),
            // (What is where it is to stay simply grows on.)
            stage => {
                p.young = None;
                format!("THE {name} IN THE {place} {}", if stage == Stage::Cutting { "HAS ROOTS AND GROWS ON" } else { "IS USED TO THE OPEN AIR NOW" })
            }
        }))
    }
}

impl Play {
    /// Takes a piece of a plant.
    pub(super) fn cut(&mut self, id: u32) -> Option<Species> {
        let pot = self.pots.iter_mut().find(|p| p.id == id)?;
        let species = pot.gives_cutting().ok()?;
        if let Some(p) = &mut pot.plant {
            p.age = (p.age - SETS_BACK).max(0.0);
        }
        self.stock.add(Item::Cutting(species), 1);
        Some(species)
    }

    /// Puts a cutting into a pot or a jar.
    pub(super) fn stick(&mut self, id: u32, species: Species, seed: u32) -> bool {
        let Some(pot) = self.pots.iter_mut().find(|p| p.id == id && p.takes_cutting(species).is_ok()) else { return false };
        if !self.stock.take(Item::Cutting(species)) {
            return false;
        }
        pot.plant = Some(Plant::piece(species, seed, if pot.kind.medium() == Medium::Gel { Stage::Culture } else { Stage::Cutting }));
        true
    }

    /// Digs a plant up. Its place in a bed goes with it.
    pub(super) fn dig(&mut self, id: u32, ball: u32) -> Option<Pot> {
        let pot = self.pots.iter_mut().find(|p| p.id == id && p.digs().is_ok())?;
        let out = pot.dig(ball)?;
        self.pots.retain(|p| p.id != id || !p.kind.rooted());
        Some(out)
    }

    /// Puts what was dug up into a pot. Gives it back if that cannot be.
    pub(super) fn plant_in(&mut self, ball: Pot, to: u32) -> Option<Pot> {
        match self.pots.iter_mut().find(|p| p.id == to && p.takes_ball(&ball).is_ok()) {
            Some(pot) => {
                pot.settle(ball);
                None
            }
            None => Some(ball),
        }
    }

    /// What kind of place in the earth a plant that was dug up needs.
    fn earth_for(ball: &Pot) -> PotKind {
        if ball.plant.as_ref().is_some_and(|p| p.species.is_tree() && p.age >= SAPLING) { PotKind::Tree } else { PotKind::Ground }
    }

    /// Plants it in the earth, if there is room. Gives it back if not.
    pub(super) fn plant_at(&mut self, ball: Pot, at: Vec3, house: &House, light: &Light) -> Option<Pot> {
        const NEAR: f32 = 0.1;
        let kind = Self::earth_for(&ball);
        let Some(at) = self.fits(kind, at, house).ok().filter(|to| to.distance(at) < NEAR) else { return Some(ball) };
        let mut place = Pot { kind, at, soil: 1.0, wet: FRESH_EARTH, plant: None, ..ball.clone() };
        place.settle(ball);
        self.stand(place, house, light);
        None
    }

    /// Puts what was dug up back where it came from, into a list of pots: whoever had it has gone, or thought
    /// better of it.
    pub(super) fn put_home(&self, all: &mut Vec<Pot>, ball: Pot, from: Vec3) {
        if let Some(pot) = all.iter_mut().find(|p| p.at.distance(from) < SAME) {
            match (&mut pot.plant, pot.kind.medium()) {
                (Some(Plant { young: Some(y), .. }), Medium::Gel) => return y.left = (y.left + 1).min(PLANTLETS),
                (None, Medium::Gel) => {
                    pot.plant = ball.plant.map(|p| Plant { young: Some(Young { far: 1.0, left: 1, ..Young::new(Stage::Culture) }), ..p });
                    return;
                }
                (None, Medium::Water) => return pot.plant = ball.plant,
                (None, Medium::Soil) => return pot.settle(ball),
                _ => {}
            }
        }
        let kind = if self.system_at(from).is_some() { PotKind::Cup } else if self.soil_at(from, 0.0).is_some() || Self::earth_for(&ball) == PotKind::Tree { Self::earth_for(&ball) } else { PotKind::Terracotta };
        let mut place = Pot { kind, at: from, plant: None, soil: if kind.rooted() { 1.0 } else { 0.0 }, ..ball.clone() };
        place.settle(ball);
        all.push(place);
    }

    /// The same, in the house as it is.
    pub(super) fn goes_home(&mut self, ball: Pot, from: Vec3, house: &House, light: &Light) {
        let id = ball.id;
        let mut all = std::mem::take(&mut self.pots);
        self.put_home(&mut all, ball, from);
        self.pots = all;
        // (If its pot has gone meanwhile it has a new one, which needs a place of its own.)
        if let Some(i) = self.pots.iter().position(|p| p.id == id) {
            let mut pot = self.pots.remove(i);
            pot.at = self.home_for(pot.kind, pot.at, house);
            if pot.kind.rooted() && self.fits(pot.kind, pot.at, house).is_err() {
                pot.kind = PotKind::Terracotta;
                pot.at = self.home_for(pot.kind, pot.at.with_y(house.ground(pot.at)), house);
            }
            self.stand(pot, house, light);
        }
    }

    /// Whether what is carried was dug up, and has to be planted again.
    pub fn has_dug(&self) -> bool {
        self.carried.as_ref().is_some_and(|c| c.pot.kind == PotKind::Ball)
    }

    /// Shovel, shears, the rake, and cuttings in the hand.
    pub(super) fn propagate(&mut self, w: &Wish, house: &House, dt: f32) {
        let species = Species::ALL[self.cutting_kind];
        let cuts = self.tool == super::Tool::Cuttings;
        let gear = Gear::ALL[self.gear_kind];
        if gear == Gear::Rake && !cuts {
            return self.rake(w, house, dt);
        }
        let Some(i) = self.pots.iter().position(|p| Some(p.id) == self.aim) else {
            self.hint = match gear {
                _ if cuts && self.stock.count(Item::Cutting(species)) == 0 => format!("NO {} CUTTINGS LEFT: TAKE ONE WITH THE SHEARS", species.def().name),
                _ if cuts => "AIM AT DAMP SOIL, A ROOTING JAR OR A CULTURE JAR".into(),
                Gear::Shovel => "AIM AT A PLANT TO DIG IT UP".into(),
                Gear::Shears => "AIM AT A PLANT TO TRIM IT OR TO TAKE A CUTTING".into(),
                Gear::Hands | Gear::Rake => String::new(),
            };
            return;
        };
        let (id, at, kind) = (self.pots[i].id, self.pots[i].at, self.pots[i].kind);
        if cuts {
            let fits = if self.stock.count(Item::Cutting(species)) == 0 { Err(format!("NO {} CUTTINGS LEFT: TAKE ONE WITH THE SHEARS", species.def().name)) } else { self.pots[i].takes_cutting(species) };
            let name = species.def().name;
            self.hint = fits.as_ref().map_or_else(String::clone, |()| match kind.medium() {
                Medium::Gel => format!("START A {name} CULTURE{}", self.stock.left(Item::Cutting(species))),
                _ => format!("PUT THE {name} CUTTING IN{}", self.stock.left(Item::Cutting(species))),
            });
            if !w.used {
                return;
            }
            let seed = self.next_id.wrapping_mul(977) + (self.time * 1000.0) as u32 % 9973;
            if fits.is_err() || !self.stick(id, species, seed) {
                return self.heard.push(Heard::Refuse);
            }
            self.next_id += 1;
            self.acts.push(Act::Stick { id, species, seed });
            self.heard.push(Heard::Sow);
            self.does(Deed::Sow, at);
            return self.tell(match kind.medium() {
                Medium::Gel => format!("IT BECOMES {PLANTLETS} PLANTLETS IN A FEW DAYS"),
                Medium::Water => "KEEP WATER IN THE JAR UNTIL IT HAS ROOTS".to_string(),
                Medium::Soil => "KEEP THE SOIL DAMP UNTIL IT HAS ROOTS".to_string(),
            });
        }
        match gear {
            Gear::Shovel => {
                let fits = self.pots[i].digs();
                let name = self.pots[i].plant.as_ref().map_or("", |p| p.species.def().name);
                self.hint = fits.as_ref().map_or_else(String::clone, |()| if kind.medium() == Medium::Gel { format!("TAKE A {name} PLANTLET OUT") } else { format!("DIG UP THE {name}") });
                if !w.used {
                    return;
                }
                let ball = self.next_id + 1;
                let Some(pot) = fits.ok().and_then(|()| self.dig(id, ball)) else { return self.heard.push(Heard::Refuse) };
                self.next_id = ball;
                self.acts.push(Act::Dig { id, ball });
                self.carried = Some(Carried { from: at, pot });
                self.aim = None;
                self.heard.push(Heard::Sow);
                self.does(Deed::Sow, at);
            }
            Gear::Shears => {
                if self.pots[i].plant.as_ref().is_some_and(|p| p.untidy()) {
                    self.hint = "OVERGROWN: TRIM IT".into();
                    if w.used {
                        self.begin_trim(id);
                    }
                    return;
                }
                let fits = self.pots[i].gives_cutting();
                self.hint = match &fits {
                    Ok(s) => format!("TAKE A {} {}", s.def().name, s.way().name()),
                    Err(why) => why.clone(),
                };
                if !w.used {
                    return;
                }
                let Some(species) = fits.ok().and_then(|_| self.cut(id)) else { return self.heard.push(Heard::Refuse) };
                self.acts.push(Act::Cut { id });
                self.heard.push(Heard::Snip);
                self.does(Deed::Snip, at);
                self.tell(if species.roots_in_water() { "IT IS IN THE BAG. ROOT IT IN A JAR OF WATER OR IN DAMP SOIL" } else { "IT IS IN THE BAG. ROOT IT IN DAMP SOIL" });
            }
            // (Hands take things elsewhere, and the rake has been dealt with.)
            Gear::Hands | Gear::Rake => {}
        }
    }

    /// What was dug up goes back to where it grew.
    pub(super) fn back_into_the_earth(&mut self, house: &House, light: &Light) {
        let Some(c) = self.carried.take() else { return };
        let home = self.pots.iter().find(|p| p.at.distance(c.from) < SAME).map_or(c.pot.id, |p| p.id);
        self.acts.push(Act::PutBack { id: c.pot.id, home });
        self.goes_home(c.pot, c.from, house, light);
    }

    /// What was dug up is carried until it is planted.
    pub(super) fn replant(&mut self, w: &Wish, house: &House, light: &Light) {
        let Some(c) = &self.carried else { return };
        let (id, name) = (c.pot.id, c.pot.plant.as_ref().map_or("PLANT", |p| p.species.def().name));
        if w.remove {
            self.back_into_the_earth(house, light);
            self.heard.push(Heard::Sow);
            self.tell("BACK WHERE IT WAS");
            return;
        }
        if let Some(to) = self.look_for(house) {
            let Some(pot) = self.pot(to) else { return };
            let (fits, at) = (pot.takes_ball(&c.pot), pot.at);
            self.aim = Some(to);
            self.hint = fits.as_ref().map_or_else(String::clone, |()| format!("PLANT THE {name} IN IT"));
            if !w.used {
                return;
            }
            let Some(c) = self.carried.take_if(|_| fits.is_ok()) else { return self.heard.push(Heard::Refuse) };
            if let Some(pot) = self.plant_in(c.pot, to) {
                self.carried = Some(Carried { pot, from: c.from });
                return self.heard.push(Heard::Refuse);
            }
            self.acts.push(Act::PlantIn { id, to });
            return self.planted(at);
        }
        let kind = Self::earth_for(&c.pot);
        let hit = self.cast(house, self.eye(), self.ahead(), REACH + 0.4).filter(|h| h.normal.y > 0.5).map(|h| Self::level(h.at, house));
        let Some(at) = hit.filter(|at| if kind == PotKind::Tree { self.earth_fits(kind, *at, house).is_ok() } else { self.bedded(*at, BESIDE_STONES.min(0.05)) }) else {
            self.hint = format!("AIM AT AN EMPTY POT OR A BED FOR THE {name}");
            return;
        };
        let at = if w.snap { self.in_row(kind, at, house) } else { at };
        let place = self.stands(kind, at, w.snap, house);
        self.ghost = Some(Ghost { kind, at: place.unwrap_or(at), turn: 0.0, fits: place.is_ok() });
        self.hint = place.map_or_else(String::from, |_| format!("PLANT THE {name} HERE"));
        if !w.used {
            return;
        }
        let (Ok(at), Some(c)) = (place, self.carried.take_if(|_| place.is_ok())) else { return self.heard.push(Heard::Refuse) };
        let at = rounded(at);
        if let Some(pot) = self.plant_at(c.pot, at, house, light) {
            self.carried = Some(Carried { pot, from: c.from });
            return self.heard.push(Heard::Refuse);
        }
        self.acts.push(Act::PlantOut { id, at });
        self.planted(at);
    }

    fn planted(&mut self, at: Vec3) {
        self.heard.push(Heard::Sow);
        self.does(Deed::Sow, at);
        self.tell("IT GROWS ON HERE");
    }
}
