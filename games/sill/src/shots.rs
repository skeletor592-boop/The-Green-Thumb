//! Pictures of the game, for whoever changes it and wants to see what became of it. Nothing
//! happens unless `SILL_SHOTS=folder` says where they go: then each scene below is set up, drawn
//! and written there as a `.ppm`, and the game closes. (`SILL_SHOTS_ONLY=roof,sink` takes only these.)

use crate::{chooser::Chooser, game::{Game, Home}, menu::{Page, Row}, play::{Play, Tool, Wish}};
use bevy::{prelude::*, render::view::screenshot::Screenshot, time::TimeUpdateStrategy};
use std::time::Duration;

/// Frames until everything has been drawn once, and until a scene has settled.
const FIRST: u32 = 50;
const SETTLES: u32 = 34;
const FRAME: Duration = Duration::from_millis(33);

pub fn look_at(p: &mut Play, at: Vec3) {
    let way = (at - p.eye()).normalize_or(Vec3::NEG_Z);
    (p.yaw, p.pitch) = ((-way.x).atan2(-way.z), way.y.asin());
}

/// The same, from a place on the floor.
pub fn look_from(p: &mut Play, from: Vec3, at: Vec3) {
    p.feet = from;
    look_at(p, at);
}

/// One scene: its name, how it is set up, and whether the main button is held.
type Scene = (&'static str, fn(&mut Game), bool);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn has(g: &mut Game, tool: Tool, can: f32) {
    (g.play.tool, g.play.can) = (tool, can);
}

fn from_outside(g: &mut Game, eye: Vec3, at: Vec3) {
    g.play.lens = Some(eye);
    look_at(&mut g.play, at);
    g.play.tool = Tool::Hands;
}

const SCENES: [Scene; 17] = [
    ("menu", |g| g.paused = true, false),
    ("graphics", |g| (g.paused, g.page, g.drop) = (true, Page::Graphics, Some((Row::Resolution, 0))), false),
    ("sound", |g| (g.paused, g.page) = (true, Page::Sound), false),
    ("controls", |g| (g.paused, g.page) = (true, Page::Controls), false),
    ("start", |_| {}, false),
    ("can", |g| { has(g, Tool::Water, 0.6); look_from(&mut g.play, v(6.0, 0.0, 6.0), v(6.0, 0.2, 7.6)) }, false),
    ("sink", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(9.0, 0.0, 8.75), v(9.4, 0.88, 9.65)) }, false),
    ("filling", |g| { has(g, Tool::Water, 0.0); look_from(&mut g.play, v(9.1, 0.0, 8.8), v(9.36, 0.8, 9.58)) }, true),
    ("basin", |g| { has(g, Tool::Water, 0.0); look_from(&mut g.play, v(6.8, 0.0, 2.2), v(7.62, 0.95, 1.85)) }, true),
    ("roof_deck", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(3.0, 0.0, 13.0), v(6.6, 2.9, 9.0)) }, false),
    ("roof_south", |g| from_outside(g, v(20.0, 6.5, 21.0), v(6.5, 2.0, 6.0)), false),
    ("roof_north", |g| from_outside(g, v(19.0, 9.0, -9.0), v(6.5, 2.0, 5.0)), false),
    ("skylight", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(10.5, 0.0, 1.0), v(10.5, 3.2, 3.4)) }, false),
    ("choose", |g| choose(g, None, 1), false),
    ("choose_pots", |g| choose(g, Some(Tool::Pots), 3), false),
    ("choose_seeds", |g| choose(g, Some(Tool::Seeds), 1), false),
    ("choose_night", |g| { g.play.time = 2.96; choose(g, Some(Tool::Seeds), 4) }, false),
];

fn choose(g: &mut Game, of: Option<Tool>, at: usize) {
    look_from(&mut g.play, v(9.4, 0.0, 1.7), v(9.4, 1.0, 3.2));
    let mut c = Chooser::open(&g.play);
    (c.of, c.at) = (of, at);
    g.chooser = Some(c);
}

#[derive(Default)]
pub struct Roll {
    folder: Option<String>,
    scenes: Vec<Scene>,
    begun: bool,
    frame: u32,
}

/// Sets up one scene after the other, in place of a player.
pub fn direct(mut commands: Commands, home: Res<Home>, mut game: ResMut<Game>, mut roll: Local<Roll>, mut exit: MessageWriter<AppExit>) {
    if !roll.begun {
        roll.begun = true;
        roll.folder = std::env::var("SILL_SHOTS").ok();
        if roll.folder.is_some() {
            let only = std::env::var("SILL_SHOTS_ONLY").ok();
            roll.scenes = SCENES.into_iter().filter(|s| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == s.0))).collect();
            commands.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
            game.end_film();
            (game.full, game.begun) = (false, true);
        }
    }
    let Some(folder) = roll.folder.clone() else { return };
    roll.frame += 1;
    let Some(now) = roll.frame.checked_sub(FIRST) else { return };
    let (which, since) = ((now / SETTLES) as usize, now % SETTLES);
    let Some((name, set, holds)) = roll.scenes.get(which).copied() else {
        exit.write(AppExit::Success);
        return;
    };
    if since == 0 {
        game.pause();
        (game.play, game.fresh, game.paused) = (Play::new(&home.house, &home.light), true, false);
        set(&mut game);
    }
    game.wish = Wish { using: holds, ..default() };
    if since == SETTLES - 4 {
        commands.spawn(Screenshot::primary_window()).observe(oz_engine::capture::save_ppm(format!("{folder}/{name}.png")));
    }
}
