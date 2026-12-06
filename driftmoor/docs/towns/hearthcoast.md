# Hearthcoast (Catherby)

Loop sheet for #308. OSRS names appear here only; game content stays original.

Wiki refs are paths in the local copy (`../osrs-wiki-local`). The local copy drops map widgets, so
tile coordinates come from the live wiki's map data for the page named (the `{{Map}}` and
`ObjectLocLine` entries in its source, fetched 2026-12-06). Legs are OSRS steps (a diagonal is
one tile), from the tile a player stands on to the tile they stand on next. "Coords" legs take
the step count between the two standing tiles and add the door detours the street plan forces;
they are estimates good to about 3 tiles. "Guess" marks legs with no coordinate on one end.

Reference tiles used below:

| Place | OSRS tile | Source |
|---|---|---|
| Bank booths | 2807-2811, 3442 (player stands at y 3441) | live `Bank booth` (Catherby locline); building `Catherby bank` map 2809,3442, 7 x 8 |
| Bank deposit box | 2806, 3439 | live `Bank deposit box` (Catherby) |
| Dock deposit box, charter ship | 2796, 3415; ship stop 2795, 3414 | live `Bank deposit box`, `Trader Stan's Trading Post` (Catherby) |
| Small net / bait spots | 2836, 3431 and 2838, 3431 | live `Fishing spot (small net, bait)` (Catherby) |
| Cage / harpoon spots | 2844, 3429 and 2853, 3423 | live `Fishing spot (cage, harpoon)` (Catherby) |
| Big net / harpoon spots | 2846, 3429; 2855, 3423; 2859, 3426 | live `Fishing spot (big net, harpoon)` (Catherby) |
| Fishing shop | polygon 2830-2838, 3440-3449 | live `Harry's Fishing Shop.` |
| Archery shop | 2823, 3443, radius 2.5 | live `Hickton's Archery Emporium.` |
| Candle shop | polygon 2796-2803, 3436-3443 | live `Candle Shop` |
| General store (dock) | 2803, 3432 | live `Arhein's General Goods` |
| Cook's house | 2819, 3451, radius 5.5 ("just north-east of the bank") | live `Caleb` |
| Allotment / herb / flower patches | gardener 2810, 3464; tool leprechaun 2815, 3466 | live `Dantaera`, `Tool leprechaun` |
| Farming shop | 2820, 3462, 4 x 6 | live `Vanessa's Farming shop.` |
| Fruit tree patch | gardener 2861, 3432; tool leprechaun 2863, 3432 | live `Ellena`, `Tool leprechaun` |
| Willows | 2768, 3426; 2771, 3427; 2781, 3427; 2783, 3426; 2786, 3429 | live `Willow tree` (West of Catherby) |
| Yews | 2754, 3433; 2755, 3430; 2757, 3433; 2759, 3427; 2760, 3431; 2765, 3427; 2767, 3452; 2770, 3437 | live `Yew tree` (West of Catherby) |
| Water obelisk | 2844, 3422 (island) | live `Obelisk of Water` |

## Counterpart street plan

- A strip town along the north shore of a south-facing bay, about 60 tiles east to west, with
  one main street running east-west just above the beach. No walls and no square: the bank is
  the centre (`pages/wiki/Catherby.md`, `pages/wiki/Catherby_bank.md`).
- On the north side of the street, west to east: the candle shop (2796-2803), the bank
  (2806-2812), the kitchen with the range "immediately to the east of the bank", the archery
  shop (2823), the fishing shop (2830-2838), then the cliffs of the mountain close the town off
  to the east. The cook's house and the councillor's office sit behind them to the north-east.
- The beach is the whole south edge. The fishing spots are in the shallows at the east end of
  the beach (2836-2859), below the fishing shop. A pier at the south-west (2795, 3414) has the
  charter ship, the dock general store and a deposit box. An island with the water obelisk sits
  offshore to the south-east.
- North of the town, up the slope, is a fenced farming plot (two allotments, flower, herb) with
  its gardener, a tool leprechaun and the farming shop's shed beside it. A fruit tree patch sits
  on the south-east beach under the cliffs.
- To the west the street becomes the road to the knights' castle and the seer village; willows
  line the shore and yews and oaks stand in the woods either side of that road. The edges are
  open: beach, cliffs, fields and woods, never walls.
- Buildings face the street and the sea; the bank's booths run east-west, so its door opens
  south onto the street (inferred from the booth row; the text copy doesn't say).

## Loops

### Fishing: shrimp and sardine spots to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths; deposit box inside) | `pages/wiki/Catherby_bank.md` |
| B | resource node: small net / bait fishing spot (2 positions) | `pages/wiki/Fishing_spot_(small_net,_bait).md` |
| C | shop: fishing shop (sells nets, rods, bait; buys raw fish) | `pages/wiki/Harry's_Fishing_Shop..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (nearer spot, 2836) | 28 | coords |
| A to B (farther spot, 2838) | 30 | coords |
| B to C (sell instead of bank) | 9 | coords, shop door position guessed (south wall) |

Notes: small net (shrimp at 1, anchovies at 15) or rod with bait (sardine at 5, herring at 10).
Spots move between their listed positions every 250-530 ticks (`pages/wiki/Fishing_spots.md`),
so the leg varies by a few tiles. Low-level players usually drop; the fishing shop buys raw fish.

### Fishing: lobster, tuna and swordfish to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Catherby_bank.md` |
| B | resource node: cage / harpoon fishing spot (2 positions) | `pages/wiki/Fishing_spot_(cage,_harpoon).md` |
| C | bank (deposit box on the pier, alternative) | `pages/wiki/Bank_Deposit_Box.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (spot at 2844) | 36 | coords |
| A to B (spot at 2853) | 45 | coords |
| B to C (spot at 2844 to the pier box) | 49 | coords; longer than the bank, so nobody uses it for this |

Notes: lobster pot (lobster at 40) or harpoon (tuna at 35, swordfish at 50). Members. The
classic mid-level bank loop; this and the next loop are why players come to the town
(`pages/wiki/Catherby.md`, Skill training areas).

### Fishing: sharks (and big net fish) to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Catherby_bank.md` |
| B | resource node: big net / harpoon fishing spot (3 positions) | `pages/wiki/Fishing_spot_(big_net,_harpoon).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (spot at 2846) | 38 | coords |
| A to B (spot at 2855) | 47 | coords |
| A to B (spot at 2859) | 51 | coords |

Notes: harpoon (shark at 76) or big net (mackerel 16, cod 23, bass 46, plus junk: casket,
boots, gloves, oyster, seaweed). Sharks are the money loop and one of the few bankable shark
spots (`pages/wiki/Raw_shark.md`).

### Cooking: bank to the range

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Catherby_bank.md` |
| B | station: range, in the kitchen east of the bank | `pages/wiki/Range.md`, `pages/wiki/Pay-to-play_Cooking_training.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 17 | wiki table (`Range.md`, "17 spaces - Catherby - Range in building east of bank"; `Pay-to-play_Cooking_training.md` also gives 17) |

Notes: one of the shortest range-to-bank legs in members' land; fish can be picked up from the
fishers nearby (`Pay-to-play_Cooking_training.md`). The 17 is longer than the straight line,
so both doors face the street: out the bank door, a few tiles east, in the kitchen door.

### Fishing and Cooking: catch, cook on the way, bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: any of the spots above | `pages/wiki/Fishing_spots.md` |
| B | station: the kitchen range | `pages/wiki/Range.md` |
| C | bank (booths) | `pages/wiki/Catherby_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (net spot) | 22 | guess: range tile not on the map data; placed one building east of the bank to fit the 17 above |
| A to B (cage spot at 2844) | 29 | guess, as above |
| B to C | 17 | wiki table (`Range.md`) |

Notes: trains both skills in one trip; the range is on the way from the spots to the bank.

### Woodcutting: willows on the shore to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: willow trees (5), on the beach west of town | `pages/wiki/Willow_tree.md` |
| B | bank (booths) | `pages/wiki/Catherby_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (nearest, 2786, 3429) | 25 | coords |
| A to B (farthest, 2768, 3426) | 43 | coords |

Notes: Woodcutting 30. Usually power-chopped (dropped) instead.

### Woodcutting: yews west of town to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: yew trees (8), west of town along the castle road | `pages/wiki/Yew_tree.md` |
| B | bank (booths) | `pages/wiki/Catherby_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (nearest, 2770, 3437) | 41 | coords |
| A to B (main cluster, 2754-2765) | 46-57 | coords |

Notes: Woodcutting 60. `Pay-to-play_Woodcutting_training.md` lists these 8 yews "with the
Catherby bank easily accessible to the east". The seer village bank is the other choice; that
belongs to Seer's Rest's sheet (#309). Logs can be fletched into longbows while walking.

### Woodcutting: oaks by the castle road

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: oak cluster west of town, by the road to the castle | `pages/wiki/Oak_tree.md` |
| B | bank (booths) | `pages/wiki/Catherby_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 35 | guess: the wiki gives no coordinates for this cluster, only "west of the town, close to the road leading to Camelot Castle"; placed between the willows and the yews |

Notes: Woodcutting 15. A low-level stop on the way to the yews.

### Fletching: arrowtips from the archery shop

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: archery shop (bronze to rune arrowtips, bows, arrows) | `pages/wiki/Hickton's_Archery_Emporium..md` |
| B | bank (booths) | `pages/wiki/Catherby_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 16 | coords, both doors on the street (archery shop door guessed south) |

Notes: one of the few shops that sells arrowtips (`Hickton's_Archery_Emporium..md`), so players
bring headless arrows, buy tips and tip them at the bank. The shop also sells the Fletching
cape at 99.

### Farming: the allotment, flower and herb plot north of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Catherby_bank.md` |
| B | farming patch: two allotments, a flower patch and a herb patch, with a gardener | `pages/wiki/Herb_patch.md`, `pages/wiki/Allotment_patch.md`, `pages/wiki/Flower_patch.md`, `pages/wiki/Dantaera.md` |
| C | tool leprechaun (tool and compost storage) | `pages/wiki/Tool_Leprechaun.md` |
| D | shop: farming shop in the shed beside the plot | `pages/wiki/Vanessa's_Farming_shop..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 29 | coords, plus a detour round the bank (its door faces south, the plot is north) |
| B to C | 4 | coords |
| B to D | 8 | coords |

Notes: the herb patch gets 5-15% more yield after the regional diary (`Herb_patch.md`). In
OSRS this is a stop on a teleport herb run rather than a walk loop; inside the town the bank
leg is the one that matters for seeds and compost.

### Farming: the fruit tree patch on the east beach

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Catherby_bank.md` |
| B | farming patch: fruit tree, with a gardener and a tool leprechaun | `pages/wiki/Fruit_tree_patch.md`, `pages/wiki/Ellena.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 53 | coords, east along the street and down the beach |

Notes: past the fishing spots, under the cliffs. Paid gardener protection.

### Magic: water orbs at the obelisk, out by the cliff grapple

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: water obelisk, on its island | `pages/wiki/Obelisk_of_Water.md`, `pages/wiki/Charge_Water_Orb.md` |
| B | shortcut: grapple from the island to the town shore | `pages/wiki/Shortcuts.md` |
| C | bank (booths) | `pages/wiki/Catherby_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 4 | guess: the shortcut tree is on the island's shore |
| B to C (landing on the beach near 2841, 3427) | 35 | guess for the landing tile, then coords |

Notes: one-way. The island is reached up a ladder from the dungeon under the druid village; the
grapple (36 Agility, 22 Strength, 39 Ranged, or 72 Agility alone) only goes island to shore.
The wiki's fastest method teleports to a different bank and back (`Charge_Water_Orb.md`), so
this town's bank is only the fallback. Magic 56.

### Not loops

- The candle shop, the dock general store and the trader on the pier are shops with no skill
  loop behind them. The town has no furnace, anvil, spinning wheel, mine or stall, so the
  "crafting" in WORLD.md's line for Hearthcoast has no loop in the counterpart.
- Firemaking: the wiki names no firemaking spot here.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` `ObjectKind`, `items.rs`,
`rules/farming.rs`, `rules/fletching.rs`, `shortcuts.rs`, `spells.rs`).

- **Rod / bait fishing spot** (sardine, herring), with a fishing rod and bait. Only
  `FishingSpotNet` exists. For the shrimp and sardine loop.
- **Cage / harpoon fishing spot**, lobster pot and harpoon, and raw and cooked lobster, tuna and
  swordfish (catch and cook levels, burn rates). For the lobster loop.
- **Big net / harpoon fishing spot**, big net, raw and cooked mackerel, cod, bass and shark,
  and the big net's junk drops. For the shark loop.
- **Fishing spots that move** between set positions every 250-530 ticks. Driftmoor's spots are
  fixed. For all three fishing loops.
- **A shop that buys raw fish** at the fishing shop (check whether Driftmoor's specialty shops
  buy their stock back). For the sell-instead-of-bank leg.
- **Bank deposit box** as an object (in the bank and on the pier). None in Driftmoor.
- **Yew trees and yew logs.** Driftmoor has normal, oak and willow trees only. For the yew loop.
- **Longbows** (unstrung and strung, normal to yew). Driftmoor fletches shortbows only. For the
  fletch-while-walking part of the yew loop.
- **Arrowtips past bronze** (iron to rune) sold in a shop. Driftmoor has bronze arrowtips only,
  and Hearthcoast's bowyer stocks no arrowtips. For the fletching loop.
- **Allotment and flower patches**, their seeds and crops. Driftmoor farms herb patches only.
- **Fruit tree patch**, saplings and fruit trees.
- **Tool leprechaun** (farming tool and compost storage) and **gardener protection** payments.
- **Water obelisk, unpowered orbs and the Charge Water Orb spell.** `TransportKind::Obelisk`
  exists, but as travel, not an orb station.
- **Grapple shortcut** (crossbow plus grapple, one-way, with Strength and Ranged
  requirements). `ShortcutKind` has Climb, Ledge and Squeeze only. For the obelisk loop.

## Bot chatter

Lines only; the game uses its own names (Hearthcoast, Seer's Rest, Camlorn). No OSRS names.

Shrimp and sardine spots:
- "bank's just west up the beach"
- "spot moved again"
- "anyone got bait"
- "fishing shop buys raws if ur lazy"

Lobster, tuna and swordfish:
- "lobs to bank, rinse repeat"
- "swordy spot's the one past the shop"
- "forgot my harpoon lol"
- "harpoon spots keep hopping east tbh"

Sharks:
- "sharks are the far spots by the cliff"
- "76 for sharks"
- "big net is all boots and seaweed"
- "gl, the far spot's a trek to bank"

Cooking at the range:
- "range is next door to the bank"
- "burnt another one lol"
- "cook here then bank, it's like 17 steps"

Catch, cook, bank:
- "cooking mine on the way back"
- "range is on the way anyway"

Willows:
- "willows on the beach west"
- "just drop them tbh"

Yews:
- "yews out west on the castle road"
- "anyone at the yews"
- "bank's a fair walk east but fine"
- "seer bank is closer from the west ones"

Oaks:
- "oaks by the road west"

Arrowtips:
- "bowyer here sells tips"
- "ty, only place with rune tips"

Farming plot:
- "patches are up the hill behind the bank"
- "leave ur rake with the tool keeper by the patch"
- "need compost, shed's right there"

Fruit tree:
- "fruit tree's past the fishing spots"
- "pay the gardener or it dies"

Water orbs:
- "grapple off the island, bank's up the beach"
- "need 36 agility for the grapple"

## Notes for the build agent and the owner

- Today's Hearthcoast (`worldgen/regions/kandarin.rs`, `hearthcoast`) already has the right
  shape: one street along the shore, the bank on its north side, a herb patch behind the bank,
  cottages and a beach, and the charter pier at the south-west. Differences from the counterpart:
  the range is in a house **west** of the bank (OSRS: east, 17 tiles); the fishing spots are net
  spots every sixth shore tile along the whole beach (OSRS: a cluster of mixed spots at the east
  end, 28-51 tiles from the bank); there are no yews, no allotments or fruit tree patch, and the
  bowyer sells no arrowtips. The "Candles and Crafts" shop sells crafting supplies the counterpart's
  candle shop doesn't.
- Sizing-table correction: the "Loops (first guess)" cell says ~4. This sheet lists 12 (three
  fishing, two cooking, three woodcutting, fletching, two farming, the obelisk). The headline
  ones are the cage/harpoon and shark spots to the bank, and bank to range. Banks (1), agents
  (1) and districts stand.
- Counterpart table: the reasoning says "fishing and crafting on the bay". Catherby has no
  crafting loop; "fishing and cooking" would be truer. WORLD.md's description has the same word.
- Wider terrain wish (for a triage ticket, not this town): the counterpart has an offshore
  island with the obelisk and a cliff grapple from the shore up toward the druid village; both
  sit outside the town's bounds.
