# Camera and UI features (session notes for agents)

What was added in the QoL / itch-media session, how it works, and where to edit it.
Line numbers were checked against the tree at commit `b57321c`. They will drift, so grep the
named symbol rather than trusting the number.

Commits that touched gameplay code (the other recent commits are itch/media only):

| Commit    | What                                                                  |
|-----------|-----------------------------------------------------------------------|
| `a353908` | Quest journal steps, middle-drag camera, smooth zoom, F1/README/tour   |
| `1d26d0f` | XP drops (`src/ui/xp_drops.rs`), scripted demo mode (`src/tools/demo.rs`)       |
| `b1275e2` | World map area + whole-map mode, Banner Clash HUD + standards, Ember Pits floor, demo rework |
| `5af2c05` | Middle-drag inverted, stuck-drag fixes (Rust + `web/index.html`)       |
| `1e0c656` | Web (wasm) build, covered in its own doc                               |

## Camera

Camera math is pure functions in `src/camera.rs`. The input handling is in `src/main.rs`.

Constants (`src/camera.rs`):

| Const               | Value | Line | Meaning                                           |
|---------------------|-------|------|---------------------------------------------------|
| `MIN_DIST`          | 5.0   | 5    | closest zoom                                       |
| `MAX_DIST`          | 40.0  | 7    | furthest zoom (world draws ~26 tiles around you)   |
| `MIN_PITCH`         | 0.30  | 9    | lowest tilt, radians above horizon                 |
| `MAX_PITCH`         | 1.35  | 10   | highest tilt                                       |
| `ZOOM_PER_NOTCH`    | 0.12  | 13   | private: fraction of current distance per notch     |
| `ZOOM_EASE`         | 12.0  | 15   | private: easing rate per second                     |
| `DRAG_YAW_PER_PX`   | 0.008 | 17   | radians of yaw per dragged pixel                    |
| `DRAG_PITCH_PER_PX` | 0.006 | 18   | radians of pitch per dragged pixel                  |

Functions: `clamp_dist` (:20), `clamp_pitch` (:24), `zoom_target(target, notches)` (:29),
`ease_dist(dist, target, dt)` (:34), `drag_rotate(yaw, pitch, dx, dy)` (:43).

State on `GameState` (`src/main.rs:134-140`): `cam_yaw`, `cam_pitch`, `cam_dist`,
`cam_dist_target`, `cam_drag_from: Option<Vec2>`. Initial values (`main.rs:347-351`):
yaw 0.78, pitch 0.72, dist 20.0, target 20.0, drag None.

### Zoom ("better zooming")
- It is a two-stage target and ease. Input only changes `cam_dist_target`. Each frame
  `cam_dist = ease_dist(cam_dist, cam_dist_target, dt)` (`main.rs` ~3175). That is exponential,
  frame-rate independent smoothing (`k = 1 - exp(-12*dt)`). It snaps to the target within 0.001 and
  never overshoots.
- Steps are multiplicative: `target * (1-0.12)^notches`, clamped to 5..40. One notch therefore feels
  the same near and far. Positive notches zoom in.
- Wheel (`main.rs` ~3156): `mouse_wheel().1`. Each event counts as exactly one notch
  (`wheel.signum()`), because some platforms report pixels and others report notches.
- Keyboard (`main.rs` ~3135): `=`/`KpAdd`/`PageUp` zooms in and `-`/`KpSubtract`/`PageDown` zooms
  out. Held keys glide at 8 notches per second (`8.0 * dt`).
- There is NO zoom-toward-cursor. The camera always orbits the player at
  `player_world + (0, 0.8, 0)`. The orbit offset is computed at `main.rs` ~3199.
- The wheel and the drag only act when `view_free` (`main.rs` ~3146). That requires
  `ui::in_game_view` (`ui.rs:183`) to be true, and bank, shop, market, leaderboard, world map,
  quest journal, trade, context menu and help (`help.blocks_mouse`) all to be closed. So
  scrolling a panel never zooms.

### Rotation
- Arrow keys (`main.rs` ~3122): Left/Right change yaw by `-/+1.8*dt`. Up/Down change pitch by
  `+/-1.2*dt` through `clamp_pitch`. They are skipped while you type in chat.
- Middle-drag: pressing the middle button over a free view sets `cam_drag_from = Some(mouse)`.
  On each frame the delta goes to `drag_rotate`, and `cam_drag_from` then moves to the current mouse.
- **Inverted in `5af2c05` at the user's request.** It now computes
  `(yaw + dx*0.008, clamp_pitch(pitch + dy*0.006))`. Dragging right does what the Right arrow
  does (yaw goes up). Dragging down (dy > 0) raises the camera like the Up arrow. The old
  behaviour was "grab the world" (`yaw - dx`, `pitch - dy`).
- Clicking the compass sets `ui.reset_camera` (`ui/minimap.rs`). `App::draw_interface` (`app/mod.rs`) then sets
  `cam_yaw = camera::NORTH_YAW` (pi/2: north at the top of the screen). It used to be 0.78, the
  starting yaw, which left north 45 degrees off; the game still starts at 0.78.
- Right-clicking the compass offers Look North/East/South/West (`Command::LookDirection`,
  `camera::look_yaw`): north pi/2, east pi, south 3pi/2, west 0 (2pi). The unit test
  `look_directions_put_that_point_at_the_top` pins these against the compass needle maths.

### Stuck-drag fix
- In Rust (`main.rs` ~3165-3169), `cam_drag_from = None` runs when the middle button is not down OR
  the cursor is outside `0..screen_width() x 0..screen_height()`. A release outside the window can
  be lost, and before this fix the camera kept spinning.
- On the web, `web/index.html` tracks held buttons. It fakes `canvas.onmouseup` on window mouseup
  outside the canvas, on a mousemove whose `e.buttons` no longer has the bit, on blur and on
  visibilitychange. The web doc has the details.

### Tests (`src/camera.rs` `mod tests`)
`zoom_is_clamped`, `zoom_step_is_proportional`, `ease_converges_without_overshoot`,
`drag_pitch_is_clamped`. The last one also asserts the drag direction (dragging right increases yaw).
Run `cargo test -p driftmoor camera::`. All 4 pass.

To change the feel, edit the consts. To change direction, edit `drag_rotate` AND its test.
Also update the help text in `src/ui/help.rs`: guide page "Moving around" (~:48) and the
`CONTROLS` rows (~:103-106: Arrow keys, Middle-drag, Mouse wheel, +/-, PgUp/PgDn).

## Quest journal and quest steps

- Data is in `src/quests.rs`. `QuestId::steps()` (:53) returns `&'static [&'static str]`, the ordered
  steps. Step 0 must start with "Talk to" (a test enforces this). There must be at least 2 steps.
- `QuestLog::current_step(q, inv)` (:158) gives 0 when not started and `steps().len()` when
  complete. When in progress it gives `1 + ready`, capped at `len-1`. `ready` is a per-quest
  inventory check (for example `inv.count(ItemId::Wool) >= 10`). The model assumes the shape
  "talk / gather / bring back". Wyrmbane has 2 steps and `ready = false`.
- `QuestId::start_hint()` (~:93) gives who and where, shown for quests not yet started and in
  the subtitle.
- The in-progress hint line comes from `help::next_step(quests, q, inv)` (`src/help.rs:330`). That
  function also feeds the on-screen quest tracker.
- Quest guidance: `help::quest_target` names the NPC kind the step is about (`None` while
  gathering items for Harvest Feast or a hammer for Night Watch); `GameState::quest_target`
  (`sim/opponent.rs`) picks the nearest living one. `render/markers.rs` draws the outline and
  arrow, `ui/minimap.rs` the rim arrow, `ui/world_map.rs` the map arrow. Off via
  `Display.quest_guidance`. `help::quest_items` is the journal's item checklist.
- UI: in the Quests sidebar tab (`ui/tabs/quests.rs`) a click on a row toggles
  `ui.quest_journal: Option<QuestId>` (`ui.rs:112`). The row hover says "Read journal: ...".
  The modal is drawn by `draw_quest_journal` (`ui/journal.rs`), called from `draw_hud_and_handle_ui` (`ui/mod.rs`). It shows a
  parchment page, the title, "Quest Points: N - start hint", done steps with a tick and struck
  through, the current step with a red arrow, faux-bold text and a blue hint, future steps dimmed,
  and "QUEST COMPLETE!" when done. An x button closes it, and so does Esc via `close_windows`.
- While the journal or the world map is open, `view_covered` (`main.rs` ~3972) hides the tracker,
  the area banner, the Banner Clash HUD and the XP drops.

The 7 quests (`QuestId::ALL`, with QP): The Harvest Feast (1), Wyrmbane (2), The Night Watch (3),
Wool for the Weaver (1), Star-Crossed Letters (5), The Sealed Letter (1), Goblin Truce (5).

**Adding a quest with journal steps** means editing all of these:
1. Add the `QuestId` variant and `ALL` (fix the array length), `name`, `quest_points`, `steps`,
   `start_hint`.
2. Add a `QuestLog` field with `#[serde(default)]` for old saves, plus `Default` and `status()`.
3. Add the `ready` arm in `current_step`, and the arm in `help::next_step`.
4. Update the tests in `quests.rs`: `set_all` helper (~:420), the `full` inventory in
   `current_step_stays_in_bounds`. The tests are `every_quest_has_concrete_steps`,
   `current_step_stays_in_bounds` and `steps_follow_the_quest`.
5. The interaction handlers (`interact_*`) and the NPC wiring live elsewhere and are not covered here.

Tour shot: `quest-journal` (`src/tools/tour.rs` ~262) opens Harvest Feast at step 2 of 3.

## XP drops (`src/ui/xp_drops.rs`)
- Each check (one per frame, so one per tick of gains) makes one drop: the skills that gained,
  as small coloured two-letter badges (`skill_badge`, `badge_look`), then "+N" for the combined XP.
  Drops rise from `START_Y = VIEW_Y+330` into a total-XP counter box at `COUNTER_Y = VIEW_Y+190`
  on the right edge and fade as they reach it. `LIFE = 1.8` s (#120).
- `XpDrops { known: HashMap<Skill,u32>, drops: Vec<Drop{skills, xp, age}> }`. `check(&skills)`
  diffs against `known`. `reset(&skills)` re-baselines with no drops. `draw(dt, &skills)` ages
  and renders the drops and the counter.
- Wiring: field `GameState.xp_drops` (`main.rs:169`), `reset` after loading a save (`main.rs:440`),
  `check` every frame and `draw` unless `view_covered` (`main.rs` ~3977-3979).
- There is no settings toggle or env var. To disable it, skip the `draw` call.
- Tests: `xp_drops::tests::gains_make_drops_and_loads_do_not`, `every_skill_has_its_own_badge`.

## World map whole-map mode (`b1275e2`)
- `ui::WorldMapView { zoom, center, drag_from }` (`ui.rs:116`). `MAP_BAR_H = 26` title bar.
  `area()` is the view below the bar. `fit_zoom()` (:134) is the zoom that fits the continent
  (`MAP_WIDTH x SURFACE_H`). `whole()` builds that view, and `toggle_whole(home)` (:145) switches
  between whole and zoom 1.0 centred on the player.
- Keys: W opens or closes the map (`main.rs` ~3050), F calls `toggle_whole` only while the map is
  open (`input/keys.rs`), Esc closes it. The globe orb by the minimap (`ui/minimap.rs`) also toggles it.
- `draw_world_map` (`ui.rs:1736`): the wheel multiplies or divides zoom by 1.5, between
  `fit_zoom` and 8.0. Left-drag pans. The centre is clamped, and the map is centred when smaller
  than the view. Labels are filtered by zoom (City always, Town >= 0.9, Area/Dungeon >= 1.4,
  Boss >= 2.2), and cities get smaller below zoom 0.6. A "whole map (F)" / "zoom back (F)" button
  sits next to the x close button. The texture comes from `build_world_map` (`ui.rs:1710`), built
  lazily into `ui.world_map_tex`.
- Creative-mode click on the map uses `WorldMapView::area().center()` (`src/tools/creative.rs`).
- F1 help gained the row `("F (on the map)", "Whole map at once / zoom back")`.

## Other gameplay changes
- **Banner Clash HUD**: `BannerClashMatch::draw_hud` (`src/banner_clash.rs:184`) draws a score box
  in the bottom-right of the view while `active`: "Banner Clash m:ss", "Azure N - N Crimson", and
  "You have their standard!" while you carry it. It uses `AZURE_COLOR` / `CRIMSON_COLOR` (:178).
  It is called as `state.cw.draw_hud()` unless `view_covered`.
- **Banner Clash standards**: `main.rs` ~3558 draws a pole, flag and gold cap from `draw_cube`s at
  `AZURE_BASE_POS` / `CRIMSON_BASE_POS`, or on the player's back while they carry the enemy flag.
- **Ember Pits arena floor**: `src/world.rs` ~696. An ellipse centred at (108,144) with radii 7 x 3.6
  becomes `Terrain::CaveFloor`. Nine fixed edge tiles become `Terrain::Lava`. Objects inside are
  removed except `EmberPitEntrance`.
- **Demo mode** (`src/tools/demo.rs`, `DRIFTMOOR_DEMO=<scene>`): scripted scenes for recording media.
  Inert unless the env var is set. It can put the view in full-frame mode (`frame::set_full_view`).
  When `bare` is set, overlays are hidden. See `CREATIVE.md`.
- `help::HelpState::announce(text)` shows any text in the area banner (used by the demo).

## Client layout: Fixed and Resizable (`src/ui/layout.rs`, issue #201)

- Settings > Display > Fixed | Resizable sets `settings.display.layout` (`ClientLayout`, core
  `settings.rs`) through `Command::SetClientLayout`. ADR `docs/adr/0003-client-layout.md`.
- `ui::layout::layout(mode, w, h)` is pure: the game view, the `free` area (where windows,
  the world map and view overlays go) and an offset for each cluster: minimap with orbs, side
  panel with tabs, chat with its filter row. `App::place_interface` stores it once a frame;
  read it with `frame::layout()` (`view_rect()` is its `view`). No position constants are public:
  use `chat_x()`, `panel_y()`, `map_center()`, `orb(i)`, `globe()` and friends.
- Fixed at 1020x671 is pixel for pixel the old frame (tour shots compared); in a bigger window
  the frame is centred on whole pixels with plain margins. The login screen is always Fixed.
- Resizable: the view is the whole window, each cluster sits on a wooden plate, and
  `in_game_view` (`Layout::in_view`) refuses points over a cluster so clicks, the wheel and
  middle-drag never fall through to the world. Windows below 1020x671 are laid out at 1020x671.
- Screenshots: `DRIFTMOOR_WINDOW=1600x1000` sets the starting window size and
  `DRIFTMOOR_TOUR_LAYOUT=resizable` runs the tour in Resizable (use an Xvfb screen bigger than
  the window). The demo assumes Fixed at 1020x671.

## Text (`src/render/text.rs`, issue #86)
- All text goes through `render::text` (`text`, `bold`, `shadow_text` (80% shadow, panels),
  `hard_shadow_text` (opaque shadow, over the world and item icons), the `centred*` forms,
  `measure`, `measure_bold`, `fit`). A test fails on any raw macroquad text call elsewhere; only the
  two lines in `tools/demo.rs` marked `// raw font: demo pixel captions` are exempt.
- ProggyClean is crisp only at multiples of 16 px on whole pixels. Callers pass the size they mean:
  up to 16 draws at 16, 17-23 at 16 bold, 24+ at the nearest multiple of 16 (24-39 -> 32).
- Nothing draws smaller than 16 px (7 px a letter), so text no longer shrinks to fit: cut it with
  `fit(s, size, max_w)` and put the whole text in a tooltip.

## How to verify a UI change
- Unit tests: `cargo test -p driftmoor <filter>` (for example `camera::`, `quests::`,
  `xp_drops::`).
- Feature tests: write `fn my_feature() -> Outcome` in `src/feature_tests.rs` next to related
  scenarios and add its row to `SCENARIOS`. `cargo test -p driftmoor feature_report -- --nocapture`
  runs them all.
- Screenshots need a display. Run `Xvfb :97 -screen 0 1280x1024x24 &` once, then prefix
  `DISPLAY=:97`. ALSA errors are harmless.
- Full UI tour: `DISPLAY=:97 DRIFTMOOR_TOUR=/tmp/shots cargo run -p driftmoor` saves one PNG per
  screen in `src/tools/tour.rs` (including `quest-tracker`, `quest-journal`, `controls`). To add a shot,
  add its name to the list (~:36) and a match arm that stages state (~:255).
  `DRIFTMOOR_TOUR_ONLY=anim:` captures only the animation poses.
- Before/after comparisons: add `DRIFTMOOR_TOUR_FREEZE=1`. No game ticks run on their own and
  animation clocks stop, so two runs of the same code give byte-identical PNGs (`cmp` them). Steps
  that need ticks to pass (walk-flag, combat) look different frozen.
- Shots at given tiles: `DRIFTMOOR_SHOTS="x,y,name[,cam_dist[,yaw]];..."` with `DRIFTMOOR_TOUR`.
  Adding `DRIFTMOOR_CREATIVE=1` turns on the coordinate overlay. See `CREATIVE.md` §2.
  `src/tools/tour.rs:387` clamps `cam_dist` to 6..50 and sets the target to the same value, so a shot
  can go past the in-game limit of 40. `CREATIVE.md`'s "default ~22" is stale: the game starts at 20.
- Interactive: `DRIFTMOOR_CREATIVE=1 target/debug/driftmoor` gives no-clip and no damage
  (`CREATIVE.md`).
- Live camera or input feel (drag, wheel) cannot be screenshotted meaningfully. Rely on the
  `camera.rs` tests, and use the demo mode's scripted wheel and turn moves if motion must be shown.
