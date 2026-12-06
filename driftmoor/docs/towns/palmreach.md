# Palmreach (Musa Point)

Loop sheet for #328. OSRS names appear here only; game content stays original.

**Musa Point has one real loop, and it has no bank.** It is a dock, a plantation, a general
store, a pub and one hut. The only skilling players come for is the lobster and harpoon fishing
on the north shore: "the most popular fishing spot for non-members" (`pages/wiki/Musa_Point.md`,
Skill training spots). Every fishing trip ends in one of three ways: drop or cook the catch on a
fire, sell it to the general store, or take the 30-coin boat to Port Sarim and use the deposit
box on the dock there (`pages/wiki/Free-to-play_Fishing_training.md`, levels 40–99). Everything
else here is thin: a banana plantation that pays 30 coins a crate and gives no XP, low-level
monkeys and snakes on the way to the volcano, and the volcano's gold mine and dungeon 50–94 tiles
west, which belong to Driftmoor's Emberpeak. **Palmreach needs an original loop from the skill
coverage ticket (#335)**; see the note at the end.

Coordinates below are OSRS world coordinates from the live wiki's wikitext (the local copy drops
map widgets): `{{Map}}` infobox pins and `LocLine` spawn pins, fetched 2026-12-06. Distances from
coordinates are OSRS steps on open ground: a diagonal counts as one tile, so a leg is
`max(|dx|, |dy|)`. Where the walk bends round the plantation or the volcano slope the real walk
is longer; those legs say so and are marked as estimates. The wiki gives no pin for the boat's
landing tile, so "the dock" is the customs officer's pin (2950, 3151; `Customs_officer`, a 12-tile
square), whom every player leaving by boat must talk to.

## Counterpart street plan

- A small settlement on the north-east tip of the jungle island, about 50 tiles east to west
  (x 2903–2955) and 40 north to south (y 3142–3181), measured from the pins below. Centre (2904,
  3162) (live wiki, `Musa Point` infobox map).
- **No streets, no square, no wall.** The wiki names no road or gate inside the settlement;
  it is a handful of buildings round the plantation. The only gate is on the road west to
  Brimhaven, the members' boundary ("Members can enter via the gate to the east from
  Brimhaven", `Musa_Point.md`, Transportation).
- **East: the dock.** The ships from Port Sarim land here (customs officer at 2950, 3151), the
  charter crew stands at the pier (2954, 3156; `Trader_Crewmember`), and the Sailing dock sits
  "east of the plantation" (`Musa_Point.md`, Sailing info).
- **Next to the dock, west of it: Luthas's hut** (2939, 3154; `Luthas`), with the banana crate
  outside. A man stands south of it (2941, 3145; `Man`, Musa Point version).
- **Middle and north: the banana plantation,** 33 trees in rows three tiles apart, x 2906–2930,
  y 3155–3170 (live wiki, `Banana tree` spawn pins). It is the biggest thing in the settlement.
- **South, facing the plantation: the pub,** an L-shaped building x 2918–2931, y 3142–3148
  (live wiki, `Karamja Wines, Spirits, and Beers.` polygon), "across from" the plantation
  (`Banana_plantation.md`), with a well outside.
- **South-west: the general store** (2905, 3149; `Karamja General Store`, 5-tile square),
  "west of the boat" (`Musa_Point.md`, Buildings).
- **North shore: the fishing spots,** three cage/harpoon and three net/bait spots on adjacent
  tiles at (2923–2926, 3179–3181) (live wiki, `Fishing spot (cage, harpoon)` and `Fishing spot
  (small net, bait)` pins), "north of the banana plantation" (`Karamja_Diary.md`, easy task 7).
- **West: the jungle and the volcano.** Snakes and monkeys between the store and the volcano
  (x 2873–2889), the volcano itself centred on (2845, 3174) with its entrance rocks on top at
  (2856, 3168) (`Karamja_Volcano`, `Rocks_(Karamja_Volcano)`).
- **Edges:** the sea on the north and east, jungle on the south and west. Nothing is fenced in
  the wiki's text. For Palmreach: a pier on the east, a hut by it, a plantation filling the
  middle with the pub and store on its south side facing it, the fishing shore to its north, a
  path off west into the jungle. No wall, no square.

## Loops

### Fishing: lobsters, tuna and swordfish, banked by boat

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 cage/harpoon spots (lobster at 40 with a lobster pot; tuna at 35 and swordfish at 50 with a harpoon) | `pages/wiki/Fishing_spot_(cage,_harpoon).md` (Locations: Musa Point, 3), `pages/wiki/Fishing_spots.md` |
| B | the dock: talk to the customs officer, pay 30 coins, sail to Port Sarim | `pages/wiki/Customs_officer.md`, `pages/wiki/Musa_Point.md` (Transportation) |
| C | the Port Sarim ships (Captain Tobias and the two seamen, 30 coins back) | `pages/wiki/Port_Sarim.md`, `pages/wiki/Captain_Tobias.md` |
| D | bank: the deposit box on Port Sarim's south docks, "next to the Salvaging station" | `pages/wiki/Bank_Deposit_Box.md` (Port Sarim, 2 boxes), `pages/wiki/Free-to-play_Fishing_training.md` |
| (D') | bank: Draynor Village bank (booths), the nearest full bank, for players who want one | `pages/wiki/Draynor_Village.md`, `pages/wiki/Draynor_bank.md` |
| (tools) | shop: lobster pots and harpoons are sold in Port Sarim's fishing shop, not on the island | `pages/wiki/Gerrant's_Fishy_Business..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 28–30 | coordinates: spots (2923–2926, 3179–3181) to the customs officer (2950, 3151); the walk goes round the east end of the plantation past the hut (estimate 30–32) |
| B to C | 0 (boat) | the crossing is a paid ship ride, not a walk |
| C to D | 8 | coordinates: ships (3028, 3218; `Captain_Tobias` and `Seaman_Lorris` pins) to the south-docks deposit box (3029, 3210) |
| C to D' | 60 | coordinates: ships to Draynor bank (rectangle at 3093, 3243; `Draynor_bank` map), the walk up the road through Port Sarim (estimate 65–70) |
| round trip, deposit box | about 76 walked + 2 boat rides + 60 coins | A to B to C to D and back |

Notes: free-to-play. The wiki's best Fishing method from 40 to 99 for free players. Lobsters
40–50 Fishing, then harpoon tuna and swordfish ("17,550 XP an hour", `Free-to-play_Fishing_training.md`).
The bank leg is the price of the spot: two boat rides and 60 coins a trip. That is why the
wiki's own alternatives are to sell, cook or drop instead (the next three loops). The spots
share their three tiles with the net/bait spots below, so six spots stand on one short stretch
of shore. Members have more ways to bank (teleport jewellery, a charter ship from the same
dock), all teleports or ships rather than walks; the jewellery teleport lands at (2918, 3176),
5–8 tiles from the spots (`Amulet_of_glory`, teleport pins).

### Fishing: sell the catch at the general store

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: the cage/harpoon spots | `pages/wiki/Fishing_spot_(cage,_harpoon).md` |
| B | shop: the general store, which buys anything | `pages/wiki/Karamja_General_Store.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 30–32 | coordinates: spots to the shop keeper (2905, 3149); the plantation (x 2906–2930, y 3155–3170) is in the straight line, so the walk goes round its west end (estimate about 35–40) |

Notes: free-to-play. "Less walking and coins, more experience per hour: sell fish at the Karamja
General Store" (`Free-to-play_Fishing_training.md`). The store "almost always has cooked and
uncooked fish due to the fishing pier nearby" (`Karamja_General_Store.md`): other players' fish
are always on its shelves. Burnt fish can be sold for 0 coins, which is quicker than dropping
them one at a time.

### Fishing, Cooking, Woodcutting, Firemaking: catch, chop, cook on a fire

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: the cage/harpoon spots | `pages/wiki/Fishing_spot_(cage,_harpoon).md` |
| B | resource node: trees "near the charter ship" / "at the entrance to Musa Point"; dead trees on the volcano rim (logs, 25 Woodcutting XP, same as a normal tree) | `pages/wiki/Free-to-play_Fishing_training.md`, `pages/wiki/Free-to-play_Cooking_training.md`, `pages/wiki/Musa_Point.md`, `pages/wiki/Dead_tree.md` |
| C | a fire lit on the shore by the spots (no range anywhere: "There is no permanent cooking location") | `pages/wiki/Free-to-play_Cooking_training.md` (Level 1 tuna; "Musa Point spot", Very long), `pages/wiki/Fire.md` |
| (tools) | shop: tinderbox, 1 coin at the general store | `pages/wiki/Karamja_General_Store.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 0–3 | the fire is lit beside the spots |
| B (trees by the dock) to C | about 25–30 | estimate: the wiki gives no pins for these trees; they stand by the charter crew (2954, 3156) and the dock, which are 28–30 from the spots |
| B (dead trees on the volcano rim) to C | about 65 | estimate: the volcano entrance rocks (2856, 3168) to the spots are 69; the rim trees are a little east of it |

Notes: free-to-play. The standard way to train Cooking on lobsters (40), tuna (30, "power-fishers
... often drop them ready to be picked up and cooked") and swordfish (45). In busy worlds other
players keep fires going. Cooked fish is then dropped, sold to the store, or banked by boat; an
axe can be wielded to save a slot. This is the loop that keeps the shore busy.

### Fishing: small net and bait

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 small net / bait spots (shrimps and anchovies by net; sardines and herring by rod and bait) on the same tiles as the cage spots | `pages/wiki/Fishing_spot_(small_net,_bait).md` (Locations: Musa Point, 3) |
| B | drop, cook on the fire, or sell at the store / bank by boat as above | as above |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to store | 30–32 | coordinates, as above |
| A to dock | 28–30 | coordinates, as above |

Notes: free-to-play. Nobody comes to the island for these; they are there because the spots
are. Listed so the net/bait spots stay beside the cage/harpoon ones.

### Not a skill: bananas for the plantation owner

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 33 banana trees, 5 bananas each, x 2906–2930, y 3155–3170 | `pages/wiki/Banana_plantation.md`, `pages/wiki/Banana_tree.md` |
| B | the crate outside Luthas's hut (2939, 3154): 10 bananas pays 30 coins | `pages/wiki/Luthas.md`, `pages/wiki/Banana_plantation.md` |
| (C) | members: bananas into baskets (5 each), teleport out to bank | `pages/wiki/Money_making_guide/Picking_bananas.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 9–33 (mean 21) | coordinates: the 33 banana tree pins to Luthas's pin |
| B to dock | 11 | coordinates: Luthas (2939, 3154) to the customs officer (2950, 3151) |
| teleport arrival to A | 6–21 (mean 14) | coordinates: jewellery teleport pin (2918, 3176) to the trees |

Notes: free-to-play. No XP. The wiki calls it "useful if a player forgot their money and cannot
go back from the island" and "not recommended ... as a money maker" (`Banana_plantation.md`).
It is also how Pirate's Treasure smuggles rum past the customs officer. Listed because it is
the town's signature and an obvious hook for #335's original loop; the members' basket method
is a money maker, not a skill.

### Attack, Strength, Defence, Prayer: monkeys and snakes on the path west

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: 3 monkeys, level 3, near the volcano (monkey bones, 5 Prayer XP) | `pages/wiki/Monkey_(monster).md` (Locations), `pages/wiki/Musa_Point.md` (Skill training spots) |
| B | monster drop: 4 snakes, level 5 | `pages/wiki/Snake.md` (Locations: Musa Point) |
| C | bury bones on the spot | `pages/wiki/Prayer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| store to A | 26–32 (mean 29) | coordinates: shop keeper (2905, 3149) to the monkey pins (2873–2879, 3148–3161) |
| store to B | 16–30 (mean 24) | coordinates: shop keeper to the snake pins (2875–2889, 3146–3164) |
| dock to A | 71–77 | coordinates |

Notes: free-to-play. The wiki calls it "a good training spot, as well as a Prayer spot" for
low-level players: kill and bury, no bank. The man in town has had no Attack option since 2015
(`Man.md`, Changes), so there is nothing to fight inside the settlement.

### Attack, Strength, Defence: scorpions and imps on the volcano

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: 7 scorpions, level 14, on the volcano slopes | `pages/wiki/Scorpion.md` (Locations: Karamja Volcano) |
| B | monster drop: 8 imps, level 2, round the volcano (beads, random junk) | `pages/wiki/Imp.md` (Locations: Karamja Volcano) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| store to A | 35–62 (mean 45) | coordinates: shop keeper to the scorpion pins (2843–2870, 3156–3180) |
| store to B | 46–73 (mean 60) | coordinates: shop keeper to the imp pins (2832–2859, 3163–3186) |

Notes: free-to-play. The wiki warns low levels away from "the north-western part of the island
around the volcano". These belong to the volcano (Driftmoor's Emberpeak), not the town.

### Mining, (Crafting): gold under the volcano

| Point | Station or source | Wiki page |
|---|---|---|
| A | the rocks on top of the volcano, climb down (aggressive level 22 skeletons and giant bats where you land) | `pages/wiki/Rocks_(Karamja_Volcano).md`, `pages/wiki/Crandor_and_Karamja_Dungeon.md` |
| B | resource node: 4 gold rocks, "the second largest gold mine in free-to-play" | `pages/wiki/Karamja_Volcano_mine.md`, `pages/wiki/Gold_rocks.md` (Locations) |
| C | bank: by boat to Port Sarim's deposit box, as the fishing loop | `pages/wiki/Bank_Deposit_Box.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| dock to A | 94 | coordinates: customs officer (2950, 3151) to the rocks (2856, 3168); uphill round the cone, estimate 100 |
| store to A | 49 | coordinates |
| A to B | 8–12 | coordinates: the landing underground taken as (2856, 9568), the rocks plus the usual 6,400 dungeon offset (estimate), to the 4 gold pins (2859–2863, 9576–9580) |

Notes: free-to-play, but "rarely used due to its distance to a bank" (`Karamja_Volcano_mine.md`).
Members bank at Mor Ul Rek instead, which needs the fire cape. The same dungeon has lesser
demons (level 82) and skeletons further in, and the hidden wall to Crandor after Dragon Slayer
I. In Driftmoor the volcano is Emberpeak, an area with no ticket of its own; listed here so the
loop is not lost.

### Fishing (members, outlying): karambwans south of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | fairy ring DKP (2900, 3111) | `pages/wiki/Fairy_ring.md` |
| B | resource node: karambwan spots "just north of the fairy ring", which never move; karambwan vessel baited with karambwanji, 65 Fishing, Tai Bwo Wannai Trio | `pages/wiki/Fishing_spot_(karambwan).md`, `pages/wiki/Pay-to-play_Fishing_training.md` (65–99) |
| C | bank: through the ring to Zanaris, then the bank there | `pages/wiki/Zanaris.md`, `pages/wiki/Zanaris_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 8–28 | coordinates: ring to the spot pins (2899–2928, 3112–3119) |
| town centre to B | 43–50 | coordinates: (2904, 3162) to the spots |
| A to C | 0 (ring) + 29 | ring jump, then coordinates: Zanaris ring (2412, 4434) to the bank (2383, 4459) |

Notes: members, quest-locked. The wiki places them "south of Musa Point", but players reach them
by fairy ring, never through the town; the bait comes from the lake by Tai Bwo Wannai. This is
Vinewood's (#331) or the skill coverage ticket's to claim; listed so it is counted once.

### Not loops (checked, nothing to copy)

- The pub sells beer, wine and rum: Pirate's Treasure, not a skill.
- The well outside the pub: Driftmoor has wells (`ObjectKind::Well`); scenery here, no loop
  needs it.
- Item spawns (a knife, rope, jug and banana in the store, an air rune behind the hut, seaweed
  north of the volcano at 2864, 3195): single spawns, not sources.
- Bull sharks off the north shore and the port task board: Sailing content (10+ Sailing). Driftmoor
  has no Sailing skill.
- The charter ships: transport, not a loop.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/karamja/palmreach.rs`,
`worldgen/regions/karamja.rs`, `worldgen/transport.rs`, `world.rs` `ObjectKind`, `types.rs`
`ItemId`, `creatures.rs`, `economy.rs`).

What Palmreach has now: a planked jetty and pier on the east (the Saltmouth ship lands at its
end, fare 30), a street, "Palmreach Supplies" (tinderbox, knife, net, spade, bronze axe and
pickaxe, hammer, vial, baguette), "The Driftwood Tap" pub with a **cooking range** inside, four
cottages, a fenced plantation of ordinary choppable trees, and up to 5 net spots on the
**south** beach. Shops buy any item. Scorpions and a slag mine (iron, coal, copper) sit at
Emberpeak's east foot between the town and the volcano.

- **Cage/harpoon fishing spot** (the main loop): no `ObjectKind` for it, and no lobster pot,
  harpoon, raw or cooked lobster, tuna or swordfish items. Shared with Hearthcoast and Saltmouth
  (#308, #303 reports). Driftmoor has only `FishingSpotNet`.
- **Bait on the net spot** (net/bait loop): rod, bait, sardines and herring. Shared with Saltmouth
  and others.
- **A deposit box at Saltmouth's docks, about 8 tiles from where the Palmreach ship lands**
  (the main loop's bank). Driftmoor has no deposit box object at all; Saltmouth's sheet (#303)
  asks for the same box.
- **Harpoons and lobster pots for sale at Saltmouth's fishing shop** (tools for the main loop).
  Placement once the items exist; not on the island (Palmreach Supplies should not sell them).
- **Trees by the dock** (fire loop): plain `ObjectKind::Tree` is right (a dead tree is a normal
  tree with another look). A placement job: a few trees near the pier.
- **Banana trees and a crate** (plantation): a pickable tree with 5 bananas that regrow, a banana
  item and a crate NPC that pays 30 coins for 10. Today the plantation is ordinary trees you can
  chop, which is wrong for the place. The pay-out is not a skill, so the owner may keep only the
  pickable trees as scenery and food.
- **Monkey bones** (monkeys loop): Driftmoor's `Cr::Monkey` (level 3) drops plain bones; the
  counterpart's drop monkey bones (5 Prayer XP vs 4.5). Small; optional.
- **Placement of monkeys and snakes on the path west**, 16–32 tiles from the store. Today the
  nearest monkeys are about 50 tiles south (`wildlife`, t(590, 715)) and there are no snakes near.
  Also Driftmoor's `Cr::Snake` is level 24; the counterpart's snake is level 5 (a second, weaker
  snake or a level change; noted for #282).
- **Imps on Emberpeak** (volcano loop): `Cr::Imp` exists; none are placed there. Scorpions are.
- **Gold rocks, gold ore** (volcano mine): shared gap (#301, #304, #319, #321 reports). The
  Emberpeak caves have skeletons and lesser demons already but no gold. Emberpeak has no ticket:
  the owner or #335 decides who places it.
- **Karambwan spot, vessel, karambwanji and a ring by it** (outlying members loop): none exist;
  there is no fairy ring near (2900, 3111) and no hub with a bank behind the rings. Belongs to
  Vinewood (#331) or #335.
- **Members' teleport out** (jewellery teleport near the spots): Driftmoor has no jewellery
  teleports. Not needed for the free-to-play loops.

Not a gap but a mismatch the town agent should fix: **the plan is mirrored north to south.**
In Driftmoor the store and pub stand north of the street, the plantation south of it and the
fishing on the south beach. In the counterpart the pub and store are on the south side, the
plantation fills the middle and the fishing spots are on the north shore, past the plantation.
The **range in the pub** is also an extra: the counterpart has "no permanent cooking location",
and that is what makes its fire-cooking shore. The owner decides whether it stays.

## Bot chatter

Lines are game content: Driftmoor names only (Palmreach, Saltmouth, Emberpeak), no OSRS names.

Lobsters and harpoon, banked by boat:

- "spots are past the bananas on the north side"
- "deposit box is right where the boat lands"
- "30 coins each way adds up"
- "bring your own harpoon, nobody here sells them"
- "forgot my lobster pot lol"
- "swordfish at 50, tuna till then"
- "anyone else just sailing back and forth all day"

Selling at the store:

- "just sell them at the store tbh"
- "store's at the far end past the pub"
- "sold 26 burnt lobsters for nothing lol"

Fire on the shore:

- "trees by the pier for logs"
- "someone keep this fire going"
- "range? there's no range, light a fire"
- "free tuna on the floor if you want to cook it"
- "burnt three swordies in a row lol"

Net and bait:

- "net spots are the same ones"
- "nobody nets here, just lobsters"

Bananas:

- "ten bananas, thirty coins"
- "only if you're broke and need the boat fare"
- "crate's outside the hut by the pier"

Monkeys and snakes:

- "monkeys west of town, easy bones"
- "snakes on the path, they barely hit"

Volcano:

- "scorpions on the slope hit harder than they look"
- "gold under emberpeak, bank's a boat away tho"
- "landed on skeletons going down lol"

## Notes for #335 and the owner

- **Original loop needed.** Musa Point's only real loop is fishing, and its bank leg is a paid
  boat to the next town. That loop should be built faithfully (spots on the north shore, the
  boat, a deposit box by Saltmouth's landing). It is a mid-level Fishing loop, though, not a
  reason for a low-level player to visit, and the plantation gives no XP. #335 should give
  Palmreach an original loop of OSRS length. Themes that fit a fruit-and-fish port without
  copying anything: picking fruit as a Cooking or Herblore source (the plantation already
  dominates the town), a Firemaking-and-Cooking shore with driftwood, or a Crafting loop from
  something the plantation grows. The choice is #335's; the town stays bankless like its
  counterpart.
- **Volcano loops have no owner.** Emberpeak (gold mine, scorpions, imps, dead trees on the rim)
  is the counterpart volcano but has no town ticket. The owner or #335 should say whether the
  Palmreach agent places those or a kingdom ticket does.
- **Sizing table corrections** (`README.md`, Palmreach row):
  - Loops (first guess) "~2: dock fishing, the banana plantation": closer to **1 real loop with
    three endings** (lobster/harpoon fishing to the boat and deposit box, to the store, or to a
    fire), plus thin ones: net/bait, bananas (no XP), monkeys and snakes, the volcano's monsters
    and gold, and the karambwans south of town (members, by fairy ring). Still "gets an original
    loop".
  - Buildings now "6" is right for Driftmoor (store, pub, four cottages). The counterpart has
    **three** buildings (store, pub, Luthas's hut; `Musa_Point.md`, Buildings) plus the dock.
    Four cottages is more than the counterpart; the owner may keep them for a lived-in look.
  - Banks (0) and agents (1) are right.
