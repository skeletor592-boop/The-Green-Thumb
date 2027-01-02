//! Going through the menu as a player does.

use super::*;
use oz_input::nav::UiNav;
use crate::{asks::Target, coop::World, files::{MOST_SAVES, Save}, game::Near, testing::{game, home}};

#[test]
fn turning_stops_at_the_ends_and_pressing_goes_round() {
    assert_eq!(turn(1.0, 1, 0.1, 0.5, 1.0), 1.0);
    assert_eq!(turn(1.0, 0, 0.1, 0.5, 1.0), 0.5);
    assert!((turn(0.8, -1, 0.1, 0.5, 1.0) - 0.7).abs() < 0.001);
}

#[test]
fn lists_drop_down_and_are_picked_from() {
    let mut g = game();
    g.songs = vec!["FIRST".into(), "SECOND".into()];
    g.page = Page::Sound;
    let mut others = g.rows();
    g.page = Page::Interface;
    others.extend(g.rows());
    g.page = Page::Graphics;
    for row in g.rows().into_iter().chain(others) {
        let Some((all, now)) = g.picks(row) else { assert!(row == Row::Back || row.slides()); continue };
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
    for row in [Row::Master, Row::Effects, Row::Nature, Row::Music] {
        for (to, is) in [(-3.0, 0.0), (0.333, 0.33), (7.0, 1.0)] {
            g.slide(row, to);
            assert_eq!(g.slider(row), is);
        }
    }
    assert!(g.slid);
    // The two that do not begin at nothing, by the pointer and by keys.
    for (row, all) in [(Row::View, crate::settings::VIEW), (Row::UiSize, crate::settings::UI_SIZE)] {
        let now = |g: &Game| if row == Row::View { g.settings.picture.view } else { g.settings.ui_size };
        g.slide(row, -1.0);
        assert_eq!((now(&g), g.slider(row)), (all[0], 0.0));
        let mut steps = 0;
        while g.slider(row) < 1.0 {
            let was = now(&g);
            g.press(row, 1, home());
            assert!(now(&g) > was);
            steps += 1;
        }
        assert!(now(&g) == all[1] && steps < 15);
    }
    assert_eq!((Row::View.value(&g), Row::UiSize.value(&g)), ("110".into(), "130%".into()));
    // What fills the screen does not outgrow it.
    let (drawn_for, higher) = (Vec2::new(1280.0, 720.0), Vec2::new(1280.0, 800.0));
    assert_eq!(g.ui_size(drawn_for), 1.3);
    g.page = Page::Controls;
    assert_eq!(g.ui_size(drawn_for), 1.0);
    g.leave_stage();
    g.paused = false;
    assert_eq!(g.ui_size(drawn_for), 1.3);
    // A book is as large as there is room for it, and never smaller than it was drawn.
    g.book = Some(Reading::open(Book::Guide));
    assert!(g.ui_size(drawn_for) > 1.05 && g.ui_size(higher) > g.ui_size(drawn_for) && g.ui_size(higher) < 1.3);
    g.settings.ui_size = 0.8;
    assert_eq!(g.ui_size(drawn_for), 0.8);
}

#[test]
fn every_page_fits_and_has_a_way_back() {
    let mut g = game();
    g.begun = true;
    g.saves = (1..=MOST_SAVES).map(|slot| Save { slot, name: "W".repeat(files::MOST_LETTERS), holds: Some((3, 1)), mode: Mode::Creative }).collect();
    g.coop.found = vec![Near { name: "A".into(), people: 1, address: "x".into() }; 9];
    for state in [Company::Alone, Company::HostingOnline, Company::HostingLocal, Company::Joining, Company::Visiting] {
        g.coop.state = state;
        for page in [Page::Main, Page::Files(Why::New), Page::Files(Why::Save), Page::Files(Why::Load), Page::Names(Why::Load), Page::Coop, Page::Stats, Page::Graphics, Page::Sound, Page::Interface, Page::Controls, Page::Pad] {
            g.page = page;
            let rows = g.rows();
            assert!(if page.pictured() { rows.len() <= crate::board::MOST_LABELS } else { rows.len() <= MOST_ROWS }, "{page:?}");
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
    let world = World { sky: 0, desk: Default::default(), number: 0, ack: 0, time: 3.25, speed: 0, lamps: Vec::new(), on: Vec::new(), mode: Mode::Story, tale: (8, 0), bought: Default::default(), water: Default::default(), harvests: 2, pots: Vec::new(), people: Vec::new(), night: None, moved: Default::default(), parcels: Vec::new(), shelves: Vec::new(), stock: crate::stock::Stock::starter() };
    g.visit(1, world, home);
    // (What their friend has read long ago is no news.)
    assert!(g.play.tale.step == 8 && !g.play.tale.unread);
    assert!(!g.paused && g.play.time == 3.25 && g.play.pots.is_empty());
    g.go_home(home);
    assert!(g.paused && g.title.is_some() && g.page == Page::Coop);
    g.press(Row::Continue, 0, home);
    assert!(!g.paused && g.play.time == 7.5 && g.play.pots.len() == 3);
}

#[test]
fn a_new_game_goes_where_it_is_told_to() {
    let home = home();
    let mut g = game();
    assert!(!g.begun && g.saves.is_empty());
    // The first one asks nothing.
    g.press(Row::New, 0, home);
    g.press(Row::Begin(Mode::Free), 0, home);
    assert!(g.begun && !g.paused && g.settings.slot == 1);
    g.play.time = 9.5;
    g.pause();
    // The second one asks, and goes to a file of its own.
    g.press(Row::New, 0, home);
    g.press(Row::Begin(Mode::Free), 0, home);
    assert_eq!((g.page, g.rows()), (Page::Files(Why::New), vec![Row::NewFile, Row::File(1), Row::Back]));
    assert_eq!(Row::File(1).value(&g), "FREE PLAY  DAY 9       2 PLANTS");
    g.press(Row::NewFile, 0, home);
    g.typed(home);
    assert_eq!((g.settings.slot, g.play.time as u32, g.saves.len()), (2, 1, 2));
    // Or over the first, but not without being asked about.
    g.play.time = 4.5;
    g.pause();
    g.press(Row::New, 0, home);
    g.press(Row::Begin(Mode::Free), 0, home);
    g.row = 1;
    g.press(Row::File(1), 0, home);
    assert!(g.paused && g.asks.as_ref().is_some_and(|a| a.title == "REPLACE SAVE 1?"));
    assert_eq!(files::load(1, home).expect("still there").time, 9.5);
    let Some(Target::Save(1, why)) = g.answer(&UiNav { accept: true, ..default() }) else { panic!("it was to go") };
    g.take_file(1, why, home);
    assert!(!g.paused && g.settings.slot == 1);
    assert_eq!((files::load(1, home).expect("new").time as u32, files::load(2, home).expect("kept").time), (1, 4.5));
}

#[test]
fn games_are_saved_and_loaded_by_file() {
    let home = home();
    let mut g = game();
    g.press(Row::New, 0, home);
    g.press(Row::Begin(Mode::Free), 0, home);
    g.play.time = 6.5;
    g.pause();
    // Into the same file at once, and into another.
    g.press(Row::Open(Page::Files(Why::Save)), 0, home);
    assert_eq!(g.rows()[g.row], Row::File(1));
    g.press(Row::File(1), 0, home);
    assert_eq!((g.page, g.said.as_str()), (Page::Main, "SAVED IN SAVE 1"));
    g.press(Row::Open(Page::Files(Why::Save)), 0, home);
    g.press(Row::NewFile, 0, home);
    g.typed(home);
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
    again.leave_stage();
    assert_eq!((again.play.time, again.settings.slot, again.saves.len()), (6.5, 1, 3));
}

#[test]
fn the_tutorial_leaves_the_own_house_alone() {
    let home = home();
    let mut g = game();
    g.press(Row::New, 0, home);
    g.press(Row::Begin(Mode::Free), 0, home);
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
    assert!(g.lesson.is_none() && g.paused && g.title.is_some() && g.own().time == 5.5 && g.own().pots.len() == 3);
    assert!(g.press(Row::Exit, 0, home));
}

#[test]
fn save_files_have_names() {
    let home = home();
    let mut g = game();
    g.press(Row::New, 0, home);
    g.press(Row::Begin(Mode::Free), 0, home);
    g.pause();
    // A new one is asked for its name before it is made.
    g.press(Row::Open(Page::Files(Why::Save)), 0, home);
    g.press(Row::NewFile, 0, home);
    assert_eq!((g.typing, g.saves.len(), g.room_for_text()), (Some(Row::NewFile), 1, files::MOST_LETTERS));
    g.text = "ROSE HOUSE".into();
    g.typed(home);
    assert_eq!((g.said.as_str(), g.play.name.as_str(), g.settings.slot), ("SAVED IN ROSE HOUSE", "ROSE HOUSE", 2));
    // Others are named without being played, and nothing else of them changes.
    g.press(Row::Open(Page::Files(Why::Load)), 0, home);
    g.press(Row::Open(Page::Names(Why::Load)), 0, home);
    let before = files::load(1, home).expect("it").save();
    g.press(Row::File(1), 0, home);
    g.text = " first = one, two and three ".into();
    g.typed(home);
    assert_eq!(Row::File(1).title(&g), "FIRST = ONE, TWO");
    let after = files::load(1, home).expect("still there");
    assert_eq!(after.save().replace("name=FIRST = ONE, TWO\n", ""), before);
    // The one that is played too, and it can lose its name again.
    g.press(Row::File(2), 0, home);
    assert_eq!(g.text, "ROSE HOUSE");
    g.text.clear();
    g.typed(home);
    assert_eq!(Row::File(2).title(&g), "SAVE 2 (NOW)");
    g.back();
    assert_eq!(g.page, Page::Files(Why::Load));
    assert_eq!(g.rows()[g.row], Row::Open(Page::Names(Why::Load)));
    // Another game brings its own name, and a new one has none unless it is given one.
    g.press(Row::File(1), 0, home);
    assert_eq!(g.play.name, "FIRST = ONE, TWO");
    g.pause();
    g.press(Row::New, 0, home);
    g.press(Row::Begin(Mode::Free), 0, home);
    g.press(Row::NewFile, 0, home);
    g.text = "THIRD".into();
    g.typed(home);
    assert!(!g.paused && g.play.name == "THIRD" && files::load(3, home).is_some_and(|p| p.name == "THIRD"));
    assert_eq!(files::load(1, home).expect("kept").name, "FIRST = ONE, TWO");
    // Files can be thrown away, when one has said so twice, and not the one that is played.
    g.pause();
    g.press(Row::Open(Page::Files(Why::Load)), 0, home);
    g.press(Row::Open(Page::Delete(Why::Load)), 0, home);
    g.press(Row::File(3), 0, home);
    assert!(g.asks.is_none() && g.said.contains("PLAYING"));
    g.press(Row::File(1), 0, home);
    assert!(g.asks.as_ref().is_some_and(|a| a.chosen == crate::asks::Button::No), "a slip of the thumb loses nothing");
    g.asks = None;
    g.delete_file(1, home);
    assert!(g.said.contains("DELETED") && files::load(1, home).is_none() && g.saves.iter().all(|s| s.slot != 1) && g.saves.len() == 2);
    g.back();
    assert_eq!((g.page, g.rows()[g.row]), (Page::Files(Why::Load), Row::Open(Page::Delete(Why::Load))));
}

#[test]
fn a_copied_code_is_joined_with() {
    let mut g = game();
    g.join_pasted(None);
    assert!(g.coop.ask.is_none() && g.coop.says.contains("NOTHING"));
    g.join_pasted(Some("  k7q-4mz ".into()));
    assert_eq!(g.coop.ask, Some(Ask::Join("K7Q-4MZ".into())));
}

#[test]
fn whoever_leaves_a_game_is_asked_where_to() {
    let home = home();
    let mut g = Game::open(home);
    g.end_film(home);
    // The main menu, before anything was played.
    assert!(g.title.is_some() && g.paused && !g.rows().contains(&Row::Continue));
    g.back();
    assert!(g.paused, "there is nothing to go back to");
    g.press(Row::New, 0, home);
    g.press(Row::Begin(Mode::Free), 0, home);
    assert!(g.title.is_none() && !g.paused && g.play.pots.len() == 3);
    g.play.time = 6.25;
    g.pause();
    // Not at once: there are two ways to go, and one to stay.
    let ask = |g: &mut Game| {
        assert!(!g.press(Row::Exit, 0, home) && g.asks.as_ref().is_some_and(|a| a.buttons().len() == 3));
    };
    let right = UiNav { right: true, ..default() };
    let accept = UiNav { accept: true, ..default() };
    ask(&mut g);
    assert_eq!(g.answer(&accept), Some(Target::Leave));
    assert!(g.may_leave());
    ask(&mut g);
    assert_eq!((g.answer(&right), g.answer(&right), g.answer(&right), g.answer(&accept)), (None, None, None, None));
    assert!(g.asks.is_none() && g.title.is_none());
    ask(&mut g);
    g.answer(&right);
    assert_eq!(g.answer(&accept), Some(Target::Title));
    g.go_to_title(home);
    assert!(g.title.is_some() && g.paused && files::load(1, home).is_some_and(|p| p.time == 6.25));
    // What is done there is done to the own house, and it is still there.
    g.play.time = 1.0;
    assert!(g.save() && files::load(1, home).is_some_and(|p| p.time == 6.25));
    assert!(g.rename(1, "ROSES", home));
    g.press(Row::Continue, 0, home);
    assert!(g.title.is_none() && !g.paused && g.play.time == 6.25 && g.play.name == "ROSES");
    // With friends in the house, they are parted from first.
    g.coop.state = Company::HostingLocal;
    g.go_to_title(home);
    assert!(g.title.is_none() && g.leaving && g.coop.ask == Some(Ask::Part));
}

#[test]
fn a_device_for_sound_can_be_chosen_and_stays_chosen_while_it_is_unplugged() {
    let mut g = Game::open(home());
    assert_eq!(Row::Speaker.value(&g), "SYSTEM DEFAULT");
    g.speakers = vec!["Speakers (Realtek(R) Audio)".into(), "Headset Ü".into()];
    let (all, now) = g.picks(Row::Speaker).expect("a list");
    assert!(all.len() == 3 && now == 0 && all.iter().all(|x| x.len() <= 22 && x.is_ascii()), "{all:?}");
    g.drop = Some((Row::Speaker, 2));
    g.pick(2);
    assert_eq!(g.shared.speaker, "Headset Ü");
    g.speakers.clear();
    assert_eq!(g.picks(Row::Speaker).map(|p| (p.0.len(), p.1)), Some((2, 1)));
    g.speakers = (0..40).map(|i| format!("DEVICE {i}")).collect();
    assert!(g.picks(Row::Speaker).is_some_and(|p| p.0.len() == MOST_PICKS && p.1 == 1));
}

/// Every part of the figure can be changed with the keys alone, both ways, and by pressing.
#[test]
fn one_dresses_as_one_likes() {
    let (mut g, home) = (game(), home());
    g.page = Page::Character;
    assert!(g.rows().len() <= MOST_ROWS);
    for part in Worn::ALL {
        let was = g.settings.outfit;
        g.press(Row::Wear(part), 1, home);
        assert_ne!(g.settings.outfit, was, "{part:?}");
        g.press(Row::Wear(part), -1, home);
        assert_eq!(g.settings.outfit, was);
        g.press(Row::Wear(part), 0, home);
        assert!(g.settings.outfit == was.turned(part, 1) && Row::Wear(part).value(&g).contains(&g.settings.outfit.says(part)));
    }
    g.back();
    assert!(g.page == Page::Main && g.rows()[g.row] == Row::Open(Page::Character));
}

/// Every monitor is in the list by its place and size, and the one that was chosen is known again.
#[test]
fn a_monitor_can_be_chosen() {
    use crate::settings::Screen;
    let mut g = game();
    g.page = Page::Graphics;
    let screen = |id: &str, size, main| Screen { id: id.into(), size, main };
    g.screens = vec![screen("LEFT", (1920, 1080), false), screen("MIDDLE", (2560, 1440), true)];
    assert_eq!(g.picks(Row::Monitor), Some((vec!["AUTOMATIC".into(), "1: 1920 X 1080".into(), "2: 2560 X 1440 (MAIN)".into()], 0)));
    g.drop = Some((Row::Monitor, 1));
    g.pick(1);
    assert!(g.settings.picture.monitor == "LEFT" && g.picks(Row::Monitor).is_some_and(|p| p.1 == 1));
    // It was unplugged: the game is shown wherever there is a place, and remembers it.
    g.screens.remove(0);
    assert!(g.settings.picture.monitor == "LEFT" && g.picks(Row::Monitor).is_some_and(|p| p.1 == 0));
    g.drop = Some((Row::Monitor, 0));
    g.pick(0);
    assert!(g.settings.picture.monitor.is_empty());
}
