# itch.io page and marketing

State of the live itch page, the marketing copy and media, and the user's preferences, so you
can continue without re-asking. Source files live in `driftmoor/itch/`:

| File | What it holds |
| --- | --- |
| `itch/DESCRIPTION.md` | Long feature copy + **fact sheet with code sources** (the numbers of record) |
| `itch/ITCH_PAGE.md` | Short page descriptions in the user's voice (osrs / self-aware / plain / ultra-short / longer), taglines, research notes |
| `itch/PROMOTION.md` | Subreddit + Discord tables, posts (a) general, (b) browser, (c) Rust tech, Discord messages, reply templates, posting tips |
| `itch/MEDIA.md` | Every file in `itch/media/`, captions, trailer shot list, banner render commands |
| `docs/demo-mode-and-media.md` | How to re-render media with `DRIFTMOOR_DEMO` |

Verified against the live page on 2026-12-04 (page last updated 04 Dec 2026 17:53 UTC).

## Live page

- URL: https://weedpeninmypocket.itch.io/driftmoor (itch account `weedpeninmypocket`). Title "Driftmoor".
- Published 03 Dec 2026 00:49 UTC. Status **Released**. Free. Genre **Role Playing**. Kind: HTML.
- Platforms: **HTML5 only** (no desktop downloads uploaded).
- Embed: viewport **1020 x 671** (the game's fixed frame), fullscreen button **on**.
- Short description (user's own): `the legally distinct simulated multiplayer 2007 OSRS clone`
- Tags (10): Indie, Low-poly, Medieval, MMORPG, Open World, **osrs**, Point & Click,
  Procedural Generation, Retro, Singleplayer.
- AI disclosure: AI Assisted; Code, Graphics, Sounds, Text.
- Comments: on (this is where players leave suggestions).
- Trailer: YouTube embed `https://www.youtube.com/embed/kl6Z8KNPKt8` (upload of `itch/media/driftmoor-trailer.mp4`, 79 s).
- Theme (user picked these, not the agent's earlier brown/gold suggestion):
  bg `#6b591d` (olive), panel/bg2 `#4a4329`, text `#fffc53` (osrs-chat yellow), links `#2ce8f4` (cyan),
  font `04b_03` (pixel font). Game frame bg on the page renders `#5c553b`.
- Cover: `itch/media/cover-630x500.png` (= `cover-b`, Blightlands PK pile-on with the game's own "driftmoor" area banner). md5-verified.
- Screenshots (5, md5-verified, in page order): `05-world-map`, `04-quest-journal`, `01-town`,
  `08-blightlands-pk`, `06-ember-pits`. Not used: 02, 03, 07 (07 has an unfinished-looking white floor), 09.
- Theme image slots:
  - **Banner**: `itch/media/itch-banner-lineup-legally-distinct@2x.png` (2040 x 608, md5-verified). Millbrook bot lineup, "driftmoor" + cyan "legally distinct single player osrs".
  - **Background**: left **empty** on purpose (an image behind the page hurts readability).
  - **Embed BG**: `itch/media/itch-embed-bg-1020x671.png` (darkened town) was made for it; whether it is uploaded is **not verifiable** from the page HTML.
- Game build live: `driftmoor.wasm` matches **build-25/26** (before the camera fix). See to-dos.

## Description that is live

The user pasted the **"osrs version"** from `ITCH_PAGE.md` and edited it. Differences from the file:

- Hook: `basically a single player old school runescape that i made in rust because i was bored. it's just you and a bunch of bots who act like they're real players`
  (file: "...that i made from scratch lol. it's just you and 24 bots who think they're real players"; an earlier live version said "24 bots who act like").
- Dropped "just hit play" from line 2 and dropped the bold "**if you play osrs you already know how to play this**" heading.
- No bold anywhere (section labels "controls" / "saves:" are plain; the agent suggested bolding them, not done).
- Kept: the five "X but it's Y" bullets (fight caves/ember pits, barrows/crypts, god wars/warlord's keep,
  wildy/blightlands, castle wars/banner clash), GE/clues/slayer/whip/dds bullet, "23 skills to 99, 43 towns,
  30+ dungeons, 25+ bosses and a dragon", controls, saves every 15 s, "tell me what to add!!", italic Jagex disclaimer.

If you rewrite page copy, start from the live text (fetch the page), not the file, and keep the user's edits.

## The user's voice and preferences

- **Voice**: casual, lowercase, first person, a little self-deprecating ("lol", "like god intended",
  "it's the law", "no i won't nerf it", "not my account btw, i'm not that good"). Short sentences, no hype words.
- **Short**: they asked for "way shorter" copy. Main description target ~80-150 words of prose plus a tiny controls block.
- **Self-aware about the inspiration**: "its giving selfaware... mention things that are in our game that are in osrs like big things like endgame stuff", then "directly reference what we are cloning".
  => Marketing may **name OSRS directly** ("X but it's Y") **with the Jagex disclaimer**. This supersedes
  `PROMOTION.md`'s older "never name the real game" line (its posts still use neutral wording; keep that
  only for subs where naming another game breaks rules, e.g. r/2007scape).
- **In-game content stays original**: no OSRS names, assets or text inside the game. Original names
  (Ember Pits, Magmaw, Crypts, Warlord Grukk, Blightlands, Banner Clash, Trading Post, Vyrnax...).
- **Call to action**: always invite comments on what to add; the user is "down to add anything into the game".
  Use "comment what you want, a skill, a boss, a raid, whatever" style lines.
- **Trademark caution** (told to the user, they kept it anyway): "clone" + "OSRS" in the short description and
  the osrs tag are what would draw Jagex's attention. If a takedown ever comes, remove "clone" and the tag, keep the game.
- **Hates AI-feeling copy and media.** Feedback on round 1: trailer "too pro", cover "feels very ai", camera
  movement "weird" (wanted improvised), "screenshots dont feel ai but everything else feels pretty ai".
  They supplied an ai-slop guide (upload `ai-slop.md`, written for a different project's UI). Its gist:
  AI output converges on safe defaults with no identity. Its traits: card soup, borders everywhere, side-stripe
  accents, no hierarchy, timid type scale, uniform spacing, default purple/gradient colour, template chrome
  (eyebrow labels, "A · B · C" meta, arrows), icon tiles/emoji, pill overload, centred everything, generic copy
  ("Elevate your workflow", invented numbers), no states, decorative motion/glow, no identity. Fixes: colours and
  type taken from the subject's own world, one bold thing per screen, real voice, no unsourced numbers.
  Applied to Driftmoor:
  - All media is real game frames, nearest-neighbour 2x, text drawn by the game in its own font (ProggyClean) and
    its own colours (overhead yellow, cyan, chat). No gradients, serif titles, glows, centred slogans or paint-over.
  - Trailer: hard cuts, one short fade into the end card, captions as overhead text + "dev:" chat lines,
    improvised seeded camera (overshoot, pauses, wheel-notch zoom, visible cursor), game audio.
  - Copy: lowercase dev voice, specific features, only numbers from the fact sheet.
- Likes showing **endgame** and the **whole world map**; disliked the old "explore" screenshot.
- Banner: disliked the subtitle "it's just you and 24 bots lol" but liked the lineup image; picked
  "legally distinct single player osrs" from four re-renders.

## Fact sheet (keep every surface consistent)

Numbers of record, from `DESCRIPTION.md` "Fact sources" (each row names the code it was counted from):

| Fact | Value | Counted from |
| --- | --- | --- |
| Skills | 23, to 99 | `Skill::ALL: [Skill; 23]` in `src/types.rs` |
| Bots | 24 (9 roles) | `spawn_mmo_population` / `enum BotRole` in `src/bots.rs` |
| Towns/cities | 43 (35 Town + 8 City labels) | headless inspector over whole map (`src/tools/inspect.rs`, `cargo test inspect_rect -- --ignored`) |
| Dungeons | 30+ (30 Dungeon labels) | same inspector run |
| Shops / bank booths | 100+ (109) / 130 | same inspector run |
| Bosses | 25+ | 18 `boss(...)` in `src/creatures.rs` + Vyrnax, Magmaw, Grukk, 6 Crypt Lords |
| Creature kinds | 92 | `creatures!` table in `src/creatures.rs` |
| Transport networks | 12 | `src/worldgen/transport.rs` |
| Prayers | 9 | `enum Prayer` |
| Quests | 7 (18 QP) | `QuestId::ALL` in `src/quests.rs` |
| Spells | 12 (Home + 4 combat + 7 teleports) | `src/ui/tabs/magic.rs`, `driftmoor-core/src/spells.rs` |
| Animated actions | 38 | `enum Act` in `src/anim.rs` (39 incl. `None`) |
| Map / tick | 1400 x 1040 surface (1400 x 1400 total), 600 ms | `src/types.rs` |
| Autosave | 60 s desktop, **15 s in browser** | `src/main.rs` |

Endgame content named in copy: Ember Pits (5 waves -> Magmaw), the Crypts (six brothers -> chest),
Warlord's Keep (10 killcount -> Warlord Grukk), Blightlands PvP (levels 1-56, ditch, obelisks, levers, PK bots),
Banner Clash (3-min capture the flag, Azure vs Crimson, tickets), Trading Post, clue scrolls, Slayer,
Voidlash whip and Venomfang/Twin Fang dagger specs, Vyrnax the dragon.

**If the game changes, recount from code before reusing a number**, using the sources above, and update
`DESCRIPTION.md`, `ITCH_PAGE.md`, `PROMOTION.md` and the live page together. The `DESCRIPTION.md` row
flagging middle-drag/smooth zoom/journal as "not yet in this branch" is stale: those features have since shipped.

## Promotion

Post texts are in `PROMOTION.md`. Always attach `itch/media/driftmoor-loop.gif` (5 s Blightlands PK) or the trailer.

- **Post first**: r/playmygame, r/WebGames (browser-only, check title format), r/itchio,
  r/IndieGaming, r/indiegames (flair + GIF), r/IndieDev, r/SoloDevelopment (add the solo-dev story),
  r/rust_gamedev (post (c), tech angle).
- **Rules / mods first**: r/MMORPG (strict on self-promo), r/gamedev (only weekly feedback /
  Screenshot Saturday threads), r/rust (only a "what i learned" write-up), r/2007scape and other old-school MMO subs
  (most ban other games: message mods).
- **Outside Reddit** (the later "places to drop the itch link" list): itch.io forums Release Announcements board +
  an itch devlog; Newgrounds (upload the same web zip); Game Jolt; IndieDB; X / Bluesky with
  #indiedev #gamedev #screenshotsaturday; TikTok / YouTube Shorts (15-30 s vertical trailer cut, caption like
  "i made single player osrs where everyone else is a bot"); Hacker News "Show HN" (Rust + wasm angle).
- **Discord** (#showcase / #self-promo only, never general chat or DMs, use official invites): Game Dev League,
  the Rust gamedev community server, macroquad's Discord (linked from macroquad.rs), subreddits' Discords.
  Bevy Discord only if it has a non-Bevy showcase channel.
- **Tips**: 2-3 places a day spread over a week or two, not all at once; weekday mornings US Eastern
  (~8-11am, Tue-Thu); reply to every comment in the first hour or two; ~10% self-promo rule on Reddit;
  track suggestions and post "you asked, i added it" follow-ups.
- `[ITCH LINK]` = the live URL above. `[DISCORD LINK]`: the user has not given one (unknown if a server exists).

## Open to-dos

1. **Re-upload the web build.** Live wasm = build-25/26, which lacks the camera fix (commit `5af2c05`:
   inverted middle-drag, no stuck drags). Fix is in build-27+; latest is **build-29**
   (`https://github.com/vand-er/vand-er/releases/download/build-29/driftmoor-web.zip`). On itch: delete the old zip,
   upload the new one, tick "This file will be played in the browser". Browser saves are not affected.
   The user must do this; check by comparing the live `driftmoor.wasm` md5 with the release zip's.
2. **Banner subtitle**: resolved (user uploaded the "legally distinct" variant). The other three
   (`itch-banner-lineup-{every-player-bot,nobody-real,r-u-a-bot}@2x.png`) and `itch-banner@2x.png` (pkers, the
   earlier pick) are unused alternates. Re-render command: `MEDIA.md` banner section with `DRIFTMOOR_DEMO=lineup`,
   `CROP=112,304`, `TITLE_LIFT=24`.
3. **Optional**: upload `Driftmoor-windows.zip`, `Driftmoor-macos.zip`, `Driftmoor-linux.tar.gz` as downloads
   (untick "played in browser", set platform) to appear in desktop listings.
4. **Optional page polish** the user hasn't done: bold section labels; put `driftmoor-loop.gif` under the first paragraph.
5. Add a devlog / "you asked, i added it" post when suggestions land.
