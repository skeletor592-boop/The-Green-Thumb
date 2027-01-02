# For whoever works on the engine next: what The Green Thumb taught about speed

Notes from a stress test of The Green Thumb (`games/sill`), for the agent that takes them into the shared crates.
Read [PERFORMANCE.md](../PERFORMANCE.md) first: how to measure is there.

All times are from 4 processor threads at 1280 x 720 **without a graphics card** (lavapipe). Only compare them with each
other. Nobody has measured any of this on a real card: on one, triangles cost far less, and the gain will be smaller.

## Measured

| What | Before | After |
|---|---|---|
| A frame with 200 grown plants in the yard | 2,351 ms | 954 ms |
| The same, 95 of 100 frames under | 2,560 ms | 1,069 ms |
| The same with 60 plants | 948 ms | 680 ms |
| The same view with no plants (what the rest costs) | 504 ms | 507 ms |
| Memory with 200 plants | 2,641 MB | 2,631 MB |
| Triangles of a grown plant, on average of all kinds | 17,509 at any distance | 17,509 near; 4,153 from 5 m; 2,380 from 10 m; 1,730 from 20 m |
| Shaping the slowest plants (they vary by run) | 56 to 60 ms | 70 to 72 ms |
| Shaping a plant in the middle of the list | 7 to 8 ms | 13 ms |
| Reading one save with 2,000 plants for the list of saves | 371 ms | 0.5 ms |
| The rules of the game with 2,000 plants | 0.06 to 0.07 ms a frame, 0.6 ms at worst | not changed |

## Findings, the most useful first

1. **Drawing is nearly all of it, and most of that was far too fine plants.** Every plant was drawn whole at any distance, in
   the depth pass, the picture and the cascades of the sun's shadow. Look at the triangles of whatever there can be many of,
   times the passes, before anything else. The rules, with thousands of plants, were never worth touching.
2. **Joining corners that are near each other ruins leaves and petals.** That is what `oz_engine::lod::coarser` does. Thin small
   pieces fall together to lines and are gone, and a flower bed fades as one walks away.
3. **Make each small piece a card instead** (`Shape::coarser` in `games/sill/src/shape.rs`): find what hangs together, and
   where that is shorter than 4 cells, put one diamond in its place, as long, as large in area and of the average colour. What is
   round gets two, crosswise. Only larger pieces have their corners joined.
4. **Mind which side is lit.** The cards must go round the same way as the leaf did, and carry its average normal. Turned
   the other way all flowers were nearly black, and every test of size and number still passed: only the picture showed it.
   `leaves_far_off_are_cards_that_look_alike` checks it now.
5. **`VisibilityRange::abrupt` chooses between versions at no cost in shaders.** Bevy only needs other pipelines for ranges that
   fade. It is measured from the middle of the thing, so what stands at a border may change as one sways. Only still pictures
   were compared here: look at it in motion.
6. **The distances belong to a screen of 720 rows.** They are multiplied for larger windows and closer views (`finer` in
   `scene.rs`), in steps of a quarter, so that a gentle zoom does not touch every plant in every frame.
7. **Shape what comes into sight on another thread as well.** Plants that changed were shaped beside the game, but those of a house
   that was just loaded were shaped in its frames, two in each. Now all are. What one plants or puts down oneself
   still has to be there at once, and waits for the times in the table, which the far versions made longer. Shaping those
   later, beside the game, would win that back. (How much smoother loading is was not timed by itself.)
8. **Do not open files to list them.** The page with the saves put every house together. `Play::glance` reads the lines.
9. **Write saves on a thread, and through to the disk.** A save every 20 s was written in the game's frame, and without `sync_all`, so a
   power cut could leave an empty file. Each of those alone is a bad fix for the other: waiting for the disk in a frame is
   felt. Whoever reads, writes or deletes waits for the one under way (`games/sill/src/files.rs`).
10. **Turn KEEP IT SMOOTH off while you compare.** It spends what was saved on more pixels, and two versions then seem alike.
    `SILL_BENCH` does.

## What to do in the engine, in this order

1. **Measure on a real, weak graphics card** before building on these numbers.
2. **Move the cards of `Shape::coarser` into `oz_engine::lod`**, beside `coarser`, working on a `Mesh`. Look first whether
   any game that uses it has leaves that fade in the same way; that was not checked. Compare pictures at 3 times their size.
3. **Move `write_beside`, `finish` and `put` of `files.rs` into `oz_shell`** for every game that saves while it is played.
4. **Give `tools/bench.sh` an entry for The Green Thumb** (`SILL_BENCH=crowded`), and give `SILL_BENCH` the milliseconds of work:
   `oz_shell::profile::work` is only there with the feature `profile` now.
5. **Try the sun's shadow with coarser versions than the picture**, also close by. Nobody sees petals in a shadow. Not tried.
6. **Try one mesh for a plant rather than one for each material.** Fewer things to draw and to go through. Not tried.

## Not known

* Nothing was run on a graphics card, on Windows, or with a real controller.
* How it goes after hours of play *with a picture*: the long runs were of the rules, the menus and playing together only.
* Loading a house with 2,000 plants still takes 0.4 s, far more than four times one with 500 (17 ms), so something in it
  looks at every pot for every pot. Which part was not traced.
