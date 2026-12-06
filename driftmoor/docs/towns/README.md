# Towns: counterparts, sizing and loop sheets

Design notes for spec #284 (towns that look and work like towns). This index holds the
counterpart table, the six town rules and the sizing table, all for owner approval (#336). Each
town's loop sheet is its own file next to this one. Terms (town, counterpart, skilling loop,
source, original loop, loop gap, loop sheet, building) are from `CONTEXT.md`. Scale follows ADR 3:
loop legs are OSRS tiles one-to-one.

These are design notes, so they name OSRS places. Game content never does.

## Files

One file per town, named `<town-slug>.md`: the town's Driftmoor name, lowercased, spaces as
`-`, apostrophes dropped (`seers-rest.md`, `trading-post.md`). Ardenmoor and Crystalspire keep
one loop sheet each even though they get two build agents; the sheet says which loop sits in
which district.

| Town | Counterpart | Loop sheet | Ticket |
|---|---|---|---|
| Millbrook | Lumbridge | [millbrook.md](millbrook.md) | #297 |
| Ashford | Varrock | [ashford.md](ashford.md) | #298 |
| Whitehold | Falador | [whitehold.md](whitehold.md) | #299 |
| Fenwick | Draynor Village | [fenwick.md](fenwick.md) | #300 |
| Edgemere | Edgeville | [edgemere.md](edgemere.md) | #301 |
| Trading Post | Grand Exchange | [trading-post.md](trading-post.md) | #302 |
| Saltmouth | Port Sarim | [saltmouth.md](saltmouth.md) | #303 |
| Rimwick | Rimmington | [rimwick.md](rimwick.md) | #304 |
| Druidmere | Taverley | [druidmere.md](druidmere.md) | #305 |
| Thornhold | Burthorpe | [thornhold.md](thornhold.md) | #306 |
| Grubtown | Goblin Village | [grubtown.md](grubtown.md) | #307 |
| Hearthcoast | Catherby | [hearthcoast.md](hearthcoast.md) | #308 |
| Seer's Rest | Seers' Village | [seers-rest.md](seers-rest.md) | #309 |
| Camlorn | Camelot | [camlorn.md](camlorn.md) | #310 |
| Ardenmoor | East and West Ardougne | [ardenmoor.md](ardenmoor.md) | #311 |
| Yarrowfort | Yanille | [yarrowfort.md](yarrowfort.md) | #312 |
| Hemmerby | Hemenster | [hemmerby.md](hemmerby.md) | #313 |
| Khazmouth | Port Khazard | [khazmouth.md](khazmouth.md) | #314 |
| Witchhaven | Witchaven | [witchhaven.md](witchhaven.md) | #315 |
| Tree Hollow | Tree Gnome Village | [tree-hollow.md](tree-hollow.md) | #316 |
| Grand Treehold | Tree Gnome Stronghold | [grand-treehold.md](grand-treehold.md) | #317 |
| Skjoldvik | Rellekka | [skjoldvik.md](skjoldvik.md) | #318 |
| Sandport | Al Kharid | [sandport.md](sandport.md) | #319 |
| Dunerest | Pollnivneach | [dunerest.md](dunerest.md) | #320 |
| Wellspring | Nardah | [wellspring.md](wellspring.md) | #321 |
| Sunhollow | Sophanem | [sunhollow.md](sunhollow.md) | #322 |
| Hollowmere | Canifis | [hollowmere.md](hollowmere.md) | #323 |
| Ghostharbour | Port Phasmatys | [ghostharbour.md](ghostharbour.md) | #324 |
| Bogmoor | Mort'ton | [bogmoor.md](bogmoor.md) | #325 |
| Rotbridge | Burgh de Rott | [rotbridge.md](rotbridge.md) | #326 |
| Nightspire | Darkmeyer | [nightspire.md](nightspire.md) | #327 |
| Palmreach | Musa Point | [palmreach.md](palmreach.md) | #328 |
| Brimharbour | Brimhaven | [brimharbour.md](brimharbour.md) | #329 |
| Hidden Kraal | Shilo Village | [hidden-kraal.md](hidden-kraal.md) | #330 |
| Vinewood | Tai Bwo Wannai | [vinewood.md](vinewood.md) | #331 |
| Leafhaven | Lletya | [leafhaven.md](leafhaven.md) | #332 |
| Crystalspire | Prifddinas | [crystalspire.md](crystalspire.md) | #333 |
| Deephammer | Keldagrim | [deephammer.md](deephammer.md) | #334 |

Skill coverage, original loops, the merged loop gap list and merge suggestions come from #335
(suggested file: `coverage.md` here).
See [coverage.md](coverage.md) for all of these and the owner decisions the sheets raised.

## Counterpart table

Atlas coordinates are OSRS world coordinates (`driftmoor/WORLD.md`), so the first reason for
every row is that the town sits where its counterpart does. Positions are each town's atlas
point from WORLD.md. The second reason is what the town already is in Driftmoor.

| Town | Counterpart | Confidence | Reasoning |
|---|---|---|---|
| Millbrook | Lumbridge | high | At 3222, 3218 beside the river: the starter castle town with the swamp to its south. |
| Ashford | Varrock | high | The great walled city at 3213, 3428 with a palace, a square and two banks. In OSRS the bank-side anvils are south of the **west** bank (wiki: Varrock anvil building); spec user story 2 says east, so the loop sheet must settle it. |
| Whitehold | Falador | high | The white walled city at 2965, 3380 with a park and the mining guild. |
| Fenwick | Draynor Village | high | The market village with willows at 3093, 3245, with a jail and the haunted manor to the north. |
| Edgemere | Edgeville | high | The village by the ditch at 3094, 3491, at the Blightlands edge. |
| Trading Post | Grand Exchange | high | The exchange at 3155, 3490 between Ashford and Edgemere; the spec makes it the Grand Exchange counterpart. |
| Saltmouth | Port Sarim | high | The south-coast port at 3023, 3208 with a jail and ships south and to the holy isle. |
| Rimwick | Rimmington | high | Cottages and a mine at 2957, 3214. |
| Druidmere | Taverley | high | The druid village with the stone circle at 2895, 3445. |
| Thornhold | Burthorpe | high | The warrior town at 2900, 3540 below the troll highlands, with its warriors' hall. |
| Grubtown | Goblin Village | high | The goblin village at 2956, 3505. |
| Hearthcoast | Catherby | high | Fishing and crafting on the bay at 2810, 3440. |
| Seer's Rest | Seers' Village | high | The seer village at 2725, 3485, by the knights' castle. |
| Camlorn | Camelot | high | Camlorn Castle at 2757, 3477 is the knights' castle. More castle than town, but the spec gives it a loop sheet. |
| Ardenmoor | East and West Ardougne | high | The big western city, east half at 2662, 3305 and west half at 2530, 3300. |
| Yarrowfort | Yanille | high | The walled town in the south at 2600, 3090. |
| Hemmerby | Hemenster | high | The fishing contest town at 2640, 3440. |
| Khazmouth | Port Khazard | high | The southern port at 2665, 3160. |
| Witchhaven | Witchaven | high | The coast village east of Ardenmoor at 2720, 3285. |
| Tree Hollow | Tree Gnome Village | high | The gnome village at 2530, 3170. |
| Grand Treehold | Tree Gnome Stronghold | high | The gnome stronghold at 2465, 3440. |
| Skjoldvik | Rellekka | high | The fjord town at 2660, 3660. |
| Sandport | Al Kharid | high | The desert city past the toll gate at 3293, 3180. |
| Dunerest | Pollnivneach | high | The town at 3359, 2970 on the desert road south. WORLD.md calls it the oasis town; Pollnivneach is the town at that spot. |
| Wellspring | Nardah | high | The river town at 3428, 2892. |
| Sunhollow | Sophanem | high | The city of tombs at 3290, 2790. |
| Hollowmere | Canifis | high | The werewolf village at 3493, 3488, first stop past the holy river. |
| Ghostharbour | Port Phasmatys | high | The ghost port at 3687, 3497. |
| Bogmoor | Mort'ton | medium | It sits on Mort'ton's spot (3489, 3288), but WORLD.md gives it no role and the Driftmoor build (four huts in a swamp wood, an altar) has nothing yet that ties it to Mort'ton. |
| Rotbridge | Burgh de Rott | medium | It sits on Burgh de Rott's spot (3500, 3210) and has a bank like Burgh de Rott does, but WORLD.md gives it no role. |
| Nightspire | Darkmeyer | medium | The walled vampyre city at 3600, 3365. Darkmeyer has the walls and the bank, but the Meiyerditch slums share the area; the loop sheet may take loops from both. |
| Palmreach | Musa Point | high | The banana port at 2930, 3160. |
| Brimharbour | Brimhaven | high | The port on the island's north-west at 2760, 3178. |
| Hidden Kraal | Shilo Village | high | The hidden jungle village at 2852, 2955. |
| Vinewood | Tai Bwo Wannai | high | The woodcutting village at 2790, 3065. |
| Leafhaven | Lletya | high | The hidden elf town at 2300, 3170. |
| Crystalspire | Prifddinas | high | The elven city at 2230, 3360. |
| Deephammer | Keldagrim | high | The dwarven city under the mountains, in the dungeon band. |

### Places labelled as towns but not in the spec

The world map also labels these as towns. The spec gives them no loop sheet. The owner decides
whether any of them is a town in the glossary's sense (their likely counterparts are in
brackets): Ashwatch Refuge (Ferox Enclave), Brigand's Hollow (the Wilderness bandit camp),
Hrimstead (Neitiznot), Kingdom Isles (Miscellania), Grukgar (Gu'Tanoth), Corsair Isle (Corsair
Cove), Monkey Atoll (Ape Atoll).

## The six town rules

The acceptance rules for how a town looks (spec #284). Every town build and the final check
judge against these.

1. Roads lead somewhere: a square, a bank or a gate. There are no dead-end stubs or roads through buildings.
2. Every building has a door facing a road or path, and a reachable interior.
3. Building sizes are mixed, with gaps, gardens and fences between them.
4. Every building has a purpose that matches the station inside it.
5. Town edges are deliberate: walls where the counterpart has them, fields and fences where it doesn't.
6. The street plan follows the counterpart town's layout, and the building designs are original.

## Sizing table

Towns whose counterpart has two banks get two agents, split by district so the two never edit
the same file. Everything else gets one.

How the columns were found:

- **OSRS banks**: banks with booths or a bank chest in the counterpart town, from the wiki's
  `Bank` page and each town's page. Deposit boxes don't count.
- **Banks now, buildings now, built area now**: measured from the generated world on
  2026-12-06. For each town, everything inside the square its map label names (reach 45 tiles
  for a city, 30 for a town, 22 for an area, centred on the label). A bank is a cluster of bank
  booths; a building is a recorded roof; the built area is the bounding box of those roofs and
  booths, in tiles. Rebuilds will grow towns past these boxes (ADR 3), so read it as today's
  footprint, not a limit. To re-measure one town, use the inspector (`driftmoor/docs/worldgen.md`).
- **Loops (first guess)**: a rough count and the headline loops, to size the work. The town's
  loop sheet replaces it.

| Town | OSRS banks | Banks now | Loops (first guess) | Buildings now | Built area now | Agents | Districts |
|---|---|---|---|---|---|---|---|
| Millbrook | 1 (castle, top floor) | 1 | ~6: river and swamp fish to the castle range, trees and fires, sheep to the castle spinning wheel, swamp mine, bronze furnace and anvil, chicken and cow bones | 10 | 54 x 54 | 1 | |
| Ashford | 2 (west, east) | 2 | ~6: anvils by the west bank, south-east mine to the east bank, south-west mine to the west bank, palace trees, earth altar runs, tea stall | 25 | 77 x 99 | 2 | **West**: west bank and its anvil building, the square and fountain, the palace, the south-west mine and west gate. **East**: east bank, church, museum, the south-east mine and east gate. The boundary is the north-south road from the south gate through the square to the palace gate. |
| Whitehold | 2 (west, east) | 2 | ~4: mine to the furnace to the west bank, mining guild to the east bank, air altar runs, farming patches to the south | 22 | 78 x 75 | 2 | **West**: west bank, the furnace south-east of the square, the castle and north gate. **East**: east bank, the park, the mining guild entrance, the party hall and east gate. The boundary is the north-south street through the square. |
| Fenwick | 1 | 1 | ~4: willows to the bank, net fishing to the bank, market stalls, rooftop agility | 8 | 57 x 60 | 1 | |
| Edgemere | 1 | 1 | ~3: furnace by the bank, yews by the bank, range | 8 | 58 x 45 | 1 | |
| Trading Post | 1 (bankers in the exchange) | 0 | ~2: bank-standing processing, the anvils by Ashford's west bank | 1 | 9 x 9 | 1 | |
| Saltmouth | 0 (deposit box on the pier) | 0 | ~2: dock fishing, the ships | 6 | 49 x 48 | 1 | |
| Rimwick | 0 | 0 | ~2: the mine, drop or walk to a bank | 6 | 39 x 24 | 1 | |
| Druidmere | 0 | 0 | ~2: herb shop and Herblore, dungeon drops | 5 | 37 x 38 | 1 | |
| Thornhold | 1 (underground, below the inn) | 0 | ~2: cooking on the fire that never goes out beside that banker, the warriors' hall | 5 | 54 x 35 | 1 | |
| Grubtown | 0 | 0 | ~0: goblins only (gets an original loop, #335) | 0 | none recorded | 1 | |
| Hearthcoast | 1 | 1 | ~4: harpoon and cage fishing to the bank, range by the bank, farming patches | 12 | 60 x 19 | 1 | |
| Seer's Rest | 1 | 1 | ~5: maples and yews to the bank, flax to the spinning wheel to the bank, rooftop agility, coal | 12 | 48 x 43 | 1 | |
| Camlorn | 0 | 0 | ~1 | 3 | 33 x 29 | 1 | |
| Ardenmoor | 2 (north, south; both in the east half) | 2 (both east) | ~5: market stalls, rooftop agility, farming patches to the north, the docks | 41 (18 east, 23 west) | 80 x 75 east, 46 x 44 west | 2 | **East**: both banks, the market square, the castle, the docks. **West**: the walled west city behind its gate. The boundary is the wall between the halves. Both banks are in the east, so the east agent has the bigger share; the owner may prefer a north/south split of the east half instead. |
| Yarrowfort | 1 | 1 | ~2 | 8 | 45 x 36 | 1 | |
| Hemmerby | 0 | 0 | ~1: contest fishing (gets an original loop, #335) | 4 | 39 x 8 | 1 | |
| Khazmouth | 1 (bank chest by the docks) | 0 | ~3: cooking on the everlasting fire beside the bank chest, the anvil building west of it, the trawler | 7 | 33 x 29 | 1 | |
| Witchhaven | 0 | 0 | ~1 (gets an original loop, #335) | 4 | 25 x 20 | 1 | |
| Tree Hollow | 0 | 0 | ~1 | 0 | none recorded | 1 | |
| Grand Treehold | 2 (north in the great tree, south by the cave) | 1 | ~3: agility course, farming patches, the great tree's bank | 0 | none recorded | 2 | **Great tree district** (north and centre): the great tree and its bank. **South district**: the south bank by the cave and the main gate. The loop sheet (#317) draws the exact line. Not on the spec's expected list, but its counterpart has two banks; the owner may keep it at one agent. |
| Skjoldvik | 0 | 1 | ~4: pier fishing, rooftop agility, furnace, tanning | 13 | 54 x 51 | 1 | Driftmoor has a bank the counterpart lacks; the owner decides whether it stays. |
| Sandport | 1 | 1 | ~5: furnace to the bank, mine to the bank, shrimp spot, tanner, range | 17 | 69 x 75 | 1 | |
| Dunerest | 0 | 0 | ~1: rooftop agility | 8 | 55 x 39 | 1 | |
| Wellspring | 1 | 1 | ~2 | 8 | 56 x 50 | 1 | |
| Sunhollow | 1 | 0 | ~2: the pyramid thieving | 6 | 39 x 37 | 1 | |
| Hollowmere | 1 | 1 | ~2: rooftop agility | 9 | 55 x 28 | 1 | |
| Ghostharbour | 1 | 1 | ~2: bones to the ectofuntus, furnace | 6 | 35 x 37 | 1 | |
| Bogmoor | 0 | 0 | ~1: shade pyres (gets an original loop, #335) | 4 | 39 x 30 | 1 | |
| Rotbridge | 1 | 1 | ~1 (gets an original loop, #335) | 7 | 49 x 64 | 1 | |
| Nightspire | 1 | 1 | ~2 | 15 | 48 x 44 | 1 | |
| Palmreach | 0 | 0 | ~2: dock fishing, the banana plantation (gets an original loop, #335) | 6 | 39 x 28 | 1 | |
| Brimharbour | 0 | 0 | ~2: the agility arena | 14 | 53 x 48 | 1 | |
| Hidden Kraal | 1 | 1 | ~4: fly fishing to the bank, gem mine to the bank, furnace by the bank | 10 | 47 x 40 | 1 | |
| Vinewood | 0 | 0 | ~2: the hardwood grove | 6 | 32 x 21 | 1 | |
| Leafhaven | 1 | 1 | ~2 | 7 | 40 x 38 | 1 | |
| Crystalspire | 2 (north, south) | 2 | ~6: furnace beside the south bank, rooftop agility, forests to the north bank | 17 | 72 x 57 | 2 | **North**: the four northern clan districts, the north bank and the central tower. **South**: the four southern clan districts and the south bank with its furnace. The boundary is the east-west line through the central tower. |
| Deephammer | 1 | 1 | ~3: the blast furnace, the stalls | 0 | bank only (no roofs underground) | 1 | |

Totals: 38 towns, 43 agents (two each for Ashford, Whitehold, Ardenmoor, Grand Treehold and
Crystalspire). The town build tickets (#339 on) were published before this table; once the owner
approves it, one ticket re-splits them to match.

**Banks the counterpart has and Driftmoor lacks**: Trading Post, Thornhold, Khazmouth,
Sunhollow, Grand Treehold (second bank). The towns the spec lists as bankless (Thornhold,
Saltmouth, Palmreach, Dunerest) are bankless in OSRS too, except Thornhold.

## Loop sheet template

Every loop sheet uses these headings, in this order, so #335 and the town data in core (#285)
can be built from all 38 the same way.

```markdown
# <Town> (<Counterpart>)

Loop sheet for #<ticket>. OSRS names appear here only; game content stays original.

## Counterpart street plan

A few lines: where the square, the river or shore, the main road and the gates are; walls or
open edges; which way the main buildings face. Wiki refs.

## Loops

### <Skill(s)>: <short name>

| Point | Station or source | Wiki page |
|---|---|---|
| A | e.g. bank (booths) | `pages/wiki/...md` |
| B | e.g. furnace | `pages/wiki/...md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 14 | wiki table (`Furnace.md`, Locations) |

Notes: requirements, members-only, why players use it.

(one `###` per loop)

## Loop gaps

- Each station, mechanic or monster Driftmoor lacks that a loop above needs, and the loop it's for.

## Bot chatter

Per loop, a few lines in the bot chatter voice (`driftmoor/docs/bot-chatter.md`).
```

Notes for loop sheet authors:

- A point's kind is one of: bank (booths, chest or deposit box), station (range, furnace,
  anvil, spinning wheel...), resource node (rocks, trees, fishing spots), monster drop, shop, or
  farming patch.
- Distances are tiles walked on the path a player takes (OSRS steps: a diagonal counts as one
  tile), not a straight line. Say how each was found: a wiki table (the `Furnace` page lists
  tiles from each furnace to its bank), wiki text, or coordinates. The local copy drops the map
  widgets, so for coordinates use the live wiki's map for that page and say so. Mark guesses as
  guesses.
- List every loop the counterpart has, including ones that end in dropping or walking to a
  better bank elsewhere; the player picks the route.
- Check rules and numbers against the local wiki copy (`../osrs-wiki-local`, cloned next to
  this repo; see its CLAUDE.md); OSRS mechanics only, never RS3 (`CODING_STANDARDS.md`).
- If the sizing row above is wrong for your town (banks, loop count, districts), say so at the
  end of your sheet rather than editing this table, so the owner sees the change.
