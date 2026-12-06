# Khazmouth (Port Khazard)

Loop sheet for #314. OSRS names appear here only; game content stays original.

**Port Khazard is a dock town built around one bank chest.** The wiki calls it small,
"containing only five buildings, and most of its content and facilities take place on its
docks" (`pages/wiki/Port_Khazard.md`). Almost every loop starts at the bank chest by the docks:
the fire a few tiles away, the anvil building just west of it, the small mine in the port, the
trawler boat and the charter pier. It has no furnace and no fishing spot. Its one fishing loop
is the trawler minigame.

Coordinates below are OSRS world coordinates from the live wiki (the local copy drops map
widgets): the pin of each object's "Show map" link on its own page (`Bank_chest`, `Fire`,
`Anvil`, `Bank_Deposit_Box`, `Shipwrights'_Workbench`, the rock pages, the NPC pages). Distances
from coordinates are OSRS steps on open ground: a diagonal counts as one tile, so a leg is
`max(|dx|, |dy|)`. Where the walk goes round buildings it is longer; those legs are marked as
estimates. Where the wiki gives a walked distance (the `Anvil` page's Locations table, the
`Closest...` page) that number wins.

Points used below:

| Point | Coordinates | Source |
|---|---|---|
| Bank chest | 2661, 3165 | live wiki, `Bank_chest` (Locations) |
| Deposit box | 2664, 3161 | live wiki, `Bank_Deposit_Box` (Locations) |
| Fire (never goes out, left-click Cook) | 2661, 3158 | live wiki, `Fire` (Permanent fires with cook option) |
| Anvil building (3 anvils) | 2651, 3167 | live wiki, `Anvil` (Locations) |
| Shipwrights' workbench | 2664, 3158 | live wiki, `Shipwrights'_Workbench` |
| Salvaging station | 2665, 3160 | live wiki, `Salvaging_station` map pins |
| Trawler gangplank area (Murphy) | 2668, 3163 | live wiki, `Murphy` (wander area 2665–2671, 3160–3166) |
| Trawler net (rewards) | 2666, 3167 | live wiki, `Trawler_net` |
| Charter ship | 2674, 3143 | live wiki, `Charter_ship` map pins |
| North mine spot (2 tin, 1 mithril) | 2655, 3170 (tin) | live wiki, `Tin_rocks`; mine area 2650–2658, 3166–3174 (`Port_Khazard_mine` map) |
| South mine spot (2 copper, 1 mithril) | 2640, 3154 (copper) | live wiki, `Copper_rocks`; mine area 2637–2645, 3147–3155 |
| West general store | 2641, 3172 | live wiki, `Shop_keeper_(Port_Khazard)` |
| South (east) general store | 2655, 3152 | live wiki, `Shop_keeper_(Port_Khazard)` |
| Khazard Teleport arrival | 2636, 3167 | live wiki, `Khazard_Teleport` |
| Fight Arena mine iron rocks | 2631, 3145 | live wiki, `Iron_rocks` (Fight Arena mine row) |

## Counterpart street plan

- A small port on the south Kandarin coast, south of East Ardougne and north of Yanille, with
  the Fight Arena to the west and the Tree Gnome Village beyond it (`Port_Khazard.md`, map
  table; `Fight_Arena_(location).md`). The town spans about x 2636–2675, y 3143–3174: roughly
  40 tiles east to west and 30 north to south (from the points above).
- **No walls, no square.** The docks are the middle. The bank chest, deposit box, fire,
  workbench, salvaging station and the trawler's gangplank all sit inside about 8 tiles of each
  other at the head of the docks (2661–2669, 3158–3167). That cluster is the town's real square.
- **Docks on the east and south-east**: the trawler's dock by the chest, a smaller dock with the
  rusty-sword dealer (2673, 3150), and the charter pier at the south-east end (2674, 3143), 27
  tiles walk from the chest (`Closest....md`, Shops).
- **Five buildings** (`Port_Khazard.md`, Buildings): the anvil building just west of the chest;
  a northern home with a range near the chest; a southern home with a range; the west general
  store (2641, 3172) at the land side, where the teleport lands (2636, 3167); and the south (the
  wiki also calls it eastern) general store (2655, 3152). Doors face the lanes that run to the
  docks.
- **The mine is inside the town**, in two pockets: north of the anvil building, and on the
  south edge. A larger mine (Fight Arena mine) lies outside, south-west on the road to Yanille.
- The road comes in from the north (Ardougne, the Tower of Life and fairy ring DJP) and leaves
  south-west towards the Fight Arena and Yanille. I could not check from the wiki text whether a
  river or bridge splits the town; the live map tiles were blocked from this session. The town
  agent should look at the live map before laying streets.
- For Khazmouth: lanes from the land side (west, north) all lead down to one open dockside
  yard with the bank chest, the fire and the trawler; small timber buildings round it; piers on
  the east and south-east; open edges, no wall.

## Loops

### Cooking: bank chest to the fire

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: bank chest by the docks | `pages/wiki/Bank_chest.md`, `pages/wiki/Port_Khazard.md` (Bank chest) |
| B | station: the fire that never goes out, left-click Cook | `pages/wiki/Fire.md` (Permanent fires with cook option), `pages/wiki/Port_Khazard.md` (Changes, 14 Sept 2022) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 7 | coordinates: chest (2661, 3165) to fire (2661, 3158), straight south |

Notes: members. The town's best-known loop: "the everlasting fire just a few tiles away" from
the chest (`Port_Khazard.md`). Raw food comes from the bank, not from the town; the trawler
(below) feeds it. The elite Ardougne diary asks for a manta ray cooked here
(`Fishing_Trawler.md`).

### Cooking: the two ranges

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: bank chest | `pages/wiki/Bank_chest.md` |
| B | station: range in the northern home | `pages/wiki/Port_Khazard.md` (Buildings), `pages/wiki/Range.md` |
| C | station: range in the southern home | `pages/wiki/Port_Khazard.md` (Buildings) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 10 | estimate: the wiki puts the northern home by the chest ("because of the fire right next to the bank chest, this house is not recommended"); no range coordinates in the wiki (`Range.md` does not list them) |
| A to C | about 20 | estimate: the southern home is towards the south store (2655, 3152), about 13 south of the chest plus the walk round buildings |

Notes: members. Nobody runs these; the fire is closer and cooks the same. Keep them as kitchen
ranges in homes (a building with a purpose), not as a loop the bots use.

### Smithing: bank chest to the anvil building

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: bank chest | `pages/wiki/Bank_chest.md` |
| B | station: anvil building, three anvils, just west of the chest | `pages/wiki/Anvil.md` (Locations), `pages/wiki/Port_Khazard.md` (Buildings) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 12 | wiki table (`Anvil.md`, Locations: "12 (3.6 seconds)") |

Notes: members. There is no furnace in town, so bars come from the bank. Among the closest
anvils to a bank in the game; the counterpart for "smith a full inventory, bank, repeat".

### Mining: the port mine, bank or deposit box

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: bank chest, or the deposit box 4 tiles from it | `pages/wiki/Bank_chest.md`, `pages/wiki/Bank_Deposit_Box.md` |
| B | resource node: north spot, 2 tin and 1 mithril (plus 2 rocks that never hold ore) | `pages/wiki/Port_Khazard_mine.md` |
| C | resource node: south spot, 2 copper and 1 mithril | `pages/wiki/Port_Khazard_mine.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| deposit box to B (tin) | 15 | wiki table (`Closest....md`, Mining: deposit box to tin rocks) |
| deposit box to C (copper) | 25 | wiki table (`Closest....md`, Mining: deposit box to copper rocks) |
| chest to B | about 12 | estimate: coordinates give 6 (2661, 3165 to 2655, 3170); the deposit-box leg shows the walk is about 6 longer than the straight line (15 against 9) |
| chest to C | about 24 | estimate: coordinates give 21 (to 2640, 3154); same detour as the deposit-box leg (25 against 24) |
| B to the anvils | about 4 | coordinates: tin (2655, 3170) to anvil building (2651, 3167) |

Notes: members. A small mine: two tin, two copper, two mithril in all. The wiki sells it as
"an ideal spot for players in need of tin and copper" with the deposit box close, and points to
the anvil for smithing mined ore with Superheat Item (`Port_Khazard_mine.md`). Mithril needs
55 Mining. A bronze loop needs copper from the south spot and tin from the north spot; they
are about 25 tiles apart (estimate, coordinates 15 apart plus the walk round the town).

### Mining: Fight Arena mine to the port (or to Yanille)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: Port Khazard bank chest | `pages/wiki/Bank_chest.md` |
| B | resource node: Fight Arena mine, 9 iron, 7 tin, 4 clay, 2 copper, 2 mithril, 1 coal | `pages/wiki/Fight_Arena_mine.md` |
| C | bank: Yanille bank (the other choice) | `pages/wiki/Fight_Arena_mine.md`, `pages/wiki/Yanille.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (iron) | about 35 | estimate: coordinates give 30 (2661, 3165 to 2631, 3145); the road bends south-west out of town |
| A to B (coal, 2626, 3133) | about 38 | estimate: coordinates give 35 |
| B to C | about 60 | estimate: coordinates give 52 (iron 2631, 3145 to Yanille bank 2613, 3093, live wiki `Yanille_bank`); the walk enters Yanille by a gate, so add a few tiles |

Notes: members. "A good source for iron ore", "close to the nearby Yanille bank as well as a
deposit box and chest at Port Khazard" (`Fight_Arena_mine.md`). An iron loop that banks at the
port; also the town's only clay and coal. The player picks: chest at the port, or Yanille.

### Fishing (and Cooking): the trawler, then the chest and the fire

| Point | Station or source | Wiki page |
|---|---|---|
| A | minigame: board the trawler at the dock (Murphy), 5-minute voyage | `pages/wiki/Fishing_Trawler.md` |
| B | source: the trawler net on the dock, fish rewards after a voyage (shrimps up to manta ray by Fishing level) | `pages/wiki/Fishing_Trawler.md` (Rewards), `pages/wiki/Trawler_net.md` |
| C | bank: bank chest | `pages/wiki/Bank_chest.md` |
| D | station: the fire | `pages/wiki/Fire.md` |
| E | shop: general stores, for rope, swamp paste and bailing buckets | `pages/wiki/Khazard_General_Store.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| C to A | 7 | coordinates: chest (2661, 3165) to Murphy's spot (2668, 3163) |
| B to C | 5 | coordinates: net (2666, 3167) to chest |
| C to D | 7 | coordinates, as in the cooking loop |
| E (south store) to A | about 15 | estimate: coordinates give 13 (2655, 3152 to 2668, 3163) |

Notes: members, 15 Fishing to get any fish. A round takes about 6.5 minutes; players earn at
least 50 contribution points by bailing, patching leaks (swamp paste), mending the net (rope,
Crafting XP) and chopping a tentacle (axe, Woodcutting XP). The net's collection screen can
bank or drop the fish. The town's only Fishing; it is also how players get the angler outfit.
Fish then go to the fire 7 tiles away: the port's own fish-to-fire loop.

### Construction: bank chest to the shipwrights' workbench (needs Sailing)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: bank chest | `pages/wiki/Bank_chest.md` |
| B | station: shipwrights' workbench, planks into repair kits and hull parts | `pages/wiki/Construction_training.md` (Shipwrights' workbench), `pages/wiki/Shipwrights'_Workbench.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 5 | wiki table (`Closest....md`, Sailing; `Construction_training.md`: "just 5 tiles apart") |

Notes: members, needs the Sailing quest Pandemonium. The closest workbench to a bank without a
Sailing level. Listed because it exists; Driftmoor has no Sailing (see gaps).

### Sailing: the port's dock facilities

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: bank chest and deposit box | `pages/wiki/Port_Khazard.md` (Sailing info) |
| B | station: salvaging station | `pages/wiki/Salvaging_station.md` |
| C | shipwright (NPC), notice board with port tasks | `pages/wiki/Port_Khazard.md` (Sailing info, Port tasks) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 5 | coordinates: chest (2661, 3165) to salvaging station (2665, 3160); 1 from the deposit box |
| A to C (shipwright) | 6 | wiki table (`Closest....md`, Sailing) |

Notes: members, 30 Sailing to dock. Sailing came to OSRS in late 2025; Driftmoor has no Sailing
skill. Out of scope unless the owner adds the skill.

### Not loops (checked, nothing to copy)

- Charter ships, south-east pier, 27 tiles from the chest (`Closest....md`): travel. Driftmoor
  already has a Khazmouth charter stop (`worldgen/transport.rs`, `CHARTER`).
- Rusty-sword dealer on the small dock: identifies swords for coins, no skill.
- Jittery Jim, quests (One Small Favour, Recipe for Disaster), the clue crate by the south store.
- The Fight Arena guards and the ogres to the south-west are combat spots outside the town.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/kandarin.rs::khazmouth`,
`world.rs` `ObjectKind`, `types.rs` `ItemId` and `Skill`, `spells.rs`, `worldgen/transport.rs`).

Today Khazmouth has five plain houses, an inn and a chandlery on a T of streets, a timber dock,
shore net-fishing spots, and a copper, tin and iron mine 30 tiles up the coast road. It has no
bank, fire, anvil or range.

- **Bank chest.** Only `BankBooth` exists. A single booth in a dockside shelter would play the
  same; a chest object is art plus one kind. Shared with other chest towns (Grand Treehold's,
  Thornhold's), so it belongs on the merged list. For: every loop here.
- **Deposit box.** No deposit-only bank object. Already on Edgemere's, Rimwick's and Saltmouth's
  lists. For: the mining loop's 15/25 legs (the chest covers it if the box is missing).
- **Permanent fire.** None needed: worldgen `Fire` objects have no burn-out timer and take
  Cook (`World::light_fire` only times lit fires), as Grubtown's sheet found. Placement only.
- **Anvil, range.** Exist. Placement only.
- **Mithril-tier rocks.** Driftmoor has copper, tin, iron and coal rocks only; no rock, ore or
  bar for the tier above steel (the cobalt and orichalcum tiers exist only as scimitars). For:
  both mines. Shared with Edgemere.
- **Clay rocks.** None (`ObjectKind` has no clay; no clay item). For: the Fight Arena mine.
  Shared with Rimwick.
- **Trawler minigame.** Nothing like it: no boarding-and-voyage minigame, no contribution
  points, no reward net. Needs swamp paste, rope and bailing bucket items too. Big; #335 or the
  owner decides whether it is built or replaced. For: the only Fishing loop.
- **Fish above anchovies.** Only shrimps and anchovies exist (no sardine, tuna, lobster,
  swordfish, shark, sea turtle, manta ray). The trawler's rewards need them; the rod, harpoon and
  cage spot work (spec phase 3) adds most of them.
- **Superheat Item.** No such spell (`spells.rs`). Optional: the port mine is still a plain
  mine-and-bank loop without it.
- **Sailing, shipwrights' workbench, salvaging station.** No Sailing skill (`Skill` has 23
  skills, none of them Sailing). Out of scope unless the owner adds the skill.
- **The Fight Arena mine has no counterpart.** Driftmoor has no arena or mine south-west of
  Khazmouth. It is a resource node on the road to Yarrowfort, so a placement job for the
  Khazmouth or Yarrowfort agent; one should own it.
- **Driftmoor's mine is in the wrong place.** The port's mine is inside the town (two small
  pockets 12 and 24 tiles from the chest); Khazmouth's sits 30 Driftmoor tiles up the coast road
  with 4 each of copper, tin and iron. The town build should move it into town, with the mix the
  counterpart has (2 tin, 2 copper, 2 of the next tier).
- **Driftmoor has shore fishing spots the counterpart lacks.** The counterpart has no fishing
  spot at all. Keep them or not is the owner's call; if the trawler is not built they are the
  only fish source for the fire.

## Bot chatter

Lines are game content: Driftmoor names only (Khazmouth, Yarrowfort), no OSRS names.

Cooking at the fire:

- "fire by the chest never goes out"
- "chest to fire is like 7 steps"
- "burnt a whole inv lol"
- "dont use the house range, fire's closer"
- "anyone selling raw fish"

Smithing at the anvils:

- "anvils just west of the chest"
- "bring bars, no furnace here"
- "forgot my hammer lol"
- "3 anvils, plenty of room"

Mining in the port:

- "tin up north by the anvils, copper down south"
- "deposit box is right by the docks"
- "only 2 tin rocks, someone always on them"
- "iron's out west on the yarrowfort road"
- "bank at the port, yarrowfort's further"

Trawler (if built):

- "anyone for the boat"
- "need 50 points or you get nothing"
- "bring rope and paste, shop sells both"
- "boat sank lol"
- "grab the fish off the net, chest is right there"

## Notes for #335 and the owner

- **Sizing table corrections** (`README.md`, Khazmouth row):
  - Loops (first guess) "~3: cooking on the everlasting fire beside the bank chest, the anvil
    building west of it, the trawler": closer to **5 loops Driftmoor can use** (fire, anvils,
    port mine, Fight Arena mine iron, trawler) plus the ranges, and **2 Sailing loops**
    (workbench, salvaging) that need a skill Driftmoor lacks.
  - Buildings now 7: the counterpart has **5** (`Port_Khazard.md`). Khazmouth has five houses
    plus two shops; the rebuild should drop to about five with purposes (anvil smithy, two homes
    with ranges, two stores) and put the bank chest in the open dockside yard, not a bank hall.
  - Banks: OSRS 1 (the chest; the deposit box doesn't count), Driftmoor 0. Right as written.
    Agents: 1. Right.
- **The trawler is the big decision.** Without it the counterpart's only Fishing loop is gone
  and the fire has no source in town. Options for #335: build a trawler-style minigame (OSRS
  has one, so it is allowed), or keep Driftmoor's shore net spots as the town's fish source and
  accept that this departs from the counterpart.
- **Fight Arena mine** sits between Khazmouth and Yarrowfort; one agent should own it (it banks
  at Khazmouth's chest, so probably Khazmouth's).
- **Terrain to check** (for a triage note, not Khazmouth's ticket): whether the counterpart's
  river and bridge, if there is one, should exist on Driftmoor's map; I could not confirm it
  from the wiki text.
