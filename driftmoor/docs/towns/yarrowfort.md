# Yarrowfort (Yanille)

Loop sheet for #312. OSRS names appear here only; game content stays original.

Wiki paths are relative to the local copy (`../osrs-wiki-local/`). The copy has no map
coordinates, so positions marked "pin" come from the live wiki's map pin for that page
(`action=parse`, the map's `data-lon`/`data-lat`, which are OSRS x/y), fetched 2026-12-06. A
pin is the middle of the thing (a building's centre, the centre of a group of rocks or
monsters), not the tile a player stands on, so every leg measured from pins is an estimate:
OSRS steps (a diagonal counts as one tile), so a straight leg is the larger of dx and dy, plus
a few tiles for doors, gates and walls. "est." marks those. Only one leg has a wiki table
behind it (bank to anvil).

Pins used (x, y; plane 0 unless noted):

| Place | Pin | Page |
|---|---|---|
| Bank (3 bankers, deposit box) | 2613, 3093 | `pages/wiki/Yanille_bank.md` |
| Deposit box (in the bank) | 2611, 3090 | `pages/wiki/Bank_Deposit_Box.md` |
| Anvils (2, the smithy south of the bank) | 2614, 3081 | `pages/wiki/Anvil.md` |
| Wizards' Guild / Wizard Distentor | 2591, 3088 | `pages/wiki/Wizards'_Guild.md`, `pages/wiki/Wizard_Distentor.md` |
| Rune shop (Wizard Akutha, 1st floor of the guild) | 2591, 3088 (plane 1) | `pages/wiki/Magic_Guild_Store_(Runes_and_Staves).md` |
| Zombies (guild basement, Wizard Frumscone) | 2592, 9487 (underground) | `pages/wiki/Wizard_Frumscone.md`, `pages/wiki/Zombie.md` |
| Cookery shop (range, churn, sink) | 2567, 3099 | `pages/wiki/Frenita's_Cookery_Shop..md` |
| Dairy churn | 2571, 3103 | `pages/wiki/Dairy_churn.md` |
| Bert's hut (range, sink) | 2551, 3100 | `pages/wiki/Bert.md` |
| Sand pit | 2542, 3105 | `pages/wiki/Sand_pit.md` |
| House portal | 2545, 3099 | `pages/wiki/Portal_(Player-owned_house).md` |
| Hops patch | 2576, 3105 | `pages/wiki/Hops_patch.md` |
| Tool leprechaun | 2573, 3110 | `pages/wiki/Tool_Leprechaun.md` |
| Underwall tunnel (16 Agility) | 2575, 3109 | `pages/wiki/Underwall_tunnel_(Yanille).md` |
| Climbing rocks over the north wall (5 Agility) | 2561, 3108 | `pages/wiki/Climbing_rocks_(Yanille).md` |
| Guest house (Sithik Ints, 1st floor) | 2592, 3104 (plane 1) | `pages/wiki/Yanille.md` (Buildings) |
| Dragon Inn | 2553, 3080 | `pages/wiki/Dragon_Inn.md` |
| Hunter shop (Aleck) | 2567, 3082 | `pages/wiki/Aleck's_Hunter_Emporium..md` |
| West gate (Colonel Radick between the gates) | 2535, 3093 | `pages/wiki/Colonel_Radick.md` |
| South-west wall (grapple) | 2553, 3072 | `pages/wiki/Wall_(Yanille).md` |
| Watchtower, watchmen (1st floor) | 2546, 3116 (plane 1) | `pages/wiki/Watchman.md`, `pages/wiki/Watchtower.md` |
| Nightmare Zone (Dominic Onion) | 2605, 3115 | `pages/wiki/Nightmare_Zone.md` |
| Cows (3 west of Nightmare Zone, 1 beside it) | 2584, 3121 / 2604, 3116 | `pages/wiki/Cow.md` |
| Imps, north of town | 2608, 3127 | `pages/wiki/Imp.md` |
| Fight Arena mine | 2630, 3145 | `pages/wiki/Fight_Arena_mine.md` |
| Port Khazard deposit box | 2664, 3161 | `pages/wiki/Bank_Deposit_Box.md` |
| Willow trees (5, south of town) | 2609, 3062 | `pages/wiki/Willow_tree.md` |
| Ogres, west of town | 2505, 3109 | `pages/wiki/Ogre.md` |
| Ogre island (bones, jangerberries) | 2512, 3086 | `pages/wiki/Yanille.md` (Spawns) |
| Agility dungeon, north entrance | 2587, 3103 | `pages/wiki/Yanille_Agility_Dungeon.md` |
| Chaos druids (deep in the dungeon) | 2613, 9505 (underground) | `pages/wiki/Chaos_druid.md` |
| Crimson swifts / red chinchompas (Feldip) | 2600, 2911 / 2528, 2910 | `pages/wiki/Crimson_swift.md`, `pages/wiki/Carnivorous_chinchompa.md` |

Not pinned: the **north-east gate** (no page of its own). The wiki puts it "north of the
bank" with the oaks "right outside" it and Nightmare Zone "just outside the eastern entrance"
(`pages/wiki/Oak_tree.md`, `pages/wiki/Yanille.md`). This sheet takes it as about 12 tiles
from the bank (est.); the town agent should check it on the live wiki map, since four legs
below go through it.

## Counterpart street plan

A long walled rectangle, about 88 by 37 tiles inside the walls (west gate at x 2535, the
bank at the east end near x 2613-2620; north wall at y 3108-3109 from the tunnel and climbing
rocks pins, south wall at y 3072 from the grapple wall pin). Tall stone walls run all the way
round with soldiers on top; there is no river through town and no open edge. Two ways in: the
**west gate**, a double gatehouse facing the ogre lands (Colonel Radick stands between the
gates), and the **north-east gate** by the bank, which opens onto the road north to the Fight
Arena mine, Port Khazard and Ardougne, with Nightmare Zone, a few oaks and cows just outside.
One main street runs east-west from the west gate to the bank; the town hangs off it. East
end: the bank, the anvil smithy just south of it and the dungeon-door house west of the
smithy. East centre: the Wizards' Guild, the biggest building, on the south side of the
street. North side, against the north wall: the guest house, the hops patch with its tool
leprechaun, the cookery shop with its churn, Bert's hut and sand pit, and the house portal
in the north-west corner. South-west: the Dragon Inn and the hunter shop. A small pond sits in
the middle of town. Outside: the Watchtower beyond the north-west wall, ogres and the ogre
island west of the west gate, willows to the south, the coast and the spider islands to the
east.
Refs: `pages/wiki/Yanille.md` (intro, Buildings, Skill training areas, Other),
`pages/wiki/Yanille_bank.md`, `pages/wiki/Wizards'_Guild.md`,
`pages/wiki/Yanille_Agility_Dungeon.md` (Entrances), `pages/wiki/Watchman.md`.

## Loops

### Smithing: bank to anvils

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths, 3 bankers) | `pages/wiki/Yanille_bank.md` |
| B | anvil (2, in the smithy south of the bank) | `pages/wiki/Anvil.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 16 | wiki table (`Anvil.md`, Locations: "Yanille 16 (4.8 seconds)"); pins agree (dx 1, dy 12, plus the doors) |

Notes: there is no furnace in town, so bars come from elsewhere and players bank-stand the
anvil loop (smithing runite limbs here is an elite Ardougne Diary task). One of the shortest
anvil loops in the game.

### Mining: Fight Arena mine to the bank (or drop, or the Port Khazard deposit box)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: Fight Arena mine (clay 4, copper 2, tin 7, iron 9, coal 1, mithril 2) | `pages/wiki/Fight_Arena_mine.md` |
| B | bank (booths) | `pages/wiki/Yanille_bank.md` |
| C | bank deposit box at Port Khazard (the other choice) | `pages/wiki/Bank_Deposit_Box.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~50 | est. from pins: mine to the north-east gate (dx 22, dy 37) = 37, plus ~12 gate to bank |
| A to C | ~36 | est. from pins: dx 34, dy 16, plus a few tiles round the fences |

Notes: the wiki calls it "close to the nearby Yanille bank" and "a good source for iron ore".
The player picks Yarrowfort's bank, Khazmouth's deposit box (Khazmouth's sheet) or power
mining and dropping. Iron is the reason to come.

### Mining (essence for Runebinding): bank to the guild's teleporting wizard

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Yanille_bank.md` |
| B | Wizard Distentor (teleports to the essence mine; ground floor of the guild, 66 Magic to enter) | `pages/wiki/Wizard_Distentor.md` |
| C | resource node: essence rock (rune essence, pure essence at 30 Mining) | `pages/wiki/Rune_essence_mine.md` |
| D | portal beside the rock, back to Distentor | `pages/wiki/Rune_essence_mine.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~25 | est. from pins: dx 22, dy 5, plus the guild's door |
| B to C | ~10 | est.: the teleport drops you near the middle of the mine; the four outcrops sit round it (wiki text, Features) |
| C to D | 1-2 | wiki text: "portals ... located next to each essence rock" |
| D to A | ~25 | the portal sets you back by Distentor; same leg as A to B |

Notes: members, needs Rune Mysteries and 66 Magic. The wiki calls it the closest essence
teleporter to a bank, ahead of Varrock's (Ashford's). Mining XP, the essence feeds
Runebinding elsewhere.

### Crafting supply: sand pit to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Yanille_bank.md` |
| B | station: sand pit (fills every empty bucket in one go) | `pages/wiki/Sand_pit.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~73 | est. from pins: dx 71, dy 12, along the main street |

Notes: buckets of sand for molten glass; there is no furnace here, so the sand goes to a bank
and is smelted elsewhere. The wiki calls this pit "a good alternative" to the quest-locked
ones. After The Hand in the Sand, Bert also sends 84 buckets a day to the bank (not a loop).

### Cooking: bank to a range

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Yanille_bank.md` |
| B | station: range in the cookery shop (also a sink and a churn) | `pages/wiki/Frenita's_Cookery_Shop..md`, `pages/wiki/Range.md` |
| C | station: range in Bert's hut (also a sink) | `pages/wiki/Bert.md`, `pages/wiki/Yanille.md` (Buildings) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~48 | est. from pins: dx 46, dy 6, plus the shop door |
| A to C | ~64 | est. from pins: dx 62, dy 7, plus the hut door |

Notes: not on the wiki's list of short range-to-bank loops (`Range.md`), which fits: it is a
long walk for a cooking loop, so most players cook elsewhere. The shop sells cooking supplies,
and its sink and Bert's give water for dough and the like.

### Cooking: cows to the churn

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster: cows north of the wall (milk with a bucket) | `pages/wiki/Cow.md`, `pages/wiki/Dairy_cow.md` |
| B | shortcut: underwall tunnel (16 Agility) | `pages/wiki/Underwall_tunnel_(Yanille).md` |
| C | station: dairy churn (butter, cream, cheese) | `pages/wiki/Dairy_churn.md` |
| D | bank (booths) | `pages/wiki/Yanille_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~12 | est. from pins: dx 9, dy 12 |
| B to C | ~8 | est. from pins: dx 4, dy 6, plus the shop door |
| A to C (no tunnel, over the climbing rocks, 5 Agility) | ~33 | est. from pins: cows to rocks 23, rocks to churn 10 |
| A to C (no Agility, by the north-east gate) | ~65 | est. from pins: cows to gate ~26, gate to churn ~39 |
| C to D | ~44 | est. from pins: dx 42, dy 10 |

Notes: a small Cooking loop (churning gives Cooking XP). The cows count from the Cow page's
"West of Nightmare Zone" (3) and "Nightmare Zone" (1) rows.

### Farming: bank to the hops patch

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Yanille_bank.md` |
| B | farming patch: hops patch (gardener Selena) | `pages/wiki/Hops_patch.md`, `pages/wiki/Selena.md` |
| C | tool leprechaun (stores tools, notes produce) | `pages/wiki/Tool_Leprechaun.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~39 | est. from pins: dx 37, dy 12 |
| B to C | ~5 | pins (dx 3, dy 5) |
| house portal to B | ~31 | est. from pins: dx 31, dy 6 (players teleport in) |

Notes: a farm run stop more than a loop: plant, pay or protect, leave, come back. The wiki
lists the house portal, Nightmare Zone and fairy ring CIQ as the ways in.

### Woodcutting: oaks by the north-east gate to the bank (willows to the south)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: oak trees (and normal trees) just outside the north-east gate | `pages/wiki/Oak_tree.md`, `pages/wiki/Yanille.md` (Skill training areas) |
| B | bank (booths) | `pages/wiki/Yanille_bank.md` |
| C | resource node: 5 willow trees south of town | `pages/wiki/Willow_tree.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~18 | guess: the oak page puts "several trees ... north of the bank, right outside of the north-eastern city gate"; no pin |
| C to B | ~55 | guess from pins: no south gate, so out the north-east gate and round the south-east corner of the wall (willows dx 4, dy 31 from the bank) |

Notes: the oak page lists this among the oak spots near a bank. The willows are a side
option; the wall makes them a long walk.

### Thieving: watchmen in the Watchtower (and men in the guest house)

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Yanille_bank.md` |
| B | shortcut: underwall tunnel (16 Agility), or climbing rocks (5 Agility) | `pages/wiki/Underwall_tunnel_(Yanille).md` |
| C | monster (pickpocket): watchmen, 1st floor of the Watchtower, up the trellis (18 Agility) | `pages/wiki/Watchman.md` |
| D | monster (pickpocket): 2 men in the guest house | `pages/wiki/Man.md`, `pages/wiki/Yanille.md` (Monsters) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~38 | est. from pins: dx 38, dy 16 |
| B to C | ~29 | est. from pins: to the trellis on the tower's north side (dx 29, dy ~11), then climb |
| A to C (no tunnel, by the north-east gate) | ~74 | est. from pins: ~12 to the gate, ~62 along the outside of the north wall |
| A to D | ~23 | est. from pins: dx 21, dy 11, plus the door |

Notes: 65 Thieving. Every pickpocket gives 60 coins and a bread, so players bring a little
food and stay; the bank leg is walked once a trip, not once an inventory (`Watchman.md`).
The men are the low-level version.

### Herblore source: chaos druids in the agility dungeon

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Yanille_bank.md` |
| B | dungeon entrance: the house west of the smithy, basement door (lockpick, 82 Thieving) | `pages/wiki/Yanille_Agility_Dungeon.md` |
| B2 | dungeon entrance: the web-blocked house north of the wall (57 Agility to reach the druids) | `pages/wiki/Yanille_Agility_Dungeon.md` |
| C | monster drop: chaos druids (herbs), 11 of them | `pages/wiki/Chaos_druid.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~16 | guess: the house is next to the smithy, so about the bank-to-anvil leg |
| B to C | ~26 | est. from underground pins: basement below the house (~2603, 9481) to the druids (dx 10, dy 24), past the locked door |
| A to B2 to C | ~60+ | guess: north entrance ~26 from the bank (pin), then the agility obstacles |

Notes: the dungeon's druids are a classic herb farm; with the 82 Thieving door the bank is
close. Giant bats, skeletons and poison spiders live in the same dungeon. The herbs are
cleaned and made into potions back at the bank (no herb shop or vial shop here; 2 vials spawn
on top of the guild).

### Prayer and Slayer: ogres west of the gate

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: ogres (big bones), 14 west of town; 6 bone spawns on the ogre island | `pages/wiki/Ogre.md`, `pages/wiki/Big_bones.md` |
| B | west gate | `pages/wiki/Colonel_Radick.md` |
| C | bank (booths) | `pages/wiki/Yanille_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~30 | est. from pins: dx 30, dy 16 |
| ogre island to B | ~23 | est. from pins: dx 23, dy 7 |
| B to C | ~78 | est. from pins: the length of the main street (dx 78) |

Notes: the wiki's best ogre Slayer spot ("directly west of Yanille"), with safespots behind
the stone walls. The bank is the length of the town away, so most bury the big bones on the
spot. Ranged and Magic train here too.

### Magic and Ranged: the guild rune shop to the basement zombies

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (booths) | `pages/wiki/Yanille_bank.md` |
| B | shop: runes, guild 1st floor (after The Hand in the Sand) | `pages/wiki/Magic_Guild_Store_(Runes_and_Staves).md` |
| C | monster: zombies in the guild basement (summoned, safespottable) | `pages/wiki/Wizard_Frumscone.md`, `pages/wiki/Zombie.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~25 + stairs | est. from pins: the guild leg as above, then one floor up |
| B to C | ~10 + stairs | guess: down two floors inside the guild |

Notes: 66 Magic to enter. A combat loop more than a skilling one, but it is the town's
Magic identity. Driftmoor's Yarrowfort already has a rune shop.

### Construction: house portal to the bank

| Point | Station or source | Wiki page |
|---|---|---|
| A | house portal (Yanille house location, 50 Construction, 25,000 coins to move here) | `pages/wiki/Portal_(Player-owned_house).md` |
| B | bank (booths) | `pages/wiki/Yanille_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~70 | est. from pins: dx 68, dy 6 |

Notes: the wiki says the location "is popular due to its closeness to the bank", which holds
next to the other house spots, not in absolute terms. Driftmoor's Construction is building
plots, not a house, so this loop only applies if a plot yard goes by the portal's spot (see
Loop gaps).

### Hunter: hunter shop to the Feldip hunting grounds

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: hunter supplies (Aleck; Leon's crossbow) | `pages/wiki/Aleck's_Hunter_Emporium..md` |
| B | west gate | `pages/wiki/Colonel_Radick.md` |
| C | resource node: crimson swifts, red chinchompas (Feldip Hunter area) | `pages/wiki/Feldip_Hunter_area.md`, `pages/wiki/Crimson_swift.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | ~32 | est. from pins: dx 32, dy 11 |
| B to C | ~185-200 | est. from pins: dy 182 to either spot, round Gu'Tanoth's hills |

Notes: the wiki says Yanille is "conveniently located just north of Feldip Hills". The
grounds are far outside the town (players use fairy ring AKS or the gnome glider), so this
is a shop source, not a town loop. Driftmoor's ogre hills (2550, 2950) cover the grounds; it
is listed here so #335 sees it.

### Not loops, listed so nobody looks for them

- **Nightmare Zone** (`pages/wiki/Nightmare_Zone.md`): combat minigame outside the north-east
  gate. No skilling loop.
- **Agility**: the dungeon obstacles, the underwall tunnel and the climbing rocks are
  shortcuts, not a course.
- **Imps** north-east of town, **jungle spiders** on the islands to the east, **unicorns** and
  **dwarves** south of the wall: combat and drops with no loop through the town.
- **Fishing**: none. Yanille has no fishing spot.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `combat.rs` NpcKind,
`creatures.rs`, `types.rs` ItemId and Skill, `essence_mine.rs`, `shortcuts.rs`,
`rules/water.rs`, `rules/farming.rs`, `rules/construction.rs`, `rules/hunter.rs`).
Driftmoor already has: bank booths, anvils, cooking ranges, oak and willow trees, copper,
tin, iron and coal rocks, cows (as NPCs), ogres (big bones), wild druids (herb drops, already
in Yarrowfort's dungeon), zombies, giant bats, skeletons, imps, unicorns, the essence cavern
with one teleporting magus, wells and fountains for water, herb patches, building plots for
Construction, box-trap Hunter, climb/ledge/squeeze shortcuts, and a rune shop in town.

- **A second essence teleporter**: `essence_mine.rs` has one magus (Millbrook) and its portal
  always returns there (`RETURN`). The guild loop needs a teleporting mage in Yarrowfort's
  guild and a portal that sends you back to whoever sent you (the OSRS rule).
- **Level-gated guild door** (66 Magic): no door checks a skill level. Needed for the essence
  and zombie loops to keep the guild's entry rule.
- **Clay rock** and a **mithril-tier rock** (in Driftmoor's own metal names): only copper,
  tin, iron and coal exist. Needed for the full Fight Arena mine; the iron loop works without
  them.
- **Bank deposit box**: none exists. The bank has one; the Port Khazard choice on the mining
  loop is one (Khazmouth's sheet).
- **Sand pit** and **bucket of sand**: neither exists. Needed for the sand loop (and the glass
  half of Crafting elsewhere).
- **Milking a cow** with a bucket: milk is only a shop item; cows can't be milked. Needed for
  the churn loop.
- **Dairy churn** with butter, cream and cheese: none. Needed for the churn loop.
- **Hops patch**, hop seeds and hops: only herb patches exist. Needed for the farming loop.
- **Tool leprechaun** (store tools, note produce): none. Needed at the hops patch; shared with
  every patch in the game.
- **Pickpocketing**: Thieving is the silk stall only. Needed for the watchmen and men loop,
  with a watchman-like NPC that pays coins and bread.
- **Trellis climb** (18 Agility) to an upper floor, and an **underwall tunnel** shortcut kind
  (crawl under a town wall): the shortcut kinds are climb, ledge and squeeze. The climb kind
  may stand in for the climbing rocks; the tunnel and trellis are one-off town mechanics.
- **Lockpicked door** (82 Thieving, lockpick in the inventory) and a **web you slash** with a
  knife or blade: neither exists. Needed for the two dungeon entrances; the town agent can add
  them as one-offs, or keep today's plain ladder.
- **Sink**: Driftmoor has wells and fountains; a sink is just a water source indoors. Minor; a
  well in the yard can stand in.
- **Feldip hunting** (crimson swifts with bird snares, red chinchompas, weasels): only
  sparkhoppers in box traps exist. Not a town gap; for the ogre hills and #335.
- **House portal**: Driftmoor has no player house. The owner decides whether Construction gets a
  plot yard here (an original loop for #335) or nothing.

## Bot chatter

Lines bots say near the loop, in the voice of `driftmoor/docs/bot-chatter.md`. In-game names
only (Yarrowfort, Khazmouth, the guild, wild druids, sagewort, the ogre hills), never the OSRS
ones.

**Anvils (bank to smithy)**
- "anvils right behind the bank"
- "bars from where tho, no furnace here"
- "forgot my hammer lol"
- "two anvils, one's free"

**Iron (north mine)**
- "mine's up the road past the gate"
- "khazmouth box is closer tbh"
- "just drop the clay"
- "someone took my iron again"

**Essence (bank to the guild mage)**
- "guild mage sends you to the ess mine"
- "need the magic level to get in the guild"
- "portal puts you back next to him"
- "closest ess run there is"
- "went in with no pickaxe lol"

**Sand (bank to the sand pit)**
- "sand pit's all the way west"
- "it fills every bucket at once"
- "no furnace here, bank it"
- "long walk for sand tbh"

**Cooking (bank to a range)**
- "range in the cook shop"
- "cook shop range is closer than the hut one"
- "burnt the lot lol"

**Churn (cows to the cook shop)**
- "cows just over the north wall"
- "tunnel under the wall needs 16 agility"
- "churn's in the cook shop"
- "anyone got a bucket"

**Hops patch**
- "hops patch by the north wall"
- "leprechaun will note them for you"
- "pay the gardener, saves a dead patch"

**Oaks**
- "oaks right out the north gate"
- "bank's like 20 steps from the oaks"
- "willows are south but you have to go round the wall"

**Watchmen (the tower)**
- "watchmen up in the tower outside the wall"
- "climb the side, needs 18 agility"
- "bread drops, just eat that"
- "got stunned twice in a row lol"
- "65 thieving for them"

**Wild druids (dungeon)**
- "druids drop herbs"
- "south door needs a lockpick"
- "web at the north entrance, bring a knife"
- "got 3 sagewort in a row"
- "lockpick broke lol"

**Ogres (west gate)**
- "ogres just past the west gate"
- "bury the big bones, bank's miles"
- "stand behind the wall, they cant reach"
- "ogre hit me through the gap lol"

**Zombies (guild basement)**
- "zombies under the guild"
- "runes upstairs in the guild"
- "safespot by the pillar"

**Hunter (shop to the ogre hills)**
- "hunter shop by the inn"
- "traps down in the ogre hills"
- "long walk south, teleport if you can"

## Sizing table notes (for the owner)

- **Loops**: the sizing table says ~2. The counterpart has about 13: anvils, the iron mine,
  essence, sand, cooking at a range, the churn, hops, oaks (and willows), watchmen, wild
  druids, ogres, the guild zombies, and the house portal, plus the hunter shop as a source for
  the ogre hills. Nearly all are bank-and-one-station shapes, so one agent is still right,
  but the town is busier than "~2" suggests.
- **Banks**: 1 in both; correct. The OSRS bank has a deposit box too.
- **Bank position**: Driftmoor puts the bank in the north-west of the walled town and the
  guild in the north-east. In OSRS the bank is at the **east** end beside the north-east gate,
  with the anvil smithy south of it and the guild in the east centre. Most loops measure from
  the bank, so the rebuild should move it east.
- **Gates**: OSRS has two gates (west, north-east). Driftmoor's wall has three (north, west,
  east) plus a sea gate.
- **Driftmoor extras**: a river through the town edge into the bay, a sea gate and a net
  fishing pier. Yanille has no river through it and no fishing. The owner decides whether the
  pier stays (it could be an original loop for #335) or goes.
- **Footprint**: inside its walls Yanille is about 88 by 37 tiles (from the pins above); with
  the Watchtower, the mine and the ogre field it reaches about 130 by 85. Today's built area
  (45 x 36) has the right depth but about half the width, so the rebuild roughly doubles the
  town east-west (ADR 3). The Castle of War sits about 160 tiles west at its atlas point, so
  that should fit; if it doesn't, it's a kingdom-level ticket.
- **Districts**: none; Yarrowfort is one agent.
