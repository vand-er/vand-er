# Dunerest (Pollnivneach)

Loop sheet for #320. OSRS names appear here only; game content stays original.

Coordinates below are OSRS world tiles (x, y) taken from map pins on the live wiki
(`https://oldschool.runescape.wiki/w/<Page>?action=raw`, the `{{Map}}`, `LocLine` and
`ObjectLocLine` fields), because the local copy drops the map widgets. Leg lengths are OSRS
steps, where a diagonal counts as one tile, so on open ground a leg is `max(|dx|, |dy|)`
between two pins. Many pins are `r=4` squares (the object is somewhere in a 9 x 9 box), so a
pin-to-pin leg can be off by a few tiles. Where walls, stairs, a carpet ride or a dungeon make
the real path longer, or a point has no pin, the number is marked **(est.)**.

The counterpart has **no bank**, and that shapes every loop: Pollnivneach loops resupply
in town (food from the bar or the note exchanger) and never bank. Coins and coin pouches stack,
so the Thieving loops never fill up. The nearest banks are a carpet ride away (see
"Leaving town to bank" at the end of Loops).

## Counterpart street plan

- No town wall and no gate. Pollnivneach is a sandstone desert town of flat-roofed, mostly
  two-storey houses, about 40 tiles east-west (Menaphite tent 3333 to the mayor's house 3368)
  and 60 north-south (south carpet 2944 to the dyer 3004). Its edge is where the desert heat
  stops: inside town you need no water, step south or west and you do
  (`pages/wiki/Pollnivneach.md`, `pages/wiki/Desert_heat.md`). Open sand all round, no fences.
- A north-south main street runs the length of town, from the north carpet (3352, 3002) to
  the south carpet (3346, 2944). It is the desert road from the pass in the north and goes on
  south toward the river bridge and the pyramid.
- The square is in the middle (town pin 3358, 2974): a well (3359, 2972) and a fountain
  (3367, 2970) in it, the mayor's house on its east side (3368, 2971), the kebab shop
  (3354, 2975) and the blackjack seller (3350, 2971) on its west side.
- North half (bandit turf): the general store (3358, 2988) with the note exchanger
  (3360, 2988) and a market seller (3359, 2987) beside it, bandit houses up to y 3003, the dye
  trader's small house with a ladder (3364, 3002), the old hag (3345, 2987), and the house
  portal at the north-west corner (tablet landing 3340, 3004).
- South half (Menaphite turf): the bar (3359, 2957, a 10 x 7 building) on the south side of
  the square "right on the river", a snake charmer by it (3355, 2953), thug houses and a
  purple gang tent in the south-west (thugs 3333-3352, 2945-2961), desert snakes round the tent
  (3328-3331, 2952-2961).
- The River Elid runs south of town (crocodiles 3337-3364, 2921-2937 on both banks; jackals
  3329-3331, 2931-2933); its bridge is south-west of town (`pages/wiki/River_Elid.md`).
- The smokey well, the way into the Smoke Dungeon, stands alone in the desert about 50 tiles
  west of the square (3310, 2962).
- The rooftop agility course runs over the roofs from a basket by the bar (3351, 2962) north
  to a drying line by the dyer (3363, 3000); the roofs are the course, so roof heights and
  gaps between houses matter to the build.
- Refs: `pages/wiki/Pollnivneach.md`, `pages/wiki/The_Feud.md`,
  `pages/wiki/The_Asp_&_Snake_Bar..md`, `pages/wiki/Pollnivneach_general_store..md`,
  `pages/wiki/Fountain.md` (Pollnivneach version), `pages/wiki/Well.md`; pins from the live
  pages Pollnivneach, Ali the Barman, Ali the Kebab seller, Blackjack seller, Ali the dyer,
  Ali the Mayor, Ali the Hag, Market seller, Banknote Exchange Merchant, Rug Merchant,
  Pollnivneach teleport, Smokey well, Menaphite Thug, Bandit (Pollnivneach), Villager,
  Crocodile, Jackal, Snake (desert), Fountain, Well.

## Loops

### Agility: rooftop course

| Point | Station or source | Wiki page |
|---|---|---|
| 1 | course obstacle: basket (start, ground floor, 3351, 2962) | `pages/wiki/Basket_(Pollnivneach_Rooftop_Course).md` |
| 2 | obstacle: market stall (3349, 2970) | `pages/wiki/Market_stall_(Pollnivneach_Rooftop_Course).md` |
| 3 | obstacle: banner (3356, 2978) | `pages/wiki/Banner_(Pollnivneach_Rooftop_Course).md` |
| 4 | obstacle: gap (3363, 2976) | `pages/wiki/Gap_(Pollnivneach_Rooftop_Course).md` |
| 5 | obstacle: tree, jump-to (3367, 2977) | `pages/wiki/Tree_(Pollnivneach_Rooftop_Course).md` |
| 6 | obstacle: rough wall (3365, 2982) | `pages/wiki/Rough_wall_(Pollnivneach_Rooftop_Course).md` |
| 7 | obstacle: monkeybars (3358, 2985) | `pages/wiki/Monkeybars_(Pollnivneach_Rooftop_Course).md` |
| 8 | obstacle: tree, jump-on (3359, 2996) | `pages/wiki/Tree_(Pollnivneach_Rooftop_Course).md` |
| 9 | obstacle: drying line (finish, 3363, 3000), drop to ground in the north of town | `pages/wiki/Drying_line.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| 1 to 2 | 8 | pins |
| 2 to 3 | 8 | pins |
| 3 to 4 | 7 | pins |
| 4 to 5 | 4 | pins |
| 5 to 6 | 5 | pins |
| 6 to 7 | 7 | pins |
| 7 to 8 | 11 | pins |
| 8 to 9 | 4 | pins |
| 9 back to 1 (run on the ground) | 40 | pins (drying line to basket); the wiki gives 22 ticks of running, which is at most 44 tiles (`Pollnivneach_Rooftop_Course.md`) |

Notes: 70 Agility, members. 890 XP a lap (the drying line alone gives 540), 79 ticks over the
roofs plus 22 back, about 52k XP/h. Only the market stall can fail, and not past 85. Marks of
grace spawn on the roofs. Desert heat does not apply. Food for the odd fail comes from the
kebab shop or the bar. The course is a loop on its own; it needs no bank.

### Thieving: blackjacking bandits (north)

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster: bandits, level 41 bearded (45 Thieving) and level 56 (55 Thieving), pins 3354-3371, 2984-3003 | `pages/wiki/Bandit_(Pollnivneach).md` |
| B | a small empty house to lure into: the dye trader's house with a ladder (3364, 3002) | `pages/wiki/Thieving_training.md` (Blackjacking), `pages/wiki/Ali_the_dyer.md` |
| C | shop: note exchanger by the general store (3360, 2988), unnotes food at 5 coins an item | `pages/wiki/Banknote_Exchange_Merchant.md` |
| C' | shop: the bar, jugs of wine (3361, 2956) | `pages/wiki/Ali_the_Barman.md`, `pages/wiki/The_Asp_&_Snake_Bar..md` |
| D | shop: blackjack seller (3350, 2971), one-off purchase | `pages/wiki/Blackjack_seller.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (lure) | 4 to 15 | pins: nearest bandit (3360, 2999) to farthest (3354, 2987) |
| B to C | 14 | pins |
| B to C' | 46 | pins (the long way; most players use C) |
| B to D | 31 | pins (first trip only) |

Notes: 45 Thieving and part of The Feud. Lure the bandit out of sight of the others, knock it
out (31% at level 1 rising to 94% at 99), then two guaranteed pickpockets while it is out
(65 XP and 40 coins, or 84.3 XP and 50 coins for the level 56 kind). A failed knock-out makes it
attack; climbing the ladder resets it. Best Thieving XP at 45-49 (`Blackjack.md`,
`Thieving_training.md`).

### Thieving: blackjacking thugs (south)

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster: Menaphite thugs, level 55 (65 Thieving), pins 3333-3352, 2945-2961 | `pages/wiki/Menaphite_Thug.md` |
| B | the house next to the bar, south part (about 3353, 2957) | `pages/wiki/Thieving_training.md` (Blackjacking) |
| C | shop: the bar, jugs of wine (3361, 2956) | `pages/wiki/Ali_the_Barman.md` |
| C' | shop: note exchanger (3360, 2988) | `pages/wiki/Banknote_Exchange_Merchant.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (lure) | 4 to 20 | pins: nearest thug (3351, 2961) to farthest (3333, 2952); B has no pin **(est.)** |
| B to C | 8 | B estimated from "next to the bar", bar pin **(est.)** |
| B to C' | 31 | B estimated, merchant pin **(est.)** |

Notes: 65 Thieving and part of The Feud. 137.5 XP and 60 coins a pickpocket. This is the
fastest Thieving from 65 to 84 (up to about 260k XP/h at 99). Rogue equipment doubles loot.

### Combat and Slayer: crocodiles by the river

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster: crocodiles, level 63, aggressive (pins 3337-3364, 2921-2937) | `pages/wiki/Crocodile.md` |
| B | shop: the bar (food, 3361, 2956) | `pages/wiki/Ali_the_Barman.md` |
| C | water source: the well in the square (3359, 2972), for waterskins | `pages/wiki/Well.md`, `pages/wiki/Desert_heat.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A (nearest crocodile) | 19 | pins (bar to 3364, 2937) |
| B to A (middle of the pack, about 3350, 2930) | 26 | pins, centre estimated **(est.)** |
| A to C | 35 | pins (3364, 2937 to the well) |

Notes: a low-level Slayer task (from the Edgeville master in OSRS). South of town is desert, so
it needs waterskins. Jackals (pins 3329-3331, 2931-2933, aggressive to combat 42 or lower) share
the riverbank 31 tiles from the bar; level 5 desert snakes round the gang tent are 33 tiles
west of the bar. Neither is a loop on its own; both are hazards and quest drops
(`pages/wiki/Jackal.md`, `pages/wiki/Snake_(desert).md`).

### Slayer: the smokey well dungeon

| Point | Station or source | Wiki page |
|---|---|---|
| A | arrival: house portal (3340, 3004) or north carpet (3352, 3002) | `pages/wiki/Portal_(Player-owned_house).md`, `pages/wiki/Magic_carpet.md` |
| B | transport: smokey well, climb down (3310, 2962) | `pages/wiki/Smokey_well.md` |
| C | monster: dust devils, 65 Slayer, east groups (pins x 3209-3261, y 9347-9402) | `pages/wiki/Dust_devil.md`, `pages/wiki/Smoke_Dungeon.md` |
| C' | monster: dust devils, task-only multi area at the west end (pins x 3179-3189) | `pages/wiki/Smoke_Dungeon.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 42 | pins (portal to well; carpet to well is also 42) |
| square well to B | 49 | pins |
| B to C | about 45 | the landing below the well has no pin; fire giant pins (3294-3306) put it at the east end, nearest devils at x 3261 **(est.)** |
| B to C' | about 120 | winding tunnel west, pins only give the ends **(est.)** |

Notes: needs a facemask or slayer helmet (the smoke hits 20 every 20 ticks), part of Desert
Treasure I, 65 Slayer. Fire giants (level 86), pyrefiends and fire elementals live there too.
No bank: players teleport out and come back by house teleport.

### Leaving town to bank

None of the loops above banks, but a player who wants to can:

| Leg | OSRS tiles | How measured |
|---|---|---|
| thug house to south carpet (3346, 2944) | 13 | pins, house estimated **(est.)** |
| Nardah carpet (3400, 2917) to Nardah bank (3427, 2891) | 27 | pins (`Nardah_bank` page) |
| bandit house to north carpet (3352, 3002) | 12 | pins |
| Shantay Pass carpet (3312, 3108) to bank chest (3309, 3120) | 12 | pins (`Bank_chest.md`, Locations) |
| on foot, square to Nardah bank | about 110 | straight line is 83; the bridge is south-west, the wrong way **(est.)** |

Carpets cost 200 coins a ride (100 after Rogue Trader, free with the hard desert diary).

## Loop gaps

Checked against `driftmoor-core` (object kinds in `world.rs`, creatures in `creatures.rs`,
items in `types.rs` and `items.rs`, Thieving in `rules/unlocks.rs` and `stalls.rs`, Slayer in
`pvm.rs` and `slayer_rewards.rs`, transport in `worldgen/transport.rs`, the town in
`worldgen/regions/desert/dunerest.rs`).

- **Rooftop agility course**: Driftmoor has log balances and shortcuts only. Missing: climb,
  jump, swing and cross obstacles on roofs (upper floors), one obstacle with a fail chance that
  stops at a level, a lap with obstacles that must be done in order, and a finish-of-lap XP.
  Agility loop.
- **Marks of grace** (spawn on the course, traded for a light outfit elsewhere): missing.
  Agility loop. Shared with every rooftop town (Fenwick, Whitehold, Seer's Rest, Hollowmere,
  Skjoldvik, Ardenmoor).
- **Pickpocketing NPCs**: Thieving is only the silk stall today. Missing: pickpocket on an NPC,
  a stun and hit on failure, coins and coin pouches. Both Thieving loops.
- **Blackjack**: the weapon, Lure, Knock-out (31% to 94% by level), two guaranteed pickpockets
  on a knocked-out NPC, the NPC turning on you after a failed knock-out, line of sight between
  NPCs. Both Thieving loops.
- **Two gang monsters with original names**: a north gang (a level 41 and a level 56 kind) and
  a south gang (level 55). Driftmoor's `Bandit` is level 22 and lives in the desert camp, not
  in town. Both Thieving loops.
- **An unlock for blackjacking** in place of The Feud (an original quest, or a level gate the
  owner picks). Both Thieving loops.
- **Note exchanger NPC** (noted items exist; nobody unnotes them for a fee): Thieving loops.
  Rimwick's sheet lists the same NPC.
- **Jug of wine** sold at the bar (only beer exists): Thieving loops.
- **Blackjack seller shop**: Thieving loops.
- **Desert heat and waterskins**: no such mechanic. Driftmoor wells fill buckets only, the
  fountain buckets and vials (`rules/water.rs`). Crocodile and smokey well loops; also the
  reason the town edge matters.
- **Jackal monster**: missing. Crocodile loop (hazard only).
- **Crocodile as a Slayer task**: crocodiles exist (level 63, `Cr::Crocodile`, placed only at
  Wellspring), but no task gives them and none spawn south of Dunerest. Crocodile loop.
- **Dust devils, a facemask item, smoke damage in a dungeon, a task-only area**: all missing.
  Driftmoor's Smoke Well dungeon has ghosts and fire giants only. Pyrefiends and fire
  elementals are missing too. Smokey well loop.
- **Smoke Well distance**: Driftmoor's Smoke Well surface (`desert.rs`, t(925, 814)) is about 33
  tiles west of the Dunerest label; the counterpart's is 49 west of the square. At town scale it
  should be about 49 (ADR 3). This sits outside the town file, so it is a kingdom-level note.
- **Second carpet stop**: Driftmoor has one Dunerest stop (3350, 2942, the south one). The
  counterpart has north (3352, 3002) and south. Banking via the pass uses the north one.
- **House portal / player house**: Driftmoor has no player house (Construction is building
  plots). The counterpart's house portal is how players come back to the smokey well and the
  thieving houses. Owner decision; not needed for any loop to work.
- **Dye trader** (makes dyes from onions, redberries, woad): no dyes exist. Not a loop.
- Already in Driftmoor: kebabs (Dunerest Market), general store, snakes, crocodiles, fire
  giants, a dungeon under the well, a fountain object, a carpet stop, Slayer tasks from Orrin.

## Bot chatter

Original names only. "the well" is Driftmoor's Smoke Well; "wellspring" and "the pass" are
Driftmoor's own carpet stops. "marks" stands in for whatever the Agility token is called, and
the build agent renames the gangs.

**Agility: rooftop course**
- "basket by the bar is the start"
- "market stall jump still gets me"
- "fell off the stall again lol"
- "3 marks this lap"
- "70 agil for it btw"

**Thieving: bandits up north**
- "drag one into the little house with the ladder"
- "note guy by the store unnotes food, 5 each"
- "missed the knockout and he smacked me lol"
- "ladder resets him if he goes angry"
- "beards first, the scimitar ones at 55"

**Thieving: thugs down south**
- "thugs at 65, way better xp"
- "house right by the bar, wine's next door"
- "ran out of wine mid stun lol"
- "two pickpockets per knockout, be quick"

**Crocodiles**
- "crocs south of the bar, bring water"
- "forgot my waterskin lol"
- "jackals are over by the bridge, skip them"
- "fill up at the well in the square"

**Smokey well**
- "mask on before you go down"
- "went down without a mask lol"
- "good spot is all the way west"
- "no bank here, tele out when ur done"

**Leaving town to bank**
- "no bank in town"
- "carpet south to wellspring if you need to bank"
- "north carpet to the pass, chest is right there"

## Notes for the owner

Sizing-table corrections for the Dunerest row in `README.md`:

- **OSRS banks: 0** is right; keep the town bankless. The spec lists Dunerest among the
  bankless towns as a problem, but every loop here resupplies in town on purpose.
- **Loops: 5, not ~1**: rooftop course, bandit blackjacking, thug blackjacking, crocodiles, and
  the smokey well dungeon (plus the bank trip by carpet). One agent is still enough.
- **Built area**: the counterpart is about 40 x 60 tiles, long north-south. Driftmoor's
  Dunerest is 55 x 39 today and spread east-west, so the rebuild turns it on its side.
- **The town pool**: Driftmoor's Dunerest has a spring-fed pool in its market square, and
  WORLD.md calls it the oasis town. Pollnivneach has a well and a fountain, no pool. The owner
  decides whether the pool stays as an original touch or becomes a well and fountain.
- **Kingdom-level notes (triage tickets)**: move the Smoke Well surface to about 49 tiles west
  of the square; add a north carpet stop; put crocodiles (and jackals) on the river south of
  town if the river runs there in Driftmoor.
- Overlaps: the rooftop course mechanic and marks are shared with the other rooftop towns, and
  the note exchanger with Rimwick. Each should be built once (#335).
