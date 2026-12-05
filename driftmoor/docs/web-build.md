# Web (WASM / itch.io HTML5) build

Driftmoor runs in the browser as `wasm32-unknown-unknown` + macroquad's JS loader.
There is no wasm-bindgen and no emscripten. Live page: https://weedpeninmypocket.itch.io/driftmoor

## Files

| Path | Role |
| --- | --- |
| `.cargo/config.toml` (repo root) | `--allow-undefined` linker flag, applied only to the wasm target |
| `driftmoor/web/build_web.sh` | builds and packs `dist/web/` and `dist/driftmoor-web.zip` |
| `driftmoor/web/index.html` | page, canvas sizing, input fixes, calls `load("driftmoor.wasm")` |
| `driftmoor/web/mq_js_bundle.js` | macroquad/miniquad loader (vendored from upstream, patched) |
| `driftmoor/web/driftmoor_storage.js` | miniquad plugin that exposes localStorage to the game, and `dm_download` for F8 screenshots |
| `driftmoor/src/save.rs` | `mod store` exists twice: desktop files (`:74`) and wasm localStorage (`:155`) |
| `.github/workflows/release.yml` | `web` job; the release attaches `driftmoor-web.zip` |
| `driftmoor/README.md` "Web / itch.io" | short user-facing version of this doc |

## Build

```sh
rustup target add wasm32-unknown-unknown   # once
driftmoor/web/build_web.sh                 # run it from anywhere; it cd's to the repo root
python3 -m http.server -d dist/web         # then open http://localhost:8000
```

What `build_web.sh` does (`set -euo pipefail`):
1. `cargo build --release --target wasm32-unknown-unknown -p driftmoor`
2. Wipes `dist/web` and `dist/driftmoor-web.zip`. Copies `target/wasm32-unknown-unknown/release/driftmoor.wasm`, `index.html`, `mq_js_bundle.js` and `driftmoor_storage.js` into `dist/web/`.
3. If `wasm-opt` (binaryen) is on PATH, it runs `wasm-opt -O2 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals`. Otherwise it skips this step. CI does not install binaryen, so CI zips are not optimised either.
4. Zips `dist/web/` flat with `index.html` at the zip root, which itch requires. It uses `zip -9` when available and falls back to Python `zipfile`.

The zip holds 4 files: `index.html` (4246 B), `mq_js_bundle.js` (37427 B), `driftmoor_storage.js` (2692 B) and `driftmoor.wasm` (about 2.28 MB unoptimised). The zip itself is about 680 KB locally; release build-29 has a 730241 B zip. `dist/` is in `.gitignore`.

`file://` does not work because `load()` uses `fetch`. Serve over HTTP.

## `.cargo/config.toml`

```toml
[target.wasm32-unknown-unknown]
rustflags = ["-C", "link-arg=--allow-undefined"]
```
quad-snd 0.2.8 (macroquad's `audio` feature) declares its JS audio functions without an import module, and current rust-lld rejects them as undefined. The flag lets them through, and `mq_js_bundle.js` supplies them at runtime. Without the flag the wasm link fails. The flag also hides typos in your own `extern` imports: a missing JS function only fails when the page loads (the loader logs `Missed function: ...` in the console).

## `mq_js_bundle.js`: vendored and patched

- Source: `https://raw.githubusercontent.com/not-fl3/macroquad/master/js/mq_js_bundle.js`. jsDelivr has no 0.4.16 tag (macroquad 0.4.16 is in Cargo.lock). The loader in master matches miniquad 0.4.11 (gl.js version 2).
- Local patch: one declaration is added in the `quad_net` plugin section. The upstream file is `"use strict"` and assigns an undeclared global, so it throws `register_plugin is not defined` at load.
  ```diff
  -function(){function i(){}register_plugin=function(e){e.env.ws_connect=r, ...
  +function(){function i(){}var register_plugin;register_plugin=function(e){e.env.ws_connect=r, ...
  ```
  That is the only difference from upstream master: 20 bytes inserted (37407 B to 37427 B). Verified with `diff <(tr ';' '\n' < upstream) <(tr ';' '\n' < ours)`.
- If you re-vendor or bump macroquad/miniquad, re-apply the patch (or confirm upstream fixed it). Then check that the loader's version matches the miniquad in `Cargo.lock`, and check the browser console for page errors.
- On load the console prints `Plugin sapp_jsutils is present in JS bundle, but is not used in the rust code.` This message is harmless.

## Saves: localStorage

- Rust side: `driftmoor/src/save.rs:155` has `#[cfg(target_arch = "wasm32")] mod store`, with the same API as the desktop `store` (`location/exists/entries/names/read/write/remove/read_legacy/retire_legacy`).
  - Imports come from `#[link(wasm_import_module = "env")] unsafe extern "C"`: `dm_storage_get_len`, `dm_storage_get`, `dm_storage_set`, `dm_storage_remove`, `dm_storage_keys_len` and `dm_storage_keys`. Values cross as (ptr, len) pairs. The protocol is two calls: get the length (`-1` means missing), then copy into a Rust buffer.
  - `#[unsafe(no_mangle)] driftmoor_storage_crate_version() -> u32 { 1 }`: the loader checks it against the plugin's `version: 1`. If you change the protocol, bump both.
  - Keys: `driftmoor/profiles/<name>` holds the SaveData JSON. `driftmoor/saved/<name>` holds the write time in seconds since 1970, from `miniquad::date::now()`, and drives the login screen's "played ... ago".
  - `read_legacy()` returns `None` because the browser never had a single-file save. `location()` returns `"this browser's local storage"`.
  - `exists()` ignores case, to match desktop filesystems.
- JS side: `driftmoor/web/driftmoor_storage.js` calls `miniquad_add_plugin({register_plugin, version: 1, name: "driftmoor_storage"})` and adds the `dm_storage_*` functions to `importObject.env`. Every localStorage access is wrapped in try/catch, because it can be missing or throw in private mode or with blocked third-party storage. `set` returns 0 on failure, and Rust turns that into `Err("the browser refused to store it ...")`, which the autosave logs in chat.
- Screenshots: `app/screenshot.rs` encodes the frame as a PNG in Rust (`image` crate) and, on the web, calls `dm_download(name, bytes)`, which wraps the bytes in a Blob and clicks a temporary `<a download>` link.
- Script order in `index.html:48-49`: `mq_js_bundle.js` first, then `driftmoor_storage.js`, then `load()`.
- Saves are per origin. On itch that is the origin of itch's game iframe, not itch.io itself. Clearing site data deletes characters.

Autosave: `driftmoor/src/main.rs:74-79`. `AUTOSAVE_SECS` is 60.0 on desktop and 15.0 on wasm32, because closing a tab gives the game no chance to save. `prevent_quit()`/`is_quit_requested()` only help on desktop. The autosave is skipped mid-trade (`autosave()`, `main.rs:~414`).

## `index.html`

- Canvas `#glcanvas` (`tabindex="1"`). The CSS is `position:absolute; inset:0; margin:auto; width/height:100%`: the canvas fills the iframe, fullscreen included. The game lays itself out in it (`driftmoor/src/ui/layout.rs`, ADR 0003): the Fixed client layout centres the 1020x671 frame in a bigger canvas, Resizable fills it. 1020x671 (`FRAME_W`/`FRAME_H`) is the smallest size the interface fits, so the itch viewport stays at 1020 x 671. If you change the frame size, update the itch viewport and the README.
- Background `#14100c`. The `#loading` div ("Loading Driftmoor...") is hidden by a `requestAnimationFrame` poll once `wasm_exports` exists. Rust then draws its own "Driftmoor - building the world..." frame twice before world generation (`main.rs:~2935`), because otherwise the browser shows nothing until the first presented frame.
- Input:
  - `mousedown`: focuses the canvas so keys work. It calls `preventDefault` on the middle button, which stops autoscroll.
  - `contextmenu` calls `preventDefault`, because right-click opens the game's menu.
  - `window` `wheel` calls `preventDefault` with `{passive:false}`, so the wheel zooms the game without scrolling the page. The loader itself already stops arrow keys and space from scrolling.
- Stuck-button release (`index.html:55-83`, commit 5af2c05):
  - The loader only installs `canvas.onmouseup`. A button released outside the canvas, outside the itch iframe, or after alt-tab never reached the game, so the middle-drag kept turning the camera.
  - `held` (`e.button` -> bool) is set in `mousedown` and cleared by canvas `mouseup`. `var held` is declared after the listener, which works by hoisting.
  - `release(button, e)`: if the button is held, it clears it and calls `canvas.onmouseup({clientX, clientY, button})` itself.
  - `window` `mouseup` with `e.target !== canvas` releases the button.
  - On canvas `mousemove`, `BIT = {0:1, 1:4, 2:2}` maps `e.button` to its `e.buttons` bit (left, middle, right). A button that is held but whose bit is clear gets released.
  - `window` `blur`, and `visibilitychange` with `document.hidden`, release all three buttons.
- Rust-side guard (`driftmoor/src/main.rs:~3161-3174`). `cam_drag_from` is cleared when `!is_mouse_button_down(Middle)` or when the cursor is outside `0..screen_width() x 0..screen_height()`. This also protects desktop builds.

## CI and releases (`.github/workflows/release.yml`)

- Triggers: `push` to `main` or `claude/awesome-cray-a31gad`, only when a path matches `blockhold/**`, `driftmoor/**`, `Cargo.toml`, `Cargo.lock`, `.cargo/**` or `.github/workflows/release.yml`. It can also be run by hand with `workflow_dispatch`.
- `web` job (`:97`): ubuntu-latest, `dtolnay/rust-toolchain@stable` with `targets: wasm32-unknown-unknown`. It runs `driftmoor/web/build_web.sh` and uploads `dist/driftmoor-web.zip` as artifact `web`. The job runs no tests; the `build` matrix runs `cargo test` natively.
- `release` job: `needs: [build, web]`. It downloads all artifacts and publishes with `softprops/action-gh-release@v2` (tag `build-${{ github.run_number }}`, name `Game builds N`, `make_latest: true`, `files: out/*`). If the web build fails, no release is made.
- Latest zip: `gh release view --json assets` (build-29 at the time of writing), or `releases/latest`.

## itch.io upload

- Kind of project: **HTML**. Upload `driftmoor-web.zip` and tick **This file will be played in the browser**.
- Embed: viewport **1020 x 671**, **Fullscreen button** on, *SharedArrayBuffer support* off (not needed).
- **Uploads go through butler, never the dashboard.** `driftmoor/web/push_itch.sh` installs butler if needed, builds `dist/web` and runs `butler push dist/web weedpeninmypocket/driftmoor:html5 --userversion <short sha>`. Butler diffs against the last push, so only changed files upload. Flags: `--no-build` (push the existing `dist/web`), `--dry-run`. `ITCH_TARGET` overrides the target.
- **CI pushes automatically.** The `web` job in `release.yml` runs `push_itch.sh --no-build` after building, so every push to the branch that touches the game updates itch. It is skipped while the repo has no `BUTLER_API_KEY` secret.
- **Agents:** after pushing game changes, CI updates itch for you; don't upload by hand. To push from a session (for example when CI is down), the session needs `BUTLER_API_KEY` (an itch.io API key) and network access to `broth.itch.zone`, `itch.io` and `api.itch.io`. Never paste the key into chat, a commit or a file.
- The `html5` channel's upload must have **This file will be played in the browser** ticked once on the itch dashboard; later butler pushes to that channel keep it.

## Gotchas (things that break or misbehave on wasm)

- **std::fs / paths**: there is no filesystem. All file I/O in `save.rs` is `#[cfg(not(target_arch = "wasm32"))]`, and so is `data_dir()`, `profiles_dir()`, `profile_path()` and the `PathBuf` import. New persistence code must go through `store` and get a wasm branch, or it will not compile (cfg'd items) or will silently fail.
- **std::env**: on wasm, `env::var` always returns `Err`. The env-driven tools therefore never turn on in the browser: `DRIFTMOOR_TOUR` (`tour.rs`), `DRIFTMOOR_DEMO` (`demo.rs`), `DRIFTMOOR_CREATIVE` (`creative.rs`) and `DRIFTMOOR_DATA_DIR`. Their `std::fs` and `process::exit` calls are unreachable there. Do not rely on env vars for web features.
- **Time**: `std::time::Instant::now()`/`SystemTime::now()` panic on wasm32-unknown-unknown. Use macroquad `get_time()` or `miniquad::date::now()`, as `main.rs` (RNG seed, autosave) and `save.rs` do. `Instant` currently appears only in `#[cfg(test)]` code (`worldgen/mod.rs:802`).
- **Threads**: `std::thread::spawn` panics. There are none now; keep world generation and everything else on the main loop.
- **process::exit / quit**: in a browser the tab just closes. Persist state with autosave.
- **New JS imports**: an `extern` fn with no matching JS will still link (because of `--allow-undefined`) and fail at load. Add it to a plugin in `web/` and load that plugin before `load()`. New files in `web/` must also be added to the `cp` line in `build_web.sh`.
- **Audio**: browsers block audio until the first user gesture. The console note about this is expected.
- **Check after changes**: run `cargo build --release --target wasm32-unknown-unknown -p driftmoor`, which catches cfg/compile errors. Native `cargo test` does not compile the wasm branches. Then serve `dist/web` and check the console for `pageerror` and `Missed function`.
