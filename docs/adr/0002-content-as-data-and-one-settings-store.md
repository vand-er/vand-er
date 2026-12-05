# 2. Content as data, rules as cited functions, one settings store

Date: 2026-12-05. Status: accepted.

## Context

Items, recipes, stations and monsters are spread across match arms in several files. The survey
adds many skills, items and plugin-style options; the owner asked that options like the idle
notifier have proper settings.

## Decision

- Game content lives in data tables under `core/src/data/`; adding content means adding a row and a test.
- Each OSRS formula is one small function under `core/src/rules/`, with a doc comment linking the
  wiki page it follows and a unit test.
- Every option and plugin-style feature is a field of one `Settings` struct, saved with the
  profile and shown in one settings screen.
- `SaveData` is versioned; each change ships a migration and a round-trip test.

## Consequences

One source of truth for every number and option; new content doesn't touch logic. Data tables
need a little validation code (ids unique, references resolve), tested once.
