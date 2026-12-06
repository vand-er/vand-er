# Hidden Kraal (Shilo Village)

Loop sheet for #330. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). The copy drops the map
widgets, so every coordinate below comes from the live wiki's map data for that page (the `Map`,
`ObjectLocLine` and `NPCLocLine` templates in the page source on oldschool.runescape.wiki),
fetched 2026-12-06. Coordinates are OSRS world tiles; underground tiles are surface + 6400 on y.

## Counterpart street plan

- **A walled jungle village split by a river.** The River Shilo runs east-west through the middle
  of the village (seaweed spawns along it at 2840, 2974; 2854, 2977; 2866, 2976), "dividing the
  town" into a south half and a north half (`River_Shilo.md`). The wall is named on the wiki
  ("the north-west wall", "the north-eastern corner of the village wall";
  `Shilo_Village.md` walkthrough, `Rocks_(Shilo_Village).md`). From the data the walled area runs
  about x 2817-2875, y 2945-3007: roughly 55 x 60 tiles (estimate from the outermost buildings).
- **One gate, on the east.** The quest starts at Mosol Rei outside the gate (2881-2885, 2950-2951)
  with the broken cart beside him (2877, 2951); the nine undead ones (level 68 and 73) stand
  "right at its gates" at 2870-2877, 2947-2959 and can be shot "over the gate"
  (`Shilo_Village_(location).md`, `Undead_one.md`, `Mosol_Rei.md`). So the gate is in the east
  wall at about x 2868, y 2951 (estimate: just west of the undead, just east of the bank). The
  only other ways in are the cart, teleports and the level 79 rocks over the north-east corner.
- **South half: the working street.** The bank is a long east-west hall (x 2843-2862,
  y 2951-2958, two bankers at the middle, 2852, 2954, deposit box at 2852, 2951)
  (`Shilo_Village_bank.md`). The furnace hut is "directly across from the bank" to the north
  (furnace 2857, 2967; Yohnus 2857, 2965) (`Furnace.md`, `Yohnus.md`). The fishing hut stands on
  the river bank east of the furnace (2866-2874, 2966-2973), with the two slayer masters upstairs
  (`Fernahei's_Fishing_Hut..md`, `Duradel.md`: "the fishing shop located just south of the
  river"). West of the bank: the cart driver (2834, 2954) and, at the west end, the general store
  (2822-2828, 2956-2962) (`Vigroy.md`, `Obli's_General_Store..md`).
- **The river.** Three rod spots (lure, bait) in the river just north of the furnace (2855, 2974;
  2856, 2974; 2855, 2977) (`Rod_Fishing_spot_(lure,_bait).md`; the location page says four).
  A bridge crosses in the west half (its tile isn't in the wiki data; the slayer page says to
  come from the mine "cross the bridge to the south and head east", `Duradel.md`). Stepping
  stones cross at 2864, 2974, Agility 32 (`Stepping_stone_(Shilo_Village).md`).
- **North half: quieter.** Yanni's house (2836, 2984), the big Paramaya Inn (2857-2866,
  2993-3002), the gem mine in the north-west corner (7 rocks at 2820-2825, 2998-3003, with a
  ladder to the underground mine), and the climbing rocks over the north-east corner
  (2871, 3004 to 3007) towards the nature altar ruins outside the wall (2868, 3018)
  (`Paramaya_Inn.md`, `Yanni_Salika.md`, `Shilo_Village_mine.md`, `Nature_Altar.md`).
- **Buildings face the river and the bank street.** Round thatched huts of different sizes; the
  bank, furnace hut and fishing hut make a tight cluster on the south bank where all the
  skilling happens.

Driftmoor's Hidden Kraal today has the river running **north-south** through the town with an
east-west main street on a bridge, three gates (west, east, south), the bank in the north-west,
a smithy with an anvil and furnace in the south-east, a cooking range, and its mine (copper, tin,
iron, coal) outside the wall to the west. The rebuild should turn the river east-west, put the
bank, furnace and tackle hut in a cluster on the south bank, keep one main gate on the east,
and move the mine inside the north-west corner as gem rocks.

## Loops

Unless a row says otherwise, a leg starts on the tile in front of the bankers. Only one leg is a
wiki number: bank to furnace **10** (`Furnace.md`, Locations: "10 (3 seconds)"), the shortest
furnace-to-bank walk in the game bar one (`Shilo_Village_bank.md`,
`Pay-to-play_Crafting_training.md`: "tied with Wyrmscraig" at 10 tiles). The furnace is 11-13
tiles north of the bankers in a straight line, so the bank's door must be on its north wall,
facing the furnace. The other legs are **estimates** from coordinates, counted as OSRS steps (a
diagonal is one) from about 2856, 2956 (the bank tile that gives the wiki's 10), plus a couple of
steps for doors. A town agent should place the bank and furnace doors so the 10 holds, then
re-measure the rest.

Suggested named anchors for #285 are given as `"Hidden Kraal ..."`.

### Smithing (smelting): bank to the furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hidden Kraal bank"` | bank (booths: 2 bankers; also a deposit box) | `Shilo_Village_bank.md` |
| B `"Hidden Kraal furnace"` | station: furnace in the smith's hut, 2857, 2967, directly north of the bank | `Furnace.md` (Locations), `Yohnus.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 10 | wiki table (`Furnace.md`: "10 (3 seconds)") |

Notes: Members. Any bar the player has the level for. The smith charges **20 coins per smelt**
(not per inventory); players fill his coffer (up to 40,000 coins) so a full inventory of ore
smelts without stopping; free after the elite diary (`Yohnus.md`, `Furnace.md`). There is **no
anvil** in the village: the nearest is 304 tiles away, north of Tai Bwo Wannai (`Anvil.md`:
"304 (91.2 seconds): Shilo Village"). Players smelt here and smith elsewhere. The coffer fee is
the trade-off against free furnaces one tile further away elsewhere (`Shilo_Village_bank.md`).

### Crafting: gold and silver jewellery at the furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hidden Kraal bank"` | bank (bars, gems, moulds) | `Shilo_Village_bank.md` |
| B `"Hidden Kraal furnace"` | station: furnace | `Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 10 | wiki table, as smelting |

Notes: Crafting 5 (gold ring) upward; gems from the mine below go into the jewellery. The wiki
names this furnace with the best two for jewellery (`Pay-to-play_Crafting_training.md`,
`Money_making_guide/Crafting_ruby_bracelets.md`: "The closest furnace to a bank is the Shilo
Village furnace"). Same coffer fee per use.

### Fishing: fly fishing in the river to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hidden Kraal fly spots"` | resource node: 3 rod spots (lure: trout 20, salmon 30; bait: pike 25), 2855, 2974; 2856, 2974; 2855, 2977 | `Rod_Fishing_spot_(lure,_bait).md` (Locations), `Raw_trout.md`, `Raw_salmon.md`, `Raw_pike.md` |
| B `"Hidden Kraal bank"` | bank | `Shilo_Village_bank.md` |
| C `"Hidden Kraal tackle hut"` | shop: rods, fly rods, bait, feathers (800 in stock), 2866-2874, 2966-2973 | `Fernahei's_Fishing_Hut..md` |
| D `"Hidden Kraal stepping stones"` | shortcut across the river, 2864, 2974 (Agility 32) | `Stepping_stone_(Shilo_Village).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (south bank, 2855, 2973) | about 18 | coordinates: 17 steps from the bank tile, plus the door (estimate) |
| A to B (north side of the river, via D) | about 30 | coordinates: bank to the stones 17, across 3, west to the spot 9 (estimate) |
| A to B (north side, via the bridge) | about 50 | coordinates: the bridge tile isn't in the wiki data; it is west of the spots (estimate, could be off by 10) |
| A to C | about 15 | coordinates: spot to the hut's west side, door unknown (estimate) |

Notes: Members. "Shilo Village is the best location if banking the fish"
(`Pay-to-play_Fishing_training.md`); "the closest fly-fishing spot to a bank and there is a
fishing shop in-town. The fishing spots, however, are far apart from each other" (`Raw_salmon.md`,
`Raw_trout.md`). Rod spots move between their tiles, so some laps cross the river; the stepping
stones are the short way, the bridge the long one. There is **no range** in the village (no
Karamja entry on `Range.md`), so the loop ends at the bank: fish, bank, repeat. Feathers are the
only thing used up; the tackle hut is the top-up stop on the way.

### Mining (and Crafting): the gem mine to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hidden Kraal gem rocks"` | resource node: 7 gem rocks (Mining 40, 65 XP; one uncut gem each: opal 60/128, jade 30/128, red topaz 15/128, sapphire 9/128, emerald 5/128, ruby 5/128, diamond 4/128; respawn 99 ticks), 2820-2825, 2998-3003 | `Gem_rocks.md`, `Shilo_Village_mine.md` |
| B `"Hidden Kraal bank"` | bank | `Shilo_Village_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 50 | coordinates: the straight diagonal walk is 44 (2822, 3000 to 2856, 2956); the bridge in the west half and the bank door add a few (estimate) |

Notes: Members, Mining 40. Players cut gems with a chisel while they wait for respawns (Crafting
XP) and bank only when the inventory is full of the better gems (`Shilo_Village_mine.md`, Tips).
Gems go on to jewellery at the furnace (loop above). Seven rocks with a minute's respawn means
the surface mine is slow; the wiki says it is not worth doing without the underground mine
(`Pay-to-play_Mining_training.md`).

### Mining: the underground gem mine to its deposit chest

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hidden Kraal deep gem rocks"` | resource node: 48 gem rocks underground, 2826-2857, 9377-9399 (down the ladder in the surface mine) | `Gem_rocks.md` (map data), `Shilo_Village_mine.md` |
| B `"Hidden Kraal deep mine chest"` | bank (deposit chest), 2842, 9382 | `Bank_Deposit_Chest.md`, `Bank_Deposit_Box.md` |
| C `"Hidden Kraal gem rocks"` | ladder between the two levels, at the surface mine (2823, 3001) | `Shilo_Village_mine.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 3 to 17, about 11 on average | coordinates: straight steps from each of the 48 rocks to the chest; cave walls add a little (estimate) |

Notes: Members, Mining 40, unlocked by the medium Karamja diary. This is the real gem loop: mine,
deposit at the chest a few steps away, repeat; "Without the diary completion this method is not
worth doing" (`Pay-to-play_Mining_training.md`, `Money_making_guide/Mining_gemstones.md`). The
diary gate is OSRS's way of making it a later reward; Driftmoor needs its own unlock (see gaps).

### Runebinding (Runecraft): bank to the nature altar

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hidden Kraal bank"` | bank (essence) | `Shilo_Village_bank.md` |
| B `"Hidden Kraal stepping stones"` | shortcut across the river (Agility 32) | `Stepping_stone_(Shilo_Village).md` |
| C `"Hidden Kraal wall rocks"` | shortcut over the north-east corner of the wall, 2871, 3004 to 2871, 3007 (Agility 79) | `Rocks_(Shilo_Village).md` |
| D `"Hidden Kraal nature ruins"` | station: ruins of the nature altar, 2868, 3018, outside the north wall | `Nature_Altar.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 18 | coordinates (estimate) |
| B to C (across the river, north to the rocks) | about 29 | coordinates: 3 across, then 2864, 2977 to 2871, 3003 (estimate) |
| C to D | about 14 | coordinates: 4 over the rocks, then 10 to the ruins (estimate) |
| A to D (with both shortcuts) | about 60 | sum of the above (estimate) |
| A to D (no shortcuts: out the east gate and round the wall) | about 85-90 | coordinates: bank to the gate about 15, then north outside the wall to 3018 about 70 (estimate; the wiki doesn't map the jungle path) |

Notes: Runecraft 44, 9 XP per pure essence. The wiki names the routes in: fairy ring CKR
(2801, 3003, west of the village) and run north-east, or the teleports to the gem mine or the
inn plus the level 79 rocks (`Nature_Altar.md`, `Pay-to-play_Runecraft_training.md`). The bank
loop is only worth it with the rocks; without them the walk round to the gate is long. This is
a "walk further" loop on purpose, and the agility levels are what shorten it.

### Combat (and Prayer): the undead at the gate

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hidden Kraal gate undead"` | monster: 9 undead ones (5 at level 68, 4 at level 73) just outside the east gate, 2870-2877, 2947-2959; the skeletal kind always drops bones | `Undead_one.md` (Locations, Drops) |
| B `"Hidden Kraal bank"` | bank (arrows, runes, food; bones) | `Shilo_Village_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 15 | coordinates: bank tile to the inside of the gate (estimate; depends on the bank door) |

Notes: The wiki lists this as a training spot: the undead "can be safely attacked with Ranged or
Magic" over the gate, and halberds reach them for melee (`Shilo_Village_(location).md`, Skill
training spots). The player stands inside, the undead can't come through. Bones are a side
product; this is a combat loop more than a Prayer one.

### Not loops, but they shape the town

- **Slayer masters** upstairs in the fishing hut (`Duradel.md`, `Kuradal.md`): players arrive,
  take a task and leave. Duradel's map pin (2869, 2982, upstairs) sits north of the hut's
  polygon; trust the polygon and the "just south of the river" text.
- **The cart** to Brimhaven (driver at 2834, 2954, about 22 tiles west of the bank; 10-200
  coins) (`Shilo_Village_cart_system.md`, `Vigroy.md`). The main way in and out.
- **General store** at the west end with extra stock (charcoal, papyrus)
  (`Obli's_General_Store..md`). **Inn** (beer, wine, rooms with no use) (`Paramaya_Inn.md`).
- **Ship** to Port Sarim or Port Khazard leaves from south of Cairn Isle (2761, 2956), about 90
  tiles west, outside the village (`Lady_of_the_Waves.md`).

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `types.rs` ItemId,
`rules/smithing.rs`, `shortcuts.rs`, `creatures.rs`, `combat.rs`, `data/loop_sheets.rs`,
`worldgen/regions/karamja/hidden_kraal.rs`). Driftmoor already has: bank booths, furnace (bronze,
iron, steel), feathers (sold in the kraal's tackle hut today), net fishing spots, nature runes as
an item, generic zombies (level 13) and skeletons (level 21) with bones, a slayer master (Orrin),
three agility shortcut kinds (`Climb`, `Ledge`, `Squeeze`), the glider and fairy ring transport
kinds.

- **Rod fishing spots (lure and bait)**: only `FishingSpotNet` exists. Needs a rod spot with two
  options, a rod, a fly rod, bait, and trout, salmon and pike (raw, cooked, burnt). Fishing loop.
  Shared with every river town that has rod spots (Millbrook's river among them).
- **Gem rocks and gems**: no gem rocks, no uncut or cut gems, no chisel, no gem cutting. Mining
  loops and the jewellery loop.
- **Gold and silver**: no gold or silver ore, bars, moulds or jewellery (jewellery loop).
  Shared with Sandport, Edgemere and Rimwick; build once.
- **Furnace fee and coffer**: no per-use fee on a station and no coffer to prepay it (smelting
  and jewellery loops). A one-off mechanic this town could add, or skip.
- **Nature altar**: only the air altar exists. A nature runebinding altar with its ruins north
  of the wall, and pure essence if the shared work adds it (runebinding loop).
- **Stepping-stone shortcut over water**: no stepping-stone kind; `Climb` fits the wall rocks
  but not a river crossing (fishing and runebinding loops). A river-crossing shortcut at
  Agility 32 is needed.
- **Underground mine with a deposit chest and an unlock**: no deposit box or deposit chest
  anywhere (shared gap), and no diary-style unlock for the lower mine. Driftmoor needs its own
  original gate for it (a quest step or a level, never an RS3-style unlock); the owner decides.
- **High-level undead at the gate**: Driftmoor's zombie and skeleton are level 13 and 21. The
  loop needs level 68 and 73 undead under an original name, standing outside a gate they can't
  pass, so ranged and magic over the gate work. Combat loop.
- **Halberd reach**: melee over the gate needs a two-tile weapon; Driftmoor has none (minor,
  combat loop).
- **Not gaps, just placement**: the kraal has a furnace, a bank and a tackle hut that sells
  feathers today; they need moving into the bank-furnace-river cluster.

## Bot chatter

Lines use Driftmoor names only.

**Furnace**
- "furnace is right across from the bank"
- "u pay the smith per bar, fill his box first"
- "forgot to top up the box lol"
- "no anvil here, smith somewhere else"

**Jewellery**
- "bars and gems in, rings out, 10 steps"
- "forgot my mould lol"
- "closest furnace to a bank anywhere tbh"

**Fly fishing**
- "spots are just past the furnace"
- "spot moved to the other side again"
- "take the stones, bridge is miles"
- "out of feathers lol" / "tackle hut by the river"
- "no range here, just bank em"

**Gem mine**
- "mine's up in the north-west corner"
- "only 7 rocks up top, its slow"
- "chisel em while u wait"
- "another opal lol"

**Deep gem mine**
- "chest is right there downstairs"
- "ladder in the corner of the gem mine"
- "way more rocks down there"

**Nature altar**
- "rocks over the corner of the wall, need high agility"
- "cross on the stones then straight north"
- "without the climb its the long way round the gate"

**Undead at the gate**
- "shoot em over the gate, they cant get in"
- "they hit hard if u go out there"
- "walked out the gate by accident lol"

## Notes for the owner

- **Sizing table correction.** The Hidden Kraal row says "~4" loops. This sheet lists 7:
  smelting, jewellery, fly fishing, the gem mine, the underground gem mine, the nature altar and
  the undead at the gate. One agent is still enough; most of the work is the shared gaps.
- **Banks.** 1 is right: one bank hall with two bankers and a deposit box. The underground
  deposit chest is a second store for the gem loop only.
- **Built area.** The counterpart's walled area is about 55 x 60 (x 2817-2875, y 2945-3007),
  bigger than today's 47 x 40 built area and the 50 x 46 wall in `hidden_kraal.rs`. The rebuild
  needs to grow it, mostly to the north for the inn, the gem mine and the north bank.
- **Extras Driftmoor has that the counterpart doesn't**: an anvil in the smithy (the nearest in
  OSRS is 304 tiles away), a cooking range in a house, a herbalist, a general trading post that
  sells tools, and a copper/tin/iron/coal mine outside the west wall. The owner decides whether
  the anvil and range stay; removing them makes the kraal a smelt-and-bank town like its
  counterpart. The outside mine could stay as a separate site or move to Vinewood's sheet.
- **Gates.** Driftmoor's kraal has west, east and south gates, and roads from Vinewood (west)
  and Palmreach (east) end at them. The counterpart has one gate, on the east. Keeping the west
  gate for the Vinewood road is a kingdom-level road question; flagging it rather than cutting.
- **River direction.** The kraal's river runs north-south from the volcano to the south coast.
  The counterpart's runs east-west through the village. Turning it is wider than the town
  (it's the island's river), so it's a triage ticket, not a town-agent change; inside the town
  the agent can bend it east-west if the bounds allow.
