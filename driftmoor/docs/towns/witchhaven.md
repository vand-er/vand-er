# Witchhaven (Witchaven)

Loop sheet for #315. OSRS names appear here only; game content stays original.

**Witchaven has few loops of its own, and none that people come for.** It has no bank, no
range that works, no furnace, no anvil and no mine anyone uses. The wiki says it plainly: "Not
much can be done in the town" (`pages/wiki/Witchaven.md`, Training areas). What it has is a
tackle shop, a spinning wheel, a boatman to an offshore fishing platform with small net spots,
willows on the Ardougne road, chickens, and a dungeon under the old pillars with hellhounds,
ogres and hobgoblins. Every loop that banks walks 37 to 72 tiles west to East Ardougne's south
bank. Witchhaven needs an original loop from the skill coverage ticket (#335); see the note at
the end.

Coordinates below are OSRS world coordinates from the live wiki's map data (the local copy
drops map widgets): `{{Map}}` and `LocLine` pins in each page's wikitext. Distances from
coordinates are OSRS steps on open ground: a diagonal counts as one tile, so a leg is
`max(|dx|, |dy|)`. Where the path bends round buildings, fences or the dungeon's rooms the real
walk is longer; those legs say so and are marked as estimates. The bank is East Ardougne's south
bank, building x 2649–2659, y 3280–3288 (live wiki, `Ardougne south bank` map polygon); legs
are measured from its east wall at (2659, 3284), the side facing Witchaven, because the wiki
gives no door tile.

## Counterpart street plan

- A small, run-down fishing hamlet on the coast east of East Ardougne, about 45 tiles east to
  west (x 2696–2740) and 35 north to south (y 3275–3310), measured from the pins below. Village
  centre (2720, 3287) (live wiki, `Witchaven` infobox map).
- **One way in, from the west.** The road from East Ardougne comes east past the Pillars of
  Zanash, a ruined shrine "near its entrance" (`Witchaven.md`, History) that marks the dungeon
  entrance at (2696, 3283) (`Pillars_of_Zanash.md`; live wiki, `Old ruin entrance` pin). The
  shrine is 24 tiles west of the centre.
- **The church is the middle.** The Saradomin church stands at the centre (priest at 2722,
  3284; live wiki, `Witchaven church` map, r=6 square round 2724, 3284). There is no square:
  houses sit round the church.
- **West and north-west:** the mayor's house, "opulent" (mayor at 2711, 3292), and the family
  house of the first quest (Kent upstairs at 2711, 3283).
- **East, on the shore:** the tackle shop, building x 2731–2737, y 3288–3296 (live wiki,
  `Lovecraft's Tackle` polygon), with a night-soil bucket outside (`Bucket_(Witchaven).md`).
- **South-east:** the spinning wheel house (wheel at 2731, 3278; live wiki, `Spinning wheel`
  pin). The southernmost house has a bucket upstairs.
- **North, on the coast:** the jetty where the boatmen stand (2719–2723, 3304; live wiki,
  `Holgart`, `Jeb`), just outside a house (Caroline at 2716, 3302). A retired knight lives
  further north-east (2740, 3310). The Sailing dock is here too.
- **Offshore, due east:** the Fishing Platform, x about 2764–2795 around (2778, 3282), reached
  only by the boatman's boat (`Fishing_Platform.md`).
- Other buildings from the wiki's table: an abandoned hammock house "surrounded by broken fishing
  gear", and a "utility home" with a clay oven, washbasin and combat dummy, "most are broken"
  (`Witchaven.md`, Buildings). Seven buildings in all.
- **Edges:** the sea on the east and north. The wiki names no wall, gate or fence; the west
  edge is the shrine and the road, and willows run north-west along the coast towards the
  Legends' Guild. For Witchhaven: one road in from the west past a ruined shrine, the church in
  the middle with cottages round it, the tackle shop and jetty on the shore, a ragged, poor
  look (broken nets, a derelict house), no wall.

## Loops

### Woodcutting, Firemaking: willows on the Ardougne road

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: East Ardougne south bank (booths) | `pages/wiki/Ardougne_south_bank.md` |
| B | resource node: willow trees "north of the town", 21 trees from the village's west edge up the coast to the Legends' Guild; 7 of them (the south group) lie between the shrine and the jetty | `pages/wiki/Witchaven.md` (Training areas), `pages/wiki/Willow_tree.md` (Locations: "East of Ardougne and the Legends' Guild") |
| C | light the logs where you stand (no station) | `pages/wiki/Firemaking.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to nearest willow | 38 | coordinates: bank east wall (2659, 3284) to willow (2697, 3293); the path through East Ardougne's east side adds a few (estimate 40) |
| A to willow, mean of the south group | 45 | coordinates: mean of `max(dx, dy)` over the 7 south-group trees (2697–2713, 3291–3302) |
| A to the north group | 55–63 | coordinates: bank to the 9 trees at x 2714–2722, y 3314–3326 |
| village centre to nearest willow | 15 | coordinates: (2720, 3287) to (2713, 3302) |
| B to C | 0 | logs are lit beside the tree |

Notes: members, level 30 Woodcutting. The willows sit between Witchaven and East Ardougne, so
this is really an East Ardougne loop: chop, walk 38–45 tiles back to the bank, or drop. The
wiki lists the willows as one of the village's three "training locations of note". Burning the
logs on the spot is the other way to run it, and it pairs with the platform's raw fish below.

### Fishing, Cooking: the platform's small net and bait spots

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: the tackle shop, sells small fishing nets, rods, bait (1,500 in stock), feathers and raw sardines (200 in stock) | `pages/wiki/Lovecraft's_Tackle.md` |
| B | the boatman on the jetty, a free boat ride to the platform after Sea Slug | `pages/wiki/Holgart.md`, `pages/wiki/Jeb.md` |
| C | resource node: small net / bait fishing spots on the platform's east side (shrimps and anchovies by net; sardines and herring by rod and bait) | `pages/wiki/Fishing_Platform.md`, `pages/wiki/Fishing_spots.md` (Net/Bait row) |
| D | light a fire from the willow logs and cook (no range: the platform's range is scenery only, the village's clay oven is broken) | `pages/wiki/Fishing_Platform.md` (Changes, 2019), `pages/wiki/Witchaven.md` (Buildings) |
| E | bank: East Ardougne south bank, if banking the fish | `pages/wiki/Ardougne_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 12 | coordinates: shopkeeper (2734, 3292) to boatman (2723, 3304) |
| B to platform | 0 (boat) | the ride is a dialogue trip, not a walk |
| platform landing to C | about 25 | estimate: the wiki gives no landing tile; the caretaker's spot (2764, 3275) at the west end stands in for it, to the nearest spot (2789, 3273); the farthest pin (2795, 3279) is 31 |
| B to nearest willow (D) | 10 | coordinates: boatman (2723, 3304) to willow (2713, 3302) |
| E to B | 64 | coordinates: bank east wall (2659, 3284) to the jetty (2723, 3304); estimate 66 with the bends through the village |

Notes: members, needs Sea Slug for the boat. The wiki says the platform has "6 small net Fishing
spots on the very east of the ground floor"; the spawn list pins 4 of them (2789–2795,
3273–3283; live wiki, `Fishing spot (small net, bait)`). Nobody banks from here: the bank is a
boat ride plus 64 tiles away. The real loop is net or bait, then drop, or cook on a willow-log
fire. It is a low-level spot that clears an Ardougne diary task, not a training spot anyone
stays at. The shop also lets a player buy raw sardines and cook them on a fire, a stand-still
Cooking spot with no walk.

### Crafting: the spinning wheel house

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: East Ardougne south bank (booths) | `pages/wiki/Ardougne_south_bank.md` |
| B | station: spinning wheel, in a house with a villager | `pages/wiki/Spinning_wheel.md` (Locations: Witchaven, 1), `pages/wiki/Witchaven.md` (Buildings) |
| (source) | wool from sheep at the Ardougne farm north of the city; no flax anywhere near | `pages/wiki/Sheep.md` (Locations: Ardougne farm) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 72 | coordinates: bank east wall (2659, 3284) to wheel (2731, 3278); estimate 75 through the village |
| village centre to B | 11 | coordinates: (2720, 3287) to (2731, 3278) |
| sheep pen to B | about 85 | coordinates: Ardougne farm sheep (2650–2656, 3357–3378) to the wheel; the farm is nearer Ardougne's north bank, so nobody spins here |

Notes: members. The wheel works, but with a 72-tile walk to the nearest bank and no flax or
sheep near it, it is a station with no loop. Listed so Witchhaven keeps a working wheel.

### Attack, Strength, Defence, Hitpoints, Prayer, Slayer, Herblore: the dungeon under the pillars

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: East Ardougne south bank (booths) | `pages/wiki/Ardougne_south_bank.md` |
| B | the dungeon entrance in the ruined shrine, west of the village | `pages/wiki/Witchaven_Dungeon.md`, `pages/wiki/Pillars_of_Zanash.md` |
| C | monster drop: 4 hobgoblins, level 28, aggressive, in the first room; always bones, limpwurt root 22/128, low seeds | `pages/wiki/Hobgoblin.md` (Locations, Drops) |
| D | monster drop: 6 ogres, level 53, in the north and south rooms; always big bones, herb and berry seeds | `pages/wiki/Ogre.md` (Locations, Drops) |
| E | monster drop: 8 hellhounds, level 122, in the east room behind a one-time lever puzzle; always vile ashes (scattered for Prayer), elite clues; a Slayer task, cannon allowed | `pages/wiki/Hellhound.md` (Locations, Drops), `pages/wiki/Slayer_task.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 37 | coordinates: bank east wall (2659, 3284) to the entrance (2696, 3283) |
| village centre to B | 24 | coordinates: (2720, 3287) to (2696, 3283) |
| B to C | 4–10 (mean 6) | coordinates: the underground arrival is taken as (2696, 9683), the entrance plus the usual 6,400 dungeon offset (estimate), to the 4 hobgoblin pins (2694–2699, 9687–9693) |
| B to D | 23–32 (mean 27) | coordinates: arrival to the 6 ogre pins (2719–2724, 9668–9715); walk longer round the room walls (estimate) |
| B to E | 38–48 (mean 43) straight; about 55 walked | coordinates: arrival to the 8 hellhound pins (2734–2744, 9678–9698); the walk goes through the lever rooms, so the walked figure is an estimate |

Notes: members. The wiki calls the hellhounds "a good place to fight hellhounds if other areas
are crowded" (`Witchaven.md`): an uncrowded Slayer spot, single-way combat, where players
bring food and stay until it runs out, then walk 37 tiles plus the dungeon back to the bank.
Hobgoblins are the one drop source here a skill can use: limpwurt roots (22/128) are the
Strength potion secondary, so kill, pick up roots, bank. Ogres give big bones to bury. The
lever puzzle is done once per account ("you only have to do the puzzle once"). The dungeon's
secret section (giant lobsters, level 45) opens only during The Slug Menace.

### Attack, Strength, Defence, Prayer, Fletching: chickens on the road

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: 4 chickens "between Ardougne and Witchaven"; always bones and raw chicken, feathers (5 or 15) three times in four | `pages/wiki/Chicken.md` (Locations, Drops) |
| B | bury bones on the spot, or bank feathers at East Ardougne south bank | `pages/wiki/Bones.md`, `pages/wiki/Ardougne_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to bank | 32–36 | coordinates: the 4 chicken pins (2691–2695, 3271–3277) to the bank east wall |
| A to dungeon entrance | 10 | coordinates: (2691, 3273) to (2696, 3283) |
| A to village centre | 25–29 | coordinates |

Notes: members area. Four chickens are a beginner's stop on the road, not a reason to come;
the tackle shop sells feathers anyway.

### Not loops (checked, nothing to copy)

- Church: no altar or prayer station is listed (`Witchaven_church.md`); quests only.
- Fairy ring BLR (2740, 3351; live wiki, `Fairy ring` code table) is at the Legends' Guild, 64
  tiles north of the centre: transport in, not a loop.
- Sailing dock (34 Sailing), with none of the services other docks have (`Witchaven.md`,
  Docking station). Driftmoor has no Sailing skill.
- Item spawns on the platform (broken glass, damp sticks, rope): quest dressing.
- The broken clay oven, washbasin and dummy in the utility home: scenery, not stations.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/kandarin.rs::witchhaven`,
`world.rs` `ObjectKind`, `combat.rs` `NpcKind`, `creatures.rs`, `types.rs`).

What Witchhaven has now: three houses, a "Witchhaven Fish Stall" shop (raw shrimps, shrimps,
small nets), one road, a footbridge, net fishing spots on every fifth tile of its own shore
(`shore_spots(440..470, 540..570)`), and a few villagers. Ardenmoor's south-east bank
(`bank(389, 564, 399, 572)`) is about 41 Driftmoor tiles west.

- **Spinning wheel** (crafting loop): no `ObjectKind` for it and no wool-to-ball recipe. Shared
  with Rimwick and others (#304's report).
- **Willow trees** (woodcutting loop): `ObjectKind::WillowTree` exists but only scatters on
  swamp terrain; none stand on the Ardenmoor road. A placement job, not a new mechanic.
- **Bait fishing** (fishing loop): rod and bait, sardines and herring. Driftmoor's net spot
  gives only the net catches. Shared with Saltmouth (#303's report).
- **Offshore platform and boatman** (fishing loop): an island stage with its own spots, reached
  by a boat NPC. `TransportKind::Gangplank` links exist, so this is mostly placement; the
  platform itself needs room in the sea east of Witchhaven. Today's shore spots stand in the
  wrong place (the counterpart has no fishing ashore).
- **A real tackle shop** (fishing loop): the stall should sell rods, bait and feathers as well
  as nets (items `Feather`, `SmallFishingNet` exist; rod and bait items depend on the bait
  fishing gap).
- **Hobgoblin-type monster with a limpwurt-root-type drop** (dungeon loop, Herblore): no such
  creature or item. Shared with Rimwick (#304's report).
- **Hellhound drop** (dungeon loop, Prayer): Driftmoor's cinderhound (`Cr::Hellhound`, level
  122) drops big bones; the counterpart's drops vile ashes, scattered for Prayer. Driftmoor has
  no ashes item or scatter action. Noted for #282 as well.
- **The dungeon itself**: a small cave under a ruined shrine west of the village, with a
  hobgoblin room, two ogre rooms (`Cr::Ogre` exists) and a cinderhound room. Cave links
  (`TransportKind::CaveEntrance`) and `Lever` exist; the one-time lever puzzle door is a new
  mechanic (optional: the owner may drop the puzzle and keep a plain door).
- **No gap for chickens** (`NpcKind::Chicken`, drops feathers, bones, raw chicken) beyond
  placing four on the road.
- **Bank distance**: the counterpart's bank legs are 37–72 tiles; in Driftmoor the whole gap
  from Ardenmoor's bank to Witchhaven is about 41 tiles. Matching the OSRS legs means the
  willows, chickens and shrine sit between the two at OSRS spacing, which may push Witchhaven
  east. That is a kingdom-level change (ADR 3), not this town's.
- Optional, not part of any loop: a fairy ring north of the town (the ring codes in
  `rules/fairy_rings.rs` have none in this corner of Kandarin).

## Bot chatter

Lines are game content: Driftmoor names only (Witchhaven, Ardenmoor), no OSRS names.

Willows on the road:

- "willows by the old pillars"
- "more willows up the coast past the jetty"
- "ardenmoor bank is closer than you think"
- "just burn them here tbh"
- "cut 27 willows and walked to the wrong bank lol"

Platform fishing:

- "boat to the platform is free"
- "spots are on the east side"
- "tackle shop sells bait"
- "no bank out here, just drop"
- "no range on the platform, light a fire on the shore"
- "forgot my net lol"
- "anyone else just here for the diary"

Spinning wheel:

- "wheel in the house by the shore works"
- "bank's miles away tho, spin somewhere else"

Dungeon under the pillars:

- "cinderhounds in the east room, nobody's ever there"
- "do the levers once and the door stays open"
- "goblin things at the door hit hard at low lvl"
- "they drop roots sometimes, worth banking"
- "ogres give big bones"
- "ran out of food and the bank's past the pillars"
- "got stuck on the levers lol"

Chickens:

- "four chickens on the road, thats it"
- "shop has feathers anyway"

## Notes for #335 and the owner

- **Original loop needed.** Witchaven's loops are all thin: willows that belong to East
  Ardougne's bank, a platform you net and drop at, a wheel with no source, a quiet Slayer
  dungeon. Nothing here is a reason to visit except the cinderhound room. #335 should give
  Witchhaven an original loop of OSRS length. Themes that fit a poor fishing hamlet without
  copying anything: a fishing and cooking loop on its own shore (a working range in the
  derelict "utility home", bait or cage spots within a normal 15–30 tile leg), a deposit box on
  the jetty for the platform, or a rope-and-net trade with the tackle shop. The choice is #335's.
- **Sizing table corrections** (`README.md`, Witchhaven row):
  - Loops (first guess) "~1": closer to **5 thin loops** (willows to Ardenmoor's bank, platform
    net and bait fishing, the spinning wheel, the dungeon's three monster rooms, chickens), none
    of them strong. Still "gets an original loop".
  - Buildings now "4" is right for Driftmoor (three houses and the fish stall). The counterpart
    has **seven** buildings (`Witchaven.md`, Buildings) plus the shrine and the jetty.
  - Banks (0) and agents (1) are right.
