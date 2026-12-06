# Druidmere (Taverley)

Loop sheet for #305. OSRS names appear here only; game content stays original.

Wiki refs are paths in the local copy (`../osrs-wiki-local/`). The copy has no coordinates, so
positions come from the live wiki's map data for each page (the `{{Map}}` and location-line
coordinates in its wikitext, read through the wiki API on 2026-12-06). Each leg gives the
**lower bound** (straight-line OSRS steps between the two coordinates, a diagonal counting as
one tile) and the **estimate** used for the build (the lower bound plus doors, walls and the lake
in the way). Every leg here is an estimate unless it says otherwise. Dungeon coordinates are
6400 tiles north of the surface ones (OSRS convention), so the ladder at the surface entrance
(2884, 3398) lands at about (2884, 9798).

Key positions (OSRS world coordinates):

| Place | Coordinates | Source |
|---|---|---|
| Herb shop (centre of its footprint, 2895-2902 x 3425-3432) | 2898, 3428 | `Jatix's_Herblore_Shop..md` map polygon (live) |
| Fountains | 2891, 3438 and 2891, 3443 | `Fountain.md`, Taverley row (live map) |
| Druids, 15 spawns across the village | centroid 2895, 3436 (spread 2883-2915 x 3418-3450) | `Druid.md` location line (live) |
| Dungeon entrance (ladder) | 2884, 3398 | `Taverley_Dungeon.md` map pin (live) |
| Obstacle pipe (dungeon) | 2889, 9800 | `Obstacle_pipe_(Taverley_Dungeon).md` (live) |
| Blue dragons, lower level, 9 spawns | centroid 2906, 9788 | `Blue_dragon.md` location line (live) |
| Cauldron of Thunder (dungeon) | 2893, 9831 | `Cauldron_of_Thunder.md` (live) |
| Chaos druids, 6 spawns | centroid 2933, 9849 | `Chaos_druid.md` location line (live) |
| Hellhounds, 13 spawns | centroid 2863, 9837 | `Hellhound.md` (live) |
| Hill giants, 5 spawns | centroid 2908, 9735 | `Hill_Giant.md` (live) |
| Willows, southern Taverley, 20 trees | west group about 2903, 3402; nearest to Falador 2925, 3399 | `Willow_tree.md`, "Southern Taverley" row (live) |
| Tree patch (gardener beside it) | 2936, 3438 | `Alain.md` map (live) |
| Balloon | 2937, 3422 | `Balloon_transport_system.md` (live) |
| Stone circle altar | 2925, 3484 | `Altar_of_Guthix.md` (live) |
| Crumbling wall (Falador west wall, Agility 5) | 2936, 3356 | `Crumbling_wall_(Falador).md` (live) |
| Falador north gate | about 2964, 3394 (estimate: the gap in the north edge of the `Falador.md` map polygon) | `Falador.md` (live) |
| Falador west bank (booths) | about 2946, 3368 (inside its polygon 2943-2950 x 3359-3374) | `Falador_west_bank.md` (live) |
| Burthorpe bank (Rogues' Den entrance) | 2906, 3537 | `Rogues'_Den.md` (live) |

## Counterpart street plan

Taverley is a small open village with **no bank** (`Taverley.md`), sitting between White Wolf
Mountain to the west and Falador to the south-east. There is no square: the focal point is a
pair of **fountains** in the middle, with the druids' long dining hall just west of them. The
**herb shop** stands a few tiles south-east of the fountains, the three tiny druid homes and the
long crystal-chest house to the south and east of it. One main path runs east-west through
the village; the two-handed sword shop sits at its west end near the mountain's foot. The east
side is closed by a **stone wall with a gate** (the "Taverley gate", `Alain.md`), with the tree
patch, its gardener and the balloon just inside it; the road out of that gate runs past a
dwarf's hut to Falador's north gate. North of the village are the witch's house and garden, then
the **stone circle** on its rise (2925, 3484), then the road up to the heroes' guild and
Burthorpe. South of the village is a **lake** ringed by twenty willows, where a druid does the
laundry; the **dungeon ladder** is in the fields south-west of the lake. Edges: the mountain
west, the wall and gate east, open fields and the lake south. Buildings face the main path or
the fountains. Refs: `Taverley.md`, `Fountain.md`, `Crystal_chest.md`, `Witch's_house_(location).md`,
`Stone_circle.md`, `Willow_tree.md`.

## Loops

Taverley has no bank, so every loop that banks ends at Falador's west bank (over the crumbling
wall at Agility 5, or round by the north gate), at Burthorpe's bank to the north, or by
dropping. Two routes to Falador west bank are listed where both are used.

### Herblore: shop potions from the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): Falador west bank | `pages/wiki/Falador_west_bank.md` |
| B | shop: herb shop (vials, vials of water, eye of newt, pestle and mortar) | `pages/wiki/Jatix's_Herblore_Shop..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, over the crumbling wall | ~93 (lower bound 12 + 72 = 84) | coordinates: bank to wall 12, wall to shop 72; estimate adds the bank door and the field hedges |
| A to B, by the north gate | ~100 (lower bound 26 + 66 = 92) | coordinates: bank to north gate 26 (gate position estimated), gate to shop 66 |

Notes: members. Withdraw clean herbs, walk to the shop, buy eye of newt and vials of water
(the shop stocks 750 water-filled vials, so the fountain isn't needed), mix in place, walk back.
The shop also sells packs, so one visit stocks several trips. Herblore itself is unlocked at the
stone circle (`Druidic_Ritual.md`). Round trip about 190 tiles: long, which is why players buy
secondaries in bulk and mix at the bank instead.

### Herblore and combat: druids in the village

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: druids (level 33; herb drop table 26/128, bones always) | `pages/wiki/Druid.md` |
| B | shop: herb shop (vials of water, eye of newt) | `pages/wiki/Jatix's_Herblore_Shop..md` |
| C | station: fountain (refill empty vials) | `pages/wiki/Fountain.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~10 (spawns 0-25 from the shop; centroid lower bound 8) | coordinates: druid spawn centroid to shop centre |
| C to B | ~12 (lower bound 10) | coordinates: south fountain to shop centre, plus the shop door |

Notes: members. Kill druids around the fountains, clean the grimy herbs, buy secondaries and
mix on the spot; bank or drop when full (A to Falador west bank is about the shop's ~93). The
wiki says druids are "sometimes fought for the herbs", chaos druids being better (`Druid.md`).

### Herblore: chaos druids in the dungeon

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): Falador west bank | `pages/wiki/Falador_west_bank.md` |
| B | dungeon entrance (ladder) | `pages/wiki/Taverley_Dungeon.md` |
| C | monster drop: chaos druids (level 13; herb drop table 46/128, 0.45 herbs a kill) | `pages/wiki/Chaos_druid.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, over the crumbling wall | ~70 (lower bound 12 + 51 = 63) | coordinates: bank to wall 12, wall to entrance 51 |
| A to B, by the north gate | ~110 (lower bound 26 + 80 = 106) | coordinates |
| B to C | ~75 (lower bound 51 straight; 73 by the cauldron room) | coordinates: ladder foot to cauldron 33, cauldron to druids 40; the tunnel route is a guess |

Notes: members; first half of the dungeon, no key or Agility needed. The classic low-level
herb source (`Chaos_druid.md`, "commonly killed for their frequent drops of herbs"). Round trip
about 290 tiles, so most players teleport to bank; on foot it is a long loop.

### Prayer and combat: blue dragons

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): Falador west bank | `pages/wiki/Falador_west_bank.md` |
| B | dungeon entrance (ladder) | `pages/wiki/Taverley_Dungeon.md` |
| C | Agility shortcut: obstacle pipe (Agility 70) | `pages/wiki/Obstacle_pipe_(Taverley_Dungeon).md` |
| D | monster drop: blue dragons (dragon bones, blue dragonhide, always) | `pages/wiki/Blue_dragon.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, over the crumbling wall | ~70 (lower bound 63) | coordinates, as above |
| B to C | 5 | coordinates: ladder foot to pipe (lower bound; next to each other) |
| C to D | ~20 (lower bound 17) | coordinates: pipe to blue dragon centroid |

Notes: members. Without 70 Agility the second half needs a key from the jailed explorer and a
long walk round the first half (not measured). Players safespot the dragons by the pillars and
eggs (`Blue_dragon.md`). Bones go to the bank or to an altar elsewhere (the guides send them to
the Wilderness chaos altar or a house altar through the Taverley house portal,
`Ultimate_Ironman_Guide/Prayer.md`); the hides go to the bank for Crafting. Round trip on foot
about 190 tiles.

### Slayer and combat: dungeon tasks

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): Falador west bank | `pages/wiki/Falador_west_bank.md` |
| B | dungeon entrance (ladder) | `pages/wiki/Taverley_Dungeon.md` |
| C | monster drop: hill giants (big bones) | `pages/wiki/Hill_Giant.md` |
| D | monster drop: hellhounds (past the pipe) | `pages/wiki/Hellhound.md` |
| E | monster drop: black demons (past the pipe) | `pages/wiki/Black_demon.md` |
| F | slayer master (Burthorpe) | `pages/wiki/Turael.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~70 | coordinates, as above |
| B to C | ~70 (lower bound 63) | coordinates: ladder foot to hill giant centroid |
| B to D | ~50 (lower bound 5 + 37) | coordinates: ladder to pipe to hellhound centroid; tunnel bends guessed |
| B to E | ~50 (estimate) | black demons spread 2826-2875 x 9763-9801, west of the pipe |
| B to F | ~145 (lower bound 139) | coordinates: entrance (2884, 3398) to the slayer master (2931, 3536) |

Notes: members. The dungeon is a stop on many tasks (blue dragons, hellhounds, black demons,
black knights, lesser demons). Hill giants' big bones are a cheap Prayer source. This loop is
shared with Thornhold's sheet (the slayer master lives there).

### Woodcutting: lake willows

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: willows south of the village (20) | `pages/wiki/Willow_tree.md` |
| B | bank (booths): Falador west bank | `pages/wiki/Falador_west_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, over the crumbling wall | ~58 (lower bound 43 + 12 = 55) | coordinates: nearest willow (2925, 3399) to wall 43, wall to bank 12 |
| A to B, by the north gate | ~70 (lower bound 39 + 26 = 65) | coordinates |

Notes: members (the free-to-play willows west of Falador and at Draynor are the usual F2P
spots). Players chop and drop, fletch or burn on the spot, or bank at Falador. The west group
of willows is about 22 tiles from the east group and 19 from the dungeon ladder.

### Farming: tree patch run

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths): Falador west bank | `pages/wiki/Falador_west_bank.md` |
| B | farming patch: tree patch, gardener beside it (pays to protect) | `pages/wiki/Tree_patch.md`, `pages/wiki/Alain.md` |
| C | transport: balloon | `pages/wiki/Balloon_transport_system.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, by the north gate | ~78 (lower bound 26 + 44 = 70) | coordinates: bank to north gate, gate to patch (through the village gate) |
| A to B, over the crumbling wall | ~97 (lower bound 12 + 82 = 94) | coordinates |
| B to C | ~16 (lower bound 16) | coordinates |

Notes: members. A stop on a tree run, not a repeated loop: plant a sapling, pay the gardener,
leave; check-health and replant hours later. Players arrive by house portal, balloon or
Falador teleport (`Tree_patch.md`).

### Not loops (support and side features)

- **Stone circle altar** (2925, 3484): restores Prayer points, 56 tiles (lower bound) north-east
  of the shop (`Altar_of_Guthix.md`). Supports the dungeon loops.
- **Burthorpe bank**, the alternative to Falador: shop to the Rogues' Den entrance about 115
  (lower bound 109), tree patch about 105 (lower bound 99), over the mountain road
  (`Rogues'_Den.md`). Longer than Falador for every loop above.
- Wheat and cabbage picking south of the village, the crystal chest (key loot, not a skill),
  the two-handed sword shop, the house portal (Construction happens in the house, not the
  village). Oak trees "north of Taverley" (`Oak_tree.md`) have no coordinates on the wiki and
  no bank near; listed for completeness.
- No range, furnace, anvil, spinning wheel, fishing spot or rock in the village (none in the
  `Range.md`, `Furnace.md`, `Anvil.md` location tables for Taverley).

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/asgarnia.rs` `druidmere` and
`druidmere_dungeon`, `creatures.rs`, `items.rs`, `world.rs`, `shortcuts.rs`, `rules/`).

Mechanics and items:

- **Tree patch** (Farming trees: sapling, growth, protection payment to a gardener). Driftmoor
  has herb patches only (`rules/farming.rs`). For: tree patch run.
- **Blue dragonhide** (item, always dropped by blue dragons). Driftmoor's blue dragon drops
  dragon bones and the `DRAGON` table, no hide. For: blue dragons.
- **Pipe or wall-climb shortcut kind.** `ShortcutKind` has climb, ledge and squeeze; a
  pipe (dungeon, Agility 70) and a crumbling town wall (Agility 5) need their own look, or the
  squeeze and climb kinds stand in. For: blue dragons, every Falador-bank leg.
- **Key-locked dungeon gate** (second half of the dungeon behind a key or the pipe). No locked
  door object exists. For: blue dragons and dungeon tasks without the Agility.
- **Pestle and mortar** (shop item). Not in `items.rs`; needed once more secondaries than the
  marsh beetle exist. For: herb shop.
- **Bones on an altar** (offering bones for more Prayer XP). The `Altar` object only restores
  Prayer. For: blue dragons (optional end of the loop).
- **Herb variety.** Driftmoor has one herb (sagewort) and one potion, so druid and wild druid
  drops feed a single potion. The herb drop table is a #335 skill coverage question.

Monsters (the dungeon has wild druids, skeletons, giant spiders, black knights, baby dragons,
hellhounds, blue dragons, black demons; the overworld has druids):

- **Hill giant in the dungeon.** `HillGiant` exists in `creatures.rs` but isn't placed in the
  Druidmere dungeon. For: dungeon tasks (big bones).
- Lesser demons, magic axes, poison scorpions, chaos dwarves, jailer: not in Driftmoor. Combat
  only, no skilling loop needs them.

Town content (the town build places these; no new mechanic needed):

- A **fountain** (`ObjectKind::Fountain` exists): Druidmere has none, only a vial-of-water
  ground spawn.
- A **lake with willows** south of the village (`ObjectKind::WillowTree` exists).
- The **dungeon entrance** position and a balloon stop beside the tree patch (balloon already
  routes to Druidmere in `rules/transport.rs`).
- **Druid level.** Driftmoor's `Druid` is level 13; the counterpart's are 33 (the 13 belongs to
  the chaos druid). The town agent or #335 decides.

Things Druidmere has that the counterpart lacks (owner decides, they may stay as original
content): two cooking ranges, two herb patches west of the village, and a herb shop that sells
clean herbs, seeds and finished potions. Selling herbs and potions from a shop is close to the
"gathered resources bought from shops" pattern in `CODING_STANDARDS.md`; the counterpart's shop
sells only vials, water, eye of newt and a pestle and mortar.

## Bot chatter

In the bot chatter voice (`driftmoor/docs/bot-chatter.md`). Driftmoor names only: Whitehold is
the Falador counterpart, Thornhold the Burthorpe one, wild druids are the dungeon druids,
sagewort and marsh beetles are the herb and secondary, cinderhounds are the hellhounds.

Herblore, shop potions from the bank:

- "no bank here, whitehold west is closest"
- "buy beetles in bulk, saves the walk"
- "shop sells water vials, dont bother with the fountain"
- "anyone know if the herb shop restocks fast"

Druids in the village:

- "druids drop sagewort sometimes, wild ones are better tho"
- "just got 3 herbs in a row from these druids"
- "fountains by the hall if u need to fill vials"

Wild druids in the dungeon:

- "wild druids are just down the ladder, past the cauldron"
- "long walk to bank from here tbh"
- "full inv of grimy, heading out"
- "got binded again lol"

Blue dragons:

- "need 70 agil for the pipe or its a long way round"
- "blues are right past the pipe"
- "safespot behind the rocks"
- "ran out of food lol"

Dungeon tasks:

- "cinderhound task, anyone know the way"
- "giants are south in the dungeon, big bones"
- "slayer master's up in thornhold"

Lake willows:

- "willows by the lake, wall shortcut to bank"
- "just drop them tbh"
- "lf willows that arent taken"

Tree patch:

- "pay the gardener, its worth it"
- "tree patch is by the east gate"
- "balloon lands right next to the patch"

## Notes on the sizing table

- **Loops (first guess)** says ~2 (herb shop and Herblore, dungeon drops). The sheet finds
  seven: shop potions, village druids, wild druids, blue dragons, dungeon tasks, lake willows,
  tree patch. The dungeon loops (wild druids, blue dragons, dungeon tasks) are the long ones;
  the village druid loop is the only short one.
- **OSRS banks 0, banks now 0**: correct. Every banked loop ends in Whitehold's west bank, so
  the Whitehold west district and Druidmere share the leg distances; the kingdom-level ticket
  that places the two towns needs these numbers (crumbling wall to bank 12, wall to herb shop
  72, wall to dungeon entrance 51, all lower bounds).
- **Agents 1**: correct.
- The shared dungeon loops overlap Thornhold's sheet (#306, slayer master) and Whitehold's
  (#299, west bank and its west wall shortcut).
