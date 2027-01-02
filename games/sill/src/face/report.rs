//! What was done since the last night, to be read in the dark while everybody sleeps.

use super::{CREAM, LEAF, QUIET, SHADOW, across, column, words_of};
use crate::{game::Game, play::Tally};
use bevy::prelude::*;

/// What one of its texts says.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Line {
    Title,
    Who,
    /// A row of the list: what it is, and how much.
    What(usize),
    Much(usize),
    /// How to go on.
    Go,
}

#[derive(Component)]
pub struct Report;

const ROWS: usize = 9;

pub fn build(c: &mut ChildSpawnerCommands) {
    /// Over the lower edge, so that it stands in the middle.
    const BOTTOM: f32 = 160.0;
    /// Wide enough for the longest row in large writing.
    const WIDE: f32 = 430.0;
    c.spawn((Report, Visibility::Hidden, across(BOTTOM))).with_children(|c| {
        c.spawn(Node { align_items: AlignItems::Center, ..column(8.0) }).with_children(|c| {
            c.spawn((Line::Title, words_of(40.0, CREAM)));
            c.spawn((Line::Who, words_of(16.0, QUIET)));
            c.spawn(Node { width: px(WIDE), margin: UiRect::top(px(14.0)), ..column(7.0) }).with_children(|c| {
                for i in 0..ROWS {
                    c.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|c| {
                        c.spawn((Line::What(i), words_of(20.0, CREAM)));
                        c.spawn((Line::Much(i), words_of(20.0, LEAF)));
                    });
                }
            });
            c.spawn(Node { margin: UiRect::top(px(18.0)), ..default() }).with_children(|c| { c.spawn((Line::Go, words_of(18.0, CREAM))); });
        });
    });
}

/// How long it was, in days and hours.
fn long(days: f32) -> String {
    let hours = (days * 24.0).round().max(0.0) as u32;
    let some = |n: u32, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "S" });
    match (hours / 24, hours % 24) {
        (0, h) => some(h, "HOUR"),
        (d, 0) => some(d, "DAY"),
        (d, h) => format!("{}, {}", some(d, "DAY"), some(h, "HOUR")),
    }
}

fn rows(t: &Tally, g: &Game) -> [(&'static str, String); ROWS] {
    let p = &g.play;
    let growing = p.pots.iter().filter(|x| x.plant.as_ref().is_some_and(|x| !x.dead)).count();
    [
        ("TIME", long(p.time - t.since)),
        ("SEEDS SOWN", t.sown.to_string()),
        ("PLANTS GROWN UP", t.grown.to_string()),
        ("HARVESTS", t.harvests.to_string()),
        ("PLANTS LOST", t.died.to_string()),
        ("WATER USED", p.units.water(t.litres)),
        ("MONEY EARNED", format!("${}", t.earned)),
        ("MONEY SPENT", format!("${}", t.spent)),
        ("NOW", format!("{growing} PLANTS, {}", p.purse())),
    ]
}

/// Who went to bed, as the player would say it.
fn who(g: &Game) -> String {
    let Some(night) = g.play.night else { return String::new() };
    match g.play.others.iter().find(|o| o.seat == night.who).filter(|_| night.who != g.play.seat) {
        Some(other) => format!("{} WENT TO BED. SINCE THE LAST NIGHT:", other.name),
        None => "SINCE THE LAST NIGHT:".into(),
    }
}

pub fn show(game: Res<Game>, mut all: Query<&mut Visibility, With<Report>>, mut texts: Query<(&Line, &mut Text, &mut TextColor, &mut TextShadow)>) {
    let night = game.play.night.filter(|_| game.title.is_none() && !game.paused);
    let told = night.map_or(0.0, |n| n.told());
    for mut seen in &mut all {
        seen.set_if_neq(crate::scene::visible(told > 0.0));
    }
    let Some(tally) = night.and_then(|n| n.tally).filter(|_| told > 0.0) else { return };
    let rows = rows(&tally, &game);
    for (line, mut text, mut colour, mut shadow) in &mut texts {
        let says = match line {
            Line::Title => format!("DAY {}", game.play.time.floor()),
            Line::Who => who(&game),
            Line::What(i) => rows[*i].0.into(),
            Line::Much(i) => rows[*i].1.clone(),
            Line::Go => if game.pad { "PRESS ANY BUTTON TO CONTINUE" } else { "PRESS ANY KEY TO CONTINUE" }.into(),
        };
        if text.0 != says {
            text.0 = says;
        }
        colour.set_if_neq(TextColor(colour.0.with_alpha(told)));
        shadow.color.set_alpha(SHADOW * told);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_told_in_days_and_hours() {
        assert_eq!([0.5, 1.0, 1.0 / 24.0, 2.0 + 3.0 / 24.0].map(long), ["12 HOURS", "1 DAY", "1 HOUR", "2 DAYS, 3 HOURS"]);
    }
}
