# The Green Thumb

![A potted plant](packaging/sill.png)

A quiet house with good light, seen in first person. Set out pots, fill them with soil, sow one of eight kinds of seed, water them, and watch them grow — alone or with up to three friends.

## Play now

**Download a build** from GitHub Actions:

1. Open the **[Actions](https://github.com/skeletor592-boop/The-Green-Thumb/actions)** tab.
2. Choose the newest successful **Build The Green Thumb** run (green tick).
3. Under **Artifacts**, download:
   - `TheGreenThumb-windows` — Windows `.exe`
   - `TheGreenThumb-linux` — Linux AppImage (make it executable: `chmod +x …`)

Or build from source (Rust **1.97.1+** required):

```bash
cargo run --release -p sill
```

How to play, controls, co-op, and layout: **[games/sill/README.md](games/sill/README.md)**  
Sound credits (all CC0): **[games/sill/sounds/SOURCES.md](games/sill/sounds/SOURCES.md)**

## What’s in the game

- **Eight plants** — basil, tomato, sunflower, lavender, monstera, snake plant, aloe, pothos — each with its own light and water needs
- **Six pot kinds**, including hanging pots from the ceiling
- **Light and care matter** — plants in the dark grow leggy; dry ones wilt and die; overwatered roots suffer
- **Time control** — normal, 6×, or 30×; sleep until morning
- **Co-op** — up to four players in one house (host online with a short code, or local network)
- **Tutorial** and an in-house intro (not a video)
- Full **keyboard, mouse, and controller** support; rebindable controls
- Saves automatically; up to ten save slots

## The engine

Built on **[Opnix Zone](https://github.com/pyrotek45/opnix-zone)** by pyrotek45 (MIT), whose code and other games live in this repository (from commit `97e866b`). Overview: [docs/OPNIX_ZONE.md](docs/OPNIX_ZONE.md).

The Green Thumb itself is the crate **`games/sill`**. It is not yet registered on the shared Opnix Zone shelf launcher.

## Licence

MIT (see workspace `Cargo.toml`). Sounds are free recordings; sources listed under `games/sill/sounds/`.
