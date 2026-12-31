//! The speakers: plays what the game asked for, the motors' whine and the music.

use crate::{game::{Game, Mode, Screen, Snd}, tunes::{self, Clip, Song}};
use bevy::{audio::Volume, platform::collections::HashMap, prelude::*};
use oz_brick::{level::{Place, Sport}, part::Device};
use std::sync::{Arc, Mutex};

/// Rendered on a thread of its own, so the game does not wait for its music.
type Baking = Arc<Mutex<Vec<(Track, Vec<u8>)>>>;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Track {
    Clip(Clip),
    Song(Song),
}

#[derive(Resource, Default)]
struct Speakers {
    baking: Baking,
    ready: HashMap<Track, Handle<AudioSource>>,
    dice: u32,
}

#[derive(Component)]
struct Once;
#[derive(Component)]
struct Whine(f32);
/// A piece of music, and how far it has been turned up.
#[derive(Component)]
struct Playing(Song, f32);

pub fn plugin(app: &mut App) {
    if crate::shots::wanted().is_some() { return }
    app.init_resource::<Speakers>().add_systems(Startup, bake).add_systems(Update, (fetch, play.after(crate::fx::spray), motor, music));
}

fn bake(speakers: Res<Speakers>) {
    let to = speakers.baking.clone();
    let _ = std::thread::Builder::new().name("tunes".into()).spawn(move || {
        let keep = |t, v| if let Ok(mut l) = to.lock() { l.push((t, v)) };
        // Nobody is left to hear it once the game has been left.
        let left = || std::sync::Arc::strong_count(&to) == 1;
        for c in Clip::ALL { if left() { return } keep(Track::Clip(c), tunes::wav(&[&tunes::clip(c)])) }
        for s in Song::ALL { if left() { return } let [l, r] = tunes::song(s); keep(Track::Song(s), tunes::wav(&[&l, &r])) }
    });
}

fn fetch(mut speakers: ResMut<Speakers>, mut sources: ResMut<Assets<AudioSource>>) {
    let fresh = speakers.baking.try_lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
    for (t, bytes) in fresh { let h = sources.add(AudioSource { bytes: bytes.into() }); speakers.ready.insert(t, h); }
}

/// Which clip, how loud, how fast, and whether it belongs to the menus.
fn voice(s: Snd) -> (Clip, f32, f32, bool) {
    match s {
        Snd::Hover => (Clip::Tick, 0.5, 1.0, true),
        Snd::Press => (Clip::Press, 0.5, 1.0, true),
        Snd::Back => (Clip::Back, 0.5, 1.0, true),
        Snd::Refuse => (Clip::Refuse, 0.5, 1.0, true),
        Snd::Place => (Clip::Snap, 0.9, 1.0, false),
        Snd::Remove => (Clip::Pop, 0.7, 1.0, false),
        Snd::Turn => (Clip::Ratchet, 0.5, 1.0, false),
        Snd::Paint => (Clip::Spray, 0.4, 1.0, false),
        Snd::Wire => (Clip::Wire, 0.6, 1.0, false),
        Snd::Hit(f) if f > 30.0 => (Clip::Crash, (f / 120.0).clamp(0.25, 1.0), 1.15 - (f / 400.0).min(0.35), false),
        Snd::Hit(f) => (Clip::Knock, (f / 30.0).clamp(0.05, 0.8), 1.35 - f / 60.0, false),
        Snd::Splash => (Clip::Splash, 0.8, 1.0, false),
        Snd::Button => (Clip::Clunk, 0.8, 1.0, false),
        Snd::Hook => (Clip::Hook, 0.7, 1.0, false),
        Snd::Rocket => (Clip::Rocket, 0.8, 1.0, false),
        Snd::Kick => (Clip::Punch, 0.9, 1.0, false),
        Snd::Spark(f) => (Clip::Grind, (f / 26.0).clamp(0.12, 0.6), 1.2 - (f / 120.0).min(0.3), false),
        Snd::Break => (Clip::Shatter, 1.0, 1.0, false),
        Snd::Out => (Clip::Boom, 1.0, 1.0, false),
        Snd::Shot(_) => (Clip::Shot, 0.8, 1.0, false),
        Snd::Zap(_) => (Clip::Zap, 0.8, 1.0, false),
        Snd::Win => (Clip::Win, 0.8, 1.0, false),
        Snd::Fall => (Clip::Fall, 0.5, 1.0, false),
        Snd::Star(n) => (Clip::Bell, 0.7, [1.0, 1.26, 1.5][(n.max(1) as usize - 1).min(2)], false),
        Snd::Coin => (Clip::Bell, 0.5, 2.0, false),
        Snd::Boost => (Clip::Whoosh, 0.8, 1.0, false),
        Snd::Goal => (Clip::Win, 0.8, 1.12, false),
        Snd::Whistle => (Clip::Whistle, 0.6, 1.0, false),
        Snd::Unlock => (Clip::Unlock, 0.7, 1.0, false),
        Snd::Count => (Clip::Beep, 0.6, 1.0, false),
        Snd::Go => (Clip::Go, 0.5, 1.0, false),
    }
}

fn play(mut commands: Commands, mut game: ResMut<Game>, mut speakers: ResMut<Speakers>, now: Query<(), With<Once>>) {
    if game.sounds.is_empty() { return }
    let sounds = std::mem::take(&mut game.sounds);
    let s = &game.settings;
    let me = game.play.as_ref().map(|p| p.focus(p.me));
    let mut room = 24_usize.saturating_sub(now.iter().count());
    let mut said: Vec<Clip> = Vec::new();
    for (snd, at) in sounds {
        let (clip, loud, fast, menu) = voice(snd);
        // The same thing twice in one frame is only louder.
        if room == 0 || said.contains(&clip) { continue }
        let near = match (at, me) { (Some(a), Some(b)) => 1.0 / (1.0 + (a.distance(b) / 30.0).powi(2)), _ => 1.0 };
        let loud = loud * near * s.master * if menu { s.clicks } else { s.effects };
        let Some(h) = speakers.ready.get(&Track::Clip(clip)).cloned() else { continue };
        if loud < 0.01 { continue }
        speakers.dice = speakers.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let wobble = 0.95 + 0.1 * (speakers.dice >> 16) as f32 / 65536.0;
        let fast = if matches!(snd, Snd::Star(_) | Snd::Count | Snd::Go | Snd::Win | Snd::Goal | Snd::Whistle | Snd::Unlock) { fast } else { fast * wobble };
        commands.spawn((Once, AudioPlayer(h), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(loud)).with_speed(fast)));
        said.push(clip);
        room -= 1;
    }
}

/// How hard the motors work, 0 to 1, and whether there are any.
fn effort(game: &Game) -> f32 {
    let Some(p) = game.play.as_ref().filter(|p| !p.paused && matches!(game.screen(), Screen::Drive | Screen::Results)) else { return 0.0 };
    let (Some(b), Some(inputs)) = (p.builds.get(p.me), p.now.inputs.get(p.me)) else { return 0.0 };
    let (mut n, mut sum) = (0.0_f32, 0.0);
    for (part, v) in b.parts.iter().zip(inputs) {
        if matches!(part.def().device, Some(Device::Motor { .. } | Device::Winch { .. } | Device::Tread { .. } | Device::Fan { .. })) { n += 1.0; sum += v.abs(); }
    }
    if n > 0.0 { (sum / n).min(1.0) } else { 0.0 }
}

fn motor(mut commands: Commands, windows: Query<&Window>, game: Res<Game>, time: Res<Time>, speakers: Res<Speakers>, mut on: Query<(&mut Whine, Option<&mut AudioSink>)>) {
    if on.is_empty() {
        if let Some(h) = speakers.ready.get(&Track::Clip(Clip::Motor)) { commands.spawn((Whine(0.0), AudioPlayer(h.clone()), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)))); }
        return;
    }
    let want = if windows.iter().any(|w| w.focused) { effort(&game) } else { 0.0 };
    let speed = game.play.as_ref().and_then(|p| p.now.speed.get(p.me)).copied().unwrap_or(0.0);
    for (mut w, sink) in &mut on {
        w.0 += (want - w.0) * (1.0 - (-time.delta_secs() * 9.0).exp());
        let Some(mut sink) = sink else { continue };
        sink.set_volume(Volume::Linear(w.0.powf(0.7) * 0.22 * game.settings.motors * game.settings.master));
        sink.set_speed(0.7 + 0.5 * w.0 + (speed * 0.022).min(0.9));
    }
}

fn wanted(game: &Game) -> Song {
    if game.mode == Mode::Online && game.screens.contains(&Screen::Room) && !matches!(game.screen(), Screen::Bench) { return Song::Party }
    if let Some(p) = game.play.as_ref().filter(|_| game.screens.contains(&Screen::Drive)) {
        match p.course.sport { Sport::Battle | Sport::Sumo => return Song::Battle, Sport::Laps => return Song::Race, Sport::Gold | Sport::Football => return Song::Party, _ => {} }
        return if matches!(p.course.place, Place::Garage | Place::Workshop | Place::Museum | Place::Attic | Place::Moon | Place::Winter) { Song::Dusk } else { Song::Sunny };
    }
    if game.screens.contains(&Screen::Bench) || game.screens.contains(&Screen::Maker) { Song::Bench } else { Song::Title }
}

/// One piece fades into the next.
fn music(mut commands: Commands, windows: Query<&Window>, game: Res<Game>, time: Res<Time>, speakers: Res<Speakers>, mut on: Query<(Entity, &mut Playing, Option<&mut AudioSink>)>) {
    let want = wanted(&game);
    let loud = game.settings.music * game.settings.master * 0.55 * if matches!(game.screen(), Screen::Pause) { 0.5 } else { 1.0 };
    // Not while something else is in front.
    let away = windows.iter().all(|w| !w.focused);
    let mut there = false;
    for (e, mut p, sink) in &mut on {
        there |= p.0 == want;
        let step = time.delta_secs().min(0.1) / 1.4;
        p.1 = (p.1 + if p.0 == want { step } else { -step }).clamp(0.0, 1.0);
        if p.1 == 0.0 && p.0 != want { commands.entity(e).despawn(); continue }
        if let Some(mut s) = sink { s.set_volume(Volume::Linear(if away { 0.0 } else { p.1 * loud })) }
    }
    if !there && let Some(h) = speakers.ready.get(&Track::Song(want)) {
        commands.spawn((Playing(want, 0.0), AudioPlayer(h.clone()), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0))));
    }
}
