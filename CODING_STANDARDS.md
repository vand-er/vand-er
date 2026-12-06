# Coding standards (read at review)

Checked by machine, so not repeated here: formatting and compiler warnings (CI `lint` job),
`main.rs` size, store-page counts, inline colours outside `render/palette.rs`, save round trips.
The rules in `driftmoor/docs/architecture.md` ("Rules that keep it pragmatic") apply to every diff.

## Driftmoor mechanics are OSRS, never RS3

Driftmoor copies how Old School RuneScape plays. A mechanic that only exists in RuneScape 3 is a
review failure, even when it is convenient. The owner has caught these by hand before (waystones,
bank presets, essence sold in shops). Flag any diff that adds or extends one of these:

| RS3-only | The OSRS way |
| --- | --- |
| A free teleport network you unlock by visiting (lodestones, waystones) | Teleport spells, tablets, jewellery charges, fairy-ring/spirit-tree style fixed networks, walking |
| Bank presets / gear loadouts that withdraw a whole setup in one click | Withdraw items by hand; bank tags and placeholders only sort |
| A tool belt: tools work without being carried | Pickaxe, axe, hammer, tinderbox, chisel must be in the inventory or worn |
| Ability bars, adrenaline, cooldown abilities, "revolution" auto-combat | Auto-attack each weapon speed tick; special attacks spend the weapon's special energy bar |
| Life points in the hundreds or thousands | Hitpoints equal the Hitpoints level (10 to 99) |
| Off-hand weapons and dual-wielding | One weapon; the shield slot holds shields and defenders |
| Portable skilling stations you drop anywhere | Fixed furnaces, anvils, ranges, altars in the world |
| Raw essence (or other gathered resources) bought from shops | Mined at the essence mine; skilling supplies come from skilling |
| Summoning familiars, Invention, Divination, Archaeology, Necromancy, Dungeoneering | Not in the game; pets are cosmetic followers |
| Rested or bonus XP, XP from lamps for logging in, XP boosts | Fixed XP per action |
| Curses prayer book, Soul Split, prayer points that regenerate on their own | The standard prayer book; prayer drains and is restored at altars or with potions |
| Area loot / loot windows | Items drop on the tile and are picked up one at a time |
| Respawn at the last lodestone you used | Respawn at the chosen home town; items kept per the death rules |

When unsure, look the mechanic up on the OSRS wiki. If OSRS has no page for it, it is RS3.

## Issue coverage

A change that closes an issue does every bullet of the issue body, or the commit message lists the
bullets it leaves undone. Compare against the issue text, not a summary of it.
