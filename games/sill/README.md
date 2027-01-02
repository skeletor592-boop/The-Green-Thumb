# The Green Thumb

> This copy is an archive. The game is now kept in [Opnix Zone](https://github.com/pyrotek45/opnix-zone/tree/main/games/sill).

A log cabin in the mountains, later an apartment over the city and a large house with a garden, seen in first person. Stand pots on any surface, hang them from the
ceiling, fill them with one of several soils, sow one of a hundred and forty-four kinds of seed there or in the beds of the yard, water them, and watch them grow. What is grown can be sold on the
computer in the workroom, which also orders seeds, pots, soil, shelves, hooks and grow lights. They come in
a parcel to the front door.

```bash
cargo run --release -p sill
```

| | Keyboard and mouse | Controller |
|---|---|---|
| Walk, look | W A S D, mouse | sticks |
| Use the tool | click (hold for soil and water) or E | RT |
| Choose pots, soil, seeds, cans, fertilizer, hands, shelves, hooks or lights | right click or Tab: the bag opens; click on a thing. Wheel scrolls, Q and E turn the pages, right click closes | LB: the bag opens; stick or D-pad, A takes, LB and RB turn the pages, B closes |
| Search the bag, the shop, the storage list or the encyclopedia | F or a click on the field at the top, then type; arrows choose, Esc stops | Y, then the D-pad writes: up and down a letter, right the next, left back; A done, B stops |
| The next of the ten boxes; turn the pot in your hands | wheel, or [ and ] | D-pad left, right |
| Turn what you are about to put down: pots by an eighth, or a little with snapping off; furniture by a quarter | R | Y |
| Snapping on or off. On: pots and furniture line up in rows and go flush to walls. Off: they go just where you look, and not at all where they would go into a wall | V | A |
| Plant encyclopedia | G | RB |
| Straight to a box, or put away what is in it; in the bag: put the thing in that box | 1 to 0 | in the bag: X, for the box that is chosen |
| Harvest, remove (it asks first), undo | H, X, Z | X, Y, B |
| Lamp of this room | F | D-pad up |
| Faster time | T | D-pad down |
| List of notifications | N | Menu: NOTIFICATIONS |
| Sleep till morning, from 16:00 on | look at the bed in the bedroom, left click | the same with RT |
| In the shop and the bag: put it in order by type (again for the next type: trees first, shrubs first and so on), name, price, what you have, days to grow or the light it likes | click on the buttons, or R | X |
| In the bag: the same | click on the buttons, or R | LT |
| Jump | Space | LT |
| Cook on a stove or fire that burns, pollinate flowers | H | X |
| Chat, in co-op | Enter or Y; Tab for ready words | Menu: CO-OP, LB and RB for ready words |
| Ping: show friends where you look | Q | View |
| Crouch, hurry | C, Shift | right stick, left stick |
| Menu | Escape | Start |

These are the usual keys. All of them but Escape, Start, the mouse and the sticks can be changed under
**CONTROLS** in the menu. It shows a keyboard and a mouse with a line from every action to its key, and on a
second page (Q and E, or LB and RB) a controller. Press a label, then the new key or button.

A minute in the house is a second for you, so a day takes 24 minutes.
Time stands still while the menu, the bag, the computer, the storage list or the encyclopedia is open; with friends,
while the host has the menu open. T makes it quicker. How bright a spot is counts: the card beside a pot says so. Plants in the
dark grow long and pale, dry ones hang and die, and soaked roots suffer too: take a bag of soil, look at the pot and click,
and the wet soil is swapped for fresh. Too little light, or too much sun for one
that likes shade, costs health every day, the more the further off it is, until it stands where it likes it. The lamp in the
sunroom is one for plants. Cans are filled at a sink, or at a tap outside.

**Three ways to play** (`play/story.rs`) are asked for by NEW GAME, and kept in the save. **STORY** begins in Wren's cold
cabin: letters from a neighbor come in eight chapters, with one thing to do after the other and something for each. What is
next stands under the clock, and the last letter can be read again in the menu. **FREE PLAY** is the same without goals.
**CREATIVE** has all three houses and endless supplies: nothing costs, falls ill or dies, time does not stop at night, and
fertilizer makes a plant grow up at once. Friends play in the host's way.

**Things in the houses** (`house/fittings.rs`, `scene/fittings.rs`) can be used with the same button as everything: the wood
stove and the fire outside at the cabin, with a log to sit on; the kitchen stove, the bath, the fridge and the fountain at the house with the garden;
the stove, the fridge, the shower and the fire on the roof at the apartment.
Friends see and hear them, and they stay on until somebody turns them off.

**Nights** (`play/night.rs`, `face/report.rs`): from 16:00 on one can sleep till 7:00, and reads in the dark what was done
since the last night. Whoever stays up gets to 5:00: then time stops, nothing grows, and a notification says so, until they
sleep. The page stays until you press any key or button, and the new day waits for that too; with friends each reads for
themselves, and the day goes on with the host. The clock counts 24 hours, or AM and PM (UI SETTINGS).

**Water** (`play/water.rs`, `scene/water.rs`): the garden hose is on the computer under WATER, $25. Once its
parcel is open it hangs on every spigot outside, joined to the tap (`scene/spigot.rs`): cans are filled with it there, and
taken along, by the spigot or from the bag, it sprays seven metres far and never runs empty. Whenever it is not in
somebody's hand it hangs there, and it goes back by itself when they step into the house. Automatic watering is on the computer under WATER, $150 for each house: sprinklers in the
beds that spray all around them, and a dripper in every pot, at 6 every morning. It can be turned off there. Water costs $1 for ten litres, from
cans too; the bill comes in the morning, and is never more than there is.

**Weather** (`weather.rs`, `play/sky.rs`, `scene/weather.rs`) changes every six hours or so, and is another one over each house; it stands under the clock. Rain waters what is in the open,
and a storm may soak it, and breaks tall plants. Wind and a heat wave dry the soil, and snow harms exotic plants and succulents. People are told of a storm, heat or snow a few hours before, if something stands
in its way. A roof, a shade or a greenhouse keep all of it off, and it never kills a plant by itself. The first day is always clear. Everything follows from one number of the game and the clock, so friends see the same.

**Orders** (`play/orders.rs`) are on the computer under ORDERS: people ask for plants or harvests, and pay half as much again as the market, or twice as much. Take an order, grow it in the days there are, and press SEND IT. Each brings points for
your **reputation**, as many as the plant is hard to grow, 1 to 5. The better that is, from NEW IN TOWN to FAMOUS, the harder and dearer are the plants people ask for. An order that was taken and is not sent in time costs points;
an offer nobody takes costs nothing. Nobody orders in Creative.

**Notifications** (`notices.rs`): thirsty, sick and grown plants, bills, parcels and friends show up at the top right.
The last forty can be read in a list, a page for plants, one for money and parcels, and one for house and friends. New ones are bright with a full dot and
counted on their page; what one has looked at for a moment is read, and steps back with a ring. MARK ALL AS READ sees to all at once, and then clears the list.
Click on one, or choose it in the list, and a marker points to where it is for a few seconds, through walls as well (`play/marks.rs`, `face/marks.rs`). Resting the pointer on one reads it.
UI SETTINGS says whether all of them come up, only the urgent ones, or none; off takes the bell away too, and then nothing slows a fast clock down.
A bell at the top right counts the ones not read yet; UI SETTINGS has it on, fading away, or off.

**Ten boxes** at the bottom hold what you want at hand; an empty one is your bare hands. The key of the box you
hold puts it away and leaves your hands free; once more takes it out again. What is written over the boxes goes away
after a few seconds, and comes back when there is something new to say. A box is empty again once the last of what was in it is used up, and HANDS can be put in one like any tool. The **bag** opens where you left it, the first time on what the pot before
you needs. It only shows what you have; ALL has all of it, and TOOLS has the hands, shovel, shears and rake.
FILTER (`sieve.rs`) shows only some: a type of plant, the light or water it likes, where a pot goes and how large it is. CLEAR takes it away.

**Soils** (`soils.rs`): potting soil suits everything, cactus mix dries quickly, rich compost makes plants grow
faster, coconut coir stays damp. They can be mixed: fill a pot partly with one and the rest with another, or click
again on a full pot to work another soil into it. New soil for a pot that is too wet takes a moment: hold the button. A mix does a bit of what each of its soils does. Perlite can go into any, up to
two fifths: it lets water through and air to the roots. Looking at a plant tells every soil on a line of its own, then
what it was fed (green) and treated with (purple). Exotic plants have their names in gold.
**Fire** dries: what stands within two and a half metres of one that burns gets dry up to four times as fast. **Cans** (`cans.rs`) differ in what they hold, how
fast they pour and how wide; each keeps its own water, and one of a kind is enough for the house.

**Heavy pots** are carried slowly: the larger one is, and the more soil and water it holds, the slower you walk (`Pot::weighs`).

**Trees** begin in a pot like everything else, but a pot only holds them until they are saplings (a little under
half grown). Then they ask to go outside: carry one out, look at a bed or the lawn and put it down. It takes root,
the pot goes back to the storage room, and the tree grows a trunk and becomes several times the size. Leave room around it. Trees that
were fully grown in pots before this was so stay as they are.

**Flower beds** (`shelves/beds.rs`) are on the computer under BEDS: of timber or stone, 0.8 m square or twice as long, and
from a low frame up to waist level (0.25, 0.45, 0.7 and 0.95 m). Put up near one another they click together, flush
and in line, so rows, corners and steps of different heights can be made of them. Seeds go straight into
their soil, in the yard, on the deck or indoors; trees take root in them under the sky. Round ones are for a tree or a
shrub. All beds a yard comes with (`house/garden.rs`) are of these kinds too, and can be moved or put away.

**Shades** (`shelves/shades.rs`) are under SHADES: parasols, frames and little covers that fit over a raised bed, and a sail for the
yard, and blinds that hang at a window. What stands under or behind one gets about half the sunlight, and all of its
lamps. The button of everything in the shop is PLACE THE ORDER: it orders that, with whatever is in the cart.
What is bought only once, as cans and the hose, has no number to choose and says YOURS afterwards. A packet of seeds, a
fertilizer and a remedy can be used three times each (`stock::USES`). Long lists scroll with the wheel or by the bar beside them.

**Greenhouse** (`shelves/glass.rs`) is under GREENHOUSE: bays with a roof, sides and roofs for wider ones, ends and a door, all 2.4 m wide
and 1.2 m long, that click together in the yard as long and as wide as one likes. Benches fit in. What stands in a bay, or in the small propagator with its lid,
which also fits in a room, has it warm and moist: it grows a quarter faster, dries more slowly, and cuttings root twice as fast.

**Shelves for the yard** (`shelves/outdoors.rs`) are under SHELVES: cedar steps, a potting bench, an iron rack, a long bench, and boards on blocks.

**Hydroponics** (`shelves/hydro.rs`, `play/hydro.rs`) is under HYDRO: a counter garden with its own lamp, a tub,
a tower and a rack of channels. Herbs, greens and small fruit are sown into the cups without soil or food. As long as there is
water in the tank they never dry out and grow 1.6 times as fast. The tank is filled with a can, the hose or
automatic watering, and it says so when it is nearly empty. A little goes into the air every day, whether anything grows in it or not.

**Shovel and shears** (`young.rs`, `play/young.rs`) are always in the bag, under TOOLS. The shovel digs up a plant with its roots and the soil around them: look at an
empty pot, a bed or the lawn and plant it there, or press REMOVE to put it back. So plants go from pot to pot, from bed to pot and the other way round.

**More plants from one** (`Species::way`): the shears take a piece of any healthy plant that is half grown, unless it only comes from seed: a tip, a leaf, a pup, a baby plant or a part of the
clump, as its page in the encyclopedia says. It is in the bag under CUTTINGS. It gets roots in damp soil, and many kinds also in a ROOTING JAR of water, from where the
shovel moves it into soil. Rooting powder halves the time, and so does a greenhouse or the propagator.
A CULTURE JAR makes three plantlets of one piece in some days. Each is taken out with the shovel, and is soft at first: it has to get used to the open
air for a few days, in a greenhouse or the propagator without harm, elsewhere with some, and out of the sun.

**Overgrown** plants: about six days after it is grown, whatever nobody picks or trims gets long shoots and sells for less. The shears trim it in a **small game**: press while the line is in the green,
five times. Clean cuts do the plant good and give cuttings.

**Remedies** are small games too, each another one. They always help, and the better they are done, the sooner it is over:

* **Insect soap** (`play/hunt.rs`, `scene/swarm.rs`): the eye goes up to the plant itself, where the bugs run about on leaves and stems. Aim, spray them off, and walk round the plant for those behind it.
* **Neem oil** (`play/wipe.rs`): wipe a whole leaf with an oiled cloth, its bad spots longer. Let go to take new oil.
* **Sticky traps** (`play/swat.rs`): hold a yellow card among gnats. They come to it while it is still, and flee when it is fast.
* **Copper spray, root rescue and the others**: hit the spots on a leaf before the puffs run out.

**Flowers** of fruit plants can be pollinated while they bloom (`play/bee.rs`): you are the bee. Steer from flower to flower and round the spiders' webs; several in a row give more pollen,
and the more there is, the larger the next harvest, up to three times. **Cooking** (`play/tasks.rs`): on a stove or fire that burns, up to six pieces of what was picked
become a meal. Keep the heat in the green by holding and letting go; the better, the more it sells for.

Right click, B or Escape leave a game with nothing lost. **MINI GAMES** under UI SETTINGS turns them off, and then it is done at once (`play/chores.rs`, `face/chore.rs`, `face/sheets.rs`).

**Weeds** fill a bed in the open in four or five days and slow down what grows there. Take the **rake** from TOOLS and hold the button: every stroke brings some out.

**Climbers** (`plants/wall.rs`) grow up a wall, shelf or fence that they stand close to, as high as there is room.
**Plants turn brown** from the edges in when they dry out or have little health left, more the worse it is, and green again when they are well.
**Trees** by the side of a bed stay small, as their roots have no room: the card says so. **Birds** pass over the yards now and then by day (`scene/birds.rs`).

The **yard** can be walked, and seeds go straight into the soil of its beds. Pots stand on the lawn too. Each part of it has a name, which stands under the clock.

**TUTORIAL** in the menu walks through everything in a house to practise in (`lesson.rs`).

The **main menu** stands before pictures of the house full of grown plants. They are no files: the game takes them
as it goes, of a house made for them (`gallery.rs`). **EXIT GAME** in the middle of a game asks whether to save and
quit or to go to the main menu; both save.

The intro is not a video: `film.rs` plays it in the cabin itself. Any key ends it, and it can be turned
off under **UI SETTINGS**. In **STORY** every chapter begins with a **cut scene** of the same kind (`film/tales.rs`), before its letter:
Ida, Wren, Tomas and Rosa in the houses it tells of. Any key ends that too. With friends in the house only the letter comes, as their game goes on.

**STATS** in the pause menu tells everything that was done in this game (`menu/stats.rs`).

**CHARACTER** in the menu (`outfit.rs`, `folk.rs`, `scene/mirror.rs`) is how friends see you: a male or a female body, skin, hair, face, hat and the
colors of the clothes, with the figure beside the page. **SURPRISE ME** picks something at random.

There is **no limit** to pots, plants, shelves and lights. What can no longer be drawn in time is drawn with fewer pixels.

**FIELD OF VIEW** goes from 65 to 110 degrees, counted from the lower edge of the picture to the upper, and **UI SIZE** from 70% to 130%. A menu that gets too long
for the window scrolls. The bag, the computer and the encyclopedia grow as far as they fit, about 110% on a 16:9 screen.

**UI SETTINGS** holds what stands on the screen: its size, which notifications come up, whether the tips over the ten
boxes fade away, stay or are off, the same for the name of the item in the hand, whether the list of controls is at the left, and whether amounts and sizes are
told in litres and centimetres or in gallons, quarts and inches (`units.rs`). The intro at the start is turned off there too.
Pages that fill the screen, as the menu and the shop, only get smaller, never larger than it.

It starts on the whole screen. **MONITOR** in the graphics settings says on which one, if there are several. **RESOLUTION** lists what the monitor can show in its own shape, and the usual smaller sizes; the
house is drawn at that size and fills the screen, while the words stay sharp.

A loading screen comes first: all shaders are made behind it (`scene/ready.rs`), so that nothing stutters later.

## Music

Three slow pieces, made by the game itself while it runs (`music.rs`), play in turn. **SOUND SETTINGS** has a slider
for them and a list to choose one from.

**OUTPUT DEVICE**, on the same page, says which speakers or headphones are heard. It changes while everything goes on
playing. A device that is unplugged gives way to the system's own. (`oz_shell::speaker`, `vendor/bevy_audio`)

To hear music of your own, for example songs made with Suno, put MP3 or WAV files into `opnix-zone/sill/music/` in the
user's config folder (`%APPDATA%` in Windows, `~/.config` in Linux) and start the game anew. They are played in place of
its own, and stand in the list by the names of their files. At most eight are read.

## Fertilizer

Bought in the shop, a package is enough for three pots, and only one works at a time in a pot. Each works for some days
(`foods.rs`): plant food and slow pellets make a plant grow faster, bloom booster doubles what is picked,
rooting powder is for cuttings alone, seaweed tonic makes a sick plant well, and worm castings also keep the soil damp.

## Bugs and diseases

From the third day on, something can come to a plant (`ails.rs`). The game says so, it can be seen on the plant, and
whoever looks at it reads what helps. A plant that is left alone with it grows slowly, sells for less and dies after some days.

| | Comes | Remedies | For free |
|---|---|---|---|
| Aphids | at any time | insect soap, ladybugs | water washes some off |
| Spider mites | to dry plants | insect soap, neem oil, ladybugs | water washes some off |
| Mealybugs | mostly to succulents | insect soap, neem oil, ladybugs | pick off sick leaves with the harvest key |
| Fungus gnats | to soil that is always wet | sticky traps | let the soil dry |
| Powdery mildew | where it is too dark | neem oil, copper spray | pick off sick leaves |
| Leaf spot | to very wet plants | copper spray | pick off sick leaves |
| Root rot | where water stands in the pot | root rescue | let the soil dry; perlite keeps it away |

All but root rot spread to plants near by, so a sick one is best carried away. A remedy also keeps its kind away for some days,
and can be given before anything comes. The shop sells them under **REMEDIES**, and the last page of the encyclopedia
tells about each.

## Three houses

Everybody begins in the **mountain cabin**: one room with a stove and a kitchen, a place to sleep, a workroom with
the computer and the racks, a porch towards the lake, and beds to plant in. Second comes the **city apartment**, for $600: the top floor of an old
building, with a kitchen open to the living room, a bedroom, a bathroom with a shower, a study with the computer and the racks,
and a garden on the roof with the city around it. The **garden house** is for sale on the
computer, under **HOUSES**, for $1400, once the apartment is bought. Whoever has one keeps the others, and goes from one to another
on any computer. Plants go on growing in all; storage, money and parcels are the same in all. Saves from before
there was a cabin or an apartment, with the garden house, have all three. In co-op a house is bought for everybody, and
whoever goes to another takes everybody along (`Moved` in `play.rs`); what somebody carried goes back to its place.

Each is a map of its own. Only the one a player is in is loaded (`scene.rs`, `maps`), with what stands in it; the one they left
is taken out of memory in the dark of the way, so a full garden in one house does not slow down another. For the rules they
stand 100 metres apart in one plan (`house/site.rs`).

## Money, parcels and the storage room

* The **computer** is in the workroom of the cabin, in the study of the apartment, and in the office of the house. **SELL** lists the harvest and every plant that is fully grown, and **SELL ALL** under the list (R, or X on a controller) sells all of it: it asks once more if plants go with it; the
  pot and its soil stay. The other pages say how much you HAVE
  of each thing, and − and + beside it take it out of the cart or put it in; the cart orders them. You sit down
  for it, and the menu is on the monitor.
* The parcel is at the **front door** half an hour later (30 seconds). Look at it and open it: what was in
  it is in storage.
* The **storage room** shows on its racks what there is, and lists it. Pots, seeds, soil and shelves are used up
  as they are put out; taken away, pots and shelves come back.
* **Shelves** hang on walls or stand on the floor, and pots stand on them. **Hooks** and rails take hanging
  pots. Ceiling pots and wall pots bring their own chain or bracket and go up without one. In the bag pots can be sorted
  by size and by where they go. **Grow lights** shine from 6 to 22, and what is under them grows as in the sun.

## Playing together

**CO-OP** in the menu. Up to four people in one house, which is the host's and is saved by the host.
A guest's own house waits for them untouched.

* **HOST ONLINE** gives a code like `K7Q-4MZ`. Friends type it under **JOIN WITH A CODE**, or copy it
  and press **PASTE CODE AND JOIN**. The code stays the same the next time. There is no
  server of ours: the games find each other through the public BitTorrent address book (`oz_net::dht`), and
  public message boards that see only sealed posts. The page says when the code can be found.
  One strict router (a phone's hotspot, some providers) is got through; two of them are not, and then one
  side has to forward UDP port 27650.
* A line that breaks mends itself: the guest stays in the house, keeps their seat and what they did meanwhile.
* **HOST ON LOCAL NETWORK** asks nobody outside. Others on the network see the game listed on the page.
* Everybody sees what the others do: pouring, filling the can, sowing, carrying, typing. Money and storage are shared.
  A pot or tank that somebody fills is told of thirty times a second (`coop.rs`, `Busy`), so it fills for everybody while it is
  poured into, also if several pour into the same one. The names of friends are seen through walls.
* Everybody needs the same version. Only the host can speed up time. Anybody can go to bed:
  then everybody sleeps, reads what was done since the last night, and gets up beside that bed (`play/night.rs`).
* **Chat** (`chat.rs`, `face/chat.rs`): what friends write stands at the lower left for a while. Ready words need no keyboard. It is also on the CO-OP page while friends are there.
* **Ping** (Q, or the left middle button of a controller): a marker where you look, which everybody sees through walls for a few seconds.

It saves by itself, on a thread of its own, to `opnix-zone/sill/` in the user's config folder, and whenever asked under **SAVE GAME**.
There can be ten save files; a new game asks for a new one or for one to replace.
A new file is asked for its name, and **RENAME A SAVE** under **LOAD GAME** and **SAVE GAME** changes the names. **DELETE A SAVE** under **LOAD GAME** deletes one; it asks first.

The menu says at the bottom which **build** this is: how many commits it was made from (`build.rs`), so a higher number is a
newer one, and friends can see whether they have the same.

The Windows program carries its icon in itself (`build.rs`, from `packaging/sill.ico`, which holds `sill.png` in seven
sizes); `oz_shell::icon` puts it on the window and its class too, and names the program to the taskbar. Windows asks a window
for its icon, and one that is busy loading does not answer.

For Linux as one file: `packaging/build-appimage.sh sill` makes `dist/TheGreenThumb-x86_64.AppImage`.

## Where things are

| | |
|---|---|
| **The rules, without a picture** | |
| `play.rs` | walking, pots, soil, seeds, water, and how plants fare; `play/guests.rs`: what others do in the house; `play/keep.rs`: the house as text; `play/shelving.rs`, `play/trade.rs`: putting up shelves, and selling, ordering and parcels; `play/garden.rs`, `play/hydro.rs`: what grows in the earth and in water |
| `shelves.rs` (`shelves/beds.rs`, `shelves/hydro.rs`, `shelves/glass.rs`, `shelves/outdoors.rs`), `soils.rs`, `cans.rs`, `stock.rs` | the kinds of shelves, hooks, lights, raised beds and water systems, of soil and of cans; what is owned, what it costs, and parcels |
| `young.rs` (`young/looks.rs`: how they look), `play/young.rs`, `play/chores.rs` | cuttings, culture jars, shovel and shears, and the small games (`face/chore.rs` draws them); `play/hunt.rs`, `play/wipe.rs`, `play/swat.rs`, `play/bee.rs`: one of them each; `play/tasks.rs`: raking and cooking |
| `weather.rs`, `play/sky.rs`, `play/orders.rs` | the weather, what it does to plants, and what people order |
| `units.rs` | amounts and sizes in words, metric or US |
| `foods.rs` | the kinds of fertilizer: what each does and for how long |
| `ails.rs` | bugs and diseases, when they come, how they look, and the remedies |
| `books.rs`, `plants/guide.rs` | what the computer, the storage list and the encyclopedia show |
| `plants.rs` (`plants/wild.rs`, `plants/exotic.rs`, `plants/varied.rs`, `plants/newer.rs`: models; `plants/wall.rs`: what climbs), `house.rs` (`house/site.rs`: which place is which; `house/cabin.rs`: the cabin and its mountains; `house/flat.rs`: the apartment and its city; `house/garden.rs`: the beds each comes with; `house/wing.rs`: office, storage, hall; `house/yard.rs`: the garden), `light.rs`, `shape.rs` | what grows (`Species::def` says how fast, and what it likes; `plants/more.rs` and `plants/wild.rs` draw the later kinds), where, in what light, and how all of it is shaped |
| `coop.rs` | several people in one house; `coop/wire.rs`: what they say to one another, as bytes |
| `asks.rs` | the box that asks before something is removed or the game is left (`face/asks.rs` draws it) |
| `search.rs` | the field that the bag and the books are searched by |
| `bag.rs`, `bar.rs` | the bag that everything is chosen from, and the ten boxes (`face/bag.rs` and `face/bar.rs` draw them) |
| `lesson.rs`, `film.rs`, `gallery.rs` | the tutorial, the intro and the cut scenes (`film/tales.rs`), and the pictures of the main menu |
| **The game around them** | |
| `game.rs` | whose house is played in, and going from one to another |
| `menu.rs`, `settings.rs`, `files.rs`, `keys.rs` | the menu, what can be set, what is kept on disk, and what can be done with which keys |
| `board.rs` | where the keys, buttons, labels and lines of the controls pages are (`face/board.rs` draws them) |
| `hands.rs`, `net.rs` | what the player presses, and other players |
| **What is seen and heard** | |
| `scene.rs`, `grain.rs`, `folk.rs` | the picture, textures, and other people (`scene/people.rs` moves them); `scene/stores.rs`: shelves, parcels, storage and grow lights; `scene/things.rs`: everything one can own, as the books and the bag show it |
| `face.rs` | everything written; `face/menu.rs`: how the menu looks; `face/books.rs`: the computer and the encyclopedia; `face/fades.rs`: what goes away once it was read; `face/texts.rs`: the words |
| `sound.rs` | everything heard, from the recordings in `sounds/` (all CC0, see `sounds/SOURCES.md`) |
| `trailer.rs`, `trailer/` | the trailer: the game films its shots itself, `music.py` makes its music, `cut.py` puts both together with words |
| `music.rs` | the music, made in code, and the player's own |

`SILL_SHOTS=folder` takes pictures of the scenes in `shots.rs` and closes the game; pushed to a branch that
begins with `look`, GitHub does it and prints them into the log.

`SILL_BENCH=crowded` times that scene and closes the game: `SILL_BENCH_PLANTS=400` is how many plants stand in the yard and
`SILL_BENCH_FRAMES=100` how many frames count. Two tests press everything at random (`play/stress.rs`, `hands.rs`), and one
does it with three people in a house (`coop/tests.rs`); `SILL_SOAK=10` lets them go on ten times as long:

```bash
SILL_SOAK=10 cargo test --release -p sill whoever_presses_everything
```

Nothing lies in anything else: every stone, bed and wall of the yards says what ground it takes up, and `oz_engine::clash` finds what overlaps. A test does it for all
three houses, and the game writes a warning at its start.

Doorways stay clear: `house.rs` has tests that nothing stands in one and that every room can be walked to.

It is not on the shelf of `opnix_zone` yet.
