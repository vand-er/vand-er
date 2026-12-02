# Games

Two games written in Rust with macroquad. Ready-to-play builds for Windows, Mac and Linux are on the
[latest release](https://github.com/vand-er/vand-er/releases/latest) page.

| Game | What it is |
| --- | --- |
| [Blockhold](blockhold/README.md) | Voxel survival sandbox: mining, crafting, mobs, a second dimension |
| [Driftmoor](driftmoor/README.md) | Tick-based fantasy MMO simulation with bots that play alongside you |

Build either from source with `cargo run --release -p blockhold` or `cargo run --release -p driftmoor`.

## Web / itch.io

Driftmoor also runs in the browser: `driftmoor/web/build_web.sh` builds `dist/driftmoor-web.zip`
for an itch.io HTML project (each release has one too). Upload settings are in
[driftmoor/README.md](driftmoor/README.md#web--itchio).
