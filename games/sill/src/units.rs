//! What amounts and sizes are told in. The rules count in litres and metres; this is only for the eye.

use glam::Vec3;

const LITRES_IN_A_GALLON: f32 = 3.785;
const LITRES_IN_A_QUART: f32 = LITRES_IN_A_GALLON / 4.0;
const INCHES_IN_A_METRE: f32 = 39.37;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Units {
    #[default]
    Metric,
    Us,
}

impl Units {
    pub const ALL: [Units; 2] = [Units::Metric, Units::Us];

    pub fn name(self) -> &'static str {
        ["METRIC", "US"][self as usize]
    }

    /// As it stands in the menu: with what it means.
    pub fn title(self) -> &'static str {
        ["LITRES AND CM", "GALLONS AND INCHES"][self as usize]
    }

    /// Soil is sold by the quart where water comes by the gallon.
    fn of_soil(self, litres: f32) -> f32 {
        // (What is left is never told as none at all.)
        match self {
            Units::Metric => litres,
            Units::Us => litres / LITRES_IN_A_QUART,
        }.ceil()
    }

    pub fn soil(self, litres: f32) -> String {
        let n = self.of_soil(litres);
        let one = match self {
            Units::Metric => "LITRE",
            Units::Us => "QUART",
        };
        format!("{n:.0} {one}{}", if n == 1.0 { "" } else { "S" })
    }

    /// The same where there is hardly any room.
    pub fn soil_in_short(self, litres: f32) -> String {
        format!("{:.0}{}", self.of_soil(litres), ["L", "QT"][self as usize])
    }

    pub fn water(self, litres: f32) -> String {
        match self {
            Units::Metric => format!("{litres:.1} LITRES"),
            Units::Us => format!("{:.1} GALLONS", litres / LITRES_IN_A_GALLON),
        }
    }

    fn length(self, metres: f32) -> f32 {
        metres * match self {
            Units::Metric => 100.0,
            Units::Us => INCHES_IN_A_METRE,
        }
    }

    /// How wide, deep and high something is.
    pub fn size(self, size: Vec3) -> String {
        let [wide, deep, high] = [size.x, size.z, size.y].map(|x| self.length(x).max(1.0));
        let unit = ["CM", "INCHES"][self as usize];
        format!("{wide:.0} X {deep:.0} {unit}, {high:.0} {unit} HIGH")
    }
}

/// How the time of a day is told.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Clock {
    #[default]
    Whole,
    Halves,
}

impl Clock {
    pub const ALL: [Clock; 2] = [Clock::Whole, Clock::Halves];

    /// (A settings file calls it that too.)
    pub fn name(self) -> &'static str {
        ["24 HOURS", "AM AND PM"][self as usize]
    }

    /// An hour of the day, with its minutes behind the point.
    pub fn at(self, hour: f32) -> String {
        // (The clock is as good as its rounding: a minute that has just begun is there.)
        let minutes = (hour * 60.0 + 0.01) as u32 % (24 * 60);
        let (hour, minutes) = (minutes / 60, minutes % 60);
        match self {
            Clock::Whole => format!("{hour:02}:{minutes:02}"),
            Clock::Halves => format!("{}:{minutes:02} {}", (hour + 11) % 12 + 1, if hour < 12 { "AM" } else { "PM" }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_has_24_hours_or_twice_12() {
        let told = |clock: Clock| [0.0, 5.0, 12.0, 16.5, 23.99].map(|h| clock.at(h));
        assert_eq!(told(Clock::Whole), ["00:00", "05:00", "12:00", "16:30", "23:59"]);
        assert_eq!(told(Clock::Halves), ["12:00 AM", "5:00 AM", "12:00 PM", "4:30 PM", "11:59 PM"]);
    }

    #[test]
    fn everything_is_told_in_both() {
        let [metric, us] = Units::ALL;
        assert_eq!((metric.soil(50.0), us.soil(50.0)), ("50 LITRES".into(), "53 QUARTS".into()));
        assert_eq!((metric.soil(0.3), us.soil_in_short(10.0)), ("1 LITRE".into(), "11QT".into()));
        assert_eq!((metric.water(10.0), us.water(10.0)), ("10.0 LITRES".into(), "2.6 GALLONS".into()));
        let bed = Vec3::new(1.6, 0.95, 0.8);
        assert_eq!((metric.size(bed), us.size(bed)), ("160 X 80 CM, 95 CM HIGH".into(), "63 X 31 INCHES, 37 INCHES HIGH".into()));
    }
}
