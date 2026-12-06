# Sandport (Al Kharid)

Loop sheet for #319. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). The copy drops the map
widgets, so every coordinate below comes from the live wiki's map data for that page (the
`Map`, `ObjectLocLine` and `LocLine` templates in the page source on oldschool.runescape.wiki),
fetched 2026-12-06. Coordinates are OSRS world tiles.

## Counterpart street plan

- **Open desert city, no ring wall.** The only built barrier is the border fence on the west,
  between the city and the Lumbridge cow field, with the toll gate in its north-west stretch
  (3268, 3227; 10 coins, free after the prince quest). North, east and south open onto sand:
  the mine and the road to Varrock to the north, the duel arena hill north-east, the Shantay
  Pass south (3304, 3123). The river mouth and its shore are south-west of the bank.
  (`Al_Kharid.md`, `Gate_(Al_Kharid).md`, `Shantay_Pass.md`) The town agent should check the
  wall question on the live map before building; the wiki text names no city wall.
- **Bank in the south-west, palace beside it.** The bank (hall about 8 x 13, centred 3269, 3167)
  has its 5 booths along the west wall (3268, 3164-3169). The palace, "the southernmost and
  largest building" (centred 3293, 3170), is immediately east of it. (`Al_Kharid_bank.md`,
  `Al_Kharid_Palace.md`, `Bank_booth.md`)
- **The work street runs north from the bank.** Karim's kitchen with the range is directly north
  of the bank (3274, 3181); the workshop with the furnace is north of that (3273, 3187); Ellis
  the tanner's building is north of the furnace (centred 3274, 3192), and its north wall is the
  start of the rooftop course (3273, 3195). Players run this street all day.
  (`Al_Kharid.md` Buildings, `Furnace.md`, `Ellis.md`)
- **Shops round an open middle.** North of the palace: Zeke's scimitars (3288, 3190), the silk
  trader (3298, 3202) and Osman outside the palace (3286, 3180). East: the general store (3315,
  3182) with Louie's legs south of it (3316, 3175) and Ranael's skirts. North-east: Dommik's
  crafting shop (3321, 3194), the cactus patch beside it (3316, 3203), the gem trader near the
  gate (3287, 3212). Buildings are flat-roofed sandstone and tents; the rooftop course runs over
  them from the tannery east to a roof by the scimitar shop, then south-east to the palace.
- **Shore south of the bank.** Two net/bait fishing spots (3267, 3148 and 3275, 3140) and the
  ferry pier (3269, 3141) sit just south of the bank.

Driftmoor's Sandport today has this the other way round: the palace is north of the bank and the
whole town is walled. The rebuild should put the palace east of the bank as the southern edge and
run the range, furnace and tanner north from the bank.

## Loops

Unless a row says otherwise, a leg starts on the tile in front of the middle booth (3269, 3166)
and counts OSRS steps (a diagonal is one). The bank's door isn't in any wiki data. Two legs are
wiki numbers: bank to range **22** (`Range.md`, "Range distances from a nearby bank") and bank to
furnace **30** (`Furnace.md`, Locations table). Straight lines are 14 and 20, so the walk adds
about 8-10 steps of doorways and corners; the other legs below add the same and are **estimates**
good to about 4 tiles. A town agent should place the bank, kitchen and workshop doors so the two
wiki legs hold, then re-measure the rest.

Suggested named anchors for #285 are given as `"Sandport ..."`.

### Cooking: bank to the range

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport bank"` | bank (booths, 5 tellers; also a deposit box) | `Al_Kharid_bank.md` |
| B `"Sandport kitchen range"` | station: range in the kebab seller's kitchen, directly north of the bank (about 3273, 3180) | `Range.md`, `Karim.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 22 | wiki table (`Range.md`: "22 spaces - Al Kharid - Range north of bank") |

Notes: Free-to-play, any level. The wiki calls it the second-closest range to a bank in
free-to-play and the closest outside PvP worlds, with "no doors or anything that could block you"
(`Free-to-play_Cooking_training.md`). Players lose run energy here at low Agility, so the leg
length matters. Withdraw 28 raw fish, cook, bank.

### Smithing (smelting): bank to the furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport bank"` | bank | `Al_Kharid_bank.md` |
| B `"Sandport furnace"` | station: furnace in the workshop north of the bank, 3273, 3187 | `Furnace.md` (Locations) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 30 | wiki table (`Furnace.md`: "30 (9 seconds) ... Located directly north of the bank") |

Notes: Free-to-play. Second closest furnace to a bank in free-to-play after Edgeville's. Bronze
(1), iron (15), silver (20), steel (30, 2 coal), gold (40) bars. There is **no anvil in the
city**: the nearest is on the plateau east of town, 150 tiles from this bank (`Anvil.md`:
"150 (45 seconds): Al Kharid bank"). Players smelt here and smith elsewhere.

### Crafting: gold and silver jewellery at the furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport bank"` | bank (gold/silver bars or ore, moulds) | `Al_Kharid_bank.md` |
| B `"Sandport furnace"` | station: furnace | `Furnace.md` |
| C `"Sandport crafting shop"` | shop: moulds, chisels, needles, thread (Dommik), 3321, 3194 | `Dommik's_Crafting_Store..md`, `Al_Kharid.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 30 | wiki table, as smelting |
| A to C | about 55 | coordinates: booth to the shop door across the open middle (estimate) |

Notes: Crafting 5 (gold ring) upward; silver holy symbols at 16, tiaras at 23. The wiki calls the
bank-to-furnace run "a decent location ... for crafting silver and gold"
(`Free-to-play_Crafting_training.md`). The shop is a one-off trip for moulds, not part of each
lap.

### Mining: the mine north of the city, bank or drop

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport mine"` | resource node: copper 3, tin 1, iron 9, silver 5, coal 3, gold 2, mithril 2, adamant 2 (pit centred 3298, 3293; southern rocks about 3300, 3280) | `Al_Kharid_mine.md` (Rocks) |
| B `"Sandport bank"` | bank | `Al_Kharid_bank.md` |
| C `"Sandport furnace"` | station: furnace (smelt on the way) | `Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (south rocks) | about 120 | coordinates: 3300, 3280 down through the city to the booth; 113 north-south, plus the corners (estimate) |
| A to B (middle of the pit) | about 130 | coordinates (estimate) |
| A to C | about 95 | coordinates: south rocks to the workshop (estimate) |
| C to B | 30 | wiki table |
| A to A (power mining) | 0 | `Free-to-play_Mining_training.md`: the only free-to-play tile with three iron rocks around it |

Notes: Mining 1-70. Nine level 14 scorpions, aggressive to combat 28 and below. Most players drop
iron (the three-rock tile) and only walk the long leg with gold, mithril and adamant, or with
ore for the furnace. Members get a level 38 climbing shortcut on the north side. This is the
"walk further" loop: long legs are the point, the player chooses.

### Crafting: hides to the tanner

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport bank"` | bank (hides and coins) | `Al_Kharid_bank.md` |
| B `"Sandport tanner"` | shop/NPC: the tanner, in the building north of the furnace (3274, 3192) | `Tanner.md`, `Ellis.md` |
| C | monster drop: cowhides from the cow field just west of the border fence (field 3253-3266, 3255-3299) | `Al_Kharid.md` (Transportation: cow field "just beyond the western gate") |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 38 | coordinates: the furnace leg (30) plus about 8 to the tannery door (estimate) |
| C to B | about 75 | coordinates: middle of the cow field to the toll gate (about 37), gate to the tannery (about 36) (estimate) |

Notes: Free-to-play. Soft leather 1 coin, hard leather 3 coins, dragonhides in members. Two ways
to run it: buy or bank hides and tan at the booth-to-tanner distance ("Ellis is near a bank",
`Tanner.md`), or kill cows next door and tan on the way back. The cow field is Millbrook's to
build; Sandport only needs the tanner and the gate.

### Fishing (and Cooking): shore spots to the bank or the range

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport shore spots"` | resource node: 2 net/bait spots (shrimps, anchovies; sardine, herring with rod and bait), 3267, 3148 and 3275, 3140 | `Fishing_spot_(small_net,_bait).md` (Locations) |
| B `"Sandport bank"` | bank | `Al_Kharid_bank.md` |
| C `"Sandport kitchen range"` | station: range | `Range.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (north spot) | about 25 | coordinates: land tile beside 3267, 3148 to the booth; 21 with a door on the bank's east wall, about 33 with one on the north (estimate) |
| A to B (south spot) | about 33 | coordinates (estimate) |
| A to C | about 35 | coordinates: north spot to the kitchen, past the bank (estimate) |
| C to B | 22 | wiki table |

Notes: Free-to-play, no level for shrimps. The wiki sends players who want to bank their fish
here, "due to its proximity to a bank", and warns of a level 14 scorpion that wanders near the
southern spot (3292, 3142) (`Free-to-play_Fishing_training.md`, `Scorpion.md`). Fish, bank or
cook at the range, repeat.

### Agility: the rooftop course

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport roof wall"` | station: rough wall on the north side of the tannery, 3273, 3195 (start) | `Rough_wall_(Al_Kharid_Rooftop_Course).md` |
| B `"Sandport roof end"` | station: last gap at 3300, 3193; the player drops to the ground east of the scimitar shop (about 3299, 3194) | `Gap_(Al_Kharid_Rooftop_Course).md`, `Al_Kharid_Rooftop_Course.md` |
| C `"Sandport bank"` | bank | `Al_Kharid_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (the course) | 8 obstacles, 216 XP, 64.2 s lap | `Al_Kharid_Rooftop_Course.md` |
| B to A (end of lap back to start) | about 27 | coordinates: 3299, 3194 west to 3273, 3196 (estimate) |
| C to A | about 40 | coordinates: past the furnace and round the tannery (estimate) |

Notes: Agility 20 (members). Obstacles in order: rough wall, tightrope, cable swing, zip line,
tropical tree swing (3318, 3166, over by the general store), roof beams, tightrope, gap. The
tightrope and zip line can fail for 1-5 damage. The wiki warns run energy runs out here without
stamina potions. Rooftops along the work street, round the palace's east side and back by the
scimitar shop must line up.

### Runebinding (Runecraft): bank to the fire altar

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport bank"` | bank (essence) | `Al_Kharid_bank.md` |
| B `"Sandport fire ruins"` | station: ruins of the fire altar north of the city, west of the arena, 3312, 3254 | `Fire_Altar.md` |
| C (alternative) | bank chest in the duel arena north-east of the altar | `Emir's_Arena.md`, `Free-to-play_Runecraft_training.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 92 | coordinates: 87 north and 43 east, plus corners round the city's north edge (estimate) |
| C to B | about 95 | wiki text: the arena bank "may seem closer ... but ... can be around 1 second slower" (`Free-to-play_Runecraft_training.md`); 1 s is about 3 run tiles (estimate) |

Notes: Runecraft 14, 7 XP per essence. Free-to-play players bank at the city bank; members
teleport with a duelling ring to the arena and walk. Essence comes from the essence mine
(Ashford's loop), so this is the second half of a cross-town loop.

### Thieving (and combat): the palace warriors

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport bank"` | bank (food) | `Al_Kharid_bank.md` |
| B `"Sandport palace guards"` | monster drop: 9 level 9 warriors in the palace (spawns 3282-3295, 3168-3176); pickpocket at Thieving 25 (members), or fight them | `Al_Kharid_warrior.md` (Locations, drops) |
| C `"Sandport kebab seller"` | shop: kebabs for 1 coin, in the kitchen north of the bank | `Karim.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 22 | coordinates: booth to the palace door and the nearest warrior at 3282, 3176 (estimate) |
| A to C | 22 | as the range leg (same kitchen) |

Notes: The classic free-to-play melee spot: warriors have high HP and low defence, and when one
is attacked the others join in. Members pickpocket them for coins and get stunned; trapping one
behind furniture is the known trick. Bones always drop. Kebabs are the cheap food on the way.

### Farming: the cactus patch (members)

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Sandport bank"` | bank (seeds) | `Al_Kharid_bank.md` |
| B `"Sandport cactus patch"` | farming patch: cactus patch with a gardener, 3316, 3203 | `Special_patches.md`, `Ayesha.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 50 | coordinates: 47 east and 37 north across the open middle (estimate) |

Notes: Cactus seeds at Farming 55 (9 hours to grow), potato cactus at 64. A patch is a stop on a
farm run, not a repeated lap, so the leg matters less than having the patch in the
north-east corner by the crafting shop. The gardener protects it for a payment of produce.

### Thieving: the sorceress's garden (members, minigame)

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: the sorceress's house by the pass, entrance to the garden | `Sorceress's_Garden.md`, `Al_Kharid.md` (Skill training areas) |
| B | NPC: the palace spymaster outside the palace (3286, 3180), who trades the garden's juice for Thieving XP | `Osman.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | not measured | the garden is its own instance; out of scope for the town build |

Notes: Listed so nothing is left out. It is a minigame, not a street loop; #335 decides whether
it is built.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `types.rs` ItemId,
`rules/smithing.rs`, `rules/crafting.rs`, `creatures.rs`, `combat.rs`,
`worldgen/regions/desert/sandport.rs`). Driftmoor already has: bank booths, cooking range,
furnace (bronze, iron, steel), net fishing spots for shrimps and anchovies, copper/tin/iron/coal
rocks, scorpions (level 14, aggressive), a tanner NPC and tanning (`rules/crafting.rs`,
`NpcKind::Tanner`, placed only in Ashford), cowhides and leather, needle and thread, kebabs, the
toll gate, rune essence and Runebinding with one air altar, the agility log balance.

- **Gold and silver**: no gold or silver rocks, ore, bars, moulds or jewellery (crafting loop,
  mining loop). Shared with Edgemere and Rimwick; build once.
- **Higher ore rocks and bars**: no mithril or adamant rocks or bars under Driftmoor's own metal
  names (the scimitars exist as shop items only). Mining loop.
- **Crafting shop with moulds**: nothing sells moulds or chisels (jewellery loop).
- **Fire altar**: only the air altar exists. A fire runebinding altar with its ruins north of
  town (runebinding loop). The arena bank chest is the arena's, not Sandport's.
- **Rooftop agility course and marks of grace**: shared gap (agility loop).
- **Pickpocketing**: no pickpocket action (palace guard loop). Also no "the others join in"
  aggression when one guard is attacked; a one-off mechanic this town could add, or skip.
- **Bait fishing**: no rod, bait, sardine or herring; the spots need both options (fishing
  loop). Shared gap.
- **Cactus patch**: no cactus or potato cactus seeds, no cactus patch, no gardener protection
  (farming loop). Only `FarmingHerbPatch` exists.
- **Hard leather and dragonhide tanning**: only soft leather from cowhides (tanner loop; minor).
- **Bank deposit box**: none in Driftmoor (minor; shared with other towns).
- **Not gaps, just placement**: Sandport has no tanner and no fishing spots today; both
  exist as kinds. The cow field belongs to Millbrook's sheet.
- **Out of scope for the town**: the garden minigame and the ferry to the storm-fishing
  minigame; #335 or the owner decides.

## Bot chatter

Lines use Driftmoor names only.

**Range by the bank**
- "range is right north of the bank"
- "no doors on the way, nice"
- "burnt like 6 lol"
- "out of run already" / "walk it, its close"

**Furnace**
- "furnace is just up from the bank"
- "anyone got coal" / "mine up north has some"
- "no anvil in town tbh, smelt here smith somewhere else"

**Jewellery**
- "bars to the furnace, rings back to the bank"
- "forgot my mould lol"
- "moulds at the craft shop east side"

**Mine**
- "scorpions aggro if ur low"
- "theres a spot with 3 iron round it"
- "just dropping iron, banking is miles"
- "got hit by a scorpion lol"

**Tanner**
- "tanner's north of the furnace"
- "cows are just past the gate"
- "1 coin a hide, cheap"

**Shore fishing**
- "spots south of the bank"
- "scorpion wanders by the bottom spot"
- "fish here, cook at the range, bank"

**Rooftops**
- "start's on the tanner's wall"
- "fell off the zip line lol"
- "bring energy, this one drains"

**Fire altar**
- "altar's up north past the mine road"
- "bank in town is faster than the arena one"

**Palace guards**
- "guards in the palace hit low"
- "hit one and they all come"
- "kebabs are 1 coin, just eat those"
- "stunned again lol"

**Cactus patch**
- "patch is east by the craft shop"
- "pay the gardener, worth it"

## Notes for the owner

- **Sizing table correction.** The Sandport row says "~5" loops. This sheet lists 11: range,
  furnace, jewellery, mine, tanner, shore fishing, rooftops, fire altar, palace guards, cactus
  patch, and the garden minigame (context only). One agent is still enough.
- **Banks.** The city has one bank (1 is right). The Shantay Pass just south also counts as a
  bank on the wiki (a bank chest via Shantay, members only, plus a free deposit box;
  `Shantay_Pass.md`). That belongs to Driftmoor's pass outpost, not to Sandport; the owner
  decides whether the outpost gets a chest.
- **Extras Driftmoor has that the counterpart doesn't**: an anvil in the smithy (the counterpart
  has none in town; the nearest is 150 tiles away), a second furnace, a range in the palace and
  one in a house, a stealable silk stall (the counterpart's silk stall is decoration and the
  trader sells silk), a healer shop and a full town wall. The owner decides whether the anvil
  stays; removing it makes Sandport a smelt-only town like its counterpart.
- **Layout flip.** Today the palace is north of the bank. In the counterpart it is the
  southernmost building, east of the bank, and the range, furnace and tanner run north from the
  bank in that order.
- **Built area.** Counterpart from the border fence (x 3267) to the crafting shop (x 3324) and
  from the shore (y 3140) to the gem trader (y 3212): about 60 x 75 for the city, close to
  today's 69 x 75. The mine (about 115 tiles north) and the fire altar sit outside it.
