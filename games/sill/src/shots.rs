//! Pictures of the game, for whoever changes it and wants to see what became of it. Nothing
//! happens unless `SILL_SHOTS=folder` says where they go: then each scene below is set up, drawn
//! and written there as a `.ppm`, and the game closes. (`SILL_SHOTS_ONLY=roof,sink` takes only these.)

use crate::{weather::Weather, film::Film, play::Chore, young::{Stage, Young}};
use crate::{
    asks::{Asks, Button, Target},
    cans::CanKind,
    files::Save,
    soils::{Earth, Mix},
    books::{Book, By, Reading},
    ails::{Ail, Cure, Guard, Sick},
    foods::{Fed, Food},
    bag::Bag,
    coop::Person,
    game::{Click, Game, Home},
    house::{CABIN, HIGH, LOW, Room, Site, fittings::Fitting},
    menu::{Page, Row, Why},
    notices::Kind,
    plants::{PotKind, Species},
    play::{Body, Deed, Mode, Pick, Plant, Play, Pot, Pours, Tool, Wish, chevrons},
    shelves::{Shelf, ShelfKind},
    search::Search,
    stock::{Item, Parcel, Stock},
};
use bevy::{prelude::*, render::view::screenshot::Screenshot, time::TimeUpdateStrategy};
use oz_shell::curtain::Curtain;
use std::{f32::consts::PI, time::Duration};

/// Frames until everything has been drawn once, and until a scene has settled.
const FIRST: u32 = 30;
const SETTLES: u32 = 22;
const FRAME: Duration = Duration::from_millis(50);

pub fn look_at(p: &mut Play, at: Vec3) {
    let way = (at - p.eye()).normalize_or(Vec3::NEG_Z);
    (p.yaw, p.pitch) = ((-way.x).atan2(-way.z), way.y.asin());
}

/// The same, from a place on the floor.
pub fn look_from(p: &mut Play, from: Vec3, at: Vec3) {
    p.feet = from;
    look_at(p, at);
}

/// A known shop with some orders, one of them ready.
fn orders(g: &mut Game) {
    use crate::play::orders::{Order, Wants};
    let one = |id, who, species, wants, many, pays, days, taken| Order { id, who, species, wants, many, pays, until: g.play.time + days, taken };
    let all = vec![one(1, 0, Species::Tomato, Wants::Harvest, 3, 46, 4.3, true), one(2, 5, Species::Basil, Wants::Plants, 2, 52, 1.6, true), one(3, 9, Species::Anthurium, Wants::Plants, 1, 94, 2.1, false), one(4, 11, Species::Lavender, Wants::Plants, 2, 90, 0.8, false)];
    g.play.sky = 7;
    *g.play.stock.goods_of(Species::Tomato) = 4;
    (g.play.desk.orders, g.play.desk.fame, g.play.desk.sent, g.play.desk.came) = (all, 14, 9, 13);
}

/// The same with some weather, in full strength.
fn under(g: &mut Game, kind: Weather) {
    g.play.time = 4.0 + g.play.time.fract();
    g.play.sky = crate::weather::such(kind, g.play.site(), g.play.time);
}

/// A few save files, some of them with a name.
fn some_saves() -> Vec<Save> {
    [("ROSE HOUSE", 12, 9), ("", 3, 4), ("WINTER GARDEN 24", 128, 31)].into_iter().zip(1..).map(|((name, day, plants), slot)| Save { slot, name: name.into(), holds: Some((day, plants)), mode: [Mode::Story, Mode::Free, Mode::Creative][slot % 3] }).collect()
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

/// Somewhere in or about the cabin, from its own corner, at an hour.
fn at_cabin(g: &mut Game, hour: f32, eye: Vec3, at: Vec3) {
    g.play.arrive(Site::Cabin);
    from_outside(g, CABIN + eye, CABIN + at);
    g.play.time = 2.0 + hour / 24.0;
    if !(6.0..18.0).contains(&hour) {
        g.play.lamps = Room::ALL.to_vec();
    }
}

const SCENES: &[Scene] = &[
    ("path_cabin", |g| at_cabin(g, 11.0, v(3.3, 1.7, 7.6), v(4.6, LOW, 11.5)), false),
    ("path_cabin_night", |g| at_cabin(g, 21.0, v(6.4, 1.5, 8.9), v(4.4, LOW, 11.2)), false),
    ("path_cabin_hose", |g| { at_cabin(g, 11.0, v(3.0, 1.7, 7.9), v(4.4, LOW, 11.2)); g.play.stock.add(Item::Can(CanKind::Hose), 1); g.play.take(Pick { tool: Tool::Water, kind: Some(CanKind::Hose as usize) }); g.play.feet = CABIN + v(2.4, LOW, 12.4) }, false),
    ("path_house", |g| from_outside(g, v(4.9, 1.9, 13.2), v(6.6, LOW, 16.0)), false),
    ("path_flat", |g| in_the_city(g, 12.0, v(6.4, 1.7, 9.3), v(7.7, -0.2, 11.4)), false),
    ("weeds", weeds, false),
    ("rake", |g| { weeds(g); g.play.take(Pick { tool: Tool::Gear, kind: crate::young::Gear::ALL.iter().position(|k| *k == crate::young::Gear::Rake) }) }, false),
    ("dig_hand", |g| { weeds(g); g.play.take(Pick { tool: Tool::Gear, kind: Some(0) }) }, false),
    ("ping", |g| { let g2 = g.play.pots.iter().find_map(|p| p.plant.as_ref()).map(|p| p.seed); g.play.marks.clear(); if let Some(seed) = g2 { let _ = g.play.point_out(seed); } }, false),
    ("stats", |g| (g.paused, g.page, g.row) = (true, Page::Stats, 0), false),
    ("ao_off", |g| { g.settings.picture.corners = crate::settings::Occlusion::Off; }, false),
    ("ao_low", |g| { g.settings.picture.corners = crate::settings::Occlusion::Low; }, false),
    ("ao_high", |g| { g.settings.picture.corners = crate::settings::Occlusion::High; }, false),
    ("pollen_game", |g| { weeds(g); let id = g.play.pots[0].id; g.play.chore = Some(crate::play::Chore::pollinate(id, 3)) }, false),
    ("cook_game", |g| { weeds(g); g.play.on = vec![Fitting::Stove]; g.play.chore = Some(crate::play::Chore::cook(Fitting::Stove, vec![(Species::Tomato, 2)], 3)) }, false),
    ("bloom", |g| { weeds(g); for p in &mut g.play.pots { if let Some(x) = &mut p.plant { (x.weeds, x.age) = (0.0, 0.9); } } }, false),
    ("stove_cook", |g| { g.play.on = vec![Fitting::Stove]; *g.play.stock.goods_of(Species::Tomato) = 3; look_from(&mut g.play, v(10.4, 0.0, 8.3), v(10.42, 0.6, 9.5)); g.play.take(Pick { tool: Tool::Hands, kind: None }) }, false),
    ("orders", |g| { orders(g); g.cart = vec![(Item::Seeds(Species::Basil), 12)]; g.book = Some(Reading { tab: 1, row: 1, ..Reading::open(Book::Computer) }) }, false),
    ("orders_fame", |g| { orders(g); g.book = Some(Reading { tab: 1, ..Reading::open(Book::Computer) }) }, false),
    ("orders_new", |g| { orders(g); g.book = Some(Reading { tab: 1, row: 3, ..Reading::open(Book::Computer) }) }, false),
    ("sky_rain", |g| { at_cabin(g, 14.0, v(8.0, 1.6, 15.5), v(4.0, 0.9, 6.0)); under(g, Weather::Rain) }, false),
    ("sky_rain_in", |g| { at_cabin(g, 14.0, v(5.0, 1.6, 4.6), v(3.0, 1.2, 9.0)); under(g, Weather::Rain) }, false),
    ("sky_storm", |g| { at_cabin(g, 14.0, v(13.0, 1.6, 15.0), v(4.0, 1.4, 6.0)); under(g, Weather::Storm) }, false),
    ("sky_snow", |g| { at_cabin(g, 14.0, v(8.0, 1.6, 15.5), v(4.0, 1.4, 6.0)); under(g, Weather::Snow) }, false),
    ("sky_mist", |g| { at_cabin(g, 8.0, v(13.0, 1.6, 15.0), v(4.0, 1.4, 6.0)); under(g, Weather::Mist) }, false),
    ("sky_cloudy", |g| { from_outside(g, v(14.0, 1.6, 22.0), v(7.0, 1.4, 10.0)); under(g, Weather::Cloudy) }, false),
    ("sky_wind", |g| { from_outside(g, v(14.0, 1.6, 22.0), v(7.0, 1.4, 10.0)); under(g, Weather::Wind) }, false),
    ("chat", |g| chats(g, None), false),
    ("chat_writes", |g| chats(g, Some("THE TOMATOES ARE READY")), false),
    ("chat_pad", |g| { chats(g, Some("")); g.pad = true }, false),
    ("sits", |g| sits_by_fire(g, true), false),
    ("sits_friend", |g| sits_by_fire(g, false), false),
    ("birds", |g| from_outside(g, v(6.5, 1.6, 20.0), v(6.0, 11.0, 6.0)), false),
    ("birds_cabin", |g| at_cabin(g, 11.0, v(6.0, 1.6, 15.0), v(5.0, 9.5, 5.0)), false),
    ("browns", browns, false),
    ("new_1", |g| newest(g, 0), false),
    ("new_2", |g| newest(g, 5), false),
    ("new_3", |g| newest(g, 10), false),
    ("new_4", |g| newest(g, 15), false),
    ("climbs", |g| climbs(g, 1.0), false),
    ("climbs_young", |g| climbs(g, 0.55), false),
    ("filter", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 1, 0); if let Some(b) = &mut g.bag { b.sift(|s| s.press(crate::sieve::Trait::Light, 1)); b.sifts = Some(1) } }, false),
    ("filter_pots", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 2, 0); if let Some(b) = &mut g.bag { b.sift(|s| s.press(crate::sieve::Trait::Place, 2)); b.sifts = Some(1) } }, false),
    ("filter_shut", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 1, 0); if let Some(b) = &mut g.bag { b.sift(|s| s.press(crate::sieve::Trait::Water, 3)) } }, false),
    ("deletes", |g| { g.saves = some_saves(); (g.paused, g.page, g.row) = (true, Page::Delete(Why::Load), 1) }, false),
    ("deletes_asks", |g| { g.saves = some_saves(); g.settings.slot = 1; (g.paused, g.page, g.row) = (true, Page::Delete(Why::Load), 1); g.ask_to_delete(2) }, false),
    ("loads", |g| { g.saves = some_saves(); (g.paused, g.page, g.row) = (true, Page::Files(Why::Load), 1) }, false),
    ("film3", |_| {}, false),
    ("film10", |_| {}, false),
    ("film26", |_| {}, false),
    ("film31", |_| {}, false),
    ("c_front", |g| at_cabin(g, 15.0, v(8.5, 1.5, 15.5), v(3.5, 1.4, 6.0)), false),
    ("c_far", |g| at_cabin(g, 10.0, v(-5.0, 2.2, 15.5), v(5.0, 2.0, 3.0)), false),
    ("c_lake", |g| at_cabin(g, 11.0, v(3.4, 1.6, 7.3), v(5.0, 1.0, 20.0)), false),
    ("c_north", |g| at_cabin(g, 13.0, v(4.0, 1.5, 16.0), v(4.5, 7.0, -20.0)), false),
    ("c_dusk", |g| at_cabin(g, 18.4, v(9.5, 1.5, 15.0), v(3.5, 1.6, 5.0)), false),
    ("c_above", |g| at_cabin(g, 12.0, v(14.0, 13.0, 20.0), v(4.5, 0.0, 6.0)), false),
    ("c_room", |g| at_cabin(g, 14.0, v(4.6, 1.6, 5.6), v(1.0, 1.0, 1.2)), false),
    ("c_window", |g| at_cabin(g, 14.0, v(4.0, 1.6, 1.4), v(0.6, 1.0, 4.8)), false),
    ("c_night", |g| at_cabin(g, 21.0, v(4.6, 1.6, 5.6), v(1.0, 1.0, 1.2)), false),
    ("c_nook", |g| at_cabin(g, 10.0, v(5.4, 1.6, 2.5), v(8.2, 0.7, 1.2)), false),
    ("c_work", |g| at_cabin(g, 13.0, v(5.4, 1.6, 4.3), v(8.2, 0.9, 4.9)), false),
    ("c_desk", |g| at_cabin(g, 13.0, v(8.0, 1.6, 3.8), v(6.0, 0.9, 5.7)), false),
    ("c_porch", |g| at_cabin(g, 9.0, v(8.6, 1.6, 8.0), v(1.0, 0.9, 6.6)), false),
    ("c_begin", |_| {}, false),
    ("c_homes", |g| reads(g, Book::Computer, 14, 1), false),
    ("c_homes_rich", |g| { reads(g, Book::Computer, 14, 0); g.play.arrive(Site::Cabin); g.play.bought = Site::Cabin; g.play.stock.money = 1300; if let Some(b) = &mut g.book { b.choose(1) } }, false),
    ("menu", |g| g.paused = true, false),
    ("title_new", |g| g.begun = false, false),
    ("title_named", |g| { g.begun = true; g.play.name = "GRANDMAS GARDENS".into(); g.play.harvests = 1234; g.play.time = 128.4; }, false),
    ("title0", |g| g.saves = some_saves(), false),
    ("title1", |g| g.saves = some_saves(), false),
    ("title2", |g| g.saves = some_saves(), false),
    ("title3", |g| g.saves = some_saves(), false),
    ("title4", |g| g.saves = some_saves(), false),
    ("title6", |g| g.saves = some_saves(), false),
    ("title7", |g| g.saves = some_saves(), false),
    ("title5", |g| g.saves = some_saves(), false),
    ("leave", |g| { g.saves = some_saves(); g.pause(); g.row = 7; g.ask_to_leave() }, false),
    ("two_kinds", |g| lined_up(g, &[Species::Pine, Species::Boxwood, Species::Echeveria, Species::Cactus]), false),
    ("new_trees", |g| lined_up(g, &Species::ALL[20..]), false),
    ("new_herbs", |g| lined_up(g, &Species::ALL[28..]), false),
    ("new_grasses", |g| lined_up(g, &Species::ALL[36..]), false),
    ("new_bulbs", |g| lined_up(g, &Species::ALL[44..]), false),
    ("new_exotic1", |g| lined_up(g, &Species::ALL[51..]), false),
    ("new_exotic2", |g| lined_up(g, &Species::ALL[59..]), false),
    ("new_exotic3", |g| lined_up(g, &Species::ALL[67..]), false),
    ("varied0", |g| lined_up(g, &Species::ALL[78..]), false),
    ("varied1", |g| lined_up(g, &Species::ALL[86..]), false),
    ("varied2", |g| lined_up(g, &Species::ALL[94..]), false),
    ("varied3", |g| lined_up(g, &Species::ALL[102..]), false),
    ("varied4", |g| lined_up(g, &Species::ALL[110..]), false),
    ("varied5", |g| lined_up(g, &Species::ALL[118..]), false),
    ("new_exotic4", |g| lined_up(g, &Species::ALL[70..]), false),
    ("new_pots", new_pots, false),
    ("new_shelves", |g| put_up(g, &ShelfKind::ALL[10..18]), false),
    ("pots_hang", |g| hanging_pots(g), true),
    ("new_steps", |g| put_up(g, &ShelfKind::ALL[33..39]), false),
    ("round_beds", |g| round_beds(g), true),
    ("little_shades", |g| little_shades(g), true),
    ("log_pile", |g| { has(g, Tool::Hands, 0.0); at_cabin(g, 10.5, v(-2.6, 1.3, 5.6), v(-0.6, 0.0, 3.6)) }, false),
    ("cabin_sink", |g| { has(g, Tool::Hands, 0.0); at_cabin(g, 11.0, v(3.3, 1.6, 4.6), v(3.2, 1.0, 0.3)) }, false),
    ("cabin_bed", |g| { has(g, Tool::Hands, 0.0); at_cabin(g, 11.0, v(5.5, 1.6, 2.7), v(8.2, 0.4, 0.8)) }, false),
    ("new_hooks", |g| put_up(g, &ShelfKind::ALL[48..53]), false),
    ("flat_living", |g| in_the_city(g, 11.0, v(6.5, 0.0, 6.9), v(9.6, 1.1, 4.2)), false),
    ("flat_kitchen", |g| in_the_city(g, 10.0, v(5.6, 0.0, 4.3), v(2.2, 0.9, 7.2)), false),
    ("flat_dining", |g| in_the_city(g, 15.0, v(6.3, 0.0, 5.4), v(1.5, 1.2, 4.6)), false),
    ("flat_bedroom", |g| in_the_city(g, 9.5, v(0.7, 0.0, 3.2), v(2.8, 0.7, 0.9)), false),
    ("flat_bath", |g| in_the_city(g, 9.5, v(5.0, 0.0, 3.1), v(4.9, 0.9, 0.5)), false),
    ("flat_study", |g| in_the_city(g, 10.0, v(7.2, 0.0, 3.2), v(9.6, 0.9, 1.6)), false),
    ("flat_deck", |g| in_the_city(g, 11.0, v(1.0, -0.16, 11.6), v(8.5, 1.2, 7.8)), false),
    ("flat_roof", |g| in_the_city(g, 15.5, v(10.9, 0.0, 9.6), v(4.5, 0.2, 14.5)), false),
    ("flat_city", |g| in_the_city(g, 17.0, v(7.5, -0.16, 11.2), v(9.5, 1.0, 20.0)), false),
    ("flat_night", |g| in_the_city(g, 21.0, v(5.4, 0.0, 9.2), v(8.2, 0.9, 16.0)), false),
    ("flat_north", |g| in_the_city(g, 12.0, v(5.0, -0.16, -1.9), v(9.0, 1.0, -9.0)), false),
    ("flat_house", |g| in_the_city(g, 16.0, v(3.5, -0.16, 15.3), v(6.5, 1.2, 7.0)), false),
    ("flat_shower", |g| { in_the_city(g, 12.0, v(4.75, 0.0, 2.4), v(4.55, 1.0, 0.6)); g.play.on = vec![Fitting::Shower]; }, false),
    ("flat_cooks", |g| { in_the_city(g, 19.0, v(3.9, 0.0, 5.6), v(4.4, 0.8, 7.2)); g.play.on = vec![Fitting::FlatStove, Fitting::FlatFridge]; }, false),
    ("shop_hooks", |g| reads(g, Book::Computer, 9, 1), false),
    ("new_lights", |g| put_up(g, &ShelfKind::ALL[18..24]), false),
    ("new_hydro", |g| put_up(g, &ShelfKind::ALL[24..28]), false),
    ("raised", raised_beds, false),
    ("orchard", orchard, false),
    ("sun_glides1", |g| sunny(g, 0.0), false),
    ("sun_glides2", |g| sunny(g, 0.005), false),
    ("sun_glides3", |g| sunny(g, 0.01), false),
    ("sow_raised", |g| { raised_beds(g); g.play.lens = None; has(g, Tool::Seeds, 0.5); look_from(&mut g.play, v(5.4, LOW, 19.1), v(5.0, 0.0, 18.0)) }, false),
    ("bag_days", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 1, 12); if let Some(b) = &mut g.bag { b.sort_by(Some(By::Days)) } }, false),
    // At the beginning: some are had, and none of the water systems.
    ("bag_few", |g| { let mut bag = Bag::default(); bag.go(2); g.bag = Some(bag); }, false),
    ("bag_none", |g| { let mut bag = Bag::default(); bag.go(11); g.bag = Some(bag); }, false),
    ("bag_pots", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 2, 3); if let Some(b) = &mut g.bag { b.sort_by(Some(By::Place)) } }, false),
    ("bag_all", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 0, 3); if let Some(b) = &mut g.bag { b.sort_by(Some(By::Size)) } }, false),
    ("bag_light", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 1, 12); if let Some(b) = &mut g.bag { b.sort_by(Some(By::Light)) } }, false),
    ("shop_light", |g| { reads(g, Book::Computer, 2, 0); if let Some(b) = &mut g.book { b.sort_by(Some(By::Light)) } }, false),
    ("shop_price", |g| { reads(g, Book::Computer, 2, 0); g.click = Some(Click::Sort(Some(By::Price))) }, false),
    ("spigot_cabin", |g| cabin_spigot(g, Tool::Hands), false),
    ("spigot_cabin_fill", |g| cabin_spigot(g, Tool::Water), true),
    ("rotate_pot", |g| { has(g, Tool::Pots, 0.0); g.play.pot_turn = 0.5; look_from(&mut g.play, v(12.0, 0.0, 12.1), v(12.0, 0.0, 11.0)) }, false),
    ("rotate_shelf", |g| places(g, ShelfKind::Tall, 1, v(12.0, 0.0, 12.4), v(12.0, 0.0, 11.0)), false),
    ("rotate_wall", |g| places(g, ShelfKind::Tall, 0, v(12.0, 0.0, 12.1), v(12.0, 0.0, 10.15)), false),
    ("bag_beds", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 10, 12) }, false),
    ("shop_beds", |g| reads(g, Book::Computer, 11, 1), false),
    ("shop_hydro", |g| reads(g, Book::Computer, 12, 1), false),
    ("shop_seeds", |g| reads(g, Book::Computer, 2, 3), false),
    ("guide_exotic", |g| reads(g, Book::Guide, 10, 3), false),
    ("graphics", |g| (g.paused, g.page, g.drop) = (true, Page::Graphics, Some((Row::Resolution, 0))), false),
    ("sound", |g| (g.paused, g.page) = (true, Page::Sound), false),
    ("controls", |g| (g.paused, g.page, g.row) = (true, Page::Controls, 7), false),
    ("controls_pad", |g| (g.paused, g.page, g.row) = (true, Page::Pad, 3), false),
    ("asks", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(1.2, 0.0, 4.86), v(0.42, 0.25, 4.62)); g.asks = Some(Asks { about: Target::Pot(0), title: "REMOVE THE SNAKE PLANT?".into(), text: "THE PLANT IS THROWN AWAY. THE POT AND ITS SOIL STAY.", chosen: Button::Yes }) }, false),
    ("put_away", |g| { g.play.press_box(0); look_from(&mut g.play, v(6.0, 0.0, 6.0), v(6.0, 0.2, 7.6)) }, false),
    ("coop", |g| (g.paused, g.page, g.row) = (true, Page::Coop, 4), false),
    ("coop_strict", |g| {
        (g.paused, g.page, g.row) = (true, Page::Coop, 0);
        (g.coop.state, g.coop.code) = (crate::game::Company::HostingOnline, Some("K7Q-4MZ".into()));
        g.coop.says = crate::net::STRICT.into();
    }, false),
    ("saves", |g| { g.saves = some_saves(); (g.begun, g.paused, g.page) = (true, true, Page::Files(Why::Save)) }, false),
    ("replace", |g| { g.saves = some_saves(); (g.begun, g.paused, g.page, g.row) = (true, true, Page::Files(Why::Save), 3); g.ask_to_replace(3, Why::Save) }, false),
    ("naming", |g| { g.saves = some_saves(); (g.paused, g.page, g.row, g.typing, g.text) = (true, Page::Names(Why::Load), 1, Some(Row::File(2)), "MY JUNG".into()) }, false),
    ("shop_soil", |g| { g.cart = vec![(Item::Soil(Earth::Compost), 2), (Item::Can(CanKind::Copper), 1)]; reads(g, Book::Computer, 4, 1) }, false),
    ("shop_pots", |g| reads(g, Book::Computer, 3, 11), false),
    ("start", |_| {}, false),
    ("ui_large", |g| { g.settings.ui_size = 1.3; look_from(&mut g.play, v(1.2, 0.0, 4.86), v(0.42, 0.25, 4.62)) }, false),
    ("ui_small", |g| g.settings.ui_size = 0.7, false),
    ("view_wide", |g| g.settings.picture.view = 110.0, false),
    ("guide_wide", |g| { g.settings.picture.view = 110.0; reads(g, Book::Guide, 4, 1) }, false),
    ("graphics_ui", |g| (g.paused, g.page, g.row) = (true, Page::Interface, 0), false),
    ("shades", |g| shaded(g), true),
    ("yard_shelves", yard_shelves, true),
    ("jars", |g| nursery(g, Tool::Cuttings, 0), true),
    ("jars_near", |g| { nursery(g, Tool::Hands, 0); g.play.lens = Some(v(10.25, 0.95, 0.98)); look_at(&mut g.play, v(10.25, 0.68, 0.6)); }, true),
    ("shovel", |g| nursery(g, Tool::Gear, 0), true),
    ("dug", |g| { nursery(g, Tool::Gear, 0); let mut pot = g.play.pots.remove(3); pot.kind = PotKind::Ball; g.play.carried = Some(crate::play::Carried { from: pot.at, pot }); }, true),
    ("overgrown", |g| { nursery(g, Tool::Gear, 1); look_from(&mut g.play, v(10.9, 0.0, 1.2), v(10.95, 0.85, 0.5)); }, true),
    ("game_trim", |g| { nursery(g, Tool::Gear, 1); let id = g.play.pots[4].id; g.play.chore = Some(Chore::trim(id)); }, true),
    ("game_treat", |g| remedied(g, Cure::Soap, Ail::Aphids), true),
    ("game_soap", |g| remedied(g, Cure::Soap, Ail::Mites), true),
    ("game_neem", |g| remedied(g, Cure::Neem, Ail::Mites), true),
    ("game_traps", |g| remedied(g, Cure::Traps, Ail::Gnats), true),
    ("game_spots", |g| { nursery(g, Tool::Care, 0); let id = g.play.pots[4].id; g.play.chore = Some(Chore::treat(id, Cure::ALL[0], Ail::Mildew)); }, true),
    ("menu_ui", |g| { (g.paused, g.page, g.row) = (true, Page::Interface, 5); }, false),
    ("bag_tools", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 15, 0) }, false),
    ("bag_cuttings", |g| { for s in [Species::Monstera, Species::Jade, Species::PinkPrincess, Species::Mint] { g.play.stock.add(Item::Cutting(s), 3); } opens_bag(g, 14, 1) }, false),
    ("glasshouse", glasshouse, true),
    ("glasshouse_in", |g| { glasshouse(g); g.play.lens = None; look_from(&mut g.play, v(9.0, LOW, 20.3), v(8.9, 0.5, 16.0)) }, true),
    ("yard_house", |g| from_outside(g, v(24.0, 5.5, 23.0), v(9.0, 0.5, 14.0)), true),
    ("yard_cabin", |g| at_cabin(g, 12.0, v(14.0, 7.0, 19.0), v(4.5, 0.0, 9.0)), true),
    ("yard_back", |g| at_cabin(g, 12.0, v(-2.0, 4.0, 15.0), v(6.0, 0.0, 2.0)), true),
    ("shades_in", |g| { put_up(g, &[]); hung(g, ShelfKind::Blind, v(2.5, 2.3, 0.104), 0); hung(g, ShelfKind::WideBlind, v(0.104, 2.35, 7.0), 1); g.play.lens = None; look_from(&mut g.play, v(3.6, 0.0, 3.4), v(2.4, 1.4, 0.0)) }, false),
    ("shop_shades", |g| reads(g, Book::Computer, 13, 1), false),
    ("bag_shades", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 12, 1) }, false),
    ("wrong", |g| { grown_house(g); let pot = &mut g.play.pots[2]; pot.wet = 0.05; pot.plant.as_mut().expect("it").sick = Some(Sick { ail: Ail::Mildew, much: 0.8 }); pot.plant.as_mut().expect("it").health = 0.4; has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(9.0, 0.0, 2.1), v(9.0, 1.05, 3.2)) }, false),
    ("up_late", |g| { has(g, Tool::Hands, 0.0); g.settings.clock = crate::units::Clock::Halves; g.play.time = 5.0 + 4.9999 / 24.0; look_from(&mut g.play, v(3.9, 0.0, 3.2), v(2.4, 0.5, 1.6)) }, false),
    ("menu_modes", |g| { (g.paused, g.page, g.row) = (true, Page::Modes, 0); }, false),
    ("menu_creative", |g| { (g.paused, g.page, g.row) = (true, Page::Modes, 2); }, false),
    ("tale0_2.75", |_| {}, false),
    ("tale0_7.75", |_| {}, false),
    ("tale0_12.75", |_| {}, false),
    ("tale1_2.75", |_| {}, false),
    ("tale1_7.75", |_| {}, false),
    ("tale1_12.25", |_| {}, false),
    ("tale2_2.75", |_| {}, false),
    ("tale2_8", |_| {}, false),
    ("tale2_12.75", |_| {}, false),
    ("tale3_2.75", |_| {}, false),
    ("tale3_8", |_| {}, false),
    ("tale3_12.75", |_| {}, false),
    ("tale4_3", |_| {}, false),
    ("tale4_8.25", |_| {}, false),
    ("tale4_13.25", |_| {}, false),
    ("tale5_2.75", |_| {}, false),
    ("tale5_8", |_| {}, false),
    ("tale5_13", |_| {}, false),
    ("tale6_2.5", |_| {}, false),
    ("tale6_7.25", |_| {}, false),
    ("tale6_11.75", |_| {}, false),
    ("tale7_2.75", |_| {}, false),
    ("tale7_8", |_| {}, false),
    ("tale7_13.25", |_| {}, false),
    ("tale7_19", |_| {}, false),
    ("letter", |g| { g.play.set_mode(Mode::Story); g.read_letter(); }, false),
    ("letter_long", |g| { g.play.set_mode(Mode::Story); g.play.tale.step = 13; g.read_letter(); }, false),
    ("letter_last", |g| { g.play.set_mode(Mode::Story); g.play.tale.step = 18; g.read_letter(); }, false),
    ("story", |g| { has(g, Tool::Hands, 0.0); g.play.set_mode(Mode::Story); (g.play.tale.step, g.play.tale.have) = (1, 2); }, false),
    ("creative", |g| { has(g, Tool::Seeds, 0.0); g.play.set_mode(Mode::Creative); }, false),
    ("bag_creative", |g| { g.play.set_mode(Mode::Creative); opens_bag(g, 1, 12) }, false),
    ("shop_cans", |g| { g.book = Some(Reading { tab: 7, row: 2, ..Reading::open(Book::Computer) }) }, false),
    ("shop_scrolled", |g| { g.book = Some(Reading { tab: 2, row: 24, top: 18, ..Reading::open(Book::Computer) }) }, false),
    ("fire_stove", |g| { lights(g, 20.5, Fitting::WoodStove); look_from(&mut g.play, CABIN + v(1.7, 0.0, 2.2), CABIN + v(0.5, 0.5, 0.8)); }, false),
    ("fire_stove_day", |g| { lights(g, 11.0, Fitting::WoodStove); look_from(&mut g.play, CABIN + v(1.0, 0.0, 1.9), CABIN + v(0.53, 0.5, 0.9)); }, false),
    ("fire_pit", |g| { lights(g, 20.8, Fitting::FirePit); look_from(&mut g.play, CABIN + v(4.6, 0.0, 16.4), CABIN + v(5.9, 0.3, 13.8)); }, false),
    ("fire_pit_out", |g| { lights(g, 15.0, Fitting::WoodStove); look_from(&mut g.play, CABIN + v(5.4, 0.0, 15.4), CABIN + v(5.9, 0.0, 13.8)); }, false),
    ("stove", |g| { lights(g, 18.9, Fitting::Stove); look_from(&mut g.play, v(10.1, 0.0, 8.2), v(10.45, 0.8, 9.5)); }, false),
    ("stove_out", |g| { lights(g, 12.0, Fitting::Bath); look_from(&mut g.play, v(10.1, 0.0, 8.0), v(10.45, 0.75, 9.5)); }, false),
    ("fountain", |g| { lights(g, 15.0, Fitting::Fountain); look_from(&mut g.play, v(4.9, 0.0, 17.6), v(6.5, 0.7, 19.4)); }, false),
    ("bath", |g| { lights(g, 14.0, Fitting::Bath); g.play.bath = 0.5; look_from(&mut g.play, v(6.6, 0.0, 1.7), v(5.5, 0.35, 0.7)); }, false),
    ("fridge", |g| { lights(g, 19.0, Fitting::Fridge); look_from(&mut g.play, v(11.9, 0.0, 7.7), v(12.4, 0.95, 9.4)); }, false),
    ("fridge_shut", |g| { lights(g, 13.0, Fitting::Bath); look_from(&mut g.play, v(11.9, 0.0, 7.7), v(12.4, 0.95, 9.4)); }, false),
    ("card_mixed", |g| {
        // An exotic plant in two soils, with everything that can be given to it; and a friend behind the wall.
        grown_house(g);
        let pot = &mut g.play.pots[2];
        pot.mix = Mix::with([0.5, 0.0, 0.3, 0.2], 0.2);
        pot.plant = Some(Plant::new(Species::VenusFlytrap, 0.8, 3));
        pot.fed = Some(Fed::new(Food::Plain));
        pot.plant.as_mut().expect("it").guard = Some(Guard::new(Cure::Copper));
        has(g, Tool::Hands, 0.0);
        look_from(&mut g.play, v(9.0, 0.0, 2.1), v(9.0, 1.05, 3.2));
        let body = Body { feet: v(11.0, 0.0, 7.2), ..g.play.body() };
        g.play.others = vec![Person { seat: 1, name: "ROBIN".into(), body, holds: None }];
    }, false),
    ("sown_by_a_friend", |g| {
        // Sunflowers and others with such high numbers as what guests sow has.
        g.play.pots.clear();
        has(g, Tool::Hands, 0.0);
        g.play.time = 2.0 + 11.0 / 24.0;
        for (i, species) in [Species::Sunflower, Species::Tomato, Species::Monstera, Species::Kale, Species::Hydrangea, Species::Aloe, Species::Sunflower, Species::Strawberry].into_iter().enumerate() {
            let at = v(4.6 + (i % 4) as f32 * 0.6, LOW, 17.4 + (i / 4) as f32 * 0.7);
            let mut pot = Pot { id: 900 + i as u32, kind: PotKind::ALL[0], at, turn: 0.0, soil: 1.0, mix: Mix::default(), wet: 0.6, plant: None, fed: None, light: 0.0, toward: Vec3::Z };
            (pot.soil, pot.wet, pot.plant) = (1.0, 0.6, Some(Plant::new(species, 0.55, 2_900_000_003 + i as u32 * 977)));
            g.play.pots.push(pot);
        }
        from_outside(g, v(5.5, 1.3, 19.6), v(5.5, 0.1, 17.6));
    }, false),
    ("monitors", |g| {
        use crate::settings::Screen;
        g.screens = vec![Screen { id: "A".into(), size: (1920, 1080), main: false }, Screen { id: "B".into(), size: (2560, 1440), main: true }];
        (g.paused, g.page, g.drop) = (true, Page::Graphics, Some((Row::Monitor, 2)));
    }, false),
    ("night", |g| { g.play.time = 4.9; g.play.tally = crate::play::Tally { since: 3.3, harvests: 4, sown: 6, grown: 3, died: 1, earned: 86, spent: 41, litres: 23.4 }; g.play.night = Some(crate::play::Night { number: 1, who: 0, at: g.play.feet, gone: 1.2, tally: None }); }, false),
    ("menu_large", |g| { (g.paused, g.page) = (true, Page::Interface); g.row = g.rows().len() - 1; g.settings.ui_size = 1.3 }, false),
    ("pause_large", |g| { (g.paused, g.page, g.begun) = (true, Page::Main, true); g.settings.ui_size = 1.3 }, false),
    ("dressing_large", |g| { dressing(g, Row::Wear(crate::outfit::Part::Hat), 5); g.settings.ui_size = 1.3 }, false),
    ("shop_large", |g| { g.settings.ui_size = 1.3; reads(g, Book::Computer, 3, 11) }, false),
    ("bag_large", |g| { g.settings.ui_size = 1.3; g.play.stock = Stock::plenty(); opens_bag(g, 1, 12) }, false),
    ("sell_all", |g| { g.play.stock.goods[0] = 3; g.play.stock.goods[1] = 5; reads(g, Book::Computer, 0, 0) }, false),
    ("too_wet", |g| { grown_house(g); let pot = &mut g.play.pots[2]; (pot.wet, pot.soil) = (1.25, 1.0); has(g, Tool::Soil, 0.0); *g.play.stock.litres_of(Earth::ALL[0]) = 20.0; look_from(&mut g.play, v(9.0, 0.0, 2.1), v(9.0, 1.05, 3.2)) }, false),
    ("many_lamps", many_lamps, false),
    ("dressing", |g| dressing(g, Row::Wear(crate::outfit::Part::Shirt), 0), false),
    ("dressing_female", |g| { dressing(g, Row::Wear(crate::outfit::Part::Build), 0); g.settings.outfit = crate::outfit::Outfit { build: crate::outfit::Build::Female, hair: crate::outfit::Hair::Ponytail, hat: crate::outfit::Hat::None, ..g.settings.outfit } }, false),
    ("dressing_female_plain", |g| { dressing(g, Row::Wear(crate::outfit::Part::Build), 0); g.settings.outfit = crate::outfit::Outfit { build: crate::outfit::Build::Female, hair: crate::outfit::Hair::Long, apron: None, ..g.settings.outfit } }, false),
    ("dressing_hair", |g| dressing(g, Row::Wear(crate::outfit::Part::Hair), 3), false),
    ("dressing_title", |g| { dressing(g, Row::Wear(crate::outfit::Part::Hat), 8); g.settings.ui_size = 1.3; g.settings.picture.view = 110.0 }, false),
    ("people_styles", people_styles, false),
    ("roof_cabin", |g| at_cabin(g, 11.0, v(10.9, 1.7, 8.9), v(9.4, 3.3, 5.6)), false),
    ("roof_cabin_low", |g| at_cabin(g, 11.0, v(9.9, 1.6, 3.0), v(9.1, 4.0, 2.2)), false),
    ("roof_cabin_back", |g| at_cabin(g, 11.0, v(-2.4, 1.7, -2.2), v(0.0, 3.4, 1.0)), false),
    ("roof_cabin_eave", |g| at_cabin(g, 11.0, v(-1.5, 1.6, 7.6), v(0.4, 3.0, 6.2)), false),
    ("bag_type", |g| { g.play.stock = Stock::plenty(); opens_bag(g, 1, 0); if let Some(b) = &mut g.bag { for _ in 0..3 { b.sort_by(Some(By::Kind)) } } }, false),
    ("shop_type", |g| { reads(g, Book::Computer, 2, 0); if let Some(b) = &mut g.book { for _ in 0..4 { b.sort_by(Some(By::Kind)) } } }, false),
    ("crowded", |g| crowded(g, 200), false),
    ("travelled", |g| { crowded(g, 60); g.play.lens = None; g.play.arrive(Site::Cabin); g.play.travel(Site::House); }, false),
    ("ui_page", |g| { g.saves = some_saves(); g.title = None; (g.paused, g.page, g.row, g.drop) = (true, Page::Interface, 2, Some((Row::Tips, 1))) }, false),
    ("names", |g| { g.play.seed_kind = 3; has(g, Tool::Seeds, 0.0); look_from(&mut g.play, v(1.2, 0.0, 4.86), v(0.42, 0.25, 4.62)) }, false),
    ("ui_bare", |g| { (g.settings.keys_listed, g.settings.tips) = (false, crate::settings::Tips::On); look_from(&mut g.play, v(1.2, 0.0, 4.86), v(0.42, 0.25, 4.62)) }, false),
    ("ui_us", |g| { g.settings.units = crate::units::Units::Us; reads(g, Book::Computer, 11, 1) }, false),
    ("can", |g| { has(g, Tool::Water, 0.6); look_from(&mut g.play, v(6.0, 0.0, 6.0), v(6.0, 0.2, 7.6)) }, false),
    ("sink", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(9.0, 0.0, 8.75), v(9.4, 0.88, 9.65)) }, false),
    ("filling", |g| { has(g, Tool::Water, 0.0); look_from(&mut g.play, v(9.1, 0.0, 8.8), v(9.36, 0.8, 9.58)) }, true),
    ("basin", |g| { has(g, Tool::Water, 0.0); look_from(&mut g.play, v(6.8, 0.0, 2.2), v(7.62, 0.95, 1.85)) }, true),
    ("roof_deck", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(3.0, 0.0, 13.0), v(6.6, 2.9, 9.0)) }, false),
    ("roof_south", |g| from_outside(g, v(7.5, 7.5, 21.0), v(6.5, 2.4, 6.0)), false),
    ("roof_north", |g| from_outside(g, v(19.0, 9.0, -9.0), v(6.5, 2.0, 5.0)), false),
    ("skylight", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(10.5, 0.0, 1.0), v(10.5, 3.2, 3.4)) }, false),
    ("bag", |g| opens_bag(g, 0, 3), false),
    ("bag_search", |g| { opens_bag(g, 0, 0); if let Some(b) = &mut g.bag { b.search = Search { find: "HERB".into(), typing: true } } }, false),
    ("bag_nothing", |g| { opens_bag(g, 0, 0); g.pad = true; if let Some(b) = &mut g.bag { b.search.find = "XYZ".into() } }, false),
    ("bag_seeds", |g| opens_bag(g, 1, 2), false),
    ("bag_plenty", |g| { g.play.stock = Stock::plenty(); g.pad = true; opens_bag(g, 1, 45) }, false),
    ("bag_soil", |g| opens_bag(g, 3, 2), false),
    ("sell", |g| { grown_house(g); reads(g, Book::Computer, 0, 1) }, false),
    ("shop", |g| { g.cart = vec![(Item::Seeds(Species::ALL[2]), 3)]; reads(g, Book::Computer, 2, 2) }, false),
    ("shop_lights", |g| reads(g, Book::Computer, 10, 1), false),
    ("cart", |g| { g.cart = vec![(Item::Seeds(Species::Tomato), 3), (Item::Soil(Earth::Potting), 1)]; reads(g, Book::Computer, 15, 0) }, false),
    ("shop_search", |g| { reads(g, Book::Computer, 3, 0); looks_for(g, "TREE", true) }, false),
    ("shop_nothing", |g| { reads(g, Book::Computer, 3, 0); g.pad = true; looks_for(g, "XYZ", true) }, false),
    ("guide_search", |g| { reads(g, Book::Guide, 5, 0); looks_for(g, "MI", false) }, false),
    ("shop_food", |g| { reads(g, Book::Computer, 5, 1); g.click = Some(Click::Sort(Some(By::Price))) }, false),
    ("shop_have", |g| { reads(g, Book::Computer, 2, 0); g.click = Some(Click::Sort(Some(By::Have))) }, false),
    ("feeding", |g| { grown_house(g); look_from(&mut g.play, v(9.0, 0.0, 2.1), v(9.0, 1.05, 3.2)); g.play.pots[2].fed = Some(Fed::new(Food::Bloom)); g.play.take(Pick { tool: Tool::Food, kind: Some(1) }) }, false),
    ("ails_bugs", |g| sick_plants(g, &[Ail::Aphids, Ail::Mites, Ail::Mealybugs, Ail::Gnats]), false),
    ("ails_ills", |g| sick_plants(g, &[Ail::Mildew, Ail::LeafSpot, Ail::RootRot]), false),
    ("ails_near", |g| { sick_plants(g, &[Ail::LeafSpot, Ail::Aphids]); from_outside(g, v(2.1, 0.9, 12.75), v(2.15, 0.3, 11.9)) }, false),
    ("spray_rest", |g| sprays(g, 9.0), false),
    ("spray_a", |g| sprays(g, 0.18), false),
    ("spray_b", |g| sprays(g, 0.29), false),
    ("spray_c", |g| sprays(g, 0.56), false),
    ("spray_friend", friend_sprays, false),
    ("hose", |g| hoses(g, true), true),
    ("spigot_bare", |g| spigot(g, false, false), false),
    ("spigot", |g| spigot(g, true, false), false),
    ("spigot_fill", |g| spigot(g, true, true), true),
    ("spigot_friend", |g| { spigot(g, true, false); let body = Body { feet: v(5.5, LOW, 14.62), yaw: 0.0, pitch: -0.5, tool: Tool::Water, pours: Pours::Tap, onto: v(5.5, LOW + 0.05, 13.89), can: 0.5, ..g.play.body() }; g.play.others = vec![Person { seat: 1, name: "ROBIN".into(), body, holds: None }]; look_from(&mut g.play, v(7.2, LOW, 15.0), v(5.6, 0.45, 14.2)) }, false),
    ("hose_hung", |g| { spigot(g, true, false); hose_home(g) }, false),
    ("shades_wide", |g| { hung(g, ShelfKind::WideBlind, v(0.104, 2.35, 7.0), 1); look_from(&mut g.play, v(3.4, 0.0, 5.6), v(0.0, 1.4, 7.0)) }, false),
    ("hose_rest", |g| hoses(g, false), false),
    ("hose_friend", |g| { hoses(g, false); let feet = g.play.feet; let body = Body { pours: Pours::Water, deeds: 1, onto: v(3.6, LOW, 17.0), ..g.play.body() }; g.play.others = vec![Person { seat: 1, name: "ROBIN".into(), body, holds: None }]; g.play.take(Pick { tool: Tool::Hands, kind: None }); look_from(&mut g.play, feet + v(-2.3, 0.0, 0.4), feet + v(0.2, 0.7, -1.4)) }, false),
    ("sprinklers", |g| { sprinkles(g); look_from(&mut g.play, v(6.5, LOW, 19.0), v(3.5, 0.2, 14.3)) }, false),
    ("sprinklers_near", |g| { sprinkles(g); look_from(&mut g.play, v(3.4, LOW, 16.4), v(3.2, 0.1, 14.3)) }, false),
    ("sprinklers_cabin", |g| { sprinkles(g); at_cabin(g, 6.8, v(5.0, 2.2, 13.0), v(4.5, 0.3, 5.0)) }, false),
    ("shop_water", |g| reads(g, Book::Computer, 7, 1), false),
    ("shop_water_have", |g| { sprinkles(g); reads(g, Book::Computer, 7, 0) }, false),
    ("cart_order", |g| { g.cart = vec![(Item::Seeds(Species::Basil), 2), (Item::Pot(PotKind::Terracotta), 1)]; reads(g, Book::Computer, 15, 1) }, false),
    ("cart_empty", |g| reads(g, Book::Computer, 15, 0), false),
    ("sound_devices", |g| { g.speakers = vec!["Speakers (Realtek(R) Audio)".into(), "Headset (USB Audio)".into(), "LG TV (NVIDIA High Definition Audio)".into()]; g.shared.speaker = "Headset (USB Audio)".into(); (g.paused, g.page, g.row) = (true, Page::Sound, 5); g.drop = Some((Row::Speaker, 2)) }, false),
    ("toasts", |g| { has(g, Tool::Hands, 0.0); happens(g) }, false),
    ("notices", |g| { happens(g); g.play.notices.list[4..].iter_mut().for_each(|n| n.read = true); reads(g, Book::Notices, 0, 2) }, false),
    ("notices_none", |g| { g.play.notices = Default::default(); reads(g, Book::Notices, 0, 0) }, false),
    ("packets", |g| { g.play.stock = Stock::plenty(); g.play.lamps.push(Room::Storage); has(g, Tool::Hands, 0.0); g.play.take(Pick { tool: Tool::Seeds, kind: Some(3) }); look_from(&mut g.play, v(16.6, 0.0, 9.0), v(16.6, 1.3, 7.6)) }, false),
    ("treating", |g| { grown_house(g); look_from(&mut g.play, v(9.0, 0.0, 2.1), v(9.0, 1.05, 3.2)); g.play.stock.add(Item::Cure(Cure::Copper), 2); g.play.pots[2].plant.as_mut().expect("it").sick = Some(Sick { ail: Ail::LeafSpot, much: 0.8 }); g.play.take(Pick { tool: Tool::Care, kind: Some(3) }) }, false),
    ("guide_ails", |g| { let mut r = Reading::open(Book::Guide); r.go(Book::Guide.tabs().len() - 1); r.choose(1); g.book = Some(r) }, false),
    ("shop_cures", |g| reads(g, Book::Computer, 6, 2), false),
    ("they_feed", |g| together(g, Tool::Food, Pours::Nothing, false), false),
    ("bed", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(3.9, 0.0, 3.2), v(2.4, 0.5, 1.6)) }, false),
    ("asleep", |g| { has(g, Tool::Hands, 0.0); g.play.go_to_bed(0, g.play.feet) }, false),
    ("stored", |g| reads(g, Book::Storage, 0, 1), false),
    ("guide", |g| reads(g, Book::Guide, 0, 1), false),
    ("guide_climbers", |g| reads(g, Book::Guide, 3, 4), false),
    ("office", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(16.0, 0.0, 4.9), v(17.5, 0.9, 6.7)) }, false),
    ("storage", |g| { has(g, Tool::Hands, 0.0); g.play.stock = Stock::plenty(); g.play.stock.goods[1] = 5; g.play.lamps.push(Room::Storage); look_from(&mut g.play, v(15.9, 0.0, 9.4), v(18.0, 0.9, 7.6)) }, false),
    ("hall", |g| { has(g, Tool::Hands, 0.0); g.play.lamps.push(Room::Hall); look_from(&mut g.play, v(14.2, 0.0, 9.3), v(14.2, 1.2, 4.0)) }, false),
    ("porch", |g| { parcels(g, None); look_from(&mut g.play, v(13.8, 0.0, 2.3), v(15.2, 0.3, 3.2)) }, false),
    ("parcel_open", |g| { parcels(g, Some(0.0)); look_from(&mut g.play, v(14.2, 0.0, 2.7), v(15.2, 0.2, 3.2)) }, false),
    ("fitted", |g| { fitted(g, 10.5); look_from(&mut g.play, v(3.6, 0.0, 8.8), v(1.5, 1.3, 4.4)) }, false),
    ("grow_lights", |g| { fitted(g, 20.5); look_from(&mut g.play, v(3.6, 0.0, 8.8), v(1.5, 1.3, 4.4)) }, false),
    ("shelf_ghost", |g| { (g.play.tool, g.play.shelf_kind, g.play.stock) = (Tool::Shelves, 1, Stock::plenty()); look_from(&mut g.play, v(3.0, 0.0, 6.4), v(3.0, 1.5, 4.2)) }, false),
    ("yard_front", |g| from_outside(g, v(19.5, 2.6, -8.5), v(12.5, 0.6, 2.0)), false),
    ("yard_path", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(14.2, 0.0, 2.6), v(13.5, 0.9, -6.0)) }, false),
    ("yard_back", |g| from_outside(g, v(1.0, 3.6, 21.5), v(8.0, 0.4, 12.0)), false),
    ("yard_deck", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(4.0, 0.0, 12.5), v(5.0, 0.8, 19.0)) }, false),
    ("yard_above", |g| from_outside(g, v(9.0, 34.0, 26.0), v(9.0, 0.0, 6.0)), false),
    ("yard_walk", |g| { sown(g); look_from(&mut g.play, v(6.5, LOW, 16.2), v(4.0, -0.4, 14.3)) }, false),
    ("yard_sow", |g| { sown(g); g.play.take(Pick { tool: Tool::Seeds, kind: Some(2) }); look_from(&mut g.play, v(2.0, LOW, 15.7), v(1.5, -0.13, 14.4)) }, false),
    ("yard_house", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(12.0, LOW, 22.0), v(7.0, 1.4, 10.0)) }, false),
    ("yard_gate", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(14.4, LOW, -3.5), v(14.2, 1.2, 4.0)) }, false),
    ("yard_tap", |g| { g.play.take(Pick { tool: Tool::Water, kind: None }); g.play.can = 0.2; look_from(&mut g.play, v(6.3, LOW, 14.9), v(5.5, 0.35, 13.85)) }, true),
    ("faster", |g| { has(g, Tool::Hands, 0.0); look_from(&mut g.play, v(9.4, 0.0, 1.7), v(9.4, 1.0, 3.2)); g.play.speed = 2; g.play.tell(chevrons(2)) }, false),
    ("yard_night", |g| { g.play.time = 2.90; g.play.lamps = Room::ALL.to_vec(); from_outside(g, v(19.5, 2.6, -8.5), v(12.5, 0.6, 2.0)) }, false),
    ("they_water", |g| together(g, Tool::Water, Pours::Water, false), false),
    ("they_fill", |g| together(g, Tool::Water, Pours::Tap, false), false),
    ("they_soil", |g| together(g, Tool::Soil, Pours::Soil, false), false),
    ("they_type", |g| together(g, Tool::Hands, Pours::Nothing, true), false),
];

fn reads(g: &mut Game, book: Book, tab: usize, row: usize) {
    let mut r = Reading::open(book);
    r.go(tab);
    r.choose(row);
    g.book = Some(r);
}

/// Plants enough to sell.
/// Grown plants side by side on the deck, each with something else, and two of them with a remedy.
fn sick_plants(g: &mut Game, ails: &[Ail]) {
    lined_up(g, &[Species::Basil, Species::Tomato, Species::Aloe, Species::Pothos, Species::Basil, Species::Lettuce]);
    let from = g.play.pots.len() - 6;
    for (i, pot) in g.play.pots[from..].iter_mut().enumerate() {
        let Some(p) = &mut pot.plant else { continue };
        p.sick = ails.get(i).map(|a| Sick { ail: *a, much: 0.9 });
        p.guard = match i { 4 => Some(Guard::new(Cure::Ladybugs)), 5 => Some(Guard::new(Cure::Traps)), _ => None };
    }
}

fn grown_house(g: &mut Game) {
    for (pot, s) in g.play.pots.iter_mut().zip([Species::Tomato, Species::Lavender, Species::Basil]) {
        (pot.soil, pot.plant) = (1.0, Some(Plant::new(s, 1.0, 3)));
    }
    g.play.stock.goods[0] = 3;
}

/// Parcels before the door, the last of them just opened.
fn parcels(g: &mut Game, open: Option<f32>) {
    has(g, Tool::Hands, 0.0);
    for i in 0..3 {
        g.play.parcels.push(Parcel { id: 900 + i, due: 0.0, slot: Some(i as u8), open: open.filter(|_| i == 1), holds: vec![(Item::Soil(Earth::Potting), 1)] });
    }
    g.play.rebuild();
}

/// Some of everything that can be put up, on the living room's north wall.
fn fitted(g: &mut Game, hour: f32) {
    has(g, Tool::Hands, 0.0);
    g.play.time = 2.0 + hour / 24.0;
    let put = [
        (ShelfKind::Rack, v(1.0, 0.0, 4.21), 0), (ShelfKind::LongWall, v(3.0, 1.2, 4.21), 0), (ShelfKind::LampStrip, v(3.0, 1.95, 4.21), 0),
        (ShelfKind::Stand, v(2.0, 0.0, 4.21), 0), 
    ];
    for (i, (kind, at, turn)) in put.into_iter().enumerate() {
        g.play.shelves.push(Shelf { id: 800 + i as u32, kind, at, turn, tank: 0.0 });
    }
    g.play.rebuild();
    let pots = [(PotKind::White, v(2.6, 1.2, 4.37)), (PotKind::Blue, v(3.0, 1.2, 4.37)), (PotKind::White, v(3.4, 1.2, 4.37)), (PotKind::Terracotta, v(0.8, 0.52, 4.41)), (PotKind::Terracotta, v(1.2, 0.94, 4.41)), (PotKind::LargeTerracotta, v(2.0, 0.6, 4.42)), (PotKind::Hanging, v(1.2, 2.04, 6.225)), (PotKind::Hanging, v(2.0, 2.04, 6.225))];
    for (i, (kind, at)) in pots.into_iter().enumerate() {
        let mut pot = g.play.fresh(kind, at);
        (pot.soil, pot.wet, pot.plant) = (1.0, 0.7, Some(Plant::new(Species::ALL[(i * 5 + 2) % Species::ALL.len()], 1.0, i as u32 + 3)));
        g.play.pots.push(pot);
    }
}

/// Something in the houses is on, at an hour, with empty hands.
fn lights(g: &mut Game, hour: f32, what: Fitting) {
    has(g, Tool::Hands, 0.0);
    g.play.time = 2.0 + hour / 24.0;
    g.play.on = vec![what];
}

/// Somebody else in the house, busy.
fn together(g: &mut Game, tool: Tool, pours: Pours, typing: bool) {
    has(g, Tool::Hands, 0.0);
    let (feet, onto) = match pours {
        _ if typing => (v(17.0, 0.0, 5.0), Vec3::ZERO),
        Pours::Tap => (v(9.4, 0.0, 9.0), v(9.4, 0.8, 9.6)),
        _ => (v(9.0, 0.0, 2.45), v(9.0, 0.86, 3.2)),
    };
    let body = Body { feet, yaw: std::f32::consts::PI, tool, pours, typing, onto, can: 0.6, ..g.play.body() };
    let from = match pours {
        _ if typing => v(15.8, 0.0, 6.4),
        Pours::Tap => feet + v(-1.9, 0.0, -0.5),
        _ => feet + v(1.8, 0.0, -0.6),
    };
    look_from(&mut g.play, from, feet + v(0.2, 1.0, 0.4));
    g.play.others = vec![Person { seat: 1, name: "ROBIN".into(), body, holds: None }];
}

/// Up to eight kinds beside each other on the deck, grown up.
fn lined_up(g: &mut Game, kinds: &[Species]) {
    for (i, species) in kinds.iter().copied().take(8).enumerate() {
        let trails = species.trails();
        let mut pot = g.play.fresh(if trails { PotKind::White } else { PotKind::Terracotta }, v(1.9 + (i % 4) as f32 * 0.6, if trails { 0.6 } else { 0.0 }, 11.9 - (i / 4) as f32 * 0.8));
        (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.7, 1.0, Some(Plant::new(species, 1.0, 3)));
        g.play.pots.push(pot);
    }
    g.play.time = 2.55;
    from_outside(g, v(2.8, 1.3, 13.3), v(2.8, 0.35, 11.6));
}

fn looks_for(g: &mut Game, find: &str, typing: bool) {
    if let Some(book) = &mut g.book {
        book.search = Search { find: find.into(), typing };
    }
}

fn opens_bag(g: &mut Game, tab: usize, at: usize) {
    look_from(&mut g.play, v(9.4, 0.0, 1.7), v(9.4, 1.0, 3.2));
    let mut bag = Bag::default();
    bag.go(tab);
    bag.choose(at);
    g.bag = Some(bag);
}

/// A bed before the deck with things growing in it.
fn sown(g: &mut Game) {
    for i in 0..9 {
        let species = [Species::Lettuce, Species::Tomato, Species::Lavender, Species::Sunflower, Species::Carrot, Species::Daisy][i % 6];
        let mut pot = Pot { soil: 1.0, wet: 0.7, light: 1.0, ..g.play.fresh(PotKind::Ground, v(0.8 + i as f32 * 0.52, LOW + 0.21, 14.2 + (i % 2) as f32 * 0.25)) };
        pot.plant = Some(Plant::new(species, 0.45 + (i % 4) as f32 * 0.18, i as u32 * 7 + 3));
        g.play.pots.push(pot);
    }
}

/// A bottle in the hand before a sick plant, so many seconds after it was used.
fn sprays(g: &mut Game, since: f32) {
    if let Some((_, set, _)) = SCENES.iter().find(|s| s.0 == "treating") {
        set(g);
    }
    let taken = (SETTLES - 4) as f32 * FRAME.as_secs_f32();
    let p = &mut g.play;
    p.take(Pick { tool: Tool::Care, kind: Some(0) });
    (p.deed, p.deeds, p.since_deed, p.onto) = (Deed::Spray, 1, since - taken, p.pots[2].at);
}

/// Before the spigot by the deck, with or without a hose on it, or a can in the hand.
fn spigot(g: &mut Game, hose: bool, fills: bool) {
    has(g, if fills { Tool::Water } else { Tool::Hands }, 0.4);
    if hose {
        g.play.stock.add(Item::Can(crate::cans::CanKind::Hose), 1);
    }
    look_from(&mut g.play, v(5.5, LOW, 14.75), v(5.5, 0.15, 13.85));
}

/// The same by the cabin.
fn cabin_spigot(g: &mut Game, tool: Tool) {
    has(g, tool, 0.4);
    g.play.stock.add(Item::Can(crate::cans::CanKind::Hose), 1);
    let post = crate::house::CABIN + v(9.75, 0.0, 7.2);
    look_from(&mut g.play, post + v(0.0, LOW, 1.05), post + v(0.0, 0.15, 0.13));
}

/// Something large in the hand, turned so often, where it would go without snapping.
fn places(g: &mut Game, kind: ShelfKind, quarters: u8, from: Vec3, to: Vec3) {
    g.play.stock = Stock::plenty();
    let i = ShelfKind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
    g.play.take(Pick { tool: Tool::Shelves, kind: Some(i) });
    g.play.shelf_turn = (i, quarters);
    look_from(&mut g.play, from, to);
}

/// In the yard with the hose, before a few pots.
fn hoses(g: &mut Game, on: bool) {
    let p = &mut g.play;
    for (i, species) in [Species::Tomato, Species::Lavender, Species::Basil].into_iter().enumerate() {
        let mut pot = Pot { soil: 1.0, wet: 0.2, light: 1.0, ..p.fresh(PotKind::Terracotta, v(3.2 + i as f32 * 0.4, LOW, 17.0)) };
        pot.plant = Some(Plant::new(species, 0.8, i as u32 + 3));
        p.pots.push(pot);
    }
    p.stock.add(Item::Can(crate::cans::CanKind::Hose), 1);
    p.take(Pick { tool: Tool::Water, kind: Some(crate::cans::CanKind::Hose as usize) });
    look_from(p, v(3.6, LOW, if on { 19.4 } else { 18.8 }), v(3.6, 0.1, 17.0));
}

/// In the apartment or on its roof at some hour, seen from one place to another, from its corner. After dark its lamps are on.
fn in_the_city(g: &mut Game, hour: f32, eye: Vec3, at: Vec3) {
    const DARK: f32 = 19.5;
    let corner = Site::Apartment.origin();
    g.play.bought = Site::House;
    g.play.arrive(Site::Apartment);
    g.play.time = 1.0 + hour / 24.0;
    if hour > DARK {
        g.play.lamps = Room::ALL.into_iter().filter(|r| r.lamp().is_some_and(|l| Site::at(l) == Site::Apartment)).collect();
        g.play.on = vec![Fitting::FireBowl];
    }
    look_from(&mut g.play, corner + eye, corner + at);
}

/// A friend stands in the house with what was the hose in their hand: it is seen on its spigot.
fn hose_home(g: &mut Game) {
    let body = Body { kind: crate::cans::CanKind::Hose as u8, tool: Tool::Water, feet: v(5.5, 0.0, 8.6), ..g.play.body() };
    g.play.others = vec![Person { seat: 1, name: "ROBIN".into(), body, holds: None }];
}

fn sprinkles(g: &mut Game) {
    sown(g);
    g.play.water.sprinklers = [crate::play::Sprinklers::On; 3];
    g.play.time = 3.0 + 6.8 / 24.0;
    has(g, Tool::Hands, 0.0);
}

/// Some things that a day brings.
fn happens(g: &mut Game) {
    g.play.notices = Default::default();
    for (kind, text) in [(Kind::Grown, "YOUR TOMATO IS FULLY GROWN"), (Kind::Money, "WATER BILL: $2 FOR 20 LITRES"), (Kind::Parcel, "A PARCEL IS AT THE FRONT DOOR"), (Kind::Thirst, "YOUR BOSTON FERN IS THIRSTY"), (Kind::Sick, "YOUR ROSE HAS APHIDS. SOAP SPRAY HELPS")] {
        g.play.note(kind, text);
    }
}

fn friend_sprays(g: &mut Game) {
    sprays(g, 9.0);
    let (at, eye) = (g.play.pots[2].at, g.play.feet);
    let body = Body { feet: eye, yaw: PI, pitch: -0.3, crouched: false, tool: Tool::Care, kind: 0, deed: Deed::Spray, deeds: 1, onto: at, ..g.play.body() };
    g.play.others = vec![Person { seat: 1, name: "ROBIN".into(), body, holds: None }];
    look_from(&mut g.play, eye + v(1.7, 0.0, -0.5), eye + v(0.1, 1.05, 0.5));
}

#[derive(Default)]
pub struct Roll {
    folder: Option<String>,
    scenes: Vec<Scene>,
    begun: bool,
    frame: u32,
    /// How long each frame took, in milliseconds, while a scene is timed; and when the last one began.
    took: Vec<f32>,
    last: Option<std::time::Instant>,
}

/// Sets up one scene after the other, in place of a player.
pub fn direct(mut commands: Commands, home: Res<Home>, curtain: Res<Curtain>, mut game: ResMut<Game>, mut roll: Local<Roll>, mut exit: MessageWriter<AppExit>) {
    if !roll.begun {
        roll.begun = true;
        roll.folder = std::env::var("SILL_SHOTS").ok();
        if roll.folder.is_some() {
            let only = std::env::var("SILL_SHOTS_ONLY").ok();
            roll.scenes = SCENES.iter().copied().filter(|s| only.as_ref().is_none_or(|o| o.split(',').any(|o| o == s.0))).collect();
            commands.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
            game.leave_stage();
            (game.full, game.begun) = (false, true);
        }
    }
    if let Ok(name) = std::env::var("SILL_BENCH") {
        return times(&name, &home, &curtain, &mut game, &mut roll, &mut exit);
    }
    let Some(folder) = roll.folder.clone() else { return };
    if !curtain.open() {
        return;
    }
    roll.frame += 1;
    let Some(now) = roll.frame.checked_sub(FIRST) else { return };
    let (which, since) = ((now / SETTLES) as usize, now % SETTLES);
    let Some((name, set, holds)) = roll.scenes.get(which).copied() else {
        // (To be measured by `tools/bench.sh`, the last one stays.)
        if std::env::var_os("SILL_STAY").is_none() {
            exit.write(AppExit::Success);
        }
        return;
    };
    if since == 0 {
        game.leave_stage();
        game.pause();
        (game.play, game.fresh, game.paused) = (if name == "c_begin" { Play::new(&home.house, &home.light) } else { Play::garden_house(&home.house, &home.light) }, true, false);
        game.cart.clear();
        (game.settings.ui_size, game.settings.picture.view) = (1.0, Game::NARROW);
        set(&mut game);
        if name.starts_with("birds") {
            commands.insert_resource(crate::scene::Flock::overhead());
        }
        // The intro, so many seconds after it began.
        if let Some(at) = name.strip_prefix("film").and_then(|n| n.parse().ok()) {
            game.show_film(&home);
            let game = &mut *game;
            if let Some(film) = &mut game.film {
                film.go(at, &mut game.play, &home.house, &home.light);
            }
        }
        // A scene of the story: its chapter, and so many seconds after it began.
        if let Some((tale, at)) = name.strip_prefix("tale").and_then(|n| n.split_once('_')).and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))) {
            let own = std::mem::replace(&mut game.play, Play::new(&home.house, &home.light));
            let (mut film, mut stage) = Film::tell(tale, own, &home.house, &home.light);
            film.go(at, &mut stage, &home.house, &home.light);
            (game.film, game.play, game.fresh) = (Some(film), stage, true);
        }
        // The main menu, before the picture with that number.
        if let Some(view) = name.strip_prefix("title").map(|n| n.parse().unwrap_or(0)) {
            game.show_title(&home);
            let game = &mut *game;
            if let Some(title) = &mut game.title {
                title.go(view, &mut game.play);
            }
        }
    }
    game.wish = Wish { using: holds, ..default() };
    // (Whoever is on the way is seen once they are there, and looks at the garden.)
    if name == "travelled" && since == SETTLES / 2 {
        if game.play.asleep() {
            roll.frame -= 1;
        } else {
            look_from(&mut game.play, v(6.5, 0.0, 12.9), v(5.0, 0.0, 17.5));
        }
    }
    if since == SETTLES - 4 {
        commands.spawn(Screenshot::primary_window()).observe(oz_engine::capture::save_ppm(format!("{folder}/{name}.png")));
    }
}

/// `SILL_BENCH=crowded` sets up that scene, looks slowly about in it with the clock running fast, prints how long its
/// frames took and closes. (`SILL_BENCH_FRAMES=300` is for so many, `SILL_BENCH_PLANTS=400` is how many are in the yard.)
fn times(name: &str, home: &Home, curtain: &Curtain, game: &mut Game, roll: &mut Roll, exit: &mut MessageWriter<AppExit>) {
    /// Frames before it counts, and that count.
    const BEFORE: u32 = 60;
    const COUNT: u32 = 200;
    /// Radians it turns to either side, and frames for a whole swing.
    const SWING: f32 = 0.35;
    const SWINGS: f32 = 120.0;
    let asked = |key: &str, usual: u32| std::env::var(key).ok().and_then(|n| n.parse().ok()).unwrap_or(usual);
    if !curtain.open() {
        return;
    }
    let (frame, count) = (roll.frame, asked("SILL_BENCH_FRAMES", COUNT));
    roll.frame += 1;
    if frame == 0 {
        game.leave_stage();
        (game.begun, game.full, game.paused, game.fresh) = (false, false, false, true);
        game.play = Play::garden_house(&home.house, &home.light);
        match SCENES.iter().find(|s| s.0 == name) {
            Some(_) if name == "crowded" => crowded(game, asked("SILL_BENCH_PLANTS", 200) as usize),
            Some(scene) => scene.1(game),
            None => println!("BENCH there is no scene {name}"),
        }
        // (With as many pixels all the time, or what is saved would go into more of them.)
        (game.play.speed, game.settings.picture.smooth) = (1, false);
    }
    game.wish = Wish { turn: Vec2::X * (frame as f32 / SWINGS * std::f32::consts::TAU).cos() * SWING * std::f32::consts::TAU / SWINGS, ..default() };
    let now = std::time::Instant::now();
    if let Some(last) = roll.last.replace(now).filter(|_| frame > BEFORE) {
        roll.took.push((now - last).as_secs_f32() * 1000.0);
    }
    if roll.took.len() < count as usize {
        return;
    }
    let all = &mut roll.took;
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    all.sort_by(f32::total_cmp);
    let at = |share: f32| all[((all.len() - 1) as f32 * share) as usize];
    let held = std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find_map(|l| l.strip_prefix("VmRSS:")?.trim().trim_end_matches(" kB").parse::<u32>().ok())).unwrap_or(0) / 1024;
    println!("BENCH {name}: {mean:.1} ms a frame ({:.1} a second), middle {:.1}, 95 of 100 under {:.1}, worst {:.1}, {held} MB", 1000.0 / mean, at(0.5), at(0.95), at(1.0));
    exit.write(AppExit::Success);
}

/// The pots that came last, side by side on the deck, and the hanging ones over them.
fn new_pots(g: &mut Game) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    let mut x = 1.3;
    for kind in PotKind::ALL[14..].iter().copied().filter(|k| !k.hangs() && !k.on_wall()) {
        let r = kind.def().radius;
        let mut pot = g.play.fresh(kind, v(x + r, 0.0, 11.4));
        x += r * 2.0 + 0.06;
        (pot.soil, pot.wet, pot.light) = (1.0, 0.5, 1.0);
        g.play.pots.push(pot);
    }
    from_outside(g, v(3.2, 1.7, 14.2), v(3.2, 0.45, 11.2));
}

/// The pots that hang on walls and from ceilings, each where it goes, and one more in the hand.
fn hanging_pots(g: &mut Game) {
    g.play.pots.clear();
    const TRAILS: [Species; 4] = [Species::Pothos, Species::Strawberry, Species::Ivy, Species::CreepingJenny];
    for (i, kind) in PotKind::ALL.into_iter().filter(|k| k.hangs() || k.on_wall()).enumerate() {
        let r = kind.def().radius;
        let at = if kind.hangs() { v(1.4 + (i % 6) as f32 * 0.55, 2.7 - PotKind::ROPE, 5.4) } else { v(1.0 + (i - 5) as f32 * 0.5, 1.2 + (i % 2) as f32 * 0.35, 4.1 + r + PotKind::OFF_WALL) };
        let mut pot = g.play.fresh(kind, at);
        (pot.light, pot.soil, pot.wet, pot.plant) = (1.0, 1.0, 0.8, Some(Plant::new(TRAILS[i % 4], 0.9, i as u32 + 3)));
        g.play.pots.push(pot);
    }
    has(g, Tool::Pots, 0.0);
    g.play.pot_kind = PotKind::ALL.iter().position(|k| *k == PotKind::WallWhite).unwrap_or(0);
    g.play.stock = Stock::plenty();
    look_from(&mut g.play, v(3.0, 0.0, 7.3), v(3.35, 1.3, 4.1));
}

/// Round beds of both makes, all heights and sizes, with shrubs and a tree in some.
fn round_beds(g: &mut Game) {
    use crate::shelves::{Bed, Span};
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.shelves.clear();
    let round = Bed::ALL.into_iter().filter(|b| matches!(b.span, Span::Round | Span::WideRound));
    for (i, bed) in round.enumerate() {
        let (col, row) = (i % 8, i / 8);
        let wide = ShelfKind::Bed(bed).def().size.x;
        let x = 7.0 + (col % 4) as f32 * if col < 4 { 1.15 } else { 1.75 } + if col < 4 { 0.0 } else { 4.8 };
        hung(g, ShelfKind::Bed(bed), v(x, LOW, 15.4 + row as f32 * 2.0 - wide * 0.5), 0);
        if i % 3 == 0 {
            let tree = col >= 4;
            let Some(soil) = g.play.shelves.last().and_then(Shelf::soil) else { continue };
            let mut pot = g.play.fresh(if tree { PotKind::Tree } else { PotKind::Ground }, v(x, soil.hi.y, 15.4 + row as f32 * 2.0));
            (pot.light, pot.soil, pot.wet, pot.plant) = (1.0, 1.0, 0.8, Some(Plant::new(if tree { Species::Maple } else { Species::Hydrangea }, 0.8, i as u32 + 2)));
            g.play.pots.push(pot);
        }
    }
    from_outside(g, v(10.4, 1.9, 21.2), v(10.4, 0.2, 16.0));
}

/// The shades that came last, over the beds they are for.
fn little_shades(g: &mut Game) {
    use crate::shelves::{Bed, Make, Rise, Span};
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.shelves.clear();
    let bed = |span, rise| ShelfKind::Bed(Bed { make: Make::Timber, span, rise });
    for (kind, x, z) in [(bed(Span::Square, Rise::Low), 8.0, 16.0), (ShelfKind::BedHoop, 8.0, 15.92), (bed(Span::Long, Rise::Knee), 9.7, 16.0), (ShelfKind::LongBedHoop, 9.7, 15.92), (bed(Span::Round, Rise::Low), 11.5, 16.0), (ShelfKind::FlowerShade, 11.5, 15.9), (ShelfKind::SmallParasol, 12.8, 15.8), (ShelfKind::Pergola, 11.0, 18.0)] {
        hung(g, kind, v(x, LOW, z), 0);
    }
    from_outside(g, v(9.0, 1.7, 20.6), v(10.4, 0.7, 16.0));
}

/// One shade more.
fn hung(g: &mut Game, kind: ShelfKind, at: Vec3, turn: u8) {
    let id = 700 + g.play.shelves.len() as u32;
    g.play.shelves.push(Shelf { id, kind, at, turn, tank: 1.0 });
    g.play.rebuild();
}

/// The shelves that are made for the yard, with pots on them.
fn yard_shelves(g: &mut Game) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.shelves.clear();
    g.play.time = 2.0 + 13.0 / 24.0;
    let mut x = 5.0;
    for (i, kind) in [ShelfKind::CedarStairs, ShelfKind::PottingBench, ShelfKind::GardenIron, ShelfKind::GardenBench, ShelfKind::BlockShelf].into_iter().enumerate() {
        let s = kind.def().size;
        hung(g, kind, v(x + s.x * 0.5, LOW, 16.0), 0);
        let at = v(x + s.x * 0.3, LOW + if kind == ShelfKind::CedarStairs { s.y / 3.0 } else if kind == ShelfKind::PottingBench { 0.86 } else { s.y }, 16.0 + if kind == ShelfKind::CedarStairs { s.z - 0.17 } else { s.z * 0.5 });
        let mut pot = g.play.fresh(PotKind::Terracotta, at);
        (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.7, 1.0, Some(Plant::new([Species::Geranium, Species::Basil, Species::Fern, Species::Lavender, Species::Daisy][i], 0.9, 3)));
        g.play.pots.push(pot);
        x += s.x + 0.35;
    }
    from_outside(g, v(9.6, 1.5, 21.5), v(9.6, 0.3, 16.0));
}

/// Young plants of every sort on the table, something overgrown, and a tool in the hand.
fn nursery(g: &mut Game, tool: Tool, kind: usize) {
    has(g, tool, 0.0);
    (g.play.gear_kind, g.play.cutting_kind, g.play.games) = (kind, Species::ALL.iter().position(|s| *s == Species::Pothos).unwrap_or(0), true);
    g.play.stock.add(Item::Cutting(Species::Pothos), 2);
    g.play.pots.clear();
    let young = |species, stage, far, left| { let mut p = Plant::new(species, crate::young::HEAD_START, 3); p.young = Some(Young { stage, far, left }); p };
    let untidy = { let mut p = Plant::new(Species::Mint, 1.0, 7); p.over = 1.0; p };
    let all = [
        (PotKind::RootingJar, 10.1, 0.6, young(Species::Pothos, Stage::Cutting, 0.8, 1)),
        (PotKind::CultureJar, 10.35, 0.6, young(Species::Monstera, Stage::Culture, 1.0, 3)),
        (PotKind::Terracotta, 10.58, 0.5, young(Species::Jade, Stage::Cutting, 0.4, 1)),
        (PotKind::Terracotta, 10.0, 0.3, Plant::new(Species::Basil, 1.0, 5)),
        (PotKind::Terracotta, 10.95, 0.5, untidy),
    ];
    for (kind, x, z, plant) in all {
        let mut pot = g.play.fresh(kind, v(x, 0.62, z));
        (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.8, 0.8, Some(plant));
        g.play.pots.push(pot);
    }
    look_from(&mut g.play, v(10.35, 0.0, 1.35), v(10.4, 0.72, 0.5));
}

/// A greenhouse of three bays with a door, and one that is two pieces wide beside it.
fn glasshouse(g: &mut Game) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.shelves.clear();
    g.play.time = 2.0 + 11.0 / 24.0;
    hung(g, ShelfKind::GlassEnd, v(9.0, LOW, 15.0), 0);
    for i in 0..3 {
        hung(g, ShelfKind::GlassBay, v(9.0, LOW, 15.05 + i as f32 * 1.2), 0);
        for (x, turn) in [(7.9, 1), (10.1, 3)] {
            hung(g, if i == 0 && turn == 3 { ShelfKind::Propagator } else { ShelfKind::GlassBench }, v(x, LOW, 15.65 + i as f32 * 1.2), turn);
            let mut pot = g.play.fresh(PotKind::Terracotta, v(x + if turn == 1 { 0.3 } else { -0.3 }, LOW + if i == 0 && turn == 3 { 0.62 } else { 0.78 }, 15.65 + i as f32 * 1.2));
            (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.7, 1.0, Some(Plant::new([Species::Tomato, Species::MothOrchid, Species::Calathea][i], if i == 0 { 0.35 } else { 0.9 }, 3)));
            g.play.pots.push(pot);
        }
    }
    hung(g, ShelfKind::GlassDoor, v(9.0, LOW, 18.65), 0);
    for (x, turn) in [(13.0, 0), (15.4, 2)] {
        hung(g, ShelfKind::GlassSide, v(x, LOW, if turn == 0 { 15.05 } else { 16.25 }), turn);
    }
    from_outside(g, v(12.6, 1.7, 23.4), v(10.6, 0.7, 16.5));
}

/// The three shades for the yard, one of them over a raised bed.
fn shaded(g: &mut Game) {
    has(g, Tool::Hands, 0.0);
    g.play.time = 2.0 + 13.0 / 24.0;
    let bed = ShelfKind::ALL.into_iter().find(|k| k.def().id == "bed-timber-long-hip").expect("a bed");
    hung(g, ShelfKind::ShadeSail, v(1.9, LOW, 17.2), 0);
    hung(g, ShelfKind::ShadeFrame, v(4.7, LOW, 17.5), 0);
    hung(g, bed, v(4.7, LOW, 17.65), 0);
    hung(g, ShelfKind::Parasol, v(7.0, LOW, 17.0), 0);
    for (i, s) in [Species::Calathea, Species::Fern, Species::Hydrangea].into_iter().enumerate() {
        let mut pot = g.play.fresh(PotKind::Terracotta, v(1.2 + i as f32 * 0.6, LOW, 18.4));
        (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.7, 1.0, Some(Plant::new(s, 1.0, 3)));
        g.play.pots.push(pot);
    }
    from_outside(g, v(4.6, 1.7, 23.2), v(4.4, 0.9, 18.0));
}

/// Things that are put up, each before the living room's north wall or under its ceiling, with something in
/// what has places for plants.
fn put_up(g: &mut Game, kinds: &[ShelfKind]) {
    use crate::shelves::Mount;
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.time = 2.0 + 13.0 / 24.0;
    let (mut low, mut high) = (0.5, 0.5);
    for (i, kind) in kinds.iter().copied().enumerate() {
        let (d, wide) = (kind.def(), kind.def().size.x);
        let on_floor = matches!(d.mount, Mount::Floor | Mount::Ground);
        let x = if on_floor { &mut low } else { &mut high };
        let at = v(*x + wide * 0.5, if on_floor { 0.0 } else if d.mount == Mount::Wall { 2.3 } else { HIGH }, if d.mount == Mount::Ceiling { 5.0 } else { 4.21 });
        *x += wide + 0.15;
        g.play.shelves.push(Shelf { id: 800 + i as u32, kind, at, turn: 0, tank: 1.0 });
    }
    g.play.rebuild();
    let sites: Vec<(PotKind, Vec3)> = g.play.shelves.iter().flat_map(|s| s.sites().map(|at| (PotKind::Cup, at))).collect();
    const GREENS: [Species; 8] = [Species::Basil, Species::Lettuce, Species::Chard, Species::Strawberry, Species::Kale, Species::Mint, Species::Cilantro, Species::Parsley];
    for (i, (kind, at)) in sites.into_iter().enumerate() {
        let mut pot = g.play.fresh(kind, at);
        (pot.soil, pot.wet, pot.plant) = (1.0, 0.8, Some(Plant::new(if kind == PotKind::Cup { GREENS[i % GREENS.len()] } else { Species::Pothos }, 0.95, i as u32 + 3)));
        g.play.pots.push(pot);
    }
    from_outside(g, v(2.6, 1.6, 8.0), v(2.5, 1.25, 4.2));
}

/// Raised beds of every height in the lawn, click by click, in full growth.
fn raised_beds(g: &mut Game) {
    use crate::shelves::{Bed, Make, Rise, Span};
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.time = 2.0 + 15.0 / 24.0;
    let mut n = 0;
    for (row, make) in [Make::Timber, Make::Stone].into_iter().enumerate() {
        let mut x = 3.4;
        for (rise, span) in [(Rise::Low, Span::Long), (Rise::Knee, Span::Square), (Rise::Hip, Span::Long), (Rise::Waist, Span::Square)] {
            let kind = ShelfKind::Bed(Bed { make, span, rise });
            let wide = kind.def().size.x;
            let shelf = Shelf { id: 800 + n, kind, at: v(x + wide * 0.5, LOW, 17.6 + row as f32 * 2.3), turn: 0, tank: 0.0 };
            x += wide;
            let Some(crate::shelves::Soil { lo, hi, .. }) = shelf.soil() else { continue };
            g.play.shelves.push(shelf);
            const KINDS: [Species; 8] = [Species::Marigold, Species::Poppy, Species::Kale, Species::Tomato, Species::Chard, Species::Lavender, Species::Eggplant, Species::Tulip];
            for i in 0..(wide * 5.0) as u32 {
                n += 1;
                let (along, across) = (((i / 2) as f32 + 0.5) / (wide * 2.5), if i % 2 == 0 { 0.28 } else { 0.72 });
                let mut pot = g.play.fresh(PotKind::Ground, v(lo.x + (hi.x - lo.x) * along, hi.y, lo.z + (hi.z - lo.z) * across));
                (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.6, 1.0, Some(Plant::new(KINDS[(n / 4) as usize % KINDS.len()], 1.0, n)));
                g.play.pots.push(pot);
            }
        }
    }
    g.play.rebuild();
    from_outside(g, v(3.0, 1.9, 23.0), v(6.0, 0.2, 18.0));
}

/// A wall full of grow lights in the evening, every one of which has to light what is under it.
fn many_lamps(g: &mut Game) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.lamps.clear();
    g.play.time = 2.0 + 21.0 / 24.0;
    for i in 0..24 {
        let at = v(0.6 + (i % 6) as f32 * 0.8, 0.9 + (i / 6) as f32 * 0.5, 4.21);
        g.play.shelves.push(Shelf { id: 800 + i, kind: ShelfKind::LampStrip, at, turn: 0, tank: 0.0 });
    }
    g.play.rebuild();
    from_outside(g, v(2.6, 1.6, 8.0), v(2.5, 1.25, 4.2));
}

/// The page where one is dressed, at a row of it.
fn dressing(g: &mut Game, row: Row, seed: u32) {
    g.title = None;
    g.settings.outfit = if seed == 0 { crate::outfit::Outfit::default() } else { crate::outfit::Outfit::rolled(seed) };
    (g.paused, g.page) = (true, Page::Character);
    g.row = g.rows().iter().position(|r| *r == row).unwrap_or(0);
}

/// Three friends who are dressed differently, in a row on the lawn.
fn people_styles(g: &mut Game) {
    has(g, Tool::Hands, 0.0);
    g.play.time = 2.0 + 11.0 / 24.0;
    from_outside(g, v(6.5, 1.55, 20.4), v(6.5, 1.0, 17.8));
    g.play.others = (1..4u8).map(|seat| {
        let body = Body { feet: v(4.9 + seat as f32 * 0.8, LOW, 17.8), yaw: PI, pitch: 0.0, tool: Tool::Hands, outfit: crate::outfit::Outfit::rolled(seat as u32 * 5), ..g.play.body() };
        Person { seat, name: format!("FRIEND {seat}"), body, holds: None }
    }).collect();
}

/// As many pots with plants as there may be, all over the yard.
fn crowded(g: &mut Game, many: usize) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.time = 2.0 + 11.0 / 24.0;
    for i in 0..many {
        let mut pot = g.play.fresh(PotKind::Terracotta, v(0.5 + (i % 40) as f32 * 0.42, LOW, 15.0 + (i / 40) as f32 * 0.42));
        (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.6, 1.0, Some(Plant::new(Species::ALL[i * 7 % Species::ALL.len()], 1.0, i as u32)));
        g.play.pots.push(pot);
    }
    from_outside(g, v(-1.0, 2.6, 27.0), v(9.0, 0.0, 19.0));
}

/// On a log by the fire of the cabin in the evening: the player, or a friend that the player looks at.
fn sits_by_fire(g: &mut Game, own: bool) {
    // (As in `house/cabin.rs`.)
    let log = &crate::house::Seat { lo: CABIN + v(3.61, LOW, 13.05), hi: CABIN + v(3.99, LOW + 0.4, 14.55), at: CABIN + v(3.9, LOW, 13.8), yaw: -PI * 0.5 };
    at_cabin(g, 19.4, v(5.9, 0.5, 13.8), v(5.9, 0.5, 13.8));
    g.play.lens = None;
    g.play.on = vec![Fitting::FirePit];
    let way = Vec3::new(-log.yaw.sin(), 0.0, -log.yaw.cos());
    look_from(&mut g.play, log.at + way * 1.0, (log.lo + log.hi) * 0.5);
    if own {
        g.play.sitting = Some(*log);
        (g.play.feet, g.play.yaw, g.play.pitch) = (log.at, log.yaw, -0.25);
    } else {
        let body = Body { feet: log.at, yaw: log.yaw, pitch: -0.1, sits: true, tool: Tool::Hands, ..g.play.body() };
        g.play.others = vec![Person { seat: 1, name: "ROBIN".into(), body, holds: None }];
        look_from(&mut g.play, log.at + way * 3.0 + Vec3::new(0.0, 0.0, 1.6), log.at + Vec3::Y * 0.7);
    }
}

/// In the middle of the small game of a remedy.
fn remedied(g: &mut Game, cure: Cure, ail: Ail) {
    nursery(g, Tool::Care, cure as usize);
    let house = crate::house::House::new();
    let id = g.play.pots[4].id;
    (g.play.games, g.play.stock.cures[cure as usize]) = (true, 2);
    if let Some(p) = &mut g.play.pots[4].plant {
        p.sick = Some(crate::ails::Sick { ail, much: 0.8 });
    }
    g.play.begin_treat(id, cure, &house);
    for i in 0..90 {
        let w = Wish { using: true, used: i == 60, turn: Vec2::new((i as f32 * 0.2).sin() * 0.03, 0.006), ..Default::default() };
        if let Some(c) = &mut g.play.chore {
            c.step(&w, &house, 1.0 / 60.0);
        }
    }
}

/// A bed in the yard that is full of weeds.
fn weeds(g: &mut Game) {
    sown(g);
    let first = g.play.pots.iter().position(|p| p.kind == PotKind::Ground).unwrap_or(0);
    g.play.pots.drain(..first);
    for p in &mut g.play.pots {
        if let Some(x) = &mut p.plant {
            (x.species, x.weeds, x.age) = (Species::Tomato, 1.0, 0.8);
        }
    }
    let at = g.play.pots[2].at;
    look_from(&mut g.play, at + v(0.0, LOW - at.y, 1.3), at + Vec3::Y * 0.02);
    g.play.take(Pick { tool: Tool::Hands, kind: None });
}

/// Friends write to each other.
fn chats(g: &mut Game, writes: Option<&str>) {
    together(g, Tool::Water, Pours::Water, false);
    g.coop.state = crate::game::Company::HostingOnline;
    g.coop.chat.clear();
    for (seat, name, text) in [(0, "ANN", "HELLO!"), (1, "ROBIN", "THIS ONE NEEDS WATER"), (0, "ANN", "I HARVEST WHAT IS READY AND THEN WE ORDER SOME MORE OF THE SEEDS, OK?"), (2, "SAM", "WHERE ARE YOU?"), (1, "ROBIN", "IN THE KITCHEN")] {
        g.coop.chat.came(seat, name, text);
    }
    g.coop.chat.writing = writes.map(String::from);
}

/// Five of the last twenty kinds, full grown and beside each other.
fn newest(g: &mut Game, from: usize) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    for (i, species) in Species::ALL[Species::ALL.len() - 20 + from..].iter().take(5).enumerate() {
        let mut pot = g.play.fresh(PotKind::Terracotta, v(1.7 + i as f32 * 0.62, 0.0, 11.3));
        (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.7, 1.0, Some(Plant::new(*species, 1.0, 3)));
        g.play.pots.push(pot);
    }
    look_from(&mut g.play, v(2.94, 0.0, 13.3), v(2.94, 0.45, 11.3));
}

/// The same plants four times, from a fresh one to one that has hardly anything left.
fn browns(g: &mut Game) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    for (row, species) in [Species::Basil, Species::Monstera, Species::Daisy].into_iter().enumerate() {
        for (i, (wet, health)) in [(0.7, 1.0), (0.1, 1.0), (0.02, 0.7), (0.3, 0.12)].into_iter().enumerate() {
            let mut pot = g.play.fresh(PotKind::Terracotta, v(1.8 + i as f32 * 0.75, 0.0, 12.0 - row as f32 * 0.7));
            let mut plant = Plant::new(species, 1.0, 3);
            plant.health = health;
            (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, wet, 0.9, Some(plant));
            g.play.pots.push(pot);
        }
    }
    from_outside(g, v(2.9, 1.5, 14.0), v(2.9, 0.25, 11.4));
}

/// What climbs, along a wall of the living room.
fn climbs(g: &mut Game, age: f32) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.shelves.clear();
    g.play.rebuild();
    for (i, species) in [Species::Ivy, Species::MorningGlory, Species::Jasmine, Species::Clematis, Species::Pothos].into_iter().enumerate() {
        let mut pot = g.play.fresh(PotKind::Terracotta, v(0.7 + i as f32 * 0.85, 0.0, 4.4));
        (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.8, 0.9, Some(Plant::new(species, age, i as u32 + 3)));
        g.play.pots.push(pot);
    }
    g.play.time = 2.0 + 13.0 / 24.0;
    from_outside(g, v(2.4, 1.6, 6.3), v(2.3, 1.0, 4.1));
}

/// Trees that were planted out, from a sapling in its pot to a whole one.
fn orchard(g: &mut Game) {
    has(g, Tool::Hands, 0.0);
    g.play.pots.clear();
    g.play.time = 2.0 + 15.0 / 24.0;
    let trees = [(Species::Cherry, 0.7), (Species::Mango, 1.0), (Species::Magnolia, 1.0), (Species::Fig, 1.0), (Species::Avocado, 1.0), (Species::Apple, 1.0)];
    for (i, (species, age)) in trees.into_iter().enumerate() {
        let mut pot = g.play.fresh(PotKind::Tree, v(3.5 + i as f32 * 1.5, LOW, 18.0 + (i % 2) as f32 * 1.2));
        (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.6, 1.0, Some(Plant::new(species, age, i as u32 + 3)));
        g.play.pots.push(pot);
    }
    let mut pot = g.play.fresh(PotKind::Blue, v(4.5, LOW, 20.6));
    (pot.soil, pot.wet, pot.light, pot.plant) = (1.0, 0.6, 1.0, Some(Plant::new(Species::Cherry, crate::plants::SAPLING, 9)));
    g.play.pots.push(pot);
    from_outside(g, v(3.0, 1.5, 24.0), v(6.6, 0.7, 18.5));
}

/// The deck's floor with the railing's shadow on it, so many hours after nine.
fn sunny(g: &mut Game, later: f32) {
    has(g, Tool::Hands, 0.0);
    g.play.time = 2.0 + (9.0 + later) / 24.0;
    from_outside(g, v(3.2, 1.6, 10.6), v(3.2, 0.0, 12.4));
}
