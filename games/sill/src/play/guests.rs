//! Several people in one house, as far as the rules go: what somebody at another seat does to it.

use super::{BRIMFUL, Body, Item, Play, Plant, Pot, SOIL_FOR_SEED, Tool};
use crate::{coop::{Act, SEAT_SHIFT}, foods::Fed, house::House, light::Light, plants::{Medium, PotKind}, soils::Mix};
use glam::Vec3;

impl Play {
    /// Becomes somebody at a seat of another house.
    pub fn visit(&mut self, seat: u8) {
        self.sit(seat);
        // Not all in one spot.
        const APART: f32 = 0.6;
        self.feet.z -= seat as f32 * APART * self.yaw.cos().signum();
    }

    /// What they make from now on is numbered by this seat.
    pub fn sit(&mut self, seat: u8) {
        (self.guest, self.seat, self.next_id) = (true, seat, (seat as u32) << SEAT_SHIFT);
    }

    /// Goes on counting after whatever this seat has made before: on an earlier visit, or whoever sat there then.
    pub fn count_on(&mut self) {
        let held = self.others.iter().filter_map(|o| o.holds.as_ref()).chain(self.carried.as_ref().map(|c| &c.pot));
        let made = self.pots.iter().chain(held).map(|p| p.id).chain(self.shelves.iter().map(|s| s.id));
        self.next_id = made.filter(|id| id >> SEAT_SHIFT == self.seat as u32).fold(self.next_id, u32::max);
    }

    pub fn body(&self) -> Body {
        Body { feet: self.feet, yaw: self.yaw, pitch: self.pitch, crouched: self.crouched > 0.5, tool: if self.carried.is_some() { Tool::Hands } else { self.tool }, kind: self.kind_in_hand() as u8, pours: self.pours, can: self.can, typing: self.typing, sits: self.sitting.is_some(), deed: self.deed, deeds: self.deeds, onto: self.onto, turn: self.carried.as_ref().map_or(0.0, |c| c.pot.turn), outfit: self.outfit }
    }

    /// Which can, soil, seeds or fertilizer is in the hand, by its place among all. 0 for anything else.
    pub fn kind_in_hand(&self) -> usize {
        match self.tool {
            Tool::Water => self.can_kind,
            Tool::Soil => self.soil_kind,
            Tool::Seeds => self.seed_kind,
            Tool::Food => self.food_kind,
            Tool::Care => self.cure_kind,
            Tool::Gear => self.gear_kind,
            _ => 0,
        }
    }

    /// What somebody at another seat carries.
    pub fn held_by(&self, seat: u8) -> Option<Pot> {
        self.lifted.iter().find(|l| l.0 == seat).map(|l| l.1.clone())
    }

    /// Whoever carried it has gone: it stands where it stood.
    pub fn put_back(&mut self, seat: u8, house: &House, light: &Light) {
        while let Some(i) = self.lifted.iter().position(|l| l.0 == seat) {
            let (_, mut pot, from) = self.lifted.remove(i);
            if pot.kind == PotKind::Ball {
                self.goes_home(pot, from, house, light);
                continue;
            }
            pot.at = self.home_for(pot.kind, from, house);
            self.stand(pot, house, light);
        }
    }

    /// Somebody at another seat did something. What cannot be is left undone, and they will hear
    /// how the house really is.
    pub fn done_by(&mut self, seat: u8, act: Act, house: &House, light: &Light) {
        // A step or two apart, two people may see a place a little differently.
        const NEAR: f32 = 0.1;
        let there = |p: &Self, id: u32| p.pots.iter().position(|x| x.id == id);
        let taken = |p: &Self, id: u32| there(p, id).is_some() || p.lifted.iter().any(|l| l.1.id == id) || p.carried.as_ref().is_some_and(|c| c.pot.id == id);
        let part = |x: f32| if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 };
        match act {
            Act::Put { id, kind, at, turn } => {
                if id >> SEAT_SHIFT == seat as u32 && !taken(self, id) && !matches!(kind, PotKind::Tree | PotKind::Ball) && let Some(at) = self.fits(kind, at, house).ok().filter(|to| to.distance(at) < NEAR) && self.stock.take(Item::Pot(kind)) {
                    let (soil, wet) = Pot::begins(kind);
                    self.stand(Pot { id, kind, at, turn, soil, mix: Mix::default(), wet, plant: None, fed: None, light: 0.0, toward: Vec3::Z }, house, light);
                }
            }
            Act::Soil { id, earth, by } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id) && let Ok(missing) = p.takes(earth) {
                    let all = self.stock.litres_of(earth);
                    let by = part(by).min(missing).min(*all / p.kind.litres());
                    *all = (*all - by * p.kind.litres()).max(0.0);
                    p.fill(earth, by);
                }
            }
            Act::Renew { id, earth } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id) && p.soggy() && earth != crate::soils::Earth::Perlite && self.stock.litres(earth) >= p.renews() {
                    let needs = p.renews();
                    let all = self.stock.litres_of(earth);
                    *all = (*all - needs).max(0.0);
                    p.renew(earth);
                }
            }
            Act::Water { id, by } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id) {
                    self.water.run(p.pour(part(by)));
                } else {
                    self.pour_in(id, part(by));
                }
            }
            Act::Sow { id, species, seed } => {
                // (Soil is told in round numbers.)
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id && p.plant.is_none() && p.soil > SOIL_FOR_SEED - 0.02 && p.kind.medium() == Medium::Soil && (p.kind != PotKind::Cup || species.likes_water())) && self.stock.take(Item::Seeds(species)) {
                    p.plant = Some(Plant::new(species, 0.0, seed));
                    self.sown();
                } else {
                    // A place in a bed is only there for its plant.
                    self.pots.retain(|p| p.id != id || !p.kind.rooted() || p.plant.is_some());
                }
            }
            Act::Feed { id, food } => {
                if self.pots.iter().any(|p| p.id == id && p.takes_food(food).is_ok()) && self.stock.take(Item::Food(food)) {
                    self.feed(id, food);
                }
            }
            Act::Treat { id, cure, well } => {
                if self.pots.iter().any(|p| p.id == id && p.takes_cure(cure).is_ok()) && self.stock.take(Item::Cure(cure)) {
                    self.treat_well(id, cure, part(well));
                }
            }
            Act::Prune { id } => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id).and_then(|p| p.plant.as_mut()) {
                    p.prune();
                }
            }
            Act::Lift { id } => {
                if let Some(i) = there(self, id).filter(|i| self.held_by(seat).is_none() && !self.pots[*i].kind.rooted()) {
                    let pot = self.pots.remove(i);
                    self.lifted.push((seat, pot.clone(), pot.at));
                }
            }
            Act::Down { id, at, turn } => {
                if let Some(i) = self.lifted.iter().position(|l| l.0 == seat && l.1.id == id) {
                    let (_, mut pot, from) = self.lifted.remove(i);
                    if pot.kind == PotKind::Ball {
                        return self.goes_home(pot, from, house, light);
                    }
                    pot.turn = turn.rem_euclid(std::f32::consts::TAU);
                    pot.at = self.fits(pot.kind, at, house).ok().filter(|to| to.distance(at) < NEAR).unwrap_or_else(|| self.home_for(pot.kind, from, house));
                    self.stand(pot, house, light);
                }
            }
            Act::Root { id, at } => {
                if let Some(i) = self.lifted.iter().position(|l| l.0 == seat && l.1.id == id) {
                    let (_, mut pot, from) = self.lifted.remove(i);
                    match self.fits(PotKind::Tree, at, house).ok().filter(|to| to.distance(at) < NEAR && pot.outgrown()) {
                        Some(at) => self.root(pot, at, house, light),
                        None => {
                            pot.at = self.home_for(pot.kind, from, house);
                            self.stand(pot, house, light);
                        }
                    }
                }
            }
            Act::Sleep { at } => if (self.sleepy() || self.creative()) && !self.still && Self::by_a_bed(at, house) {
                self.go_to_bed(seat, at);
            },
            Act::Harvest { id } => {
                if let Some((p, picks)) = self.pots.iter_mut().find(|p| p.id == id).and_then(|p| { let picks = p.picks(); Some((p.plant.as_mut()?, picks)) }) && let Some((_, back)) = p.ripe() {
                    p.picked(back);
                    self.stock.picked(p.species, picks);
                    self.harvests += 1;
                }
            }
            Act::Cut { id } => drop(self.cut(id)),
            Act::Stick { id, species, seed } => drop(self.stick(id, species, seed)),
            Act::Weed { id, out } => self.clear_weeds(id, out),
            Act::Pollinate { id, well } => drop(self.pollinate(id, well)),
            Act::Cook { what, well } => drop(self.serve(&what, well)),
            Act::Trim { id, clean } => drop(self.trim(id, clean)),
            Act::Dig { id, ball } => {
                if ball >> SEAT_SHIFT == seat as u32 && !taken(self, ball) && self.held_by(seat).is_none() && let Some(from) = self.pot(id).map(|p| p.at) && let Some(pot) = self.dig(id, ball) {
                    self.lifted.push((seat, pot, from));
                }
            }
            Act::PlantIn { id, .. } | Act::PlantOut { id, .. } | Act::PutBack { id, .. } => {
                let Some(i) = self.lifted.iter().position(|l| l.0 == seat && l.1.id == id && l.1.kind == PotKind::Ball) else { return };
                let (_, pot, from) = self.lifted.remove(i);
                let left = match act {
                    Act::PlantIn { to, .. } => self.plant_in(pot, to),
                    Act::PlantOut { at, .. } => self.plant_at(pot, at, house, light),
                    _ => Some(pot),
                };
                if let Some(pot) = left {
                    self.goes_home(pot, from, house, light);
                }
            }
            Act::Remove { id } => {
                if let Some(i) = there(self, id) && (self.pots[i].kind.rooted() || self.pots[i].plant.take().is_none()) {
                    let pot = self.pots.remove(i);
                    self.stock.add(Item::Pot(pot.kind), 1);
                }
            }
            Act::RestorePot(pot) => {
                if !taken(self, pot.id) && pot.kind != PotKind::Ball && let Some(at) = self.fits(pot.kind, pot.at, house).ok().filter(|to| to.distance(pot.at) < NEAR) && self.stock.take(Item::Pot(pot.kind)) {
                    self.stand(Pot { at, soil: part(pot.soil), mix: pot.mix.sane(), fed: pot.fed.and_then(Fed::sane), wet: pot.wet.clamp(0.0, BRIMFUL), ..pot }, house, light);
                }
            }
            Act::RestorePlant(id, plant) => {
                if let Some(p) = self.pots.iter_mut().find(|p| p.id == id && p.plant.is_none()) {
                    p.plant = Some(plant);
                }
            }
            Act::PutUp(shelf) => {
                if shelf.id >> SEAT_SHIFT == seat as u32 {
                    self.put_up_as(shelf, house);
                }
            }
            Act::TakeDown { id } => drop(self.take_down_one(id, house)),
            Act::Buy(list) => drop(self.order(list)),
            Act::Open { id } => drop(self.open(id)),
            Act::BuyHome(site) => drop(self.buy_home(site)),
            Act::Travel(site) => self.all_travel(site),
            Act::BuySprinklers(site) => drop(self.buy_sprinklers(site)),
            Act::Sprinklers(site, on) => self.turn_sprinklers(site, on),
            Act::TakeOrder(id) => drop(self.take_order(id)),
            Act::SendOrder(id) => drop(self.send_order(id)),
            Act::Sell { id } => drop(self.sell(id)),
            Act::SellGoods(species) => drop(self.sell_goods(species)),
            Act::Fitting(what, on) => self.turn(what, on),
            Act::Lamp(room, on) => {
                self.lamps.retain(|r| *r != room);
                if on && room.lamp().is_some() {
                    self.lamps.push(room);
                }
            }
        }
    }
}
