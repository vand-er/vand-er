# Sunhollow (Sophanem)

Loop sheet for #322. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). The copy has no map
coordinates, so every coordinate below comes from the live wiki's map tags (the `{{Map}}`,
`ObjectLocLine` and polygon entries in each page's wikitext, fetched 2026-12-06). Leg lengths are
OSRS steps (a diagonal counts as one tile, so a straight walk is `max(|dx|, |dy|)`), worked out
from those coordinates. Where the walk bends round a pyramid, a building door or a ladder, the extra
tiles are my estimate and the leg is marked **(est.)**. A leg marked **(wiki)** is a number the wiki
prints. A leg marked **(guess)** has no coordinates behind it at all.

## Counterpart street plan

Sophanem is a walled city at the south end of the desert, "the high walls of Sophanem"
(`Sophanem.md`, Transportation). The walls enclose roughly 3270-3324, 2748-2810 (**est.**, about
55 x 62 tiles, read off the spawn coordinates of the guards, frogs and locusts inside). The one
gate is in the north wall (about 3288, 2809, **est.**); the magic carpet lands just outside it
(3287, 2813, `Magic_carpet` map). There is no square: the city is built round two pyramids. The big
northern pyramid (Jalsavrah, centre 3289, 2795, four doors at N 3289, 2801 / E 3295, 2794 / S 3289,
2789 / W 3283, 2795) fills the north-centre just inside the gate. The small southern pyramid
(Klenter's, 3295, 2773) sits in the middle of the south half. The Great Temple, a long hall with
pillars (3277-3286, 2764-2778), runs north-south along the west side. The Temple of the Lesser Gods
(centre 3310, 2800) holds the north-east corner, with the bank under it reached by a ladder
(3315, 2797). The market is a ring of stalls round the pyramids: blades north (3297, 2805), the
cloth shop with the spinning wheel east (3313-3319, 2782-2793), crafts east (3311, 2780), the bake
stall south-east (3304, 2770), the carpenter's house with an anvil east (3313, 2770), the spice
shop and the embalmer south-west (3284, 2756 and 3286, 2754). Outside, the River Elid runs past
the north-west corner (stepping stone at 3269, 2817) and round to the south, where the Necropolis
island lies across it. Menaphos is the walled city to the west (its carpet stop is 3245, 2813). A
climbable stretch of wall just east of the bank is a shortcut out to the camp north of the city,
west of the Agility Pyramid (3365, 2842). The edges are hard walls all round.

Refs: `Sophanem.md` (Transportation, Shortcut, Buildings, Marketplace), `Sophanem_bank.md`,
`Temple_of_the_Lesser_Gods.md`, `Great_Temple.md`, `Jalsavrah_Pyramid.md`,
`An_anonymous_looking_door.md`, `Klenter's_Pyramid.md`, `Magic_carpet.md`,
`Stepping_stone_(north_of_Sophanem).md`, `Necropolis.md`. The wall extent and gate position are
estimates from spawn coordinates, not from a drawn map.

## Loops

Sophanem has one bank, underground below the Temple of the Lesser Gods in the north-east. In OSRS
it needs the quest Contact!; without it the nearest bank is Nardah's, about 140 tiles away (see the
last loop). Driftmoor has no quest gates on banks, so the build only needs the bank itself.

All points are inside the walls unless said otherwise. Bank B is the ladder down in the temple
(3315, 2797, the bank page's map pin); the bankers stand a short way from the foot of the ladder,
so every leg to B carries about 2 tiles for the temple door and the ladder.

### Thieving: the pyramid tomb run (Pyramid Plunder)

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: the four pyramid doors; one leads to the guardian and the timed tomb rooms, the right one changes every 25 minutes; leaving always puts you at the north door (N 3289, 2801; E 3295, 2794; S 3289, 2789; W 3283, 2795) | `pages/wiki/Pyramid_Plunder.md`, `pages/wiki/An_anonymous_looking_door.md`, `pages/wiki/Jalsavrah_Pyramid.md` |
| B | bank: Sophanem bank, ladder in the temple (3315, 2797) | `pages/wiki/Sophanem_bank.md` |
| C | shop: bake stall, bread and cake for food (3304, 2770) | `pages/wiki/Nathifa's_Bake_Stall..md` |
| D | shop: embalmer, sells antipoison (3286, 2754) | `pages/wiki/Embalmer.md` |
| E | station: altar in the Great Temple, recharges prayer (3280, 2774) | `pages/wiki/Altar_(Sophanem).md`, `pages/wiki/Great_Temple.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A (north door, the exit) to B | 28 | **(est.)** coordinates: straight walk 26, plus about 2 for the temple door and ladder |
| B to A (east door) | 22 | **(est.)** coordinates: straight walk 20, plus 2 |
| B to A (south door) | 28 | **(est.)** coordinates: 19 round the pyramid's east side, 7 west along its south face, plus 2 |
| B to A (west door) | 34 | **(est.)** coordinates: 25 along the pyramid's north face, 7 down its west side, plus 2 |
| C to A (south door) | 21 | **(est.)** coordinates: straight walk 19, plus about 2 to skirt the small pyramid |
| D to A (south door) | 37 | **(est.)** coordinates: straight walk 35, plus about 2 past the small pyramid |
| E to A (west door) | 23 | **(est.)** coordinates: straight walk 21, plus about 2 for the temple door |
| C to B | 29 | **(est.)** coordinates: straight walk 27, plus 2 |

Notes: members-only, Thieving 21 for the first room, then a room every 10 levels up to 91
(`Pyramid_Plunder.md`, Experience). Inside: a 5-minute timer, a spear trap per room, urns (snake
bites that poison), a gold chest that can release a scarab swarm, a sarcophagus (Strength XP, can
release a mummy) and four tomb doors per room of which one is real. One of the fastest Thieving
methods (`Thieving.md`, `Thieving_training.md`). The wiki says banking the artefacts lowers XP
rates and players mostly don't; they leave by the north door, try the right door again, and walk to
the bank only to restock food and antipoison, or to the altar to top up prayer for Protect from
Melee. The rare sceptre from the chests teleports straight to the guardian. The walk inside the
pyramid (entry room to the rooms) is not a leg.

### Thieving: selling artefacts to the camp dealer

| Point | Station or source | Wiki page |
|---|---|---|
| B | bank: Sophanem bank (3315, 2797) | `pages/wiki/Sophanem_bank.md` |
| F | shop: the treasure dealer at the camp north of the walls, buys artefacts as notes (3344, 2828) | `pages/wiki/Simon_Templeton.md`, `pages/wiki/Pyramid_Plunder.md` (Rewards) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to F, over the wall shortcut | 33 | **(est.)** coordinates: straight walk 31, plus 2 for the ladder and the wall climb |
| B to F, through the north gate | 83 | **(est.)** coordinates: 27 to the gate (position estimated), then 56 to the camp |

Notes: members-only, and selling noted artefacts needs the easy Desert Diary. The wiki calls this
"not recommended" because the market pays about the same, so it is a side loop, but it is the
only thing that ties the city to the camp. Keep the wall shortcut so the leg stays short.

### Crafting: the spinning wheel by the bank

| Point | Station or source | Wiki page |
|---|---|---|
| B | bank: Sophanem bank (3315, 2797) | `pages/wiki/Sophanem_bank.md` |
| G | station: spinning wheel, inside the cloth shop (3316, 2790); the shop also sells silk, thread and needles | `pages/wiki/Spinning_wheel.md` (Locations, Sophanem row), `pages/wiki/Raetul_and_Co's_Cloth_Store..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to G | 10 | **(est.)** coordinates: straight walk 7, plus the ladder and the shop door |
| G to B | 10 | **(est.)** as above |

Notes: members-only; the wheel needs Icthlarin's Little Helper. A bank-standing loop: withdraw
flax or wool, spin, bank. There is no flax or sheep near Sophanem, so the source is the bank.
It is one of the closest wheel-to-bank walks in the desert.

### Agility: the agility pyramid north-east of the walls (neighbour place)

| Point | Station or source | Wiki page |
|---|---|---|
| H | station: the agility pyramid's base, start of the climb (pyramid centre 3365, 2842; top doorway 3364, 2841, plane 3) | `pages/wiki/Agility_Pyramid.md` |
| F | shop: the treasure dealer, pays 10,000 coins per pyramid top (3344, 2828) | `pages/wiki/Simon_Templeton.md` |
| B | bank: Sophanem bank (3315, 2797) | `pages/wiki/Sophanem_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| H (base, after the top doorway drops you) to F | 12 | **(guess)** the copy and the wikitext give the pyramid's centre and top, not its stairs; the base is about 12 tiles round, and the dealer stands off its south-west corner |
| F to H | 12 | **(guess)** as above |
| B to F | 33 | **(est.)** as the artefact loop, over the wall shortcut |

Notes: members-only, Agility 30. Climb five layers, take the pyramid top (11 kg) at the summit,
step into the doorway to drop back to the base, and sell the top at once to the dealer because its
weight drains run energy (`Agility_Pyramid.md`). Up to 26 laps an hour. Desert heat applies, so
players carry waterskins. The bank is only for restocking. The wiki places the pyramid "between
Sophanem and Nardah"; Wellspring's sheet (#321) may list it too, but Sophanem's wall shortcut and
carpet stop make it this city's loop. Driftmoor's counterpart is already built: the Sunken Pyramid
(`worldgen/regions/desert.rs`, `fn sunken_pyramid`), north-east of the town like the original.

### Combat / Slayer: the dungeon under the bank

| Point | Station or source | Wiki page |
|---|---|---|
| B | bank: Sophanem bank, on the dungeon's top level (bankers at 2798-2801, 5171, underground) | `pages/wiki/Sophanem_bank.md`, `pages/wiki/Sophanem_Dungeon.md` (Bank level) |
| I | monster drop: maze level, scarab mages (level 93) and locust riders (level 98), dark, with trapdoors and wall traps | `pages/wiki/Sophanem_Dungeon.md` (Maze level), `pages/wiki/Scarab_Mage.md`, `pages/wiki/Locust_rider.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to I (foot of the ladder to the maze) | 10 | **(guess)** the bank level is one room; the wiki's dungeon map is an image the copy and the wikitext don't give coordinates for |

Notes: members-only, needs Contact! started and a light source; without light, insects swarm
you. Scarabites are a Slayer task (`Slayer_monsters.md`). The draw is the bank one ladder away:
"a common stop before entering the lower Sophanem dungeon" (`Sophanem_bank.md`). Drops are mostly
runes, rune gear and noted resources (`Scarab_Mage.md` drop table), banked a ladder up. The cavern
level below is deadlier and isn't a loop anyone trains at.

### Banking without the city bank: Nardah (for reference)

| Point | Station or source | Wiki page |
|---|---|---|
| J | the north gate (about 3288, 2809, est.) | `pages/wiki/Sophanem.md` |
| K | bank: Nardah bank (about 3428, 2892, the Wellspring atlas point in `driftmoor/WORLD.md`) | `pages/wiki/Nardah.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| J to K | 140 | **(est.)** coordinates: straight walk; the real route bends round the river and the agility pyramid, so expect more |

Notes: before Contact! this is the walk players face, or they take the carpets (Sophanem to
Pollnivneach to Nardah). Driftmoor has no quest gate on the bank, so this is only a fallback the
owner may want if the bank is ever made conditional.

### Not loops

- The Great Temple altar (3280, 2774) only recharges prayer; it serves the tomb run above. The
  broken altar in the Temple of the Lesser Gods (3313, 2799) works only after Contact!.
- The carpenter's anvil (3313, 2770) is not on the wiki's anvil list; the nearest listed anvil is
  in the Ruins of Ullek, 220 tiles from the Sophanem bank (`Anvil.md`, Locations table, **(wiki)**).
  No smithing loop.
- Plague frogs, locusts and the plague cow are gone after Beneath Cursed Sands (`Sophanem.md`,
  Monsters). Klenter's pyramid is quest-only. Cooking pot spawns (5, `Cooking_Pots.md`) and the
  shops for daggers, crafting moulds and spices are pick-ups, not loops.
- The Necropolis across the river is a raid entrance (Tombs of Amascut), not skilling.
- The stepping stone north of the city (Agility 79) is a shortcut to a clue step, not a loop.

## Loop gaps

Checked against `driftmoor-core` (`world.rs` ObjectKind, `combat.rs` NpcKind, `creatures.rs` Cr,
`types.rs` ItemId, `stalls.rs`, `shortcuts.rs`, `rules/`) on 2026-12-06.

- **Bank in Sunhollow**: the town has no `BankBooth`. The counterpart's bank is underground below a
  temple; `LadderDown`/`LadderUp` exist, so it can be built either as a cellar or as booths at
  ground level. All loops above need it.
- **Pyramid thieving minigame**: none exists. Thieving is only the silk stall (`stalls.rs`,
  `rules/unlocks.rs`). The tomb run needs: entrance doors with one correct door that rotates on a
  timer, a guardian NPC, timed rooms (5 minutes), spear traps, urns that can bite and poison
  (`rules/poison.rs` exists), a gold chest that can release a swarm, a sarcophagus giving Strength
  XP that can release a mummy, tomb doors with one real exit per room, room level gates every 10
  Thieving levels, and artefact items. Optional: a lockpick item and a teleport item that drops at
  the guardian. All with original names. Thieving loop.
- **Artefact dealer and a pyramid-top item**: no NPC buys artefacts. The Sunken Pyramid ends in a
  coin item spawn (`fn sunken_pyramid`), not a heavy relic you hand in that respawns per lap. The
  agility loop needs the relic (with weight, since `rules/energy.rs` already drains by weight) and
  a buyer at a camp north of the walls. Agility and artefact loops.
- **Spinning wheel** (already on the spec's list) and **flax**: neither exists. `Wool` exists, but
  no ball of wool; `Bowstring` is shop-only. Crafting loop.
- **Scarab-type monsters** (a mage and a mounted lancer around level 93-98, plus a swarm) with
  original names: no `Cr` like them. `Scorpion`, `KingScorpion`, `Snake`, `KalphiteWorker` and
  `KalphiteSoldier` exist. Dungeon loop, and the swarm also serves the tomb run.
- **Light-source requirement and dungeon traps** (trapdoors that drop you a level, wall traps): no
  darkness mechanic or floor traps exist. Dungeon loop. The owner may cut this to a plain dungeon.
- **Desert heat and waterskins**: no heat mechanic and no waterskin item. It is OSRS, not RS3, and
  it shapes every desert loop (players carry waterskins). Owner decision; it is wider than this
  town.
- **Bake stall food**: no bread or cake items (`Kebab` exists and the general store sells it). A
  minor gap; a food shop with existing food works.
- **Wall shortcut**: `ShortcutKind::Climb` exists; it only needs placing on the east wall by the
  bank (no gap).
- Already present, no gap: `Altar` (pray-at), `Antipoison`, `Needle` and `Thread`, the magic
  carpet stop (`worldgen/transport.rs`, "Sunhollow" at 3285, 2813, matching the counterpart's
  3287, 2813), the Sunken Pyramid with log balances, ladders and stairs.

## Bot chatter

Lines only, in the voice of `driftmoor/docs/bot-chatter.md`. They use Driftmoor names (Sunhollow,
Wellspring for Nardah, the Sunken Pyramid), never OSRS ones.

Tomb run:
- "wrong door again"
- "right door moved, try east"
- "got bit by an urn snake lol"
- "pray melee from room 5 on"
- "bake stall south of the pyramid for food"
- "altar in the big temple tops prayer"
- "dont bank the junk, not worth the walk"

Artefacts to the camp:
- "camp guy north of the wall buys artefacts"
- "climb the wall by the bank, way quicker than the gate"

Spinning wheel:
- "wheel's in the cloth shop next to the bank"
- "bank, spin, bank. thats it"
- "forgot to bring wool lol"

Sunken Pyramid:
- "grab the top before the door"
- "sell the top straight away, its heavy"
- "fell off the gap again lol"
- "bring water, the heat gets u"

Dungeon under the bank:
- "bring a light or the bugs eat u"
- "bank's one ladder up, best part"
- "fell through a trapdoor lol"
- "mages hit hard, dont go in at 40"

## Notes for the owner (sizing table and current build)

- **Sizing row**: "~2 loops: the pyramid thieving" is low. The counterpart has 5 loops (tomb run,
  artefacts to the camp, spinning wheel to the bank, the agility pyramid, the dungeon under the
  bank), plus the Nardah fallback. OSRS banks 1 and banks now 0 are right. One agent is still
  right, but the tomb run is a whole minigame; it probably wants its own shared-mechanics ticket
  rather than being built inside the town ticket.
- **Footprint**: today's Sunhollow is 39 x 37 built (walls `t(884, 945)` to `t(928, 986)`, about
  45 x 42). The counterpart's walls are about 55 x 62 (**est.**). The rebuild needs the bigger box.
- **Layout**: today's build has a sun temple north-west, a graveyard with zombies north-east, a
  mausoleum over the tombs south-east, and houses south-west, with gates north and east. The
  counterpart has a great pyramid north-centre just inside a single north gate, the bank temple
  north-east, the long temple down the west side, a small pyramid in the middle of the south half,
  and shops round the pyramids. The graveyard sits where the bank temple should be. The east gate
  has no counterpart; the wall shortcut by the bank takes its job.
- **Tombs dungeon**: Driftmoor's tombs (`fn tombs_dungeon`, zombies, skeletons, scorpions) under
  the mausoleum fit the small southern pyramid better than the scarab dungeon under the bank. The
  owner decides whether the bank gets its own dungeon below it or the existing tombs move.
