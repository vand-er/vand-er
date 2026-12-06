# Crystalspire (Prifddinas)

Loop sheet for #333. OSRS names appear here only; game content stays original.

Wiki refs are paths in the local copy (`../osrs-wiki-local`, under `pages/wiki/`). The local copy
drops map widgets, so tile coordinates come from the live wiki's map data for the page named
(the `{{Map}}`, `LocLine` and `ObjectLocLine` entries in its source, fetched 2026-12-06).
The city lives in its own map area in OSRS (mapID 29, x 3210-3318, y 6026-6133), not at its
world-map spot, so its coordinates only make sense against each other. Legs are OSRS steps (a
diagonal is one tile), from the tile a player stands on to the tile they stand on next.

- **wiki table / wiki text**: the number is printed on the page named.
- **coords**: the step count between the two pins, straight. The data has no doors, so a leg
  into or out of a building is good to about 5 tiles.
- **guess**: one end has no coordinate; the reason is given.

Reference tiles used below (plane 0 unless said):

| Place | OSRS tile | Source |
|---|---|---|
| Tower of Voices (city centre) | 3263, 6083 | live `Tower of Voices`, `Prifddinas` |
| City gates (guard pairs) | north 3261-3266, 6133; south 3261-3266, 6026; west 3210, 6077-6082; east 3318, 6077-6082 | live `Guard (Prifddinas)` |
| North bank (Hefin district) | bankers 3255-3260, 6102-6113; booths 3255, 6104; 3256, 6104; 3256, 6110; 3258, 6104; 3258, 6110; deposit box 3259, 6105 | live `Prifddinas north bank`, `Bank booth`, `Bank Deposit Box` |
| South bank (Cadarn district) | bankers 3294-3299, 6057-6063; booths 3296, 6058-6060; deposit box 3295, 6062; poll booth 3294, 6058 | live `Prifddinas south bank`, `Bank booth`, `Bank Deposit Box`, `Poll booth` |
| Furnace, anvils | furnace 3287, 6052; anvils 3285, 6054; 3287, 6055; 3288, 6053 | live `Furnace`, `Anvil` |
| Mine entrance | 3269, 6047 | live `Cave entrance (Trahaearn mine)` |
| Boss platform (mining boss prison) | 3281, 6058 | live `Teleport Platform`, `Zalcano` |
| Singing bowls | south-east 3295, 6045 (Trahaearn); south-west 3239, 6066 (Ithell) | live `Singing bowl` |
| Yews | by the south bank 3287, 6061; 3288, 6065; 3292, 6067; south-east corner 3297, 6025; 3300, 6028; 3304, 6032 | live `Yew tree` |
| Magic trees | 3227, 6095; 3227, 6103; 3235, 6095; 3235, 6103 | live `Magic tree` |
| Teaks, mahoganies | teaks 3309, 6124; 3311, 6121; 3311, 6123; mahoganies 3301, 6128; 3301, 6132; 3304, 6127 | live `Teak tree`, `Mahogany tree` |
| Sawmill | operator 3315, 6116 (mill 3316, 6118) | live `Sawmill Operator (Prifddinas)`, `Sawmill` |
| Spirit tree | 3274, 6124 | live `Spirit tree` |
| Allotments and flower patch | gardener 3292, 6100; compost bin 3287, 6100; tool leprechaun 3295, 6105; farming shop 3296, 6089 | live `Oswallt`, `Compost Bin`, `Tool Leprechaun`, `Branwen` |
| Crystal tree patch | gardener 3293, 6119 | live `Pennant` |
| Sand pit | 3240, 6115 | live `Sand pit` |
| Spinning wheel, loom (seamstress shop) | wheel 3225, 6074; loom 3219, 6074; shopkeeper 3222, 6074 | live `Spinning wheel`, `Loom`, `Nia` |
| House portal | about 3239, 6070 | guess: no pin; "a singing bowl can be found just south of the house portal" (`Portal_(Player-owned_house).md`) and the portal's elf stands at 3237, 6072 (live `Ilfeen`) |
| Food shop with range and dairy churn | shop 3272-3276, 6103-6108; churn 3272, 6106 | live `Prifddinas Foodstuffs`, `Dairy churn` |
| Market stalls and guards | silk 3281, 6094; silver 3281, 6097; spice 3276, 6094; gem 3277, 6101; guards 3275, 6098; 3279, 6094; 3279, 6100 | live stall pages, `Guard (Prifddinas)` |
| Herb shop | shopkeeper 3286, 6118 | live `Llio` |
| Slayer dungeon entrance | 3225, 6045 (cave 3224, 6043) | live `Iorwerth Dungeon`, `Cave (Iorwerth Dungeon)` |
| Combat minigame portal | 3228, 6116 | live `The Gauntlet` |
| Treasure chest (tower office) | 3263, 6082 | live `Elven Crystal Chest` |
| Clan tower platforms (plane 2) | 3220, 6065; 3220, 6099; 3246, 6039; 3246, 6125; 3280, 6039; 3280, 6125; 3306, 6065; 3306, 6099 | live `Teleport Platform` |

## Counterpart street plan

- A round walled city about 108 tiles east-west by 107 north-south, closed by a crystal wall all
  the way round. Four gates sit on the compass points, each on an axis through the centre
  (north and south gates at x 3261-3266, west and east gates at y 6077-6082), so the main streets
  form a cross from the gates to the middle (`City_Gate_(Prifddinas).md`, live guard pins).
- The centre is not a square but the Tower of Voices, a round tower on a raised plaza (prayer
  altar, respawn point, treasure chest, the platform up to the library). The teleport arrival
  is just south of it (`Prifddinas.md`, Transportation).
- Eight clan districts ring the tower like the points of a compass rose, two per quarter
  (`Prifddinas.md`, Features; positions from the live pins): **north** Hefin (north bank, agility
  course start, sand pit, inn, minigame portal), **north-north-east** Meilyr (the market, food shop,
  herb shop, spirit tree), **east-north-east** Crwys (farm patches, farming shop, hardwood grove
  and sawmill), **east-south-east** Cadarn (south bank, yews, ranged and general shops),
  **south-south-east** Trahaearn (furnace and anvils, the mine and boss entrances, a singing bowl),
  **south-south-west** Iorwerth (slayer dungeon, armour and sword shops, a small gladiator ring),
  **west-south-west** Ithell (house portal, singing bowl, seamstress with wheel and loom),
  **west-north-west** Amlodd (magic trees, magic and staff shops).
- Each district has its own clan tower near the city edge with a teleport platform on top
  (plane 2) that links to the Tower of Voices' first floor (`Teleport_Platform.md`). Guards walk
  raised walkways (plane 2 pins in `Guard (Prifddinas)`), and the agility course runs over the
  rooftops of the north.
- Green and open inside: gardens, trees and stone paths between buildings; each district's
  buildings face its own street to the tower. No river runs through the city; the wiki names
  none. The sea and the city's dock are outside, west of the wall (`Prifddinas.md`, Sailing info).
- The two banks sit diagonally across the tower from each other: the north bank 24 tiles north
  and 6 west of the tower, the south bank 23 south and 33 east. Neither text nor data says which
  way their doors face.

**District split** (for the two build agents the sizing table proposes): the boundary is the
east-west line through the Tower of Voices (y 6083).

- **North**: Hefin, Meilyr, Crwys and Amlodd, the north bank, the tower itself, and the west and
  east gates' north halves. Loops: magic trees, hardwoods and the sawmill, both farming loops, sand,
  cooking, the market stalls, the herb shop, the agility course.
- **South**: Cadarn, Trahaearn, Iorwerth and Ithell, the south bank. Loops: smithing, the mine,
  the mining boss, crystal singing, both yew loops, the house portal, spinning and weaving, the
  slayer dungeon.
- Both: pickpocketing (elves in every district) and impling hunting (spawns all over).

## Loops

### Smithing: furnace and anvils by the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `Prifddinas_south_bank.md` |
| B | station: furnace | `Furnace.md` |
| C | station: anvil (3, next to the furnace) | `Anvil.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 11 | wiki table (`Furnace.md`, Locations: "11 (3.6 seconds)") |
| A to C | 8 | wiki table (`Anvil.md`, Locations: "8 (2.4 seconds)") |
| B to C | 2 | coords (furnace 3287, 6052; nearest anvil 3288, 6053; "directly adjacent") |

Notes: the closest anvil to a bank in the game and the second-closest furnace
(`Anvil.md`, `Furnace.md`, `Portal_(Player-owned_house).md`). Two loops in one building:
ore to bars at B, bars to items at C. `Prifddinas.md` words the distances as "11 ticks" and
"8 ticks"; the tables give tiles (3.6 seconds is 6 ticks of running), so tiles it is.

### Mining: the mine under the south-east to the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: the mine below the city (iron 26, silver 8, coal 19, gold 14, mithril 7, adamant 7, soft clay 10, runite 4) | `Trahaearn_mine.md` |
| B | bank (deposit only): the mine cart inside the mine | `Mine_cart_(Trahaearn_mine).md` |
| C | bank (booths) | `Prifddinas_south_bank.md` |
| D | station: furnace | `Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| Entrance to C | 27 | coords (entrance 3269, 6047 to booth 3296, 6059) |
| Entrance to D | 18 | coords (to the furnace at 3287, 6052) |
| A to B | short | guess: the cart is "on the south-eastern wall" of the mine; no coordinates for the rocks or the cart |

Notes: entrance "south-west of the entrance to" the boss prison (`Trahaearn_mine.md`). The only
place soft clay is mined without a bracelet (Mining 70). Iron rocks in threes make it a
power-mining spot; mined rocks drop crystal shards (1/65). Most players deposit at the cart
and never walk to C; coal and ore runs go to the furnace at D.

### Mining, Smithing, Runebinding: the mining boss below the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `Prifddinas_south_bank.md` |
| B | transport: teleport platform down to the prison | `Teleport_Platform.md` |
| C | in the prison: glowing rocks (mine tephra), a furnace (refine it), an altar (imbue it), the boss (throw it, then mine her) | `Zalcano.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 15 | coords (platform 3281, 6058 to booth 3296, 6059; "just west of the Cadarn district's bank") |
| Inside C | n/a | the prison is an instance; legs inside it belong to the minigame |

Notes: a group boss fought with Mining, Smithing and Runecraft instead of combat
(`Zalcano.md`). Damage scales with Smithing and Runecraft levels. The town leg that matters is the
short walk from the bank to the platform.

### Woodcutting: yews outside the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 yew trees "just outside the bank" | `Yew_tree.md`, `Prifddinas.md` (Cadarn district) |
| B | bank (booths) | `Prifddinas_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (3292, 6067) | 7 | coords |
| A to B (3288, 6065) | 8 | coords |
| A to B (3287, 6061) | 9 | coords |

Notes: Woodcutting 60. "Yews next to the south-eastern bank"
(`Pay-to-play_Woodcutting_training.md`); crystal shards drop while cutting. The town's main
woodcutting loop.

### Woodcutting: south-east yews to the south bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 yew trees in the south-east corner by the wall | `Yew_tree.md` |
| B | bank (booths) | `Prifddinas_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (3304, 6032) | 27 | coords |
| A to B (3300, 6028) | 31 | coords |
| A to B (3297, 6025) | 34 | coords |

Notes: the wiki counts 6 yews in the city; these are the other three. The fallback when the
bank yews are taken.

### Woodcutting: magic trees to the north bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 4 magic trees in a square (Amlodd district) | `Magic_tree.md`, `Prifddinas.md` (Amlodd district) |
| B | bank (booths) | `Prifddinas_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (3235, 6103 and 3235, 6095) | 20 | coords (to booth 3255, 6104) |
| A to B (3227, 6103 and 3227, 6095) | 28 | coords |

Notes: Woodcutting 75. "Fairly close to the Hefin district's bank just east"
(`Prifddinas.md`). Crystal shard chance 1/40 here (`Magic_tree.md`, Changes).

### Woodcutting, Construction: hardwoods to the sawmill

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 teak trees (north-east corner) | `Teak_tree.md` |
| B | resource node: 3 mahogany trees next to them | `Mahogany_tree.md` |
| C | shop / NPC: sawmill operator (logs to planks for coins; also sells nails, saws, cloth) | `Sawmill_Operator_(Prifddinas).md`, `Sawmill.md` |
| D | bank (booths) | `Prifddinas_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 5-8 | coords (teaks 3311, 6121 / 3311, 6123 / 3309, 6124 to the operator 3315, 6116) |
| B to C | 11-16 | coords (mahoganies 3304, 6127 / 3301, 6128 / 3301, 6132) |
| A to D | 51 | coords (teak 3309, 6124 to booth 3258, 6110) |
| B to D | 43 | coords (mahogany 3301, 6128) |
| C to D | 57 | coords |

Notes: Woodcutting 35 (teak) and 50 (mahogany). The operator stands "conveniently located near
the mahogany and teak trees" (`Sawmill_Operator_(Prifddinas).md`). Teaks here are the usual
spot for a 2-tick method using the rabbits nearby (`Teak_tree.md`); Driftmoor has no tick
manipulation, so that part doesn't carry over. Loop: chop, plank at C, bank at D or take
planks to the house portal.

### Construction: bank to the house portal

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `Prifddinas_north_bank.md` |
| B | station: house portal (Ithell district) | `Portal_(Player-owned_house).md` |
| C | shop: sawmill (planks, nails) | `Sawmill.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 40 | wiki text: "Closest POH to a bank, ~40 tiles" (`Portal_(Player-owned_house).md`); the 32 straight steps from booth to the guessed portal tile agree once streets are added |
| C to B | 80 | guess: 76 straight steps across the city, plus the streets round the tower |

Notes: an estate agent elsewhere moves the house here (Construction 70 for this location; the
move costs 50,000 coins, `Portal_(Player-owned_house).md`). Loop: withdraw planks, walk to B, build,
walk back.

### Farming: allotments and flower patch (Crwys district)

| Point | Station or source | Wiki page |
|---|---|---|
| A | transport: spirit tree (arrival point of a farm run) | `Spirit_tree.md` |
| B | farming patch: 2 allotments and a flower patch, with a gardener | `Allotment_patch.md`, `Flower_patch.md`, `Oswallt.md` |
| C | station: compost bin | `Compost_Bin.md` |
| D | NPC: tool leprechaun | `Tool_Leprechaun.md` |
| E | shop: farming shop | `Branwen's_Farming_Shop.md` |
| F | bank (booths) | `Prifddinas_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 24 | coords (spirit tree 3274, 6124 to the gardener 3292, 6100) |
| B to C | 5 | coords |
| B to D | 5 | coords |
| B to E | 11 | coords |
| B to F | 34 | coords (to booth 3258, 6104) |

Notes: no herb patch here (`Prifddinas.md`). The patches are reached on a farm run by spirit
tree or teleport, so the legs that matter are A to B and the short ones around B.

### Farming: crystal tree patch

| Point | Station or source | Wiki page |
|---|---|---|
| A | transport: spirit tree | `Spirit_tree.md` |
| B | farming patch: the only crystal tree patch, with a gardener | `Special_patches.md`, `Crystal_tree.md`, `Pennant.md` |
| C | farming patch: the allotments (the run's other stop) | `Allotment_patch.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 19 | coords (to the gardener 3293, 6119) |
| B to C | 19 | coords |

Notes: Farming 74; a sapling grown from an acorn in a plant pot. The grown tree is "harvested" for
crystal shards and can't get diseased (`Crystal_tree.md`).

### Crafting: sand pit to the north bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: sand pit (fills buckets with sand) | `Sand_pit.md` |
| B | bank (booths) | `Prifddinas_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 15 | coords (3240, 6115 to booth 3255, 6104) |

Notes: "the closest sand pit to a bank in the game" (`Portal_(Player-owned_house).md`,
`Prifddinas.md`). Players fill 27 buckets and bank; the sand goes into molten glass at a furnace
(the city's furnace is at the other bank, so glass is made elsewhere or by spell).

### Crafting: spinning wheel and loom (Ithell district)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `Prifddinas_north_bank.md` |
| B | station: spinning wheel, inside the seamstress's shop | `Spinning_wheel.md`, `Prifddinas'_Seamstress.md` |
| C | station: loom, same shop | `Loom.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 30 | coords (wheel 3225, 6074 to booth 3255, 6104) |
| B to C | 4 | wiki text ("4 tiles away from a spinning wheel", `Loom.md`); the pins are 6 apart |
| South bank to B | 71 | coords (to booth 3296, 6059); nobody walks this |

Notes: no flax or sheep in the city, so the material comes from the bank. The loom "is notable
for being close to a house portal" (`Loom.md`): its users teleport in rather than walk from a bank.
The shop sells silk, wool and furs and makes fur clothing.

### Crafting, Smithing: crystal singing at the singing bowls

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `Prifddinas_south_bank.md` |
| B | station: singing bowl (Trahaearn district), with a paid singer beside it | `Singing_bowl.md`, `Crystal_singing.md`, `Reese.md` |
| C | station: singing bowl (Ithell district), just south of the house portal | `Singing_bowl.md`, `Conwenna.md` |
| D | treasure chest in the Tower of Voices (opened with enhanced keys sung at a bowl) | `Elven_Crystal_Chest.md`, `Enhanced_crystal_key.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 13 | coords (3295, 6045 to booth 3296, 6058) |
| C to house portal | 4 | guess (portal tile guessed above) |
| A to D | 33 | coords (to 3263, 6082) |
| North bank to D | 20 | coords (from booth 3256, 6104) |

Notes: crystal items are sung from seeds and crystal shards with Smithing and Crafting levels
(an enhanced key: crystal key + 10 shards, level 80 in both, 500 XP each). Shards come from every
loop in the city. A bank-standing loop more than a walking one.

### Cooking: the food shop range by the north bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `Prifddinas_north_bank.md` |
| B | station: range, inside the food shop | `Range.md`, `Prifddinas_Foodstuffs.md` |
| C | station: dairy churn, same shop | `Dairy_churn.md` |
| D | shop: food shop (milk, flour, raw beef and chicken, vegetables...) | `Prifddinas_Foodstuffs.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 14 | wiki text: "14 spaces - Prifddinas ... Just north of the Tower" (`Range.md`, range list) |
| A to C | 14 | coords (churn 3272, 6106 to booth 3258, 6104) |
| B to C | 3 | guess: same small shop (3272-3276, 6103-6108) |

Notes: a ranked "range near a bank" spot. The city has two more ranges, in a house west of the
farming shop (Crwys) and east of the staff shop (Amlodd) (`Prifddinas.md`); both are far from a
bank, so not loops.

### Thieving: the market stalls (Meilyr district)

| Point | Station or source | Wiki page |
|---|---|---|
| A | stall: silk (Thieving 20) | `Silk_stall.md` |
| B | stall: silver (50) | `Silver_stall.md` |
| C | stall: spice (65) | `Spice_stall.md` |
| D | stall: gem (75) | `Gem_stall.md` |
| E | monster: 3 market guards who catch thieves | `Guard_(Prifddinas).md` |
| F | bank (booths) | `Prifddinas_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| D to F | 19 | coords (3277, 6101 to booth 3258, 6104) |
| C to F | 18 | coords |
| A to F, B to F | 23 | coords |
| A to B | 3 | coords |
| A to C | 5 | coords |
| C to D | 7 | coords |

Notes: the four stalls face a small market just north-east of the tower. Guards are trapped behind
the food shop counter so players can steal in peace (`Guard_(Prifddinas).md`, "Trapping market
guards"); that is also the fastest way to the Thieving pet. Players steal until full, then bank.

### Thieving: pickpocketing elves

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: pickpocketable elves (5-7 per district) | `Elf_(Thieving).md`, `Prifddinas.md` |
| B | bank (booths), whichever is nearer | `Prifddinas_north_bank.md`, `Prifddinas_south_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 10-30 | guess: the pickpocketable elves have no pins in the fetched data; every district has some, so the nearest group is never far from one of the banks |

Notes: Thieving 85, 353.3 XP, stun 6 s and 5 damage on a fail; loot is mostly 280-350 coins, plus
death runes and rarely crystal shards (`Elf_(Thieving).md`). Players bank only for food, so the
loop is mostly standing still.

### Agility: the rooftop course from the north bank

| Point | Station or source | Wiki page |
|---|---|---|
| S | bank (booths) next to the start | `Prifddinas_north_bank.md` |
| A | ladder (start, up to plane 2) | `Ladder_(Prifddinas_Agility_Course).md` |
| B | tightrope (plane 2) | `Tightrope_(Prifddinas_Agility_Course).md` |
| C | chimney (plane 2) | `Chimney_(Prifddinas_Agility_Course).md` |
| D | roof edge (plane 2) | `Roof_edge.md` |
| E | dark hole (down, into the second section) | `Dark_hole_(Prifddinas_Agility_Course).md` |
| F | ladder (second section) | `Ladder_(Prifddinas_Agility_Course).md` |
| G | rope bridge | `Rope_bridge_(Prifddinas_Agility_Course).md` |
| H | tightrope | `Tightrope_(Prifddinas_Agility_Course).md` |
| I | rope bridge | `Rope_bridge_(Prifddinas_Agility_Course).md` |
| J | tightrope | `Tightrope_(Prifddinas_Agility_Course).md` |
| K | tightrope | `Tightrope_(Prifddinas_Agility_Course).md` |
| L | dark hole (end; back to the start) | `Dark_hole_(Prifddinas_Agility_Course).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| S to A | 2 | coords (ladder 3254, 6109; "just outside of the north-western bank") |
| A to B | 4 | coords (3257, 6105) |
| B, across the rope, to C | 16 | coords (3273, 6107) |
| C to D | 9 | coords (3269, 6116) |
| D to E | 2 | coords (3269, 6118) |
| E to F | 0 | the hole moves the player to the second section (ladder 3294, 6145) |
| F to G | 6 | coords (3288, 6142) |
| G, across the bridge, to H | 11 | coords (3277, 6142) |
| H to I | 9 | coords (3270, 6151) |
| I to J | 10 | coords (3267, 6161) |
| J to K | 10 | coords (3277, 6170) |
| K to L | 14 | coords (3282, 6184) |
| L back to A | about 2 | wiki text: the lap ends by the ladder at the bank (`Prifddinas_Agility_Course.md`, Lap times) |

Notes: Agility 75; tightropes and the chimney can fail until 91, and a chimney fail sends the
player back to the start. About 1,285 XP a lap, 1,037 of it at the last obstacle; average lap
1:14. A portal shortcut appears at one of 6 places each lap (82 XP and a crystal shard). No marks
of grace on this course. The second section's pins lie north of the city wall in the map data; it
is a rooftop area reached only through the hole, not a street.

### Hunter: crystal implings

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster: crystal impling, 13 spawn points spread over the city | `Crystal_impling.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| between spawns | 20-100 | coords (spawns from 3210, 6110 to 3308, 6117 and 3213, 6049 to 3307, 6041) |

Notes: Hunter 80 with a butterfly net and jar (90 barehanded), 280 XP; the only place they
appear. A roaming loop: walk the city, catch what spawns, open the jars. No bank leg.

### Slayer: the dungeon in the south-west

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: the clan's training dungeon (moss giants 84, warriors 108, waterfiends 115, bloodvelds 123, kurasks 106, greater nechryaels 200, dark beasts 182) | `Iorwerth_Dungeon.md` |
| B | bank (booths), north bank nearer in steps | `Prifddinas_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A (entrance 3225, 6045) to B | 59 | coords (to booth 3255, 6104); more with streets round the Ithell buildings |
| A to the south bank | 71 | coords (to booth 3296, 6059) |

Notes: monsters don't need a task; a cannon works; shards drop 3-5 (`Iorwerth_Dungeon.md`).
Inside, two Agility shortcuts (78, 84). One task master elsewhere assigns this dungeon; no slayer
master stands in the city.

### Herblore: supplies from the herb shop

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: herb shop (vials, vials of water, eye of newt, pestle and mortar) | `Prifddinas_Herbal_Supplies.md` |
| B | bank (booths) | `Prifddinas_north_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 28 | coords (3286, 6118 to booth 3258, 6110) |

Notes: buy, bank, mix at the bank. Crystal shards are crushed to dust for divine potions
(`Crystal_shard.md`), which is why the shop's pestle matters here. A supply run, not a gathering
loop.

### Not loops

- The combat minigame (portal 3228, 6116, 27 steps from the north bank): items can't go in;
  its gathering happens inside the instance (`The_Gauntlet.md`).
- Prayer altars in the Tower of Voices and the Hefin district restore prayer only; no bones are
  offered (`Prifddinas.md`).
- The respawn point (set in the tower), spirit tree, teleport platforms, charter ship and the
  Sailing dock west of the wall: travel only.
- Carnivorous chinchompas are north of the city, outside the wall
  (`Portal_(Player-owned_house).md`); that loop belongs to the countryside.
- Archery targets (3289, 6072-6076) by the ranged shop, the inn, the clothes, dye, armour, sword,
  mace, staff, magic, mining and general shops: no skill loop behind them.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` `ObjectKind` and `TransportKind`,
`types.rs` `ItemId` and `Skill`, `creatures.rs`, `stalls.rs`, `shortcuts.rs`, `rules/`).

- **Gold, silver, mithril, adamant and runite rocks** and their ores, plus **soft clay rocks**.
  Driftmoor has copper, tin, iron and coal, and bronze, iron and steel bars. For the mine loop and
  the higher tiers of the smithing loop.
- **A mine under the city** with a cave entrance in the south-east. Driftmoor's Crystalspire mine
  is outside the wall to the north-east. For the mine loop.
- **Deposit boxes** (two by the banks) and a **deposit-only mine cart**. For the mine loop.
- **A group skilling boss**: rocks that give a boss-only ore, refining it at a furnace and
  imbuing it at an altar, then damaging the boss with it. Large; the owner decides. For the
  mining boss loop.
- **Yew, magic, teak and mahogany trees** and their logs. Driftmoor has normal, oak and willow.
  For four woodcutting loops.
- **A sawmill NPC** that turns logs into planks for coins. `Plank` exists, made nowhere. For the
  hardwood loop and the house portal loop.
- **A house portal** and the player-owned house behind it. Driftmoor builds on plots in the world
  (`rules/construction.rs`). Owner decides whether a house exists. For the construction loop.
- **Allotment and flower patches, compost bin, tool leprechaun, and a farming shop.** Driftmoor
  farms herb patches only. For the farming loop.
- **A special tree patch** (a sapling from a seed in a plant pot) and a tree harvested for
  shards. For the crystal tree loop.
- **Crystal shards** as a by-product of every activity in the city, a **singing bowl** station
  that makes crystal items from shards with Smithing and Crafting, and the **treasure chest** its
  keys open. Large; probably cut down to shards plus one station. For the crystal singing loop.
- **Sand pit** and **bucket of sand**; molten glass (sand plus soda ash at a furnace). For the
  sand loop.
- **Spinning wheel** and **loom**, flax to bowstring and wool to cloth. `Bowstring` and `Wool`
  exist; nothing makes the first from a wheel. For the spinning loop.
- **Dairy churn** with butter, cream and cheese. `BucketOfMilk` exists. For the cooking loop.
- **Gem, silver and spice stalls** to steal from. Only the silk stall is thievable today
  (`ObjectKind::SilkStall`); `MarketStall(Wares::Spice)` is browse-only. **Guards who catch
  thieves** don't exist either. For the market loop.
- **Pickpocketing** with stun and damage on a fail. For the elf loop. Elves exist
  (`Cr::Elf`).
- **An agility course**: obstacles taken in order on raised planes, failing obstacles, a lap
  completion reward, and random portal shortcuts. Driftmoor has standalone log balances and
  shortcuts only. For the course loop.
- **Implings and a butterfly net + jar**. Hunter is box traps only (`rules/hunter.rs`). For the
  impling loop.
- **Waterfiends, kurasks, dark beasts, mutated bloodvelds, armoured elf warriors** for the
  dungeon. Moss giants (as bog giants), bloodvelds, nechryaels and elf warriors exist; check their
  levels against the dungeon's. For the slayer loop.
- **Pestle and mortar, eye of newt, and more herbs and potions.** Driftmoor has one herb and one
  potion. For the herb supply loop.
- **Teleport platforms** between district towers and the central tower (a fixed network, fine
  under CODING_STANDARDS). Optional; the city works without them.
- Not gaps: ranges, furnace, anvil, bank booths, spirit tree (`TransportKind::SpiritTree`),
  prayer altar, upper floors (`floors.rs`), elves, and a fountain/plaza builder.

## Bot chatter

Lines only; the game uses its own names (Crystalspire, the spire, the north and south banks).
No OSRS names. Where a loop needs an item or tree Driftmoor doesn't have yet, the line avoids
naming it, so it survives whatever name the item gets.

Furnace and anvils:
- "furnace is right by the south bank"
- "anvil's like 8 steps from the booth"
- "bars to anvil, never leave the building"
- "forgot my hammer lol"

The mine:
- "mine's under the south side"
- "cart in the mine banks for u"
- "3 iron right next to each other in there"
- "clay down there doesnt need a bracelet"

The mining boss:
- "platform's next to the south bank"
- "anyone doing the boss under the city"
- "need mining and smithing for her"
- "got hit by the orange stuff lol"

Trees by the south bank:
- "trees right outside the south bank"
- "all 3 taken ofc"
- "theres more in the se corner"
- "got a shard off a tree"

The big trees in the north-west:
- "the 75 trees are west of the north bank"
- "4 of them, bank's like 20 steps"

Hardwoods and the sawmill:
- "hardwoods are by the mill, ne corner"
- "mill guy's right there"
- "bank's a trek from the mill tbh"

House portal:
- "portal's in the sw, bank's 40ish"
- "planks from the mill then portal"

Farm patches:
- "patches are east of the market"
- "spirit tree then patches, ez"
- "leprechaun's right by the patches"
- "pay the gardener"

Crystal tree:
- "crystal patch up past the patches"
- "only one patch in the world for that"

Sand pit:
- "sand pit's next to the north bank"
- "fill 27 bank 27"

Wheel and loom:
- "wheel's in the shop on the west side"
- "loom's right next to it"
- "bank's 30ish steps"

Crystal singing:
- "bowl's just south of the south bank"
- "need 80 smith and craft for keys"
- "chest is in the spire"

Cooking:
- "range in the food shop north of the spire"
- "churn's in the same shop"
- "burnt the whole lot lol"

Market stalls:
- "market's just ne of the spire"
- "trap the guards behind the food shop counter"
- "got caught again lol"
- "gem stall's the money one"

Pickpocketing:
- "elves everywhere, pick any"
- "85 thieving for them"
- "got stunned again lol"
- "eat then keep going"

Agility course:
- "course starts at the ladder by the north bank"
- "fell off the chimney lol"
- "portal spawned, take it"
- "no marks here btw"
- "lap's over a min"

Implings:
- "anyone seen an imp"
- "they spawn all over the city"
- "need a net"

Slayer dungeon:
- "dungeon's in the sw"
- "no task needed in there"
- "bank's a walk from the dungeon"

Herb shop:
- "herb shop sells vials"
- "shop's north of the market"

## Notes for the build agent and the owner

- Today's Crystalspire (`driftmoor-core/src/worldgen/regions/tirannwn/crystalspire.rs`) is a
  rectangle of walls, 74 x 60 local tiles (x 36-110, y 508-568), with a 4-wide canal running
  north-south through the middle between paved quays, a five-wide avenue east-west, a plaza
  with the spire in the middle, and gates west, east and three on the north/south walls.
  Differences from the counterpart:
  - The counterpart is round, about 108 x 107, with four gates on the axes and no river.
  - Both of today's banks are in the north (north-west and north-east). The counterpart's second
    bank is in the **south-east**, with the furnace, anvils, mine and yews beside it.
  - The furnace and anvil are in a hall in the south-west; they belong next to the south-east bank
    (11 and 8 tiles).
  - The mine is outside the wall to the north-east; the counterpart's is under the south-east.
  - The market is east with silk, fruit, pottery and silk stalls; the counterpart's is just
    north-east of the spire with silk, silver, spice and gem stalls and guards.
  - No sand pit, spinning wheel, loom, churn, farm patches, sawmill, hardwood grove, magic trees,
    yews, singing bowls, agility course or slayer dungeon entrance. Today's rune shop, herbalist,
    armoury, fletchery and general store can be kept as the districts' shops.
  - Today's herbalist sells clean herbs, seeds and potions; the counterpart's sells vials, eye of
    newt and a pestle only (CODING_STANDARDS: gathered resources aren't sold in shops).
  - Net fishing spots on the quays and a north pier: the counterpart city has no fishing. Owner
    decides; they could stay as an original extra if the canal stays.
- "Crystal Caverns" under the spire (Driftmoor's dungeon) has no counterpart under the tower;
  the counterpart's underground places are the mine and boss prison (south-east) and the slayer
  dungeon (south-west). The dungeon entrance could move to the south-west to stand in for it.
- Sizing-table corrections:
  - "Loops (first guess)" says ~6. This sheet lists 19: smithing, the mine, the mining boss, four
    woodcutting, the house portal, two farming, three crafting (sand, wheel and loom, crystal
    singing), cooking, two thieving, agility, impling hunting, slayer and herb supplies. The
    headline ones are the furnace and anvils by the south bank, yews by the south bank, the rooftop
    course from the north bank, the market stalls and the sand pit.
  - "Forests to the north bank" is half right: the magic trees go to the north bank, but the
    hardwoods go to the sawmill and the yews to the south bank.
  - Banks: 2 stands (north and south), plus two deposit boxes and the mine cart.
  - Districts: the east-west line through the spire stands. The north holds 10 loops and the
    south 9, with pickpocketing and implings in both, so the split is even. Agents: 2 stands. The
    south agent must also move a bank there (today's banks are both north).
- Wider terrain wishes (for triage tickets, not this town): the counterpart sits in a forest
  clearing with the sea and a dock to the west, chinchompa hunting grounds to the north, and the
  mountain pass to the east. Today's roads out (east to the pass, north to a pier, south-west and
  south-east) fit that, but the round city at full size needs more room than today's box.
