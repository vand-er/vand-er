# 1. Split the simulation from the presentation

Date: 2026-12-05. Status: accepted.

## Context

Driftmoor's rules, rendering and input share one 4,000-line `main.rs` and one `GameState`. Rules
modules import macroquad for colours and its global RNG. The December 2026 survey produced 260
approved changes, most of which change tick rules, and several agents will work in parallel.

## Decision

Move the simulation into a `driftmoor-core` library crate that does not depend on macroquad and
owns a seeded RNG. Input reaches it only as `Command`s; it reports only through `Event`s. The
`driftmoor` binary keeps the window, input, rendering, UI, audio and dev tools. The tick order is
written once, in `core/src/sim/tick.rs`. Get there in small, always-green steps
(see `driftmoor/docs/architecture.md`).

## Consequences

- The compiler enforces that rules never depend on drawing; tick-exact tests become deterministic.
- Bots, the demo mode and the player all drive the same Commands.
- Short-term cost: a series of refactor PRs before (and interleaved with) the feature work.
- Colours move out of item and creature data into a palette in the binary.
