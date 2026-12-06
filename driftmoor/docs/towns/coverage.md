# Skill coverage, original loops, loop gaps and merge suggestions

Research output for #335 (spec #284), for owner approval at #336. Built from the 38 loop
sheets in this folder and the sizing table in [README.md](README.md). Terms (skilling loop,
source, original loop, loop gap, loop sheet) are from `CONTEXT.md`; scale follows ADR 3 (OSRS
tiles one-to-one inside a town). These are design notes, so they name OSRS places and things;
game content never does, and every in-game name for what is proposed here is still to be made up.

Distances are copied from the loop sheets and keep their quality marks: a plain number is a
wiki table or wiki text, "~" is a coordinate estimate (good to about 5 tiles), "guess" is a
guess. A round trip is the walk from the source to the store and back (or around the loop's
points once), with no teleports.

## 1. Skill coverage

Every skill in `Skill::ALL` (`driftmoor-core/src/types.rs`, 23 skills). "Best loop" is the
shortest honest round trip in any sheet, measured from the skill's real source: the monster
for drop-fed skills, the patch for Farming, the task master and task monsters for Slayer, the
shop or rock for what they supply. Where the shortest loop is a stand-still one, the best
loop that walks from a real source is given too. "Driftmoor today" says whether the loop can be
run in the current game or which gap (section 3) blocks it.

| Skill | Best loop (town, sheet) | Round trip | Source | Driftmoor today | Original loop |
|---|---|---|---|---|---|
| Attack, Strength, Defence | Warriors' Guild animated armour, bank to animator (Thornhold) | 16 (8 + 8) | monster (animated armour) | no: guild, animators, tokens (N, big minigames) | not needed |
| ↳ low level | Goblins, kill and bury (Grubtown) | 0 (next goblin ~9) | monster | yes | O5 adds a second one |
| Hitpoints | Trained with any combat loop above | as above | monster | yes | not needed |
| Ranged | Ranging Guild targets, judge to targets (Hemmerby sheet) | 16 (8 + 8) | shop (judge sells arrows) | no: guild has no Driftmoor place (owner) | O9 if the guild is not placed |
| ↳ without the guild | Any combat loop, arrows from the archery shop (Hearthcoast) | 0 to 32 | monster, shop | yes | |
| Magic | Bank-standing alchemy at the counter (Trading Post) | 0 | runes from shop or drops | no: High/Low Alchemy (Q) | not needed |
| ↳ walking | Teleport casting, restock at Seer's Rest bank (Camlorn) | 0 per cast; 78 per restock | runes | yes (teleports exist) | |
| Prayer | Goblins, kill and bury (Grubtown); villagers (Bogmoor, mean 16) | 0 (next goblin ~9) | monster drop (bones) | yes | O5, O8 add more |
| ↳ banked | Noted bones, note merchant, house altar (Rimwick) | 15 (9 + 6) | bank or market (noted bones) | no: house portal, note merchant (M) | |
| Slayer | Slayer cave to the south bank, master at the cave mouth (Grand Treehold) | ~44 (22 + 22, + ladder) | task master, task monsters | no: second master, cave (N) | not needed |
| Mining | Underground gem mine to its deposit chest (Hidden Kraal) | ~22 (11 + 11) | rocks | no: gem rocks, deposit chest (B, O) | not needed |
| ↳ low level | Port mine to the bank chest (Khazmouth) | ~24 (12 + 12) | rocks | no: bank chest (O) | |
| Smithing | Furnace and anvils by the south bank, bank to anvil (Crystalspire) | 16 (8 + 8) | bars from bank | partly: anvil exists, city layout does not | not needed |
| ↳ low level | West bank to the anvil building (Ashford, pilot) | 20 (10 + 10) | bars from bank | yes once rebuilt | |
| Fishing | Fishing Guild spots to its bank (Hemmerby sheet, Anglers' Guild) | ~30 to 34 (15-17 each way) | spots | no: cage and big-net spots (A) | not needed |
| ↳ low level | Net spots to the bank (Fenwick) | ~50 (24-26 each way) | spots | yes (net spots exist) | O6, O7 add more |
| Cooking | Cellar fire one tile from the banker (Thornhold); fire by the counter (Trading Post) | 2 (1 + 1) | raw food from bank | no: permanent fire, cellar banker (C, O) | not needed |
| ↳ from a source | Catch, cook at the fire, bank (Fenwick: 11 + 17 + ~25) | ~53 | spots | yes | O5, O6, O7 add more |
| Woodcutting | Oaks at the ladders to the south bank (Grand Treehold) | 10 (5 + 5, guess) | trees | partly: oaks exist, town not built | not needed |
| ↳ high level | Yews outside the south bank (Crystalspire) | 14 (7 + 7) | trees | no: yews (C) | |
| Firemaking | Fire line one tile from the counter (Trading Post) | 1 to the line, 27 along it, 1 to 12 back | logs from bank | yes once the bank is built | not needed |
| Fletching | Bank-standing logs (Fenwick, Trading Post) | 0 | logs from bank | yes | not needed |
| ↳ from a source | Willows to the bank (Fenwick) | ~36 (18 + 18) | trees | yes | |
| Crafting | Gold jewellery at the furnace beside the bank (Hidden Kraal) | 20 (10 + 10) | bars from bank | no: gold, moulds (B, D) | not needed |
| ↳ from a source | Hides to the tanner and back to the bank (Hollowmere) | ~56 to 60 | hides (drops) | partly: cowhide tanning exists | |
| ↳ flax | Flax, spinning wheel, bank (Grand Treehold: 8 + 35 + 26) | ~69 | flax plants | no: flax, spinning wheel (D) | |
| Herblore | Chaos druids in the agility dungeon to the bank (Yarrowfort: 16 + 26 each way) | ~84 + stairs | monster drop (herbs) | no: one herb, one potion, no herb monster near a bank (F, N) | **O1** |
| ↳ other sources | Herb plot by the bank (Hearthcoast, 29 each way, one harvest per growth); village druids (Druidmere, no bank: ~93 to Whitehold) | ~58 per harvest; ~200 | patch; monster | partly: herb patches exist | |
| Agility | Gnome course lap, start to start (Grand Treehold) | ~33 (lap) | course | no: obstacle course (I) | not needed |
| ↳ rooftops | Rooftop lap plus ~3 back (Hollowmere), 18 back (Fenwick) | lap + 3 to 18 | course | no: rooftop course, marks (I) | |
| Thieving | Tea stall, steal and drop (Ashford, members) | 0 | stall | no: tea stall (J) | not needed |
| ↳ banked | Vyres to the Sepulchre bank chest (Nightspire, level 82); wall safes to the cellar banker (Thornhold) | ~24; 26 | NPC, safe | no: pickpocketing, safes (J) | |
| Runebinding | Nature altar from the bank with both shortcuts (Hidden Kraal); air altar from the east bank (Whitehold, pilot) | ~120 (60 + 60); ~132 (66 + 66) | essence: a teleport to the essence mine | partly: air altar and essence cavern exist; essence needs a teleport | **O3** |
| Farming | Fruit tree patch at the bank door (Leafhaven) | ~16 (8 + 8) | patch | no: fruit tree patch (K) | not needed |
| ↳ herb patch | Herb plot north of town (Hearthcoast) | ~58 (29 + 29) | patch | yes (herb patches exist) | |
| Construction | Noted planks, note merchant, house portal (Rimwick; the wiki's level 1-40 method) | 15 (9 + 6) | bank or market (noted planks) | no: house portal, note merchant (M), owner decision | **O2** unless the house portal is approved |
| ↳ without a house | Contracts from the estate office (Ardenmoor: 20 + 13-30 + back); bank to house portal (Crystalspire, 40 each way) | ~75 to 90; 80 | planks from bank | partly: building plots exist (Millbrook yard) | |
| Hunter | Horned graahk pits from the fairy ring (Vinewood) | ~40 to 70 (20-35 each way) | creatures | no: pitfall (L), and it needs a fairy ring teleport | **O8**, plus O4 |
| ↳ on foot | Swamp lizards from the bank (Hollowmere, ~70 each way); hunter area to the fur trader (Skjoldvik, 120) | ~140; ~240 | creatures | no: net trapping (L) | |

**Skills that get an original loop by the ~60 tiles or teleport rule**: Herblore (~84, and no
herb monster near a bank in Driftmoor), Runebinding (~120 plus an essence teleport), Hunter
(needs a fairy ring, else ~140), and Construction (15 only with a house portal, which is an
owner decision; ~75 or more without). Ranged gets one only if the owner does not place the
Ranging Guild. Every other skill has a loop under 60 tiles in some sheet; most need a gap from
section 3 built first, which is the shared-mechanics phase's job, not an original loop's.

## 2. Original loops

Each loop below uses OSRS mechanics only (the wiki page that sets the rule is named) and none of
the RS3-only list in `CODING_STANDARDS.md`: no portable stations, no tool belt (pickaxe, chisel,
knife and traps are carried), no shop-bought gathered resources, no teleport you unlock by
visiting. Legs are set from a comparable loop in a sheet, never shorter. Every leg will go into
the town's loop sheet data (#285) like a counterpart loop, so the seam 1 and seam 2 tests check
it the same way.

Bots: each loop below is sources, a station or store, and walking, which is what the loop bot
(`driftmoor-core/src/bot_loops.rs`, #344) already runs: gather at the nearest source, make at
the station, bank at the store. Its work step (`LoopBot::work` in
`driftmoor/src/loop_sheet_tests.rs`) still only uses object points; points that are monsters or
NPCs (drops, shops, contractors) and laid traps need it extended, once, before O1, O2, O4, O5,
O8 and O9 pass seam 2. O3, O6 and O7 use object points only.

| # | Place | Skills | Level band | Round trip |
|---|---|---|---|---|
| O1 | Rotbridge | Herblore (Combat, Prayer) | low to mid | ~60, ~80 with the store |
| O2 | Rotbridge | Construction | low to mid | ~45 to 60 |
| O3 | Bogmoor | Runebinding (Mining, Crafting) | mid to high | ~150 per two inventories, no bank |
| O4 | Palmreach | Hunter (Ranged ammo) | mid | trap circuit; 50 to restock |
| O5 | Grubtown | Cooking, Prayer, combat | low | ~40 |
| O6 | Hemmerby | Fishing, Cooking | low to mid | 30 cook-and-drop; ~180 banked |
| O7 | Witchhaven | Fishing, Cooking | low to mid | ~67 |
| O8 | Tree Hollow | Hunter (Prayer, Cooking, feathers) | low | trap circuit; restock once a session |
| O9 | Camlorn | Ranged | any | 16 (only if the Ranging Guild is not placed) |

Every place the ticket names has at least one: Grubtown O5, Hemmerby O6, Witchhaven O7,
Bogmoor O3, Rotbridge O1 and O2, Palmreach O4. Tree Hollow (O8) and Camlorn (O9) are the theme
fits their sheets asked about. Camlorn's is conditional because its sheet is right that the
castle needs no loop of its own; it only becomes worth building if Ranged has no other home.

### O1 Rotbridge: herbs from the marsh druids, potions at the bank

Rotbridge's sheet asks for a low-level loop of OSRS length (its own loops start at level 61 to
76). Herblore has no herb source near any bank in Driftmoor. This puts one beside a bank.

| Point | Station or source | OSRS rule |
|---|---|---|
| A | Rotbridge bank (booths, exists) | |
| B | A ruined hamlet on the road north-west towards Bogmoor, held by low-level druids (combat about 13) that drop grimy herbs, herb seeds and a few runes | `Chaos_druid.md`: low-level humans "commonly killed for their frequent drops of herbs" |
| C | Rotbridge's store: vials of water, empty vials, pestle and mortar | `Vial_of_water.md`, shop locations (herb shops sell vials of water) |
| D | A swamp plant ground spawn at the hamlet's edge, a potion secondary, respawning on its own timer | `Snape_grass.md` (ground spawn, 30-tick respawn) |

| Leg | Tiles | Set from |
|---|---|---|
| A to B | 30 | Edgemere bank to the hill giants' trapdoor ~25; Whitehold east bank to the cows ~32; Yarrowfort bank to the chaos druids ~42 |
| B to D | 5 to 10 | Wellspring goats to the crusher ~25, shorter because the spawn is beside the source |
| B to A | 30 | as A to B |
| A to C | 10 | Wellspring bank to the herbalist ~19; Rotbridge's store sits by the bank |

Play: kill druids, clean herbs on the spot, pick the secondaries, bank; mix potions standing at
the bank with vials from the store (the OSRS bank-standing Herblore method). Bones are buried in
place (Prayer). Bots: walk, attack, loot, pick up, bank, buy: all existing Commands. Needs gaps
F1 (more herbs and potions), F4 (secondary spawn) and N (the druid monster with its drop
table; Driftmoor's `DRUID` table in `creatures.rs` already drops sagewort and seeds).

### O2 Rotbridge: rebuilding the ruined houses on contract

Rotbridge is a ruined refugee town; rebuilding it is the theme its sheet hints at ("salvaging
the ruins"). Construction is over 60 tiles everywhere unless the owner approves a house portal.

| Point | Station or source | OSRS rule |
|---|---|---|
| A | Rotbridge bank (booths): planks and nails | |
| B | A contractor beside the bank who hands out a contract for one ruined house | `Mahogany_Homes.md`: a contractor assigns a house; tiers by Construction level (1, 20, 50, 70) |
| C | Ruined houses round the town, each with building plots (Driftmoor's `BuildingPlot`) | `Mahogany_Homes.md`: build or repair the listed furniture, then speak to the owner |

| Leg | Tiles | Set from |
|---|---|---|
| A to B | 5 | Mahogany Homes contractors stand in the town; Whitehold contract office ~22 from the east bank is the long case |
| B to C | 13 to 30 | Ardenmoor estate office to the houses 13 to 30; Whitehold office to houses 10 to 60 |
| C to A | ~25 | back to the bank for the next set of planks |

Bots: walk, talk to the contractor, build on a plot, bank. Needs gap M3 (contracts) and a plank
source (M4, sawmill operator; planks are not sold as a gathered resource). The existing
Millbrook builder's yard keeps working as is.

### O3 Bogmoor: dense stone, the bog altar and the chapel binding altar

Bogmoor's sheet says its only loops are one big minigame (section 3, big minigames) or kill and
bury. Runebinding needs an essence teleport everywhere. This copies the one OSRS Runecraft
loop that needs neither a bank nor a teleport: the Arceuus dense essence loop.

| Point | Station or source | OSRS rule |
|---|---|---|
| A | Dense stone outcrop in the swamp north-east of the village (two stones that take turns to deplete) | `Dense_runestone.md` (two versions: dense and depleted), `Dense_essence_mine.md` |
| B | The bog altar by the broken chapel: using blocks on it turns them dark | `Dark_Altar.md` (Venerate) |
| C | A binding altar south of the village for the rune Driftmoor sets there (the owner picks the tier) | `Blood_Altar.md`, `Pay-to-play_Runecraft_training.md` (Arceuus method) |

| Leg | Tiles | Set from |
|---|---|---|
| A to B | ~48 | live wiki map pins: dense essence mine (1764, 3853) to the Dark Altar (1716, 3883) |
| B to C | ~54 | Dark Altar to the Blood Altar (1717, 3829) |
| C to A | ~47 | Blood Altar back to the mine |

Play (the wiki's own order): mine an inventory, venerate it, chisel the dark blocks into
fragments while walking back, mine a second inventory, venerate, walk to the binding altar and
bind both. Pickaxe and chisel stay in the inventory; dense and dark-fragment items cannot be
banked (`Dense_essence_block.md`), so there is nothing to bank. Gives Runebinding, Mining and
Crafting XP. Bots: mine, use item on object, use chisel on item, walk: existing Commands plus
one "use item on object" step. Needs gap H5.

### O4 Palmreach: box traps on the jungle path

Palmreach's sheet asks for a reason for low and mid levels to visit; the town stays bankless.
Driftmoor already has box traps (sold at Crystalspire) and a stackable prey, the sparkhopper
(`rules/hunter.rs`, `items.rs`), so this is a placement, not a new mechanic.

| Point | Station or source | OSRS rule |
|---|---|---|
| A | Palmreach general store, also selling box traps | `Box_trap.md`: bought from hunter shops |
| B | The jungle path west of the store, where the monkeys and snakes stand today: a trapping ground of sparkhoppers | `Box_trap.md` ("Multiple traps": more traps with level), `Chinchompa_(Hunter).md` (stackable catch, no banking) |

| Leg | Tiles | Set from |
|---|---|---|
| A to B | ~25 | Palmreach sheet: store to the snakes 16-30 (mean 24), to the monkeys 26-32 (mean 29) |
| trap to trap | 1 to 3 | traps laid side by side, as OSRS chinchompa hunters do |
| B to A | ~25 | only to buy traps or sell the catch |

The catch stacks, so the loop has no store leg, like OSRS chinchompas. Bots: lay trap, wait,
check, re-lay: the Hunter Commands that exist. Needs only placement (P) and the store's stock.

### O5 Grubtown: boars to the fire that never goes out

Grubtown's sheet suggests "making the fire part of a cooking loop by adding a raw food source
within a normal leg (about 15 to 30 tiles)". This does that with an OSRS monster.

| Point | Station or source | OSRS rule |
|---|---|---|
| A | A boar wood at the village edge: level 5 and 7 boars that always drop bones and raw boar meat | `Boar.md` (free-to-play; "Boars will now always drop raw boar meat alongside bones") |
| B | Grubtown's fire that never goes out | Grubtown sheet: the eternal fire in the counterpart |

| Leg | Tiles | Set from |
|---|---|---|
| A to B | 20 | Whitehold cows to the south gate ~22; the Grubtown sheet's 15 to 30 for a kill-to-cook leg |
| B to A | 20 | as A to B |

Play: kill, bury the bones on the spot, carry the meat to the fire, cook, eat or drop; the bank
is Whitehold's, ~145 away, and nobody walks it (as at the counterpart). Bots: attack, loot,
bury, use item on fire. Needs gaps C5 (permanent fire) and N (boar).

### O6 Hemmerby: bait fishing on the contest shore

Hemmerby's sheet: the contest spots are quest-only with 0 XP, and the range house has no source.
Its suggestion is rod or bait fishing on the contest shore with the range house as the cook stop.

| Point | Station or source | OSRS rule |
|---|---|---|
| A | Rod spots (bait for the low tier, lure for the next) on the contest shore, apart from the contest pegs | `Rod_Fishing_spot_(lure,_bait).md` |
| B | Hemmerby's range house (exists) | `Range.md` |
| C | Hemmerby's tackle shop: rods, bait, feathers (exists; add bait and feathers if missing) | fishing shops sell bait and feathers |
| D | The Anglers' Guild bank, the counterpart's nearest bank | Hemmerby sheet |

| Leg | Tiles | Set from |
|---|---|---|
| A to B | 15 | Hemmerby sheet: contest spots to the pipes 18, to the judge 8; Lumbridge river spots to the castle range ~47 is the long case |
| B to A | 15 | as A to B |
| B to D | ~80 | Hemmerby sheet: range house to the guild bank about 80 |
| D to A | ~85 | as above plus the shore |

Two honest choices, as at Barbarian Village (spots to Edgeville bank ~65): cook and drop (30
round trip) or bank (~180). Bots: fish, cook, drop or bank. Needs gap A1 (rod spots).

### O7 Witchhaven: jetty fishing, the utility-home range, a deposit box

Witchhaven's sheet suggests exactly this: "a working range in the derelict utility home, bait
or cage spots within a normal 15 to 30 tile leg, a deposit box on the jetty".

| Point | Station or source | OSRS rule |
|---|---|---|
| A | Spots off the shore by the jetty: small net and bait for low levels, cage for 40 | `Fishing_spot_(small_net,_bait).md`; cage spots as in the Hearthcoast sheet |
| B | Range in the utility home | `Range.md` |
| C | Deposit box at the head of the jetty | `Bank_Deposit_Box.md` (Port Sarim's jetty box is the model) |

| Leg | Tiles | Set from |
|---|---|---|
| A to B | 22 | Hearthcoast net spot to the range 22 (guess in that sheet) |
| B to C | 17 | Hearthcoast range to the bank 17 (`Range.md`) |
| C to A | 28 | Hearthcoast bank to the near spot 28 |

The Catherby shape at hamlet scale; the platform loop by boat stays as the counterpart's.
Bots: fish, cook, deposit. Needs gaps A2, A3 (bait and cage) and O1 (deposit box).

### O8 Tree Hollow: bird snares by the river

Tree Hollow's sheet calls the village close to loopless and suggests a theme fit. Hunter's
best loop needs a fairy ring, so a low-level, no-bank Hunter loop goes here, outside the maze
by the willows and the fruit tree patch.

| Point | Station or source | OSRS rule |
|---|---|---|
| A | Tree Hollow's store, also selling bird snares | `Bird_snare.md` |
| B | Snaring ground on the riverbank by the fruit tree patch: small birds (level 1 and up) that leave bones, raw bird meat and 5 to 10 feathers | `Crimson_swift.md` (bones, raw bird meat, red feathers, always) |
| C | A fire lit on the spot from the willow logs there | Tree Hollow sheet: willows 4 tiles from the patch |

| Leg | Tiles | Set from |
|---|---|---|
| snare to snare | 2 to 4 | snares laid in a small circuit |
| B to C | 0 to 3 | fire lit beside the snares |
| A to B | ~60 | once a session: store out through the maze to the patch (Tree Hollow sheet: spirit tree to the patch 62) |

Play: bury bones (Prayer), cook the meat (Cooking), keep the feathers (they stack; fishing and
fletching use them). No bank leg, as in OSRS bird snaring. Bots: lay snare, wait, check, bury,
cook. Needs gap L1 (bird snare) and the river and willows (kingdom note in section 5).

### O9 Camlorn: the castle archery yard (only if the Ranging Guild is not placed)

| Point | Station or source | OSRS rule |
|---|---|---|
| A | Archery targets in the castle yard | `Archery_target.md`, `Ranging_Guild.md` |
| B | A judge who sells 10 arrows a round for coins and pays out tickets | `Ranging_Guild.md`: 200 coins for 10 bronze arrows, scored 0 to 1,000 points |

| Leg | Tiles | Set from |
|---|---|---|
| B to A | 8 | Hemmerby sheet: judge to targets 8 |
| A to B | 8 | as above |
| castle gate to B | ~15 | Camlorn sheet: gate to the altar ~25, to the fountains 7 |

Bots: buy, shoot at target, repeat. Needs gap I6 (archery targets and tickets).

### Not proposed

- **Edgemere, Yarrowfort, Rimwick, Crystalspire, Hollowmere, Leafhaven, Druidmere**: their
  sheets offer a Driftmoor extra as a possible original loop (a monastery herb patch, a net
  pier, net spots, a canal). Those are listed under "Extras" in section 5; none fills a skill
  hole that the loops above leave open.
- **Vinewood and Leafhaven** sheets say no original loop is needed; agreed.
- **Bogmoor's shade pyres** are the counterpart's own loop (a minigame), not an original one;
  they stay in the big-minigame list.

## 3. Loop gaps

One list, deduplicated across all 38 sheets and the original loops above. Each gap names every
town whose loop needs it. **Pilot** marks the pilot towns that need it (M Millbrook, A Ashford,
W Whitehold); those come first. Groups are meant to become one mechanic ticket each in #338,
except where a row says otherwise. "O#" means an original loop from section 2.

### A. Fishing

| Gap | Towns | Pilot |
|---|---|---|
| A1 Rod spots, lure and bait (trout, salmon, pike); fly fishing rod, rod, bait, feathers | Millbrook, Edgemere (Raiders' Camp spots), Seer's Rest, Ardenmoor, Hidden Kraal, Grand Treehold, Hearthcoast, Skjoldvik, Hemmerby (O6) | M |
| A2 Bait option on small net spots (sardine, herring) | Millbrook, Saltmouth, Fenwick, Sandport, Witchhaven (O7), Palmreach, Hearthcoast, Skjoldvik | M |
| A3 Cage and harpoon spots (lobster, tuna, swordfish); lobster pot, harpoon | Hearthcoast, Palmreach, Saltmouth (via Palmreach), Skjoldvik, Hemmerby (Anglers' Guild), Witchhaven (O7) | |
| A4 Big net and harpoon spots (mackerel, cod, bass, shark); big net | Hearthcoast, Skjoldvik, Rotbridge, Hemmerby (Anglers' Guild) | |
| A5 Spots that move | Hearthcoast, Grand Treehold, Skjoldvik | |
| A6 Karambwan, karambwanji (stackable net spot), karambwan vessel | Vinewood, Palmreach, Brimharbour | |
| A7 Fishing shops: buys raw fish (fish monger), sells harpoons, pots, bait, a full tackle stock | Hearthcoast, Skjoldvik, Saltmouth, Palmreach, Witchhaven, Hemmerby (O6) | |

### B. Mining, ores and bars

| Gap | Towns | Pilot |
|---|---|---|
| B1 Gold rocks, ore, bar | Edgemere, Rimwick, Saltmouth, Sandport, Hidden Kraal, Ghostharbour, Wellspring, Palmreach (Emberpeak), Brimharbour, Deephammer, Crystalspire, Grand Treehold | |
| B2 Silver rocks, ore, bar | Ashford, Edgemere, Rimwick, Sandport, Hidden Kraal, Skjoldvik, Ghostharbour, Deephammer, Crystalspire, Grand Treehold, Vinewood | A |
| B3 Clay rocks, clay, soft clay (well or fountain) | Ashford, Rimwick, Saltmouth, Yarrowfort, Khazmouth, Skjoldvik, Ardenmoor, Nightspire, Crystalspire, Grand Treehold | A |
| B4 Mithril and adamantite (and runite) rocks, ores, bars | Millbrook, Whitehold, Edgemere, Thornhold, Yarrowfort, Khazmouth, Sandport, Skjoldvik, Rotbridge, Nightspire, Deephammer, Crystalspire, Grand Treehold, Leafhaven, Vinewood | M, W |
| B5 Gem rocks, uncut gems, chisel and gem cutting | Hidden Kraal, Thornhold (gems from safes), Nightspire, Trading Post, Crystalspire | |
| B6 Second essence teleporter; the portal returns you to whoever sent you (`essence_mine::RETURN` is hard-wired to Millbrook) | Ashford, Yarrowfort, Ardenmoor, Grand Treehold | A |
| B7 Mining Guild: level 60 gate, its bank chest, richer rocks | Whitehold | W |
| B8 Coal trucks (store 120 coal, empty at the far end) | Seer's Rest | |
| B9 Coal bag | Deephammer | |
| B10 Shard essence mine with a moving active rock | Nightspire | |
| B11 Superheat (optional) | Khazmouth | |

### C. Woodcutting, Firemaking, Fletching

| Gap | Towns | Pilot |
|---|---|---|
| C1 Yew trees and logs | Millbrook, Ashford, Whitehold, Edgemere, Trading Post, Rimwick, Hearthcoast, Seer's Rest, Camlorn, Ghostharbour, Grand Treehold, Crystalspire | M, A, W |
| C2 Maple trees and logs; maple and yew Firemaking | Seer's Rest, Camlorn, Skjoldvik | |
| C3 Magic trees | Grand Treehold, Leafhaven, Crystalspire | |
| C4 Teak and mahogany; a fenced grove behind a paid gate | Vinewood, Crystalspire | |
| C5 Permanent fires (never go out) | Edgemere (Raiders' Camp), Thornhold, Khazmouth, Vinewood (2), Skjoldvik (longhall firepit), Grubtown (O5) | |
| C6 Longbows (maple, yew), darts, arrowtips past bronze in a shop | Trading Post, Hearthcoast, Seer's Rest, Skjoldvik | |
| C7 Sawmill operator (logs to planks for a fee) | Ashford, Crystalspire, Rotbridge (O2 plank source) | A |
| C8 Hollow trees and bark | Ghostharbour | |
| C9 Never-depleting tree and stakes | Nightspire | |
| C10 Canoe station | Tree Hollow | |

### D. Crafting

| Gap | Towns | Pilot |
|---|---|---|
| D1 Spinning wheel | Millbrook, Whitehold, Rimwick, Seer's Rest, Camlorn, Witchhaven, Sunhollow, Grand Treehold, Leafhaven, Skjoldvik, Crystalspire | M, W |
| D2 Flax plants; bow strings from flax (then drop the shop's bow strings) | Seer's Rest, Camlorn, Sunhollow, Grand Treehold, Leafhaven, Skjoldvik | |
| D3 Sheep shearing, shears, raw wool (and fix ball of wool stacking) | Millbrook, Leafhaven | M |
| D4 Potter's wheel and pottery oven | Rimwick (Crafters' Guild), Ardenmoor, Skjoldvik, Nightspire | |
| D5 Molten glass chain: sand pit and bucket of sand, seaweed, soda ash, glassblowing | Edgemere, Ghostharbour, Skjoldvik, Yarrowfort, Crystalspire, Vinewood | |
| D6 Gold and silver jewellery and moulds at a furnace; a crafting shop selling moulds | Edgemere, Rimwick, Sandport, Hidden Kraal, Ghostharbour, Skjoldvik, Deephammer | |
| D7 Tanning past cowhide (hard leather, dragonhide); a second tanner | Sandport, Hollowmere, Hemmerby (if the Ranging Guild joins it) | |
| D8 Chisel recipes for stone (limestone to bricks) | Bogmoor | |
| D9 Loom | Crystalspire | |
| D10 Crystal shards and singing bowl | Crystalspire | |

### E. Cooking

| Gap | Towns | Pilot |
|---|---|---|
| E1 Range burns less than a fire; a quest-gated better range | Millbrook | M |
| E2 Wheat field, mill hopper, flour bin, bread | Millbrook | M |
| E3 Raw chicken and other raw meat drops | Millbrook, Ghostharbour, Vinewood | M |
| E4 Two-ingredient cooking (wine, pizza, pies; jug of wine) | Trading Post, Fenwick, Dunerest | |
| E5 Milking cows and a dairy churn (butter, cream, cheese) | Yarrowfort, Skjoldvik, Crystalspire | |
| E6 Gnome cooking (dough, moulds, spice, dishes); swamp toads and king worms | Grand Treehold | |
| E7 Brewing (vat, yeast, malt, hops, timer) | Ghostharbour, Deephammer, Rotbridge | |
| E8 Mystery meat; spider on a stick | Nightspire; Vinewood | |
| E9 Sink as a water source | Yarrowfort, Deephammer | |

### F. Herblore

| Gap | Towns | Pilot |
|---|---|---|
| F1 More herbs and potions than sagewort and attack potion (energy, strength, combat...) | Druidmere, Trading Post, Wellspring, Crystalspire, Tree Hollow, Rotbridge (O1) | |
| F2 Pestle and mortar; crushed secondaries (goat horn dust, chocolate dust); eye of newt as a shop secondary | Druidmere, Wellspring, Crystalspire | |
| F3 Paid herb services: cleaning, unfinished potions, decanting; crusher NPC | Wellspring, Trading Post | |
| F4 Secondary ground spawns (snape-grass type) and root drops (limpwurt type) | Rimwick, Witchhaven, Tree Hollow, Rotbridge (O1) | |

### G. Prayer

| Gap | Towns | Pilot |
|---|---|---|
| G1 Bones used on an altar | Druidmere | |
| G2 Vile-ashes type drop and scattering | Witchhaven | |
| G3 Prayer statue that costs HP; vampyre dust and brazier | Nightspire | |

### H. Runebinding

| Gap | Towns | Pilot |
|---|---|---|
| H1 Earth altar (ruins, talisman or tiara entry) | Ashford | A |
| H2 Water altar | Millbrook | M |
| H3 Air altar moved south of town with talisman entry (exists, wrong place) | Whitehold | W |
| H4 Fire altar; nature altar | Sandport; Hidden Kraal | |
| H5 Dense stone, venerating altar, chisel to fragments, binding without a bank | Bogmoor (O3) | |

### I. Agility

| Gap | Towns | Pilot |
|---|---|---|
| I1 Rooftop course (ordered obstacles, failures that hit, lap end) and marks of grace | Ashford, Whitehold, Fenwick, Seer's Rest, Ardenmoor, Sandport, Dunerest, Hollowmere, Skjoldvik, Crystalspire (no marks there) | A, W |
| I2 Ground course with upper-floor obstacles and a lap bonus | Grand Treehold | |
| I3 Shortcut kinds: pipe, wall climb, rope wall climb, cliff grapple, stepping stones, trellis, under-wall tunnel, fence vault, rope swing | Druidmere, Hearthcoast, Hidden Kraal, Wellspring, Yarrowfort, Rotbridge, Nightspire, Brimharbour | |
| I4 Werewolf course and skullball | Hollowmere | |
| I5 Agility pyramid | Sunhollow (also near Wellspring) | |
| I6 Archery targets, judge and tickets | Hemmerby (Ranging Guild, if placed), Camlorn (O9) | |

### J. Thieving

| Gap | Towns | Pilot |
|---|---|---|
| J1 Pickpocketing, with stun on failure (men, women, guards, knights, watchmen, master farmer for seeds, bandits, elves, vyres, citizens) | Millbrook, Whitehold, Fenwick, Seer's Rest, Ardenmoor, Yarrowfort, Sandport, Skjoldvik, Dunerest, Nightspire, Leafhaven, Crystalspire | M, W |
| J2 More stealable stalls (tea, seed, wine, baker, gem, silver, spice, fur, fish, crafting, crossbow) with guards who see you | Ashford, Fenwick, Ardenmoor, Skjoldvik, Deephammer, Crystalspire, Sunhollow | A |
| J3 Thieving chests (lockpick, re-lock timer) | Ardenmoor, Hemmerby | |
| J4 Wall safes, stethoscope, thieving shop | Thornhold | |
| J5 Blackjacking (lure, knock out, pickpocket), blackjack shop | Dunerest | |
| J6 Lockpicked doors and gates | Yarrowfort, Ardenmoor | |

### K. Farming

| Gap | Towns | Pilot |
|---|---|---|
| K1 Tree patch, tree seeds, saplings | Millbrook, Ashford, Whitehold, Druidmere, Grand Treehold | M, A, W |
| K2 Fruit tree patch, saplings, fruit regrowth | Hearthcoast, Tree Hollow, Grand Treehold, Brimharbour, Leafhaven | |
| K3 Allotment and flower patches, vegetable seeds, compost bin | Whitehold, Saltmouth, Fenwick, Hearthcoast, Ardenmoor, Hemmerby, Ghostharbour, Crystalspire | W |
| K4 Bush patch and seeds | Ashford, Rimwick, Ardenmoor | A |
| K5 Hops patch and seeds | Millbrook, Seer's Rest, Yarrowfort, Fenwick, Deephammer (quest only) | M |
| K6 Paid gardener protection, tool leprechaun, farming shop | Whitehold, Rimwick, Hearthcoast, Seer's Rest, Yarrowfort, Tree Hollow, Ghostharbour, Crystalspire, Leafhaven, Brimharbour, Sandport | W |
| K7 Special patches: cactus; calquat; mushroom (spores); spirit tree; crystal tree | Sandport; Vinewood; Hollowmere; Saltmouth, Brimharbour (optional); Crystalspire | |

### L. Hunter

| Gap | Towns | Pilot |
|---|---|---|
| L1 Bird snares | Tree Hollow (O8), Skjoldvik | |
| L2 Net trapping (small net, rope) for swamp lizards | Hollowmere | |
| L3 Pitfalls (graahk type) | Vinewood | |
| L4 Implings, butterfly net, jars | Crystalspire | |
| L5 Fur trader and furs | Skjoldvik | |

### M. Construction and services

| Gap | Towns | Pilot |
|---|---|---|
| M1 House portal and player house (gilded altar and burners) **(owner decision)** | Rimwick, Yarrowfort, Dunerest, Brimharbour, Skjoldvik, Crystalspire | |
| M2 Note exchanger (un-notes for a fee) | Rimwick, Dunerest | |
| M3 Construction contracts (contractor gives a house; build there) | Whitehold, Ardenmoor, Rotbridge (O2) | W |
| M4 Plank source for contracts (see C7) | Rotbridge (O2) | |

### N. Monsters and their drops

| Gap | Towns | Pilot |
|---|---|---|
| N1 Hobgoblin type (limpwurt-type drop) | Rimwick, Witchhaven, Tree Hollow | |
| N2 Herb-dropping druids near a bank; Druidmere druids at level 33, not 13 | Rotbridge (O1), Druidmere | |
| N3 Placed in their dungeons: hill giants, chaos druids | Druidmere, Edgemere | |
| N4 Blue dragons and dragonhide | Druidmere | |
| N5 Second low-level slayer master; task-only slayer areas (dust devils, facemask, smoke) | Thornhold, Hollowmere, Grand Treehold, Dunerest | |
| N6 Werewolves, human until attacked | Hollowmere | |
| N7 Vampyres, Vyrewatch, Sentinels, level-151 roamers | Rotbridge, Nightspire | |
| N8 Desert monsters: jackals, crocodiles, bandit and thug gangs, scarabs, small lizards (finish at low HP), dust devils, pyrefiends, fire elementals | Wellspring, Dunerest, Sunhollow | |
| N9 Morytania others: tortured souls, undead cows and chickens, swamp crabs (optional) | Ghostharbour | |
| N10 Jungle: level-44 jungle spiders, poison scorpions, bog giants, monkeys and level-5 snakes, imps, scorpions on Emberpeak, undead at Hidden Kraal's gate (68, 73) | Vinewood, Brimharbour, Palmreach, Hidden Kraal | |
| N11 Fremennik and dwarf: dwarves at level 20, Black Guards, berserkers | Deephammer | |
| N12 Elves: warriors, ranged archers | Leafhaven | |
| N13 High-level slayer monsters (waterfiends, kurasks, dark beasts, mutated bloodvelds) | Crystalspire | |
| N14 Cats and hell-rats; maze monsters; cyclopes and defenders (shield slot) | Edgemere; Tree Hollow; Thornhold | |
| N15 Boars (raw meat and bones) | Grubtown (O5) | |
| N16 Chickens and cows placed outside the walls | Whitehold, Thornhold | W |
| N17 Halberd reach | Hidden Kraal | |
| N18 Desert heat, waterskins, cactus | Sunhollow, Dunerest, Wellspring, Sandport | |

Goblin drops (Grubtown) belong to #282 (an OSRS counterpart for every item), not here.

### O. Banks and storage

| Gap | Towns | Pilot |
|---|---|---|
| O1 Deposit box | Millbrook, Ashford, Edgemere, Rimwick, Saltmouth (2), Hearthcoast, Yarrowfort, Khazmouth, Sandport, Wellspring, Hollowmere, Ghostharbour, Rotbridge, Nightspire, Leafhaven, Crystalspire, Deephammer, Palmreach (Saltmouth dock), Witchhaven (O7) | M, A |
| O2 Bank chest (an object, not booths) | Khazmouth, Nightspire (Sepulchre lobby), Deephammer, Thornhold (cellar), Whitehold (Mining Guild), Millbrook (cellar, optional) | W |
| O3 Deposit chest at a mine | Hidden Kraal | |
| O4 Deposit-only banker | Skjoldvik | |
| O5 New banks to build: cellar banker, city bank, exchange counter bank, second bank | Thornhold, Sunhollow, Trading Post, Grand Treehold | |
| O6 Parcel-to-bank service | Vinewood | |
| O7 Ore hauler | Deephammer | |

### P. Doors, gates, transport and placement

| Gap | Towns | Pilot |
|---|---|---|
| P1 Guild doors that check a skill, quest or total level (Mining 60, Cooking 32 with chef's hat, Magic 66, Crafting, Fishing 68, Heroes', Warriors') | Whitehold, Ashford, Trading Post, Yarrowfort, Rimwick, Hemmerby, Thornhold | A, W |
| P2 Doors that shut on their own | Ashford, Edgemere | A |
| P3 Key, lever and web doors (brass key, catacomb keys, lever door, slashable web) | Druidmere, Edgemere, Rotbridge, Bogmoor, Yarrowfort, Witchhaven | |
| P4 Paid entries and fees (gate toll, furnace fee and coffer, dungeon fee, hardwood grove gate) | Ghostharbour, Hidden Kraal, Deephammer, Brimharbour, Vinewood | |
| P5 Transport stops: north carpet, cart, ferry, boatman to a platform, paid ship, teleport back to the font | Dunerest, Brimharbour, Deephammer, Witchhaven, Palmreach, Ghostharbour | |
| P6 Tiered walls with guarded gates | Nightspire | |
| P7 Placement only (the mechanic exists): trees in Grubtown, willows on the Witchhaven road, Sandport's tanner and shore spots, Ghostharbour and Rotbridge furnaces, Camlorn's altar and fountains, Hidden Kraal's anvil-free smithy, sparkhoppers at Palmreach (O4) | those towns | |

### Q. Magic and other

| Gap | Towns | Pilot |
|---|---|---|
| Q1 High and Low Alchemy, enchanting | Trading Post | |
| Q2 Elemental staff as a rune substitute | Camlorn | |
| Q3 Water obelisk, unpowered orbs, Charge Water Orb | Hearthcoast | |
| Q4 Cannonballs and ammo mould | Edgemere, Ghostharbour | |
| Q5 Village currency and favour; artefact dealer; shrine effects; amulet fountain; light source and traps | Vinewood; Sunhollow; Wellspring; Thornhold; Sunhollow | |

### Big minigames (each its own decision and ticket)

Each is an OSRS minigame, so it is allowed; each is far bigger than a station. Without it the
named town loses its headline loop. Recommendations are in section 5.

| Minigame (counterpart) | Town | What it needs |
|---|---|---|
| Fishing Trawler | Khazmouth | the boat, leaks, swamp paste, rope, bailing bucket, catch net, high-tier fish |
| Pyramid Plunder | Sunhollow | tomb rooms, urns, chests, sarcophagus, timer, artefacts and dealer |
| Hallowed Sepulchre | Nightspire | timed floors, moving obstacles, coffins, lobby bank chest |
| Brimhaven Agility Arena | Brimharbour | 5 x 5 pillar grid, moving dispenser, obstacle tiers 1/20/40, entry fee, tickets and trader |
| Blast Furnace | Deephammer | belt, dispenser, half coal, cooled bars, fee under 60 Smithing, coffer |
| Tai Bwo Wannai Cleanup | Vinewood | jungle regrowth, machete, thatch spars, decaying fence, favour |
| Shades of Mort'ton | Bogmoor (banked at Rotbridge) | shade remains, pyres, sacred and olive oil, temple repair and sanctity, catacomb keys and chests |
| Warriors' Guild | Thornhold | animators and animated armour, tokens, cyclopes, defenders |
| Rogues' Den maze | Thornhold | the maze run and its rewards |
| Ectofuntus | Ghostharbour | bone grinder, slime dungeon, bonemeal, tokens, teleport back |
| Zalcano | Crystalspire | group mine, refine, imbue, throw |
| The Abyss | Edgemere | abyss, rifts to every altar (needs every altar first) |
| Werewolf course and skullball | Hollowmere | see I4 |
| Mahogany Homes (contracts) | Whitehold, Ardenmoor, Rotbridge (O2) | see M3; medium-sized, not big |

## 4. Merge suggestions

No place is cut; these only change which build ticket draws a place, so the town looks whole.

1. **Hemmerby with the Anglers' Guild (and the Ranging Guild, if placed).** In OSRS the town
   is a short row of houses with a guild on each edge (Hemmerby sheet, street plan), the guild
   bank is Hemmerby's only bank, and Hemmerby alone is one row of four houses. Built together, the contest shore sits between
   two guild walls and reads as a town, not a stub.
2. **Rimwick with the Crafters' Guild.** The guild has no ticket and stands about 65 tiles north
   of the village on the road to Whitehold; its clay, potter's wheel and oven feed Rimwick's loops. One build gives the village
   its landmark. The guild keeps its own map label.
3. **Palmreach with the foot of Emberpeak.** The volcano's gold mine, imps, scorpions and dead
   trees are Musa Point's loops in the counterpart and have no ticket. Built with Palmreach, the
   port has a hinterland instead of ending at the plantation fence.
4. **Ghostharbour with Alice's farm.** The farm's animals and patches feed the Ectofuntus and lie
   just west of the walls, outside every ticket. Built with Ghostharbour the font has its farm
   behind it.

Not suggested: Camlorn with Seer's Rest (the 39-tile gate-to-bank walk is the point of both),
Bogmoor with Rotbridge (the bank leg between them is the counterpart's), Nightspire with the
slums (the counterpart keeps them apart behind walls).

## 5. Owner decisions

Every open question the loop sheets raised, one line each with a recommendation.

### Spec and table corrections

- **Ashford**: user story 2 says an anvil by the east bank; the wiki puts the bank-side anvils 10 tiles from the **west** bank (east is 31/35). Fix the story to "west".
- **Spec problem list**: Saltmouth, Palmreach and Dunerest are bankless in OSRS too (only Thornhold has a counterpart bank). Drop them from the "no bank" problem; keep them bankless.
- **Hearthcoast**: counterpart table and WORLD.md say "fishing and crafting"; Catherby is fishing and cooking. Change the wording.
- **Bogmoor**: counterpart confidence can go from medium to high (the build already matches Mort'ton).
- **Leafhaven**: atlas point 2300, 3170 is ~38 tiles west of Lletya's centre (2338, 3171). Move the label; the town agent measures from the counterpart layout.
- **Millbrook**: the bank is two floors up; loop data and the seam 1 test should count stair clicks in a leg (#285 follow-up).
- **Millbrook**: ball of wool is stackable; OSRS doesn't stack it. Bug ticket.
- **Levels**: Druidmere druids 13 should be 33; Deephammer dwarves 10 should be 20; Palmreach snakes 24 should be 5. Fix in each town build.
- **Leafhaven**: `tirannwn.rs` labels "Isafdar" and "Underground Pass" in game content (OSRS names). Triage ticket to rename.
- **Brimharbour**: WORLD.md position (2760, 3178) vs the wiki centre (2760, 3195); both are inside the town. No change.

### Sizing table: loops, banks, districts

| Town | Loops (README → sheet) | Other corrections; recommendation |
|---|---|---|
| Millbrook | ~6 → 12 | built core ~60 x 60, loops span 110 x 170; 1 agent |
| Ashford | ~6 → 14 | rooftop course crosses the district line: give it to the west agent |
| Whitehold | ~4 → 14 | district line at x ≈ 2985 (furnace / contract office), not the square street; full width ~130 x 87 |
| Fenwick | ~4 → 12 (8 core) | bank door faces north (only position matching both wiki legs) |
| Edgemere | ~3 → ~9 (12 listed) | 1 agent |
| Trading Post | ~2 → 8 | built area ~50 x 55, not 9 x 9; a ring of booths alternating bank and exchange |
| Saltmouth | ~2 → ~6 | two deposit boxes, not one; "dock fishing" is not an OSRS loop (spots are on the south-west shore) |
| Rimwick | ~2 → 8 (+4 Crafters' Guild) | 1 agent if the guild is folded in (merge 2) |
| Druidmere | ~2 → 7 | every banked leg ends at Whitehold's west bank (wall 12, herb shop 72, dungeon 51) |
| Thornhold | ~2 → 8 | OSRS banks 2 (cellar banker, Warriors' Guild), not 1; ~115 x 70; 1 agent |
| Grubtown | ~0 → 1 (+ chop and burn, cooking fire, anvil road) | buildings 4 fenced huts, not 0 |
| Hearthcoast | ~4 → 12 | 1 agent |
| Seer's Rest | ~5 → 10 | ~57 x 57 (57 x 77 with flax) |
| Camlorn | ~1 → 1 own + 3 shared | 4 buildings inside a 37 x 37 wall |
| Ardenmoor | ~5 → ~12 to 14 | split **Market** (both banks, market, rooftops, chests, docks) and **River** (walled west, castle on the river, pottery, fishing knoll) along the road north gate → church → zoo, not east/west |
| Yarrowfort | ~2 → 13 | move the bank east beside the north-east gate; town roughly doubles east-west |
| Hemmerby | ~1 → 4 small (contest fishing is not a loop: quest only, 0 XP) | ~20 x 40 north-south, not 39 x 8 east-west; ~6 buildings |
| Khazmouth | ~3 → 5 (+2 Sailing) | 5 buildings; bank chest in the open dock yard, not a hall |
| Witchhaven | ~1 → 5 thin | 7 buildings in the counterpart |
| Tree Hollow | ~1 → 3 | buildings: 4 huts, not 0 |
| Grand Treehold | ~3 → 14 | district line y ≈ 3465, south holds 11 of 14: **one agent** is enough |
| Skjoldvik | ~4 → 15 | drop "tanning" (no tanner in the counterpart) |
| Sandport | ~5 → 11 | 1 agent |
| Dunerest | ~1 → 5 | ~40 x 60 north-south; keep bankless |
| Wellspring | ~2 → 11 | bank south of the fountain, not north-west |
| Sunhollow | ~2 → 5 | walls ~55 x 62; the tomb run is its own minigame ticket |
| Hollowmere | ~2 → 7 (3 core) | ring of buildings round the square, bank on the east side |
| Ghostharbour | ~2 → 10 | walls ~55 x 52; bank south-east |
| Bogmoor | ~1 → 1 + 4 minigame | 6 buildings, not 4; site ~52 x 55 |
| Rotbridge | ~1 → 2 own + 3 borrowed | one north-west gate, bank south; ~55 x 45 plus the shore |
| Nightspire | ~2 → 9 | ~80 x 60; **one agent** (if two: upper+middle tier / lower tier) |
| Palmreach | ~2 → 1 real loop | layout is mirrored north-south (fishing on the north shore) |
| Brimharbour | ~2 → ~5 | ~57 x 88, 11 buildings |
| Hidden Kraal | ~4 → 7 | walls ~55 x 60, grow north |
| Vinewood | ~2 → 10 | 9 buildings in the counterpart |
| Leafhaven | ~2 → 7 | 2 joined buildings, not 7 treehouses; entry west, bank south-east |
| Crystalspire | ~6 → 19 | 2 agents stand (10/9 split); the south agent moves a bank to the south-east |
| Deephammer | ~3 → ~9 usable (13 listed) | OSRS banks 2 by the README rule (city booths, big-furnace chest); **one agent** unless the Blast Furnace is built, then split at the river |

### Content that breaks CODING_STANDARDS (gathered resources sold in shops)

- **Druidmere** herb shop sells clean herbs, seeds and potions: restock to vials, vials of water, eye of newt, pestle and mortar.
- **Wellspring** herbalist sells clean herbs and potions: same restock; herb help as paid services (F3).
- **Crystalspire** herbalist sells herbs, seeds and potions: same restock.
- **Brimharbour** tackle shop sells raw shrimps: drop them.
- **Vinewood** store sells logs and planks: drop both (planks come from a sawmill operator).
- **Seer's Rest**: bow strings are only sold in a shop (`misthalin.rs`): drop them once flax and the spinning wheel (D1, D2) land.
- **Deephammer** ore seller and coal in the general store: drop both (the rule wins over OSRS's ore seller); the big furnace takes coal from the north-east mine.
- **Bogmoor** shop sells limestone and bricks: sell the chisel only; limestone is mined.
- **Ghostharbour** charter trader sells sand and soda ash: drop; glass comes from a sand pit and seaweed (D5).
- **Nightspire** meat shop sells raw meat: drop; raw meat comes from drops.
- **Saltmouth** fishing shop restocks raw sardines: keep only stock players sell to it, with no base stock.

### Sailing, the house portal and other systems

- **Sailing** (Saltmouth, Ardenmoor, Khazmouth workbench and salvaging, Brimharbour): not in the game; don't build its stations, leave dock space.
- **House portal** (Rimwick, Yarrowfort, Dunerest, Brimharbour, Skjoldvik, Crystalspire): decide once. If yes, Construction and Prayer get Rimwick's 15-tile loop; if no, build O2.
- **Big minigames**: build Blast Furnace, Agility Arena and Shades of Mort'ton first (each is its town's only headline loop); Trawler and Pyramid Plunder next; Sepulchre, Zalcano, Abyss, Cleanup, Ectofuntus, Rogues' Den and werewolf course later. Until then the towns keep their small loops.
- **Nightspire**: damage only from special weapons (Vyrewatch): defer with the Sepulchre.
- **Leafhaven**: teleport crystal: no for now (jewellery-style charges only if Tirannwn travel needs it).
- **Hemmerby**: Anglers' Guild bank has no level-68 gate: add it when guild doors (P1) exist.
- **Essence portal return**: one shared change, part of B6.

### Places with no ticket

- **Crafters' Guild**: fold into Rimwick's build (merge 2).
- **Emberpeak** volcano loops: fold into Palmreach's build (merge 3).
- **Ranging Guild**: build it as part of Hemmerby (merge 1); if not, build O9 at Camlorn.
- **Raiders' Camp** (Barbarian Village) fly fishing and fire: give it to Edgemere's agent, whose loop ends there.
- **Alice's farm**: fold into Ghostharbour's build (merge 4).
- **Cooks' Guild**: one owner, the Trading Post (#302 claims it; same leg either way).
- **Fight Arena mine**: Khazmouth (it banks at Khazmouth's chest).
- **Deephammer entrance mine** (surface, east of Skjoldvik's fjord): whoever builds the surface way into Deephammer.
- **Shantay pass outpost** bank chest: give the outpost a chest only if it gets its own ticket; not Sandport's.
- **Other labelled towns** (Ashwatch Refuge, Brigand's Hollow, Hrimstead, Kingdom Isles, Grukgar, Corsair Isle, Monkey Atoll): not towns for this spec.

### One owner for shared loops

- **Doric-style anvils on the road south of Grubtown**: Whitehold's agent (93 from its west bank); the hut spot is taken by Blackspire Fort's hall (kingdom ticket).
- **Yews west of Hearthcoast and south of Camlorn**: Hearthcoast. **Maples and flax by Camlorn**: Seer's Rest.
- **Willows south of Hemmerby**: Hemmerby, not Ardenmoor.
- **Karamja jungle mine**: Hidden Kraal. **Bronze dragon dungeon**: Brimharbour. **Karambwanji lake**: Vinewood.
- **Agility pyramid, desert gold rocks, ruins mine**: Sunhollow. **Stepping stone and carpet**: Dunerest.
- **Taverley dungeon slayer loop**: Druidmere (Thornhold's master points to it).
- **Rooftop course mechanic and marks**: built once (I1), not per town.

### Extras Driftmoor has that the counterpart lacks

- **Ashford**: silk stall in the square (Ardenmoor's in OSRS) and copper/coal in the south-west mine: drop; copy the counterpart's rock mix.
- **Whitehold**: 5 anvils inside the walls and 4 gates: drop the anvils (Doric's are north), keep north and south gates only.
- **Skjoldvik**: a bank: replace with a deposit-only banker (keeps the counterpart's trade-off).
- **Edgemere**: monastery herb patch: keep as an original extra (Herblore has few sources).
- **Druidmere**: 2 extra ranges and 2 herb patches: drop the ranges; replace the patches with the counterpart's tree patch.
- **Seer's Rest**: range in a cottage: drop.
- **Camlorn**: anvil, Paladins, Dawn knights: keep the knights as castle life, drop the anvil.
- **Yarrowfort**: river through the edge, sea gate, net pier: drop the river and sea gate, keep the pier only if the owner wants a fishing extra.
- **Khazmouth**: shore net spots: keep until the trawler is built, then drop.
- **Sandport**: anvil, second furnace, two ranges, silk stall, full wall: drop the anvil, second furnace and silk stall; west fence and toll gate instead of a full wall; one range.
- **Hidden Kraal**: anvil, range, herbalist, west mine, west and south gates: drop the anvil and range; move the mine to the jungle mine; gates are a kingdom road question.
- **Hollowmere**: range and herb patch: drop both (the mushroom patch is outside town).
- **Leafhaven**: 3 herb patches: replace with the fruit tree patch at the bank door.
- **Crystalspire**: canal and net spots: keep the canal only if the round city fits; drop the net spots.
- **Nightspire**: weapons shop and blood rune spawn: drop. Road gates: replace with the counterpart's crack and rope climb, keeping one road to a gate for rule 1.
- **Brimharbour**: net-spot pier, armourer, silk stall: drop the silk stall; net spots are the owner's call (no fishing in the counterpart town).
- **Rimwick**: net fishing and a chicken run: drop the net spots, keep the chickens as a feather source.
- **Ghostharbour**: net spots, hostile ghosts inside, bone shop, sea gates: drop all four.
- **Vinewood**: range and willow pond: drop the range (fires); keep the pond as scenery.
- **Thornhold**: castle altar, armour shop, Warriors' Hall east of the castle: move the hall west, drop the armour shop.
- **Palmreach**: pub range and four cottages (counterpart: 3 buildings): keep the cottages, drop the range; plantation trees become banana trees.
- **Dunerest**: spring-fed pool: replace with a well and fountain.
- **Sunhollow**: graveyard where the bank temple goes; tombs dungeon placement: move the graveyard, put the bank temple north-east, keep the tombs under the small pyramid.
- **Rotbridge**: east gate and road to Nightspire: keep the road (kingdom question), drop the east gate.

### Kingdom-level terrain notes (each becomes a triage ticket)

- **Witchhaven**: only ~41 tiles from Ardenmoor's bank (OSRS legs 37 to 72): move Witchhaven east.
- **Camlorn**: gate is 62 from Seer's Rest bank, OSRS 39: move one of them.
- **Whitehold**: full width ~130 x 87 vs 75 x 65 today: neighbours or roads move.
- **Druidmere and Whitehold**: place the two towns with Druidmere's legs (wall to bank 12, to herb shop 72, to dungeon 51).
- **Grubtown**: Doric-style anvil hut spot is taken by Blackspire Fort's hall.
- **Hearthcoast**: offshore obelisk island and the cliff grapple toward Druidmere.
- **Tree Hollow**: a river from Ardenmoor's south to the Castle of War, with willows and a canoe line.
- **Rotbridge**: a shore south of town for the big-net loop; the old mine to the west.
- **Ghostharbour**: farm, patches and hollow trees west and south of the walls.
- **Dunerest**: Smoke Well surface ~49 tiles west of the square; a north carpet stop; crocodiles on the river south.
- **Wellspring**: the river belongs west and north-west of town, not through it.
- **Hidden Kraal**: the island river runs east-west through the village, not north-south; gates and roads from Vinewood and Palmreach.
- **Brimharbour**: north-west gold peninsula, Moss Giant Island, the tribal camp, a bigger jungle clearing.
- **Grand Treehold**: the valley ring of high ground and the river through its south-west corner.
- **Skjoldvik**: flax field, house portal and maples on the south road; hunter area and seaweed beach north; the island mine and bank.
- **Deephammer**: ferry and the mines south of the city; tunnel and boat from the surface by Skjoldvik.
- **Leafhaven**: the trapped forest with the mine and magic trees 45 to 70 tiles west.
- **Crystalspire**: the round city (~108 x 107) does not fit today's 74 x 60 box.
- **Yarrowfort**: doubles east-west; Castle of War 160 tiles west should still fit.
- **Sunhollow**: walls grow to ~55 x 62.
- **Khazmouth**: check whether the counterpart's river and bridge exist.
