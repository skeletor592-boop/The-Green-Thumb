//! The shelf's sounds and its music, both made in code by the games they come from.

use crate::{
    games::GAMES,
    keeping::Settings,
    menu::Happened,
};
use bevy::{audio::{AudioSinkPlayback, PlaybackMode, Volume}, prelude::*};
use slipstone::{
    music,
    sound::{Fx, clip},
};
use std::sync::{Arc, Mutex};

/// One of Slipstone's calmer songs.
const SONG: &str = "AURORA";
/// Under the effects.
const MUSIC: f32 = 0.55;
/// Seconds for the music to come and go.
const FADE: f32 = 0.7;

#[derive(Resource)]
struct Clips {
    moved: Handle<AudioSource>,
    changed: Handle<AudioSource>,
    back: Handle<AudioSource>,
    calls: Vec<Handle<AudioSource>>,
}

/// Written on a thread of its own: a song takes a moment, and the shelf should not wait for it.
#[derive(Resource)]
struct Writing(Arc<Mutex<Option<Vec<u8>>>>);

#[derive(Component)]
struct Music(f32);

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare).add_systems(PostUpdate, (effects, song));
    }
}

fn prepare(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut add = |bytes: Vec<u8>| sources.add(AudioSource { bytes: bytes.into() });
    commands.insert_resource(Clips { moved: add(clip(Fx::Move)), changed: add(clip(Fx::Accept)), back: add(clip(Fx::Back)), calls: GAMES.iter().map(|g| add((g.call)())).collect() });
    let desk = Arc::new(Mutex::new(None));
    commands.insert_resource(Writing(Arc::clone(&desk)));
    std::thread::spawn(move || {
        let song = (0..music::COUNT).find(|i| music::name(*i) == SONG).unwrap_or(0);
        let [calm, _] = music::render(song);
        *desk.lock().unwrap_or_else(|e| e.into_inner()) = Some(music::wav(&calm, 2));
    });
}

fn effects(mut commands: Commands, clips: Res<Clips>, settings: Res<Settings>, mut happened: MessageReader<Happened>) {
    for what in happened.read() {
        let clip = match what {
            Happened::Moved => &clips.moved,
            Happened::Changed => &clips.changed,
            Happened::Back | Happened::Quit => &clips.back,
            Happened::Picked(game) => &clips.calls[*game],
        };
        commands.spawn((AudioPlayer::new(clip.clone()), PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(settings.shared.volume), ..default() }));
    }
}

fn song(
    mut commands: Commands,
    mut sources: ResMut<Assets<AudioSource>>,
    writing: Option<Res<Writing>>,
    settings: Res<Settings>,
    windows: Query<&Window>,
    time: Res<Time<Real>>,
    mut playing: Query<(&mut Music, &mut AudioSink)>,
) {
    if let Some(bytes) = writing.and_then(|w| w.0.try_lock().ok()?.take()) {
        commands.spawn((Music(0.0), AudioPlayer::new(sources.add(AudioSource { bytes: bytes.into() })), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0))));
        commands.remove_resource::<Writing>();
    }
    // Quiet while nobody is looking.
    let want = if windows.iter().any(|w| w.focused) { 1.0 } else { 0.0 };
    for (mut music, mut sink) in &mut playing {
        let step = time.delta_secs() / FADE;
        music.0 += (want - music.0).clamp(-step, step);
        sink.set_volume(Volume::Linear(music.0 * MUSIC * settings.shared.volume));
    }
}
