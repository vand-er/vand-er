# Driftmoor vs OSRS survey (Dec 2026)

26 agents surveyed Driftmoor against OSRS: 2 per area (mechanics + art) for movement, interfaces, skilling, combat,
world and characters; OSRS QoL since 2013 (2 agents, by era); popular RuneLite plugins (2); general polish (2);
terrain/verticality (2). A skeptical verifier per area checked each finding against the code and dropped 74.

- `2026-12-findings.json`: the 260 verified findings (id, area, priority, OSRS behaviour, Driftmoor now, evidence,
  proposed change, impact, size). Evidence paths under `<scratchpad>` were session screenshots and are gone.
- `terrain-plan.md`: merged design for terrain height, planes and bridges.

Status: awaiting the owner's human review. Approved items become GitHub issues (`ready-for-agent`).

## Summary: why the game feels off

The biggest reasons Driftmoor feels off compared with OSRS:
1. The tick rhythm is wrong. Gathering rolls every tick, which is about 2-3x faster than OSRS and out of step with the swing animation. Food has no delay, so a whole inventory can be eaten in one tick. Ranged and magic hits land before the projectile arrives.
2. Combat basics are missing. Melee hits diagonally, NPCs pathfind with A* so safespots are impossible, there is no Auto Retaliate and no natural HP regeneration, nothing is lost on death, and every NPC (bosses included) attacks only in melee, so two of the three Ward prayers never do anything.
3. The art reads as placeholder. Scenery and creatures are flat, unlit macroquad cubes and spheres next to shaded characters. Rocks look like coloured discs and trees like lollipops. Buildings have no roofs, the ground is a flat checkerboard, bosses swallow the player model, and worn armour is never drawn.
4. The HUD disagrees with the 3D view. The minimap stays north-up, 'Face north' leaves the camera about 45 degrees off, and permanent overlapping bot name tags clutter towns. The quest tracker draws over the bank's close button.
5. Launch-era QoL is missing: Make-X/Make-All, bank and shop quantities, ground item labels, shift-drop, and a walk-to-nearest-tile fallback. Every production action takes one click per item.
6. Plugin-style features need an Options store first. After that, the most valuable additions are Ground Items, NPC/tile markers, an XP tracker, Opponent Information and Quest Helper.
'<scratchpad>' in evidence paths means /tmp/claude-0/-home-user-vand-er/6fe0a724-fed6-5cfb-a4d5-ea09bc865b55/scratchpad.
