# The Driftmoor continent

The world is a 1400 x 1040 tile surface plus an underground band (y 1060..1400) for
dungeons. Its geography follows the classic layout players already know, so an old
hand finds their way by instinct:

- a castle town beside a river in the middle of the south
- the market village to its west, the wizard's tower on the coast below it
- the great walled city to the north, with the trading post and the edge village beyond
- the Blightlands (PvP, levels 1-56) across a ditch in the north
- the white walled kingdom to the west, with its port and cottages on the south coast
- the bay towns, the knights' castle and the big western city past the white wolf range
- the elven lands beyond the Arandar range in the far west
- the fjord people and the troll highlands in the north-west
- the desert past the toll gate (10 coins) to the south-east
- the haunted lands across the holy river to the east
- a jungle island and a monkey atoll in the southern sea

All names, buildings and layouts are Driftmoor's own.

Positions in code are usually written as *atlas* coordinates with `worldgen::at(x, y)`:
x runs west to east from 2160 to 3910, y runs south to north from 2690 to 3990.
Roughly 1.25 atlas units equal one tile.
Atlas coordinates are OSRS world coordinates, so a place's **counterpart** (the OSRS town it
stands in for) is whatever OSRS has at the same spot: Millbrook at 3222, 3218 is Lumbridge.
Each town's counterpart and loop sheet are in the towns notes, [docs/towns/](docs/towns/README.md).

## Kingdoms and places

Each kingdom is built by `src/worldgen/regions/<kingdom>.rs`. Its dungeons go in its
rectangle of the underground band (`worldgen::dungeon_area`).

| Kingdom | Place | Role | Atlas |
|---|---|---|---|
| misthalin | Millbrook | starter castle town with a small bank (original) | 3222, 3218 |
| misthalin | Fenwick | market village, willows (original) | 3093, 3245 |
| misthalin | Gloomwood Manor | haunted manor north of Fenwick | 3109, 3350 |
| misthalin | Tidewatch Tower | wizards' tower on the coast (original) | 3109, 3160 |
| misthalin | Ashford | the great walled city (original core, expanded) | 3213, 3428 |
| misthalin | Trading Post | the exchange (original) | 3155, 3490 |
| misthalin | Edgemere | the edge village by the ditch (original) | 3094, 3491 |
| misthalin | Raiders' Camp | the barbarian camp (original) | 3082, 3420 |
| misthalin | Millbrook Marsh | swamp, fishing, frogs (original) | 3200, 3165 |
| misthalin | Champions' Hall | guild south of Ashford | 3191, 3362 |
| misthalin | Stonereach Dig | dig site east of Ashford | 3360, 3410 |
| misthalin | Essence cavern | four essence outcrops that never run dry; reached only by Magus Hollis's teleport from Millbrook (`driftmoor-core/src/essence_mine.rs`) | dungeon band |
| asgarnia | Whitehold | the white walled city, park, mining guild | 2965, 3380 |
| asgarnia | Saltmouth | the port: ships south and to the holy isle | 3023, 3208 |
| asgarnia | Rimwick | cottages and a mine | 2957, 3214 |
| asgarnia | Druidmere | druid village, stone circle | 2895, 3445 |
| asgarnia | Thornhold | warrior town below the troll highlands | 2900, 3540 |
| asgarnia | Frostpeak | the ice mountain and the dwarven mine below | 3008, 3486 |
| asgarnia | Blackspire Fort | the dark knights' fortress | 3020, 3515 |
| asgarnia | Crafters' Guild | | 2933, 3285 |
| asgarnia | Grubtown | goblin village | 2956, 3505 |
| asgarnia | the Holy Isle | no weapons allowed | 2836, 3362 |
| asgarnia | the Dragon's Isle | | 2840, 3275 |
| asgarnia | the Mudflats | the ice dungeon entrance | 2995, 3115 |
| kandarin | Hearthcoast | fishing and crafting on the bay | 2810, 3440 |
| kandarin | Seer's Rest | the seer village | 2725, 3485 |
| kandarin | Camlorn Castle | the knights' castle | 2757, 3477 |
| kandarin | Ardenmoor | the big western city (east and west halves) | 2662, 3305 / 2530, 3300 |
| kandarin | Yarrowfort | walled town in the south | 2600, 3090 |
| kandarin | Castle of War | the Banner Clash arena (original) | 2440, 3090 |
| kandarin | Grand Treehold | the gnome stronghold | 2465, 3440 |
| kandarin | Tree Hollow | the gnome village | 2530, 3170 |
| kandarin | Anglers' Guild | | 2611, 3393 |
| kandarin | Hemmerby | the fishing contest town | 2640, 3440 |
| kandarin | Witchhaven | | 2720, 3285 |
| kandarin | Khazmouth | the southern port | 2665, 3160 |
| kandarin | the ogre hills | ogres, hunting | 2550, 2950 |
| kandarin | Stargazer Observatory | | 2440, 3160 |
| kandarin | Barbarian outpost | | 2520, 3570 |
| kandarin | the Falls of Baxa | the waterfall dungeon | 2510, 3480 |
| fremennik | Skjoldvik | the fjord town | 2660, 3660 |
| fremennik | the troll highlands | | 2860, 3640 |
| fremennik | Grimtop | the troll peak | 2890, 3680 |
| fremennik | Godspire Keep | the war of the gods (original throne keep) | 2900, 3740 |
| fremennik | Deepfang Isle | | 2530, 3752 |
| fremennik | the Kingdom Isles | | 2560, 3875 |
| fremennik | Frostwyrm Isle | | 2290, 3790 |
| wilderness | the Blightlands | PvP, levels 1-56 (original fields) | 2946..3392, 3521..3985 |
| desert | Sandport | the desert city past the toll gate | 3293, 3180 |
| desert | the Sandring | duelling arena | 3360, 3240 |
| desert | Dunerest | the oasis town (original) | 3359, 2970 |
| desert | Wellspring | river town | 3428, 2892 |
| desert | Sunhollow | the city of tombs | 3290, 2790 |
| desert | Ruins of Kaldur | | 3490, 3090 |
| desert | the Hive caverns | the giant insect lair | 3226, 3108 |
| morytania | Temple of the Holy River | the bridge into the haunted lands | 3410, 3485 |
| morytania | Hollowmere | the werewolf village | 3493, 3488 |
| morytania | Tower of Torment | the slayer tower | 3428, 3537 |
| morytania | Ghostharbour | the ghost port | 3687, 3497 |
| morytania | Bogmoor | | 3489, 3288 |
| morytania | Rotbridge | | 3500, 3210 |
| morytania | the Crypts | the six brothers (original) | 3565, 3289 |
| morytania | Nightspire | the vampyre city | 3600, 3365 |
| morytania | Corsair Isle | | 3720, 3010 |
| morytania | Fossil Isle | | 3765, 3790 |
| karamja | Palmreach | the banana port | 2930, 3160 |
| karamja | Brimharbour | | 2760, 3178 |
| karamja | Emberpeak | the volcano and the Ember Pits (original) | 2856, 3168 |
| karamja | Hidden Kraal | the jungle village | 2852, 2955 |
| karamja | Vinewood | the woodcutting village | 2790, 3065 |
| karamja | Monkey Atoll | | 2760, 2745 |
| tirannwn | Leafhaven | the hidden elf town | 2300, 3170 |
| tirannwn | Crystalspire | the elven city | 2230, 3360 |
| tirannwn | the Serpent's Shrine | | 2192, 2985 |
| underworld | Deephammer | the dwarven city under the mountains | dungeon band |

## Getting around

Transport networks are built in `src/worldgen/transport.rs`: ships, charter ships, spirit
trees, fairy rings, treetop gliders, canoes, magic carpets, minecarts, balloons, the
Blightlands obelisks and the levers. Fares, and where each stop leads (obelisks pick a
random other obelisk; town levers only go to the deep Blightlands keep and back), are in
`driftmoor-core/src/rules/transport.rs`.
Kingdom passes add their own ladders, staircases and
cave entrances with `Builder::link`.

A few places have no stop at all and are reached by an NPC's teleport: the essence cavern
(Magus Hollis in Millbrook sends you in, its portal brings you back). The reachability test
(`driftmoor/src/worldgen_tests.rs`) adds those teleports as links.

Upper floors (OSRS planes 1-3) are listed in `driftmoor-core/src/floors.rs` (`FLOORS`): each
is a room in the underground band that stands for its building's footprint, drawn over the
building at its height. `src/worldgen/floors.rs` builds the rooms and the stairs and ladders
between them (`World::climbs`): Millbrook Castle (planes 1-2) and the Tower of Torment
(planes 1-3).
