# The Green Thumb

> This copy is an archive. The game is now kept in [Opnix Zone](https://github.com/pyrotek45/opnix-zone/tree/main/games/sill).

A quiet house with good light, seen in first person. Stand pots on any surface, hang them from the ceiling, fill them with soil, sow one of eight kinds of seed, water them, and watch them grow.

```bash
cargo run --release -p sill
```

Requires **Rust 1.97.1** (edition 2024). Pre-built Windows and Linux binaries are produced by the **Build The Green Thumb** workflow under the repository **Actions** tab.

## Controls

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
| Crouch, hurry | C, Shift | right stick click / left stick |
| Menu | Escape | Start |

These are the defaults. All of them except Escape, Start, the mouse, and the sticks can be changed under **CONTROLS** in the menu. Graphics and sound settings live there too.

## How it plays

- A day lasts **four minutes** at normal speed. Time can run at **1×, 6×, or 30×** (press T / D-pad down to cycle). Only the host can change time or sleep in co-op.
- How bright a spot is matters: the card beside a pot shows it. Plants in the dark grow long and pale; dry ones hang and die; soaked roots suffer. The sunroom lamp is made for plants.
- Fill the watering can at the **kitchen or bathroom sink**.
- **Eight species**: basil, tomato, sunflower, lavender, monstera, snake plant, aloe, pothos — each with its own preferred light and thirst.
- **Six pot kinds**, including hanging pots from the ceiling. There is a soft limit of about **70 pots** so weaker machines stay smooth.
- **TUTORIAL** in the menu walks through everything in a practice house (`lesson.rs`).
- The intro is not a video: `film.rs` plays it in the house. Any key ends it; it can be turned off under **GRAPHICS SETTINGS**.
- The game starts fullscreen. **RESOLUTION** lists modes the monitor can show in its native shape; the house is drawn at that size while UI text stays sharp.

## Playing together

**CO-OP** in the menu. Up to **four people** share one house (the host’s). The host’s house is saved by the host; a guest’s own house stays untouched.

- **HOST ONLINE** gives a short code (e.g. `K7Q-4MZ`). Friends join under **JOIN WITH A CODE**. There is no dedicated server: peers find each other through the public BitTorrent DHT (`oz_net`). **Strict NATs and some firewalls can block this.**
- **HOST ON LOCAL NETWORK** stays on the LAN. Others on the network see the game listed on the co-op page.
- Everyone must run the **same version**. Only the host can speed up time or sleep until morning.

Saves go to `opnix-zone/sill/` in the user’s config folder, and whenever you choose **SAVE GAME**. There are up to ten save slots; a new game can create a slot or overwrite one.

## Building

```bash
# Run
cargo run --release -p sill

# Tests and clippy (also run in CI)
cargo test --locked -p sill
cargo clippy --locked -p sill --all-targets

# Linux AppImage
packaging/build-appimage.sh sill   # → dist/TheGreenThumb-x86_64.AppImage
```

CI (`.github/workflows/sill.yml`) builds Windows and Linux artifacts on every push to `main` and on manual dispatch.

## Layout of the code

| Area | Files |
|---|---|
| **Rules (no picture)** | |
| Walking, pots, soil, seeds, water, growth | `play.rs`; guests: `play/guests.rs`; save text: `play/keep.rs` |
| Species, pots, house, light, mesh primitives | `plants.rs`, `house.rs`, `light.rs`, `shape.rs` |
| Multiplayer rules and wire format | `coop.rs`, `coop/wire.rs` |
| Tool chooser | `chooser.rs` (drawn by `scene/twigs.rs`) |
| Tutorial and intro | `lesson.rs`, `film.rs` |
| **Shell around the rules** | |
| Whose house, menus, settings, disk, keys | `game.rs`, `menu.rs`, `settings.rs`, `files.rs`, `keys.rs` |
| Input and networking | `hands.rs`, `net.rs` |
| **Picture and sound** | |
| Scene, textures, other players | `scene.rs`, `grain.rs`, `folk.rs` / `scene/people.rs` |
| HUD and menus | `face.rs`, `face/menu.rs`, `face/texts.rs` |
| Audio (optional feature) | `sound.rs` + `sounds/` (CC0; see `sounds/SOURCES.md`) |

`SILL_SHOTS=folder` takes pictures of the scenes in `shots.rs` and exits. Branches whose names start with `look` trigger the pictures workflow on GitHub.

Doorways are kept clear: `house.rs` has tests that nothing blocks a doorway and that every room is reachable.

**Not yet on the Opnix Zone shelf** — the game is not registered in `games/opnix_zone/src/games.rs`, so it is launched as the `sill` binary (or from the CI artifacts) rather than from the combined launcher.

## Notes for contributors

- Prefer named constants and plain comments; see the top-level `AGENTS.md` and `docs/` for house style.
- Plant meshes are fully procedural. High time speed can force frequent rebuilds; `scene.rs` limits how many plant meshes are regenerated per frame so the frame rate stays usable.
- Online co-op depends on DHT reachability; local network hosting is the reliable option on restrictive networks.
