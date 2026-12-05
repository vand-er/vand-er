//! The side panel: its tab rows, and one file per tab.

mod combat;
mod equipment;
mod friends;
mod inventory;
mod leaderboard;
mod logout;
mod loot;
mod magic;
mod music;
mod prayer;
mod quests;
mod settings;
mod skills;
mod xp_tracker;

use super::*;

const TOP_TABS: [(SidebarTab, TabIcon, &str); 7] = [
    (SidebarTab::Combat, TabIcon::Combat, "Combat Options"),
    (SidebarTab::Skills, TabIcon::Skills, "Skills"),
    (SidebarTab::Quests, TabIcon::Quests, "Quest List"),
    (SidebarTab::Inventory, TabIcon::Inventory, "Inventory"),
    (SidebarTab::Equipment, TabIcon::Equipment, "Worn Equipment"),
    (SidebarTab::Prayer, TabIcon::Prayer, "Prayer"),
    (SidebarTab::Magic, TabIcon::Magic, "Magic"),
];
/// Seven slots under the side panel.
const BOTTOM_TABS: [Option<(SidebarTab, TabIcon, &str)>; 7] = [
    Some((
        SidebarTab::Leaderboard,
        TabIcon::Leaderboard,
        "Leaderboard (H)",
    )),
    Some((SidebarTab::Friends, TabIcon::Friends, "Friends")),
    Some((SidebarTab::Loot, TabIcon::Loot, "Loot Tracker")),
    Some((SidebarTab::Logout, TabIcon::Logout, "Logout")),
    Some((SidebarTab::Settings, TabIcon::Settings, "Settings")),
    Some((SidebarTab::XpTracker, TabIcon::XpTracker, "XP Tracker")),
    Some((SidebarTab::Music, TabIcon::Music, "Music")),
];

/// The top-left of the open tab's contents.
fn panel_origin() -> (f32, f32) {
    let l = frame::layout();
    (l.panel_inner_x(), l.panel_y() + 6.0)
}

/// The two rows of side panel tabs; clicking one opens it.
pub(super) fn draw_tabs(ui: &mut UiState, input: &Input, action: &mut Option<Command>) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let draw_tab_row = |ui: &mut UiState,
                        tabs: &[Option<(SidebarTab, TabIcon, &str)>],
                        y: f32,
                        action: &mut Option<Command>| {
        let w = SIDE_W / tabs.len() as f32;
        for (i, slot) in tabs.iter().enumerate() {
            let r = Rect::new(frame::layout().side_x() + i as f32 * w, y, w, TAB_H);
            let Some((tab, icon, name)) = slot else {
                frame::button(r.x, r.y, r.w - 1.0, r.h, false, false);
                continue;
            };
            let hover = r.contains(mouse);
            frame::button(r.x, r.y, r.w - 1.0, r.h, ui.active_tab == *tab, hover);
            draw_tab_icon(*icon, r.x + r.w / 2.0, r.y + r.h / 2.0);
            if hover {
                ui.hover_text = name.to_string();
                if left_clicked {
                    if *tab == SidebarTab::Leaderboard {
                        *action = Some(Command::ToggleLeaderboard);
                    }
                    ui.active_tab = *tab;
                }
            }
        }
    };
    let top: Vec<_> = TOP_TABS.iter().map(|t| Some(*t)).collect();
    let l = frame::layout();
    draw_tab_row(ui, &top, l.top_tabs_y(), action);
    draw_tab_row(ui, &BOTTOM_TABS, l.bottom_tabs_y(), action);
}

/// The open tab's contents.
pub(super) fn draw_panel(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    running: &mut bool,
) {
    // Leaving the prayer book ends choosing quick-prayers.
    if ui.active_tab != SidebarTab::Prayer {
        ui.quick_prayer_setup = false;
    }
    if ui.active_tab != SidebarTab::Equipment {
        ui.equipment_stats = false;
    }
    if ui.active_tab != SidebarTab::Settings || ui.settings_page != 3 {
        ui.rebinding = None;
    }
    match ui.active_tab {
        SidebarTab::Inventory => inventory::draw(ui, v, input, action),
        SidebarTab::Skills => skills::draw(ui, v, input),
        SidebarTab::Quests => quests::draw(ui, v, input),
        SidebarTab::Equipment => equipment::draw(ui, v, input, action),
        SidebarTab::Combat => combat::draw(ui, v, input, action),
        SidebarTab::Prayer => prayer::draw(ui, v, input, action),
        SidebarTab::Magic => magic::draw(ui, v, input, action),
        SidebarTab::Leaderboard => leaderboard::draw(ui, v),
        SidebarTab::Music => music::draw(ui, v, input, action),
        SidebarTab::Settings => settings::draw(ui, v, input, action, running),
        SidebarTab::Friends => friends::draw(ui, v, input, action),
        SidebarTab::Logout => logout::draw(ui, input, action),
        SidebarTab::Loot => loot::draw(ui, v, input, action),
        SidebarTab::XpTracker => xp_tracker::draw(ui, v, input, action),
    }
}
