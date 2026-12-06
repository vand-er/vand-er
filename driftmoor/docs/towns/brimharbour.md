# Brimharbour (Brimhaven)

Loop sheet for #329. OSRS names appear here only; game content stays original.

**Brimhaven has no bank, no furnace, no anvil and no fishing spot.** It is a pirate port on
north-west Karamja (`pages/wiki/Brimhaven.md`). What it has: the Agility Arena under the town,
a fruit tree patch and a spirit tree patch on its north side with their gardeners and a tool
leprechaun, a gold mine on the peninsula to the north-west, the Brimhaven Dungeon entrance to
the south-west, Moss Giant Island across a rope swing to the west, a range house, a bar, a
restaurant that sells cooked fish, and docks with a boat to Ardougne, a charter ship and a
cart to Shilo Village. The nearest bank is Shilo Village's, reached by that cart (after the
Shilo Village quest) or Ardougne's, by boat. So the town's real loops are the arena, the
farming-run stop, and a few gather-or-kill spots that bank through the cart or the boat.

Coordinates below are OSRS world coordinates from the live wiki (the local copy drops map
widgets): the `data-lon`/`data-lat` of each page's map link or infobox map, read through the
wiki API (`action=parse`), and for multi-pin maps the pin list (`prop=jsconfigvars`).
Distances from coordinates are OSRS steps on open ground: a diagonal counts as one tile, so a
leg is `max(|dx|, |dy|)`, the same measure the wiki's `Closest...` page uses. Where the wiki
gives a walked distance (`Closest....md`) that number wins. Where the walk has to go round
buildings, the peninsula or the jungle, the leg is marked as an estimate.

Key points (live wiki map data):

| Point | Coordinates | Source page |
|---|---|---|
| Town infobox centre | 2760, 3195 | `Brimhaven` |
| Ardougne boat (Captain Barnaby), north docks | 2768, 3227 | `Captain_Barnaby` |
| Charter ship | 2761, 3238 | `Charter_ship` (map pins) |
| Shipwright, Sailing dock | 2763, 3227 | `Shipwright_Steve` |
| Shilo cart (Hajedy), "south of the Brimhaven dock" | 2781, 3214 | `Hajedy`, `Shilo_Village_cart_system` |
| Fruit tree patch (Garth, gardener) | 2765, 3213 | `Fruit_tree_patch`, `Garth` |
| Tool leprechaun | 2773, 3213 | `Tool_Leprechaun` |
| Spirit tree patch (Praistan Ebola, gardener) | 2802, 3203 (gardener 2800, 3205) | `Spirit_Tree_Patch`, `Spirit_tree`, `Praistan_Ebola` |
| Agility Arena entrance (Cap'n Izzy No-Beard and Pirate Jackie the Fruit) | 2809, 3193–3194 | `Brimhaven_Agility_Arena`, `Cap'n_Izzy_No-Beard`, `Pirate_Jackie_the_Fruit` |
| Scarface Pete's mansion (town centre) / its guard | 2771, 3194 / 2774, 3186 | `Scarface_Pete`, `Garv` |
| The Shrimp and Parrot (restaurant, north end of Palm Street) | 2794, 3187 | `The_Shrimp_and_Parrot` |
| Sandy's Sand Corp (south of the restaurant) | 2789, 3175 | `Sandy's_Sand_Corp_(location)` |
| Black Arm Gang hideout | 2810, 3173 | `Grubor`, `Trobert` |
| Dead Man's Chest (bar; bronze axe spawn) | 2795, 3162 | `Dead_Man's_Chest`, `Brimhaven` (Spawns) |
| Davon's Amulet Store (south end of Palm Street) | 2803, 3152 | `Davon's_Amulet_Store.` |
| House portal | 2756, 3178 | `Portal_(Player-owned_house)` |
| Lubufu (old fisherman, by the portal) | 2765, 3169 | `Lubufu` |
| North Brimhaven mine (10 gold, 1 gold ore spawn) | 2733, 3225–3227 | `North_Brimhaven_mine`, `Gold_rocks`, `Gold_ore` |
| South Brimhaven mine (6 gold) | 2743–2744, 3150–3153 | `South_Brimhaven_mine`, `Gold_rocks` |
| Dungeon entrance (Saniboch, 875 coins) | 2743, 3153 (Saniboch 2744, 3152) | `Dungeon_entrance_(Brimhaven_Dungeon)`, `Saniboch` |
| Tribal camp: 4 permanent fires, 5 tribesmen | 2727, 3162–3163 | `Fire` (Permanent fires), `Tribesman` |
| Rope swing to Moss Giant Island | 2706, 3209 | `Ropeswing_(Brimhaven)` |
| Moss Giant Island (5 moss giants) | 2695–2696, 3208–3212 | `Moss_Giant_Island`, `Moss_giant` |
| Shilo cart's other end (Vigroy) / Shilo Village bank | 2834, 2954 / 2852, 2954 | `Vigroy`, `Shilo_Village_bank` |
| Karambwanji spots, Holy Lake | 2799, 3017 | `Fishing_spot_(karambwanji)`, `Holy_Lake` |

## Counterpart street plan

- **A harbour on the north, the town spread south of it, open edges into the jungle.** No
  walls or gates appear anywhere in the wiki text; the town is "a members-only pirate town
  located on north-western Karamja" (`pages/wiki/Brimhaven.md`). Its points span about
  x 2755–2812 and y 3150–3238: some 57 tiles east to west and 88 north to south from the
  charter pier to the amulet store, with the mines, the tribal camp and the rope swing outside
  that to the west.
- **Docks on the north edge** (`Brimhaven.md`, Transportation, Docks, Sailing info): the
  Ardougne boat, the charter ship and the Sailing dock (shipwright, salvaging station, notice
  board) all sit at y 3227–3238. The Shilo cart waits "south of the Brimhaven dock"
  (`Shilo_Village_cart_system.md`).
- **Farming strip just south of the docks**: the fruit tree patch with its gardener and the
  tool leprechaun 8 tiles east of it, and the spirit tree patch in the north-east "near the
  Agility Arena" (`Spirit_tree.md`), "behind" it (`Brimhaven_Dungeon.md`, Transportation).
- **Scarface Pete's mansion in the centre** (`Brimhaven.md`, Buildings: "found in the centre
  of town"), with a guard at its gate and a crude home north of it.
- **Palm Street, the east side's north-south street**, runs from the Shrimp and Parrot
  (2794, 3187) south to Davon's Amulet Store (2803, 3152) (`Brimhaven.md`, intro). Along it:
  Sandy's Sand Corp south of the restaurant, the Dead Man's Chest bar, the Black Arm Gang
  hideout "just east of Dead Man's Chest", and the range house "just below" the hideout. The
  Agility Arena building stands at the street's north-east end (2809, 3194); the arena itself
  is underground, a 45 x 45 grid that lies under the east half of the town.
- **West side**: the house portal (2756, 3178) with Lubufu by it, and Mr. Olbors' house
  entered from a shared garden. West of the town the jungle opens onto the tribal camp's fires
  and the dungeon entrance (south-west), the gold mine on the "horseshoe" peninsula
  (north-west), and the rope swing over to Moss Giant Island (west).
- **Inland**: the road south towards Tai Bwo Wannai, and east past the volcano (2845, 3174)
  to Musa Point.
- I could not check the exact street lines (which lanes join the docks to Palm Street and the
  portal) from the wiki text, and the live map tiles are not in reach of the API. The town
  agent should look at the live map before laying streets.
- For Brimharbour: a quay with three berths on the north, a cart stand and two walled garden
  plots just south of it, a big house in the middle, one long street down the east side lined
  with the restaurant, the sand office, the bar, the gang house and the amulet shop, the arena
  house at its north end, homes and the house portal on the west side, and open jungle edges
  (no wall). Driftmoor's harbour-on-the-north layout already fits; the high street should turn
  north-south on the east side.

## Loops

### Agility: the arena (pay, tag dispensers, trade tickets)

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: arena entrance, pay 200 coins to the entrance clerk, ladder down | `pages/wiki/Brimhaven_Agility_Arena.md`, `pages/wiki/Cap'n_Izzy_No-Beard.md` |
| B | station: the arena, 25 pillars in a 5 x 5 grid joined by obstacles; 24 hold a ticket dispenser, one goes live each minute | `pages/wiki/Brimhaven_Agility_Arena.md` (Mechanics, Obstacles), `pages/wiki/Ticket_Dispenser.md` |
| C | shop: ticket trader, tickets for Agility XP (345 each), vouchers for items | `pages/wiki/Pirate_Jackie_the_Fruit.md`, `pages/wiki/Agility_Arena_Store.md` |
| D | shop: food from the restaurant (herring, cod, tuna, lobster, swordfish) | `pages/wiki/The_Shrimp_and_Parrot.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 0 | coordinates: both NPCs stand at 2809, 3193 in the arena building |
| pillar to next pillar | 11 | coordinates: dispenser pins at x 2761, 2772, 2783, 2794, 2805 and y 9546, 9557, 9568, 9579, 9590 (`Ticket_Dispenser` map pins) |
| one live dispenser to the next | about 35 on average, 88 at most | estimate: random pillar on the 5 x 5 grid, routes run along the obstacles (expected 3.2 pillar-steps x 11); the far corner is 8 steps. Obstacles are slower than walking (4–13 ticks each, `Brimhaven_Agility_Arena.md`, Obstacles) |
| D to A | 15 | coordinates: restaurant (2794, 3187) to the entrance (2809, 3193) |

Notes: members. Entry costs 200 coins every time; logging out throws you out. Each tag gives
Agility XP (30 per 10 levels), a ticket and a voucher. The 8 May 2024 rework dropped the
two-tags-in-a-row rule, but a hotfix the next day put it back for tickets (`Changes`, 9 May
2024). Obstacles have three tiers: anyone, 20 Agility (pressure pads, floor spikes, hand
holds), 40 Agility (spinning blades, darts). Players fill the wait between tags by crossing the
floor spikes or pressure pads (pressure pads give XP twice, then an 8-tick lockout). Failing an
obstacle hurts; the darts drain 2 Agility. No bank: food comes in with you, or from the
restaurant 15 tiles away. The town's main loop and the reason most players come.

### Farming: fruit tree and spirit tree run stop

| Point | Station or source | Wiki page |
|---|---|---|
| A | arrival: house portal, the Ardougne boat, the charter ship or the spirit tree | `pages/wiki/Fruit_tree_patch.md` (Closest teleport), `pages/wiki/Closest....md` |
| B | farming patch: fruit tree patch, gardener beside it (pay to protect; sells plant cure) | `pages/wiki/Fruit_tree_patch.md`, `pages/wiki/Garth.md` |
| C | tool leprechaun (stores tools, notes produce) | `pages/wiki/Tool_Leprechaun.md` |
| D | farming patch: spirit tree patch, gnome gardener beside it (83 Farming) | `pages/wiki/Spirit_Tree_Patch.md`, `pages/wiki/Praistan_Ebola.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| house portal to B | 33 | wiki table (`Closest....md`, Teleports: Teleport to House to the Brimhaven fruit tree patch) |
| charter ship to C | 32 | wiki table (`Closest....md`, Shops: charter ship to tool leprechaun, Brimhaven) |
| spirit tree to charter ship | 49–55 | wiki table (`Closest....md`, Transport) |
| Ardougne boat to B | 14 | coordinates: boat (2768, 3227) to patch (2765, 3213) |
| B to C | 8 | coordinates: patch (2765, 3213) to leprechaun (2773, 3213) |
| B to D | 37 | coordinates: patch (2765, 3213) to spirit tree patch (2802, 3203) |
| D to the arena entrance | 9 | coordinates: (2802, 3203) to (2809, 3194) |

Notes: members. One of the seven fruit tree patches; "commonly used during Farming runs"
(`Brimhaven.md`). Trees bear 6 fruit, one more every 40 minutes. The player plants a sapling
grown from a seed in a plant pot, pays the gardener to protect it, checks health for the XP
and moves on. The spirit tree patch is the same kind of stop for players with 83 Farming; a
grown tree becomes a spirit tree teleport into Brimhaven. A run stop, not a bank loop.

### Mining: gold at the north mine, then cart, boat or teleport to a bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: North Brimhaven mine, 10 gold rocks and 1 gold ore spawn (40 Mining) | `pages/wiki/North_Brimhaven_mine.md`, `pages/wiki/Gold_rocks.md` |
| B | the Shilo cart (10–200 coins; needs the Shilo Village quest) | `pages/wiki/Shilo_Village_cart_system.md`, `pages/wiki/Hajedy.md` |
| C | bank: Shilo Village bank, at the cart's other end | `pages/wiki/Shilo_Village_bank.md` |
| D | the Ardougne boat (30 coins), then the Ardougne banks | `pages/wiki/Captain_Barnaby.md` |
| E | house portal (the way back after banking elsewhere) | `pages/wiki/Portal_(Player-owned_house).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 50 | estimate: coordinates give 48 (2733, 3226 to 2781, 3214); the mine is on a peninsula, so the walk bends round the shore |
| cart arrival (Vigroy) to C | 18 | coordinates: Vigroy (2834, 2954) to the bank (2852, 2954), "west of the Shilo Village bank" (`Shilo_Village_cart_system.md`) |
| A to D | about 37 | estimate: coordinates give 35 (to 2768, 3227) |
| E to A | about 50 | estimate: coordinates give 48 (2756, 3178 to 2733, 3226) |

Notes: members. "If the Shilo Village quest is finished, this is the best place on Karamja to
mine gold. Mine a full load, run to Brimhaven, use the cart system to Shilo Village, deposit the
gold ore, and return to the mine" (`North_Brimhaven_mine.md`). Poison scorpions (level 20, 7 of
them, 2724, 3220) are aggressive to players under combat 41. The cart ride itself is a dialogue
teleport, not a walk. Without the quest, players bank by boat to Ardougne or by teleport and
come back by house portal or the magic whistle. Gold ore goes on to a furnace (none in town;
Shilo has one by its bank).

### Mining: gold at the south mine (not recommended)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: South Brimhaven mine, 6 gold rocks, by the dungeon entrance | `pages/wiki/South_Brimhaven_mine.md` |
| B | the Shilo cart | `pages/wiki/Shilo_Village_cart_system.md` |
| E | house portal | `pages/wiki/Portal_(Player-owned_house).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 66 | estimate: coordinates give 64 (2744, 3150 to 2781, 3214), through town |
| E to A | about 30 | estimate: coordinates give 28 (2756, 3178 to 2744, 3150) |

Notes: members. "Due to its large distance from a bank and few gold rocks, it is not
recommended for any use, even if you have your house in Brimhaven" (`South_Brimhaven_mine.md`).
Listed because the counterpart has it; a shooting star can land here.

### Combat, Slayer and Prayer: the dungeon south-west of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | dungeon entrance, pay the guard 875 coins (or 1,000,000 once); an axe cuts the vines inside | `pages/wiki/Brimhaven_Dungeon.md`, `pages/wiki/Saniboch.md` |
| B | monster drops: moss giants, fire giants, greater and black demons, baby green and red dragons, red, bronze, iron and steel dragons, wild dogs (bones, hides, bars) | `pages/wiki/Brimhaven_Dungeon.md` (Monsters) |
| C | the Shilo cart to the Shilo bank (and the slayer master there) | `pages/wiki/Brimhaven_Dungeon.md` (Transportation) |
| D | house portal | `pages/wiki/Brimhaven_Dungeon.md` (Transportation: "by far the quickest way to get to the dungeon") |
| E | the bronze axe spawn in the bar, for players without an axe | `pages/wiki/Brimhaven_Dungeon.md`, `pages/wiki/Brimhaven.md` (Spawns) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| D to A | about 27 | estimate: coordinates give 25 (2756, 3178 to 2743, 3153) |
| A to C | about 63 | estimate: coordinates give 61 (2743, 3153 to 2781, 3214), through town |
| Ardougne boat to A | about 76 | estimate: coordinates give 74 (2768, 3227 to 2743, 3153); "walk south to the dungeon" |
| E to A | about 54 | estimate: coordinates give 52 (2795, 3162 to 2743, 3153) |

Notes: members. Inside, stepping stones need 12 Agility, deeper vines need 34 Woodcutting, a
56-Agility shortcut leads to the red dragons, and the metal dragon chamber needs a Slayer task.
A cannon works (single-way combat). "The nearest bank ... is Shilo Village bank which can be
reached by using Hajedy's cart" (`Brimhaven_Dungeon.md`). Players fill up on drops and leave by
teleport; nobody walks this loop more than once per trip. Driftmoor already has the dungeon
with most of these monsters.

### Combat and Prayer: Moss Giant Island over the rope swing

| Point | Station or source | Wiki page |
|---|---|---|
| A | shortcut: rope swing, 10 Agility, 3 XP, both ways | `pages/wiki/Ropeswing_(Brimhaven).md` |
| B | monster drop: 5 moss giants (level 42; big bones), 2 slice of cake spawns (45-second respawn) | `pages/wiki/Moss_Giant_Island.md`, `pages/wiki/Moss_giant.md` |
| C | house portal (the way in) | `pages/wiki/Moss_Giant_Island.md` (Transportation) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| C to A | about 52 | estimate: coordinates give 50 (2756, 3178 to 2706, 3209); "run west" |
| A to B | about 10 | coordinates: swing (2706, 3209) to the giants (2695, 3212) give 11 |

Notes: members. A kill-and-bury spot: big bones are buried on the spot for Prayer, the cake
spawns heal, and there are safespots. No bank anywhere near. Poison scorpions on the way catch
low-level players out.

### Not loops (checked, nothing to copy as a loop)

- **Cooking.** The range house below the gang hideout (estimate about 2810, 3166) was "useful
  for cooking caught karambwanji" (`Brimhaven.md`, Buildings), but raw karambwanji can no longer
  be cooked outside a quest step since 10 August 2017 (`Karambwanji.md`, Changes). The tribal
  camp's 4 permanent fires (2727, 3162) cook like any fire (`Fire.md`). There is no bank and no
  raw food source in town, so neither is a loop; keep the range as a kitchen in a home.
- **Karambwanji fishing.** The town page says karambwanji are caught "at several spots south of
  the town", but the spots' own page lists only the Holy Lake south of Tai Bwo Wannai (2799,
  3017), about 200 tiles south (`Fishing_spot_(karambwanji).md`). That loop belongs to the
  Vinewood sheet (#331), not here. Karambwan fishing itself is in north-east Karamja.
- **Shops.** The restaurant sells cooked fish (stock, no loop); the bar sells grog and rum;
  the amulet store buys enchanted amulets (stock 0) and is a selling stop, not a loop.
- **Sailing.** The north dock has a shipwright, a salvaging station, a ledger table and a
  notice board with port tasks (25 Sailing to dock). Driftmoor has no Sailing skill.
- **Travel.** Ardougne boat (30 coins), charter ships, the Shilo cart, the spirit tree, the
  house portal: transport, already partly in Driftmoor (`worldgen/transport.rs`: the
  Ardenmoor ship, the charter stop).
- **Quests and gangs.** The mansion, the gang hideouts, Sandy's office, the totem: quest
  places, no skill loop.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/karamja/brimharbour.rs`,
`worldgen/regions/karamja.rs`, `world.rs` `ObjectKind` and `TransportKind`, `types.rs`
`ItemId` and `Skill`, `creatures.rs`, `shortcuts.rs`, `worldgen/transport.rs`).

Today Brimharbour has a harbour basin with a quay and three piers (charter, ship, fishing),
shore net-fishing spots on the fishing pier, ten plain homes, a warehouse, a pub with a range
and a shop, a tackle shop, an armourer, a small market square with a silk stall, and the
dungeon entrance on a rocky knoll to the south-west. No bank, no farming patch, no agility.

- **Agility arena minigame.** Nothing like it: Driftmoor's only agility object is the log
  balance (`ObjectKind::AgilityLogBalance`). Needs an underground arena of 25 pillars 11 tiles
  apart, obstacles between them in three level tiers (1, 20, 40) with fail damage and the dart
  drain, a live dispenser that moves every minute, an entry fee NPC, tickets and vouchers, and
  a trader who turns tickets into XP and vouchers into items. Big; the town's main loop, so
  #335 or the owner decides whether it is built. For: the arena loop.
- **Fruit tree patch** with saplings (seed, plant pot, watering), fruit regrowth (one per 40
  minutes, six max) and a paid-protection gardener with a small farming shop. Only
  `FarmingHerbPatch` exists. Shared with Tree Hollow, Grand Treehold, Hearthcoast and
  Leafhaven. For: the farming loop.
- **Spirit tree patch** (plant a spirit tree that becomes a teleport, 83 Farming). Driftmoor's
  spirit trees are a fixed network (`SPIRIT_TREES`); none at Brimharbour. Optional; shared with
  Saltmouth's list.
- **Tool leprechaun.** None. Shared with many towns' lists. For: the farming loop.
- **Gold rocks, gold ore.** No gold rock or ore in `ItemId`/`ObjectKind` (copper, tin, iron,
  coal only). Shared with Rimwick, Sandport, Wellspring and others. For: both mine loops.
- **The mine peninsula.** The gold mine sits on a "horseshoe" peninsula north-west of town;
  Driftmoor's Brimharbour clearing (`CLEARINGS`, 462–530 x 596–652) has no mine or peninsula
  near it. Placement plus terrain (a kingdom-level note if it falls outside the town bounds).
- **Cart to Hidden Kraal.** No cart transport kind (`TransportKind` has minecart, canoe,
  glider and others, but no overland cart), and no link between Brimharbour and Hidden Kraal's
  bank. In OSRS it is quest-gated and costs 10–200 coins. This is how every banked loop here
  banks; without it, players bank by the Ardenmoor ship. For: the mine and dungeon loops.
- **Rope swing shortcut and the island.** `ShortcutKind` has climb, ledge and squeeze only, no
  swing over water. There is no island west of Brimharbour, and bog giants (the moss giant
  counterpart, `Cr::MossGiant`) live only inside the dungeon. Needs the swing kind, an island
  (terrain, probably a kingdom note), and a surface spawn of five. For: the island loop.
- **Dungeon entry fee and vines.** Driftmoor's dungeon entrance is a plain cave link; OSRS
  charges 875 coins at the door and blocks the path with vines that need an axe (34 Woodcutting
  deeper in), plus 12-Agility stepping stones. Shared mechanics; optional for the town build.
- **Poison scorpions** near the north mine (level 20, aggressive below combat 41). Driftmoor
  has `Cr::Scorpion` (level 14) without poison. Small; for the mine loop.
- **Arena food shop.** The restaurant sells cooked fish up to swordfish; Driftmoor has only
  shrimps and anchovies cooked. The pub can sell what exists until the fish work lands.
- **Range, fires, ship, charter.** Exist. Placement only.
- **Sailing.** No Sailing skill. Out of scope unless the owner adds it.
- **House portal.** Driftmoor has building plots but no house teleport; owner decides
  (also on Yarrowfort's and Dunerest's lists).

## Bot chatter

Lines are game content: Driftmoor names only (Brimharbour, Hidden Kraal, Ardenmoor), no OSRS
names.

Agility arena:

- "pillar's live again, other side ofc"
- "200 to get in, bring more"
- "spikes while you wait"
- "darts hit me twice lol"
- "need 40 for the blades"
- "trade tickets for xp, not the shop junk"
- "food from the restaurant, its right there"

Fruit and seed patches:

- "patch is just off the docks"
- "pay the gardener, saves a dead tree"
- "leprechaun's next to the patch"
- "tree died lol, forgot to pay"
- "other patch is by the arena"

Gold mine:

- "gold up on the point nw"
- "scorps up there hit hard if youre low"
- "cart's south of the docks, bank at the kraal"
- "no bank here, cart or boat"
- "boat to bank takes forever"

Dungeon:

- "bring an axe for the vines"
- "axe on the table in the bar"
- "875 to get in, worth it"
- "no bank, cart's the closest"

Giant island:

- "swing's out west past the houses"
- "fell off the swing lol"
- "cake on the island, free food"
- "bury as you go"

## Notes for #335 and the owner

- **Sizing table corrections** (`README.md`, Brimharbour row):
  - Loops "~2: the agility arena": closer to **5**: the arena, the fruit and spirit tree run
    stop, gold at the north mine (banked by cart or boat), the dungeon, and Moss Giant Island;
    plus the south mine nobody uses.
  - Buildings now 14: the counterpart's Buildings table lists **11** (arena house, gang house,
    mine tower, crude home, amulet store, bar, Mr. Olbors' house, range house, Sand Corp
    office, Pete's mansion, restaurant) plus the cart stand and dock buildings. About 12 with
    purposes fits.
  - Area now 53 x 48: the counterpart's town points span about **57 x 88** (x 2755–2812, y
    3150–3238), longer north to south than Driftmoor's town, with the mines, camp and swing
    outside that.
  - Banks 0, Driftmoor 0: right. Agents: 1, right.
- **Driftmoor extras the counterpart lacks**: shore net-fishing spots on a fishing pier, a
  tackle shop, an armourer and a silk stall. The tackle shop sells raw shrimps, which is the
  "gathered resources bought from shops" pattern `CODING_STANDARDS.md` rejects; the town build
  should drop that stock. Keeping the net spots is the owner's call (the counterpart has no
  fishing in town).
- **The arena is the big decision.** Without it the counterpart's main loop is gone. OSRS has
  it, so it is allowed; it is one shared-mechanics ticket (pillar grid, moving dispenser,
  obstacle tiers, tickets).
- **Bankless on purpose.** OSRS has no bank here; do not add one. The cart to Hidden Kraal is
  the counterpart's answer, and Driftmoor's Ardenmoor ship already covers the boat.
- **WORLD.md position.** WORLD.md gives 2760, 3178 (the house portal area); the wiki's
  infobox centres the town at 2760, 3195 (the mansion). Either sits inside the town.
- **Terrain notes for triage (not this ticket):** the north-west gold peninsula, Moss Giant
  Island off the west shore, and the tribal camp by the dungeon may fall outside Brimharbour's
  bounds plus margin; the jungle clearing (`CLEARINGS`) would need to grow.
