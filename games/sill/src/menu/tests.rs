//! Going through the menu as a player does.

use super::*;
use crate::{coop::World, files::{MOST_SAVES, Save}, game::Near, testing::home};

#[test]
fn turning_stops_at_the_ends_and_pressing_goes_round() {
    assert_eq!(turn(1.0, 1, 0.1, 0.5, 1.0), 1.0);
    assert_eq!(turn(1.0, 0, 0.1, 0.5, 1.0), 0.5);
    assert!((turn(0.8, -1, 0.1, 0.5, 1.0) - 0.7).abs() < 0.001);
}

/// A game as it is when it was never played, past the intro.
fn game() -> Game {
    let mut g = Game::open(home());
    g.end_film();
    g.sizes = vec![(2560, 1440), (1920, 1080), (1280, 720)];
    g
}

#[test]
fn lists_drop_down_and_are_picked_from() {
    let mut g = game();
    g.page = Page::Graphics;
    for row in g.rows() {
        let Some((all, now)) = g.picks(row) else { assert_eq!(row, Row::Back); continue };
        assert!(all.len() <= MOST_PICKS && now < all.len(), "{row:?}");
        for i in 0..all.len() {
            g.drop = Some((row, i));
            g.pick(i);
            assert_eq!((g.picks(row).map(|p| p.1), g.drop), (Some(i), None), "{row:?} {}", all[i]);
            assert_eq!(row.value(&g), all[i]);
        }
    }
    g.drop = Some((Row::Resolution, 0));
    g.choose_pick(-1);
    assert_eq!(g.drop, Some((Row::Resolution, 2)));
    g.pick(1);
    assert_eq!(g.settings.picture.size, Some((1920, 1080)));
    assert_eq!((g.share_of((2560, 1440)), g.share_of((1280, 720))), (0.75, 1.0));
    g.drop = Some((Row::Resolution, 0));
    g.pick(0);
    assert_eq!(g.settings.picture.size, None);
}

#[test]
fn sliders_go_from_nothing_to_all() {
    let mut g = game();
    for row in [Row::Master, Row::Effects, Row::Nature] {
        for (to, is) in [(-3.0, 0.0), (0.333, 0.33), (7.0, 1.0)] {
            g.slide(row, to);
            assert_eq!(g.slider(row), is);
        }
    }
    assert!(g.slid);
}

#[test]
fn every_page_fits_and_has_a_way_back() {
    let mut g = game();
    g.begun = true;
    g.saves = (1..=MOST_SAVES).map(|slot| Save { slot, holds: Some((3, 1)) }).collect();
    g.coop.found = vec![Near { name: "A".into(), people: 1, address: "x".into() }; 9];
    for state in [Company::Alone, Company::HostingOnline, Company::HostingLocal, Company::Joining, Company::Visiting] {
        g.coop.state = state;
        for page in [Page::Main, Page::Files(Why::New), Page::Files(Why::Save), Page::Files(Why::Load), Page::Coop, Page::Graphics, Page::Sound, Page::Controls, Page::Pad] {
            g.page = page;
            let rows = g.rows();
            assert!(if page.pictured() { rows.len() <= crate::board::MOST_LABELS } else { rows.len() <= MOST_ROWS.min(COLUMN) }, "{page:?}");
            assert_eq!(*rows.last().expect("one"), if page == Page::Main { Row::Exit } else { Row::Back });
            assert!(rows.iter().all(|r| !r.title(&g).is_empty()), "{page:?} {rows:?}");
        }
    }
}

#[test]
fn a_visit_leaves_the_own_house_alone() {
    let mut g = game();
    let home = home();
    (g.begun, g.play.time) = (true, 7.5);
    let world = World { ack: 0, time: 3.25, speed: 0, lamps: Vec::new(), harvests: 2, pots: Vec::new(), people: Vec::new(), parcels: Vec::new(), shelves: Vec::new(), stock: crate::stock::Stock::starter() };
    g.visit(1, world, home);
    assert!(!g.paused && g.play.time == 3.25 && g.play.pots.is_empty());
    g.go_home(Page::Coop);
    assert!(g.paused && g.play.time == 7.5 && g.play.pots.len() == 3 && g.page == Page::Coop);
}

#[test]
fn a_new_game_goes_where_it_is_told_to() {
    let home = home();
    let mut g = game();
    assert!(!g.begun && g.saves.is_empty());
    // The first one asks nothing.
    g.press(Row::New, 0, home);
    assert!(g.begun && !g.paused && g.settings.slot == 1);
    g.play.time = 9.5;
    g.pause();
    // The second one asks, and goes to a file of its own.
    g.press(Row::New, 0, home);
    assert_eq!((g.page, g.rows()), (Page::Files(Why::New), vec![Row::NewFile, Row::File(1), Row::Back]));
    assert_eq!(Row::File(1).value(&g), "DAY 9, 2 PLANTS");
    g.press(Row::NewFile, 0, home);
    assert_eq!((g.settings.slot, g.play.time as u32, g.saves.len()), (2, 1, 2));
    // Or over the first, but not without asking twice.
    g.play.time = 4.5;
    g.pause();
    g.press(Row::New, 0, home);
    g.row = 1;
    g.press(Row::File(1), 0, home);
    assert!(g.sure && g.paused && Row::File(1).title(&g).starts_with("SURE"));
    assert_eq!(files::load(1, home).expect("still there").time, 9.5);
    g.press(Row::File(1), 0, home);
    assert!(!g.paused && g.settings.slot == 1);
    assert_eq!((files::load(1, home).expect("new").time as u32, files::load(2, home).expect("kept").time), (1, 4.5));
}

#[test]
fn games_are_saved_and_loaded_by_file() {
    let home = home();
    let mut g = game();
    g.press(Row::New, 0, home);
    g.play.time = 6.5;
    g.pause();
    // Into the same file at once, and into another.
    g.press(Row::Open(Page::Files(Why::Save)), 0, home);
    assert_eq!(g.rows()[g.row], Row::File(1));
    g.press(Row::File(1), 0, home);
    assert_eq!((g.page, g.said.as_str()), (Page::Main, "SAVED IN SAVE 1"));
    g.press(Row::Open(Page::Files(Why::Save)), 0, home);
    g.press(Row::NewFile, 0, home);
    g.play.time = 8.5;
    assert_eq!(g.settings.slot, 2);
    g.pause();
    g.press(Row::Open(Page::Files(Why::Load)), 0, home);
    g.press(Row::File(1), 0, home);
    assert_eq!((g.play.time, g.settings.slot, g.paused), (6.5, 1, false));
    // Started again, it goes on with the last one played; a broken file is not taken for none.
    assert!(files::write(&files::file_of(3), "what is this"));
    g.press(Row::Open(Page::Files(Why::Load)), 0, home);
    g.press(Row::File(3), 0, home);
    assert!(g.said.contains("CANNOT") && g.play.time == 6.5 && g.free_slot() == Some(4));
    let mut again = Game::open(home);
    again.end_film();
    assert_eq!((again.play.time, again.settings.slot, again.saves.len()), (6.5, 1, 3));
}

#[test]
fn the_tutorial_leaves_the_own_house_alone() {
    let home = home();
    let mut g = game();
    g.press(Row::New, 0, home);
    g.play.time = 5.5;
    g.pause();
    g.press(Row::Lesson, 0, home);
    assert!(!g.paused && g.play.pots.is_empty());
    g.play.time = 2.5;
    g.pause();
    let rows = g.rows();
    assert!(rows.contains(&Row::SkipStep) && !rows.contains(&Row::New) && !rows.contains(&Row::Open(Page::Coop)));
    assert!(!rows.contains(&Row::Open(Page::Files(Why::Save))));
    assert_eq!(files::load(1, home).expect("it").time, 5.5);
    g.press(Row::EndLesson, 0, home);
    assert!(g.lesson.is_none() && g.paused && g.play.time == 5.5 && g.play.pots.len() == 3);
    assert!(g.press(Row::Exit, 0, home));
}
