# Creative mode: inspecting the world

Tools for walking the generated continent, *seeing* what looks wrong, and checking a
fix. All commands run from `driftmoor/` (the crate directory). The binary lives in the
workspace target dir: `../target/debug/driftmoor`. Map facts: 1400 x 1400 tiles,
surface is `y < 1040`, dungeons are the band `y >= 1060`. `x` grows east, `y` grows
south (down in every picture).

## 1. Headless inspector (no window, ~1 s after the build)

```sh
DRIFTMOOR_INSPECT="x,y,w,h" DRIFTMOOR_INSPECT_OUT=/tmp/insp/area.png \
  cargo test inspect_rect -- --ignored --nocapture
```

* Writes `area.png` (already upright, no `convert -flip` needed) and `area.txt`.
* Scale is automatic (8 px/tile for small rects, down to 1 for the whole map, so the
  picture stays about 4000 px); force it with `DRIFTMOOR_INSPECT_SCALE=6`.
* Without `DRIFTMOOR_INSPECT` it inspects the whole surface `0,0,1400,1040`.
* Picture: rulers with tile coordinates every 10 tiles (50/100 when zoomed out),
  thin grid lines on the same tiles. Markers: red = shopkeeper, orange = banker,
  magenta = monster, pink = other NPC, yellow = bank booth, cyan = transport,
  orange square = gate/door, light blue = fishing spot, brown = ore, dark green =
  tree, white = other object, small white dot = item spawn, yellow cross = map label,
  **red box = warning**. Castle walls are dark slate, house walls red-brown.
* `area.txt` lists warnings, map labels, region names, transport stations
  (name, kind, network, cost, arrival tile), shops, NPC spawns, objects and item
  spawns in the rect, each with tile coordinates.
* The console prints warning counts by kind and the first 40 warnings.

Warning kinds (heuristics; check the picture before "fixing"):

| kind | meaning |
| --- | --- |
| `npc-unreachable`, `monster-unreachable`, `shop-unreachable`, `bank-unreachable`, `object-unreachable`, `tree-unreachable`, `item-unreachable` | not next to any tile reachable from Millbrook by walking + transport (same BFS as the `everything_is_reachable` test) |
| `npc-in-wall` / `npc-boxed-in` | spawn tile is not walkable / has no open neighbour |
| `object-on-wall` | object on non-walkable terrain |
| `station-arrival-blocked` / `station-lonely` | travellers land on a blocked tile / network has one stop |
| `gate-blocked` | gate or door object without open tiles on two opposite sides |
| `door-onto-wall` / `door-blocked` | a 1-tile gap in a straight wall that opens onto a wall / onto water or a blocking object |
| `river-dead-end` | a long thin water body that reaches neither the sea nor a lake (both ends given) |
| `water-speck` | inland water of < 12 tiles (beach pockets next to big water are ignored) |
| `bridge-over-land` | bridge tiles with no water beside them |
| `bridge-isolated` / `bridge-dead-end` | bridge with no walkable end / only one landing (jetties into the sea or near a ship/fishing spot are ignored) |

Examples:

```sh
mkdir -p /tmp/insp
# 80x60 crop around Millbrook (labelled at 840,612) at 8 px/tile
DRIFTMOOR_INSPECT="800,580,80,60" DRIFTMOOR_INSPECT_OUT=/tmp/insp/millbrook.png cargo test inspect_rect -- --ignored --nocapture
# Whole surface warnings (picture at 2 px/tile)
DRIFTMOOR_INSPECT_OUT=/tmp/insp/all.png cargo test inspect_rect -- --ignored --nocapture
```

The plain one-pixel-per-tile map still exists (this one *does* need flipping):

```sh
DRIFTMOOR_MAP_PNG=/tmp/map.png cargo test export_map_png -- --nocapture && convert -flip /tmp/map.png /tmp/map.png
```

## 2. In-game screenshots at given tiles (non-interactive, under Xvfb)

```sh
cargo build
Xvfb :97 -screen 0 1280x1024x24 &          # once per machine session
DISPLAY=:97 DRIFTMOOR_CREATIVE=1 DRIFTMOOR_TOUR=/tmp/shots \
  DRIFTMOOR_SHOTS="351,688,river-end;866,610,bridge,30;575,200,castle,20,1.5" \
  ../target/debug/driftmoor
```

* Each entry is `x,y,name[,cam_dist[,yaw]]`, entries separated by `;`. The player is
  put exactly on that tile (even inside a wall), and `/tmp/shots/NN-name.png` is saved
  (already upright). Exits by itself after the last shot (~1-2 s total).
* `cam_dist` zooms out (game default ~22, allowed 6..50; the world is only drawn 26
  tiles around the player). `yaw` is the camera heading in radians.
* With `DRIFTMOOR_CREATIVE=1` the shots include the label overlay: coordinates every 5
  tiles, object names + coordinates (blue), NPC names + coordinates (yellow),
  transport stops with their network (cyan), map labels (gold). Leave it out for a
  clean player's-eye picture.
* Without `DRIFTMOOR_SHOTS`, `DRIFTMOOR_TOUR=dir` runs the full UI tour as before.
* ALSA/audio errors printed under Xvfb are harmless.

## 3. Creative mode when playing

```sh
DRIFTMOOR_CREATIVE=1 ../target/debug/driftmoor
```

* No-clip: "Walk here" goes in a straight line through walls, water and rock.
* Invulnerable: no damage, no poison, hitpoints refilled every tick.
* `T`: teleport to the tile under the mouse; with the world map open (minimap globe
  button), teleport to the spot under the mouse on the map.
* Chat `::tele x,y` (press Enter, type, Enter): teleport to exact coordinates.
* `G`: toggle the label overlay (on by default). The bottom bar of the view shows your
  tile and the tile + terrain under the mouse.

Creative mode changes nothing unless `DRIFTMOOR_CREATIVE` is set (to anything but `0`).

## 4. Scripted demo scenes (store-page screenshots and video)

```sh
DISPLAY=:97 DRIFTMOOR_DEMO=combat DRIFTMOOR_DEMO_SECS=7 DRIFTMOOR_DEMO_SHOTS=2,4.75 \
  DRIFTMOOR_DEMO_OUT=/tmp/demo ../target/release/driftmoor
```

* Logs in a throwaway character (saved under `DRIFTMOOR_DEMO_OUT/demo-data`), stages
  the scene, then plays it in real time with a timeline driving the player and camera
  (`src/tools/demo.rs`). Scenes: `town`, `explore`, `chop`, `fish`, `mine`, `combat`,
  `quest`, `boss`, `map` (opens the world map and shows all of it), and endgame scenes
  with a maxed character: `pits` (Ember Pits waves then Magmaw), `crypts` (last brother
  and the chest), `keep` (10 kc then Warlord Grukk), `blight` (PK bots by an obelisk),
  `clash` (Banner Clash), `market` (Trading Post offers), `skills` (maxed Skills tab).
* The camera and mouse are driven by an improvised "hand": uneven bursty turns with
  overshoot, pauses, tilts, zoom in wheel notches, click-to-walk with a lagging camera
  and a drawn cursor. Everything random comes from a per-scene seed.
* Prints `DEMO-START` when the scene clock starts (after a 1.5 s warm-up) and
  `DEMO-END` before exiting, so a recorder can start in sync, e.g.
  `ffmpeg -f x11grab -draw_mouse 0 -framerate 30 -video_size 1020x671 -i :97.0+0,0 -t 7 clip.mkv`.
* `DRIFTMOOR_DEMO_SHOTS=t1,t2` saves `<scene>-<t>.png` at those scene times.
* `DRIFTMOOR_DEMO_ZOOM=0.7` scales the camera distances; `DRIFTMOOR_DEMO_AT=x,y` picks
  the tree for `chop`; `DRIFTMOOR_DEMO_BOSS=<name>` the boss for `boss` (default Vyrnax).
* `DRIFTMOOR_DEMO_SEED=n` varies the take; `DRIFTMOOR_DEMO_CURSOR=0` hides the cursor;
  `DRIFTMOOR_DEMO_STILL=1` keeps the camera still; `DRIFTMOOR_DEMO_NAME` sets the
  character name; `DRIFTMOOR_DEMO_SAY="1.5:text;4:more"` makes the player say lines
  (overhead + a chat line from "dev"); `DRIFTMOOR_DEMO_BANNER=text` shows text in the
  area banner; `DRIFTMOOR_DEMO_MUSIC=0` mutes music; `DRIFTMOOR_DEMO_WAVE=n` picks the
  starting Ember Pits wave.
* The itch media in `itch/media/` were made this way; see `itch/MEDIA.md`.

## Typical loop for fixing something

1. Run the whole-surface inspector, pick a warning, note its coordinates.
2. Inspect a ~60x60 crop around it and read the `.txt`.
3. Take an in-game shot (`DRIFTMOOR_SHOTS`) to see it as a player would.
4. Fix the kingdom file in `src/worldgen/regions/<kingdom>.rs` (or `base.rs`,
   `transport.rs`), re-run steps 2-3, then `cargo test`.
