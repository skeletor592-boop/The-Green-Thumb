//! The way from one place to the next: the picture goes dark, the loading screen says where to,
//! and it opens again once everything there can be drawn. The same screen stands on both sides
//! of the change, so it reads as one.

use crate::{
    frame::{self, Place},
    typeface::{LETTERING, letter},
};
use bevy::{
    camera::{CameraOutputMode, ClearColorConfig},
    ecs::system::SystemParam,
    input::InputSystems,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{BlendState, CachedPipelineState, PipelineCache, PipelineDescriptor, SurfaceTexture},
        renderer::{RenderGraph, RenderGraphSystems},
        view::ExtractedWindow,
    },
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};

/// Seconds to go dark, long enough to hear what was picked; and to open again.
const CLOSE: f32 = 0.7;
const OPEN: f32 = 0.6;
/// The loading screen's words come a little after the dark, so quick changes stay quiet.
const WORDS: f32 = 0.25;
/// Frames without waiting for a shader that count as ready, and seconds after which it opens
/// regardless.
const READY: u32 = 8;
const PATIENCE: f32 = 12.0;
/// The same for a game that [`LoadsFirst`]: on a slow machine many shaders take their time.
const LONG_PATIENCE: f32 = 90.0;

/// For a game that is started by itself and shows, for as long as its loading screen is up, one of everything it
/// will ever draw: the screen stays until all shaders for that are made, so none is made while playing.
/// ([`Curtain::closed`] says how long.) Insert it before [`ShellPlugin`].
#[derive(Resource, Clone, Copy)]
pub struct LoadsFirst(pub Place);

/// How to leave a place. Games write this and never `AppExit`.
#[derive(Message, Clone, Copy)]
pub enum Leave {
    /// Back to the shelf; the end where there is none.
    Home,
    To(Place),
    Quit,
}

/// While the curtain is closed nothing is pressed: runs in `PreUpdate`, right after the devices
/// are read. Whatever reads them in `PreUpdate` as well goes after this.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Deaf;

#[derive(Resource, Default)]
pub struct Curtain {
    /// 0 open, 1 closed.
    shut: f32,
    /// Seconds this app has run with the curtain closed.
    waited: f32,
    leaving: Option<Leave>,
    done: bool,
}

impl Curtain {
    /// Nothing in the way of playing.
    pub fn open(&self) -> bool {
        self.leaving.is_none() && self.shut < 0.5
    }

    /// Nothing of the game can be seen, for it is still loading.
    pub fn closed(&self) -> bool {
        self.leaving.is_none() && self.shut >= 1.0
    }
}

/// For how many frames no shader has been waited for.
#[derive(Resource, Clone, Default)]
struct Shaders(Arc<AtomicU32>);

#[derive(Component)]
struct Cover;
#[derive(Component)]
struct Word([f32; 3]);
#[derive(Component)]
struct Bar;
#[derive(Component)]
struct CurtainCamera;

pub struct ShellPlugin;

impl Plugin for ShellPlugin {
    fn build(&self, app: &mut App) {
        // Coming from somewhere, it starts closed. A game started by itself starts at once.
        let first = app.world().contains_resource::<LoadsFirst>();
        let shut = if first || frame::here().is_some() { 1.0 } else { 0.0 };
        app.add_message::<Leave>()
            .insert_resource(Curtain { shut, ..default() })
            .add_systems(PreUpdate, deafen.in_set(Deaf).after(InputSystems))
            .add_systems(PostUpdate, stay_out.before(bevy::ui::UiSystems::Prepare))
            .add_systems(Startup, (letter, hang))
            .add_systems(Last, (draw, exit).chain().before(bevy::window::ExitSystems));
        #[cfg(windows)]
        // (Before anything is made, which takes a while, and once more when it is.)
        app.add_systems(PreStartup, crate::icon::put_on).add_systems(Update, crate::icon::put_on);
        #[cfg(feature = "audio")]
        app.add_systems(Last, hush.after(draw)).add_plugins(crate::speaker::plugin);
        let shaders = Shaders::default();
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(shaders.clone()).add_systems(Render, |cache: Res<PipelineCache>, shaders: Res<Shaders>, mut known: Local<usize>| {
                // `RUST_LOG=oz_shell=debug` tells which shaders come late.
                for new in cache.pipelines().skip(*known) {
                    *known += 1;
                    let label = match &new.descriptor {
                        PipelineDescriptor::RenderPipelineDescriptor(d) => &d.label,
                        PipelineDescriptor::ComputePipelineDescriptor(d) => &d.label,
                        PipelineDescriptor::MeshPipelineDescriptor(d) => &d.label,
                    };
                    debug!("shader {}: {}", *known, label.as_deref().unwrap_or("?"));
                }
                let waiting = cache.waiting_pipelines().next().is_some();
                shaders.0.store(if waiting { 0 } else { shaders.0.load(Ordering::Relaxed).saturating_add(1) }, Ordering::Relaxed);
            });
            if first || frame::moved() {
                render.insert_resource(HoldsFor(Duration::from_secs_f32(if first { LONG_PATIENCE } else { HOLDS }))).init_resource::<Held>().add_systems(RenderGraph, hold.in_set(RenderGraphSystems::Finish)).add_systems(Render, give_back.in_set(RenderSystems::Cleanup));
            }
        }
        app.insert_resource(shaders);
    }
}

/// Seconds after which a window that was there before shows whatever there is.
const HOLDS: f32 = 5.0;

/// How long the window waits at most until the loading screen can be drawn.
#[derive(Resource)]
struct HoldsFor(Duration);

/// The first frames of an app have no interface yet, since its shaders are still being made. The
/// window keeps the loading screen of the app before until this one can draw its own.
fn hold(cache: Res<PipelineCache>, mut held: ResMut<Held>, mut windows: Query<(Entity, &mut ExtractedWindow)>, most: Res<HoldsFor>, mut ready: Local<u32>, mut since: Local<Option<Instant>>) {
    // Frames it must have been ready for.
    const SURE: u32 = 3;
    if *ready >= SURE || since.get_or_insert_with(Instant::now).elapsed() > most.0 {
        return;
    }
    // The interface itself, and laying the curtain's picture over the others.
    let mut found = [false; 2];
    let mut waiting = false;
    for pipeline in cache.pipelines() {
        let PipelineDescriptor::RenderPipelineDescriptor(descriptor) = &pipeline.descriptor else { continue };
        let Some(label) = descriptor.label.as_deref() else { continue };
        let Some(which) = ["ui_pipeline", "blit pipeline"].iter().position(|l| *l == label) else { continue };
        found[which] = true;
        waiting |= !matches!(pipeline.state, CachedPipelineState::Ok(_));
    }
    *ready = if found == [true; 2] && !waiting { *ready + 1 } else { 0 };
    for (entity, mut window) in &mut windows {
        // Out of reach of what would show it now. The next frame is drawn into it again: to drop
        // it instead would use up the few pictures a window has.
        held.0.extend(window.swap_chain_texture.take().map(|picture| (entity, picture)));
    }
}

/// The window's picture while it must not be shown yet.
#[derive(Resource, Default)]
struct Held(Vec<(Entity, SurfaceTexture)>);

fn give_back(mut held: ResMut<Held>, mut windows: Query<&mut ExtractedWindow>) {
    for (entity, picture) in held.0.drain(..) {
        if let Ok(mut window) = windows.get_mut(entity) {
            window.swap_chain_texture = Some(picture);
        }
    }
}

fn hang(mut commands: Commands, mut curtain: ResMut<Curtain>, first: Option<Res<LoadsFirst>>) {
    if let Some(place) = frame::here().or(first.map(|f| f.0)) {
        curtain.shut = 1.0;
        raise(&mut commands, Some(place));
    }
}

/// Builds the loading screen for `place`, or plain darkness. It has a camera of its own, over all
/// others, so it covers any game whatever its cameras do. Sizes are parts of the window, since
/// each game scales its interface in its own way.
fn raise(commands: &mut Commands, place: Option<Place>) {
    // Drawn on nothing, then laid over what the other cameras have put in the window.
    let over = CameraOutputMode::Write { blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), clear_color: ClearColorConfig::None };
    let camera = commands.spawn((CurtainCamera, Camera2d, Camera { order: 1000, clear_color: ClearColorConfig::Custom(Color::NONE), output_mode: over, ..default() }, Msaa::Off)).id();
    commands
        .spawn((
            Cover,
            UiTargetCamera(camera),
            GlobalZIndex(i32::MAX - 1),
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: vh(3.0), ..default() },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|page| {
            let Some(place) = place else { return };
            let word = |text: &str, size: f32, color: [f32; 3]| (Word(color), Text::new(text), TextFont { font: LETTERING.into(), font_size: FontSize::Vh(size), ..default() }, TextColor(Color::NONE));
            page.spawn(word(place.title, 7.0, [0.93, 0.95, 1.0]));
            page.spawn((Node { width: vh(36.0), height: vh(0.5), ..default() }, Word([0.10, 0.12, 0.20]), BackgroundColor(Color::NONE))).with_children(|line| {
                line.spawn((Bar, Node { width: percent(0), height: percent(100), ..default() }, Word(place.accent), BackgroundColor(Color::NONE)));
            });
            page.spawn(word("LOADING", 2.4, [0.62, 0.66, 0.76]));
        });
}

/// Interface without a camera of its own goes to the topmost one. That must stay the game's.
fn stay_out(mut commands: Commands, curtain: Query<(), With<CurtainCamera>>, cameras: Query<(Entity, &Camera, Has<IsDefaultUiCamera>), Without<CurtainCamera>>) {
    if curtain.is_empty() || cameras.iter().any(|(.., chosen)| chosen) {
        return;
    }
    if let Some((top, ..)) = cameras.iter().filter(|(_, camera, _)| camera.is_active).max_by_key(|(_, camera, _)| camera.order) {
        commands.entity(top).insert(IsDefaultUiCamera);
    }
}

#[derive(SystemParam)]
struct Look<'w, 's> {
    covers: Query<'w, 's, (Entity, &'static mut BackgroundColor), (With<Cover>, Without<Word>)>,
    words: Query<'w, 's, (&'static Word, Option<&'static mut TextColor>, Option<&'static mut BackgroundColor>)>,
    bars: Query<'w, 's, &'static mut Node, With<Bar>>,
    cameras: Query<'w, 's, Entity, With<CurtainCamera>>,
}

#[allow(clippy::too_many_arguments)]
fn draw(mut commands: Commands, time: Res<Time<Real>>, shaders: Res<Shaders>, mut leaves: MessageReader<Leave>, mut curtain: ResMut<Curtain>, first: Option<Res<LoadsFirst>>, mut look: Look) {
    if let Some(leave) = leaves.read().last().copied()
        && curtain.leaving.is_none()
    {
        // (Never two of them, when leaving before it had opened.)
        for entity in look.covers.iter().map(|(e, _)| e).chain(look.cameras.iter()) {
            commands.entity(entity).despawn();
        }
        let leave = match leave {
            Leave::Home => frame::home().map_or(Leave::Quit, Leave::To),
            leave => leave,
        };
        curtain.leaving = Some(leave);
        raise(&mut commands, if let Leave::To(place) = leave { Some(place) } else { None });
        return;
    }
    if curtain.leaving.is_none() && curtain.shut <= 0.0 {
        return;
    }
    // (A frame that took long, as the first ones do, must not swallow the fade.)
    let step = time.delta_secs().min(0.05);
    let loaded;
    if curtain.leaving.is_some() {
        curtain.shut += step / CLOSE;
        loaded = 0.0;
        // One more frame, so the closed curtain is what stays in the window.
        curtain.done = curtain.shut >= 1.0 + 2.0 * step / CLOSE;
    } else {
        curtain.waited += time.delta_secs();
        let quiet = shaders.0.load(Ordering::Relaxed);
        let patience = if first.is_some() { LONG_PATIENCE } else { PATIENCE };
        if quiet >= READY || curtain.waited > patience || curtain.shut < 1.0 {
            if curtain.shut >= 1.0 {
                debug!("loaded after {:.1} seconds", curtain.waited);
            }
            curtain.shut -= step / OPEN;
        }
        loaded = if curtain.shut < 1.0 { 1.0 } else { 0.4 + 0.5 * (1.0 - (-curtain.waited * 0.8).exp()) };
    }
    if curtain.shut <= 0.0 {
        curtain.shut = 0.0;
        for entity in look.covers.iter().map(|(e, _)| e).chain(look.cameras.iter()) {
            commands.entity(entity).despawn();
        }
        return;
    }
    let shut = curtain.shut.min(1.0);
    let bright = ((shut - WORDS) / (1.0 - WORDS)).clamp(0.0, 1.0);
    for (_, mut cover) in &mut look.covers {
        cover.0 = Color::BLACK.with_alpha((shut * 1.4).min(1.0));
    }
    for (word, text, back) in &mut look.words {
        let [r, g, b] = word.0;
        let color = Color::srgba(r, g, b, bright);
        if let Some(mut text) = text {
            text.0 = color;
        } else if let Some(mut back) = back {
            back.0 = color;
        }
    }
    for mut bar in &mut look.bars {
        bar.width = percent(100.0 * if curtain.leaving.is_some() { 0.4 * bright } else { loaded });
    }
}

fn exit(curtain: Res<Curtain>, mut exits: MessageWriter<AppExit>, mut gone: Local<bool>) {
    if !curtain.done || *gone {
        return;
    }
    *gone = true;
    if let Some(Leave::To(place)) = curtain.leaving {
        bevy::winit::follow_with(move || {
            frame::go(place);
            (place.run)();
        });
    }
    exits.write(AppExit::Success);
}

fn deafen(curtain: Res<Curtain>, mut keys: ResMut<ButtonInput<KeyCode>>, mut mouse: ResMut<ButtonInput<MouseButton>>, mut pads: Query<&mut Gamepad>) {
    if curtain.open() {
        return;
    }
    keys.reset_all();
    mouse.reset_all();
    for mut pad in &mut pads {
        pad.digital_mut().reset_all();
    }
}

/// Everything heard goes and comes with the curtain, whatever volume the game gives it.
#[cfg(feature = "audio")]
fn hush(curtain: Res<Curtain>, mut sinks: Query<(Entity, &mut AudioSink)>, mut told: Local<std::collections::HashMap<Entity, (f32, f32)>>) {
    use bevy::audio::{AudioSinkPlayback, Volume};
    // What was picked is still heard while it goes dark.
    let level = 1.0 - curtain.shut.clamp(0.0, 1.0).powi(3);
    if level >= 1.0 && told.is_empty() {
        return;
    }
    let mut next = std::collections::HashMap::new();
    for (entity, mut sink) in &mut sinks {
        let now = sink.volume().to_linear();
        // Unless the game has set it since, it is what was left here last time.
        let own = told.get(&entity).filter(|(_, left)| (left - now).abs() < 1e-6).map_or(now, |(own, _)| *own);
        sink.set_volume(Volume::Linear(own * level));
        if level < 1.0 {
            next.insert(entity, (own, own * level));
        }
    }
    *told = next;
}
