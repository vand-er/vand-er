# Seer's Rest (Seers' Village)

Loop sheet for #309. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). Coordinates are OSRS world
coordinates (x east, y north).

**How legs were measured.** The local copy has no map data, so tile positions come from the
live wiki's location data: the `?action=raw` wikitext of each page (its `ObjectLocLine` /
`{{Map}}` entries). Paths were then traced around walls and fences on the OSRS map tiles (the
mejrs `layers_osrs` render, 4 px per tile) and counted in OSRS steps, where a diagonal step
counts as one tile. These legs are marked **est.** and are good to about ±4 tiles. The one leg
the wiki gives as a number (the anvil) is marked **wiki table**.

The bank point is a player standing at the booth row (booths at y 3494, x 2721 to 2729). The
bank's only door is the archway in the middle of its south wall, about (2725, 3487), 6 steps
from the booths. Every leg to or from the bank includes those 6 steps.

## Counterpart street plan

- An open village with no wall, gate or square. It sits on low ground between McGrubor's Wood
  to the west (a fenced wood whose front gate is guarded and kept shut) and the hedged grounds
  of Camelot to the east (hedge line at about x 2741). Wiki: `Seers'_Village.md`, `Camelot.md`,
  `McGrubor's_Wood.md`.
- One main road runs east-west through the middle (y about 3485 to 3490). From west to east it
  passes the pub (Forester's Arms, the west end), the anvil house, and the bank, whose door
  faces south onto the road. East of the bank the road forks: north-east up the lake's east
  side towards the Sinclair Mansion, east past the hedges towards Camelot, and south-east down
  to the flax field and on towards Catherby. Wiki: `Seers'_Village_bank.md`,
  `Forester's_Arms.md`.
- South of the road: cottages, the small two-storey house with the spinning wheel upstairs,
  then the church and its walled graveyard (the three yews) in the south-west. The courthouse
  is the big building in the south-east. The fenced flax field lies further south-east (x 2737
  to 2750, y 3438 to 3452), with the beehives just east of it. Wiki:
  `Seers'_Village_church.md`, `Seers'_Village_courthouse.md`, `Flax_field.md`.
- North of the road: the maple row directly behind the bank, then a lake (about x 2688 to 2735,
  y 3510 to 3540) with willows on its south shore and the lure/bait spots on its north side.
  The coal truck house stands just north of the pub.
- Footprint: buildings run from about x 2688 (pub) to x 2745 (courthouse) and y 3455
  (graveyard) to y 3512 (coal truck house), about 57 x 57 tiles. With the flax field it is
  about 57 x 77.

## Loops

### Woodcutting, Firemaking, Fletching: maples behind the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |
| B | 4 maple trees in a row north of the bank: (2721, 3501), (2727, 3501), (2730, 3501), (2732, 3499) | `pages/wiki/Maple_tree.md` (Locations: Seers' Village, 9 trees) |
| C | maple south-east of the bank, (2729, 3481) | `pages/wiki/Maple_tree.md` |
| D | 2 maples south of the bank, (2720, 3475) and (2721, 3465) | `pages/wiki/Maple_tree.md` |
| E | 2 maples east by the courthouse, (2749, 3465) and (2749, 3467) | `pages/wiki/Maple_tree.md` |
| F | 4 oak trees by the bank entrance | `pages/wiki/Oak_tree.md` (Practical locations) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 20 | est.: out the south door, round the bank's east or west wall, north to the row |
| A to C | 11 | est.: coordinates, open ground |
| A to D | 18 (north tree), 28 (south tree) | est.: coordinates, along the south road |
| A to E | 33 | est.: coordinates, road south-east past the courthouse |
| A to F | 5 to 10 | est.: wiki text says "near the bank entrance"; the copy gives no coordinates |

Notes: maple 45 Woodcutting, oak 15. Members. This is one of the most used woodcutting banks
in OSRS because the maple row is so close (`Seers'_Village.md`: "a bank popular for training
Fletching, especially after chopping at the nearby trees"). Players bank the logs or fletch
them at the bank (maple longbow (u) at 55 Fletching, `Maple_longbow.md`), stringing with bow
strings from the flax loop below. Chop-and-burn players light fires on the spot (maple logs
at 45 Firemaking) and never walk to the bank.

### Woodcutting: yews in the churchyard

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |
| B | 3 yew trees in the church graveyard: (2705, 3459), (2705, 3464), (2714, 3459) | `pages/wiki/Yew_tree.md` (Locations: Seers' Village, 3); `pages/wiki/Seers'_Village_church.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 32 (west yews) to 36 (east yew) | est.: coordinates, south-west along the road and into the graveyard |

Notes: yew 60 Woodcutting. Only three trees, so they are often crowded. The rooftop course
ends beside them.

### Woodcutting: willows by the lake

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |
| B | 6 willows on the lake's south shore, x 2704 to 2719, y 3505 to 3513 | `pages/wiki/Willow_tree.md` (Locations: North of Seers' Village, 11) |
| C | 5 willows on the lake's north-west shore, x 2691 to 2700, y 3529 to 3533 | `pages/wiki/Willow_tree.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 23 (nearest tree, 2719, 3505) | est.: coordinates, round the bank's west wall and north |
| A to C | 55 | est.: coordinates, round the lake's west end |

Notes: willow 30 Woodcutting. Players who drop logs here usually stay at B.

### Crafting, Fletching: flax to the spinning wheel to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | flax field (resource nodes, about 50 flax), x 2737 to 2750, y 3438 to 3452 | `pages/wiki/Flax_field.md`; `pages/wiki/Flax.md` |
| B | spinning wheel, upstairs (1st floor) in the house north-east of the church, (2710, 3471) | `pages/wiki/Spinning_wheel.md` (Version: Seers' Village; Locations) |
| C | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 30 | est.: nearest flax (2738, 3450) out of the field's fence, north-west to the house door (about 2717, 3472), up the ladder to the wheel |
| B to C | 27 | est.: down the ladder, out the door, north-east along the road to the bank door |
| A to C | 44 | est.: field straight to the bank, for players who bank raw flax and spin elsewhere |

Notes: spinning flax into bow strings takes 10 Crafting and gives 15 XP each (`Bow_string.md`).
Members. The usual loop is pick 28 flax, spin upstairs, bank the strings, and walk back. Some
players pick and bank only, or spin pre-picked flax with the bank as the only stop. The bow
strings feed the maple loop's longbows. The flax keeper in the field trades flax for strings
daily after the regional achievement diary (`Flax_keeper.md`), which is a diary reward and not
part of the loop.

### Mining: coal trucks

| Point | Station or source | Wiki page |
|---|---|---|
| A | coal mine west of McGrubor's Wood: 18 coal rocks, x 2574 to 2590, y 3474 to 3485 | `pages/wiki/Coal_Trucks.md` (Rocks) |
| B | coal trucks at the mine (several, nearest at (2574, 3487), (2576, 3490), (2585, 3490)) | `pages/wiki/Coal_Truck.md` |
| C | coal trucks in the house north of the pub, (2696, 3504) and (2698, 3507) | `pages/wiki/Coal_Truck.md`; `pages/wiki/Seers'_Village.md` (Other) |
| D | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 2 to 8 | est.: coordinates, rocks to the nearest truck |
| B to C | no walk: shared storage | wiki text: coal put in any truck can be taken from any other (`Coal_Truck.md`) |
| C to D | 38 | est.: out of the truck house, east along the road to the bank door |
| A to D on foot | about 150 | est.: coordinates, round McGrubor's Wood; nobody walks it, the trucks carry the coal |

Notes: coal 30 Mining. The trucks hold 120 coal (more with the regional diary, which is out of
scope here). The loop is: mine 28, put them in a truck, repeat until 120, walk to the village
once, then empty the trucks to the bank in about 5 trips of C to D. Aggressive giant bats
(level 27) live among the rocks, so it is not for low combat levels (`Coal_Trucks.md`).

### Agility: rooftop course

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |
| B | start: climb the wall on the bank's south-east corner, (2729, 3489) | `pages/wiki/Seers'_Village_Rooftop_Course.md` |
| C | gap 1 on the bank roof, (2720, 3492), plane 3 | `pages/wiki/Seers'_Village_Rooftop_Course.md` |
| D | tightrope, (2710, 3489), plane 2 | `pages/wiki/Seers'_Village_Rooftop_Course.md` |
| E | gap 2, (2710, 3476), plane 2 | `pages/wiki/Seers'_Village_Rooftop_Course.md` |
| F | gap 3, (2700, 3469), plane 3 | `pages/wiki/Seers'_Village_Rooftop_Course.md` |
| G | edge: jump down in front of the church, (2703, 3461) | `pages/wiki/Seers'_Village_Rooftop_Course.md` |
| H | church altar (prayer restore, optional) | `pages/wiki/Seers'_Village_church.md`; `pages/wiki/Altar.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 10 | est.: booths out the south door to the wall at the south-east corner |
| B to G (the lap) | 73 ticks | wiki text: "a perfect lap takes 73 ticks" |
| G to B (walk back) | 30 | est.: coordinates, landing (about 2704, 3464) out of the graveyard and north-east up the road |
| G to H | under 10 | est.: the altar is in the church the course ends beside |

Notes: 60 Agility, members. 570 XP a lap, six obstacles. The first gap and the tightrope can
fail until 79 Agility. Marks of grace spawn on the roofs (`Mark_of_Grace.md`). Players with
many failures keep a healing prayer on and restore at the church altar at the end of the lap,
as the wiki suggests. The diary teleport into the bank is a diary reward and out of scope.

### Smithing: bank to anvil

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |
| B | anvil in the house west of the bank, (2713, 3492) | `pages/wiki/Anvil.md` (Locations table) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 31 | wiki table (`Anvil.md`, "Distance from bank": 31, 9.6 seconds) |

Notes: there is no furnace in the village, so bars come from elsewhere. The anvil house also
holds the Elemental Workshop entrance (quest content, not part of the loop). Players use it
because Seers' is a common place to bank.

### Fishing: lure and bait spots on the lake

| Point | Station or source | Wiki page |
|---|---|---|
| A | rod fishing spots (lure/bait), x 2714 to 2718, y 3529 to 3533 | `pages/wiki/Rod_Fishing_spot_(lure,_bait).md`; `pages/wiki/Fishing_spots.md` ("Between Seers' Village & Sinclair Mansion") |
| B | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 58 | est.: coordinates, round the lake's east end and down the north road to the bank door |

Notes: lure for trout (20) and salmon (30) with a fly fishing rod and feathers; bait for pike
(25) with a fishing rod and bait (`Raw_trout.md`, `Raw_pike.md`: "this spot is fairly close
to a bank"). The village has no public range (the wiki's `Range` page lists none here), so
fish are banked raw, cooked on a fire on the shore, or taken to the range in Catherby
(Hearthcoast's loop).

### Farming: hops patch

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |
| B | hops patch north of McGrubor's Wood, about (2666, 3525), with the gardener Rhonen | `pages/wiki/Hops_patch.md`; `pages/wiki/Rhonen.md` |
| C | tool leprechaun next to the patch, (2663, 3521) | `pages/wiki/Tool_Leprechaun.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 65 | est.: coordinates, west along the road past the pub and north round the wood's fence |
| B to C | 3 | est.: coordinates |

Notes: hops from Farming 3 (barley), planted 4 seeds at a time, growing in 10-minute stages.
The gardener protects a crop for a payment of produce. The leprechaun stores tools and notes
the harvest, so the bank trip is only for seeds and payment. It is a run, not a loop: plant,
leave, come back when grown.

### Thieving: pickpocketing in the street

| Point | Station or source | Wiki page |
|---|---|---|
| A | men (4) and women (5) walking the village | `pages/wiki/Man.md`; `pages/wiki/Woman.md`; `pages/wiki/Seers'_Village.md` (Monsters) |
| B | bank (booths) | `pages/wiki/Seers'_Village_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 5 to 25 | est.: the NPCs wander the main road around the bank |

Notes: a minor loop that only new members use. Coins stack, so players bank only for food.

### Not loops

- **Prayer**: the church altar only restores prayer points. There are no bones in the village
  to bury and no gilded altar.
- **Cooking**: no range (see Fishing).
- **Construction**: the estate agent moves a player-owned house. That is a service, not a
  loop.
- **Combat**: guard dogs in McGrubor's Wood, unicorns, wolves and the Elemental Workshop's
  elementals are combat, not a skilling loop. The workshop is quest content.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` `ObjectKind`, `types.rs`, `rules/`,
`worldgen/regions/kandarin.rs`).

- **Maple trees and maple logs** (maples loop). `ObjectKind` has only `Tree`, `OakTree` and
  `WillowTree`.
- **Yew trees and yew logs** (yews loop). `rules/transport.rs` says Driftmoor has no yew or
  magic logs.
- **Maple and yew Firemaking** (maples loop, chop-and-burn).
- **Longbows** (maples loop, Fletching). `rules/fletching.rs` stops at a normal unstrung
  shortbow and arrow shafts.
- **Flax** as a pickable, respawning source (flax loop). Seer's Rest has a fenced wheat field
  where the flax should be (`kandarin.rs`, `seers_rest`).
- **Spinning wheel station and spinning** flax to bow string, 10 Crafting, 15 XP (flax loop).
  Bow strings come only from a shop (`worldgen/regions/misthalin.rs`), which goes against the
  standards' "skilling supplies come from skilling" (`CODING_STANDARDS.md`).
- **Coal trucks**: shared storage for 120 coal, filled at the mine and emptied in town (coal
  loop). Coal rocks exist (Coalcart Mine, `kandarin.rs`: 9 coal and 3 iron, not 18 coal), but
  no truck. Giant bats exist as a creature but are not placed at that mine.
- **Rooftop agility course**: wall climb, roof gaps and a tightrope across upper floors, fail
  chance with damage, and marks of grace (rooftop loop). Driftmoor has ground-level log
  balances, shortcuts and upper floors (`floors.rs`), but no roof obstacles and no marks.
- **Rod fishing spots (lure/bait)** with fishing rod, fly fishing rod and bait; trout, salmon
  and pike (fishing loop). Only `FishingSpotNet` exists (shrimps, anchovies). Feathers exist.
- **Hops patch, hop seeds, a gardener who protects crops for payment, and a tool leprechaun
  that notes produce** (hops run). Farming is herb patches only (`rules/farming.rs`).
- **Pickpocketing** men and women, with stun (thieving loop). Thieving is stalls only
  (`stalls.rs`).
- No gap: bank booths, anvil, altar, upper floors with ladders, and coal rocks all exist.

## Bot chatter

Lines use Driftmoor names only (Hearthcoast for Catherby, Camlorn for Camelot). Rare, and only
between bots near the loop.

Maples:
- "maples right behind the bank"
- "all 4 taken again"
- "go round the east side, its quicker"
- "forgot my axe lol"
- "just burn them here if ur doing fm"

Yews:
- "yews are in the churchyard"
- "only 3 yews and 5 of us on them"
- "bank's up the road, bit of a walk tbh"

Willows:
- "willows down by the lake if maples are full"
- "just drop them, its faster"

Flax:
- "flax field is past the courthouse"
- "wheel's upstairs in the house by the church"
- "spin then bank, its on the way"
- "anyone buying strings"
- "dropped a whole inv of flax lol"

Coal:
- "fill the carts out west then empty them here"
- "cart house is north of the pub"
- "carts hold 120 then walk back"
- "bats at the coal mine hit hard, careful"

Rooftop:
- "roof course starts on the bank wall"
- "fell off the tightrope again lol"
- "60 agi for these roofs"
- "mark on the second roof"
- "pray at the church if ur failing a lot"

Anvil:
- "anvil's in the house west of the bank"
- "no furnace here, bring bars"

Fishing:
- "trout up the north side of the lake"
- "no range here, cook at hearthcoast or make a fire"
- "out of feathers lol"

Hops:
- "hops patch is past the woods"
- "pay the gardener, they get sick a lot"

Thieving:
- "stunned again lol"
- "just bank for food, coins stack"

## Notes for the owner

Sizing-table corrections (the index row for Seer's Rest is not edited here):

- **Banks**: 1 is right (booths, plus a deposit box inside, `Seers'_Village_bank.md`).
- **Loops**: the first guess says ~5. This sheet lists 10. Six are the core loops a build has to
  match: maples (with oaks, Fletching and Firemaking), yews, willows, flax to wheel to bank,
  rooftop agility, and coal trucks. Four are minor: anvil, lure/bait fishing, hops, and
  pickpocketing. One agent is still enough.
- **Built area**: the counterpart is about 57 x 57 tiles of buildings, about 57 x 77 with the
  flax field, against 48 x 43 now. Under ADR 3 the town grows. Camlorn's atlas point
  (2757, 3477) is only about 32 OSRS tiles east of the bank, which matches the counterpart.
- **Layout differences for the build ticket (#355)**: in Driftmoor today the courthouse and the
  field are south-west of the bank and there are no trees behind it. In the counterpart the
  church and yews are south-west, the courthouse is south-east, the flax field is further
  south-east, and the maple row is directly north of the bank. Driftmoor also has a range in a
  cottage that the counterpart lacks; the owner decides whether it stays.
- **Coal**: the coal loop's mine is Coalcart Mine to the west. Because of the truck mechanic,
  the countryside compression in ADR 3 does not change this loop: the long walk happens once
  per 120 coal.
