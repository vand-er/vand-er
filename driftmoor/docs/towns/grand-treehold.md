# Grand Treehold (Tree Gnome Stronghold)

Loop sheet for #317. OSRS names appear here only; game content stays original.

Wiki refs are paths in the local copy (`../osrs-wiki-local`, under `pages/wiki/`). The local copy
drops map widgets, so tile coordinates come from the live wiki's map data for the page named
(the `{{Map}}`, `LocLine`, `ObjectLocLine` and `ItemSpawnLine` entries in its source, fetched
2026-12-06). Legs are OSRS steps (a diagonal is one tile), from the tile a player stands on to the
tile they stand on next.

- **coords**: the step count between the two standing tiles, plus the detours the plan forces.
- **+ladder**: both banks are on the first floor (plane 1). The bank pages and `Bank_booth`
  give the booth tiles but not the ladder or staircase tiles. Legs into a bank add an
  estimated 4 tiles for the walk to the ladder and the climb. Good to about 5 tiles.
- **guess**: one end has no coordinate; the reason is given.

Reference tiles used below:

| Place | OSRS tile | Source |
|---|---|---|
| North bank (in the great tree, plane 1) | booths 2441, 3487-3489 (stand x 2442) and 2448-2450, 3481 (stand y 3482); map centre 2444, 3485 | live `Bank booth` (Grand Tree locline), `Gnome Stronghold north bank` |
| South bank (plane 1, up a ladder) | booths 2444, 3424-3425 and 2447, 3424 / 3427; map centre 2446, 3424 | live `Bank booth` (south bank locline), `Gnome Stronghold south bank` |
| Great tree | centre 2466, 3492; floors 0-3 | live `Grand Tree` |
| Range (plane 1) and food shop | shopkeeper 2449, 3510, "by the cooking range north of" the chef, who stands "north of the bank" | live `Hudo`, `Recipe for Disaster/Full guide`; `Aluft_Gianne_snr..md` |
| Front gate | gatekeeper 2460, 3382 | live `Femi` |
| Spirit tree | 2460, 3446 | live `Spirit tree` |
| Glider (great tree top floor) | 2465, 3501, plane 3 | live `Gnome Restaurant` (Captain Errdo pin) |
| Agility course | log balance 2474, 3435; nets 2473, 3425 and 2485, 3426; branches 2473, 3422 (plane 1) and 2486, 3419 (plane 2); rope 2478, 3420 (plane 2); pipes 2484 / 2487, 3431-3435 | live obstacle pages (`Log balance`, `Obstacle net`, `Tree branch`, `Balancing rope`, `Obstacle pipe`, all "(Gnome Stronghold Agility Course)") |
| Yews | 2432, 3440; 2438, 3435; 2432, 3425 (north of the slayer master); 2478, 3392; 2488, 3393; 2493, 3394; 2492, 3400 (south-east) | live `Yew tree` |
| Magic trees | 2433, 3410; 2491, 3413; 2372, 3425 | live `Magic tree` |
| Flax (68 plants) | west patches 2403-2413, 3385-3390 and 2419-2426, 3397-3405; south-east patches 2466-2495, 3392-3412; single plants elsewhere | live `Flax` |
| Spinning wheels (plane 1, 3) | 2475, 3398; 2487, 3401; 2488, 3410 | live `Spinning wheel` |
| River rod fishing spots (7) | 2382-2391, 3407-3423 | live `Rod Fishing spot (lure, bait)` ("South-western Tree Gnome Stronghold") |
| Essence teleporter's cave | entrance 2403, 3418, "just east of the bridge" | live `Cave entrance (Brimstail's cave)`, `Gnome Restaurant` |
| Slayer cave entrance, slayer master | 2428, 3425; master 2432, 3423 | live `Stronghold Slayer Cave`, `Nieve` |
| Tree patch | gardener 2436, 3415 | live `Prissy Scilla` |
| Fruit tree patch | gardener 2477, 3447 | live `Bolongo` |
| Swamp (toads, king worms) | 2407-2428, 3507-3519 | live `Swamp toad (item)`, `King worm` |
| Ball field | polygon 2383-2408, 3481-3496 | live `Gnome Ball` |
| Terrorbird pen | 2375-2382, 3429-3440 | live `Terrorbird` |
| Tortoise pen | 2410-2424, 3527-3529 | live `Tortoise` |
| Agility shortcut out (north-east) | 2486, 3515 | live `Rocks (Tree Gnome Stronghold)` |

## Counterpart street plan

- A big enclosed valley, roughly 125 tiles east-west (2370-2495) by 150 north-south (3380-3530),
  with one way in on foot: the front gate at the south (2460, 3382), where a gnome makes the
  player carry boxes before the gate opens (`Gnome_Stronghold_Agility_Course.md`,
  Transportation). Its other edges are mountains and cliffs; the only other exits are an
  agility shortcut over the rocks at the north-east (37 Agility) and teleports
  (`Tree_Gnome_Stronghold.md`, Transportation). The edge is deliberate all the way round.
- No square and no straight streets. Dirt paths wind through grass, flax and trees, from the gate
  north past the agility course to the spirit tree and the balloon landing (2460, 3446), then
  on to the great tree. The great tree, in the north-east (centre 2466, 3492), is the town centre:
  the king and the trapdoor to the tunnels and mine on the ground floor; the north bank, shops,
  bar, restaurant and range on first-floor platforms; a weapon shop on the second floor; the
  glider on the top floor (`Grand_Tree.md`).
- Gnome houses are small round tree houses, many with their rooms on the first floor up a ladder
  (the south bank and the spinning wheels are both on plane 1). Sizes are mixed: the great tree,
  then the bank house, then cottages.
- The south half is fields and the main sights: the agility course east of the path
  (2471-2490, 3415-3440, impossible to fail); the south bank west of the path (2446, 3424) with
  the slayer cave mouth and its slayer master next to it, and the tree patch just south; the fruit
  tree patch east of the spirit tree (2477, 3447). Flax grows in patches all over the south.
- A river runs through the south-west, with a bridge near 2400, 3418. The essence teleporter's
  cave is just east of the bridge, and rod fishing spots line the river (2382-2391).
- The west has the terrorbird pen (2375-2382, 3429-3440) and the gnome ball field (2383-2408,
  3481-3496). The north has a swamp with toads and king worms to pick up (2407-2428,
  3507-3519) and the tortoise pen above it.
- Buildings face the paths. The text copy doesn't say which way the bank doors open; the south
  bank's ladder stands among oaks ("a few can be found next to the ladders of the south bank",
  `Oak_tree.md`).

**District split** (for the two build agents the sizing table proposes): the boundary is an
east-west line at about y 3465, between the spirit tree (3446) and the great tree's south edge
(about 3480).

- **Great tree district** (north): the great tree with the north bank, range and shops, the
  tunnels and mine under it, the swamp, the ball field, the tortoise pen and the north-east
  shortcut.
- **South district**: the front gate, the south bank, the slayer cave and its master, the tree
  patch, the agility course, the spirit tree and balloon landing, the fruit tree patch, the flax
  fields and spinning wheels, the yews and magic trees, the river with its fishing spots and the
  essence teleporter's cave, and the terrorbird pen.

## Loops

### Woodcutting: yews by the slayer master to the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 yew trees north of the slayer master | `Yew_tree.md`, `Pay-to-play_Woodcutting_training.md` |
| B | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (2438, 3435) | 15 | coords +ladder |
| A to B (2432, 3425) | 18 | coords +ladder |
| A to B (2432, 3440) | 20 | coords +ladder |

Notes: Woodcutting 60, members. The wiki's yew list puts these first: "3 yew trees north of
[the slayer master] ... and right by a bank" (`Pay-to-play_Woodcutting_training.md`). This
is the town's main woodcutting loop.

### Woodcutting: south-east yews to the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 4 yew trees in the south-east, by the spinning wheel houses | `Yew_tree.md` |
| B | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (2478, 3392) | 36 | coords +ladder |
| A to B (2493, 3394) | 51 | coords +ladder |

Notes: the fallback when the three near yews are taken.

### Woodcutting: magic trees to the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: magic tree (3, spread out) | `Magic_tree.md`, `Pay-to-play_Woodcutting_training.md` |
| B | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (2433, 3410, south-west of the tree patch) | 18 | coords +ladder |
| A to B (2491, 3413, south-east) | 49 | coords +ladder |
| A to B (2372, 3425, far west) | 80 | guess: 74 steps straight, plus the river and the terrorbird pen in between |

Notes: Woodcutting 75. The training guide has two lines that don't agree: "1 tree ... directly
south-west of the tree farming patch" (matches 2433, 3410) and "3 are found just west of the
... bank" (no locline matches; probably an older layout). The live loclines show 3 trees, spread
out. Build to the loclines.

### Woodcutting: oaks by the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: oaks by the south bank's ladders, and a group south-west of the spirit tree | `Oak_tree.md`, `Pay-to-play_Woodcutting_training.md` |
| B | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (oaks at the ladders) | 5 | guess: wiki text only ("next to the ladders of the south bank"), no coordinates |
| A to B (oaks south-west of the spirit tree) | 20 | guess: placed about 2455, 3440 from "a few steps south-west of the spirit tree" |

Notes: Woodcutting 15. "Fairly close to its respective bank" (`Pay-to-play_Woodcutting_training.md`).

### Crafting: flax to the spinning wheel to the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: flax, the south-east patches | `Flax.md` |
| B | station: spinning wheel (3, first floor of the south-east houses) | `Spinning_wheel.md` |
| C | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (flax 2475, 3403 to the wheel at 2475, 3398) | 8 | coords, plus an estimated 3 for the stairs |
| B to C (wheel 2475, 3398) | 35 | coords, plus an estimated 3 for the stairs and 4 for the bank ladder |
| B to C (wheel 2488, 3410) | 49 | coords, as above |
| A to C (west flax 2424, 3403, picked and banked unspun) | 26 | coords +ladder |

Notes: flax is picked by hand (no tool, no XP) and spun into bowstrings
(Crafting 10, 15 XP). The stronghold has the only flax field with spinning wheels next to it
(`Tree_Gnome_Stronghold.md` lists both together). Flax here is missing in Deadman Mode, which
doesn't matter for Driftmoor. Players pick a full load (28), spin it, then bank.

### Fishing: river trout and salmon (drop, or bank at the south bank)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: rod fishing spot (lure, bait), 7 positions on the south-west river | `Rod_Fishing_spot_(lure,_bait).md`, `Fishing_spots.md` |
| B | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (nearest, 2391, 3421) | 59 | coords +ladder |
| A to B (farthest, 2382, 3414) | 68 | coords +ladder; good to about 5, the bank of the river the player stands on isn't in the data |

Notes: fly fishing rod and feathers (trout at 20, salmon at 30) or rod and bait (pike at 25).
Spots move. Long to bank, so most players drop or cook on a fire; it's a quiet spot, not a
famous one.

### Cooking: gnome cooking at the great tree range

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, plane 1, in the great tree) | `Gnome_Stronghold_north_bank.md` |
| B | station: range, first floor of the great tree, north of the chef | `Gnome_cooking.md`, `Aluft_Gianne_snr..md` |
| C | shop: the food shop beside the range (dough, moulds, spice, equa leaves) | `Grand_Tree_Groceries.md`, `Hudo.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 21 | coords: bank stand 2442, 3488 to about 2449, 3508 (range two tiles south of the shopkeeper; the range itself has no locline); same floor, no ladder |
| B to C | 2 | coords, estimate |

Notes: gnome cooking uses dough in a mould baked on a range, then toppings (`Gnome_cooking.md`):
crunchies from Cooking 10, battas from 25, gnomebowls from 30. It feeds the restaurant
minigame (Cooking 29). Ingredients are bought at C or the cocktail shop on the same floor, so
the loop is buy, bake, bank.

### Cooking: swamp ingredients to the range

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node (ground spawns): swamp toads (18) and king worms (10) in the north swamp | `Swamp_toad_(item).md`, `King_worm.md`, `Toad's_legs.md` |
| B | station: range, first floor of the great tree | `Gnome_cooking.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (2428, 3510) | 35 | guess: 21 steps straight on the ground, plus about 14 to get into the tree and up to the first floor (no ladder tile in the data) |

Notes: toad's legs and king worms go into toad and worm crunchies, battas and gnomebowls.
Respawn 100 ticks (`Swamp_toad_(item)` source). A side loop of the one above.

### Agility: the course lap

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: log balance (start) | `Log_balance_(Gnome_Stronghold_Agility_Course).md` |
| B | station: obstacle net, up to plane 1 | `Obstacle_net_(Gnome_Stronghold_Agility_Course).md` |
| C | station: tree branch, up to plane 2 | `Tree_branch_(Gnome_Stronghold_Agility_Course).md` |
| D | station: balancing rope (plane 2) | `Balancing_rope_(Gnome_Stronghold_Agility_Course).md` |
| E | station: tree branch, down to the ground | `Tree_branch_(Gnome_Stronghold_Agility_Course).md` |
| F | station: obstacle net (second, over the ground) | `Obstacle_net_(Gnome_Stronghold_Agility_Course).md` |
| G | station: obstacle pipe (two pipes, the end) | `Obstacle_pipe_(Gnome_Stronghold_Agility_Course).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A, across the log, to B | 3 | coords: the log runs south from 2474, 3435; net at 2473, 3425 |
| B to C | 3 | coords (2473, 3422, plane 1) |
| C to D | 5 | coords (rope 2478, 3420, plane 2) |
| D, across the rope, to E | 3 | coords (branch 2486, 3419, plane 2) |
| E (landing) to F | 6 | coords (net 2485, 3426) |
| F to G | 3 | coords (pipes 2484 / 2487, 3431) |
| G (exit, about 2484, 3438) back to A | 10 | coords |
| South bank to A | 32 | coords +ladder (only for marks of grace or food; no supplies needed) |

Notes: Agility 1, can't fail, 110.5 XP a lap (obstacles 10, 10, 6.5, 10, 6.5, 10 and 7.5, plus a 50 XP
completion bonus), at least 34 seconds a lap
(`Gnome_Stronghold_Agility_Course.md`). Marks of grace drop here since 2024. Trainers shout at
the player during laps. The town's best-known loop: every player's first agility course.

### Farming: tree patch by the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |
| B | farming patch: tree patch, with a gardener | `Tree_patch.md`, `Prissy_Scilla.md` |
| C | transport: spirit tree (arrival point of a farm run) | `Spirit_tree.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 14 | coords +ladder (patch taken at the gardener's tile, 2436, 3415) |
| C to B | 31 | coords |

Notes: the south bank is "popular ... for players restocking during farm runs"
(`Gnome_Stronghold_south_bank.md`). Pay the gardener to protect the tree.

### Farming: fruit tree patch east of the spirit tree

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |
| B | farming patch: fruit tree patch, with a gardener | `Fruit_tree_patch.md`, `Bolongo.md` |
| C | transport: spirit tree | `Spirit_tree.md` |
| D | farming patch: the tree patch (the run's next stop) | `Tree_patch.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 35 | coords +ladder (patch at the gardener's tile, 2477, 3447) |
| C to B | 17 | coords |
| B to D | 41 | coords |

Notes: the stronghold has both a tree and a fruit tree patch, so one visit covers two stops of a
tree run. In OSRS it is part of a teleport run, not a walking loop; inside the town the legs
that matter are spirit tree to patch and patch to bank.

### Slayer: the slayer cave to the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: the slayer cave under the stronghold (task monsters only) | `Stronghold_Slayer_Cave.md` |
| B | shop / task giver: the slayer master at the cave mouth | `Nieve.md` |
| C | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A (cave mouth) to C | 22 | coords +ladder |
| B to C | 18 | coords +ladder |
| A to B | 4 | coords |

Notes: the cave holds a range of task monsters; only the assigned one can be attacked. A cannon
works there. This is why the south bank exists in players' heads: it is also called the
"Stronghold Cave bank" (`Gnome_Stronghold_south_bank.md`). The legs inside the cave belong
to the dungeon, not the town.

### Mining: rune essence through the teleporter's cave

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop / NPC: the gnome wizard who teleports to the essence mine, in a cave by the river | `Brimstail.md`, `Brimstail's_cave.md` |
| B | resource node: rune essence mine (a separate place; its portal returns to A) | `Rune_essence_mine.md` |
| C | bank (booths, plane 1) | `Gnome_Stronghold_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 51 | coords from the cave entrance (2403, 3418) +ladder, plus about 4 inside the cave to the wizard (guess) |

Notes: needs the essence quest. Other teleporters sit closer to a bank, so few use this one;
it's here because the counterpart has it.

### Mining: the mine under the great tree

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: east side (clay 10, iron 1, coal 11, gold 4, mithril 2, adamant 3) and west side (clay 5, iron 7, silver 4, mithril 2) | `Grand_Tree_mine.md` |
| B | transport: trapdoor on the great tree's ground floor, ladder up to the first floor | `Grand_Tree.md`, `Grand_Tree_Tunnels.md` |
| C | bank (booths, plane 1, in the great tree) | `Gnome_Stronghold_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 30 | guess: the mine is the "northern part" of the tunnels, past roots from "the central area" where the ladder comes down; no coordinates in the copy |
| B to C | 20 | guess: up the trapdoor and a ladder, then across the first floor to the booths |

Notes: needs the great tree quest. Bats and rats wander the tunnels. The bank is in the same
tree, so it is a short coal and gold loop that few people use.

### Not loops

- Gnome ball: a minigame on the west field (Agility and Ranged XP), played in place.
- Cocktails at the bar: mixed with a shaker from shop ingredients, no station; bank-standing only.
- Terrorbirds and tortoises: combat in pens, no skill loop behind their drops.
- The north-east rocks lead to the barbarian fishing spots outside the town; that loop belongs
  to the outpost to the north, not here.
- Spirit tree, balloon, glider and seed pods: travel only.
- Shops with no loop: clothes, the weapon and ranged shop (second floor), the restaurant's
  premade food.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` `ObjectKind` and `TransportKind`,
`types.rs` `ItemId` and `Skill`, `creatures.rs`, `rules/farming.rs`, `floors.rs`,
`essence_mine.rs`, `pvm.rs`, `combat.rs`).

- **Yew trees and yew logs.** Driftmoor has normal, oak and willow trees only. For both yew loops.
- **Magic trees and their logs.** For the magic tree loop.
- **Flax** (a pickable plant that regrows) and the **spinning wheel** station, flax to bowstring.
  The `Bowstring` item exists (sold in Ashford); nothing makes it. For the flax loop.
- **Rod fishing spots** (lure and bait), fly fishing rod, fishing rod and bait, and raw and
  cooked trout, salmon and pike. Only `FishingSpotNet` exists; `Feather` does. For the river loop.
- **Fishing spots that move** between set positions. For the river loop.
- **Gnome cooking**: dough, the three moulds (crunchy tray, batta tin, gnomebowl mould), spice,
  equa leaves, the half-baked and finished dishes, and the shop that sells them. The range itself
  exists (`CookingRange`). For both cooking loops. Large; the owner may prefer to cut the gnome
  dishes down to a few.
- **Swamp toads and king worms** as ground spawns, and toad's legs. Item spawns exist
  (`World::item_spawns`); the items don't. For the swamp loop.
- **An agility course**: obstacles taken in order, a lap completion bonus, obstacle nets, tree
  branches, a balancing rope and a pipe, and obstacles on planes 1 and 2. Driftmoor has a
  standalone `AgilityLogBalance` only (today's town has eight in a fence). Marks of grace are
  missing too. For the course loop.
- **Tree patch and fruit tree patch**, saplings, trees that grow, and paid gardener protection.
  Driftmoor farms herb patches only. For both farming loops.
- **A slayer dungeon** of task-only monsters, and a **second slayer master** placed at its mouth.
  Driftmoor has one slayer master (Orrin) and no task-only rule. For the slayer loop.
- **A second essence teleporter**: the essence cavern is reached only from the magus in Millbrook
  (`essence_mine.rs`), and its portal returns there. It needs to return the player to whichever
  teleporter sent them (OSRS does this). For the essence loop.
- **Clay, silver, gold, mithril and adamant rocks** and their ores. Driftmoor has copper, tin,
  iron and coal. For the tree mine loop.
- Not gaps: upper floors (`floors.rs`), ladders, trapdoors, the spirit tree, balloon and glider
  (`TransportKind`), and gnomes (`Cr::Gnome`) all exist.

## Bot chatter

Lines only; the game uses its own names (Grand Treehold, the great tree). No OSRS names. Where a
loop needs an item Driftmoor doesn't have yet, the line avoids naming it, so the line survives
whatever name the item gets.

Yews by the cave:
- "yews right by the south bank"
- "3 yews here, all taken ofc"
- "bank's up the ladder, like 15 steps"
- "try the ones down by the wheels"

South-east yews:
- "se yews are free but long walk"
- "bank from here is a trek tbh"

Magic trees (no tree name in the lines):
- "the 75 tree by the tree patch is up"
- "theres one way out west too, dont bother"
- "1 log in 10 mins lol"

Oaks:
- "oaks by the bank ladder"

Flax:
- "flax everywhere down south"
- "pick 28, spin, bank"
- "wheels are upstairs in the houses by the course"
- "spun a full load, bank's a bit far but fine"

River fishing:
- "anyone got feathers"
- "spot moved again"
- "just drop them, bank's miles"
- "fishing by the bridge is dead quiet"

Baking at the range:
- "range is upstairs north of the bank"
- "shop next to the range has the dough"
- "burnt the whole batch lol"
- "crunchies first, then battas"

Swamp ingredients:
- "toads in the swamp up north"
- "grab worms while ur there"

Agility course:
- "cant fail here, just click"
- "lap's like half a min"
- "got a mark lol"
- "trainer keeps yelling at me"
- "bank's 30 steps west if u need it"

Tree and fruit tree patches:
- "tree patch is right by the south bank"
- "fruit tree's east of the spirit tree"
- "pay the gardener"
- "spirit tree then both patches, ez"

Slayer cave:
- "cave's right next to the bank"
- "only ur task monster in there"
- "bank, cave, bank"
- "forgot my task lol"

Essence:
- "wizard by the river sends u to the ess mine"
- "other teleporters are closer to a bank tbh"

Tree mine:
- "mine under the big tree has gold"
- "need the tree quest for the mine"
- "bank's two ladders up"

## Notes for the build agent and the owner

- Today's Grand Treehold (`worldgen/regions/kandarin/grand_treehold.rs`) is a ring of winding
  2-wide paths, a "great tree" hut with one bank inside, six 3x3 huts, a general store and a
  fenced area of eight standalone log balances south-west of the tree. Its built box is about 76 x
  98 tiles (x 196-272, y 396-494 in local tile coordinates); the counterpart is about 125 x 150, so
  under ADR 3 the town grows and its neighbours or roads may need to move (kingdom-level ticket).
  Differences from the counterpart: one bank (OSRS: two, both upstairs); the agility area sits
  south-west of the tree (OSRS: south-south-east, east of the main path); no south bank, slayer
  cave, river, flax, spinning wheels, yews, magic trees, tree patches, range, swamp or front gate.
- The spirit tree (2461, 3444), glider (2464, 3501) and balloon (2480, 3490) already sit at
  counterpart positions in `worldgen/transport.rs`. The balloon in OSRS lands just south of the
  great tree, near the spirit tree (`Grand_Tree.md`), so 2480, 3490 is a little far north.
- Sizing-table corrections:
  - "Loops (first guess)" says ~3. This sheet lists 14: four woodcutting, flax, river fishing,
    two cooking, the agility course, two farming, slayer, and two mining. The headline ones are
    the agility lap, yews to the south bank, flax to the spinning wheels, and the slayer cave to
    the south bank.
  - The cell names "the great tree's bank"; it is two booth groups in one bank (west and south
    sides of the first floor). The great tree page counts them as "two of the three banks in Tree
    Gnome Stronghold", but the bank pages list only a north and a south bank. Two banks stands.
  - Districts: the split above (y about 3465). The south district holds most of the loops (11 of
    14), so the south agent has the bigger share; one agent for the whole town would also work,
    since the north is mostly the great tree. Agents: 2 stands if the owner keeps the split.
- Wider terrain wishes (for triage tickets, not this town): the counterpart is a valley closed by
  mountains with one south gate and a river through its south-west corner. Both the ring of high
  ground and the river course reach past the town's bounds plus margin.
