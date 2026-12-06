# Saltmouth (Port Sarim)

Loop sheet for #303. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). The copy has no map
coordinates, so every coordinate below comes from the live wiki's map data for the named page
(the `mapdata` of object pages such as `Willow tree`, `Bank Deposit Box`, `Copper rocks`, and the
infobox map of NPC pages such as `Gerrant`, `Monk of Entrana`). Read on 2026-12-06.

**How legs are measured.** "Steps" is the OSRS step count between two map coordinates on open
ground: the larger of |dx| and |dy|, because a diagonal step is one tile. Where a building,
fence or the shore bends the walk, a walked figure is given as an **estimate** and marked so.
No leg here was timed in game.

## Counterpart street plan

- No walls, no square. Port Sarim is a strip town on the west shore of a bay, about 50 tiles
  north to south (y 3186 to 3260) and 50 east to west (x 3010 to 3062).
- **The shop street** runs north to south along the west side (x about 3013): from north to
  south the magic shop (3013, 3259), the jewellery shop (3014, 3247), the fishing shop
  (3013, 3226), the food store (3013, 3207) and the jail at the south end (3014, 3186). The
  battleaxe shop (3027, 3249) faces it from the east. Shops face the street, backs to the moor.
- **The docks** fill the east side, facing the water: from north to south the holy-isle jetty
  with the monks and the first deposit box (3045 to 3047, 3234), the Karamja jetty (3028, 3218),
  a sailor's boat (3047, 3204), and the southern docks with the sailing stations, the second
  deposit box (3029, 3210) and the charter ships at the south jetty (3039, 3192).
- **The inn** (3050, 3257) stands at the north-east corner just north of the docks; the
  spirit tree patch (3060, 3258) and a willow stand are east of it on the shore.
- **Roads**: north to the farm and on to Falador (the farm is at 3043, 3294); west to
  Rimmington past the mine (2978, 3239); east along the shore to Draynor Village; south past the
  jail to the willows, the fishing spots and Mudskipper Point (2999, 3122).
- **Edges** are open: fields and the farm fence to the north, moor and the mine pit to the
  west, the shore and its willows to the south and east.

Wiki: `Port_Sarim.md` (Buildings, Other, Transportation), `Port_Sarim_jail.md`,
`Rusty_Anchor_Inn.md` ("just north of the docks"), `Bank_Deposit_Box.md` (Port Sarim row).

## Loops

Port Sarim has no bank (`Bank_Deposit_Box.md`: "There is no bank in Port Sarim"). Every loop
ends at a deposit box, by dropping or burning, or at Draynor's bank to the east (Fenwick, #300).

### Woodcutting (and Firemaking): inn-side willows to the north jetty deposit box

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 4 willow trees east of the inn (3057 to 3062, 3251 to 3254) | `Willow_tree.md` (Southern Port Sarim row), `Free-to-play_Woodcutting_training.md` (Willow) |
| B | bank: deposit box on the holy-isle jetty, by the monks (3045, 3234) | `Bank_Deposit_Box.md` |
| C (alternative) | bank: Draynor Village booths (3091, 3243) | `Bank_Deposit_Box.md`, `Draynor_Village.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 17 to 18 (walked about 19, estimate) | coordinates: nearest willow (3057, 3251) is 17 steps, farthest (3062, 3252) 18; the walk goes round the inn's south side |
| A to C | 29 to 34 (walked about 35, estimate) | coordinates; the road east skirts the fields, so the walk is longer than the steps |

Notes: free-to-play, Woodcutting 30. The F2P woodcutting guide names this exact pair ("trees
just east of the Rusty Anchor Inn ... a nearby bank deposit box just south on the docks next to
the monks") as the quiet alternative to Draynor's willows with their dark wizards. Players
power-chopping burn the logs on the spot instead (Firemaking 30), which needs no store at all.

### Woodcutting, Firemaking, Fishing, Cooking: the south shore (catch, cut, burn, cook)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: small net / bait fishing spot (2996, 3158) | `Fishing_spot_(small_net,_bait).md` ("West of Port Sarim", 2 spots) |
| A2 | resource node: small net / bait fishing spot (2986, 3176) | same |
| B | resource node: willow trees along the south shore, 18 trees from (2987, 3184) to (3028, 3176) | `Willow_tree.md` (Southern Port Sarim) |
| C | station: a fire the player lights beside the tree or spot | `Free-to-play_Firemaking_training.md`, `Free-to-play_Cooking_training.md` |
| D (optional) | bank: deposit box at the southern docks (3029, 3210) | `Bank_Deposit_Box.md` |
| E (supply) | shop: fishing shop (bait, net, rod, feathers) (3013, 3226) | `Gerrant's_Fishy_Business..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 6 | coordinates: spot (2996, 3158) to willow (2999, 3164) |
| A2 to B | 8 | coordinates: spot (2986, 3176) to willow (2990, 3184) |
| B to C | 1 | a fire is lit on the tile the player stands on, next to the tree |
| C to A | 1 to 6 | the fire is lit between tree and spot |
| A to D | 52 (walked about 55, estimate) | coordinates; the path runs north past the jail |
| A2 to D | 43 (walked about 48, estimate) | coordinates |
| B (east end, 3027, 3176) to D | 34 | coordinates |
| E to A | 68 | coordinates; a once-per-session supply trip, not a loop leg |

Notes: free-to-play. Net fishing from level 1 (shrimps, anchovies at 15); bait fishing with a
rod and bait from level 5 (sardines, herring at 10). This is the classic level-1 to 30 spot: the
catch is cooked on a willow fire and dropped, so the store leg is optional. Players who keep the
fish walk to the southern docks' deposit box.

### Fishing: Karamja lobsters by ship to the southern docks deposit box

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: cage / harpoon spots at Musa Point, Karamja (Palmreach's sheet, #328) | `Musa_Point.md`, `Free-to-play_Fishing_training.md` (Lobsters) |
| B | transport: ship, 30 coins each way, Musa Point to Port Sarim; Port Sarim end at the Karamja jetty, sailors at (3028, 3218) | `Captain_Tobias.md`, `Port_Sarim.md` |
| C | bank: deposit box at the southern docks, next to the salvaging station (3029, 3210) | `Bank_Deposit_Box.md`, `Free-to-play_Fishing_training.md` |
| C (older) | bank: deposit box on the holy-isle jetty (3045, 3234) | `Bank_Deposit_Box.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (Karamja side) | see #328 | Palmreach's sheet measures the Karamja walk |
| B (ship) | no walk; one fare | `Captain_Tobias.md` (Pay-fare) |
| B to C | 8 | coordinates: sailors (3028, 3218) to box (3029, 3210) |
| C to B | 8 | same, back to the sailors |
| B to C (older box) | 17 (walked about 20, estimate) | coordinates: (3028, 3218) to (3045, 3234), along the quay |

Notes: free-to-play, Fishing 40 (lobsters), 35 tuna / 50 swordfish with a harpoon. The F2P
fishing guide names this loop: "use the boat to travel to Port Sarim, costing 30 coins one way
... use the Bank Deposit Box next to the Salvaging station". That box was added on 5 November
2025 (`Bank_Deposit_Box.md`, history); before that the jetty box by the monks was used. Bots
should pick the nearer box. The Port Sarim half of this loop is 8 tiles; its weight is the fare.

### Cooking: sardines from the fishing shop, cooked on a fire inside it

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: fishing shop, 200 raw sardines at 10 coins, restocks every tick (3013, 3226) | `Gerrant's_Fishy_Business..md` (Stock), `Free-to-play_Cooking_training.md` |
| B | station: a fire lit on the shop floor | `Free-to-play_Cooking_training.md` ("Fires can be lit indoors using logs from the trees outside") |
| C | resource node: trees outside the shop, for logs | `Free-to-play_Cooking_training.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 2 (estimate) | wiki text: "extremely close proximity"; the shop is a single room |
| B to A | about 2 (estimate) | same |
| B to C | about 5 to 10 (estimate) | wiki text only ("the trees outside"); no tree coordinates on the map data |

Notes: free-to-play, Cooking 1. The cooked sardines are sold back or dropped; no store. The
guide rates it "Very short". It is a shop-sourced loop (spec user story 8).

### Mining: Rimmington mine to the jetty deposit box

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: Rimmington mine, a pit west of the port: copper (2976 to 2979, 3245 to 3248), tin (2984 to 2986, 3235 to 3237), iron (2968 to 2982, 3233 to 3242), gold (2975 to 2977, 3233 to 3234), clay (2986 to 2987, 3239 to 3240) | `Rimmington_mine.md`, `Port_Sarim.md` (Other: "just west of the port") |
| B | bank: deposit box on the holy-isle jetty (3045, 3234) | `Bank_Deposit_Box.md` |
| C (alternative) | bank: Draynor Village booths (3091, 3243) | `Draynor_Village.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A (clay, tin: east edge) to B | 59 | coordinates: (2986, 3235) to (3045, 3234) |
| A (iron) to B | 63 | coordinates: (2982, 3234) |
| A (copper) to B | 67 | coordinates: (2978, 3248) |
| A (gold) to B | 69 | coordinates: (2976, 3233) |
| A to B, walked | 65 to 75 (estimate) | the walk climbs out of the pit and follows the road east along the shop street |
| A (east edge) to C | 105 | coordinates |

Notes: free-to-play. The wiki does not name this loop; it is listed because the jetty box is
the nearest place to store ore from this mine (Draynor and Falador are both over 100 tiles).
Most players drop iron or carry gold to a furnace elsewhere. The mine belongs to Rimwick's
sheet (#304); this row only records the Saltmouth end. A player choosing between this box,
dropping, and a long walk to a real bank is the trade-off spec user story 5 asks for.

### Woodcutting: oaks north of the town to the jetty deposit box

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: oak trees "north of the town buildings, right under the South Falador Farm" | `Oak_tree.md` (Port Sarim), `Free-to-play_Woodcutting_training.md` |
| B | bank: deposit box on the holy-isle jetty (3045, 3234) | `Oak_tree.md` ("a bank deposit at Entrana's dock for easy banking") |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 35 to 45 (estimate) | wiki text only: the live map has no pins for oak trees. The town's north edge is y about 3260 and the farm's south fence about y 3285, so the oaks sit between; measured from (3040, 3272) |

Notes: free-to-play, Woodcutting 15. Named on the wiki, but a minor spot.

### Farming: spirit tree patch, and the farm patches north of the port

| Point | Station or source | Wiki page |
|---|---|---|
| A | farming patch: spirit tree patch east of the port, gardener beside it (3060, 3258) | `Spirit_Tree_Patch.md` |
| B | farming patch: South Falador Farm allotments, flower and herb patches, gardener at (3053, 3305) | `Farming/Patch_locations.md` (South of Falador), `South_Falador_Farm.md` |
| C | bank: deposit box on the holy-isle jetty (3045, 3234) | `Bank_Deposit_Box.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A (grown spirit tree, as a teleport) to B | 47 (walked about 50, estimate) | coordinates: (3060, 3258) to (3053, 3305) |
| C to B | 71 | coordinates |
| C to A | 24 | coordinates |

Notes: members. Spirit tree needs Farming 83. Both are farm-run stops (one visit per growth
cycle), not repeating loops. `Farming/Patch_locations.md` lists the Port Sarim spirit tree as a
way to reach the Falador farm patches. The farm patches belong to Whitehold's sheet (#299);
Saltmouth only owns the spirit tree patch, if Driftmoor ever grows spirit trees.

### Sailing: port tasks, salvage and the southern docks deposit box

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: notice board for port tasks (3030, 3197) | `Port_Sarim.md` (Sailing info), `Notice_board.md`, `Sailing_training.md` |
| B | station: salvaging station (3029, 3205) | `Salvaging_station.md` |
| C | bank: deposit box at the southern docks (3029, 3210) | `Bank_Deposit_Box.md` |
| D | station: port master (3028, 3194) | `Port_Sarim.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 13 | coordinates |
| B to C | 5 | coordinates |
| D to A | 3 | coordinates |

Notes: Sailing is an OSRS skill (released November 2025), not RS3. Port Sarim is one of the
two places with courier tasks until Sailing 10 (`Sailing_training.md`). Driftmoor has no Sailing
skill; listed for completeness and as a gap the owner decides on.

### Not loops, but sources in the town

- **Seagulls** on the docks: the best level 1 to 20 Ranged and melee targets in free-to-play
  (`Free-to-play_Ranged_training.md`, `Seagull.md`). Combat, no store leg.
- **Magic shop**: eye of newt, a Herblore secondary (`Betty's_Magic_Emporium.md`).
- **Food store**: chocolate bars (ground to dust for Herblore) and food (`Food_Store.md`).
- **Jewellery and battleaxe shops**: buy and sell only (`Port_Sarim.md`, Buildings).
- **Rat Pits** below the town: a cat minigame, no skill loop (`Rat_Pits.md`).
- **Mudskipper Point** to the south: an anvil with "little reason to smith here"
  (`Anvil.md`, 182 to 216 tiles to Draynor's bank) and mogres (Slayer). Outside the town.
- No thieving stalls, no range, no furnace, no anvil in the town itself.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` `ObjectKind`, `items.rs`,
`rules/`, `worldgen/regions/asgarnia.rs` `saltmouth()`, `worldgen/transport.rs`).

- **Bank deposit box** (a deposit-only station): Driftmoor has bank booths only. Needed by
  every Saltmouth loop that stores anything: the inn-side willows, the Palmreach ship loop, the
  mine, the oaks. Saltmouth needs two: one on the holy-isle pier and one on the southern docks
  by the Palmreach ship. Without it Saltmouth stays a dead end (spec user story 6).
- **Bait fishing** (fishing rod plus bait, sardines and herring) at a net/bait spot: Driftmoor
  has net spots only (`FishingSpotNet`) and only raw shrimps and anchovies; no rod, bait,
  sardine or herring items. Needed for the south shore loop and the sardine shop loop.
- **Raw sardines in the fishing shop**: Saltmouth's fishing shop exists (sells net, feathers,
  raw shrimps) but needs bait and sardines on a fast restock for the shop cooking loop. A
  one-off for this town once bait fishing exists.
- **Cage and harpoon fishing** (lobster, tuna, swordfish) at Palmreach: the ship loop's
  source. Palmreach's gap (#328); listed so the merged list (#335) counts it once.
- **Gold and clay rocks** at Rimwick's mine: Rimwick's gap (#304); listed for the same reason.
- **Spirit tree farming patch** (grow a spirit tree that then works as a transport): Driftmoor
  farming is herb patches only (`rules/farming.rs`), and its spirit trees are fixed
  transports. Members, Farming 83; low priority.
- **Allotment and flower patches, tool store gardener** at the farm: Whitehold's gap (#299).
- **Sailing** (port tasks, salvaging, notice board): no such skill in Driftmoor. A whole skill,
  not a loop gap; the owner decides whether it is ever in scope.

What already exists and needs no work: willow and oak trees, net fishing spots, fires lit
anywhere (indoors included, `World::light_fire`), the Palmreach ship with a 30-coin fare and the
holy-isle ship (`worldgen/transport.rs`), the charter ships, seagulls, the fishing shop.

Note for the town agent: Driftmoor's Saltmouth puts its 8 net spots on the harbour piers. Port
Sarim has none at the docks; its spots are on the south-west shore beside the willows, about
45 to 55 tiles from the docks. Moving them is the build ticket's call.

## Bot chatter

Inn-side willows to the pier box:

- "willows by the inn are empty this world"
- "box on the pier takes logs, no need to walk to fenwick"
- "just burning them tbh"
- "clicked the box with my axe and deposited it lol"

South shore (catch, cut, burn, cook):

- "spots by the willows, south past the jail"
- "need bait for the rod one, fishing shop has it"
- "fire went out mid inv"
- "burnt like half of these lol"
- "anyone got a tinderbox spare"

Palmreach ship to the southern docks box:

- "box is right by the boat, 8 steps"
- "30gp each way, still worth it"
- "forgot coins for the boat lol"
- "lobs then straight back on"

Sardines in the fishing shop:

- "sardines in the fish shop are 10 each, restocks instantly"
- "just light the fire inside the shop"
- "logs from the trees outside"

Mine to the pier box:

- "mine west of town, box on the pier is the closest"
- "it's like 60 tiles, i just drop iron"
- "gold rocks are in the middle of the pit"

Oaks to the pier box:

- "oaks up north by the farm fence"
- "pier box is fine for oaks"

Spirit tree patch:

- "spirit tree patch east of the inn"
- "farm patches are a short walk north from the tree"

## Notes for the sizing table

- **OSRS banks: 0** is right. There are now two deposit boxes, not one: the holy-isle jetty box
  by the monks and the southern docks box by the sailing stations (added 5 November 2025).
- **Loops (first guess) "~2: dock fishing, the ships"** should read **~6 Saltmouth loops**:
  inn-side willows to the pier box, the south shore catch-cut-burn-cook, the Palmreach ship to
  the docks box, the shop sardines, the oaks, and the mine to the pier box (shared with
  Rimwick); plus the spirit tree patch and Sailing, which are not buildable today. "Dock
  fishing" is not an OSRS loop: Port Sarim's fishing spots are on the south-west shore.
- Agents: 1 is right. No districts.
