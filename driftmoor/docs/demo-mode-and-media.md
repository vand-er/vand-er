# Demo mode and marketing media

How the scripted demo/capture mode (`src/tools/demo.rs`) works and how the itch.io media in
`itch/media/` were made and can be remade. Per-file captions, the trailer shot list and
the upload settings are in `itch/MEDIA.md`. Read that before changing any media. The
short how-to is `CREATIVE.md` section 4.

## Read this first: what the user wants

The user rejected the first round of media ("trailer needs an indie vibe its too pro ...
cover image feels very ai, the camera movement is weird it needs a more improvised feel
... we need to show more of what is possible in the end game, screenshots dont feel ai
but everything else feels pretty ai"). Rules that came out of that:

- **Indie, not pro.** Hard cuts only (the one fade is 0.35 s into the end card). No
  motion graphics, gradients, added type, glows or paint-over.
- **Every word is drawn by the game**: overhead text, chat lines from "dev", the area
  banner, or the demo title (the game font, ProggyClean, scaled as pixel blocks). End
  card is the game font in chat-box colours. Never use an outside font.
- **Captions are in the dev's voice**: lowercase, jokey, self-aware ("the pkers are bots
  too", "10 kc then grukk. yes i made a dagger spec").
- **Improvised camera**: handheld feel, bursty turns that overshoot, pauses, wheel-notch
  zoom. No smooth orbits.
- **Show the whole world map** (the F / "whole map (F)" mode).
- **Show the endgame**, OSRS-recognisable: Ember Pits waves then Magmaw, the crypts (six
  brothers, then the chest), Warlord's Keep killcount then Grukk, Banner Clash, Trading
  Post, Blightlands PK.
- Pixels stay square: upscale only at whole factors with nearest neighbour.
- Screenshots were accepted as they are.
- Banner: the user **likes the lineup image** but **disliked the subtitle "it's just
  you and 24 bots lol"**. Four re-captioned versions exist (see the inventory below). The
  user picked and uploaded `legally-distinct` ("legally distinct single player osrs").

### The "ai-slop" guide the user supplied

An uploaded research note, `ai-slop.md`, about AI-looking UIs. It was written for another
project (a WoW companion page), so apply its principles, not its specifics. Not in the
repo. Key points:

- Models drift to the "high-probability centre", so the result looks generic.
  Swapping one default for another (purple → cream/terracotta → black + neon) is
  still slop.
- Tells to avoid: card soup, borders everywhere, side-stripe accents, no hierarchy,
  timid type scale, uniform spacing, default colours and gradient text, template
  chrome (eyebrow labels, "A · B · C" meta, arrows), icon tiles and emoji,
  meaningless pills, centring everything, generic copy ("Elevate your workflow",
  invented numbers), motion and glow as decoration, no identity.
- Fixes: take the palette and type from the subject's own world (here, the game's own
  frame colours and font). Spend boldness in one place. Write copy in a real person's
  voice. Cut anything that "could fit any similar page".

## Demo mode: lifecycle

- Entry: `src/main.rs:2950` `demo::Demo::from_env()`. Nothing runs unless
  `DRIFTMOOR_DEMO` is set. An unknown scene prints the list and exits with code 2
  (`demo.rs:471-475`).
- Data isolation: the throwaway character lives in `$DRIFTMOOR_DEMO_OUT/demo-data`,
  which is wiped at start, because `from_env` sets `DRIFTMOOR_DATA_DIR`. Player
  saves are never touched.
- `before_frame` (`demo.rs:~575`): on the first frame it seeds `macroquad::rand`, stages
  the scene, then waits a **1.5 s warm-up** (`WARMUP`) and prints `DEMO-START`. The
  scene clock is 0 at that point. On every frame: no death (HP kept ≥ 2/3), guide popup
  suppressed, run energy at 100, prayer points topped up, `SAY` lines fired, the crowd
  held in place, the hand updated, then the scene script.
- `after_frame` (`demo.rs:~650`): draws the title, the crop edge and the cursor. At each
  shot time it saves `<OUT>/<scene>-<t>.png`, where `<t>` is printed exactly as given
  (e.g. `pkers-1.2.png`), via `get_screen_data().export_png`. With `CROP` set, only that
  band is saved (`crop_rows`, `demo.rs:1839`). When `t >= SECS` and every shot is taken
  it prints `DEMO-END` and calls `exit(0)`.

## Env vars (all `DRIFTMOOR_DEMO*`)

| Var | Meaning | Default |
|---|---|---|
| `DRIFTMOOR_DEMO` | scene name (see below) | off |
| `_SECS` | scene length in seconds after `DEMO-START` | `8` |
| `_SHOTS` | comma list of scene times (s) to save PNGs at | none |
| `_OUT` | dir for shots + `demo-data/` | `.` |
| `_ZOOM` | multiplies the scene's starting camera distance | `1.0` |
| `_SEED` | integer that varies the take: seed = `fnv1a(scene) ^ SEED*0x9E3779B9` | `0` |
| `_CURSOR` | `0` hides the drawn cursor and click crosses | shown |
| `_STILL` | `1` keeps the hand off the camera (the cursor still clicks) | off |
| `_NAME` | character name (chat lines are sent from it; the trailer used `dev`) | `Demo` |
| `_SAY` | `"t:text;t:text"`: overhead + chat line at those scene times | none |
| `_BANNER` | text shown in the area banner at `DEMO-START` | none |
| `_MUSIC` | `0` mutes the music, sound effects stay | music on |
| `_AT` | `x,y` tile: the tree to look near for `chop`; the player's tile for the banner scenes | per scene |
| `_BOSS` | boss name for `boss` (case-insensitive NPC name) | `Vyrnax` |
| `_WAVE` | starting Ember Pits wave for `pits`, clamped 1-5 | `4` |
| `_BARE` | `1`: no interface at all, 3D view across the full 1020x671 frame, view radius 40 instead of 26 (`main.rs:3230`); idle bots and the player face the camera | off |
| `_FOV` | vertical field of view (radians) | `0.78` |
| `_TITLE` | huge text over the player's head, in the overhead yellow with a shadow | none |
| `_TITLE_SCALE` | screen px per font pixel for the title (rounded, ≥1) | `6` |
| `_SUB` | second line under the title, cyan `(0,255,255)` | none |
| `_SUB_SCALE` | px per font pixel for the sub line | `2` |
| `_TITLE_LIFT` | raises title + sub by this many px | `0` |
| `_CROP` | `y,h`: shots keep rows `y..y+h` only, with a 2 px walnut + brass frame edge drawn round the band | full frame |
| `_YAW` / `_PITCH` / `_DIST` | override the scene's camera heading / tilt / distance (DIST is still multiplied by ZOOM) | per scene |

Parsing is in `demo.rs:470-540`. The doc comment at `demo.rs:1-40` is the canonical list.
Title glyphs come from `font_bits` (`demo.rs:~1802`), which renders the game font at 8x
and samples it once per font pixel, so they are real ProggyClean pixels, not a new font.

## Scenes (`SCENES`, `demo.rs:53`)

`town explore chop fish mine combat quest boss map pits crypts keep blight clash market
skills lineup pkers dragon teams`. There is no `skilling` or `journal` scene: use
`fish`/`chop`/`mine` and `quest`.

Endgame scenes (`boss map pits crypts keep blight clash market skills pkers dragon
teams`) use `maxed()` (`demo.rs:843`): 99 in most skills (Agility 91, Runebinding 88,
Construction 86, Hunter 93, Slayer 96, Thieving 94; total 2231 per MEDIA.md) with
endgame gear. The other scenes use a mid-level character. Staging is `stage()`
(`demo.rs:901`) and scripts are `script()` (`demo.rs:~1368`).

| Scene | Stages / shows |
|---|---|
| `town` | Millbrook courtyard (~848,619), 10 bots with chatter, Skills tab |
| `explore` | walks out of Millbrook toward the river (camera lags behind the clicks) |
| `chop` / `fish` / `mine` | walks up and skills: tree near 745,598 (or `_AT`) with a bronze axe; small net at 866,612; Rimwick mine with a bronze pickaxe. XP drops |
| `combat` | goblin at Goblin fields, Combat tab |
| `quest` | Quests tab / journal, Wool for the Weaver in progress, camera still, no cursor |
| `boss` | `_BOSS` (Vyrnax) with an anti-dragon shield, Magic tab |
| `map` | globe click → 2 wheel notches out → "whole map (F)" button → whole continent (`script_map`, `demo.rs:1590`) |
| `pits` | Ember Pits arena, wave `_WAVE` half dead, Magmaw comes, prayers on |
| `crypts` | 5/6 brothers dead, the last (Ezrin) on 6 HP, then the chest |
| `keep` | Keep KC 10/10 at the door, Twin Fang dagger, then Warlord Grukk |
| `blight` | Blightlands obelisk near 790,330, PK bots pile on |
| `clash` | Banner Clash as Azure near the Crimson base, score 1-2, red/blue shirts |
| `market` | Trading Post window with 6 part-filled offers, bot chatter |
| `skills` | Ashford bank, maxed Skills tab, "gz on 99!!" bots |
| `lineup` | banner: Millbrook east bank (877,592), `LINEUP` crowd (8 named bots) |
| `pkers` | banner: just north of the Blightlands ditch (746, ditch-1), `PKERS` crowd |
| `dragon` | banner: crowd at Vyrnax (`DRAGON`) |
| `teams` | banner: Banner Clash field, Crimson left / Azure right (`TEAMS`) |

Banner scenes (`lineup pkers dragon teams`) place named bots at camera-relative spots
(`stage_crowd`, `demo.rs:~1338`), hold them in place every frame (`hold_crowd`), push
other NPCs and bots out of the foreground (`clear_foreground`), and force `still` with no
cursor. Set `_BARE=1` for them.

## The improvised camera ("hand")

`Hand` (`demo.rs:212`) imitates a person at the mouse. All randomness comes from SplitMix64
seeded per scene, so a take is reproducible; change `_SEED` for a different take.

- Gestures (`gesture`, `demo.rs:~296`): 55% a middle-drag turn of 0.2-1.0 rad (35% chance
  of a small tilt). It turns back toward the scene heading once it has wandered more than
  0.6x `yaw_room`. 30% a burst of 1-4 wheel notches, sometimes in-out-in. 15% a small
  tilt with a nudge. Pause between gestures: 0.45-2.3 s divided by `pace`.
- `Turn` (`demo.rs:166`): uneven ease (random exponents), a 70% chance of a 4-16%
  overshoot, then a 0.12-0.38 s settle.
- Zoom stays inside the per-scene `dist` range (default 8-24). Defaults:
  `yaw_room` 1.6, `pace` 1.0.
- Clicks: the cursor glides on a bowed path, ±3 px jitter, and draws a red (action) or
  yellow (walk) cross. The game action fires when the click lands (`click_at`).
  `walk_toward` clicks a few path tiles ahead on screen.

## Running headless

Build once (`cargo build --release` from `driftmoor/`; slow on 4 CPUs) and run
`../target/release/driftmoor` from `driftmoor/`.

```sh
Xvfb :97 -screen 0 1280x1024x24 &      # 1280x800x24 also used; the game window is 1020x671
cd driftmoor
DISPLAY=:97 DRIFTMOOR_DEMO=pits DRIFTMOOR_DEMO_SHOTS=8.5 DRIFTMOOR_DEMO_CURSOR=0 \
  DRIFTMOOR_DEMO_OUT=/tmp/shots timeout 120 ../target/release/driftmoor
convert /tmp/shots/pits-8.5.png -filter point -resize 200% 06-ember-pits.png   # 2x nearest
```

- Best frames used for screenshots: map 8 s, pits 8.5 s, keep 9 s, blight 4.5 s,
  skills 4 s (MEDIA.md "How the media were made").
- Video: start `ffmpeg -f x11grab -draw_mouse 0 -framerate 30 -video_size 1020x671 -i
  :97.0+0,0` when `DEMO-START` is printed. For audio, add `-f pulse -i rec.monitor`
  with a PulseAudio `module-null-sink sink_name=rec` and an `~/.asoundrc` containing
  `pcm.!default { type pulse }`. Clips are joined with one ffmpeg `concat` filter (hard
  cuts), with `xfade` only into the end card. Loudness is -17 LUFS. Full shot list and
  encode settings: MEDIA.md "Trailer".

### Banner render commands (from MEDIA.md)

```sh
DISPLAY=:97 DRIFTMOOR_DEMO=pkers DRIFTMOOR_DEMO_BARE=1 DRIFTMOOR_DEMO_MUSIC=0 \
  DRIFTMOOR_DEMO_TITLE=driftmoor DRIFTMOOR_DEMO_TITLE_SCALE=7 \
  DRIFTMOOR_DEMO_SUB="the pkers are bots too" DRIFTMOOR_DEMO_CROP=122,312 \
  DRIFTMOOR_DEMO_SECS=1.2 DRIFTMOOR_DEMO_SHOTS=1.2 DRIFTMOOR_DEMO_OUT=/tmp/b ../target/release/driftmoor
# a: DRIFTMOOR_DEMO=lineup CROP=112,304 TITLE_LIFT=24 SUB="it's just you and 24 bots lol"
# c: DRIFTMOOR_DEMO=teams  CROP=130,300 TITLE_LIFT=34 SUB="castle wars but it's banner clash"
convert /tmp/b/pkers-1.2.png -filter point -resize 200% itch-banner@2x.png
```

The lineup re-captions (commit b57321c) used the lineup settings with `SUB` set to each
of the four lines. The output was `lineup-1.2.png`, then `-filter point -resize 200%` to
`itch-banner-lineup-<slug>@2x.png`.

Embed background: `convert 01-town.png -filter point -resize 50% -fill black -colorize
35% itch-embed-bg-1020x671.png`.

## Inventory of `itch/media/` (checked with `identify` / `ffprobe`)

| File | Dims | Status |
|---|---|---|
| `01-town` … `09-skills-maxed.png` (9 files) | 2040x1342 each | itch screenshots. **07-warlord-grukk is weak** (white floor) |
| `cover-630x500.png` | 630x500 | **in use**: the cover (byte copy of `cover-b`, Blightlands) |
| `cover-a/-b/-c-630x500.png` | 630x500 | variants: Clash / Blightlands / town + chat |
| `itch-banner@2x.png` | 2040x624 | former theme Banner, now an alternate (= `itch-banner-b@2x`, pkers) |
| `itch-banner.png` | 1020x312 | 1x original of the above |
| `itch-banner-a/-b/-c.png` | 1020x304 / 1020x312 / 1020x300 | lineup / pkers / teams, 1x |
| `itch-banner-a/-b/-c@2x.png` | 2040x608 / 2040x624 / 2040x600 | the same at 2x |
| `itch-banner-lineup-legally-distinct@2x.png` | 2040x608 | **in use**: theme Banner; sub: "legally distinct single player osrs" |
| `itch-banner-lineup-every-player-bot@2x.png` | 2040x608 | sub: "every player here is a bot" |
| `itch-banner-lineup-nobody-real@2x.png` | 2040x608 | sub: "nobody here is real" (cleanest, no overlap) |
| `itch-banner-lineup-r-u-a-bot@2x.png` | 2040x608 | sub: "r u a bot?" (a bot already says it) |
| `itch-embed-bg-1020x671.png` | 1020x671 | **in use**: theme "Embed BG" behind the Run game button (01-town, darkened) |
| `banner-1920x1080.png` | 1920x1080 | Banner Clash header with the UI, 2x (general promo) |
| `driftmoor-trailer.mp4` | 1280x720, 30 fps, H.264+AAC, 79.0 s | trailer: hard cuts, game audio, in-game captions |
| `driftmoor-loop.webm` | 682x444, 30 fps, VP9, 5 s | Blightlands PK loop (Reddit/Discord) |
| `driftmoor-loop.gif` | 683x445, 15 fps, 5 s | the same loop, loops forever |

MEDIA.md does not yet cover the four `itch-banner-lineup-*` files or the embed BG. Note
that the "a (lineup)" entry there still has the rejected sub. The trailer's Trading Post
clip was cut for length; `DRIFTMOOR_DEMO=market` reproduces it.

## Related in-game features worth capturing

- **XP drops** (`src/ui/xp_drops.rs`): "+N Skill" floats up the right edge of the game view
  for 1.8 s, rising 90 px, whenever any skill gains XP. It resets on load, so loaded
  totals make no drops. Hidden in `_BARE` frames.
- **Whole-map world map**: open the map from the globe by the minimap, then press **F**
  (`main.rs:3060`, ignored while typing in chat) or click the title-bar button. The
  button reads "whole map (F)", then "zoom back (F)" (`ui.rs:1822`). It uses
  `WorldMapView::fit_zoom()` / `whole()` (`ui.rs:134-141`); the zoom floor is the fit
  zoom. The `map` scene drives exactly this.
- Middle-drag camera (inverted in 5af2c05) and smooth zoom. The hand uses the same
  `camera::zoom_target` notches as the mouse wheel.

## Gotchas

- Never commit `demo-data/` or raw shots. `_OUT` belongs in scratch or `/tmp`.
- Interface click spots are hard-coded pixel centres (`SPEC_ORB`, `GLOBE`,
  `MAP_WHOLE_BUTTON`, `tab_centre`, `prayer_button`, `demo.rs:~110`). If `ui/` /
  `ui/frame.rs` layout moves, update them or the scripted clicks miss.
- Bot names in `LINEUP`/`PKERS`/`DRAGON`/`TEAMS` must exist in `g.bots`, otherwise the
  spot is silently skipped.
- `get_screen_data` is bottom row first. `crop_rows` handles that; any new image code
  must handle it too.
