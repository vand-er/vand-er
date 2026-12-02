# Driftmoor: itch.io page media

Everything in `itch/media/` is captured from the real game. Nothing is painted over
except the title text on the cover, banner and video cards, and the captions in the
video. The scenes are staged with the scripted demo mode (`DRIFTMOOR_DEMO`, see
`CREATIVE.md` section 4 and `src/demo.rs`): it gives a throwaway character some levels
and gear, places it, and then the game runs normally in real time. The bots, combat
rolls, skilling and XP drops are the game's own. Captured under Xvfb from the native
1020 x 671 frame.

## Files

| File | Size | What it is |
| --- | --- | --- |
| `01-town.png` | 2040 x 1342, 170 KB | Screenshot 1: Millbrook courtyard full of bots |
| `02-combat.png` | 2040 x 1342, 118 KB | Screenshot 2: melee fight with a goblin |
| `03-skilling.png` | 2040 x 1342, 122 KB | Screenshot 3: fishing, with an XP drop |
| `04-quest-journal.png` | 2040 x 1342, 124 KB | Screenshot 4: quest journal open |
| `05-explore.png` | 2040 x 1342, 128 KB | Screenshot 5: a river reaching the sea |
| `cover-630x500.png` | 630 x 500, 224 KB | itch cover image |
| `banner-1920x1080.png` | 1920 x 1080, 727 KB | Header/banner: title over three gameplay shots |
| `driftmoor-trailer.mp4` | 1280 x 720, 30 fps, H.264, 53.6 s, 9.5 MB, silent | Gameplay montage |
| `driftmoor-loop.webm` | 800 x 526, 30 fps, VP9, 6 s, 0.4 MB | Looping combat clip (Reddit, Discord) |
| `driftmoor-loop.gif` | 600 x 395, 15 fps, 6 s, 1.3 MB | The same loop as a GIF |

The screenshots are the native frame scaled 2x with nearest-neighbour, so every pixel
stays sharp.

## Screenshots

### 01-town.png: a bustling town

- **Where:** Millbrook Courtyard (tile about 848, 619), the starting town, looking
  north-west over the courtyard toward the houses, with the river in the top-left corner.
- **What is happening:** about 20 bots stand and walk around the player, each with a name
  and combat level (`Moorlord_Aldric (lvl-69)`, `buying_wyrmbones (lvl-13)`,
  `ShrimpCatcher (lvl-3)`...). Several have overhead chat: "selling cowhides 100gp ea!",
  "bank sale!", "free armour trimming!!", "almost next lvl!", "str lvls?".
- **UI visible:** minimap (yellow dots are players), the HP, prayer, run and spec orbs,
  the Skills tab (a mid-level character: Attack 42, Strength 45, Woodcutting 47, total
  level 582), the quest tracker (The Harvest Feast), and public chat from the bots.
- **Caption:** *Millbrook, where you start. The 24 other "players" are bots: they chop,
  fish, fight, trade and chat in public, and they'll race you up the leaderboard.*

### 02-combat.png: a melee fight

- **Where:** the Goblin fields east of Millbrook.
- **What is happening:** the player swings a steel scimitar at a goblin, mid-swing. The
  goblin has taken a 2 (red hitsplat) and its health bar over its head is part red; the
  goblin's last hit on the player was a 0 (blue hitsplat). XP drops "+3 Hitpoints XP" and
  "+8 Strength XP" float up the right of the view.
- **UI visible:** Combat tab (combat level 52, Aggressive style selected, special attack
  bar at 100%), minimap, quest tracker, chat with "Keep killcount: 1/10".
- **Caption:** *Tick-based combat: accuracy and max hits from your levels and gear,
  four melee styles, bows, spells, prayers and special attacks.*

### 03-skilling.png: fishing

- **Where:** Millbrook Marsh, on the river bank south of town.
- **What is happening:** the player casts a small net into a fishing spot (the light-blue
  ripple), mid-animation. A "+10 Fishing XP" drop floats on the right; the chat shows
  "You catch some raw shrimps." twice.
- **UI visible:** Skills tab, minimap, orbs, quest tracker, chat.
- **Caption:** *23 skills, each trained to 99. Every action has its own animation, and
  each catch, log and ore shows its XP as it happens.*

### 04-quest-journal.png: the quest journal

- **Where:** Millbrook Courtyard, with the Quests tab open.
- **What is happening:** the journal for The Harvest Feast is open. Step 1 ("Talk to
  Baker Hilda in Millbrook Castle's kitchen.") is ticked and struck through. Step 2
  ("Gather an Egg, a Bucket of milk and a Pot of flour.") is the current step, marked
  and highlighted, with the hint "Find a Pot of flour, then return to Baker Hilda."
  because the egg and milk are already in the pack. Step 3 is greyed out.
- **UI visible:** the journal window over the view, the quest list (Quest Points: 6;
  finished quests in green, the one in progress highlighted), minimap, chat.
- **Caption:** *Seven quests, each with a journal that ticks off its steps and tells
  you exactly what's left.*

### 05-explore.png: a river reaching the sea

- **Where:** south of Yarrowfort, where the river widens into the sea.
- **What is happening:** the camera has been turned, tilted up and zoomed out to show
  the river winding past paths and bridges into the open sea; the player is the small
  figure on the near bank.
- **UI visible:** minimap, orbs, inventory, quest tracker, chat.
- **Caption:** *A 1400 x 1040-tile continent with 43 towns and cities. Drag with the
  middle mouse button to turn the camera, and zoom smoothly with the wheel.*

## Cover and banner

- **cover-630x500.png:** the Millbrook crowd from screenshot 1, darkened toward the
  bottom, with "Driftmoor" in a gold serif and the tagline "An old-school fantasy MMO
  you play alone".
- **banner-1920x1080.png:** "Driftmoor" and the same tagline over a blurred river
  landscape, with three framed shots underneath: the town, the goblin fight and
  fishing. It has no other text.

## Video: driftmoor-trailer.mp4 (53.6 s)

1280 x 720 at 30 fps. The 1020 x 671 game frame is scaled to 1094 x 720 and centred on a
dark walnut background. Each clip crossfades into the next (0.6 s), and its caption
fades in at the bottom. Silent.

| Time | Clip | Caption | What happens |
| --- | --- | --- | --- |
| 0:00-0:04 | Title card | "Driftmoor" / "A whole old-school fantasy MMO world you play alone" / "23 skills · 24 bots who live in the world · 600 ms ticks" | Fades in from black over a blurred game shot |
| 0:03-0:10 | Town | Millbrook: a town full of bots who play too | The crowd in Millbrook Courtyard, bots chatting overhead; the player walks across while the camera orbits and pulls back |
| 0:10-0:17 | Explore | Explore: middle-drag to turn the camera, smooth zoom | The player walks down the river past Yarrowfort; the camera swings round, tilts up and zooms smoothly out to the sea |
| 0:16-0:22 | Woodcutting | Skilling: 23 skills, all the way to 99 | Chopping a willow in Fenwick beside a woodcutter bot; "+68 Woodcutting XP" drops |
| 0:22-0:27 | Fishing | Fishing, mining, cooking... every action animated | Net fishing in Millbrook Marsh; "+10 Fishing XP" drops |
| 0:26-0:33 | Combat | Combat: hitsplats, health bars, combat styles | Side-on melee against goblins: swings, red and blue hitsplats, health bars, a goblin dies and the player moves on to the next |
| 0:32-0:38 | Quest journal | Quest journal: every step tracked | The Quests tab, then The Harvest Feast's journal, then Wool for the Weaver's (4/10 wool) |
| 0:38-0:43 | World map | A 1400 x 1040-tile continent | The world map, panning and zooming in toward Millbrook |
| 0:42-0:49 | Boss | Boss fights: Vyrnax the dragon | Flame Bolts at the dragon Vyrnax in its lair: cast animation, projectile, hitsplats, health bar, "+Magic XP" drops |
| 0:49-0:54 | End card | "Driftmoor" / "Free on itch.io — play in your browser" / "Tell me what to add!" / "Also for Windows, macOS and Linux" | Fades to black |

## Loop: driftmoor-loop.webm and driftmoor-loop.gif (6 s)

The goblin fight from the trailer, side-on: swings, hitsplats, health bar and XP drops,
with no captions. Both loop forever (the GIF has loop count 0).

## Recommended itch upload settings (HTML5 build)

- Upload `dist/driftmoor-web.zip` (from `web/build_web.sh`) and tick **This file will
  be played in the browser**.
- **Embed options:** "Embed in page" with **viewport 1020 x 671** (the game's fixed
  frame).
- **Fullscreen button:** on.
- **Click to launch in fullscreen:** off.
- **Mobile friendly:** off (mouse and keyboard only).
- **Automatically start on page load:** off is fine; the game shows "building the
  world..." while it starts.
- Screenshots: upload `01`-`05` in order. Cover: `cover-630x500.png`. Trailer: itch
  takes a YouTube or Vimeo link, so upload `driftmoor-trailer.mp4` there first.
  The banner can be the page header image (Edit theme → Banner).

## How the media were made

1. `cargo build --release`, then `Xvfb :97 -screen 0 1280x1024x24`.
2. Screenshots: `DRIFTMOOR_DEMO=<scene> DRIFTMOOR_DEMO_SHOTS=<times>` at 0.25 s steps,
   picking the best frame: town at 1.5 s, combat (`DRIFTMOOR_DEMO_ZOOM=0.62`) at 4.75 s,
   fish (`ZOOM=0.75`) at 2.25 s, quest at 2 s, explore at 7 s. Then
   `convert -filter point -resize 200%`.
3. Video clips: each scene recorded with `ffmpeg -f x11grab` from `DEMO-START`
   (lossless), then joined with `xfade` and captioned with `drawtext` (Inter Bold).
   Title and end cards were made with ImageMagick (DejaVu Serif Bold and Inter
   SemiBold).
