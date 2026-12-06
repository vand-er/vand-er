# Thornhold (Burthorpe)

Loop sheet for #306. OSRS names appear here only; game content stays original.

Coordinates below are OSRS world tiles (x, y) taken from map pins on the live wiki
(`https://oldschool.runescape.wiki/w/<Page>?action=raw`, the `{{Map}}` / `ObjectLocLine`
fields), because the local copy drops the map widgets. Leg lengths are OSRS steps, where a
diagonal counts as one tile, so on open ground a leg is `max(|dx|, |dy|)` between two pins.
Where walls, doors or a ladder make the real path longer, or a point has no pin, the number
is marked **(est.)**.

## Counterpart street plan

- No town wall and no river. The town sits in a hollow with mountains on two sides: troll
  country climbs to the north, and White Wolf Mountain lies to the west and south-west. Edges
  are open slopes and rock, not fences.
- The castle fills the north centre (games room below it at about 2900, 3566; archers on its
  towers). Its outer curtain wall is unfinished or crumbling (`pages/wiki/Burthorpe_Castle.md`).
- South of the castle is the town's square: an open training ground where soldiers drill
  (soldier pins 2891-2894, 3537-3539; sergeant 2896, 3538), with a permanent fire at its south
  end (2893, 3532). The main buildings face this ground.
- East of the ground: the inn (bartender 2909, 3540; trapdoor to the cellar den at 2905, 3537),
  the inn gardener's house and vine garden (2919, 3536), the slayer master's house (2931, 3536)
  and the general store (2928, 3547). Hild's house (2932, 3568) and the smith's house with the
  town anvil (2918, 3573) close the north-east corner.
- The Warriors' Guild is a large hall on the west edge, its door facing east toward the town
  (door guard 2879, 3547; bank 2843, 3543). The Heroes' Guild stands just south of town
  (2894-2902, 3510) on the road to Taverley.
- Roads: the main road comes north from Taverley past the Heroes' Guild into the training
  ground; a path climbs north past the castle to Death Plateau; a path runs west past the
  Warriors' Guild to the sherpa's house (2821, 3556). An agility shortcut (14 Agility) leads east
  toward the Chaos Temple near Goblin Village.
- Refs: `pages/wiki/Burthorpe.md`, `pages/wiki/Burthorpe_Castle.md`,
  `pages/wiki/The_Toad_and_Chicken.md`, `pages/wiki/Warriors'_Guild.md`,
  `pages/wiki/Heroes'_Guild.md`; pins from the live NPC pages (Tostig, Bernald, Turael, Wistan,
  Hild, Dunstan, Ghommal, Jade, Soldier (Burthorpe), Sergeant, Tenzing).

Town footprint (from those pins): about 115 tiles east-west (sherpa's house 2821 to Hild 2932)
and 70 north-south (Heroes' Guild 3505 to the anvil 3573). The built core, castle to inn to
store, is about 45 x 45.

## Loops

The town's bank is underground: the banker in the Rogues' Den, under the inn
(`pages/wiki/Emerald_Benedict.md`, pin 3042, 4972), plus a bank chest in the same room
(pin 3039, 4969; `pages/wiki/Bank_chest.md`, Locations). Most loops end there. The den is a
separate map area, so every surface loop has one shared leg: inn trapdoor (2905, 3537), down,
across the den to the banker. Its length is **about 25 tiles (est.)**: the den lobby pins span
x 3039-3057, y 4961-4977 and the arrival point has no pin; back-solving the Anvil table's 71
tiles (Smithing loop below) gives at most about 35. Call this leg **D**.

The second bank is the Warriors' Guild bank (`pages/wiki/Warriors'_Guild_bank.md`, banker pin
2843, 3543, plus a deposit box), open only to guild members.

### Cooking: the cellar fire beside the banker

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (banker Emerald Benedict; bank chest 4 tiles away) | `pages/wiki/Emerald_Benedict.md`, `pages/wiki/Rogues'_Den.md` |
| B | station: everlasting fire with a left-click Cook option | `pages/wiki/Fire.md` (Permanent fires with cook option) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 1 | wiki text ("stands one tile away from an everlasting fire", `Rogues'_Den.md`); pins 3042, 4972 and 3043, 4973 |
| bank chest to B | 4 | pins 3039, 4969 to 3043, 4973 |

Notes: members, no requirement to enter. One of the shortest bank-to-heat loops in the game;
players bring raw fish in and cook 28 at a time. A second permanent fire sits on the surface at
the training ground's south end (2893, 3532; `Fire.md`, Permanent fires): fire to trapdoor 12,
plus D, so about 37 (est.) one way. Nobody uses it while the cellar fire exists, but it is a
real choice for a player who will not go underground.

### Thieving: cellar wall safes

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (cellar banker) | `pages/wiki/Emerald_Benedict.md` |
| B | resource node: 4 wall safes (50 Thieving, 70 XP, coins or uncut gems up to diamond; a failed crack can deal 2-6 damage) | `pages/wiki/Wall_safe_(lobby).md` |
| C | shop: thieving supplies (stethoscope raises the success chance); needs 50 Thieving and 50 Agility | `pages/wiki/Martin_Thwait's_Lost_and_Found..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 13 | pins: banker 3042, 4972 to the nearest safe 3055, 4970 (open lobby) |
| B to B (next safe) | 2 | pins: safes at 3055/3057 x 4970/4977 |
| A to C | 9 | pins: banker to Martin Thwait 3051, 4974 |

Notes: members. Players crack until the inventory fills with gems and bank. Food comes from the
same bank, because failures hurt. The usual way for ironmen to get uncut gems.

### Agility and Thieving: the rogues' maze

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (cellar banker): everything must be banked, the maze allows no items | `pages/wiki/Rogues'_Den.md` (Maze) |
| B | station: maze entrance (door by Brian O'Richard) | `pages/wiki/Brian_O'Richard.md` |
| C | station: wall safes at the maze's end; cracking one teleports the player back to the lobby | `pages/wiki/Wall_safe.md`, `pages/wiki/Rogues'_Den.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 7 | pins: banker 3042, 4972 to Brian O'Richard 3049, 4977 |
| B to C | not a walk | the maze route; wiki gives the time, about 3 min 40 s (about 2 min with the 80 Thieving shortcut) |
| C to A | 0 | teleport back to the lobby on finishing; then the 7-tile walk to bank or straight back to B |

Notes: members, 50 Agility and 50 Thieving, not boostable. Reward is 12 XP per level drained
in each skill, plus a chance of rogue equipment. A minigame, not an ordinary loop; listed
because players run it lap after lap from this bank.

### Smithing: the north-east anvil

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (cellar banker): bars come from the bank, there is no furnace in town | `pages/wiki/Emerald_Benedict.md` |
| B | station: anvil in the smith's house, north-east corner | `pages/wiki/Anvil.md` (Normal anvils), `pages/wiki/Dunstan.md` |
| C | shop: general store (hammer) | `pages/wiki/Burthorpe_Supplies.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A | 71 | wiki table (`Anvil.md`, Normal anvils: "Burthorpe, 71 (21.6 seconds)") |
| B to trapdoor (surface part) | 36 | pins: anvil 2918, 3573 to trapdoor 2905, 3537; the rest of the 71 is D |
| C to B | 26 | pins: Wistan 2928, 3547 to the anvil |

Notes: members. A poor loop on purpose: 71 tiles each way, far worse than the bank-side anvils
elsewhere. It exists for the smith's quests and for players passing through. Keep it long.

### Mining: Heroes' Guild basement mine

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 11 coal, 2 mithril, 2 adamantite, 2 runite rocks | `pages/wiki/Heroes'_Guild_mine.md` |
| B | station: basement ladder up to the guild's ground floor | `pages/wiki/Heroes'_Guild.md` (Basement) |
| C | bank (cellar banker) via the inn trapdoor | `pages/wiki/Emerald_Benedict.md` |
| C' | bank (Warriors' Guild bank), the other choice the wiki names | `pages/wiki/Warriors'_Guild_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A (adamantite) to B | 22 (est.) | rock pins 2915, 9916; ladder has no pin, placed at about 2893, 9907 under the guild's footprint |
| A (coal) to B | 29 (est.) | nearest coal pin 2922, 9904, same ladder guess |
| A (mithril) to B | 25 (est.) | pins 2918, 9917, same ladder guess |
| A (runite) to B | 46-50 (est.) | pins 2937-2941, 9882-9884; along the cave's east wall |
| B to trapdoor (surface) | 30 (est.) | ladder about 2893, 3507 to trapdoor 2905, 3537; guild door adds a few |
| trapdoor to C | 25 (est.) | D |
| B to C' | 76 (est.) | ladder to the guild door 2879, 3547 (40), then to the banker 2843, 3543 (36) |

Notes: members; the guild needs Heroes' Quest. Round trip to the cellar bank is about 85 tiles
from coal, about 100 from runite (est.). The wiki says a teleport out is often better. A caged
blue dragon (pin 2908, 9905) and five giant bats share the basement. The guild's first floor has
an altar to restore prayer.

### Combat (Attack, Strength, Defence): Warriors' Guild tokens and the cyclopes

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank (Warriors' Guild bank, with deposit box) | `pages/wiki/Warriors'_Guild_bank.md` |
| B | station: magical animators (animated armour, rewards tokens) | `pages/wiki/Magical_Animator.md`, `pages/wiki/Warriors'_Guild.md` (Animation room) |
| C | shop: food shop and potion shop beside the bank | `pages/wiki/Warrior_Guild_Food_Shop.md`, `pages/wiki/Warrior_Guild_Potion_Shop.md` |
| D1 | monster drop: cyclopes on the top floor (defenders bronze to rune), 100 tokens to enter | `pages/wiki/Cyclops.md`, `pages/wiki/Kamfreena.md` |
| D2 | monster drop: level 106 cyclopes in the basement (dragon defender) | `pages/wiki/Warriors'_Guild.md` (Basement), `pages/wiki/Lorelai.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 8 / 14 | pins: banker 2843, 3543 to the animators 2851, 3536 and 2857, 3536 |
| A to C | 9 | pins: banker to Lidio 2841, 3552 and Lilly 2846, 3552 |
| A to D1 | about 10 plus two floors (est.) | wiki text: bank is "near the stairwell"; Kamfreena's door pin 2844, 3540 on the top floor |
| A to D2 | about 12 (est.) | wiki text: ladder "just west outside of the back door"; no pin |

Notes: members; Attack plus Strength at least 130, or 99 in either. Not a skill loop in the
gathering sense, but players run it for hours: animate armour for tokens, bank, go up, kill
cyclopes until the next defender, bank. Other token rooms (dummies, catapult, shot put, keg
balancing) are in the same hall.

### Slayer: the town slayer master

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop and task giver: lowest-level slayer master, sells slayer gear | `pages/wiki/Turael.md` |
| B | bank (cellar banker) | `pages/wiki/Emerald_Benedict.md` |
| C | monster drop: trolls on Death Plateau, up the north path (tasks from higher masters) | `pages/wiki/Death_Plateau_(location).md`, `pages/wiki/Troll.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 51 (est.) | pins: Turael 2931, 3536 to trapdoor 2905, 3537 (26), plus D |
| A to C | not measured | the plateau path has no pins in the copy; leave to the build agent and the live map |

Notes: tasks send players all over the world, so the loop is master to task to master, not a
town walk. Low-level players come here first because it is the easiest master.

### Prayer and feathers: chickens by the sherpa's house

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: 5 chickens (bones, feathers, raw chicken) | `pages/wiki/Chicken.md`, `pages/wiki/Burthorpe.md` (Monsters) |
| B | bank (cellar banker) | `pages/wiki/Emerald_Benedict.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | about 112 (est.) | chicken pins 2816-2819, 3559-3562 to trapdoor 2905, 3537 (87), plus D |

Notes: minor. Players bury bones on the spot and keep feathers (they stack). Listed because the
wiki counts the chickens as Burthorpe's, not because anyone banks from here.

## Loop gaps

Checked against `driftmoor-core` (object kinds in `world.rs`, creatures in `creatures.rs`,
items in `items.rs`, Thieving in `rules/unlocks.rs`, Slayer in `pvm.rs`).

- **A bank in Thornhold**: none today. Bankers and banking exist; what is missing is a cellar under
  the inn (trapdoor, underground floor) with a banker standing one tile from a fire. All loops.
- **Wall safes** (50 Thieving, 70 XP, coin or gem loot, trap damage 2-6 on a failure): no such
  object. Thieving today is only the silk stall. Thieving loop.
- **Uncut gems** (sapphire, emerald, ruby, diamond): no gem items exist. Thieving loop.
- **Stethoscope and a thieving supplies shop**: missing. Thieving loop.
- **Agility and Thieving maze minigame** (no items, levels drain per obstacle, XP per drained
  level, teleport back): missing, and large. Maze loop. Probably a later ticket; the sheet
  lists it so #335 can decide.
- **Mithril, adamantite and runite rocks and ores**: missing (only copper, tin, iron, coal).
  Mining loop.
- **A guild door that checks a quest or a level total** (Heroes' Guild: a finished quest;
  Warriors' Guild: Attack plus Strength at least 130, or 99 in one): no gating mechanic found.
  Mining and combat loops.
- **Warriors' Guild activities**: magical animator and animated armour monsters, guild tokens,
  token-timed rooms, dummies, catapult, shot put, keg balancing: all missing. Combat loop.
- **Cyclops monster**: missing. Combat loop.
- **Defenders** (shield-slot items, earned in order, bronze to dragon): missing. Must stay a
  shield-slot item, not an off-hand weapon (RS3, `CODING_STANDARDS.md`). Combat loop.
- **A second slayer master** (low-level, in Thornhold): Driftmoor has one, Orrin. The mechanic
  exists; this is new content. Slayer loop.
- **Amulet-charging fountain** (Heroes' Guild basement): no such item or object. Not a loop,
  noted for completeness.
- Already in Driftmoor: fire (cookable), anvil, smithing, coal rocks, general store, chickens,
  giant bats, blue dragons, trolls, altar, banker NPC, trapdoor transport.

## Bot chatter

Original names only: "the cellar" (Rogues' Den), "the hall" (Warriors' Guild), "the lodge"
(Heroes' Guild). The build agent swaps in whatever names the town gets.

**Cooking: cellar fire**
- "fire downstairs is right next to the bank"
- "cellar under the inn, fire never goes out"
- "burnt half my trout lol"
- "why cook up top, cellar is one step from the bank"

**Thieving: wall safes**
- "safes in the cellar drop gems sometimes"
- "bring food, the traps sting"
- "trap took me to 3 hp lol"
- "guy by the safes sells a stethoscope, helps a lot"

**Agility and Thieving: maze**
- "maze takes no items, bank it all first"
- "need 50 agil and 50 thieving for it"
- "got knocked off at the pendulums lol"
- "anyone know how long a full run is"

**Smithing: north-east anvil**
- "anvil's up in the north-east corner"
- "long walk to the bank from there tbh"
- "forgot my hammer lol"
- "store sells hammers if you need one"

**Mining: lodge basement**
- "lodge basement has coal and two rune rocks"
- "rune rock's taken, waiting"
- "bank's under the inn, or just tele out"
- "hall bank is further, dont bother"

**Combat: the hall**
- "food shop is right by the hall bank"
- "black armour gives the best tokens tbh"
- "need 100 tokens to get upstairs"
- "finally got the bronze one"
- "ran out of tokens mid kill lol"

**Slayer: the master**
- "slayer guy's house is east of the inn"
- "got rats again lol"
- "trolls are up the north path, bring food"

**Chickens**
- "chickens out by the hut past the hall"
- "just bury the bones there, bank is miles off"

## Notes for the owner

Sizing-table corrections for the Thornhold row in `README.md`:

- **OSRS banks: 2, not 1.** The cellar banker (with a bank chest in the same room) and the
  Warriors' Guild bank (`Warriors'_Guild_bank.md`, one teller plus a deposit box). The guild bank
  is members-only behind the guild's level check. One agent is still enough: the guild sits at
  the west edge and shares no district with the inn.
- **Loops: 8, not ~2.** Cooking, wall safes, the maze, the anvil, the Heroes' Guild mine, the
  Warriors' Guild, the slayer master, and the chickens (minor).
- **Footprint**: the counterpart spans about 115 x 70 tiles (sherpa's house to Hild's house,
  Heroes' Guild to the anvil). Today's 54 x 35 will grow (ADR 3).

What today's Thornhold has that the counterpart does not, for the build agent to weigh:
an altar, a cooking range and an anvil inside the castle; a second anvil and a log balance in
the "Warriors' Hall"; barbarians; an armour shop. In OSRS the castle's kitchen and the smith's
anvil exist, but the warriors' guild sits **west** of the town, not east of the castle as the
current hall does, and the town has no armour shop outside the guild.
