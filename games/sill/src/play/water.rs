//! Water: what it costs, the hose out in the yard, and the sprinklers that water a house every morning.

use super::{Act, BRIMFUL, Heard, Play, Pot, Pours, TOUGH, Tool, Wish};
use crate::{
    cans::CanKind,
    house::{House, LOW, Site},
    notices::Kind,
    plants::PotKind,
};
use crate::{plants::Medium, stock::Item};
use glam::{Vec2, Vec3};

/// Whether a house waters itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sprinklers {
    /// They have not been bought.
    #[default]
    Missing,
    Off,
    On,
}

impl Sprinklers {
    pub const ALL: [Sprinklers; 3] = [Sprinklers::Missing, Sprinklers::Off, Sprinklers::On];
    /// Dollars for one house: once, and for good.
    pub const PRICE: u32 = 150;
}

/// The water of all houses.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Water {
    /// Litres that nobody has paid for yet.
    pub meter: f32,
    /// In the order of [`Site::ALL`].
    pub sprinklers: [Sprinklers; Site::ALL.len()],
    /// Litres that ran since the game was started, paid for or not.
    pub used: f32,
}

impl Water {
    /// Some of it was used.
    pub fn run(&mut self, litres: f32) {
        self.meter += litres;
        self.used += litres;
    }
}

/// Litres one gets for a dollar.
pub const LITRES_A_DOLLAR: f32 = 10.0;
/// What soil can hold, as a part of its own litres.
const SOAKS_UP: f32 = 0.35;
/// The hours at which the sprinklers come on, and go off. The plants are watered at once, and the bill
/// comes with it. (Whoever gets up at seven still sees them.)
pub const SPRINKLE: std::ops::Range<f32> = 6.0..7.5;
/// How moist they leave the soil: for most plants, and for those that hardly drink.
const LEAVES: f32 = 0.9;
const LEAVES_TOUGH: f32 = 0.5;
/// And from when on they give those any.
const TOUGH_WAITS: f32 = 0.2;

/// Metres the hose sprays, and how far around that it wets the ground.
const SPRAYS: f32 = 7.0;
const WIDE: f32 = 0.75;
/// It does not go on where it is as wet as that, but at the plant that is aimed at.
const PLENTY: f32 = 0.9;

impl Pot {
    /// Water, as a part of all it can hold. It also washes off some bugs. Gives the litres it took.
    pub(crate) fn pour(&mut self, by: f32) -> f32 {
        let before = self.wet;
        // (A glass holds no more than it holds.)
        let most = if self.kind.medium() == Medium::Soil { BRIMFUL } else { 1.0 };
        self.wet = (self.wet + by).min(most.max(self.wet));
        if let Some(p) = &mut self.plant {
            p.sick = p.sick.and_then(|s| s.watered(by));
        }
        (self.wet - before).max(0.0) * self.kind.litres() * SOAKS_UP
    }
}

impl Site {
    /// Whether there is a roof over a place.
    pub fn covers(self, p: Vec3) -> bool {
        self.roofed().iter().any(|[w, n, e, s]| p.x >= *w && p.x <= *e && p.z >= *n && p.z <= *s)
    }
}

impl Play {
    /// The garden hose has been bought, and hangs on the spigots outside.
    pub fn has_hose(&self) -> bool {
        self.stock.count(Item::Can(CanKind::Hose)) > 0
    }

    /// The hose is what they have in the hand.
    pub fn hosing(&self) -> bool {
        self.carried.is_none() && self.tool == Tool::Water && CanKind::ALL.get(self.can_kind) == Some(&CanKind::Hose)
    }

    /// How far something can be aimed at.
    pub(super) fn aims(&self) -> f32 {
        if self.hosing() { SPRAYS } else { super::REACH }
    }

    /// Puts the hose back on its spigot: by hand, and by itself for whoever goes indoors, where it does not
    /// reach. Its box in the bar keeps it, for the next time.
    pub(super) fn hang_up(&mut self) {
        self.bar.away = true;
        self.hold();
        self.heard.push(Heard::Choose);
        self.tell("THE HOSE HANGS ON ITS SPIGOT");
    }

    /// Sprays where they look.
    pub(super) fn hose(&mut self, w: &Wish, house: &House, dt: f32) {
        if self.fill_tank(w, CanKind::Hose.def().pours, None, dt) {
            return;
        }
        let (eye, way) = (self.eye(), self.ahead());
        let lands = self.aimed().map(|p| p.at).or_else(|| self.cast(house, eye, way, SPRAYS).map(|h| h.at)).unwrap_or_else(|| (eye + way * SPRAYS).with_y(LOW));
        self.hint = match self.aimed() {
            Some(p) if p.soil < 0.1 => "IT NEEDS SOIL FIRST",
            Some(p) if p.wet > 1.0 => "SOAKED: THAT IS PLENTY",
            _ => "HOLD TO WATER",
        }.into();
        if !w.using {
            return;
        }
        (self.pours, self.onto) = (Pours::Water, lands);
        const LEVEL: f32 = 0.9;
        let flat = |p: Vec3| Vec2::new(p.x, p.z);
        let (aim, site) = (self.aim, self.site());
        for p in self.pots.iter_mut().filter(|p| p.soil >= 0.1 && p.kind != PotKind::Cup && !site.covers(p.at) && flat(p.at).distance(flat(lands)) < WIDE && (p.at.y - lands.y).abs() < LEVEL && (aim == Some(p.id) || p.wet < PLENTY)) {
            let by = dt * p.drinks_in() * CanKind::Hose.def().pours;
            self.water.run(p.pour(by));
            self.acts.push(Act::Water { id: p.id, by });
        }
    }

    pub fn sprinklers(&self, site: Site) -> Sprinklers {
        self.water.sprinklers[site as usize]
    }

    /// Whether the sprinklers of a house can be seen at work.
    pub fn sprinkling(&self, site: Site) -> bool {
        self.sprinklers(site) == Sprinklers::On && SPRINKLE.contains(&self.hour())
    }

    /// Buys them for a house. Says why not.
    pub(super) fn buy_sprinklers(&mut self, site: Site) -> Result<(), &'static str> {
        if !self.owns(site) {
            return Err("THAT HOUSE IS NOT YOURS YET");
        }
        if self.sprinklers(site) != Sprinklers::Missing {
            return Err("THEY ARE THERE ALREADY");
        }
        self.stock.money = self.stock.money.checked_sub(Sprinklers::PRICE).ok_or("THERE IS NOT ENOUGH MONEY FOR THAT")?;
        self.water.sprinklers[site as usize] = Sprinklers::On;
        Ok(())
    }

    /// Turns them on or off, if there are any.
    pub(super) fn turn_sprinklers(&mut self, site: Site, on: bool) {
        let now = &mut self.water.sprinklers[site as usize];
        if *now != Sprinklers::Missing {
            *now = if on { Sprinklers::On } else { Sprinklers::Off };
        }
    }

    /// Once every morning: the sprinklers water their plants, and the water of the day before is paid.
    pub(super) fn dawns(&mut self) {
        let today = (self.time - SPRINKLE.start / 24.0).floor() as i32;
        // (In a house that was just opened, this morning is over.)
        if self.dawn.replace(today).is_none_or(|last| today <= last) {
            return;
        }
        for site in Site::ALL {
            if self.sprinklers(site) != Sprinklers::On {
                continue;
            }
            let tanks: Vec<u32> = self.shelves.iter().filter(|s| s.kind.def().tank > 0.0 && Site::at(s.at) == site).map(|s| s.id).collect();
            for id in tanks {
                self.pour_in(id, 1.0);
            }
            for p in self.pots.iter_mut().filter(|p| p.soil >= 0.1 && p.kind != PotKind::Cup && Site::at(p.at) == site) {
                let Some(plant) = p.plant.as_ref().filter(|x| !x.dead) else { continue };
                let tough = plant.species.def().drinks < TOUGH;
                let to = if !tough { LEAVES } else if p.wet < TOUGH_WAITS { LEAVES_TOUGH } else { continue };
                if p.wet < to {
                    self.water.run((to - p.wet) * p.kind.litres() * SOAKS_UP);
                    p.wet = to;
                }
            }
        }
        if self.creative() {
            return self.water.meter = 0.0;
        }
        let due = (self.water.meter / LITRES_A_DOLLAR).floor();
        // Whoever has not got that much gives what there is, and is not asked again.
        let paid = (due as u32).min(self.stock.money);
        self.water.meter -= due * LITRES_A_DOLLAR;
        self.stock.money -= paid;
        if paid > 0 {
            self.note(Kind::Money, format!("WATER BILL: ${paid} FOR {}", self.units.water(due * LITRES_A_DOLLAR)));
        }
    }
}
