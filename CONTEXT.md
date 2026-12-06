# Driftmoor glossary

Words to use in code, issues and commits. Driftmoor mechanics follow Old School RuneScape (OSRS);
names, art and text are original.

- **Tick**: one 600 ms step of the simulation. All game rules advance in ticks, never in frames.
- **Tick order**: the fixed sequence of phases inside a tick (`core/src/sim/tick.rs`).
- **Tile**: one square of the map, addressed by `TilePos` (x east, y south).
- **Plane**: a floor level, 0 (ground) to 3. Stairs and ladders change plane.
- **Height**: visual elevation of a tile's corners. It doesn't affect pathing; planes do.
- **Collision flags**: what blocks movement on a tile or between two tiles (edge walls).
- **Command**: a request to change the world (walk here, attack, eat, withdraw). Players, bots and the demo all send Commands.
- **Event**: something that happened in a tick, for the UI and audio (XP drop, hitsplat, sound, chat message).
- **Action queue**: pending player actions with OSRS-style priority (weak, normal, strong) and delays.
- **Delay**: ticks a player must wait after an action (eat delay, attack speed, bury).
- **Bot**: a simulated player. Follows the same rules as the player.
- **Blightlands**: Driftmoor's PvP wilderness; "blight level" is its depth.
- **Ward prayers**: Driftmoor's protection prayers (melee, missiles, magic).
- **Bank note** (or note): a stackable slip standing for unstackable items (`ItemStack::noted`). It can be dropped, traded or sold but not used; a deposit or a bank booth swaps it back.
- **Survey finding**: one verified change from the Dec 2026 survey; each is a GitHub issue under an area epic.
- **Settings**: the single store of player options, including plugin-style features.
- **Town**: a lived-in settlement that stands in for an OSRS town or village, whether or not it has a bank or a skilling loop (a small place with neither gets an original loop). Guilds, camps, lone towers and dungeons are not towns.
- **Counterpart**: the OSRS town a Driftmoor town stands in for (Millbrook for Lumbridge, Ashford for Varrock, Whitehold for Falador).
- **Skilling loop**: the set of points one skill is trained between in a town (source, processing station, store) and the walking distance in tiles between each pair. The player picks the route: banking, dropping, or walking further to a better bank are all valid.
- **Original loop**: a skilling loop with no counterpart, added where the OSRS way of training a skill is long and laborious. Bots must be able to run it.
- **Loop gap**: a station, mechanic or monster a loop needs that Driftmoor does not have yet.
- **Source**: where a loop's raw materials come from: a resource node (rock, tree, fishing spot), a monster that drops them, a shop, or a farming patch. Skills like Herblore take theirs from drops, shops and patches.
- **Bot chatter**: bots in the same area talking to each other the way OSRS players do. A player near a loop can pick up how it works from it, but it never reads like a tutorial.
- **Loop sheet**: the record of a town's skilling loops as its counterpart has them, with the tile distance of every leg.
- **Building**: a structure with a footprint, a door and a style. Not just a ring of wall tiles.
- **Named anchor**: a named point in the world (for example "Millbrook bank") that other rules refer to instead of a raw coordinate.
- **Client layout**: how the window is arranged, a Display setting. **Fixed** is the classic frame at its design size (centred in a bigger window); **Resizable** fills the window with the game view and pins the interface to the corners without scaling it. In code, a `Layout` (`driftmoor/src/ui/layout.rs`) says where the view and each interface cluster are this frame.
