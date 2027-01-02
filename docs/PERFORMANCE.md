# What a frame costs, and what was learned about it

For whoever changes how something is drawn. Add to it whenever you learn something: a page of
measurements saves the next one a day. The parts themselves are described in
[ARCHITECTURE.md](ARCHITECTURE.md), "Drawing smoothly".

The aim: **everything on, on a weak computer.** The best settings are the usual ones. When a machine
cannot keep up it draws fewer pixels by itself (KEEP IT SMOOTH), and nothing else changes. That is
worth another 15 to 25 % at 1280 x 720; larger windows have more pixels to give up.

## Measuring

```bash
cargo build --release -p opnix_zone --features profile
tools/bench.sh /tmp/before            # every game, or: tools/bench.sh /tmp/before ledge gapworks
```

One line for each game, and in the folder a picture and the whole profile. Then change something,
measure again, and **put the two pictures side by side**: a quicker frame with something missing is
the usual way to be wrong.

* The number to compare is **milliseconds of work**: the time all processors together spent on a
  frame. Without a graphics card that is the drawing too. It hardly minds what else is running;
  the milliseconds "each" do. Readings of the same program differ by up to 5 %.
* `ms on the graphics card` in the logs says which *pass* it is. Look there first. In every game but
  HUSH the drawing was more than nine tenths of the frame, and all systems of the game together
  a few milliseconds.
* The software renderer (lavapipe) is not a graphics card. It makes too much of many triangles and of
  MSAA, and too little of memory: large targets and many passes hurt a laptop's chip more than
  it shows. What helps on both is fewer pixels lit and fewer passes.
* `OPNIX_LIGHT=whole` draws with Bevy's own light, to compare with `swift`. `OPNIX_SHARE=0.5` draws
  the world with half the pixels each way.
* A game that plays a script fakes `Time<Real>` too. Measure with `std::time::Instant`.
* A scene is still loading for ten seconds or more here. `bench.sh` waits until readings agree;
  look at the picture before you believe a number, black ones are quick.

To compare with an older version, use a second checkout with the same target folder, and do not
edit the first while it builds:

```bash
git worktree add --detach ../before <commit>
```

Faster builds while trying things (not for a release):
`CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_INCREMENTAL=true`,
and `mold` as the linker. On a bare Ubuntu it needs `libwayland-dev libasound2-dev libudev-dev
libxkbcommon-dev libxkbcommon-x11-dev`, and to run without a screen `mesa-vulkan-drivers xvfb imagemagick`.

## Where it stands

Milliseconds of work for a frame of 1280 x 720 at the best settings, on four processors and no
graphics card, before and after the first round of this:

| | before | after | what did it |
|---|---|---|---|
| Shelf | 1190 | 540 | lamp shadows take turns, FXAA for MSAA |
| Slipstone, a race | 810 | 480 | FXAA for MSAA, depth first, swift light |
| Reflex | 970 | 600 | the same |
| Ledge | 1810 | 630 | the same |
| Starbreak | 1200 | 450 | the same |
| Nightpatch, GOOD (the usual) | 2470 | 1050 | the same, and lamp shadows take turns |
| Nightpatch, EVERYTHING | 2470 | 2140 | keeps MSAA until the machine falls behind |
| Gapworks | 1500 | 1070 | plainer blur and occlusion that look the same, three cascades for four |
| Iron Town, horde | 910 | 760 | swift light, plainer occlusion, smaller bloom |
| Iron Town, lobby | 720 | 570 | the same |
| Hush | 220 | 220 | nothing changed: it was made for this |

## What was learned

**Light.** Bevy looks up a lamp's shadow before it asks whether the lamp reaches, and works out
highlights of a sun behind the wall. `swift` asks first: a tenth to a quarter off a whole frame for
the same picture. It patches the text of Bevy's shader and has a test that fails when Bevy
changes that text. With clear coat, glass or light maps a material still goes Bevy's slow way, so
do not put a clear coat on what covers the screen.

**Depth first.** `DepthPrepass` on the camera means only what is seen gets lit. Bevy does not
draw solid things from front to back, so without it walls behind walls are lit in full. Large gain
where rooms are full; a loss where there are many triangles and little behind other things (the
shelf goes without).

**MSAA is the dearest setting there is.** Four samples with HDR doubled the main pass, in Nightpatch
nearly tripled it. FXAA costs a tenth of that and looks the same on walls and roofs. Where it
fails: bright lines thinner than a pixel (cables, strips of light) fall into dashes. Make those a
little thicker, or keep MSAA for the best setting and let it go first when the machine falls
behind (`nightpatch::app::edges`). There is no two-sample MSAA everywhere: asking for it crashes.

**Shadows.** Every lamp with shadows draws all it shines on again, a round one six times. `turns`
draws them only when due. For the sun it is cascades times triangles; three were as good as four.
Things that throw no useful shadow should carry `NotShadowCaster`.

The Green Thumb has nine lamps that throw shadows. With all of them lit at night, seen from the garden,
a frame took 2150 ms in lavapipe, and 725 ms with `TurnsPlugin`, just after they were lit; with one, 645 and 515
(4 threads, 1280x720, the same picture). A lamp that was hidden and is
shown again takes a new place in the picture all shadows share: `turns` has to draw them all then,
and again a little later, for the first time the shaders may not have been ready. Its grow lights throw none: six spots without a shadow are cheap.
Its fires flicker only in brightness: a light that moves, however little, has all its shadows drawn in every frame.

**A sun that moves has to move with every frame.** Turning it only every so often saves nothing, for its shadows are drawn
anew in each frame anyway, and one sees them twitch. What does cost is changing a material: the sky's colours
may well follow in steps (`day` in `games/sill/src/scene.rs`).

**Shaders are made the first time something needs them**, and the picture stops meanwhile. A game started by
itself inserts `oz_shell::LoadsFirst`: its loading screen stays until all are made. While `Curtain::closed`,
have a crumb of every material before the eye, each with and without a shadow, and a lamp that throws one
(`games/sill/src/scene/ready.rs`). `RUST_LOG=oz_shell=debug` lists every shader and says when loading was over:
none but those of a changed setting should come after that line.

**Bloom** is mostly its two largest steps. `swift::glow` makes it from 360 lines instead of 512: a
third off, and no difference to be seen.

**Occlusion (SSAO)** at `Low` looks the same as at `High` in these games, for less than half. A good
part of it is there at any quality, so turning it off is still a saving.

**Depth of field**: `Gaussian` for `Bokeh` is half, and in Gapworks nobody can tell.

**A picture for the world and one for the words.** The small picture has the format windows have
(`Bgra8UnormSrgb`), or every pipeline is made again when it first turns small, and the screen is
black meanwhile. Changing MSAA, HDR or the shadow filter while playing does the same: choose moments.

**Try the automatic part on something really slow.** For long `Pace` took every frame over a quarter
of a second for a hitch, so the slowest machines of all were never helped. The software renderer is
such a machine: start a game as a player would (no script, `vsync=false` in `shared.txt`,
`OPNIX_PROFILE=3 RUST_LOG=warn,oz_engine=debug,oz_client::pace=debug`) and it says what it chooses. Under
Xvfb no window has the focus, and then nothing is judged: `xdotool search --onlyvisible --name . windowfocus`.
It also has to count frames, not only seconds, before it believes a change: at three frames a second
the next ones were asked for before it. And a step has to be large enough to be measured.

**Low settings must be cheaper.** Gapworks' LOW put MSAA on. Look at what each step really does.

**What there can be any number of has to be small.** A grown plant of The Green Thumb weighed about 3 MB, and a thousand of
them ran a machine with 16 GB out of memory. Its meshes now live on the graphics card alone (`RenderAssetUsages::RENDER_WORLD`)
and are packed (`scene.rs`, `packed`). Do not pack the places of such a mesh with Bevy 0.20.1: it forgets their size on the way
to the card and draws nothing, without a word in the log. Memory that fell by a lot is a reason to look at the picture.

**What is hidden still weighs.** The Green Thumb had its three houses in one world and hid two of them, with every plant in
them. Now only the map one is in exists (`scene.rs`, `maps`): all of it hangs from one root, which goes when one leaves, and
the next is built in the dark of the way there, which lasts until the plants are drawn. The rules still know every house, for
numbers are light, and what was planted goes on growing.

**Do not draw a whole room again because one number in it changed.** The Green Thumb drew three storage rooms anew at
every harvest, up to 430,000 points in one frame, and it was felt as a stutter. Now what lies together is a part of its own
(`sill/src/scene/stores.rs`, `Part`), one is drawn in a frame, and the slow ones only when somebody is near.

**What changes little by little is shaped beside the game.** A dry plant that is watered gets up again in a second, and The Green Thumb shaped it two dozen times
on the way, up to 21 ms each (hydrangea; 4 ms for most), which was felt as a stutter. Now points, light and packing are made on a thread of the
`AsyncComputeTaskPool`, and the old plant stays until the new one is ready (`sill/src/scene.rs`, `shaped`, `Drawn::next`).
`how_long_a_plant_takes` there measures it.

**Leaves do not thin out, they become cards.** A grown plant of The Green Thumb has 17,500 triangles on average, and had them at
any distance, in the depth, the picture and each cascade of the sun's shadow. Making corners that share a cell one (as
`oz_engine::lod` does) lost the petals: flowers faded as one went away. Now each leaf, petal or berry far off is a diamond just as
large and of the same colour (`Shape::coarser`), lit from the side the leaf was: check which way the corners go round, or all
of it is too dark. 4,200 triangles are left from 5 m on, 2,400 from 10 m and 1,700 from 20 m. `VisibilityRange::abrupt` chooses,
which needs no shader of its own. With 200 plants in the yard a frame took 2,351 ms in lavapipe and 954 ms after that; with none, 505
(4 threads, 1280x720, `SILL_BENCH=crowded`).

More on this, and what of it belongs in the engine: [plans/ENGINE_PERFORMANCE.md](plans/ENGINE_PERFORMANCE.md).

**A list of files is not worth opening them all.** The page with the saves of The Green Thumb put every house together, pot by pot,
to say how many plants there are. That takes 0.4 s for a house with 2,000, and there can be ten. `Play::glance` only reads the lines.

**Meshes** are mostly given to the graphics card and gone from memory: asking one for its
vertices then panics. Count on `RenderAssetUsages`.

**A page of words is drawn on the processor**, one point at a time. Full areas are most of it:
`Canvas::rect` fills whole rows at once, which took a quarter off a page of HUSH's guide (now 2.7 ms
at 640 x 360). A page that `covers` the world has the world behind it drawn only now and then.

## Ideas not tried yet

* Gapworks: a quarter of the frame is triangles (380,000, drawn five times). `oz_engine::lod` for its
  scenery, or fewer corners on bushes far off.
* Occlusion at half size, for the shooters and Gapworks.
* Nightpatch: a dozen small lamps along the light strip, each for every pixel near it. They could be
  baked, or be fewer.
* `oz_client/src/surfaces.wesl` makes two kinds of noise for each pixel; a texture would do.
* Iron Town's great battlefields draw some 900,000 triangles, each twice (early for the depth, then lit):
  a third is solid walls and floors, which have no plainer version (`statics.rs`, `Tier::Solid`), the rest
  land and large props. `OPNIX_FRAMETIME=5` prints who has how many. It is most of a frame for the
  software renderer; how much for a real card nobody has measured.
* Everything here on a real, weak graphics card.
