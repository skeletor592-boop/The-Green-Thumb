//! The app around the game: which 3D set is up, where the camera is, and what mouse, keyboard
//! and controller mean on each screen. Decisions are all `Game::act`.

use oz_shell::fit::{fit, set_scale};
use crate::{
    game::{Act, Dev, Field, Game, Mode, Screen},
    bench::Tool,
    hud, lobby, maker::OWN, maker_view, panels, save::{self, Settings}, scene::{self, Bench, Kit, Moves, Quality, Stage}, scenery, shots, table, tags, ui,
};
use bevy::{
    post_process::dof::DepthOfField,
    input::{gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest}, keyboard::{Key, KeyboardInput}, mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit}},
    pbr::ScreenSpaceAmbientOcclusion,
    prelude::*,
    ui::{CalculatedClip, UiSystems},
    window::{PresentMode, PrimaryWindow},
};
use oz_brick::{control::{Ctl, Pad}, level::Place};
use oz_input::bind::Bind;

#[derive(Clone, Copy)]
pub struct Orbit {
    yaw: f32,
    pitch: f32,
    far: f32,
    focus: Vec3,
}

/// How things are being looked at; nothing the game itself cares about.
#[derive(Resource)]
pub struct View {
    /// A controller was touched last, rather than mouse or keys.
    pub pad: bool,
    pub help: bool,
    pretty: bool,
    bench: Orbit,
    drive: Orbit,
    make: Orbit,
    set: Option<Set>,
    /// How much of its distance the camera keeps, with furniture in the way.
    room: f32,
    /// How much higher it looks from, to see over that furniture.
    lift: f32,
    /// Where the pointer is, when the stick moves it.
    pointer: Vec2,
    /// How much of the curtain is still up, for how long it has been, and what it says.
    pub cover: f32,
    waited: f32,
    pub scene: String,
    /// The camera way of looking that `drive` was last set for.
    way: u8,
    /// Which way the machine points, for riding along.
    nose: Vec3,
    /// The run `nose` belongs to.
    turned: u64,
    /// The settings the camera was made with.
    lens: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Set {
    Table,
    /// The level editor: the place, and about how far the course goes.
    Maker(Place, i32),
    /// Level, and the run whose machines stand on it.
    Level(usize, u64),
}

impl View {
    pub fn making(&self) -> bool {
        matches!(self.set, Some(Set::Maker(..)))
    }
}

const PADS: [(GamepadButton, Ctl); 12] = [
    (GamepadButton::South, Ctl::A), (GamepadButton::East, Ctl::B), (GamepadButton::West, Ctl::X), (GamepadButton::North, Ctl::Y),
    (GamepadButton::LeftTrigger, Ctl::LB), (GamepadButton::RightTrigger, Ctl::RB), (GamepadButton::LeftTrigger2, Ctl::LT), (GamepadButton::RightTrigger2, Ctl::RT),
    (GamepadButton::DPadUp, Ctl::DUp), (GamepadButton::DPadDown, Ctl::DDown), (GamepadButton::DPadLeft, Ctl::DLeft), (GamepadButton::DPadRight, Ctl::DRight),
];

pub fn plugin(app: &mut App) {
    if shots::wanted().is_some() { return }
    let mut game = Game::new(save::load_settings());
    game.dev = std::env::var_os("GAPWORKS_DEV").is_some();
    app.insert_resource(game).init_resource::<table::Tints>().init_resource::<panels::Icons>()
        .insert_resource(View { pad: false, help: false, pretty: true, bench: Orbit { yaw: -0.5, pitch: 0.62, far: 38.0, focus: vec3(1.0, 1.0, 0.0) }, drive: Orbit { yaw: -0.75, pitch: 0.38, far: 62.0, focus: Vec3::ZERO }, make: Orbit { yaw: -0.45, pitch: 0.55, far: 95.0, focus: vec3(8.0, 0.0, 0.0) }, set: None, room: 1.0, lift: 0.0, pointer: Vec2::ZERO, cover: 1.0, waited: 0.0, scene: "Gapworks".into(), way: 0, nose: Vec3::X, turned: 0, lens: String::new() })
        .add_systems(Startup, (crate::font::install, tags::setup, words))
        .add_systems(Update, (keep_smooth, oz_engine::small::keep_pace.run_if(|v: Res<View>| v.cover <= 0.0)).chain())
        .add_systems(PreUpdate, (stick_pointer, hop).chain().after(oz_shell::Deaf).before(UiSystems::Focus))
        .add_systems(PostUpdate, fresh.before(TransformSystems::Propagate))
        .add_systems(Update, (tags::curtain, tags::counter, lobby::tick, picture, outlines))
        .add_systems(Update, (press, keys, point, maker_view::point, drive, dress_set, table::draw, maker_view::draw, look, tags::draw, tags::shouts, hud::draw, hud::tick, panels::draw, ui::glow, panels::roll, window).chain());
}

fn ctrl(k: &ButtonInput<KeyCode>) -> bool {
    k.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::SuperLeft, KeyCode::SuperRight])
}

fn round(v: Vec2, dead: f32) -> Vec2 {
    let l = v.length();
    if l <= dead { Vec2::ZERO } else { v / l * ((l - dead) / (1.0 - dead)).min(1.0) }
}

/// On the bench and in menus the left stick moves the pointer and A is its button, so there is
/// nothing a controller cannot reach.
fn stick_pointer(time: Res<Time>, game: Res<Game>, mut v: ResMut<View>, pads: Query<&Gamepad>, mut mouse: ResMut<ButtonInput<MouseButton>>, mut window: Single<&mut Window, With<PrimaryWindow>>, motion: Res<AccumulatedMouseMotion>, keys: Res<ButtonInput<KeyCode>>) {
    let touched = pads.iter().any(|g| g.get_just_pressed().next().is_some() || g.left_stick().length() > 0.5 || g.right_stick().length() > 0.5);
    if touched { v.pad = true } else if motion.delta.length() > 2.0 || keys.get_just_pressed().next().is_some() { v.pad = false }
    if game.driving() { return }
    for g in &pads {
        let s = round(g.left_stick(), game.settings.deadzone);
        if s != Vec2::ZERO {
            let size = window.size();
            let from = window.cursor_position().unwrap_or(if v.pointer == Vec2::ZERO { size * 0.5 } else { v.pointer });
            // Gentle near the middle, quick at the edge.
            v.pointer = (from + vec2(s.x, -s.y) * s.length() * 900.0 * game.settings.pointer * time.delta_secs()).clamp(Vec2::ZERO, size - 1.0);
            window.set_cursor_position(Some(v.pointer));
        }
        if g.just_pressed(GamepadButton::South) { mouse.press(MouseButton::Left) }
        if g.just_released(GamepadButton::South) { mouse.release(MouseButton::Left) }
    }
}

/// Buttons under the pointer.
fn press(mut game: ResMut<Game>, all: Query<(&Interaction, &ui::Does), Changed<Interaction>>) {
    if let Some((_, does)) = all.iter().find(|(i, _)| **i == Interaction::Pressed) {
        let act = does.0.clone();
        // The main menu forgets what was open.
        if act == Act::Go(Screen::Title) { game.save(); game.play = None; game.trying = false; if !game.maker.saved && game.screens.contains(&Screen::Maker) { game.act(Act::Make(crate::maker::Make::Save)) } game.screens.clear() }
        game.act(act);
        if game.screens.is_empty() { game.screens.push(Screen::Title) }
    }
}

fn keys(mut game: ResMut<Game>, mut v: ResMut<View>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>, mut typed: MessageReader<KeyboardInput>, mut window: Single<&mut Window, With<PrimaryWindow>>, mut leave: MessageWriter<oz_shell::Leave>) {
    let hit = |k: KeyCode| keys.just_pressed(k);
    let pad = |b: GamepadButton| pads.iter().any(|g| g.just_pressed(b));
    if game.quit { game.quit = false; leave.write(oz_shell::Leave::Home); return }
    if hit(KeyCode::F11) { game.settings.fullscreen = !game.settings.fullscreen }
    if hit(KeyCode::F12) { return game.act(Act::Dev(Dev::Panel)) }
    if hit(KeyCode::F2) { v.pretty = !v.pretty; v.set = None }
    let want = oz_shell::frame::mode(game.settings.fullscreen);
    if window.mode != want { window.mode = want }
    // Waiting for a key: whatever comes next is the answer.
    if game.listen.is_some() || game.bind.is_some() {
        if hit(KeyCode::Escape) { return game.act(Act::Back) }
        if let Some(c) = game.bind {
            if let Some(k) = keys.get_just_pressed().next() {
                let name = Bind::Key(*k).name();
                if name != "?" { game.settings.set_key(c, &name); game.bind = None; game.version += 1; save::save_settings(&game.settings); }
            }
            return;
        }
        let key = Ctl::ALL.into_iter().find(|c| Bind::parse(game.settings.key(*c)).is_some_and(|b| b.just_pressed(&keys, &mouse)));
        let button = pads.iter().find_map(|g| PADS.iter().find(|(b, _)| g.just_pressed(*b)).map(|x| x.1).or_else(|| {
            [(g.left_stick(), [Ctl::LRight, Ctl::LLeft, Ctl::LUp, Ctl::LDown]), (g.right_stick(), [Ctl::RRight, Ctl::RLeft, Ctl::RUp, Ctl::RDown])].into_iter().find_map(|(s, c)| if s.x > 0.8 { Some(c[0]) } else if s.x < -0.8 { Some(c[1]) } else if s.y > 0.8 { Some(c[2]) } else if s.y < -0.8 { Some(c[3]) } else { None })
        }));
        if let Some(c) = key.or(button) { game.act(Act::Assign(c)) }
        return;
    }
    if game.screen() == Screen::Typing {
        for e in typed.read().filter(|e| e.state.is_pressed()) {
            match &e.logical_key {
                Key::Enter => return game.act(Act::Enter),
                Key::Backspace => game.act(Act::Rub),
                Key::Escape => return game.act(Act::Back),
                Key::Space if game.text.chars().count() < 60 => { game.text.push(' '); game.version += 1 }
                Key::Character(s) if !ctrl(&keys) && game.text.chars().count() < 60 => { game.text.push_str(s); game.version += 1 }
                Key::Character(s) if s.as_str() == "v" => game.act(Act::PasteText),
                _ => {}
            }
        }
        return;
    }
    typed.clear();
    if hit(KeyCode::Escape) || pad(GamepadButton::East) && !game.driving() || pad(GamepadButton::Start) { return game.act(Act::Back) }
    if hit(KeyCode::F1) { return game.act(Act::Help) }
    if game.mode == Mode::Online && game.online.is_some() {
        // Words and cheers, unless the bench wants the key.
        if hit(KeyCode::Enter) { return game.act(Act::Type(Field::Chat)) }
        const CHEER: [KeyCode; 6] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6];
        if !game.building() && let Some(i) = CHEER.iter().position(|k| hit(*k)) { return game.act(Act::Cheer(i as u8)) }
    }
    if game.driving() {
        if hit(KeyCode::KeyC) && !on_key(&game, "C") || pad(GamepadButton::RightThumb) { return game.act(Act::Camera) }
        if game.play.as_ref().is_some_and(|p| p.is_remote()) {
            if hit(KeyCode::Tab) || pad(GamepadButton::DPadRight) && !taken(&game, Ctl::DRight) { game.act(Act::Spectate) }
            if hit(KeyCode::KeyR) && !on_key(&game, "R") || pad(GamepadButton::Select) { game.act(Act::Retry) }
            if hit(KeyCode::KeyH) { v.help = !v.help }
            return;
        }
        if hit(KeyCode::KeyR) || pad(GamepadButton::Select) { game.act(Act::Retry) }
        if hit(KeyCode::Tab) || pad(GamepadButton::DPadDown) && !taken(&game, Ctl::DDown) { game.act(Act::ToBench) }
        if hit(KeyCode::KeyH) { v.help = !v.help }
        return;
    }
    if game.screen() == Screen::Results && (hit(KeyCode::Enter) || hit(KeyCode::Space)) {
        let watched = game.result.as_ref().is_some_and(|r| r.watched);
        return game.act(if watched { Act::ToBench } else { Act::Next });
    }
    if game.making() {
        if let Some(act) = maker_view::shortcut(&game, &keys, pad) { game.act(act) }
        return;
    }
    if !game.building() { return }
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let back = if shift { -1 } else { 1 };
    if ctrl(&keys) {
        for (k, act) in [(KeyCode::KeyZ, if shift { Act::Redo } else { Act::Undo }), (KeyCode::KeyY, Act::Redo), (KeyCode::KeyC, Act::Copy), (KeyCode::KeyV, Act::Paste), (KeyCode::KeyD, Act::Duplicate), (KeyCode::KeyA, Act::SelectAll), (KeyCode::KeyS, Act::Save), (KeyCode::KeyF, Act::Type(Field::FindPart))] {
            if hit(k) { return game.act(act) }
        }
        return;
    }
    // The part under the pointer, colour and all, into the hand.
    if hit(KeyCode::KeyQ) { return game.click(false, true) }
    const DIGITS: [KeyCode; 10] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9, KeyCode::Digit0];
    if let Some(i) = DIGITS.iter().position(|k| hit(*k)) { return game.act(Act::Tool(Tool::ALL[i])) }
    for (k, act) in [
        (KeyCode::KeyR, Act::Turn(1, back)), (KeyCode::KeyT, Act::Turn(2, back)), (KeyCode::KeyY, Act::Turn(0, back)), (KeyCode::KeyM, if shift { Act::MirrorEnds } else { Act::Mirror }), (KeyCode::KeyH, Act::MiddleHere), (KeyCode::KeyN, Act::Fill), (KeyCode::KeyK, Act::Go(Screen::Pieces)), (KeyCode::KeyJ, Act::Flipped(if shift { 2 } else { 0 })), (KeyCode::BracketLeft, Act::Resize(-1)), (KeyCode::BracketRight, Act::Resize(1)), (KeyCode::KeyE, Act::Again), (KeyCode::Numpad1, Act::See(0)), (KeyCode::Numpad3, Act::See(1)), (KeyCode::Numpad7, Act::See(2)), (KeyCode::Numpad0, Act::See(3)), (KeyCode::KeyG, Act::Lift),
        (KeyCode::Delete, Act::Delete), (KeyCode::KeyX, Act::Delete), (KeyCode::Backspace, Act::Delete), (KeyCode::KeyF, Act::Focus), (KeyCode::Space, Act::Test), (KeyCode::F5, Act::Test),
    ] {
        if hit(k) { return game.act(act) }
    }
    if !game.bench.selected.is_empty() && game.bench.tool == Tool::Select && game.bench.hand.is_none() {
        // The way it is seen: right on the keyboard is right on the screen.
        for (k, way) in [(KeyCode::ArrowRight, Vec3::X), (KeyCode::ArrowLeft, Vec3::NEG_X), (KeyCode::ArrowUp, Vec3::NEG_Z), (KeyCode::ArrowDown, Vec3::Z), (KeyCode::PageUp, Vec3::Y), (KeyCode::PageDown, Vec3::NEG_Y)] {
            if hit(k) { return game.act(Act::Shove(along(v.bench.yaw, way))) }
        }
    }
    for (b, act) in [
        (GamepadButton::RightTrigger, Act::Turn(1, 1)), (GamepadButton::LeftTrigger, Act::Turn(2, 1)), (GamepadButton::West, Act::Delete), (GamepadButton::North, Act::Test),
        (GamepadButton::DPadLeft, Act::Undo), (GamepadButton::DPadRight, Act::Redo), (GamepadButton::Select, Act::Mirror), (GamepadButton::RightThumb, Act::Focus),
    ] {
        if pad(b) { return game.act(act) }
    }
    if pad(GamepadButton::DPadDown) || pad(GamepadButton::DPadUp) {
        let i = Tool::ALL.iter().position(|t| *t == game.bench.tool).unwrap_or(0);
        game.act(Act::Tool(Tool::ALL[(i + if pad(GamepadButton::DPadDown) { 1 } else { 9 }) % 10]));
    }
}

/// The grid direction nearest to a direction on the screen.
fn along(yaw: f32, way: Vec3) -> IVec3 {
    let d = Quat::from_rotation_y(yaw) * way;
    if way.y != 0.0 { IVec3::Y * way.y as i32 } else if d.x.abs() >= d.z.abs() { IVec3::X * d.x.signum() as i32 } else { IVec3::Z * d.z.signum() as i32 }
}

/// Whether the machine being driven listens to this key.
fn on_key(game: &Game, key: &str) -> bool {
    Ctl::ALL.into_iter().any(|c| game.settings.key(c) == key && taken(game, c))
}

fn taken(game: &Game, c: Ctl) -> bool {
    game.play.as_ref().is_some_and(|p| p.builds[p.me].channels.iter().any(|ch| ch.plus.contains(&c) || ch.minus.contains(&c)))
}

/// A press on the workbench that has not been let go of yet.
#[derive(Default)]
pub struct Grip {
    /// Where it began, while the Select tool is in use.
    from: Option<Vec2>,
    /// It began on a part; else it draws a box.
    on: bool,
    /// The click waits for the release: it may become a drag of the whole selection.
    later: bool,
    /// How high a line of parts runs.
    line: Option<i32>,
    last: Option<crate::bench::Hit>,
    carrying: bool,
}

/// The box drawn to select what is in it.
#[derive(Component)]
struct Frame;

/// The pointer on the workbench: hover, the main button, dragging and drawing a box.
#[allow(clippy::too_many_arguments)]
fn point(mut commands: Commands, mut game: ResMut<Game>, mut grip: Local<Grip>, window: Single<&Window, With<PrimaryWindow>>, eye: Query<(&Camera, &GlobalTransform), With<Camera3d>>, panels: Query<&Interaction>, mouse: Res<ButtonInput<MouseButton>>, keys: Res<ButtonInput<KeyCode>>, frames: Query<Entity, With<Frame>>, scale: Res<UiScale>) {
    for e in &frames { commands.entity(e).despawn() }
    if !game.building() { *grip = Grip::default(); return }
    let blocked = panels.iter().any(|i| *i != Interaction::None);
    let cursor = window.cursor_position();
    let Some((camera, at)) = eye.iter().next() else { return };
    let ray = cursor.filter(|_| !blocked).and_then(|c| camera.viewport_to_world(at, c).ok());
    let hit = ray.and_then(|r| game.bench.cast(r.origin, *r.direction));
    let stale = hit != grip.last || hit.is_some() && game.bench.ghost.is_empty() && (game.bench.tool == Tool::Build || game.bench.hand.is_some());
    if stale { game.bench.point(hit); grip.last = hit }
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if !blocked && mouse.just_pressed(MouseButton::Left) {
        if game.bench.tool == Tool::Select && game.bench.hand.is_none() && !alt {
            let on = hit.and_then(|h| h.part);
            *grip = Grip { from: cursor, on: on.is_some(), later: on.is_some_and(|id| game.bench.selected.contains(&id)), line: None, last: grip.last, carrying: false };
            if on.is_some() && !grip.later { game.click(shift, false) }
            return;
        }
        grip.line = game.bench.ghost.first().map(|g| g.0.at.y);
        game.click(shift, alt);
        game.bench.point(hit);
        return;
    }
    if let (Some(from), Some(now)) = (grip.from, cursor) {
        let far = from.distance(now) > 9.0;
        if mouse.pressed(MouseButton::Left) {
            if grip.on && far && !grip.carrying && !shift {
                // Pulled away: it comes along.
                grip.carrying = true;
                game.act(Act::Lift);
                game.bench.point(hit);
            } else if !grip.on && far {
                let (lo, hi) = (from.min(now) / scale.0, from.max(now) / scale.0);
                commands.spawn((Frame, GlobalZIndex(4), Node { position_type: PositionType::Absolute, left: px(lo.x), top: px(lo.y), width: px(hi.x - lo.x), height: px(hi.y - lo.y), border: UiRect::all(px(2.0)), ..default() }, BackgroundColor(Color::srgba(1.0, 0.82, 0.15, 0.16)), BorderColor::all(Color::srgb(1.0, 0.82, 0.15))));
            }
            return;
        }
        if grip.carrying {
            game.click(false, false);
            // No room there: back to where it was.
            if game.bench.hand.is_some() { game.bench.cancel(); game.version += 1 }
        } else if grip.on {
            if grip.later { game.click(shift, false) }
        } else if far {
            let (lo, hi) = (from.min(now), from.max(now));
            let ids = game.bench.build.parts.iter().filter(|p| camera.world_to_viewport(at, p.centre()).is_ok_and(|s| s.cmpge(lo).all() && s.cmple(hi).all())).map(|p| p.id).collect();
            game.bench.catch(ids, shift);
        } else { game.click(shift, false) }
        grip.from = None;
        return;
    }
    if !mouse.pressed(MouseButton::Left) { grip.line = None; grip.from = None }
    else if game.settings.drag_place && stale && game.bench.tool == Tool::Build && game.bench.hand.is_none() && !game.bench.ghost.is_empty() {
        // Drawing a line of parts, all as high as the first.
        if game.bench.ghost.iter().all(|g| g.1) && game.bench.ghost.first().map(|g| g.0.at.y) == grip.line { game.click(false, false); game.bench.point(hit) }
    }
}

/// Time passes; the controller, real or keyboard, goes to the machine.
pub fn drive(mut game: ResMut<Game>, time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>, mut moving: Query<(&Moves, &mut Transform)>, ids: Query<Entity, With<Gamepad>>, mut rumble: MessageWriter<GamepadRumbleRequest>) {
    let mut pad = Pad::default();
    if game.driving() {
        let mut more = |c: Ctl, v: f32| if v > pad.get(c) { pad.set(c, v.min(1.0)) };
        for c in Ctl::ALL {
            if Bind::parse(game.settings.key(c)).is_some_and(|b| b.pressed(&keys, &mouse)) { more(c, 1.0) }
        }
        for g in &pads {
            for (b, c) in PADS { more(c, g.get(b).unwrap_or(0.0).max(g.pressed(b) as u8 as f32)) }
            let dead = game.settings.deadzone;
            let (mut l, mut r) = (round(g.left_stick(), dead), round(g.right_stick(), dead));
            if game.settings.swap_sticks { std::mem::swap(&mut l, &mut r) }
            for (v, c) in [(l.y, Ctl::LUp), (-l.y, Ctl::LDown), (l.x, Ctl::LRight), (-l.x, Ctl::LLeft), (r.y, Ctl::RUp), (-r.y, Ctl::RDown), (r.x, Ctl::RRight), (-r.x, Ctl::RLeft)] {
                if v > 0.0 { more(c, v) }
            }
        }
    }
    let shook = game.shake;
    game.tick(time.delta_secs(), pad);
    if game.shake > shook + 0.05 && game.settings.vibration > 0.0 {
        let hard = (game.shake * game.settings.vibration).clamp(0.0, 1.0);
        for gamepad in &ids { rumble.write(GamepadRumbleRequest::Add { gamepad, duration: std::time::Duration::from_millis(160), intensity: GamepadRumbleIntensity { strong_motor: hard, weak_motor: hard * 0.6 } }); }
    }
    if cfg!(not(feature = "audio")) { game.sounds.clear() }
    let run = if on_title(&game) { game.demo.as_ref() } else { game.play.as_ref() };
    let Some(p) = run else { return };
    scene::follow(&p.blend(), &mut moving);
    let Some(best) = game.best.get(&p.level) else { return };
    // Too close, and it would only be in the way.
    let near = best.body(0, p.now.time).is_none_or(|b| b.at.distance(p.body(p.me, 0).at) < 3.5) || p.now.time > best.time;
    for (m, mut at) in &mut moving {
        let Moves::Ghost(i) = m else { continue };
        *at = match best.body(*i, p.now.time) { Some(b) if !near => scene::place(&b), _ => Transform::from_scale(Vec3::ZERO) };
    }
}

/// What has just been put up is where it belongs before anybody sees it.
fn fresh(game: Res<Game>, mut moving: Query<(&Moves, &mut Transform), Added<Moves>>) {
    if moving.is_empty() { return }
    let run = if on_title(&game) { game.demo.as_ref() } else { game.play.as_ref() };
    if let Some(p) = run { scene::follow(&p.blend(), &mut moving) }
}

fn on_title(game: &Game) -> bool {
    game.play.is_none() && game.demo.is_some() && !game.screens.contains(&Screen::Bench) && !game.screens.contains(&Screen::Story) && !game.screens.contains(&Screen::Maker)
}

/// Puts up the set that belongs to the screen, and takes the old one down.
#[allow(clippy::too_many_arguments)]
fn dress_set(mut commands: Commands, game: Res<Game>, mut v: ResMut<View>, mut kit: ResMut<Kit>, mut tints: ResMut<table::Tints>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, old: Query<Entity, With<Stage>>, runs: Query<(Entity, &Moves)>, tied: Query<Entity, With<crate::fx::Line>>, eyes: Query<Entity, With<Camera3d>>) {
    let run = if on_title(&game) { game.demo.as_ref() } else { game.play.as_ref() };
    let making = run.is_none() && game.screens.contains(&Screen::Maker);
    let want = if making {
        // The room is only put up again once the hand is off the piece that made it longer.
        let busy = game.maker.holding() || game.maker.ghost.is_some();
        match v.set { Some(s @ Set::Maker(..)) if busy => s, _ => Set::Maker(game.maker.plan.place, scenery::rooms(&game.maker.plan.level()).iter().fold(0_i32, |h, (_, z, p)| h.wrapping_mul(131).wrapping_add((z / 20.0).ceil() as i32 * 32 + *p as i32))) }
    } else { run.map_or(Set::Table, |p| Set::Level(p.stage, p.id)) };
    let s = &game.settings;
    let lens = format!("{} {} {} {} {} {} {}", s.quality, s.bloom, s.contact_shadows, s.miniature, s.smoothing, s.fov, v.pretty);
    let mut b = Bench { meshes: &mut meshes, materials: &mut materials, images: &mut images };
    if v.set == Some(want) {
        if v.lens != lens {
            // Only the camera is different.
            v.lens = lens;
            for e in &eyes { commands.entity(e).despawn() }
            let place = match (want, run) { (Set::Maker(place, _), _) => place, (Set::Level(..), Some(p)) => p.course.place, _ => Place::Bedroom };
            lens_up(&mut commands, &mut b, s, v.pretty, place, matches!(want, Set::Table | Set::Maker(..)));
        }
        return;
    }
    v.lens = lens;
    let was = v.set.replace(want);
    let put_up = |commands: &mut Commands, kit: &mut Kit, b: &mut Bench, tints: &mut table::Tints, p: &crate::play::Play| {
        for (i, build) in p.builds.iter().enumerate() {
            for (part, body) in scene::machine(commands, kit, b, build, i) {
                let q = &build.parts[part];
                table::stickers(commands, b, tints, q, scene::Half(i, part, 0), Transform::from_translation(q.at.as_vec3()).with_rotation(q.orient().quat()), body);
            }
        }
        if s.ghost && !p.is_remote() && p.pilot.is_none() && let Some(best) = game.best.get(&p.level) { scene::ghost(commands, kit, b, best) }
    };
    if let (Some(Set::Level(a, _)), Set::Level(c, _), Some(p)) = (was, want, run) && a == c {
        // Another go on the same level: only the machine is new.
        for (e, m) in &runs { if matches!(m, Moves::Body(..) | Moves::Ghost(_)) { commands.entity(e).despawn() } }
        for e in &tied { commands.entity(e).despawn() }
        put_up(&mut commands, &mut kit, &mut b, &mut tints, p);
        v.drive.focus = p.now.focus[p.me];
        return;
    }
    for e in &old { commands.entity(e).despawn() }
    if !matches!((was, want), (Some(Set::Maker(..)), Set::Maker(..))) {
        (v.cover, v.waited) = (1.0, 0.0);
        v.scene = match (want, run) { (Set::Level(..), Some(_)) if was.is_none() || on_title(&game) => "Gapworks".into(), (Set::Level(..), Some(p)) => p.course.name.to_string(), (Set::Maker(..), _) => "Level editor".into(), _ => "Workbench".into() };
    }
    let place = match (want, run) {
        (Set::Maker(place, _), _) => {
            let level = game.maker.plan.level();
            scene::room(&mut commands, &mut kit, &mut b, &level, &scenery::around(&level, OWN as u32));
            place
        }
        (Set::Level(n, _), Some(p)) => {
            let level = &*p.course;
            scene::stage(&mut commands, &mut kit, &mut b, level, n as u32);
            put_up(&mut commands, &mut kit, &mut b, &mut tints, p);
            v.drive.focus = p.now.focus[p.me];
            level.place
        }
        _ => { table::set(&mut commands, &mut kit, &mut b, &mut tints); Place::Bedroom }
    };
    lens_up(&mut commands, &mut b, s, v.pretty, place, want == Set::Table || making);
}

/// The camera for everything that is written, which stays sharp whatever the world is drawn with.
fn words(mut commands: Commands) {
    commands.spawn(oz_engine::small::words(20));
}

fn keep_smooth(game: Res<Game>, mut share: ResMut<oz_engine::small::Share>) {
    let want = oz_engine::small::Share { chosen: 1.0, auto: game.settings.keep_smooth };
    share.set_if_neq(want);
}

fn lens_up(commands: &mut Commands, b: &mut Bench, s: &Settings, pretty: bool, place: Place, working: bool) {
    let soft = if working { s.miniature.min(0.12) } else { s.miniature };
    let eye = scene::eye(b, &scenery::mood(place), Quality { bloom: if s.bloom { 1.0 } else { 0.0 }, miniature: soft }, 40.0);
    let camera = commands.spawn((Stage, oz_engine::small::Small, Camera3d::default(), Projection::Perspective(PerspectiveProjection { fov: s.fov.to_radians(), near: 0.5, far: 5000.0, ..default() }), Transform::default(), eye)).id();
    let mut camera = commands.entity(camera);
    let (plain, finest) = (!pretty || s.quality == save::QUALITY_LOW, s.smoothing == save::edges::BEST);
    if plain { camera.remove::<DepthOfField>(); }
    if plain || finest || !s.contact_shadows { camera.remove::<ScreenSpaceAmbientOcclusion>(); }
    match s.smoothing {
        save::edges::OFF => {}
        save::edges::FAST => { camera.insert(bevy::anti_alias::fxaa::Fxaa::default()); }
        _ => { camera.insert(Msaa::Sample4); }
    }
}

/// Picture settings that can change without a new camera.
fn picture(game: Res<Game>, mut lights: Query<&mut DirectionalLight>, mut eyes: Query<(Entity, Option<&mut bevy::render::view::ColorGrading>), With<Camera3d>>, mut commands: Commands) {
    let bright = game.settings.brightness.max(0.1).log2() * 1.6;
    for mut l in &mut lights { if l.shadow_maps_enabled != game.settings.shadows { l.shadow_maps_enabled = game.settings.shadows } }
    for (e, grade) in &mut eyes {
        match grade {
            Some(mut g) => if g.global.exposure != bright { g.global.exposure = bright },
            None => { commands.entity(e).insert(bevy::render::view::ColorGrading::default()); }
        }
    }
}

/// Every button has an edge: seen under the pointer, and always with solid menus.
fn outlines(mut commands: Commands, game: Res<Game>, fresh: Query<Entity, Added<ui::Does>>) {
    for e in &fresh { commands.entity(e).insert(Outline::new(px(2.0), px(-2.0), if game.settings.contrast { ui::INK } else { Color::NONE })); }
}

/// Where one was among the buttons.
#[derive(Default)]
struct Hops {
    /// Until a held direction goes on.
    held: f32,
    /// Buttons are being chosen with a D-pad or keys, not pointed at.
    by_hand: bool,
    /// Enter holds the button down.
    entered: bool,
    screen: Option<Screen>,
    /// Frames that a new screen's buttons still have to stay where they are, to be in place.
    settling: u8,
    spots: Vec<Vec2>,
    arriving: bool,
    /// What was chosen on each screen, to be there again on the way back.
    left_at: std::collections::HashMap<Screen, Vec2>,
}

/// In menus the D-pad and arrow keys jump from button to button; Enter presses. A new screen has
/// one chosen already.
fn hop(game: Res<Game>, time: Res<Time<Real>>, mut hops: Local<Hops>, motion: Res<AccumulatedMouseMotion>, mut v: ResMut<View>, keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, mut mouse: ResMut<ButtonInput<MouseButton>>, mut window: Single<&mut Window, With<PrimaryWindow>>, all: Query<(&ComputedNode, &UiGlobalTransform, Option<&CalculatedClip>, &InheritedVisibility, &ui::Does)>) {
    const SETTLING: u8 = 3;
    let hops = &mut *hops;
    if motion.delta != Vec2::ZERO { hops.by_hand = false }
    if keys.get_just_pressed().next().is_some() || pads.iter().any(|g| g.get_just_pressed().next().is_some()) { hops.by_hand = true }
    // (Wherever the press has led: what is never let go cannot be pressed again.)
    if hops.entered && !keys.pressed(KeyCode::Enter) { hops.entered = false; mouse.release(MouseButton::Left) }
    if game.building() || game.driving() || game.making() || game.listen.is_some() || game.bind.is_some() { return }
    let typing = game.screen() == Screen::Typing;
    let pad = |b: GamepadButton| pads.iter().any(|g| g.just_pressed(b));
    let key = |k: KeyCode| !typing && keys.just_pressed(k);
    if !typing && !matches!(game.screen(), Screen::Results | Screen::Room) {
        if key(KeyCode::Enter) { mouse.press(MouseButton::Left); hops.entered = true }
    }
    let down = |b: GamepadButton, k: KeyCode| (pads.iter().any(|g| g.pressed(b)) || !typing && keys.pressed(k)) as i32 as f32;
    let fresh = [GamepadButton::DPadRight, GamepadButton::DPadLeft, GamepadButton::DPadDown, GamepadButton::DPadUp].into_iter().any(pad) || [KeyCode::ArrowRight, KeyCode::ArrowLeft, KeyCode::ArrowDown, KeyCode::ArrowUp].into_iter().any(key);
    let way = vec2(down(GamepadButton::DPadRight, KeyCode::ArrowRight) - down(GamepadButton::DPadLeft, KeyCode::ArrowLeft), down(GamepadButton::DPadDown, KeyCode::ArrowDown) - down(GamepadButton::DPadUp, KeyCode::ArrowUp));
    let screen = game.screen();
    if hops.screen != Some(screen) { (hops.screen, hops.settling) = (Some(screen), SETTLING) }
    if hops.settling > 0 {
        let spots: Vec<Vec2> = all.iter().map(|b| b.1.translation).collect();
        if spots == hops.spots { hops.settling -= 1 } else { (hops.settling, hops.spots) = (SETTLING, spots) }
    }
    let arrived = hops.by_hand && std::mem::replace(&mut hops.arriving, hops.settling > 0) && hops.settling == 0;
    let held = &mut hops.held;
    if way == Vec2::ZERO { *held = 0.0; if !arrived { return } }
    // Held down it goes on by itself, after a moment.
    *held = if fresh { 0.42 } else { *held - time.delta_secs() };
    if !fresh && !arrived && *held > 0.0 { return }
    if !fresh && !arrived { *held = 0.11 }
    let from = window.physical_cursor_position().unwrap_or(window.physical_size().as_vec2() * vec2(0.5, 0.1));
    let seen = || all.iter().filter(|(_, at, clip, see, _)| see.get() && clip.is_none_or(|c| c.contains_point(at.translation)));
    let spots: Vec<Vec2> = seen().map(|(_, at, ..)| at.translation).collect();
    let over = seen().any(|(node, at, ..)| ((from - at.translation).abs() * 2.0).cmple(node.size()).all());
    // (BACK in the heading is never what one came for. CARRY ON further down goes back too, and is.)
    let heading = first_spot(&seen().filter(|b| b.4.0 == Act::Back).map(|b| b.1.translation).collect::<Vec<_>>());
    let first = || first_spot(&spots.iter().copied().filter(|p| Some(*p) != heading).collect::<Vec<_>>()).or(heading);
    let next = if arrived { hops.left_at.get(&screen).copied().filter(|p| spots.contains(p)).or_else(first) } else if over { next_spot(from, way, &spots) } else { first() };
    if let Some(p) = next {
        hops.left_at.insert(screen, p);
        let p = p / window.scale_factor();
        v.pointer = p;
        window.set_cursor_position(Some(p));
    }
}

/// Where to begin when the pointer is on nothing: top left, as one reads.
fn first_spot(spots: &[Vec2]) -> Option<Vec2> {
    spots.iter().copied().min_by(|a, b| (a.y + a.x * 0.3).total_cmp(&(b.y + b.x * 0.3)))
}

/// The nearest spot that way; what lies straight ahead counts as nearer.
fn next_spot(from: Vec2, way: Vec2, spots: &[Vec2]) -> Option<Vec2> {
    let cost = |p: &Vec2| { let d = *p - from; let on = d.dot(way); (on > 6.0).then(|| on + (d - way * on).length() * 2.5) };
    spots.iter().filter_map(|p| cost(p).map(|c| (c, *p))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}

fn look(mut game: ResMut<Game>, mut v: ResMut<View>, time: Res<Time>, mouse: Res<ButtonInput<MouseButton>>, keys: Res<ButtonInput<KeyCode>>, motion: Res<AccumulatedMouseMotion>, wheel: Res<AccumulatedMouseScroll>, pads: Query<&Gamepad>, panels: Query<&Interaction>, ready: Res<scene::Ready>, shell: Res<oz_shell::curtain::Curtain>, mut eye: Query<(&mut Transform, Option<&mut DepthOfField>), With<Camera3d>>) {
    let dt = time.delta_secs();
    if v.cover > 0.0 {
        // Long enough for the new set to ask for its shaders, and never for ever.
        v.waited += dt;
        if v.waited > 0.25 && ready.calm() > 3 || v.waited > 8.0 { v.cover = if shell.open() { (v.cover - dt.min(0.05) * 3.5).max(0.0) } else { 0.0 } }
    }
    let table = v.set == Some(Set::Table);
    let make = v.making();
    let blocked = panels.iter().any(|i| *i != Interaction::None);
    let title = on_title(&game);
    let s = game.settings.clone();
    let flip = vec2(if s.invert_x { -1.0 } else { 1.0 }, if s.invert_y { -1.0 } else { 1.0 });
    let steady = game.right_stick_taken();
    let mut o = if table { v.bench } else if make { v.make } else { v.drive };
    let playing = game.building() || game.driving() || game.making();
    let mut turn = Vec2::ZERO;
    if playing {
        let middle = mouse.pressed(MouseButton::Middle) || mouse.pressed(MouseButton::Right) && keys.pressed(KeyCode::ShiftLeft);
        if make {
            // Over the ground, the way it is seen.
            let (right, on) = (Quat::from_rotation_y(o.yaw) * Vec3::X, Quat::from_rotation_y(o.yaw) * Vec3::NEG_Z);
            if middle { o.focus += (-right * motion.delta.x + on * motion.delta.y) * o.far * 0.0011 * s.pan }
            let held = |k: KeyCode| keys.pressed(k) as u8 as f32;
            if !ctrl(&keys) { o.focus += (right * (held(KeyCode::KeyD) - held(KeyCode::KeyA)) + on * (held(KeyCode::KeyW) - held(KeyCode::KeyS))) * o.far * 0.9 * dt }
        }
        if middle && table {
            let right = Quat::from_rotation_y(o.yaw) * Vec3::X;
            o.focus += (-right * motion.delta.x + Vec3::Y * motion.delta.y) * o.far * 0.0011 * s.pan;
        } else if mouse.pressed(MouseButton::Right) && !(make && middle) || !table && !make && mouse.pressed(MouseButton::Left) { turn += motion.delta * 0.005 }
        for g in &pads {
            let r = round(g.right_stick(), s.deadzone);
            if table || make || !steady { turn += vec2(r.x, -r.y) * 2.2 * dt }
            if table || make { o.far *= 1.0 + (g.get(GamepadButton::LeftTrigger2).unwrap_or(0.0) - g.get(GamepadButton::RightTrigger2).unwrap_or(0.0)) * 1.4 * dt }
        }
        if !blocked { o.far *= 0.9_f32.powf(wheel.delta.y * s.zoom / if wheel.unit == MouseScrollUnit::Pixel { 60.0 } else { 1.0 }) }
    }
    game.looked += turn.length();
    turn *= flip * s.orbit;
    o.yaw -= turn.x;
    o.pitch += turn.y;
    if table {
        o.pitch = o.pitch.clamp(-0.02, 1.5);
        o.far = o.far.clamp(8.0, 80.0);
        o.focus = o.focus.clamp(vec3(-24.0, -4.0, -14.0), vec3(24.0, 22.0, 14.0));
        if std::mem::take(&mut game.focus) {
            let b = &game.bench;
            let picked: Vec<Vec3> = b.build.parts.iter().filter(|p| b.selected.is_empty() || b.selected.contains(&p.id)).map(|p| p.centre()).collect();
            if !picked.is_empty() { o.focus = picked.iter().sum::<Vec3>() / picked.len() as f32 }
        }
        if let Some(i) = game.see.take() { (o.yaw, o.pitch) = [(std::f32::consts::FRAC_PI_2, 0.0), (0.0, 0.0), (0.0, 1.5), (-0.5, 0.62)][i as usize % 4] }
        v.bench = o;
    } else if make {
        o.pitch = o.pitch.clamp(0.05, 1.5);
        o.far = o.far.clamp(15.0, 300.0);
        if std::mem::take(&mut game.focus) && let Some(p) = game.maker.piece() { o.focus = p.middle() }
        if let Some(x) = game.maker.visit.take() { o.focus = vec3(x, game.maker.plan.pieces.iter().filter(|p| (p.at[0] - x).abs() < 20.0).map(|p| p.at[1]).fold(0.0, f32::max), 0.0) }
        let end = game.maker.plan.pieces.iter().map(|p| p.at[0]).fold(0.0, f32::max);
        o.focus = o.focus.clamp(vec3(-45.0, -14.0, -40.0), vec3(end + 40.0, 45.0, 40.0));
        // Only when it matters, so that the panels are not laid out for nothing.
        let was = game.maker.behind();
        game.bypass_change_detection().maker.looking = o.focus.x;
        if game.maker.behind() != was { game.maker.version += 1 }
        v.make = o;
    } else {
        o.pitch = o.pitch.clamp(0.05, 1.4);
        o.far = o.far.clamp(18.0, 140.0);
        // Behind the scenery on the far side there is nothing to see.
        let chase = !title && game.camera == 0 && game.play.as_ref().is_some_and(|p| p.is_contest());
        o.yaw = if chase { (o.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI } else { o.yaw.clamp(-1.9, 1.5) };
        let run = if title { game.demo.as_ref() } else { game.play.as_ref() };
        let way = if title { 0 } else { game.camera };
        if v.way != way {
            v.way = way;
            (o.yaw, o.pitch, o.far) = [(-0.75, 0.38, 62.0), (0.0, 0.14, 62.0), (-0.3, 1.15, 78.0), (-0.75, 0.38, 62.0), (-0.3, 0.5, 90.0)][way as usize % 5];
        }
        if let Some(p) = run.filter(|_| way == 4) {
            // Stands still and sees it all.
            let (a, b) = if p.course.ring > 0.0 { let out = Vec3::X * p.course.ring * 1.6; (p.course.start - out, p.course.start + out) } else { (p.course.start, p.course.goal.lo) };
            o.focus = o.focus.lerp((a + b) * 0.5, 1.0 - (-4.0 * dt).exp());
            if p.now.time < 0.1 { o.far = ((b.x - a.x).abs() * 0.95 + 45.0).min(140.0) }
        } else if let Some(p) = run {
            let me = p.focus(p.me);
            // In a fight whoever is closest belongs in the picture too.
            let near = (0..p.builds.len()).filter(|m| p.is_battle() && *m != p.me && !p.now.fell[*m]).map(|m| p.focus(m)).min_by(|a, b| a.distance_squared(me).total_cmp(&b.distance_squared(me))).filter(|n| n.distance(me) < 45.0);
            let want = near.map_or(me, |n| me.lerp(n, 0.3)).max(vec3(-60.0, -43.0, -60.0));
            o.focus = o.focus.lerp(want, 1.0 - (-(12.0 - 9.0 * s.cam_ease) * dt).exp());
        }
        v.drive = o;
        o.far *= s.cam_distance;
        if let Some(p) = game.play.as_ref().filter(|_| chase) {
            // Behind the machine, wherever it is heading; looking around is on top of that.
            let nose = (p.body(p.me, 0).rot * Vec3::X * vec3(1.0, 0.0, 1.0)).normalize_or(v.nose);
            let nose = if (p.body(p.me, 0).rot * Vec3::Y).y > 0.2 { nose } else { v.nose };
            if v.turned != p.id { (v.turned, v.nose) = (p.id, nose) }
            v.nose = v.nose.lerp(nose, 1.0 - (-3.2 * dt).exp()).normalize_or(nose);
            o.yaw = (-v.nose.x).atan2(-v.nose.z) + v.drive.yaw + 0.75;
            o.far *= 0.74;
            o.focus += v.nose * 7.0 + Vec3::Y;
        } else { o.focus += vec3(6.0, 1.0, 0.0) }
        if title { (o.yaw, o.pitch, o.far) = (-0.6 + (game.clock * 0.07).sin() * 0.3, 0.3, 58.0); o.focus.x -= 10.0; }
    }
    // Down among the furniture something may stand in the way: look from higher up, and only
    // come closer when that does not help either.
    let from = |pitch: f32| vec3(o.yaw.sin() * pitch.cos(), pitch.sin(), o.yaw.cos() * pitch.cos());
    let (mut room, mut lift) = (1.0_f32, 0.0_f32);
    let sim = if title || table || make { None } else { game.play.as_ref().and_then(|p| p.sim.as_ref()) };
    if let Some(sim) = sim.filter(|s| o.focus.y < s.level.floor || s.contest.is_some() && game.camera == 0) {
        // Three looks side by side, so that a chair leg counts before it is right in front.
        let side = vec3(o.yaw.cos(), 0.0, -o.yaw.sin()) * 1.5;
        let clear = |lift: f32| [-1.0, 0.0, 1.0].into_iter().map(|s| sim.sight(o.focus + vec3(-6.0, 1.0, 0.0), o.focus + side * s + from((o.pitch + lift).min(1.45)) * o.far)).fold(1.0_f32, f32::min);
        let best = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].into_iter().map(|l| (clear(l), l)).reduce(|a, b| if b.0 > a.0 + 0.05 { b } else { a }).unwrap_or((1.0, 0.0));
        room = if best.0 > 0.98 { 1.0 } else { (best.0 * 0.94).max(26.0 / o.far) }.min(1.0);
        lift = best.1;
    }
    v.room += (room - v.room) * (1.0 - (-dt * if room < v.room { 10.0 } else { 2.5 }).exp());
    v.lift += (lift - v.lift) * (1.0 - (-dt * 5.0).exp());
    if !table && !make { o.far *= v.room }
    let shake = if s.calm || table || make { Vec3::ZERO } else { let t = time.elapsed_secs(); vec3((t * 71.0).sin(), (t * 57.0).sin(), (t * 63.0).cos()) * (game.shake * game.shake * s.shake * 1.6) };
    if let Some(p) = game.play.as_ref().filter(|p| !title && !table && !make && game.camera == 3 && p.now.fell.get(p.me) != Some(&true)) {
        // Riding along: just behind and above the receiver, looking where it points.
        let body = p.builds[p.me].parts.iter().position(|q| q.def().device == Some(oz_brick::part::Device::Receiver)).map_or(0, |i| p.body_of[p.me][i][0]);
        let nose = (p.body(p.me, body).rot * Vec3::X * vec3(1.0, 0.6, 1.0)).normalize_or(Vec3::X);
        v.nose = v.nose.lerp(nose, 1.0 - (-8.0 * dt).exp()).normalize_or(Vec3::X);
        let at = p.focus(p.me) - v.nose * 5.0 * s.cam_distance + Vec3::Y * 4.2;
        for (mut t, dof) in &mut eye {
            *t = Transform::from_translation(at + shake).looking_at(at + v.nose * 20.0 - Vec3::Y * 3.5, Vec3::Y);
            if let Some(mut d) = dof { d.focal_distance = 16.0 }
        }
        return;
    }
    let out = from(if table || make { o.pitch } else { (o.pitch + v.lift).min(1.45) });
    for (mut at, dof) in &mut eye {
        *at = Transform::from_translation(o.focus + out * o.far + shake).looking_at(o.focus, Vec3::Y);
        if let Some(mut d) = dof { d.focal_distance = o.far }
    }
}

/// What menus are drawn for, and the benches, where three panels stand side by side.
const DRAWN_FOR: Vec2 = Vec2::new(1360.0, 800.0);
const BENCH_DRAWN_FOR: Vec2 = Vec2::new(1600.0, 900.0);

/// Settings that belong to the window.
fn window(game: Res<Game>, mut window: Single<&mut Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let drawn_for = if game.building() || game.making() { BENCH_DRAWN_FOR } else { DRAWN_FOR };
    set_scale(&mut scale, fit(&window, drawn_for) * game.settings.ui_scale);
    let sync = if game.settings.vsync { PresentMode::AutoVsync } else { PresentMode::AutoNoVsync };
    if window.present_mode != sync { window.present_mode = sync }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_find_the_next_button() {
        let grid: Vec<Vec2> = (0..12).map(|i| vec2((i % 3) as f32 * 100.0, (i / 3) as f32 * 50.0)).collect();
        assert_eq!(next_spot(grid[4], Vec2::X, &grid), Some(grid[5]));
        assert_eq!(next_spot(grid[4], Vec2::Y, &grid), Some(grid[7]));
        assert_eq!(next_spot(grid[4], Vec2::NEG_Y, &grid), Some(grid[1]));
        assert_eq!(next_spot(grid[5], Vec2::X, &grid), None, "nothing further right");
        // From between things, straight ahead beats a little nearer but far aside.
        assert_eq!(next_spot(vec2(100.0, -40.0), Vec2::Y, &grid), Some(grid[1]));
    }
}
