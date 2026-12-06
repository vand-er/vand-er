# Driftmoor: itch.io page media

Everything in `itch/media/` is the real game, captured from its native 1020 x 671 frame
under Xvfb. There is no paint-over: every word on the screenshots, covers, banner and in
the trailer is drawn by the game itself (overhead text, chat lines, the area banner) or,
for the trailer's end card only, set in the game's own font (ProggyClean, the macroquad
default) in the chat-box colours. Scenes are staged with the scripted demo mode
(`DRIFTMOOR_DEMO`, see `CREATIVE.md` section 4 and `src/tools/demo.rs`); after staging, the game
runs normally in real time, so bots, combat rolls, drops and XP are the game's own.

Upscaling is always nearest-neighbour at a whole factor (2x), so pixels stay square.

## Files

| File | Size | What it is |
| --- | --- | --- |
| `01-town.png` | 2040 x 1342, 168 KB | Millbrook courtyard full of bots |
| `02-combat.png` | 2040 x 1342, 116 KB | Melee fight with a goblin |
| `03-skilling.png` | 2040 x 1342, 120 KB | Net fishing with an XP drop |
| `04-quest-journal.png` | 2040 x 1342, 124 KB | Quest journal open |
| `05-world-map.png` | 2040 x 1342, 120 KB | The whole continent on the world map (new fit-all mode) |
| `06-ember-pits.png` | 2040 x 1342, 108 KB | Ember Pits final wave: Magmaw rising |
| `07-warlord-grukk.png` | 2040 x 1342, 120 KB | Warlord Grukk's throne room, dagger spec |
| `08-blightlands-pk.png` | 2040 x 1342, 108 KB | PK bots at a Blightlands obelisk |
| `09-skills-maxed.png` | 2040 x 1342, 140 KB | Maxed Skills tab, bots saying gz |
| `cover-630x500.png` | 630 x 500, 24 KB | itch cover (copy of `cover-b`) |
| `cover-a-630x500.png` | 630 x 500, 16 KB | Cover variant: Banner Clash, carrying the standard |
| `cover-b-630x500.png` | 630 x 500, 24 KB | Cover variant: Blightlands, in-game "driftmoor" area banner |
| `cover-c-630x500.png` | 630 x 500, 28 KB | Cover variant: town crowd + the real chat box |
| `itch-banner.png` / `@2x` | 1020 x 312 / 2040 x 624, 32 / 45 KB | itch page banner (copy of `itch-banner-b`) |
| `itch-banner-a.png` / `@2x` | 1020 x 304 / 2040 x 608 | Banner variant: Millbrook line-up by the river |
| `itch-banner-b.png` / `@2x` | 1020 x 312 / 2040 x 624 | Banner variant: PKers at the Blightlands ditch |
| `itch-banner-c.png` / `@2x` | 1020 x 300 / 2040 x 600 | Banner variant: Banner Clash, Crimson vs Azure |
| `banner-1920x1080.png` | 1920 x 1080, 84 KB | Header: a Banner Clash frame with the UI, 2x |
| `driftmoor-trailer.mp4` | 1280 x 720, 30 fps, H.264 + AAC, 79.0 s, 9.4 MB | Trailer |
| `driftmoor-loop.webm` | 682 x 444, 30 fps, VP9, 5 s, 0.6 MB | Loop: Blightlands PK (Reddit, Discord) |
| `driftmoor-loop.gif` | 683 x 445, 15 fps, 5 s, 0.85 MB | The same loop as a GIF (loops forever) |

## Screenshots

All are the full game frame at 2x, no mouse cursor. 01-04 are unchanged from the first
round; 05-09 are new. The character in 05-09 is a maxed demo account (`maxed()` in
`src/tools/demo.rs`: 99s in most skills, total 2231, Voidlash whip, Starmetal (g) helm,
Warlord chest and tassets, Ember cape).

### 01-town.png

- **Where:** Millbrook Courtyard (tile about 848, 619), the starting town, looking
  north-west toward the houses, river top-left.
- **What's happening:** about 20 bots stand and walk around with names and combat levels
  (`Moorlord_Aldric (lvl-69)`, `buying_wyrmbones (lvl-13)`...), several with overhead chat
  ("selling cowhides 100gp ea!", "bank sale!", "free armour trimming!!").
- **UI visible:** minimap, orbs, Skills tab (mid-level character, total 582), quest
  tracker (The Harvest Feast), public chat from the bots.
- **Caption:** *the starting town. everyone here is a bot except you. they don't know that*

### 02-combat.png

- **Where:** the goblin fields east of Millbrook.
- **What's happening:** mid-swing with a steel scimitar; the goblin took a 2, the goblin's
  last hit was a 0 (blue). "+3 Hitpoints XP" / "+8 Strength XP" drops on the right.
- **UI visible:** Combat tab (level 52, Aggressive, spec bar 100%), minimap, chat.
- **Caption:** *goblins. everyone starts on goblins. it's the law*

### 03-skilling.png

- **Where:** Millbrook Marsh, river bank south of town.
- **What's happening:** small-net fishing at a ripple, "+10 Fishing XP", chat "You catch
  some raw shrimps." twice.
- **UI visible:** Skills tab, minimap, orbs, quest tracker, chat.
- **Caption:** *shrimps. the beginning of every great fishing career*

### 04-quest-journal.png

- **Where:** Millbrook Courtyard, Quests tab open.
- **What's happening:** The Harvest Feast's journal: step 1 struck through, step 2
  highlighted with "Find a Pot of flour, then return to Baker Hilda.", step 3 greyed.
- **UI visible:** journal window, quest list (Quest Points: 6), minimap, chat.
- **Caption:** *quests have a proper journal that ticks stuff off. i got tired of
  forgetting what the baker wanted*

### 05-world-map.png

- **Where:** world map opened from the globe by the minimap while standing in Ashford,
  then the new **"whole map (F)"** button pressed (it now reads "zoom back (F)").
- **What's happening:** the entire 1400 x 1040-tile continent fits in the view: snowy
  north-west, the grey Volcanic wastes up top, Crystal Spire / Ardenmoor in the west,
  Whitefold, Ashford, Nightspire in the east, the Sandport/Sunhollow desert to the south,
  islands around the coast. The white dot is the player.
- **UI visible:** map title bar ("World map - drag to move, scroll to zoom") with the
  zoom back (F) and close buttons, minimap, orbs (99/99), inventory (4812K coins, Twin
  Fang dagger, kebabs, runes), empty chat.
- **Caption:** *the whole map. 43 towns, 30+ dungeons. press F on the map to see all of it*

### 06-ember-pits.png

- **Where:** the Ember Pits arena (scorched floor with lava specks), final wave.
- **What's happening:** Magmaw is rising out of the floor in front of the player; chat
  has the wave messages ending in "Final wave". Ward against Magic and Titan's Might are
  lit.
- **UI visible:** Prayer tab with active prayers, orbs, minimap, chat.
- **Caption:** *5 waves of fire guys and then this guy shows up. his name is magmaw*

### 07-warlord-grukk.png

- **Where:** Warlord Grukk's Stronghold in Godspire Keep (after 10 kill count).
- **What's happening:** the player is fighting Grukk in the throne room with the Twin Fang
  dagger; chat shows the KC lines (7/10 ... 10/10), "You spend 10 Keep killcount..." and
  the "Special Attack (Twin Fang ...)" message. Ward against Melee + Titan's Might lit.
- **UI visible:** Prayer tab, spec orb drained, minimap, quest tracker, chat.
- **Caption:** *10 kc then grukk. yes i made a dagger spec. no i won't nerf it*

### 08-blightlands-pk.png

- **Where:** the Blightlands (PvP), next to a purple obelisk.
- **What's happening:** several PK bots (`3x_pure_pk_x3`, `MarshPker`, `Gravetide`...)
  pile on the player shouting "taste vengeance!!"; hitsplats everywhere; chat says "You
  have defeated 3x_pure_pk_x3!".
- **UI visible:** "Blightlands level" skull box, XP drops, orbs, minimap, chat.
- **Caption:** *the pkers are bots too. they never log out and they always have food*

### 09-skills-maxed.png

- **Where:** Ashford Square, by the bank.
- **What's happening:** the Skills tab of the maxed account (99s, total 2231) while
  nearby bots say "gz on 99!!" and "nice total" overhead.
- **UI visible:** Skills tab with the total, orbs, minimap, chat.
- **Caption:** *not my account btw, i'm not that good. this is a demo char*

## Covers

Each is a raw 315 x 250 crop of a real frame, scaled 2x nearest. No gradients, no added
type. The title is always text the game itself drew.

- **cover-a:** Banner Clash. The player carries the red enemy standard with "driftmoor"
  in yellow overhead text, red and blue bots around. Readable, but the title is small
  and the grass is a lot of flat green.
- **cover-b (chosen, copied to `cover-630x500.png`):** the Blightlands. The game's own
  area banner reads "driftmoor" big at the top, a PK bot pile-on with red hitsplats
  underneath, overhead "the pkers are bots too". Biggest title of the three, the most
  going on, and it shows the wildy-style PvP that people recognise at a glance.
- **cover-c:** the Millbrook crowd with "driftmoor" overhead, with a strip of the real
  chat box spliced under it: "dev: it's just me and 24 bots lol" / "dev: driftmoor".
  Best joke, but busiest and the title is small.

## Banner: banner-1920x1080.png

Native 960 x 540 crop of a Banner Clash frame (top-left of the game window), 2x nearest.
The player carries the stolen standard with "driftmoor" overhead; the Banner Clash HUD
reads "1:34, Azure 1 - 2 Crimson, You have their standard!"; the right third is the real
side panel (orbs at 99, minimap, Combat tab "Combat level 126 / Voidlash whip", spec bar
100%); the chat strip at the bottom shows "Banner Clash Match Started!..." and
"dev: castle wars but it's banner clash". Text at the left edge is cut by the crop.

## itch page banner: itch-banner.png (and -a, -b, -c)

For the theme's Banner slot (page column 1020 px wide, background #6b591d). Each is one
native frame of a purpose-built scene, no UI: `DRIFTMOOR_DEMO_BARE=1` hides the side
panel, chat, minimap, tracker, area banner and XP drops and draws the 3D view across the
whole 1020 x 671 frame; `DRIFTMOOR_DEMO_CROP` keeps a band of it and draws the game
frame's walnut-and-brass edge (2 px) round it. The bots are staged in a line-up that
fills the width (left and right thirds each get four), held in place and facing the
camera, with their real names, combat levels and lines.

The title is the player's own overhead text, just huge: "driftmoor" in the overhead
yellow, every pixel of the game font (ProggyClean) a 7 x 7 block with the overhead
shadow one font pixel down-right, and a second line in cyan (like osrs's `cyan:` chat
effect) in the dev's voice at 2x. All of it is drawn by the game; the @2x copies are
nearest-neighbour.

- **a (lineup):** Millbrook's east bank, the river and town behind; "it's just you and
  24 bots lol"; doubling_money "doubling money!! trust", aldric_fan99 "buying gf 10k",
  wc_lvl_78_plz "wc lvl?", CowhideKing "selling lobbies 250ea", FishLvl64 "r u a bot?",
  noob_pker_42 (lvl-6). Best hook, but the title sits over river and sand: busiest.
- **b (pkers, chosen):** just north of the Blightlands ditch where the road heads into
  the wild, eight PKers waiting ("sit", "eat up noob", "1 item pk only pls", "spec!!",
  "safer!!"), the orange ditch along the bottom; "the pkers are bots too". Yellow on
  the dark ash reads at a glance, the earthy palette sits on the olive page, and the
  ditch is recognisable to any osrs player.
- **c (teams):** Banner Clash, Crimson by their standard on the left, Azure on the
  right; "castle wars but it's banner clash". Tidy, but a flat green field.

Upload `itch-banner@2x.png` to Edit theme -> Banner (itch shows it at the column width,
so it stays sharp on high-DPI screens); `itch-banner.png` is the 1x original.

```sh
DISPLAY=:97 DRIFTMOOR_DEMO=pkers DRIFTMOOR_DEMO_BARE=1 DRIFTMOOR_DEMO_MUSIC=0 \
  DRIFTMOOR_DEMO_TITLE=driftmoor DRIFTMOOR_DEMO_TITLE_SCALE=7 \
  DRIFTMOOR_DEMO_SUB="the pkers are bots too" DRIFTMOOR_DEMO_CROP=122,312 \
  DRIFTMOOR_DEMO_SECS=1.2 DRIFTMOOR_DEMO_SHOTS=1.2 DRIFTMOOR_DEMO_OUT=/tmp/b ../target/release/driftmoor
# a: DRIFTMOOR_DEMO=lineup CROP=112,304 TITLE_LIFT=24 SUB="it's just you and 24 bots lol"
# c: DRIFTMOOR_DEMO=teams  CROP=130,300 TITLE_LIFT=34 SUB="castle wars but it's banner clash"
```

## Trailer: driftmoor-trailer.mp4 (79.0 s)

1280 x 720, 30 fps, H.264 (CRF 20) + AAC 160k, 9.4 MB. The game frame sits 1:1 (no
scaling) at (130, 24) on black. Hard cuts throughout; the only fade is 0.35 s into the
end card. Captions are in-game: the player's yellow overhead text plus the same line as
a chat message from "dev", so they read like the dev typed them in-game. Audio is the
game's own: each clip's sound effects (captured live through a PulseAudio null sink)
over a continuous bed of the game's music, loudness-normalised to -17 LUFS. Mouse
cursor is the demo's drawn cursor, clicking for real.

| Time | Clip | Caption (overhead + chat) | What happens |
| --- | --- | --- | --- |
| 0:00-0:06 | Town | area banner "driftmoor", then "the bots think they're real players lol" | Millbrook crowd; camera nudges around, player clicks to walk |
| 0:06-0:11 | Explore | "600ms ticks like god intended" | Walking down the river by Yarrowfort, camera lagging behind the clicks |
| 0:11-0:15.5 | Woodcutting | "23 skills, all of them go to 99" | Chopping a willow beside a bot, XP drops |
| 0:15.5-0:20 | Combat | "everyone starts on goblins" | Goblin fight, hitsplats, health bars |
| 0:20-0:27.5 | World map | chat: "whole map. 43 towns, 30+ dungeons" | Click globe, wheel out two notches, click "whole map (F)", whole continent, point around |
| 0:27.5-0:35.5 | Ember Pits | "5 waves of fire guys then magmaw" | Wave fight with whip spec and prayers, then Magmaw surfaces |
| 0:35.5-0:42 | Crypts | "barrows but it's the crypts" | Last brother dies to a spec, click the chest, loot |
| 0:42-0:50.5 | Warlord's Keep | "10 kc then warlord grukk. dagger spec go" | KC 10/10, door, prayers on, Grukk, Twin Fang spec |
| 0:50.5-0:56.5 | Blightlands | "the pkers are bots too. they don't log out" | PK bots pile on at an obelisk, fight back with specs |
| 0:56.5-1:04.5 | Banner Clash | "castle wars but it's banner clash" | Fight a crimson bot, grab their standard, run it home |
| 1:04.5-1:09 | Vyrnax | "and a dragon obviously" | Flame Bolts at Vyrnax with anti-dragon shield |
| 1:09-1:14 | Maxed skills | "not my account btw, i'm not that good" | Skills tab of the 2231-total account, bots saying gz |
| 1:13.7-1:19 | End card | yellow "driftmoor" / "dev: free on itch, plays in your browser" / "dev: comment what i should add, i'll add basically anything" | Chat-box slate in the game font, 2x |

(A Trading Post clip, "grand exchange but it's the trading post", was recorded but cut
for length; `DRIFTMOOR_DEMO=market` reproduces it.)

## Loop: driftmoor-loop.webm / .gif (5 s)

The 3D view only (683 x 445, 1:1), Blightlands scene 2.5-7.5 s: PK bots shouting "taste
vengeance!!" around the obelisk, red hitsplats, XP drops, Blightlands level box. No dev
captions. The GIF has loop count 0.

## Recommended itch upload settings (HTML5 build)

- Push the build with butler: `driftmoor/web/push_itch.sh` (CI does it on every push; see
  `docs/web-build.md`). Tick **This file will be played in the browser** once on the html5 upload, embed at **1020 x 671**, fullscreen button on, mobile
  friendly off.
- Screenshots: upload `01`-`09` in order (or 05-09 first if you want endgame up top).
  Cover: `cover-630x500.png`. Trailer: itch takes a YouTube/Vimeo link, upload the mp4
  there. Banner: Edit theme -> Banner, upload `itch-banner@2x.png`.

## How the media were made

1. `cargo build --release`; `Xvfb :97 -screen 0 1280x1024x24`; for audio, a PulseAudio
   daemon with `module-null-sink sink_name=rec` and an `~/.asoundrc` routing ALSA to
   pulse (`pcm.!default { type pulse }`), so the game's sound lands on `rec.monitor`.
2. Screenshots: `DRIFTMOOR_DEMO=<scene> DRIFTMOOR_DEMO_SHOTS=<t,...>
   DRIFTMOOR_DEMO_CURSOR=0`, picking the best frame (map 8 s, pits 8.5 s, keep 9 s,
   blight 4.5 s, skills 4 s), then 2x nearest.
3. Clips: started on `DEMO-START`, `ffmpeg -f x11grab -draw_mouse 0 -framerate 30
   -video_size 1020x671 -i :97.0+0,0 -f pulse -i rec.monitor` (lossless), captions via
   `DRIFTMOOR_DEMO_SAY="t:text;..."` and `DRIFTMOOR_DEMO_BANNER=driftmoor`, music muted
   per clip (`DRIFTMOOR_DEMO_MUSIC=0`) except the music-bed take. Joined with one ffmpeg
   `concat` filter (hard cuts), `xfade` only into the end card.
4. The camera is the demo's improvised "hand": bursty uneven turns that overshoot and
   settle, pauses, small tilts, zoom in wheel notches, click-to-walk with the camera
   lagging behind, all from a per-scene seed (`DRIFTMOOR_DEMO_SEED`), so takes are
   reproducible but not smooth orbits.
