# The Green Thumb

A quiet house with good light, seen in first person. Stand pots on any surface, hang them from the
ceiling, fill them with soil, sow one of eight kinds of seed, water them, and watch them grow.

```bash
cargo run --release -p sill
```

| | Keyboard and mouse | Controller |
|---|---|---|
| Walk, look | W A S D, mouse | sticks |
| Use the tool | click (hold for soil and water) or E | RT |
| Choose pots, soil, seeds, the can or hands | Q or Tab: they branch out; mouse or wheel, click | LB: they branch out; stick, RT |
| Another kind of pot or seed at once | wheel, or [ and ] | D-pad left, right |
| Straight to a tool | 1 to 5 | |
| Harvest, remove, undo | H, X, Z | X, Y, B |
| Lamp of this room | F | D-pad up |
| Faster time | T | D-pad down |
| Sleep till morning | N | Select |
| Crouch, hurry | C, Shift | right stick, left stick |
| Menu | Escape | Start |

These are the usual keys. All of them but Escape, Start, the mouse and the sticks can be changed under
**CONTROLS** in the menu, which also has the graphics and the sound settings.

A day takes four minutes. How bright a spot is counts: the card beside a pot says so. Plants in the
dark grow long and pale, dry ones hang and die, and soaked roots suffer too. The lamp in the
sunroom is one for plants. The can is filled at the kitchen or the bathroom sink.

**TUTORIAL** in the menu walks through everything in a house to practise in (`lesson.rs`).

The intro is not a video: `film.rs` plays it in the house itself. Any key ends it, and it can be turned
off under **GRAPHICS SETTINGS**.

It starts on the whole screen. **RESOLUTION** lists what the monitor can show in its own shape; the
house is drawn at that size and fills the screen, while the words stay sharp.

## Playing together

**CO-OP** in the menu. Up to four people in one house, which is the host's and is saved by the host.
A guest's own house waits for them untouched.

* **HOST ONLINE** gives a code like `K7Q-4MZ`. Friends type it under **JOIN WITH A CODE**. There is no
  server of ours: the games find each other through the public BitTorrent address book (`oz_net::dht`).
  A few strict routers do not let that through.
* **HOST ON LOCAL NETWORK** asks nobody outside. Others on the network see the game listed on the page.
* Everybody needs the same version. Only the host can speed up time or sleep.

It saves by itself to `opnix-zone/sill/` in the user's config folder, and whenever asked under **SAVE GAME**.
There can be ten save files; a new game asks for a new one or for one to overwrite.

For Linux as one file: `packaging/build-appimage.sh sill` makes `dist/TheGreenThumb-x86_64.AppImage`.

## Where things are

| | |
|---|---|
| **The rules, without a picture** | |
| `play.rs` | walking, pots, soil, seeds, water, and how plants fare; `play/guests.rs`: what others do in the house; `play/keep.rs`: the house as text |
| `plants.rs`, `house.rs`, `light.rs`, `shape.rs` | what grows (`Species::def` says how fast, and what it likes), where, in what light, and how all of it is shaped |
| `coop.rs` | several people in one house; `coop/wire.rs`: what they say to one another, as bytes |
| `chooser.rs` | the one button that everything branches out from (`scene/twigs.rs` draws it) |
| `lesson.rs`, `film.rs` | the tutorial and the intro |
| **The game around them** | |
| `game.rs` | whose house is played in, and going from one to another |
| `menu.rs`, `settings.rs`, `files.rs`, `keys.rs` | the menu, what can be set, what is kept on disk, and what can be done with which keys |
| `hands.rs`, `net.rs` | what the player presses, and other players |
| **What is seen and heard** | |
| `scene.rs`, `grain.rs`, `folk.rs` | the picture, textures, and other people (`scene/people.rs` moves them) |
| `face.rs` | everything written; `face/menu.rs`: how the menu looks; `face/texts.rs`: the words |
| `sound.rs` | everything heard, from the recordings in `sounds/` (all CC0, see `sounds/SOURCES.md`) |

`SILL_SHOTS=folder` takes pictures of the scenes in `shots.rs` and closes the game; pushed to a branch that
begins with `look`, GitHub does it and prints them into the log.

Doorways stay clear: `house.rs` has tests that nothing stands in one and that every room can be walked to.

It is not on the shelf of `opnix_zone` yet.
