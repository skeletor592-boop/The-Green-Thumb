//! Which device is heard. The player's choice is kept with what is set once for all games
//! ([`Shared::speaker`]). A game's settings write [`Speaker::chosen`], and show [`Speaker::all`].

use crate::Shared;
use bevy::{
    audio::{AudioOutput, PlaybackMode, PlaybackSettings, output_names},
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};

/// The device that sound comes from.
#[derive(Resource, Default)]
pub struct Speaker {
    /// By its name; empty for the system's own. What is written here is opened at once.
    pub chosen: String,
    /// All that there are, as of the last [`Speaker::look`].
    pub all: Vec<String>,
    /// Where they are being asked for, which can take a while.
    looks: Option<Task<Vec<String>>>,
    /// The one that is open, and seconds until a lost one is tried again.
    open: Option<String>,
    again: f32,
}

impl Speaker {
    /// Asks for all devices anew. The list is there a little later.
    pub fn look(&mut self) {
        if self.looks.is_none() {
            self.looks = Some(AsyncComputeTaskPool::get().spawn(async { output_names() }));
        }
    }
}

/// Keeps a device open: the one that was chosen, or for want of that the system's own.
fn follow(mut commands: Commands, time: Res<Time<Real>>, mut speaker: ResMut<Speaker>, output: Option<ResMut<AudioOutput>>, waiting: Query<(Entity, &PlaybackSettings), Without<AudioSink>>) {
    /// Seconds between two tries.
    const PAUSE: f32 = 2.0;
    let speaker = &mut *speaker;
    if let Some(all) = speaker.looks.as_mut().and_then(check_ready) {
        (speaker.all, speaker.looks) = (all, None);
    }
    let Some(mut output) = output else { return };
    let other = speaker.open.as_ref() != Some(&speaker.chosen);
    speaker.again -= time.delta_secs();
    if !other && (speaker.again > 0.0 || !output.is_lost()) {
        return;
    }
    // (At the start the system's own is open already.)
    if speaker.open.is_some() || !speaker.chosen.is_empty() {
        let was_silent = !output.is_open();
        output.open(&speaker.chosen);
        if was_silent && output.is_open() {
            // What should have been heard by now is not heard all at once.
            for (e, _) in waiting.iter().filter(|(_, s)| matches!(s.mode, PlaybackMode::Despawn)) {
                commands.entity(e).despawn();
            }
        }
    }
    (speaker.open, speaker.again) = (Some(speaker.chosen.clone()), PAUSE);
}

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(Speaker { chosen: Shared::load().speaker, ..default() }).add_systems(PreUpdate, follow);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_does_no_harm_where_nothing_can_be_heard() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(Speaker { chosen: "NOT THERE".into(), ..default() }).insert_resource(AudioOutput::default()).add_systems(PreUpdate, follow);
        app.world_mut().resource_mut::<Speaker>().look();
        for _ in 0..3 {
            app.update();
        }
        let speaker = app.world().resource::<Speaker>();
        assert_eq!((speaker.chosen.as_str(), speaker.open.as_deref()), ("NOT THERE", Some("NOT THERE")));
    }
}
