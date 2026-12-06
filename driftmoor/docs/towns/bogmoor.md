# Bogmoor (Mort'ton)

Loop sheet for #325. OSRS names appear here only; game content stays original.

**Mort'ton has few loops of its own, and all of them belong to one minigame.** The wiki calls it
"a small, dilapidated town in the Mort Myre Swamp" known for the Shades of Mort'ton quest and
minigame (`pages/wiki/Mort'ton.md`). It has no bank, no range, no furnace, no anvil, no mine, no
fishing spot and no farming patch. What it has is the Shades of Mort'ton minigame: a temple to
repair (Crafting), an altar that blesses oil, pyres to cremate the remains of undead monsters
(Prayer, Firemaking) and a dungeon of keyed chests. Everything for it is sold by one shopkeeper in
town. Outside the minigame the town has one plain loop: aggressive villagers that always drop
bones, killed and buried on the spot. The nearest bank is Burgh de Rott's, 57 to 85 tiles south.
Bogmoor needs an original loop from the skill coverage ticket (#335) unless the owner wants the
whole minigame built; see the notes at the end.

Coordinates below are OSRS world coordinates from the live wiki's map data (`?action=raw` of each
page's `{{Map}}` or `{{LocLine}}`; the local copy drops map widgets). A leg from coordinates is
OSRS steps on open ground: a diagonal counts as one tile, so a leg is `max(|dx|, |dy|)`. The town
is a swamp of ruins, so where the walk bends round a building or water the real leg is a few
tiles longer; those legs are marked as estimates.

Points used:

| Point | Coordinates | Source |
|---|---|---|
| Town centre (teleport arrival) | 3487, 3288 | live wiki `Mort'ton` map; `Mort'ton_teleport.md` says "the centre of Mort'ton" |
| Razmire's home (both shops) | 3489, 3296 | live wiki `Razmire_Keelgan` map |
| Ulsquire's home (the priest) | 3496, 3290 | live wiki `Ulsquire_Shauncy` map |
| Flamtaer temple | 3505, 3317 | live wiki `Flamtaer` map |
| Fire altar inside the temple | 3506, 3316 | live wiki `Fire_altar_(Flamtaer)` map |
| Catacombs entrance | 3485, 3321 | live wiki `Shade_Catacombs` map |
| Dampe (by the entrance) | 3480, 3316 | live wiki `Dampe` map |
| Funeral pyres, west side | 3465, 3294; 3465, 3282; 3467, 3270 | live wiki `Funeral_Pyre` map pins |
| Funeral pyres, south side | 3476, 3268; 3500, 3268; 3507, 3275 | live wiki `Funeral_Pyre` map pins |
| Swamp boaty (Mort'ton end) | 3523, 3284 | live wiki `Swamp_Boaty` map |
| Burgh de Rott bank | 3496, 3211 | live wiki `Burgh_de_Rott_bank` map |
| Barrows | 3567, 3291 | live wiki `Barrows` map |

## Counterpart street plan

- **No square, no walls, no gate.** Mort'ton is a handful of ruined houses round an open middle
  in the swamp (`Mort'ton.md`, Buildings: "There are five buildings", four listed: an abandoned
  home, Razmire's home with both shops, a destroyed home where the quest starts, and Ulsquire's
  home). The 29 afflicted villagers spawn over x 3466–3517, y 3271–3309 (live wiki `Afflicted`),
  so the town proper is about 52 tiles wide and 39 deep. Counting the temple and the catacombs
  hill to the north, the whole site is about 52 x 55 (the 25 shade spawns run to y 3321).
- **The middle** (3487, 3288) is where the teleport lands. Razmire's shop house is 8 tiles north
  of it, the priest's house 9 tiles east.
- **North:** the ruined Flamtaer temple, about 29 tiles north-north-east of the middle, with the
  fire altar at its centre (`Flamtaer.md`, `Mort'ton.md`: "North of the town is the Flamtaer
  temple"). The catacombs entrance is "directly north of the general store and west of the
  temple" (`Shade_Catacombs.md`), in "doors built into the north side of a hill ... a little
  north-east of the bridge ... a torch on the bank of the swamp" (`Shades_of_Mort'ton_(minigame).md`).
  The bridge's position is not given on any page.
- **West and south edges:** the funeral pyres. "On the south and west sides of the town are
  funeral pyres" (`Mort'ton.md`). The map pins six (three on the west edge, three on the south);
  `Shade_Catacombs.md` says "seven shade burning areas" with "four pyre slabs" each. Each has a
  pedestal for the reward and stone stands players use as safespots (`Loar_Shade.md`).
- **Roads out:** a path north into Mort Myre Swamp (shades can be lured "along the path towards
  Mort Myre Swamp", `Shades_of_Mort'ton_(minigame)/Strategies.md`); a trail east to the Barrows
  (music track "Bone Dance", "The trail east of Mort'ton", `Mort'ton.md`), 80 tiles from the
  middle; a way south to Burgh de Rott ("run to Burgh de Rott bank south of Mort'ton",
  `Strategies.md`); and the swamp boaty jetty 36 tiles east of the middle, ferrying north to the
  Hollows (`Swamp_Boaty.md`).
- **The edges are swamp, not fields.** The River Salve and the desert lie west, the swamp north
  (`Mort'ton.md` location table). For Bogmoor: ruins round a muddy open middle, one trader's
  house just north of it, the temple ruin up on the north edge with a hill and its vault doors to
  the west of it, pyres strung along the west and south edges, tracks leaving north, east and
  south.

## Loops

### Attack, Strength, Defence, Hitpoints, Prayer: villagers, kill and bury

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: afflicted villagers, levels 30–37, 29 spawns through the town, aggressive, always drop bones (herb drop table too) | `pages/wiki/Afflicted.md` (Drops); spawns from the live wiki `Afflicted` |
| B | bury bones on the spot (no station) | `pages/wiki/Bones.md`, `pages/wiki/Prayer.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 0 | bones are buried where they drop |
| town middle to nearest villager | 4 | coordinates: middle (3487, 3288) to spawn (3488, 3284) |
| town middle to villager, mean of 29 spawns | 16 | coordinates: mean of `max(dx, dy)` over the spawn list (16.0) |
| town middle to farthest villager | 30 | coordinates |

Notes: members. Afflicted have 24 Hitpoints, max hit 3, respawn in 25 ticks (`Afflicted.md`).
A stand-still combat spot: kill, bury, never bank. Grimy herbs (guam to dwarf weed) drop now and
then. Only the town's 25 aggressive shades (level 40, max hit 4) make it rough for low levels;
"A combat level of at least 81 is recommended so that Loar Shades do not attack"
(`Strategies.md`).

### Crafting: temple repair (shop to temple walls)

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: Razmire Builders Merchants (limestone bricks, timber beams, swamp paste, planks, limestone) | `pages/wiki/Razmire_Builders_Merchants..md` |
| B | station: the Flamtaer temple walls (repair with a hammer; materials consumed; earns sanctity and Crafting XP) | `pages/wiki/Flamtaer.md`, `pages/wiki/Shades_of_Mort'ton_(minigame).md` (Building/defending the temple) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 21 | coordinates: Razmire (3489, 3296) to temple (3505, 3317); the walls ring the temple, so the nearest wall is a few tiles less (estimate 16–21) |
| B to A | 21 | same leg back |

Notes: members, after the Shades of Mort'ton quest. The wiki calls repairing the temple "one of
the cheapest methods to gain Crafting experience, but at around 12 experience points a second ...
very slow" (`Shades_of_Mort'ton_(minigame).md`, Experience). The temple decays as the shades
break it down and sometimes "decays faster than it can be repaired" (`Strategies.md`). A flamtaer
bag holds 60 beams, 60 bricks and 500 paste, so a player walks back to the shop rarely. Builders'
stock is 1,000 of each, restocking every 6 seconds.

### Minigame supply (no XP, feeds Firemaking and Prayer): sanctify oil at the fire altar (shop to altar)

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: Razmire General Store (olive oil(4), 150 in stock, restocks every 6 s; also tinderbox, hammer, chisel, vials of water) | `pages/wiki/Razmire_General_Store..md` |
| B | station: the fire altar in the temple, once the temple is repaired, the altar lit and the player's sanctity is at least 10% | `pages/wiki/Fire_altar_(Flamtaer).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 20 | coordinates: Razmire (3489, 3296) to altar (3506, 3316) |
| B to A | 20 | same leg back |

Notes: members. Olive oil turns into sacred oil one dose at a time; each sanctification costs
sanctity, so this loop is tied to the repair loop above. No XP (Herblore 0, `Fire_altar_(Flamtaer).md`
Products). Players do the two loops together: "Repair the temple ... until Sanctity is 100%",
then "Sanctify oil" (`Strategies.md`, Basic Strategy). The oil then goes on logs to make pyre logs
(Firemaking XP, 50 for normal logs up to 590 for rosewood); that can be done anywhere, including
at a bank (`Pay-to-play_Firemaking_training.md`).

### Combat, Prayer, Firemaking: kill shades, cremate at the pyres

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: Loar shades, level 40, 25 aggressive spawns round the town and temple, always drop loar remains | `pages/wiki/Loar_Shade.md` (Drops); spawns from the live wiki `Loar_Shade` |
| B | station: funeral pyre (needs pyre logs, remains and a tinderbox; gives Prayer and Firemaking XP) | `pages/wiki/Funeral_Pyre.md`, `pages/wiki/Shades_of_Mort'ton_(minigame).md` (Cremating shade remains) |
| C | pedestal beside the pyre: a key (79%) or 200–300 coins (21%) appears; despawns in 5 minutes | same, (Obtaining keys) |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, nearest | 4 | coordinates: spawn (3480, 3271) to south pyre (3476, 3268) |
| A to B, mean of 25 spawns to their nearest pyre | 19 | coordinates: mean of `max(dx, dy)` to the nearest of six pyres (19.4) |
| A to B, farthest | 46 | coordinates: the north-east spawns by the temple |
| town middle to nearest pyre | 20 | coordinates: middle (3487, 3288) to any of four pyres, all 20 |
| B to C | 1 | wiki text: the pedestal is "nearby" each pyre; estimate |

Notes: members, after the quest. Loar remains need normal pyre logs or better and give 25
Prayer XP (35.6 with the best log). The loop is: kill shades in town, carry remains to a pyre,
cremate, pick up keys from the pedestal. "Many steps ... can be completed without the need to
bank" (`Strategies.md`, Basic Strategy): a player brings oil and logs in, makes pyre logs on the
spot and stays. Higher shades (Phrin 60 to Urium 140) are only in the catacombs (next loop).

### Combat, Prayer, Firemaking: catacombs keys and chests

| Point | Station or source | Wiki page |
|---|---|---|
| A | pedestal at a pyre: keys from cremation | `pages/wiki/Shades_of_Mort'ton_(minigame).md` |
| B | catacombs entrance (doors in the hill, Dampe beside it) | `pages/wiki/Shade_Catacombs.md`, `pages/wiki/Dampe.md` |
| C | keyed chests and keyed doors inside; higher shades (always drop their remains); an altar that restores prayer with bleached bones | `pages/wiki/Shade_Catacombs.md`, `pages/wiki/Altar_(Shade_Catacombs).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| west pyre (3465, 3294) to B | 27 | coordinates |
| south pyres to B | 46–53 | coordinates: (3507, 3275) is 46, (3476, 3268) and (3500, 3268) are 53 |
| B to C | unknown | the catacombs are a separate dungeon map; the wiki shows only a picture of the rooms |

Notes: members. Keys open doors of their tier and below without being used up, and are used up
on a chest (`Shade_Catacombs.md`). Chests give coins, swamp paste, runes, armour (steel to
dragon by tier), clue scrolls and the minigame's uniques. Players fill an inventory of higher
remains inside, walk out to a pyre, cremate, and walk back in with the new keys. The west pyres
are the short trip.

### Banking leg: Burgh de Rott to Mort'ton

| Point | Station or source | Wiki page |
|---|---|---|
| A | bank: Burgh de Rott bank (booths; needs Priest in Peril and part of In Aid of the Myreque) | `pages/wiki/Burgh_de_Rott_bank.md` |
| B | the pyres on Mort'ton's south edge | `pages/wiki/Funeral_Pyre.md` |
| C | Razmire's shops | `pages/wiki/Razmire_General_Store..md` |
| D | the fire altar | `pages/wiki/Fire_altar_(Flamtaer).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 57 | coordinates: bank (3496, 3211) to south pyre (3500, 3268); straight north, path bends round the swamp, estimate 60–65 walked |
| A to C | 85 | coordinates; estimate 90 walked |
| A to D | 105 | coordinates; estimate 110 walked |

Notes: the wiki's "Banking Strategy" uses this bank for every phase (remains, sacred oil, pyre
logs, keys, loot) "at the expense of time and run energy", or teleports there with Morytania legs
(`Strategies.md`). It says "it is mandatory to bank at some point between phases". This leg is
between two towns: Bogmoor's bank is Rotbridge's (#326). Under ADR 3 the countryside between them
may be compressed, so this leg can come out shorter than the OSRS walk; Bogmoor's own legs
(everything above) are at full scale.

### Crafting: limestone into bricks (stand-still in the shop)

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: Razmire Builders Merchants sells limestone (1,000 stock) and buys bricks back at 95% | `pages/wiki/Razmire_Builders_Merchants..md` |
| B | chisel on limestone in the inventory: limestone brick, Crafting 12, 6 XP (sometimes a rock instead) | `pages/wiki/Limestone_brick.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 0 | done standing at the shop; chisel sold by Razmire's general store in the same house (`Strategies.md`, Obtaining Building Supplies) |

Notes: members, after the quest. The wiki names the recipe and both shops; no training guide
recommends it. Listed because the source and the processing are both in one house. The bricks
feed the temple-repair loop.

### Not loops (checked, nothing to copy)

- Afflicted curing with serum 207/208 (Herblore 15 to make serum 207 from tarromin potion (unf)
  and ashes): a quest leftover with small gifts (`Serum_207.md`,
  `Shades_of_Mort'ton_(minigame).md`, Curing afflicted).
- Barrows (80 tiles east): a boss crypt, Driftmoor's "the Crypts"; not Bogmoor's.
- Swamp boaty (36 tiles east): transport north to the Hollows for 10 coins (`Swamp_Boaty.md`).
- Fires: since 2021 players may light fires in town again (`Mort'ton.md`, Changes), but no page
  names a tree near the town, so there is no chop-and-burn loop.
- Dampe: turns locks from chests into coffins that carry remains (`Dampe.md`); a convenience for
  the cremation loop, not a loop.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`worldgen/regions/morytania/bogmoor.rs`,
`creatures.rs`, `items.rs`, `world.rs` `ObjectKind`, `rules/crafting.rs`, `types.rs` `Skill`).

- **None for kill and bury.** Bogmoor already spawns zombies (level 13, aggressive, always drop
  bones) and two ghoul packs; burying bones gives Prayer XP. The counterpart's villagers are level
  30–37 with a herb table; matching the level is a tuning note for the town build, not a gap.
- **Cremation (biggest gap; one mechanic, several parts).** No pyre station (`ObjectKind` has
  none), no undead monster that drops remains instead of bones (Driftmoor ghosts drop runes
  only), no remains items, no pyre logs (logs plus blessed oil, Firemaking XP), no pedestal reward
  (key or coins on the ground, 5-minute despawn).
- **Blessing oil.** No olive oil item, no blessed-oil item, no altar that blesses oil. The
  existing `Altar` only restores prayer.
- **Temple repair.** No repairable structure that decays, no sanctity meter, no Crafting XP from
  building. Construction exists (planks at building plots); the temple walls would need their
  own one-off mechanic. Items missing: limestone, limestone bricks, timber beams, swamp paste (only
  `Plank` exists).
- **Crafting recipes.** Driftmoor Crafting is leather only (`rules/crafting.rs`); no chisel item
  and no limestone-to-brick recipe.
- **Keyed dungeon.** No catacombs under the town, no key items by tier, no doors that check a key
  tier, no keyed chests (`CryptChest` is the Crypts' chest, not keyed), no higher-tier undead.
- **Shops.** The survivors' shop sells antipoison, tinderbox, hammer, plank and vials of water.
  The counterpart's two shops sell oil, limestone, bricks, beams, paste, chisel and hammer.
- **Where things sit.** Bogmoor's chapel and its `Altar` are south-west of the plaza (atlas about
  3467–3484, 3250–3266); the counterpart's temple and altar are 29 tiles north-north-east of the
  middle. The town build should move the altar north.
- **Bank leg.** Rotbridge's bank exists (`rotbridge.rs`, t(1074..1088, 613..624)). From
  Bogmoor's plaza it is about 57 Driftmoor tiles today, against 77–85 OSRS tiles to the middle and
  shops. Countryside compression (ADR 3) allows it; the owner may want it kept near OSRS length.
- **Possible rule conflict.** The counterpart sells limestone (a mined resource) and its bricks
  in a shop. `CODING_STANDARDS.md` rejects "gathered resources bought from shops". OSRS does sell
  them here, so the minigame shop is the OSRS way; the owner decides.

## Bot chatter

Lines are game content: Driftmoor names only (Bogmoor, Rotbridge, the crypts), no OSRS names.

Villagers, kill and bury:

- "villagers here always drop bones"
- "just bury as you go, bank's miles south"
- "everything here aggros, watch out"
- "got jumped by three at once lol"
- "few herbs off them too"

Temple repair:

- "shop by the middle sells the bricks and beams"
- "temple's just north of the shop"
- "walls keep falling down, just keep hammering"
- "forgot my hammer lol"
- "anyone else fixing the temple"

Blessing oil:

- "oil's in the shop, altar's up in the temple"
- "altar needs lighting first, bring a tinderbox"
- "cant bless anything till the walls are up"

Pyres:

- "pyres are on the west and south edge"
- "west pyres are closest to the vault doors"
- "grab the key off the stand before it goes"
- "burnt my last log on the wrong pyre lol"
- "ty for keeping the pyre lit"

Vaults and keys:

- "vault door's in the hill north of the shop"
- "keep one key or you're farming it again"
- "bronze key only gets you the first room"

Banking:

- "nearest bank is rotbridge, straight south"
- "long walk to rotbridge tbh, bring everything"

## Notes for #335 and the owner

- **Few loops of its own, said plainly.** Outside the minigame Mort'ton has one loop: kill the
  villagers and bury their bones, no walk. Every other loop (temple repair for Crafting, oil at
  the altar, cremating at the pyres for Prayer and Firemaking, keys and chests in the vaults) is
  one minigame. Building it means one connected mechanic set (see Loop gaps), much bigger than a
  station. #335 decides whether Bogmoor gets that minigame, a cut-down version (for example undead
  that drop remains plus pyres, cremated for Prayer, with no temple or keys), or an original loop
  of OSRS length that fits a dying swamp town. The pyres on the west and south edges, 20 tiles
  from the middle, and the shop-to-temple leg of about 20 tiles are the counterpart's natural leg
  lengths for either.
- **Counterpart confidence.** Bogmoor's atlas point (3489, 3288 to 3300) sits on Mort'ton's
  middle (3487, 3288), and its build already matches the wiki's town: a handful of ruined houses,
  a broken chapel with a priest's altar, one trader still selling, undead in the street. Mort'ton
  looks right; the owner could raise it to high.
- **Sizing table corrections** (`README.md`, Bogmoor row):
  - Loops (first guess) "~1: shade pyres": **1 loop outside the minigame** (kill and bury) plus
    **4 minigame loops** (temple repair, blessing oil, cremating at the pyres, vault keys and
    chests), a stand-still limestone-to-brick recipe and the bank leg to Rotbridge. Still "gets an
    original loop" unless the minigame is built.
  - Buildings now "4": the worldgen places **six** (four ruins, the broken chapel and the shop
    house, `bogmoor.rs`); the counterpart has five houses plus the temple.
  - Built area now "39 x 30": the counterpart site is about **52 x 39** for the houses and
    villagers, **52 x 55** with the temple and the vault hill, at full OSRS scale.
  - Banks (0) and agents (1) are right.
