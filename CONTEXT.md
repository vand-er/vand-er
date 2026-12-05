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
- **Client layout**: how the window is arranged, a Display setting. **Fixed** is the classic frame at its design size (centred in a bigger window); **Resizable** fills the window with the game view and pins the interface to the corners without scaling it. In code, a `Layout` (`driftmoor/src/ui/layout.rs`) says where the view and each interface cluster are this frame.
