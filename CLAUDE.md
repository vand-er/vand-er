# Agent notes for this repo

Cargo workspace with two Rust + macroquad games: `blockhold/` (voxel sandbox) and `driftmoor/`
(tick-based single-player MMO simulation with 24 bots). Driftmoor's rules, content and world
live in `driftmoor-core/` (no macroquad); `driftmoor/` draws them and takes input. Most recent work is on Driftmoor and
its itch.io release. Human-facing docs: `README.md`, `driftmoor/README.md`,
`driftmoor/WORLD.md`, `driftmoor/CREATIVE.md`.

## Driftmoor docs for agents (`driftmoor/docs/`)

| Doc | Read it when you touch |
| --- | --- |
| [web-build.md](driftmoor/docs/web-build.md) | the WASM/itch HTML5 build, `driftmoor/web/`, browser saves, the CI `web` job |
| [camera-ui-features.md](driftmoor/docs/camera-ui-features.md) | camera drag/zoom, quest journal steps, XP drops, world map, other recent gameplay/UI changes |
| [demo-mode-and-media.md](driftmoor/docs/demo-mode-and-media.md) | `DRIFTMOOR_DEMO` capture mode, screenshots, trailer, banners, `driftmoor/itch/media/` |
| [itch-page-and-marketing.md](driftmoor/docs/itch-page-and-marketing.md) | the live itch page, descriptions, promotion posts, the owner's voice and taste |
| [architecture.md](driftmoor/docs/architecture.md) | any code change: target structure (core vs presentation), tick order, the 11 rules every change follows |
| [bot-chatter.md](driftmoor/docs/bot-chatter.md) | what bots say in chat and how it should sound |
| [survey/](driftmoor/docs/survey/README.md) | the Dec 2026 survey findings (GitHub epics #2-#11) and the terrain plan |

`driftmoor/itch/` holds the marketing source files (DESCRIPTION.md, ITCH_PAGE.md, PROMOTION.md,
MEDIA.md, media/).

## Working rules

- Build/test: `cargo run --release -p driftmoor`, `cargo test -p driftmoor -p driftmoor-core`. Linux needs
  `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.
- Don't run crate-wide `cargo fmt` (it rewrites huge unrelated files); format only what you edit.
- Cloud containers have ~4 CPUs: avoid running several release builds at once.
- Headless rendering (tours, demo captures) needs an X server: `Xvfb :97 -screen 0 1280x800x24 &`
  then `DISPLAY=:97`.
- In-game content uses original names only (no Old School RuneScape names, art or text).
  Marketing copy may name OSRS directly, with a "not affiliated" disclaimer.
- The owner dislikes anything that "feels AI" (polished trailers, generic copy, smooth
  cinematic cameras). See the itch and media docs before making marketing material.
- Commit and push only to the branch you were assigned; never force-push; no model names in
  commits. Don't open PRs unless asked.
- Upload builds to itch.io only with butler (`driftmoor/web/push_itch.sh`, and the CI `web` job does it on
  every push); never by hand on the dashboard. See `driftmoor/docs/web-build.md`.
- When game facts change (skill/town/boss counts, controls), update `driftmoor/README.md` and
  `driftmoor/itch/DESCRIPTION.md` so the store page stays true.

## Agent skills

### Issue tracker

GitHub Issues on `vand-er/vand-er` (via `gh`; REST `gh api` in cloud sessions). See `docs/agents/issue-tracker.md`.

### Triage labels

Default five-role vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one root `CONTEXT.md` plus `docs/adr/`, created lazily. See `docs/agents/domain.md`.

## OSRS reference

A local Markdown copy of the OSRS wiki lives in the private repo `vand-er/osrs-wiki-local` (see its CLAUDE.md). Use it to check OSRS rules before building a mechanic.

The pre-commit hook (`.githooks/pre-commit`; enable with `git config core.hooksPath .githooks`)
runs that repo's drift check when it's cloned next to this one, and stops the commit if the copy is
stale. Fix it with the `refresh-osrs-wiki` skill in that repo, not by skipping the hook.
