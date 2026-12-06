# Driftmoor

A tick-based fantasy MMO simulation you play alone: the world runs on 600 ms game ticks,
and two dozen bots live in it like other players. They chop trees, mine, fish, fight, bank,
chat, trade with you, climb the leaderboard and hunt you in the Blightlands. Written in Rust
with [macroquad](https://macroquad.rs); no asset files.

## Download

Ready-to-play builds for Windows, Mac and Linux are on the
[latest release](https://github.com/vand-er/vand-er/releases/latest) page (the `Driftmoor-*` files).
Each character is saved as its own profile, `profiles/<name>.json`, in `%APPDATA%\Driftmoor`
(Windows), `~/Library/Application Support/Driftmoor` (Mac) or `~/.local/share/driftmoor` (Linux);
`DRIFTMOOR_DATA_DIR` overrides the folder. The login screen lists your characters and creates
or deletes them. After naming a new character you pick how they look: build, skin, hair
style and colour, beard, and the colours of tunic, trousers and boots, on a figure you can
turn by dragging. Odile the Tailor in Millbrook's courtyard changes it later, for free.
The game autosaves every minute, on logout and when the window is closed.
New characters start from zero: every skill at level 1 (Hitpoints 10), a small starter kit,
an empty bank and a short getting-started guide in Millbrook. Press F1 at any time for the
controls and the guide.

## Build from source

```sh
cargo run --release -p driftmoor
```

On Linux install `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev` first.
`cargo test -p driftmoor` runs the test suite, including a check that every NPC, object and
item spawn on the map can be reached. `DRIFTMOOR_TOUR=<dir> cargo run -p driftmoor` saves a
screenshot tour of the login screen, the UI, every major town and the animations
(`DRIFTMOOR_TOUR_ONLY=anim:` captures just the animation poses).

**Creative mode** (`DRIFTMOOR_CREATIVE=1`) is for building the world: no-clip, no damage,
teleporting and coordinate labels, plus a headless map inspector and screenshots at given
tiles. See [CREATIVE.md](CREATIVE.md).

## Web / itch.io

Driftmoor also runs in the browser (WebAssembly). Build the upload zip with

```sh
rustup target add wasm32-unknown-unknown   # once
driftmoor/web/build_web.sh
```

which writes `dist/web/` (serve it with `python3 -m http.server -d dist/web` to try it locally)
and `dist/driftmoor-web.zip` with `index.html` at its root. If `wasm-opt` (binaryen) is
installed it shrinks the `.wasm` too. Every release also carries a ready-made `driftmoor-web.zip`.

To publish, push it with [butler](https://itch.io/docs/butler/):
`BUTLER_API_KEY=<key> driftmoor/web/push_itch.sh` builds and pushes to the `html5` channel. The
release workflow does the same on every push once the repo has a `BUTLER_API_KEY` secret.

On itch.io: *Kind of project* **HTML**; on the html5 upload, tick **This file will be played in
the browser**. Embed options: viewport **1020 × 671** (the game's fixed frame; a bigger
viewport or fullscreen shows it centred, or fills it in the Resizable layout), enable the **Fullscreen button**, and leave
*SharedArrayBuffer support* off (not needed).

In the browser, characters are saved in the browser's local storage for that site (clearing site
data deletes them) and autosave every 15 seconds, since closing the tab can't save.

## Controls

| Input | Action |
| --- | --- |
| Left click | Default action (walk, attack, talk, chop, mine, bank…) |
| Right click | Menu with every option for what's under the mouse |
| Shift + right click | Mark tile (then Recolour or Label it), Mark an object, or Tag a monster to outline it and show its name; type `!tag gob*` in chat to highlight by name pattern. Markers are saved with the character |
| Shift + right click an item | Tag it green, blue, white or red: its inventory slot gets an outline in that colour |
| Shift + right click, "Left-click ..." | Make any option the left-click on that monster, object or item (say, Drop on an item); "Reset left-click" puts it back. Saved with the character |
| Minimap click | Walk there |
| Arrow keys | Rotate / tilt the camera |
| Middle mouse drag | Rotate (drag sideways) / tilt (drag up and down) the camera |
| Mouse wheel / + - / PgUp PgDn | Smooth zoom, from close-up to a whole town (the wheel only zooms over the 3D view) |
| Run orb / R or F2 | Toggle running (needs 1% energy) |
| Hitpoints orb | Drink an antipoison while poisoned (the orb turns green) |
| Prayer orb | Turn your quick-prayers on, or every prayer off; right-click to choose them |
| Ctrl + click | Run (or walk, with run on) just that once |
| Shift + click an item | Drop it (can be turned off in Settings) |
| Right-click an item > Use | Then click another item (knife on logs) or an object (raw food on a fire, ore on a furnace) |
| Make menu: click, Space or 1-9 | Make that product, 1, 5, 10 or All of it (the amount is remembered); Esc closes |
| W or F3 / globe by the minimap | World map |
| Enter | Type in public chat (bots answer some questions, e.g. "wc lvl?"). Lines starting with `!` get an answer from the game: `!lvl <skill>`, `!total`, `!qp`, `!kc <boss>`, `!price <item>`. Start a line with a colour (`red:`, `green:`, `cyan:`, `purple:`, `white:`, `flash1-3:`, `glow1-3:`) and/or a motion (`wave:`, `wave2:`, `shake:`, `scroll:`, `slide:`) to style your overhead text |
| Settings > Direct chat | Keys type straight into the chat line and Enter sends; R, W, F, M and H then work only as F2, F3, F4, F6 and F7 |
| Compass | Click to face north; right-click to look north, east, south or west |
| Mouse wheel over the minimap | Zoom the minimap (remembered) |
| Bank deposit buttons | Deposit inventory, or Deposit worn items to bank everything you wear |
| Trading Post Buy... | Type part of any item's name (Enter takes the first match), then set the quantity (+1/+10/+100/+1k/All, or click the number to type one, `25k` works) and the price each (Guide, -5%, +5%, or type one) and Confirm. The whole cost is set aside; offers above the guide price fill faster and give back the difference, a little under it fill slowly, further under never |
| Trading Post Collect all | Collect every offer into the inventory, or To bank |
| Trading Post offer (right-click) | Collect, Modify offer (change the quantity still wanted and the price; the offer keeps what has already gone through) or Abort offer. Repeat last places your last buy offer again |
| Bank X amount | Right-click an item > Withdraw-X or Deposit-X and type an amount (`25k` and `2m` work), then Enter; the amount becomes your last X, offered on every item after. The X quantity button makes left-clicks move it (right-click it to set a new one) |
| Bank Search | Type part of a name to show only matching items; click Search again or press Esc to clear |
| Bank tabs | Right-click an item > Move to new tab / Move to tab N / Take out of tab; click a tab at the top to see only it, or All |
| Bank Loadouts | Save what you wear and carry; Show one to see only its items in the bank, with pack slots that differ outlined red and anything not banked, worn or carried listed as missing. You withdraw and wear the items yourself (like OSRS bank tag layouts, not one-click presets) |
| Bank placeholders | Right-click > Placeholder withdraws all and keeps the slot; the Placeholders switch does it every time; Release / Release all remove them |
| Bank Note/Item switch | On Note, unstackable items come out as one stack of bank notes. Notes can be dropped, traded or sold but not eaten, worn or used; deposit them, or use them on a bank booth, to get the items back |
| Chat tabs | Right-click Game, Public or Trade (or click the shown tab again) to step its mode: Game On / Filtered (hides skilling spam) / Off; Public On / Friends / Off / Hide (overhead only); Trade On / Friends / Off. Wheel or the scrollbar scrolls back; Times shows `[h:mm]` play-time stamps |
| Orrin > Rewards (right-click) | The Slayer rewards window: Tasks (cancel, block, unblock), Unlock and Buy tabs, paid in Slayer points |
| H or F7 | Leaderboard |
| M or F6 | Music on/off |
| F5 / F9 | Save / load this character |
| F8 | Screenshot (desktop: the `screenshots` folder next to your saves; browser: a download) |
| Shift + F1-F7 | Combat, Skills, Quests, Inventory, Equipment, Prayer and Magic tabs. Settings > Keys rebinds these and the F-keys above (click an action, press a key; Backspace unbinds) and has an optional WASD camera |
| F1 | Help: all controls and the getting-started guide |
| Esc | Close menus and windows |

Sidebar tabs: combat styles, Auto Retaliate and special attack, skills (an icon and level per
skill; hover for the XP to the next level), quests, inventory, equipment (an Equipment stats
button lists every attack, defence, strength, magic damage and prayer bonus), prayers (a glyph each,
faded until unlocked, glowing while on) and the spellbook (spell icons by level, darkened when you
lack the level or runes; the tooltip shows each rune held and needed and the max hit, and a Filter
button hides spells you can't cast); the bottom row adds the leaderboard, friends, a loot tracker (drops
and kill counts by monster, with their value), logout, settings, an XP tracker (XP an hour,
actions and time to the next level, and the XP drops switch) and music. Click a quest to open its journal page: every step in order,
done steps ticked and struck through, the current one highlighted with a hint, and the items it
needs ticked off from your pack. Settings > Display can outline the tile under the mouse (Hovered
tile) and the tile you really stand on (True tile), and sets the walk destination's colour. Quest guidance (Settings > Display) outlines the next step's
target, with an arrow over it, on the minimap's rim and on the world map. Click a skill
to open its guide: what every level unlocks, in red until you reach it. A level-up names what
it unlocks in the chat, under a Congratulations box that a click closes. Click an inventory item to use, eat, bury or equip it; right click for Drop and Examine;
drag it onto another slot to swap the two.
Left-clicking a monster above your combat level walks instead of attacking; the Settings tab
changes where Attack goes, for monsters and for players. Max hits of 10 or more show a
gold-trimmed hitsplat; that can be turned off in Settings too. While fighting, a box under the
hover text shows the opponent's name, level and Hitpoints (bosses also get a wide bar along the
top); Settings > Foe box hides it. Poison and potion boosts show as small timer boxes under it.
Bots carry a name label while fighting you or under the mouse; Settings > Bot names labels your
friends or every bot too. Bot chat hides their overhead chat, and Hide bots hides every bot except
one fighting you. Right-click a bot (or a name on the Friends tab) to Add friend or Remove friend. Settings > View distance
(20-60 tiles, 26 by default) sets how far the world is drawn before it fades into the sky.
Settings > Idle alert, Full alert and HP alert chime and flash the game view's edge when you stop
skilling or fighting, when the inventory fills (on by default) or when Hitpoints fall below a quarter.
Dropped loot is labelled with its name, amount and value, coloured by worth (white, then blue from
1,000 gp, green from 10,000 and orange from 100,000), and Take entries list the most valuable pile
first. Right-click a pile to Highlight it (always shown, in pink) or Hide it (never drawn; its Take
moves below Walk here). The Settings tab's Display page starts with the game client layout:
Fixed keeps the classic 1020 × 671 frame (centred if the window is bigger), and Resizable lets the
game view fill the window, however big, with the minimap top-right, the side panel bottom-right and
the chat bottom-left. The layout stops shrinking at 1020 × 671, so a smaller window cuts off part
of the interface. Below that are optional overlays. Respawn timers puts a pie over a depleted
tree, rock or stall that empties as it grows back. Status bars draws Hitpoints and Prayer bars either
side of the side panel; hovering food shows how much it would heal. XP globes puts a ring for each
recently trained skill along the top of the view for ten seconds. Loot timers puts a pie over each
dropped pile that empties over its two minutes on the ground, and Hide loot under (10 to 5,000 gp)
stops drawing cheaper piles and moves their Take below Walk here. Its Camera rows invert the middle-mouse
drag, allow a far zoom (half as far again) and set the zoom speed (1-5). The Media page has the music
switch, Music and Effects volume bars (0-10, saved per character) and the screenshot switches:
Levels, Quests and Bosses each take a screenshot on their own at that moment.

## What's in it

- **Skills 1–99**: Attack, Strength, Defence, Hitpoints, Ranged, Magic, Prayer, Woodcutting,
  Mining, Fishing, Cooking, Firemaking, Smithing, Crafting, Fletching, Herblore, Thieving,
  Agility, Runebinding, Farming, Construction, Hunter and Slayer.
- **Smithing**: smelt bronze, iron (half the ore is too impure) and steel (2 coal) bars at a
  furnace, then hammer them into axes, swords, arrowtips, helms, shields, platelegs and
  platebodies at an anvil. Left-click makes the best thing you can; right-click picks one.
- **Crafting**: Bram the Tanner in Ashford's leather shop tans cowhides into leather for a
  coin each. Use a needle and thread on leather to sew gloves (level 1), boots (7) or a body
  (14); a spool of thread lasts five items.
- **Runebinding and the essence cavern**: no shop sells raw essence. Once The Sealed Letter
  is done, Magus Hollis by Millbrook's air altar teleports you (Talk-to or Teleport) to the
  essence cavern, where four great pale outcrops never run dry: any pickaxe mines them from
  Mining 1, 5 XP an essence, until your pack is full. The portal in the middle takes you
  back beside him, a few steps from the altar.
- **Agility shortcuts**: seven places where you can cross the rock instead of walking round:
  footholds up and over a ridge (Clamber), a ledge round a crag (Sidle-along) and cracks in
  cave walls (Squeeze-through). Each needs an Agility level (8 to 57), gives a little XP and
  takes four ticks with its own animation.
- **Construction**: take a hammer, planks and nails (Millbrook Tools sells both) to a
  building plot in Millbrook's builder's yard and build a stool, bookshelf, bench, crate or
  table, each with its own level. The piece stands for a minute until a buyer carts it off.
- **Herblore**: clean sagewort, mix it into a vial of water and finish it with a marsh beetle
  for a 3-dose Attack potion. Each dose boosts Attack by 3 + 10% (green in the Skills tab),
  wearing off a level a minute. Empty vials fill at a fountain (Ashford, Wellspring and a few
  other town squares have one), one a tick; Millbrook's well fills buckets but is too deep for
  a vial. Millbrook's general store sells buckets.
- **Combat**: accuracy and max-hit rolls from levels and gear, melee styles that depend on
  the weapon and stab, slash or crush, bows and arrows (Accurate, Rapid or Longrange), spells (Gust Bolt, Flame Bolt, Frost Storm, Crimson Drain: pick one in the spellbook, then click a target; each needs its Magic level and a miss splashes), prayers, poison, and
  special attacks for the Venomfang dagger, Voidlash whip, Warlord greatsword and Starmetal
  scimitar, each with its own move. Some
  monsters shoot or cast from range; the three Ward prayers each block one style. Only one
  monster fights you at a time, except in the multicombat Ember Pits and Warlord's throne room.
- **Death**: you keep your 3 most valuable items. The rest wait in a grave where you fell for
  15 minutes (items worth 100k or more cost a small fee to take back), then any banker holds
  them. In the Blightlands they drop on the floor for whoever gets there first. Minigame deaths
  are safe. You wake in Millbrook, or in Fenwick, Ashford
  or Edgemere once you pay that town's steward (a one-time fee of 5k, 10k or 20k; switching back is free).
- **A whole continent** (1400 x 1040 tiles plus an underground band of dungeons), laid out the
  way a classic-MMO veteran expects: starter castle town in the south, the great walled city
  to the north, the Blightlands (PvP, levels 1-56; the deeper you go, the wider the
  combat-level gap that can fight) over the ditch, the white city and the bay towns to the west, the elven lands past the mountains, the fjords and troll peaks in the
  north-west, the desert past the toll gate, the haunted lands over the holy river, a jungle
  isle and a dwarven city under the mountains. 43 towns and cities with their own
  shops and banks, mines, fishing spots, 40+ dungeons, around 90 kinds of creature and a
  dozen bosses. Market squares have stalls under striped awnings, turned to face the street:
  bread, fruit, fish, pots, spice and furs to browse, and silk for thieves. Where three or
  more roads meet there's a signpost (nearly 90 of them), with a board for each road; Read
  it to see where each one goes. House and hall walls stand on the edges of tiles, so you
  can walk right up to them inside, and nothing walks, shoots or casts through them (nor
  cuts the corner past one). Houses have doors: a closed one blocks the way until you
  click it open (you can close it again; left open, it swings shut after five minutes),
  and bank doors stand open for good. Houses wear their region's roofs (tiles, slate,
  thatch, turf or flat), halls and banks flat stone ones behind a parapet, and small towers a spire. The roof over you lifts while
  you're inside (Settings > Display > Hide roofs hides them all), and walls or roofs that
  would hide you from the camera are cut down. Millbrook Castle (two floors up) and the
  Tower of Torment (three) have upper floors: stairs and ladders take you one floor at a
  time, and one on a middle floor offers Climb-up and Climb-down. Upstairs, the ground
  around the building shows greyed out below. See [WORLD.md](WORLD.md) for the gazetteer.
- **Getting around**: ships and charter ships, spirit trees, fairy rings, gliders, canoes,
  magic carpets, minecarts, balloons, the Blightlands obelisks and levers, ladders and cave
  entrances (click a station to pick a destination; right-click it for Last-destination).
  An obelisk sends you to a random other obelisk, and the Edgemere and Ardenmoor levers
  each go only to the keep lever in the deep Blightlands, which goes back to either town.
  Most gangplanks have a ship tied up alongside, with a ramp up from the quay (a smaller
  cutter where the water's tight; a river landing with no room keeps a mooring post), and
  each glider waits on its own timber launch platform. Fairy rings are dialled instead: set three dials (a sky, a tree and an element) to a
  ring's code with a glimmer staff wielded (sold in the Shimmering Glade); the travel log
  lists the codes of rings you have visited. Charter fares go by distance, gliders are free once you finish Star-Crossed Letters, a balloon flight burns one log and needs
  the Firemaking level for its stop, and a canoe is shaped on the spot with an axe: the
  higher your Woodcutting, the more stops it goes. City teleport spells (law runes) are in
  the spellbook and land a moment after the cast. Home Teleport is free but
  takes about 15 seconds, breaks if you're hit or move, and then needs 30 minutes to recharge.
  Minigame Teleport works the same way to Banner Clash or the Ember Pits (pick one from its
  menu), on its own 20-minute recharge.
- **Minimap**: turns with the camera (the compass shows north), with walls and fences as white
  lines, gates and doors as red ones, and a red flag where you are walking.
- **World map**: the globe orb by the minimap opens a draggable, zoomable map with labels and
  icons for banks, shops, altars, anvils, furnaces, ranges, transport, dungeon entrances, wells
  and fountains, and quest starts (coloured by progress; the minimap shows them too). The Key shows or hides each
  kind and flashes it on hover; the search box finds places, shops and stations. Right-click the
  map and pick Set route here to plan a walk there: dots mark the way on the ground, the minimap
  and the map until you arrive (Clear route removes it).
- **Economy**: bank (scroll with the wheel or the scrollbar; up to nine tabs; placeholders keep emptied slots; a Note switch withdraws as bank notes; withdraw and deposit 1, 5, 10, X or All, or
  X, your last X amount and All-but-1 from the right-click menu), general stores (buy and sell 1, 5, 10 or 50) whose prices follow their stock
  and restock over time, a Trading Post with sell offers and buy offers for any item by name, at the quantity and price you set, that fill over time, and trades with bots (they want a fair price; take offered items back, see both sides' value, then confirm the deal on a second screen).
- **Quests**: 7 quests worth 18 quest points: The Harvest Feast, Wyrmbane (slay Vyrnax),
  The Night Watch, Wool for the Weaver, Star-Crossed Letters, The Sealed Letter and Goblin
  Truce. Finishing a quest restores your run energy and cures poison. Slayer tasks come from
  Master Orrin (Talk-to or Assignment); the task count stays on screen and in the Slayer
  skill's tooltip. Each task kill gives Slayer XP equal to the monster's Hitpoints, and from
  the fifth task in a row each finished task pays Slayer points (more on every 10th, 50th,
  100th, 250th and 1,000th), shown with the task. Right-click Orrin > Rewards to spend them:
  cancel a task (30 points, the streak is kept), block a monster for good (100 points, 4
  slots, Unblock frees one), unlock Longer Hunts (tasks half as long again, switch it off and on
  for free) or Scales and Fire (green dragon tasks from combat 50), or buy a tracking gem
  (Check tells your task, streak and points), arrows or an antipoison.
- **Bosses and minigames**: Vyrnax the dragon (bring an anti-dragon shield), the six Crypt
  Lords and their chest, Magmaw, Warlord Grukk (spend 10 Keep killcount at the Keep Door;
  Home Teleport gets you back out), and Banner Clash capture-the-flag (talk to Herald Pell).
  The big fights are walled in, each with one way in and its own sky: Vyrnax sits in a ring
  of crags with lava seeping in along the walls; the Crypt Lords guard a dark stone hall with
  a sarcophagus each, pillars and braziers; the Ember Pits are a lava-rimmed crater.
- **Treasure trails**: read a clue scroll, dig with a spade at the right spot, open the casket.
- **Random events**: every hour or two of play, a visitor appears beside you: a genie
  whose lamp gives XP in the skill you choose, a travelling baker or a tipsy miner. Talk to
  them for a gift, dismiss them, or let them wander off after a minute.
- **Animations**: the player, NPCs and bots visibly walk, run, chop, mine, fish, cook, smith,
  swing, shoot, cast, eat, pray and more; creatures attack and die. Goblins, skeletons and
  giants have their own bodies on the same rig: goblins are short and hunched with big heads
  and long ears, skeletons are bare bones you can see the spine through, and giants are broad
  with small heads and hide loincloths. No two goblins in a pack wear quite the same rags.
- **Worn gear shows**: helms, platebodies, platelegs, capes, gloves, boots and amulets are
  drawn on you and on the bots, so you can tell a bronze-clad beginner from a gilded fighter
  in an Ember cape at a glance. A helm hides your hair. Bots dress for their job and level:
  fighters in the best metal their Defence allows, woodcutters and miners in leather with
  their axe or pickaxe, traders with an amber amulet. Pures (Defence 1) skip the metal and
  the shield, and the raider brawlers fight bare-fisted in gloves. Leather gloves and boots
  are sold in Ashford and Hrimstead, and amber amulets in Dunerest.
- **Icons match the ground**: every inventory, bank and shop icon is drawn at start-up from
  the same little 3D model you see when the item lies on the floor, lit from the top-left
  with a dark outline, so a dropped bronze sword looks like the one in your pack. Potions
  show their colour on the ground too.
- **Bots have their own faces**: each bot has its own build, skin, hair style and colour,
  and beard, from the same choices you get, fixed by its name so it looks the same every
  time you play. About half are clean-shaven and only a few have gone grey.
- **Your own look**: two builds, seven skin tones, seven hair styles (from bald to a long
  braid) in nine colours, five beards, and ten tunic, eight trouser and five boot colours.
  Picked when you make a character and kept with the save; the tailor changes it any time.
- **Music by place**: 12 original synth tracks, one for each kingdom plus the open moor, the
  caves, the Blightlands and the boss arenas. A track unlocks the first time you walk into its
  area ("You have unlocked a new music track") and the music fades over as you cross into the
  next place. The music tab lists them all, red until heard, with an unlocked count; click an
  unlocked one to play it anywhere (Manual), or Area to follow your feet again. Unlocks are saved.
- **Procedural music and sound effects**, and per-character JSON saves.

Items that don't fit in your inventory drop at your feet instead of vanishing.
