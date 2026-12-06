# Rimwick (Rimmington)

Loop sheet for #304. OSRS names appear here only; game content stays original.

Wiki paths are in the local copy (`../osrs-wiki-local/pages/wiki/`). The copy has no map
coordinates, so every coordinate below comes from the live wiki's map tags (the `{{Map}}` and
location-table entries in each page's wikitext, fetched 2026-12-06). Leg lengths are OSRS steps
(a diagonal counts as one tile, so a straight walk is `max(|dx|, |dy|)`), worked out from those
coordinates. Where the walk has to bend round a pit edge, fence, wall or door, the extra tiles are
my estimate and the leg is marked **(est.)**. A leg marked **(wiki)** is a number the wiki prints.

## Counterpart street plan

Rimmington is a small open village on the south-west coast of Asgarnia, with no walls and no
square. Its centre is a crossroads with the well (2956, 3214). The general store (2949, 3215),
with the note merchant beside it, sits on the west side. The crafting shop (2946-2953,
3202-3209) is south of the general store, and the archery shop (2957-2964, 3204-3207) is east of
the crafting shop, so three shop fronts face the crossroads from the west and south. The family
house with the range (around 2963-2967, 3209-3217) and the witch's cottage (2968, 3206) stand to
the east, and the chemist's house (2932, 3210) stands apart to the west. The house portal
(2953, 3224) faces the lane north of the well. One road leaves north past the mine and the
cabbage field towards the crossroads under Falador's south wall and the Crafting Guild. Another
leaves east across the fields to Port Sarim. A lane runs west to the jetty on the west shore
(Captain Barnaby, 2916, 3225). The edges are deliberate but open: willows and the shore to the
south, yews and a bush patch to the north-west, a wheat patch east of the family house, and the
big mine pit to the north-east. Oaks stand in two clusters of four, north and east of the village.
The village outline (2906-2991, 3188-3263) is about 85 x 75 tiles, mine included.

Refs: `Rimmington.md` (Locations, Skill training spots, Spawns), `Rimmington_mine.md`,
`Well.md`, `Rimmington_General_Store.md`, `Rommik's_Crafty_Supplies..md`, `Phials.md`,
`Oak_tree.md`. The road description is read off the live wiki map. The 2005 graphics update
(Changes table) removed the old path to the Port Sarim jail.

## Loops

Rimmington has no bank. Nearly every loop here is "drop it, or walk a long way to a bank", and
that trade-off is the town's identity. The nearest banks are the Port Sarim deposit box on the
Entrana dock (3045, 3234; a second one on the south docks at 3029, 3210 serves Sailing), Falador
west bank (doorway taken as 2947, 3359) and Draynor bank (about 3092, 3243). The Crafting Guild
bank chest (2936, 3280) is closer, but it is members-only and needs the hard Falador Diary or 99
Crafting.

### Mining: Rimmington mine to a bank (or drop)

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: mine pit, 5 copper, 2 tin, 6 iron, 2 clay, 2 gold (centre 2978, 3239) | `pages/wiki/Rimmington_mine.md` |
| B | bank: Port Sarim deposit box, Entrana dock (3045, 3234) | `pages/wiki/Bank_Deposit_Box.md` |
| C | bank: Falador west bank (2947, 3359) | `pages/wiki/Falador_west_bank.md` |
| D | bank: Draynor bank (about 3092, 3243) | `pages/wiki/Draynor_Village.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 70 | **(est.)** coordinates: straight walk 67, plus about 3 to climb out of the pit's east side |
| A to C | 122 | **(est.)** coordinates: 71 north to Falador's south gate (about 2965, 3310), then 49 through the west streets, plus about 2 |
| A to D | 120 | **(est.)** coordinates: straight walk 114, plus the road bend through Port Sarim |

Notes: free-to-play. The mine has no aggressive monsters (`Rimmington_mine.md`), which is its
appeal. Rock coordinates: copper 2976-2979, 3245-3248; tin 2984-2986, 3235-3237; iron 2968-2982,
3233-3242; clay 2986-2987, 3239-3240; gold 2975-2977, 3233-3234. Most players power-mine and
drop, or bank the ore at the deposit box. The deposit box is the closest "bank" and it lies east,
away from the village.

### Smithing / Crafting: gold ore to the Falador furnace

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 2 gold rocks, Mining 40 (2976, 3234) | `pages/wiki/Gold_rocks.md` |
| B | station: Falador furnace, south of the shield shop (about 2974, 3369) | `pages/wiki/Furnace.md`, `pages/wiki/Falador.md` |
| C | bank: Falador west bank (2947, 3359) | `pages/wiki/Falador_west_bank.md` |
| D | shop: crafting shop, sells the moulds (2946-2953, 3202-3209) | `pages/wiki/Rommik's_Crafty_Supplies..md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 135 | **(est.)** coordinates: 76 to Falador's south gate, then 59 to the furnace (furnace position estimated from the wiki text) |
| B to C | 40 | **(wiki)** `Furnace.md`, Locations table, Falador row: 40 tiles (12 seconds) |
| C to A | 125 | **(est.)** as the mining A to C leg, plus 3 to the gold rocks |
| D to A | 35 | **(est.)** coordinates: straight walk 32, plus the pit edge (D is a one-off visit for moulds) |

Notes: free-to-play. Before the Crafting Guild, these two rocks are the best way for free
players to get gold ore (`Rimmington_mine.md`). Smelting gives gold bars, and the moulds from the
crafting shop turn them into jewellery at the furnace.

### Construction: clay, the well and the house portal

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 2 clay rocks (2986, 3239) | `pages/wiki/Clay_rocks.md` |
| B | station: well, fills buckets for soft clay (2956, 3214) | `pages/wiki/Well.md`, `pages/wiki/Soft_clay.md` |
| C | station: house portal (2953, 3224) | `pages/wiki/Portal_(Player-owned_house).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 32 | **(est.)** coordinates: straight walk 30, plus about 2 out of the pit's south-west side |
| B to C | 10 | coordinates: straight walk, open ground |
| C to A | 35 | **(est.)** coordinates: straight walk 33, plus about 2 down into the pit |

Notes: members-only. The wiki names this loop (`Rimmington_mine.md`): clay mined here, made into
soft clay at the well, and used in a house in Rimmington for Construction.

### Prayer: noted bones, the note merchant and the house altar

| Point | Station or source | Wiki page |
|---|---|---|
| A | shop: note merchant, un-notes items for 5 coins each (2950, 3215) | `pages/wiki/Phials.md` |
| B | station: house portal; inside it a gilded altar with both burners lit gives 350% Prayer XP (2953, 3224) | `pages/wiki/Portal_(Player-owned_house).md`, `pages/wiki/Gilded_altar.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 9 | coordinates: straight walk |
| B to A | 6 | coordinates: leaving the house puts you at 2952, 3221, 6 tiles from the merchant |

Notes: members-only. The source is a stack of noted bones from the bank or the market, so the
loop never touches a bank. This is the loop the town is famous for (`Rimmington.md`, intro). The
walk from the portal to the altar depends on the house layout, so it is not a leg here.

### Woodcutting / Firemaking: willows and oaks, cut and burn or sell

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: willows behind the shops (2961-2973, 3193-3199; two more at 2990, 3184-3189) | `pages/wiki/Willow_tree.md` |
| A2 | resource node: oaks, two clusters of four, north and east of the village (no coordinates in the copy or the wikitext) | `pages/wiki/Oak_tree.md` |
| B | shop: general store, buys and sells willow logs (2949, 3215) | `pages/wiki/Rimmington_General_Store.md` |
| C | bank: Port Sarim deposit box (3045, 3234) | `pages/wiki/Bank_Deposit_Box.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 20 | coordinates: willow centre (2966, 3195) to the store, straight walk |
| A to C | 82 | **(est.)** coordinates: straight walk 79, plus about 3 round the archery shop's garden |
| A burn in place | 0 | cut a full inventory, then burn it beside the trees |

Notes: free-to-play. The wiki says these trees are unpopular for banking because the bank is
far. Cutting a full inventory and burning it here works, but there is no straight line long
enough to burn 27 logs in one run (`Rimmington.md`, Skill training spots). Keep that quirk: the
burn line breaks against the shop gardens. The oak positions are a guess until someone reads
the live map.

### Woodcutting: the four yews

| Point | Station or source | Wiki page |
|---|---|---|
| A | resource node: 4 yews north-west of the general store (2933, 3233), (2934, 3225), (2935, 3229), (2940, 3232) | `pages/wiki/Yew_tree.md` |
| B | bank: Port Sarim deposit box (3045, 3234) | `pages/wiki/Bank_Deposit_Box.md` |
| C | bank: Falador west bank (2947, 3359) | `pages/wiki/Falador_west_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to B | 112 | **(est.)** coordinates: yew centre (2936, 3230), straight walk 109, plus going round the village |
| A to C | 132 | **(est.)** coordinates: straight walk 129, plus the road bend at the crossroads |

Notes: free-to-play, Woodcutting 60. A quiet yew spot that people use when the yews near a bank
are crowded. Most cut and burn, or drop.

### Farming: the bush patch

| Point | Station or source | Wiki page |
|---|---|---|
| A | farming patch: bush patch with the gardener (2940, 3221) | `pages/wiki/Bush_patch.md`, `pages/wiki/Taria.md` |
| B | station: house portal arrival point (2952, 3221) | `pages/wiki/Portal_(Player-owned_house).md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| B to A | 12 | coordinates: straight walk (gardener position from `Taria.md`'s map tag) |

Notes: members-only. One stop on a farm run. Players arrive by house teleport, check and plant,
and leave by teleport. The tool leprechaun stands by the patch.

### Combat / Herblore secondaries: the peninsula goblins and the grass spawns

| Point | Station or source | Wiki page |
|---|---|---|
| A | monster drop: 10 level-28 hobgoblins on the peninsula; root drop about 1 in 6 (2905-2920, 3266-3295, centre about 2911, 3283) | `pages/wiki/Hobgoblin.md`, `pages/wiki/Hobgoblin_Peninsula.md`, `pages/wiki/Limpwurt_root.md` |
| A2 | resource node: 3 snape grass spawns (2906, 3297), (2907, 3295), (2917, 3274) | `pages/wiki/Snape_grass.md`, `pages/wiki/Rimmington.md` (Spawns) |
| B | bank: Crafting Guild bank chest, gated (2936, 3280) | `pages/wiki/Crafting_Guild.md` |
| C | bank: Falador west bank (2947, 3359) | `pages/wiki/Falador_west_bank.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| A to A2 | 14 | coordinates: peninsula centre to the north spawn, straight walk |
| A to B | 30 | **(est.)** coordinates: straight walk 25, plus going round to the guild door |
| A to C | 85 | **(est.)** coordinates: straight walk 76, plus the narrow peninsula neck and the crossroads |

Notes: hobgoblins are free-to-play, snape grass is members-only. The peninsula has safespots, and
sand can be collected there too (`Rimmington.md`). Players kill hobgoblins for the roots and pick
up the grass while they respawn.

### Crafting Guild loops (neighbour place: Driftmoor's Crafters' Guild)

The wiki lists the Crafting Guild among Rimmington's buildings. Driftmoor builds it as its own
place, the Crafters' Guild (`fn crafters_guild`, atlas 2933, 3285), and no loop sheet ticket
covers it. I list its loops here so they aren't lost; the owner decides who builds them.

| Point | Station or source | Wiki page |
|---|---|---|
| G1 | monster drop: 10 cows in the pen on the guild's west side (2917-2936, 3269-3289) | `pages/wiki/Cow.md`, `pages/wiki/Crafting_Guild.md` |
| G2 | station: tanner, guild 1st floor (guild centre 2932, 3281) | `pages/wiki/Tanner_(Crafting_Guild).md` |
| G3 | bank: bank chest, members, needs the hard Falador Diary or 99 Crafting (2936, 3280) | `pages/wiki/Crafting_Guild.md` |
| G4 | resource node: guild mine, 7 gold, 6 silver, 6 clay (2937-2943, 3276-3285) | `pages/wiki/Crafting_Guild_mine.md` |
| G5 | station: 4 potter's wheels (2935-2938, 3289-3291) and the pottery oven (2929, 3292) | `pages/wiki/Potter's_Wheel.md`, `pages/wiki/Pottery_Oven.md` |

| Leg | OSRS tiles | How measured |
|---|---|---|
| G1 to G2 | 15 | **(est.)** coordinates: pen centre (2925, 3280) to the guild, plus the door and the stairs |
| G4 to G3 | 5 | coordinates: straight walk from the rocks to the chest |
| G4 to G5 | 10 | **(est.)** coordinates: rocks to the wheels through the guild's east door, via the sink |
| G5 wheel to oven | 8 | coordinates: straight walk |

Notes: guild entry needs Crafting 40 and a brown apron. The wiki calls the cows-to-tanner loop
"the closest tanner to any cows in the game". There are also 2 spinning wheels on the 1st floor
(2934-2936, 3287-3288), but no wool source nearby.

### Not loops

The range in the family house (about 2965, 3212, estimated from the item spawns in that house)
has no raw food source in the village. The cabbage and onion field (2946-2954, 3256-3260) by
Melzar's Maze and the wheat patch (2976-2982, 3214-3219) are pick-ups for quests. The rats in the
archery shop serve a quest. None of these makes a skilling loop. The sheet lists them so the
build keeps them as set dressing.

## Loop gaps

Checked against `driftmoor-core` (`world.rs` ObjectKind, `combat.rs` NpcKind, `creatures.rs`
Cr, `types.rs` ItemId, `rules/`) on 2026-12-06.

- **Bank deposit box** object: none exists; only `BankBooth`. Needed for the mining, willow and
  yew legs to Saltmouth's pier (shared with the Saltmouth sheet, #303).
- **Gold rocks, gold ore, gold bar, jewellery moulds**: none exist. Needed for the gold to furnace
  loop and the guild mine.
- **Clay rocks, clay, soft clay** (bucket of water on clay): none exist. `Well` and
  `BucketOfWater` already work, and the well fills buckets only, as in OSRS. Needed for the
  Construction clay loop and pottery.
- **Potter's wheel and pottery oven**: none exist (the spec already lists them). Guild pottery loop.
- **Spinning wheel**: none exists (the spec already lists it). Guild 1st floor.
- **Silver rocks**: none exist. Guild mine.
- **Yew trees and yew logs**: none exist (`Tree`, `OakTree`, `WillowTree` only). Yew loop.
- **House portal, player-owned house and an altar with burners**: none exist. Driftmoor's
  Construction is building plots for a buyer (`rules/construction.rs`). Player houses are an
  OSRS mechanic, not RS3, but they are a big system; the owner should decide whether Rimwick
  gets an original Prayer loop instead. Prayer and Construction loops.
- **Note merchant** (un-notes items for a fee): none exists. Notes exist in the economy, but no
  NPC un-notes them. Prayer loop.
- **Bush patch, bush seeds, berries, a gardener NPC and a tool leprechaun**: only
  `FarmingHerbPatch` exists. Farming loop.
- **Hobgoblin-type monster**: `NpcKind::Goblin` exists, but no level-28 larger goblin creature.
  It needs an original name. Also its root drop (Herblore secondary) and a **snape grass**-type
  ground spawn: neither item exists. Peninsula loop.
- **Bank chest with a gate** (achievement diary or skill 99): Driftmoor has no diaries. The guild
  chest needs a gate the owner picks (for example a Crafting level), or no chest at all.
- **Tanner inside the guild**: `NpcKind::Tanner` exists; it only needs placing (no gap).
- Already present, no gap: copper, tin and iron rocks; willows and oaks; well; general store;
  cooking range; cows; burying bones; firemaking.

## Bot chatter

Lines only, in the voice of `driftmoor/docs/bot-chatter.md`. They use Driftmoor names (Saltmouth
for Port Sarim, Whitehold for Falador, the Crafters' Guild), never OSRS ones.

Mining (mine to a bank):
- "no bank here, just drop it"
- "saltmouth pier box is closest, east"
- "whitehold bank is miles tbh"
- "at least nothing aggros in this pit"

Gold to the furnace:
- "only 2 gold rocks and someones on both"
- "furnace in whitehold, bank's right by it"
- "forgot the mould lol"
- "moulds from the shop south of the store"

Clay, the well and the house:
- "clay's on the far side of the pit"
- "well's in the middle of town, fill buckets there"
- "house portal is right by the well"

Prayer (note merchant and house altar):
- "guy by the store unnotes, 5gp each"
- "light both burners first"
- "unnote, house, altar, repeat"
- "ran out of coins for unnoting lol"

Willows, oaks and yews:
- "store buys willows if u dont wanna walk"
- "no room to burn a full inv here"
- "fire line ran into the fence lol"
- "yews nw of the store, usually empty"
- "bank's too far for yews tbh just burn"

Bush patch:
- "patch nw of town"
- "gardener'll watch it for u"

Peninsula goblins and grass:
- "big goblins on the spit drop roots"
- "grass spawns at the tip"
- "safespot behind the rocks"
- "got hit with 1 hp left lol"

Crafters' Guild (if it gets these loops):
- "need the apron to get in"
- "cows right by the guild, tanner upstairs"
- "chest inside is gated"

## Notes for the owner (sizing table and current build)

- **Sizing row**: the table's "~2 loops: the mine, drop or walk to a bank" is low. The
  counterpart has 8 loops in the village (mine to bank, gold to furnace, clay to the house,
  noted bones to the house altar, willows and oaks, yews, bush patch, peninsula goblins), plus 4
  at the neighbouring Crafting Guild. Most of the village loops need loop gaps filled first. Banks
  0 is right. One agent is still right if the guild stays a separate place.
- **Mine position**: Driftmoor's Rimwick mine sits north-west of the village
  (`asgarnia.rs`, "The mine north-west of the village"). The counterpart's mine is north-east,
  between the village and the Port Sarim road. The rebuild should move it.
- **Rock mix**: Driftmoor's mine has coal and no clay or gold. The counterpart has no coal, plus
  2 clay and 2 gold. The rebuild should copy the counterpart (5 copper, 2 tin, 6 iron, 2 clay,
  2 gold) once clay and gold exist.
- **Extras the counterpart lacks**: Driftmoor's Rimwick has net fishing spots on the shore and a
  chicken run. Rimmington has neither (no fishing at all). The owner decides whether they stay.
  They would make a fish-and-cook loop with the family-house range, which the counterpart doesn't
  have.
- **Crafting Guild ownership**: the guild's loops have no ticket. Suggest either folding them into
  Rimwick's build ticket or opening a small one.
