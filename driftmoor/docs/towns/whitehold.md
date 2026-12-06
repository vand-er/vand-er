# Whitehold (Falador)

Loop sheet for #299. OSRS names appear here only; game content stays original.

**How legs were measured.** The local wiki copy has no map data, so point positions come from
the live wiki's map markup for each page (`{{Map}}` and `ObjectLocLine` entries in the page
source at oldschool.runescape.wiki, fetched 2026-12-06). A leg marked **coords** is the
step distance between those points (OSRS steps: a diagonal counts as one tile, so the larger
of dx and dy) plus a few tiles for doors, walls and buildings in the way. These are
**estimates**, good to about ±5 tiles. A leg marked **wiki table** or **wiki text** is quoted
from the page named and is exact.

Key positions (OSRS world coordinates, x east, y north):

| Place | Position | Source |
|---|---|---|
| West bank booths | 2945-2949, 3367 (bank 2943-2950, 3359-3374) | `Falador_west_bank` map, `Bank_booth` |
| East bank booths | 3010-3015, 3354 (bank 3009-3022, 3353-3359) | `Falador_east_bank` map, `Bank_booth` |
| Town square (teleport arrival) | 2964, 3378 | `Falador_Teleport` |
| Furnace | 2976, 3369 | `Furnace` table |
| North gate guards | 2962-2967, 3393-3398 | `Guard` |
| South gate guards | 3006-3007, 3321-3323 | `Guard` |
| Castle centre | 2974, 3342 | `White_Knights'_Castle` |
| Mining Guild entrance (ladder) | 3019, 3339 | `Mining_Guild` |
| Rooftop course start / last jump | 3036, 3341 / 3025, 3332 | `Rough_wall_(Falador_Rooftop_Course)`, `Edge_(...)` |
| Park tree patch (gardener, leprechaun) | 3004, 3374 / 3008, 3370 | `Heskel`, `Tool_Leprechaun` |
| Party Room | 3036-3056, 3371-3386 | `Falador_Party_Room` |
| Dwarven Mine stairs (north-east building) | 3060, 3377 | `Dwarven_Mine` |
| Spinning wheel | 2981, 3314 | `Spinning_wheel` |
| Air altar ruins | 2984, 3291 | `Air_Altar` |
| Yews south of the walls | 2996,3311; 3019,3315; 3041,3319 | `Yew_tree` |
| Cow pasture / chickens | 3025-3040, 3300-3311 / 3015-3031, 3283-3294 | `Cow`, `Chicken` |
| Farm patches (leprechaun) | 3053, 3305 | `Tool_Leprechaun` |
| West mine | 2903-2910, 3353-3366 | `West_Falador_mine`, rock pages |
| Crumbling wall (west wall shortcut) | 2936, 3356 | `Crumbling_wall_(Falador)` |
| Mahogany Homes office | 2988-2995, 3363-3368 | `Amy` |
| Range east of the east bank | 29 tiles from the bank | `Range` |

## Counterpart street plan

- A walled city on open farmland, no river: the walls run roughly x 2936-3064, y 3309-3395,
  about 130 by 87 tiles. The south wall steps: around y 3310 in the west half (the underwall
  tunnel is at 2948, 3311), around y 3329 in the east half (wall guards at y 3329).
- Two gates on the wiki's list (`Falador.md`, Entrances/exits): the **north gate** (about
  2965, 3394), road north to the barbarian village, the goblin village and the druid village;
  the **south gate** in the south-east (about 3007, 3324), road south to the port, the
  cottages and the air altar. Members shortcuts cross the west, north and south walls.
- The **square** sits just inside the north gate (2964, 3378). Round it: the general store and
  mace shop north-west, the shield shop north-east, the inn west, the **west bank** further
  west (south-west of the north gate), and the **furnace** immediately south-east.
- The **castle** fills the south-centre (about 2974, 3342), south of the square. Small shops
  (gems, chainmail, the spinning-wheel house) line the far south-west.
- The **park** fills the north-east quarter (2981-3032, 3367-3392) with a pond at its east end.
  The **east bank** sits right on its south edge; the **Mining Guild** entrance is about 15
  tiles south of the east bank, the rooftop course starts on the house just east of the guild,
  and the **Party Room** and the Dwarven Mine stairs building are on the far east side.
- So the city has two halves: a west half (north gate, square, west bank, furnace, castle) and
  an east half (park, east bank, guild, south gate). Farmland with cows, chickens and patches
  lies outside the south gate; yews line the outside of the south and east walls.

## Loops

### Smithing: west bank to the furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), west bank | `pages/wiki/Falador_west_bank.md` |
| B | furnace, south-east of the square | `pages/wiki/Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 40 | wiki table (`Furnace.md`, locations: "40 (12 seconds)", "closer to the west bank") |
| East bank to B (alternative) | ~40 | coords, estimate (step distance 36 plus the bank door) |

Notes: free-to-play. Ores are bought or brought in; the town has no ore of its own inside the
walls. Bronze, iron, steel, and in OSRS gold, mithril and up. The wiki says most players
prefer the desert town's furnace, so this one is the "close enough" option.

### Smithing: west bank to the anvils north of the walls

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), west bank | `pages/wiki/Falador_west_bank.md` |
| B | anvils in the smith's hut north of town (2950, 3452) | `pages/wiki/Anvil.md`, `pages/wiki/Doric's_hut.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 93 | wiki table (`Anvil.md`, by location: "93 (28.2 seconds)", out the north gate) |

Notes: there is **no anvil inside the walls** of the counterpart. The hut's anvils need the
smith's quest. It is a long loop by OSRS standards; most players smith elsewhere.

### Mining: Mining Guild to the east bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank | `pages/wiki/Falador_east_bank.md` |
| B | guild entrance ladder (3019, 3339), down to the guild mine | `pages/wiki/Mining_Guild.md` |
| C | resource node: coal (37), iron (4), mithril (5), adamantite (2) in the free area | `pages/wiki/Mining_Guild.md`, `pages/wiki/Coal_rocks.md` |
| D | bank chest in the members' area (3012, 9718) | `pages/wiki/Mining_Guild.md` (Bank chest) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~17 | coords, estimate (step distance 15 plus the bank door); `Falador.md` says "very close to the bank" |
| B to C (free area) | 5 to 35, ~20 typical | coords, estimate (ladder foot about 3020, 9739; coal 3026-3054, 9732-9753) |
| C to D (members' area) | 5 to 35, ~12 typical | coords, estimate (rocks 3015-3047, 9713-9726) |

Notes: needs 60 Mining (boostable). Members get a +7 hidden boost in their area, runite and
amethyst. Free players walk ore up the ladder to the east bank. Coal from here also feeds the
furnace loop.

### Mining: Dwarven Mine stairs to the east bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank | `pages/wiki/Falador_east_bank.md` |
| B | stairs down in the north-east building (3060, 3377) | `pages/wiki/Dwarven_Mine.md` |
| C | resource node: coal, iron, mithril, adamantite near the mine's south end | `pages/wiki/Dwarven_Mine.md`, `pages/wiki/Coal_rocks.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~50 | coords, estimate (step distance 48 through the park side); `Falador.md` calls it "fairly far away" |
| B to C | ~10 to 20 | coords, estimate (coal 3048-3051, 9775-9776 near the stair foot) |

Notes: free-to-play, no level gate. The members-only ore mine with its own bank sits further
into the same cave system; it belongs to the mine, not the town.

### Mining: the west mine, drop or bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: copper, tin, iron, coal (2903-2910, 3353-3366) | `pages/wiki/West_Falador_mine.md` |
| B | crumbling wall in the west wall (2936, 3356), 5 Agility, members | `pages/wiki/Crumbling_wall_(Falador).md` |
| C | bank (booths), west bank | `pages/wiki/Falador_west_bank.md` |
| D | furnace | `pages/wiki/Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~29 | coords, estimate |
| B to C | ~14 | coords, estimate (step distance 11 plus the bank door) |
| A to C via the north gate (no shortcut) | ~85 | coords, estimate (mine to north gate 58, gate to bank 26) |
| A to D via the wall | ~70 | coords, estimate |

Notes: a small low-level mine outside the west wall. Most players power-mine and drop. With
the wall climb it becomes a mine, bank and furnace loop.

### Cooking: east bank to the range

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank | `pages/wiki/Falador_east_bank.md` |
| B | range in a house east of the east bank | `pages/wiki/Range.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 29 | wiki text (`Range.md`, Range distances from a nearby bank: "29 spaces") |

Notes: free-to-play. The fountain east of the east bank (3038, 3353) fills jugs and buckets on
the way, about 25 tiles from the bank (coords, estimate). The range in the castle courtyard
listed at 13 spaces only applies to PvP worlds and is ignored here. No fish come into town;
food is banked raw meat, chicken (next loop) or bought.

### Combat drops: cows and chickens outside the south gate

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank | `pages/wiki/Falador_east_bank.md` |
| B | south gate | `pages/wiki/Falador.md` (Entrances/exits) |
| C | monster drop: cows (hides, beef, bones) | `pages/wiki/Cow.md`, `pages/wiki/South_Falador_Farm.md` |
| D | monster drop: chickens (feathers, raw chicken, bones) | `pages/wiki/Chicken.md` |
| E | range east of the east bank | `pages/wiki/Range.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~32 | coords, estimate (step distance 30 plus the bank door) |
| B to C | ~22 | coords, estimate (nearest cow 3029, 3311) |
| B to D | ~31 | coords, estimate (nearest chicken 3018, 3294) |
| E to A | 29 | wiki text (`Range.md`) |

Notes: free-to-play. Hides to the bank for Crafting money; bones buried in the field for
Prayer; raw meat cooked at the range. The farm also has a loom and a dairy churn.

### Woodcutting: yews outside the south wall

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank | `pages/wiki/Falador_east_bank.md` |
| B | south gate | `pages/wiki/Falador.md` |
| C | resource node: yew trees (2996,3311; 3019,3315; 3041,3319) | `pages/wiki/Yew_tree.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~32 | coords, estimate |
| B to C | 12 / 14 / 34 | coords, estimate (to each yew) |
| A to C round trip, nearest yew | ~88 | coords, estimate |

Notes: 60 Woodcutting, free-to-play. `Falador.md` says the east bank makes these yews
"popular for woodcutters". Normal and oak trees grow in the park for low levels (positions not
in the wiki data; a guess of 15 to 25 tiles from the east bank).

### Runebinding: east bank to the air altar

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank, with essence | `pages/wiki/Falador_east_bank.md` |
| B | south gate | `pages/wiki/Falador.md` |
| C | altar ruins (2984, 3291), entered with a talisman or tiara | `pages/wiki/Air_Altar.md`, `pages/wiki/Mysterious_ruins.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~32 | coords, estimate |
| B to C | ~34 | coords, estimate |
| A to C | ~66 | coords, estimate; `Air_Altar.md`: "The closest bank from there is Falador's east bank" |
| West bank to C (alternative) | ~94 | coords, estimate, out the south gate |

Notes: free-to-play, 1 Runecrafting. Essence comes from the essence mine via a teleport; the
player banks it here. Members with the hard diary use the bank chest at the crafting guild
south-west instead (out of town).

### Crafting: bank to the spinning wheel

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank | `pages/wiki/Falador_east_bank.md` |
| B | spinning wheel in the house east of the chainmail shop (2981, 3314) | `pages/wiki/Spinning_wheel.md` |
| A2 | bank (booths), west bank | `pages/wiki/Falador_west_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~45 | coords, estimate (step distance 40, around the castle) |
| A2 to B | ~58 | coords, estimate (step distance 53) |

Notes: free-to-play. No sheep or flax near the town; wool and flax are bought and banked. A
weak loop; players usually spin elsewhere.

### Farming: the park tree patch

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank | `pages/wiki/Falador_east_bank.md` |
| B | farming patch: tree patch in the park, gardener and tool leprechaun beside it | `pages/wiki/Falador_Park.md`, `pages/wiki/Tree_patch.md`, `pages/wiki/Tool_Leprechaun.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~22 | coords, estimate (step distance 20 to the gardener) |

Notes: members. One stop on a tree run, not a repeat loop: plant, pay the gardener, leave.

### Farming: the farm patches south of town

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank | `pages/wiki/Falador_east_bank.md` |
| B | south gate | `pages/wiki/Falador.md` |
| C | farming patches: two allotments, a flower patch and a herb patch, with a tool leprechaun and compost bin | `pages/wiki/South_Falador_Farm.md`, `pages/wiki/Herb_patch.md`, `pages/wiki/Allotment_patch.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~32 | coords, estimate |
| B to C | ~48 | coords, estimate (to the leprechaun at 3053, 3305) |
| C to leprechaun | under 5 | coords, estimate |

Notes: members. A herb run stop. Produce is noted at the leprechaun, so the bank leg is rare.

### Agility: the rooftop course

| Point | Station or source | Wiki page |
|---|---|---|
| A | course start: wall of the house east of the guild (3036, 3341) | `pages/wiki/Falador_Rooftop_Course.md` |
| B | last jump, landing by the guild entrance (3025, 3332) | `pages/wiki/Falador_Rooftop_Course.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (13 obstacles over the roofs) | about one minute a lap | wiki text ("One lap from start to start takes roughly one minute") |
| B to A (walk back) | ~11 | coords, estimate |

Notes: 50 Agility, members. Marks of grace spawn on the flat roofs (about one per 5-6 laps);
586 XP a lap. The east bank is ~25 tiles away for food.

### Thieving: guards at the gates

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), west bank | `pages/wiki/Falador_west_bank.md` |
| B | guards by the north gate (2962-2967, 3393-3398) | `pages/wiki/Guard.md` |
| C | guards by the south gate (3006-3007, 3321-3323) | `pages/wiki/Guard.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~30 | coords, estimate |
| East bank to C | ~32 | coords, estimate |

Notes: 40 Thieving, members. Food from the bank. Guards here are also farmed for clue drops.

### Construction: the contract office

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), east bank, with planks | `pages/wiki/Falador_east_bank.md` |
| B | contract office east of the furnace (2988-2995, 3363-3368) | `pages/wiki/Mahogany_Homes.md`, `pages/wiki/Amy.md` |
| C | a client's house somewhere in the city (varies each contract) | `pages/wiki/Mahogany_Homes.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~22 | coords, estimate |
| West bank to B | ~45 | coords, estimate |
| B to C | varies, roughly 10 to 60 | guess (the client houses are spread over the city) |

Notes: members minigame. Planks come from a sawmill outside the town.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` `ObjectKind`, `rules/`,
`items.rs`, `worldgen/regions/asgarnia.rs`).

- **Ores and bars above steel**: no mithril, adamantite or gold rocks, ores or bars (Smithing
  only has bronze, iron and steel). Needed for the guild and Dwarven Mine loops and the furnace.
- **Mining Guild level gate**: the guild stairs (`mining_guild_mine`) have no Mining 60 check,
  and the guild mine is coal and iron only, with no bank chest (Mining Guild loop).
- **The guild's surface position**: Driftmoor's guild hall is in the south-west with an anvil
  and a furnace inside; the counterpart's entrance is about 17 tiles south of the east bank
  (town build, not a shared mechanic).
- **Yew trees**: no `YewTree` object or yew logs (yew loop).
- **Spinning wheel**: no station (spinning loop). `Bowstring` exists only as a shop item.
- **Air altar entry**: the only air altar is the legacy one near Millbrook; there are no ruins
  south of Whitehold and no talisman entry (Runebinding loop). Essence comes from the essence
  cavern teleport, which exists.
- **Tree patch, allotment and flower patches, tool leprechaun, compost bin**: only
  `FarmingHerbPatch` exists (both Farming loops).
- **Rooftop agility course**: only `AgilityLogBalance` exists; no rooftop obstacles, laps or
  marks of grace (Agility loop).
- **Pickpocketing**: Thieving is stalls only; guards can't be pickpocketed (Thieving loop).
- **Contract construction**: Construction is building plots with a buyer; there are no
  client contracts (Construction loop). Low priority.
- **Chickens south of town**: cows and sheep are fenced between Whitehold and Rimwick, but no
  chickens; Driftmoor's field has sheep where the counterpart's farm has none (cow and chicken
  loop). Small worldgen fix, not a new mechanic.
- **Anvil in the north hut**: Driftmoor puts five anvils inside Whitehold (shield smith,
  castle armoury, mace shop, guild hall, guild mine); the counterpart has none inside the walls
  and two in a hut 93 tiles north. The town agent decides with the owner whether to remove
  them; this is a layout question, not a missing mechanic.

Present already: furnace, anvil, cooking range, bank booths, fountain, coal and iron rocks,
copper and tin, normal and oak trees, cows, the park boss and its holes, the herb patch,
Runebinding at an air altar, rune essence.

## Bot chatter

Original Driftmoor names only (Whitehold, east bank, west bank, the guild, the park, the north
gate, the south gate).

Smithing, furnace:
- "furnace is right by west bank"
- "east bank works too but west is closer"
- "smelting steel, 2 coal each"
- "anyone got coal to sell"

Smithing, north anvils:
- "no anvil in town, gotta walk north"
- "left my hammer in the bank lol"

Mining, guild:
- "guild ladder is just south of east bank"
- "need 60 for the guild"
- "coal's all over down there, lots of rocks"
- "full inv, banking"

Mining, deep mine stairs:
- "stairs in the east building go down to the mine"
- "long walk back to east bank tbh"

Mining, west mine:
- "west mine's tiny, just drop"
- "climb the wall, saves a lap round to the north gate"

Cooking:
- "range is east of east bank"
- "burnt the lot lol"
- "fountain's right there for water"

Cows and chickens:
- "cows out the south gate"
- "banking hides at east bank"
- "anyone buying hides"

Woodcutting:
- "yews just outside the south wall"
- "east bank's closest for the yews"
- "someone took my yew"

Runebinding:
- "altar's down the south road"
- "east bank, out south gate, altar. thats it"
- "forgot my talisman lol"

Spinning:
- "wheel's in the south of town past the castle"
- "far from the bank tbh"

Farming:
- "tree patch is in the park"
- "patches south of the farm, leave stuff with the guy there"

Agility:
- "roof course starts by the guild"
- "fell off the wall lol"
- "got a mark"

Thieving:
- "guards at north gate"
- "stunned again lol"

Construction:
- "contract office is south of the park"
- "anyone got planks"

## Notes for the sizing table (owner to review)

- **Loops**: the row says ~4; the counterpart has 14 loops above (3 Mining, 2 Smithing, 2
  Farming, and one each of Cooking, drops, Woodcutting, Runebinding, Crafting, Agility,
  Thieving, Construction). The core ones for the pilot are furnace, guild, yews, range, air
  altar and cows; the rest are members or minor.
- **Districts**: the row draws the line on "the north-south street through the square". In the
  counterpart the square is at x 2964 and the castle (x 2974) and south gate (x 3007) sit east
  of it. A cleaner line is about x 2985, between the furnace and the contract office:
  **west** = north gate, square, west bank, furnace, inn, castle, spinning-wheel house, west
  wall; **east** = park and tree patch, east bank, guild, rooftop course, Party Room, mine
  stairs, contract office, south gate and the farmland, yews and air altar outside it.
- **Layout today vs counterpart**: Driftmoor's Whitehold is about 75 by 65 tiles with the
  castle in the north-centre, the park in the south-east and the guild in the south-west. The
  counterpart is about 130 by 87 tiles with the castle south of the square, the park in the
  north-east and the guild south of the east bank. At full scale (ADR 3) the town nearly
  doubles in width; its neighbours or roads may need a kingdom-level ticket.
- **Gates**: Driftmoor has four gates (north, two east, south); the counterpart's wiki lists
  north and south only.
