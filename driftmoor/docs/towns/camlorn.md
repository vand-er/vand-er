# Camlorn (Camelot)

Loop sheet for #310. OSRS names appear here only; game content stays original.

**Camelot is a castle, not a town, and has no skilling loop of its own.** It has no bank (the
bank chest by the teleport spot exists on PvP worlds only, `pages/wiki/Camelot_bank.md`), no
shop, no range, no anvil, no mine and no fishing spot. Its page lists only the knights, the
quests, the Knight Waves activity and the teleport (`pages/wiki/Camelot.md`). What it does have
is the **Camelot Teleport arrival spot**, which makes it the doorstep for the loops around it:
the Seers' Village bank 39 tiles west, the flax field and beehives just south, two maples and
a stand of yews between the castle and Catherby. Every loop below either stands still (the
teleport cast) or runs through the castle gate to Seers' or Catherby's bank. Most of them
belong to Seer's Rest (#309) or Hearthcoast (#308) as much as to Camlorn; the notes say which
agent should own each.

Coordinates are OSRS world coordinates from the live wiki's raw page data (the `ObjectLocLine`
and `Map` templates; the local copy drops map widgets). Distances from coordinates are OSRS
steps on open ground: a diagonal counts as one tile, so a leg is `max(|dx|, |dy|)`. Where the
walk goes round walls, hedges or up stairs the real walk is longer; those legs are marked as
estimates.

Key points used below:

| Point | OSRS coordinate | Source |
|---|---|---|
| Castle gate (teleport arrival, respawn spot) | (2757, 3478); teleport tile (2757, 3479) | live wiki `Spawning` (Camelot row), `Camelot Teleport` (TeleportLocationLine) |
| Seers' Village bank | booths x 2721–2729, y 3494; bank centre (2725, 3492); teleport-to-bank spot just outside its south door, x 2724–2729, y 3482–3487 | live wiki `Bank booth`, `Seers' Village bank`, `Camelot Teleport` (bank option polygon) |
| Seers' spinning wheel | (2710, 3471), 1st floor | live wiki `Spinning wheel` |
| Flax field | 48 flax, x 2737–2750, y 3438–3452; nearest to the castle (2742, 3452) | live wiki `Flax` (Seers' Village flax fields) |
| Maples nearest the castle | (2749, 3465), (2749, 3467) | live wiki `Maple tree` (Seers' Village, 9 trees) |
| Yews south of the castle | x 2754–2770, y 3427–3452; nearest (2767, 3452) | live wiki `Yew tree` (West of Catherby, 8 trees) |
| Catherby bank | booths x 2807–2811, y 3442 | live wiki `Bank booth` |
| Saradomin altar | (2749, 3496), 1st floor | live wiki `Altar (Saradomin)` (Flipped) |
| Fountains | 9: (2750, 3484), (2750, 3487), (2766, 3484), (2766, 3487), (2761, 3479), (2766, 3479), (2771, 3479), (2757, 3498), (2771, 3515) | live wiki `Fountain` |
| King Arthur (the round table hall) | (2764, 3515) | live wiki `King Arthur` |
| Squire outside the training room | (2750, 3508), 2nd floor (top) | live wiki `Squire (Camelot)` |

## Counterpart street plan

- **A lone castle on open ground**, "to the east of Seers' Village" (`Camelot.md`), "just
  north-east of the village" (`Seers'_Village.md`, Locations). No houses stand round it: the
  castle walls are the whole settlement, and fields lie on every side. The infobox map centres
  on (2758, 3507), so the castle spans roughly x 2745–2775, y 3480–3520 (estimate from the
  fountain, altar and NPC coordinates above).
- **The gate faces south** onto a formal front garden: eight small fountains in rows at
  y 3479–3487, either side of the path from the teleport spot (2757, 3479) to the gate.
  Inside is a courtyard with one fountain (2757, 3498); the keep and the hall of the round table
  (King Arthur, 2764, 3515) close the north side. Corner towers; the south-west tower's ladder
  leads to the top floor and the training room (`Knight_Waves_Training_Ground.md`). Merlin's
  study and the altar are on the 1st floor (`Camelot.md`, Knights of the Round Table, Trivia).
- **Roads:** one west to Seers' Village and its bank (39 tiles from the gate, live wiki
  `Spawning`); one south-east past the flax field and beehives, the oaks and yews, to Catherby
  (`Oak_tree.md`: "west of the town, close to the road leading to Camelot Castle"). A path runs
  north to the Sinclair Mansion; White Wolf Mountain closes the east (`Camelot.md`, map table).
- **Edges:** the castle's own curtain wall is the edge. Outside it, fields and fences, not a town
  wall. For Camlorn: keep it a walled castle with the gate on the south, a garden of fountains
  in front, a courtyard inside, the hall at the back, and roads that leave from the garden west
  to Seer's Rest and south-east to Hearthcoast.

## Loops

### Magic: teleport casting

| Point | Station or source | Wiki page |
|---|---|---|
| A | the castle gate, where the teleport lands; the next cast starts here | `pages/wiki/Camelot_Teleport.md` |
| B | bank: Seers' Village bank (booths), to restock runes | `pages/wiki/Seers'_Village.md`, `pages/wiki/Bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to A (cast, land, cast again) | 0 | no walk: the spell is cast where you land |
| A to B (restock) | 39 | wiki text (live `Spawning`, Camelot row: "about 39 tiles away from a bank") |

Notes: members, Magic 45, 1 law and 5 air runes, 55.5 XP, 4-tick cast. "An excellent training
spell, because you can use an air staff and use up only one law rune per cast"; up to about
80,000 XP an hour; most players switch to High Level Alchemy at 55 (`Camelot_Teleport.md`). The
staff is what makes this the cheap Magic loop. After the hard Kandarin diary the spell can land
at the Seers' bank instead, which turns A to B into 0 (`Camelot_Teleport.md`, Teleportation
options).

### Crafting: flax to the spinning wheel to the bank (shared with Seer's Rest)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: flax field, 48 flax, next to the beehives, "just south" of the castle | `pages/wiki/Flax_field.md`, `pages/wiki/Flax.md` (Locations), `pages/wiki/Camelot.md` (Transportation) |
| B | station: spinning wheel, Seers' Village, 1st floor (33% faster with the medium Kandarin diary) | `pages/wiki/Spinning_wheel.md` |
| C | bank: Seers' Village bank (booths) | `pages/wiki/Seers'_Village.md` |
| G | the castle gate (teleport arrival) | `pages/wiki/Camelot_Teleport.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 32 | coordinates: field's north-west corner (2738, 3450) to the wheel (2710, 3471) is 28 on open ground; plus the stairs and the house door (estimate) |
| B to C | about 25 | coordinates: wheel (2710, 3471) to the booths (2725, 3493) is 22; plus the stairs and the bank's south door (estimate) |
| C to A | about 45 | coordinates: booths (2725, 3493) to the nearest flax (2741, 3451) is 42; out through the south door (estimate) |
| G to A | 26 | coordinates: gate (2757, 3478) to the nearest flax (2742, 3452) |

Notes: members, Crafting 10 for bow strings. "Another great option for a spinning wheel close to
both a flax spawn and a bank is in Seers' Village" (`Flax.md`). This is Seer's Rest's loop; it
is listed here because the field sits south of the castle and the diary cape lands at it
(`Camelot.md`, Transportation). Seer's Rest (#309) owns it; Camlorn's agent only keeps the road
from the gate to the field open.

### Woodcutting: the two maples by the castle to the bank (shared with Seer's Rest)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: two maple trees south-west of the castle gate, the south-east end of the Seers' maples (9 in all) | `pages/wiki/Maple_tree.md` (Locations) |
| B | bank: Seers' Village bank (booths) | `pages/wiki/Seers'_Village.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 26–28 | coordinates: maples (2749, 3467) and (2749, 3465) to the booths (2725, 3493); a few more through the south door (estimate) |
| castle gate to A | 11 | coordinates: gate (2757, 3478) to (2749, 3467) |

Notes: members, Woodcutting 45. "Close proximity to a bank. 10% increased experience per log
with Medium Kandarin Diary" (`Maple_tree.md`). Most players use the other seven maples round the
bank (x 2720–2732, y 3465–3501, mostly the four just north of it), which are closer; the two by the castle are the overflow when
those are taken. Seer's Rest (#309) owns the maples.

### Woodcutting: yews south of the castle to a bank (shared with Hearthcoast)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 8 yew trees between the castle and Catherby | `pages/wiki/Yew_tree.md` (Locations: West of Catherby) |
| B | bank: Catherby bank (booths) | `pages/wiki/Catherby.md`, `pages/wiki/Bank.md` |
| B' | bank: Seers' Village bank (booths), the other choice | `pages/wiki/Seers'_Village.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 39–44 | coordinates: yews (2770, 3437), (2767, 3452) and (2765, 3427) to the booths (2809, 3442); the bank door adds a few (estimate) |
| A to B' | 42 | coordinates: northernmost yew (2767, 3452) to the booths (2725, 3493); the others are 10–25 further |
| castle gate to A | 26 | coordinates: gate (2757, 3478) to (2767, 3452) |

Notes: members, Woodcutting 60. Seers' Village also has three yews of its own south-west of
the bank (2705–2714, 3459–3464, `Yew_tree.md`), which are Seer's Rest's. The castle yews are a
toss-up between the two banks; the player picks. Hearthcoast (#308) owns them, since Catherby's
bank is the nearer for most of the eight.

### Prayer (support, not a loop): the castle altar

| Point | Station or source | Wiki page |
|---|---|---|
| A | the castle gate | `pages/wiki/Camelot_Teleport.md` |
| B | station: altar, 1st floor, recharges prayer | `pages/wiki/Altar_(Saradomin).md`, `pages/wiki/Altar.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 25 | coordinates: gate (2757, 3478) to the altar (2749, 3496) is 18 on open ground; plus the castle door and stairs (estimate) |

Notes: members. Praying here only recharges prayer points; offering bones on it gives no bonus
(the bonus altars are the gilded house altar and the Wilderness Chaos Temple, `Prayer.md`).
Listed so the altar stays in the castle; nobody runs it as a loop.

### Water (minor): fill vessels at the front-garden fountains

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: fountains, eight in the front garden and one in the courtyard; fill buckets, vials, jugs | `pages/wiki/Fountain.md` (Locations: Camelot, 9) |
| B | bank: Seers' Village bank (booths) | `pages/wiki/Seers'_Village.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 30 | coordinates: west fountain (2750, 3487) to the booths (2725, 3493) is 25; out of the garden and through the bank door (estimate) |
| castle gate to A | 7 | coordinates: gate (2757, 3478) to (2750, 3484) |

Notes: free action, no level. A water source for vials of water and jugs of water. Seers' has
closer water sources for most players; this is a loop only because the fountains are on the
teleport spot. Low priority, but the fountains are what make the garden look like the
counterpart's.

### Not loops (checked, nothing to copy)

- **Knight Waves Training Ground**, top floor (ladder in the south-west tower): eight knights,
  levels 110–127, melee only, no prayer. A one-off activity after King's Ransom that gives 20,000
  combat XP and unlocks Chivalry and Piety (`Knight_Waves_Training_Ground.md`). Not repeatable,
  so no loop.
- **Respawn point at the gate**, unlocked by the same activity (live wiki `Spawning`, Camelot
  row). A respawn choice, not a loop.
- **Beehives** next to the flax field: with insect repellent (or the beekeeper's outfit) a
  bucket on the hive gives a bucket of wax for Merlin's Crystal; without it the bees sting for 2
  (`Beehive.md`). Quest only.
- **Seers' Village Rooftop Course** ("Camelot agility course" redirects to it): starts and ends
  at the Seers' bank, not at the castle. Seer's Rest's.
- **Catherby farming patches**: reached by the Camelot teleport on farming runs
  (`Ironman_guide/Farming.md`), but walked from Catherby. Hearthcoast's.
- No bank, shop, range, anvil, mine or fishing spot in or by the castle.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/kandarin.rs::camlorn` and
`::seers_rest`, `spells.rs`, `world.rs` `ObjectKind`, `rules/water.rs`, `respawn.rs`).

- **No flax and no spinning wheel** (flax loop). There is no flax item, no flax plant and no
  `SpinningWheel` object. `Bowstring` exists (`types.rs`) but is only sold in a shop
  (`misthalin.rs`). Seer's Rest's "flax field" is a fenced wheat field (`seers_rest`,
  `Some(T::Wheat)`). Spinning wheels are already named in the spec as shared mechanics.
- **No maple or yew trees** (both woodcutting loops). `ObjectKind` has `Tree`, `OakTree` and
  `WillowTree` only. Needs maple (level 45) and yew (level 60) trees and their logs, fletching and
  firemaking uses.
- **No elemental staff** (teleport-casting loop). `Camlorn Teleport` exists with the right cost
  (level 45, 1 law, 5 air, 55 XP, `spells.rs`), but nothing stands in for the air runes, so every
  cast costs five. The counterpart's loop is cheap because a staff of air does. Only the glimmer
  staff exists (`GlimmerStaff`), and it gives no runes.
- **None for the altar or the fountains.** `ObjectKind::Altar` ("Pray-at", restores prayer) and
  `ObjectKind::Fountain` (fills buckets and vials, `rules/water.rs`) both exist and are placed
  with `b.object` and `b.fountain`. Camlorn has neither yet: placement work for the town agent.
- **No respawn point at Camlorn** (optional, not a loop). `respawn.rs` has four town respawn
  points; Camlorn is not one. The counterpart's gate respawn is earned by the knights'
  activity, which Driftmoor lacks (eight high-level knight fights, melee only).
- **Placement, not gaps** (for the town agent and #309):
  - Teleport arrival: `Camlorn Teleport` targets atlas (2757, 3470), 9 OSRS tiles south of the
    counterpart's arrival tile (2757, 3479). The castle gate is at tile (490, 402); `at(2757,
    3478)` is (477, 409), so the gate also sits about 13 tiles east of where the counterpart's
    would map.
  - Gate to bank: from Camlorn's gate (490, 402) to Seer's Rest's bank door (428, 401) is 62
    tiles (Chebyshev from worldgen coordinates, not walked); the counterpart's is 39. That is
    more than 10 off, so one of the two must move when the towns are rebuilt.
  - Seer's Rest's field sits at x 412–436, y 419–437; the counterpart's flax field maps to about
    (466, 436), between the two towns and south of the castle.
  - Camlorn's worldgen has an anvil in the east courtyard house and Paladins and "Dawn knights"
    as fightable creatures; the counterpart has no anvil and its knights are not a combat spot.
    The owner decides whether those stay as Driftmoor's own touches.

## Bot chatter

Lines are game content: Driftmoor names only (Camlorn, Seer's Rest, Hearthcoast), no OSRS names.

Teleport casting:

- "camlorn tele spam is decent xp"
- "5 airs a cast adds up"
- "bank's back west in seer's rest"
- "anyone selling laws"
- "ran out of airs mid spam lol"

Flax:

- "flax field's just south of the castle"
- "wheel's upstairs in seer's rest"
- "spin then bank, bank's right there"
- "got stung by the bees lol"
- "flax is free money if you're bored"

Maples:

- "maples by the castle are never taken"
- "most maples are north of the bank tbh"
- "two maples down here, both cut lol"

Yews south of the castle:

- "yews on the hearthcoast road"
- "hearthcoast bank is closer for most of them"
- "seer's rest bank if you're on the top one"
- "lf yew spot, all taken"

Altar and fountains:

- "altar's upstairs in the castle"
- "fountains out front fill vials"

## Notes for #335 and the owner

- **Camlorn has no loop of its own** and should not get a bank: the counterpart has none, and
  the 39-tile walk to Seer's Rest's bank is the point of the place. Its value is as the
  teleport spot that feeds Seer's Rest and Hearthcoast. #335 may want an original loop here if
  the owner wants the castle busy (a knights' training yard fits the place; the choice is
  #335's), but nothing in the counterpart asks for one.
- **One owner per shared loop.** Flax and maples belong to Seer's Rest (#309); the yews south of
  the castle belong to Hearthcoast (#308). Camlorn's agent builds the castle, its garden,
  fountains, altar and the two roads out, and keeps the gate-to-bank walk at 39.
- **Sizing table corrections** (`README.md`, Camlorn row):
  - Loops (first guess) "~1": closer to **1 own loop** (teleport casting) plus **3 shared
    loops** through its gate (flax, maples, yews) and two support stations (altar, fountains).
  - Buildings now 3, built area 33 x 29: the worldgen places four (keep hall, inner hall,
    barracks hall, stables house) inside a wall at x 474–510, y 366–402 (37 x 37 by the wall);
    the inner hall sits inside the keep, which likely explains the count of 3. The
    counterpart is one large castle of about 30 x 40 OSRS tiles plus its front garden (estimate).
  - Banks (0) and agents (1) are right.
