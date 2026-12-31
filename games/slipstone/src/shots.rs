//! Drives the game from a script, for pictures and for checking screens without hands:
//! `SLIPSTONE_SCRIPT="wait 1; key Enter; shot title" SLIPSTONE_SHOTS=dir slipstone`.
//! One frame is a thirtieth of a second here however long it takes to draw.

use crate::{
    campaign,
    controls::Hold,
    race::{Launch, Racer, Source, demo_pilot},
    save::Settings,
};
use bevy::{
    input::{InputSystems, gamepad::{RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent}},
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
    time::TimeUpdateStrategy,
};
use oz_input::bind::KEYS;
use std::{collections::VecDeque, path::PathBuf, time::Duration};

#[derive(Resource)]
pub struct Script {
    steps: VecDeque<Vec<String>>,
    wait: u32,
    held: Vec<(KeyCode, u32)>,
    dir: PathBuf,
    /// (Its name, when each frame began, the work done before.)
    bench: Option<(String, Vec<std::time::Instant>, f32)>,
    watch: Option<(String, u32, u32)>,
    aerial: bool,
    /// Frames of mashing left, and the dice for it.
    monkey: (u32, u32),
    /// The stretch the pilot was put on last, while it rolls all of them.
    cruise: Option<u32>,
}

pub fn install(app: &mut App) {
    let Ok(script) = std::env::var("SLIPSTONE_SCRIPT") else { return };
    let steps = script.split(';').map(|s| s.split_whitespace().map(String::from).collect::<Vec<_>>()).filter(|s| !s.is_empty()).collect();
    let dir = std::env::var_os("SLIPSTONE_SHOTS").map_or_else(|| PathBuf::from("."), PathBuf::from);
    // (Nobody is looking at the window, but the frames still have to come.)
    app.insert_resource(bevy::winit::WinitSettings { focused_mode: bevy::winit::UpdateMode::Continuous, unfocused_mode: bevy::winit::UpdateMode::Continuous });
    app.insert_resource(Script { steps, wait: 5, held: Vec::new(), dir, bench: None, watch: None, aerial: false, monkey: (0, 1), cruise: None })
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / 30.0)))
        .add_systems(PreUpdate, play.after(InputSystems).before(crate::controls::read_menu).before(bevy::ui::UiSystems::Focus))
        .add_systems(PostUpdate, above.before(TransformSystems::Propagate));
}

/// Keys are being mashed: nothing that leaves the game or this computer.
pub static MASHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The whole map from the air.
fn above(script: Res<Script>, stage: Res<crate::stage::Stage>, mut eyes: Query<&mut Transform, With<Camera3d>>) {
    if script.aerial {
        let course = &stage.course;
        for mut eye in &mut eyes {
            *eye = Transform::from_translation(course.centre + Vec3::new(0.35, 0.95, 1.0) * course.reach * 1.05).looking_at(course.centre, Vec3::Y);
        }
    }
}

/// Milliseconds all processors together have spent on this program, however busy the rest was.
fn work() -> f32 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let after = stat.rsplit(')').next().unwrap_or_default();
    after.split_whitespace().skip(11).take(2).filter_map(|n| n.parse::<f32>().ok()).sum::<f32>() * 10.0
}

fn play(
    mut commands: Commands,
    (mut mouse, mut motion, mut scroll, mut panes): (ResMut<ButtonInput<MouseButton>>, ResMut<bevy::input::mouse::AccumulatedMouseMotion>, ResMut<bevy::input::mouse::AccumulatedMouseScroll>, Query<&mut Window>),
    mut script: ResMut<Script>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut launch: MessageWriter<Launch>,
    mut racers: Query<&mut Racer>,
    mut settings: ResMut<Settings>,
    mut exit: MessageWriter<AppExit>,
    mut plug: MessageWriter<bevy::input::gamepad::GamepadConnectionEvent>,
    mut keyboard: MessageWriter<bevy::input::keyboard::KeyboardInput>,
    windows: Query<Entity, With<Window>>,
    mut race: ResMut<crate::race::Run>,
) {
    let mut up = Vec::new();
    for (key, left) in &mut script.held {
        *left = left.saturating_sub(1);
        if *left == 0 {
            up.push(*key);
        }
    }
    script.held.retain(|(_, left)| *left > 0);
    for key in up {
        keys.release(key);
    }
    if let Some(last) = script.cruise {
        commands.queue(move |world: &mut World| {
            let now = world.resource::<crate::endless::Trek>().stretch();
            let going = world.resource::<crate::race::Run>().phase != crate::race::Phase::Count(999.0);
            if now != last && going {
                world.resource_mut::<Script>().cruise = Some(now);
                crate::endless::autopilot(world);
            }
        });
    }
    if script.monkey.0 > 0 {
        script.monkey.0 -= 1;
        let mut roll = |most: usize| {
            script.monkey.1 = script.monkey.1.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (script.monkey.1 >> 16) as usize % most
        };
        // The mouse too, all over the window.
        if roll(3) == 0 && let Ok(mut pane) = panes.single_mut() {
            let size = pane.size();
            let was = pane.cursor_position().unwrap_or(size * 0.5);
            let to = if roll(6) == 0 { Vec2::new(roll(1000) as f32, roll(1000) as f32) * 0.001 * size } else { was + Vec2::new(roll(61) as f32 - 30.0, roll(61) as f32 - 30.0) };
            motion.delta = to - was;
            pane.set_cursor_position(Some(to.clamp(Vec2::ONE, size - 2.0)));
        }
        if roll(6) == 0 {
            let button = [MouseButton::Left, MouseButton::Left, MouseButton::Right, MouseButton::Middle][roll(4)];
            if mouse.pressed(button) { mouse.release(button) } else { mouse.press(button) }
        }
        if roll(12) == 0 {
            scroll.delta.y = roll(3) as f32 - 1.0;
        }
        if roll(4) == 0 {
            use KeyCode as K;
            // (What moves about comes up more than once.)
            const KEYS: [KeyCode; 42] = [K::ControlLeft, K::AltLeft, K::KeyB, K::KeyG, K::KeyD, K::KeyY, K::PageUp, K::Numpad7, K::ArrowUp, K::ArrowDown, K::ArrowLeft, K::ArrowRight, K::ArrowUp, K::ArrowDown, K::ArrowDown, K::ArrowRight, K::Enter, K::Enter, K::Enter, K::Enter, K::Space, K::Space, K::KeyW, K::KeyW, K::KeyA, K::KeyD, K::KeyS, K::KeyR, K::KeyQ, K::KeyE, K::KeyF, K::KeyT, K::KeyX, K::KeyZ, K::KeyC, K::KeyV, K::Tab, K::Period, K::Comma, K::ShiftLeft, K::Escape, K::Delete];
            let (key, long) = (KEYS[roll(KEYS.len())], roll(12) as u32 + 1);
            if !script.held.iter().any(|h| h.0 == key) {
                keys.press(key);
                script.held.push((key, long));
            }
        }
    }
    if let Some((name, left, n)) = &mut script.watch {
        let (name, at) = (name.clone(), *n);
        (*left, *n) = (left.saturating_sub(1), *n + 1);
        if *left == 0 {
            script.watch = None;
        }
        if at % 2 == 0 {
            commands.spawn(Screenshot::primary_window()).observe(move |shot: On<ScreenshotCaptured>| {
                let Some(data) = shot.event().image.data.as_ref() else { return error!("no picture to watch") };
                // (The middle half, where the numbers are not.)
                let (n, mut sum, mut top) = (data.len(), 0u64, 0u8);
                for px in data[n / 4..n * 3 / 4].chunks_exact(4).step_by(7) {
                    let v = px[0].max(px[1]).max(px[2]);
                    (sum, top) = (sum + v as u64, top.max(v));
                }
                let mean = sum as f32 / (n / 2 / 28).max(1) as f32;
                if std::env::var_os("SLIPSTONE_LIGHT").is_some() {
                    eprintln!("LIGHT {name} {at}: {mean:.1} {top}");
                }
                if mean < 6.0 || top < 40 {
                    eprintln!("BLACK {name} frame {at}: mean {mean:.1}, brightest {top}");
                }
            });
        }
    }
    if let Some(b) = &mut script.bench {
        b.1.push(std::time::Instant::now());
    }
    if script.wait > 0 {
        script.wait -= 1;
        return;
    }
    if let Some((name, began, before)) = script.bench.take() {
        let mut each: Vec<f32> = began.windows(2).map(|w| (w[1] - w[0]).as_secs_f32() * 1000.0).collect();
        each.sort_by(f32::total_cmp);
        eprintln!("BENCH {name}: {:.1} ms a frame, one in ten over {:.1}, {:.1} ms of work", each[each.len() / 2], each[each.len() * 9 / 10], (work() - before) / each.len() as f32);
    }
    let Some(step) = script.steps.pop_front() else {
        exit.write(AppExit::Success);
        return;
    };
    let word = |i: usize| step.get(i).map_or("", String::as_str);
    let number = |i: usize| word(i).parse::<f32>().unwrap_or(0.0);
    let named = |name: &str| if name == "Escape" { Some(KeyCode::Escape) } else { KEYS.iter().find(|(k, _)| format!("{k:?}").eq_ignore_ascii_case(name)).map(|(k, _)| *k) };
    match word(0) {
        "wait" => script.wait = (number(1) * 30.0) as u32,
        // `key Enter`, or held: `key KeyW 2`.
        "key" => {
            if let Some(key) = named(word(1)) {
                keys.press(key);
                script.held.push((key, (number(2) * 30.0) as u32 + 1));
                if number(2) == 0.0 {
                    script.wait = 2;
                }
            } else {
                error!("no key called {}", word(1));
            }
        }
        // `mouse 640 300`: there at once. `press`, `let` a button; `wheel 1`.
        "mouse" => {
            if let Ok(mut pane) = panes.single_mut() {
                let to = Vec2::new(number(1), number(2));
                motion.delta = to - pane.cursor_position().unwrap_or(to);
                pane.set_cursor_position(Some(to));
            }
            script.wait = 1;
        }
        "press" | "let" => {
            let button = match word(1) { "right" => MouseButton::Right, "middle" => MouseButton::Middle, _ => MouseButton::Left };
            if word(0) == "press" { mouse.press(button) } else { mouse.release(button) }
            script.wait = 1;
        }
        "wheel" => scroll.delta.y = number(1),
        "page" => {
            let name = word(1).to_string();
            commands.queue(move |world: &mut World| eprintln!("PAGE {name}: {}", world.resource::<crate::menus::Pages>().told()));
            script.wait = 1;
        }
        "editor" => {
            let name = word(1).to_string();
            commands.queue(move |world: &mut World| eprintln!("EDITOR {name}: {}", world.resource::<crate::editor::Editor>().told()));
            script.wait = 1;
        }
        // The Enter key as text fields hear it.
        "enter" => {
            if let Ok(window) = windows.single() {
                keyboard.write(bevy::input::keyboard::KeyboardInput { key_code: KeyCode::Enter, logical_key: bevy::input::keyboard::Key::Enter, state: bevy::input::ButtonState::Pressed, text: None, repeat: false, window });
                keyboard.write(bevy::input::keyboard::KeyboardInput { key_code: KeyCode::Enter, logical_key: bevy::input::keyboard::Key::Enter, state: bevy::input::ButtonState::Released, text: None, repeat: false, window });
            }
            script.wait = 2;
        }
        "type" => {
            if let Ok(window) = windows.single() {
                for c in word(1).chars() {
                    keyboard.write(bevy::input::keyboard::KeyboardInput { key_code: KeyCode::F24, logical_key: bevy::input::keyboard::Key::Character(c.to_string().into()), state: bevy::input::ButtonState::Pressed, text: Some(c.to_string().into()), repeat: false, window });
                }
            }
            script.wait = 2;
        }
        "pad" => {
            let gamepad = commands.spawn(Name::new("Xbox pad")).id();
            plug.write(bevy::input::gamepad::GamepadConnectionEvent { gamepad, connection: bevy::input::gamepad::GamepadConnection::Connected { name: "Xbox pad".into(), vendor_id: Some(0x045e), product_id: None } });
            commands.insert_resource(FakePad(gamepad));
            script.wait = 2;
        }
        // `hold`: a button without waiting for it to come up.
        "button" | "hold" | "stick" | "rstick" => {
            let step = step.clone();
            let hold = if step[0] == "hold" { 0.1 } else if step[0] == "button" { number(2) } else { number(3) };
            script.wait = (hold * 30.0) as u32 + 1;
            commands.queue(move |world: &mut World| {
                let Some(FakePad(gamepad)) = world.get_resource::<FakePad>().copied() else { return };
                let f = |i: usize| step.get(i).and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.0);
                if step[0] == "button" || step[0] == "hold" {
                    let Some(button) = oz_input::pad::button_named(&step[1]) else { return };
                    world.write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(gamepad, button, 1.0)));
                    world.resource_mut::<Lift>().0.push((gamepad, button, (f(2) * 30.0) as u32 + 1));
                } else {
                    let axes = if step[0] == "stick" { [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY] } else { [GamepadAxis::RightStickX, GamepadAxis::RightStickY] };
                    for (axis, v) in axes.into_iter().zip([f(1), f(2)]) {
                        world.write_message(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(gamepad, axis, v)));
                    }
                }
            });
        }
        // `level 7`, with a pilot at the wheel; `level 7 2` for two of them.
        "level" => {
            // (The bonus maps come after the campaign's.)
            let index = number(1) as usize;
            let count = (number(2) as usize).max(1);
            let (source, level) = match index.checked_sub(campaign::all().len()) {
                Some(n) => (Source::Bonus(n), campaign::bonus()[n].level.clone()),
                None => (Source::Campaign(index), campaign::all()[index].level.clone()),
            };
            let source = if count > 1 { Source::Versus } else { source };
            launch.write(Launch { source, level, players: vec![Hold::Anything; count], from: None, again: false });
            script.wait = 3;
        }
        // `endless`: a run as the settings have it.
        // `monkey 60 7`: a minute (at 30 a second) of mashing keys, with dice of 7.
        "monkey" => {
            MASHING.store(true, std::sync::atomic::Ordering::Relaxed);
            script.monkey = (number(1) as u32 * 30, number(2) as u32 + 1);
            script.wait = number(1) as u32 * 30 + 5;
        }
        // Where each camera looks, and where its marble is to go.
        "eyes" => {
            let name = word(1).to_string();
            commands.queue(move |world: &mut World| {
                let looks: Vec<(usize, f32)> = world.query::<&crate::race::Rig>().iter(world).map(|r| (r.seat, r.yaw.to_degrees())).collect();
                let ways: Vec<(Option<usize>, u8)> = world.query::<&Racer>().iter(world).map(|r| (r.seat, r.run.facing)).collect();
                eprintln!("EYES {name}: {looks:.0?} facing {ways:?} on {}", world.resource::<crate::race::Run>().level.name);
            });
            script.wait = 1;
        }
        "aerial" => script.aerial = true,
        // `room host`, `room join 127.0.0.1`, `room endless`, `room build`, `room race`, `room ready`, `room start`.
        "room" => {
            let (what, more) = (word(1).to_string(), word(2).to_string());
            commands.queue(move |world: &mut World| {
                let settings = world.resource::<crate::save::Settings>().clone();
                let mut club = world.resource_mut::<crate::online::Club>();
                match what.as_str() {
                    "host" => club.host(&settings),
                    "join" => club.join(&more),
                    "endless" => club.pick_endless(crate::endless::Plan::new(&settings)),
                    "site" => club.open_site(&crate::level::Level { name: more, ..campaign::all()[0].level.clone() }, None),
                    "build" => club.build(),
                    "race" => club.tell(crate::online::Up::RaceSite),
                    "ready" => club.ready(),
                    "start" => club.start(),
                    "end" => club.end(),
                    _ => {
                        let level = world.resource::<crate::editor::Editor>().level.to_bytes();
                        let sum = level.iter().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(*b as u32));
                        let club = world.resource::<crate::online::Club>();
                        let who: Vec<String> = club.room.members.iter().map(|m| format!("{} {}M{}{}", m.name, m.far, if m.racing { " racing" } else { "" }, if m.building { " building" } else { "" })).collect();
                        eprintln!("ROOM {what}: {:?} round {} on {} with {who:?}, editor {} bytes sum {sum:x}, trouble {:?}", club.room.part, club.room.round, club.room.level, level.len(), club.trouble);
                    }
                }
            });
            script.wait = 2;
        }
        "endless" => {
            let order = crate::endless::launch(&settings, Some(crate::endless::Plan { seed: 5, ..crate::endless::Plan::new(&settings) }));
            launch.write(order);
            script.wait = 3;
        }
        // The pilot rolls whatever stretch it is on.
        "autopilot" => commands.queue(|world: &mut World| crate::endless::autopilot(world)),
        // ...and every one after it.
        "cruise" => {
            script.cruise = Some(u32::MAX);
            script.wait = 1;
        }
        // The pilot rolls this player's marble in a race with others.
        "autoroom" => {
            let level = race.level.clone();
            for mut racer in racers.iter_mut().filter(|r| r.remote.is_none()) {
                racer.pilot = demo_pilot(&level);
                if race.phase == crate::race::Phase::Ready {
                    race.phase = crate::race::Phase::Going;
                }
                eprintln!("RACE {} with {:?}, {} here", level.name, race.phase, racer.name);
            }
        }
        "pilot" => {
            for mut racer in &mut racers {
                let name = campaign::all().iter().chain(campaign::bonus()).nth(number(1) as usize).unwrap_or(&campaign::all()[0]).level.clone();
                racer.pilot = demo_pilot(&name);
                let nerve = 0.9 + racer.seat.unwrap_or(0) as f32 * 0.1;
                if let Some(pilot) = &mut racer.pilot {
                    pilot.nerve = nerve;
                }
                racer.run.ticks = 1;
            }
            commands.queue(|world: &mut World| {
                let mut run = world.resource_mut::<crate::race::Run>();
                if run.phase == crate::race::Phase::Ready {
                    run.phase = crate::race::Phase::Going;
                }
            });
        }
        // `edit 7`: a campaign level in the editor (a copy).
        "edit" => {
            let level = campaign::all().iter().chain(campaign::bonus()).nth(number(1) as usize).unwrap_or(&campaign::all()[0]).level.clone();
            commands.queue(move |world: &mut World| {
                world.write_message(crate::editor::Edit { file: "shot".into(), level });
            });
            script.wait = 3;
        }
        // `parts 0`: a row of new parts to look at, in the editor.
        "parts" => {
            use crate::level::{Kind as K, Level, Piece, Skin};
            let world = number(1) as u8;
            let mut level = Level { name: "PARTS".into(), world, pieces: Vec::new(), ..default() };
            let kinds = [K::Corkscrew, K::Kicker, K::Funnel, K::Rails, K::Lift, K::Carousel, K::Flipper, K::Swing, K::Pusher, K::Piano, K::Roller, K::Door, K::Smash, K::Trampoline, K::Saw, K::Key];
            for (i, kind) in kinds.into_iter().enumerate() {
                level.pieces.push(Piece::new(kind, IVec3::new((i as i32 % 4) * 40 - 60, 0, -(i as i32 / 4) * 50)));
            }
            for (i, skin) in Skin::ALL.into_iter().enumerate() {
                level.pieces.push(Piece { skin, ..Piece::new(K::Box, IVec3::new(i as i32 * 9 - 63, 0, 30)) });
            }
            for n in 0..7 {
                let mut p = Piece::new(K::Power, IVec3::new(n as i32 * 9 - 27, 0, 30));
                p.p[0] = n;
                level.pieces.push(p);
            }
            level.pieces.push(Piece::new(K::Start, IVec3::new(0, 0, 44)));
            commands.queue(move |world: &mut World| {
                world.write_message(crate::editor::Edit { file: "shot".into(), level });
            });
            script.wait = 3;
        }
        "marble" => {
            settings.marbles[number(1) as usize % 4] = number(2) as u8;
            settings.trails[number(1) as usize % 4] = number(3) as u8;
        }
        // `set shadows 0`: any setting, by its name in the file.
        "set" => match crate::options::SETTINGS.iter().find(|o| o.id == word(1)) {
            Some(o) => o.load(&mut settings, word(2)),
            None => error!("no setting called {}", word(1)),
        },
        // `bench name 60`: how long that many frames really take. The first ones do not count.
        "bench" => {
            let (name, frames) = (word(1).to_string(), number(2).max(2.0) as u32);
            script.bench = Some((name, Vec::new(), work()));
            script.wait = frames;
        }
        // `blank 3`: without the 3D picture, `blank 2` without what is drawn over it, to see what each costs.
        "blank" => {
            let what = word(1).to_string();
            commands.queue(move |world: &mut World| {
                let mut cameras = world.query::<(&mut Camera, Has<Camera3d>)>();
                for (mut camera, solid) in cameras.iter_mut(world) {
                    if solid == (what == "3") {
                        camera.is_active = false;
                    }
                }
            });
        }
        "unlit" => commands.queue(|world: &mut World| {
            for (_, m) in world.resource_mut::<Assets<StandardMaterial>>().iter_mut() {
                m.unlit = true;
            }
        }),
        // `hide glass`: without everything of one sort (glass, small, large, other, scenery, course, all), for the same reason.
        "hide" => {
            let what = word(1).to_string();
            commands.queue(move |world: &mut World| {
                let scenery: Vec<Entity> = world.query_filtered::<Entity, With<crate::stage::Backdrop>>().iter(world).collect();
                let mut below = world.query::<&Children>();
                let scenery: std::collections::HashSet<Entity> = scenery.into_iter().flat_map(|e| below.query(world).iter_descendants(e).collect::<Vec<_>>()).collect();
                let mut things = world.query::<(Entity, &Mesh3d, Option<&MeshMaterial3d<StandardMaterial>>)>();
                let (meshes, materials) = (world.resource::<Assets<Mesh>>(), world.resource::<Assets<StandardMaterial>>());
                let gone: Vec<Entity> = things
                    .iter(world)
                    .filter(|(e, mesh, material)| {
                        let n = meshes.get(&mesh.0).map_or(0, |m| m.indices().map_or(m.count_vertices(), |i| i.len()) / 3);
                        let look = material.and_then(|m| materials.get(&m.0));
                        let glass = look.is_some_and(|m| !matches!(m.alpha_mode, AlphaMode::Opaque));
                        match what.as_str() {
                            "glass" => glass,
                            "small" => !glass && n <= 400,
                            "large" => !glass && n > 400,
                            "other" => look.is_none(),
                            "scenery" => scenery.contains(e),
                            "course" => !scenery.contains(e) && look.is_some(),
                            _ => true,
                        }
                    })
                    .map(|(e, ..)| e)
                    .collect();
                for e in gone {
                    world.entity_mut(e).remove::<Mesh3d>();
                }
            });
        }
        // `count name`: what there is to draw, and which meshes weigh most.
        "count" => {
            let name = word(1).to_string();
            commands.queue(move |world: &mut World| {
                let mut things = world.query::<(&Mesh3d, &ViewVisibility)>();
                let meshes = world.resource::<Assets<Mesh>>();
                let (mut all, mut seen, mut tris, mut by) = (0, 0, 0, std::collections::HashMap::<_, (usize, usize)>::new());
                for (mesh, visible) in things.iter(world) {
                    all += 1;
                    if !visible.get() {
                        continue;
                    }
                    let n = meshes.get(&mesh.0).map_or(0, |m| m.indices().map_or(m.count_vertices(), |i| i.len()) / 3);
                    (seen, tris) = (seen + 1, tris + n);
                    let e = by.entry(mesh.0.id()).or_default();
                    *e = (n, e.1 + 1);
                }
                let mut by: Vec<_> = by.into_values().collect();
                by.sort_by_key(|b| std::cmp::Reverse(b.0 * b.1));
                by.truncate(24);
                eprintln!("BENCH {name}: {all} things, {seen} in view, {tris} triangles, most in (each, times) {by:?}");
            });
            script.wait = 1;
        }
        // `watch level-3 90`: tells of frames that are all but black, for that many frames.
        "watch" => {
            script.watch = Some((word(1).to_string(), number(2) as u32, 0));
            script.wait = number(2) as u32 + 3;
        }
        "shot" => {
            // (A plain bitmap: the game itself never needs a picture format.)
            let path = script.dir.join(format!("{}.ppm", word(1)));
            commands.spawn(Screenshot::primary_window()).observe(move |shot: On<ScreenshotCaptured>| {
                let Ok(picture) = shot.event().image.clone().try_into_dynamic() else { return };
                let picture = picture.to_rgb8();
                let mut bytes = format!("P6 {} {} 255\n", picture.width(), picture.height()).into_bytes();
                bytes.extend(picture.as_raw());
                if let Err(e) = std::fs::write(&path, bytes) {
                    error!("{}: {e}", path.display());
                }
            });
            script.wait = 4;
        }
        other => error!("the script has no {other:?}"),
    }
}

#[derive(Resource, Clone, Copy)]
struct FakePad(Entity);

#[derive(Resource, Default)]
pub struct Lift(Vec<(Entity, GamepadButton, u32)>);

pub fn lift(mut lift: ResMut<Lift>, mut raw: MessageWriter<RawGamepadEvent>) {
    for (pad, button, left) in &mut lift.0 {
        *left = left.saturating_sub(1);
        if *left == 0 {
            raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(*pad, *button, 0.0)));
        }
    }
    lift.0.retain(|l| l.2 > 0);
}
