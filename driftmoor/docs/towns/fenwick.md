# Fenwick (Draynor Village)

Loop sheet for #300. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). Its pages drop the map
widgets, so every coordinate below comes from the live wiki's map data for that page (the
`Map`, `LocLine` and `ObjectLocLine` templates in the page source on oldschool.runescape.wiki),
fetched 2026-12-06.

## Counterpart street plan

- **Open village, no walls.** Draynor sits on the south coast between Lumbridge (east) and Port
  Sarim and Falador (west and north-west). Its edges are fields, fences and the shore.
  The wheat field and pig pen are to the north, the farm is north-east, and the fenced jail
  compound is to the east (3108-3135, 3233-3261). The sea is to the south and south-west.
  (`Draynor_Village.md`, `Draynor_jail.md`)
- **Main road.** The road from Lumbridge comes in from the east along the jail's north side to
  the village centre, a crossroads east of the bank (the glory teleport spot, about 3105, 3251).
  One road goes north from there, past the agility house and the wheat field, through the woods
  to Draynor Manor (grounds 3083-3130, 3330-3388). The other goes west past the market towards
  Port Sarim, with the underwall tunnel to Falador at 3068, 3257. (`Draynor_Village.md`,
  `Draynor_Manor.md`, `Underwall_tunnel_(Draynor_Village).md`)
- **Bank in the middle.** The bank is a hall of about 10 x 7 tiles centred on 3093, 3243, with
  its booths along the west wall (3091, 3242-3245). The Wise Old Man's large house is across the
  street to the north (3089, 3254) and the market square is north-west of the bank (stalls at
  3075-3085, 3247-3255). (`Draynor_bank.md`, `Bank_booth.md`)
- **Shore corner.** South-west of the bank, the five willows (3083-3088, 3227-3237) grow on the
  shore with the net and bait fishing spots beside them (3085-3086, 3227-3230). There is open
  ground east of the trees, and the permanent cooking fire is just south of the bank (3096, 3237).
- **Houses.** These are small cottages along the north road: Ned's (3099, 3259), Aggie's (3086,
  3259) and Spria's (3091, 3267). The agility house is the furthest north-east, and Morgan's
  house is on the east side. Entrances face the village streets.

## Loops

Unless a row says otherwise, legs are measured like this. The walk starts on the tile in front of
the middle booth (3092, 3243), leaves by the bank's door and goes around the hall to the target.
Steps are OSRS steps, so a diagonal counts as one. The door position is not in any wiki data. I
assumed one doorway on the north wall (about 3093, 3246). That reproduces both distances the wiki
gives in text: the permanent fire is "17 tiles" from the bank (`Free-to-play_Cooking_training.md`)
and the oak east of the bank is "11 tiles" away (`Free-to-play_Ironman_guide.md`). An east-wall
door would make the fire leg about 11. Every leg except those two is an **estimate** from
coordinates, and should hold to within about 3 tiles. A town agent that rebuilds the bank should
keep the door on the north side so these legs still hold.

Suggested named anchors for #285 are given as `"Fenwick ..."`.

### Woodcutting: willows to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank (booths, 3 tellers usable) | `Draynor_bank.md` |
| B `"Fenwick willows"` | resource node: 5 willow trees, 3083-3088, 3227-3237 | `Willow_tree.md` (Locations), `Draynor_Village.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (nearest willow, 3083, 3237) | 18 | coordinates: 4 to the door, 6 to the bank's north-west corner, 8 down the west side (estimate) |
| A to B (farthest willow, 3088, 3227) | 27 | coordinates, same route or around the east side (estimate) |
| B to B (tree to tree) | 3-10 | coordinates |

Notes: Woodcutting 30. Free-to-play's standard willow spot. The wiki says it is "very close to a
bank", close enough that banking beats dropping (`Free-to-play_Woodcutting_training.md`). Two
level 7 dark wizards stand among the trees (3084, 3236 and 3085, 3238). They are aggressive to
players under combat 15 (`Dark_wizard.md`), so new players pay for this loop with danger. The
player's other option is to drop the logs, or to burn them on the spot (see firemaking).

### Woodcutting: the oak by the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank | `Draynor_bank.md` |
| B `"Fenwick bank oak"` | resource node: oak tree(s) directly east of the bank | `Oak_tree.md` (Locations), `Free-to-play_Woodcutting_training.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 11 | wiki text (`Free-to-play_Ironman_guide.md`: "a single tree east of Draynor Bank (11 tiles from the bank, only 1 tree)") |

Notes: Woodcutting 15. `Oak_tree.md` says two oaks are directly east of the bank. More stand south
of the jail and north of the village, too far to bank. The ironman guide counts one usable tree.
Build two oaks with one in reach, or one oak, but keep the leg at 11.

### Fishing: shore spots to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank | `Draynor_bank.md` |
| B `"Fenwick shore spots"` | resource node: 2 net/bait fishing spots (small net: shrimps, anchovies; rod + bait: sardine, herring), 3085, 3230 and 3086, 3227 | `Fishing_spot_(small_net,_bait).md` (Locations), `Fishing_spots.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 24-26 | coordinates, from the bank to the land tile beside each spot, around either side of the hall (estimate) |

Notes: Free-to-play, no level for shrimps; anchovies at 15, sardine at 5 and herring at 10 with
rod and bait. The wiki calls this "the best place to net shrimps"
(`Free-to-play_Cooking_training.md`) and a spot "to bank the fish" (`Free-to-play_Fishing_training.md`).
The dark wizards are a few tiles north of the spots. Spots move between their spawn tiles, so
the leg changes by a couple of tiles.

### Fishing and Cooking: catch, cook at the fire, bank

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick shore spots"` | resource node: net/bait spots | `Fishing_spot_(small_net,_bait).md` |
| B `"Fenwick cooking fire"` | station: permanent fire with a Cook option, in front of the forester, 3096, 3237 | `Fire.md` (Permanent fires with cook option), `Friendly_Forester.md` |
| C `"Fenwick bank"` | bank | `Draynor_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 11 | coordinates: spot-side tile (3087, 3231) to the tile north of the fire (3097, 3238), open ground (estimate) |
| B to C | 17 | wiki text (`Free-to-play_Cooking_training.md`: "a persistent fire ... 17 tiles away and 1 click to and from the fire or bank"); coordinates agree |
| C to A | 24-26 | as the fishing loop |

Notes: Fish, cook the catch at the fire, then bank it, or bank raw fish and bring them back to
the fire later. The wiki also lists Ned's fireplace, which works as a fire, not a range. The
nearest range is in Draynor Manor, roughly 110 tiles north (coordinates to the manor's front
door, about 3108, 3353, **estimate**). No player uses the range for this loop. Draynor "lacks a
support of cooking ranges" (`Free-to-play_Cooking_training.md`).

### Cooking: bank to the fire (bank-standing cook)

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank | `Draynor_bank.md` |
| B `"Fenwick cooking fire"` | station: permanent fire | `Fire.md`, `Friendly_Forester.md` |
| C (optional) `"Fenwick fireplace"` | station: fireplace in the retired sailor's cottage (Ned's house, 3099, 3259) | `Free-to-play_Cooking_training.md`, `Ned.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 17 | wiki text (`Free-to-play_Cooking_training.md`) |
| A to C | about 15 | coordinates: door to the cottage at 3099, 3258 (estimate) |

Notes: Withdraw 28 raw fish, cook, bank, repeat. This is one of the shortest fire loops in
free-to-play.

### Firemaking (and Woodcutting): willow logs burned east of the trees

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank (willow logs withdrawn) | `Draynor_bank.md` |
| B `"Fenwick fire line"` | open ground east of the willows, where fires are lit in a line | `Draynor_Village.md` (Skill training spots), `Free-to-play_Firemaking_training.md` |
| C `"Fenwick willows"` | resource node (cut-and-burn variant) | `Willow_tree.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (line start, about 3100, 3233) | about 18 | coordinates, bank door around the east side to the open ground (**estimate**: the wiki gives no start tile) |
| B line length | up to 27 | one tile per log (27 logs + tinderbox) |
| C to B (cut-and-burn) | 5-12 | coordinates, trees to the open ground (estimate) |

Notes: Firemaking 30 for willows. The wiki names "the large open space east of the trees" as
popular for Firemaking. Two ways to run it: bank for willow logs and burn lines, or cut and burn
without banking. Driftmoor's town agent must keep the open ground clear of objects so a 27-tile
line fits.

### Fletching: bank-standing willow logs

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank | `Draynor_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| none | 0 | knife and logs at the booth |

Notes: This is the second half of the willow loop: cut, bank, and fletch the logs at the booth
later. There is no walk, so the only thing to check is that the booth stands near the willows.

### Thieving: market stalls to the bank (members)

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank | `Draynor_bank.md` |
| B `"Fenwick seed stall"` | station: 2 seed stalls (Thieving 27, 10 XP, seeds), 3075, 3249 and 3079, 3253 | `Seed_Stall.md`, `Draynor_Seed_Market.md` |
| C `"Fenwick wine stall"` | station: wine stall (Thieving 22, 27 XP, wine and jugs), 3083, 3251 | `Market_stall_(wine).md` |
| D `"Fenwick sage's house"` | building with a closable door: the Wise Old Man's house, 3089, 3254, where the 2 market guards get trapped | `Draynor_Village.md` (Skill training spots), `Market_Guard_(Draynor).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | about 13 | coordinates: bank door to the tile east of the wine stall (estimate) |
| A to B (north-east stall) | about 17 | coordinates (estimate) |
| A to B (west stall) | about 21 | coordinates (estimate) |
| B to C | 4-8 | coordinates |
| C to D | about 6 | coordinates (estimate) |

Notes: Stalls restock in about 3 seconds (seeds) and 5 seconds (wine). Two market guards (level
20) attack anyone they see stealing. The known trick is to lure them into the house across from
the bank, shut the door, then go upstairs so they lose interest. The bank is close, so seeds and
wine get banked rather than dropped.

### Thieving: pickpocketing the master farmer (members)

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank | `Draynor_bank.md` |
| B `"Fenwick master farmer"` | monster/NPC drop: pickpocket the master farmer (Thieving 38, seeds), who wanders the market around 3080, 3250 | `Master_Farmer.md` (Locations) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 16 | coordinates, bank door to his spawn tile; he wanders, so ±4 (estimate) |

Notes: The classic seed source: pickpocket, bank the seeds, eat when stunned. It feeds the
Farming loop below.

### Farming: seeds from the market to the nearest patches

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick seed stall"` / master farmer / seed shop | shop and monster drop: the seed market (Olivia) | `Draynor_Seed_Market.md`, `Olivia.md` |
| B | farming patch: the allotments at the farm south of Falador, north-west of the village (farm map pin 3043, 3294) | `Draynor_Village.md` (Transportation, explorer's ring), `Allotment_patch.md`, `South_Falador_Farm.md` |
| C | farming patch: belladonna patch in the Draynor Manor grounds (inside the manor's map outline, 3083-3130, 3330-3388) | `Special_patches.md` (belladonna), `Draynor_Manor.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 55 | coordinates: market (3080, 3250) to the farm's map pin along the north-west road (**estimate**; the pin marks the farm, not the patch) |
| A to C | about 100 | coordinates up the north road into the manor grounds (**estimate**; the wiki has no pin for the patch) |

Notes: Draynor has no patch of its own. Its seeds go to patches in other areas, so this is a
cross-town loop. Farming patches belong to the Whitehold and Gloomwood Manor sheets; Fenwick only
needs the source.

### Agility: the rooftop course (members)

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick roof wall"` | station: rough wall, start, 3103, 3279 (next to the wheat field north of the bank) | `Rough_wall_(Draynor_Village_Rooftop_Course).md` |
| B `"Fenwick roof crate"` | station: crate, end, climbs down by Ned's house, 3102, 3261 | `Crate_(Draynor_Village_Rooftop_Course).md` |
| C `"Fenwick bank"` | bank | `Draynor_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A (end of lap back to start) | about 18 | coordinates, 3103, 3261 to 3103, 3278, up the north road (estimate) |
| A to B (the course itself) | 7 obstacles, 120 XP, 43.2 s lap | `Draynor_Village_Rooftop_Course.md` |
| C to A | about 35 | coordinates (estimate) |

Notes: Agility 1 (the level 10 requirement went in May 2024). The course runs over the village's
roofs. Obstacles in order: rough wall, tightrope, tightrope, narrow wall, wall, gap, crate. The
house rows along the north road must have roofs that line up for the course. Marks of grace give
the bank a small reason to be on the route.

### Smithing: bank to the sewer anvil

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank | `Draynor_bank.md` |
| B `"Fenwick sewer trapdoor"` | transport: trapdoor north of the market (3084, 3272) or west of the jail (3118, 3244) | `Trapdoor_(Draynor_Sewers).md`, `Draynor_Sewers.md` |
| C `"Fenwick sewer anvil"` | station: anvil in the vampyre's ruined house, under the village | `Anvil.md` (Locations), `Draynor_Sewers.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 74 | wiki table (`Anvil.md`, Locations: "74 (22.2 seconds) either way") |

Notes: The wiki says this anvil is "highly unlikely to be used due to its far banking distance".
It's in the sheet because the player picks the route, not because it is good. Zombies and
skeletons (levels 13-25) on the way. The ruined house also has a permanent fire.

### Combat: dark wizards and jail guards (drops)

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Fenwick bank"` | bank | `Draynor_bank.md` |
| B | monster drop: 2 dark wizards (level 7: runes, bones), 3084-3085, 3236-3238 | `Dark_wizard.md` (Locations) |
| C | monster drop: 4 jail guards (level 26, aggressive: bones), 3109-3127, 3237-3249 | `Jail_guard.md` (Locations) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 17 | coordinates (estimate) |
| A to C | about 20 | coordinates, bank door to the nearest guard spawn by the jail (estimate) |

Notes: This isn't a skilling loop that players come for. It's here because the monsters sit on
the other loops' paths: the wizards are on the willow and fishing routes, and the jail guards are
by the east road. Rune drops are a small reason to fight the wizards.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `types.rs` ItemId,
`stalls.rs`, `rules/`, `driftmoor/src/sim/objects.rs`).

- **Bait fishing**: no fishing rod, fishing bait, raw/cooked sardine or herring.
  `FishingSpotNet` only nets shrimps and anchovies. The shore spots need a net/bait spot with
  both options (fishing loops).
- **Rooftop agility course**: no climbable wall, tightrope, narrow wall, roof gap or crate
  obstacles, no rooftop route and no marks of grace. Only `AgilityLogBalance` and shortcuts exist
  (agility loop).
- **Stealable seed and wine stalls**: only `SilkStall` can be stolen from; `MarketStall(Wares)`
  is browse-only and has no seed or wine wares (thieving: market stalls).
- **Pickpocketing**: no pickpocket action on any NPC, and no master-farmer-like NPC
  (thieving: master farmer).
- **Seeds and allotment patches**: the only seed is `SagewortSeed` and the only patch is
  `FarmingHerbPatch`. Stolen or bought seeds have nowhere to go without allotment (and hops)
  patches and vegetable seeds (farming loop; patches are other towns' work).
- **Wine items**: nothing for the wine stall to give (jug of wine, empty jug); needed only if
  the wine stall is built.
- **Not gaps**: willow and oak trees, net fishing spots for shrimps and anchovies, a fire placed
  by worldgen that stays lit (several regions already place `O::Fire`), anvil, Firemaking with
  willow logs, willow Fletching, dark wizards, guards that catch stall thieves and doors that
  close. A fireplace can be a `Fire` object inside the cottage.

## Bot chatter

Lines use Driftmoor names only. Fenwick's willows, bank and fire are generic words; no OSRS name
appears.

**Willows to the bank**
- "willows by the water, bank's right there"
- "watch the wizards by the trees if ur low"
- "just got zapped by a wizard lol"
- "banking or burning?" / "banking, fletching later"

**Oak by the bank**
- "theres an oak just east of the bank"
- "only one oak worth using here tbh"

**Shore fishing**
- "spots moved again"
- "anyone got spare bait" / "np"
- "fishing here then cooking on the fire south of the bank"

**Fire and bank cooking**
- "fire by the forester never goes out"
- "burnt half my shrimps lol"
- "fire's like 17 steps from the booth"

**Firemaking**
- "line up east of the trees, theres room"
- "cant light here, move over one"
- "lit a fire on my own feet lol" (reply: "lol")

**Market stalls**
- "guards are camping the stall again"
- "lock em in the old guys house"
- "got caught first steal lol"
- "seed stall restocks fast"

**Pickpocketing the farmer**
- "farmer's by the market"
- "stunned again lol"
- "bring food, he hits"

**Rooftops**
- "start's by the wheat field"
- "mark on the roof by the gap"
- "lap's under a minute"

**Sewer anvil**
- "theres an anvil down the sewer"
- "long way to bank from there tbh"

**Wizards and jail guards**
- "jail guards aggro on the road"
- "wizards drop runes, decent for low lvl"

## Notes for the owner

- **Sizing table correction.** The Fenwick row says "~4" loops. This sheet lists 12 loops. Eight
  are core: willows, the oak, shore fishing, fish to fire to bank, bank cooking at the fire,
  firemaking, stall thieving and the rooftop course. Four are minor: bank-standing fletching,
  pickpocketing, the cross-town farming source, and the sewer anvil. The combat section is
  context, not a loop. One agent is still enough, and banks stay at 1.
- **Door side matters.** The bank door is not in any wiki data, but the north-side door is the
  only position that matches both of the wiki's distances (17 to the fire, 11 to the oak).
- **Building count.** The counterpart has about 10 buildings in the village proper: the bank,
  the sage's house, 4-5 cottages, the agility house, the jail and the market stalls. The sewers
  are underneath. Today's 8 is close.
- **The wiki contradicts itself on Aggie's house.** The building table calls it the easternmost
  house, but Aggie's map pin (3086, 3259) is west of Ned's (3099, 3259). This sheet trusts the
  map pins.
- **Not taken.** I left out Forestry events (the forester, the Forestry shop): they are an OSRS
  feature, not RS3, but they aren't a loop. I also left out the toy store, the Slayer master's
  house and the rope and dye services. They are services, not loops, and the town agent can still
  place them as buildings.
