# Grubtown (Goblin Village)

Loop sheet for #307. OSRS names appear here only; game content stays original.

**Goblin Village has almost no skilling loops of its own.** The wiki says it plainly: "Compared
to other towns or villages is quite empty. The only resource it has is the masses of goblins"
(`pages/wiki/Goblin_Village.md`, Locations). It has no bank, no shop, no mine, no fishing spot,
no range and no anvil. What it has is goblins, a fire that never goes out, a few chop-able trees
and the anvils in a dwarf's hut on the road south. Every loop below is either a stand-still
loop (kill and bury, chop and burn) or a long walk to Falador's bank. Grubtown needs an
original loop from the skill coverage ticket (#335); see the note at the end.

Coordinates below are OSRS world coordinates from the live wiki's map data (the local copy
drops map widgets). Distances from coordinates are OSRS steps on open ground: a diagonal
counts as one tile, so a leg is `max(|dx|, |dy|)`. Where the path bends round buildings or
fences the real walk is a few tiles longer; those legs are marked as estimates.

## Counterpart street plan

- A small goblin camp north of Falador and east of the Taverley wall, between
  Taverley and Ice Mountain (`Goblin_Village.md`, map table). The goblin spawns span
  x 2951–2969, y 3481–3514, so the village is about 19 tiles wide and 34 deep, long north to
  south (live wiki, `Goblin (Goblin Village)` spawn list).
- **One way in, from the south.** "The only entrance to Goblin Village is from the south,
  along the path that runs from the gate to Taverley", reached by the path north of Doric's hut
  (`Goblin_Village.md`). The path runs north from Falador's north gate past Doric's hut
  (2952, 3451) to the village; the edges on the other three sides are closed.
- **The fire is the square.** A permanent fire stands in the middle at (2956, 3503)
  (live wiki, `Fire` page, Permanent fires). Everything faces it.
- **North end:** the largest building, the generals' hall, with General Bentnoze and General
  Wartface (bucket spawn in the generals' room at 2958, 3510, so the hall is about 7 tiles north
  of the fire). Dead trees stand in the north part.
- **East:** a building with the trapdoor to the goblin kitchen (quest only).
- **Centre-south:** a tower with two goblins on its top floor (spawns at 2955–2958, 3496–3497,
  plane 2), about 6 tiles south of the fire. Evergreen trees stand in the south part.
- **West:** Scrubfoot's cave (a seasonal sled course since 2020), and further north-west the
  Chaos Temple (2934, 3516) and the members' tight-gap shortcut to Burthorpe (2928, 3521).
- **East, outside:** the Mind Altar ruins (2981, 3513) are 25 tiles east as the crow flies, but
  "it's a very long walk around to the village" (`Goblin_Village.md`, Transportation): there is
  no east gate.
- Buildings are crude goblin huts, not a planned street. For Grubtown: one track in from the
  south, the fire as the open middle, the big hall closing the north end, huts round the
  sides, no gate other than the south one.

## Loops

### Attack, Strength, Defence, Hitpoints, Prayer: goblins, kill and bury

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: goblins, level 5, 23 spawns round the village plus 2 in the tower; always drop bones | `pages/wiki/Goblin_(Goblin_Village).md` (Locations, Drops) |
| B | bury bones on the spot (no station) | `pages/wiki/Bones.md`, `pages/wiki/Prayer.md` |
| C | the fire, the village's middle, where players stand between kills | `pages/wiki/Fire.md` (Permanent fires) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 0 | bones are buried where they drop |
| C to nearest goblin | 2 | coordinates: fire (2956, 3503), nearest spawn (2954, 3503) |
| C to goblin, mean of 23 ground spawns | 9 | coordinates: mean of `max(dx, dy)` from the fire over the spawn list (9.4) |
| C to farthest goblin | 22 | coordinates: spawn (2951, 3481), at the south end by the entrance |

Notes: free-to-play. Goblins are not aggressive, max hit 1, 12 Hitpoints, respawn in 35 ticks
(21 s). This is the village's real loop: a low-level combat spot where you bury every bone and
never bank. The drop table also gives a hammer (9/128), bronze weapons, a few runes, goblin mail
and (members) herbs; nothing a player stays for. If a player banks the bones instead, the bank
is Falador west, about 145 tiles away (see the cooking loop); nobody does that.

### Woodcutting, Firemaking: chop and burn in the village

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: dead trees (north part) and evergreen trees (south part), both give logs, level 1, 25 XP | `pages/wiki/Goblin_Village.md` (Locations), `pages/wiki/Dead_tree.md`, `pages/wiki/Evergreen_tree.md` |
| B | light the logs where you stand (no station) | `pages/wiki/Firemaking.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 0 | logs are lit beside the tree |
| fire to the north trees | about 8 | estimate: the wiki puts the dead trees in the north part, by the generals' hall about 7 north of the fire; no tree coordinates in the wiki |
| fire to the south trees | about 10 | estimate: the evergreens are in the south part, between the tower (6 south) and the entrance (about 22 south) |

Notes: free-to-play. Normal trees fall after one log and respawn in 36–60 s (`Dead_tree.md`),
so a player walks between the two groups. A beginner's chop-and-burn spot, not a reason to
come; any normal-tree grove does the same.

### Cooking: the fire that never goes out

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: Falador west bank (booths) | `pages/wiki/Falador_west_bank.md` |
| B | station: the permanent fire, "functionally identical to player-made fires" except it never burns out | `pages/wiki/Fire.md` (Permanent fires) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to Doric's hut | 93 | wiki table (`Anvil.md`, Locations: Falador row, distance from bank) |
| Doric's hut to B | 52 | coordinates: hut (2952, 3451) to fire (2956, 3503); path runs straight north, a few tiles more round the huts |
| A to B | about 145 | sum of the two legs above (estimate) |

Notes: free-to-play. There is no raw food in the village and no fishing spot near it, so this is
a station with no source. It exists; nobody runs it. Listed so Grubtown keeps the fire as a
working cooking station.

### Smithing: Doric's anvils to Falador (on Grubtown's road)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: Falador west bank (booths) | `pages/wiki/Falador_west_bank.md` |
| B | station: two anvils in Doric's hut, after Doric's Quest | `pages/wiki/Doric's_hut.md`, `pages/wiki/Anvil.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 93 | wiki table (`Anvil.md`, Locations: "93 (28.2 seconds)") |
| B to Goblin Village fire | 52 | coordinates, as above |

Notes: free-to-play, needs Doric's Quest. The wiki calls them "the closest anvils to any banks in
Falador" (`Doric's_hut.md`), but at 93 tiles they are "a fair walk away" (`Anvil.md`). The hut
is outside the village, on the path in, 52 tiles south of the fire. It belongs to Falador's
loops as much as Goblin Village's; Whitehold's sheet (#299) may list it too. One agent should
own it: whoever builds the road from Whitehold's north gate to Grubtown. A wheat field lies just
south of the hut (`Doric's_hut.md`); no mill is near, so it is no loop.

### Not loops (checked, nothing to copy)

- Chaos Temple, north-west (2934, 3516; 22 tiles west and 13 north of the fire): an altar to
  recharge prayer and monks of Zamorak (`Chaos_Temple_(Asgarnia).md`). The bone-offering bonus is
  the Wilderness temple's, not this one's (`Prayer.md`).
- Mind Altar, east (2981, 3513): Runecrafting, but the walk from the village goes the long way
  round and the essence comes from Falador's bank; it is Ice Mountain's, not the village's.
- Goblin kitchen, Scrubfoot's cave, the generals: quests and a seasonal sled run only.
- No shop, no bank, no farming patch in the village.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/asgarnia.rs::grubtown`,
`world.rs`, `combat.rs`).

- **None for the goblin loop.** Goblins (`NpcKind::Goblin`), bones on every kill, and burying
  bones (`items.rs`, Prayer XP) all exist. Grubtown already spawns goblins round its fire.
- **None for the fire.** Grubtown's worldgen `Fire` has no burn-out timer (only lit fires get
  one in `World::light_fire`), and fires take the Cook action, so it already works as the
  permanent fire.
- **Trees are a placement job, not a gap.** `ObjectKind::Tree` gives normal logs; Grubtown has
  no trees yet. A dead or evergreen look would be art only (#281), not a new mechanic.
- **The anvil hut on the road south has no counterpart.** The spot where Doric's hut stands
  (about 52 OSRS tiles south of the village) is where Driftmoor's Blackspire Fort hall now sits
  (`blackspire`, hall at t(622..646, 416..433), its anvil at t(629, 420) among black knights).
  A small smith's hut with two anvils on the Grubtown road needs a place; moving the fort is a
  kingdom-level ticket, not Grubtown's.
- **Goblin drop table differs from the counterpart** (not a loop gap, noted for #282):
  Driftmoor goblins drop coins, goblin mail, water runes and a bronze sword; the counterpart's
  drop a hammer (9/128), mind/earth/body runes, bronze axe, spear and arrows and an energy
  potion. Only the bones matter to a loop, and those match.
- **No prayer-recharge temple to the north-west** (the Chaos Temple's altar and its monks). An
  `Altar` object exists; the monks don't. Optional, not part of any loop.

## Bot chatter

Lines are game content: Driftmoor names only (Grubtown, Whitehold), no OSRS names.

Goblins, kill and bury:

- "goblins round the fire respawn quick"
- "just bury them, bank's miles away"
- "anyone else 1 defence here"
- "two up in the tower if the yard's busy"
- "got hit for 1 by a goblin lol"
- "ty for the bones"

Chop and burn:

- "dead trees up north by the hall"
- "more trees at the south end"
- "burn them where you stand, no bank anyway"
- "lit a fire on the path and got stuck lol"

Cooking on the fire:

- "fire in grubtown never goes out"
- "nothing to cook here tho, bring your own"

Anvils on the road south:

- "anvils on the road south are closest to whitehold bank tbh"
- "still a long walk to the bank from there"
- "forgot my hammer lol"
- "goblins drop hammers sometimes"

## Notes for #335 and the owner

- **Original loop needed.** Grubtown has one real loop (kill goblins, bury bones, no walk) and
  one beginner chop-and-burn spot. It has nothing for a mid-level player and no bank. #335
  should give it an original loop of OSRS length. Themes that fit a goblin camp without
  copying anything: a hide or bone trade with the generals' hall, a scrap smithy (goblins
  drop hammers in the counterpart), or making the fire part of a cooking loop by adding a raw
  food source within a normal leg (OSRS-like: about 15–30 tiles). The choice is #335's.
- **Sizing table corrections** (`README.md`, Grubtown row):
  - Loops (first guess) "~0: goblins only": closer to **1 real loop** (goblins, kill and bury)
    plus a stand-still chop-and-burn spot, a cooking fire with no food source, and the anvil
    hut on the road south shared with Whitehold. Still "gets an original loop".
  - Buildings now "0, none recorded": the worldgen places **four fenced huts** with dirt floors
    round the fire (`asgarnia.rs::grubtown`); they have no recorded roofs, so the measure found
    none. The counterpart has about five buildings (the generals' hall, the eastern kitchen
    building, the tower, and huts; estimate, the wiki names only the first three).
  - Banks (0) and agents (1) are right.
