//! The weather over each house, and what it does to what grows in the open. Nothing of it is kept or sent but one
//! number: from that and the clock follows the same weather for everybody, and for every time somebody asks.

use crate::house::Site;
use crate::shape::smooth;

/// What the sky does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weather {
    Clear,
    Cloudy,
    Mist,
    Rain,
    Storm,
    Wind,
    Heat,
    Snow,
}

/// All there is to know of one kind of it. What it does is for a whole day of it, to plants that nothing covers.
pub struct WeatherDef {
    pub name: &'static str,
    /// How many times as fast soil dries.
    pub dries: f32,
    /// How much of a pot of soil it wets, and how wet that gets at the most.
    pub wets: f32,
    pub soaks: f32,
    /// How many times as fast plants grow.
    pub grows: f32,
    /// Health that it takes from tall plants, and from those that bear no cold.
    pub breaks: f32,
    pub chills: f32,
    /// How much it dims the sky, how thick the air is, and how hard the wind blows, 0 to 1.
    pub dims: f32,
    pub thick: f32,
    pub blows: f32,
}

impl Weather {
    pub const ALL: [Weather; 8] = [Weather::Clear, Weather::Cloudy, Weather::Mist, Weather::Rain, Weather::Storm, Weather::Wind, Weather::Heat, Weather::Snow];

    pub fn def(self) -> &'static WeatherDef {
        const CLEAR: WeatherDef = WeatherDef { name: "CLEAR", dries: 1.0, wets: 0.0, soaks: 0.0, grows: 1.0, breaks: 0.0, chills: 0.0, dims: 0.0, thick: 0.0, blows: 0.0 };
        match self {
            Weather::Clear => &CLEAR,
            Weather::Cloudy => &WeatherDef { name: "CLOUDY", dries: 0.8, grows: 0.92, dims: 0.55, blows: 0.1, ..CLEAR },
            Weather::Mist => &WeatherDef { name: "MIST", dries: 0.45, grows: 0.95, dims: 0.5, thick: 0.85, ..CLEAR },
            Weather::Rain => &WeatherDef { name: "RAIN", dries: 0.3, wets: 2.6, soaks: 0.9, grows: 1.15, dims: 0.75, thick: 0.25, blows: 0.15, ..CLEAR },
            Weather::Storm => &WeatherDef { name: "STORM", dries: 0.3, wets: 6.0, soaks: 1.2, grows: 0.7, breaks: 0.9, dims: 0.95, thick: 0.4, blows: 0.9, ..CLEAR },
            Weather::Wind => &WeatherDef { name: "WINDY", dries: 1.6, grows: 0.95, dims: 0.15, blows: 0.75, ..CLEAR },
            Weather::Heat => &WeatherDef { name: "HEAT WAVE", dries: 2.4, grows: 0.9, thick: 0.1, ..CLEAR },
            Weather::Snow => &WeatherDef { name: "SNOW", dries: 0.5, wets: 0.4, soaks: 0.6, grows: 0.35, chills: 1.1, dims: 0.6, thick: 0.35, blows: 0.1, ..CLEAR },
        }
    }

    /// Whether it harms what stands in it, so that people are told of it in time.
    pub fn harms(self) -> bool {
        matches!(self, Weather::Storm | Weather::Heat | Weather::Snow)
    }

    /// How often each comes to a house: in the mountains it rains and snows more, and the city is hot.
    fn often(site: Site, hottest: bool) -> [f32; 8] {
        let heat = if hottest { 1.0 } else { 0.0 };
        match site {
            Site::Cabin => [7.0, 3.0, 1.6, 2.6, 0.7, 1.2, 0.5 * heat, 0.9],
            Site::House => [8.0, 2.6, 1.0, 2.4, 0.7, 1.0, 1.6 * heat, 0.25],
            Site::Apartment => [8.0, 2.4, 0.8, 1.8, 0.7, 2.0, 2.4 * heat, 0.25],
        }
    }
}

/// So many kinds of it can come in a day, one after the other, and the first of a day comes at so much o'clock.
const A_DAY: f32 = 4.0;
const FROM: f32 = 5.0 / 24.0;
/// The days before this one are clear, for those who have just begun.
const CALM: f32 = 2.0;
/// Hours in which one goes over into the next.
const TURNS: f32 = 0.8;

/// The weather at some time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Now {
    pub kind: Weather,
    /// How much of it there is, 0 to 1: it comes and goes slowly.
    pub strong: f32,
}

impl Now {
    /// `usual` if there is none of it, and `all` at its full strength.
    pub fn blend(self, usual: f32, all: f32) -> f32 {
        usual + (all - usual) * self.strong
    }
}

fn turn_at(time: f32) -> i32 {
    ((time - FROM) * A_DAY).floor() as i32
}

/// What comes in one turn. With 0 for the sky it is always clear.
fn of(sky: u32, site: Site, turn: i32) -> Weather {
    let begins = turn as f32 / A_DAY + FROM;
    if sky == 0 || begins < CALM {
        return Weather::Clear;
    }
    let mut n = sky ^ (turn as u32).wrapping_mul(0x9e37_79b9) ^ (site as u32 + 1).wrapping_mul(0x85eb_ca6b);
    for _ in 0..2 {
        n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
        n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    }
    let often = Weather::often(site, turn.rem_euclid(A_DAY as i32) == 1);
    let mut left = (n >> 8) as f32 / (1 << 24) as f32 * often.iter().sum::<f32>();
    Weather::ALL.into_iter().zip(often).find(|x| { left -= x.1; left < 0.0 }).map_or(Weather::Clear, |x| x.0)
}

/// The weather over a house. `time` is in days.
pub fn at(sky: u32, site: Site, time: f32) -> Now {
    let turn = turn_at(time);
    let kind = of(sky, site, turn);
    let hours = 24.0 / A_DAY;
    let gone = ((time - FROM) * A_DAY - turn as f32) * hours;
    let edge = |other: i32, far: f32| if of(sky, site, other) == kind { 1.0 } else { smooth(far / TURNS) };
    Now { kind, strong: edge(turn - 1, gone).min(edge(turn + 1, hours - gone)) }
}

/// What comes after that, if it is something else, its number, and in how many hours.
pub fn next(sky: u32, site: Site, time: f32) -> Option<(Weather, i32, f32)> {
    let turn = turn_at(time) + 1;
    let kind = of(sky, site, turn);
    (kind != of(sky, site, turn - 1)).then(|| (kind, turn, (turn as f32 / A_DAY + FROM - time) * 24.0))
}

/// A number for the sky of a new game. Never 0.
pub fn any() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos() ^ d.as_secs() as u32) | 1
}

/// A sky that has some weather over a house at a time: for pictures.
pub fn such(kind: Weather, site: Site, time: f32) -> u32 {
    (1..).find(|sky| at(*sky, site, time) == Now { kind, strong: 1.0 }).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_comes_and_the_clear_sky_most() {
        for site in Site::ALL {
            let mut many = [0; 8];
            for turn in 8..4000 {
                many[of(77, site, turn) as usize] += 1;
            }
            assert!(many.iter().all(|n| *n > 20), "{site:?}: {many:?}");
            assert!(many[1..].iter().all(|n| *n < many[0]), "{site:?}: {many:?}");
        }
    }

    #[test]
    fn it_comes_and_goes_without_a_jump_and_begins_clear() {
        let (mut last, mut told) = (at(5, Site::Cabin, 1.0), false);
        for i in 0..40_000 {
            let time = 1.0 + i as f32 / 1000.0;
            let now = at(5, Site::Cabin, time);
            assert!(now.kind == Weather::Clear || time >= CALM);
            assert!(now.kind == last.kind || now.strong < 0.05 && last.strong < 0.05, "{time}: {last:?} {now:?}");
            assert!((0.0..=1.0).contains(&now.strong));
            // What was said to come does.
            if now.kind != last.kind {
                let said = next(5, Site::Cabin, time - 0.05).expect("something else comes");
                assert!(said.0 == now.kind && (said.2 - 1.2).abs() < 0.1, "{said:?}");
                told = true;
            }
            last = now;
        }
        assert!(told);
        assert!((0..500).all(|i| at(0, Site::House, i as f32 * 0.1).kind == Weather::Clear));
    }
}
