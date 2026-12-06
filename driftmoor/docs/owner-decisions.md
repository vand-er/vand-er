# Owner decisions (Dec 2026)

What the owner decided while reviewing the towns spec (vand-er/vand-er#284): the #336 research
tables (`towns/README.md`, `towns/coverage.md`) and the #337 kingdom styles. Each line is a
decision unless it sits under **Open**. Driftmoor names are followed by the OSRS name in
parentheses, as the owner asked.

Many of these are bigger than #284. They become new epics once the open questions are settled.

## Game-wide

### Skills
- **OSRS parity.** Every skill is at least on par with that skill in OSRS at its 2013 launch:
  everything it does or gives is in the game. Prayer is the known example of a skill that falls
  short; every skill needs an audit against OSRS 2013.
- **XP rates go up**, so no one spends ~350 hours on one skill. **Open:** by how much.
- **Each skill has an active method and an AFK method**, for each band of levels. Example from
  OSRS: tick-manipulated granite is the best active Mining XP; shooting stars give okay XP with
  the fewest clicks; iron is the best if you don't tick-manipulate. The gap list looks for missing
  bands of both kinds, not only missing skills.
- **Ways to judge a training method:** how much loot it gives and how useful that loot is to other
  skills; XP per hour; how AFK it is; how active it is; the variety and tier of the loot; and how
  good the skill's products are (Herblore's late potions are why it may be slow, but it need not
  be as slow as OSRS).
- **Loops are decision trees the player sets.** Fish, then cook and bank; fish and drop; fish,
  cook, then drop. The player picks how to train, even within one loop.
- **Construction** does nothing yet. Tell players so in game, and fix it: the house portal and
  contracts (O2) both go in, and Construction is fleshed out to OSRS 2013 parity.

### Items, notes and shops
- **Notes slot.** A separate inventory slot for notes, sitting in the empty space beside the
  run-energy and special-attack orbs above the inventory tabs (the owner's screenshot). It holds
  several kinds of note; right-click cycles between them.
- **Unnote near a bank.** Notes in the slot can be unnoted into the inventory within 5 tiles of a
  bank. A small indicator above the notes slot is green when you can unnote there and red when
  you can't; hovering it says which.
- **Monsters with big noted drops** are welcome: a monster whose combat level compares with a
  skill level that drops a lot of one noted item can carry a skilling loop.
- **Shops stay but are bad for training.** Shop-bought skilling ("shopscape") is boring, so shop
  stock is never a good way to train. Where OSRS players rely on a shop (e.g. the Port Phasmatys
  sand and soda ash glass method), the same area gets something about as fast that isn't a shop:
  an activity, a monster, a small extension or instance.
- **Remove the Grand Exchange** (the Trading Post). **Open:** what happens to the Trading Post town
  and to bot trading.

### Combat
- **Two new herbs and potions** (original names), at Herblore 25 and 26:
  - an **aggro potion**: every monster within 10 tiles paths to you;
  - a **prayer regen potion** that restores as much prayer as one protection prayer drains, so a
    player can stand AFK for about 10 minutes.
- **Auto retaliate is as good as clicking.** Once the player has stood still for as long as the
  auto-retaliate delay, they hit back on the same tick a monster attacks. With the aggro potion
  active, they attack each monster as soon as it comes into range.

### Guidance
- **Skill guide that leads, not tells.** It points players toward towns or places with a loop for
  what they just unlocked, so it still feels like their own idea.

### Minigames and bosses
- **Every minigame gets a redesign before it is built.** OSRS minigames are often annoying or badly
  rewarded. Fishing Trawler is the worst example; the angler outfit came to it in 2015, after the
  2013 launch.
- **Each kingdom's biggest city gets a minigame that fits its theme and a boss** whose drops are
  uniquely useful. **Open:** the list of cities.
- **Regional quirks.** The unusual kingdoms (elf, gnome, vampire, viking, tropical, desert) each get
  their own quirks that are uniquely useful.

### Repository
- **Remove CI and make the repo private.** **Open:** confirming what this switches off (see the
  chat).

## Towns

### Look and layout (#337)
- The kingdom styles are approved.
- **Buildings are chosen by kingdom, then by job, then sized and furnished from the job.** Houses
  are too big and too alike now. Every building has a purpose (an inn with a bar, a home with what
  a household needs), and building sizes compare the way they did in the period.
- **Towns are not a straight road lined with houses.** Roads branch around a centre.
- **Research first:** a catalogue of building types, their contents and their relative sizes, from
  the period. It must not be too accurate: it's still a game. Nightspire (Darkmeyer) draws on
  gothic building.
- **Texture:** a triage ticket to add more texture to the game.
- **Screenshots.** The owner needs many shots of every town from different angles before calling
  the understanding shared.
- **Flat ground.** Towns and roads are flat: people level the ground they build on. Each area
  still gets the terrain that fits it.

### Spec and table corrections
- Ashford (Varrock): the anvils are by the west bank.
- Saltmouth (Port Sarim), Palmreach (Musa Point) and Dunerest (Pollnivneach) get a bank.
- Hearthcoast (Catherby) is fishing and cooking.
- **Millbrook (Lumbridge):** the bank moves to the castle's ground floor. The castle is rebuilt
  around it, with the rooms a castle has, but not enormous like a real one.
- Monster levels are fixed to OSRS: Druidmere (Taverley) druids 33, Deephammer (Keldagrim)
  dwarves 20, Palmreach (Musa Point) snakes 5.
- Ball of wool doesn't stack.
- The OSRS names "Isafdar" and "Underground Pass" are renamed.
- **No aggressive monsters on a loop's walk.** A loop that is about killing something keeps its
  monsters.
- Grand Treehold (Tree Gnome Stronghold), Nightspire (Darkmeyer) and Deephammer (Keldagrim) get
  two builder agents each.
- The other kingdom-level terrain notes become triage tickets. Witchhaven (Witchaven) moves east;
  the walk from the Camlorn (Camelot) gate to the Seer's Rest (Seers' Village) bank is fixed;
  Crystalspire (Prifddinas) is changed to fit its space.

### Loops
- **Places with no ticket get loops of their own:** the Crafters' Guild, Emberpeak (Musa Point
  volcano), the Ranging Guild, the Raiders' Camp (Barbarian Village), Alice's farm. Each gets a
  bank, placed by where its nearest bank is.
- **Khazmouth (Port Khazard)** keeps its shore net spots and gets a loop that takes a player from
  level 1 to Fishing Trawler level without leaving.
- **Ashford (Varrock):** the tea stall becomes a low-level sword stall (up to steel swords): a
  Thieving loop that also makes money.
- **Stumbled-on loops.** Space things so that a player who stumbles on them can make their own loop,
  not the best or most AFK, but theirs (the Sandport (Al Kharid) note).

### Extras (things a town has that its counterpart lacks)
- Ashford (Varrock): sword stall, as above.
- Whitehold (Falador): keep one anvil, for a loop in town; keep all 4 gates, with every gate on a
  road that connects.
- Skjoldvik (Rellekka): keep the bank.
- Edgemere (Edgeville): keep the herb patch.
- Druidmere (Taverley): as proposed (drop the ranges, the patches become the tree patch), and add
  a bank.
- Seer's Rest (Seers' Village): keep the range.
- Camlorn (Camelot): make it more useful. **Open:** how.
- Yarrowfort (Yanille): decide after the screenshots.
- Khazmouth (Port Khazard): keep, as above.
- Sandport (Al Kharid): keep everything; think about what complements the area.
- Hidden Kraal (Shilo Village): keep the extras; add a special rock to the mine with a reason
  that fits these decisions.
- Hollowmere (Canifis): keep; add a strange fishing spot with a strange fish that does something.
- Leafhaven (Lletya): both (fruit tree patch and herb patches): it's far away, so worth it.
- Crystalspire (Prifddinas): keep the canal and net spots if the city fits, with a new kind of fish.
- Nightspire (Darkmeyer): gothic; city minigame and boss as above.
- Brimharbour (Brimhaven): keep all.
- Rimwick (Rimmington): keep all.
- Ghostharbour (Port Phasmatys): keep all but the hostile ghosts; add a range, as in OSRS. Its
  furnace and the charter crew's sand and soda ash next to the bank are one of OSRS's most popular
  Crafting methods: replace that method with something as good that isn't a shop. Add a special
  fish.
- Vinewood (Tai Bwo Wannai): keep the range and the pond, checking tile distances so it isn't
  accidentally strong; add a unique fish or similar.
- Thornhold (Burthorpe): keep all; move the hall west, as in OSRS.
- Palmreach (Musa Point): keep.
- Dunerest (Pollnivneach): as proposed (well and fountain).
- Sunhollow (Sophanem): as proposed.
- Rotbridge (Burgh de Rott): as proposed. It is an impoverished town that the vampires tithe.

## Open (to settle after the screenshots)
- How much faster XP is.
- What replaces the Grand Exchange, and what happens to the Trading Post.
- The biggest city of each kingdom, its minigame and its boss.
- Each unusual kingdom's quirk; each special fish and the Hidden Kraal (Shilo Village) rock.
- How Camlorn (Camelot) becomes useful.
- Yarrowfort (Yanille).
- Fishing Trawler: keep the angler outfit (a 2015 addition) or not.
- The repo going private and CI removal.
