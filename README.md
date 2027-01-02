# The Green Thumb

![A potted plant](packaging/sill.png)

A quiet house with good light, seen in first person. Set out pots, fill them with soil, sow one of
a hundred and forty-four kinds of seed, water them and watch them grow. Build raised flower beds, plant trees out in the yard,
or grow greens in water. Sell what is grown on the computer, order
seeds, pots, shelves, flower beds, hydroponics and grow lights, and open the parcels at the front door. Alone or with up to
three friends.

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

- **A hundred and forty-four plants**, each with its own light and water needs
- **Pots of many kinds**, including hanging ones, raised beds, shelves and hydroponics
- **Light and care matter** — plants in the dark grow leggy; dry ones wilt and die; overwatered roots suffer
- **Time control** — normal, 6×, or 30×; sleep until morning
- **Co-op** — up to four players in one house (host online with a short code, or local network)
- **Tutorial** and an in-house intro (not a video)
- Full **keyboard, mouse, and controller** support; rebindable controls
- Saves automatically; up to ten save slots

## The engine

Made with [Opnix Zone](https://github.com/pyrotek45/opnix-zone) by pyrotek45 (MIT licence), whose code
and other games are in this repository as well, from commit `97e866b`, with the engine's crates brought up to `124c4f2`. Its own page is
[docs/OPNIX_ZONE.md](docs/OPNIX_ZONE.md). The Green Thumb itself is in `games/sill`.

## Licence

MIT (see workspace `Cargo.toml`). Sounds are free recordings; sources listed under `games/sill/sounds/`.
