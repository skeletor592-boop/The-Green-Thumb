# bevy_audio, with one change

This is `bevy_audio` 0.20.1 from [Bevy](https://github.com/bevyengine/bevy) (MIT or Apache-2.0,
licenses beside this file), used in place of the published one through `[patch.crates-io]` in
the top `Cargo.toml`.

**Why.** Bevy plays on the device that is the system's own when it starts, for good. Here a player can
choose another in the settings, and when headphones are unplugged the sound goes on elsewhere.

**What is changed.** `src/speakers.rs` is new and holds `AudioOutput`, which is public: all sounds go into
one mixer, and the open device pulls from that. The other changes are marked `Opnix Zone`: in `lib.rs` and
`audio_output.rs`, where `AudioOutput` was. Games use it through `oz_shell::speaker`.

**When Bevy is upgraded:** copy the new `bevy_audio` here, delete `Cargo.lock` and `Cargo.toml.orig`,
and carry over `speakers.rs` and the marked places.
