//! Where everything is on the two pages of the controls: the keys of a keyboard with a mouse beside
//! it, the parts of a controller, a label for every action about them, and the lines from one to the
//! other. In pixels from the middle of a screen of 1280 x 720; how it is drawn is in `face/board.rs`.

use crate::{game::Game, keys::Do, menu::{Fixed, Page, Row}};
use bevy::prelude::*;
use oz_input::{actions::Action, bind::Bind, pad::Family};

/// Labels there may be on a page.
pub const MOST_LABELS: usize = Do::ALL.len() + 8;
/// How large a label is, and the short one of a box.
const LABEL: Vec2 = Vec2::new(206.0, 38.0);
const SHORT: Vec2 = Vec2::new(62.0, 38.0);
const FOOT: Vec2 = Vec2::new(238.0, 32.0);
/// The middle of the first label of a side, and how far the next one is under it.
const SIDE: Vec2 = Vec2::new(524.0, -196.0);
const STEP: f32 = 45.0;
/// How high the labels of the boxes are, those under the picture, and what is set below.
const BOXED: f32 = -238.0;
const UNDER: f32 = 172.0;
const FEET: f32 = 262.0;
/// How large a key is, with the gap to the next, and where the keyboard begins.
const KEY: f32 = 36.0;
const GAP: f32 = 3.0;
const BEGINS: Vec2 = Vec2::new(-402.0, -128.0);

/// A key or a button of the mouse, as it is drawn.
pub struct Cap {
    pub bind: Bind,
    pub at: Rect,
    pub name: &'static str,
}

/// Every key, and the buttons of a mouse to the right of them.
pub fn caps() -> Vec<Cap> {
    use KeyCode as K;
    let mut all = Vec::new();
    // A row: how far down, where it begins, and its keys with how wide they are. Without a key: a gap.
    let mut row = |down: f32, from: f32, keys: &[(Option<K>, f32, &'static str)]| {
        let mut x = from;
        for (key, wide, name) in keys {
            if let Some(key) = key {
                let min = BEGINS + Vec2::new(x, down) * KEY;
                all.push(Cap { bind: Bind::Key(*key), at: Rect::from_corners(min, min + Vec2::new(wide * KEY - GAP, KEY - GAP)), name });
            }
            x += wide;
        }
    };
    let k = |key: K, name: &'static str| (Some(key), 1.0, name);
    let gap = |wide: f32| (None, wide, "");
    row(0.0, 0.0, &[k(K::Escape, "ESC"), gap(1.0), k(K::F1, "F1"), k(K::F2, "F2"), k(K::F3, "F3"), k(K::F4, "F4"), gap(0.5), k(K::F5, "F5"), k(K::F6, "F6"), k(K::F7, "F7"), k(K::F8, "F8"), gap(0.5), k(K::F9, "F9"), k(K::F10, "F10"), k(K::F11, "F11"), k(K::F12, "F12")]);
    row(1.3, 0.0, &[k(K::Backquote, "`"), k(K::Digit1, "1"), k(K::Digit2, "2"), k(K::Digit3, "3"), k(K::Digit4, "4"), k(K::Digit5, "5"), k(K::Digit6, "6"), k(K::Digit7, "7"), k(K::Digit8, "8"), k(K::Digit9, "9"), k(K::Digit0, "0"), k(K::Minus, "-"), k(K::Equal, "="), (Some(K::Backspace), 2.0, "BACK")]);
    row(2.3, 0.0, &[(Some(K::Tab), 1.5, "TAB"), k(K::KeyQ, "Q"), k(K::KeyW, "W"), k(K::KeyE, "E"), k(K::KeyR, "R"), k(K::KeyT, "T"), k(K::KeyY, "Y"), k(K::KeyU, "U"), k(K::KeyI, "I"), k(K::KeyO, "O"), k(K::KeyP, "P"), k(K::BracketLeft, "["), k(K::BracketRight, "]"), (Some(K::Backslash), 1.5, "\\")]);
    row(3.3, 0.0, &[(Some(K::CapsLock), 1.75, "CAPS"), k(K::KeyA, "A"), k(K::KeyS, "S"), k(K::KeyD, "D"), k(K::KeyF, "F"), k(K::KeyG, "G"), k(K::KeyH, "H"), k(K::KeyJ, "J"), k(K::KeyK, "K"), k(K::KeyL, "L"), k(K::Semicolon, ";"), k(K::Quote, "'"), (Some(K::Enter), 2.25, "ENTER")]);
    row(4.3, 0.0, &[(Some(K::ShiftLeft), 2.25, "SHIFT"), k(K::KeyZ, "Z"), k(K::KeyX, "X"), k(K::KeyC, "C"), k(K::KeyV, "V"), k(K::KeyB, "B"), k(K::KeyN, "N"), k(K::KeyM, "M"), k(K::Comma, ","), k(K::Period, "."), k(K::Slash, "/"), (Some(K::ShiftRight), 2.75, "SHIFT")]);
    row(5.3, 0.0, &[(Some(K::ControlLeft), 1.5, "CTRL"), gap(1.0), (Some(K::AltLeft), 1.5, "ALT"), (Some(K::Space), 6.5, "SPACE"), (Some(K::AltRight), 1.5, "ALT"), gap(1.5), (Some(K::ControlRight), 1.5, "CTRL")]);
    row(1.3, 15.4, &[k(K::Insert, "INS"), k(K::Home, "HOM"), k(K::PageUp, "PUP")]);
    row(2.3, 15.4, &[k(K::Delete, "DEL"), k(K::End, "END"), k(K::PageDown, "PDN")]);
    row(4.3, 16.4, &[k(K::ArrowUp, "UP")]);
    row(5.3, 15.4, &[k(K::ArrowLeft, "<"), k(K::ArrowDown, "DN"), k(K::ArrowRight, ">")]);
    let mouse = |button: MouseButton, x: f32, y: f32, wide: f32, high: f32, name: &'static str| {
        let min = MOUSE.min + Vec2::new(x, y);
        Cap { bind: Bind::Mouse(button), at: Rect::from_corners(min, min + Vec2::new(wide, high)), name }
    };
    all.extend([
        mouse(MouseButton::Left, 4.0, 4.0, 38.0, 66.0, "L"),
        mouse(MouseButton::Middle, 45.0, 14.0, 14.0, 40.0, ""),
        mouse(MouseButton::Right, 62.0, 4.0, 38.0, 66.0, "R"),
        mouse(MouseButton::Forward, -5.0, 78.0, 13.0, 24.0, ""),
        mouse(MouseButton::Back, -5.0, 106.0, 13.0, 24.0, ""),
    ]);
    all
}

/// The body of the mouse. Its foot stands for moving it.
pub const MOUSE: Rect = Rect { min: Vec2::new(294.0, -78.0), max: Vec2::new(398.0, 88.0) };

/// Something on a controller that can be pressed or pushed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Button(GamepadButton),
    LeftStick,
    RightStick,
}

/// The parts of a controller: which, where, and how round their corners are, in pixels.
pub fn parts(family: Family) -> Vec<(Part, Rect, f32)> {
    use GamepadButton as B;
    let at = |x: f32, y: f32, wide: f32, high: f32| Rect::from_center_size(Vec2::new(x, y), Vec2::new(wide, high));
    // The left stick and the cross change places on a PlayStation.
    let (stick, cross) = if family == Family::PlayStation { (Vec2::new(-72.0, 34.0), Vec2::new(-138.0, -42.0)) } else { (Vec2::new(-138.0, -42.0), Vec2::new(-72.0, 34.0)) };
    let right = Vec2::new(72.0, 34.0);
    let face = Vec2::new(138.0, -42.0);
    const ARM: f32 = 23.0;
    const FACE: f32 = 29.0;
    let mut all = vec![
        (Part::Button(B::LeftTrigger2), at(-138.0, -152.0, 76.0, 34.0), 13.0),
        (Part::Button(B::RightTrigger2), at(138.0, -152.0, 76.0, 34.0), 13.0),
        (Part::Button(B::LeftTrigger), at(-138.0, -118.0, 96.0, 24.0), 9.0),
        (Part::Button(B::RightTrigger), at(138.0, -118.0, 96.0, 24.0), 9.0),
        (Part::Button(B::Select), at(-38.0, -56.0, 34.0, 20.0), 10.0),
        (Part::Button(B::Start), at(38.0, -56.0, 34.0, 20.0), 10.0),
        (Part::LeftStick, at(stick.x, stick.y, 74.0, 74.0), 37.0),
        (Part::Button(B::LeftThumb), at(stick.x, stick.y, 42.0, 42.0), 21.0),
        (Part::RightStick, at(right.x, right.y, 74.0, 74.0), 37.0),
        (Part::Button(B::RightThumb), at(right.x, right.y, 42.0, 42.0), 21.0),
    ];
    for (button, x, y) in [(B::DPadUp, 0.0, -ARM), (B::DPadDown, 0.0, ARM), (B::DPadLeft, -ARM, 0.0), (B::DPadRight, ARM, 0.0)] {
        all.push((Part::Button(button), at(cross.x + x, cross.y + y, 24.0, 24.0), 5.0));
    }
    for (button, x, y) in [(B::North, 0.0, -FACE), (B::South, 0.0, FACE), (B::West, -FACE, 0.0), (B::East, FACE, 0.0)] {
        all.push((Part::Button(button), at(face.x + x, face.y + y, 32.0, 32.0), 16.0));
    }
    all
}

/// The label of a row: where it is, and what its lines lead to.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Label {
    pub at: Rect,
    pub to: Vec<Vec2>,
}

impl Label {
    /// Where its line begins, on the side of it that is turned to the key, and where it ends: a little
    /// before the middle of the key, so that what is written there can be read.
    pub fn line(&self, k: usize) -> Option<(Vec2, Vec2)> {
        const BEFORE: f32 = 13.0;
        let (to, own) = (*self.to.get(k)?, self.at.center());
        let beside = to.x < self.at.min.x || to.x > self.at.max.x;
        let from = if beside && self.at.width() > SHORT.x && (to.y - own.y).abs() < (to.x - own.x).abs() {
            Vec2::new(to.x.clamp(self.at.min.x, self.at.max.x), own.y)
        } else {
            Vec2::new(own.x, to.y.clamp(self.at.min.y, self.at.max.y))
        };
        Some((from, to - (to - from).normalize_or_zero() * BEFORE))
    }
}

/// What a row of the controls page is about, on the picture.
fn leads_to(row: Row, g: &Game) -> Vec<Vec2> {
    if g.page == Page::Pad {
        let part = match row {
            Row::Bind(Do::Forward | Do::Back | Do::Left | Do::Right) | Row::Always(Fixed::Walk) => Some(Part::LeftStick),
            Row::Bind(what) => g.settings.binds.pad(what).map(Part::Button),
            Row::Always(Fixed::Look) => Some(Part::RightStick),
            Row::Always(Fixed::Menu) => Some(Part::Button(GamepadButton::Start)),
            _ => None,
        };
        // (A stick by its rim: its middle is what is pressed.)
        let rim = |part: Part, at: Rect| if matches!(part, Part::LeftStick | Part::RightStick) { at.center() + Vec2::new(at.width() * 0.36 * at.center().x.signum(), at.height() * 0.2) } else { at.center() };
        return part.and_then(|part| parts(g.family).into_iter().find(|p| p.0 == part)).map(|p| rim(p.0, p.1)).into_iter().collect();
    }
    let place = |bind: Bind| caps().into_iter().find(|c| c.bind == bind).map(|c| c.at.center());
    match row {
        Row::Bind(what) => [0, 1].into_iter().filter_map(|slot| g.settings.binds.key(what, slot)).filter_map(place).collect(),
        Row::Always(Fixed::Menu) => place(Bind::Key(KeyCode::Escape)).into_iter().collect(),
        Row::Always(Fixed::Look) => vec![Vec2::new(MOUSE.center().x, MOUSE.max.y - 30.0)],
        _ => Vec::new(),
    }
}

/// A label for each of the rows of the page that is open. Each stands on the side its key is on, so
/// that few lines cross.
pub fn labels(rows: &[Row], g: &Game) -> Vec<Label> {
    let mut all: Vec<Label> = rows.iter().map(|r| Label { at: Rect::default(), to: leads_to(*r, g) }).collect();
    let (mut feet, mut free) = (Vec::new(), Vec::new());
    for (i, row) in rows.iter().enumerate() {
        match row {
            Row::Bind(Do::Box(n)) if g.page == Page::Controls => {
                const APART: f32 = 66.0;
                all[i].at = Rect::from_center_size(Vec2::new(-346.0 + *n as f32 * APART, BOXED), SHORT);
            }
            Row::Bind(_) | Row::Always(_) => free.push(i),
            _ => feet.push(i),
        }
    }
    for (n, i) in feet.iter().enumerate() {
        const APART: f32 = 246.0;
        all[*i].at = Rect::from_center_size(Vec2::new((n as f32 - (feet.len() as f32 - 1.0) * 0.5) * APART, FEET), FOOT);
    }
    let target = |all: &[Label], i: usize| all[i].to.first().copied().unwrap_or(Vec2::ZERO);
    free.sort_by(|a, b| target(&all, *a).x.total_cmp(&target(&all, *b).x));
    // As many on a side as fit, and the middle ones under the picture.
    let most = if g.page == Page::Pad { free.len().div_ceil(2) } else { 8 };
    let right = free.split_off(free.len() - most.min(free.len() / 2));
    let under = free.split_off(most.min(free.len()));
    for (mut side, x) in [(free, -SIDE.x), (right, SIDE.x)] {
        side.sort_by(|a, b| target(&all, *a).y.total_cmp(&target(&all, *b).y));
        for (n, i) in side.iter().enumerate() {
            all[*i].at = Rect::from_center_size(Vec2::new(x, SIDE.y + n as f32 * STEP), LABEL);
        }
    }
    for (n, i) in under.iter().enumerate() {
        /// From the middle of one to that of the next, and how much of that is between them.
        const APART: f32 = 214.0;
        const BETWEEN: f32 = 6.0;
        const ALL: f32 = 1276.0;
        // (Closer together if there are many.)
        let apart = APART.min(ALL / under.len() as f32);
        let wide = LABEL.x.min(apart - BETWEEN);
        all[*i].at = Rect::from_center_size(Vec2::new((n as f32 - (under.len() as f32 - 1.0) * 0.5) * apart, UNDER), LABEL.with_x(wide));
    }
    all
}

/// The label one gets to from another by going some way: near, and rather straight on than aside.
pub fn next(all: &[Label], from: usize, way: Vec2) -> usize {
    let Some(own) = all.get(from).map(|l| l.at.center()) else { return 0 };
    let cost = |to: Vec2| {
        let by = to - own;
        let along = by.dot(way);
        let aside = (by - way * along).length();
        (along > 4.0 && aside < along * 3.0).then_some(along + aside * 2.2)
    };
    all.iter().enumerate().filter(|(i, _)| *i != from).filter_map(|(i, l)| Some((i, cost(l.at.center())?))).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(from, |b| b.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::game;
    use oz_input::{bind::KEYS, pad::BUTTONS};

    const PAGES: [Page; 2] = [Page::Controls, Page::Pad];

    #[test]
    fn every_key_and_button_is_on_the_picture() {
        let caps = caps();
        // (A pad of numbers is not on every keyboard, and not on this one.)
        for (key, name) in KEYS.iter().filter(|k| !k.1.starts_with("NUM")) {
            assert!(caps.iter().any(|c| c.bind == Bind::Key(*key)), "{name}");
        }
        for family in [Family::Xbox, Family::PlayStation, Family::Nintendo] {
            for (button, name) in BUTTONS {
                assert!(parts(family).iter().any(|p| p.0 == Part::Button(button)), "{name}");
            }
        }
    }

    #[test]
    fn labels_lie_beside_each_other_and_beside_the_picture() {
        let mut g = game();
        for page in PAGES {
            g.page = page;
            let rows = g.rows();
            let all = labels(&rows, &g);
            assert!(rows.len() <= MOST_LABELS);
            let picture: Vec<Rect> = if page == Page::Pad { parts(g.family).iter().map(|p| p.1).collect() } else { caps().iter().map(|c| c.at).chain([MOUSE]).collect() };
            let apart = |a: Rect, b: Rect| a.intersect(b).is_empty();
            for (i, l) in all.iter().enumerate() {
                assert!(l.at.min.x >= -640.0 && l.at.max.x <= 640.0 && l.at.min.y > -290.0 && l.at.max.y < 300.0, "{:?} {:?}", rows[i], l.at);
                assert!(all[i + 1..].iter().all(|m| apart(l.at, m.at)), "{:?}", rows[i]);
                assert!(picture.iter().all(|p| apart(l.at, *p)), "{:?} lies on the picture", rows[i]);
                assert!(!l.to.is_empty() || !matches!(rows[i], Row::Bind(_) | Row::Always(_)), "{:?} has no line", rows[i]);
            }
        }
    }

    #[test]
    fn everything_is_reached_with_four_directions() {
        let mut g = game();
        for page in PAGES {
            g.page = page;
            let rows = g.rows();
            let all = labels(&rows, &g);
            let (mut seen, mut todo) = (vec![false; all.len()], vec![0]);
            while let Some(i) = todo.pop() {
                if !std::mem::replace(&mut seen[i], true) {
                    // (Left and right change some rows, and do not lead away from them.)
                    let ways = [Vec2::Y, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X];
                    todo.extend(ways[..if rows[i].turns() { 2 } else { 4 }].iter().map(|way| next(&all, i, *way)));
                }
            }
            assert!(seen.iter().all(|s| *s), "{page:?} {seen:?}");
        }
    }
}
