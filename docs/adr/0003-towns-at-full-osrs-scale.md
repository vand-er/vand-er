# 3. Towns at full OSRS tile scale, countryside compressed

Date: 2026-12-06. Status: accepted.

## Context

The Driftmoor continent is about 0.8x the OSRS map (1.25 atlas units per tile). The town polish
pass copies each counterpart town's skilling loops: every leg (mine to furnace, furnace to bank)
must match the OSRS walk within a couple of tiles, never more than 10 tiles off. At 0.8x, every
loop would come out shorter than its counterpart's.

## Decision

- Inside a town, distances are OSRS tiles one-to-one. Loop sheets record OSRS tile distances and
  town builds match them.
- The countryside between towns absorbs the difference: roads and wilderness between towns are
  compressed so the continent keeps its size.

## Consequences

Loops feel like the counterpart's. Travel between towns is somewhat shorter than in OSRS.
A town can grow past its old footprint, so its neighbours or the roads between them may need to
move. That happens in a kingdom-level ticket, not inside a town ticket.
