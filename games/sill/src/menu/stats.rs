//! The page with all there is to know of the game that is played: how long, how much, and what was done.

use super::*;
use crate::{house::Site, plants::Species, play::{STORY, goals}};

/// A line of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stat {
    Day,
    Story,
    Houses,
    Money,
    Earned,
    Growing,
    Grown,
    Kinds,
    Sown,
    Harvests,
    Cared,
    Opened,
    Water,
    Nights,
    Orders,
}

impl Stat {
    const ALL: [Stat; 15] = [Stat::Day, Stat::Story, Stat::Houses, Stat::Money, Stat::Earned, Stat::Growing, Stat::Grown, Stat::Kinds, Stat::Sown, Stat::Harvests, Stat::Cared, Stat::Orders, Stat::Opened, Stat::Water, Stat::Nights];

    /// Those that there is something to say of: a guest does not know what was done before, and not every game has a
    /// story.
    pub fn of(g: &Game) -> Vec<Stat> {
        let visits = g.coop.state == Company::Visiting;
        Self::ALL.into_iter().filter(|s| match s {
            Stat::Story => g.play.mode == Mode::Story,
            Stat::Orders => g.play.takes_orders(),
            Stat::Earned | Stat::Grown | Stat::Sown | Stat::Cared | Stat::Opened | Stat::Nights => !visits,
            _ => true,
        }).collect()
    }

    pub fn title(self) -> &'static str {
        match self {
            Stat::Day => "DAY",
            Stat::Story => "STORY",
            Stat::Houses => "HOUSES",
            Stat::Money => "MONEY",
            Stat::Earned => "EARNED IN ALL",
            Stat::Growing => "PLANTS NOW",
            Stat::Grown => "PLANTS GROWN UP IN ALL",
            Stat::Kinds => "KINDS OF PLANTS NOW",
            Stat::Sown => "SEEDS SOWN",
            Stat::Harvests => "HARVESTS",
            Stat::Cared => "FED / TREATED",
            Stat::Opened => "PARCELS OPENED",
            Stat::Water => "WATER USED",
            Stat::Nights => "NIGHTS SLEPT",
            Stat::Orders => "ORDERS SENT",
        }
    }

    pub fn value(self, g: &Game) -> String {
        let p = &g.play;
        let alive = || p.pots.iter().filter_map(|x| x.plant.as_ref()).filter(|x| !x.dead);
        match self {
            Stat::Day => format!("{}, {}", p.time.floor(), p.mode.name()),
            Stat::Story if p.tale.step as usize >= goals() => "TOLD TO THE END".into(),
            Stat::Story => format!("CHAPTER {} OF {}", p.tale.now().0 + 1, STORY.len()),
            Stat::Houses => format!("{} OF {}", Site::ALL.iter().filter(|s| p.owns(**s)).count(), Site::ALL.len()),
            Stat::Money => p.purse(),
            Stat::Orders => format!("{}, {}", p.desk.sent, p.desk.called()),
            Stat::Earned => format!("${}", p.done.earned),
            Stat::Growing => {
                let up = alive().filter(|x| x.age >= 1.0).count();
                format!("{}, {up} FULLY GROWN", alive().count())
            }
            Stat::Grown => p.done.grown.to_string(),
            Stat::Kinds => {
                let mut kinds: Vec<Species> = Vec::new();
                alive().for_each(|x| if !kinds.contains(&x.species) { kinds.push(x.species) });
                format!("{} OF {}", kinds.len(), Species::ALL.len())
            }
            Stat::Sown => p.done.sown.to_string(),
            Stat::Harvests => p.harvests.to_string(),
            Stat::Cared => format!("{} / {}", p.done.fed, p.done.treated),
            Stat::Opened => p.done.opened.to_string(),
            Stat::Water => p.units.water(p.water.used),
            Stat::Nights => p.done.nights.to_string(),
        }
    }
}
