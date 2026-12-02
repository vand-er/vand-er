# Blockhold

An Alpha-era style voxel survival sandbox written in Rust with [macroquad](https://macroquad.rs).
It needs no asset files: every texture and sound is generated when the game starts.

## Download

Ready-to-play builds for Windows, Mac and Linux are on the
[latest release](https://github.com/vand-er/vand-er/releases/latest) page. Unzip and run:

- **Windows**: `Blockhold.exe`. If SmartScreen warns, click *More info* → *Run anyway*.
- **Mac**: `Blockhold.app`. The first time, right-click it → *Open*
  (or System Settings → Privacy & Security → *Open Anyway*).
- **Linux**: `./blockhold`.

Saves go to `%APPDATA%\Blockhold` (Windows), `~/Library/Application Support/Blockhold` (Mac)
or `~/.local/share/blockhold` (Linux).

## Build from source

```sh
cargo run --release -p blockhold
```

On Linux you need the usual windowing and audio headers first:

```sh
sudo apt-get install libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

`cargo test` runs the headless tests for recipes, world generation, lighting, fluids,
portals, explosions, meshing and save/load.

## Controls

| Key | Action |
| --- | --- |
| WASD / Space | Move / jump (hold Space to swim up) |
| Shift / Ctrl | Sneak (won't walk off ledges) / sprint |
| Mouse | Look |
| Left click | Mine (hold) / attack |
| Right click | Place block, use item, eat, open Crafting Table / Furnace / Chest (Shift + right click places onto them instead) |
| 1–9, mouse wheel | Select hotbar slot |
| E | Inventory (2×2 crafting + armor) |
| F | Cycle render distance (Far / Normal / Short / Tiny) |
| F3 | Debug info |
| F5 / F9 | Save / load the world |
| Esc | Pause + help screen / close a menu |

In menus, left click picks up or drops a whole stack; right click splits a stack or drops one item.

## Features

- **Terrain**: Perlin hills, beaches, lakes at sea level, oak trees, 3D caves with lava pools
  near bedrock, coal/iron/diamond ores at their usual depths.
- **Lighting**: 4-bit sky light and block light flood-filled across chunk borders; torches,
  lava, glowshard and portals give off light. 20-minute day/night cycle with a moving sun and moon.
- **Distance fog** done in a shader, matched to the render distance.
- **Mining**: block hardness, the right tool per block, minimum tool tier for harvesting,
  tool durability.
- **Crafting**: planks, sticks, torches, crafting table, chest, furnace, TNT, Flint and Steel,
  wooden/stone/iron/diamond pickaxes, axes, shovels and swords, and iron/diamond armor.
- **Furnace**: smelts iron ore, sand → glass, cobblestone → stone, logs → coal, cooks porkchops.
  Burns coal, planks, logs or sticks.
- **Chests**: each placed chest has its own 27 slots. Breaking it gives you its contents.
- **Armor**: 4 slots, up to 80% damage reduction, wears down as you take hits.
- **Survival**: 10 hearts, fall damage, lava damage, drowning-free swimming, eating, and losing
  your items on death.
- **Mobs**: pigs and sheep by day; zombies, skeletons (they shoot arrows) and blastlings
  (they explode) in the dark. Undead burn in sunlight. Ash ghouls in the Underworld are neutral
  until you hit one, and then the whole pack turns on you.
- **Fluids**: water and lava spread a limited distance when disturbed; where they meet they
  turn into obsidian, stone or cobblestone.
- **Saplings** drop from leaves and grow into trees.
- **TNT**: light it with Flint and Steel; it chain-reacts and blows up chests.
- **Underworld**: build a 4×5 obsidian frame (either orientation), light the inside with
  Flint and Steel, and stand in the portal. A return portal is built where you arrive.
- **Save / load** of both dimensions, the player, inventory, armor, furnace and every chest.

## Recipes

Grid positions are numbered 0–8, row by row from the top left.

| Result | Pattern |
| --- | --- |
| 4 Planks | 1 Log, anywhere |
| 4 Sticks | Planks above Planks |
| 4 Torches | Coal above Stick |
| Crafting Table | 2×2 Planks |
| Chest / Furnace | Ring of 8 Planks / Cobblestone |
| Flint and Steel | Iron Ingot + Coal |
| TNT | Gunpowder on 0,2,4,6,8; Sand on 1,3,5,7 |
| Pickaxe | Material on 0,1,2; Sticks on 4,7 |
| Axe | Material on 0,1,3 (or 1,2,5); Sticks on 4,7 |
| Shovel | Material on 1; Sticks on 4,7 |
| Sword | Material on 1,4; Stick on 7 |
| Helmet / Chestplate / Leggings / Boots | Standard armor shapes in iron or diamond |

## Code layout

| File | Contents |
| --- | --- |
| `src/main.rs` | Game loop, input, rendering (including the fog shader), HUD and inventory screens |
| `src/world.rs` | Chunks, terrain generation, meshing, lighting, fluids, saplings, explosions, portals, chests |
| `src/player.rs` | Physics, collision, damage, armor, inventory helpers |
| `src/mob.rs` | Mob AI, spawning, combat, arrows, box-model rendering |
| `src/item.rs` | Blocks, items, tools, armor, mining rules, smelting and crafting recipes |
| `src/atlas.rs` | Procedural 32×32 texture atlas |
| `src/audio.rs` | Procedural sound effects |
| `src/save.rs` | Binary save format |
