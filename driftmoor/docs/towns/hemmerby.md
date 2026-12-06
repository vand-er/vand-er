# Hemmerby (Hemenster)

Loop sheet for #313. OSRS names appear here only; game content stays original.

**Hemenster has almost no skilling loops of its own.** It is a small members' town on the road
between Seers' Village and East Ardougne (`pages/wiki/Hemenster.md`), known for one thing: the
Fishing Contest. The contest spots are quest-only and give no XP, so the town's headline
"loop" is not a loop at all. It has no bank. What it does have is three anvils, a thieving
chest and a range in a short row of houses, with two guilds on its edges (the Fishing Guild to
the west, the Ranging Guild to the east) and a willow grove to the south. Every real loop below
either stands still (the chest, the archery targets) or walks 70 to 110 tiles to a bank in a
guild or another town. Hemmerby needs an original loop from the skill coverage ticket (#335);
see the note at the end.

Wiki refs are paths in the local copy (`../osrs-wiki-local`). The local copy drops map widgets,
so coordinates are OSRS world coordinates read from the "Show map" links on the live wiki's
pages (oldschool.runescape.wiki, December 2026), named per point. Distances from coordinates
are OSRS steps on open ground, `max(|dx|, |dy|)` (a diagonal counts as one tile); where the path
bends round fences and buildings the walk is longer, and those legs are marked as estimates.
Distances quoted from a wiki table are the wiki's own walked figures.

## Counterpart street plan

- **Where it sits:** a small town on the north-east shore of Lake Hemenster, on the road from
  Seers' Village (north-east) to East Ardougne (south) (`Hemenster.md`, `Lake_Hemenster.md`).
  The wiki's map centre is (2632, 3433). The town proper spans roughly x 2630–2650,
  y 3415–3455: about 20 tiles wide and 40 deep, long north to south (estimate from the
  coordinates below).
- **The contest enclosure is the middle.** A fenced stretch of shore with the four contest
  fishing spots (map centre 2632, 3431) and the contest judge (2640, 3437). One gate, kept by a
  guard who checks the fishing pass (2644, 3442) (`Fishing_Contest.md`, `Morris.md`). The north
  building has twelve large sewer pipes on its south wall, facing the water (2637, 3449;
  `Large_sewer_pipe.md`); the spot by the pipes is the one that gives the prize carp, the spot
  by the willow gives sardines (`Fishing_spot_(Hemenster).md`).
- **South row:** three buildings in a north-to-south line: the house with a range (the "pink bed
  home"), the chest building (chest upstairs at 2639, 3426, plane 1) and the anvil building with
  three anvils (2637, 3420). The chest building is "between the buildings with the range and
  anvil" (`Kandarin_Diary.md`, medium task 12; `Hemenster.md`, Buildings).
- **North-east:** the old man's house (2649, 3452), where the contest tips and a free
  glassblowing pipe are (`Grandpa_Jack.md`, `Hemenster.md`).
- **East:** the Ranging Guild compound, a fenced encampment needing 40 Ranged; doorman at
  (2658, 3440), centre (2668, 3428), tanner at its north side (2677, 3433), the shooting range
  at the south-east (judge 2672, 3418; targets 2680, 3426) and a tower in the middle whose top
  floor has four archer platforms (`Ranging_Guild.md`). A stone patio north of it has a ladder
  down to the Temple of Ikov dungeon (2668, 3458).
- **North:** McGrubor's Wood, fenced, quest-only, forester at the south entrance (2650, 3468)
  (`McGrubor's_Wood.md`).
- **South-west:** a grove of 11 willows (2628, 3415) just south-west of the anvils, then the
  Fishing Guild compound (gate area 2611, 3394; bank 2588, 3416), which needs 68 Fishing
  (`Fishing_Guild.md`, `Fishing_Guild_bank.md`).
- **South:** the road runs on to the farm patches north of Ardougne (2650, 3366) and Ardougne's
  north bank (2617, 3333).
- **Edges:** no town wall. The contest enclosure and both guilds are fenced; the rest is open
  road and grass. Buildings are small houses facing the water and the road, not a planned
  street. For Hemmerby: the fenced contest shore with one gate as the middle, a short row of
  three working houses (range, chest, anvils) south of it, the old man's house north-east, and
  the road out both ways.

## Loops

### Smithing: the three anvils to the guild bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: anvil building, 3 anvils, west of the Ranging Guild (2637, 3420) | `pages/wiki/Anvil.md` (Locations, Hemenster row), `pages/wiki/Hemenster.md` (Buildings) |
| B | bank: Fishing Guild bank (booths, deposit box; inside the guild, 68 Fishing) | `pages/wiki/Fishing_Guild_bank.md` |
| B' | bank: Ardougne north bank (booths), for players under 68 Fishing | `pages/wiki/Ardougne_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 73 | wiki table (`Anvil.md`, Locations: "73 (22.2 seconds): Fishing Guild") |
| A to B' | 86 | wiki table (`Anvil.md`, Locations: "86 (25.8 seconds): Ardougne North") |

Notes: members. Bars in, items out; nothing in Hemenster feeds it (no ore, no furnace). The
anvils are no closer to a bank than many others, so few players use them; they matter for
ironmen in the area and for anyone smithing between the two guilds. Driftmoor has no Fishing
level gate on its guild bank, so in Hemmerby every player would use the guild route.

### Thieving: the arrowtip chest (stand still)

| Point | Station or source | Wiki page |
|---|---|---|
| A | source: thieving chest, upstairs in the chest building (2639, 3426, plane 1); 47 Thieving, a lockpick, "Search for traps" | `pages/wiki/Chest_(steel_arrowtips).md`, `pages/wiki/Thieving.md` (Chests table) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to A | 0 | the player waits by the chest for it to re-lock |
| A to anvils | 6, plus the stairs | coordinates: chest (2639, 3426) to anvils (2637, 3420) |
| A to bank | about 75 | estimate: the anvil leg above plus 73 (`Anvil.md`); nobody banks, the loot stacks |

Notes: members. Each open gives 150 XP, 5 steel arrowtips and 20 coins; the chest stays looted
for 90 seconds (`Chest_(steel_arrowtips).md`; the `Thieving.md` table says 75 seconds, so the
two pages disagree; take 90 until checked in game). A Kandarin Diary medium task. At one open a
minute and a half it is a diary stop, not a training spot; players do it once.

### Woodcutting (Firemaking, Fletching): the willows south of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 11 willow trees, "North of Ardougne" (2628, 3415), just south-west of the anvils | `pages/wiki/Willow_tree.md` (Locations; coordinates from the live wiki's map) |
| B | bank: Fishing Guild bank (68 Fishing) | `pages/wiki/Fishing_Guild_bank.md` |
| B' | bank: Ardougne north bank | `pages/wiki/Ardougne_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to anvils | 9 | coordinates: willows (2628, 3415) to anvils (2637, 3420) |
| A to B | about 68 | estimate: the willows sit about 5 tiles nearer the guild gate (2611, 3394) than the anvils, so the anvil walk (73, `Anvil.md`) less 5 |
| A to B' | about 82 | coordinates: willows (2628, 3415) to bank (2617, 3333), straight south on the road |
| A to A | 0 | drop, or light/fletch the logs on the spot |

Notes: members (the area is). Willows need 30 Woodcutting and are the classic mid-level
power-chop tree; with banks 70–80 tiles off, players drop or fletch them. The wiki files the
grove under Ardougne, but it is 9 tiles from Hemenster's anvils and 82 from Ardougne's north
bank, so this sheet claims it for Hemmerby; Ardenmoor's sheet (#311) should not also build it.

### Cooking: the range house (a station with no source)

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: range in the "pink bed home", north of the chest building | `pages/wiki/Hemenster.md` (Buildings), `pages/wiki/Kandarin_Diary.md` (task 12 note) |
| B | bank: Fishing Guild bank | `pages/wiki/Fishing_Guild_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to chest building | about 5 | estimate: the diary puts the chest building between the range and anvil buildings, 6 tiles apart; no range coordinates on the wiki (`Range.md` does not list it) |
| A to B | about 80 | estimate: the anvil walk (73) plus the 5–10 tiles from the range to the anvils |

Notes: members. There is no real fish in town (the contest spots give nothing outside the
quest), and the Fishing Guild has its own range a short walk from its bank, so nobody cooks
here. Listed so Hemmerby keeps the range as a working station. Driftmoor's Hemmerby already
has a range house (`kandarin/hemmerby.rs`, `p(370, 426)`).

### Fishing: the contest spots (not a loop)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 4 contest fishing spots, rod and red vine worms (2632, 3431); quest only | `pages/wiki/Fishing_spot_(Hemenster).md`, `pages/wiki/Fishing_Contest.md` |
| B | the contest judge, who takes the catch (2640, 3437) | `pages/wiki/Bonzo.md` |
| C | the sewer pipes on the north building (2637, 3449); garlic in the third pipe moves the rival off the best spot | `pages/wiki/Large_sewer_pipe.md`, `pages/wiki/Fishing_Contest.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 8 | coordinates: spots (2632, 3431) to judge (2640, 3437) |
| A to C | 18 | coordinates: spots (2632, 3431) to pipes (2637, 3449); the prize spot is the one by the pipes, so in practice nearer |
| gate to B | 5 | coordinates: gate guard (2644, 3442) to judge (2640, 3437) |

Notes: members, Fishing 10. Three casts during the Fishing Contest quest, 0 XP: sardines from
the spot by the willow, a giant carp from the spot by the pipes. After the quest the spots are
closed until Land of the Goblins, which reopens them for whitefish only (Fishing 40, 70 XP,
slimy eel bait), again as a quest step (`Fishing_spot_(Hemenster).md`). This is why the town
exists and why it has no repeatable fishing: the counterpart's fishing loop is the guild's,
next door.

### Crafting: hides to the archers' tanner

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: Seers' Village bank (booths) (2725, 3492) | `pages/wiki/Seers'_Village_bank.md` |
| B | shop: the Ranging Guild's tanner, 40 Ranged, no right-click trade (2677, 3433) | `pages/wiki/Tanner.md` (table: Leatherworker), `pages/wiki/Leatherworker.md`, `pages/wiki/Ranging_Guild.md` (Tannery) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 106 | wiki table (`Tanner.md`: "106 (Seers' Village)") |
| B to Fishing Guild bank | about 115 | estimate: tanner to anvils (40 by coordinates, 2677, 3433 to 2637, 3420) plus 73 |

Notes: members, 40 Ranged to enter. The wiki says it plainly: "there is no nearby bank"
(`Ranging_Guild.md`). Hides come from the bank, not from anything nearby. A detour, not a
loop anyone runs; it belongs to the Ranging Guild, which Driftmoor does not have (see gaps).

### Ranged: the archery targets and the tower archers (stand still)

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: competition judge, 200 coins for 10 bronze arrows (2672, 3418) | `pages/wiki/Competition_Judge.md`, `pages/wiki/Ranging_Guild.md` (Shooting Range) |
| B | station: the targets, 0–1,000 points a round, 1 Ranged XP per 2 points, 1 archery ticket per 10 (2680, 3426) | `pages/wiki/Target_(Ranging_Guild).md` |
| C | monster drop: tower archers on four platforms, top floor, levels 19/34/49/64 (north to west); they drop the arrows they shoot | `pages/wiki/Tower_Archer.md` |
| D | shops: arrows, bows, armour, thrown weapons, and the ticket exchange | `pages/wiki/Ranging_Guild.md` (Shops) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 8 | coordinates: judge (2672, 3418) to targets (2680, 3426) |
| tower to C | 13 | coordinates: platform centres (2668, 3443), (2681, 3430), (2668, 3417), (2655, 3430) are each 13 from their midpoint (2668, 3430), taken as the tower centre (estimate); plane 2 |
| Hemenster centre to guild gate | 26 | coordinates: (2632, 3433) to doorman (2658, 3440) |

Notes: members, 40 Ranged. No bank trip: the player buys arrows from the judge and shoots, or
stands on the tower and picks up the archers' arrows. It is the Ranging Guild's, not the
town's; listed because the wiki counts the guild as part of Hemenster.

### Farming: the patches north of Ardougne (shared with Ardenmoor)

| Point | Station or source | Wiki page |
|---|---|---|
| A | farming patch: two allotments, a flower patch and a herb patch, with a gardener (2650, 3366; gardener 2667, 3375) | `pages/wiki/Allotment_patch.md`, `pages/wiki/Herb_patch.md`, `pages/wiki/Kragen.md` |
| B | bank: Ardougne north bank | `pages/wiki/Ardougne_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to Hemenster centre | 67 | coordinates: patch (2650, 3366) to (2632, 3433) |
| A to B | 33 | coordinates: patch (2650, 3366) to bank (2617, 3333) |

Notes: members. The wiki's patch tables link "North of Ardougne" to Hemenster and place the
gardener in Hemenster, but the patch is twice as far from Hemenster as from Ardougne's bank.
Ardenmoor's sizing row already lists "farming patches to the north"; Ardenmoor (#311) owns it.

### Next door: the Fishing Guild (Driftmoor's Anglers' Guild)

The wiki counts the Fishing Guild as part of Hemenster, but Driftmoor already gives it its own
atlas point (Anglers' Guild, 2611, 3393 in `WORLD.md`) and its own compound in worldgen. Its
loops are listed here for completeness; they belong to the Anglers' Guild, not to Hemmerby.

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 11 cage/harpoon spots (2605, 3420) and 6 big net/harpoon spots (2603, 3420) on the guild piers | `pages/wiki/Fishing_spot_(cage,_harpoon).md`, `pages/wiki/Fishing_spot_(big_net,_harpoon).md`, `pages/wiki/Fishing_Guild.md` |
| B | bank: Fishing Guild bank (2588, 3416) | `pages/wiki/Fishing_Guild_bank.md` |
| C | station: range in the entrance hall, by the tool spawns (2605, 3397) | `pages/wiki/Fishing_Guild.md` (Entrance hall) |
| D | resource node: minnow spots on the platform (2614, 3445), traded for raw sharks; no banking | `pages/wiki/Fishing_spot_(minnow).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 17 (cage), 15 (big net) | coordinates: spots to bank (2588, 3416) |
| C to B | about 20 | estimate: coordinates give 19 (2605, 3397 to 2588, 3416), plus the guild gate |
| guild gate to Hemenster anvils | 26 | coordinates: master fisher by the gate (2612, 3392) to anvils (2637, 3420) |

Notes: members, 68 Fishing to enter, +7 invisible Fishing boost inside. "Historically, aside
from Catherby, the Fishing Guild has been one of the most popular places to fish because of
the nearby bank" (`Fishing_Guild.md`).

### Not loops (checked, nothing to copy)

- Temple of Ikov dungeon, ladder on the patio north of the Ranging Guild (2668, 3458): lesser
  demons, ice spiders and others, used for safespot combat training (`Hemenster.md`, Caves).
  Combat, not a town loop; a dungeon ticket's.
- Goblin Cave (entrance 2622, 3395, south of the Fishing Guild): goblins and giant bats, quest
  content (`Goblin_Cave.md`).
- McGrubor's Wood: fenced, quest-only (red vine worms) (`McGrubor's_Wood.md`).
- Ducks (53) and rats: in the Fishing Guild grounds; nothing a player stays for (`Duck.md`).
- Free glassblowing pipe in the old man's house: one pickup, no sand or furnace nearby.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/kandarin/hemmerby.rs`,
`world.rs` `ObjectKind`, `combat.rs` `NpcKind`, `creatures.rs`, `rules/`, `types.rs`).

- **Anvils: placement, not a gap.** `ObjectKind::Anvil` and smithing exist (`rules/smithing.rs`);
  Hemmerby has no anvil yet. Needs a three-anvil house in the south row.
- **Thieving chest: gap.** Thieving in Driftmoor is the silk stall only (`rules/unlocks.rs`).
  There is no lockpick item, no "search for traps" chest, no re-lock timer, and no steel
  arrowtips item (`types.rs` has `BronzeArrowtips` only). `CryptChest` is a one-off crypt reward
  chest, not a thieving chest. Needs: a thievable chest object (level, XP, loot, re-lock
  ticks), a lockpick, steel arrowtips.
- **Willows: placement, not a gap.** `ObjectKind::WillowTree` exists; none stand near
  Hemmerby.
- **Range: none.** Hemmerby's first house already has `O::CookingRange`.
- **Rod and bait fishing: gap** (contest spots only, which are not a loop). Driftmoor fishing is
  `FishingSpotNet` and shrimps only; no rod, no bait, no sardines, no carp. Hemmerby's pier
  uses net spots today. Not needed for a counterpart loop (the contest is quest-only), but the
  town's identity is rod fishing, so #335's original loop may want it.
- **Archers' guild: gap (and an owner question).** Driftmoor has no Ranging Guild counterpart:
  no atlas point in `WORLD.md`, no compound, no archery target minigame, no tickets or ticket
  shop, no tower archers. `NpcKind::Ranged` is a generic ranged attacker. The tanner NPC
  (`NpcKind::Tanner`, `rules/crafting.rs`) exists and could be placed there.
- **Guild bank level gate: difference, not a gap.** Driftmoor's Anglers' Guild bank has no
  Fishing requirement (`kandarin.rs`, `bank(b, 369, 483, 381, 491)` inside a plain `fenced` compound), so it
  serves every Hemmerby loop above. The counterpart's needs 68 Fishing; the owner decides
  whether the guild gate gets a level check.
- **Farming patches** (allotment, flower, gardener): Ardenmoor's gap, not Hemmerby's. Only
  `FarmingHerbPatch` exists.

## Bot chatter

Lines are game content: Driftmoor names only (Hemmerby, the Anglers' Guild, Ardenmoor, Seer's
Rest), no OSRS names. The archers' guild has no Driftmoor name yet, so its lines say "archery
yard".

Anvils to the guild bank:

- "anvils in hemmerby, bank's in the anglers guild"
- "anglers bank is closer than ardenmoor tbh"
- "forgot my hammer lol"
- "nothing to smelt round here, bring bars"

Arrowtip chest:

- "chest upstairs next to the anvils"
- "need a lockpick for that chest"
- "chest trap got me lol"
- "waiting on the chest again"
- "not worth it for xp, just the once"

Willows:

- "willows just south of hemmerby"
- "just drop them, bank's miles"
- "anglers bank if you want to bank them"
- "who's chopping all the willows"

Range house:

- "range in the first house"
- "anglers guild range is right by the bank tho"

Contest spots:

- "contest spots don't give xp"
- "only fished there for the contest"
- "put garlic in the pipe, ty for help"
- "best spot's the one by the pipes"
- "lost the contest to a guy who smelled lol"

Tanner and archery yard:

- "tanner in the archery yard, no bank near"
- "seer's rest bank is the closest for hides"
- "200 coins a go at the targets"
- "tower archers drop arrows, pick them up"

Farm patches (Ardenmoor's loop, heard on the south road):

- "patches south of hemmerby, ardenmoor bank's closer"

## Notes for #335 and the owner

- **Original loop needed.** Hemmerby's counterpart has no repeatable loop of its own that a
  player trains at: the contest spots are quest-only with 0 XP, the anvils and range have no
  source in town, the chest re-locks every 90 seconds, and the willow grove is a drop-or-walk
  spot on the edge. The real loops nearby are the two guilds'. #335 should give Hemmerby an
  original loop of OSRS length (legs of about 15–30 tiles) that fits a fishing-contest town
  without copying the contest: rod or bait fishing on the contest shore with the range house
  as the cook stop and the Anglers' Guild bank as the bank, or a bait trade with the tackle
  shop Hemmerby already has. The choice is #335's.
- **The archers' guild.** The wiki counts the Ranging Guild as part of Hemenster. Driftmoor has
  no counterpart for it. The owner decides whether it becomes its own atlas point (like the
  Anglers' Guild), part of Hemmerby's build, or nothing. If part of Hemmerby, Hemmerby gains
  the tanner and the archery loop, and its build is bigger than one agent's small-town share.
- **The willow grove** is claimed here for Hemmerby (9 tiles from the anvils); Ardenmoor (#311)
  should not build it too.
- **Sizing table corrections** (`README.md`, Hemmerby row):
  - Loops (first guess) "~1: contest fishing": contest fishing is **not a loop** (quest only,
    0 XP). The town has **4 small loops**: anvils to the guild bank (73), the arrowtip chest
    (stand still), willows (drop, or about 68 to the guild bank) and a range with no source;
    plus the Ranging Guild's tanner and archery if the owner makes it part of Hemmerby. Still
    "gets an original loop".
  - Buildings now "4": the counterpart has about **6** in the town proper (range house, chest
    building, anvil building, the north building with the pipes, the old man's house, the
    patio; estimate from `Hemenster.md`, Buildings), not counting the two guilds.
  - Built area now "39 x 8": the counterpart's town is about **20 x 40, long north to south**
    (estimate from coordinates), while Hemmerby is one east-west row of four houses. The
    rebuild should turn it: contest shore in the middle, working row to the south, old man's
    house north-east.
  - Banks (0) and agents (1) are right.
