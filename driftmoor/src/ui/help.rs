//! Help for new players: the getting-started guide, the controls panel (F1), the
//! banner shown when entering an area, the active-quest tracker, and examine texts.

use crate::combat::NpcKind;
use crate::items::Inventory;
use crate::quests::{QuestId, QuestLog, QuestStatus};
use crate::render::text::{centred_shadow, measure, shadow_text, text as plain_text};
use crate::types::{ItemId, Skill};
use crate::ui::frame::{self, BRASS, HIGHLIGHT, INK};
use crate::world::ObjectKind;
use macroquad::prelude::*;

/// Seconds the area name stays on screen after entering an area.
const BANNER_SECS: f32 = 3.0;

#[derive(Default)]
pub struct HelpState {
    /// The guide page being shown (None when closed).
    pub guide_page: Option<usize>,
    /// Set once the player has finished or skipped the guide; saved with the profile.
    pub guide_seen: bool,
    /// The controls panel (F1).
    pub controls_open: bool,
    /// The area the player was last in, and the banner for the current one.
    last_region: Option<String>,
    banner: Option<(String, f32)>,
}

struct GuidePage {
    title: &'static str,
    lines: &'static [&'static str],
}

const GUIDE: &[GuidePage] = &[
    GuidePage {
        title: "Welcome to Driftmoor",
        lines: &[
            "You are a brand-new adventurer in the town of Millbrook.",
            "Every skill starts at level 1 (Hitpoints at 10). Train skills",
            "to wield better gear, reach new areas and finish quests.",
            "This guide is a few short pages. Press F1 at any time for help.",
        ],
    },
    GuidePage {
        title: "Moving around",
        lines: &[
            "Left-click the ground to walk there. The run orb by the minimap",
            "(or R) switches between running and walking.",
            "Arrow keys or a middle-mouse drag turn the camera, the mouse wheel",
            "(or +/-) zooms, and clicking the compass faces north again.",
        ],
    },
    GuidePage {
        title: "What can I click?",
        lines: &[
            "Hover over anything: the text at the top-left of the view says",
            "what a left-click will do, e.g. \"Chop down Tree\" or \"Talk-to Cook\".",
            "Right-click for every option, including Examine. Yellow names are",
            "people and monsters, blue names are objects, orange are items.",
        ],
    },
    GuidePage {
        title: "Skilling",
        lines: &[
            "Your pack has an axe, a pickaxe, a fishing net and a tinderbox.",
            "Chop trees, mine copper and tin rocks, net shrimps at the shore,",
            "then click logs (with the tinderbox in your pack) to light a fire.",
            "Hover a skill in the Skills tab to see how much XP is left to level.",
        ],
    },
    GuidePage {
        title: "Fighting",
        lines: &[
            "Click a monster to attack it. Chickens, cows and goblins east of",
            "Millbrook are good first targets. Pick a style in the Combat tab.",
            "Click food in your inventory to eat it when your Hitpoints get low.",
            "Equip the shortbow and arrows (click them) to fight from range.",
        ],
    },
    GuidePage {
        title: "Banks, shops and quests",
        lines: &[
            "Talk to a banker or use a bank booth to store items safely.",
            "Shopkeepers buy and sell; the Trading Post trades with other players.",
            "Click a quest in the Quests tab to open its journal: every step,",
            "with your next one highlighted. Active quests also show it top-right.",
        ],
    },
    GuidePage {
        title: "Getting around",
        lines: &[
            "The globe by the minimap (or W) opens the world map (F: all of it).",
            "Boats, carts and other transport stops carry you between towns",
            "for a few coins: click one and choose where to go.",
            "The game saves itself every minute and when you log out. Good luck!",
        ],
    },
];

/// Everything F1 lists.
const CONTROLS: &[(&str, &str)] = &[
    ("Left-click", "Walk / do the action shown top-left"),
    ("Right-click", "All options (Examine, Drop, Trade...)"),
    ("Arrows, mid-drag", "Turn and tilt the camera"),
    ("Mouse wheel", "Zoom in and out (over the 3D view)"),
    ("+/-, PgUp/PgDn", "Zoom with the keyboard"),
    ("Settings > Keys", "See and change every hotkey"),
    ("R or F2", "Toggle run"),
    ("Shift-click item", "Drop it"),
    ("W or F3", "World map"),
    ("F or F4 (map)", "Whole map at once / zoom back"),
    ("H or F7", "Leaderboard"),
    ("M or F6", "Mute / unmute music"),
    ("Enter", "Type in chat / send message"),
    ("Esc", "Close windows and menus"),
    ("F5 / F9 / F8", "Save / load / screenshot"),
    ("F1", "This help panel"),
];

/// A labelled button; true when clicked.
fn button(label: &str, r: Rect, mouse: Vec2, clicked: bool) -> bool {
    let hover = r.contains(mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover);
    centred_shadow(
        label,
        r.x + r.w / 2.0,
        r.y + r.h / 2.0 + 5.0,
        16.0,
        if hover { HIGHLIGHT } else { INK },
    );
    hover && clicked
}

fn guide_rect() -> Rect {
    let free = frame::layout().free;
    let (w, h) = (540.0, 176.0);
    Rect::new(
        free.x + (free.w - w) / 2.0,
        free.y + free.h - h - 12.0,
        w,
        h,
    )
}

fn controls_rect() -> Rect {
    let free = frame::layout().free;
    let (w, h) = (440.0, 424.0);
    Rect::new(
        free.x + (free.w - w) / 2.0,
        free.y + (free.h - h) / 2.0,
        w,
        h,
    )
}

impl HelpState {
    /// True when the mouse is over a help window, so clicks don't reach the world.
    pub fn blocks_mouse(&self, mouse: Vec2) -> bool {
        self.controls_open || (self.guide_page.is_some() && guide_rect().contains(mouse))
    }

    pub fn toggle_controls(&mut self) {
        self.controls_open = !self.controls_open;
    }

    /// Closes whatever help window is open; true if one was.
    pub fn close_top(&mut self) -> bool {
        if self.controls_open {
            self.controls_open = false;
            true
        } else if self.guide_page.is_some() {
            self.finish_guide();
            true
        } else {
            false
        }
    }

    fn finish_guide(&mut self) {
        self.guide_page = None;
        self.guide_seen = true;
    }

    /// Shows `text` in the area banner (as if entering an area of that name).
    pub fn announce(&mut self, text: &str) {
        self.banner = Some((text.to_string(), BANNER_SECS));
    }

    /// Notes the area the player is in; a new one gets a banner.
    pub fn update_region(&mut self, region: &str) {
        if self.last_region.as_deref() != Some(region) {
            self.last_region = Some(region.to_string());
            self.banner = Some((region.to_string(), BANNER_SECS));
        }
    }

    /// Draws the area banner, quest tracker, guide and controls panel. Call after the
    /// HUD so they sit on top.
    pub fn draw(&mut self, quests: &QuestLog, inv: &Inventory, view_covered: bool) {
        let free = frame::layout().free;
        let mouse = Vec2::from(mouse_position());
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let dt = get_frame_time();

        if !view_covered {
            // The quest tracker sits top-right; the banner goes below it if they'd meet.
            let tracker_bottom = draw_quest_tracker(quests, inv);
            if let Some((name, t)) = &mut self.banner {
                let name: &str = name;
                *t -= dt;
                let alpha = (*t / 0.6).min(1.0).max(0.0);
                let size = 30.0;
                let w = measure(name, size);
                let cx = free.x + free.w / 2.0;
                let y = if cx + w / 2.0 > free.x + free.w - 262.0 {
                    (free.y + 70.0).max(tracker_bottom + 36.0)
                } else {
                    free.y + 70.0
                };
                draw_rectangle(
                    cx - w / 2.0 - 16.0,
                    y - 30.0,
                    w + 32.0,
                    44.0,
                    Color::new(0.0, 0.0, 0.0, 0.35 * alpha),
                );
                plain_text(
                    name,
                    cx - w / 2.0 + 2.0,
                    y + 2.0,
                    size,
                    Color::new(0.0, 0.0, 0.0, 0.8 * alpha),
                );
                plain_text(
                    name,
                    cx - w / 2.0,
                    y,
                    size,
                    Color::new(1.0, 0.86, 0.45, alpha),
                );
                draw_line(
                    cx - w / 2.0,
                    y + 8.0,
                    cx + w / 2.0,
                    y + 8.0,
                    1.0,
                    Color::new(BRASS.r, BRASS.g, BRASS.b, alpha),
                );
                if *t <= 0.0 {
                    self.banner = None;
                }
            }
        }

        if let Some(page) = self.guide_page {
            let r = guide_rect();
            frame::wood(r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0);
            frame::brass_border(r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0);
            draw_rectangle(
                r.x + 4.0,
                r.y + 4.0,
                r.w - 8.0,
                r.h - 8.0,
                Color::new(0.87, 0.80, 0.62, 1.0),
            );
            let p = &GUIDE[page.min(GUIDE.len() - 1)];
            let ink = Color::new(0.18, 0.11, 0.05, 1.0);
            plain_text(
                p.title,
                r.x + 14.0,
                r.y + 26.0,
                22.0,
                Color::new(0.45, 0.12, 0.05, 1.0),
            );
            let step = format!("{} / {}", page + 1, GUIDE.len());
            let sw = measure(&step, 15.0);
            plain_text(&step, r.x + r.w - sw - 14.0, r.y + 24.0, 15.0, ink);
            let body = wrap(&p.lines.join(" "), 16.0, r.w - 28.0);
            for (i, line) in body.iter().enumerate() {
                plain_text(line, r.x + 14.0, r.y + 50.0 + i as f32 * 18.0, 16.0, ink);
            }
            let by = r.y + r.h - 32.0;
            let last = page + 1 >= GUIDE.len();
            if button(
                if last { "Done" } else { "Next" },
                Rect::new(r.x + r.w - 96.0, by, 84.0, 24.0),
                mouse,
                clicked,
            ) {
                if last {
                    self.finish_guide();
                } else {
                    self.guide_page = Some(page + 1);
                }
            } else if page > 0
                && button(
                    "Back",
                    Rect::new(r.x + r.w - 186.0, by, 84.0, 24.0),
                    mouse,
                    clicked,
                )
            {
                self.guide_page = Some(page - 1);
            } else if !last
                && button(
                    "Skip guide",
                    Rect::new(r.x + 12.0, by, 100.0, 24.0),
                    mouse,
                    clicked,
                )
            {
                self.finish_guide();
            }
        }

        if self.controls_open {
            let r = controls_rect();
            draw_rectangle(
                free.x,
                free.y,
                free.w,
                free.h,
                Color::new(0.0, 0.0, 0.0, 0.35),
            );
            frame::wood(r.x - 6.0, r.y - 6.0, r.w + 12.0, r.h + 12.0);
            frame::brass_border(r.x - 6.0, r.y - 6.0, r.w + 12.0, r.h + 12.0);
            frame::slate(r.x, r.y + 28.0, r.w, r.h - 28.0);
            shadow_text("Help - Controls", r.x + 8.0, r.y + 20.0, 20.0, HIGHLIGHT);
            for (i, (key, what)) in CONTROLS.iter().enumerate() {
                let y = r.y + 52.0 + i as f32 * 22.0;
                shadow_text(key, r.x + 14.0, y, 17.0, HIGHLIGHT);
                shadow_text(what, r.x + 150.0, y, 17.0, INK);
            }
            let by = r.y + r.h - 34.0;
            if button(
                "Getting started guide",
                Rect::new(r.x + 14.0, by, 190.0, 26.0),
                mouse,
                clicked,
            ) {
                self.controls_open = false;
                self.guide_page = Some(0);
            } else if button(
                "Close",
                Rect::new(r.x + r.w - 100.0, by, 86.0, 26.0),
                mouse,
                clicked,
            ) {
                self.controls_open = false;
            }
        }
    }
}

/// The in-progress quests and what to do next, at the top-right of the game view.
/// Returns the bottom edge of the box (the view's top when there is nothing to show).
fn draw_quest_tracker(quests: &QuestLog, inv: &Inventory) -> f32 {
    let free = frame::layout().free;
    let active: Vec<(QuestId, String)> = QuestId::ALL
        .iter()
        .filter(|&&q| quests.status(q) == QuestStatus::InProgress)
        .filter_map(|&q| next_step(quests, q, inv).map(|s| (q, s)))
        .take(3)
        .collect();
    if active.is_empty() {
        return free.y;
    }
    let w = 250.0;
    let x = free.x + free.w - w - 8.0;
    let mut y = free.y + 8.0;
    let wrapped: Vec<(QuestId, Vec<String>)> = active
        .into_iter()
        .map(|(q, s)| (q, wrap(&s, 14.0, w - 12.0)))
        .collect();
    let h = 8.0
        + wrapped
            .iter()
            .map(|(_, l)| 18.0 + l.len() as f32 * 15.0 + 4.0)
            .sum::<f32>();
    draw_rectangle(x, y, w, h, Color::new(0.06, 0.05, 0.04, 0.62));
    draw_rectangle_lines(x, y, w, h, 1.0, Color::new(BRASS.r, BRASS.g, BRASS.b, 0.7));
    y += 4.0;
    for (q, lines) in wrapped {
        shadow_text(
            q.name(),
            x + 6.0,
            y + 14.0,
            16.0,
            Color::new(1.0, 0.9, 0.3, 1.0),
        );
        y += 18.0;
        for l in lines {
            shadow_text(&l, x + 6.0, y + 12.0, 14.0, INK);
            y += 15.0;
        }
        y += 4.0;
    }
    free.y + 8.0 + h
}

/// Splits text into lines no wider than `max_w` at the given font size.
pub fn wrap(s: &str, size: f32, max_w: f32) -> Vec<String> {
    wrap_by(s, max_w, |t| measure(t, size))
}

/// Splits text into lines no wider than `max_w`, as measured by `width`.
pub fn wrap_by(s: &str, max_w: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let candidate = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", cur, word)
        };
        if !cur.is_empty() && width(&candidate) > max_w {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        } else {
            cur = candidate;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// What to do next on a quest that is in progress.
pub fn next_step(quests: &QuestLog, q: QuestId, inv: &Inventory) -> Option<String> {
    if quests.status(q) != QuestStatus::InProgress {
        return None;
    }
    Some(match q {
        QuestId::HarvestFeast => {
            let missing: Vec<&str> = [
                (ItemId::Egg, "an Egg"),
                (ItemId::BucketOfMilk, "a Bucket of milk"),
                (ItemId::PotOfFlour, "a Pot of flour"),
            ]
            .iter()
            .filter(|(id, _)| !inv.contains(*id))
            .map(|(_, n)| *n)
            .collect();
            if missing.is_empty() {
                "Bring the ingredients to Baker Hilda in Millbrook Castle's kitchen.".to_string()
            } else {
                format!("Find {}, then return to Baker Hilda.", join_and(&missing))
            }
        }
        QuestId::Wyrmbane => {
            "Slay Vyrnax in the north-east Volcanic Lair. Carry the Anti-dragon shield.".to_string()
        }
        QuestId::NightWatch => {
            if inv.contains(ItemId::Hammer) && inv.contains(ItemId::Stake) {
                "Defeat the Night Stalker in the woods south of Fenwick.".to_string()
            } else if inv.contains(ItemId::Stake) {
                "Get a hammer, then hunt the Night Stalker south of Fenwick.".to_string()
            } else {
                "Ask Watchman Corwin in Fenwick for another stake.".to_string()
            }
        }
        QuestId::WoolForTheWeaver => {
            let have = inv.count(ItemId::Wool);
            if have >= 10 {
                "Bring the 10 balls of wool to Weaver Ada.".to_string()
            } else {
                format!("Collect wool from the sheep by Ada's field ({}/10).", have)
            }
        }
        QuestId::StarCrossedLetters => {
            if inv.contains(ItemId::ReplyLetter) {
                "Take Elsie's reply back to Tomas in Ashford square.".to_string()
            } else if inv.contains(ItemId::LoveLetter) {
                "Deliver Tomas's letter to Elsie in Millbrook.".to_string()
            } else {
                "Ask Tomas in Ashford square for a new letter.".to_string()
            }
        }
        QuestId::TheSealedLetter => {
            if inv.contains(ItemId::ResearchNotes) {
                "Bring Mirela's notes to Lord Aldwin in Millbrook courtyard.".to_string()
            } else if inv.contains(ItemId::StrangeTalisman) {
                "Take the talisman to Sage Mirela in Ashford.".to_string()
            } else {
                "Ask Lord Aldwin in Millbrook courtyard for the talisman.".to_string()
            }
        }
        QuestId::GoblinTruce => {
            let have = inv.count(ItemId::GoblinMail);
            if have >= 3 {
                "Bring the goblin mail to Chief Grubfoot.".to_string()
            } else {
                format!(
                    "Goblins drop goblin mail: bring 3 to Chief Grubfoot ({}/3).",
                    have
                )
            }
        }
    })
}

/// Who the next step of a quest in progress is about (for the guidance markers), or
/// `None` while the step is to gather items.
pub fn quest_target(quests: &QuestLog, q: QuestId, inv: &Inventory) -> Option<NpcKind> {
    if quests.status(q) != QuestStatus::InProgress {
        return None;
    }
    let has = |id| inv.contains(id);
    match q {
        QuestId::HarvestFeast => quest_items(q)
            .iter()
            .all(|&(id, n)| inv.count(id) >= n)
            .then_some(NpcKind::Cook),
        QuestId::Wyrmbane => Some(NpcKind::Vyrnax),
        QuestId::NightWatch => match (has(ItemId::Hammer), has(ItemId::Stake)) {
            (true, true) => Some(NpcKind::NightStalker),
            (false, true) => None,
            _ => Some(NpcKind::Corwin),
        },
        QuestId::WoolForTheWeaver => Some(if inv.count(ItemId::Wool) >= 10 {
            NpcKind::Ada
        } else {
            NpcKind::Sheep
        }),
        QuestId::StarCrossedLetters => {
            Some(if has(ItemId::LoveLetter) && !has(ItemId::ReplyLetter) {
                NpcKind::Elsie
            } else {
                NpcKind::Tomas
            })
        }
        QuestId::TheSealedLetter => Some(
            if has(ItemId::StrangeTalisman) && !has(ItemId::ResearchNotes) {
                NpcKind::Mirela
            } else {
                NpcKind::Aldwin
            },
        ),
        QuestId::GoblinTruce => Some(if inv.count(ItemId::GoblinMail) >= 3 {
            NpcKind::Grubfoot
        } else {
            NpcKind::Goblin
        }),
    }
}

/// The items a quest asks you to bring, with how many (the journal's checklist).
pub fn quest_items(q: QuestId) -> &'static [(ItemId, u32)] {
    match q {
        QuestId::HarvestFeast => &[
            (ItemId::Egg, 1),
            (ItemId::BucketOfMilk, 1),
            (ItemId::PotOfFlour, 1),
        ],
        QuestId::Wyrmbane => &[(ItemId::AntiDragonShield, 1)],
        QuestId::NightWatch => &[(ItemId::Stake, 1), (ItemId::Hammer, 1)],
        QuestId::WoolForTheWeaver => &[(ItemId::Wool, 10)],
        QuestId::GoblinTruce => &[(ItemId::GoblinMail, 3)],
        _ => &[],
    }
}

fn join_and(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [a] => a.to_string(),
        [rest @ .., last] => format!("{} and {}", rest.join(", "), last),
    }
}

/// The skill level a resource needs, if any.
pub fn object_requirement(kind: ObjectKind) -> Option<(Skill, u32)> {
    match kind {
        ObjectKind::OakTree => Some((Skill::Woodcutting, 15)),
        ObjectKind::WillowTree => Some((Skill::Woodcutting, 30)),
        ObjectKind::IronRock => Some((Skill::Mining, 15)),
        ObjectKind::CoalRock => Some((Skill::Mining, 30)),
        _ => None,
    }
}

pub fn object_examine(kind: ObjectKind) -> String {
    let tool = match kind {
        ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree => {
            " You need an axe to chop it."
        }
        ObjectKind::CopperRock
        | ObjectKind::TinRock
        | ObjectKind::IronRock
        | ObjectKind::CoalRock => " You need a pickaxe to mine it.",
        ObjectKind::FishingSpotNet => " Fish here with a small fishing net.",
        ObjectKind::CookingRange | ObjectKind::Fire => " Use it to cook raw food.",
        ObjectKind::BankBooth => " Store your items here safely.",
        ObjectKind::Altar => " Pray here to restore your Prayer points.",
        ObjectKind::Furnace => " Smelt ore into bronze, iron or steel bars here.",
        ObjectKind::Anvil => " Smith bars into equipment here (bring a hammer).",
        ObjectKind::BuildingPlot => " Build furniture here with a hammer, planks and nails.",
        ObjectKind::MarketBooth => " Buy and sell with other players.",
        ObjectKind::Transport(_) => " Travel to another town for a fee.",
        ObjectKind::BoxTrap(_) => " Your box trap.",
        ObjectKind::Well => " A long drop to cold water. Fill a bucket here.",
        ObjectKind::Fountain(_) => " Clear water: fill buckets and vials here.",
        ObjectKind::MarketStall(_) => " A counter under a striped awning. Browse the wares.",
        ObjectKind::Signpost(_) => " Roads meet here. Read it to see where they go.",
        ObjectKind::ArenaProp(prop) => prop.examine(),
        ObjectKind::EssenceRock => {
            " A pale outcrop that never runs dry. You need a pickaxe to mine it."
        }
        ObjectKind::EssencePortal => " A shimmering way back to Magus Hollis.",
        _ => "",
    };
    let req = object_requirement(kind)
        .map(|(s, l)| format!(" Requires level {} {}.", l, s.name()))
        .unwrap_or_default();
    format!("{}.{}{}", kind.name(), tool, req)
}

pub fn npc_examine(kind: NpcKind) -> String {
    let s = kind.stats();
    if s.attackable {
        format!(
            "{} (combat level {}, {} hitpoints).{}",
            s.name,
            s.combat_level,
            s.max_hp,
            if s.aggressive {
                " Aggressive: it will attack you on sight."
            } else {
                ""
            }
        )
    } else {
        format!(
            "{}. Try talking to them - they may need help or have something to sell.",
            s.name
        )
    }
}

pub fn item_examine(id: ItemId) -> String {
    let d = id.def();
    let mut parts = vec![format!("{}.", d.name)];
    let use_text = match id {
        ItemId::BronzeAxe | ItemId::StarmetalAxe => "Used to chop down trees (carry or wield it).",
        ItemId::BronzePickaxe | ItemId::StarmetalPickaxe => {
            "Used to mine rocks (carry or wield it)."
        }
        ItemId::SmallFishingNet => "Used to catch shrimps at a fishing spot.",
        ItemId::Tinderbox => "Keep it in your pack, then click logs to light a fire.",
        ItemId::Hammer => "Used for smithing at an anvil.",
        ItemId::Spade => "Dig with it - handy for clue scrolls.",
        ItemId::Coins => "Spend them in shops, on transport and at the Trading Post.",
        ItemId::Bones | ItemId::BigBones | ItemId::DragonBones => "Click to bury for Prayer XP.",
        ItemId::Logs | ItemId::OakLogs | ItemId::WillowLogs => {
            "Click to light a fire (needs a tinderbox), or fletch with a knife."
        }
        ItemId::RawShrimps | ItemId::RawBeef => "Cook it on a fire or range before eating.",
        _ => "",
    };
    if !use_text.is_empty() {
        parts.push(use_text.to_string());
    }
    if d.heal_amount > 0 {
        parts.push(format!("Eat it to heal {} Hitpoints.", d.heal_amount));
    }
    if let Some(slot) = d.equip_slot {
        let req = d
            .req_skill
            .map(|(s, l)| format!(" (needs level {} {})", l, s.name()))
            .unwrap_or_default();
        parts.push(
            format!("Worn in the {:?} slot{}.", slot, req)
                .replace("Worn in the Weapon slot", "Wielded as a weapon"),
        );
    }
    if id != ItemId::Coins && d.value > 0 {
        parts.push(format!("Worth about {} coins.", d.value));
    }
    parts.join(" ")
}
