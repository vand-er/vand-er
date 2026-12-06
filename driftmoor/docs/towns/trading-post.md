# Trading Post (Grand Exchange)

Loop sheet for #302. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). Coordinates are OSRS world
coordinates from the live wiki's map pins (`{{Map}}` and `ObjectLocLine` in each page's
wikitext, fetched 2026-12-06), because the local copy drops the maps.

## Counterpart street plan

- One building, not a town: a big round stone plaza with a pillared pavilion in the middle.
  The pavilion holds an octagonal counter (3163-3167, 3488-3492) with 4 bankers and 4 exchange
  clerks around it, alternating, so every side of the counter has both
  (`Grand_Exchange.md` infobox; `Grand_Exchange_Clerk.md`). A deposit box is there too.
- The plaza is open floor all round the counter, about 50 x 55 tiles with its grounds. The
  pins mark its edges: price experts at the four quarters (3165, 3478 south; 3155, 3480
  south-west; 3156, 3498 north-west; 3173, 3498 north-east), the spirit tree in the north-east
  corner (3185, 3510) and the underwall tunnel in the north-west (3138, 3516 to 3141, 3513).
- Main entrance on the south: a pillared avenue (`Grand_Exchange.md`, "towering pillars at
  the entrance") with the bond seller outside it (3170, 3461). The road runs south past the
  windmill guild (3138-3149, 3444-3454) to the city's west gate and west bank (3185, 3440).
- No town wall of its own. A wall runs past the north-west corner, and the underwall tunnel
  goes under it to the edge village (21 Agility, members; `Underwall_tunnel_(Grand_Exchange).md`).
  The city palace (3212, 3474) and its grounds are east, across open ground.
- Edges: open grass and scattered trees south and south-west of the plaza (wiki: "large patches
  of trees south of the Grand Exchange", `Free-to-play_Woodcutting_training.md`).

Driftmoor today: a 19 x 17 stone plaza with three exchange booths in a row (legacy stamp,
`driftmoor-core/src/world.rs`, "Trading Post Plaza"), no bank. The spirit tree stop
(3185, 3508) and the minecart stop (3140, 3504) in `worldgen/transport.rs` already sit where the
counterpart's spirit tree and tunnel corner are; keep them as the plaza's north-east and
north-west corners.

## Loops

Nearly every loop here is bank-standing or a step from the bank: players come to buy supplies
at the clerk, process them at the counter and sell them back. The legs are short on purpose.

### Fletching, Herblore, Crafting, Cooking, Magic: bank-standing at the counter

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (bankers at the counter) | `pages/wiki/Grand_Exchange.md`, `pages/wiki/Banker.md` |
| B | shop (exchange clerk at the same counter: buy supplies, sell the product) | `pages/wiki/Grand_Exchange_Clerk.md` |
| C | in place: processing from the inventory, no station | `pages/wiki/Free-to-play_Crafting_training.md`, `pages/wiki/Fletching_training.md`, `pages/wiki/Herblore_training.md`, `pages/wiki/Pay-to-play_Magic_training.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 2 | estimate: clerk and banker sit on neighbouring faces of the 5 x 5 counter (clerk polygon 3163-3167, 3488-3492, `Grand_Exchange_Clerk.md` map); bankers answer from 2 tiles away (`Banker.md`) |
| A to C | 0 | wiki text: these methods "do not require any moving, and thus can be performed at the Grand Exchange or in a bank" (`Free-to-play_Crafting_training.md`) |
| C to A | 0 | same |

Notes: what players do here: fletching (arrows, darts, stringing bows), Herblore (cleaning
herbs, unfinished and finished potions), Crafting (cutting gems, leather, stringing amulets,
battlestaves), Cooking combinations (wine, pizzas, pies), Magic (High and Low Level Alchemy,
enchanting jewellery). The trip to the clerk is only when stock runs out. Alchemy targets are
bought at the clerk as notes (`Pay-to-play_Magic_training.md`). Free to play except battlestaves
and enchant above level 1.

### Herblore: potions to the decanter

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (west face of the counter) | `pages/wiki/Grand_Exchange.md` |
| B | shop-like NPC: the herb price expert decants potions to 4 doses (and noted potions) | `pages/wiki/Bob_Barter_(herbs).md`, `pages/wiki/Grand_Exchange.md` (Pricing experts) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 10 | coordinates: standing tile west of the counter (3162, 3490) to the expert's pin (3155, 3480), diagonal steps on open floor |
| B to A | 10 | same |

Notes: potions made at the counter come out in 3 doses; players decant them before selling
(`Herblore_training.md`, Guthix rest decanted "using Bob Barter at the Grand Exchange").
Members.

### Firemaking: fires east of the counter

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (east face of the counter) | `pages/wiki/Free-to-play_Firemaking_training.md` |
| B | open plaza floor east of the counter (fires are lit on the floor; no station) | `pages/wiki/Firemaking.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 1 | wiki text: "the bank is only one tile away from an area a log can be burned" (`Free-to-play_Firemaking_training.md`, `Pay-to-play_Firemaking_training.md`) |
| B along the line | up to 27 | derived: 27 logs and a tinderbox fill the pack, one fire per tile. Tick-perfect players weave and stay within a few tiles of the bank |
| end of line to A | 1 to 12 | estimate: the plaza east of the counter is about 12 tiles across (counter edge x 3167 to the north-east expert at 3173 and the spirit tree at 3185), so lines wrap and end near the bank |

Notes: players carry noted logs and use them on a banker from 2 steps away to unnote a pack
without opening the bank (`Free-to-play_Firemaking_training.md`). Free to play. The easier
version is a straight east-to-west line; the wiki points at the city square for that
(Ashford's sheet). Members can also use a forester's campfire beside this bank
(`Pay-to-play_Firemaking_training.md`); not needed for Driftmoor.

### Cooking (and Firemaking): a fire one step from the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (east face of the counter) | `pages/wiki/Free-to-play_Cooking_training.md` |
| B | station: a fire the player lights with one log (or another player's fire) | `pages/wiki/Free-to-play_Cooking_training.md`, `pages/wiki/Fire.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 1 | wiki text: "step one tile away from the bank clerk and light a fire, then cook at it" |
| B to A | 1 | wiki text: on the east side "after lighting your fire you walk back directly in front of the bank clerk" |

Notes: 26 raw fish, a tinderbox and a log per trip. Called the fastest fire cooking in free to
play (`Free-to-play_Cooking_training.md`). Raw fish are bought at the clerk.

### Woodcutting: trees round the plaza

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: regular trees south and south-west of the plaza | `pages/wiki/Free-to-play_Woodcutting_training.md`, `pages/wiki/Tree.md` |
| B | bank or clerk at the counter (sell the logs as they are cut) | `pages/wiki/Grand_Exchange.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 25 | estimate: the wiki gives no tree pins here; from the counter to the edge of the plaza on the south is about 12 tiles (counter 3488 to the south expert at 3478), and the trees are past it. Measure on the live map before building |
| B to A | about 25 | same |

Notes: level 1, free to play. "Doing so south of the Grand Exchange allows for easily selling
logs as they are cut" (`Free-to-play_Woodcutting_training.md`). `Tree.md` also names the GE
surroundings as a popular spot.

### Woodcutting: yews behind the palace

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 yew trees in the palace grounds (3205, 3503; 3209, 3499; 3222, 3503) | `pages/wiki/Yew_tree.md`, `pages/wiki/Varrock_Palace.md` |
| B | bank (east face of the counter) | `pages/wiki/Grand_Exchange.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 45 (nearest yew) | estimate from coordinates: east standing tile (3168, 3490) to the nearest yew (3205, 3503) is 37 in a straight line of diagonal steps; the walk goes round the palace grounds' wall, so add about 8. The other two yews are 41 and 54 in a straight line |
| B to A | about 45 | same |

Notes: level 60, free to play. The wiki calls it the second-best free yew spot after the edge
village (`Free-to-play_Woodcutting_training.md`), so the player picks: these yews and this bank,
or the edge village's yews and its bank (Edgemere's sheet). The yews stand in Ashford's palace
grounds; the leg is listed here because the bank at the end is this one.

### Cooking: the windmill guild range

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (south face of the counter) | `pages/wiki/Grand_Exchange.md` |
| B | station: the range in the cooks' guild windmill (3138-3149, 3444-3454) | `pages/wiki/Cooks'_Guild.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 40 | estimate from coordinates: south standing tile (3165, 3486) to the guild's east side (3149, 3450) is 36 in a straight line; out the south avenue and along the road adds a few |
| B to A | about 40 | same |

Notes: needs 32 Cooking and a chef's hat (or a Cooking cape) to enter. With the hard city
diary the guild has its own bank 2 tiles from the range (`Pay-to-play_Cooking_training.md`,
Cooks' Guild row), which makes this leg moot for those players. The city's west bank is about
as far (west bank 3185, 3440 to the guild, about 36 in a straight line), so the guild sits
between the Trading Post and Ashford. F2P players also bake redberry pies here with berries
from the bushes outside the city (`Free-to-play_Cooking_training.md`).

### Smithing: buy bars here, smith at the city's west anvils

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop (exchange clerk: buy bars) | `pages/wiki/Grand_Exchange_Clerk.md` |
| B | station: anvils south of the city's west bank (3188, 3421-3426) | `pages/wiki/Varrock_anvil_building.md`, `pages/wiki/Anvil.md` |
| C | bank: the city's west bank | `pages/wiki/Varrock_west_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 66 | estimate from coordinates: counter (3165, 3486) to the anvils (3188, 3424) is 62 in a straight line; the road through the city's west gate adds a few. A one-off supply walk, not part of the loop |
| B to C | 10 | wiki table (`Anvil.md`, "Varrock anvil building, 10 (3 seconds)" from the bank) |
| C to B | 10 | same |

Notes: the loop itself is B to C and back, and it belongs to Ashford's sheet (#298). It is
listed here because the anvils are why players say the GE is "close" (`Anvil.md`: "directly
opposite a bank and close to the Grand Exchange") and because the sizing table guessed it as
one of this town's loops. Free to play.

### Not loops, but things the plaza is used for

- Farming runs start here: buy saplings and payments, then the spirit tree in the north-east
  corner (`Farming_training.md`, `Spirit_tree.md`). Driftmoor's spirit tree stop is already there.
- The underwall tunnel (21 Agility, members) to the edge village's furnace and yews: those
  loops are Edgemere's (#301).

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06.

- **A bank at the Trading Post.** Driftmoor has exchange booths (`ObjectKind::MarketBooth`)
  and bank booths, but no bank booth here. Every loop above needs booths on the counter next
  to the exchange booths. Not a new mechanic; a build need.
- **Unnoting with a note used on a booth from 2 tiles.** Bank notes exist and a booth swaps
  them back (`types.rs`, `ItemStack::noted`). The 2-tile reach of OSRS bankers (`Banker.md`)
  matters for the fire loops only if the counter is built with banker NPCs rather than booths.
  Check during the build; no gap if booths are used.
- **High and Low Level Alchemy, enchant spells** (bank-standing Magic). `spells.rs` has combat
  spells only.
- **Gems and gem cutting, battlestaves, jewellery beyond the amber amulet** (bank-standing
  Crafting). Leather sewing exists (`rules/crafting.rs`); the amber amulet is a shop item only.
- **More than one herb and potion; dose decanting; a decanter NPC** (Herblore loops). Driftmoor
  has one herb chain, sagewort to the 3-dose attack potion (`rules/potions.rs`), and no way to
  merge doses.
- **Cooking combinations** (wine, pizza, pies): no recipes that combine two ingredients in the
  pack. Fire and range cooking exist (`ObjectKind::Fire`, `ObjectKind::CookingRange`).
- **Yew trees and yew logs** (palace yews loop). `rules/transport.rs`: "Driftmoor has no yew or
  magic logs". Trees, oaks and willows exist.
- **A cooks' guild**: a building with a door that checks Cooking 32 and a chef's hat, a range
  inside, and the chef's hat item (windmill range loop). None of these exist.
- **Fletching beyond arrows and the shortbow** (darts, longbows, stringing as its own step)
  would widen the bank-standing loop; arrows and the shortbow already work
  (`rules/fletching.rs`), so this is a nice-to-have, not a blocker.
- Not gaps: firemaking lines (`rules/firemaking.rs` steps west, then east, south, north),
  cooking on a lit fire, the exchange itself (`economy.rs`, 6 slots), the spirit tree and the
  anvils.

## Bot chatter

In the bot chatter voice (`driftmoor/docs/bot-chatter.md`): short, lowercase, flat. Game
content, so only Driftmoor names.

**Bank-standing at the counter**
- "anyone selling feathers"
- "just buy the shafts tbh, cutting them is slow"
- "bank's right there, no point walking anywhere"
- "clicked sell instead of buy lol"

**Potions to the decanter**
- "guy on the south-west corner swaps doses for you"
- "decant before you sell, 3s go for less"
- "np"

**Fires east of the counter**
- "east side, bank's one step from the fires"
- "use the notes on the booth, faster than opening it"
- "my line ran into the counter lol"
- "gl on 50"

**A fire one step from the bank**
- "light one log next to the booth and cook on it"
- "anyone got a fire going, ill cook on yours"
- "fire went out mid inventory lol"

**Trees round the plaza**
- "just sell the logs as you cut them"
- "trees south of the post are never busy"

**Yews behind the palace**
- "yews behind the palace, bank back here"
- "the ones at edgemere are closer tbh"
- "all three cut, hop or wait"

**The windmill range**
- "need the chef hat to get in"
- "door wont open without the hat lol"

**Bars to the anvils**
- "buy bars here, anvils are by the west bank in town"
- "forgot my hammer lol"

## Notes for the owner

- **Sizing row corrections** (the table in `README.md` is not edited here):
  - Loops: 6 in the town (counter bank-standing, decanter, fire line, fire cooking, trees,
    and the yews and windmill range that end at this bank) plus 1 cross-town (bars to Ashford's
    anvils), not ~2.
  - Built area: the counterpart's plaza and grounds are about 50 x 55 tiles (pins from 3138 to
    3185 across and 3461 to 3516 down), against 9 x 9 now. The rebuild needs that footprint;
    the spirit tree stop (3185, 3508) and minecart stop (3140, 3504) already mark its corners.
  - OSRS banks: 1 (4 bankers on the central counter, plus a deposit box). Agents: 1 is right.
- **Shared with other sheets:** the palace yews sit in Ashford's grounds and the anvil loop is
  Ashford's (#298); the tunnel's furnace and yews are Edgemere's (#301). The windmill guild sits
  between this town and Ashford; whichever sheet the owner gives it to, the leg to the other
  bank is about the same (about 36 tiles in a straight line either way).
- The OSRS central counter alternates bankers and clerks on every face. Driftmoor's three
  exchange booths in a row could become a ring of booths, bank and exchange alternating, so
  every face serves both, which is what keeps the A to B leg at 2.
