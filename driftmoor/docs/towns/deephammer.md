# Deephammer (Keldagrim)

Loop sheet for #334. OSRS names appear here only; game content stays original.

**Keldagrim is a smithing city.** Its one loop players run in numbers is the Blast Furnace: a
bank chest, a conveyor belt and a bar dispenser a few tiles apart in a basement, fed with coal
from the small mine in the city's north-east corner or bought from the ore seller at the foot of
the ramp. The city's own bank, on the rich west side, is "rarely used due to being so far out of
the way" (`pages/wiki/Keldagrim_bank.md`). Around that sit the palace market's five thievable
stalls, the brewery above the pub on the poor east side, a few anvils, and three mines outside
the walls of the city proper (south-west, Dondakan's gold mine, and the surface mine at the
Rellekka entrance). The River Kelda has no fish (`pages/wiki/River_Kelda.md`), and there is no
range: the fireplaces have no options (`pages/wiki/Fireplace_(Keldagrim).md`).

Coordinates below are OSRS world coordinates from the live wiki's map data (the local copy drops
map widgets), read from each page's raw wikitext (`?action=raw`, the `{{Map}}` and
`LocLine` pins). The city is on map 10 (x 2820–2945, y 10115–10235). The Blast Furnace basement
is its own map (map 10022, x 1936–1950, y 4956–4971), so legs that go downstairs add the stairs.
Distances from coordinates are OSRS steps on open ground: a diagonal counts as one tile, so a leg
is `max(|dx|, |dy|)`. Where the walk goes through doors or round buildings it is longer; those
legs are marked as estimates. Where the wiki gives a walked distance (the `Furnace` and `Anvil`
Locations tables) that number wins.

Points used below:

| Point | Coordinates | Source |
|---|---|---|
| Keldagrim bank (booths, 2 bankers, deposit box) | building 2834–2842, 10204–10216; bankers 2836 and 2838, 10205; deposit box 2834, 10209 | live wiki, `Keldagrim_bank` (map polygon), `Banker_(Keldagrim)`, `Bank_Deposit_Box` |
| Quality Armour Shop anvil (Saro) | 2828, 10201 (shop 2824–2830, 10195–10202) | live wiki, `Anvil` (Keldagrim row), `Quality_Armour_Shop` |
| West market anvil (palace, by the general store) | 2869, 10202 | live wiki, `Anvil` (Keldagrim row) |
| General store (Gunslik) | 2869, 10190 | live wiki, `Gunslik` |
| Kelda hops patch (quest only) | "east of the bank"; gardener at 2855, 10195 | `Kelda_Hops_(plant).md`; live wiki, `Rind_the_gardener` |
| Palace (centre, over the river) | about 2860–2899, 10185–10213 | live wiki, `Keldagrim_Palace` (map polygon) |
| Statue of the old king, on the river | 2880, 10179 | live wiki, `Giant_Dwarf_(statue)`; `River_Kelda.md` |
| East market stalls | bakery 2891, 10210; gem 2887, 10210; crafting 2886, 10206; crossbow 2886, 10201; silver 2886, 10195 | live wiki, each stall page (Keldagrim row) |
| Black Guards (city, level 48) | 2822, 10212; 2828, 10210; 2847, 10190; 2889, 10207; 2891, 10192; 2891, 10199 | live wiki, `Black_Guard` (LocLine) |
| Black Guard Berserkers (level 66, upstairs west of the bank) | 2823, 10220; 2825, 10209; 2827, 10212 | live wiki, `Black_Guard_Berserker` |
| Laughing Miner Pub (brewery upstairs) | 2909–2919, 10187–10197; vat 2917, 10194 (floor 1); yeast seller 2916, 10194 | live wiki, `Laughing_Miner_Pub`, `Fermenting_Vat`, `Blandebir` |
| Wells (north-east) | 2897, 10219 and 2921, 10218 | live wiki, `Well` (Keldagrim row) |
| Pickaxe shop | 2922–2927, 10209–10215 | live wiki, `Pickaxe-Is-Mine` |
| North-east coal mine (9 coal) | 2936–2940, 10227–10235 | live wiki, `Coal_rocks` (Keldagrim north-east mine) |
| Blast Furnace building (street level) | 2930, 10197 | live wiki, `Blast_Furnace` (map) |
| Blast Furnace bank chest | 1948, 4956 (basement) | live wiki, `Bank_chest` (Blast Furnace row) |
| Blast Furnace deposit box, coffer, sink | 1950, 4956; 1946, 4957; 1942, 4956 | live wiki, `Bank_Deposit_Box`, `Coffer_(Blast_Furnace)`, `Sink_(Blast_Furnace)` |
| Conveyor belt | 1943, 4965–4967 | live wiki, `Conveyor_belt_(Blast_Furnace)` |
| Bar dispenser | 1940, 4963 | live wiki, `Bar_dispenser` |
| Basement anvils (3, need 60 Smithing) | 1938–1942, 4971 | live wiki, `Anvil` (Blast Furnace row) |
| Ore seller (Ordan), "at the bottom of the ramp" | 1936, 4966 | live wiki, `Ordan`; `Blast_Furnace.md` (World hopping) |
| Minecart hub (cart conductors) and train station | conductors 2906–2936, 10166–10188; station 2942, 10180 | live wiki, `Cart_conductor`, `Dorgesh-Kaan–Keldagrim_train_system` |
| Boat landing from the Rellekka tunnel | 2888, 10227 (start at 2842, 10129) | live wiki, `Dwarven_Boatman` |
| Ferry to the south-west mine | 2839, 10128 and 2855, 10144 | live wiki, `Dwarven_Ferryman` |
| South-west mine | iron 2823–2831, 10150–10158; tin 2854–2863, 10161–10171; gold 2819, 10159; coal 2862–2866, 10119–10124; copper 2872–2873, 10115 | live wiki, `Iron_rocks`, `Tin_rocks`, `Gold_rocks`, `Coal_rocks`, `Copper_rocks` |
| Dondakan (gold mine entrance) and the ore-hauler boatman | 2824, 10168 and 2873, 10166 | live wiki, `Dondakan_the_Dwarf`, `Dwarven_Boatman_(ore_hauler)` |
| Keldagrim entrance mine (surface, east of Rellekka) | iron 2722–2728, 3688–3696; fairy ring DKS 2744, 3719 | live wiki, `Iron_rocks`, `Fairy_ring` (DKS) |

## Counterpart street plan

- **A cavern city split by a river.** The River Kelda runs north to south through the middle
  (the old king's statue stands on it at x 2880), and "effectively divides the city in two": the
  rich, orderly west and the poor, crime-ridden east (`River_Kelda.md`, `Keldagrim.md`). The
  built city is about 125 tiles east to west (x 2820–2945) and 70 north to south
  (y 10165–10235). No walls; the cavern rock is the edge.
- **The palace sits in the centre, over the river,** "accessible from both halves"
  (`Keldagrim.md`). Its ground floor is the city's market: the west half has the general store,
  a warhammer shop, a wrench shop, a clothes shop and an anvil; the east half has the five
  thievable stalls watched by Black Guards. The trade hall is upstairs. Gardens with the hops
  patch lie on the west side of the palace, between it and the bank.
- **West side:** the bank (2834–2842, 10204–10216) with an inn just south of it, the Black Guard
  headquarters just west of the bank (berserkers upstairs), the armour shop with its anvil to the
  south-west, the library to the north (2862, 10225), the weapon shop to the north-west and the
  stonemason to the south (2849, 10184).
- **East side:** the Laughing Miner Pub near the market's east entrance (brewery upstairs, rat
  pits below), the kebab stall, the pickaxe shop, two wells, a miner's hollow, the coal mine in
  the far north-east corner, the Blast Furnace building (2930, 10197) and, in the south-east
  corner, the minecart hub with the train station on its east wall
  (`Keldagrim_minecart_system.md`, `Keldagrim_north-east_mine.md`).
- **Ways in:** the boat from the Rellekka tunnel lands on the north side (2888, 10227); from
  there the coal mine is east and the bank is west across the river, "then turning south at the
  Library" (`Keldagrim_north-east_mine.md`). Minecarts (Grand Exchange, Ice Mountain, White Wolf
  Mountain) and the train arrive at the south-east hub. The south-west mine and Dondakan's mine
  lie outside the city to the south, reached by a 2-coin ferry (`Keldagrim_south-west_mine.md`).
- For Deephammer: river down the middle; one great hall straddling it (market inside, west and
  east halves); bank and guard hall on the west bank; pub, big furnace, coal mine and the
  minecart yard on the east bank; mines outside the city to the south across a ferry.

## Loops

### Smithing: the big furnace (bank chest, belt, dispenser)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: bank chest in the basement (deposit box beside it) | `pages/wiki/Blast_Furnace.md` (Bank chest), `pages/wiki/Bank_chest.md` |
| B | station: conveyor belt (load ore and coal) | `pages/wiki/Blast_Furnace.md` (Operating the Blast Furnace) |
| C | station: bar dispenser (collect bars) | `pages/wiki/Blast_Furnace.md`, `pages/wiki/Furnace.md` (Locations) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 18 | wiki table (`Furnace.md`, Locations: "18 squares from bank to conveyor belt") |
| B to C | 3 | coordinates: belt (1943, 4965) to dispenser (1940, 4963) |
| C to A | 8 | wiki table (`Furnace.md`, Locations: "8 from bank to bar dispenser") |

Notes: members. 2,500 coins per 10 minutes below 60 Smithing (not boostable); at 60 it is free.
On the official worlds dwarves run the machinery for 72,000 coins an hour from the coffer by the
chest; otherwise players pedal, pump, stoke and repair it themselves (30 Agility, Crafting,
Firemaking, Strength). Half the coal of a normal furnace; iron never fails. Up to 28 primary ore
and 254 coal in the furnace at once. Bars must be cooled (bucket of water from the sink, ice
gloves). Up to about 85,600 XP an hour on iron, more with a coal bag on steel and above
(`Blast_Furnace.md`, Experience rates). The best Smithing loop in the game for bars.

### Smithing: big furnace bars to the basement anvils

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: basement bank chest | `pages/wiki/Bank_chest.md` |
| B | station: 3 anvils by the furnace (need 60 Smithing) | `pages/wiki/Anvil.md` (Locations), `pages/wiki/Blast_Furnace.md` (Experience rates) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 20 | wiki table (`Anvil.md`, Locations: Blast Furnace "20 (6 seconds)") |

Notes: members, 60 Smithing to use these anvils.

### Smithing (and Mining): ore bought from the ore seller to the belt

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: ore seller at the bottom of the ramp (copper, tin, iron, mithril, silver, gold, coal; 100 each, a miner restocks one ore every 27 s) | `pages/wiki/Ore_seller..md`, `pages/wiki/Ordan.md` |
| B | station: conveyor belt | `pages/wiki/Blast_Furnace.md` |
| C | station: bar dispenser | `pages/wiki/Blast_Furnace.md` |
| D | bank: bank chest | `pages/wiki/Bank_chest.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 7 | coordinates: Ordan (1936, 4966) to belt (1943, 4966) |
| C to D | 8 | wiki table (`Furnace.md`) |
| D to A | 12 | coordinates: chest (1948, 4956) to Ordan (1936, 4966) |

Notes: members. Ordan also unnotes ore: sell him noted ore and buy it back, "faster than running
back to the bank" (`Keldagrim.md`, Ore Seller). Players hop worlds for his stock. Ironmen buy
here; the wiki has a money-making guide for buying his iron. See the gap note on shops selling
gathered resources.

### Mining (and Smithing): north-east coal mine to the big furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 9 coal rocks, north-east corner | `pages/wiki/Keldagrim_north-east_mine.md`, `pages/wiki/Coal_rocks.md` |
| B | station: conveyor belt (coal is stored in the furnace) | `pages/wiki/Blast_Furnace.md` |
| C | bank: basement bank chest | `pages/wiki/Bank_chest.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to the Blast Furnace building | about 36 | estimate: coordinates give 34 (2938, 10231 to 2930, 10197); the walk passes the wells and the miner's hollow |
| A to B | about 45 | estimate: the leg above, the stairs, then 7 from the foot of the ramp (Ordan's spot) to the belt |
| A to C | about 50 | estimate: as above, then 12 from the foot of the ramp to the chest |

Notes: members, 30 Mining. "Used most frequently by players smithing at the nearby Blast
Furnace", by players who want to "avoid buying coal" (`Keldagrim_north-east_mine.md`). Coal
goes straight onto the belt; the furnace holds 254, so a player banks only the bars.

### Mining: north-east coal mine to the city bank (the long way)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: north-east coal mine | `pages/wiki/Keldagrim_north-east_mine.md` |
| B | bank: Keldagrim bank (west side) | `pages/wiki/Keldagrim_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 110 | estimate: coordinates give 101 (2938, 10231 to 2837, 10205); the wiki route crosses the river to the west and turns south at the library, so add a few tiles |

Notes: members. "Players that wish to use the mine without using the Blast Furnace can store
the coal at the bank on the city's west side" (`Keldagrim_north-east_mine.md`). Few do: the
basement chest is about 50 away. Listed because the player picks the route.

### Smithing: city bank to the anvils

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: Keldagrim bank | `pages/wiki/Keldagrim_bank.md` |
| B | station: anvil in the armour shop, south-west of the bank | `pages/wiki/Anvil.md` (Locations), `pages/wiki/Quality_Armour_Shop.md` |
| C | station: anvil in the palace's west market, by the general store | `pages/wiki/Anvil.md` (Locations) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 28 | wiki table (`Anvil.md`, Locations: Keldagrim "28 (8.4 seconds)"); coordinates give only 8 (2836, 10205 to 2828, 10201), so the walk goes round through both doors |
| A to C | about 38 | estimate: coordinates give 33 (2836, 10205 to 2869, 10202), plus the palace's west door |

Notes: members. Bars from the bank (or carried from the furnace); no furnace on the west side.
The wiki lists the city's anvils as "one by the bank, one by the general store, and three by the
Blast Furnace" (`Anvil.md`). Vigr's furnace in the west market cannot be used
(`Furnace_(Keldagrim).md`).

### Thieving: the palace market stalls

| Point | Station or source | Wiki page |
|---|---|---|
| A | source: bakery stall (5 Thieving, 16 XP, restock 9.6 s here) | `pages/wiki/Bakery_stall.md`, `pages/wiki/Keldagrim's_Best_Bread.md` |
| B | source: crafting stall (5 Thieving, 20 XP, 4.8 s; chisel, moulds, gold bar) | `pages/wiki/Crafting_stall.md`, `pages/wiki/Carefree_Crafting_Stall.md` |
| C | source: crossbow stall (49 Thieving, 52 XP, 4.8 s; bolts, limbs, stocks; the only one in the game) | `pages/wiki/Crossbow_stall.md` |
| D | source: silver stall (50 Thieving, 205 XP, 19.2 s; always silver ore here) | `pages/wiki/Silver_stall.md`, `pages/wiki/Silver_Cog_Silver_Stall.md` |
| E | source: gem stall (75 Thieving, 408 XP, 60 s; uncut sapphire to diamond) | `pages/wiki/Gem_stall.md`, `pages/wiki/Green_Gemstone_Gems.md` |
| F | monster: Black Guards (level 48) beside the stalls, who attack thieves | `pages/wiki/Keldagrim.md` (Crossbow Shop), `pages/wiki/Black_Guard.md` |
| G | bank: Keldagrim bank, or the basement chest | `pages/wiki/Keldagrim_bank.md`, `pages/wiki/Bank_chest.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| between stalls (A to D) | 15 | coordinates: bakery (2891, 10210) to silver (2886, 10195) |
| stalls to the city bank | about 55 | estimate: coordinates give 49–54 (2886–2891 to 2837); the walk leaves the palace by its west door |
| stalls to the basement chest | about 55 | estimate: coordinates give 39 to the Blast Furnace building (2891, 10205 to 2930, 10197), plus the stairs and 12 from the foot of the ramp |

Notes: members. Thieve until full, then drop, eat (bakery) or bank. The wiki tells thieves to
wear crush-resistant armour against the Black Guards (`Keldagrim.md`). Silver ore from the stall
can go to the furnace; the gem stall is needed for the Fremennik hard diary. The clothes stall in
the east has a steal option that never works (`Keldagrim.md`).

### Cooking (Brewing): the brewery above the pub

| Point | Station or source | Wiki page |
|---|---|---|
| A | station: fermenting vat, upstairs in the pub (apple press beside it) | `pages/wiki/Brewing.md`, `pages/wiki/Laughing_Miner_Pub.md` |
| B | shop: ale yeast from the pub owner, 25 coins (needs an empty pot; a pot respawns there) | `pages/wiki/Brewing.md` (Ingredient notes), `pages/wiki/Laughing_Miner_Pub.md` |
| C | source: wells for buckets of water, north-east | `pages/wiki/Laughing_Miner_Pub.md` ("a well just outside the bar"), `pages/wiki/Well.md` |
| D | bank: basement bank chest, or the city bank | `pages/wiki/Bank_chest.md`, `pages/wiki/Keldagrim_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 1 | coordinates: vat (2917, 10194) to the yeast seller (2916, 10194), same floor |
| A to C | about 28 | estimate: coordinates give 24 (to the well at 2921, 10218), plus the stairs |
| A to the basement chest | about 30 | estimate: coordinates give 13 from the pub to the Blast Furnace building (2919, 10192 to 2930, 10197), plus two staircases and 12 below |
| A to the city bank | about 90 | estimate: coordinates give 80 (2917, 10194 to 2837, 10205); the walk crosses the river through the palace |

Notes: members. Use 2 buckets of water, 2 barley malt, the hops and 1 ale yeast on the vat;
it takes 3 cycles of 640 minutes, then drain into the barrel and fill 8 beer glasses (`Brewing.md`).
A set-and-come-back loop, not a fast one. Barley malt needs a range, and the city has none, so
malt and hops come from the bank. One of four breweries in the game.

### Farming (quest only): the hops patch by the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | farming patch: Kelda hops patch, east of the bank (17 Farming, 20 minutes, no regrow) | `pages/wiki/Kelda_Hops_(plant).md`, `pages/wiki/Hops_patch.md` |
| B | bank: Keldagrim bank | `pages/wiki/Keldagrim_bank.md` |
| C | station: fermenting vat (the hops make a quest stout) | `pages/wiki/Kelda_stout.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 20 | estimate: the gardener stands at 2855, 10195, 18 from the bankers; the patch is "east of the bank" |
| A to C | about 70 | estimate: coordinates give 62 (2855, 10195 to 2917, 10194), through the palace, plus the stairs |

Notes: members. Used only in the quest Forgettable Tale...; "cannot be used to grow anything
else" (`Hops_patch.md`). Not a repeatable loop; listed so the town agent knows the patch is
there.

### Mining: the south-west mine (outside the city, by ferry)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 4 iron, 5 tin, 1 gold in two channels; 5 coal and 2 copper near the inside entrance | `pages/wiki/Keldagrim_south-west_mine.md` |
| B | transport: ferry, 2 coins a trip | `pages/wiki/Keldagrim_south-west_mine.md`, `pages/wiki/Dwarven_Ferryman.md` |
| C | transport: boat from the tunnel into the city | `pages/wiki/Keldagrim.md` (Transportation) |
| D | bank: Keldagrim bank | `pages/wiki/Keldagrim_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A (iron) to B | about 30 | estimate: coordinates give 26 (2829, 10154 to the ferry at 2855, 10144) |
| B to C | about 15 | estimate: ferry landing (2839, 10128) to the boat (2842, 10129) is 3 by coordinates; the ride is a cutscene |
| C (landing) to D | about 55 | estimate: coordinates give 51 (2888, 10227 to 2837, 10205), crossing the river by the library |

Notes: members. "Many clicks and a good distance from a bank, and thus is not a very efficient
spot to mine" (`Keldagrim_south-west_mine.md`). Used during the quest. Not a loop anyone runs;
the coal and copper by the inside entrance are the closest rocks to the tunnel.

### Mining: Dondakan's gold mine, banked by the ore hauler

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 147 gold rocks and veins, inside the mine (a separate area you are shot into) | `pages/wiki/Dondakan's_mine.md` |
| B | entrance: Dondakan and his cannon, by the south-west mine | `pages/wiki/Dondakan's_mine.md` |
| C | bank: the ore-hauler boatman, banks gold ore for 20% of it (10% with the ring) | `pages/wiki/Dondakan's_mine.md` (Banking), `pages/wiki/Bank_Deposit_Box.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to C | about 50 | estimate: coordinates give 49 (2824, 10168 to 2873, 10166); "east of the mine entrance" |
| A to B | 0 (estimate) | the mine is left by taking off the gold helmet; I assume it puts the player by Dondakan (the wiki does not say where) |

Notes: members, needs Between a Rock... and a gold helmet, 40 Mining. Gold for the big furnace
(goldsmith gauntlets). Run energy matters: the wiki recommends weight-reducing gear "for running
to/from the Dwarven Boatman".

### Mining: the entrance mine (surface, east of the Rellekka fjord)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 9 iron, 2 mithril | `pages/wiki/Keldagrim_entrance_mine.md` |
| B | transport: the cave to the north, then the boat into the city | `pages/wiki/Keldagrim_entrance_mine.md`, `pages/wiki/Keldagrim.md` |
| C | bank: Keldagrim bank (or the fairy ring to Zanaris, or a diary deposit NPC) | `pages/wiki/Keldagrim_entrance_mine.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 20 | estimate: the cave is "to the north"; the DKS fairy ring (2744, 3719) is 26 from the iron (2724, 3693) and the entrance is "a short walk to the south-west" of it (`Blast_Furnace.md`) |
| C (landing) to bank | about 55 | estimate, as in the south-west mine loop |

Notes: members. "Quite far from a bank", "rarely used" (`Keldagrim_entrance_mine.md`). It sits
outside the city on the surface; the Skjoldvik or Deephammer agent should own it (see notes).

### Slayer / combat: Black Guards and berserkers by the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster: Black Guard Berserkers (level 66), upstairs in the building west of the bank | `pages/wiki/Black_Guard_Berserker.md`, `pages/wiki/Slayer_task/Dwarves.md` |
| B | monster: Black Guards (level 48), 17 spawns in the city, and dwarves (level 20) by the south entrance | `pages/wiki/Black_Guard.md`, `pages/wiki/Slayer_task/Dwarves.md` |
| C | bank: Keldagrim bank | `pages/wiki/Keldagrim_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| C to A | about 18 | estimate: coordinates give 11–15 (2836, 10205 to 2825–2827, 10209–10212), plus a staircase |
| C to the west Black Guards | about 12 | estimate: coordinates give 8–14 (to 2822, 10212 and 2828, 10210) |

Notes: members. Dwarf Slayer task (`Slayer_task/Dwarves.md`); the guards drop from the herb and
gem tables. A task spot, not a loop players come for.

### Not loops (checked, nothing to copy)

- Rat Pits under the pub: cat fights, no skill XP, "generally considered dead content"
  (`Rat_Pits.md`).
- Stonemason: sells Construction materials (limestone brick to magic stone); no house portal or
  workbench in the city (`Keldagrim.md`, Keldagrim Stonemason).
- Pickaxe shop, weapon and armour shops, clothes shops, the library, the kebab stall (food for
  stall thieves): shops and quest places.
- Minecarts to the Grand Exchange, Ice Mountain and White Wolf Mountain, the train to
  Dorgesh-Kaan, the boat from the Rellekka tunnel: travel. The cart hub is about 18 from the Blast
  Furnace building (estimate: conductor at 2919, 10180 to 2930, 10197 gives 17).
- No fishing: "there are no fish in the river" (`River_Kelda.md`). No range: the fireplaces have
  no options (`Fireplace_(Keldagrim).md`).

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/underworld/deephammer.rs`,
`world.rs` `ObjectKind`, `types.rs` `ItemId` and `Skill`, `rules/smithing.rs`, `stalls.rs`,
`creatures.rs`, `worldgen/transport.rs`).

Today Deephammer is a 172 by 152 cavern with a river down the middle, a Great Forge of six
furnaces and eight anvils on the west side, a bank square beside the brewery and tavern, a west
market of shops in halls, a King's Hall in the north-east, a minecart station on the east side,
copper/tin/iron mines in the north-west and south-west, and net fishing spots on a lake quay.

- **The big furnace (conveyor belt, melting pot, bar dispenser).** Nothing like it: Driftmoor
  furnaces smelt one bar every 4 ticks from the inventory. Needs a belt object that takes ore and
  stores coal (28 ore, 254 coal), a dispenser that hands out bars, half coal per bar, iron that
  never fails, hot bars that need cooling (bucket of water from a sink, or cooling gloves), a
  fee below 60 Smithing, and the workers' upkeep paid from a coffer. Manual operation (pedals,
  pump, stove, repairs) is optional. The biggest gap and the reason the town exists; #335 decides
  whether it is shared mechanics or this town's one-off. For: the first four loops.
- **Bank chest.** Only `BankBooth` exists. A chest object (shared with other chest towns,
  e.g. Khazmouth's and Thornhold's) or one booth by the belt plays the same. For: the big furnace.
- **Deposit box.** No deposit-only object. Already on several towns' lists. For: the basement
  and the city bank.
- **Ore seller that restocks from a walking miner.** Shops exist; Deephammer already sells ore
  (`Deepvein Ore Exchange`, coal in the general store). OSRS does sell ore here, but
  `CODING_STANDARDS.md` lists gathered resources bought from shops as RS3-only. Owner call (same
  question as Druidmere's and Wellspring's herb shops).
- **Mithril, gold and silver ores, rocks and bars.** Driftmoor has copper, tin, iron and coal
  only; no gold rock, no silver, no mithril tier. For: the ore seller, the south-west mine, the
  gold mine, the entrance mine, the silver stall.
- **Coal bag, cooling gloves, goldsmith gauntlets.** None exist. Coal bag and gauntlets are
  optional; cooling needs either the gloves or buckets of water at a sink (buckets and wells
  exist; a sink object does not).
- **Thieving stalls.** Only the silk stall can be stolen from (`ObjectKind::SilkStall`); the
  `MarketStall` wares (silk, bread, fruit, fish, pottery, spice, furs) are browse-only. Needs
  stealable bakery, crafting, crossbow, silver and gem stalls (bread already exists as a ware),
  each with its level, XP, loot and restock. Items missing: cake, chocolate slice, chisel,
  moulds, gold bar, bolts, crossbow limbs and stocks, silver ore, uncut gems.
- **Guards who catch and attack thieves.** No such mechanic. For: the market loop.
- **Brewing.** No fermenting vat, barrel, ale yeast, barley, barley malt, hops, beer glass or
  apple press, and no 640-minute brewing cycle. Shared with Ghostharbour's and Rotbridge's
  breweries. For: the brewery loop.
- **Quest-only hops patch.** Only `FarmingHerbPatch` exists. Low priority: the OSRS patch is
  quest-only.
- **Gold mine reached by cannon, with a paid ore hauler.** No instanced mine, no gold helmet,
  no NPC that banks ore for a cut. Big; probably an original-loop question for #335.
- **Ferry crossing.** Driftmoor has charters and boats between towns but no short paid ferry
  inside a dungeon. For: the south-west mine.
- **Monsters.** `Cr::Dwarf` is level 10 (OSRS Keldagrim dwarves are 20); no Black Guard
  (level 48) or Black Guard Berserker (level 66). `NpcKind::Guard` stands in today.
- **Placement, not mechanics** (for the town agent):
  - Driftmoor's Great Forge is on the west side; the counterpart's furnace building is on the
    east side between the coal mine and the cart hub.
  - Driftmoor has no coal mine in the north-east; its mines are north-west and south-west and
    inside the city. The counterpart has 9 coal in the north-east corner, and its mixed mines
    lie outside the city to the south across a ferry.
  - The King's Hall is in the north-east; the counterpart's palace is in the centre, over the
    river, with the market on its ground floor.
  - The lake quay has net fishing spots; the counterpart's river has no fish. Keep or drop is
    the owner's call.
  - The minecart station is mid-east; the counterpart's hub is in the south-east corner.
  - No surface way in from Skjoldvik's side (the counterpart's main entrance is a tunnel from
    east of Rellekka with a boat into the city). A kingdom-level note, not this town's ticket.

## Bot chatter

Lines are game content: Driftmoor names only (Deephammer, Trading Post), no OSRS names. The big
furnace is called "the forge" or "the belt" here; its in-game name is the town agent's to pick.

Big furnace (belt, dispenser, chest):

- "chest to belt is like 18 steps"
- "put coal on first or you get iron"
- "forgot to cool the bars lol"
- "free once you hit 60"
- "anyone else paying the coffer"
- "belt full, grab your bars first"

Basement anvils:

- "anvils down here need 60"
- "chest is right there, just bank and smith"

Ore from the seller:

- "seller's out of iron again"
- "hop for his stock"
- "he unnotes ore if you sell it back"

Coal mine to the forge:

- "coal's up the ne corner"
- "dump the coal on the belt, no need to bank it"
- "only 9 rocks, gets busy"
- "west bank is miles, use the chest"

City bank and anvils:

- "anvil in the armour shop by the bank"
- "no furnace on the west side"

Market stalls:

- "guards hit hard, wear plate"
- "got caught at the silver stall lol"
- "gem stall takes forever to come back"
- "bread stall is slow here"
- "kebabs are 1gp, eat those"

Brewery:

- "yeast guy wants a pot"
- "well's just outside"
- "bring malt, no range down here"
- "ale's done tomorrow"

South mines:

- "ferry's 2gp each way"
- "gold mine guy takes a cut"
- "ran out of run on the way back lol"

## Notes for #335 and the owner

- **Sizing table corrections** (`README.md`, Deephammer row):
  - OSRS banks: **2 by the README's own rule** (booths or a chest): the city bank (booths) and
    the Blast Furnace bank chest. The wiki lists both as separate banks (`Keldagrim_bank.md`,
    Navigation: Banks). Driftmoor has 1. The README's two-bank rule would give **2 agents**,
    split at the river: **West** (city bank, guard hall, armour-shop anvil, hops patch, palace
    gardens) and **East** (big furnace, coal mine, pub and brewery, market stalls, cart hub).
    The palace straddles the river; give it to East, which has its stalls. The west has few
    loops (bank anvils, berserkers), so **one agent is also fine**; the owner decides.
  - Loops (first guess) "~3: the blast furnace, the stalls": closer to **9 Driftmoor can use**
    (big furnace, basement anvils, ore seller to belt, coal mine to belt, coal mine to the city
    bank, city bank anvils, market stalls, brewery, Black Guard task) plus **4 weak or
    quest-gated ones** (hops patch, south-west mine, gold mine, entrance mine).
  - Buildings now: the counterpart has about 25 rooms and shops round the river and palace
    (`Keldagrim.md` lists 19 shops, plus the bank, inn, library, guard hall, pub, furnace
    building and homes). Underground, roofs matter less; the town agent should still record each
    hall as a building with a door on a street.
- **The big furnace is the decision.** Without it, Deephammer is a bank and some anvils. Options
  for #335: build the belt-and-dispenser furnace as a shared mechanic (OSRS has one, so it is
  allowed), or as Deephammer's one-off with its own test.
- **The entrance mine** (9 iron, 2 mithril) is on the surface east of the fjord, outside both
  towns. Skjoldvik's sheet does not list it; whichever agent builds the surface way into
  Deephammer should own it.
- **Ore shops and CODING_STANDARDS.** OSRS's ore seller is real and much used. If the owner
  keeps the rule, Deephammer's `Deepvein Ore Exchange` and the coal in its general store should
  go too.
- **Terrain to check** (for a triage note, not this ticket): a ferry crossing and the mines
  outside the city to the south; a tunnel and boat from the surface by Skjoldvik.
