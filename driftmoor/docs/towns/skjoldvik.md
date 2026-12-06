# Skjoldvik (Rellekka)

Loop sheet for #318. OSRS names appear here only; game content stays original.

Wiki refs are paths in the local copy (`../osrs-wiki-local`). The local copy drops map widgets, so
tile coordinates come from the live wiki's map data for the page named (the `{{Map}}`,
`ObjectLocLine`, `LocLine` and `ItemSpawnLine` entries in its source, fetched 2026-12-06). Legs are
OSRS steps (a diagonal is one tile), from the tile a player stands on to the tile they stand on
next. "Coords" legs take the step count between the two tiles and add the detours named in the
row (a door, the mine stile, the town gate); they are estimates good to about 3-5 tiles. "Guess"
marks a leg with no coordinate on one end. "Wiki table" legs are the wiki's own numbers.

Reference tiles used below:

| Place | OSRS tile | Source |
|---|---|---|
| Deposit NPC (the seer, acts as a deposit box after the easy diary) | 2634, 3668, in his house south of the market | live `Peer the Seer`, `Bank deposit box` |
| Fish monger (stall shop, buys raw fish, sells nets, rods, bait, feathers) | 2647, 3676 | live `Fremennik Fish Monger`, `Fish monger` |
| Fur trader (stall shop, buys furs) | 2638, 3676 | live `Fremennik Fur Trader` |
| General merchant | 2642, 3678 | live `Sigmund the Merchant (shop)` |
| Fish stalls (Thieving) | 2638, 3672; 2647, 3676; 2638, 3680 | live `Fish stall` (Rellekka) |
| Fur stalls (Thieving) | 2638, 3676; 2647, 3680 | live `Fur stall` (Rellekka) |
| Market guards | 2635, 3676; 2644, 3670; 2644, 3677; 2644, 3683; 2650, 3676 | live `Market Guard` |
| Longhall (bar 2659-2667, 3672-3682) | chieftain 2659, 3670; bar 2659, 3673 | live `Rellekka Longhall Bar`, `Brundt the Chieftain`, `Thora the Barkeep` |
| Longhall entrance (two door guards) | 2657, 3663 and 2660, 3663; door taken as 2658, 3663 | live `Guard (Rellekka)` ("guards at the Rellekka longhall entrance", `Market_Guard.md`) |
| Longhall firepit | guessed 2660, 3676 (middle of the hall) | not on the map data; `Rellekka.md` says only "a firepit in the main lodge that never dies out" |
| Small net / bait spots | 2633, 3687; 2633, 3690; 2633, 3693 | live `Fishing spot (small net, bait)` (Rellekka) |
| Cage / harpoon spots | 2639, 3694; 2642, 3693; 2642, 3696; 2642, 3699 | live `Fishing spot (cage, harpoon)` (Rellekka) |
| Big net / harpoon spots | 2642, 3708; 2645, 3708; 2648, 3708; 2648, 3711 | live `Fishing spot (big net, harpoon)` (Rellekka) |
| North pier boats (to the two isles) | 2644, 3709-3710 | live `Maria Gunnars`, `Mord Gunnars` |
| Other piers | west pier 2621, 3683-3694; sailor 2629, 3693; long pier 2641, 3697 | live `Jarvald`, `Lokar Searunner`, `Haskell`, `Sailor`, `Torfinn` |
| Workshop: furnace | 2617, 3667 | live `Furnace` (Rellekka) |
| Workshop: anvils (3) | 2620, 3661; 2620, 3663; 2620, 3665 | live `Anvil` (Rellekka) |
| Workshop: spinning wheel, potter's wheel, pottery oven | 2617, 3659; 2620, 3659; 2616, 3662 | live `Spinning wheel`, `Potter's Wheel`, `Pottery Oven` (Rellekka) |
| Well | 2669, 3661 ("east of the longhouse") | live `Well` (Rellekka); live `Portal (Player-owned house)` text |
| Mine: 4 clay, 3 silver, 7 coal | clay 2680-2686, 3704-3709; silver 2685-2687, 3702-3703; coal 2680-2686, 3702-3708 (centre 2683, 3705) | live `Clay rock`, `Silver rock`, `Coal rock` (Rellekka mine); `Rellekka_mine.md` |
| Sand pit | 2667, 3707 | live `Sand pit` (Rellekka) |
| Seaweed ground spawns (9) | 2693-2725, 3727-3733 (north beach) | live `Seaweed` (north of Keldagrim entrance) |
| Rock crabs (34) | 2663-2719, 3713-3733 (north beach) | live `Rock crab` (north of Rellekka) |
| Dairy cow, dairy churn | 2678, 3670; 2674, 3667 | live `Dairy cow`, `Dairy churn` (Rellekka) |
| Chicken pen | 2679-2681, 3663-3665 | live `Chicken` (Rellekka), `Lanzig` (2676, 3665) |
| Rooftop course: start (rough wall), finish (pile of fish) | 2625, 3677; 2654, 3676 | live `Rough wall (Rellekka Rooftop Course)`, `Pile of fish` |
| Rooftop course: gaps, tightropes | gaps 2621, 3669 / 2629, 3656 / 2643, 3654; ropes 2623, 3658 / 2647, 3663 | live `Gap (...)`, `Tightrope (Rellekka Rooftop Course)` |
| South entrance (town guard) | 2662, 3645; lyre teleport lands at 2662, 3644 | live `Town Guard`, `Enchanted lyre` |
| House portal | 2669, 3629 | live `Template:Table/POH locations` |
| Flax (20) | 2614-2641, 3625-3646 (south-west, outside the town) | live `Flax` ("South of Rellekka") |
| Maple trees | nearest 2690, 3595; main wood 2669-2726, 3540-3581 | live `Maple tree` (woods west of Sinclair Mansion) |
| Hunter area | centre 2721, 3791 | live `Rellekka Hunter area` |

## Counterpart street plan

- A fjord village on a corner of coast: the sea is to the **west and north**, the land to the south
  and east. It has no stone walls; a timber palisade runs round the landward sides, with one main
  **entrance in the south** (guarded, 2662, 3645) where the road comes in from the south over a
  bridge (`pages/wiki/Rellekka.md`: "the guarded entrance to the village", "southern village
  entrance"; the east fence has an Agility 57 climb-over, `pages/wiki/Neitiznot.md`).
- **The marketplace is the centre** (about 2635-2650, 3668-3683): an open yard of stalls (three fish,
  two fur, the fish monger, the fur trader, the general merchant) patrolled by five market guards.
  Citizens mill about in it, "west of the long hall" (`pages/wiki/Fremennik_citizen.md`).
- **The longhall** stands east of the marketplace (about 2655-2667, 3664-3682), the biggest
  building in town: bar, stage, tables, the chieftain at its south end and a firepit that never
  goes out. Its entrance is on the **south** side between two door guards, facing the road up
  from the gate. The well is just east of it (2669, 3661).
- **The harbour** is the whole north-west shore: four or five timber piers run out north and
  west from the marketplace, with ferrymen to the isles; the fishing spots sit along the piers,
  cheap spots nearest the market, the shark spots at the far end of the north pier.
- **The workshop** (furnace, three anvils, spinning wheel, potter's wheel, pottery oven) sits in the
  **south-west corner**, "just on the other side of the village" from the mine.
- **The mine** is a fenced yard in the **north-east corner**, entered by a stile; the sand pit is on
  the north side (2667, 3707), and past the north fence lies the rock-crab beach with its seaweed.
- Homes (a dozen, one big seer's house south of the market) fill the south and east: small
  timber houses with gardens, Pontak's vegetable plot, Lanzig's chicken pen and the dairy cow and
  churn in the east (2674-2681, 3663-3670). The flax field and the house portal are **outside** the
  south fence; woods with oaks and maples run south toward the mansion.
- There is no bank anywhere in town (`pages/wiki/Rellekka_mine.md`; live `Portal (Player-owned
  house)`: "there is no bank in town", the nearest is on the near isle "~125 tiles away").
  The seer deposits items after the easy diary (`pages/wiki/Peer_the_Seer.md`), so every loop here
  ends in a deposit, a sale to a stall, a drop, or a boat to an island bank.

## Loops

Almost everything needs the town's entry trial quest (`pages/wiki/Rellekka.md`); only the dairy
cow and churn are free to use. Members only.

### Fishing: shrimp, sardine and herring off the piers

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: small net / bait fishing spot (3 positions) | `pages/wiki/Fishing_spot_(small_net,_bait).md` |
| B | bank (deposit-only NPC, the seer, after the easy diary) | `pages/wiki/Peer_the_Seer.md` |
| C | shop: fish monger, buys raw fish | `pages/wiki/Fremennik_Fish_Monger.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (spot at 2633, 3687) | 22 | coords (19) + 3 for the seer's house door, guessed |
| A to B (spot at 2633, 3693) | 28 | coords (25) + 3, as above |
| A to C (sell instead) | 14-17 | coords, stall traded across the counter |

Notes: small net (shrimp 1, anchovies 15) or rod with bait (sardine 5, herring 10). Spots move
between their positions (`pages/wiki/Fishing_spots.md`). Low levels mostly drop. The fish monger
sells nets, rods, bait and feathers, so this is the only place in town to restock.

### Fishing: lobster, tuna and swordfish off the long pier

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: cage / harpoon fishing spot (4 positions) | `pages/wiki/Fishing_spot_(cage,_harpoon).md` |
| B | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |
| C | shop: fish monger | `pages/wiki/Fremennik_Fish_Monger.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (spot at 2639, 3694) | 29 | coords (26) + 3 door guess |
| A to B (spot at 2642, 3699) | 34 | coords (31) + 3 door guess |
| A to C | 18-23 | coords |

Notes: lobster pot (lobster 40) or harpoon (tuna 35, swordfish 50). A deposit-and-return loop of
about 30 tiles each way, the same size as the bank leg at the coast town (Hearthcoast's sheet).

### Fishing: sharks and big net fish at the north pier

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: big net / harpoon fishing spot (4 positions, end of the north pier) | `pages/wiki/Fishing_spot_(big_net,_harpoon).md` |
| B | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |
| C | shop: fish monger | `pages/wiki/Fremennik_Fish_Monger.md` |
| D | boat to the near isles (bank there) | `pages/wiki/Jatizso.md`, `pages/wiki/Neitiznot.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (spot at 2642, 3708) | 43 | coords (40) + 3 door guess |
| A to B (spot at 2648, 3711) | 46 | coords (43) + 3 door guess |
| A to C | 32-35 | coords |
| A to D | 2 | coords; the boatmen stand on the same pier, then a boat ride and an island walk (not measured) |

Notes: harpoon (shark 76), big net (mackerel 16, cod 23, bass 46; junk includes seaweed, leather
boots and gloves, caskets). The big net seaweed feeds the glass loop below. Raw sharks also charge
the town's teleport lyre at the river spirit's altar south-west of town (`pages/wiki/Enchanted_lyre.md`).

### Cooking: catch or buy, cook at the longhall firepit, deposit

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: any of the spots above, or shop: the fish monger (sells raw sardines, 200 in stock) | `pages/wiki/Fremennik_Fish_Monger.md` |
| B | station: permanent firepit in the longhall | `pages/wiki/Rellekka.md` (Skill training areas) |
| C | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (net spot 2633, 3690) | 38 | coords to the longhall door (25) + 13 to the firepit, guess (firepit tile not on the map data) |
| A to B (cage spot 2639, 3694) | 44 | coords (31) + 13, guess as above |
| A to B (shark spot 2645, 3708) | 58 | coords (45) + 13, guess as above |
| A to B (fish monger) | 26 | coords (13) + 13, guess as above |
| B to C | 40 | guess: 13 back to the door, coords 24 to the seer's house, + 3 door |

Notes: "Players buying or fishing for fish can cook them here" (`Rellekka.md`). A fire, not a range,
so burn rates are the fire's. The town has no other public range (the one upstairs in the seer's
house is quest-only, live `Cooking range (The Fremennik Trials)`).

### Mining: the north-east mine (coal, silver, clay)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 7 coal, 3 silver, 4 clay rocks | `pages/wiki/Rellekka_mine.md` |
| B | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 57 | coords (49) + 5 for the mine stile (position guessed) + 3 door guess |

Notes: clay 1, silver 20, coal 30. The wiki says the mine is "not recommended due to the lack of a
nearby bank"; players deposit with the seer, drop, or take the boat to an island bank. In
practice it feeds the three processing loops below.

### Smithing: silver from the mine to the workshop furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: silver rocks (3) | `pages/wiki/Silver_rocks.md`, `pages/wiki/Rellekka_mine.md` |
| B | station: furnace in the workshop | `pages/wiki/Furnace.md` (Rellekka) |
| C | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 74 | coords (69) + 5 stile guess; corner to corner across the town |
| B to C | 20 | coords (17) + 3 door guess |

Notes: silver bars at Smithing 20; with a mould the same furnace makes holy symbols and tiaras
(Crafting). The wiki stresses the mine and workshop are at opposite corners ("just on the other
side of the village").

### Smithing: island ore by boat, smelt and smith in the workshop

| Point | Station or source | Wiki page |
|---|---|---|
| A | boat from the near isle's mine (mithril, adamantite, coal) to the north pier | `pages/wiki/Jatizso.md`, `pages/wiki/Jatizso_mine.md` |
| B | station: furnace | `pages/wiki/Furnace.md` |
| C | station: three anvils beside it | `pages/wiki/Anvil.md` (Rellekka) |
| D | bank on the near isle (by boat) | `pages/wiki/Anvil.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 45 | coords (42) + 3 for the workshop door, guessed |
| B to C | 2 | wiki table (`Anvil.md`: "Second-closest anvil to a furnace at 2 squares away") |
| C to D | 99 (near isle) / 107 (far isle) | wiki table (`Anvil.md`, Normal anvils: "99 (30 seconds): Jatizso, 107 (32.4 seconds): Neitiznot") |
| B to bank (moon isle) | 96 | wiki table (`Furnace.md`: "96 squares from Lunar Isle bank"), with that isle's return teleport |

Notes: the house-portal page says players "often use" the near isle's mine with this furnace and
anvil. One of the few towns with both a furnace and anvils (live `Portal (Player-owned house)`).
Coal from the town mine can be carried along for steel and higher bars.

### Crafting: clay to pottery (mine, well, wheel, oven)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: clay rocks (4) | `pages/wiki/Clay_rocks.md`, `pages/wiki/Rellekka_mine.md` |
| B | station: well (fill buckets or soften clay) | `pages/wiki/Well.md` |
| C | station: potter's wheel in the workshop | `pages/wiki/Potter's_Wheel.md` |
| D | station: pottery oven beside it | `pages/wiki/Pottery_Oven.md` |
| E | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 51 | coords (46) + 5 stile guess |
| B to C | 51 | coords (49) + 2 workshop door guess |
| C to D | 4 | coords |
| D to E | 21 | coords (18) + 3 door guess |
| E to A | 57 | coords (49) + 5 stile + 3 door guesses |

Notes: "it is possible to craft any clay item within Rellekka" (`Rellekka.md`). Filling buckets at
the well once and softening clay on the way skips stop B on later laps. Pots, bowls, pie dishes,
vases (Crafting 1-20).

### Crafting: molten glass from the shore (seaweed, sand pit, fire, furnace)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: seaweed ground spawns on the north beach (9), or big net catches | `pages/wiki/Seaweed.md` |
| B | resource node: sand pit (fill buckets) | `pages/wiki/Sand_pit.md` |
| C | station: a fire (the longhall firepit, or a lit log) to burn seaweed into soda ash | `pages/wiki/Soda_ash.md` |
| D | station: furnace (soda ash + bucket of sand = molten glass) | `pages/wiki/Molten_glass.md`, `pages/wiki/Furnace.md` |
| E | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 26 | coords, plus the north fence opening (position not known; may add a few) |
| B to C (longhall firepit) | 57 | coords (44) to the longhall door + 13 to the firepit guess |
| B to C (own fire) | 0 | lit on the spot with logs and a tinderbox |
| C to D (from the firepit) | 56 | guess: 13 back to the door, coords 41 to the furnace, + 2 workshop door |
| B to D (sand pit straight to the furnace) | 52 | coords (50) + 2 door guess |
| D to E | 20 | coords (17) + 3 door guess |

Notes: "It is also possible to craft glass without ever leaving the area, as there are seaweed spawns,
a sandpit, and a furnace within the village" (`Rellekka.md`). A slow, self-contained loop; the
glass is then blown with a pipe anywhere. The big-net spots (2642-2648, 3708) are an alternative
seaweed source 41 tiles (coords) from the furnace.

### Crafting and Fletching: flax to the spinning wheel

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: flax (20), outside the south fence | `pages/wiki/Flax.md` |
| B | station: spinning wheel in the workshop | `pages/wiki/Spinning_wheel.md` (Rellekka) |
| C | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (through the south gate) | 80 | coords: field centre (2627, 3637) to the gate 35, gate to the wheel 45 |
| A to B (if the fence is open on the south-west) | 13-29 | coords, straight from the field's north edge; the fence line here is unknown, so the build agent should check the live map |
| B to C | 20 | coords (17) + 3 door guess |

Notes: bowstrings at Crafting 10; the house-portal page says the flax "can be spun into bow strings"
and the trees outside town "chopped and fletched into bows" (next loop). The wiki's own words are
"without leaving the area", not "short".

### Woodcutting and Fletching: trees round the house portal, maples further south

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: normal, dead and oak trees "all around the portal" | `pages/wiki/Oak_tree.md`, live `Portal (Player-owned house)` |
| B | resource node: maple woods toward the mansion | `pages/wiki/Maple_tree.md` |
| C | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 47 | guess for the trees (no coordinates; taken at the portal 2669, 3629): 16 to the gate, coords 28 to the seer, + 3 door |
| B to C (nearest maple 2690, 3595) | 81 | coords: 50 to the gate, 28 to the seer, + 3 door |

Notes: oak 15, maple 45. Players fletch and drop, or fletch and string with bowstrings from the wheel.
The maples are on the road south, outside the town; they belong partly to the country between
Skjoldvik and Seer's Rest.

### Thieving: fish and fur stalls, pickpocketing citizens

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: fish stalls (3), fur stalls (2) in the marketplace, guarded | `pages/wiki/Fish_stall.md`, `pages/wiki/Fur_stall.md`, `pages/wiki/Market_Guard.md` |
| B | monster drop (pickpocket): citizens in the marketplace | `pages/wiki/Fremennik_citizen.md` |
| C | bank (deposit-only NPC, the seer) | `pages/wiki/Peer_the_Seer.md` |
| D | shop: fur trader (buys grey wolf fur) | `pages/wiki/Fremennik_Fur_Trader.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C (south fish stall 2638, 3672) | 7 | coords (4) + 3 door guess |
| A to C (north fish stall 2638, 3680) | 15 | coords (12) + 3 door guess |
| A to D (fur stall to fur trader) | 0-4 | coords; the trader keeps his stock on the same stalls |
| B to C | 5-15 | coords; citizens wander the market |

Notes: fur stall 35 (grey wolf fur, 45 XP), fish stall 42 (raw salmon, tuna, lobster, 42 XP),
pickpocket 45 (40 coins, 65 XP). Market guards (combat 48) attack thieves they see. The fish
monger won't trade with a player who stole from his stall in the last 15 minutes (`Fish_stall.md`).

### Agility: the rooftop course

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: rooftop course start (rough wall), south-west of the market | `pages/wiki/Rellekka_Rooftop_Course.md` |
| B | station: course finish (pile of fish), west side of the longhall | `pages/wiki/Rellekka_Rooftop_Course.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B (over the roofs) | one lap, 7 obstacles | wiki (51.0 seconds a lap, 780 XP; 920 with the hard diary) |
| B to A (walk back) | 29 | coords, through the marketplace |

Notes: Agility 80; stops failing at 85. Marks of grace spawn on the roofs. The obstacles cross the
workshop corner, the south houses and the market, so the course decides which roofs must be
reachable and close together (gaps at 2621, 3669; 2629, 3656; 2643, 3654).

### Cooking: the dairy cow and churn

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: dairy cow (milk a bucket) | `pages/wiki/Dairy_cow.md` |
| B | station: dairy churn (cream, butter, cheese) | `pages/wiki/Dairy_churn.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 4 | coords |
| B to the seer (deposit) | 43 | coords (40) + 3 door guess |

Notes: the only thing in town that needs no quest. Cooking 21 (cream) to 48 (cheese). Small but
real; a few minutes of low-level Cooking with no bank.

### Hunter: the hunter area to the fur trader

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: hunter creatures (polar kebbit, twitch, two butterflies, sabre-toothed kebbit and kyatt) | `pages/wiki/Rellekka_Hunter_area.md` |
| B | shop: fur trader, buys "all hunter fur" | `pages/wiki/Fremennik_Fur_Trader.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 120 | coords (115) + a few for the mine stile and north fence; the wiki route is "north-east passing through the mine and head north" |

Notes: Hunter 1-55 in one area; outside the town bounds. The fur trader buys kebbit, kyatt and other
furs, which is why the area pairs with the town.

### Not loops

- **Rock crabs** on the north beach (34) are combat training, not a skilling loop (Driftmoor already
  has its boulder crab beach north of Skjoldvik). The slayer cave east of town is the same.
- **The docks** are transport: ferries to the near isles, the kingdom isles, the haunted island and
  the moon isle. The sailing port tasks on the central dock need the new Sailing skill; the owner
  decides whether that ever comes in.
- **The longhall bar**, the clothing, boots and helm shops and the general merchant have no skill
  loop behind them.
- **The house portal** (Construction) is outside the south gate; Construction itself happens
  inside the player house, not in town.
- **Tanning**: the counterpart has no tanner. Yak hides are cured on the far isle, not here.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` `ObjectKind`, `types.rs` `ItemId` and
`Skill`, `stalls.rs`, `creatures.rs`, `rules/` (crafting, fletching, hunter, water, smithing),
`shortcuts.rs`, and `worldgen/regions/fremennik/skjoldvik.rs`).

- **A deposit-only banker** (an NPC or object that deposits but never withdraws). Driftmoor has
  bank booths only, and no deposit box. Every loop here ends at one.
- **Rod / bait fishing spot**, fishing rod, bait, raw and cooked sardine and herring. Only
  `FishingSpotNet` exists. For the pier loop.
- **Cage / harpoon fishing spot**, lobster pot, harpoon, lobster, tuna, swordfish. For the long
  pier loop.
- **Big net / harpoon fishing spot**, big net, mackerel, cod, bass, shark, and the big net's junk
  (seaweed, caskets). For the north pier loop and the glass loop.
- **Fishing spots that move** between set positions. Driftmoor's are fixed.
- **A fish monger that buys raw fish and sells rods, bait and feathers.** Skjoldvik's fishmonger
  sells a net and shrimps only.
- **Silver rocks, silver ore, silver bars**, and the moulds and silver items (holy symbol, tiara).
  For the silver loop.
- **Clay rocks, clay, soft clay** (bucket of water on clay; the well already fills buckets), a
  **potter's wheel**, a **pottery oven** and unfired/fired pottery. For the pottery loop.
- **Sand pit, bucket of sand, seaweed ground spawns, soda ash (seaweed on a fire), molten glass at
  the furnace**, a glassblowing pipe and its products. For the glass loop.
- **Flax** (pickable) and a **spinning wheel** that makes bowstrings. `Bowstring` exists but only
  comes from a shop. For the flax loop.
- **Mithril and adamantite** tier ores and bars (Driftmoor has cobalt/orichalcum/starmetal items
  but no ores or bars past steel), and the island mine they come from. For the island ore loop;
  the island itself belongs to the Kingdom Isles / Hrimstead side of the kingdom.
- **Thievable fish and fur stalls** with guards that attack, and the 15-minute "won't trade with
  a thief" rule. Only `SilkStall` can be stolen from; the fish and fur `MarketStall`s are dressing.
- **Pickpocketing** NPCs (citizens). No pickpocket mechanic exists.
- **Rooftop agility course**: multi-obstacle course on roofs, failure chance, laps and marks of
  grace. Driftmoor has `AgilityLogBalance` and shortcuts only (the sizing table's "rooftop agility"
  is not in the code).
- **A fur trader shop that buys furs**, and grey wolf fur and hunter furs as items.
- **Hunter methods past the box trap** (tracking, bird snares, net and jar, deadfall, pitfall) and
  their creatures. Driftmoor hunts sparkhoppers with box traps only. For the hunter loop.
- **Milking a cow** and a **dairy churn** (cream, butter, cheese). `BucketOfMilk` exists but only
  from a shop. For the dairy loop.
- **Maple trees and maple logs**, and longbows. Driftmoor has normal, oak and willow trees and
  shortbows only. For the woodcutting loop.
- **A permanent fire in the longhall.** `ObjectKind::Fire` exists and towns already place
  permanent ones, so this is placement, not a mechanic. Today the longhall has a range instead.

## Bot chatter

Lines only; the game uses its own names (Skjoldvik, the longhall, the Kingdom Isles, Hrimstead,
Seer's Rest). No OSRS names.

Pier fishing (shrimp, sardine, herring):
- "no bank here, the seer takes deposits"
- "fishmonger buys raws if ur lazy"
- "anyone got bait"
- "spot moved again"

Long pier (lobster, swordfish):
- "lobs then deposit, rinse repeat"
- "seer's house is just south of the market"
- "forgot my harpoon lol"

North pier sharks:
- "sharks are at the end of the north pier"
- "76 for sharks"
- "big net is all seaweed and boots"
- "boat's right there if u want a real bank"

Longhall firepit:
- "fire in the longhall never goes out"
- "burnt another one lol"
- "buy sardines off the fishmonger and cook them here"

Mine:
- "mine's up in the ne corner"
- "no bank, just drop or use the seer"
- "coal's mostly taken tbh"

Silver to the furnace:
- "furnace is the other end of town ofc"
- "silver bars then holy symbols"

Island ore:
- "mine on the island then boat back to smelt"
- "anvils are right next to the furnace"
- "bank's on the island, it's a trek"

Pottery:
- "fill buckets at the well by the longhall"
- "wheel and oven are in the workshop sw"
- "forgot to soften the clay lol"

Glass:
- "seaweed spawns on the crab beach"
- "sand pit's up north"
- "burn the weed then furnace it"

Flax:
- "flax is just outside the south gate"
- "spinning wheel's in the workshop"
- "ty, bowstrings for my bows"

Trees:
- "oaks round the house portal"
- "maples are way down the south road"

Thieving:
- "fur stall is safe if the guard's turned"
- "got caught by the market guard lol"
- "fishmonger won't trade u for a bit after"
- "seer is like 4 steps from the stall"

Rooftop course:
- "80 for the roofs here"
- "fell off the tightrope again lol"
- "mark on the roof by the workshop"

Dairy:
- "cow and churn by the chicken pen"
- "no quest needed for the churn"

Hunter:
- "hunter area is past the mine, head north"
- "fur trader in the market buys kebbit fur"

## Notes for the build agent and the owner

- **Today's Skjoldvik** (`worldgen/regions/fremennik/skjoldvik.rs`) has the coast right (harbour basin
  and three piers on the west) but the town plan differs from the counterpart:
  - The longhall is at the **north** end with the market square south of it, and holds a **bank**
    and a **range**. The counterpart's longhall is east of the market, entered from the south, with
    a firepit and no bank.
  - The furnace and one anvil sit in the helm-smith **east** of the square. The counterpart's
    workshop (furnace, three anvils, spinning wheel, potter's wheel, oven) is in the **south-west**
    corner, opposite the mine.
  - There is **no mine** in town (counterpart: north-east corner) and no sand pit, well, flax,
    dairy cow or churn. There are two herb patches (the counterpart has none) and a yak pen with
    cows.
  - The fishing spots are net spots spread round the basin. The counterpart grades them along the
    piers: cheap spots nearest the market, cage/harpoon further out, sharks at the far end.
  - The palisade with gates on every road is right in spirit; the counterpart has one main
    entrance (south) and a stile into the fenced mine.
- **Sizing-table corrections**: OSRS banks 0 is right (the seer is a deposit box, not a bank).
  "Loops (first guess) ~4: pier fishing, rooftop agility, furnace, tanning" should read **15**:
  three fishing, firepit cooking, dairy, mining, silver, island ore, pottery, glass, flax,
  woodcutting, thieving, rooftop agility, hunter. Drop "tanning" (the counterpart has no tanner).
  Agents (1) stands. On the open question "Driftmoor has a bank the counterpart lacks": the
  counterpart's whole loop design is "no bank, deposit with the seer or take a boat"; keeping the
  bank removes the trade-off the spec's user story 5 asks for. Suggest replacing it with a
  deposit-only banker in the seer's house (owner decides).
- **Counterpart table**: fine as is.
- **Wider terrain wishes** (for triage tickets, not this town): the flax field, house portal and
  maple woods are outside the town on the south road; the hunter area and seaweed/crab beach are
  north and north-east past the fence; the island with the mithril/adamant mine and bank belongs
  to the Kingdom Isles / Hrimstead side.
