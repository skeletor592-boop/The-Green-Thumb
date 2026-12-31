//! Forged maps as text files: one line per setting, then one line per object.
//!
//! Props and paints are written by name and everything unknown is skipped, so a map made with
//! one version opens in the next, and a file someone sends you is safe to open whatever is
//! in it (see [`ForgeMap::sane`]).

use super::{CANVASES, ForgeMap, ForgeObject, canvas, catalogue, prop};
use crate::{
    model::Paint,
    worldgen::{Biome, Layout, Weather, WorldRecipe},
};
use std::fmt::Write;

/// The first line of every map file.
const HEAD: &str = "opnix forge map 1";
/// A file longer than this is not one of ours.
const LONGEST: usize = 400_000;

fn layouts() -> impl Iterator<Item = Layout> {
    CANVASES.into_iter().chain(Layout::VERSUS)
}

/// The map as text.
pub fn write(map: &ForgeMap) -> String {
    let recipe = &map.recipe;
    let mut out = format!(
        "{HEAD}\nname = {}\nworld = {:?}\nseed = {}\nbiome = {}\nweather = {}\n# prop, x, y, z, turn, size, paint, team, channel, value, timer\n",
        map.name,
        recipe.layout,
        recipe.seed,
        recipe.biome.look().title,
        recipe.weather.name(),
    );
    for o in &map.objects {
        let Some(p) = o.prop() else { continue };
        let paint = super::paint_of(o.paint).map_or("-".to_string(), |p| format!("{p:?}"));
        let [x, y, z] = o.at;
        let _ = writeln!(out, "{} {x} {y} {z} {} {} {paint} {} {} {} {}", p.id, o.turn, o.size, o.team, o.channel, o.value, o.timer);
    }
    out
}

/// Reads [`write`]. `None` when it is not a map at all.
pub fn read(text: &str) -> Option<ForgeMap> {
    if text.len() > LONGEST || text.lines().next()?.trim() != HEAD {
        return None;
    }
    let mut map = ForgeMap::blank("UNTITLED", canvas(Layout::ProvingField));
    let (mut layout, mut biome, mut weather, mut seed) = (map.recipe.layout, None, None, None);
    for line in text.lines().skip(1).map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim();
            match key.trim() {
                "name" => map.name = value.to_string(),
                "world" => layout = layouts().find(|l| format!("{l:?}") == value).unwrap_or(layout),
                "seed" => seed = value.parse::<u64>().ok(),
                "biome" => biome = Biome::ALL.into_iter().find(|b| b.look().title == value),
                "weather" => weather = Weather::ALL.into_iter().find(|w| w.name() == value),
                _ => {}
            }
        } else if let Some(object) = object(line) {
            map.objects.push(ForgeObject { id: map.objects.len() as u16 + 1, ..object });
        }
    }
    let own = if super::is_canvas(layout) { canvas(layout) } else { WorldRecipe::preset(layout, Biome::EmberAtoll, Weather::Clear) };
    map.recipe = WorldRecipe::preset(layout, biome.unwrap_or(own.biome), weather.unwrap_or(own.weather));
    if let Some(seed) = seed {
        map.recipe.seed = seed;
    }
    Some(map.sane())
}

fn object(line: &str) -> Option<ForgeObject> {
    let mut words = line.split_whitespace();
    let kind = prop(words.next()?)?;
    let mut at = [0i16; 3];
    for v in &mut at {
        *v = words.next()?.parse().ok()?;
    }
    let mut out = ForgeObject { at, kind, ..ForgeObject::new(kind, glam::Vec3::ZERO) };
    let mut number = |old: u8| words.next().and_then(|w| w.parse().ok()).unwrap_or(old);
    out.turn = number(0);
    out.size = number(out.size);
    let paint = words.next().unwrap_or("-");
    out.paint = Paint::ALL.iter().position(|p| format!("{p:?}") == paint).map_or(0, |i| i as u8 + 1);
    let mut number = |old: u8| words.next().and_then(|w| w.parse().ok()).unwrap_or(old);
    out.team = number(out.team);
    out.channel = number(out.channel);
    out.value = number(out.value);
    out.timer = number(out.timer);
    Some(out)
}

/// Everything in the catalogue, side by side on an empty field: for looking the props over.
pub fn showcase() -> ForgeMap {
    let mut map = ForgeMap::blank("SHOWCASE", canvas(Layout::ProvingField));
    let (mut x, mut z, mut deep) = (-50.0f32, -50.0f32, 0.0f32);
    for kind in 0..catalogue().len() as u16 {
        let Some(p) = catalogue().get(kind as usize) else { continue };
        let (_, half) = p.bounds();
        if x + half.x * 2.0 > 50.0 {
            x = -50.0;
            z += deep + 2.5;
            deep = 0.0;
        }
        map.objects.push(ForgeObject { id: kind + 1, ..ForgeObject::new(kind, glam::Vec3::new(x + half.x, 0.0, z + half.z)) });
        x += half.x * 2.0 + 2.0;
        deep = deep.max(half.z * 2.0);
    }
    map
}
