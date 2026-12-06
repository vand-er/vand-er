# Millbrook (Lumbridge)

Loop sheet for #297. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). The copy has no map
coordinates, so point positions come from the map pins on the live wiki pages (the
`data-lat`/`data-lon` of each page's "Show map" link, fetched 2026-12-06). OSRS x grows east,
y grows north; floors are planes (0 ground, 1 first floor, 2 top floor).

## How legs were measured

- **wiki table**: the tile count printed on a wiki page. These are exact.
- **coords (estimate)**: OSRS steps between two map pins (a diagonal step counts as one, so the
  count is the larger of the x and y differences), summed over the waypoints a player walks
  through, plus a few tiles where a fence or door forces a detour. Pins on multi-spawn pages
  sit at the centre of the group, so these are estimates, good to about 5 tiles.
- Calibration: by this method the castle range to the bank comes out at 19 tiles; the wiki
  says 22. Expect coordinate legs to run about 3 tiles short per door or stair.

Castle waypoints used by many legs (all from wiki pins unless marked):

| Waypoint | OSRS coords | Source |
|---|---|---|
| Bank booths, top floor | 3208, 3223, plane 2 | `Bank_booth.md` map pin |
| South staircase (all floors) | 3206, 3210 | `Lumbridge.md` spawn table ("south stairs") |
| Castle front door | 3215, 3218 | estimate, from `Lumbridge_Castle.md` pin (3215, 3219) |
| Courtyard opening between the gate towers | 3227, 3218 | estimate, from the gate tower spawn (3229, 3221) |
| Bridge, east end | 3241, 3227 | estimate, south of the canoe station pin (3241, 3237) |

From the bank to the courtyard opening is 13 + 9 + 12 = **34 tiles and two stair clicks**
(coords, estimate). Legs below that leave or reach the bank add this.

## Counterpart street plan

- The castle stands on the west bank of the river, its front to the east. A walled courtyard
  with two fountains and two statues is the town's square; its east side opens between gate
  towers onto the main road (`Lumbridge_Castle.md`). The castle has a back door from the
  kitchen and a rear gate west to the tree patch (both added 2014).
- The main road runs north-south along the west bank: north past the general store, the pub
  and the smiths' building towards the farms and the capital; a branch west towards the market
  village; south past the axe shop, the church and the graveyard to a small gateway into the
  swamp (`Lumbridge.md`, `Lumbridge_Swamp.md`).
- The bridge crosses the river east of the courtyard to the goblin house, the cow field and the
  toll gate to the desert city. The river's fishing spots, willows and the woodcutting tutor's
  yew sit on the castle side just north of the bridge.
- No town wall. The edges are farms behind fences (the sheep and chicken farm north-west, the
  dairy farm and cow field north-east across the river), fields and the mill to the north, and
  the swamp to the south.
- Buildings face the main road or the courtyard. Upper floors matter: the bank is on the
  castle's top floor, the spinning wheel one floor below it, the kitchen range on the ground
  floor.

## Loops

### Fishing and Cooking: river rod spots to the castle range

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: rod fishing spots (lure: trout 20, salmon 30; bait: pike 25), 2 spots in the river at 3238, 3248 | `pages/wiki/Rod_Fishing_spot_(lure,_bait).md`, `pages/wiki/River_Lum.md` |
| B | station: castle kitchen range (lower burn after the cook's quest), 3212, 3215 | `pages/wiki/Cooking_range_(Lumbridge_Castle).md` |
| C | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |
| F | monster drop: feathers from chickens (see the farm drops loop) | `pages/wiki/Chicken.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~47 | coords (estimate): spot to courtyard opening 30, to front door 12, to the range 5 |
| B to C | 22 + 2 stair clicks | wiki text (`Range.md`, "Range distances from a nearby bank") |
| C to A | ~64 + 2 stair clicks | coords (estimate): bank to courtyard opening 34, then 30 |

Notes: F2P. The first real Fishing/Cooking loop new players run. Many drop or cook-and-drop
instead of banking. Fly fishing eats feathers, bought or looted from chickens.

### Fishing: swamp net and bait spots, cook on a fire or walk to the castle

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: small net/bait spots (shrimp 1, sardine 5, herring 10, anchovies 15), 5 spots at 3243, 3152, with the fishing tutor at 3244, 3157 | `pages/wiki/Fishing_spot_(small_net,_bait).md`, `pages/wiki/Lumbridge_Swamp.md` |
| B | station: a fire lit beside the spots (logs from swamp trees) | `pages/wiki/Lumbridge_Swamp.md` |
| C | station: castle kitchen range | `pages/wiki/Cooking_range_(Lumbridge_Castle).md` |
| D | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~3 | estimate: players light the fire next to the spot |
| A to C | ~83 | coords (estimate): spot to courtyard opening 66, then 17 to the range |
| A to D | ~100 + 2 stair clicks | coords (estimate): 66, then 34 |

Notes: F2P. Most players fish, cook on a fire and drop; the walk to the castle is the long
option. The other close bank is the market village's (Fenwick sheet).

### Cooking: bank to the castle range

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |
| B | station: castle kitchen range | `pages/wiki/Cooking_range_(Lumbridge_Castle).md` |
| C | bank (chest) in the castle cellar, unlocked by a later quest | `pages/wiki/Culinaromancer's_Chest.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 22 + 2 stair clicks | wiki text (`Range.md`, free-to-play list) |
| C to B | 18 + 1 trapdoor click | wiki text (`Range.md`, pay-to-play list) |

Notes: F2P with the top-floor bank; the cellar chest needs a members' quest started. The range
only lowers burn chance once the cook's quest is done (`Cooking_range_(Lumbridge_Castle).md`,
burn table).

### Mining and Smithing: swamp mine, furnace, rusted anvil, castle bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 5 copper (3229, 3148) and 5 tin (3223, 3149), mining tutor at 3227, 3146 | `pages/wiki/East_Lumbridge_Swamp_mine.md` |
| B | station: furnace in the smiths' building north of the castle, 3227, 3257 | `pages/wiki/Furnace.md` |
| C | station: rusted anvil (bronze only) beside it, 3227, 3252 | `pages/wiki/Rusted_anvil.md` |
| D | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to D | ~104 + 2 stair clicks | coords (estimate): mine to courtyard opening 70 (up the graveyard path), then 34 |
| A to B | ~110 | coords (estimate): 109 north along the main road past the castle |
| B to C | 5 | coords (map pins, same building) |
| C to D | 80 | wiki table (`Anvil.md`, Special anvils) |
| B to D | 85 | wiki table (`Furnace.md`; 93 to the cellar chest) |

Notes: F2P. The wiki calls the smiths' building poor for training (no bank or mine nearby) and
says the mine's closest bank is the desert city's, over the river by a grapple shortcut, with
its furnace on the way (Sandport sheet). Usual choices: power-mine and drop, bank at the castle,
or smelt and smith bronze here as a first try. Driftmoor's bot route for this loop should allow
all three.

### Mining: west swamp mine (coal, mithril, adamantite)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 7 coal (3145, 3152), 5 mithril (3145, 3147), 2 adamantite | `pages/wiki/West_Lumbridge_Swamp_mine.md` |
| B | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |
| C | bank (booths) in the market village | `pages/wiki/Draynor_Village.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~116 + 2 stair clicks | coords (estimate): 82 to the courtyard opening, then 34 |
| A to C | ~95 to ~117 | wiki text: "about 1 minute and 10 seconds" (`West_Lumbridge_Swamp_mine.md`); 95 is the straight step count to the bank pin, 117 is 70 s at walking pace. Estimate |

Notes: F2P. Belongs to Millbrook's marsh, but players bank at the market village (Fenwick
sheet); listed so the choice exists.

### Woodcutting, Firemaking and Fletching: trees round the castle

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 2 willows by the river, 3234, 3242 | `pages/wiki/Willow_tree.md` |
| B | resource node: yew beside the woodcutting tutor, 3230, 3247 | `pages/wiki/Yew_tree.md`, `pages/wiki/Wilfred.md` |
| C | resource node: yew in the graveyard, 3250, 3204 | `pages/wiki/Yew_tree.md` |
| D | resource node: 4 yews west of the castle, 3165, 3238 | `pages/wiki/Yew_tree.md` |
| E | resource node: oaks north and west of the castle and one inside the castle walls; trees everywhere | `pages/wiki/Oak_tree.md`, `pages/wiki/Lumbridge.md` |
| F | item spawn: 4 logs on the castle top floor, 3207, 3227, plane 2 | `pages/wiki/Lumbridge_Castle.md` |
| G | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to G | ~58 + 2 stair clicks | coords (estimate): 24 to the courtyard opening, then 34 |
| B to G | ~63 + 2 stair clicks | coords (estimate): 29, then 34 |
| C to G | ~57 + 2 stair clicks | coords (estimate): 23 out of the graveyard to the courtyard opening, then 34 |
| D to G | ~96 + 2 stair clicks | coords (estimate): 62 round the north of the castle grounds, then 34; the rear gate may cut this |
| E to G | not measured | the wiki gives no oak coordinates; the oak inside the castle walls is the short one |
| F to G | 4 | coords (map pins, same floor) |

Notes: F2P. Yews need 60 Woodcutting. Players bank logs or cut and burn on the spot (Firemaking
leg 0). Fletching is bank-standing with a knife (leg 0). The log spawn beside the bank is a
beginner Firemaking and Fletching source.

### Crafting: sheep to the spinning wheel to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | source: 16 sheep in the farm pen north-west of the castle, 3201, 3268 (shear with shears) | `pages/wiki/Sheep.md`, `pages/wiki/Fred's_farm.md` |
| B | shop: shears at the general store, 3211, 3247 (also a shears spawn in the farmhouse, 3172, 3291) | `pages/wiki/Lumbridge_General_Store.md`, `pages/wiki/Shears.md` |
| C | station: spinning wheel, castle first floor, 3209, 3214, plane 1 | `pages/wiki/Spinning_wheel.md` |
| D | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A | ~21 | coords (estimate) |
| A to C | ~80 + 1 stair click | coords (estimate): 50 to the courtyard opening plus ~5 round the pen fence, 12 to the front door, 9 to the stairs, 4 to the wheel |
| C to D | ~17 + 1 stair click | coords (estimate): 4 to the stairs, 13 to the booths. The wiki calls this the closest wheel to a bank with no requirements (`Spinning_wheel.md`) |
| D to A | ~89 + 2 stair clicks | coords (estimate): 34, then 55 |

Notes: F2P. Usual loop: bank wool, then bank to wheel to bank (17 tiles each way). The castle's
first floor was rearranged on 3 November 2026 and put back on 11 November (`Lumbridge_Castle.md`
changes), so the wheel position stands.

### Prayer, Cooking and Crafting: farm and swamp drops

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: cows and calves in the cow field across the river, 3253, 3277 (bones, cowhide, raw beef every kill) | `pages/wiki/Lumbridge_cow_field.md`, `pages/wiki/Cow.md` |
| B | monster drop: chickens, east farm coop 3230, 3299 (13) and west farm 3181, 3293 (33) (bones, feathers, raw chicken) | `pages/wiki/Chicken.md`, `pages/wiki/Groats'_farm.md`, `pages/wiki/Fred's_farm.md` |
| C | monster drop: frogs, big frogs and giant frogs in the swamp, 3196, 3184 (giant frogs drop big bones) | `pages/wiki/Lumbridge_Swamp.md`, `pages/wiki/Giant_frog.md` |
| D | station: castle kitchen range | `pages/wiki/Cooking_range_(Lumbridge_Castle).md` |
| E | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |
| F | station: church altar (recharges prayer), 3243, 3209 | `pages/wiki/Altar_(Saradomin).md`, `pages/wiki/Lumbridge_church.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A, B or C to bury | 0 | bury where they drop |
| A to E | ~98 + 2 stair clicks | coords (estimate): 50 to the bridge, 14 to the courtyard opening, then 34 |
| A to D | ~81 | coords (estimate): 50, 14, 12 to the front door, 5 to the range |
| B (east coop) to E | ~120 + 2 stair clicks | coords (estimate): 72 to the bridge, 14, then 34 |
| B (west farm) to E | ~109 + 2 stair clicks | coords (estimate): 75 to the courtyard opening, then 34 |
| E to F | ~50 + 2 stair clicks | coords (estimate): 34, then 16 |

Notes: F2P. The cow field is "the closest cow field to a bank" (`Lumbridge_cow_field.md`), which
means both the castle and the desert city's bank and tanner (Sandport sheet). Most players
bury bones as they go and bank only hides; feathers feed the river fly fishing loop.

### Cooking: bread from the wheat field and the mill

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: wheat field north-west of the castle, 3159, 3299 | `pages/wiki/Wheat.md` |
| B | station: mill hopper (top floor) and flour bin (ground floor), 3166, 3308 | `pages/wiki/Mill_Lane_Mill.md`, `pages/wiki/Flour_bin.md` |
| C | station: water from the courtyard fountain (3221, 3220) or the kitchen sink | `pages/wiki/Fountain.md`, `pages/wiki/Lumbridge_Castle.md` |
| D | station: castle kitchen range | `pages/wiki/Cooking_range_(Lumbridge_Castle).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~9 + 2 stair clicks | coords (estimate) |
| B to C | ~90 | coords (estimate): to the fountain |
| C to D | ~10 | coords (estimate) |

Notes: F2P. Slow and seldom used for training; it is the cook's quest route and how players
without coins make bread. Pots and buckets come from the general store.

### Runebinding: castle bank to the water altar

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |
| B | station: water altar ruins in the south-west swamp, 3184, 3166 | `pages/wiki/Water_Altar.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~96 + 2 stair clicks | coords (estimate): 34, then ~52 through the graveyard gateway plus ~10 round the swamp |

Notes: F2P, level 5, needs a water talisman or tiara. The wiki names the castle top floor and
the market village as the closest banks (`Water_Altar.md`).

### Farming: tree patch and hops patch

| Point | Station or source | Wiki page |
|---|---|---|
| A | farming patch: tree patch west of the castle, 3193, 3231, gardener beside it | `pages/wiki/Tree_patch.md`, `pages/wiki/Fayeth.md` |
| B | farming patch: hops patch north of the dairy farm water wheel, 3229, 3315 | `pages/wiki/Hops_patch.md` |
| C | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | ~34 + 2 stair clicks | coords (estimate): through the rear gate and back door to the stairs (~21), then 13 |
| B to C | ~131 + 2 stair clicks | coords (estimate): 97, then 34 |

Notes: members. A run, not a loop players repeat in one session; the rear gate exists so the
tree patch is quick from the castle (`Lumbridge_Castle.md` changes, 9 October 2014).

### Thieving: pickpocket men in the castle

| Point | Station or source | Wiki page |
|---|---|---|
| A | source: men and women in the courtyard (3221, 3222) and on the castle first floor (3207, 3219, plane 1) | `pages/wiki/Man.md` |
| B | bank (booths), castle top floor | `pages/wiki/Lumbridge_Castle_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A (first floor) to B | ~22 + 1 stair click | coords (estimate): 9 to the stairs, 13 to the booths |
| A (courtyard) to B | ~28 + 2 stair clicks | coords (estimate): 6 to the front door, 9, 13 |

Notes: members. Early Thieving; players bank coins rarely and mostly come back to eat.

## Loop gaps

Checked against `driftmoor-core` (`world.rs` ObjectKind, `combat.rs` NpcKind and drops,
`types.rs` ItemId and Skill, `creatures.rs`, `rules/`) and `driftmoor/src/sim/objects.rs` on
2026-12-06.

- **Rod fishing spot (lure and bait)** with fishing rod, fly fishing rod, bait, raw trout, raw
  salmon, raw pike and their cooked and burnt forms. Only `FishingSpotNet` (shrimp, anchovies)
  exists. River rod spots loop.
- **Bait option on the net spot** (fishing rod and bait) with sardine and herring. Swamp spots loop.
- **Spinning wheel** station and **shearing** sheep with **shears** (wool as a raw item, ball of
  wool as the product). Sheep exist but give nothing, and `Wool` is already named "Ball of wool".
  Crafting loop.
- **Yew trees** and yew logs (no yew in `ObjectKind`). Woodcutting loop.
- **Mithril and adamantite rocks** and ores. West swamp mine loop.
- **Raw chicken** from chickens (chickens drop bones and feathers only). Farm drops loop.
- **Range burns less than a fire**, and a **special range** that burns less again once a quest
  is done. Driftmoor uses one burn rate for both. Cooking loops.
- **Bronze-only anvil** (optional one-off; an ordinary anvil also makes the loop work). Smithing loop.
- **Bank chest in the castle cellar** unlocked by a quest (optional). Bank to range loop.
- **Wheat picking, mill hopper and flour bin, bread dough and bread.** Wheat is only a terrain;
  `PotOfFlour` exists. Bread loop.
- **Water altar** for Runebinding (only the air altar exists). Runebinding loop.
- **Tree patch and hops patch** (only `FarmingHerbPatch` exists). Farming loop.
- **Pickpocketing** NPCs (Thieving only has the silk stall). Thieving loop.
- Not gaps: bank booths, range, fire, furnace, anvil, copper and tin rocks, net spot, trees,
  oaks, willows, altar, cows, chickens with feathers, giant frogs with big bones, bury,
  tinderbox, knife and fletching, upper floors with stairs (`floors.rs`), the castle cellar.

## Bot chatter

Lines use Driftmoor names only. Bots say them rarely, near the loop.

**River rod spots**
- river spots by the castle got trout
- range is in the castle kitchen, bank top floor
- anyone got spare feathers
- burnt 5 trout in a row lol
- salmon at 30

**Swamp net spots**
- shrimp spots down in the marsh
- just cook on a fire down here tbh
- castle is a long walk from these

**Bank to range**
- range is two floors down from the bank
- castle range burns less once the cook likes you
- 22 steps bank to range, not bad

**Swamp mine, furnace, anvil**
- copper and tin south past the graveyard
- just drop it, bank's miles from the mine
- furnace north of the castle has an anvil now
- that anvil only does bronze
- forgot my hammer lol
- sandport bank is closer for that mine tbh

**West swamp mine**
- coal and mithril on the west side of the marsh
- fenwick bank is closer for that one

**Trees**
- willows by the river next to the castle
- yew in the graveyard if you got 60
- logs spawn on the castle top floor, right by the bank
- cut and burn, no point banking normals

**Sheep and spinning wheel**
- sheep north of the castle, shears at the general store
- wheel is one floor under the bank
- lf someone selling wool
- sheared the same sheep twice lol

**Farm drops**
- cows across the bridge
- just bury the bones as you go
- chickens for feathers if you fly fish
- got stuck on the cow pen fence lol

**Bread**
- mill's up north, hopper on the top floor
- need a bucket of water, fountain in the courtyard

**Water altar**
- water altar is in the marsh, south-west
- bank's on the castle top floor, out past the graveyard

**Farming patches**
- tree patch just west of the castle
- pay the gardener and forget it

**Pickpocketing**
- men in the castle, bank is upstairs
- stunned again lol

## Notes for the sizing table

- **Loops**: the sizing row guesses ~6; this sheet lists 12 (5 of them minor: west swamp mine,
  bread, water altar, farming, thieving). Still one agent: the minor loops mostly reuse the
  castle bank, range and stairs.
- **Area**: the loops span roughly x 3142 to 3253 and y 3146 to 3315 in OSRS tiles (about
  110 by 170), far past the 54 x 54 built area now. Most of that is swamp, farms and fields, not
  town; the built core (castle, courtyard, store, pub, smiths' building, church, axe shop) is
  about 60 x 60 (estimate).
- **Banks**: 1 with booths (castle top floor), plus a deposit box beside it and a quest-locked
  bank chest in the cellar (`Lumbridge_Castle_bank.md`, `Culinaromancer's_Chest.md`). The row's
  "1" stands.
- **Bank floor**: most legs end two flights up. The loop data (#285) and the seam 1 test need to
  count stair climbs as part of a leg, or Millbrook's legs come out ~3 tiles short per stair.
