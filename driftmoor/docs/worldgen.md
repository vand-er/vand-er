# Building towns and places

How the continent is generated, for anyone placing buildings, stations or terrain in a town.
Place names and positions are in `driftmoor/WORLD.md`; the town polish plan is spec #284, and
each town's counterpart, sizing and loop sheet are in [towns/](towns/README.md).

## Pipeline

`worldgen::generate()` runs, in order: paint the base terrain, stamp the old map's sites,
build each kingdom (`worldgen/regions/<kingdom>.rs`), build transport, decorate, place
waystones. Each town is its own unit, `worldgen/regions/<kingdom>/<town>.rs`, whose `build`
the kingdom file calls; the kingdom file keeps the places that are not towns and the shared
helpers. Later passes can't build over tiles an earlier pass `reserve`d or `protect`ed,
so if something you place doesn't appear, look for a reservation first.

## The Builder

All in `worldgen/mod.rs`; read the doc comment on each before using it.

- Terrain: `set`, `fill`, `ellipse`, `blob`, `polygon`, `plaza`, `river`, `ridge`.
- Roads: `road` (overland) and `street` (in town). `road_atlas`, `river_atlas` and
  `polygon_atlas` take atlas coordinates.
- Walls: `town_wall(a, b, gates)`, `ring`.
- Buildings: `building(a, b, wall, floor, doors)` is the one building helper. It lays the
  floor, puts walls on tile edges and a door object in each doorway, and records the
  building (footprint, doors with the first as the front door, roof and its kingdom's
  style) in `buildings`, from which the roofs are drawn. Wrappers: `house` (timber, closed
  door), `hall` (stone, open doors), `bank`, `tower` (a spire tower; its door stands open),
  `keep` (a tile-walled castle), `fenced` (a pen: not a building, no roof). Kingdom files add
  their own wrappers (cottage, hut, shop_house…): check the top of the file you're in.
- Objects: `object(p, kind)` needs a walkable, empty tile and returns `None` otherwise.
  Stations are `ObjectKind`s in `world.rs`. Also `mine`, `forest`, `scenery`, `bank`
  (a whole bank hall), `bank_booths`, `shop` (keeper and stock only, no building).
- Names: `label` (map label), `region` (area name).
- Travel: `station`, `link` (ladders, stairs, cave entrances).

Buildings are in `driftmoor-core/src/buildings.rs`: `World::buildings` lists every one
(`Building { min, max, doors, roof, style }`, `Door { pos, side }` with `outside()`). Older
tile-walled houses and the Millbrook keep are found and recorded at the end of generation,
and each doorway in them (one door per opening, in its middle) gets a door that stands open
(`DoorState::Fixed`), so no route changes. A tower whose door lies inside its ring is a
closed turret, recorded with no door. Roofs are in `driftmoor-core/src/roofs.rs` (data,
`World::roofs`, one per building in the same order) and `driftmoor/src/render/roofs.rs`
(drawing and hiding). Their covering comes from the region palette.

## The old map

`legacy_stamp` copies sites from the original 128x160 map (`world.rs` `legacy_grid`, sites
in `legacy.rs`) into the continent and reserves them. `legacy(x, y)` converts old
coordinates and is used across bots, quests, clues, respawn and tests, so moving an old
site breaks those references. Named anchors (spec #284) replace them.

## Named anchors

A named anchor is a named point ("Millbrook bank", "Keep door") that rules and tests use
instead of a coordinate (`driftmoor-core/src/anchors.rs`). Declare it where the place is
built: `b.anchor(name, p)`, or `b.anchor_object(name, near, kind)` for the nearest object of
a kind (a booth of the bank you just built). Places still copied from the old map declare
theirs in `worldgen/legacy_anchors.rs`, one list per site; a rebuilt town moves its lines
into its own build code. Look one up with `world.anchor(name)`, or `anchors::anchor(name)`
with no world at hand. An undeclared name panics, and so does a name declared twice.

Bots and respawn read only anchors. Each bot starts at "<place> <bot>'s spot" (`bots.rs`,
e.g. "Cow field CowhideKing's spot") and wanders around it; a bot with a full pack and no
booth in reach walks to "Fenwick bank front". Each respawn point is "<town> respawn"
(`respawn.rs`), and the town's steward stands on the nearest free tile. A rebuilt town
that keeps its bots or respawn point must declare these names.

## Seeing a town

- Inspector, no window needed: renders a PNG crop with objects and NPCs marked, writes a
  text listing of the rectangle, and warns about doors onto walls and unreachable things.
  `DRIFTMOOR_INSPECT="x,y,w,h" DRIFTMOOR_INSPECT_OUT=out.png cargo test inspect_rect -- --ignored --nocapture`
- In-game shots at chosen tiles (needs Xvfb, see `CLAUDE.md`):
  `DRIFTMOOR_CREATIVE=1 DRIFTMOOR_TOUR=<dir> DRIFTMOOR_SHOTS="x,y,name[,dist[,yaw]];..." driftmoor`.
  `DRIFTMOOR_TOUR_FREEZE=1` makes shots repeatable.

## Tests that pin towns

- `worldgen_tests`: `everything_is_reachable` (every NPC, object and item spawn reachable
  from Millbrook) and `generation_is_fast_enough`.
- `loop_sheet_tests` Seam 1 also checks every building door (`door_problems`): a door
  object on its building's rim, opening onto a walkable tile reachable from Millbrook.
- `anchors.rs`: Millbrook bank and the keep door anchors hold their objects; unknown names panic.
- `driftmoor-core/tests/anchored_minigames.rs`: quests, clues, the keep, bosses and Banner
  Clash read no old-map coordinate, and their anchors stay where the old map put them.
- `feature_tests`: Millbrook has a bank, region names and bounds, map icons, keep doors,
  and the skill tests that find the nearest station (fishing, smithing, cooking, banking).
- `loop_sheet_tests`: both read the loop sheets in `driftmoor-core/src/data/loop_sheets.rs`.
  Seam 1 checks every loop point's anchor holds its station or source, every leg walks
  within its tolerance of the sheet, and every steward is placed and reachable. Seam 2 has a
  bot run each loop once within its tick limit, going wherever the bots' own loop logic
  (`driftmoor-core/src/bot_loops.rs`, `LoopRun`) sends it: nearest source, then nearest
  station, then nearest store (it banks all but its kit), then back. Object points work;
  NPC points (drops, shops) still fail with "can't use ... yet". A town is added to both by
  adding its row. A level-3 character dies to aggressive monsters on the way ("died ...");
  `run_with` lets a test give it combat levels.
- In-game skilling bots (`bots.rs`) run their town's loops from the same table: a bot
  whose role trains a skill takes the loops gaining that skill's XP in the town whose loop
  points lie nearest its spawn (within `bot_loops::HOME_REACH`); with none, it keeps its
  old gather-and-bank routine. A row is all a town needs for loop bots. `tests.rs`:
  `marsh_fishers_run_millbrooks_fishing_loop`.
- `tests.rs`: cow-pen bots can reach the bank.
- `legacy.rs`: old-map sites don't overlap.
- Bot routes and spawns in `bots.rs` and respawn points in `respawn.rs` use fixed positions.
- `world_fingerprint` (ignored) prints a hash of the whole generated world. Run it before
  and after a change that should move nothing (a refactor, a file split) and compare:
  `cargo test -p driftmoor-core world_fingerprint -- --ignored --nocapture`.
