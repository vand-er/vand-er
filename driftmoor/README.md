# Driftmoor

A tick-based fantasy MMO simulation you play alone: the world runs on 600 ms game ticks,
and two dozen bots live in it like other players. They chop trees, mine, fish, fight, bank,
chat, trade with you, climb the leaderboard and hunt you in the Blightlands. Written in Rust
with [macroquad](https://macroquad.rs); no asset files.

## Download

Ready-to-play builds for Windows, Mac and Linux are on the
[latest release](https://github.com/vand-er/vand-er/releases/latest) page (the `Driftmoor-*` files).
Saves go to `%APPDATA%\Driftmoor` (Windows), `~/Library/Application Support/Driftmoor` (Mac)
or `~/.local/share/driftmoor` (Linux).

## Build from source

```sh
cargo run --release -p driftmoor
```

On Linux install `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev` first.
`cargo test -p driftmoor` runs the test suite.

## Controls

| Input | Action |
| --- | --- |
| Left click | Default action (walk, attack, talk, chop, mine, bank…) |
| Right click | Menu with every option for what's under the mouse |
| Minimap click | Walk there |
| Arrow keys / mouse wheel | Rotate / zoom the camera |
| Run orb | Toggle running |
| Enter | Type in public chat (bots answer some questions, e.g. "wc lvl?") |
| H | Leaderboard |
| M | Music on/off |
| F5 / F9 | Save / load |

Sidebar tabs: combat styles and special attack, skills, quests, inventory, equipment,
prayers and the spellbook. Click an inventory item to use, eat, bury or equip it; right click drops it.

## What's in it

- **Skills 1–99**: Attack, Strength, Defence, Hitpoints, Ranged, Magic, Prayer, Woodcutting,
  Mining, Fishing, Cooking, Firemaking, Smithing, Crafting, Fletching, Herblore, Thieving,
  Agility, Runebinding, Farming, Construction, Hunter and Slayer.
- **Combat**: accuracy and max-hit rolls from levels and gear, four melee styles, bows and
  arrows, spells (Gust Bolt, Flame Bolt, Frost Storm, Crimson Drain), prayers, poison, and
  special attacks for the Venomfang dagger, Voidlash whip and Warlord greatsword.
- **Places**: Millbrook (castle, courtyard, cow field), Fenwick village and bank, Millbrook
  Marsh, Raiders' Camp, Ashford with its Trading Post, Edgemere, the Blightlands (PvP), the
  Cinder Isle lair, the Sunken Crypts, the Ember Pits and Warlord's Keep.
- **Economy**: bank (scroll with the wheel), general store, a Trading Post with buy/sell
  offers that fill over time, and trades with bots (they want a fair price).
- **Quests**: The Harvest Feast (Baker Hilda), Wyrmbane (the Guildmaster; slay Vyrnax),
  plus Slayer tasks from Master Orrin.
- **Bosses and minigames**: Vyrnax the dragon (bring an anti-dragon shield), the six Crypt
  Lords and their chest, Magmaw, Warlord Grukk (spend 10 Keep killcount at the Keep Door;
  Home Teleport gets you back out), and Banner Clash capture-the-flag (talk to Herald Pell).
- **Treasure trails**: read a clue scroll, dig with a spade at the right spot, open the casket.
- **Random events**: a genie with an XP lamp, a travelling baker, a tipsy miner, and the occasional rabid rooster.
- **Procedural music and sound effects**, and JSON save/load.

Items that don't fit in your inventory drop at your feet instead of vanishing.
