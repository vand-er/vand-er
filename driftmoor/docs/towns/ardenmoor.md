# Ardenmoor (East and West Ardougne)

Loop sheet for #311. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). The copy has no map
coordinates, so point positions come from the live wiki's map pins (the `{{Map}}`,
`ObjectLocLine` and `LocLine` coordinates in each page's source, fetched 2026-12-06). Positions
below are OSRS world coordinates (x east, y north).

**How legs were measured.** Three sources, named in every row:

- **wiki table / wiki text**: a walked distance the wiki states (the `Furnace` and `Anvil`
  tables give tiles to the nearest bank; some pages give a figure in their text).
- **coords**: the steps between two map pins counted the OSRS way (a diagonal is one step, so
  the count is the larger of |dx| and |dy|), plus a few tiles for doors and corners. These are
  **estimates**. Where the path has to go round a wall or the river, the detour is a further
  guess and the row says so.
- **guess**: no pin for one end; the row says what was assumed.

The live wiki's map tiles (`maps.runescape.wiki`) were not reachable from this session, so no
leg was traced on the map. The town agent should check every "coords" or "guess" leg against
the live map before building to it.

## Counterpart street plan

- **One city, two halves, split by a wall.** West Ardougne (centre about 2500, 3305) is fully
  walled; its only gate into the east is the wall door at 2558, 3300, just west of the castle.
  East Ardougne (centre about 2624, 3300) spans roughly x 2560 to 2690 and has its own wall, with
  the farm outside it to the north (`Ardougne.md`, `East_Ardougne.md`, `Ardougne_Wall_Door.md`,
  `Ardougne_farm.md`).
- **The river and the castle.** The River Dougne comes down from the north, runs past the
  north-west quarter and wraps round the castle (about 2577, 3298), which stands on a raised
  bank in the west of East Ardougne like a moated keep. A stone bridge leads from the castle
  gate south-east over the river to the church and the zoo road. A log balance (2601, 3336,
  33 Agility) crosses the river just west of the north bank (`River_Dougne.md`,
  `Ardougne_Castle.md`, `Log_balance_(East_Ardougne).md`; the wiki's overview picture of the
  city).
- **The market square** is the heart of the east half (about 2660, 3305): eight stalls in a
  ring, the square open to the street on every side, two-storey houses round it with the
  rooftop course on their roofs. The road from the east gate runs into it (`Ardougne_Market.md`).
- **Banks**: the north bank (2612-2622, 3330-3336) sits by the main north entrance, on the road
  out to the farm; the south bank (2649-2659, 3280-3288) is just south of the market, east of
  the zoo (`Ardougne_north_bank.md`, `Ardougne_south_bank.md`).
- **South of the square**: the church with its graveyard (altar about 2617, 3309) north of the
  zoo; the zoo (about 2615, 3272) whose paths join into the road out of the south entrance; the
  estate agent (2639, 3291) west of the south bank; the docks south-east of the market (deposit
  box 2674, 3276) (`East_Ardougne.md`, `Ardougne_Zoo.md`).
- **North-west quarter**: the civilian streets north of the castle, with the inn, the pottery
  (wheel and oven about 2590, 3325) and the furnace (2602, 3312) in a small open-sided
  smithy across a stream from the castle (`East_Ardougne.md`, `Potter's_Wheel.md`,
  `Pottery_Oven.md`, `Furnace.md`).
- **North-east corner**: the servants' guild and the wizard's house (2684, 3325) north-east of
  the market (`Wizard_Cromperty.md`).
- **West half**: a grid of about 45 small square houses, many ruined, with muddy lanes; a town
  square with the civic office, gallows and bath pipes; the church with an altar (2529, 3286);
  the anvil building on the north wall (2499-2501, 3330-3332); the general store in the
  south-west; a large graveyard with ghosts and zombies south of the main housing (west side)
  (`West_Ardougne.md`).
- **Buildings face** the streets that run to the square and the gates; the castle faces south-
  east to its bridge; the banks face the main roads.

What Driftmoor has now differs (`worldgen/regions/kandarin.rs`): the castle sits in the
north-east corner of the east half, the river is only a bridge between the halves, and the
west half is a regular grid. The rebuild should move the castle west onto the river, next to
the gate in the dividing wall.

## Loops

### Thieving: market stalls to the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): south bank, about 2654, 3284 | `Ardougne_south_bank.md` |
| B1 | stall (steal): baker's stalls, 2655, 3311 and 2667, 3310 (Thieving 5) | `Ardougne_Baker's_Stall..md` (pins from the live `Baker's stall` page) |
| B2 | stall (steal): silk stalls, 2656, 3302 and 2662, 3314 (Thieving 20) | `Silk_stall.md` |
| B3 | stall (steal): fur stall, 2663, 3296 (Thieving 35) | `Ardougne_Fur_Stall..md` |
| B4 | stall (steal): silver stall, 2657, 3314 (Thieving 50) | `Ardougne_Silver_Stall..md` |
| B5 | stall (steal): spice stall, 2658, 3297 (Thieving 65) | `Ardougne_Spice_Stall..md` |
| B6 | stall (steal): gem stall, 2668, 3303 (Thieving 75) | `Ardougne_Gem_Stall..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B1 (west baker) | 27 | coords (2654,3284 to 2655,3311), estimate |
| A to B1 (east baker) | 28 | coords, estimate |
| A to B2 (south silk) | 20 | coords, estimate |
| A to B2 (north silk) | 32 | coords, estimate |
| A to B3 (fur) | 15 | coords, estimate |
| A to B4 (silver) | 32 | coords, estimate |
| A to B5 (spice) | 15 | coords, estimate |
| A to B6 (gem) | 22 | coords, estimate |

Notes: members. Cakes are the early food-and-XP stall (players eat what they steal); silk is
sold back to the silk merchant, who won't buy from a player he just saw stealing, so players
bank instead. The stall owner won't trade with a thief for 30-60 minutes and guards attack
when they see a theft. Most players drop low stuff and bank only gems and silver.

### Thieving: pickpocket knights by the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): south bank | `Ardougne_south_bank.md` |
| B | monster (pickpocket): knight held in the north-east house of the market, about 2668, 3315 (Thieving 55) | `Knight_of_Ardougne.md` |
| C | monster (pickpocket): guards, heroes (80), paladins (70) round the market | `Hero.md`, `Paladin.md`, `Guard.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 33 | coords (knight pins 2652,3318 / 2669,3298 / 2671,3313; house taken as east of the north silk stall), estimate |
| A to C | 15-35 | coords to the market pins, estimate |

Notes: the best-known Thieving spot in OSRS. Players lure the south-eastern market knight into
the north-east house so it can't wander, then pickpocket it for coin pouches (50 coins, 84.3
XP), eating food between stuns. The bank trip is only for food. Knights also spawn at 2582,
3297 by the castle and across West Ardougne.

### Thieving: the upstairs chests east of the market

| Point | Station or source | Wiki page |
|---|---|---|
| A | thieving chest: 10-coin chest, 2673, 3307 (ground floor) | `Chest_(10_coins).md` |
| B | thieving chest: nature rune chest, 2671, 3301 (first floor, Thieving 28) | `Chest_(nature_runes).md` |
| C | thieving chest: 50-coin chest, 2671, 3299 (first floor) | `Chest_(50_coins).md` |
| D | bank (booths): south bank | `Ardougne_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 8 | coords plus the stairs, estimate |
| B to C | 2 | coords |
| C to D | 22 | coords (2671,3299 to 2654,3284) plus the stairs, estimate |

Notes: the building south of the road from the east entrance into the market. Search for traps
first; the chest relocks after 15 seconds, so players stand between B and C and alternate.
Banking is rare (runes stack).

### Agility: the rooftop course over the market

| Point | Station or source | Wiki page |
|---|---|---|
| A | course start: wooden beams, 2673, 3298 (Agility 90) | `Ardougne_Rooftop_Course.md` |
| B | gap 1, 2670, 3310 | `Gap_(Ardougne_Rooftop_Course).md` |
| C | plank, 2661, 3318 | `Plank_(Ardougne_Rooftop_Course).md` |
| D | gap 2, 2653, 3317 | `Gap_(Ardougne_Rooftop_Course).md` |
| E | gap 3, 2653, 3308 | same |
| F | steep roof, 2654, 3300 | live wiki `Steep roof (Ardougne Rooftop Course)` (not in the copy) |
| G | gap 4, 2656, 3296 | `Gap_(Ardougne_Rooftop_Course).md` |
| H | finish: crate south of the gem stall, about 2668, 3297 | `Ardougne_Rooftop_Course.md` (text) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 12 | coords between obstacle pins (rooftop moves, not walking) |
| B to C | 9 | coords |
| C to D | 8 | coords |
| D to E | 9 | coords |
| E to F | 8 | coords |
| F to G | 4 | coords |
| G to H | 12 | coords; H is a guess from "directly south of the gem stall" |
| H to A (walk) | 5 | coords, estimate |

Notes: members, the highest rooftop course (90 Agility, fails until 95). The course is a ring
round the market's roofs, so a lap ends where it starts. Marks of grace spawn only on the last
obstacle. No bank leg: players carry summer pies or nothing.

### Smithing and Mining: south-east mine to the furnace to the north bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: south-east mine (13 iron, 4 coal), about 2600, 3232, outside the south wall by the monastery | `South-east_Ardougne_mine.md` |
| B | station: furnace, 2602, 3312 | `Furnace.md` |
| C | bank (booths): north bank, about 2617, 3333 | `Ardougne_north_bank.md` |
| D | bank (booths): south bank | `Ardougne_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 90 | coords (dy 80) plus the way round the castle river, guess |
| B to C | 56 | wiki table (`Furnace.md`: 56 tiles, "closest to the north bank") |
| A to D | 60 | coords (2600,3232 to 2654,3284: 54) plus the south gate, estimate; the mine page says the south bank is "several clicks on the minimap away" |

Notes: members. The mine page names this loop (iron and coal for steel, furnace, north bank).
In practice players mine and bank at the south bank, or teleport. Over 60 tiles each way, so
this is a long loop for #335's skill coverage table.

### Mining: the sewer mine under the city

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): south bank | `Ardougne_south_bank.md` |
| B | transport: manhole west of the estate agent (estate agent at 2639, 3291) | `Ardougne_Sewers.md` |
| C | resource node: sewer mine, 5 iron and 3-5 coal, behind a gate needing 31 Thieving to pick | `Ardougne_Sewers_mine.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 22 | coords (manhole guessed at about 2633, 3292), guess |
| C to A | 130 | wiki text (`Ardougne_Sewers_mine.md`: "roughly 130 tiles away from the bank") |

Notes: members, "almost never used". Three level-24 zombies guard the mine. Listed because the
counterpart has it; the build can treat it as the sewer's reward, not a main loop.

### Smithing: the anvils in the west half

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: two anvils in a building on the north wall of West Ardougne, 2501, 3330 and 2499, 3332 | `Anvil.md`, `West_Ardougne.md` |
| B | bank (booths): north bank (via the log balance) | `Anvil.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, with the log balance (33 Agility) | 168 | wiki table (`Anvil.md`) |
| A to B, without the shortcut | 197 | wiki table (`Anvil.md`) |

Notes: members, after Plague City. East Ardougne has **no anvil**; the diary sends players to
the West Ardougne, Port Khazard or Yanille anvils. Nobody banks here; it is a dead-end loop
the player can choose. The nearest anvil to a bank in the area is Hemenster's (86 tiles to the
north bank, `Anvil.md`), which belongs to Hemmerby's sheet.

### Fishing, Woodcutting, Firemaking and Cooking: the fly-fishing knoll north of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: two rod fishing spots (lure trout and salmon, bait), 2561, 3374 and 2566, 3370 | `Rod_Fishing_spot_(lure,_bait).md`, `Raw_trout.md` |
| B | resource node: willow tree on the same knoll (for a fire) | `Raw_trout.md` (text), `Willow_tree.md` |
| C | shortcut: log balance over the river, 2601, 3336 (33 Agility) | `Log_balance_(East_Ardougne).md` |
| D | bank (booths): north bank | `Ardougne_north_bank.md` |
| E | station: range in the farm north of the city | `Ardougne_farm.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 3 | guess ("a knoll in the shade of a willow tree with two fishing spots") |
| A to C | 38 | coords (2564,3372 to 2599,3336), estimate |
| C to D | 18 | coords across the log and round the bank to its door, estimate |
| A to D, with the log | 56 | sum of the two above, estimate |
| A to D, without the log | 85 | estimate: the 29-tile saving the `Anvil.md` table gives the log, added on |
| D to E | 40 | guess: the farm's range has no pin; the farm is centred on 2650, 3366 |

Notes: members. "There is a bank located just across the river. It is a short walk if you have
level 33 Agility" (`Raw_trout.md`, `Raw_salmon.md`). Players either bank raw fish or cut the
willow and cook on a fire by the spots, then bank or drop.

### Farming and Thieving: the farm patches north of the city

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): north bank | `Ardougne_north_bank.md` |
| B | farming patch: 2 allotments, flower and herb patch, about 2667, 3375 | `Herb_patch.md`, `Allotment_patch.md`, `Flower_patch.md` |
| C | tool store: tool leprechaun, 2671, 3368 | `Tool_Leprechaun.md` |
| D | monster (pickpocket for seeds): master farmer, 2636, 3364 (Thieving 38) | `Master_Farmer.md` |
| E | shop: the farm's farming shop, north of the wheat field | `Ardougne_farm.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 55 | coords (2617,3336 to 2667,3375: 50) plus the north gate, estimate |
| B to C | 7 | coords |
| D to B | 31 | coords, estimate |
| D to A | 33 | coords (dy 28-31) plus the gate, estimate |

Notes: members. A herb run stop (the cloak teleports here) and a seed loop: pickpocket the
master farmer, bank seeds at the north bank or plant them straight in the patches. The farm
also has cows, sheep, a potato and a wheat field, a windmill and a well (not loops in their own
right; listed for the town agent).

### Farming: the bush patch south of the city

| Point | Station or source | Wiki page |
|---|---|---|
| A | farming patch: bush patch by the monastery, about 2618, 3226 | `Bush_patch.md` |
| B | tool store: tool leprechaun, 2619, 3221 | `Tool_Leprechaun.md` |
| C | bank (booths): south bank | `Ardougne_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 5 | coords |
| A to C | 62 | coords (2618,3226 to 2654,3284: 58) plus the south road, estimate |

Notes: members. A patch on the berry run, next to the south-east mine; nobody walks it from
the bank. Belongs to the countryside south of the walls, so the town agent may leave it to the
kingdom ticket.

### Crafting: the pottery in the north-west quarter

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): north bank | `Ardougne_north_bank.md` |
| B | station: potter's wheel, about 2588, 3327 | `Potter's_Wheel.md` |
| C | station: pottery oven, 2591, 3325 | `Pottery_Oven.md` |
| D | water: well in the city, about 2625, 3317 (two wells) | `Well.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 35 | coords (29) plus the log balance, guess: which side of the river the pottery sits on is not certain |
| B to C | 3 | coords |
| C to A | 35 | as A to B, guess |
| A to D | 16 | coords, estimate |

Notes: no clay rocks near the city, so players bring clay or soft clay from the bank; the well
fills buckets to soften clay. A minor loop; the counterpart has the stations, so the town needs
them.

### Runecraft and Mining: the wizard's essence teleport

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): south bank | `Ardougne_south_bank.md` |
| B | transport: the wizard in the north-east house, 2684, 3325, teleports to the essence mine | `Wizard_Cromperty.md`, `Rune_essence_mine.md` |
| C | resource node: rune essence (in the essence mine; its portals return you to B) | `Rune_essence_mine.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 45 | coords (2654,3284 to 2684,3325: 41) plus doors, estimate |
| B to C | teleport | `Rune_essence_mine.md` |

Notes: members after Rune Mysteries. "A fairly-medium distance from a bank" (wiki). There is no
runecrafting altar near the city, so this only feeds essence to the bank.

### Construction: building contracts from the estate office

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): south bank (planks) | `Ardougne_south_bank.md` |
| B | contractor at the estate office, 2635, 3294 | `Mahogany_Homes.md` |
| C | client houses: 2622, 3293 (upstairs) and 2653, 3320, and others round the city | `Mahogany_Homes.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 20 | coords, estimate |
| B to C | 13 to 30 | coords to the two pinned houses, estimate |

Notes: members. A contract minigame spread over four cities with teleports between them, not a
walking loop; listed so the sheet is complete.

### Sailing: the dock

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: salvaging station on the dock, south-east of the city | `East_Ardougne.md` (Sailing info), `Salvaging_station.md` |
| B | bank (deposit box): dock deposit box, 2674, 3276 | `Bank_Deposit_Box.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | a few | guess: both are on the same dock |

Notes: Sailing (2025) is a whole skill Driftmoor doesn't have. The ship to the jungle port
(Brimharbour) leaves from the same docks and already exists in Driftmoor.

### Not loops here

- **Prayer**: the altars in both churches and the monastery only restore prayer; there is no
  bone-offering loop.
- **Herblore**: no herb shop or herb source but the farm patch.
- **Cooking at a range in the city**: the overview page mentions a cooking range in East
  Ardougne but no page pins it; the one in the West Ardougne mourner building is quest-locked.
  The town agent can place one in the farm (above) or an inn kitchen.

## Loop gaps

Things Driftmoor lacks (checked in `driftmoor-core`: `world.rs` `ObjectKind`, `stalls.rs`,
`rules/`, `creatures.rs`, `types.rs` items), with the loop that needs each:

- **Pickpocketing**: no pickpocket action at all. Needs a city knight (Driftmoor has paladins
  and the dawn and dusk knights, none pickpocketable), guards, heroes and a master farmer who
  gives seeds. Loops: knights by the south bank; the farm patches.
- **Stealing from stalls other than silk**: bread, fur and spice stalls exist but only for
  browsing; there are no gem or silver stalls; no stall owner refusing a thief. Loop: market
  stalls.
- **Thieving chests**: search for traps, loot, relock after 15 seconds. Loop: the upstairs
  chests.
- **Rooftop agility course**: Driftmoor's courses are ground log balances; no obstacles on
  roofs, no marks of grace. Loop: the rooftop course.
- **Rod fishing spots** (lure and bait), trout and salmon, feathers, a fly-fishing rod. Driftmoor
  has net spots only. Loop: the fly-fishing knoll.
- **Potter's wheel, pottery oven, clay and soft clay**. Loop: the pottery.
- **Allotment, flower and bush patches and a tool leprechaun**: Driftmoor has herb patches only.
  Loops: farm patches, bush patch.
- **A lockpicked gate** (31 Thieving to open one way). Loop: the sewer mine.
- **A second essence teleporter**: Driftmoor's essence cavern has one way in (beside Magus
  Hollis) and its portal always returns you there; OSRS returns you to whoever sent you. Loop:
  the essence teleport.
- **Building contracts**: Driftmoor's Construction is building plots only. Loop: estate office
  contracts.
- **Sailing**: a whole skill; out of scope unless the owner wants it.

Not gaps but missing from Ardenmoor today (the town build places them): furnace, range, rod
fishing spots, willow, iron and coal rocks south of the walls, the west-half anvils, herb patch,
log balance over the river, wells.

## Bot chatter

Market stalls:
- "cake stall's free if anyone wants it"
- "guard saw me lol"
- "baker wont sell to me now"
- "gems then bank, drop the rest tbh"

Knights by the south bank:
- "knight in the ne house, dont pull him out"
- "out of food brb bank"
- "stunned again lol"
- "south bank's right there"

Upstairs chests:
- "check for traps first"
- "forgot to check traps lol"
- "chest's locked, wait a sec"

Rooftop course:
- "fell off the plank lol"
- "mark on the last roof"
- "starts by the gem stall"

Mine, furnace and north bank:
- "furnace is up by the castle"
- "south mine's got loads of iron"
- "long walk tbh, i just bank south"

Sewer mine:
- "need 31 thieving for the sewer gate"
- "zombies down there hit kinda hard"

West anvils:
- "only anvils are in the west half"
- "anyone know a closer anvil"

Fly-fishing knoll:
- "log over the river is way quicker"
- "just cook on a fire here"
- "burnt the lot lol"
- "salmon at 30"

Farm patches:
- "farmer north of town drops seeds"
- "leprechaun's by the patches"
- "patch is outside the north gate"

Pottery:
- "well's by the church"
- "oven's right next to the wheel"

Essence teleport:
- "wizard in the ne corner sends you to the essence"
- "portal brings you back to him"

## Notes for the owner (sizing table)

- **Banks**: 2, both in the east half. The row is right.
- **Loops**: about 12, not 5: stalls, knights, chests, rooftop course, mine-furnace-bank, sewer
  mine, west anvils, fly fishing, farm patches, bush patch, pottery, essence teleport (plus the
  contracts and Sailing, which Driftmoor can't run). Several start outside the walls (fishing
  knoll, farm, south-east mine, bush patch).
- **Districts**: the row's split (east agent: both banks, market, castle, docks; west agent:
  the walled west) leaves the west agent one anvil building and a graveyard and gives the east
  agent nearly every loop. A better balance: **Market district** (both banks, the market and
  its rooftop course and chests, the south road and zoo, the docks, the north-east corner) and
  **River district** (the walled west half, the castle on the river and its bridge, the
  north-west quarter with furnace and pottery, the log balance and the fishing knoll). The
  boundary is the road from the north gate south past the church to the zoo. This also gives
  the castle move (from the north-east corner to the river) to one agent.
- **Rooftop course**: the counterpart's best-known loop needs building roofs the player can
  walk on. That depends on the roofs foundation work (#284 phase 2) and a rooftop course
  mechanic, which is a shared-mechanics job, not this town's.
