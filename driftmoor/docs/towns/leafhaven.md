# Leafhaven (Lletya)

Loop sheet for #332. OSRS names appear here only; game content stays original.

**Lletya is a small hidden elf village with one bank and a lot packed round it.** It has a
fruit tree patch with a gardener and a tool leprechaun a few steps from the bank, a small flax
patch just south of the bank, a spinning wheel and three sheep in the entrance building, a range
upstairs in the food store, a prayer altar upstairs, elves to pickpocket and elf warriors and
archers to kill. Outside, in the forest to the west, are three magic trees and a mine with four
adamantite and two runite rocks. The forest paths have traps, dire wolves and grizzly bears.
Players reach the village by teleport crystal, which lands under the entrance arch. Every loop is
members-only and needs Mourning's End Part I started (`pages/wiki/Lletya.md`).

Coordinates below are OSRS world coordinates from the live wiki's map data (`?action=raw` of
each page's `{{Map}}`, `LocLine` and `ObjectLocLine`). The local copy drops map widgets.
Distances from coordinates are OSRS steps on open ground: a diagonal counts as one tile, so a
leg is `max(|dx|, |dy|)`, the same Chebyshev measure the wiki's `Closest...` page uses. Where a
wall, a ladder or the forest makes the real walk longer, the walked figure is marked as an
estimate.

Key points (live wiki map data, plane 0 unless noted):

| Point | Coordinates | Source page |
|---|---|---|
| Teleport crystal arrival (under the entrance arch) | 2328, 3170 | `Teleport_crystal` (TeleportLocationLine) |
| Village centre (map label) | 2338, 3171 | `Lletya` |
| Well, main area | 2338, 3172 | `Well` |
| Bank (map centre) / bankers | 2352, 3162 / 2353, 3164 | `Lletya_bank`, `Banker_(Lletya)` |
| Fruit tree patch, gardener Liliwen | 2347, 3162 | `Fruit_tree_patch/Patches`, `Liliwen` |
| Tool leprechaun | 2346, 3164 | `Tool_Leprechaun` |
| Flax, 10 plants | 2354–2357, 3151–3154 | `Flax` |
| Spinning wheel (seamstress' shop) | 2323, 3180 | `Spinning_wheel` |
| Seamstress Oronwen / shop outline | 2326, 3178 / x 2322–2330, y 3174–3182 | `Oronwen`, `Lletya_Seamstress` |
| Archery shop outline (Dalldav 2326, 3166) | x 2322–2330, y 3162–3170 | `Lletya_Archery_Shop`, `Dalldav` |
| Sheep, 3 | 2319, 3191 / 2325, 3190 / 2322, 3192 | `Sheep` |
| General store (Eudav) | 2335, 3183 | `Lletya_General_Store`, `Eudav` |
| Food store with the range (Gethin), upper floor | 2341, 3158, plane 1 | `Lletya_Food_Store`, `Gethin` |
| Arianwyn (main hall) | 2353, 3172 | `Arianwyn` |
| Pickpocketable elves: Goreu, Mawrth, Arvel; Kelyn upstairs | 2336, 3161 / 2330, 3167 / 2334, 3175 / 2348, 3172 plane 1 | `Goreu`, `Mawrth`, `Arvel`, `Kelyn` |
| Elf warriors (108), 2 | 2329, 3173 / 2345, 3175 | `Elf_Warrior` |
| Elf archers (90), 1 down, 1 upstairs | 2329, 3170 / 2336, 3167 plane 1 | `Elf_Archer` |
| Magic trees, 3, west of the village | 2284, 3137 / 2285, 3143 / 2286, 3138 | `Magic_tree` |
| Isafdar mine: adamantite x4, runite x2 | 2277–2280, 3156–3161 | `Adamantite_rocks`, `Runite_rocks` |
| Dire wolves (88), 2, outside the village | 2294, 3185 / 2296, 3187 | `Dire_Wolf` |
| Grizzly bear (42) and 2 cubs, by the mine | 2293, 3156 / 2291, 3156 / 2292, 3153 | `Grizzly_bear`, `Grizzly_bear_cub` |

Not on the map data, so placed by wiki text:

- **Prayer altar**: upper floor, "in the house where Arianwyn is located"
  (`pages/wiki/Elf_Warrior.md`), in eastern Lletya (`pages/wiki/Lletya_shrine.md`). Estimate:
  about 2350, 3172, plane 1, above the main hall.
- **Ladder to the upper floor**: "located north of the bank" (`pages/wiki/Elf_Warrior.md`).
  Estimate: about 2352, 3166.
- **Range**: in the food store upstairs (`pages/wiki/Lletya.md`, Main building). The `Range`
  page's Tirannwn version has no map; taken as Gethin's tile, give or take 2.

## Counterpart street plan

- **Hidden in the forest, no walls, no gate.** Lletya sits in the south-east of Tirannwn, at the
  south-east edge of the Isafdar forest (`pages/wiki/Tirannwn.md`, `pages/wiki/Isafdar.md`: "In
  the south-east of Isafdar is the secret entrance leading to Lletya"). The forest is the town
  edge. The approach paths have tripwires, leaf pits and stick traps, dire wolves and grizzly
  bears (`pages/wiki/Isafdar_mine.md`, `pages/wiki/Isafdar.md`).
- **One way in, from the west, under an arch.** "There are only two 'buildings' in Lletya,
  connected on the upper level but separated on the ground" (`pages/wiki/Lletya.md`). The
  **entrance building** spans the west side: the archery shop south of the arch (x 2322–2330,
  y 3162–3170), the seamstress with the spinning wheel north of it (y 3174–3182), and the three
  sheep in a pen behind her shop to the north-west (y 3190–3192). The teleport crystal lands
  under the arch (2328, 3170).
- **The main area** is the open ground east of the arch: a **well** in the middle (2338, 3172),
  benches, fences and pillars (`Elf_Warrior.md`, Slayer strategy), and the **fruit tree patch**
  at its south-east corner, at the bank's door. This is the square.
- **The main building** holds the east and south side: the **bank** in the south (2352, 3162),
  the main hall with Arianwyn to its north (2353, 3172), and the **general store** (2335, 3183)
  on the north side. The ground floor of the Lletya page calls this the "first floor"; the
  monster pages use UK numbering, so "1st floor" there is the upper floor.
- **The upper level** joins both buildings: the **food store with the range** in the south
  (2341, 3158) and the **altar** in the east (estimate 2350, 3172). One ladder north of the bank.
- **Outside, south of the bank:** a small **flax** patch, 10 plants (2354–2357, 3151–3154).
- **Outside, west** (about 45–70 tiles through the forest): three **magic trees** and the
  **Isafdar mine**, with a grizzly bear and cubs between them; two dire wolves on the path
  north-west of the arch.
- The whole village spans about x 2319–2358, y 3150–3193: roughly **40 by 43 tiles**, sheep pen
  to flax patch.
- For Leafhaven: forest as the edge, one arched way in from the west through a gate building with
  two shops, a small square with a well and the farming patch in front of the bank, a bigger
  building east and south for the bank, hall and store, an upper level linking the two with the
  kitchen and the shrine, and a flax plot behind the bank.

## Loops

### Farming: the fruit tree patch by the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | transport: teleport crystal arrival under the arch | `pages/wiki/Teleport_crystal.md` |
| B | farming patch: fruit tree patch, gardener Liliwen (protects the tree for a payment) | `pages/wiki/Fruit_tree_patch.md`, `pages/wiki/Liliwen.md` |
| C | tool leprechaun (stores tools, notes produce) | `pages/wiki/Tool_Leprechaun.md` |
| D | bank (booths) | `pages/wiki/Lletya_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 15–19 | wiki table (`Closest....md`, Teleport: "Lletya Fruit tree patch / Teleport crystal / 15–19 tiles"); coordinates give 19 (2328, 3170 to 2347, 3162) |
| B to C | 2 | coordinates: patch (2347, 3162) to leprechaun (2346, 3164) |
| B to D | 5 straight; about 8 walked | coordinates: patch to bank (2352, 3162); walked figure is an estimate for going round the bank's wall to its door |

Notes: members; Farming 27 for the lowest fruit tree (apple). One stop on the daily fruit tree
run (`pages/wiki/Farming_runs.md`: "Teleport to Lletya with a teleport crystal and run
south-east"). The bank beside the patch is why it is the favourite run start: bank, take
saplings and payment, plant, pay Liliwen. The wiki notes the path from the patch to the bankers
was fixed in 2015 (`Lletya.md`, Changes), so players do walk B to D.

### Crafting: flax to the bank, spinning wheel

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: flax, 10 plants south of the bank | `pages/wiki/Flax.md` ("The next closest [flax to a bank] is in Lletya") |
| B | bank (booths) | `pages/wiki/Lletya_bank.md` |
| C | station: spinning wheel in the seamstress' shop | `pages/wiki/Spinning_wheel.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 9–12 straight; about 12–15 walked | coordinates: flax (2354, 3154 nearest, 2356, 3151 farthest) to bank (2352, 3162); walked figure is an estimate for going round the main building to the bank's door |
| plant to plant | 1–3 | coordinates: the 10 plants fill a 4 by 4 block |
| B to C | 29 straight; about 32 walked | coordinates: bank to wheel (2323, 3180); walked figure is an estimate (out across the square, through the arch, into the shop) |
| C to A | 31–34 straight; about 38 walked | coordinates: wheel to flax; estimate for the walk round the main building |

Notes: members. Flax gives Crafting nothing until spun: bow string is 15 XP at Crafting 10
(`Flax.md`, Spinning). Players pick flax and bank (A–B–A, about 25 a trip), then spin a bank's
worth at the wheel (B–C–B, about 64). With only 10 plants (they deplete and respawn) it is a slow
spot; Prifddinas and Seers' are better, so it is a "nice that it's here" loop.

### Crafting: wool from the sheep to the spinning wheel

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster/source: 3 sheep behind the seamstress' shop, sheared with shears | `pages/wiki/Sheep.md` |
| B | station: spinning wheel | `pages/wiki/Spinning_wheel.md` |
| C | shop: general store sells shears; seamstress sells balls of wool, thread, needles, dyes | `pages/wiki/Lletya_General_Store.md`, `pages/wiki/Lletya_Seamstress.md` |
| D | bank (booths) | `pages/wiki/Lletya_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 10–12 | coordinates: sheep (2319–2325, 3190–3192) to wheel (2323, 3180); the pen is behind the shop, so a short way round (estimate) |
| B to D | 29 straight; about 32 walked | as in the flax loop |
| general store to A | 13–16 | coordinates: Eudav (2335, 3183) to the sheep |

Notes: members. Ball of wool is 2.5 Crafting XP. Three sheep is too few to train on; this is the
way to make a few balls for a quest. Listed for completeness.

### Woodcutting: magic trees west of the village

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 magic trees in the forest west of the village | `pages/wiki/Magic_tree.md` (Locations: "West of Lletya", 3) |
| B | bank (booths) | `pages/wiki/Lletya_bank.md` |
| C | transport: teleport crystal back to the arch | `pages/wiki/Teleport_crystal.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| tree to tree | 1–6 | coordinates: (2284, 3137), (2285, 3143), (2286, 3138) |
| A to B, on foot | 68 straight; about 75–90 walked | coordinates: tree (2285, 3143) to the arch (2321, 3172) is 36, arch to bank 31; walked figure is an estimate for the forest path and its traps |
| C to A | 42–44 straight; about 50 walked | coordinates: arrival (2328, 3170) to the trees; walk is an estimate |
| magic trees to the mine | 17 | coordinates: tree (2285, 3143) to adamantite (2279, 3160) |

Notes: members; Woodcutting 75. Magic trees are slow and pay well; a load lasts a long time, so
the long walk matters less than it would for lower trees. Players bank by walking back or by
teleport crystal, then walk out again. The grizzly bear and cubs (2291–2293, 3153–3156) sit
between the trees and the mine.

### Mining: the Isafdar mine (adamantite and runite)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 4 adamantite rocks, 2 runite rocks | `pages/wiki/Isafdar_mine.md` ("Also called: Elven mine, Lletya mine") |
| B | bank (booths) | `pages/wiki/Lletya_bank.md` |
| C | transport: teleport crystal back to the arch | `pages/wiki/Teleport_crystal.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| rock to rock | 1–4 | coordinates: adamantite (2277–2280, 3157–3161), runite (2278, 3156), (2280, 3160) |
| A to B, on foot | 72 straight; about 80–90 walked | coordinates: rock (2280, 3160) to bank (2352, 3162); via the arch it is 41 + 31; walked figure is an estimate for the trapped forest path |
| C to A | 48–51 straight; about 55 walked | coordinates: arrival (2328, 3170) to the rocks; walk is an estimate |

Notes: members; Mining 70 (adamantite), 85 (runite). "Players can easily bank the ores if they
have a teleport crystal" (`Isafdar_mine.md`). The path has three trap kinds: tripwire (10
damage and poison), leaves (15 damage, may take several tries), sticks (8 damage)
(`Isafdar_mine.md`), plus dire wolves. The two runite rocks were added in 2019. It is a quiet
mine because it is remote.

### Thieving: pickpocketing elves

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster/source: pickpocketable elves (Arvel, Goreu, Kelyn, Mawrth), Thieving 85 | `pages/wiki/Elf_(Thieving).md` |
| B | bank (booths) | `pages/wiki/Lletya_bank.md` |
| C | shop: food store upstairs (healing food) | `pages/wiki/Lletya_Food_Store.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to Goreu | 16 | coordinates: bank (2352, 3162) to Goreu (2336, 3161) |
| B to Arvel | 18 | coordinates: to Arvel (2334, 3175) |
| B to Mawrth | 22 | coordinates: to Mawrth (2330, 3167) |
| B to Kelyn (upper floor) | 10, plus the ladder | coordinates: to Kelyn (2348, 3172, plane 1), up the ladder north of the bank |
| B to C | about 15, plus the ladder | estimate: ladder (about 2352, 3166) then across the upper floor to Gethin (2341, 3158) |

Notes: members; Thieving 85, Mourning's End Part I started. The elves walk about, so the legs
are from their map tile. Failing stuns and hits; players bank the coins (and the rare enhanced teleport seed, 1/1,024)
and buy or bring food. "Each successful pickpocket of Elves in Lletya is
worth 334.57" coins on average (`Elf_(Thieving).md`). A top-end Thieving spot.

### Attack, Strength, Defence, Ranged, Magic, Hitpoints, Slayer, Prayer: elf warriors and archers

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: elf warriors (108), 2 on the ground floor; elf archers (90), 1 down and 1 upstairs. Drop bones, crystal teleport seeds, herbs, gems | `pages/wiki/Elf_Warrior.md`, `pages/wiki/Elf_Archer.md` |
| B | bank (booths) | `pages/wiki/Lletya_bank.md` |
| C | station: altar upstairs (pray to recharge prayer) | `pages/wiki/Altar_(Seren).md`, `pages/wiki/Lletya_shrine.md` |
| D | bury bones on the spot (no station) | `pages/wiki/Bones.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to nearer warrior | 13 | coordinates: bank (2352, 3162) to (2345, 3175) |
| B to farther warrior / ground archer | 23 | coordinates: to (2329, 3173) and (2329, 3170) |
| B to upstairs archer | 16, plus the ladder | coordinates: to (2336, 3167, plane 1) |
| B to C | about 10, plus the ladder | estimate: ladder north of the bank, altar about 2350, 3172 upstairs (wiki text, no map) |
| warrior to C | about 10–25, plus the ladder | estimate from the points above |

Notes: members; elves are a Slayer task after Regicide. "Killing the elves in Lletya ... is more
convenient than killing Iorwerth Warriors in the Iorwerth Camp as there is a nearby bank and an
altar upstairs" (`Elf_Warrior.md`). Players pray Protect from Melee, recharge at the altar,
safespot behind the west bench or at the entrance bench, and bank the drops. The altar only
recharges prayer: "Pray-at" is its one option, so no bones-on-altar here (`Altar_(Seren).md`).

### Cooking: the range upstairs

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Lletya_bank.md` |
| B | station: range in the food store, upper floor | `pages/wiki/Lletya.md` (Main building), `pages/wiki/Range.md` (Tirannwn version) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 15, plus the ladder | estimate: bank to the ladder (about 2352, 3166, wiki text "north of the bank"), then 11 across the upper floor to Gethin (2341, 3158) |

Notes: members. A range is a range, so a player can bank-cook here, but there is no raw food
source nearby (no fishing spot in the village; the food store sells only cooked food: bread,
lobster, wine, cheese, cake). Nobody trains Cooking here; it is the bank's nearest range for
someone who brought raw fish. Listed because it is the town's station.

### Supplies: the four shops

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: archery shop (iron to rune arrows, bronze bolts, oak and willow bows, crossbow), south of the arch | `pages/wiki/Lletya_Archery_Shop.md` |
| B | shop: seamstress (thread, needles, balls of wool, six dyes), north of the arch | `pages/wiki/Lletya_Seamstress.md` |
| C | shop: general store (pot, jug, shears, bucket, tinderbox, chisel, hammer, spade, knife) | `pages/wiki/Lletya_General_Store.md` |
| D | shop: food store (bread, lobster, jug of wine, cheese, cake), upper floor | `pages/wiki/Lletya_Food_Store.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| arrival to A | 2 | coordinates: arrival (2328, 3170) to Dalldav (2326, 3166) is 4; the shop's edge is 2 |
| arrival to B | 8 | coordinates: to Oronwen (2326, 3178) |
| arrival to C | 13 | coordinates: to Eudav (2335, 3183) |
| bank to C | 21 | coordinates: bank (2352, 3162) to Eudav |

Notes: members. Not skilling loops: resupply. The general store sells the spade a fruit tree run
needs and the shears for the sheep; the archery shop is a well-known place to buy rune arrows.

### Not loops (checked, nothing to copy)

- **No furnace, anvil, fishing spot, thieving stall, agility course or rune altar** in the
  village (`pages/wiki/Lletya.md`).
- **Yew trees** in southern Isafdar (2215–2219, 3136–3143, live `Yew_tree` map data) are about
  135 tiles west of the bank: they belong to the Tyras side of the forest, not Lletya.
- **Fly-fishing rivers** in Isafdar (`Isafdar.md`): no mapped spots in the live data near the
  village; not Lletya's.
- **White berries** (2262, 3168, `White_berries`): one ground spawn beyond a tripwire, about 90
  tiles west; a Herblore secondary, not a loop.
- **Herb patch at 2322, 3152** (`Farming/Patch_locations`, gardener Elena): quest-only, for
  Song of the Elves; not a loop.
- **Teleport crystal recharge** (Eluned, outside the village) and quest content (Arianwyn, the
  main hall chest): not loops.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/tirannwn/leafhaven.rs`,
`worldgen/regions/tirannwn.rs`, `world.rs` `ObjectKind`, `types.rs` `ItemId`, `creatures.rs`,
`combat.rs`).

- **Fruit tree patch + gardener + tool leprechaun** (fruit tree loop). Driftmoor has only
  `ObjectKind::FarmingHerbPatch`. Missing: fruit tree patch object, saplings, fruit, regrowth,
  a gardener NPC who protects a patch for payment, and a tool leprechaun (stores tools, notes
  produce). Shared with Tree Hollow, Grand Treehold, Hearthcoast and Brimharbour.
- **Flax + spinning wheel** (flax loop, wool loop). No flax object, no flax item, no spinning
  wheel. `ItemId::Bowstring` exists but is shop-only. Shared with Seer's Rest, Camlorn,
  Millbrook, Skjoldvik, Witchhaven.
- **Shearing + shears** (wool loop). Driftmoor sheep (`NpcKind::Sheep`) are killed and drop
  bones plus a ball of wool (`combat.rs`, `roll_drops`); OSRS shears them. No `Shears` item.
  Same gap as Millbrook.
- **Magic trees + magic logs** (magic tree loop). Driftmoor has trees, oaks and willows only.
  Yews are already a gap in many sheets; magics come after them.
- **Adamantite and runite rocks + ores** (mine loop). Driftmoor has copper, tin, iron, coal and
  essence only. Mithril/adamant tier is already on many sheets; runite is new.
- **Forest traps** (tripwire, leaf pit, sticks) on the paths west of the town (mine and magic
  tree loops). No trap-on-path mechanic exists (`BoxTrap` is a Hunter trap). Optional; the
  loops work without it, but it is what makes the walk cost something.
- **Pickpocketing** (elf loop). No pickpocket mechanic; Thieving has only the silk stall
  (`rules/unlocks.rs`). Shared with many sheets. The elf version needs level 85 and a stun.
- **Elf archer** (ranged elf, combat loop). Only `Cr::ElfWarrior` exists (level 90 in Driftmoor's
  table vs 108 in OSRS). Needs an original-named ranged elf.
- **Teleport crystal** (every loop: it is how players arrive and bank from the forest): a
  charged teleport item dropped by the town's elf warriors, recharged by an NPC. No teleport
  item exists in Driftmoor. Owner decides whether this becomes an original item; without it the
  mine and magic tree loops are walk-only (still OSRS-like, just longer).
- **Dire wolf (88) and grizzly bear (42) with cubs** (hazards on the forest loops). Driftmoor
  has `Wolf` (25), `WhiteWolf` (38) and `Bear` (21): higher-level forest variants are missing.
  Optional.
- **Upper floor linking two buildings**, with the range and the altar on it and one ladder by
  the bank. Floors, ladders, `CookingRange` and `Altar` all exist (`floors.rs`, `world.rs`):
  placement only.
- **Deposit box** in the bank (`Lletya_bank.md`: "Deposit box: Yes"). Shared gap on many sheets.
- **Shop stock** the counterpart sells that Driftmoor lacks: shears, dyes, cheese, cake, bread,
  lobster, jug of wine, crossbow, longbows, iron to rune arrows. Minor; not loop gaps, except
  shears for the wool loop.

## Bot chatter

Lines are game content: Driftmoor names only (Leafhaven, Crystalspire), no OSRS names, no
forest or monster names the game doesn't have yet.

Fruit tree patch:

- "patch is right outside the bank"
- "pay the gardener, not worth losing it"
- "leprechaun takes your spade"
- "forgot my sapling lol"
- "last stop on my tree run"

Flax and spinning wheel:

- "flax behind the bank"
- "only 10 flax, wait for it to grow back"
- "wheel's in the shop by the arch"
- "spin a full load then bank"
- "anyone know where the wheel is" (reply: "north side of the arch")

Wool:

- "only 3 sheep lol"
- "general store has shears"
- "just buy the wool tbh"

Magic trees:

- "magics are out west past the arch"
- "watch the traps on the path"
- "stepped on a tripwire lol"
- "bear by the trees hits hard"
- "takes ages, worth it tho"

Mine:

- "rune rocks out west, 2 of them"
- "someone's on both rune rocks"
- "addy rocks are free if you want them"
- "teleport back to bank, walking is a pain"
- "got poisoned on the way out lol"

Pickpocketing elves:

- "85 to steal from the elves"
- "bring food, they stun"
- "the one upstairs doesn't wander much"
- "got stunned 4 times in a row lol"

Elves (combat):

- "pray melee, altar's upstairs"
- "ladder's just north of the bank"
- "bench on the west side is a safespot"
- "teleport seeds drop off the warriors"
- "ty"

Range:

- "range is upstairs in the food shop"
- "closest range to the bank"

## Notes for #335 and the owner

- **Atlas point.** WORLD.md puts Leafhaven at 2300, 3170. The live wiki's Lletya map centre is
  2338, 3171 (bank 2352, 3162), so the atlas point is about 38 tiles too far west. The forest
  loops (mine and magic trees, about 2280, 3150) sit west of the counterpart's centre, so a town
  built at the atlas point would put the mine nearly in town. The town agent should measure from
  the counterpart's layout, not the atlas point; whether to move the label is the owner's call.
- **Layout vs today's Leafhaven** (`leafhaven.rs`): the town today is entered from a road at the
  **north**, with the bank at the north end, a green with an oak in the middle, six treehouses,
  a range in the south treehouse, and three herb patches in the south-west. The counterpart is
  entered from the **west** under an arch, with the bank in the **south-east** and the farming
  patch right at its door, a flax plot behind it, and the spinning wheel and sheep by the arch.
  The road from Crystalspire can arrive at a west gate building instead; the north road could
  stay as a forest path.
- **Driftmoor's herb patches here are extra**: the counterpart's patch is a fruit tree patch
  (the quest herb patch is not a loop). Owner decides whether the herb patches stay as an
  original loop or are replaced.
- **Bowyer and stores** match the counterpart's archery shop and general store; the "Larder"
  matches the food store, which in OSRS is on the upper floor with the range.
- **Game-content naming:** `worldgen/regions/tirannwn.rs` labels the forest "Isafdar" and the
  dungeon "Underground Pass", both OSRS names, in game content. Outside this ticket's lane; a
  triage ticket should give them original names.
- **Kingdom-level terrain note:** the counterpart's two best loops (magic trees, the mine) sit
  about 45–70 tiles west in a trapped forest. Driftmoor's forest around Leafhaven is plain trees;
  the mine, the magics, the bears and the traps are outside the town's bounds plus margin, so
  placing them is a kingdom note (Tirannwn), not the town agent's.
- **Original loop:** not needed; the town has a real bank-side loop (fruit trees), a top-end
  Thieving loop and a Slayer loop once the gaps above are built.
- **Sizing table corrections** (`README.md`, Leafhaven row):
  - Loops (first guess) "~2": the counterpart has **7 loops** (fruit tree patch, flax, wool,
    magic trees, mine, elf pickpocketing, elf combat) plus the range and the shops as minor
    ones. Three of them (fruit tree, flax, combat) are in the village; two (magics, mine) are
    in the forest outside.
  - Buildings: the counterpart has **2 buildings** joined on the upper level (entrance building
    and main building), not seven separate houses. Driftmoor has 7 treehouses today.
  - Built area: counterpart about **40 x 43** (sheep pen to flax), close to today's 40 x 38.
  - OSRS banks (1), banks now (1) and agents (1) are right.
