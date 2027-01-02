//! Buying and selling on the computer, and the parcels that come of it.

use super::{Act, Deed, Heard, Light, List, Moved, Parcel, Play, Pot, REACH, Thing, Wish, rounded};
use crate::{
    notices::Kind,
    house::{fittings::Fitting, House, Site, Solid, enters},
    plants::Species,
    stock::{CLEARED, DELIVERY, DOORSTEP_HOLDS, MOST_ORDERED, MOST_PARCELS, cost},
};
use glam::Vec3;

/// Seconds it takes from one house to the other.
pub(super) const TRIP: f32 = 1.8;
/// How long, high and deep a parcel is, by half.
pub const PARCEL: Vec3 = Vec3::new(0.21, 0.17, 0.17);

impl Parcel {
    /// The middle of its foot, once it has come. It stands before whichever door one is at.
    pub fn at(&self, site: Site) -> Option<Vec3> {
        self.slot.and_then(|s| site.parcels().get(s as usize).copied())
    }

    fn reach(&self, site: Site) -> Option<(Vec3, Vec3)> {
        let at = self.at(site)?;
        Some((at - PARCEL.with_y(0.0), at + PARCEL + Vec3::Y * PARCEL.y))
    }
}

impl Play {
    pub(super) fn parcel_solids(&self) -> Vec<(u32, Solid)> {
        // An open one is on its way out, and nobody trips over it.
        let closed = || self.parcels.iter().filter(|p| p.open.is_none());
        Site::ALL.into_iter().flat_map(|site| closed().filter_map(move |p| p.reach(site).map(|(lo, hi)| (p.id, Solid { lo, hi, colour: Vec3::ONE, flat: false, shades: false })))).collect()
    }

    /// The computer, the storage racks, or a parcel: whichever is looked at from close by.
    pub(super) fn look_for_thing(&self, house: &House) -> Option<Thing> {
        let (eye, way) = (self.eye(), self.ahead());
        let far = self.cast(house, eye, way, REACH).map_or(REACH, |h| h.far + 0.12);
        let seen = |lo: Vec3, hi: Vec3| enters(eye, way, far, lo, hi).map(|x| x.0);
        let own = house.computers.iter().map(|c| (Thing::Computer, *c)).chain(house.racks.iter().map(|r| (Thing::Storage, *r))).chain(house.beds.iter().map(|b| (Thing::Bed, *b)));
        let parcels = self.parcels.iter().filter(|p| p.open.is_none()).filter_map(|p| Some((Thing::Parcel(p.id), p.reach(self.site())?)));
        let fittings = Fitting::ALL.into_iter().filter(|x| x.site() == self.site()).map(|x| (Thing::Fitting(x), x.reach()));
        // (Something in the hand can be put down on a bench.)
        let seats = house.seats.iter().enumerate().filter(|_| self.tool == super::Tool::Hands && self.sitting.is_none()).map(|(i, s)| (Thing::Seat(i), (s.lo, s.hi)));
        own.chain(parcels).chain(fittings).chain(seats).filter_map(|(thing, (lo, hi))| Some((seen(lo, hi)?, thing))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    }

    pub(super) fn use_thing(&mut self, thing: Thing, w: &Wish) {
        // There is one chair in each house.
        if thing == Thing::Computer && self.others.iter().any(|o| o.body.typing && Site::at(o.body.feet) == self.site()) {
            self.hint = "SOMEBODY IS AT THE COMPUTER".into();
            if w.used {
                self.heard.push(Heard::Refuse);
            }
            return;
        }
        let bed = self.awake_because();
        self.hint = match thing {
            Thing::Computer => "USE THE COMPUTER",
            Thing::Storage => "SEE WHAT IS IN STORAGE",
            Thing::Parcel(_) => "OPEN THE PARCEL",
            Thing::Fitting(what) => what.hint(self.on.contains(&what)),
            Thing::Bed => bed.as_deref().unwrap_or("SLEEP TILL MORNING"),
            Thing::Seat(_) => "SIT DOWN",
        }.into();
        if let Thing::Fitting(what) = thing && w.harvest && what.burns() && self.on.contains(&what) {
            return self.begin_cooking(what);
        }
        if !w.used {
            return;
        }
        if let Thing::Fitting(what) = thing {
            let on = !self.on.contains(&what);
            self.turn(what, on);
            self.acts.push(Act::Fitting(what, on));
            self.heard.push(match (what.burns(), on) {
                (true, true) => Heard::Light,
                (true, false) => Heard::PutOut,
                _ => Heard::Lamp,
            });
            return self.does(Deed::Lamp, what.at());
        }
        if thing == Thing::Bed {
            if self.awake_because().is_some() {
                return self.heard.push(Heard::Refuse);
            }
            // (A guest's night begins when the host says so, as everybody's does.)
            if self.guest {
                self.acts.push(Act::Sleep { at: self.feet });
            } else {
                self.go_to_bed(self.seat, self.feet);
            }
            return;
        }
        let Thing::Parcel(id) = thing else {
            self.called = Some(thing);
            return self.heard.push(Heard::Choose);
        };
        let at = self.parcels.iter().find(|p| p.id == id).and_then(|p| p.at(self.site())).unwrap_or(self.feet);
        if let Some(holds) = self.open(id) {
            self.acts.push(Act::Open { id });
            self.heard.push(Heard::Open);
            self.does(Deed::Open, at);
            let list: Vec<String> = holds.iter().map(|(item, n)| format!("{} {}", *n as u16 * item.uses(), item.name())).collect();
            const SAID: usize = 3;
            let more = if list.len() > SAID { format!(" AND {} MORE", list.len() - SAID) } else { String::new() };
            self.tell(format!("{}{more}: NOW IN STORAGE", list.iter().take(SAID).cloned().collect::<Vec<_>>().join(", ")));
        }
    }

    /// Orders something, if there is money for it. Says why not.
    pub fn order(&mut self, list: List) -> Result<(), &'static str> {
        let list: List = list.into_iter().filter(|x| x.1 > 0 && x.0.is_sold()).map(|(item, n)| (item, n.min(MOST_ORDERED))).collect();
        if list.is_empty() {
            return Err("THERE IS NOTHING IN THE CART");
        }
        if self.parcels.len() >= MOST_PARCELS {
            return Err("OPEN THE PARCELS AT THE FRONT DOOR FIRST");
        }
        let Some(left) = self.stock.money.checked_sub(cost(&list)) else { return Err("THERE IS NOT ENOUGH MONEY FOR THAT") };
        self.stock.money = left;
        self.next_id += 1;
        self.parcels.push(Parcel { id: self.next_id, due: self.time + DELIVERY, slot: None, open: None, holds: list });
        Ok(())
    }

    /// Turns something on or off.
    pub(super) fn turn(&mut self, what: Fitting, on: bool) {
        self.on.retain(|x| *x != what);
        if on {
            self.on.push(what);
        }
    }

    /// Opens a parcel that has come. What was in it is in the storage room at once.
    pub(super) fn open(&mut self, id: u32) -> Option<List> {
        let p = self.parcels.iter_mut().find(|p| p.id == id && p.slot.is_some() && p.open.is_none())?;
        p.open = Some(0.0);
        self.done.opened += 1;
        let holds = p.holds.clone();
        for (item, n) in &holds {
            self.stock.unpack(*item, *n as u16);
        }
        self.rebuild();
        Some(holds)
    }

    /// Dollars somebody would give for the plant in a pot: nothing until it is fully grown.
    pub fn worth(pot: &super::Pot) -> Option<u32> {
        let p = pot.plant.as_ref().filter(|p| !p.dead && p.age >= 1.0)?;
        // One that has suffered fetches less.
        const LEAST: f32 = 0.5;
        /// Nor does one that nobody has trimmed.
        const UNTIDY: f32 = 0.7;
        let tidy = if p.untidy() { UNTIDY } else { 1.0 };
        Some(((tidy * p.species.def().sells as f32 * (LEAST + (1.0 - LEAST) * p.health * p.sick.map_or(1.0, |s| 1.0 - s.much * 0.5))).round() as u32).max(1))
    }

    /// Sells the plant out of a pot. The pot stays, with its soil.
    pub(super) fn sell(&mut self, id: u32) -> Option<(Species, u32)> {
        let pot = self.pots.iter_mut().find(|p| p.id == id)?;
        let dollars = Self::worth(pot)?;
        let species = pot.plant.take()?.species;
        self.stock.earn(dollars);
        // Out of a bed it takes its place along.
        self.pots.retain(|p| p.id != id || !p.kind.rooted());
        Some((species, dollars))
    }

    pub(super) fn sell_goods(&mut self, species: Species) -> Option<u32> {
        let many = std::mem::take(self.stock.goods_of(species)) as u32;
        let dollars = many * species.def().harvest_sells;
        self.stock.earn(dollars);
        (many > 0).then_some(dollars)
    }

    /// The player's own trade, which others in the house hear of. Gives what there is to say.
    pub fn trade(&mut self, act: Act) -> String {
        let said = match &act {
            Act::Buy(list) => match self.order(list.clone()) {
                Ok(()) => "ORDERED. IT COMES TO THE FRONT DOOR IN HALF AN HOUR".into(),
                Err(why) => {
                    self.heard.push(Heard::Refuse);
                    return why.into();
                }
            },
            Act::Sell { id } => match self.sell(*id) {
                Some((species, dollars)) => format!("{} SOLD FOR ${dollars}", species.def().name),
                None => return "THAT ONE IS NOT THERE ANY MORE".into(),
            },
            Act::SellGoods(species) => match self.sell_goods(*species) {
                Some(dollars) => format!("SOLD FOR ${dollars}"),
                None => return "NONE OF THAT IS LEFT".into(),
            },
            Act::TakeOrder(id) => match self.take_order(*id) {
                Ok(order) => format!("IT IS YOURS. {} WAITS {} DAYS", order.from(), order.days()),
                Err(why) => {
                    self.heard.push(Heard::Refuse);
                    return why.into();
                }
            },
            Act::SendOrder(id) => match self.send_order(*id) {
                Ok(order) => format!("SENT. {} PAID ${}", order.from(), order.pays),
                Err(why) => {
                    self.heard.push(Heard::Refuse);
                    return why.into();
                }
            },
            Act::BuyHome(site) => match self.buy_home(*site) {
                Ok(()) => format!("THE {} IS YOURS", site.name()),
                Err(why) => {
                    self.heard.push(Heard::Refuse);
                    return why.into();
                }
            },
            Act::BuySprinklers(site) => match self.buy_sprinklers(*site) {
                Ok(()) => "THEY ARE IN, AND COME ON EVERY MORNING AT 6".into(),
                Err(why) => {
                    self.heard.push(Heard::Refuse);
                    return why.into();
                }
            },
            Act::Sprinklers(site, on) => {
                self.turn_sprinklers(*site, *on);
                self.acts.push(act.clone());
                self.heard.push(Heard::Lamp);
                return if *on { "ON: THEY WATER EVERYTHING AT 6 IN THE MORNING" } else { "OFF: YOU WATER BY HAND" }.into();
            }
            _ => return String::new(),
        };
        self.acts.push(act);
        self.heard.push(Heard::Till);
        said
    }

    /// Buys the next house, if it is that and there is money for it. Says why not.
    pub(super) fn buy_home(&mut self, site: Site) -> Result<(), &'static str> {
        if self.owns(site) {
            return Err("IT IS YOURS ALREADY");
        }
        if self.bought.next() != Some(site) {
            return Err("ANOTHER ONE COMES FIRST");
        }
        self.stock.money = self.stock.money.checked_sub(site.price()).ok_or("THERE IS NOT ENOUGH MONEY FOR THAT")?;
        self.bought = site;
        self.note(Kind::House, format!("THE {} IS YOURS. GO THERE BY COMPUTER", site.name()));
        Ok(())
    }

    /// The house one is in, with the land around it.
    pub fn site(&self) -> Site {
        Site::at(self.feet)
    }

    pub fn owns(&self, site: Site) -> bool {
        site.rung() <= self.bought.rung()
    }

    /// Sets out for the other house, and everybody with them. It gets dark, and then one is there. False if it is not
    /// theirs.
    pub fn travel(&mut self, to: Site) -> bool {
        if !self.owns(to) || to == self.site() || self.asleep() {
            return false;
        }
        self.trip = Some((to, 0.0));
        self.heard.push(Heard::Sit);
        if self.guest {
            self.acts.push(Act::Travel(to));
        } else {
            self.moved = Moved { number: self.moved.number + 1, to };
        }
        true
    }

    /// As the host: somebody at another seat has set out, so everybody does.
    pub(super) fn all_travel(&mut self, to: Site) {
        if self.owns(to) {
            self.moves_too(Moved { number: self.moved.number + 1, to });
        }
    }

    /// Goes along to another house, unless one has heard of that already or is there.
    pub(crate) fn moves_too(&mut self, moved: Moved) {
        if moved.number <= self.moved.number {
            return;
        }
        self.moved = moved;
        if self.trip.map_or(self.site(), |t| t.0) != moved.to {
            self.trip = Some((moved.to, 0.0));
            self.heard.push(Heard::Sit);
        }
    }

    /// Lets a little of the way go by. False if nobody is on it.
    pub(super) fn go_on(&mut self, house: &House, light: &Light, dt: f32) -> bool {
        let Some((to, before)) = self.trip else { return false };
        // (Nobody opens their eyes before all is there.)
        let now = if self.settles && before >= TRIP * 0.5 { before } else { before + dt };
        self.trip = (now < TRIP).then_some((to, now));
        if before < TRIP * 0.5 && now >= TRIP * 0.5 {
            // What one was at stays where it is. (In that order: a game for the remedies has the eye elsewhere.)
            self.chore = None;
            if let Some(was) = self.near.take() {
                (self.lens, self.yaw, self.pitch) = was;
            }
            (self.sitting, self.sunk, self.renews) = (None, 0.0, None);
            self.hand_back(house, light);
            self.arrive(to);
            // Everybody has a place of their own behind the door.
            let door = self.feet;
            if let Some(at) = (self.seat as usize).checked_sub(1).and_then(|i| self.free_around(door, house).get(i).copied()) {
                self.feet = at;
            }
            self.tell(to.name());
        }
        true
    }

    /// Whatever is carried goes back to where it was taken from.
    fn hand_back(&mut self, house: &House, light: &Light) {
        if self.has_dug() {
            return self.back_into_the_earth(house, light);
        }
        let Some(c) = self.carried.take() else { return };
        let at = self.home_for(c.pot.kind, c.from, house);
        self.acts.push(Act::Down { id: c.pot.id, at: rounded(at), turn: c.pot.turn });
        self.stand(Pot { at, ..c.pot }, house, light);
    }

    /// Stands behind the front door of a house.
    pub(crate) fn arrive(&mut self, site: Site) {
        (self.feet, self.yaw, self.pitch) = site.door();
        self.going = glam::Vec2::ZERO;
    }

    /// Parcels come when it is time and there is room for them, and are gone once they are empty.
    pub(super) fn deliver(&mut self, dt: f32) {
        for open in self.parcels.iter_mut().filter_map(|p| p.open.as_mut()) {
            *open = (*open + dt).min(CLEARED);
        }
        // In somebody else's house, that is for them to say.
        if self.guest {
            return;
        }
        self.parcels.retain(|p| p.open.is_none_or(|t| t < CLEARED));
        for i in 0..self.parcels.len() {
            if self.parcels[i].slot.is_some() || self.parcels[i].due > self.time {
                continue;
            }
            let Some(free) = (0..DOORSTEP_HOLDS as u8).find(|s| self.parcels.iter().all(|p| p.slot != Some(*s))) else { break };
            self.parcels[i].slot = Some(free);
            self.rebuild();
            self.heard.push(Heard::Bell);
            self.note(Kind::Parcel, "A PARCEL IS AT THE FRONT DOOR");
        }
    }
}
