# Vinewood (Tai Bwo Wannai)

Loop sheet for #331. OSRS names appear here only; game content stays original.

**Tai Bwo Wannai is a woodcutting village without a bank.** Its headline loop is the Hardwood
Grove: nine teak and four mahogany trees behind a paid gate, 3–11 tiles from the gate, and the
logs go to the bank through a villager who posts them for a fee (`Hardwood_Grove.md`, Banking).
Everything else in the village runs on the same fee currency and the Cleanup minigame that
earns it: cutting jungle with a machete, mending the fence, killing what jumps out. Round that
sit small loops: an anvil fed by bronze bars from the general store, a calquat patch, two
permanent fires for cooking spiders, chickens and shop-bought karambwan, karambwanji in the
lake to the south, and horned graahks past it. The nearest bank (Shilo Village) is 304 tiles
away on foot (`Anvil` page, Locations table), so walking to a bank is never the loop.

Coordinates below are OSRS world coordinates from the live wiki's map data (the local copy
drops map widgets): `{{Map}}`, `LocLine` and `ObjectLocLine` pins in each page's wikitext,
fetched 2026-12-06. Distances from coordinates are OSRS steps on open ground: a diagonal counts
as one tile, so a leg is `max(|dx|, |dy|)`. The village is a clearing inside a fence with
jungle all round; where a path has to go round the fence, the huts or the lake, the walk is
longer, and those legs are marked as estimates.

## Counterpart street plan

- **A clearing, not a street town.** The name means "small clearing in the jungle"
  (`Tai_Bwo_Wannai.md`). There is no square, road grid or wall: a rotten wooden village fence
  rings the huts, and jungle (light, medium, dense) grows right up to it and grows back after
  it is cut (`Tai_Bwo_Wannai_Cleanup.md`, Cutting jungle). The fence is a minigame object that
  decays and is repaired, so the edge looks ragged on purpose.
- **Centre:** the teleport lands at (2789, 3066) (live wiki, `Tai bwo wannai teleport` map);
  the wandering merchant stands "in the middle of the fenced area" around (2793, 3065)
  (`Gabooty`, r=7). The infobox map is centred on (2795, 3065). Four chickens and two tribesmen
  wander here (`Chicken`, `Tribesman` pins).
- **North, inside the fence:** the chief's two-storey house (2783, 3088), the tribal statue
  (2795, 3090) that recharges prayer, and the "northern building of the fenced area": elevated
  huts on stilts joined by ladders and rope bridges (`Tai_Bwo_Wannai_Cleanup.md`, Collecting
  trading sticks: Sharimika, Layleen, Mamma Bufetta at 2795, 3077). The parcel villager stands
  "outside the hut south of the house with the anvil" (2783, 3092) (`Rionasta.md`).
- **North edge:** the anvil building, "the northern-most building" (anvil at 2790, 3101), with
  the calquat patch "just east of the anvil" and its gardener (2797, 3102)
  (`Tai_Bwo_Wannai.md`, Skill training areas; `Imiago`). Jungle spiders live just north of it
  (2777–2799, 3104–3116).
- **North-west, outside:** the general store "a bit north-west of the village" (2767, 3122)
  (`Jiminua's_Jungle_Store..md`). The west coast with its seaweed and the retired fisherman
  (x 2753–2761) is the island's shore.
- **East, outside:** the shaman's hut (2809, 3086) "just west of the Hardwood Grove", then the
  grove itself, a fenced square x 2817–2830, y 3076–3091 with its keeper at the west gate
  (2816, 3084) (live wiki, `Hardwood Grove` map polygon; `Murcaily`).
- **South-west, inside:** the karambwan stall (2781, 3058) (`Tiadeche's_Karambwan_Stall`).
- **South, outside the fence:** two permanent fires (2789–2790, 3048) where the village warrior
  stands, "outside the fenced area on the south side, where the fires are" (`Fire` page,
  Permanent fires; `Tai_Bwo_Wannai_Cleanup.md`).
- **West:** the side entrance into the bronze dragon part of the big dungeon (2759, 3061),
  paid once (`Banisoch`).
- **Further south:** the Holy Lake with karambwanji spots (2791–2807, 3010–3021), the fairy
  ring (2801, 3003), and the Karamja Hunter area with horned graahks (2766–2781, 3001–3008),
  then Cairn Isle and Shilo Village (`Karamja_Hunter_area.md`, `Fairy_ring.md`).
- **South-east:** the Karamja Jungle mine (2849, 3033) and the nature altar ruins (2868, 3018),
  "north of Shilo Village" (`Karamja_Jungle_mine.md`, `Nature_Altar.md`).
- **Buildings** (from the wiki's table, `Tai_Bwo_Wannai.md`, Buildings): the anvil building,
  the general store, the spear stall house, the karambwan stall house, the chief's two-storey
  house, four elevated huts (three linked by bridges), the shaman's hut. Nine in all, plus the
  grove's fence and gate and the statue.
- **For Vinewood:** a fenced clearing in the jungle, huts on stilts with ladders and rope
  bridges in the north half, the anvil hut at the north tip with a fruit-tree patch beside it,
  a walled-off hardwood grove a short walk east, the cooking fires just outside the south
  fence, and no road worth the name; paths lead out north-west to the store, south to the lake
  and the fairy ring, and east to the grove.

## Loops

### Woodcutting, Firemaking, Construction: the Hardwood Grove

| Point | Station or source | Wiki page |
|---|---|---|
| A | the grove gate and its keeper: pay 100 trading sticks per entry (free after the elite diary); needs some Cleanup done and Jungle Potion | `pages/wiki/Hardwood_Grove.md`, `pages/wiki/Murcaily.md` |
| B | resource node: 9 teak trees (Woodcutting 35) | `pages/wiki/Teak_tree.md` (Locations), `pages/wiki/Hardwood_Grove.md` (Features) |
| C | resource node: 4 mahogany trees (Woodcutting 50) | `pages/wiki/Mahogany_tree.md` (Locations) |
| D | bank by post: the parcel villager sends each item to the bank for 10 trading sticks (270 a load of 27 logs) | `pages/wiki/Rionasta.md`, `pages/wiki/Hardwood_Grove.md` (Banking) |
| E | light the logs inside the grove (no station; vines do not block fires) | `pages/wiki/Hardwood_Grove.md` (Features), `pages/wiki/Firemaking.md` |
| F | bank: Shilo Village bank (booths), the nearest real bank | `pages/wiki/Shilo_Village_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 6–11 (mean 9) | coordinates: gate (2817, 3084), taken as the fence tile beside the keeper at (2816, 3084), to the 9 teak pins (2822–2828, 3078–3088) |
| A to C | 3–6 (mean 4.5) | coordinates: gate to the 4 mahogany pins (2819–2823, 3079–3087) |
| A to D | 34 | coordinates: gate to the parcel villager (2783, 3092); the walk goes round the shaman's hut and through the fence, estimate 36 |
| B to E | 0 | logs are lit where the player stands |
| A to F | about 290 | estimate: the wiki gives 304 tiles from the village anvil to Shilo bank (`Anvil` page, Locations table); the grove gate is 27 tiles from the anvil and 130 straight-line from the bank, against the anvil's 147, so the walk is a little shorter. Not measured on a path |
| teleport to A | 28 | coordinates: teleport landing (2789, 3066) to the gate |
| fairy ring to A | 81 | coordinates: ring (2801, 3003) to the gate |

Notes: members. Three ways to run it, and the player picks: (1) chop a load, walk 34 tiles out
of the grove to the parcel villager, pay 270 sticks, walk back; (2) chop and burn inside the
grove with no walking at all ("players can enter and cut/burn logs without leaving"); (3) chop
and teleport to a bank, then come back by teleport scroll or fairy ring and pay the gate again.
Nobody walks to Shilo. The grove is "the most concentrated location of hardwood trees in all of
Gielinor" and feeds Construction once the logs are made into planks elsewhere (no sawmill on
the island). Three level 5 snakes live inside the grove; two bronze and two iron axes respawn
there. The player is warned when leaving without logs.

### Woodcutting, Attack, Strength, Defence, Hitpoints: the Cleanup (cutting jungle round the fence)

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: the general store sells a machete (60 coins), antipoison, vials, spade, hammer, knife | `pages/wiki/Jiminua's_Jungle_Store..md`, `pages/wiki/Machete.md` |
| B | resource node: light, medium and dense jungle all round the village (Woodcutting 10/20/35; 32/55/80 xp, 0.3/0.5/1% favour); each cut gives thatching spars and may spawn a monster, a gem rock or a gout tuber | `pages/wiki/Tai_Bwo_Wannai_Cleanup.md` (Cutting jungle, Events), `pages/wiki/Light_Jungle.md` |
| C | station: a rotten section of the village fence, repaired and then reinforced with spars and the machete (28.1/42.1/65.1 xp) | `pages/wiki/Tai_Bwo_Wannai_Cleanup.md` (Repairing village fence) |
| D | monster drop: events while cutting: jungle spider (44, spider carcass), tribesman (32, bones), bush snake (35, snake hide), mosquitoes (13–20, proboscis, Agility xp), broodoo victims (60, tribal masks) | `pages/wiki/Tai_Bwo_Wannai_Cleanup.md` (Threats to the village) |
| E | the grove keeper: the first trading sticks must come from him | `pages/wiki/Murcaily.md` |
| F | ten villagers who turn favour into trading sticks, each with a 15–18 minute cooldown | `pages/wiki/Tai_Bwo_Wannai_Cleanup.md` (Collecting trading sticks) |
| G | shop: the cooperative trades sticks for villager clothes (more sticks per claim), gem machetes and gout tubers | `pages/wiki/Gabooty's_Tai_Bwo_Wannai_Cooperative..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to E | 49 | coordinates: store (2767, 3122) to the grove keeper (2816, 3084) |
| A to village teleport | 56 | coordinates: store to (2789, 3066) |
| B to C | 0–10 | estimate: the jungle grows against the fence; the wiki gives no fence or jungle pins |
| C to E | under 40 | estimate: any fence section to the keeper at the east side; the fenced area is about 35 tiles across (pins inside it run x 2777–2808) |
| E to F (nearest other suppliers) | 7–34 | coordinates: keeper to the east-side supplier at (2797, 3089) is 20, to the anvil-side supplier at (2791, 3102) 25, to the parcel villager (2783, 3092) 34, to the stilt huts round (2795, 3077) 21; the merchant in the middle (2793, 3065) is 24 |

Notes: members, needs Jungle Potion. This is the loop that pays for every other loop here:
cut jungle and mend the fence until favour is high, walk the village collecting sticks (some
suppliers are up ladders on the stilt huts), then spend them on grove entries and parcels. It
is also the only source of gout tubers and tribal masks and "the most reliable way to obtain
proboscis". Strong players skip the jungle and kill the jungle spiders north of the village
for favour ("can be the fastest way to obtain favour"), with prayer kept up at the statue. It
is dangerous: everything that spawns is aggressive and most of it poisons.

### Smithing: bronze bars from the store to the anvil

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: the general store sells bronze bars (10 in stock) and a hammer | `pages/wiki/Jiminua's_Jungle_Store..md` |
| B | station: anvil, in the northern-most building | `pages/wiki/Anvil.md` (Locations: "North of Tai Bwo Wannai"), `pages/wiki/Tai_Bwo_Wannai.md` |
| C | bank: Shilo Village bank (booths) | `pages/wiki/Shilo_Village_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 23 | coordinates: store (2767, 3122) to anvil (2790, 3101) |
| B to C | 304 | wiki table (`Anvil` page, Locations: "304 (91.2 seconds): Shilo Village") |
| teleport to B | 35 | coordinates: (2789, 3066) to the anvil |

Notes: members. A shop loop with a stock of 10 bars: buy, walk 23 tiles, smith, sell or post
the product. It is a convenience anvil (Cleanup and quest players use it for nails and the
like), not a training spot; with the bank 304 tiles away nobody smiths a bank's worth here.

### Farming: the calquat patch

| Point | Station or source | Wiki page |
|---|---|---|
| A | farming patch: the calquat patch "just east of the anvil" (Farming 72; 6 calquat fruit a harvest); the gardener protects it for 8 poison ivy berries and sells compost and plant cure | `pages/wiki/Calquat_tree.md`, `pages/wiki/Imiago.md`, `pages/wiki/Tai_Bwo_Wannai.md` (Skill training areas) |
| B | arrival: the teleport scroll's landing in the village centre | `pages/wiki/Tai_bwo_wannai_teleport.md` |
| C | arrival: fairy ring CKR | `pages/wiki/Fairy_ring.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A | 34 | coordinates: (2789, 3066) to the patch, taken as (2796, 3100) beside the gardener at (2797, 3102) (estimate: the wiki gives no patch pin) |
| C to A | 97 | coordinates: ring (2801, 3003) to the patch; the walk goes round the lake and through the village, estimate 100 |
| A to the anvil | about 6 | coordinates: anvil (2790, 3101) to the patch estimate |

Notes: members. A farming-run stop, not a walking loop: arrive, plant or harvest, pay the
gardener, leave. One of three calquat patches in the game. The fruit is made into calquat
kegs with a knife (Crafting) for brewing.

### Cooking, Attack, Strength, Defence, Hitpoints: jungle spiders to the fires (spider on a stick)

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: 6 jungle spiders north of the village, level 44, always drop a spider carcass | `pages/wiki/Jungle_spider.md` (Locations, Drops) |
| B | a skewer stick, cut from a thatching spar with the machete (spars from the jungle, loop above) | `pages/wiki/Spider_on_stick.md`, `pages/wiki/Skewer_stick.md` |
| C | station: the two permanent fires south of the fence (cook at Cooking 16, 80 xp) | `pages/wiki/Fire.md` (Permanent fires: Tai Bwo Wannai, 2), `pages/wiki/Tai_Bwo_Wannai_Cleanup.md` |
| D | station: the tribal statue, recharges prayer (after Tai Bwo Wannai Trio) | `pages/wiki/Tribal_Statue.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 56–68 (mean 64) | coordinates: the 6 spider pins (2777–2799, 3104–3116) to the fire (2790, 3048); the walk crosses the village and the fence, estimate about 70 |
| A to D | 14–26 (mean 22) | coordinates: spider pins to the statue (2795, 3090) |

Notes: members. Mainly a combat and favour loop (the spiders are the fastest favour); cooking
the carcasses on a stick is the Cooking side and part of the medium diary. Players with a
tinderbox light their own fire on the spot instead of walking 64 tiles; the permanent fires
are for those without logs. Two more spiders are south of the village (2780, 3029–3031), 17
tiles from the fires.

### Cooking, Prayer: chickens and shop karambwan at the fires

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: 4 chickens inside the village (raw chicken, bones, feathers) | `pages/wiki/Chicken.md` (Locations) |
| B | shop: the karambwan stall sells raw karambwan (10), raw karambwanji (50) and the karambwan vessel, after Tai Bwo Wannai Trio | `pages/wiki/Tiadeche's_Karambwan_Stall.md` |
| C | station: the two permanent fires | `pages/wiki/Fire.md`, `pages/wiki/Tai_Bwo_Wannai_Cleanup.md` ("cook them on a permanent fire south of the fenced area") |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to C | 13–19 (mean 16) | coordinates: the 4 chicken pins (2780–2808, 3061–3067) to the fire (2790, 3048) |
| B to C | 10 | coordinates: stall (2781, 3058) to the fire |
| C to teleport | 18 | coordinates: fire to (2789, 3066) |

Notes: members. Small: the wiki mentions the chickens as food for the white broodoo victims
("somewhat slow"), and the stall holds only 10 raw karambwan. Bones from the chickens and the
tribesmen are buried on the spot.

### Fishing: karambwanji in the Holy Lake

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 3 karambwanji spots (small net, Fishing 5; stackable catch, `floor(level / 5) + 1` per catch, fishing goes on with a full inventory) | `pages/wiki/Fishing_spot_(karambwanji).md`, `pages/wiki/Raw_karambwanji.md` |
| B | arrival: fairy ring CKR | `pages/wiki/Fairy_ring.md` |
| C | the village centre (teleport) | `pages/wiki/Tai_bwo_wannai_teleport.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A | 7–18 | coordinates: ring (2801, 3003) to the spot pins (2791, 3019), (2801, 3010), (2807, 3021) |
| C to A | 45–56 | coordinates: (2789, 3066) to the same pins |

Notes: members. No loop at all in the walking sense: the catch is stackable and the spot never
fills the inventory, so players stand and net until they have enough bait for karambwan (the
karambwan spots themselves are on the north-east coast, nowhere near). Started by Tai Bwo
Wannai Trio. Listed because it is the village's only fishing.

### Hunter: horned graahks south of the village

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: horned graahks, pitfall trapping (Hunter 41, 240 xp); needs a teasing stick (found at the site), a knife and logs; dead trees there give logs | `pages/wiki/Horned_graahk.md`, `pages/wiki/Karamja_Hunter_area.md`, `pages/wiki/Pitfall.md` |
| B | arrival: fairy ring CKR, "the fastest way of reaching the Hunter area" | `pages/wiki/Karamja_Hunter_area.md` |
| C | arrival: the village teleport, then "walk south" | `pages/wiki/Karamja_Hunter_area.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A | 20–35 | coordinates: ring (2801, 3003) to the 4 graahk pins (2766–2781, 3001–3008) |
| C to A | 58–65 | coordinates: (2789, 3066) to the same pins, past the lake |

Notes: members. A stand-still loop: trap, take the fur and big bones, repeat; logs from the
dead trees on site, so no walk. Fur goes to graahk hunter gear. It belongs to the jungle south
of the village rather than the village itself, but the village is how the wiki says to get
there without a fairy ring. Hobgoblins (28) are north of the hunting spot.

### Mining: the Karamja Jungle mine (shared with Hidden Kraal)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 1 iron, 1 silver, 1 coal, 2 mithril, 2 adamantite rocks | `pages/wiki/Karamja_Jungle_mine.md` |
| B | bank: Shilo Village bank (booths), "walk in a huge semi-circle" | `pages/wiki/Karamja_Jungle_mine.md`, `pages/wiki/Shilo_Village_bank.md` |
| C | arrival: fairy ring CKR | `pages/wiki/Fairy_ring.md` |
| D | the 79 Agility rocks into Shilo by its north-east wall | `pages/wiki/Rocks_(Shilo_Village).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B, no shortcut | at least 94, likely 150+ | coordinates: mine (2849, 3033) to the Shilo gate (about 2876, 2953, where the undead ones stand) is 80, gate to the bank's east end (2862, 2954) 14; the wiki calls the walk "a huge semi-circle", so the real path is much longer (estimate, unmeasured) |
| A to D to B | about 79 | coordinates: mine to the rocks (2871, 3006) 27, rocks to the bank 52 (estimate: path inside Shilo not measured) |
| C to A | 48 | coordinates: ring (2801, 3003) to the mine |
| village teleport to A | 60 | coordinates: (2789, 3066) to the mine |

Notes: members. The wiki's preferred route is not walking at all: bank at Edgeville, run to the
Abyss, exit at the nature altar (2868, 3018), 19 tiles from the mine. Most players drop or use
the fairy ring. This mine is Shilo Village's neighbour more than Tai Bwo Wannai's; the Hidden
Kraal sheet (#330) may list it too, and one of the two should own it.

### Crafting: seaweed on the west coast

| Point | Station or source | Wiki page |
|---|---|---|
| A | item spawn: 6 seaweed spawns on the west coast by the village (x 2753–2757, y 3049–3125) and one north (2807, 3129) | `pages/wiki/Seaweed.md`, `pages/wiki/Tai_Bwo_Wannai.md` (Spawns) |
| B | station: the permanent fires (seaweed is cooked on a range or fire into soda ash) | `pages/wiki/Seaweed.md`, `pages/wiki/Soda_ash.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 34–35 (nearest three), up to 77 | coordinates: spawns (2755, 3049), (2755, 3071), (2756, 3075) to the fire (2790, 3048); the northern spawns are 61–77 |

Notes: members. A trickle, not a loop: seven ground spawns. Listed because the counterpart has
it; soda ash needs a furnace and sand elsewhere to become glass.

### Attack, Strength, Defence, Hitpoints, Prayer, Slayer: the side door to the bronze dragons

| Point | Station or source | Wiki page |
|---|---|---|
| A | the villager who opens a secret entrance into the bronze dragon area of the island's big dungeon, one-off fee of 5,000 trading sticks | `pages/wiki/Banisoch.md`, `pages/wiki/Tai_Bwo_Wannai.md` (Other) |
| B | monster drop: bronze dragons, level 131, dragon bones, bronze bars | `pages/wiki/Bronze_dragon.md`, `pages/wiki/Brimhaven_Dungeon.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| village teleport to A | 30 | coordinates: (2789, 3066) to the entrance (2759, 3061) |
| A to B | not measured | the dungeon side is Brimharbour's (#329); the dragons' pins are in the dungeon's own coordinate block |

Notes: members. A shortcut, not a village loop: it saves the walk through the dungeon from
the Brimhaven end. Listed so the entrance is kept in Vinewood's west edge.

## Loop gaps

Checked against `driftmoor-core` on 2026-12-06 (`world.rs` ObjectKind, `types.rs` ItemId,
`creatures.rs`, `combat.rs`, `rules/`, `worldgen/regions/karamja/vinewood.rs`).

- **Teak and mahogany trees and their logs** (grove loop): ObjectKind has only Tree, OakTree and
  WillowTree; ItemId has Logs, OakLogs, WillowLogs. Shared with every town whose counterpart
  has hardwoods.
- **A fenced grove with a paid gate** (grove loop): a gate that charges a fee in the village
  currency on each entry and checks the player has done some Cleanup. `GateClosed` and
  `TollGate` exist (the toll gate charges coins); the currency and the Cleanup check do not.
- **The village currency and favour** (every loop here): a trading-stick-style item, a favour
  percentage, villagers who swap favour for it with a 15–18 minute cooldown each, and the
  first-claim-from-the-keeper rule. Nothing like it in core. The in-game name must be original.
- **The Cleanup jungle** (Cleanup loop): three jungle densities round the fence that a machete
  cuts and that grow back, thatching spars, a rotten fence that decays and is repaired, and the
  event table (monster, gem rock, gout tuber). No machete, no jungle object, no spars.
- **Parcel service** (grove loop): a villager who sends carried items to the bank for a fee per
  item, deposit only, no currency. OSRS mechanic (not RS3); nothing in core.
- **Anvil in Vinewood** (smithing loop): `ObjectKind::Anvil` and `ItemId::BronzeBar` exist; place
  the anvil in the north hut and put bronze bars and a hammer in the store.
- **Permanent fires** (cooking loops): `ObjectKind::Fire` exists; two permanent ones are needed
  outside the south fence. Vinewood has a `CookingRange` today, which the counterpart does not.
- **Calquat-style patch** (farming loop): a fruit-tree patch with a gardener who protects it for
  a payment and sells tools. Core has only `FarmingHerbPatch` (`rules/farming.rs`). Shared
  with the tree-patch gap other sheets list (#316's report).
- **Jungle spider-type monster and spider on a stick** (spider loop): `Cr::Spider` (level 1) and
  `Cr::GiantSpider` (27) exist; a level 44 jungle spider with an always-carcass drop, the skewer
  stick and the raw/cooked/burnt spider items do not.
- **Raw chicken** (chicken loop): `NpcKind::Chicken` drops bones and feathers only; no raw
  chicken item. Placing four chickens is otherwise trivial.
- **Karambwan stall goods** (chicken/karambwan loop): no raw karambwan, karambwanji or vessel
  items; karambwan's special cooking (poison karambwan below 30) is not in core.
- **Karambwanji spot** (fishing loop): `FishingSpotNet` exists; the stackable bait catch
  (`level / 5 + 1` per catch, fishing on when full) and the bait item do not.
- **Pitfall trapping and a graahk-type creature** (hunter loop): `rules/hunter.rs` covers box
  traps only. Pits, teasing stick, the jump-and-lure, fur drops are missing. Shared with any
  Feldip/Rellekka-style hunter loop.
- **Mine tiers** (jungle mine loop): ItemId has copper, tin, iron ore and coal; silver and the
  two higher tiers (Driftmoor names) are needed for this mine. Shared with Hidden Kraal (#330).
- **Seaweed and soda ash** (seaweed loop): neither item exists; spawns use the existing
  `item_spawn`.
- **Tribal statue as an altar** (spider loop): `ObjectKind::Altar` exists ("Pray-at"); place one
  in the north of the village. The quest gate (Trio) is optional.
- **Bronze dragon side entrance** (dragon loop): `Cr::BronzeDragon` exists in the Karamja
  dungeon; a paid one-time cave entrance on Vinewood's west edge is new (`CaveEntrance` exists).
- **Shop stock** (not a loop, but CODING_STANDARDS): the Vinewood store sells `Logs` and
  `Plank`; the counterpart's store sells neither, and "skilling supplies come from skilling".
  Swap them for the counterpart's kind of stock (machete, bronze bars, hammer, knife, spade,
  vials, antipoison).

## Bot chatter

Lines are game content: Driftmoor names only (Vinewood, Hidden Kraal), no OSRS names. "sticks"
stands for the village currency; swap the word if it gets another name.

Hardwood grove:

- "grove gate takes 100 sticks"
- "mahoganies are right by the gate"
- "teaks are at the back"
- "just burn them in there tbh"
- "post them home, bank's miles away"
- "paid the gate and forgot my axe lol"
- "anyone got sticks to spare"

Cleanup (cutting jungle):

- "store up north sells machetes"
- "dense jungle gives the most"
- "fix the fence or nobody pays you"
- "get your first sticks off the guy by the grove"
- "half of them are up the ladders"
- "spiders are faster if you can fight"
- "got poisoned by a snake out of a bush lol"
- "bring antipoison"

Bars to the anvil:

- "store has bronze bars"
- "anvil's in the hut at the top"
- "only ten bars tho"

Fruit patch:

- "patch is next to the anvil hut"
- "pay the gardener, its worth it"

Spiders and the fires:

- "spiders just north of the anvil"
- "fires are past the south fence"
- "statue tops up prayer"
- "burnt the spider lol"

Chickens and the stall:

- "four chickens, thats it"
- "stall only has ten raw ones"

Lake bait fishing:

- "net in the lake south of town"
- "it stacks, just keep netting"
- "ring's right by the lake"

Pit traps down south:

- "pits are past the lake"
- "teasing stick's on the ground there"
- "chop the dead trees for logs"
- "jumped the pit and it didnt follow lol"

Jungle mine:

- "mine's down by the ruins"
- "walk to hidden kraal is huge"
- "drop the iron tbh"

## Notes for #335 and the owner

- **No original loop needed.** The grove is a strong, well-known loop on its own (Woodcutting
  and Firemaking, feeding Construction), and the Cleanup gives combat and Woodcutting a reason
  to be here. The catch is that both depend on new systems (village currency, favour, jungle,
  parcel service, hardwood trees). If the owner wants Vinewood working before those land, the
  smallest version is: hardwood trees in a fenced grove 3–11 tiles from a gate, burned on the
  spot, plus the anvil and the two fires. The parcel service is what makes banking work here;
  without it the grove is a chop-and-burn loop only.
- **Bank distance.** The nearest bank is Hidden Kraal's, 304 tiles from the anvil in OSRS. With
  the countryside compressed (ADR 3) the Driftmoor walk will be shorter, which is fine: no loop
  here uses that walk.
- **Willows.** Today's Vinewood has a willow pond west of the village; the counterpart has no
  willows. The pond can stay as scenery, or go, but no loop needs it.
- **Overlap.** The jungle mine is closer to Hidden Kraal (#330), and the bronze dragon dungeon is
  Brimharbour's (#329). This sheet lists both because the wiki ties them to Tai Bwo Wannai's
  routes; one sheet should own each.
- **Sizing table corrections** (`README.md`, Vinewood row):
  - Loops (first guess) "~2: the hardwood grove": closer to **10**, two strong (the grove, the
    Cleanup) and eight small (anvil with shop bars, calquat patch, spiders to the fires,
    chickens and shop karambwan at the fires, karambwanji, graahk pits, the jungle mine,
    seaweed), plus the dragon side door.
  - Buildings now "6" is right for Driftmoor (store and five homes). The counterpart has
    **nine** (`Tai_Bwo_Wannai.md`, Buildings), four of them stilt huts joined by ladders and
    bridges, plus the grove fence and gate.
  - Banks (0) and agents (1) are right.
