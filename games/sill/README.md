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
| Tool | 1 to 5, or Q and R | LB, RB |
| Kind of pot or seed | wheel, or [ and ] | D-pad left, right |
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

* `shape.rs`, `plants.rs`, `house.rs`, `light.rs`, `play.rs`: the whole game without a picture, and its tests.
  To change how fast something grows or what it likes, see `Species::def` in `plants.rs`.
* `coop.rs`: several people in one house, what they say to one another, and tests with several at once.
  `net.rs` carries that over the network. `folk.rs`: what the others look like.
* `grain.rs`: textures. `scene.rs`: the picture. `hands.rs`: controls. `keys.rs`: what can be
  done, and the usual keys for it. `face.rs`: everything written.
  `sound.rs`: everything heard, from the recordings in `sounds/` (all CC0, see `sounds/SOURCES.md`). `game.rs`: menu, settings and saving.

Doorways stay clear: `house.rs` has tests that nothing stands in one and that every room can be walked to.

It is not on the shelf of `opnix_zone` yet.
