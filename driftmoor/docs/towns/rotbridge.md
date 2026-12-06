# Rotbridge (Burgh de Rott)

Loop sheet for #326. OSRS names appear here only; game content stays original.

**Burgh de Rott has few loops of its own.** It is a ruined refugee town with one bank, one
furnace, a general store and a long shore of big net and harpoon fishing spots
(`pages/wiki/Burgh_de_Rott.md`, Skill training spots). The fishing is its one real loop, and
it starts at level 16 and is worth it only from level 76 (sharks). The furnace has no ore in
town: the ore comes from a quest-locked mine outside the walls to the west. Every other loop
listed below is borrowed: the mine and the vampyres on its path, and the shade pyres of the
next town north (Bogmoor's counterpart). Nothing in town is for a low-level player except 13
level-1 rats that drop nothing. Rotbridge needs an original loop from the skill coverage
ticket (#335); see the note at the end.

Wiki paths are relative to the local copy (`../osrs-wiki-local/`). The copy drops map widgets,
so positions marked "pin" come from the live wiki's map data for that page (`api.php`,
`action=query&prop=mapdata`; OSRS x/y), fetched 2026-12-06. A pin on a building or NPC is the
middle of its area, not the tile a player stands on. Legs from pins are OSRS steps on open
ground (a diagonal counts as one tile, so a straight leg is the larger of dx and dy). The real
walk is a few tiles longer round walls and doors; the one leg with a wiki figure (bank to
furnace: 31, against 33 from pins) shows the size of that error. Legs from pins are marked
estimates.

Pins used (x, y):

| Place | Pin | Page |
|---|---|---|
| Bank booth (one booth, one banker) | 3494, 3211 | `pages/wiki/Bank_booth.md`, `pages/wiki/Burgh_de_Rott_bank.md` |
| Bank deposit box | 3498, 3210 | `pages/wiki/Bank_Deposit_Box.md` |
| Bank building (area) | 3490–3502, 3205–3217 | `pages/wiki/Burgh_de_Rott_bank.md` |
| Furnace | 3527, 3209 | `pages/wiki/Furnace.md` (Burgh de Rott version) |
| Fishing spots, west group (12) | 3471–3494, 3178–3199 | `pages/wiki/Fishing_spot_(big_net,_harpoon).md` |
| Fishing spots, east group (9) | 3527–3543, 3165–3180 | same |
| Pub (area) and trapdoor to the hideout | 3487–3499, 3224–3236; trapdoor 3490, 3232 | `pages/wiki/Myreque's_Rest.md`, `pages/wiki/Trapdoor_(Burgh_de_Rott).md` |
| General store (area) | 3512–3519, 3239–3244 | `pages/wiki/Aurel's_Supplies.md` |
| Town gate guard (area) | 3482–3488, 3240–3246 | `pages/wiki/Florin.md` |
| Well | 3482, 3237 | `pages/wiki/Well.md` |
| Village leader's house (area) | 3485–3493, 3237–3245 | `pages/wiki/Elisabeta.md` |
| Southernmost house (small net spawn) | 3511, 3189 | `pages/wiki/Small_fishing_net_(scenery).md` |
| Dock boat and boat chute | 3523, 3177 / 3523, 3175 | `pages/wiki/Boat_(Darkness_of_Hallowvale).md`, `pages/wiki/Boat_Chute.md` |
| Low fence shortcut (25 Agility), west edge | 3474, 3221 | `pages/wiki/Low_fence.md`, `pages/wiki/Shortcuts.md` |
| Old mine, highlighted entrance (taken as the secret entrance to level 2) | 3453, 3244 | `pages/wiki/Abandoned_Mine.md` |
| Old mine, main entrance | 3441, 3232 | `pages/wiki/Abandoned_Mine.md` |
| Feral vampyres (6), between fence and mine | 3458–3462, 3225–3240 | `pages/wiki/Feral_Vampyre.md` |
| Rats (13), all over town | 3483–3516, 3210–3243 | `pages/wiki/Rat.md` |
| Nearest shade pyres (Mort'ton, north) | 3476, 3268 and 3500, 3268 | `pages/wiki/Funeral_Pyre.md` |

## Counterpart street plan

- A small ruined town on the south-west coast of the haunted lands, between the swamp town
  to the north (Mort'ton), the old mine to the west and the vampyre city's slums to the east
  (`Burgh_de_Rott.md`, map table). Built area roughly x 3474–3527, y 3200–3246: about 55 tiles
  east to west and 45 north to south (pins above; estimate).
- **Walled, one gate.** A guard (Florin) talks to newcomers "through the gate", and an open
  chest for food donations stands "just outside the gate" (`In_Aid_of_the_Myreque/Quick_guide.md`,
  `Open_chest_(In_Aid_of_the_Myreque).md`). The gate is at the **north-west**, by the guard pin
  (3485, 3243); the well sits just inside it with a bucket spawn "next to the well just south
  of the entrance" (`Burgh_de_Rott.md`, Spawns). The road from the swamp town comes down to
  this gate from the north. After the quest a **low fence on the west side** (3474, 3221) opens
  a second way out, toward the old mine (`Abandoned_Mine.md`, Entrances).
- **The shore is the south edge.** All 21 fishing spots line the coast south of town, a west
  group below the bank and an east group by the dock. The **dock** is at the south-east, with
  a boat to the vampyre slums and the graveyard island (`Burgh_de_Rott.md`, Transport).
- **No square.** Town life sits on the north-south line from the gate to the shore: the well
  and the leader's house by the gate, then the **pub** in the middle (with the resistance
  hideout in its cellar), then the **bank** in the south, a short walk above the west fishing
  spots. The **general store** is at the north-east, the **furnace** at the east edge level
  with the bank, a ruined building full of rubble at the north-east, and the southernmost
  house by the dock. "Most of the buildings in the town are in complete disrepair"
  (`Burgh_de_Rott.md`, Buildings): ruins with holes in the walls, rubble piles, a broken fountain.
- For Rotbridge: palisade or ruined wall with the main gate in the north-west corner, the
  well just inside it, a north-south street down past the pub to the bank, the shore and
  dock along the south edge, the furnace on the east edge in line with the bank, the store
  north-east, and a fence stile on the west side toward the mine. Mostly ruined houses.

## Loops

### Fishing: big net and harpoon on the south shore, bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (one booth with a banker, and a deposit box) | `pages/wiki/Burgh_de_Rott_bank.md` |
| B | resource node: 12 big net/harpoon fishing spots west of the dock | `pages/wiki/Fishing_spot_(big_net,_harpoon).md` |
| C | resource node: 9 big net/harpoon fishing spots east of the dock | same |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, nearest spot | 20 | pins: booth (3494, 3211) to spots (3474, 3193) / (3476, 3191); estimate, plus the bank door |
| A to B, mean of the 12 spots | 25 | pins, mean of the 12 legs (25.2); estimate |
| A to B, farthest spot | 33 | pins: booth to (3494, 3178); estimate |
| deposit box to B, nearest | 21 | pins: box (3498, 3210) to (3474, 3193); estimate |
| A to C, nearest spot | 40 | pins: booth to (3534, 3175); estimate |
| A to C, mean of the 9 spots | 44 | pins, mean (44.1); estimate |

Notes: members, needs part of a quest to open the bank (In Aid of the Myreque, after Priest
in Peril). Big net (level 16+) rolls raw mackerel (16), cod (23) and bass (46), plus leather
boots and gloves, seaweed, oysters and caskets; it needs a big fishing net. Harpoon here
gives **sharks only** (level 76; no tuna or swordfish), needs a harpoon
(`Fishing.md`, Harpoon fishing spots: "Burgh de Rott - Sharks only"; `Raw_shark.md`). The
wiki calls the town "nearly as convenient as Catherby for training Fishing"
(`Burgh_de_Rott.md`). There is **no range** in town (none on `Range.md` or `Fire.md` for this
area), so fish are banked raw, not cooked here. With 21 spots (the most of any big net
location on the page) there is always a free one. Players fish the west group; the east
group is the fallback.

### Smithing: bank to furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booth) | `pages/wiki/Burgh_de_Rott_bank.md` |
| B | station: furnace, east edge of town, repaired during the quest | `pages/wiki/Furnace_(Burgh_de_Rott).md`, `pages/wiki/Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 31 | wiki table (`Furnace.md`, Locations: "Burgh de Rott, 31 (9.6 seconds)") |
| A to B, cross-check | 33 | pins: booth (3494, 3211) to furnace (3527, 3209) |

Notes: members, quest-locked (the player fixes the furnace in In Aid of the Myreque). "The
fifth-closest furnace to a bank" (`Burgh_de_Rott.md`). The wiki's own note on the row is
that the old mine "is fairly close with ores up to adamantite" (`Furnace.md`): this furnace
is the processing half of the mining loop below. No anvil in town; the nearest listed anvils
in the haunted lands are far (`Anvil.md`: Darkmeyer 134 from its bank, Slepe 200), so bars
are banked.

### Mining (and Smithing): old mine level 2, bank or furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booth) | `pages/wiki/Burgh_de_Rott_bank.md` |
| B | low fence on the west edge (25 Agility shortcut) | `pages/wiki/Low_fence.md`, `pages/wiki/Shortcuts.md` |
| C | secret entrance, stairs down to level 2 | `pages/wiki/Abandoned_Mine.md` (Entrances, Banking and profitability) |
| D | resource node: level 2 veins behind a locked door, 8 coal, 5 mithril, 5 adamantite | `pages/wiki/Abandoned_Mine.md` (Level 2, label K), `pages/wiki/Crystal-mine_key.md` |
| E | station: furnace (optional, to smelt instead of banking ore) | `pages/wiki/Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 20 | pins: booth (3494, 3211) to fence (3474, 3221); estimate, the walk goes round the bank and the pub |
| B to C | about 23 | pins: fence to the highlighted entrance (3453, 3244); estimate: the page's map marks this spot with the caption "the location of the secret entrance", but the pin has no label |
| C to D | about 5 | estimate: the wiki says the secret entrance "is right next to the Level 2 veins", through one locked door (room J to K) |
| A to D, one way | about 48 | sum of the three legs above (estimate) |
| D to E | about 79 | estimate: back to the bank (48) then the bank-furnace leg (31) |

Notes: members, needs Haunted Mine (the key and the secret entrance) and 25 Agility for the
fence; without the fence the walk goes out the north-west gate and round, about 33 tiles
from the fence spot to the main entrance alone (pins). Ore levels: coal 30, mithril 55,
adamantite 70 (`Abandoned_Mine.md`, Ores). The wiki: "This makes the round trip between the
Burgh de Rott bank and the Level 2 veins fairly fast, equivalent in time to other high-value
mines like the Mining Guild." Level 1 of the mine (main entrance) also has clay, tin and copper
veins, but nobody banks those here. Smelting the ore in town takes the coal OSRS asks for: a
mithril bar is 1 mithril ore and 4 coal, adamantite 1 ore and 6 coal (`Mithril_bar.md`,
`Adamantite_bar.md`), and the mine has coal, so the loop works without bringing coal in.
**Aggressive level 61 vampyres** stand on the path between the fence and the mine (next loop);
the wiki tells miners to run with Auto Retaliate off.

### Combat, Slayer: vampyres on the mine path, bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booth) | `pages/wiki/Burgh_de_Rott_bank.md` |
| B | low fence (25 Agility) | `pages/wiki/Low_fence.md` |
| C | monster drop: 6 feral vampyres, level 61, aggressive, always drop vampyre dust | `pages/wiki/Feral_Vampyre.md`, `pages/wiki/Money_making_guide/Killing_Feral_Vampyres.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 20 | pins, as above (estimate) |
| B to C, nearest | 14 | pins: fence to (3460, 3231); estimate |
| B to C, farthest | 19 | pins: fence to (3462, 3240); estimate |
| A to C, mean | about 35 | sum (estimate) |

Notes: members. A money maker: dust is always dropped (worth it because a minigame uses it),
plus coins, herbs, seeds, gems and medium clues 1/128. "Players can bank their drops using the
nearby bank in Burgh De Rott" (`Money_making_guide/Killing_Feral_Vampyres.md`). Slayer task
monster. Max hit 7, melee only.

### Cooking (brewing): the vat in the pub cellar, bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booth) | `pages/wiki/Burgh_de_Rott_bank.md` |
| B | station: fermenting vat in the hideout under the pub (trapdoor in the pub) | `pages/wiki/Fermenting_Vat.md`, `pages/wiki/Brewing.md` (Burgh De Rott version) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to pub trapdoor | about 21 | pins: booth (3494, 3211) to trapdoor (3490, 3232); estimate, includes going round the bank to the pub door |
| trapdoor to B | unknown, short | the vat's underground position has no pin; the cellar is one room under the pub (estimate: under 10) |

Notes: members, needs The Blood Moon Rises; added 30 June 2026 (`Brewing.md`, Changes). Brewing
puts water, barley malt, hops and yeast in the vat and waits for it to ferment, so it is a
slow bank-and-wait loop, not a training method players camp. Listed because it exists; the
shared-mechanics ticket decides whether brewing is worth building at all.

### Firemaking, Prayer: shade remains to the pyres up north (Bogmoor's loop, Rotbridge's bank)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booth) | `pages/wiki/Burgh_de_Rott_bank.md` |
| B | town gate (north-west) | `pages/wiki/Florin.md` |
| C | station: funeral pyres round the swamp town to the north | `pages/wiki/Funeral_Pyre.md`, `pages/wiki/Shades_of_Mort'ton_(minigame).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 34 | pins: booth to the gate guard (3485, 3243); estimate |
| B to C | about 25 | pins: gate to the nearest pyre (3476, 3268); estimate |
| A to C | about 57 | sum (estimate; the straight-line figure from the booth is also 57) |

Notes: members. The shades minigame happens in the swamp town; the bank there is this one:
the bank "is mostly used by players participating in Shades of Mort'ton and Temple Trekking"
(`Burgh_de_Rott_bank.md`), and the minigame's banking strategy is "run to Burgh de Rott bank
south of Mort'ton" (`Shades_of_Mort'ton_(minigame)/Strategies.md`). The loop belongs to
Bogmoor's sheet (#325); it is here so the two sheets agree on the bank end. One agent should
own the road between the two towns.

### Not loops (checked, nothing to copy)

- **Rats** (13, level 1) all over town; "most rats have no drops" (`Rat.md`). A resident hunts
  them for food (`Razvan.md`). Flavour, not a loop.
- **General store** (`Aurel's_Supplies.md`): sells only bronze axes, tinderboxes, thin snails
  and raw mackerel. Raw mackerel from a shop is a shop-sourced cooking ingredient with no
  range in town; nobody trains on it.
- **Item spawns**: a small fishing net in the southernmost house (added 2019 for a
  region-locked account type, `Small_fishing_net_(scenery).md`), a bucket, a hammer, a pot,
  and unlimited garlic from a chest under the pub (`Burgh_de_Rott.md`, Spawns). Starter
  kit, not loops.
- **Vampyre juveniles and juvinates** east of town (pins at x 3540–3567): they only die to a
  quest potion, for 100 Prayer XP each (`Vampyre_Juvenile.md`). A quest mechanic, not a loop.
- **Escort minigame** (Temple Trekking) from the temple on the holy river down to this town:
  a minigame with lamp rewards, not a skilling loop.
- **The dock**: a boat to the vampyre slums and the graveyard island. Transport only.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/morytania/rotbridge.rs`,
`morytania.rs`, `worldgen/base.rs`, `world.rs` `ObjectKind`, `types.rs` `ItemId`,
`creatures.rs`, `shortcuts.rs`, `rules/smithing.rs`).

- **Big net and harpoon fishing spots** (fishing loop). Only `ObjectKind::FishingSpotNet`
  (small net) exists. Needs a big net/harpoon spot kind, the big fishing net and harpoon tools,
  raw and cooked mackerel, cod, bass and shark (items, levels 16/23/46/76), and the big net's
  extra rolls (boots, gloves, seaweed, oyster, casket). Hearthcoast's sheet (#308) needs the
  same spot; build once.
- **No shore.** Driftmoor's coastline (`worldgen/base.rs`) passes far to the south-east
  ((3620, 3150) to (3560, 3130) to (3530, 3050)); Rotbridge is inland with dry land to its
  south. The counterpart's spots are 20–33 tiles south of the bank. A shore or estuary south of
  Rotbridge is wider than the town's margin: **kingdom-level triage ticket**. Rotbridge's only
  water today is the Rotmarsh creek to the north (`morytania.rs::swamps`).
- **No furnace in Rotbridge** (smithing loop). `ObjectKind::Furnace` exists; it needs placing
  on the east edge, 31 from the bank.
- **Mithril and adamantite** (mining loop): no `MithrilRock`/`AdamantRock` objects, no
  mithril/adamantite ore or bars (`types.rs` has bronze, iron and steel bars only;
  `rules/smithing.rs` smelts bronze, iron, steel). Coal exists (`ObjectKind::CoalRock`,
  `ItemId::Coal`). Shared with Whitehold's and Thornhold's sheets.
- **No old mine west of town.** Nothing in Driftmoor stands at the counterpart's mine
  (atlas about 3440–3456, 3229–3247). An underground mine with a locked door and a stair
  entrance can reuse dungeon transports; the mine itself is a placement job outside town
  bounds: **kingdom-level triage ticket** (or #335's call, if it becomes Rotbridge's original
  loop).
- **Fence-hop shortcut kind** (mine and vampyre loops). `shortcuts::ShortcutKind` has Climb,
  Ledge and Squeeze, each with an Agility level; a low fence to vault (level 25) needs a new
  kind or reuses Climb with a fence look.
- **Locked door opened by a key item** (mine loop): the level 2 veins sit behind doors that
  need a quest key. Optional: Driftmoor can drop the lock.
- **Vampyres near Rotbridge** (vampyre loop). `Cr::Vampyre` (level 64, aggressive) exists
  but spawns only in Nightspire. Needs placing on the mine path. Its drops have no vampyre
  dust (no such item); the dust only matters for a minigame Driftmoor doesn't have, so this
  is optional.
- **Deposit box** (fishing loop): none in Driftmoor. Shared with several other sheets.
- **Fermenting vat and brewing** (brewing loop): no vat object, no barley malt, hops, yeast
  or brewed ales. Low priority; owner/#335 decides.
- **Funeral pyres, shade remains, pyre logs** (pyre loop): none. Bogmoor's sheet (#325)
  owns this gap.
- **Not gaps:** the bank (`b.bank`), the general store (`b.shop`), rats (`Cr::Rat`) and
  ruined houses (`ruin`) all exist. Driftmoor's "Rotbridge Stores" sells stakes, hammers,
  tinderboxes, knives and shrimps; the counterpart's store sells bronze axes, tinderboxes,
  snails and raw mackerel. Close enough; stock is the town agent's call.

## Bot chatter

Lines are game content: Driftmoor names only (Rotbridge, Bogmoor, Nightspire), no OSRS names.

Big net and harpoon on the shore:

- "sharks off the south shore"
- "west spots are closer to the bank"
- "east end by the dock if west is full"
- "net gives cod and bass, harpoon is sharks only here"
- "no range in town, just bank them raw"
- "net filled with boots again lol"

Bank to furnace:

- "furnace is on the east edge"
- "bank's 30ish from the furnace"
- "no anvil here, bank the bars"
- "forgot coal lol"

The old mine:

- "old mine's west, hop the fence"
- "coal and the good ore are down the side stairs"
- "vamps on the path, turn retaliate off"
- "got bit on the way back lol"
- "smelt in town or just bank the ore"

Vampires on the mine path:

- "vamps by the fence respawn fast"
- "dust every kill"
- "bank's just east"

Brewing in the pub cellar:

- "vat's under the pub"
- "ale takes ages to brew"

Pyres up north:

- "bank for the pyres is rotbridge"
- "bogmoor pyres are a short run north"

## Notes for #335 and the owner

- **Original loop needed.** Rotbridge's own loops are high-level and members-only in the
  counterpart: the shore fishing pays from level 76, the furnace needs ore from a quest-locked
  mine 48 tiles out, the vampyres are level 61. A low or mid-level player has nothing here
  but rats. #335 should give Rotbridge an original loop of OSRS length (legs of about 20–35
  tiles, like the shore loop). Themes that fit a ruined refugee town on a shore, without
  copying anything: salvaging the ruins (rubble and planks to a workbench or the store), a
  mid-level fishing spot on the shore that feeds a smokehouse or range the town lacks, or a
  low-tier vein in the old mine's upper level (the counterpart's level 1 has clay, tin and
  copper) run to the bank.
- **Rotbridge's two real loops both need terrain outside its bounds** (the shore to the south,
  the mine to the west). Both are kingdom-level triage tickets, not the town agent's. If the
  owner keeps Rotbridge inland, the shore loop moves to #335's list.
- **Driftmoor today vs the counterpart** (`morytania/rotbridge.rs`): a fenced square with
  gates north, east and south, a cross of streets, the bank in the north-east quarter, a pub
  and a store. The counterpart has **one gate, in the north-west**, the bank in the **south**
  near the shore, the pub in the middle and the furnace on the east edge. The east gate and
  the road from Nightspire's south gate (`morytania.rs::roads`) have no counterpart (the
  counterpart's east side faces the slums, reached by boat); the owner decides whether that
  road stays. The road from the north (from Bogmoor over the creek) matches the
  counterpart's approach.
- **Sizing table corrections** (`README.md`, Rotbridge row):
  - Loops (first guess) "~1": closer to **2 own loops** (shore fishing to the bank; bank to
    furnace) plus **3 borrowed** (old mine to bank or furnace; vampyres on the mine path;
    the shade pyres of Bogmoor, banked here) and a brewing vat. Still "gets an original loop".
  - OSRS banks "1" is right: one booth with one banker plus a deposit box.
  - Built area: the counterpart is about 55 x 45 tiles plus the shore strip to the south
    (about 75 x 80 with the fishing spots and dock; estimate), against 49 x 64 now.
  - Agents (1) is right.
