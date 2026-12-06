# Nightspire (Darkmeyer)

Loop sheet for #327. OSRS names appear here only; game content stays original.

The counterpart is Darkmeyer, with medium confidence (README counterpart table): the walled
vampyre city has the bank and the walls, and the Meiyerditch slums fill the ground south of
it. This sheet covers Darkmeyer's loops, the Hallowed Sepulchre under it, and the one
Meiyerditch loop that players run (the Vyrewatch near Ver Sinhaza). Burgh de Rott, west of the
slums, is Rotbridge's sheet (#326).

Wiki paths are relative to the local copy (`../osrs-wiki-local/`). The copy has no map
coordinates, so positions marked "pin" come from the live wiki's map pin for that page
(`action=parse`, the map's `data-lon`/`data-lat`, which are OSRS x/y), fetched 2026-12-06. A
pin is the centre of the thing (a building's middle, one spawn of a group), not the tile a
player stands on. OSRS steps: a diagonal counts as one tile, so a straight leg is the larger
of dx and dy. Darkmeyer is split into three walled tiers joined by a few gates, so a walk
here is much longer than the straight line: the wiki's own numbers for the furnace and anvil
are 2.6 to 2.7 times their straight pin distance. Legs from pins are marked as estimates
and say whether they cross a tier wall.

Pins used (x, y):

| Place | Pin | Page |
|---|---|---|
| City (map label) | 3597, 3360 | `pages/wiki/Darkmeyer.md` |
| Bank (4 bankers, deposit box; upper tier) | 3605, 3368 | `pages/wiki/Darkmeyer_bank.md` |
| Statue in the chancel, south of the bank | 3604, 3356 (chancel 3605, 3356) | `pages/wiki/Statue_(Darkmeyer).md`, `pages/wiki/Darkmeyer_chancel.md` |
| Arboretum / blisterwood tree | 3626, 3362 / 3633, 3361 | `pages/wiki/Arboretum_(location).md`, `pages/wiki/Blisterwood_tree.md` |
| Corpse cart (upper tier) | 3620, 3364 | `pages/wiki/Corpse_cart.md` |
| Vyrewatch Sentinels (one of 19 spawns) | 3620, 3358 | `pages/wiki/Vyrewatch_Sentinel.md` |
| Vyrewatch, Darkmeyer (one of 8 spawns) | 3635, 3368 | `pages/wiki/Vyrewatch.md` |
| Seamstress (middle tier) | 3601, 3379 | `pages/wiki/Darkmeyer_Seamstress.md` |
| Meat shop (middle tier) | 3620, 3387 | `pages/wiki/Darkmeyer_Meat_Shop.md` |
| The Crypt (pub, middle tier) | 3600, 3392 | `pages/wiki/The_Crypt.md` |
| Hallowed Sepulchre entrance (north-east) | 3654, 3387 | `pages/wiki/Hallowed_Sepulchre.md` |
| Sepulchre lobby bank chests (2, underground) | 2400, 5987 | `pages/wiki/Bank_chest.md` (Locations) |
| Vallessia von Pitt's house (vyre to pickpocket) | 3664, 3379 | `pages/wiki/Vallessia_von_Pitt.md` |
| Lantern shop (lower tier) | 3645, 3359 | `pages/wiki/Darkmeyer_Lantern_Shop.md` |
| Potter's wheels (2) / pottery oven | 3647, 3371 / 3646, 3368 | `pages/wiki/Potter's_Wheel.md`, `pages/wiki/Pottery_Oven.md` |
| Anvil (lower tier) | 3665, 3364 | `pages/wiki/Anvil.md` |
| General store (lower tier) | 3641, 3336 | `pages/wiki/Darkmeyer_General_Store.md` |
| Furnace (lower tier) | 3657, 3336 | `pages/wiki/Furnace.md` |
| Daeyalt essence mine stairs / the mine itself | 3632, 3342 / 3680, 9757 | `pages/wiki/Daeyalt_essence_mine.md` |
| Cracked wall (south wall, from the slums) | 3627, 3332 | `pages/wiki/Cracked_wall.md` |
| East wall climb (63 Agility, from Slepe) | 3670, 3375 | `pages/wiki/Wall_(Darkmeyer).md`, `pages/wiki/Shortcuts.md` |
| Medallion teleport arrival | 3592, 3339 | `pages/wiki/Drakan's_medallion.md` |
| Castle Drakan (west, outside the tiers) | 3560, 3360 | `pages/wiki/Castle_Drakan.md` |
| Vyrewatch, Meiyerditch ground floor (one of 20) | 3615, 3257 | `pages/wiki/Vyrewatch.md` |
| Ver Sinhaza bank (south-east of the slums) | 3651, 3206 | `pages/wiki/Ver_Sinhaza_bank.md` |

The three Darkmeyer ranges (`Range.md`, versions Darkmeyer 1 to 3) have no map on the wiki,
so their positions are unknown.

## Counterpart street plan

A walled city, "comparable to cities such as Falador in terms of size" (`Darkmeyer.md`,
Features), built of grey gothic stone in three walled tiers. From the pins the city runs
about 3592 to 3670 east-west and 3332 to 3392 north-south (about 80 by 60 tiles inside the
walls), with Castle Drakan on its own to the west at 3560, its large gates opening from the
upper tier. The **upper tier** is the core on the west and centre: the bank to the north,
the chancel with the prayer statue just south of it, the walled Arboretum (sealed glasshouse
round the blisterwood tree) east of the bank, nobles' houses, a corpse cart. The **middle
tier** wraps round it on the north: seamstress, meat shop, the pub, the auction house, with
corpse carts in the streets and vyres to pickpocket. The **lower tier** is the outer band on
the east and south: the lantern shop, the pottery wheels and oven "by the entrance to the
middle tier", the anvil on the east side, the general store and the furnace in the
south-east, and the essence mine stairs north-west of the general store. The Sepulchre
entrance sits in the north-east. Tiers connect only through guarded gates, which is why the
bank-to-furnace walk is 140 tiles for a 52-tile straight line.

There is no open road gate for players. They come in through a crack in the south wall from
the Meiyerditch slums (just north of the Meiyerditch mine exit), over the east wall by a
63-Agility rope climb (from the Slepe side), or by teleport: the medallion lands at the
south-west and "you run north to the bank area"; Sepulchre shards land in its lobby. Edges are
walls on every side. South of the wall the Meiyerditch slums are a maze of ruined houses with
broken floors and planks, with Ver Sinhaza (bank, Theatre of Blood) at their south-east.
Refs: `pages/wiki/Darkmeyer.md` (Transportation, Features: Lower/Middle/Upper tier),
`pages/wiki/Meiyerditch.md`, `pages/wiki/Daeyalt_essence_mine.md` (Transportation),
`pages/update/Darkmeyer.md`.

Every Darkmeyer loop is members-only and needs the quest Sins of the Father; before The Blood
Moon Rises the player also has to wear vyre noble clothing to bank or use the stations safely
(`Darkmeyer_bank.md`, `Furnace.md` and `Anvil.md` Locations notes). That disguise is a quest
mechanic; Driftmoor can drop it (see loop gaps).

## Loops

### Thieving: pickpocketing vyres to the Sepulchre bank chest

| Point | Station or source | Wiki page |
|---|---|---|
| A | NPC source: Vallessia von Pitt (a vyre, pickpocket at 82 Thieving) in her house south-east of the Sepulchre | `pages/wiki/Vallessia_von_Pitt.md`, `pages/wiki/Money_making_guide/Pickpocketing_vyres.md` |
| B | bank: bank chest in the Sepulchre lobby, down the entrance stairs | `pages/wiki/Bank_chest.md`, `pages/wiki/List_of_banks.md` |
| B2 | bank: Darkmeyer bank (for vyres elsewhere in the middle tier) | `pages/wiki/Darkmeyer_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 12, plus the entrance stairs (estimate) | pins: house 3664,3379 to the Sepulchre entrance 3654,3387 is 10 straight; plus her house door; the lobby chest is under the entrance (lobby in its own underground area, so no surface tiles to add) |
| B to A | about 12, plus the stairs (estimate) | same |
| A to B2 | about 60 or more (guess) | pins: 59 straight west, crossing from the middle tier into the upper tier; no wiki number |

Notes: 82 Thieving. Loot is coins, uncut gems, death and blood runes, blood pints, cooked
mystery meat and a 1/5000 blood shard (`Pickpocketing_vyres.md`). The guide picks her because
she can be trapped in her house, a jug of wine spawns on her table, and the bank chest is
close. Players bank for food (wine) and dodgy necklaces. Other vyres (30 named ones,
`Darkmeyer.md` navbox) walk the middle tier; any of them works with a longer bank walk.

### Agility (with Thieving, Prayer, Magic, Construction): the Hallowed Sepulchre

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: 2 bank chests in the lobby | `pages/wiki/Bank_chest.md`, `pages/wiki/Hallowed_Sepulchre.md` |
| B | station: stairs down to floor 1 (52 Agility), then floors 2 to 5 (62, 72, 77, 87) | `pages/wiki/Hallowed_Sepulchre.md` |
| C | station: coffins on each floor (66 Thieving; obstacles need Magic, Prayer, Construction) and the grand coffin at the end of floor 5 | `pages/wiki/Hallowed_Sepulchre.md` (Looting coffins) |
| D | shop: the Mysterious Hallowed Goods reward shop (marks for shards, tokens, tools) | `pages/wiki/Hallowed_Sepulchre.md` (Rewards) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | a few (guess) | no wiki number; the chests are in the lobby the shard teleports into, by the stairs |
| B through the floors to the end | timed, not walked as a leg | wiki text: 2 minutes for floor 1, plus 2 minutes per floor below; the floors are their own course, not a walk between two points |
| end of run to A | 0 (plus the lobby walk) | wiki text: the player returns "to the Hallowed Sepulchre lobby via a magical obelisk" (Agility pet section) |
| surface: bank to the entrance | about 50 or more (estimate) | pins: bank 3605,3368 to entrance 3654,3387 is 49 straight, upper tier to the north-east; only needed when arriving by the medallion |

Notes: an Agility minigame, the main reason players come to the city. Each floor is a timed
run past traps (wizard statues' fire, knight statues' thrown swords, crossbowman statues'
bolts, priest statues' lightning, strange teleport tiles; `Hallowed_Sepulchre.md`, Traps); coffins
are optional and are the only source of hallowed marks. Some coffins are blocked by a holy
barrier opened by burning two vampyre dust at a Saradomin brazier (200 Prayer XP), which
ties this loop to the Sentinel drops below. XP is 575 (floor 1) up to 11,700 (floors 1 to 5)
a run, 30k to 98.5k Agility XP an hour (`Hallowed_Sepulchre.md`, Experience table). Players
bank at the lobby chests between runs for food and antipoison (failing a coffin poisons).
This is a dangerous activity with a deathbank.

### Combat, Slayer and Prayer: Vyrewatch Sentinels in the upper tier

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, 4 bankers, deposit box) | `pages/wiki/Darkmeyer_bank.md` |
| B | monster drop: Vyrewatch Sentinels (level 151, 19 spawns) and Vyrewatch (level 105, 8 spawns) in the upper and middle tiers | `pages/wiki/Vyrewatch_Sentinel.md`, `pages/wiki/Vyrewatch.md` |
| C | station: the vampyric statue in the chancel south of the bank (restores all Prayer for 1 to 3 Hitpoints) | `pages/wiki/Statue_(Darkmeyer).md`, `pages/wiki/Darkmeyer_chancel.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 15 to 20 (estimate) | pins: bank 3605,3368 to the Sentinel spawn 3620,3358 is 15 straight, same tier; Sentinels roam the streets, so the leg varies |
| B to C | about 16 (estimate) | pins: Sentinel 3620,3358 to statue 3604,3356 is 16 straight, plus the chancel door |
| C to A | about 14 (estimate) | pins: statue 3604,3356 to bank 3605,3368 is 12 straight; wiki text: the statue is "in a building just south of the bank" |

Notes: Slayer 38 for Sentinels (vampyre tasks), max hit 17, aggressive, respawn 25 ticks.
They can only be harmed with the Ivandis or blisterwood flail (`Vyrewatch_Sentinel.md`,
Changes 12 April 2023). Every kill drops vampyre dust; rare blood shard (1/1,500), plus the
herb, uncommon seed and rare drop tables. The strategy page's loop: arrive by medallion, run north to the
bank, fight with Protect from Melee, and pray at the statue when prayer runs low instead of
using potions (`Vyrewatch_Sentinel/Strategies.md`). Dust goes to the bank or straight to the
Sepulchre braziers.

### Mining (feeds Runecraft): the essence mine under the lower tier

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Darkmeyer_bank.md` |
| B | stairs down, north-west of the general store | `pages/wiki/Daeyalt_essence_mine.md` |
| C | resource node: 3 daeyalt essence rocks; only one is active at a time and the active one moves about every 60 seconds | `pages/wiki/Daeyalt_essence_mine.md`, `pages/wiki/Daeyalt_Essence_(rock).md` |
| D | NPC: Noranna Tytanin on the east side of the mine, swaps shards for essence and sends the essence to the bank | `pages/wiki/Daeyalt_essence_mine.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 165 (estimate) | wiki text: from the medallion arrival "running clockwise through the city ... takes ~60 seconds" (about 100 ticks, about 200 tiles running); the bank is about 30 tiles into that route ("run north to the bank area"), and the furnace walk from the bank is 140 (`Furnace.md`) with the stairs about 25 tiles west of the furnace (pins 3632,3342 and 3657,3336). Straight line is only 27: the stairs are in the lower tier, the bank in the upper |
| C to C (rock to rock) | under 10 (guess) | no wiki number or rock pins; the page says players "run between them" |
| C to D | a few (guess) | wiki text only: Noranna is "on the eastern side of the mine" |
| D to A | 0 | wiki text: the essence "will be sent directly to the player's bank" |

Notes: 60 Mining. Shards are stackable, 2 to 3 a roll and 5 Mining XP; about 4,000 shards an
hour with a dragon pickaxe. Daeyalt essence gives 50% more Runecraft XP than pure essence at
any altar; there is no runecrafting altar in the city, so the runecrafting half of the loop is
elsewhere. Uncut gems also come up while mining. No inventory fills, so the loop is: get in,
mine, follow the active rock, exchange, leave. The players' fastest way in is not the bank at
all: Sepulchre shard or the slums' crack in the wall just south of the stairs (pins: 3627,3332
to 3632,3342 is about 10).

### Woodcutting (with Fletching, Firemaking): the blisterwood tree in the Arboretum

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: the blisterwood tree, inside the Arboretum | `pages/wiki/Blisterwood_tree.md`, `pages/wiki/Arboretum_(location).md` |
| B | bank (booths) | `pages/wiki/Darkmeyer_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 32 (estimate) | pins: tree 3633,3361 to bank 3605,3368 is 28 straight, both in the upper tier; plus the Arboretum door |
| B to A | about 32 (estimate) | same |

Notes: 62 Woodcutting, 76 XP a log, never depletes: each log has a 1/10 chance to stop the
player (a small spider jumps out) and they must click again. No bird nests, no Forestry
events. The wiki calls it "a low-intensity method of training Woodcutting". Logs are
untradeable: they are banked, burned (62 Firemaking, 96 XP) or fletched with a knife into
blisterwood stakes (70 Fletching, 5 a log; after The Blood Moon Rises), so many players
drop or fletch on the spot and never walk the legs.

### Smithing: bank to the furnace (smelting)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Darkmeyer_bank.md` |
| B | furnace, south-east lower tier | `pages/wiki/Furnace.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 140 | wiki table (`Furnace.md`, Locations: "Darkmeyer 140 (42 seconds)"); pins give 52 straight, so the tier gates nearly triple it |
| B to A | 140 | same |

Notes: members, the quest, vyre noble clothing "to use safely" before The Blood Moon Rises.
At 140 tiles it is one of the longest furnace-to-bank walks in the game; listed because it
exists, not because players use it (no ore source nearby). Crafting at the furnace (gold
jewellery, glass) has the same legs.

### Smithing: bank to the anvil

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Darkmeyer_bank.md` |
| B | anvil, lower tier | `pages/wiki/Anvil.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 134 | wiki table (`Anvil.md`, Locations: "Darkmeyer 134 (40.2 seconds)") |
| B to A | 134 | same |

Notes: the anvil table's note says "Western part of the city, quite far from bank", but the
live map pin is 3665,3364, on the city's east side (east of the bank by 60). The pin and the
lower-tier list in `Darkmeyer.md` agree, so the east side is used here; the note's "western"
looks wrong. Rarely used, like the furnace.

### Crafting: pottery at the lower tier wheels and oven

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths), soft clay withdrawn | `pages/wiki/Darkmeyer_bank.md` |
| B | station: 2 potter's wheels | `pages/wiki/Potter's_Wheel.md` |
| C | station: pottery oven | `pages/wiki/Pottery_Oven.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 115 (guess) | pins: bank 3605,3368 to wheels 3647,3371 is 42 straight across two tier walls; no wiki number. Guessed from the anvil's 134 (same tier, about 18 tiles further east along the same side) |
| B to C | 3 | pins: wheels 3647,3371 to oven 3646,3368 |
| C to A | about 115 (guess) | same as A to B |

Notes: the wiki places them "by the entrance to the middle tier", so a player in the middle
tier has a short walk; the bank side does not. There is no clay rock in the city: soft clay
comes from the bank. Listed for completeness; it is a station pair, not a reason to visit.

### Cooking: meat shop to a range

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: the meat shop (raw mystery meat, 1 coin, only sold here) | `pages/wiki/Darkmeyer_Meat_Shop.md`, `pages/wiki/Raw_mystery_meat.md` |
| B | station: one of the three Darkmeyer ranges | `pages/wiki/Range.md` (versions Darkmeyer 1 to 3) |
| C | bank (booths) | `pages/wiki/Darkmeyer_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | unknown | the ranges have no map on the wiki and no text gives their place |
| A to C | about 25 (estimate) | pins: shop 3620,3387 to bank 3605,3368 is 19 straight, middle tier to upper tier through a gate |

Notes: Cooking 1, 30 XP each, never noted as a training method on the wiki. Mystery meat is a
food ingredient of the city (and pickpocket loot). The loop is a guess at how a player would
use the shop; the build agent should place a range near the shop if this loop stays.

### Combat and Slayer: Vyrewatch in the slums to Ver Sinhaza bank (Meiyerditch district)

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: Vyrewatch (levels 110 to 125, 20 on the ground floor, more on the upper floors of the ruins) | `pages/wiki/Vyrewatch.md` |
| B | bank: Ver Sinhaza bank | `pages/wiki/Ver_Sinhaza_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 60 or more (guess) | pins: Vyrewatch 3615,3257 to bank 3651,3206 is 51 straight; the slums' routes run over broken floors and planks, so more |
| B to A | same | same |

Notes: the Meiyerditch Vyrewatch are a vampyre Slayer task spot, flail only, and drop vampyre
dust and the herb, seed and gem tables. They "take an interest" in passing players and demand
a blood tithe (`Vyrewatch.md`). Out of the city; listed because the counterpart table lets
this sheet take loops from the slums.

### Not loops

- **Prayer statue**: a support station for the Sentinel loop, not a loop on its own.
- **Meiyerditch mine** (13 daeyalt rocks, 20 Mining): players are sent there by the
  Vyrewatch for refusing a blood tithe and must mine 15 ore to leave. The ore can't be smithed
  or traded (only a pet recolour), so nobody runs it as a loop (`Meiyerditch_mine.md`).
- **Theatre of Blood** at Ver Sinhaza: a raid, not a skilling loop.
- **Corpse carts** (severed leg) and the pub's blood pints: quest and flavour items.
- **East wall climb** (63 Agility, two long ropes from the general store at 52,000 each) and
  the Sepulchre shard: transport into the city. The 86-Agility rocks by the castle's north
  wall lead only to a clue stash.
- **Castle Drakan**: quest content.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `types.rs` ItemId and
Skill, `creatures.rs`, `stalls.rs`, `shortcuts.rs`, `essence_mine.rs`,
`worldgen/regions/morytania/nightspire.rs`). Driftmoor already has: Thieving and Agility as
skills, bank booths, furnace (bronze, iron, steel), anvil, cooking range, an altar to pray at,
a "Vampire" creature (level 64, ordinary weapons hurt it, bones and the high drop table), a
knife and a stake item, an essence rock that never depletes in a cavern reached by teleport,
log-balance agility objects, three shortcut kinds, and Slayer with one master.

- **Pickpocketing NPCs**: none (only the silk stall can be stolen from). Needed for the vyre
  loop, plus a stun on failure and a coin and gem loot table. Shared with Fenwick, Ashford,
  Ardenmoor and Whitehold's sheets; built once.
- **Bank chest** (and a deposit box at the bank): no bank chest kind exists. Needed for the
  Sepulchre lobby. Shared with Millbrook, Khazmouth, Rimwick and others.
- **Timed agility course with floors** (the Sepulchre): timer per floor, moving obstacles
  that hit and push, coffins with skill checks, a mark currency, a reward shop, a lobby,
  floor gates by Agility level, a deathbank. The biggest gap here and probably its own ticket
  (#335 decides whether Nightspire gets it or an original loop instead).
- **Vyrewatch Sentinel-level vampires**: Driftmoor's vampire is level 64 with ordinary drops.
  The loop needs a level-151 aggressive roaming vampire, and the city's level-105 ones.
- **Weapon-gated damage** (only the flail or blisterwood weapons hurt vampyres): no such
  rule. Owner call; without it the loop is just a strong monster.
- **Vampyre dust**: no remains drop that isn't bones and isn't buried; and no brazier to burn
  it at (the Sepulchre barrier).
- **Vampires as a Slayer task**: not assigned today.
- **Uncut gems and a gem drop table**: none. Needed for pickpocket, Sentinel and essence-mine
  loot.
- **Prayer statue that costs Hitpoints**: the altar exists; a variant that restores all
  prayer for 1 to 3 Hitpoints (and can kill) does not.
- **Blisterwood-type tree**: a tree that never depletes but stops the player 1 time in 10,
  inside a locked building. Plus its logs (untradeable, burnable at 62), and fletching them
  into stakes with a knife (70 Fletching). The stake item exists but nothing makes it.
- **Shard essence mine**: three rocks with one active at a time that moves every ~60 s,
  stackable shards (Mining 60), an NPC that swaps shards for essence and sends it to the
  bank, and an essence type worth 50% more Runebinding XP. Today's essence rock never moves
  and fills the inventory. The bank-delivery swap is new.
- **Potter's wheel, pottery oven, clay and soft clay**: none. Shared with Rimwick, Ardenmoor,
  Yarrowfort and others.
- **Raw food bought from a shop** (raw mystery meat): no such item. OSRS sells it, but
  `CODING_STANDARDS.md` rejects "gathered resources from shops"; owner call whether a 1-coin
  meat shop counts. Low priority.
- **Tiered city walls with guarded gates**: a worldgen shape, not a mechanic, but every leg
  above depends on it (140 tiles for a 52-tile line). Today's Nightspire is one walled
  square with open roads in.
- **Rope-built wall climb**: a shortcut the player builds once with two long ropes, then
  climbs at 63 Agility. Driftmoor's shortcut kinds (climb, ledge, squeeze) are fixed; a
  "build it first" step is new.
- **Higher bars at the furnace and anvil** (mithril and up): only bronze, iron and steel.
  Low priority here, since no one smelts in this city.
- **Disguise-gated bank and shops** (vyre noble clothing before the later quest): no such
  check. Probably skip.

## Bot chatter

Lines bots say near the loop, in the voice of `driftmoor/docs/bot-chatter.md`. In-game names
only: Nightspire, the vampires, "the vaults" for the Sepulchre, "the old tree" for the
blisterwood, "dark essence" for daeyalt, "the slums" for Meiyerditch. Never the OSRS names.

**Pickpocketing vampires**
- "her house is right by the vaults chest"
- "shut the door so she cant wander"
- "stunned again"
- "first gem in ages"
- "wine on her table btw"
- "ran out of food at the chest lol"

**The vaults (agility)**
- "chest is right by the stairs"
- "skip the coffins on the first two floors tbh"
- "got poisoned on a coffin lol"
- "bring dust for the braziers"
- "timer ran out on floor 3"

**Vampire sentries**
- "need the flail for these"
- "statue south of the bank tops up prayer"
- "statue took my last hp lol"
- "bank's just north"
- "keep the dust, braziers in the vaults want it"

**Dark essence mine**
- "rock moved again"
- "its the one with the sparkles"
- "shards go straight to the bank"
- "stairs are past the general store"
- "came in through the crack in the wall, way faster"

**The old tree**
- "spider again"
- "tree never goes down, just click it again"
- "logs are untradeable btw"
- "fletching them into stakes"

**Furnace and anvil**
- "furnace is all the way round the bottom tier"
- "bank is miles from here tbh"
- "anvil's on the east side"

**Pottery**
- "wheels are by the middle tier gate"
- "oven's right next to them"

**Meat shop**
- "its 1 coin, dont ask what it is"
- "range is closer than the bank tbh"

**Slums vampires**
- "slums bank is down by the theatre"
- "watch the broken floors"
- "got grabbed for a tithe lol"

## Sizing table notes (for the owner)

- **Loops**: the sizing table says ~2. The counterpart has about 9 that start or end here:
  vyre pickpocketing, the Sepulchre, Sentinels with the statue, the essence mine, the
  blisterwood tree, furnace, anvil, pottery, mystery meat cooking, plus the slums'
  Vyrewatch to Ver Sinhaza. The headline four are pickpocketing, the Sepulchre, Sentinels and
  the essence mine.
- **Banks**: the table says 1 OSRS bank. Correct for booths (4 bankers, plus a deposit box).
  The Sepulchre lobby also has 2 bank chests (`List_of_banks.md` lists them as their own
  bank), and Ver Sinhaza bank is in the slums district south of the walls. If Nightspire gets
  a Sepulchre-style loop it needs the lobby chest.
- **Footprint**: pins span about 80 by 60 tiles inside the walls (3592 to 3670, 3332 to 3392),
  with the castle a further 30 tiles west. Today's built area is 48 x 44 inside a 50 x 45
  wall, so the town roughly doubles at OSRS scale (ADR 3). One agent is still workable;
  if the owner wants two, split by tier: **upper and middle** (bank, chancel, Arboretum,
  shops, the Sepulchre entrance, the castle gate) and **lower** (furnace, anvil, pottery,
  general store, essence mine stairs, the south crack and east wall).
- **Layout differences to settle**: Driftmoor's keep with its altar is in the city's east;
  the counterpart's castle is west, outside the tiers, and its altar (the statue) is in a
  chancel just south of the bank. Driftmoor has open road gates north, south and west; the
  counterpart has none (crack in the south wall, rope climb on the east wall, teleports).
  Town rule 1 wants roads to lead to a gate, so the owner decides whether Nightspire keeps
  road gates or gets a counterpart-style entry.
- **Driftmoor extras**: a weapons shop (scimitars, kiteshields, antipoison) and a blood rune
  spawn. The counterpart's shops are a general store (long ropes), a lantern shop, a meat
  shop, a seamstress and the pub; no weapons. Owner call.
