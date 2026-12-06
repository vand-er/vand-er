# Driftmoor architecture: where everything goes

The target structure for Driftmoor once the 260 survey changes (GitHub epics #2-#11) are in, and
the rules that keep it easy to change. Written December 2026 against the tree at `claude/awesome-cray-a31gad`.

The short version: **a pure, deterministic simulation that knows nothing about the screen, and a
presentation layer that only reads it**. Input goes in as commands, results come out as events.
Rules and content live in one place each. Every change is a small, tested vertical slice.

## Why change the shape now

Today:

| Fact | Where | Why it hurts the 260 changes |
| --- | --- | --- |
| `main.rs` was 3,992 lines (2,408 after step 3). `GameState` holds every system, and `game_tick` alone is ~660 lines | `src/main.rs:94-2490` | Tick order, death, regen, eat delay, auto-retaliate and NPC chasing all have to be edited in the same function. Conflicts between parallel agents are guaranteed. |
| Clicks were handled in `execute_action` (~600 lines) and `handle_object_interaction` (~320 lines); split in step 3 | `src/sim/commands/`, `src/sim/objects.rs` | Every skilling, bank and menu change touches one giant match. |
| Rules modules import macroquad for `Color` and its global `rand::gen_range` | `items.rs`, `combat.rs`, `bots.rs`, `economy.rs`, `trade.rs` ... | The simulation can't be built or tested without the graphics crate, and random rolls aren't seeded per game. Tick-exact tests are luck. |
| Rendering helpers live in `main.rs` next to rules (`draw_creature_3d`, `draw_transport`, `draw_hitsplats_and_name`) | `src/main.rs:2492-2920` | Terrain height and planes change rendering and pathing together. Today they are tangled. |
| Content is code: items, recipes and stations are match arms spread across files | `items.rs`, `main.rs:762`, `main.rs:1547` | Adding bars, potions doses or fishing spots means editing logic, not data. |

## Target layout

Two crates in the existing workspace. The split is the point: the compiler then *enforces* that
rules never depend on the screen (orthogonality you can't accidentally break).

```
driftmoor-core/                 lib. No macroquad. Deterministic. Everything a test needs.
  src/lib.rs
  src/rng.rs                    one seeded RNG owned by the game state (replaces macroquad rand)
  src/data/                     content as data tables, not logic
    items.rs                    ItemDef table: id, name, value, slot, bonuses, stackable, noted form
    creatures.rs                monster/boss stats, attack styles, drop tables, respawn, aggression
    skills/                     one table per skill: rocks, trees, fishing spots, recipes, bars, potions
    shops.rs, quests.rs, spells.rs, prayers.rs, transport.rs
  src/rules/                    OSRS formulas as small pure functions, each citing its wiki page
    accuracy.rs, max_hit.rs, xp.rs (curve, tenths), run_energy.rs, gather_chance.rs, regen.rs
  src/world/
    tiles.rs                    terrain, collision flags per tile edge, heights, planes
    path.rs                     player BFS (OSRS 128x128 rules) + npc_step (naive chase, safespots)
    regions.rs, worldgen/       (moved from src/worldgen)
  src/sim/
    state.rs                    GameState: small components (player, npcs, bots, ground items, timers)
    tick.rs                     THE tick order, in one ordered list (see below)
    command.rs                  Command enum: everything a player can ask for (replaces ContextAction)
    event.rs                    Event enum: what happened (XpDrop, Hitsplat, Sound, Message, LevelUp...)
    queue.rs                    OSRS-style action queue: weak/normal/strong, delays, interrupts
    player.rs, npc.rs, bots.rs, death.rs, ground_items.rs
    combat/                     melee, ranged, magic, prayer, specials, projectiles/hit delay
    skills/                     one file per skill: its tick behaviour, using rules/ and data/
    interfaces/                 bank, shop, trade, equipment, make-x: state and validation only
  src/settings.rs               one Settings struct for every option and plugin-style toggle, saved
  src/save.rs                   versioned SaveData plus migrations (vN -> vN+1), round-trip tested
  tests/                        feature tests: drive the sim with Commands, assert on state and Events

driftmoor/                      bin. Window, input, drawing, sound, dev tools.
  src/main.rs                   <= 200 lines: window config, loop: input -> core.tick -> render
  src/app/                      screens and flow: login, session, autosave, settings screen
  src/input/                    mouse/keys -> Command; right-click menus; key remapping; menu swaps
  src/render/
    scene.rs                    draws the world from core state with tick interpolation
    terrain.rs                  height mesh, slope shading, water, cliffs, bridges, roof hiding
    lit.rs                      LIGHT and LitBatch: one light, lit boxes/spheres/cylinders/cones
                                batched into meshes; walls, scenery, creatures and characters
    seed.rs, rocks.rs, trees.rs stable per-tile variation; mining-rock and tree models
    deadland.rs                 bones, stones and dead tufts littering the Blightlands' ash
    actors.rs, objects.rs, ground_items.rs, effects.rs (hitsplats, click crosses, projectiles)
    camera.rs, palette.rs (every colour lives here, not in core)
  src/ui/                       frame.rs plus one file per window or tab: inventory, bank, shop,
                                skills, quests, combat, prayer, spellbook, settings, chat, orbs, overlays,
                                minimap (it takes clicks, so it sits with the interface)
  src/assets/                   icons, item_models, creature_models, anim (art only)
  src/audio/                    plays Events as sounds and music regions
  src/tools/                    demo, tour, anim_tour, inspect, creative, banner art
```

### The tick, in one place

OSRS's feel comes from a fixed order inside each 600 ms tick. Today it's implicit in the line order
of `game_tick`. In the target, `sim/tick.rs` is a short list of phases, each a call into its own
module, with a doc comment linking the wiki page that defines the order:

1. Apply queued commands (clicks arrive between ticks and are processed in order)
2. Player: timers and delays (eat, bury, attack cooldown), action queue, movement (walk 1 tile, run 2)
3. NPCs: aggression checks, `npc_step` movement, attacks
4. Bots: same rules as players, via the same Command path
5. Resolve hits whose delay has elapsed (projectile hit delay), deaths, drops
6. World timers: resource respawns, ground item visibility and despawn, fires, gravestones
7. Regeneration: HP every 100 ticks, prayer drain, run energy, special attack energy
8. Emit Events for the presentation layer

### Lighting

Every model in the 3D view is built through `render::lit::LitBatch` (`cube`, `block`,
`cube_faces_in`, `sphere`, `ellipsoid`, `cylinder`, `cone`, and `cube_in`/`rod_in` in an
explicit frame; shapes go in the batch's `frame`). Each face is shaded once on the CPU from the
one `lit::LIGHT` direction (`lit::brightness`), then tinted (`alpha`, `flash`) and faded into
`fog`. Faces gather into meshes of at most 4,800 indices, so a whole scene is a handful of draw
calls. No outlines, no shaders: form comes from the light. New models use the batch, not raw
`draw_cube`.

Per-tile variation (lump layout, scale, turn) comes from `render::seed::Seeded::at(p)` /
`Seeded::tile(x, y)`, a hash of the tile, so models never flicker or reshuffle between frames
and nothing is stored. `render::rocks::ore_rock(b, p, Some(vein) | None)` builds mining rocks
(grey stone lumps with ore chunks; `None` is the mined-out rock).
`render::trees::tree_look(world, kind, pos) -> Option<TreeLook>` picks Normal, Oak, Willow,
Dead or Pine from where a tree stands (Blightlands, haunted lands via
`worldgen::base::in_haunted_lands`, snow, sand); `draw_tree(b, look, snowy, p)` builds it on its tile's
seed (stumps stay in `objects::draw_stump`). Leaves stay above a standing player's
head outside the trunk's own tile (tested against `Body::Human.frame()`).

### Terrain height

The ground has one height per tile corner: `driftmoor_core::heightfield::Heightfield`
(`corner(cx, cy)`, `tile_corners(x, y)` as NW, NE, SE, SW, `height_at(x, z)` on the tile's two
triangles, folded along the flatter diagonal (`Heightfield::folds_nw_se`, which the drawn mesh
uses too), `ray_hit(origin, dir, max_t)` for picking). `worldgen::heights::build(&tiles)` makes it
from the finished terrain with seeded value noise: rolling hills up to `heights::HILL` on open
land that ramp down to level within a few tiles of water, floors, walls, bridges and the
ditch, so towns and rivers stay at height 0; dungeons are flat. Every building stands level
(#294): `heights::build(tiles, peaks, buildings)` marks each footprint (`heights::footprints`:
the tiles a building `covers`, less water and rock) as level ground whatever it was built on,
so its floor and every wall corner lie at one height and the land around settles to it at a
walking grade; beside water its corners stay on the bank (no `BANK_DROP` or ditch cut under
its walls). The real-world test `the_real_world_has_hills_mountains_and_flat_water` holds every
footprint corner and wall end to its building's level. It is never saved: it lives in
`World::heights` (an `Arc`, shared by every copy of the world) and is rebuilt with the world.
`World::height_at(x, z)` is the one way to ask; tile (x, y)'s centre is (x + 0.5, y + 0.5).

Height is presentation and picking only: movement, paths and line of sight stay on the 2D
tile grid. In `driftmoor/`, `render::camera::tile_ground(world, pos)` and
`on_ground(world, p)` put things on the ground (actors via `actors::npc_world` /
`bot_world`, the player in `Scene::new`, objects, ground items, markers, projectiles), and
`screen_ray_to_ground(cam, world, mx, my)` marches the mouse ray over the heights
(`camera::ray_to_tile`), so a click on a slope lands on the tile under the mouse.
`render::terrain` draws each tile as two triangles folded along the flatter diagonal
(`tile_triangles`), each shaded once by its slope (`slope_light`); raised blocks reach down
to their tile's lowest corner (`block_span`). Later steps change the corner heights in
`worldgen::heights`, not the drawing.

Mountains (#38) are raised ground, not blocks. A corner ringed by four `Terrain::Rock` tiles
(`heights::mountain_corner`) rises from a crag of about 1.5 at the rock's edge to craggy
peaks up to `heights::PEAK` (4.0) five tiles in. Open land within a few tiles takes a share of
that mass as foothills, so roads climb through passes at a walking grade (a test holds every
walkable tile's corner steps under 0.8). Level ground inside the mountains (a yard, a lake)
lies flat on a shelf at its lowest foothill height, which is 0 in the lowlands. Collision is
unchanged: rock is still impassable. In `render::terrain`, rock that is part of a mountain
(`heights::in_mountain`) is drawn as the ground itself: triangles steeper than about 50
degrees (`is_cliff`) take the darker `pal::CLIFF`, about one tile in ten carries a
`rocks::boulder`, and the ragged rock tiles along a mountain's edge are big dark boulders.
Lone rocks (headstones, pillars, single outcrops) keep their lit blocks.

Lone peaks (#133) are shaped by worldgen, not by the rock: `Builder::peak(c, rx, ry, height)`
records a `heights::Peak`, and `heights::build(tiles, peaks)` adds `Peak::lift` (a rounded
dome, flat-ish on top, with a wavering rim) to the soft part of every corner under it, so the
roads, snow and rock on it all climb (`build_sized` is the no-peak form the synthetic tests
use; `build_shaped` takes both). Frostpeak is the one peak today: a 5.5-tile dome with a snow
cap, grey crags on its flanks and grass at its foot, and on top a ring of lone rock tiles
round an altar. Lone rock on snow is drawn as a standing stone (`terrain::standing_stone`: a
tapered blue-grey slab with snow on its head, `pal::STANDING_STONE`). Trees on snow above
`trees::TREE_LINE` (2.5) are bare, and bare trees in snow carry snow on their branches.

Biome borders (#195) follow no ruler. In `worldgen::base`, `paint_ground_polygon` tests each
tile at a point pushed up to `BORDER_WARP` (7) tiles by low-frequency noise (`wobble`, built
on `heights::value_noise`), except along the sea, so the desert, the haunted lands and the
elven woods have wandering edges. The frozen north ends where `wobble` bends its snow line
(up to 13 tiles either way), the troll highlands carry snow in noise drifts (`drift`) that
thin out at the edges, and the Blightlands' ash gives out raggedly a few tiles short of its
open east side (its rule rectangle and the ditch are unchanged). `Builder::blob` uses smooth
noise too, so lakes, swamps and outcrops have bending edges instead of single-tile specks.
How much a tile rolls into hills is averaged over 5x5 tiles, so heights settle where sand or
marsh meets grass. In `render::terrain`, open ground that blends takes its corner colour from
`biome_corner`: the blending ground within `BLEND_R` (2) tiles, the four touching tiles
weighted 3 to 1, computed once per corner per frame. Grass a tile or two from snow is
already frosted, and sand and ash fade in over a few tiles.

The Blightlands ditch (#194) is a dug trench, not a stripe. In `worldgen::heights`, the corners
of each open `BlightDitch` tile drop to a floor `DITCH_DEPTH` (0.45..0.65) down that wanders
along its length; the tiles either side are its walls (`heights::in_ditch`), and along
stretches of the north side (`wide_wall`) the wall reaches out a second tile so the edge
wanders. The lip keeps a third of its height and crumbles a little, and the rings beyond ease
down to it (`DITCH_EASE`), so every step stays walkable. Where a road meets the ditch
(`heights::ditch_crossing`) it is filled in: a level causeway drawn as the road. The row is
still the one `BLIGHT_DITCH_Y` the rules use; only its shape changed. `render::terrain` draws
the floor in `pal::BLIGHT_DITCH` (dark earth) and the walls in `pal::DITCH_BANK` with a crisp
edge (`ditch_trench`); lone rocks on the ash are boulders (`ash_outcrop`). Worldgen stands dead
trees (plain `Tree` objects, drawn dead by `trees::tree_look`) on about 0.6% of the ash, and
`render::deadland::ash_litter` scatters bones, stones and dry tufts on about 1 ash tile in 6
(and `ditch_stones` on the trench floor), from the tile's seed, low enough to walk over.

Water (#76) lies `heights::WATER_SINK` (0.3) below its banks. Each corner drops by how many of
its four tiles are wet (`BANK_DROP`: 1 wet tile stays up, 2 dips just under the water, 3 lies
deeper, 4 is the bed at -0.7; a lone pool tile drops 0.4 all round), so the banks slope in and
the waterline is wherever the ground crosses the water's level. On a staircase of water tiles
that line is one straight diagonal (a test checks every crossing lies on `x + z = c`). Besides
the corners, `Heightfield` holds two flat surfaces: `water_level(x, y)` over water tiles and
the tiles beside them, and `deck(x, y)` for bridge tiles over water (below); corners where a
bridge meets dry land stay up, so a deck's ends meet the bank flush.
`surface_at(x, z)` (and `World::surface_at`) is the deck, the water or the ground, whichever
is on top; `on_ground`, `tile_ground`, markers, path outlines and `ray_hit` use it, so fishing
spots float and a click on water lands on the water. `render::terrain` draws the bed under
the water's tiles in the bank's colour where it rises out, then one opaque sheet per tile at
the water level (`GroundMesh::water`): its colour comes from the depth at each corner
(`water_tone`: pale `pal::WATER_SHALLOW` over the sloping banks, `pal::WATER` over the bed)
and each triangle drifts slowly in brightness (`ripple`). It is opaque on purpose: nothing to
sort, and the WebGL canvas stays opaque.

Bridges and piers (#75) are raised decks, not ground. A bridge tile is over the water when
water lies beside it, when it sits between two such tiles (the middle of a wide bridge), or
when its patch of bridge touches no land (the inside of a pier's broad end); those tiles are
wet, so the bed runs on under them. `heights::bridge_decks` groups them into 4-connected
stretches: one that meets walkable land in two or more places apart is a bridge, else a
pier. `Heightfield::deck(x, y) -> Option<heightfield::Deck>` gives each tile's `corners`
(NW, NE, SE, SW), `along_x` (the way it runs) and `bridge`. A bridge climbs from each bank
over `BRIDGE_RAMP` (2) tiles to `heights::BRIDGE_RISE` (0.4) above it; a pier rises
`heights::PIER_RISE` (0.1) within its first tile. Corners touching land stay at the bank, so
the ends meet the ground flush. `Deck::height_at(tx, tz)` is bilinear and `surface_at` uses
it, so actors, objects and clicks follow the ramps (feature test
`walking_over_a_raised_bridge`). Movement is unchanged: the tile grid has no planes, so
nothing passes under a bridge yet. `render::terrain::draw_deck` draws three planks per tile
across the way the deck runs (`pal::BRIDGE` / `BRIDGE_PLANK`, toned by their place along
it), a `BRIDGE_BEAM` edge down every side not against more deck, and `BRIDGE_POST` posts
down to the bed on every other outer corner over water; every other post of a pier stands
up through the planks as a mooring post. `LitBatch::quad(pts, col)` draws any four-sided face.
Bridges (not piers) are railed (#196): `terrain::railed(world, x, y, dx, dy)` is true on a
side whose neighbour is neither deck nor walkable ground, and `draw_rails` runs a top rail at
`RAIL` (0.6) and a middle rail (`pal::BRIDGE_RAIL`) along it, following the deck up its ramps,
with a post at each tile corner and a taller, stouter end post where the rail stops at a bank.
The ends that meet land stay open.

Regions have their own look (#104). `worldgen::style::style_at(pos)` names a tile's
`Style` (Heartland, WhiteKingdom, Westland, Fjord, Desert, Haunted, Elven, Jungle, Blight,
Underground) from the kingdoms' atlas lines; core stores no colours. `render::palette::style_look`
turns a style into a `StyleLook`: house wall and roof colours, a `RoofKind` (tiled, slate,
thatch, turf, flat) that shapes the eave on a house wall's top today (tile walls in
`terrain::draw_house_wall`, timber edge walls in `walls::draw_wall`) and is there for whole
roofs, and a ground tint. `render::ground::StyleField` samples the tint once per 8x8 block
and interpolates between block centres, so it fades in over a few tiles; the ground mesh and
the minimap both use it (one field per frame).

The ground has no checkerboard (#56). Each corner's colour is multiplied by
`ground::ground_noise`, smooth value noise within 5% either way, and `ground::cut_corner`
cuts a path's bends on the diagonal: a path tile with open ground on two sides that share
a corner gives that half of the tile to the grass, and grass with path on two such sides
gives its half to the path, so a 45-degree road runs as one straight edge. A cut tile is
drawn as four triangles round its middle, which lies on the fold, so its surface (and
`height_at`) is unchanged. Shores are straight through the water's level (above).

### Upper floors (planes)

`TilePos` stays 2D. An upper floor (OSRS planes 1-3) is a rectangle in the underground band
that stands one-to-one for its building's footprint: `driftmoor_core::floors::FLOORS` lists
them (building, plane, `ground_min..ground_max`, band corner `at`). `floors::floor_at`,
`plane(p)` and `ground_of(p)` answer from positions alone; each floor is its own
`worldgen::area_id`, so nothing from another floor or dungeon is drawn beside it.
`worldgen::floors` builds the rooms (paving inside, a wall round it, rock outside that the
renderer skips) and the stairs and ladders as `World::climbs` (`Climb { up, down }`, landing
beside the stairs over the same spot). Clicking one climbs; a middle one asks, and
`Command::ClimbUp`/`ClimbDown` pick the way. Upstairs, `render::scene::draw_below` first draws
the surface around `ground_of(player)` shifted under the floor and `plane * FLOOR_HEIGHT`
down, greyed with a screen wash; the floor is then drawn on top as usual. Music and place
names follow `ground_of`. To add a floor: a `FLOORS` row in a free band strip and a
`column(..)` in `worldgen::floors`.

### Walls and doors on tile edges: the collision grid

`driftmoor_core::walls` keeps 16 bits per tile in `World::collision`, after RuneLite's
`CollisionDataFlag`: walls on its N/E/S/W edges, closed doors on those edges, the walls'
`Material` (stone, timber, fence: how they are drawn, and fences don't block sight),
`OBJECT` (an object on the tile blocks movement) and `OBJECT_SIGHT` (one blocks line of
sight). Both tiles beside an edge carry an edge's bit. `is_tile_walkable` and `blocks_sight`
read the object bits; terrain stays in `World::tiles` (already one lookup).

The grid is built once with the world (`rebuild_collision`) and then kept up as objects
change, never rebuilt per tick: `refresh_tile(p)` recomputes one tile's object bits, and
`place_object`, `remove_object`, `light_fire`, a fire burning out, a fishing spot moving and
`set_object_kind` (gates, box traps) call it; `toggle_door` and a door swinging shut set
their door bits. Change an object's kind or position only through these (never
`object_at_mut(..).kind = ..`). A felled tree or mined rock keeps its kind (a stump still
blocks, as in OSRS), so depletion needs no update. The feature test
`collision_grid_follows_doors_gates_and_trees` checks the grid against a fresh rebuild.

`World::can_step` checks the edge bits (a diagonal needs both ways round the corner open,
which is how wall corners stop corner cutting), and so do the player's BFS, the bots' and
NPCs' A*, `npc_step`, `has_line_of_sight` (`sight_crosses`), `melee_reach`, `touches` and
`can_use_object`. `Builder::building` (houses, halls, banks, pens) floors the whole
rectangle and puts walls on its outer edges, with an `ObjectKind::Door(side, state)` in
each doorway: `Closed` for houses, `Fixed` (open for good) for stone halls and banks, and for the doorways
found in the older tile-walled houses, spire towers and the keep (see `buildings`).
`World::toggle_door` opens and closes one; an opened door swings shut after
`DOOR_RESET_TICKS`. The route guide (`long_route`) and the reachability test pass closed
doors (they can be opened); nothing else does. `render::walls` draws edge walls as thin
slabs and hangs the doors.

Older builders still lay whole-tile walls (`Terrain::CastleWall`, `HouseWall`, `Fence`:
`ring`, `town_wall`, `tower`, `wall_h`/`wall_v`, the legacy towns, arenas). At the end of
generation `worldgen::edge_walls::convert` moves them onto edges: each thin wall tile takes
the ground of the side it joins and a wall goes on its edge toward the other side, so
buildings get their border tiles back. The side it joins: the inside of the roof over it,
else the smaller of the areas beside it (doorways, short gaps in a straight run, count as
closed while measuring), else, for a free-standing wall, the side toward the middle of its
run. Moved tiles with different sides get a wall between them. A bank counter that ran up
to a wall tile runs on over the freed tile (with a banker behind), so the staff side stays
shut. Left as tiles: thick masonry (any wall tile in a 2x2 block of wall, rock or cave
wall: tower corners, the rooms of upper floors) and a keep's rim (`render::keeps`). The
test `moving_walls_onto_edges_opens_no_new_way_through` checks that no two areas holding
anything are joined by the move.

### Roofs and the camera cutaway

`driftmoor_core::buildings` records every building (`World::buildings`, an `Arc`, never
saved): its footprint, doors, `RoofStyle` (Gable, Flat, Spire, Keep) and regional `Style`.
Every building has a roof: `Building::roof()` is its `roofs::Roof` (tile rectangle and
style). `Builder::building` records every house, hall
and bank (pens are not buildings; a room inside a hall is part of the hall,
`buildings::add`), `Builder::tower` records rings of radius 3 or less with a spire,
`Builder::keep` the Millbrook keep, and `Builder::finish` finds the older tile-walled
houses with `roofs::tile_houses` (a floor room ringed by `HouseWall`, stopping at
doorways) before their walls move onto edges, then doors their doorways.
`Building::roof_shown(player, hide_all, sight, top)` is the rule, pure and tested in core:
hidden while the player is inside it (`Building::covers`, doorway included), while the
camera's line to the player passes through it below its top, or always with Settings >
Display > Hide roofs (`Display::hide_roofs`), as OSRS's selective/always option (OSRS has
no camera-line rule; it is Driftmoor's, for its freer camera). `render::roofs` draws one
roof per building as `palette::building_roof` says from its `RoofStyle` and `Style`: a
house's gable takes its kingdom's `RoofKind` and colours (`style_look`: steep thatch,
slate, tiles, low turf, flat in the desert); halls, banks and towers are stone
(`roof_look`). Per-kingdom roof shapes and colours change there.
`driftmoor_core::sight::Sight` is the camera's line to the player's chest (`render::sight`
wraps it in macroquad vectors): an edge wall or wall block it crosses below the wall's top
is drawn as a 0.35-tall stub (`STUB`), and a roof it passes through is left out. Roofs are
drawing only: they never block movement or sight.
A `Keep` roof (Millbrook Castle) marks a tile-walled castle: `render::keeps` raises the
`CastleWall` tiles on its rim to `KEEP_WALL` (3.2), puts a square tower on each corner and a
gatehouse (two towers and a lintel) over each gap in the rim, and the roof sits inside them.

### Two doors in and out

- **In:** every way a player or bot changes the world is a `Command`. UI clicks, key presses,
  the demo mode's scripted hand and bots all produce the same Commands. This is what makes the demo
  honest (it plays the real game) and bots fair.
- **Out:** the simulation never draws or plays sound. It pushes `Event`s. The UI turns them into
  XP drops, hitsplats and click crosses, and audio turns them into sounds. Tests assert on events
  ("eating twice in one tick heals once" is one Event, not two). The chat history is the one
  exception: game messages and bot chat are state (`chat_log`), and the UI only draws it.

## Rules that keep it pragmatic

These are the checks for every change, by an agent or a person.

1. **Core never imports macroquad.** Colours, meshes and sounds belong to `driftmoor/`. If core
   needs to say "this item is red", it stores a palette key, and `render/palette.rs` resolves it.
2. **DRY: one source of truth.** A rule (max hit, XP curve, run drain) is one function in `rules/`.
   A fact (an item's value, a rock's respawn) is one row in `data/`. Docs and tests reference these,
   never copy the number.
3. **Content is data.** A new item, monster, recipe or fishing spot should be a table row plus a
   test, not a new match arm.
4. **Deterministic by default.** All randomness goes through the state's seeded RNG. A test sets
   the seed and gets the same rolls every run.
5. **Tracer bullets.** Each issue lands as a thin slice through every layer it touches: rule, data,
   command, event, UI, render, test. Small enough to review in one sitting. No half-wired systems
   left behind a flag.
6. **Test the rule, cite the source.** Every mechanic gets a tick-based test, and its doc comment
   links the OSRS wiki page (use the local copy in `vand-er/osrs-wiki-local`). Names, art and text
   stay original.
7. **No broken windows.** `cargo test -p driftmoor -p driftmoor-core` green, zero warnings,
   before every commit. `cargo fmt` only on files you touched. Fix a broken window you walk past, or file it.
8. **Size budgets.** `main.rs` at most 200 lines. A module past ~800 lines is a signal to split
   by responsibility. A function past ~80 lines is a signal to name its steps.
9. **Settings are one store.** Every option, including each plugin-style feature (ground items,
   idle notifier, XP tracker...), is a field in `core::settings::Settings`, saved with the profile,
   shown in one settings screen. No ad-hoc toggles.
10. **Saves are a contract.** `SaveData` is versioned. A change to it adds a migration and a
    round-trip test that loads the previous version.
11. **Decide once, write it down.** Choices that shape the code go in `docs/adr/`. Domain words
    go in `CONTEXT.md`. Use those words in code, issues and commits.

## Where the survey work lands

| Epic | Area | Lands mostly in |
| --- | --- | --- |
| #2 | Movement, pathfinding, clicking and camera | `core/world/path.rs`, `core/sim/queue.rs`, `render/camera.rs`, `render/minimap.rs`, `ui/` |
| #3 | Interfaces and menus | `core/sim/interfaces/`, `input/menus`, `ui/` (one file per window) |
| #4 | Skilling | `core/data/skills/`, `core/sim/skills/`, `core/rules/gather_chance.rs`, `assets/` |
| #5 | Combat, prayer, magic and bosses | `core/sim/combat/`, `core/rules/`, `core/data/creatures.rs`, `render/effects.rs` |
| #6 | World, towns and terrain | `core/world/`, `core/world/worldgen/`, `render/terrain.rs`, `render/objects.rs` |
| #7 | Characters, creatures, items and animation | `assets/`, `render/actors.rs` |
| #8 | Terrain height, bridges and verticality | `core/world/tiles.rs` (heights, planes, edge flags), `core/world/path.rs`, `render/terrain.rs` |
| #9 | General polish and bugs | wherever each bug is; each gets a regression test first |
| #10 | OSRS QoL since 2013 | mostly `core/sim/interfaces/`, `input/`, `ui/` |
| #11 | RuneLite-style options | `core/settings.rs` first (`plg-options-store`), then `ui/overlays/` |

## Getting there without stopping work

Move in small, always-green steps (a strangler, not a rewrite). Each step is its own issue in the
"Codebase structure" epic and ships before the feature work it unblocks.

1. **Seeded RNG and the Event queue** inside the current crate (#273, done). Every roll goes through
   `src/rng.rs` (seeded, per thread, free functions for now; it moves onto the state in step 4).
   Sounds and music are `Event`s in `src/event.rs`, played by the frame loop. No behaviour change.
2. **Split `game_tick` into ordered phases** (#274, done). `src/sim/tick.rs` is the order; phases
   live in `sim/player.rs`, `sim/interaction.rs`, `sim/npc.rs` and `sim/minigames.rs`. Verified as a
   pure move: seeded 2,000-tick snapshots match the old code byte for byte. `talk_npc` and
   `tick_npcs` are still past 80 lines; step 3 and the combat epic split them.
3. **Commands** (#275, done). `ContextAction` is now `Command` (`src/sim/command.rs`), applied by
   `GameState::apply_command`, a one-line-per-command dispatcher in `sim/commands/` with handlers by
   domain (targeting, trade, items, bank, shops, magic, combat, session). Object clicks live in
   `sim/objects.rs`, one function per object. UI clicks, keys, the demo and the feature tests all
   go through `apply_command`; bots still run their own logic and move onto Commands with the bot
   work. Verified as a pure move with a seeded probe that sends every command and clicks three of
   every object kind: byte-identical before and after. The probe also caught prayer drain summing
   over a `HashSet`, which rounded differently per run; active prayers are now an ordered set.
   `tick_npcs` (a tick phase, not a handler) is still past 80 lines; the combat epic splits it.
4. **Create `driftmoor-core`** (#276, done). The workspace crate `driftmoor-core/` holds 23 modules
   (`types`, `rng`, `event`, `world`, `worldgen`, `items`, `combat`, `creatures`, `bots`, `quests`,
   `economy`, `trade`, `pvm`, `keep`, `clues`, `spells`, `special_combat`, `skilling_expanded`,
   `random_events`, `banner_clash`, `projectiles`, `landscape`, `legacy`) and builds without
   macroquad. Item and named-NPC colours moved into `driftmoor/src/palette.rs`; creatures and bots
   keep appearance as plain `Rgb` data that the palette turns into draw colours. Drawing that sat
   in rules modules moved out (`clash_hud.rs`, `projectile_render.rs`). The binary re-exports the
   modules at its root, so `crate::types::...` paths still work there. Still in the binary:
   `GameState` and `sim/` (it holds UI, sound and animation state until step 5), `save.rs` (step 6),
   and the item and creature tables (moving those into `data/` comes with the content-as-data work).
5. **Presentation split** (#277, done). `main.rs` is 45 lines: the window config and
   `App::new().await.run()`. `app/` holds the frame loop (`App`: login, autosave, ticks, interface,
   quit) and the login screen. `input/` turns keys, chat typing and clicks in the 3D view into
   Commands. `render/` draws the world: `scene.rs` (camera and player position per frame),
   `terrain.rs`, `actors.rs`, `objects.rs`, `effects.rs`, `camera.rs`, `palette.rs`. `ui/` has one
   file per window or tab (`tabs/` for the side panel; bank, shop, market, trade, chat, journal,
   world map, minimap, orbs, overlays, menu) plus `frame.rs`, `help.rs`, `xp_drops.rs` and
   `clash_hud.rs`; the interface reads the game through one borrowed `HudView` instead of 27
   arguments. `assets/` holds icons and models, `tools/` the demo, tour, inspector, creative mode and
   animation tour, and `audio/` the sound. `GameState` lives in `sim/state.rs`, with its methods split
   across `sim/` by topic. Verified as pure moves: the command and talk probes, the full tests, and
   demo frames for 11 scenes compared against the commit before. Still over the function budget
   and left for the work that touches them: `login::LoginScreen::frame`, `frame::draw_tab_icon`,
   `draw_creature_3d`, `draw_transport`, `tick_npcs`.
6. **Settings store and versioned saves** (#278, done). `driftmoor-core/src/settings.rs` holds one
   `Settings` struct (music mute and chat filter so far). Every field has a default, and it is saved
   with each character. The plugin and QoL epics add their options here: the idle notifier's
   settings, for one. The settings tab shows the run and music toggles; the chat filter is set
   from the chat box with `Command::SetChatFilter`. `driftmoor-core/src/save.rs` owns the save
   format: `SaveData`, `SAVE_VERSION` (now 13) and `STEPS`, one migration per version (0/1 to 2
   moves small-map positions onto the continent; 3 adds settings). `save::from_json` reads any
   older version and refuses newer ones. `driftmoor/src/save.rs` only stores and lists the files.
   `driftmoor-core/tests/save_versions.rs` loads a real version 2 save
   (`tests/fixtures/save_v2.json`) and checks a round trip. That test found skills and worn
   equipment were saved from hash maps, so each save wrote them in a different order; both are
   ordered maps now. To change the format: bump `SAVE_VERSION`, add a step, keep the old
   fixture, and add a fixture for the new version.

After step 2, features and restructuring can run in parallel. Each later feature moves the code
it touches into its new home as part of its own slice.
