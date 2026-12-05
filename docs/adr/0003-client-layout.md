# 3. Fixed and Resizable client layouts from one interface design

Date: 2026-12-05. Status: accepted.

## Context

The interface was drawn at fixed coordinates for a 1020x671 window that could not be resized
(issue #201). OSRS offers a "Game client layout" choice: Fixed, and Resizable, where the game view
fills the window and the interface sits in its corners without scaling
(https://oldschool.runescape.wiki/w/Update:Resizable_Mode).

## Decision

- The interface keeps one design, at the fixed frame's size. `ui/layout.rs` turns the layout
  setting and the window size into a `Layout`: the game view, the free area left for windows and
  overlays, and an offset for each of three clusters (minimap with orbs, side panel with its tab
  rows, chat). Clusters move; nothing scales. Code reads positions from the current `Layout`
  (`frame::layout()`), never from constants.
- **Fixed** draws the frame at its design size, centred in a bigger window on whole pixels.
  At 1020x671 it is pixel for pixel the old interface.
- **Resizable** fills the window with the game view; the minimap goes top-right, the side panel
  bottom-right and the chat bottom-left, each on a wooden plate. Clicks over a cluster never
  reach the world (`Layout::in_view`).
- The smallest layout is the fixed frame's size: a smaller window is laid out as if it were that
  size. At that size Resizable puts every cluster where Fixed has it.
- The login screen is always Fixed: the setting belongs to a character, and nobody is logged in
  yet. The setting is `Settings.display.layout` (`ClientLayout`), Fixed by default, so older saves
  load in Fixed without a save version bump.
- The demo and tour play in Fixed at 1020x671 unless asked otherwise (`DRIFTMOOR_WINDOW`,
  `DRIFTMOOR_TOUR_LAYOUT=resizable`), so their scripted clicks stay valid.

## Consequences

Every new piece of interface takes its position from the `Layout`, and an overlay over the game
view uses the free area so it never hides under a cluster. The window can always be resized; in
Fixed the extra space is a plain margin.
