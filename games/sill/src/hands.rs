//! Keyboard, mouse and controller, made into wishes. Everything can be done with either.

use crate::{asks::Target, bar::BOXES, books::{Book, Reading, SHOWN}, bag::{Bag, Outcome, Press}, chat::{self, Chat}, face::Pressed, game::{Click, Game, Home}, keys::Do, menu::Row, plants::Species, play::{Heard, Tool, Wish}, search::{MOST_LETTERS, Search}, settings::{Screen, sizes_for}, stock::Item};
use bevy::{
    input::{keyboard::{Key, KeyboardInput}, mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll}},
    prelude::*,
    window::{CursorGrabMode, CursorOptions, Monitor, PresentMode, PrimaryMonitor, PrimaryWindow, WindowMode},
};
use oz_engine::clipboard;
use oz_input::{actions::Hands, bind::{Bind, KEYS}, device::{keyboard_touched, pad_touched}, nav::{Repeater, UiNav}, pad::{BUTTONS, Family}, stick::deadzone};
use oz_shell::Leave;

/// Radians for each point the mouse moves.
const MOUSE: f32 = 0.0021;
/// Radians a second at a stick's full push.
const STICK: Vec2 = Vec2::new(2.9, 2.0);
const DEAD: f32 = 0.14;

/// The directions that are held in a menu.
#[derive(Default)]
pub struct Ways {
    again: Repeater,
    /// Somebody was still walking as it opened. What they hold for that does not count until they let go.
    walked: bool,
    /// Letters go into a field.
    types: bool,
}

/// What was pressed to get about in a menu, a book or the box that asks. These keys are always the same,
/// so that nobody can lock themselves out of the page that changes the others. Held directions repeat.
fn steer(keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, pads: &[&Gamepad], ways: &mut Ways, dt: f32) -> UiNav {
    // While something is typed, letters are letters, and only these steer.
    const NEVER_TYPED: [KeyCode; 5] = [KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::Enter];
    let counts = |k: &KeyCode| !ways.types || NEVER_TYPED.contains(k);
    let key = |k: &[KeyCode]| k.iter().any(|k| counts(k) && keys.pressed(*k));
    let pad = |b: GamepadButton| pads.iter().any(|g| g.pressed(b));
    let new = |k: &[KeyCode], b: GamepadButton| k.iter().any(|k| counts(k) && keys.just_pressed(*k)) || pads.iter().any(|g| g.just_pressed(b));
    let held = [
        key(&[KeyCode::ArrowUp, KeyCode::KeyW]) || pad(GamepadButton::DPadUp),
        key(&[KeyCode::ArrowDown, KeyCode::KeyS]) || pad(GamepadButton::DPadDown),
        key(&[KeyCode::ArrowLeft, KeyCode::KeyA]) || pad(GamepadButton::DPadLeft),
        key(&[KeyCode::ArrowRight, KeyCode::KeyD]) || pad(GamepadButton::DPadRight),
    ];
    let stick = pads.iter().map(|g| g.left_stick()).find(|s| s.length() > DEAD).unwrap_or(Vec2::ZERO);
    let mut nav = UiNav {
        accept: new(&[KeyCode::Enter, KeyCode::Space], GamepadButton::South),
        back: new(&[KeyCode::Backspace], GamepadButton::East),
        alt: mouse.just_pressed(MouseButton::Right),
        tab_prev: new(&[KeyCode::KeyQ], GamepadButton::LeftTrigger),
        tab_next: new(&[KeyCode::KeyE], GamepadButton::RightTrigger),
        ..default()
    };
    ways.walked &= held.contains(&true) || stick != Vec2::ZERO;
    if !ways.walked && let Some(way) = ways.again.step(held, stick, dt) {
        nav.press(way);
    }
    nav
}

pub fn read(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    pads: Query<(&Gamepad, Option<&Name>)>,
    mut game: ResMut<Game>,
    mut held: Local<bool>,
    mut let_go: Local<bool>,
    mut again: Local<Ways>,
    mut typed: MessageReader<KeyboardInput>,
    home: Res<Home>,
) {
    let fresh = letters(&mut typed);
    if let Some((pad, name)) = pads.iter().find(|(g, _)| pad_touched(g)) {
        (game.pad, game.family) = (true, Family::of(pad, name.map(|n| n.as_str())));
    } else if keyboard_touched(&keys, &mouse, motion.delta) {
        game.pad = false;
    }
    let all: Vec<&Gamepad> = pads.iter().map(|(g, _)| g).collect();
    let hands = Hands { keys: Some((&keys, &mouse)), pads: &all };
    let s = &game.settings.clone();
    let hit = |what: Do| s.binds.just_pressed(what, hands);
    let down = |what: Do| s.binds.pressed(what, hands);
    let one = |yes: bool, no: bool| yes as i32 - no as i32;

    let mut w = Wish { turn: motion.delta * MOUSE * s.look_speed, ..default() };
    w.walk = Vec2::new(s.binds.axis(Do::Left, Do::Right, hands), s.binds.axis(Do::Back, Do::Forward, hands));
    for g in &all {
        w.walk += deadzone(g.left_stick(), DEAD);
        let look = deadzone(g.right_stick(), DEAD);
        // Slow for a small push, for aiming; fast for a large one.
        w.turn += look * look.length() * STICK * Vec2::new(1.0, -1.0) * s.look_speed * time.delta_secs();
    }
    if s.upside {
        w.turn.y = -w.turn.y;
    }
    w.walk = w.walk.clamp_length_max(1.0);
    (w.hurry, w.crouch, w.using) = (down(Do::Hurry), down(Do::Crouch), down(Do::Use));
    w.used = w.using && !*held;
    w.jump = hit(Do::Jump);
    *held = w.using;
    w.to_box = (0..BOXES).find(|i| hit(Do::Box(*i as u8)));
    let wheel = scroll.delta.y;
    w.kind_by = one(wheel < 0.0 || hit(Do::NextKind), wheel > 0.0 || hit(Do::LastKind));
    (w.harvest, w.remove, w.undo) = (hit(Do::Harvest), hit(Do::Remove), hit(Do::Undo));
    (w.lamp, w.faster) = (hit(Do::Lamp), hit(Do::Faster));
    w.rotate = hit(Do::Rotate) && game.play.places();
    // One button of a controller is for both.
    w.remove &= !w.rotate;
    // What was pressed to take something is let go of before it does anything else.
    *let_go &= w.using;
    if *let_go {
        (w.using, w.used) = (false, false);
    }
    let pushed = |b: GamepadButton| all.iter().any(|g| g.just_pressed(b));
    let guide = hit(Do::Guide);
    let notices = hit(Do::Notices);
    if game.coop.chat.writing.is_some() && !game.paused {
        // What is written to friends has all the letters to itself.
        writes(&mut game.coop.chat, &fresh, &keys, pushed);
        (game.wish, *let_go) = (Wish::default(), true);
        return;
    }
    if game.book.is_some() && !game.paused {
        // A book has all the keys to itself, and always the same.
        let mut nav = UiNav::default();
        let ready = game.reads().is_some();
        if let Some(book) = &mut game.book {
            let (was, types) = (book.search.clone(), book.search.typing);
            if ready {
                nav = search(&mut book.search, &fresh, &keys, &mouse, &all, &mut again, time.delta_secs());
            } else {
                nav = steer(&keys, &mouse, &all, &mut again, time.delta_secs());
            }
            book.looked_for(&was.find);
            if types {
                // Whoever is done typing has not yet said what is to be bought.
                nav.accept = false;
            } else {
                nav.back |= guide && book.book == Book::Guide || notices && book.book == Book::Notices;
                if keys.just_pressed(KeyCode::KeyR) || pushed(GamepadButton::West) {
                    game.click = Some(Click::Sort(None));
                }
            }
        }
        // The wheel scrolls a list that is longer than the page, and goes along a short one.
        let Game { book, play, cart, .. } = &mut *game;
        if let Some(book) = book.as_mut().filter(|_| wheel != 0.0 && ready) {
            const LINES: i32 = 2;
            let many = book.lines(play, cart).len();
            if many > SHOWN {
                book.scroll(if wheel < 0.0 { LINES } else { -LINES }, many);
            } else {
                (nav.up, nav.down) = (nav.up || wheel > 0.0, nav.down || wheel < 0.0);
            }
        }
        (game.nav, game.wish, *let_go) = (nav, Wish::default(), true);
        return;
    }
    if game.asks.is_some() && !game.paused {
        // So does the box that asks.
        let nav = steer(&keys, &mouse, &all, &mut again, time.delta_secs());
        (game.wish, *let_go) = (Wish { remove: game.answer(&nav).is_some(), ..default() }, true);
        return;
    }
    if game.play.chore.is_some() && !game.paused {
        // A small game is played with what one walks, looks and works with, and with the arrows; and it is
        // left with what goes back everywhere.
        let arrows = |k: KeyCode, b: GamepadButton| (keys.pressed(k) || all.iter().any(|g| g.pressed(b))) as i32 as f32;
        w.walk += Vec2::new(arrows(KeyCode::ArrowRight, GamepadButton::DPadRight) - arrows(KeyCode::ArrowLeft, GamepadButton::DPadLeft), arrows(KeyCode::ArrowUp, GamepadButton::DPadUp) - arrows(KeyCode::ArrowDown, GamepadButton::DPadDown));
        game.wish = Wish {
            walk: w.walk.clamp_length_max(1.0),
            turn: w.turn,
            used: w.used || !*let_go && (keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) || pushed(GamepadButton::South)),
            using: w.using || !*let_go && (keys.any_pressed([KeyCode::Enter, KeyCode::Space]) || all.iter().any(|g| g.pressed(GamepadButton::South))),
            remove: mouse.just_pressed(MouseButton::Right) || keys.just_pressed(KeyCode::Backspace) || pushed(GamepadButton::East),
            ..default()
        };
        return;
    }
    if let Some(mut bag) = game.bag.clone().filter(|_| !game.paused) {
        // And the bag.
        let was = bag.clone();
        let types = bag.search.typing;
        let nav = search(&mut bag.search, &fresh, &keys, &mouse, &all, &mut again, time.delta_secs());
        bag.looked_for(&was.search.find);
        if types && !keys.get_just_pressed().any(|k| (KeyCode::Digit0..=KeyCode::Digit9).contains(k)) {
            w.to_box = None;
        }
        let mut wish = Wish::default();
        let mut outcome = bag.turn(&nav, &game.play);
        if wheel != 0.0 {
            bag.scroll(if wheel < 0.0 { 1 } else { -1 }, &game.play);
        }
        match game.pressed.take() {
            Some(Press::Tab(i)) => bag.go(i),
            Some(Press::Sort(by)) => bag.sort_by(Some(by)),
            Some(Press::Search) => bag.search.typing = true,
            Some(Press::Filter) => bag.open_filter(),
            Some(Press::Value(of, value)) => bag.sift(|s| s.press(of, value)),
            Some(Press::Clear) => bag.sift(|s| *s = Default::default()),
            Some(Press::Thing(i)) if i < bag.things(&game.play).len() => {
                bag.choose(i);
                outcome = Outcome::Takes(bag.pick(&game.play));
            }
            Some(Press::Thing(_)) | None => {}
        }
        if !types && (keys.just_pressed(KeyCode::KeyR) || pushed(GamepadButton::LeftTrigger2)) {
            bag.sort_by(None);
        }
        if !types && (keys.just_pressed(KeyCode::KeyX) || pushed(GamepadButton::RightTrigger2)) {
            bag.open_filter();
        }
        game.bag_left = Some(bag.clone());
        // The key that opened it closes it too, unless it is one that turns to another page.
        if hit(Do::Choose) && !nav.tab_prev && !nav.tab_next && !nav.alt && !types {
            outcome = Outcome::Closes;
        }
        // Straight into a box: the one whose key it is, or with a controller the one that was chosen. It
        // stays open, for the next one.
        if let Some(to) = w.to_box.or((game.pad && !types && hit(Do::Harvest)).then_some(game.play.bar.at)) {
            wish.keep = bag.held(&game.play).map(|_| (to, bag.pick(&game.play)));
        } else if let Outcome::Takes(pick) = outcome {
            wish.pick = Some(pick);
        }
        if (bag.at, bag.tab, bag.top, bag.search.typing, bag.sort, bag.sieve, bag.sifts) != (was.at, was.tab, was.top, was.search.typing, was.sort, was.sieve, was.sifts) {
            game.play.heard_from_afar.push(Heard::Choose);
        }
        game.bag = (outcome == Outcome::Stays).then(|| bag.clone());
        if guide && !types && !nav.tab_next && !nav.tab_prev {
            // What the encyclopedia knows of the seeds that are chosen.
            game.bag = None;
            game.book = Some(if let Some(Item::Seeds(s)) = bag.held(&game.play) { Reading::about(s) } else { Reading::open(Book::Guide) });
        }
        (game.wish, *let_go) = (wish, true);
        return;
    }
    game.pressed = None;
    again.walked = true;
    if game.play.asleep() {
        // Nothing is opened in the dark. Any key will do to get up, but for those that belong to the system.
        const NOT: [KeyCode; 6] = [KeyCode::AltLeft, KeyCode::AltRight, KeyCode::SuperLeft, KeyCode::SuperRight, KeyCode::PrintScreen, KeyCode::Escape];
        let up = keys.get_just_pressed().any(|k| !NOT.contains(k)) || mouse.get_just_pressed().next().is_some() || all.iter().any(|g| g.get_just_pressed().any(|b| *b != GamepadButton::Start));
        game.wish = Wish { used: up, ..default() };
        return;
    }
    if guide && !game.paused && game.film.is_none() {
        // At the plant that is looked at, or whose seeds are in the hand.
        let p = &game.play;
        let about = p.aimed().and_then(|x| x.plant.as_ref()).map(|x| x.species).or((p.tool == Tool::Seeds).then(|| Species::ALL[p.seed_kind]));
        (game.book, game.bag) = (Some(about.map_or(Reading::open(Book::Guide), Reading::about)), None);
        (game.wish, *let_go) = (Wish::default(), true);
        return;
    }
    if notices && !game.paused && game.film.is_none() {
        game.read_notices();
        (game.wish, *let_go) = (Wish::default(), true);
        return;
    }
    if hit(Do::Chat) && game.coop.together() && game.hands_free() && game.film.is_none() {
        game.coop.chat.open();
        game.play.heard_from_afar.push(Heard::Choose);
        (game.wish, *let_go) = (Wish::default(), true);
        return;
    }
    if hit(Do::Ping) && game.coop.together() && game.hands_free() && game.film.is_none() {
        game.points(&home.house);
    }
    if hit(Do::Snap) && game.hands_free() && game.film.is_none() {
        let on = !game.settings.snap;
        game.settings.snap = on;
        game.play.heard_from_afar.push(Heard::Choose);
        game.play.tell(if on { "SNAPPING ON: POTS AND SHELVES LINE UP" } else { "SNAPPING OFF: PUT THINGS ANYWHERE" });
        game.keep_settings();
    }
    if w.remove && game.hands_free() && game.film.is_none() && !game.play.has_dug() {
        w.remove = game.ask_to_remove();
        if !w.remove {
            (game.wish, *let_go) = (Wish::default(), true);
            return;
        }
    }
    w.snap = game.settings.snap;
    if hit(Do::Choose) && !game.paused && game.film.is_none() {
        if game.play.carried.is_some() {
            let first = if game.play.has_dug() { "PLANT IT FIRST, OR PUT IT BACK" } else { "PUT THE POT DOWN FIRST" };
            game.play.tell(first);
        } else {
            game.bag = Some(Bag::open(&game.play, game.bag_left.as_ref()));
            game.play.heard_from_afar.push(Heard::Choose);
            w = Wish::default();
        }
    }
    game.wish = w;
}

/// Waits for the new key or button of an action.
fn listen(game: &mut Game, what: Do, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, pads: &Query<&Gamepad>) {
    let button = pads.iter().flat_map(|g| g.get_just_pressed()).copied().next();
    // Escape and Start open the menu, and nothing else.
    if keys.just_pressed(KeyCode::Escape) || button == Some(GamepadButton::Start) {
        game.listening = None;
        return;
    }
    let key = keys.get_just_pressed().find(|k| KEYS.iter().any(|(known, _)| known == *k)).map(|k| Bind::Key(*k));
    let key = key.or_else(|| mouse.get_just_pressed().next().map(|b| Bind::Mouse(*b)));
    if let Some(key) = key {
        game.settings.binds.set_key(what, 0, key);
    } else if let Some(button) = button.filter(|b| BUTTONS.iter().any(|(known, _)| known == b)) {
        game.settings.binds.set_pad(what, button);
    } else {
        return;
    }
    game.listening = None;
    game.keep_settings();
}

/// What can stand in a field: letters without accents, all of them large.
pub fn plain(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').map(|c| c.to_ascii_uppercase()).collect()
}

/// One frame of something that can be searched: what is typed goes into the field, and the rest steers.
/// While something is typed letters and the D-pad write, and only arrows and Enter steer.
fn search(field: &mut Search, fresh: &[Key], keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, pads: &[&Gamepad], ways: &mut Ways, dt: f32) -> UiNav {
    let pushed = |b: GamepadButton| pads.iter().any(|g| g.just_pressed(b));
    let types = field.typing;
    ways.types = types;
    let nav = steer(keys, mouse, if types { &[] } else { pads }, ways, dt);
    ways.types = false;
    if types {
        // Escape and Start close one thing at a time, which `menu` sees to. The keys with numbers are for the
        // ten boxes: there are none in names.
        let fresh: Vec<Key> = fresh.iter().filter(|k| !matches!(k, Key::Escape) && !matches!(k, Key::Character(c) if c.chars().all(|c| c.is_ascii_digit()))).cloned().collect();
        match edit(&mut field.find, MOST_LETTERS, &fresh, pressed_ctrl(keys), |b| b != GamepadButton::Start && pushed(b)) {
            Edit::Goes => {}
            Edit::Done => field.typing = false,
            Edit::Left => drop(field.stop()),
        }
    } else if keys.just_pressed(KeyCode::KeyF) || pushed(GamepadButton::North) {
        field.typing = true;
    }
    nav
}

/// A frame of writing to friends. Letters and the D-pad write; what is ready to be said is taken with Tab, or the
/// bumpers of a controller.
fn writes(chat: &mut Chat, fresh: &[Key], keys: &ButtonInput<KeyCode>, pushed: impl Fn(GamepadButton) -> bool) {
    // (The key that opened it is still down, and repeats itself. Another one is a letter.)
    chat.let_go |= keys.get_just_pressed().next().is_some() || keys.get_pressed().next().is_none();
    if !chat.let_go {
        return;
    }
    let back = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let tab = keys.just_pressed(KeyCode::Tab);
    if tab && !back || pushed(GamepadButton::RightTrigger) {
        return chat.take_ready(1);
    }
    if tab || pushed(GamepadButton::LeftTrigger) {
        return chat.take_ready(-1);
    }
    // (Escape and Start close one thing at a time, which `menu` sees to.)
    let fresh: Vec<Key> = fresh.iter().filter(|k| !matches!(k, Key::Escape)).cloned().collect();
    let Some(text) = &mut chat.writing else { return };
    match edit(text, chat::MOST_LETTERS, &fresh, pressed_ctrl(keys), |b| b != GamepadButton::Start && pushed(b)) {
        Edit::Goes => {}
        Edit::Done => chat.send(),
        Edit::Left => drop(chat.close()),
    }
}

/// What was typed since the last frame.
fn letters(typed: &mut MessageReader<KeyboardInput>) -> Vec<Key> {
    typed.read().filter(|e| e.state.is_pressed()).map(|e| e.logical_key.clone()).collect()
}

fn pressed_ctrl(keys: &ButtonInput<KeyCode>) -> bool {
    keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight)
}

/// What becomes of a field that is typed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Edit {
    Goes,
    Done,
    /// It was thought better of.
    Left,
}

/// Letters into a field. With a controller, up and down change the last one, right adds one and
/// left takes it away.
fn edit(text: &mut String, most: usize, fresh: &[Key], ctrl: bool, pad: impl Fn(GamepadButton) -> bool) -> Edit {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-. ";
    let mut more = String::new();
    for key in fresh {
        match key {
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("v") => more += &clipboard::paste().unwrap_or_default(),
            Key::Character(c) if !ctrl => more += c.as_str(),
            Key::Space => more.push(' '),
            Key::Backspace => drop(text.pop()),
            Key::Enter => return Edit::Done,
            Key::Escape => return Edit::Left,
            _ => {}
        }
    }
    *text += &plain(&more);
    text.truncate(most);
    let turn = pad(GamepadButton::DPadUp) as usize + pad(GamepadButton::DPadDown) as usize * (LETTERS.len() - 1);
    if turn > 0 {
        let last = text.pop().and_then(|c| LETTERS.iter().position(|l| *l as char == c)).map_or(0, |i| (i + turn) % LETTERS.len());
        text.push(LETTERS[last] as char);
    }
    if pad(GamepadButton::DPadRight) && text.len() < most {
        text.push('A');
    }
    if pad(GamepadButton::DPadLeft) {
        text.pop();
    }
    if pad(GamepadButton::South) || pad(GamepadButton::Start) {
        Edit::Done
    } else if pad(GamepadButton::East) {
        Edit::Left
    } else {
        Edit::Goes
    }
}

/// The same for a field of the menu.
fn write(game: &mut Game, home: &Home, fresh: &[Key], ctrl: bool, pad: impl Fn(GamepadButton) -> bool) {
    let most = game.room_for_text();
    match edit(&mut game.text, most, fresh, ctrl, pad) {
        Edit::Goes => {}
        Edit::Done => game.typed(home),
        Edit::Left => game.typing = None,
    }
}

/// The menu: keys, D-pad or stick to choose a row, and what was clicked.
pub fn menu(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    home: Res<Home>,
    mut pressed: ResMut<Pressed>,
    mut game: ResMut<Game>,
    mut leave: MessageWriter<Leave>,
    mut typed: MessageReader<KeyboardInput>,
    time: Res<Time>,
    mut again: Local<Ways>,
) {
    let (clicked, picked) = (pressed.row.take(), pressed.pick.take());
    let fresh = letters(&mut typed);
    let pad = |b: GamepadButton| pads.iter().any(|g| g.just_pressed(b));
    let stop = keys.just_pressed(KeyCode::Escape) || pad(GamepadButton::Start);
    if game.film.is_some() {
        // Anything at all ends the film, and does nothing else.
        let any = keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some() || pads.iter().any(|g| g.get_just_pressed().next().is_some());
        if any && game.film.as_ref().is_some_and(|f| f.can_be_skipped()) {
            game.end_film(&home);
        }
        game.wish = Wish::default();
        return;
    }
    if !game.paused {
        again.walked = true;
        // One thing closes at a time.
        if stop && !game.coop.chat.close() && game.play.chore.take().is_none() && game.asks.take().is_none() && !game.bag.as_mut().is_some_and(|b| b.sifts.take().is_some() || b.stop_searching()) && !game.book.as_mut().is_some_and(Reading::stop_searching) && game.bag.take().is_none() && game.book.take().is_none() {
            game.pause();
        }
        return;
    }
    // Whatever is pressed in the menu is not also done in the house.
    game.wish = Wish::default();
    if let Some(what) = game.listening {
        return listen(&mut game, what, &keys, &mouse, &pads);
    }
    if game.typing.is_some() && clicked.is_none() {
        return write(&mut game, &home, &fresh, pressed_ctrl(&keys), pad);
    }
    let all: Vec<&Gamepad> = pads.iter().collect();
    let nav = steer(&keys, &mouse, &all, &mut again, time.delta_secs());
    let back = stop || nav.back || nav.alt;
    if game.asks.is_some() {
        match game.answer(&UiNav { back, ..nav }) {
            Some(Target::Save(slot, why)) => game.take_file(slot, why, &home),
            Some(Target::Delete(slot)) => game.delete_file(slot),
            Some(Target::Title) => game.go_to_title(&home),
            Some(Target::Leave) if game.may_leave() => drop(leave.write(Leave::Home)),
            _ => {}
        }
        return;
    }
    let (down, more) = (nav.down as i32 - nav.up as i32, nav.right as i32 - nav.left as i32);
    let chosen = game.rows().get(game.row).copied();
    if game.drop.is_some() && clicked.is_none() {
        // The list that is open has the keys to itself.
        if let Some(i) = picked {
            game.pick(i);
        } else if back || mouse.just_pressed(MouseButton::Left) {
            game.drop = None;
        } else if nav.accept {
            let i = game.drop.map_or(0, |d| d.1);
            game.pick(i);
        } else if down != 0 {
            game.choose_pick(down);
        }
        return;
    }
    if clicked.is_some() && clicked == game.typing {
        // (A new file is made by pressing it once more: its name can wait.)
        if clicked == Some(Row::NewFile) {
            game.typed(&home);
        }
        return;
    }
    let mut leaves = false;
    if let Some(row) = clicked {
        // Whatever was being typed is taken as it is.
        if game.typing.is_some_and(|t| t != row && matches!(t, Row::Called | Row::File(_))) {
            game.typed(&home);
        }
        game.typing = None;
        // (A page that has just been left may still have been clicked.)
        if let Some(i) = game.rows().iter().position(|r| *r == row) {
            game.row = i;
            leaves = game.press(row, 0, &home);
        }
    } else if back {
        game.back();
    } else if let Some(row) = chosen.filter(|_| nav.accept) {
        leaves = game.press(row, 0, &home);
    } else if game.page.pictured() && (nav.tab_prev || nav.tab_next) {
        game.turn_page();
    } else if down != 0 {
        game.choose(down, 0);
    } else if more != 0 {
        match chosen.filter(|_| game.turns()) {
            Some(row) => leaves = game.press(row, more, &home),
            None => game.choose(0, more),
        }
    }
    if leaves {
        leave.write(Leave::Home);
    }
}

/// The pointer is held while playing, and shown in the menu if a mouse is in use.
pub fn window(
    mut game: ResMut<Game>,
    mut windows: Query<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>,
    monitors: Query<(Entity, &Monitor, Has<PrimaryMonitor>)>,
    mut focused: Local<bool>,
    mut was: Local<Option<(bool, Option<(u32, u32)>, Option<Entity>)>>,
    mut wait: Local<u32>,
) {
    let Ok((mut window, mut pointer)) = windows.single_mut() else { return };
    // Looking at something else pauses.
    if *focused && !window.focused && !game.paused && !game.filmed {
        game.pause();
    }
    *focused = window.focused;
    let hold = game.looks() && window.focused;
    let grab = if hold { CursorGrabMode::Locked } else { CursorGrabMode::None };
    if pointer.grab_mode != grab {
        pointer.grab_mode = grab;
    }
    let seen = !hold && !game.pad;
    if pointer.visible != seen {
        pointer.visible = seen;
    }
    let sync = if game.shared.vsync { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
    if window.present_mode != sync {
        window.present_mode = sync;
    }
    let mut found: Vec<(Entity, &Monitor, Screen)> = monitors.iter().map(|(e, m, main)| (e, m, Screen::of(m, main))).collect();
    // From left to right, as they stand on the desk.
    found.sort_by_key(|(_, m, s)| (m.physical_position.x, m.physical_position.y, s.id.clone()));
    if !found.iter().map(|f| &f.2).eq(&game.screens) {
        game.screens = found.iter().map(|f| f.2.clone()).collect();
    }
    // The one that was chosen, if it is plugged in; else whichever the window is on.
    let chosen = found.iter().find(|f| f.2.id == game.settings.picture.monitor);
    let on = chosen.map_or(MonitorSelection::Current, |f| MonitorSelection::Entity(f.0));
    let mode = if game.full { WindowMode::BorderlessFullscreen(on) } else { WindowMode::Windowed };
    if window.mode != mode {
        window.mode = mode;
    }
    // Filling the screen, the window says which monitor it is on; else the largest will do.
    let own = (window.physical_width(), window.physical_height());
    let filled = || found.iter().find(|(_, m, _)| game.full && (m.physical_width, m.physical_height) == own);
    if let Some((_, m, _)) = chosen.or_else(filled).or_else(|| found.iter().max_by_key(|(_, m, _)| m.physical_width * m.physical_height)) {
        let sizes = sizes_for((m.physical_width, m.physical_height), m.video_modes.iter().map(|v| (v.physical_size.x, v.physical_size.y)));
        if game.sizes != sizes {
            game.sizes = sizes;
        }
    }
    // A window takes the size that was chosen, a few frames after the screen is let go of, or the
    // system would put back the size from before.
    const LET_GO: u32 = 12;
    let now = (game.full, game.settings.picture.size, chosen.map(|f| f.0));
    if was.replace(now) != Some(now) && !game.full {
        *wait = LET_GO;
    }
    if *wait > 0 && !game.full {
        *wait -= 1;
        if *wait == 0 {
            let (w, h) = window_size(game.settings.picture.size, game.sizes.first().copied());
            window.resolution.set_physical_resolution(w, h);
            if chosen.is_some() {
                window.position = WindowPosition::Centered(on);
            }
        }
    }
}

/// How large a window is for a picture of that size: with room about it on the monitor.
fn window_size(chosen: Option<(u32, u32)>, monitor: Option<(u32, u32)>) -> (u32, u32) {
    const MOST: f32 = 0.88;
    const USUAL: (u32, u32) = (1280, 720);
    let (w, h) = chosen.or(monitor).unwrap_or(USUAL);
    let (mw, mh) = monitor.unwrap_or((w, h));
    let by = (mw as f32 * MOST / w as f32).min(mh as f32 * MOST / h as f32).min(1.0);
    ((w as f32 * by) as u32, (h as f32 * by) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_walked_as_the_menu_opened_has_to_let_go_first() {
        let (mut keys, mouse, mut ways) = (ButtonInput::default(), ButtonInput::default(), Ways { walked: true, ..default() });
        let mut steps = |keys: &ButtonInput<KeyCode>, seconds: f32| (0..(seconds * 50.0) as usize).filter(|_| steer(keys, &mouse, &[], &mut ways, 0.02).up).count();
        keys.press(KeyCode::KeyW);
        assert_eq!(steps(&keys, 1.0), 0);
        keys.release(KeyCode::KeyW);
        assert_eq!(steps(&keys, 0.1), 0);
        keys.press(KeyCode::KeyW);
        assert_eq!(steps(&keys, 0.2), 1);
        assert!(steps(&keys, 1.0) > 4, "held, it goes on");
    }

    #[test]
    fn letters_are_letters_while_something_is_looked_for() {
        let (mut keys, mouse, mut ways, mut field) = (ButtonInput::default(), ButtonInput::default(), Ways::default(), Search::default());
        let letter = |c: &str| Key::Character(c.into());
        keys.press(KeyCode::KeyF);
        search(&mut field, &[letter("f")], &keys, &mouse, &[], &mut ways, 0.02);
        assert_eq!(field, Search { find: String::new(), typing: true }, "the key that opens it is not written");
        // W, Q and space would steer, turn the page and take something.
        for (key, typed) in [(KeyCode::KeyW, letter("w")), (KeyCode::KeyQ, letter("q")), (KeyCode::Space, Key::Space), (KeyCode::Digit1, letter("1")), (KeyCode::Backspace, Key::Backspace)] {
            keys.reset_all();
            keys.press(key);
            let nav = search(&mut field, &[typed], &keys, &mouse, &[], &mut ways, 0.02);
            assert!(!nav.up && !nav.tab_prev && !nav.accept && !nav.back);
        }
        assert_eq!(field.find, "WQ");
        keys.reset_all();
        keys.press(KeyCode::ArrowDown);
        assert!(search(&mut field, &[], &keys, &mouse, &[], &mut ways, 0.02).down);
        keys.reset_all();
        keys.press(KeyCode::Enter);
        assert!(search(&mut field, &[Key::Enter], &keys, &mouse, &[], &mut ways, 0.02).accept && !field.typing);
        assert!(crate::stock::Item::all().all(|i| !i.name().contains(|c: char| c.is_ascii_digit())));
    }

    #[test]
    fn a_window_leaves_room_on_the_monitor() {
        assert_eq!(window_size(Some((1920, 1080)), Some((2560, 1440))), (1920, 1080));
        let (w, h) = window_size(None, Some((2560, 1440)));
        assert!(w < 2560 && h < 1440 && w > 2000);
    }

    /// Presses everything there is, on a keyboard, with the mouse or on a controller, for a long time. Nothing breaks,
    /// whatever is open, and from wherever that leads the same few keys lead back into the house.
    #[test]
    fn whoever_presses_everything_finds_the_way_back() {
        const KEYS_THERE: [KeyCode; 34] = [KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::Enter, KeyCode::Space, KeyCode::Backspace, KeyCode::Tab, KeyCode::KeyQ, KeyCode::KeyE, KeyCode::KeyR, KeyCode::KeyF, KeyCode::KeyG, KeyCode::KeyN, KeyCode::KeyH, KeyCode::KeyX, KeyCode::KeyZ, KeyCode::KeyV, KeyCode::KeyT, KeyCode::KeyC, KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit0, KeyCode::BracketLeft, KeyCode::BracketRight, KeyCode::ShiftLeft, KeyCode::Escape];
        let typed = |key_code, logical_key| KeyboardInput { key_code, logical_key, state: bevy::input::ButtonState::Pressed, text: None, repeat: false, window: Entity::PLACEHOLDER };
        let home = crate::testing::home();
        let long: u64 = std::env::var("SILL_SOAK").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
        for seed in 0..8 * long {
            let mut d = crate::shape::Dice::new(seed as u32 + 77);
            let mut game = crate::testing::game();
            game.paused = false;
            game.begun = false;
            game.play = crate::play::Play::garden_house(&home.house, &home.light);
            game.play.stock = crate::stock::Stock::plenty();
            let mut app = App::new();
            app.add_plugins(MinimalPlugins).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16)));
            app.add_message::<KeyboardInput>().add_message::<Leave>();
            app.init_resource::<ButtonInput<KeyCode>>().init_resource::<ButtonInput<MouseButton>>().init_resource::<AccumulatedMouseMotion>().init_resource::<AccumulatedMouseScroll>().init_resource::<Pressed>();
            app.insert_resource(game).insert_resource(Home::clone(home));
            app.add_systems(Update, (read, menu, crate::game::step_for_test).chain());
            let pad = (seed % 2 == 1).then(|| app.world_mut().spawn(Gamepad::default()).id());
            for frame in 0..60 * 60 * 2 {
                let w = app.world_mut();
                w.resource_mut::<ButtonInput<KeyCode>>().clear();
                w.resource_mut::<ButtonInput<MouseButton>>().clear();
                if d.roll() > 0.7 {
                    let key = KEYS_THERE[(d.roll() * KEYS_THERE.len() as f32) as usize % KEYS_THERE.len()];
                    let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
                    let down = !keys.pressed(key);
                    if down { keys.press(key) } else { keys.release(key) }
                    let means = match key {
                        KeyCode::Enter => Key::Enter,
                        KeyCode::Escape => Key::Escape,
                        KeyCode::Backspace => Key::Backspace,
                        KeyCode::Space => Key::Space,
                        _ => Key::Character(format!("{key:?}").chars().last().unwrap_or('A').to_string().into()),
                    };
                    if down {
                        w.write_message(typed(key, means));
                    }
                }
                if d.roll() > 0.8 {
                    let button = [MouseButton::Left, MouseButton::Right][(d.roll() > 0.7) as usize];
                    let mut mouse = w.resource_mut::<ButtonInput<MouseButton>>();
                    if mouse.pressed(button) { mouse.release(button) } else { mouse.press(button) }
                }
                w.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(d.roll() * 90.0 - 45.0, d.roll() * 40.0 - 20.0);
                w.resource_mut::<AccumulatedMouseScroll>().delta = if d.roll() > 0.95 { Vec2::new(0.0, (d.roll() * 3.0).floor() - 1.0) } else { Vec2::ZERO };
                if let Some(pad) = pad {
                    let mut pad = w.get_mut::<Gamepad>(pad).unwrap();
                    let button = BUTTONS[(d.roll() * BUTTONS.len() as f32) as usize % BUTTONS.len()].0;
                    pad.digital_mut().clear();
                    if d.roll() > 0.6 {
                        if pad.pressed(button) { pad.digital_mut().release(button) } else { pad.digital_mut().press(button) }
                    }
                }
                // The pointer presses whatever could be there, also what has just gone.
                {
                    let mut g = w.resource_mut::<Game>();
                    let any = (d.roll() * 30.0) as usize;
                    if d.roll() > 0.97 {
                        g.click = Some([Click::Tab(any), Click::Line(any), Click::Does, Click::SellAll, Click::Fewer(any), Click::More(any), Click::Search, Click::Sort(None)][any % 8]);
                        g.pressed = Some([Press::Tab(any), Press::Thing(any), Press::Search, Press::Filter, Press::Clear, Press::Sort(crate::books::By::Price)][any % 6]);
                    }
                    if d.roll() > 0.995 {
                        g.book = Some(Reading::open([Book::Computer, Book::Storage, Book::Guide, Book::Notices][any % 4]));
                    }
                }
                app.update();
                let g = app.world().resource::<Game>();
                assert!(!g.paused || g.row < g.rows().len().max(1), "seed {seed}, frame {frame}: row {} of {:?}", g.row, g.page);
            }
            let mut seen = Vec::new();
            // Escape, often enough, always ends at the main page or in the house.
            for _ in 0..8 {
                let w = app.world_mut();
                w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
                w.resource_mut::<ButtonInput<MouseButton>>().reset_all();
                if let Some(pad) = pad {
                    w.get_mut::<Gamepad>(pad).expect("it").digital_mut().reset_all();
                }
                app.update();
                let g = app.world().resource::<Game>();
                let (page, title, typing) = (g.page, g.title.is_some(), g.typing);
                seen.push((page, title, typing));
                if g.hands_free() || g.paused && g.page == crate::menu::Page::Main && g.asks.is_none() {
                    break;
                }
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
                app.world_mut().write_message(typed(KeyCode::Escape, Key::Escape));
                app.update();
            }
            let g = app.world().resource::<Game>();
            assert!(g.hands_free() || g.play.asleep() || g.paused && g.page == crate::menu::Page::Main, "seed {seed}: no way back: {seen:?}");
        }
    }
}
