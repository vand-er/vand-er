# Hollowmere (Canifis)

Loop sheet for #323. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). Its pages drop the map
widgets, so every coordinate below comes from the live wiki's map data for that page (the `Map`,
`LocLine` and `ItemSpawnLine` templates in the page source on oldschool.runescape.wiki), fetched
2026-12-06. OSRS coordinates have y growing northwards. Driftmoor's tile y grows southwards, so a
town agent flips north and south when placing these.

## Counterpart street plan

- **A ring of buildings around a square.** Canifis is a small walled village east of the holy
  river's temple (temple at 3416, 3487). The centre of the square is 3492, 3488 (the medium clue
  "dance in the centre" pins it there). The square is open ground where the werewolf citizens
  wander (e.g. two of them spawn at 3489, 3490 and 3497, 3497). Every building faces it, and the
  rooftop course runs round the ring on their roofs. (`Canifis.md`,
  `Clue_scroll_(medium)_-_Dance_in_the_centre_of_Canifis.md`, `Boris.md`, `Yuri.md`)
- **Buildings, clockwise from the east** (polygons from each page's map data):
  - **Bank, east side.** A hall about 10 x 11 tiles (3508-3517, 3474-3484), with 2 bankers at
    3515, 3481 along the east wall and a deposit box at 3509, 3474. The outline has a porch
    bulge on its west wall (x 3508, y 3479-3482), so the door faces the square. (`Canifis_bank.md`,
    `Banker_(Canifis).md`, `Bank_deposit_box.md`)
  - **Pub, south side.** The biggest building (3488-3505, 3468-3480), "south of the town square",
    right beside the bank. A trapdoor behind it (3495, 3464) is the shortcut south to the swamp
    town. (`Hair_of_the_Dog.md`, `Trapdoor_(Canifis).md`)
  - **Taxidermist, west side** (she stands at 3479, 3484). (`Taxidermist.md`)
  - **General store, north-west** (3474-3481, 3491-3501). It also sells needles and thread.
    (`General_Store_(Canifis).md`)
  - **Tannery, north side**, next to the general store: its tanner stands at 3488, 3500.
    (`Sbott.md`; the rooftop course's third gap is "between the tanner and the general store")
  - **Clothes shop, north** (3496-3505, 3503-3508). (`Barkers'_Haberdashery.md`)
  - **Meat shop, north-east** (3504-3512, 3491-3499). It sells raw meat and fish.
    (`Rufus'_Meat_Emporium.md`)
  - **Slayer master's house, north-east corner** (3511, 3509). (`Mazchna.md`)
- **Edges and exits.** The wiki confirms the town has its own wall style (the update notes speak
  of "the Canifis wall kit", reused at the newer vampyre town), and it names a "north-eastern
  exit". The paths go west to the temple bridge and the swamp gate (gatekeeper at 3443, 3460, with
  a fairy ring just north of it at 3447, 3470), north-west to the slayer tower (3429, 3555), north-east
  towards the castle and round south to the agility course and hunter area, and east into the
  haunted woods. The exact wall line and the gap positions are **not in any wiki text**, and the
  live map tiles were not reachable from this session. The town agent should check the live wiki
  map before drawing the wall. (`Canifis.md`, `Werewolf_Agility_Course.md` (Transportation),
  `Mort_Myre_Swamp.md`, `Ulizius.md`, `Fairy_ring.md` (CKS),
  `update/Theatre_of_Blood%3A_Progress_Update.md`)
- **No river, no shore.** The village sits on dry ground between the holy river (west) and the
  swamp (south). It has no range, furnace, anvil, mine, fishing spot or useful tree. The wiki's
  `Range.md`, `Furnace.md` and `Anvil.md` location lists have no Canifis entry.

## Loops

Unless a row says otherwise, legs are measured like this. The walk starts on the tile in front
of the bankers (about 3514, 3480), goes 6 tiles west to the door (about 3508, 3480), and then
crosses the square. Steps are OSRS steps, so a diagonal counts as one. The door position is
inferred from the bank's outline, not stated by the wiki. Distances are Chebyshev counts between
map coordinates, plus a few tiles for walking round a building corner. Every leg is an
**estimate** unless it is marked as a wiki figure. Legs inside the town should hold to about 3
tiles, and legs out of town to about 10.

Suggested named anchors for #285 are given as `"Hollowmere ..."`.

### Agility: the rooftop course

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hollowmere roof tree"` | station: tall tree, start, 3508, 3489 ("just north of the bank") | `Tall_tree.md`, `Canifis_Rooftop_Course.md` |
| B `"Hollowmere roof gaps"` | station: 6 roof gaps and a pole-vault, round the ring of roofs: 3505, 3498 / 3496, 3504 / 3485, 3499 / 3478, 3491 / pole-vault 3480, 3483 / 3503, 3476 / 3510, 3483 | `Gap_(Canifis_Rooftop_Course).md`, `Pole-vault.md` |
| C `"Hollowmere roof end"` | station: last gap, jumps off the bank's north side (about 3510, 3486) | `Gap_(Canifis_Rooftop_Course).md` (map6) |
| D `"Hollowmere bank"` | bank (2 bankers, deposit box) | `Canifis_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| C to A (lap end back to the start) | about 3 | coordinates: landing north of the bank to the tree (estimate; the landing tile is not in the data) |
| A to C (the course) | 8 obstacles, 240 XP, 43.8 s lap | wiki (`Canifis_Rooftop_Course.md`) |
| D to A | about 13 | coordinates: 6 to the door, then 8 north along the bank's west wall (estimate) |

Notes: Agility 40, members. It is the shortest rooftop course: the end is a few steps from the
start, so the wiki says players can run it without running out of energy. Marks of grace spawn
on 2/3 of laps, not the usual 1/3, and the rate does not drop at high levels, so players stay here
to 99 for marks (`Money_making_guide/Running_laps_of_the_Canifis_rooftop_course.md`,
`Agility_training.md`: 40-50, 14-17k XP/h). Only gap 3 (tanner to general store) can be failed,
until Agility 64. The wiki tells players to keep food in the bank, so the bank leg matters.
The order of obstacles goes clockwise round the square: north-east roof, north roof,
tannery and general store, west, pole-vault, south (the pub), then east (the bank). So the town
agent must build a closed ring of roofs of matching height, with the pub and the bank as the last
two.

### Crafting: hides to the tanner and back to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hollowmere bank"` | bank | `Canifis_bank.md` |
| B `"Hollowmere tannery"` | shop: tanner (cowhide, hard leather, snake hide, green to black dragonhide), north side, 3488, 3500 | `Sbott.md`, `Tanner.md` |
| C `"Hollowmere general store"` | shop: needles and thread, 3474-3481, 3491-3501 | `General_Store_(Canifis).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 26-30 | coordinates: door (3508, 3480) across the square to the tannery's door, assumed on its south side (about 3488, 3496), and in to the tanner (estimate) |
| A to C | about 32 | coordinates, door to the store's door, assumed facing the square (about 3482, 3495) (estimate) |
| B to C | about 8 | coordinates, next door (estimate) |

Notes: Members. The tanner charges "a bit more than double" the usual fee (`Tanner.md` price
table: 2 coins against 1 for leather, 45 against 20 for swamp snake hide). The wiki says players
put up with that because his shop is very close to the bank and the fairy ring (`Sbott.md`). The
loop: withdraw hides and coins, tan, bank the leather, craft at the bank with needle and thread
from the general store.

### Slayer: master to task to bank

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hollowmere slayer master"` | NPC: Slayer master for combat 20+, north-east corner, 3511, 3509 | `Mazchna.md`, `Slayer_training.md` |
| B `"Hollowmere bank"` | bank | `Canifis_bank.md` |
| C `"Hollowmere tower"` | monster drop: the slayer tower, entrance on its south side (tower at 3429, 3555) | `Slayer_Tower.md` |
| D `"Hollowmere ghouls"` | monster drop: 10 ghouls (level 42, bones) north of the swamp, 3423-3434, 3458-3468 | `Ghoul.md` (Locations) |
| E `"Hollowmere tower ghouls"` | monster drop: 12 ghouls south of the tower, 3412-3420, 3509-3518 | `Ghoul.md` (Locations) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 30-34 | coordinates: round the west side of the meat shop to the bank door (estimate) |
| B to C | about 90 | coordinates: west exit, then the north-west path to the tower's door (**estimate**, ±10: the path and door tile are not in the data) |
| B to D | about 85 | coordinates, west exit along the swamp road (estimate) |
| B to E | about 95 | coordinates, on the tower path (estimate) |

Notes: Slayer master for combat 20 and over. The bank is used for tower tasks ("players often
use the bank when completing tasks at the Slayer Tower", `Canifis_bank.md`). Tower monsters need
Slayer 5 (crawling hands) up to 85; cannons do not work there. This loop is long, but it is the
real distance. The tower and the ghouls belong to the countryside, so the town only needs the
master and the bank, with the exit road pointing at the tower.

### Combat: werewolves in the square and the pub

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hollowmere bank"` | bank | `Canifis_bank.md` |
| B `"Hollowmere square"` | monster drop: 20 werewolf citizens (human form; level 88 werewolf when attacked; wolf bones always, herbs, gems), wandering the square | `Werewolf.md`, `Canifis.md` (Inhabitants) |
| C `"Hollowmere pub"` | monster drop: 4 werewolves inside the pub, safespotted across its tables or from behind the bar | `Werewolf.md` (Strategy), `Hair_of_the_Dog.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 15-20 | coordinates, bank door to the square's centre (3492, 3488) (estimate) |
| A to C | about 12 | coordinates, bank door to the pub's nearest door; the pub is next to the bank (estimate: the pub's door is not in the data) |

Notes: Members. Attacking a citizen turns them into a werewolf unless the player wields the holy
wolf dagger. The wiki lists safespots over the bank's table, the item cache in the middle of the
square and the pub's tables and bar. It also lists a combo: set a cannon in the square and run the
rooftop course while it fires. Wolf bones go to the bank (or to the ectofuntus in the ghost port's
sheet).

### Farming: the mushroom patch west of town

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hollowmere bank"` | bank | `Canifis_bank.md` |
| B `"Hollowmere mushroom patch"` | farming patch: the only mushroom patch, 3452, 3473 (no gardener) | `Special_patches.md`, `Mushroom.md`, `Bittercap_mushroom_spore.md` |
| C `"Hollowmere fairy ring"` | transport: fairy ring just west of town, 3447, 3470 | `Fairy_ring.md` (CKS) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 60 | coordinates: across the square and out of the west exit (**estimate**: the exit tile is not in the data) |
| C to B | about 5 | coordinates |
| C to tannery | about 41-45 | coordinates (estimate); the wiki calls the tanner "very close" to the ring |

Notes: Farming 53. One spore gives 6 mushrooms, 58 XP each, after about 4 hours, and no spade is
needed. Spores come from pickpocketing the master farmer, seed packs and monster drops. It is a
patch run stop rather than a repeated loop. The patch has no gardener, so it cannot be
protected from disease.

### Hunter: swamp lizards south-east of town

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hollowmere bank"` | bank | `Canifis_bank.md` |
| B `"Hollowmere lizard trees"` | resource node: young trees for net traps (swamp lizards, Hunter 29, 152 XP), around 3550, 3450 | `Canifis_Hunter_area.md`, `Net_trap.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 70 | coordinates: out of the north-eastern exit, then south ("start walking north-east and then south") (**estimate**, ±10) |

Notes: Members, Hunter 29. Traps take a small fishing net and rope. Guam tar baits them and a lit
torch lowers scent. Lizards are banked or released. This loop sits outside the town, but its
road leaves from the town's north-east exit.

### Agility: the werewolf course and skullball

| Point | Station or source | Wiki page |
|---|---|---|
| A `"Hollowmere bank"` | bank | `Canifis_bank.md` |
| B `"Hollowmere wolf course trapdoor"` | station: trapdoor into the underground course, guarded, 3543, 3462; skullball pitch beside it, 3544, 3462 | `Werewolf_Agility_Course.md`, `Trapdoor_(Werewolf_Agility_Course).md`, `Werewolf_Skullball.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 60-65 | coordinates: north-eastern exit, then south (**estimate**, ±10) |
| B (the course) | 5 obstacles, 730 XP with the stick, about 38 s lap | wiki (`Werewolf_Agility_Course.md`) |

Notes: Agility 60 (skullball 25), plus a quest and a ring the guard checks. The lap ends back at
the entrance, and only food comes from the bank. List it for completeness. Its entrance is in the
countryside, not the town.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `types.rs` ItemId,
`creatures.rs`, `combat.rs`, `rules/`, `worldgen/transport.rs`, and Hollowmere's own build in
`worldgen/regions/morytania/hollowmere.rs`).

- **Rooftop agility course**: there are no tall tree, roof gap or pole-vault obstacles, no
  rooftop route, no failable obstacle and no marks of grace. Only `AgilityLogBalance` and
  shortcuts exist (rooftop loop, the town's headline loop).
- **Tanning more than cowhide**: `rules::crafting::tan` only turns `Cowhide` into `Leather`, and
  there's one tanner NPC (Ashford's). The counterpart's tanner also takes hard leather, snake hide
  and dragonhides. Driftmoor has none of those items, so at minimum Hollowmere needs a second
  tanner NPC with the higher fee (crafting loop).
- **A second Slayer master**: `NpcKind::Orrin` is the only master (Millbrook). The counterpart's
  master is the low-level one (combat 20+), so it needs a second master with its own task list
  (slayer loop).
- **Werewolves that change form**: `Cr::Werewolf` is a level 24 monster that wanders the street.
  The counterpart's citizens are peaceful humans that become level 88 werewolves when attacked,
  unless the player wields a holy dagger. They also drop wolf bones, herbs and gems. Driftmoor
  has no transform mechanic, no wolf bones and only one herb (combat loop).
- **Mushroom patch and spores**: the only patch is `FarmingHerbPatch` and the only seed is
  `SagewortSeed`. Hollowmere currently places a herb patch in a south garden, which the
  counterpart doesn't have (farming loop).
- **Fairy ring west of town**: `FAIRY_RINGS` has the swamp ring south of town (3469, 3431) but
  none at 3447, 3470 (farming and crafting loops use it as the way in).
- **Net trapping and swamp lizards**: Hunter only has box traps (`BoxTrap`, sparkhopper). There's
  no young-tree net trap, no rope and no lizard (hunter loop).
- **Underground agility course with a stick hand-in, and skullball**: not present (werewolf
  course loop; low priority, as it lies outside the town).
- **Deposit box**: no deposit box object exists. The counterpart's bank has one, but no loop
  depends on it.
- **Not gaps**: bank booths, a general store with needle and thread, ghouls (`Cr::Ghoul`,
  level 42, already placed near the tower), the slayer tower floors (`worldgen/floors.rs`), and
  a meat shop (a `b.shop` with raw meat).

## Bot chatter

Lines use Driftmoor names only (Hollowmere, the tower, the square). No OSRS name appears.

**Rooftop course**
- "tree's just north of the bank"
- "end of the lap drops u right at the start"
- "fell off the gap by the tanner again lol"
- "mark on the pub roof"
- "marks here dont slow down, staying till 99 tbh"

**Tanning**
- "tanner's on the north side"
- "he charges double" / "bank's right there tho"
- "forgot coins lol"

**Slayer**
- "slayer guy's up the north-east corner"
- "tower task again"
- "bank's long way from the tower tbh"
- "anyone know where ghouls are" / "west by the swamp gate"

**Werewolves**
- "dont hit the locals without the dagger"
- "just hit one by mistake lol"
- "safespot over the table in the pub"

**Mushroom patch**
- "patch is out west by the ring"
- "no gardener for it, just hope"

**Lizards**
- "lizard trees are out the north-east gate and south"
- "trap fell, need more rope"

**Werewolf course**
- "course trapdoor's south of the castle road"
- "dropped the stick lol"

## Notes for the owner

- **Sizing table correction.** The Hollowmere row says "~2: rooftop agility". This sheet lists 7
  loops. Three are core and in the town: the rooftop course, tanning, and slayer master to bank.
  The in-town werewolf fight is minor. Three lie outside the town and are reached by its roads:
  the mushroom patch, swamp lizards and the werewolf course. Banks stay at 1, and one agent is
  enough.
- **Building count.** The wiki's building table gives 7 buildings round the square: bank, pub,
  general store, tannery, clothes shop, meat shop and taxidermy. The slayer master stands in the
  north-east corner, which probably makes 8. Today's 9 is about right. The old crone's house north
  of town and the mausoleum island are outside the town.
- **Today's build doesn't follow the counterpart.** Hollowmere is now a high street with the bank
  at its west end and houses in two rows, plus a range in the pub and a herb patch in a south
  garden. The counterpart has a square ringed by buildings, with the bank on the east side and the
  pub to its south. It has no range and no herb patch. The owner decides whether the range and
  herb patch stay (they are not OSRS loops here). The rooftop course needs the ring.
- **Wall line unconfirmed.** The wiki confirms a wall style and a north-eastern exit, but not the
  wall's line. The live map tile server (maps.runescape.wiki) was blocked from this session, so
  the town agent should read the wall and gaps off the live map before building.
- **Not taken.** I left out the clothes shop, the taxidermist and the meat shop (shops, not loops)
  and the trapdoor to the swamp town (a shortcut). The pub's quest NPCs are not loops either. The
  town agent can still place all of them as buildings, and the rooftop course needs their roofs.
