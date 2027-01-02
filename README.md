# The Green Thumb

![A potted plant](packaging/sill.png)

A quiet house with good light, seen in first person. Set out pots, fill them with soil, sow one of eight kinds of seed, water them, and watch them grow — alone or with up to three friends.

> **The Green Thumb has moved to [Opnix Zone](https://github.com/pyrotek45/opnix-zone).** New versions are made there, in
> [`games/sill`](https://github.com/pyrotek45/opnix-zone/tree/main/games/sill). This repository is an archive and is no longer updated.

## Play now

Get the newest version from **[Opnix Zone](https://github.com/pyrotek45/opnix-zone)**. With Rust installed:

```bash
git clone https://github.com/pyrotek45/opnix-zone
cd opnix-zone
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

The Green Thumb itself is the crate **`games/sill`**. In Opnix Zone it is also on the shelf with all the other games.

## Licence

MIT (see workspace `Cargo.toml`). Sounds are free recordings; sources listed under `games/sill/sounds/`.
