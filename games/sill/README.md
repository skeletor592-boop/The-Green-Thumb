# The Green Thumb

A quiet house with good light, seen in first person. Stand pots on any surface, hang them from the
ceiling, fill them with soil, sow one of twenty kinds of seed, water them, and watch them grow. What is grown can be sold on the
computer in the office, which also orders seeds, pots, soil, shelves, hooks and grow lights. They come in
a parcel to the front door.

```bash
cargo run --release -p sill
```

| | Keyboard and mouse | Controller |
|---|---|---|
| Walk, look | W A S D, mouse | sticks |
| Use the tool | click (hold for soil and water) or E | RT |
| Choose pots, soil, seeds, the can, hands, shelves, hooks or lights | right click or Q: the ring opens; mouse or wheel, click | LB: the ring opens; stick, A or RT |
| Another kind at once; turn the pot in your hands | wheel, or [ and ] | D-pad left, right |
| Snapping on or off: pots and shelves line up in rows, pots turn by eighths | V | A |
| Plant encyclopedia | G or Tab | RB |
| Straight to a tool | 1 to 6 | |
| Harvest, remove, undo | H, X, Z | X, Y, B |
| Lamp of this room | F | D-pad up |
| Faster time | T | D-pad down |
| Sleep till morning | N | Select |
| Crouch, hurry | C, Shift | right stick, left stick |
| Menu | Escape | Start |

These are the usual keys. All of them but Escape, Start, the mouse and the sticks can be changed under
**CONTROLS** in the menu, which also has the graphics and the sound settings.

A minute in the house is a second for you, so a day takes 24 minutes.
Time stands still while the menu, the ring, the computer, the storage list or the encyclopedia is open; with friends,
while the host has the menu open. T makes it quicker. How bright a spot is counts: the card beside a pot says so. Plants in the
dark grow long and pale, dry ones hang and die, and soaked roots suffer too. The lamp in the
sunroom is one for plants. The can is filled at the kitchen or the bathroom sink.

**TUTORIAL** in the menu walks through everything in a house to practise in (`lesson.rs`).

The intro is not a video: `film.rs` plays it in the house itself. Any key ends it, and it can be turned
off under **GRAPHICS SETTINGS**.

It starts on the whole screen. **RESOLUTION** lists what the monitor can show in its own shape; the
house is drawn at that size and fills the screen, while the words stay sharp.

A loading screen comes first: all shaders are made behind it (`scene/ready.rs`), so that nothing stutters later.

## Money, parcels and the storage room

* The **computer** is in the office. **SELL** lists the harvest and every plant that is fully grown; the
  pot and its soil stay. The other pages put things in the cart, and the cart orders them.
* The parcel is at the **front door** half an hour later (30 seconds). Look at it and open it: what was in
  it is in storage.
* The **storage room** shows on its racks what there is, and lists it. Pots, seeds, soil and shelves are used up
  as they are put out; taken away, pots and shelves come back.
* **Shelves** hang on walls or stand on the floor, and pots stand on them. **Hooks** and rails take hanging
  pots, which need one. **Grow lights** shine from 6 to 22, and what is under them grows as in the sun.

## Playing together

**CO-OP** in the menu. Up to four people in one house, which is the host's and is saved by the host.
A guest's own house waits for them untouched.

* **HOST ONLINE** gives a code like `K7Q-4MZ`. Friends type it under **JOIN WITH A CODE**. There is no
  server of ours: the games find each other through the public BitTorrent address book (`oz_net::dht`).
  A few strict routers do not let that through.
* **HOST ON LOCAL NETWORK** asks nobody outside. Others on the network see the game listed on the page.
* Everybody sees what the others do: pouring, filling the can, sowing, carrying, typing. Money and storage are shared.
* Everybody needs the same version. Only the host can speed up time or sleep.

It saves by itself to `opnix-zone/sill/` in the user's config folder, and whenever asked under **SAVE GAME**.
There can be ten save files; a new game asks for a new one or for one to overwrite.

The Windows program carries its icon in itself (`build.rs`, from `packaging/sill.ico`, which holds `sill.png` in seven
sizes); `oz_shell::icon` puts it on the window too.

For Linux as one file: `packaging/build-appimage.sh sill` makes `dist/TheGreenThumb-x86_64.AppImage`.

## Where things are

| | |
|---|---|
| **The rules, without a picture** | |
| `play.rs` | walking, pots, soil, seeds, water, and how plants fare; `play/guests.rs`: what others do in the house; `play/keep.rs`: the house as text; `play/shelving.rs`, `play/trade.rs`: putting up shelves, and selling, ordering and parcels |
| `shelves.rs`, `stock.rs` | the kinds of shelves, hooks and lights; what is owned, what it costs, and parcels |
| `books.rs`, `plants/guide.rs` | what the computer, the storage list and the encyclopedia show |
| `plants.rs`, `house.rs` (`house/wing.rs`: office, storage, hall; `house/yard.rs`: the garden), `light.rs`, `shape.rs` | what grows (`Species::def` says how fast, and what it likes), where, in what light, and how all of it is shaped |
| `coop.rs` | several people in one house; `coop/wire.rs`: what they say to one another, as bytes |
| `chooser.rs` | the ring that everything is chosen from (`scene/ring.rs` draws it) |
| `lesson.rs`, `film.rs` | the tutorial and the intro |
| **The game around them** | |
| `game.rs` | whose house is played in, and going from one to another |
| `menu.rs`, `settings.rs`, `files.rs`, `keys.rs` | the menu, what can be set, what is kept on disk, and what can be done with which keys |
| `hands.rs`, `net.rs` | what the player presses, and other players |
| **What is seen and heard** | |
| `scene.rs`, `grain.rs`, `folk.rs` | the picture, textures, and other people (`scene/people.rs` moves them); `scene/stores.rs`: shelves, parcels, storage and grow lights |
| `face.rs` | everything written; `face/menu.rs`: how the menu looks; `face/books.rs`: the computer and the encyclopedia; `face/texts.rs`: the words |
| `sound.rs` | everything heard, from the recordings in `sounds/` (all CC0, see `sounds/SOURCES.md`) |

`SILL_SHOTS=folder` takes pictures of the scenes in `shots.rs` and closes the game; pushed to a branch that
begins with `look`, GitHub does it and prints them into the log.

Doorways stay clear: `house.rs` has tests that nothing stands in one and that every room can be walked to.

It is not on the shelf of `opnix_zone` yet.
