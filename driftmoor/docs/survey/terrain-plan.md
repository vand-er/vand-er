# Terrain, bridges and verticality: merged plan (Dec 2026 survey)

Draft from the survey's two terrain agents, merged by their verifier. Not approved yet; see the findings review.

MERGED PLAN: terrain height, planes and bridges for Driftmoor

Principles
- Separate visual height from mechanical planes. Phase 1 changes only rendering; collision and TilePos stay as they are until P3.
- Use original geometry and names only. OSRS is the model for mechanics (corner heights, planes 0-3, edge collision, bridge setting, roof hiding), not for maps, names or art.
- Pick one height unit (the two notes disagree: 1/16 vs 1/64 tile). Use i16 in 1/64 tile units for smooth banks. Heights are derived deterministically from terrain plus seed and never saved.

P0 (S, no data-model change, ship first)
1. Area culling: skip tiles in the 3D loop and minimap where (y >= DUNGEON_Y) != (player.y >= DUNGEON_Y). Restrict current_region to the same area and within about 60 tiles. Add a Dwarven mine region point.
2. NPC chasing via npc_step (diagonal, then x, then y; no detours). This gives safespots and removes a per-tick A* per aggro NPC.
3. Cardinal-only melee for player and NPCs (coordinate with the combat agents).
4. Minimap: rotate with cam_yaw (render target plus rotated draw; invert for clicks), add a destination flag.
5. Cheap visuals: remove the checker, add a distance fade, loop over a circle.

P1 (L, visual height, one branch)
- worldgen: corners[(W+1)*(H+1)]. Passes: low-frequency noise (±0.6); mountain masks +1.5..4 via distance transform and smoothstep; water corners -0.35 with -0.15 on the 1-ring, lava crater rim and pool; then flatten house, hall, castle and plaza footprints, roads (blurred along the stroke) and bridge ends to their average. Run this last in Builder::finish.
- terrain_mesh.rs: cached 16x16 chunk Mesh per area (289 vertices fits u16 indices). Per-vertex colour = blended underlay * Lambert(sun) * fade. Second overlay mesh at +0.01 with marching-squares diagonals. Cliff skirts where an edge delta is above 1.2. Separate translucent water mesh per body. Rebuild chunks only on terrain edits (fires, ash, creative mode).
- world_models.rs: lit_box batching replaces draw_cube/draw_cube_wires. Walls sit at footprint height with a skirt to the lowest corner. Tower rings get taller with caps.
- Integration: height_at/ground_or_deck_y for actors, objects, ground items, projectiles, hitsplats and the camera target (eased y, plus a min eye height). Ray-march picking with binary refine.
- Bridges, visual: flood-fill spans, arched deck lerp(bank0,bank1,s)+0.4 sin(pi s), rails and piles. Actors on Bridge tiles use deck y.
- Roofs: Building{rect,door,style} recorded in worldgen; gabled or flat roof meshes; hide when inside the rect or (selective mode) when the camera-player segment crosses it; settings toggle. The same segment test gives wall cutaway stubs.

P2 (L, collision, separate branch)
- u32 collision flags with OSRS-style direction, corner, object, floor and LOS bits, updated on object change instead of rebuild_blocked every tick (world.rs:874).
- Bounded BFS player pathing with a 21x21 nearest-reachable fallback and checkpoint cap. Keep the bot long-range router separate.
- Edge walls and Door objects from Builder::building. A symmetric LOS ray over the flags, with trees and rocks blocking.
- Cliff edges become blocking edges where the slope exceeds MAX_SLOPE. Regenerate towns and run the reachability test.

P3 (L, planes)
- TilePos.plane (serde default 0); add same_level() and use it in reach, aggro, object interaction, pickup and bots. Sparse upper layers.
- PlaneChange transports with Climb-up/Climb-down; the move applies after the climb animation.
- Rebuild the Tower of Torment floors on planes 1-3 inside its footprint. A few two-storey castles and banks. UNDER_ROOF hides roofs and higher planes.
- Save v3: map v2 positions inside the old floor rectangles to the new (x,y,plane); otherwise fall back to the stairs tile.
- Bots stay on plane 0 until the cross-plane router exists.

P4 (M)
- Bridges as plane-1 decks with the BRIDGE setting (boats and NPCs pass under). Height-crossing Agility shortcuts (climb, ledge) with forced movement and a fail chance.

Risks
- main.rs is huge and both P1 and P2 touch its render and combat code heavily, so keep them on separate branches and merge P1 first.
- WASM performance and memory: chunk meshes must be cached, and dense upper-plane layers would cost tens of MB, so keep those sparse.
- Flattening can create steep seams at footprint edges. Add the slope tests and a float-or-sink inspector warning.
- Changing NPC pathing and melee rules shifts combat balance and bot behaviour. Re-check bot combat and the existing feature tests.
- Worldgen time budget: the generation_is_fast_enough test must still pass with the height passes.
- Pitch is fixed in DRIFTMOOR_SHOTS, so add a pitch parameter before relying on golden shots for slope work.
- Marketing and README must be updated if planes or new controls ship (CLAUDE.md rule).

Tests
- Slope bounds, level footprints within 0.05, water below adjacent land, height_at continuity across tile borders.
- No surface tile is drawn from a dungeon (pure draw-list test).
- Edge-wall, door and corner-diagonal stepping. BFS lake fallback. NPC safespot behind a rock. No diagonal melee.
- LOS symmetry over random pairs. Plane isolation for aggro and items. Save v2-to-v3 migration. Reachability extended to planes and transports.
