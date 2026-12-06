# Tree Hollow (Tree Gnome Village)

Loop sheet for #316. OSRS names appear here only; game content stays original.

**Tree Gnome Village has no bank, no range, no furnace, no anvil, no mine and no fishing spot.**
It is a gnome village hidden in the middle of a hedge maze. What it has: a spirit tree, a
general store up a tree, a dungeon under the maze with hobgoblins, a few monsters in the maze,
and, just outside the maze to the west, a fruit tree patch with a gardener, willow trees along
the river and a canoe station. Its loops are a farming-run stop, a chop-and-drop willow spot,
and a couple of kill-and-bury spots. The nearest banks (Castle Wars chest, Yanille) are about
100 tiles away, so nobody banks from here on foot.

Coordinates below are OSRS world coordinates from the live wiki's map data (`?action=raw` of
each page's `{{Map}}` / `LocLine`; the local copy drops map widgets). Distances from
coordinates are OSRS steps on open ground: a diagonal counts as one tile, so a leg is
`max(|dx|, |dy|)`, the same Chebyshev measure the wiki's `Closest...` page uses. Inside the maze
the real walk is much longer than the straight line because the hedges wind; those legs are
marked as estimates.

Key points (live wiki map data):

| Point | Coordinates | Source page |
|---|---|---|
| Spirit tree / King Bolren (village centre) | 2542, 3168–3170 | `Spirit_tree`, `King_Bolren` |
| Bolkoy's Village Shop (first floor) | 2528, 3162 | `Bolkoy` |
| Loose railing (way from the maze into the village) | 2515, 3161 | `Loose_Railing_(Tree_Gnome_Village)` |
| Dungeon entrance (in the maze, just south of the village) | 2533, 3155 | `Tree_Gnome_Village_Dungeon` |
| Maze entrance, north-west (Elkoy, the guide) | 2503, 3193 | `Elkoy` |
| Fruit tree patch (Gileth, the gardener) | 2489, 3179 | `Gileth` |
| Canoe station (Porkai) | 2484, 3190 | `Canoe_Station`, `Porkai` |
| Fairy ring CIQ | 2528, 3127 | `Fairy_ring` |
| Castle Wars bank chest | 2444, 3083 | `Bank_chest` |
| Castle Wars canoe stop | 2441, 3134 | `Canoe_Station` |
| Yanille bank | 2613, 3093 | `Yanille_bank` |

## Counterpart street plan

- **A hedge maze with the village at its centre.** "It lies at the centre of a giant hedge maze.
  To enter the village, navigate the gnome maze and then squeeze through the loose railing"
  (`pages/wiki/Tree_Gnome_Village_(location).md`). The maze is the town edge: no wall, no gate,
  no fields. From the monster spawns it spans about x 2498–2560, y 3140–3200, so roughly 60 by
  60 tiles (estimate from `Goblin`, `Rat`, `Spider`, `Hill_Giant` spawn lists on the live wiki).
- **One way in, from the north-west.** Elkoy stands "at the north-west entrance to the maze"
  (`pages/wiki/Elkoy.md`); the quest's canoe note calls it "the north entrance"
  (`pages/wiki/Tree_Gnome_Village.md`). The path winds through the hedges to the loose railing
  on the village's west side (2515, 3161). Elkoy escorts players both ways once the quest is
  started; the spirit tree drops players straight into the centre.
- **The village** is small, about 30 tiles east to west (railing at x 2515 to the spirit tree at
  x 2542) and about 20 north to south (estimate). The **spirit tree** stands at the east of the
  centre with King Bolren beside it: it is the village's square. **Bolkoy's general store** is
  on the first floor of a gnome building at 2528, 3162, between the railing and the tree, with
  a poll booth next to it (`Bolkoy's_Village_Shop.md`). The **dungeon ladder** is in the maze
  just south of the village (2533, 3155).
- **Outside the maze, west:** the River Dougne runs north to south with willows along its east
  bank, the **fruit tree patch** with gardener Gileth (2489, 3179) and the **canoe station**
  (2484, 3190), all within about 15 tiles of the maze entrance. This is where the skilling is.
- **North:** the Battlefield (2520, 3232), gnome troops against Khazard's army, and the West
  Ardougne wall beyond. **South:** the fairy ring CIQ (2528, 3127), then Yanille. **East:** the
  Fight Arena and Port Khazard. **West across the river:** the Observatory and Castle Wars.
- For Tree Hollow: hedges as the edge, one winding way in from the north-west towards the
  river, the spirit tree as the square, a handful of gnome buildings round it (one with an
  upper-floor shop), the dungeon hatch in the hedges to the south, and the farming patch,
  willows and canoe landing on the riverbank outside.

## Loops

### Farming: the fruit tree patch outside the maze

| Point | Station or source | Wiki page |
|---|---|---|
| A | transport: spirit tree in the village centre | `pages/wiki/Spirit_tree.md` |
| B | farming patch: fruit tree patch west of the maze, gardener Gileth (protection for payment, sells farming supplies) | `pages/wiki/Fruit_tree_patch.md`, `pages/wiki/Gileth.md` |
| C | transport: fairy ring CIQ, south of the maze | `pages/wiki/Fairy_ring.md` |
| D | transport: canoe station on the river | `pages/wiki/Canoe_Station.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 62 | wiki table (`Closest....md`, Farming: "Tree Gnome maze Fruit tree patch / Spirit tree / 62 tiles"); straight line is 53, the rest is the way out of the maze (Elkoy's escort) |
| C to B | about 56 | estimate: straight line 52 from coordinates; the wiki says "run west and then north" round the maze's south-west corner (`Tree_Gnome_Village_(location).md`, Transportation) |
| D to B | 11 | coordinates: canoe station (2484, 3190) to Gileth (2489, 3179) |
| B to maze entrance | 14 | coordinates: Gileth to Elkoy (2503, 3193) |

Notes: members, needs the quest for the spirit tree. This is one stop on the fruit tree run
(the others are the Stronghold, Catherby, Brimhaven, Lletya, the Farming Guild): teleport in,
check health, pay the gardener, plant the sapling, teleport out. There is no bank; players
bring saplings and payment with them. There is no point in a "return leg": the run leaves by
spirit tree, fairy ring or canoe. Gileth's shop (live wiki `Farming_Supplies`, shared by every
gardener since 2024) sells plant cure, compost, rakes, empty plant pots, watering cans,
trowels and seed dibbers; no spade.

### Woodcutting, Firemaking, Fletching: willows on the riverbank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: willow trees along the river west of the maze, 16 between y 3150 and 3190 and 9 more just north (y 3201–3213) | `pages/wiki/Willow_tree.md` (Locations: "Along the river between Castle Wars and Ardougne") |
| B | drop, burn or fletch on the spot (no station) | `pages/wiki/Woodcutting.md`, `pages/wiki/Firemaking.md` |
| C | transport: canoe station (one stop downriver in a log canoe) | `pages/wiki/Canoe.md` |
| D | bank: Castle Wars bank chest | `pages/wiki/Bank_chest.md`, `pages/wiki/Castle_Wars.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 0 | logs are dropped, lit or fletched beside the tree |
| willow to willow | 1–9 | coordinates: the trees stand 1–9 apart along the bank (e.g. 2481, 3173 / 2483, 3174 / 2481, 3177 / 2483, 3179 / 2485, 3179) |
| fruit tree patch to nearest willow | 4 | coordinates: Gileth (2489, 3179) to willow (2485, 3179) |
| A to C | 11 | coordinates: willow (2485, 3179) to canoe station (2484, 3190) |
| C to D, by canoe | 1 stop, then 51 on foot | wiki text (`Canoe.md`: the Castle Wars stop is next downriver; a log canoe goes one stop) + coordinates: canoe stop (2441, 3134) to chest (2444, 3083) |
| A to D, on foot | about 100 | estimate: straight line 94 from willow (2483, 3177) to the chest; the walk follows the river south and bends to the bridge |

Notes: members (the willows are outside the free area). Willows need Woodcutting 30. A quiet
power-chopping spot: chop, drop or fletch, never bank. Players who want to bank use the willows
right beside Castle Wars instead (`Willow_tree.md`, same location row, x 2443–2467), which are
the Castle Wars loop, not the village's.

### Woodcutting: shaping canoes at the canoe station

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: canoe station tree (chop, shape, float) | `pages/wiki/Canoe_Station.md`, `pages/wiki/Canoe.md` |
| B | the next canoe stop (Castle Wars, the Clocktower, the Chaos Druid Tower, the Stronghold) | `pages/wiki/River_Dougne.md` (Travelling the river) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | by canoe | wiki text: a log canoe goes 1 stop, dugout 2, stable dugout 3, waka any (`Canoe.md`) |
| A to maze entrance | 19 | coordinates: canoe station (2484, 3190) to Elkoy (2503, 3193) |

Notes: members; the River Dougne stops were added on 1 April 2026 (`Canoe.md`, Changes).
Shaping a canoe gives Woodcutting XP (30/60/90/150 for the four canoes, levels 12/27/42/57).
It is transport first; players don't train here. Listed because it is the village's link to
Castle Wars' bank.

### Attack, Strength, Defence, Hitpoints, Prayer, Herblore: hobgoblins in the dungeon

| Point | Station or source | Wiki page |
|---|---|---|
| A | transport: dungeon ladder in the maze, just south of the village | `pages/wiki/Tree_Gnome_Village_Dungeon.md` |
| B | monster drop: hobgoblins, level 28, aggressive, 9 roaming spawns in the eastern room; always drop bones, limpwurt root 22/128 | `pages/wiki/Hobgoblin.md` (Locations, Drops) |
| C | bury bones on the spot (no station) | `pages/wiki/Bones.md` |
| D | bank: Yanille or Castle Wars (by spirit tree to elsewhere, in practice) | `pages/wiki/Yanille_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| spirit tree to A | 13 straight; about 30 walked | coordinates: spirit tree (2542, 3168) to ladder (2533, 3155); the walk goes out through the railing and round the hedges (estimate) |
| A to nearest hobgoblin | 1 | coordinates: ladder arrives at about (2533, 9555); spawn (2533, 9556) |
| A to hobgoblin, mean of 9 spawns | 13 | coordinates: mean of `max(dx, dy)` from the ladder over the roaming spawn list (13.3) |
| A to farthest hobgoblin | 20 | coordinates: spawn (2513, 9569) |
| B to C | 0 | bones are buried where they drop |
| A to D | well over 100 | estimate: out of the maze (see the maze leg below) and about 85–100 more to Yanille bank |

Notes: members. The dungeon also has 3 giant bats (27) and 3 zombies (13, 24). Hobgoblins are
a known limpwurt root source (also in Strength potions); the roots are kept in the inventory
and banked at the end of the trip, not per inventory. Golrie's cell and the hobgoblin room are
quest areas (Waterfall Quest, Roving Elves); after Roving Elves 7 of them sit behind a locked
door that needs a key from Golrie (`Tree_Gnome_Village_Dungeon.md`). The Waterfall Quest's
route through here is quest content, not a loop.

### Attack, Strength, Defence, Hitpoints, Prayer: maze monsters

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: hill giants (28), 3 spawns in the maze; always drop big bones | `pages/wiki/Hill_Giant.md` (Locations: Gnome Maze, 3) |
| B | monster drop: goblins (2, 5), 10 spawns in the maze | `pages/wiki/Goblin.md` (Locations: Tree Gnome Village maze, 10) |
| C | bury bones on the spot (no station) | `pages/wiki/Bones.md`, `pages/wiki/Big_bones.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| spirit tree to hill giants | 21–35 straight | coordinates: spawns (2548, 3147), (2545, 3144), (2507, 3149); real walk longer through the hedges (estimate) |
| spirit tree to goblins | 8–37 straight | coordinates: 10 spawns from (2550, 3166) to (2505, 3176) |
| A to C, B to C | 0 | bones are buried where they drop |

Notes: members. Also in the maze: rats (9), spiders (9), giant rats at the entrance (2), a
bear, an ogre, 2 terrorbirds, 2 wolves (`Tree_Gnome_Village_(location).md`, Monsters, and each
monster's Locations table). Few spawns, spread out; nobody trains here. Hill giants are better
at the Observatory and the Stronghold. Listed because the maze's monsters are what a low-level
player meets on the way in.

### Supplies: Bolkoy's general store

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: general store on the first floor (pots, jugs, shears, buckets, tinderbox, chisel, hammer, bronze pickaxe, bronze arrows, cooked meat) | `pages/wiki/Bolkoy's_Village_Shop.md` |
| B | spirit tree (arrival) | `pages/wiki/Spirit_tree.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A | 14, plus the stairs | coordinates: spirit tree (2542, 3168) to Bolkoy (2528, 3162) |
| A to loose railing | 13 | coordinates: Bolkoy to the railing (2515, 3161) |

Notes: members. Not a skilling loop: a resupply point. It sells the tinderbox and the bucket a
willow chopper or a farmer forgets.

### Getting in and out: the maze

| Leg | OSRS tiles | How measured |
|---|---|---|
| loose railing to maze entrance | 32 straight; about 90 walked | coordinates for the straight line: railing (2515, 3161) to Elkoy (2503, 3193); the walked figure is a guess for the winding hedge path (the wiki's maze map is an image the copy lacks); measure on the live map before building |
| spirit tree to maze entrance | 39 straight | coordinates: spirit tree to Elkoy |
| spirit tree to fruit tree patch | 62 | wiki table (`Closest....md`), as above |

Notes: every loop that starts inside the village crosses the maze. Elkoy's escort is a quick
teleport-like walk once the quest is started; the spirit tree skips it entirely.

### Not loops (checked, nothing to copy)

- No bank, range, furnace, anvil, mine, fishing spot, altar or thieving stall in the village or
  maze. The nearest fishing is the Observatory's rod spots, 5 of them, about 50 tiles west of
  the patch across the river (`Rod_Fishing_spot_(lure,_bait).md`); they belong to the
  Observatory.
- The Battlefield to the north (2520, 3232): quest scenery and Khazard troops; no loop.
- Ballista, orbs, the crumbled wall, the Khazard stronghold: quest only.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/kandarin/tree_hollow.rs`,
`worldgen/transport.rs`, `world.rs`, `creatures.rs`, `types.rs`, `rules/transport.rs`).

- **Fruit tree patch** (fruit tree run): Driftmoor has only `ObjectKind::FarmingHerbPatch`.
  Missing: a fruit tree patch object, fruit tree saplings/seeds, the fruit items, the
  regrowth-of-fruit rule (one fruit per 40 minutes up to six, `Fruit_tree_patch.md`), and a
  **gardener NPC** who protects a patch for a payment and sells farming supplies (compost,
  plant cure, rake, dibber, watering can, trowel, plant pot). Shared with Grand Treehold,
  Hearthcoast, Brimharbour and Leafhaven, whose counterparts have the other fruit tree patches.
- **River, willows and a canoe line west of the town.** `ObjectKind::WillowTree` exists and
  canoes exist as a mechanic (`rules/transport.rs`), but Driftmoor's only canoe line is the
  castle river in Misthalin (`worldgen/transport.rs::CANOES`). There is no river west of Tree
  Hollow and no willows there. Placement and transport data, not a new mechanic, but the river
  is terrain outside the town's bounds: a kingdom-level note (Castle of War to Ardenmoor).
- **Hobgoblin-type monster** (level 28, aggressive, always bones, root drop): no such creature
  in `creatures.rs`. Needs an original name. Its herb-secondary drop (the counterpart's
  limpwurt root) and the potion it makes (the counterpart's Strength potion) are missing too:
  Driftmoor's Herblore has one herb (Sagewort) and one potion (Attack). Shared with any
  Herblore original loop #335 places.
- **Dungeon under the maze:** ladders (`TransportKind::LadderDown`/`LadderUp`), giant bats and
  zombies exist. Placement only.
- **Maze monsters:** hill giants (big bones), goblins, rats, spiders, giant rats, bears, an
  ogre and wolves all exist. Terrorbirds don't; they are optional (2 spawns, no loop needs
  them).
- **Fairy ring south of the maze:** fairy rings exist; none is listed near Tree Hollow
  (`worldgen/transport.rs::FAIRY_RINGS`). Placement, if the owner wants the CIQ-style approach.
- **Spirit tree:** exists, at the counterpart's spot (`SPIRIT_TREES`, 2542, 3170). None.
- **General store on an upper floor:** `GeneralStore` and floors exist. Stock items the
  counterpart sells that Driftmoor lacks: pot, jug, shears, chisel. Minor; not a loop gap.
- **Maze guide** (an NPC who walks you through the hedges) and the **squeeze through the loose
  railing**: optional. `ShortcutKind::Squeeze` exists (cave cracks); a guide NPC does not.

## Bot chatter

Lines are game content: Driftmoor names only (Tree Hollow, Castle of War, Yarrowfort), no OSRS
names, no unnamed new monsters.

Fruit tree patch:

- "patch is just west of the maze"
- "pay the gardener, saves a dead tree"
- "spirit tree then walk out, faster than the maze"
- "forgot my spade lol"
- "gardener sells compost if you need it"

Willows on the riverbank:

- "willows all along the river here"
- "no bank, just drop them"
- "canoe down to castle of war if you want to bank"
- "fletching them here tbh"
- "dropped my axe in the river lol" (reply: "lol")

Canoe station:

- "log canoe gets you one stop"
- "canoe's quicker than walking round the maze"

Dungeon under the maze:

- "ladder's in the hedges south of the village"
- "big goblins downstairs hit harder than they look"
- "keep the roots, bury the bones"
- "got stuck in the maze for 10 min lol"
- "anyone know the way in"

Maze monsters:

- "only 3 giants in here"
- "giants by the observatory are better"
- "just bury them as you go"

General store:

- "shop's up the tree by the spirit tree"
- "store has tinderboxes if you forgot one"
- "ty"

## Notes for #335 and the owner

- **Tree Hollow is close to loopless.** Its real loops are a farming-run stop and a willow
  chop-and-drop spot, both outside the maze, plus a dungeon kill-and-bury spot that leans on a
  monster Driftmoor lacks. It has no bank and the counterpart has none either. #335 could give
  it an original loop that fits a gnome village without copying anything, e.g. a fruit-based
  Cooking or Herblore loop between the patch, a gnome kitchen and the shop, with OSRS-length
  legs. The choice is #335's.
- **Exit side.** Driftmoor's maze opens east onto the road to Khazmouth
  (`tree_hollow.rs`: road from p(320, 656) to p(363, 656)). The counterpart's only way in is
  from the north-west, towards the river, the patch and the canoe station. The town agent
  should decide whether to move the opening; the road east can stay as the approach round the
  outside of the hedges.
- **Kingdom-level terrain note:** the counterpart's loops sit on a river west of the maze.
  Driftmoor has no river there (the Castle of War and Stargazer Observatory lie west with dry
  ground between). Adding a river from Ardenmoor's south to Castle of War is a triage ticket,
  not Tree Hollow's.
- **Sizing table corrections** (`README.md`, Tree Hollow row):
  - Loops (first guess) "~1": closer to **3 real loops** (fruit tree patch, riverbank willows,
    dungeon monsters) plus the canoe station, the maze monsters and the shop as minor ones;
    six sections above.
  - Buildings now "0, none recorded": the worldgen places **four huts** inside three hedge
    rings (`tree_hollow.rs`); they have no recorded roofs, so the measure found none. The
    counterpart has about four to six gnome buildings round the spirit tree, one with an upper
    floor for the shop (estimate; the wiki names only the shop's building).
  - Banks (0) and agents (1) are right.
