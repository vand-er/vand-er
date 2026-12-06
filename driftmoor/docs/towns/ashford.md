# Ashford (Varrock)

Loop sheet for #298. OSRS names appear here only; game content stays original.

Wiki paths are relative to the local copy (`../osrs-wiki-local/`). The copy has no map
coordinates, so positions marked "pin" come from the live wiki's raw wikitext for that page
(`?action=raw`: the `{{Map}}` parameters, `ObjectLocLine` and `NPCLocLine` entries, which are
OSRS x/y with y growing north), fetched 2026-12-06. A pin is the centre of a thing (a
building's middle, a group of trees) or one object's tile, not always the tile a player stands
on, so legs measured from pins are estimates. OSRS steps count a diagonal as one tile, so a
straight leg is the larger of dx and dy; walls, gates and doors add detours on top. Legs taken
straight from a wiki distance table are marked "wiki table" and are exact as far as the wiki is.

Pins used (x, y):

| Place | Pin | Page |
|---|---|---|
| Varrock Square (fountain, teleport arrival) | 3213, 3429 | `pages/wiki/Varrock_Square.md` |
| West bank (building middle; booths at x 3186, y 3436 to 3444) | 3185, 3440 | `pages/wiki/Varrock_west_bank.md`, `pages/wiki/Bank_booth.md` |
| East bank (building middle; booths at y 3419, x 3251 to 3256) | 3254, 3420 | `pages/wiki/Varrock_east_bank.md`, `pages/wiki/Bank_booth.md` |
| Anvil building (3 anvils: 3188,3421 / 3188,3424 / 3188,3426) | 3185..3195, 3420..3428 | `pages/wiki/Varrock_anvil_building.md`, `pages/wiki/Anvil.md` |
| Horvik's armour shop anvils (2) | 3228, 3434 / 3228, 3436 | `pages/wiki/Anvil.md`, `pages/wiki/Horvik.md` |
| East anvils south of the east bank (2) | 3246, 3404 / 3248, 3404 | `pages/wiki/Anvil.md` |
| South-east mine | 3287, 3365 | `pages/wiki/South-east_Varrock_mine.md` |
| South-west mine | 3177, 3370 | `pages/wiki/South-west_Varrock_mine.md` |
| West gate (guards) | about 3175, 3426 | `pages/wiki/Guard.md` |
| South gate (guards) | about 3209, 3380 | `pages/wiki/Guard.md` |
| East gate (guards) | about 3274, 3427 | `pages/wiki/Guard.md` |
| North gate, road to Edgeville and the Wilderness (guards) | about 3243, 3500 | `pages/wiki/Guard.md` |
| Palace (building middle) | 3212, 3474 | `pages/wiki/Varrock_Palace.md` |
| Palace yews (3) | 3205,3503 / 3209,3499 / 3222,3503 | `pages/wiki/Yew_tree.md` |
| Church yew | 3248, 3472 | `pages/wiki/Yew_tree.md` |
| Church | 3255, 3480 | `pages/wiki/Varrock_church.md` |
| Rune shop (Aubury, teleport to the essence mine) | 3253, 3402 | `pages/wiki/Aubury.md`, `pages/wiki/Rune_essence_mine.md` |
| Earth altar ruins | 3305, 3473 | `pages/wiki/Mysterious_ruins.md`, `pages/wiki/Earth_Altar.md` |
| Sawmill operator (Lumber Yard) | 3302, 3492 | `pages/wiki/Sawmill_operator.md`, `pages/wiki/Lumber_Yard.md` |
| Tea stall | 3269, 3410 | `pages/wiki/Tea_stall.md` |
| Rooftop course start (rough wall) / end (edge) | 3221, 3414 / 3236, 3416 | `pages/wiki/Varrock_Rooftop_Course.md` |
| Leptoc mansion (range) | 3157, 3435 | `pages/wiki/Leptoc_mansion.md`, `pages/wiki/Range.md` |
| Cooks' Guild | 3138..3149, 3444..3454 | `pages/wiki/Cooks'_Guild.md` |
| Tree patch (gardener Treznor, palace courtyard) | 3229, 3459 | `pages/wiki/Tree_patch.md`, `pages/wiki/Treznor.md` |
| Bush patch (west of the Champions' Guild) | 3182, 3358 | `pages/wiki/Bush_patch.md`, `pages/wiki/Dreven.md` |
| Champions' Guild | 3191, 3357 | `pages/wiki/Champions'_Guild.md` |
| Fountains (water) | 3238,3434 / 3190,3468 / 3190,3472 / 3207,3462 / 3217,3462 | `pages/wiki/Fountain.md` |
| Grand Exchange (outside the north-west corner) | 3165, 3490 | `pages/wiki/Grand_Exchange.md` |

## Counterpart street plan

A big walled city, roughly 100 tiles east-west (x 3175 to 3275) by 120 north-south (y 3380 to
3500), with no river inside; the nearest water is the fountains. A stone wall runs all round,
with four guarded gates: west (3175, 3426), south (3209, 3380), east (3274, 3427) and north
(3243, 3500, the road to Edgeville and the Wilderness). Two main roads cross at **Varrock
Square** (3213, 3429): the east-west road from the west gate to the east gate, and the
north-south road from the south gate up through the square to the palace gate. The square has
the large fountain and is ringed by shops (general store, clothes, staffs, fur stall). The
**palace** fills the north centre (3212, 3474) inside its own wall, its front facing south onto
two more fountains, with the courtyard tree patch and the yews in the grounds behind it. The
**west bank** sits just inside the west gate (3185, 3440), with the
**anvil building** directly south across the road; the Grand Exchange is outside the north-west
corner. The **east bank** (3254, 3420) is in the east quarter, south of the museum and the
training house, with Horvik's armour shop and its anvils to the north-west and the rune shop,
the tea stall and the chaos temple further south-east. The church is in the north-east corner.
Houses fill the blocks between, mostly facing the two main roads; the south-east is a gated
residential block. Outside the walls: the two mines and the Champions' Guild to the south, the
Lumber Yard, Jolly Boar Inn and the earth altar ruins to the north-east, the stone circle (dark wizards) and
the Digsite gate to the east, the Cooks' Guild and Leptoc mansion to the west.
Refs: `pages/wiki/Varrock.md` (Locations, Banks, Resources and utilities, Outside city walls),
`pages/wiki/Varrock_Square.md`, `pages/wiki/Varrock_Palace.md`, `pages/wiki/Guard.md` (gate
guards).

## Settled: which bank the bank-side anvils are by

**The west bank.** The anvil building is "just south of the Varrock west bank" and "houses the
closest anvil to a bank in free-to-play" (`Varrock_anvil_building.md`); the `Anvil.md`
Locations table gives it **10 tiles (3 seconds)** from the bank. The east bank's nearest anvils
are Horvik's two (31 tiles) and the two south of the bank (35 tiles), both in the same table.
Spec user story 2 ("an anvil a few tiles from Ashford's east bank") should read **west** bank.
The east-side anvils still exist and are listed below as the slower option.

## Loops

District column: which half of Ashford's two-agent split (sizing table: west and east of the
north-south road from the south gate through the square to the palace gate) owns the loop's
in-town points.

| Loop | District |
|---|---|
| Smithing: west bank to the anvil building | West |
| Smithing: east bank to the east-side anvils | East |
| Mining: south-east mine to the east bank | East |
| Mining: south-west mine to the west bank | West |
| Mining: essence via the rune shop to the east bank | East |
| Runecrafting: east bank to the earth altar | East |
| Woodcutting: palace yews to the west bank | West |
| Woodcutting: church yew to the east bank | East |
| Cooking: west bank to the Leptoc mansion range | West |
| Cooking: Cooks' Guild range and bank | West (outside the walls) |
| Construction: east bank to the sawmill | East |
| Agility: rooftop course | both (the course crosses the road; see notes) |
| Thieving: tea stall | East |
| Farming: palace tree patch, Champions' Guild bush patch | West |

### Smithing: west bank to the anvil building

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, 6 bankers; also a deposit box) | `pages/wiki/Varrock_west_bank.md` |
| B | anvil (3 in the anvil building; a hammer spawns there) | `pages/wiki/Varrock_anvil_building.md`, `pages/wiki/Anvil.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 10 | wiki table (`Anvil.md`, Locations: "Varrock anvil building, 10 (3 seconds)") |
| B to A | 10 | same |

Notes: free-to-play, no requirements beyond the bar's level. The most popular F2P Smithing spot
(`Varrock.md`, Banks: "frequently used by players training Smithing on the nearby anvil";
`Varrock_west_bank.md`). Varrock has no furnace: bars come from the Edgeville furnace (14
tiles from its bank, Edgemere's sheet) or the Grand Exchange next door (Trading Post's sheet).
So the full ore-to-item route is a three-town chain: mine, Edgeville furnace, these anvils.

### Smithing: east bank to the east-side anvils

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, 6 bankers; no deposit box) | `pages/wiki/Varrock_east_bank.md` |
| B1 | anvil (2, in Horvik's armour shop, north-west of the bank) | `pages/wiki/Anvil.md`, `pages/wiki/Horvik.md` |
| B2 | anvil (2, just south of the bank on the west side) | `pages/wiki/Anvil.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B1 | 31 | wiki table (`Anvil.md`, Locations: "Central Varrock, 31 (9.6 seconds)") |
| A to B2 | 35 | wiki table (`Anvil.md`, Locations: "Eastern Varrock, 35 (10.8 seconds)") |
| B to A | 31 / 35 | same |

Notes: free-to-play. Three times the west bank's walk, so few use it; it is the trade-off loop
(user story 5) for players already banking east. The B2 anvils are 15 tiles from the bank in a
straight line but 35 walked, so the bank's door faces away from them: keep that when building.

### Mining: south-east mine to the east bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 9 copper, 6 tin, 4 iron rocks | `pages/wiki/South-east_Varrock_mine.md` |
| B | bank (booths) via the east gate | `pages/wiki/Varrock_east_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 85 (estimate) | pins: mine 3287,3365 north along the outside of the east wall to the east gate 3274,3427 (62), gate to the bank 3254,3420 (20), plus a few tiles into the bank |
| B to A | about 85 (estimate) | same |

Notes: free-to-play; iron needs 15 Mining. The wiki route is "going north by the city wall and
taking the east entrance", walking there full and running back (`South-east_Varrock_mine.md`).
The west bank and the Grand Exchange are "only slightly further". Many players drop instead
(power-mining) — that is the other choice. A level 6 giant rat just north of the mine is
aggressive to players under combat 13 (`Copper_rocks.md`).

### Mining: south-west mine to the west bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 clay, 8 tin, 3 iron, 3 silver rocks | `pages/wiki/South-west_Varrock_mine.md` |
| B | bank (booths) via the west gate | `pages/wiki/Varrock_west_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 72 (estimate) | pins: mine 3177,3370 north outside the west wall to the west gate 3175,3426 (56), gate to the bank booths at 3186,3440 (14), plus the door |
| B to A | about 72 (estimate) | same |

Notes: free-to-play; iron 15, silver 20 Mining. Near the Champions' Guild; the wiki recommends
it for iron, clay and silver because of the west bank and the Grand Exchange
(`South-west_Varrock_mine.md`). Crowded for silver. A level 6 mugger is aggressive to combat 12
and under. Silver and clay feed Crafting elsewhere (no furnace or pottery wheel in Varrock).
Driftmoor's current Ashford mine has copper, tin, iron and coal: the counterpart has no copper
or coal here.

### Mining: rune essence via the rune shop to the east bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Varrock_east_bank.md` |
| B | shop NPC who teleports you to the essence mine (Aubury's rune shop) | `pages/wiki/Aubury.md`, `pages/wiki/Rune_essence_mine.md` |
| C | resource node: essence rocks (never deplete), portal back to B | `pages/wiki/Rune_essence_mine.md`, `pages/wiki/Rune_essence.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 33 (estimate) | pins: the shop (3253,3402) is beside the east anvils, which the `Anvil.md` table puts 35 walked from this bank; 18 tiles straight |
| B to C | teleport, then a short walk to the rocks | `Rune_essence_mine.md` |
| C to B | portal, then appear in the shop | `Rune_essence_mine.md` |
| B to A | about 33 (estimate) | same as A to B |

Notes: free-to-play after Rune Mysteries. The classic F2P essence loop; the essence then feeds
the earth (and other) altar runs. Driftmoor already has the cavern, but its only way in is from
Millbrook.

### Runecrafting: east bank to the earth altar

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Varrock_east_bank.md` |
| B | altar: mysterious ruins (earth), entered with an earth talisman or tiara | `pages/wiki/Mysterious_ruins.md`, `pages/wiki/Earth_Altar.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 70 (estimate) | pins: bank 3254,3420 out to the east gate 3274,3427 (20, plus a few tiles inside the bank), then north-east to the ruins 3305,3473 (46) |
| B to A | about 70 (estimate) | same |

Notes: free-to-play, level 9. The ruins are "north-east of Varrock, south of the sawmill"
(`Earth_Altar.md`). Inside the ruins the altar is a short walk from the portal. Combined with
the essence loop above, the east bank is the centre of the city's F2P runecrafting.

### Woodcutting: palace yews to the west bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 yew trees in the grounds behind the palace | `pages/wiki/Yew_tree.md`, `pages/wiki/Varrock_Palace.md` |
| B | bank (booths) | `pages/wiki/Varrock_west_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 65 (estimate, could be 55 to 75) | pins: yews 3205,3501 round the west side of the palace to its front 3212,3465 (about 40), then south-west down the streets to the bank 3186,3440 (26). Measure on the live map before building |
| B to A | about 65 (estimate) | same |

Notes: free-to-play, level 60. Three yews inside the palace wall, so they're less contested
than most F2P yews. Players also bank at the Grand Exchange from here; that leg belongs to the
Trading Post sheet.

### Woodcutting: church yew to the east bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 1 yew tree next to the church | `pages/wiki/Yew_tree.md`, `pages/wiki/Varrock_church.md` |
| B | bank (booths) | `pages/wiki/Varrock_east_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 55 (estimate) | pins: yew 3248,3472 to bank 3254,3420 is 52 straight, plus going round the museum block to the bank door |
| B to A | about 55 (estimate) | same |

Notes: free-to-play, level 60. One tree, so it's the backup when the palace yews are taken.
There are more yews outside the walls by the Lumber Yard (3266,3493 / 3270,3470 / 3304,3469)
and one south of the city (3253,3364) (`Yew_tree.md`); none is closer to a bank.

### Cooking: west bank to the Leptoc mansion range

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Varrock_west_bank.md` |
| B | range (in the Leptoc mansion, west of the city) | `pages/wiki/Range.md`, `pages/wiki/Leptoc_mansion.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 32 | wiki list (`Range.md`, "32 spaces - Leptoc mansion west of Varrock — there is a pair of doors that periodically shut") |
| B to A | 32 | same |

Notes: free-to-play. Raw food comes from elsewhere (bought, or fished at Barbarian Village).
The wiki also says "many ranges are found in small houses all over Varrock" (`Varrock.md`);
this is the one its range list gives a bank distance for.

### Cooking: Cooks' Guild range and bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (inside the guild; members with the hard Varrock diary or 99 Cooking) | `pages/wiki/Cooks'_Guild.md` |
| B | range (in the guild) | `pages/wiki/Cooks'_Guild.md`, `pages/wiki/Range.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 2 | wiki list (`Range.md`, "2 spaces - Cooks' Guild in Varrock") |
| B to A | 2 | same |

Notes: 32 Cooking to enter the guild; the bank needs the hard diary (members) or 99 Cooking.
The guild sits just south of the Grand Exchange, outside Varrock's walls. The wiki says the
bank is rarely used, as other spots are better. Driftmoor has no achievement diaries; if the
build keeps this, the gate needs an OSRS-style requirement (see gaps). Coordinate with the
Trading Post sheet (#302), which may claim the guild.

### Construction: east bank to the sawmill

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Varrock_east_bank.md` |
| B | shop NPC: the sawmill operator turns logs into planks for a fee | `pages/wiki/Sawmill_operator.md`, `pages/wiki/Sawmill.md`, `pages/wiki/Lumber_Yard.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 90 (estimate) | pins: bank 3254,3420 to the east gate 3274,3427 (20, plus the bank door), then north to the operator 3302,3492 (65) |
| B to A | about 90 (estimate) | same |

Notes: members. Logs in, planks out; the operator also runs a building supplies shop. The
Lumber Yard is outside the north-east wall by the Jolly Boar Inn. Players often use teleports
instead of walking; the walk is the honest loop.

### Agility: rooftop course

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: rough wall (start), east side of the general store | `pages/wiki/Varrock_Rooftop_Course.md` |
| B | station: edge (end), the house south of the archery shop | `pages/wiki/Varrock_Rooftop_Course.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | the course itself (rooftops) | 9 obstacles over the south of the city, x 3193 to 3240, y 3397 to 3420 (obstacle pins) |
| B to A | about 15 (estimate) | pins: edge 3236,3416 to rough wall 3221,3414 |

Notes: level 30 Agility; 270 XP a lap; two obstacles can fail and hit for a few HP; marks of
grace appear on the roofs. The course loops west over the south-west roofs and back east, so it
crosses the north-south road both ways: the two district agents should build it together, or
the west agent builds the whole course.

### Thieving: tea stall

| Point | Station or source | Wiki page |
|---|---|---|
| A | stall (tea stall, Ye olde Tea Shoppe) | `pages/wiki/Tea_stall.md`, `pages/wiki/Stall.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| none | 0 | steal, drop or drink the tea, repeat; no bank leg |

Notes: members, level 5 Thieving, 16 XP. The east bank is about 20 tiles away (pins 3269,3410
to 3254,3420, estimate) if someone banks the tea, but nobody does. Varrock has no other
stealable stall: Baraek's fur stall in the square is a shop, not a thieving stall (the
thieving fur stall is Ardougne's, `Fur_stall.md`).

### Farming: palace tree patch and Champions' Guild bush patch

| Point | Station or source | Wiki page |
|---|---|---|
| A | Varrock Square (teleport arrival) | `pages/wiki/Varrock_Square.md`, `pages/wiki/Varrock_Teleport.md` |
| B | farming patch: tree patch in the palace courtyard (gardener Treznor) | `pages/wiki/Tree_patch.md`, `pages/wiki/Treznor.md` |
| C | bank (booths, west) | `pages/wiki/Varrock_west_bank.md` |
| D | farming patch: bush patch west of the Champions' Guild (gardener Dreven) | `pages/wiki/Bush_patch.md`, `pages/wiki/Dreven.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 35 (estimate) | pins: square 3213,3429 to Treznor 3229,3459 (30), plus the palace gate |
| C to D | about 82 (estimate) | pins: bank 3186,3440 to the west gate 3175,3426 (14), then south to the patch 3182,3358 (68) |

Notes: members. Not a bank loop: a patch run, where the player plants, leaves and comes back.
Seeds and saplings come from elsewhere. Players reach the bush patch by a combat-bracelet
teleport to the Champions' Guild; the walk is the alternative.

### Not loops here

- **Fishing**: none in the city; the nearest spots are at Barbarian Village (Edgemere's sheet).
- **Firemaking**: F2P players burn logs by the Grand Exchange (Trading Post's sheet).
- **Crafting**: no furnace, spinning wheel or pottery wheel inside Varrock. Clay can be softened
  at the fountains (`Fountain.md`, `Soft_clay.md`) but nobody trains there.
- **Prayer**: three altars (palace, church, the chaos altar in the Zamorakian chapel) restore
  prayer; no bones source nearby makes a loop.
- **Combat**: guards (level 21-22) at the gates and dark wizards at the stone circle outside the walls
  are common training spots but not skilling loops.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `types.rs` ItemId and
Skill, `stalls.rs`, `creatures.rs`, `essence_mine.rs`, `rules/construction.rs`,
`rules/farming.rs`, `worldgen/regions/misthalin.rs`). Driftmoor already has: bank booths, anvil,
furnace, cooking range, copper/tin/iron/coal rocks, oak and willow trees, fountains, the
essence cavern (`EssenceRock`, `EssencePortal`), earth runes as an item, planks, hammers,
giant rats, muggers, guards and dark wizards.

- **Earth altar** (ruins plus the altar inside): only the air runebinding altar exists. Needed
  for the earth rune loop.
- **Essence teleport from Ashford**: the cavern's only way in is Magus Hollis in Millbrook. The
  essence loop needs a second NPC (in Ashford's rune shop) who sends you to the same cavern, and
  the portal must send you back to whoever sent you.
- **Yew trees and yew logs**: none exist. Needed for both yew loops (shared with Edgemere).
- **Clay rocks, silver rocks, clay, soft clay, silver ore**: none. Needed for the south-west
  mine's real rock mix.
- **Rooftop agility course** (rough wall, clothes line, gaps, wall, edge; fail damage; marks of
  grace): Driftmoor has a log balance and shortcuts only. Needed for the agility loop; shared
  with every rooftop town (Fenwick, Ardenmoor, Seer's Rest, Hollowmere, Dunerest...).
- **Tea stall**: `stalls.rs` lets you steal only from the silk stall. Needed for the tea stall
  loop: a stealable stall with tea, level 5.
- **Sawmill operator** (logs to planks for a fee): planks exist only as a shop item and spawns.
  Needed for the construction loop.
- **Tree and bush patches**, tree seeds and saplings, bush seeds: only herb patches exist
  (`FarmingHerbPatch`). Needed for the farming loop.
- **Guild entry gate by skill level** (Cooks' Guild, 32 Cooking) and a gated bank inside: no
  guild doors or diaries exist. Needed only if the Cooks' Guild loop is built.
- **Doors that shut on their own**: the Leptoc range route has doors that "periodically shut".
  Same one-off as Edgemere's stove; build once or skip.
- **Bank deposit box**: none exists; the west bank has one. Minor.

## Bot chatter

Lines bots say near the loop, in the voice of `driftmoor/docs/bot-chatter.md`. In-game names
only (Ashford, the Trading Post, Edgemere, Champions' Hall), never the OSRS ones.

**Anvils (west bank)**
- "anvils are right across from the west bank"
- "forgot my hammer lol"
- "theres a hammer on the floor in there"
- "anyone selling iron bars"
- "east bank anvils are way further dont bother"

**Anvils (east bank)**
- "armour shop has anvils too"
- "west bank is closer for smithing tbh"

**South-east mine**
- "4 iron rocks and 6 people on them"
- "east gate then straight up, bank's right there"
- "just drop it if you want xp"
- "walk there, run back"
- "rat got me on the way lol"

**South-west mine**
- "silver's always taken here"
- "west gate is quicker from this mine"
- "watch the mugger if you're low lvl"

**Essence**
- "rune shop guy teleports you to the ess"
- "portal back puts you in the shop"
- "ess then bank east, repeat"

**Earth runes**
- "ruins are past the east gate, up north east"
- "forgot the talisman lol"
- "earth runes sell ok"

**Yews**
- "3 yews behind the palace"
- "one yew by the church if those are taken"
- "60 wc for these"
- "ty for leaving one"

**Cooking**
- "range in the big house west of the gate"
- "door shut on me again"
- "burnt half of them lol"

**Sawmill**
- "sawmill's out the east gate up north"
- "bring coins for the planks"

**Rooftops**
- "rough wall by the general store"
- "fell off the washing line lol"
- "mark on the roof, grab it"

**Tea stall**
- "tea stall's by the east bank"
- "just drop the tea"

**Farming**
- "tree patch is in the palace yard"
- "bush patch is by champions hall"
- "pay the gardener to watch it"

## Sizing table notes (for the owner)

- **Banks**: 2 (west, east) in both; correct. The west bank also has a deposit box.
- **Bank-side anvils**: settled above: by the **west** bank (10 tiles), not the east (31/35).
  The sizing row already says "anvils by the west bank"; spec user story 2 says east and should
  be corrected.
- **Loops**: the table guesses ~6. The counterpart has 14 (listed above, with their district),
  plus the "not loops" list. Several are members-only (sawmill, tea stall, farming, Cooks'
  Guild bank). The "palace trees" are yews: three behind the palace, one by the church.
- **Tea stall**: the table lists it; OSRS's tea stall is members-only.
- **Driftmoor extras that the counterpart lacks**: Ashford's square has a stealable silk stall
  (`world.rs`, "Ashford Square Silk Stall"); the counterpart's square has no thieving stall (the
  silk stall is Ardougne's). Its south-west mine has copper and coal, which the counterpart's
  doesn't. The owner decides whether either stays.
- **Districts**: the split works; the rooftop course crosses the road and needs one owner (see
  its notes). The Cooks' Guild and the Leptoc range are outside the west wall, so they go West.
- **Footprint**: at OSRS scale the walled city alone is about 100 by 120 tiles (x 3175 to 3275,
  y 3380 to 3500), before the mines (to y 3360) and the Lumber Yard and earth altar (to x 3305).
  Today's built area (77 x 99) is smaller, as ADR 3 expects.
