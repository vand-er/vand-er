# Ghostharbour (Port Phasmatys)

Loop sheet for #324. OSRS names appear here only; game content stays original.

Wiki paths are relative to the local copy (`../osrs-wiki-local/`). The copy has no map
coordinates, so positions marked "pin" come from the live wiki's map pin for that page
(`api.php?action=parse`, the map link's `data-lon`/`data-lat`, which are OSRS x/y), fetched
2026-12-06. A pin is the centre of the thing (a building's middle, a group of trees, where an
NPC stands), not the tile a player stops on, so legs measured from pins are estimates. OSRS
steps count a diagonal as one tile, so a straight leg is the larger of dx and dy, plus detours
for doors, gates and walls. Only two legs come straight from a wiki table (bank to furnace,
charter ship to furnace); every other leg is marked as an estimate.

Pins used (x, y; plane 0 unless noted):

| Place | Pin | Page |
|---|---|---|
| Bank (ghost bankers, south of town) | 3689, 3466 (banker); 3693, 3466 (bank) | `pages/wiki/Ghost_banker.md`, `pages/wiki/Port_Phasmatys_bank.md` |
| Bank deposit box | 3686, 3473 | `pages/wiki/Bank_deposit_box.md` |
| Furnace building | 3688, 3480 | `pages/wiki/Furnace.md` (Locations, "Show map") |
| Sarah's house (range) | 3675, 3469 | `pages/wiki/Sarah_(Port_Phasmatys).md` |
| General store | 3659, 3477 | `pages/wiki/Port_Phasmatys_General_Store.md` |
| The Green Ghost inn (Robin, Bill Teach, innkeeper) | 3676, 3494 / 3677, 3495 / 3680, 3498 | `pages/wiki/The_Green_Ghost.md`, `pages/wiki/Robin.md` |
| Inn cellar trapdoor (to the brewery) | 3681, 3500 | `pages/wiki/Trapdoor_(Port_Phasmatys).md` |
| West energy barrier (west gate) | 3660, 3485 | `pages/wiki/Energy_Barrier_(Port_Phasmatys).md` |
| Ghost guard at the north barrier (north gate) | 3660, 3508 | `pages/wiki/Ghost_guard.md` |
| Velorina's house (just east of the north gate) | 3678, 3510 | `pages/wiki/Velorina.md` |
| Gravingas (inside the west wall, between the gates) | 3660, 3499 | `pages/wiki/Gravingas.md` |
| Charter ship trader (east docks) | 3701, 3504 | `pages/wiki/Trader_Crewmember.md` |
| Ghost captain's rowboat (east docks) | 3704, 3487 | `pages/wiki/Ghost_captain.md` |
| Ak-Haranu (docks) | 3690, 3497 | `pages/wiki/Ak-Haranu.md` |
| Northern docks (Pirate Pete, Andras) | 3680, 3535 / 3672, 3541 | `pages/wiki/Pirate_Pete.md`, `pages/wiki/Andras.md` |
| Ectofuntus (and ghost disciples, Necrovarus) | 3660, 3520 / 3660, 3516 | `pages/wiki/Ectofuntus.md`, `pages/wiki/Ghost_disciple.md` |
| Bone grinder (upper floor of the temple) | 3659, 3527, plane 1 | `pages/wiki/Bone_grinder.md` |
| Trapdoor to the slime dungeon | 3653, 3521 | `pages/wiki/Trapdoor_(Ectofuntus).md` |
| Pool of slime (dungeon bottom) / weathered wall | 3679, 9890 / 3669, 9888, plane 3 | `pages/wiki/Pool_of_Slime.md`, `pages/wiki/Weathered_wall.md` |
| Alice's farm (Alice and her farming shop) | 3624, 3524 / 3628, 3526 | `pages/wiki/Alice's_farm.md`, `pages/wiki/Alice.md` |
| Undead chickens / undead cows | 3630, 3530 / 3616, 3527 | `pages/wiki/Undead_chicken.md`, `pages/wiki/Undead_cow.md` |
| Farming patches (2 allotments, flower, herb), Lyra, tool leprechaun | 3602, 3526 / 3600, 3524 / 3596, 3526 | `pages/wiki/Herb_patch.md`, `pages/wiki/Lyra.md`, `pages/wiki/Tool_Leprechaun.md` |
| Tortured souls (north of the temple; west of the west gate) | 3663, 3530; 3648, 3489 | `pages/wiki/Tortured_soul.md` |
| Yew trees (3, south of town) | 3675, 3447 | `pages/wiki/Yew_tree.md` (Notable locations) |
| Hollow trees (20, south of town) / Haunted Woods hollow trees | 3641, 3380 / 3584, 3465 | `pages/wiki/Hollow_tree.md` |
| Swamp crabs (south) | 3643, 3442 | `pages/wiki/Swamp_Crab.md` |
| Fairy ring ALQ (Haunted Woods) | 3597, 3497 | `pages/wiki/Fairy_ring.md` |
| Town centre (page pin) | 3679, 3486 | `pages/wiki/Port_Phasmatys.md` |

## Counterpart street plan

A small walled port on the north-east coast of the haunted kingdom, about 50 tiles across
(walls roughly x 3655 to 3710, y 3460 to 3512 from the pins). There is no river and no square
in the usual sense: the town is a knot of crumbling houses inside the wall, with the harbour
taking the whole east side. Two gates, both energy barriers watched by ghost guards: the
**west gate** (3660, 3485), where the road comes in from the Haunted Woods and the werewolf
village, and the **north gate** (3660, 3508), which lets out onto the short path to the
Ectofuntus temple about 12 tiles north. The **bank** is in the south-east corner (3689, 3466)
with a deposit box; the **furnace building** stands just north of it (3688, 3480), 16 tiles
away. **Sarah's house** with a range is just west of the bank; the **general store** is in the
west by the west gate; **the Green Ghost** inn sits in the middle-north with the brewery in its
cellar; **Velorina's house** is right inside the north gate. The **east docks** carry the
charter ship, the ghost captain's boat and the traders; a second set of **northern docks** lies
outside the wall north of town. Outside: the Ectofuntus temple to the north-west, Alice's farm
and its patches about 60 tiles west of the temple, three yews and the swamp (swamp crabs,
hollow trees, the spider cave) to the south. Edges: wall on the land sides, sea on the east.
Refs: `pages/wiki/Port_Phasmatys.md` (Locations, Buildings, Other), `pages/wiki/Ectofuntus.md`,
`pages/wiki/Energy_Barrier_(Port_Phasmatys).md`, `pages/wiki/Ghost_guard.md`,
`pages/wiki/Ghosts_Ahoy.md` ("Energy Barrier entrance located north of Port Phasmatys and go to
the house directly east to speak to Velorina").

Whether the south wall has a way out toward the yews is not stated in the local copy (one
image caption reads "The southern entrance into Port Phasmatys", but the text names only the
west and north barriers). Legs to the yews and hollow trees below are given both ways; the
town agent settles it from the live map.

## Loops

### Smithing: bank to furnace (smelting, cannonballs)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, 3 ghost bankers; deposit box) | `pages/wiki/Port_Phasmatys_bank.md` |
| B | station: furnace (in the furnace building) | `pages/wiki/Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 16 | wiki table (`Furnace.md`, Locations: "Port Phasmatys 16 (4.8 seconds)"); pins agree (banker 3689,3466 to furnace 3688,3480 is 14 straight, plus doors) |
| B to A | 16 | same |

Notes: members, no level needs; Priest in Peril to cross into the kingdom and two ecto-tokens
per gate until Ghosts Ahoy is done (`Energy_Barrier_(Port_Phasmatys).md`). The town page calls
it "one of the closest furnaces to a bank in the game, making it popular for players training
Smithing" (`Port_Phasmatys.md`, Buildings) and the bank page says the same
(`Port_Phasmatys_bank.md`). Ores come from the bank. The medium diary asks for a batch of steel
cannonballs here (`Achievement_Diary/All_achievements.md`). No anvil in town.

### Crafting: bank to furnace (molten glass, jewellery)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |
| B | station: furnace (with sand and soda ash, or gold/silver bars and a mould) | `pages/wiki/Furnace.md`, `pages/wiki/Molten_glass.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 16 | wiki table (`Furnace.md`, Locations) |
| B to A | 16 | same |

Notes: the town page names molten glass as the other reason players use this furnace
(`Port_Phasmatys.md`, Buildings: "popular for players training Smithing and crafting molten
glass").

### Crafting: charter ship trader to furnace (glass from bought sand and soda ash)

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: charter ship trader on the east docks (sells buckets of sand, soda ash, seaweed, buckets, buckets of slime) | `pages/wiki/Trader_Stan's_Trading_Post.md`, `pages/wiki/Trader_Crewmember.md` |
| B | station: furnace | `pages/wiki/Furnace.md` |
| C | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 34 to 46 | wiki table (`Closest....md`, Crafting: "Furnace / Charter ship - Trader Stan's Trading Post / Port Phasmatys / 34–46 tiles") |
| B to C | 16 | wiki table (`Furnace.md`) |
| C to A | about 40 (estimate) | pins: banker 3689,3466 to trader 3701,3504 is 38 straight, plus the bank door and the dock |

Notes: the wiki lists this as the closest furnace to a charter trader in the game. The trader
stocks 10 sand and 10 soda ash with a 1-minute restock (`Trader_Stan's_Trading_Post.md`), so
players buy, smelt and hop. Glass is then blown into vials, orbs and so on with a glassblowing
pipe anywhere.

### Prayer: worship at the Ectofuntus (bones to bonemeal, buckets to slime)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |
| B | shop: general store (100 pots, 100 buckets) | `pages/wiki/Port_Phasmatys_General_Store.md` |
| C | station: pool of slime, three levels down under the temple (bucket to bucket of slime) | `pages/wiki/Pool_of_Slime.md`, `pages/wiki/Trapdoor_(Ectofuntus).md` |
| D | station: bone grinder on the temple's upper floor (bones and pot to bonemeal) | `pages/wiki/Bone_grinder.md`, `pages/wiki/Bonemeal_(bones).md` |
| E | station: the Ectofuntus (worship: bonemeal + slime, 4 times burying XP) | `pages/wiki/Ectofuntus.md` |
| F | ghost disciples beside the Ectofuntus (5 ecto-tokens per worship) | `pages/wiki/Ghost_disciple.md`, `pages/wiki/Ecto-token.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 32 (estimate) | pins: banker 3689,3466 to store 3659,3477 is 30 straight, plus two doors |
| B to E | about 45 (estimate) | pins: store 3659,3477 to north gate 3660,3508 is 31, gate to Ectofuntus 3660,3520 is 12, plus the store door and the temple door |
| A to E (no shop) | about 55 (estimate) | pins: banker to north gate 3660,3508 is 42 (dx 29, dy 42), gate to Ectofuntus 12, plus the bank door |
| E to trapdoor | about 7 (estimate) | pins: Ectofuntus 3660,3520 to trapdoor 3653,3521 is 7 |
| trapdoor to C | not measured | underground; the ladder foot has no pin. Wiki text: with 58 Agility the weathered wall shortcut is right in front of you, otherwise walk round the cavern and down three sets of stairs (`Ectofuntus.md`, Filling buckets of slime). Pins put the wall at 3669,9888 (top level) and the pool at 3679,9890 (bottom). Guess: about 15 with the shortcut, 40 or more by the stairs |
| E to D | about 8 plus one staircase (estimate) | pins: Ectofuntus 3660,3520 to grinder 3659,3527 (upper floor) is 7; "go up the stairs east of the Ectofuntus" |
| D to E | about 8 plus one staircase (estimate) | same |
| E to F | about 2 (estimate) | the disciples' pin is the Ectofuntus' pin |
| E to A | about 55 (estimate) | as A to E |

Notes: members, starts after Ghosts Ahoy is begun; the quest's reward, the ectophial, is an
unlimited teleport to the Ectofuntus (`Ectophial.md`). Every bone gives 4 times its bury XP
(18 for regular bones, 288 for dragon bones; `Ectofuntus.md`, Experience table). The classic
inventory is 9 buckets, 9 pots, 9 bones; the trip is slime pool, grinder, worship, bank
(`Ectofuntus.md`, Worshipping). The wiki says most players teleport to a bank rather than run
the ~55 tiles to the town bank (`Port_Phasmatys.md`, Ectofuntus: "faster than running to the
bank in Port Phasmatys"), so the walk to A is the slow but free option. Shortcuts the wiki lists:
buy buckets of slime from the charter trader on the docks (point A of the glass loop) instead
of filling them, and, after the medium Morytania diary, hand up to 13/26/39 bones a day to
Robin in the inn for bonemeal and slime (`Robin.md`). Tokens pile up with the disciples until
collected (cap 1,000) and pay the gate toll, the brewer's yeast and a bonecrusher's charges.

### Prayer and Combat: Alice's farm animals to the Ectofuntus (bones from drops)

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: undead cows (level 2; bones, cowhide, raw beef) and undead chickens (level 1; bones, raw chicken, feathers) at Alice's farm | `pages/wiki/Undead_cow.md`, `pages/wiki/Undead_chicken.md`, `pages/wiki/Alice's_farm.md` |
| B | station: the Ectofuntus (or bury on the spot) | `pages/wiki/Ectofuntus.md` |
| C | bank (booths), for hides | `pages/wiki/Port_Phasmatys_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 30 (chickens) to 45 (cows) (estimate) | pins: chickens 3630,3530 to Ectofuntus 3660,3520 is 30; cows 3616,3527 is 44; open ground |
| B to A | same | same |
| A to C | about 100 (cows, estimate) | pins: cows to north gate 3660,3508 is 44, gate to banker 42, plus the farm fence and the bank door |

Notes: members. Both always drop bones (`Undead_cow.md`, `Undead_chicken.md`, Drops). The
farm is "west of the Ectofuntus" (`Undead_chicken.md`); the ectophial lands next to it, so this
is the low-level way to feed the bone grinder without buying bones. Cows also give cowhide
(no tanner in town).

### Cooking: range in Sarah's house

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |
| B | station: range in Sarah's house, west of the bank | `pages/wiki/Port_Phasmatys.md` (Buildings), `pages/wiki/Range.md` (Port Phasmatys version) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 17 (estimate) | pins: banker 3689,3466 to Sarah 3675,3469 is 14 straight, plus the bank door and the house door |
| B to A | about 17 (estimate) | same |

Notes: members. The town page says the range is "rarely used" (`Port_Phasmatys.md`,
Buildings); the easy Morytania diary asks for a thin snail cooked on it
(`Achievement_Diary/All_achievements.md`). Raw food comes from the bank, or raw beef and raw
chicken from the farm animals above (they cook like the normal ones,
`Raw_chicken_(undead).md`). Listed because the counterpart gives the choice, not because it is
popular.

### Cooking: brewing in the inn cellar

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |
| B | station: fermenting vat, barrel and apple press in the brewery under the Green Ghost | `pages/wiki/Brewing.md`, `pages/wiki/The_Green_Ghost.md` |
| C | shop: the brewer (Metarialus) in the cellar sells ale yeast for 5 ecto-tokens and a pot | `pages/wiki/Metarialus.md`, `pages/wiki/Ale_yeast.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 38 plus a trapdoor (estimate) | pins: banker 3689,3466 to the inn's cellar trapdoor 3681,3500 is 34, plus doors and a few tiles in the cellar |
| B to C | about 2 (estimate) | the brewer stands by the vat (cellar pins 3680,9958) |
| B to A | about 38 plus a ladder (estimate) | same |

Notes: members. 2 buckets of water, 2 barley malt (barley cooked on a range), the brew's own
ingredient (hops and so on) and 1 ale yeast; or 4 buckets of apple mush and yeast for cider.
It ferments over 3 growth cycles of 640 minutes, then drained into the barrel with 8 beer
glasses (`Brewing.md`). The wiki notes this brewery "is closer to a bank than the one in
Keldagrim, although the need for ectotokens makes it somewhat less accessible"
(`The_Green_Ghost.md`). A slow, set-and-return loop, not a repeat-every-minute one.

### Woodcutting: yews south of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 yew trees south of the town | `pages/wiki/Yew_tree.md` (Notable locations: "South of Port Phasmatys, 3") |
| B | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 20 if the south side is open, about 70 via the west gate (estimate) | pins: yews 3675,3447 to banker 3689,3466 is 19 straight; via the west gate: yews to gate 3660,3485 is 38, gate to banker 29 |
| B to A | same | same |

Notes: members, level 60 Woodcutting. Three trees, listed among the town's features
(`Port_Phasmatys.md`, Other: "There are also several yew trees in the area"). The town agent
measures the real route on the live map before fixing the leg.

### Woodcutting: hollow trees (bark)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: hollow trees, 20 south of town (or 102 in the Haunted Woods to the west) | `pages/wiki/Hollow_tree.md` |
| B | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (south group) | about 135 via the west gate (estimate); about 90 if the south side is open | pins: trees 3641,3380 to west gate 3660,3485 is 105, gate to banker 29; straight to the banker is 86 |
| A to B (Haunted Woods group) | about 105 (estimate) | pins: trees 3584,3465 to west gate is 76, gate to banker 29 |
| B to A | same | same |

Notes: members, level 45, 82.5 XP per bark; bark goes to splitbark armour. The wiki lists Port
Phasmatys as the closest bank to a hollow tree (`Closest....md`, Woodcutting) without a
distance. Long; most players drop or bank by teleport.

### Farming: Alice's farm patches

| Point | Station or source | Wiki page |
|---|---|---|
| A | farming patch: 2 allotments, a flower patch and a herb patch, with a compost bin, a tool leprechaun and a paid gardener (Lyra) | `pages/wiki/Herb_patch.md`, `pages/wiki/Allotment_patch.md`, `pages/wiki/Alice's_farm.md`, `pages/wiki/Compost_Bin_(Port_Phasmatys).md` |
| B | shop: Alice's farming shop at the farm | `pages/wiki/Alice's_Farming_shop..md` |
| C | arrival: the Ectofuntus (ectophial) | `pages/wiki/Ectophial.md` |
| D | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| C to A | about 58 (estimate) | pins: Ectofuntus 3660,3520 to patches 3602,3526 is 58, open ground |
| B to A | about 26 (estimate) | pins: Alice 3628,3526 to patches 3602,3526 is 26 |
| A to D | about 100 (estimate) | pins: patches to north gate 3660,3508 is 58, gate to banker 42 |

Notes: members. One stop on a herb or allotment run: players arrive by ectophial or fairy ring
ALQ, plant, and leave by teleport (`Herb_patch.md`, `Allotment_patch.md` list those as the ways
in). The bank leg is listed because a player can walk it; nobody does it every trip.

### Combat (Slayer): tortured souls outside the gates

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: tortured souls (level 59 ghosts; runes, grimy herbs, herb and allotment seeds) north of the temple and west of the west gate | `pages/wiki/Tortured_soul.md` |
| B | bank (booths) | `pages/wiki/Port_Phasmatys_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (west group) | about 42 (estimate) | pins: souls 3648,3489 to west gate 3660,3485 is 12, gate to banker 29 |
| A to B (north group) | about 65 (estimate) | pins: souls 3663,3530 to north gate 3660,3508 is 22, gate to banker 42 |
| B to A | same | same |

Notes: members, not aggressive, part of Ghosts Ahoy's enemy list. The drops feed Herblore and
Farming (seeds) a little; the loop is mainly Slayer ghost tasks. Swamp crabs (level 55,
aggressive, south of town; `Swamp_Crab.md`) are the other nearby combat spot; they drop Mort
Myre fungus and small skilling drops, not a loop of their own.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `items.rs` ItemId,
`creatures.rs`, `combat.rs` NpcKind, `rules/`, and the current
`worldgen/regions/morytania/ghostharbour.rs`). Driftmoor already has: bank booths, furnace
(bronze, iron, steel), cooking range, altars (pray to restore points), burying bones, trapdoors,
ladders, stairs and upper floors, agility shortcuts, toll gates (coins), shops, a herb patch
and farming, cows and chickens as NPCs (bones, cowhide, feathers, raw beef), ghosts (level
19 to 25), rock crabs, oak and willow trees, buckets and buckets of water, ships.

- **Furnace in Ghostharbour**: the object exists but the town has none. Needed for the
  smithing and both crafting loops. Build-time, not a shared mechanic.
- **Ectofuntus-style worship station** (bonemeal plus a bucket of slime gives 4 times bury XP)
  with a **bone grinder** (bones and a pot to bonemeal, on an upper floor) and a **pool of
  slime** (bucket to bucket of slime) down a three-level dungeon; items **pot, bonemeal, bucket
  of slime**; **disciples** that pay out **tokens** per worship (cap 1,000). Driftmoor's
  "spirit font" in town is a plain Altar (Pray-at), which only restores points. This is the
  town's headline loop and the biggest gap. Original names needed for all of it.
- **A quest-reward teleport item** that returns the player to the font (the ectophial:
  unlimited, refills on arrival). An item teleport is the OSRS way (`CODING_STANDARDS.md`); it
  needs a quest or other gate to earn it.
- **Token toll on the gates**, free after the quest: Driftmoor's toll gate takes 10 coins.
  Optional; a one-off for this town.
- **Molten glass**: bucket of sand, soda ash, molten glass, glassblowing pipe and products.
  Needed for both crafting loops (shared with Edgemere and others).
- **Gold and silver** bars and jewellery moulds: none. Needed for the jewellery half of the
  furnace crafting loop (shared).
- **Charter-ship trader shop** on the docks selling sand, soda ash, seaweed, buckets and slime.
  The shop mechanism exists; the items do not. Owner note: OSRS sells sand and soda ash here,
  which brushes the "gathered resources from shops" row of `CODING_STANDARDS.md`; the owner
  decides whether the original version sells them.
- **Steel cannonballs and an ammo mould**: none (and no cannon). Lowest priority.
- **Bank deposit box**: none in Driftmoor. Minor.
- **Yew trees and yew logs**: none (other sheets list the same gap).
- **Hollow trees and bark**: none.
- **Brewing**: fermenting vat, barrel, apple press, ale yeast, barley and barley malt, hops,
  beer glasses, and the 640-minute fermentation timer. None exist (Driftmoor has Beer only as a
  shop item). Shared with Deephammer's and Rotbridge's breweries.
- **More farming**: allotment and flower patches, compost bin, tool leprechaun, paid gardener
  protection and a farming shop. Only the herb patch exists. Shared with Whitehold, Hearthcoast
  and others.
- **Undead farm animals**: cows and chickens exist as NPCs; this town needs them in the swamp
  with original undead names, plus a **raw chicken** item (Driftmoor has raw beef but no raw
  chicken).
- **Tortured-soul-style ghost** at level 59 with a herb, seed and rune drop table: Driftmoor's
  ghost is level 19 to 25 with no such drops.
- **Swamp crab** (aggressive log crab, level 55): optional; Driftmoor's boulder crab could be
  reskinned.

Driftmoor's Ghostharbour has things the counterpart lacks: two **net fishing spots** by the
quay (no fishing in Port Phasmatys), hostile **ghost creatures** inside the walls (the
counterpart's ghosts are townsfolk; only two rats are hostile in town), a shop that **sells
bones** ("Spectral Sundries"; OSRS sells no bones there, and it undercuts the drop loop), and
**sea gates** in the wall. Its bank is at the north end of town and its altar hall inside the
wall to the north-west; the counterpart has the bank in the south-east and the temple outside
the north gate. The town agent should move them to match.

## Bot chatter

Lines bots say near the loop, in the voice of `driftmoor/docs/bot-chatter.md`. In-game names
only (Ghostharbour); the font, the grinder and the slime pit stay unnamed until the shared
mechanic gives them original names.

**Smelting (bank to furnace)**
- "furnace is right up from the bank"
- "steel here, its like 16 tiles"
- "anyone selling coal"
- "brought iron and no coal lol"

**Glass (trader to furnace)**
- "boat lady on the dock sells sand and ash"
- "she only has 10, hop"
- "glass then bank, repeat"

**Bones at the font**
- "grinder's upstairs"
- "9 pots 9 buckets 9 bones"
- "slime pit is down the trapdoor, wall shortcut at 58"
- "forgot the pots lol"
- "4x xp vs burying"
- "just tele to a bank, walk is long"

**Farm animals for bones**
- "cows west of the font, bones every kill"
- "chickens are faster tbh"

**Cooking**
- "range in the house west of the bank"
- "nobody uses that range lol"

**Brewing**
- "brewery's under the inn"
- "yeast guy wants tokens and a pot"
- "takes like a day to ferment"

**Yews**
- "3 yews south of town"
- "all 3 taken"

**Hollow trees**
- "bark trees out in the woods west"
- "long walk back, just drop"

**Patches**
- "patches are past the farm"
- "pay the girl to watch them"

**Ghosts outside the gates**
- "souls drop seeds sometimes"
- "got a ranarr seed off one lol"

## Sizing note (for the owner, not an edit to the index)

- **OSRS banks**: 1 (booths, 3 bankers) plus a deposit box. The row is right.
- **Loops**: about 10, not ~2 (smelting, two glass/jewellery routes, the font worship with its
  sub-legs, farm animals for bones, range, brewery, yews, hollow trees, patches, tortured
  souls). The core ones a player runs every few minutes are smelting, glass and the font.
- **Extent**: the walled town is about 55 x 52 tiles (Driftmoor now 35 x 37), and the loops
  reach about 110 x 95 (from the farm patches in the west to the docks in the east, and from
  the yews to the northern docks). The farm, the patches and the hollow trees sit outside the
  town's bounds; whoever owns the land west of the town (Hollowmere's agent or a kingdom
  ticket) should place them.
- **Agents**: one is enough.
