# Wellspring (Nardah)

Loop sheet for #321. OSRS names appear here only; game content stays original.

Wiki refs are paths in the local copy (`../osrs-wiki-local/pages/wiki/`). The copy has no
coordinates, so positions come from the live wiki's map data for each page (the `{{Map}}`,
`LocLine` and `ObjectLocLine` coordinates in its wikitext, read through the wiki API on
2026-12-06). Three legs are **wiki-exact**: they come from the wiki's own "tiles to nearest bank"
tables. Every other leg gives a **lower bound** (straight-line OSRS steps between the two
coordinates, a diagonal counting as one tile) and an **estimate** for the build (the lower bound
plus doors and corners). Treat every leg as an estimate unless it says "wiki table".

Key positions (OSRS world coordinates):

| Place | Coordinates | Source |
|---|---|---|
| Town (map centre) | 3427, 2911 | `Nardah.md` (live map) |
| Bank (centre; the map square spans 3422-3432 x 2886-2896), 4 bankers, deposit box | 3427, 2891 | `Nardah_bank.md` (live map) |
| Clay oven by the bank | 3433, 2885 | `Clay_oven.md`, Nardah row (live map) |
| Clay oven, north-west of town | 3410, 2937 | `Clay_oven.md`, Nardah row (live map) |
| Anvil, in the armour shop (shop footprint 3402-3410 x 2920-2929) | 3409, 2921 | `Anvil.md` Nardah row; `Seddu's_Adventurer's_Store..md` polygon (live) |
| Herbalist (cleans herbs, makes unfinished potions, decants) | 3425, 2908 | `Zahur.md` (live map) |
| Crusher (grinds secondaries for a fee), just south of the fountain | 3429, 2910 | `Wesley.md` (live map) |
| Fountain (water source after the quest) | about 3428, 2913 (estimate: north of the crusher, north-west of the chocolate stall) | `Wesley.md`, `Rokuh.md` text |
| Chocolate stall (chocolate bars, choc-ice) | 3430, 2914 | `Rok's_Chocs_Box..md` (live map) |
| Waterskin seller, beside the fountain | 3421, 2914 | `Ali_the_Carter.md` (live map) |
| Shrine (restores Prayer and run energy, cures poison, boosts Hitpoints) | 3426, 2930 | `Elidinis_Statuette.md` (live map) |
| General store (polygon 3413-3421 x 2904-2912) | centre 3417, 2908 | `Nardah_General_Store..md` (live) |
| Hunter shop (polygon 3438-3445 x 2899-2906) | centre 3441, 2902 | `Nardah_Hunter_Shop..md` (live) |
| Magic carpet stop | 3401, 2918 | `Rug_Merchant.md`, `Magic_carpet.md` (live) |
| Goats (5) and billy goats (2), west of town | south-west group 3409-3415 x 2885-2889 (centroid 3412, 2887); north-west group 3395-3397 x 2932-2934 | `Goat.md`, `Billy_Goat.md` location lines (live) |
| Jackals, west of town (7) | 3381-3384 x 2905-2908 and 3376-3378 x 2933-2935 | `Jackal.md` (live) |
| Jackals, north by the fairy ring (11) | 3400-3448 x 2991-3016 | `Jackal.md` (live) |
| Desert snakes, north of town (5) | nearest 3403, 2963 and 3429, 2976 | `Snake_(desert).md` (live) |
| Small lizards, north-north-east (33) | 3384-3473 x 3012-3067; nearest group 3439-3446 x 3012-3017 | `Small_Lizard.md` (live) |
| Kharidian cacti, north of town (19) | 3380-3448 x 3010-3067 | `Kharidian_cactus.md` (live) |
| Fairy ring | 3423, 3016 | `Fairy_ring.md`, DLQ row (live) |
| Stepping stone to the next town north-west (Agility 71) | 3373, 2957 | `Stepping_stone_(Pollnivneach).md` (live) |
| Gold rocks, the "Nardah mine" (5) | 3321-3324 x 2872-2877 | `Agility_Pyramid_mine.md`, `Gold_rocks.md` (live) |
| Ruins mine south of town (iron 5, coal 3) | 3375-3382 x 2774-2780 | `Ruins_of_Ullek_mine.md`, `Iron_rocks.md`, `Coal_rocks.md` (live) |
| Agility pyramid | 3365, 2842 | `Agility_Pyramid.md` (live) |
| Sophanem bank | 3315, 2797 | `Sophanem_bank.md` (live) |

## Counterpart street plan

Nardah is a compact desert town about 50 tiles across (buildings from x 3402 to 3445 and y 2885
to 2937), on the east side of the River Elid. The **centre** is a small square with a
**fountain**. The **temple with the shrine** stands directly north of it, the mayor's
balconied house directly east, and the herbalist's building on its south-west corner, with
the crusher standing outside. The chocolate stall is just south-east of the fountain, and the
waterskin seller stands on its west side. The **bank** is in the south of town, about 20 tiles
south of the fountain, with a clay oven just south-east of its door. The armour shop with the
**anvil** is the westernmost building, the general store sits between it and the square, the
hunter shop is on the east side, and a second clay oven is in the north-west. Homes fill the
rest, two-storey with flat roofs and balconies; one sits in the south-east corner. The
**carpet stop** is at the west edge, facing the river and the road that comes over the
stepping stone from the north-west. West of town, between the houses and the river, is open
sand with goats, jackals, the snake pit and a small unused dock, with a lily island in the
river directly west. Open desert runs north to the fairy ring, the lizards and the cactus field.
Since 2022 there has been more desert to the south, with the ruins and their mine. The wiki
text doesn't mention a town wall. "South-east corner of the town" (`Nardah.md`, Zahra's home)
suggests a clear edge, but whether it is a wall or just the last row of houses should be checked
on the live map. Refs: `Nardah.md`, `Elidinis_Statuette.md`, `Shiratti_the_Custodian.md`,
`Wesley.md`, `Rokuh.md`, `Zahur.md`, `Desert_Diary.md` (the mayor "lives directly east of the
central fountain"; the anvil "is found in the westernmost building"), `Lily_of_the_Elid.md`.

## Loops

Nardah has one bank, and most of its loops are short trips from it to a service or a station
in town. Its draw is Herblore: the wiki calls the bank "unofficially regarded as the Herblore
Guild" (`Nardah.md`). The mining and Slayer spots around it are long walks.

### Cooking: bank and the clay oven

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Nardah_bank.md` |
| B | station: clay oven (works as a range) | `pages/wiki/Clay_oven.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 9 | wiki table (`Range.md`, closest ranges to a bank: "9 spaces - Nardah - Clay oven just south-east of bank"); lower bound 6 by coordinates |

Notes: members. One of the closest range-to-bank pairs in the game: `Clay_oven.md` calls it
the 4th closest oven to a bank. The elite diary asks for a wild pie baked here. Raw food comes
from the bank; nothing to cook is gathered nearby (no `Fishing_spot*` page in the copy lists Nardah).

### Cooking: the north-west oven

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Nardah_bank.md` |
| B | station: clay oven, north-west of town | `pages/wiki/Clay_oven.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~50 (lower bound 46) | coordinates: bank centre to oven |

Notes: members. Players only use this oven when the bank one is busy. Listed because players
can pick it, and because the town needs it to match its counterpart.

### Smithing: bank and the armour shop anvil

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Nardah_bank.md` |
| B | station: anvil, inside the armour shop | `pages/wiki/Anvil.md`, `pages/wiki/Seddu's_Adventurer's_Store..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 45 | wiki table (`Anvil.md`, Locations: Nardah "45 (13.8 seconds)"); lower bound 30 by coordinates |

Notes: members. No furnace in town, so bars come from the bank. Players use it for the hard
diary step (a mithril platebody "in Nardah") and only rarely to train. The general store sells
hammers.

### Herblore: bank and the herbalist

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Nardah_bank.md` |
| B | NPC service: herbalist (cleans grimy herbs 200 coins each; makes unfinished potions 200 each after the hard diary; decants potions free) | `pages/wiki/Zahur.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~19 (lower bound 17) | coordinates: bank centre to herbalist, plus her door |

Notes: members. Withdraw grimy herbs (or clean herbs and vials of water), have them cleaned
or made into unfinished potions, bank, repeat. It costs coins rather than giving XP: players
use it to skip the clicks, or to clean herbs above their level (`Herb.md`, `Herblore.md`).
Decanting is free and is the most common use.

### Herblore: bank and the crusher

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Nardah_bank.md` |
| B | NPC service: crusher (grinds pestle-and-mortar secondaries, noted or not, 50 coins each) | `pages/wiki/Wesley.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~20 (lower bound 19) | coordinates: bank centre to the crusher (he stands outside, no door) |

Notes: members. He takes noted items, so one trip grinds a whole stack: unicorn horns, dragon
scales, bird nests, goat horns, chocolate bars (`Wesley.md` calculator). Most players come once
per batch rather than loop. The loop is the bank trip when unnoted items are brought.

### Herblore: chocolate stall to the crusher (energy potions)

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: chocolate stall (25 chocolate bars at 10 coins, restock every 20 ticks) | `pages/wiki/Rok's_Chocs_Box..md` |
| B | NPC service: crusher (chocolate bar to chocolate dust) | `pages/wiki/Wesley.md` |
| C | bank (booths): mix with the herb, or store the dust | `pages/wiki/Nardah_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~4 (lower bound 4) | coordinates |
| B to C | ~20 (lower bound 19) | coordinates |
| C to A | ~24 (lower bound 23) | coordinates |

Notes: members. Chocolate dust plus the energy-potion herb (harralander) makes energy potions
(`Chocolate_dust.md`). A knife or a pestle and mortar grinds the bars too, so the crusher only
saves the clicks. Ironmen get bars from a chest elsewhere (`Ultimate_Ironman_Guide/Herblore.md`).
The stall's small stock and fast restock make it a short shop-and-wait loop.

### Herblore and combat: goats west of the bank (combat potions)

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: goats (level 23) and billy goats (level 33); bones and goat horn always | `pages/wiki/Goat.md`, `pages/wiki/Billy_Goat.md` |
| B | NPC service: crusher (goat horn to goat horn dust) | `pages/wiki/Wesley.md` |
| C | bank (booths) | `pages/wiki/Nardah_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | ~16 (lower bound 15; nearest goat 12) | coordinates: south-west goat centroid to bank centre |
| A to B | ~25 (lower bound 23) | coordinates: goat centroid to the crusher |
| B to C | ~20 (lower bound 19) | coordinates |
| A2 (north-west goats) to C | ~45 (lower bound 42) | coordinates |

Notes: members. "The most efficient way to obtain goat horns is by killing goats just west of
the bank in Nardah" (`Goat_horn.md`). Goat horn dust plus the combat-potion herb (harralander)
makes combat potions (`Goat_horn_dust.md`). After the easy diary, horns drop noted. Bones
from the same kills feed Prayer.

### Combat and Prayer: jackals west of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: jackals (level 21, bones) | `pages/wiki/Jackal.md` |
| B | bank (booths) | `pages/wiki/Nardah_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~48 (lower bound 44; second group 50) | coordinates: west jackal group to bank centre |

Notes: members. Low-level combat only, with bones. Players kill jackals for tasks, not for
loot. Listed so the town has its fauna; same open ground as the goats.

### Slayer: small lizards by the fairy ring

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Nardah_bank.md` |
| B | transport: fairy ring (arrival point) | `pages/wiki/Fairy_ring.md` |
| C | monster drop: small lizards (level 12; finished with an ice cooler at 1-4 Hitpoints) | `pages/wiki/Small_Lizard.md` |
| D | resource node: Kharidian cacti (Woodcutting 10 XP and water for a waterskin) | `pages/wiki/Kharidian_cactus.md` |
| E | shop: waterskin seller, beside the fountain | `pages/wiki/Ali_the_Carter.md`, `pages/wiki/Waterskin.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | ~125 (lower bound 121) | coordinates: bank centre to the nearest lizard group (east of the ring) |
| B to C | ~20 (lower bound 16-23) | coordinates: ring to the nearest lizards |
| B to D | ~3 (lower bound 2) | coordinates: ring to the nearest cactus |
| A to E | ~24 (lower bound 23) | coordinates |

Notes: members. A Slayer task stop: the lizards are north of town, east of the fairy ring
("north-north-east of Nardah east of fairy ring DLQ", `Small_Lizard.md`). Desert heat drains
waterskins (`Desert_heat.md`). Players carry several waterskins, refill them from the cacti
while they fight, or walk back to the fountain. Most arrive by fairy ring or Nardah teleport,
and the bank is only used to restock. Desert snakes sit between town and the ring (nearest 72
tiles north of the bank), and more jackals sit by the ring.

### Mining: gold rocks south-west of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: gold rocks (5; Mining 40) | `pages/wiki/Agility_Pyramid_mine.md`, `pages/wiki/Gold_rocks.md` |
| B | bank (booths): this town's bank | `pages/wiki/Nardah_bank.md` |
| B2 | bank (booths): the next town south-west, through a hole in its wall (quests needed) | `pages/wiki/Sophanem_bank.md` |
| C | station: furnace at the desert temple | `pages/wiki/Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~110 (lower bound 104) | coordinates: mine centre to bank centre; the route past the pyramid is a guess |
| A to B2 | ~85 (lower bound 78) | coordinates: mine to Sophanem bank, via the wall hole |
| B to C | 241 | wiki table (`Furnace.md`: desert temple furnace "241 from Nardah bank") |

Notes: members. The wiki calls the mine "Nardah Mine" but says it "is not considered a very
good place to gather gold ore" because of the distance and desert heat
(`Agility_Pyramid_mine.md`). Most players drop the ore or bank it at Sophanem. The furnace leg
is listed because the wiki lists it. Nobody walks it.

### Mining and Smithing: iron and coal in the ruins to the south

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: iron rocks (5) and coal rocks (3) | `pages/wiki/Ruins_of_Ullek_mine.md` |
| B | station: anvil in the middle of the ruins | `pages/wiki/Anvil.md` |
| C | bank (booths): this town's bank | `pages/wiki/Nardah_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to C | 236 | wiki table (`Anvil.md`: Ruins of Ullek "220: Sophanem bank, 236: Nardah bank") |
| A to C | ~230 (lower bound 115) | estimate: the mine is just south-west of the ruins' anvil, so it takes the anvil's 236 less a few tiles; the straight line crosses the river and cliffs |
| A to B | ~40 (estimate) | the ruins' centre (3412, 2811, `Ruins_of_Ullek.md` map) is 47 tiles from the mine centre; the anvil spot is not on the wiki |

Notes: members, needs the 2022 desert quest line to reach. Far too long to bank by walking.
Players mine and drop. Listed for completeness and for the town agent to know it is out of
town.

### Not loops (support and side features)

- **Shrine** (3426, 2930), about 42 tiles from the bank (lower bound 39): restores Prayer and
  run energy, cures poison and venom, boosts Hitpoints (`Elidinis_Statuette.md`). Players
  teleport here between trips to other places to recharge (`Pay-to-play_Prayer_training.md`,
  `Pay-to-play_Runecraft_training.md`). Supports every combat loop above.
- **Fountain** (water source after the quest) and the **waterskin seller** beside it: the
  water for desert trips.
- **General store**: pots, bowls, cake tins, buckets, jugs, a hammer, a chisel, a tinderbox
  (`Nardah_General_Store..md`). It supplies the oven and anvil loops.
- **Hunter shop**: snares, box traps, nets, butterfly jars, teasing sticks
  (`Nardah_Hunter_Shop..md`). No Hunter creatures are near: the desert Hunter area is far
  north, by the north bridge (`Desert_devil.md`, `Golden_warbler.md`).
- **Magic carpet** (3401, 2918), about 27 tiles from the bank, to the next town north-west.
  **Stepping stone** (Agility 71, 25 XP a crossing) at 3373, 2957, about 66 tiles from the
  bank (lower bound). Players run back and forth on it for Agility XP (about 38k an hour,
  `Stepping_stone_(Pollnivneach).md`). That is a tiny Agility loop, but it belongs to the
  river, not the town.
- **Agility pyramid** (3365, 2842), about 62 tiles south-west (lower bound), walked to from
  the carpet stop. It belongs to Sunhollow's sheet.
- Burning yew logs on the mayor's balcony (elite diary), the sandstone and granite quarry far
  south (3319, 2707, no bank near), the genie's snake pit: not skilling loops.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/desert/wellspring.rs`,
`worldgen/regions/desert.rs`, `worldgen/transport.rs`, `creatures.rs`, `items.rs`, `world.rs`
`ObjectKind`, `shortcuts.rs`, `rules/`).

What already exists: bank booths, `CookingRange` (stands in for the clay oven, which works as a
range), `Anvil`, `Furnace`, `IronRock`, `CoalRock`, `Fountain` with vial filling
(`rules/water.rs`), `Altar` (restores Prayer), the magic carpet stop at 3401, 2916
(`transport.rs`), the fairy ring at 3423, 3016, snakes and crocodiles, slayer tasks (`pvm.rs`),
box-trap Hunter (`rules/hunter.rs`).

Mechanics and items:

- **Paid NPC services for Herblore**: an herbalist who cleans grimy herbs and makes
  unfinished potions for a fee and decants for free, and a crusher who grinds secondaries for
  a fee. Driftmoor has no NPC that turns items into other items for coins (the tanner in
  Ashford is the nearest pattern). For: herbalist, crusher, chocolate, goats.
- **Pestle and mortar** (item; grinding by hand). Not in `items.rs`; the crusher replaces it,
  but it also needs to exist. Shared with Druidmere's gap. For: crusher, chocolate.
- **More herbs and potions**: Driftmoor has one herb (sagewort) and one potion (attack). The
  energy and combat potions need a second herb (harralander-like) and two secondaries
  (chocolate dust, goat horn dust), plus decanting between dose sizes. #335 decides the herb
  table. For: chocolate, goats, herbalist.
- **Chocolate bar and chocolate dust** (items; the stall needs only shop stock). For:
  chocolate.
- **Goat horn and goat horn dust** (items). For: goats.
- **Desert heat, waterskins and cactus cutting**: no heat mechanic, no waterskin, no cactus
  node (Woodcutting XP plus water). Needed for every desert loop, not only this town's (also
  Dunerest, Sunhollow, Sandport's south). For: lizards, gold rocks, the ruins mine.
- **Shrine effects** beyond Prayer: run energy restore, poison cure, Hitpoints boost. The
  `Altar` object only restores Prayer. For: support for all combat loops; can be a one-off
  town mechanic.
- **Gold rocks, gold ore and gold bars**: missing (shared with Rimwick, Whitehold, Edgemere).
  For: gold rocks.
- **Bank deposit box** (shared with Saltmouth, Hearthcoast, Edgemere). The counterpart's bank
  has one. Not needed for any loop.
- **Stepping-stone shortcut kind** (Agility 71): `ShortcutKind` has climb, ledge and squeeze
  only. For: the river crossing to Dunerest and its Agility XP.

Monsters:

- **Goat and billy goat** (levels 23 and 33; bones and horn always). Not in `creatures.rs`. For:
  goats.
- **Jackal** (level 21, bones). Not in `creatures.rs`. For: jackals; also the fairy-ring area.
- **Small lizard** with the "finish it with an item at low Hitpoints" rule (ice cooler).
  Neither the creature nor the rule exists. For: lizards.

Town content (the town build places these; no new mechanic needed):

- A **cooking range** just south-east of the bank (9 tiles) and a second one north-west (~50).
  Wellspring has no range today.
- An **anvil** in the westernmost building (45 from the bank). Wellspring has none today.
- A **shrine** north of the fountain (the existing `Altar` in Wellspring's stone hall is about
  18 tiles south of the fountain; it should move north of it).
- The **herbalist and crusher** beside the fountain, the **chocolate stall** south-east of it,
  the **waterskin seller** west of it.
- **Goats and jackals** on the sand between town and river, **snakes** to the north.

Things Wellspring has that the counterpart lacks (owner decides, they may stay as original
content):

- The **Wellspring Herbalist** shop sells clean sagewort and attack potions. Selling herbs and
  potions is close to the "gathered resources bought from shops" pattern in
  `CODING_STANDARDS.md`. The counterpart's herbalist sells nothing and offers services
  instead. Same issue as Druidmere's herb shop.
- A **forest of trees** east of town and the **river through the middle** of the town with a
  bridge (counterpart: open sand, river to the west and north-west). See the sizing notes.
- A **small fishing net** in the general store with no fishing spot near.

## Bot chatter

In the bot chatter voice (`driftmoor/docs/bot-chatter.md`). Driftmoor names only: Dunerest is
the Pollnivneach counterpart, Sunhollow the Sophanem one, sagewort is the herb. Goats, jackals,
lizards, waterskins and chocolate are plain words. The herbalist, the crusher and the shrine have
no Driftmoor names yet, so the lines say "the herbalist", "the crusher guy", "the shrine".

Cooking, bank and oven:

- "oven's right by the bank"
- "burnt half my inv lol"
- "use the bank oven, other one's way up north"

Smithing, armour shop anvil:

- "anvil's in the armour shop, far west"
- "no furnace here, bring bars"
- "forgot my hammer lol"

Herbalist:

- "herbalist cleans them for 200 each"
- "she decants for free btw"
- "just got her to clean my whole inv"

Crusher:

- "crusher guy does noted stuff"
- "50 a pop, saves the clicks"
- "crusher's just outside the herbalist"

Chocolate:

- "choc stall's next to the fountain"
- "stall's empty again, wait a sec"
- "crush the bars for energy pots"

Goats:

- "goats are just west of the bank"
- "horns every kill, crush em for combat pots"
- "billy goats hit harder"

Jackals:

- "jackals west of town if u need a task"
- "only bones off these tbh"

Lizards:

- "lizards are up by the ring"
- "bring coolers or they just heal"
- "forgot the coolers lol"
- "cut the cacti if ur out of water"

Gold rocks:

- "gold's way past the pyramid"
- "just drop it, bank's too far"
- "sunhollow bank is closer if u have the quests"

Ruins mine:

- "iron and coal down in the ruins"
- "dont bother banking from there tbh"

## Notes on the sizing table

- **Loops (first guess)** says ~2. The sheet finds eleven. Eight are in or beside town: the
  bank oven (9), the north-west oven (~50), the anvil (45), the herbalist (~19), the crusher
  (~20), the chocolate stall (~4 / ~20 / ~24), goats (~16) and jackals (~48). Three are out of
  town: lizards (~125) and two long mining legs (gold ~110, ruins mine ~230). Most of the work is
  Herblore services and the two cooking ranges.
- **OSRS banks 1, banks now 1**: correct. The counterpart also has a deposit box.
- **Built area now 56 x 50**: about the counterpart's size (buildings span about 43 x 52 tiles,
  plus the goat ground to the west), so the town fits without growing. But Driftmoor's
  bank is in the north-west corner (t(976..985, 858..866)) and the counterpart's is south of
  the centre. The Driftmoor river runs through the middle of town with a bridge; the
  counterpart's river is west and north-west of town, with a dock and a lily island. If the
  river can't be moved within the town margin, that is a kingdom-level ticket (river course)
  for the owner. The town agent can still put the bank south of the square on whichever bank
  of the river holds the plaza.
- **Agents 1**: correct.
- Overlaps: the gold rocks, the agility pyramid and the ruins mine are nearer Sunhollow's
  bank (#322); the stepping stone and carpet belong as much to Dunerest (#320).
