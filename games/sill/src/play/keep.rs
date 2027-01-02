//! The house as text, for a save file, and back again.

use super::{orders::{Order, Wants}, BRIMFUL, MARGIN, Mode, Play, Plant, Pot, Sprinklers, Tally};
use crate::young::{Stage, Young};
use crate::{ails::{Ail, Cure, Guard, Sick}, bar::Bar, cans::CanKind, foods::{Fed, Food}, house::{House, Room, Site}, light::Light, plants::{PotKind, Species}, shelves::{Shelf, ShelfKind}, soils::{Earth, Mix}, stock::{self, Item, List, MOST_KEPT, MOST_PARCELS, Parcel, Stock}};
use glam::{Vec2, Vec3};

/// Litres on the meter that a file can say.
const MOST_OWED: f32 = 1000.0;

fn read_order(text: &str) -> Option<Order> {
    /// As many of a thing, and dollars, that a file can say.
    const MOST: u8 = 20;
    const DEAREST: u32 = 5000;
    let [id, who, species, wants, many, pays, until, taken] = text.split(',').collect::<Vec<_>>()[..] else { return None };
    let species = Species::ALL.into_iter().find(|s| s.def().id == species)?;
    let until = until.parse::<f32>().ok().filter(|x| x.is_finite())?;
    Some(Order { id: id.parse().ok()?, who: who.parse().ok()?, species, wants: *Wants::ALL.get(wants.parse::<usize>().ok()?)?, many: many.parse::<u8>().ok()?.clamp(1, MOST), pays: pays.parse::<u32>().ok()?.min(DEAREST), until, taken: taken == "1" })
}

/// The sky of houses that were kept before there was weather.
const OLD_SKY: u32 = 20_27;

impl Play {
    /// Everything worth keeping, as text.
    pub fn save(&self) -> String {
        let mut out = format!("version=4\ntime={}\ncan={}\nharvests={}\nat={},{},{},{}\n", self.time, self.can, self.harvests, self.feet.x, self.feet.z, self.yaw, self.pitch);
        out += &format!("sky={}\n", self.sky);
        let d = &self.desk;
        if d.came > 0 {
            out += &format!("desk={},{},{},{}\n", d.fame, d.sent, d.came, d.next);
        }
        for o in &d.orders {
            out += &format!("order={},{},{},{},{},{},{},{}\n", o.id, o.who, o.species.def().id, Wants::ALL.iter().position(|w| *w == o.wants).unwrap_or(0), o.many, o.pays, o.until, o.taken as u8);
        }
        out += &format!("owns={}\n", Site::ALL.iter().position(|s| *s == self.bought).unwrap_or(0));
        out += &format!("water={},{}\n", self.water.meter, self.water.sprinklers.map(|s| (s as u8).to_string()).join(","));
        let t = &self.tally;
        out += &format!("tally={},{},{},{},{},{},{},{}\n", t.since, t.harvests, t.sown, t.grown, t.died, t.earned, t.spent, t.litres);
        out += &self.notices.save();
        if !self.name.is_empty() {
            out += &format!("name={}\n", self.name);
        }
        out += &self.keep_story();
        for r in &self.lamps {
            out += &format!("lamp={}\n", Room::ALL.iter().position(|x| x == r).unwrap_or(0));
        }
        out += &format!("bar={}\n", self.bar.text());
        out += &format!("cans={}\n", CanKind::ALL.map(|k| self.full(k).to_string()).join(","));
        out += &self.keep_stock();
        // (Before the pots, which may stand on them.)
        for s in &self.shelves {
            out += &format!("shelf={},{},{},{},{}\n", s.kind.def().id, s.at.x, s.at.y, s.at.z, s.turn);
            if s.tank > 0.0 {
                out += &format!("tank={}\n", s.tank);
            }
        }
        // What is carried goes back to where it was.
        let mut pots = self.pots.clone();
        let own = self.carried.as_ref().map(|c| (&c.pot, c.from));
        for (pot, from) in own.into_iter().chain(self.lifted.iter().map(|l| (&l.1, l.2))) {
            if pot.kind == PotKind::Ball {
                self.put_home(&mut pots, pot.clone(), from);
            } else {
                pots.push(Pot { at: from, ..pot.clone() });
            }
        }
        for p in &pots {
            let kind = p.kind.number();
            out += &format!("pot={kind},{},{},{},{},{}", p.at.x, p.at.y, p.at.z, p.soil, p.wet);
            if let Some(x) = &p.plant {
                out += &format!(",{},{},{},{},{},{}", x.species.def().id, x.age, x.health, x.leggy, x.seed, x.dead as u8);
            }
            out.push('\n');
            if p.mix != Mix::default() {
                out += &format!("mix={}\n", p.mix.text());
            }
            if let Some(fed) = p.fed {
                out += &format!("fed={},{}\n", fed.food.def().id, fed.left);
            }
            if let Some(sick) = p.plant.as_ref().and_then(|x| x.sick) {
                out += &format!("sick={},{}\n", sick.ail.def().id, sick.much);
            }
            if let Some(guard) = p.plant.as_ref().and_then(|x| x.guard) {
                out += &format!("guard={},{}\n", guard.cure.def().id, guard.left);
            }
            if let Some(y) = p.plant.as_ref().and_then(|x| x.young) {
                out += &format!("young={},{},{}\n", Stage::ALL.iter().position(|s| *s == y.stage).unwrap_or(0), y.far, y.left);
            }
            if let Some(over) = p.plant.as_ref().map(|x| x.over).filter(|x| *x > 0.0) {
                out += &format!("over={over}\n");
            }
            if let Some(x) = p.plant.as_ref().filter(|x| x.weeds > 0.0 || x.pollen > 0) {
                out += &format!("weeds={},{}\n", x.weeds, x.pollen);
            }
            if p.turn != 0.0 {
                out += &format!("turned={}\n", p.turn);
            }
        }
        out
    }

    /// What a list of saves says of one: its name, the day and how many plants live there, and its mode. Nothing is put in its
    /// place for that, which takes a while where there is much. None if it is no save.
    pub fn glance(text: &str) -> Option<(String, (u32, usize), Mode)> {
        /// Where a line of a pot says whether its plant is dead, and that it has one.
        const DEAD: usize = 11;
        let mut lines = text.lines().filter_map(|l| l.split_once('='));
        lines.next().filter(|(key, n)| *key == "version" && ["1", "2", "3", "4"].contains(n))?;
        let mut p = (String::new(), (1, 0), Mode::default());
        for (key, value) in lines {
            match key {
                "name" => p.0 = crate::files::tidy(value, crate::files::MOST_LETTERS),
                "time" => p.1.0 = value.parse::<f32>().ok().filter(|t| t.is_finite()).map_or(p.1.0, |t| t.max(1.0) as u32),
                "mode" => p.2 = Mode::ALL.into_iter().find(|m| m.id() == value).unwrap_or(p.2),
                "pot" => p.1.1 += value.split(',').nth(DEAD).is_some_and(|dead| dead != "1") as usize,
                _ => {}
            }
        }
        Some(p)
    }

    /// Reads that again. What is odd in it is left out.
    pub fn load(text: &str, house: &House, light: &Light) -> Option<Self> {
        let mut lines = text.lines().filter_map(|l| l.split_once('='));
        // (The first version knew nothing of money: those houses begin with what a new one has.)
        // (In the second, a packet of seeds held one and not a few: nobody has less now than they had packets.)
        // (Up to the third, the beds of the yards were a part of the ground.)
        let (kept_stock, packets, mut old_beds) = match lines.next() {
            Some(("version", "1")) => (false, false, true),
            Some(("version", "2")) => (true, true, true),
            Some(("version", "3")) => (true, false, true),
            Some(("version", "4")) => (true, false, false),
            _ => return None,
        };
        let before_the_flat = old_beds;
        let mut p = Self::bare();
        // (Houses from before there was weather have some from now on.)
        p.sky = OLD_SKY;
        if kept_stock {
            p.stock = Stock::EMPTY;
        }
        // Whoever lives there comes in when everything stands: whatever they lean against would find no room with them in
        // its way.
        const OUT_OF_THE_WAY: f32 = -100.0;
        let mut feet = std::mem::replace(&mut p.feet, Vec3::Y * OUT_OF_THE_WAY);
        // What is said of a pot or a shelf that found no place is not about the one before it.
        let (mut pot_stands, mut shelf_stands) = (false, false);
        let number = |s: &str| s.parse::<f32>().ok().filter(|x| x.is_finite());
        for (key, value) in lines {
            if key == "name" {
                p.name = crate::files::tidy(value, crate::files::MOST_LETTERS);
                continue;
            }
            if p.notices.load(key, value) {
                continue;
            }
            if p.recall_story(key, value) {
                continue;
            }
            if key == "order" {
                p.desk.orders.extend(read_order(value));
                continue;
            }
            if key == "sky" {
                p.sky = value.parse().unwrap_or(p.sky);
                continue;
            }
            if key == "bar" {
                p.bar = Bar::parse(value).unwrap_or(p.bar);
                p.hold();
                continue;
            }
            if key == "pot" && std::mem::take(&mut old_beds) {
                // (After everything that was put up, and before what may grow in them.)
                p.lay_gardens(house);
            }
            let parts: Vec<&str> = value.split(',').collect();
            let all: Vec<f32> = parts.iter().map_while(|s| number(s)).collect();
            match (key, all.as_slice()) {
                ("time", [t]) => p.time = t.max(1.0),
                // (Of houses from before there were several.)
                ("can", [c]) => p.can = c.clamp(0.0, 1.0),
                // (Older ones know only the house with the garden, and it stays theirs.)
                // (Whoever had the house before there was an apartment has that as well.)
                ("desk", [fame, sent, came, next]) => (p.desk.fame, p.desk.sent, p.desk.came, p.desk.next) = (*fame as u32, *sent as u32, *came as u32, *next),
                ("owns", [n]) => p.bought = Site::ALL.get(*n as usize).copied().unwrap_or_default(),
                ("water", [meter, sprinklers @ ..]) => {
                    p.water.meter = meter.clamp(0.0, MOST_OWED);
                    for (to, n) in p.water.sprinklers.iter_mut().zip(sprinklers) {
                        *to = Sprinklers::ALL.get(*n as usize).copied().unwrap_or_default();
                    }
                }
                ("tally", [since, rest @ .., litres]) if rest.len() == 6 => {
                    let [harvests, sown, grown, died, earned, spent] = [0, 1, 2, 3, 4, 5].map(|i| rest[i] as u32);
                    p.tally = Tally { since: since.max(0.0), harvests, sown, grown, died, earned, spent, litres: litres.max(0.0) };
                }
                ("hose", [n]) if *n > 0.0 => p.stock.add(Item::Can(CanKind::Hose), 1),
                ("harvests", [n]) => p.harvests = *n as u32,
                ("at", [x, z, yaw, pitch]) => {
                    let at = Site::at(Vec3::new(*x, 0.0, *z)).within(Vec2::new(*x, *z), MARGIN);
                    let at = Vec3::new(at.x, 0.0, at.y);
                    (feet, p.yaw, p.pitch) = (at.with_y(house.ground(at)), *yaw, pitch.clamp(-1.5, 1.5));
                }
                ("lamp", [n]) => p.lamps.extend(Room::ALL.get(*n as usize).filter(|r| r.lamp().is_some())),
                ("pot", [kind, x, y, z, soil, wet]) => {
                    pot_stands = false;
                    let Some(kind) = PotKind::numbered(*kind as u8) else { continue };
                    let mut pot = p.fresh(kind, Vec3::new(*x, *y, *z));
                    (pot.soil, pot.wet) = (soil.clamp(0.0, 1.0), wet.clamp(0.0, BRIMFUL));
                    if let [_, _, _, _, _, _, id, age, health, leggy, seed, dead] = parts.as_slice() {
                        let whole = |s: &str| number(s).map(|x| x.clamp(0.0, 1.0));
                        if let (Some(species), Some(age), Some(health), Some(leggy), Ok(seed)) = (Species::by_id(id), whole(age), whole(health), whole(leggy), seed.parse()) {
                            pot.plant = Some(Plant { health, leggy, dead: *dead == "1", ..Plant::new(species, age, seed) });
                        }
                    }
                    if pot.kind.hangs() {
                        pot = p.hung_up(pot, house);
                    }
                    // The furniture may have been moved since.
                    pot.at = p.home_for(pot.kind, pot.at, house);
                    if pot.kind == PotKind::Ground && p.fits(pot.kind, pot.at, house).is_err() {
                        // Its bed is gone and there is none nearby: it gets a pot.
                        pot.kind = PotKind::Terracotta;
                        pot.at = p.home_for(pot.kind, pot.at.with_y(house.ground(pot.at)), house);
                    }
                    if pot.kind == PotKind::Cup && p.fits(pot.kind, pot.at, house).is_err() {
                        // (Its system is gone.)
                        continue;
                    }
                    p.stand(pot, house, light);
                    pot_stands = true;
                }
                // (Of the pot before it, as is the next.)
                ("mix", _) => {
                    if let (Some(pot), Some(mix)) = (p.pots.last_mut().filter(|_| pot_stands), Mix::parse(value)) {
                        pot.mix = mix;
                    }
                }
                ("young", [stage, far, left]) => {
                    if let (Some(x), Some(stage)) = (p.pots.last_mut().filter(|_| pot_stands).and_then(|p| p.plant.as_mut()), Stage::ALL.get(*stage as usize)) {
                        x.young = Young { stage: *stage, far: *far, left: *left as u8 }.sane();
                    }
                }
                ("weeds", [weeds, pollen]) => {
                    if let Some(x) = p.pots.last_mut().filter(|_| pot_stands).and_then(|p| p.plant.as_mut()) {
                        (x.weeds, x.pollen) = (weeds.clamp(0.0, 1.0), (*pollen as u8).min(3));
                    }
                }
                ("over", [much]) => {
                    if let Some(x) = p.pots.last_mut().filter(|_| pot_stands).and_then(|p| p.plant.as_mut()) {
                        x.over = much.clamp(0.0, 1.0);
                        x.told_over = x.over >= 1.0;
                    }
                }
                ("fed", _) => {
                    if let (Some(pot), Some((id, left))) = (p.pots.last_mut().filter(|_| pot_stands), value.split_once(',')) {
                        let food = Food::ALL.into_iter().find(|f| f.def().id == id);
                        pot.fed = food.zip(number(left)).and_then(|(food, left)| Fed { food, left }.sane());
                    }
                }
                ("sick", _) => {
                    if let (Some(x), Some((id, much))) = (p.pots.last_mut().filter(|_| pot_stands).and_then(|p| p.plant.as_mut()), value.split_once(',')) {
                        x.sick = Ail::ALL.into_iter().find(|a| a.def().id == id).zip(number(much)).and_then(|(ail, much)| Sick { ail, much }.sane());
                    }
                }
                ("guard", _) => {
                    if let (Some(x), Some((id, left))) = (p.pots.last_mut().filter(|_| pot_stands).and_then(|p| p.plant.as_mut()), value.split_once(',')) {
                        x.guard = Cure::ALL.into_iter().find(|c| c.def().id == id).zip(number(left)).and_then(|(cure, left)| Guard { cure, left }.sane());
                    }
                }
                ("cans", full) => {
                    for (to, x) in p.cans.iter_mut().zip(full) {
                        *to = x.clamp(0.0, 1.0);
                    }
                    p.can = p.cans[p.can_kind];
                }
                ("turned", [turn]) => {
                    if let Some(pot) = p.pots.last_mut().filter(|_| pot_stands) {
                        pot.turn = turn.rem_euclid(std::f32::consts::TAU);
                    }
                }
                // (Of the shelf before it.)
                ("tank", [full]) => {
                    if let Some(s) = p.shelves.last_mut().filter(|_| shelf_stands).filter(|s| s.kind.def().tank > 0.0) {
                        s.tank = full.clamp(0.0, 1.0);
                    }
                }
                ("shelf", _) => {
                    if let [id, place @ ..] = parts.as_slice()
                        && let (Some(kind), [Some(x), Some(y), Some(z), Some(turn)]) = (ShelfKind::by_id(id), [0, 1, 2, 3].map(|i| place.get(i).and_then(|s| number(s))))
                    {
                        p.next_id += 1;
                        let shelf = Shelf { id: p.next_id, kind, at: Vec3::new(x, y, z), turn: turn as u8 % 4, tank: 0.0 };
                        // Where the house has changed since, it goes back to the storage room.
                        shelf_stands = p.stand_shelf(shelf, house);
                        if !shelf_stands {
                            p.stock.add(Item::Shelf(kind), 1);
                        }
                    }
                }
                _ => p.recall_stock(key, value, packets),
            }
        }
        if old_beds {
            p.lay_gardens(house);
        }
        p.feet = feet;
        if before_the_flat {
            p.tale.make_room();
        }
        if !p.owns(p.site()) {
            p.arrive(Site::Cabin);
        }
        Some(p)
    }

    fn keep_stock(&self) -> String {
        let s = &self.stock;
        let mut out = format!("money={}\nsoil={}\n", s.money, s.litres(Earth::Potting));
        for e in Earth::ALL.into_iter().filter(|e| *e != Earth::Potting && s.litres(*e) > 0.0) {
            out += &format!("litres={},{}\n", e.def().id, s.litres(e));
        }
        if self.has_hose() {
            out += "hose=1\n";
        }
        for item in Item::known().filter(|i| !matches!(i, Item::Soil(_) | Item::Gear(_) | Item::Can(CanKind::Hose)) && s.count(*i) > 0) {
            out += &format!("has={},{}\n", stock::word(item), s.count(item));
        }
        for (species, n) in Species::ALL.iter().zip(&s.goods).filter(|x| *x.1 > 0) {
            out += &format!("goods={},{n}\n", species.def().id);
        }
        // One that is being opened is empty already.
        for p in self.parcels.iter().filter(|p| p.open.is_none()) {
            out += &format!("parcel={}", p.due);
            for (item, n) in &p.holds {
                out += &format!(",{},{n}", stock::word(*item));
            }
            out.push('\n');
        }
        out
    }

    fn recall_stock(&mut self, key: &str, value: &str, packets: bool) {
        let of = stock::called;
        let pair = value.split_once(',').and_then(|(what, n)| Some((what, n.parse::<u16>().ok()?.min(MOST_KEPT))));
        match (key, pair) {
            ("money", _) => self.stock.money = value.parse().unwrap_or(0),
            ("soil", _) => *self.stock.litres_of(Earth::Potting) = value.parse().unwrap_or(0.0),
            ("litres", _) => {
                if let Some((id, n)) = value.split_once(',') && let Some(e) = Earth::ALL.into_iter().find(|e| e.def().id == id) {
                    *self.stock.litres_of(e) = n.parse().unwrap_or(0.0);
                }
            }
            // (The first can is always there. The hose was too, for a while, and old files name it so: it is bought now.)
            ("has", Some((what, _))) if matches!(of(what), Some(Item::Can(k)) if k == CanKind::Classic || k == CanKind::Hose) => {}
            ("has", Some((what, n))) => {
                if let Some(item) = of(what) {
                    if packets { self.stock.unpack(item, n) } else { self.stock.add(item, n) }
                }
            }
            ("goods", Some((what, n))) => {
                if let Some(species) = Species::by_id(what) {
                    *self.stock.goods_of(species) = n;
                }
            }
            ("parcel", _) if self.parcels.len() < MOST_PARCELS => {
                let mut parts = value.split(',');
                let due = parts.next().and_then(|s| s.parse::<f32>().ok()).filter(|x| x.is_finite()).unwrap_or(0.0);
                let rest: Vec<&str> = parts.collect();
                let holds: List = rest.as_chunks::<2>().0.iter().filter_map(|c| Some((of(c[0])?, c[1].parse().ok()?))).collect();
                if !holds.is_empty() {
                    self.next_id += 1;
                    self.parcels.push(Parcel { id: self.next_id, due, slot: None, open: None, holds });
                }
            }
            _ => {}
        }
        self.stock = self.stock.clone().sane();
    }
}
