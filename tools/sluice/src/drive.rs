//! Keys, mouse, controller and dropped files, and what they do. The cursor goes from thing to
//! thing by where they are on the screen, so every screen can be used with any device as it is.

use crate::{
    act::{self, Act, perform},
    clip,
    desk::{Desk, FieldId, Over},
    draw::{Moving, Scroller, area_of},
    engine::room::Phase,
    options::Options,
    sound::Fx,
};
use bevy::{
    ecs::system::SystemParam,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::{MouseScrollUnit, MouseWheel},
    },
    prelude::*,
    ui::{ComputedNode, UiGlobalTransform},
    window::{Ime, PrimaryWindow},
};
use oz_input::{
    device::{Device, keyboard_touched, pad_touched},
    nav::{Direction, Repeater},
    pad::Family,
};

/// What can be pressed just now: that of the topmost window, and what stands over all of them.
#[derive(Resource, Default)]
pub struct Reach(pub Vec<Act>);

/// The nearest of `others` in a direction, seen from the middle of `from`. What lies straight
/// ahead comes before what is closer but off to the side.
pub fn next(from: Rect, way: Direction, others: &[Rect]) -> Option<usize> {
    // (Distance ahead, the gap to the side, how far off the middle.)
    let gap = |r: &Rect| {
        let (c, o) = (r.center(), from);
        let side_x = (r.min.x - o.max.x).max(o.min.x - r.max.x).max(0.0);
        let side_y = (r.min.y - o.max.y).max(o.min.y - r.max.y).max(0.0);
        match way {
            Direction::Up => (from.center().y - c.y, side_x, (c.x - from.center().x).abs()),
            Direction::Down => (c.y - from.center().y, side_x, (c.x - from.center().x).abs()),
            Direction::Left => (from.center().x - c.x, side_y, (c.y - from.center().y).abs()),
            Direction::Right => (c.x - from.center().x, side_y, (c.y - from.center().y).abs()),
        }
    };
    // (Up and down never means something in the same line.)
    let least = match way {
        Direction::Up | Direction::Down => (from.height() * 0.35).min(14.0),
        _ => 6.0,
    };
    let score = |r: &Rect| {
        let (ahead, side, off) = gap(r);
        let line = matches!(way, Direction::Left | Direction::Right);
        // Left and right stay in the line if there is anything in it.
        ahead + side * if line { 6.0 } else { 2.5 } + off * if line { 1.2 } else { 0.3 }
    };
    others.iter().enumerate().filter(|(_, r)| gap(r).0 > least).min_by(|a, b| score(a.1).total_cmp(&score(b.1))).map(|(i, _)| i)
}

#[derive(SystemParam)]
pub struct Hands<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, bevy::input::mouse::AccumulatedMouseMotion>,
    pads: Query<'w, 's, (Entity, &'static Gamepad, Option<&'static Name>)>,
    typed: MessageReader<'w, 's, KeyboardInput>,
    ime: MessageReader<'w, 's, Ime>,
    wheel: MessageReader<'w, 's, MouseWheel>,
    files: MessageReader<'w, 's, FileDragAndDrop>,
    repeat: Local<'s, Repeater>,
}

#[derive(SystemParam)]
pub struct Screen<'w, 's> {
    acts: Query<'w, 's, (Entity, &'static Act, &'static Interaction, &'static ComputedNode, &'static UiGlobalTransform)>,
    scrollers: Query<'w, 's, &'static mut Scroller>,
    boxes: Query<'w, 's, (Entity, &'static ComputedNode, &'static UiGlobalTransform), With<Scroller>>,
    parents: Query<'w, 's, &'static ChildOf>,
    reach: Res<'w, Reach>,
    windows: Query<'w, 's, &'static mut Window, With<PrimaryWindow>>,
}

fn rect(node: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    Rect::from_center_size(at.translation, node.size())
}

impl Screen<'_, '_> {
    fn can(&self, act: &Act) -> bool {
        self.reach.0.contains(act)
    }

    /// Moves the cursor, and what is scrolled along with it.
    fn step(&mut self, desk: &mut Desk, way: Direction) {
        let all: Vec<(Entity, Act, Rect, Option<Entity>)> =
            self.acts.iter().filter(|(_, act, _, node, _)| self.can(act) && !node.is_empty() && !matches!(act, Act::Dismiss(_))).map(|(e, act, _, node, at)| (e, act.clone(), rect(node, at), area_of(e, &self.parents, &self.scrollers))).collect();
        let now = desk.focus.as_ref().and_then(|f| all.iter().find(|a| a.1 == *f));
        let to = match now {
            None => first(&all),
            Some((_, _, from, area)) => {
                // Within a list as long as there is more of it; then on to what can be seen.
                let find = |test: &dyn Fn(&(Entity, Act, Rect, Option<Entity>)) -> bool| {
                    let some: Vec<usize> = (0..all.len()).filter(|i| all[*i].1 != *desk.focus.as_ref().unwrap_or(&Act::Rest(0)) && test(&all[*i])).collect();
                    let rects: Vec<Rect> = some.iter().map(|i| all[*i].2).collect();
                    next(*from, way, &rects).map(|i| some[i])
                };
                let seen = |a: &(Entity, Act, Rect, Option<Entity>)| {
                    a.3.is_none_or(|area| self.boxes.get(area).is_ok_and(|(_, node, at)| !rect(node, at).intersect(a.2).is_empty()))
                };
                let inside = if area.is_some() && matches!(way, Direction::Up | Direction::Down) { find(&|a| a.3 == *area) } else { None };
                inside.or_else(|| find(&seen))
            }
        };
        let Some((_, act, place, area)) = to.map(|i| all[i].clone()) else { return };
        desk.focus = Some(act);
        desk.typing = None;
        desk.hear(Fx::Move);
        if let Some(area) = area
            && let Ok((_, node, at)) = self.boxes.get(area)
            && let Ok(mut scroller) = self.scrollers.get_mut(area)
        {
            let (frame, k) = (rect(node, at), node.inverse_scale_factor);
            let room = 12.0 / k;
            // (Reckoned from where things are now, which is close enough while they still glide.)
            if place.min.y - room < frame.min.y {
                scroller.want -= (frame.min.y - place.min.y + room) * k;
            } else if place.max.y + room > frame.max.y {
                scroller.want += (place.max.y - frame.max.y + room) * k;
            }
        }
    }

    fn scroll(&mut self, desk: &Desk, by: f32) {
        // What is under the pointer; with a controller, where the cursor is.
        let pointer = self.windows.single().ok().and_then(Window::physical_cursor_position).filter(|_| !desk.device.is_pad());
        let target = match pointer {
            Some(p) => self.boxes.iter().filter(|(_, node, at)| rect(node, at).contains(p)).min_by(|a, b| a.1.size().element_product().total_cmp(&b.1.size().element_product())).map(|b| b.0),
            None => desk.focus.as_ref().and_then(|f| self.acts.iter().find(|a| a.1 == f)).and_then(|a| area_of(a.0, &self.parents, &self.scrollers)).or_else(|| self.boxes.iter().next().map(|b| b.0)),
        };
        if let Some(mut s) = target.and_then(|t| self.scrollers.get_mut(t).ok()) {
            s.want += by;
        }
    }
}

/// Where the cursor starts: at the most wanted thing, or the first.
fn first(all: &[(Entity, Act, Rect, Option<Entity>)]) -> Option<usize> {
    let best = |a: &Act| match a {
        Act::OpenRoom | Act::Yes(_) | Act::Door(_, true) | Act::KeysDone | Act::Key('g') => 0,
        Act::File(_) | Act::Get(_) | Act::Entry(0) => 1,
        Act::AddFiles | Act::ShareWith(_) => 2,
        Act::Back => 9,
        _ => 5,
    };
    (0..all.len()).min_by(|a, b| best(&all[*a].1).cmp(&best(&all[*b].1)).then((all[*a].2.min.y, all[*a].2.min.x).partial_cmp(&(all[*b].2.min.y, all[*b].2.min.x)).unwrap_or(std::cmp::Ordering::Equal)))
}

pub fn drive(mut hands: Hands, mut screen: Screen, time: Res<Time<Real>>, mut desk: ResMut<Desk>, mut options: ResMut<Options>, mut moving: ResMut<Moving>) {
    let desk = &mut *desk;
    let mut own = options.clone();
    let dt = time.delta_secs().min(0.1);
    let focused = screen.windows.single().map_or(true, |w| w.focused);

    // Who is speaking.
    let touched = hands.pads.iter().find(|(_, pad, _)| focused && pad_touched(pad));
    let moved = keyboard_touched(&hands.keys, &hands.mouse, hands.motion.delta);
    let device = desk.device.update(moved, touched.as_ref().map(|t| t.0));
    if device != desk.device {
        desk.device = device;
        moving.0 = true;
    }
    if let Some((_, pad, name)) = &touched {
        desk.family = Family::of(pad, name.map(Name::as_str));
    }
    let pointer = hands.motion.delta.length() > 0.5 || hands.mouse.get_just_pressed().next().is_some();
    if pointer && !desk.device.is_pad() {
        desk.cursor = false;
    }

    desk.hover = if desk.device.is_pad() || desk.cursor { None } else { screen.acts.iter().find(|(_, act, on, ..)| **on != Interaction::None && screen.reach.0.contains(act)).map(|a| a.1.clone()) };
    if desk.focus.as_ref().is_some_and(|f| !screen.can(f)) {
        desk.focus = None;
    }
    // (With keys or a controller there is always a cursor.)
    if desk.cursor && desk.focus.is_none() && !screen.reach.0.is_empty() && desk.typing.is_none() {
        let all: Vec<_> = screen.acts.iter().filter(|(_, act, _, node, _)| screen.can(act) && !node.is_empty() && !matches!(act, Act::Dismiss(_))).map(|(e, act, _, node, at)| (e, act.clone(), rect(node, at), None)).collect();
        desk.focus = first(&all).map(|i| all[i].1.clone());
        moving.0 = true;
    }

    let mut acts: Vec<Act> = Vec::new();

    // The mouse.
    if hands.mouse.just_pressed(MouseButton::Left) {
        desk.typing = None;
        acts.extend(desk.hover.clone());
        desk.focus = desk.hover.clone();
    }
    if hands.mouse.just_pressed(MouseButton::Right) {
        acts.push(match &desk.hover {
            Some(Act::File(id)) => Act::Details(*id),
            Some(Act::Person(id)) => Act::Person(*id),
            Some(Act::CopyLine(id)) => Act::CopyLine(*id),
            Some(Act::Entry(n)) => Act::Mark(*n),
            _ => Act::Back,
        });
    }
    for wheel in hands.wheel.read() {
        let by = match wheel.unit {
            MouseScrollUnit::Line => wheel.y * 74.0,
            MouseScrollUnit::Pixel => wheel.y,
        };
        screen.scroll(desk, -by);
    }

    // Keys that write, and those that do something.
    let held = |a: KeyCode, b: KeyCode| hands.keys.pressed(a) || hands.keys.pressed(b);
    let (ctrl, shift) = (held(KeyCode::ControlLeft, KeyCode::ControlRight) || held(KeyCode::SuperLeft, KeyCode::SuperRight), held(KeyCode::ShiftLeft, KeyCode::ShiftRight));
    // (AltGr writes @ and the like, and on Windows it comes as Ctrl and Alt together.)
    let (alt, ctrl) = (hands.keys.pressed(KeyCode::AltLeft), ctrl && !hands.keys.pressed(KeyCode::AltRight));
    let typed: Vec<KeyboardInput> = hands.typed.read().filter(|k| k.state == ButtonState::Pressed).cloned().collect();
    for key in typed {
        if ctrl && !alt {
            if !key.repeat {
                shortcut(&key, desk, &mut acts);
            }
            continue;
        }
        match key.logical_key {
            Key::F1 if !key.repeat => acts.push(Act::Help),
            Key::F11 if !key.repeat => acts.push(Act::Step(9, 1)),
            Key::Escape if !key.repeat => {
                if desk.overs.is_empty() && desk.typing.is_none() && desk.view.phase == Phase::In {
                    acts.push(Act::LeaveRoom);
                } else if desk.overs.is_empty() && desk.typing.is_none() && desk.view.phase == Phase::Out {
                    acts.push(Act::Exit);
                } else {
                    acts.push(Act::Back);
                }
            }
            _ => write(&key, shift, ctrl || alt, desk, &mut acts),
        }
    }
    for ime in hands.ime.read() {
        if let (Ime::Commit { value, .. }, Some(field)) = (ime, desk.typing) {
            desk.field(field).insert(value);
            desk.touched(field);
        }
    }

    // Moving about.
    let arrows = [KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight].map(|k| hands.keys.pressed(k) && focused);
    // (In a line of text left and right belong to the text.)
    let mut way = [arrows[0], arrows[1], arrows[2] && desk.typing.is_none(), arrows[3] && desk.typing.is_none()];
    let mut stick = Vec2::ZERO;
    for (_, pad, _) in &hands.pads {
        if !focused {
            break;
        }
        use GamepadButton as B;
        for (slot, button) in way.iter_mut().zip([B::DPadUp, B::DPadDown, B::DPadLeft, B::DPadRight]) {
            *slot |= pad.pressed(button);
        }
        if pad.left_stick().length() > stick.length() {
            stick = pad.left_stick();
        }
        let turn = pad.right_stick().y;
        if turn.abs() > 0.2 {
            screen.scroll(desk, -turn * dt * 1_500.0);
            moving.0 = true;
        }
        if pad.just_pressed(B::South) {
            if desk.cursor {
                acts.extend(desk.focus.clone());
            }
            desk.cursor = true;
        }
        if pad.just_pressed(B::East) {
            acts.push(if desk.overs.is_empty() && desk.is_in() { Act::LeaveRoom } else { Act::Back });
        }
        let keys = desk.keys_field().is_some();
        if pad.just_pressed(B::Start) {
            acts.push(if keys { Act::KeysDone } else { Act::Settings });
        }
        if keys {
            if pad.just_pressed(B::West) {
                acts.push(Act::Erase);
            }
            if pad.just_pressed(B::North) {
                acts.push(Act::Key(' '));
            }
            if pad.just_pressed(B::LeftTrigger) {
                acts.push(Act::Shift);
            }
            if pad.just_pressed(B::RightTrigger) {
                acts.push(Act::Symbols);
            }
        } else if let Some(Over::Browse(b)) = desk.overs.last() {
            if pad.just_pressed(B::West)
                && !b.choosing
                && let Some(Act::Entry(n)) = desk.focus
            {
                acts.push(Act::Mark(n));
            }
            if pad.just_pressed(B::North) && (b.choosing || !b.marked.is_empty()) {
                acts.push(Act::Use);
            }
            if pad.just_pressed(B::LeftTrigger) {
                acts.push(Act::Parent);
            }
        } else if desk.overs.is_empty() && desk.is_in() {
            if pad.just_pressed(B::West) {
                acts.push(Act::AddFiles);
            }
            if pad.just_pressed(B::North) {
                acts.push(Act::Field(FieldId::Chat));
            }
            if pad.just_pressed(B::LeftTrigger) || pad.just_pressed(B::RightTrigger) {
                // Between the files and the talk.
                let chat = !matches!(desk.focus, Some(Act::CopyLine(_) | Act::Field(FieldId::Chat) | Act::Send));
                if desk.is_wide() {
                    desk.focus = Some(if chat { Act::Field(FieldId::Chat) } else { Act::AddFiles });
                    desk.hear(Fx::Move);
                } else {
                    acts.push(Act::Side(!desk.side));
                }
            }
        }
    }
    if way != [false; 4] || stick.length() > 0.3 {
        // (So a held direction repeats in time.)
        moving.0 = true;
    }
    if let Some(way) = hands.repeat.step(way, stick, dt) {
        let shown = std::mem::replace(&mut desk.cursor, true);
        // The first push only shows where one is.
        if shown || desk.focus.is_none() || desk.typing.is_some() {
            if let Some(field) = desk.typing {
                desk.focus = Some(Act::Field(field));
            }
            screen.step(desk, way);
        }
    }

    // Files from elsewhere.
    let mut dropped = Vec::new();
    for file in hands.files.read() {
        match file {
            FileDragAndDrop::HoveredFile { .. } => desk.hovering += 1,
            FileDragAndDrop::HoveredFileCanceled { .. } => desk.hovering = 0,
            FileDragAndDrop::DroppedFile { path_buf, .. } => {
                desk.hovering = 0;
                dropped.push(path_buf.clone());
            }
        }
    }
    if !dropped.is_empty() {
        while !desk.overs.is_empty() {
            desk.close();
        }
        act::share(desk, dropped);
    }

    for what in acts {
        moving.0 = true;
        perform(&what, desk, &mut own);
    }
    if desk.typing == Some(FieldId::Name) || matches!(desk.overs.last(), Some(Over::Keys(FieldId::Name))) {
        own.shared.name = desk.words(FieldId::Name).text.trim().to_string();
    }
    if own != *options {
        *options = own;
    }
    if let Ok(mut window) = screen.windows.single_mut() {
        let ime = desk.typing.is_some();
        if window.ime_enabled != ime {
            window.ime_enabled = ime;
        }
    }
}

fn shortcut(key: &KeyboardInput, desk: &mut Desk, acts: &mut Vec<Act>) {
    let room = desk.is_in() && desk.overs.is_empty();
    // (By what is printed on the key, wherever it is on the keyboard.)
    let letter = match &key.logical_key {
        Key::Character(c) => c.to_lowercase(),
        Key::ArrowLeft => return edit(desk, |f| f.walk(-1, true)),
        Key::ArrowRight => return edit(desk, |f| f.walk(1, true)),
        Key::Backspace => return edit(desk, |f| f.erase_word()),
        _ => return,
    };
    match letter.as_str() {
        "v" => paste(desk, acts),
        "a" if desk.typing.is_some() => edit(desk, |f| f.all = !f.is_empty()),
        "a" if matches!(desk.overs.last(), Some(Over::Browse(b)) if !b.choosing) => acts.push(Act::MarkAll),
        "c" | "x" => match desk.typing.filter(|id| !desk.words(*id).is_empty()) {
            Some(id) => {
                let text = desk.words(id).text.clone();
                clip::copy(&text);
                desk.hear(Fx::Copied);
                if letter == "x" {
                    desk.field(id).clear();
                }
            }
            None if room => acts.push(Act::CopyCode),
            None => {}
        },
        "i" if room => acts.push(Act::CopyInvite),
        "o" if room => acts.push(Act::AddFiles),
        "d" if room => acts.push(Act::GetAll),
        "l" if room => acts.push(Act::Lock),
        "f" if room => acts.push(Act::Field(FieldId::Search)),
        "," => acts.push(Act::Settings),
        "n" if desk.view.phase == Phase::Out && desk.overs.is_empty() => acts.push(Act::OpenRoom),
        "q" => acts.push(Act::Exit),
        _ => {}
    }
}

fn edit(desk: &mut Desk, change: impl FnOnce(&mut crate::field::Field)) {
    if let Some(field) = desk.typing {
        change(desk.field(field));
    }
}

/// Longer texts are better off as a file.
const LONG: usize = 4_000;

fn paste(desk: &mut Desk, acts: &mut Vec<Act>) {
    let free = desk.overs.is_empty();
    // Files and pictures go into the room, wherever one was typing.
    if free && matches!(desk.view.phase, Phase::In | Phase::Out) {
        let files = clip::files();
        if !files.is_empty() {
            return act::share(desk, files);
        }
    }
    let text = clip::text();
    if let (Some(field), Some(text)) = (desk.typing, &text)
        && (field != FieldId::Chat || text.len() < LONG)
    {
        desk.field(field).insert(text);
        desk.touched(field);
        return;
    }
    if !free {
        return;
    }
    match (&desk.view.phase, text) {
        (Phase::In, Some(text)) if text.len() < LONG => {
            desk.typing = Some(FieldId::Chat);
            desk.field(FieldId::Chat).insert(&text);
        }
        (Phase::In, Some(text)) => {
            if let Some(file) = clip::note(&text) {
                act::share(desk, vec![file]);
            }
        }
        (Phase::Out, Some(_)) => acts.push(Act::JoinPasted),
        (Phase::In | Phase::Out, None) => match clip::picture() {
            Some(file) => act::share(desk, vec![file]),
            None => desk.toast(Fx::Deny, "There is nothing in the clipboard."),
        },
        _ => {}
    }
}

fn write(key: &KeyboardInput, shift: bool, other: bool, desk: &mut Desk, acts: &mut Vec<Act>) {
    let letters = key.text.as_ref().map(|t| t.as_str()).filter(|t| !other && !t.is_empty() && t.chars().all(|c| !c.is_control()));
    let Some(field) = desk.typing.or_else(|| desk.keys_field()) else {
        match key.logical_key {
            Key::Enter if !key.repeat => {
                if desk.cursor {
                    acts.extend(desk.focus.clone());
                } else if let Some(Over::Ask(q)) = desk.overs.last() {
                    acts.push(Act::Yes(Box::new(q.then.clone())));
                }
                desk.cursor = true;
            }
            Key::Space if desk.cursor && !key.repeat => acts.extend(desk.focus.clone()),
            Key::Tab => desk.cursor = true,
            Key::Backspace if matches!(desk.overs.last(), Some(Over::Browse(_))) => acts.push(Act::Parent),
            Key::Delete if !key.repeat => {
                if let Some(Act::File(id)) = desk.focus {
                    acts.push(Act::Details(id));
                }
            }
            // Whoever just begins to type is taken at their word.
            _ => {
                let field = match (desk.overs.last(), &desk.view.phase) {
                    (Some(Over::Browse(_)), _) => FieldId::Browse,
                    (None, Phase::In) => FieldId::Chat,
                    (None, Phase::Out | Phase::Failed(_)) => FieldId::Join,
                    _ => return,
                };
                if let Some(text) = letters.filter(|t| *t != " ") {
                    desk.typing = Some(field);
                    desk.field(field).insert(text);
                    desk.touched(field);
                    if field == FieldId::Chat && !desk.is_wide() {
                        desk.side = true;
                    }
                }
            }
        }
        return;
    };
    let f = desk.field(field);
    match key.logical_key {
        Key::Backspace => f.erase(),
        Key::Delete => f.delete(),
        Key::ArrowLeft => f.walk(-1, false),
        Key::ArrowRight => f.walk(1, false),
        Key::Home => f.home(),
        Key::End => f.end(),
        Key::Enter if shift && f.lines => f.insert("\n"),
        Key::Enter => match field {
            _ if desk.keys_field().is_some() => acts.push(Act::KeysDone),
            FieldId::Chat => acts.push(Act::Send),
            FieldId::Join => acts.push(Act::Join),
            FieldId::Browse => {
                desk.typing = None;
                acts.push(Act::Entry(0));
            }
            FieldId::Search | FieldId::Name => desk.typing = None,
        },
        Key::Tab => {
            desk.typing = None;
            (desk.cursor, desk.focus) = (true, Some(Act::Field(field)));
        }
        _ => {
            if let Some(text) = letters {
                f.insert(text);
                desk.touched(field);
            }
        }
    }
}

/// The pointer hides while a controller is in use.
pub fn pointer(desk: Res<Desk>, mut cursors: Query<&mut bevy::window::CursorOptions, With<PrimaryWindow>>) {
    if let Ok(mut cursor) = cursors.single_mut() {
        let show = !matches!(desk.device, Device::Pad(_));
        if cursor.visible != show {
            cursor.visible = show;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_center_size(Vec2::new(x, y), Vec2::new(w, h))
    }

    #[test]
    fn the_cursor_goes_where_one_looks() {
        // Two rows, each with two buttons at its end.
        let all = [at(400.0, 100.0, 800.0, 60.0), at(700.0, 100.0, 36.0, 36.0), at(750.0, 100.0, 36.0, 36.0), at(400.0, 170.0, 800.0, 60.0), at(700.0, 170.0, 36.0, 36.0), at(750.0, 170.0, 36.0, 36.0)];
        let go = |from: usize, way| {
            let others: Vec<Rect> = all.iter().enumerate().filter(|(i, _)| *i != from).map(|(_, r)| *r).collect();
            next(all[from], way, &others).map(|i| if i >= from { i + 1 } else { i })
        };
        assert_eq!(go(0, Direction::Down), Some(3));
        assert_eq!(go(0, Direction::Right), Some(1));
        assert_eq!(go(1, Direction::Right), Some(2));
        assert_eq!(go(1, Direction::Down), Some(4));
        assert_eq!(go(5, Direction::Up), Some(2));
        assert_eq!(go(1, Direction::Left), Some(0));
        assert_eq!(go(3, Direction::Down), None);
        assert_eq!(go(2, Direction::Right), None);
    }
}
