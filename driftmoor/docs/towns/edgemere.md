# Edgemere (Edgeville)

Loop sheet for #301. OSRS names appear here only; game content stays original.

Wiki paths are relative to the local copy (`../osrs-wiki-local/`). The copy has no map
coordinates, so positions marked "pin" come from the live wiki's map pin for that page
(`action=parse`, the map's `data-lon`/`data-lat`, which are OSRS x/y), fetched 2026-12-06. A
pin is the centre of the thing (a building's middle, the middle of a group of trees), not
the tile a player stands on, so legs measured from pins are estimates (OSRS steps: a
diagonal counts as one tile, so a straight leg is the larger of dx and dy, plus detours for
doors and walls).

Pins used (x, y):

| Place | Pin | Page |
|---|---|---|
| Bank (middle of the hall) | 3094, 3494 | `pages/wiki/Edgeville_bank.md` |
| Furnace | 3108, 3499 | `pages/wiki/Edgeville_furnace.md` |
| Doris' stove (house west of the bank) | 3077, 3497 | `pages/wiki/Stove_(Doris).md` |
| General store (range on its 1st floor) | 3080, 3510 | `pages/wiki/Edgeville_General_Store.md` |
| Well | 3083, 3505 | `pages/wiki/Well.md` |
| Yew trees (2, in the ruins' garden) | 3085, 3476 | `pages/wiki/Yew_tree.md` |
| Willow trees (2, east of the bank) | 3113, 3494 | `pages/wiki/Willow_tree.md` |
| Ruins and dungeon trapdoor | 3091, 3475 / 3097, 3471 | `pages/wiki/Edgeville_ruins.md`, `pages/wiki/Edgeville_Dungeon.md` |
| Hill giants (dungeon) | 3110, 9840 | `pages/wiki/Hill_Giant.md` |
| Dungeon mine | 3140, 9874 | `pages/wiki/Edgeville_Dungeon_mine.md` |
| Jail | 3109, 3514 | `pages/wiki/Edgeville_jail.md` |
| Oziach's house | 3069, 3517 | `pages/wiki/Oziach_(shop).md` |
| Monastery | 3052, 3490 | `pages/wiki/Edgeville_Monastery.md` |
| Mage of Zamorak (just past the ditch) | 3107, 3555 | `pages/wiki/Mage_of_Zamorak.md` |
| Barbarian Village rod fishing spots | 3107, 3431 | `pages/wiki/Rod_Fishing_spot_(lure,_bait).md` |

## Counterpart street plan

A small open village with no wall, squeezed between the Wilderness ditch (a long east-west
trench a few tiles north of the houses) and the road south to Barbarian Village. The bank is
the middle of town and everything is a short walk from it: the furnace house just north-east
(doors were cut in the bank's east wall in 2015 to reach it), the well and Doris' house just
west, the general store and Oziach's house to the north-west, the jail to the north-east,
and the grange north of the bank. South of the bank stands the ruined mausoleum: the yews in
its walled garden on the west side, the dungeon trapdoor and the Wilderness lever inside. The
river runs north-south just east of the village (the canoe station and willows are on it).
Roads: one east to the Grand Exchange and Varrock, one south to Barbarian Village; the
monastery sits on its own about 40 tiles west. Edges are the ditch to the north, the river to
the east and open fields and fences to the west and south.
Refs: `pages/wiki/Edgeville.md` (Buildings, Skill training areas), `pages/wiki/Edgeville_bank.md`,
`pages/wiki/Edgeville_ruins.md`, `pages/wiki/Wilderness_Ditch.md`.

## Loops

### Smithing: bank to furnace (smelting)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, 4 bankers; also a deposit box) | `pages/wiki/Edgeville_bank.md` |
| B | furnace | `pages/wiki/Edgeville_furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 14 | wiki table (`Furnace.md`, Locations: "Edgeville 14 (4.2 seconds)"); pins agree (dx 14, dy 5) |
| B to A | 14 | same |

Notes: free-to-play, no requirements. The closest F2P furnace to a bank and the reason most
people come here: ores in, bars out (steel bars are the usual money-maker,
`pages/wiki/Money_making_guide/Smelting_steel_bars.md`). Members also smith cannonballs here
with an ammo mould (`pages/wiki/Money_making_guide/Smithing_steel_cannonballs.md`). There is
no anvil in Edgeville; bars go to the anvils by Varrock's west bank (Ashford's sheet) or are
sold. Ores come from elsewhere (bank-bought or carried in); the loop is the two legs above.

### Crafting: bank to furnace (jewellery, molten glass)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Edgeville_bank.md` |
| B | furnace (with a ring, necklace, amulet or holy symbol mould) | `pages/wiki/Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 14 | wiki table (`Furnace.md`, Locations) |
| B to A | 14 | same |

Notes: the same two points as smelting, run with gold or silver bars and a mould, or soda
ash and buckets of sand for molten glass (`Furnace.md`, "Furnaces are also used for
Crafting"). Gold jewellery and glass are F2P; holy symbols need silver.

### Woodcutting: yews in the ruins to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 2 yew trees in the ruins' garden | `pages/wiki/Yew_tree.md`, `pages/wiki/Edgeville_ruins.md` |
| B | bank (booths) | `pages/wiki/Edgeville_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 20 (estimate) | pins: bank 3094,3494 to yews 3085,3476 is 18 straight; plus a couple of tiles to leave the bank and go round the garden wall |
| B to A | about 20 (estimate) | same |

Notes: level 60 Woodcutting, F2P. The wiki calls it the least distance between a yew and a
bank in free-to-play (`Yew_tree.md`, Notable locations) and the bank page calls it a common
AFK spot. Two trees only, so they are contested.

### Woodcutting: willows east of the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 2 willow trees east of the bank, on the river | `pages/wiki/Willow_tree.md` |
| B | bank (booths, east doors) | `pages/wiki/Edgeville_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 20 (estimate) | pins: bank 3094,3494 to willows 3113,3494 is 19 straight, out through the east doors |
| B to A | about 20 (estimate) | same |

Notes: level 30 Woodcutting, F2P. One willow was removed when the furnace house went in and
put back in 2017 (`Edgeville.md`, Changes), so the willows sit just past the furnace: a
player walking to them passes the furnace door.

### Cooking: bank to the stove in Doris' house

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Edgeville_bank.md` |
| B | station: stove (works as a range) in the house west of the bank | `pages/wiki/Stove_(Doris).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 25 | wiki text (`Range.md`, "Range distances from a nearby bank": "25 spaces - Edgeville - Stove west of bank — there is a gate and a door that periodically shuts") |
| B to A | 25 | same |

Notes: F2P. A garden gate and the house door sit on the route; both are doors that close on
their own now and then. Raw food comes from the bank (often the trout and salmon from the
fishing loop below).

### Cooking: bank to the range upstairs in the general store

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Edgeville_bank.md` |
| B | station: range on the 1st floor of the general store | `pages/wiki/Edgeville_General_Store.md`, `pages/wiki/Edgeville.md` (Skill training areas) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 20 plus one staircase (estimate) | pins: bank 3094,3494 to store 3080,3510 is 16 straight; plus the store door and a few tiles inside to the stairs and the range |
| B to A | about 20 plus one staircase (estimate) | same |

Notes: F2P. The longer of the two cooking routes because of the stairs; the stove is the one
people use. Listed because it is a real choice the counterpart gives.

### Fishing (and Cooking): Barbarian Village fly fishing to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: rod fishing spots (lure, bait) on the river east of Barbarian Village | `pages/wiki/Rod_Fishing_spot_(lure,_bait).md`, `pages/wiki/Barbarian_Village.md` |
| A2 | station: the permanent fire just west of the spots (optional) | `pages/wiki/Barbarian_Village.md`, `pages/wiki/Fire.md` |
| B | bank (booths) | `pages/wiki/Edgeville_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to A2 | a few (estimate) | wiki text only ("a never-ending fire west of the fishing spots"); Raiders' Camp's sheet owns this leg |
| A (or A2) to B | about 65 (estimate) | pins: spots 3107,3431 to bank 3094,3494 is 63 straight, up the road north |
| B to A | about 65 (estimate) | same |

Notes: level 20 (trout) and 25 (salmon), fly fishing rod and feathers, F2P. The money-making
guide names walking to Edgeville bank and back as the most profitable way to run it
(`pages/wiki/Money_making_guide/Catching_trout_&_salmon.md`); players who want XP drop
instead, or cook on the fire and bank the cooked fish. The spots belong to Raiders' Camp
(Barbarian Village); this sheet owns only the bank end.

### Prayer: hill giants in the dungeon to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Edgeville_bank.md` |
| B | trapdoor in the ruins (dungeon entrance) | `pages/wiki/Edgeville_ruins.md` |
| C | monster drop: hill giants (big bones, 100%) | `pages/wiki/Hill_Giant.md`, `pages/wiki/Edgeville_Dungeon.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 25 (estimate) | pins: bank 3094,3494 to trapdoor 3097,3471 is 23 straight, into the ruins |
| B to C | about 30 (estimate) | pins: the dungeon's entrance end (about 3097,9867, under the trapdoor) to the giants 3110,9840 is 27 straight, along the corridor |
| C to A | about 55 (estimate) | sum of the two legs back |

Notes: F2P, combat level about 30 and up. People bury the bones on the spot (Prayer XP),
bank them, or bank the giants' other drops; the wiki's Dungeon section calls the giants' lair
"often full of players". Members reach the giants faster with the brass key ladder, but that
ladder comes up south of town, not at the bank.

### Mining: dungeon mine (out of town)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: dungeon mine (copper, tin, iron, silver, coal, mithril, adamant) | `pages/wiki/Edgeville_Dungeon_mine.md` |
| B | bank: Varrock west, by the brass key ladder (the wiki's nearest bank) | `pages/wiki/Edgeville_Dungeon_mine.md` |
| B2 | bank: Edgeville, back through the trapdoor | `pages/wiki/Edgeville_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B2 | about 75 (estimate) | pins: mine 3140,9874 to the dungeon's entrance end about 45 straight through the tunnels, then about 25 to the bank |
| A to B | about 70 (estimate) | pins: mine to the brass key ladder (3115,3452 on the surface) about 25, then about 70 east to Varrock west bank; guess, no wiki number |

Notes: guarded by aggressive level 25 skeletons. The wiki says the mine is "almost never
used" by members and names Varrock west, not Edgeville, as its nearest bank, so this is
Ashford's loop as much as Edgemere's. Listed because players do drop-mine here or walk ore
back to Edgemere's furnace (mine to furnace is roughly the A to B2 walk plus the 14-tile
furnace leg).

### Runecraft: bank to the Abyss (members, out of town)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Edgeville_bank.md` |
| B | the Mage of Zamorak just over the ditch (teleports into the Abyss) | `pages/wiki/Mage_of_Zamorak.md`, `pages/wiki/Abyss.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 63 (estimate) | pins: bank 3094,3494 to the mage 3107,3555 is 61 straight, plus the ditch hop; the bank page says "a 20-second run", which is about 33 ticks or about 66 tiles running, so it agrees |
| B to A | about 63 (estimate) | same (most players teleport back instead) |

Notes: members, Enter the Abyss miniquest, PvP risk past the ditch. Inside the Abyss the
player crosses the outer ring and picks a rift to any altar. The main reason the bank is
busy with runecrafters (`Edgeville_bank.md`, Uses). Glory teleports to the bank make the
return leg zero; Driftmoor's version would be jewellery charges, never a free network.

### Water: well to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Edgeville_bank.md` |
| B | station: well west of the bank (fill buckets); also the sink in Doris' kitchen | `pages/wiki/Well.md`, `pages/wiki/Edgeville.md` (Skill training areas) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 13 (estimate) | pins: bank 3094,3494 to well 3083,3505 is 11 straight, out of the bank door |
| B to A | about 13 (estimate) | same |

Notes: F2P, a bucket. Not a skill on its own: it feeds Crafting (soft clay) and Cooking
(dough) and is a common low-level money run. Listed because it is a loop players run.

### Cooking ingredients: hell-rats in the basement (members, minor)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Edgeville_bank.md` |
| B | monster drop: hell-rats in the basement under Doris' house (caught by the player's cat, drop spices) | `pages/wiki/Basement_of_Doom.md`, `pages/wiki/Hell-Rat.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 25 (estimate) | same house as the stove: `Range.md` gives 25 to the stove; the trapdoor is in that house |
| B to A | about 25 (estimate) | same |

Notes: members, Recipe for Disaster (Evil Dave's part) and a cat. Spices feed Cooking (spicy
stews). Rarely run; listed for completeness.

### Not loops

- The monastery altar (about 42 tiles west) restores prayer points; monks give low-level
  combat. Neither is a skilling loop.
- The Wilderness Resource Area furnace is "93 squares from Edgeville" (`Furnace.md`); it is a
  Wilderness loop, for the Blightlands, not this town.
- The canoe station on the river (Woodcutting 12+) is transport.
- Bank-standing skills (Fletching, Herblore mixing, gem cutting) have no legs; any bank works.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `types.rs` ItemId and
Skill, `rules/smithing.rs`, `rules/crafting.rs`, `rules/water.rs`, `creatures.rs`).
Driftmoor already has: bank booths, furnace (bronze, iron, steel bars), cooking range, well
and buckets of water, willow trees, hill giants dropping big bones and burying, upper floors
with stairs (`floors.rs`), trapdoors and dungeons, Runebinding with one air altar.

- **Yew trees** (and yew logs): no yew tree exists (`rules/transport.rs` says so). Needed for
  the yews loop.
- **Rod fishing spots (lure, bait)**, fly fishing rod, trout and salmon: only net spots exist.
  Needed for the fishing loop; shared with Raiders' Camp's sheet, built once.
- **Permanent fire** that never goes out: needed at the Raiders' Camp end of the fishing loop
  (Raiders' Camp's gap, noted here because the loop ends in Edgemere).
- **Gold and silver**: no gold or silver ore, bars, or moulds (ring, necklace, amulet, holy
  symbol). Needed for the jewellery loop. (Amber amulets exist but not the furnace route.)
- **Molten glass**: no soda ash, bucket of sand or molten glass. Needed for the glass half of
  the crafting loop.
- **Cannonballs and ammo mould** (members): none, and no cannon to fire them. Lowest priority;
  the steel bar loop covers the smelting.
- **Higher ore rocks for the dungeon mine**: only copper, tin, iron and coal rocks exist; the
  mine also has silver, mithril and adamant (Driftmoor's own metal names). Plus the brass key
  ladder shortcut.
- **Bank deposit box**: none exists. The counterpart's bank has one; minor.
- **The Abyss** (a mage over the ditch who teleports you in, the ring of obstacles, rifts to
  each altar) and the other runebinding altars it leads to. Big; probably out of scope for the
  town and a #335 call.
- **Cats and hell-rats** (members, spices): none. Minor; fine to leave out.
- **Doors that shut on their own**: the stove route has a gate and a door that "periodically
  shut". Driftmoor has doors with state; whether they swing shut by themselves is a one-off
  mechanic this town could add, or skip.

## Bot chatter

Lines bots say near the loop, in the voice of `driftmoor/docs/bot-chatter.md`. In-game names
only (Edgemere, Raiders' Camp, the Blightlands), never the OSRS ones.

**Smelting (bank to furnace)**
- "furnace is right out the east door"
- "steel needs 2 coal per ore btw"
- "anyone selling coal"
- "forgot the coal lol"
- "closest furnace to a bank there is tbh"

**Jewellery and glass (bank to furnace)**
- "need a ring mould first"
- "glass is just sand and ash, same furnace"
- "left my mould in the bank lol"

**Yews**
- "both yews taken again"
- "yews in the ruins garden, bank's right there"
- "ty for leaving one"
- "60 wc for these"

**Willows**
- "willows past the furnace house"
- "willows are fine till 60 tbh"

**Cooking (stove and upstairs range)**
- "stove's in the house west of the bank"
- "door shut on me again"
- "range upstairs in the store too but stairs are slow"
- "burnt half of them lol"

**Fishing (Raiders' Camp river to Edgemere bank)**
- "fly fishing down at raiders camp, bank here"
- "bring feathers"
- "just drop them if you want xp"
- "fire by the spots if you want to cook"
- "ran all the way here with no feathers lol"

**Hill giants (dungeon)**
- "trapdoor's in the ruins south of the bank"
- "giants are past the skeletons"
- "bury or bank the big bones?"
- "bury them, bank run's long"
- "got hit by a skeleton on the way lol"

**Dungeon mine**
- "mine down there is past the skeletons"
- "just drop the iron"
- "ashford bank is closer from the mine tbh"

**Runebinding (bank to the mage over the ditch)**
- "mage is just over the ditch"
- "skull check before you go"
- "died two steps past the ditch lol"

**Water (well)**
- "well's just west of the bank"
- "filling buckets, ignore me"

**Hell-rats (basement)**
- "need a cat for the basement"
- "spices are slow tbh"

## Sizing table notes (for the owner)

- **Loops**: the sizing table says ~3 (furnace, yews, range). The counterpart has about 9
  that start or end here: smelting, jewellery/glass (same furnace legs), yews, willows,
  cooking (stove or upstairs range), the fly fishing walk from Barbarian Village, hill giants,
  water, plus the members' Abyss run and hell-rats. Five of them share the two-point bank and
  furnace or bank and stove shape, so one agent is still right.
- **Banks**: 1 in both; correct. The OSRS bank also has a deposit box.
- **Driftmoor extras**: Driftmoor's Edgemere puts a herb patch and an altar at its monastery;
  the OSRS monastery has the altar but no farming patch. The owner decides whether the patch
  stays (it could be an original loop for #335).
- **Districts**: none; Edgemere is one agent.
- **Footprint**: at OSRS scale the town runs from Oziach's house (3069, 3517) to the willows
  (3113, 3494) and down to the ruins (3091, 3475): about 45 by 45 tiles before the monastery,
  which sits about 40 tiles further west. Today's built area (58 x 45) is in that range.
