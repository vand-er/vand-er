//! Hovering and clicking in the 3D view: the left-click default and the right-click menu.

use crate::combat::Npc;
use crate::render::camera::{
    interp_tile_vec3, on_ground, screen_pick, screen_ray_to_ground, tile_ground,
};
use crate::sim::command::Command;
use crate::types::TilePos;
use crate::ui::{MenuOption, RightClickMenu, in_game_view};
use crate::{GameState, ui::frame, ui::help};
use driftmoor_core::settings::AttackPlacement;
use driftmoor_core::spells::CombatSpell;
use driftmoor_core::world::World;
use macroquad::prelude::*;

/// What the mouse is over in the 3D view.
struct Hover<'a> {
    /// None in tests: then only the tile under the mouse counts.
    cam: Option<&'a Camera3D>,
    tile: TilePos,
    mouse: Vec2,
    tick_alpha: f32,
    /// Shift held: the menu adds the marker options.
    shift: bool,
}

impl Hover<'_> {
    /// Is a figure moving from `prev` to `pos` under the mouse?
    /// A monster is picked on any tile of its footprint, or by its drawn body.
    fn picks_npc(&self, world: &World, n: &crate::combat::Npc) -> bool {
        n.footprint().contains(self.tile)
            || self.cam.is_some_and(|cam| {
                let size = n.kind.size() as f32;
                screen_pick(
                    cam,
                    crate::render::actors::npc_world(world, n, self.tick_alpha),
                    1.7 * size.max(1.0),
                    self.mouse,
                )
            })
    }

    fn picks(&self, world: &World, prev: TilePos, pos: TilePos) -> bool {
        pos == self.tile
            || self.cam.is_some_and(|cam| {
                screen_pick(
                    cam,
                    on_ground(world, interp_tile_vec3(prev, pos, self.tick_alpha)),
                    1.7,
                    self.mouse,
                )
            })
    }
}

impl MenuOption {
    /// Shows the target's combat level after its name.
    fn level(mut self, theirs: u32, mine: u32) -> Self {
        self.target_level = Some((theirs, mine));
        self
    }
}

/// Menu options are built from these four parts.
fn opt(
    label: impl Into<String>,
    target: impl Into<String>,
    color: Color,
    action: Command,
) -> MenuOption {
    MenuOption {
        label: label.into(),
        target_name: target.into(),
        target_color: color,
        target_level: None,
        action,
    }
}

/// Builds the options for whatever is under the mouse and acts on a click.
pub(crate) fn world_click(state: &mut GameState, cam: &Camera3D, tick_alpha: f32) {
    let (mx, my) = mouse_position();
    state.ui.hovered_bot = None;
    state.ui.hovered_tile = None;
    let window_open = state.ui.bank_open
        || state.ui.shop_open
        || state.ui.market_open
        || state.ui.slayer_rewards.is_some()
        || state.ui.leaderboard_open
        || state.ui.world_map.is_some()
        || state.ui.quest_journal.is_some()
        || state.ui.skill_guide.is_some()
        || state.active_trade.is_some();
    if !in_game_view(mx, my) || window_open || state.help.blocks_mouse(vec2(mx, my)) {
        return;
    }
    let Some(tile) = screen_ray_to_ground(cam, &state.world, mx, my) else {
        return;
    };
    state.ui.hovered_tile = Some(tile);
    let hover = Hover {
        cam: Some(cam),
        tile,
        mouse: vec2(mx, my),
        tick_alpha,
        shift: is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
    };
    let options = menu_options(state, &hover);
    // The bot under the mouse gets its name label.
    state.ui.hovered_bot = (state.bots.iter())
        .find(|b| !state.bot_hidden(b.id) && hover.picks(&state.world, b.prev_pos, b.pos))
        .map(|b| b.id);
    state.ui.hover_text = format!("{}{}", options[0].label, options[0].target_text());
    state.ui.hover_option = Some((options[0].clone(), options.len() - 1));
    if is_mouse_button_pressed(MouseButton::Left) && state.ui.context_menu.is_none() {
        let primary = options[0].action.clone();
        // A click anywhere uses up an armed spell or a "Use" pick, cast or not.
        state.ui.armed_spell = None;
        state.ui.selected_use = None;
        crate::ui::mark_click(&mut state.ui, vec2(mx, my), &primary);
        super::apply_click(state, primary);
    } else if is_mouse_button_pressed(MouseButton::Right) {
        // A list taller than the view keeps its first options.
        let mut options = options;
        let view = frame::view_rect();
        let fits = ((view.h - 24.0) / 22.0) as usize;
        options.truncate(fits.max(1));
        let menu_h = 24.0 + 22.0 * options.len() as f32;
        let menu_w = crate::ui::menu_width(&options);
        state.ui.world_menu_at = Some(vec2(mx, my));
        state.ui.context_menu = Some(RightClickMenu {
            x: mx.min(view.right() - menu_w - 2.0),
            y: my.min(view.bottom() - menu_h).max(view.y),
            options,
        });
    }
}

/// Every option for the hovered spot, the default first; examines go last, after "Walk here".
fn menu_options(state: &GameState, hover: &Hover) -> Vec<MenuOption> {
    if let Some(spell) = state.ui.armed_spell {
        return spell_options(state, hover, spell);
    }
    if let Some((slot, item)) = state.ui.selected_use {
        return use_options(state, hover, slot, item);
    }
    let mut options: Vec<MenuOption> = Vec::new();
    // Attacks moved below "Walk here" by the Attack options setting.
    let mut right_click: Vec<MenuOption> = Vec::new();
    let mut examines: Vec<MenuOption> = Vec::new();
    // One Take per item on the tile, the most valuable first, in its value colour.
    let mut piles: Vec<_> = (state.world.ground_items.iter())
        .filter(|g| g.pos == hover.tile)
        .collect();
    piles.sort_by_key(|g| std::cmp::Reverse(g.value()));
    let mut seen = Vec::new();
    let mut loot_marks = Vec::new();
    for g in piles {
        let id = g.stack.id;
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let amount: u64 = (state.world.ground_items.iter())
            .filter(|o| o.pos == hover.tile && o.stack.id == id)
            .map(|o| o.stack.amount as u64)
            .sum();
        let name = id.def().name;
        let target = if amount > 1 {
            format!("{name} ({})", driftmoor_core::text::commas(amount))
        } else {
            name.to_string()
        };
        let color = crate::render::objects::pile_color(g, &state.settings);
        let take = opt("Take ", target, color, Command::TakeGroundItem(g.id));
        // Hidden piles (the hide list, or cheaper than "Hide loot under") go below "Walk here".
        if state.settings.hides_pile(g) {
            right_click.push(take);
        } else {
            options.push(take);
        }
        let lit = state.settings.loot_highlight.contains(&id);
        let hidden = state.settings.loot_hidden.contains(&id);
        let label = if lit { "Unhighlight " } else { "Highlight " };
        loot_marks.push(opt(label, name, color, Command::ToggleLootHighlight(id)));
        let label = if hidden { "Unhide " } else { "Hide " };
        loot_marks.push(opt(label, name, color, Command::ToggleLootHidden(id)));
    }
    npc_options(state, hover, &mut options, &mut right_click, &mut examines);
    bot_options(state, hover, &mut options, &mut right_click);
    object_options(state, hover, &mut options, &mut examines);
    options.push(opt("Walk here", "", WHITE, Command::WalkHere(hover.tile)));
    options.extend(right_click);
    options.extend(examines);
    options.extend(loot_marks);
    apply_left_click(&state.settings, &mut options);
    if hover.shift {
        let swaps = left_click_options(&state.settings, &options);
        options.extend(marker_options(state, hover));
        options.extend(swaps);
    }
    options
}

/// The menu labels for a tile, as shown (for tests).
#[cfg(test)]
pub(crate) fn labels_at(
    state: &GameState,
    tile: crate::types::TilePos,
    shift: bool,
) -> Vec<String> {
    let hover = Hover {
        cam: None,
        tile,
        mouse: Vec2::ZERO,
        tick_alpha: 1.0,
        shift,
    };
    (menu_options(state, &hover).iter())
        .map(|o| format!("{}{}", o.label, o.target_name))
        .collect()
}

/// Verbs that can't be made the left-click (or are left-click already).
const NOT_SWAPPABLE: &[&str] = &[
    "Examine",
    "Walk here",
    "Take",
    "Highlight",
    "Unhighlight",
    "Hide",
    "Unhide",
];

/// Moves the option the player chose as the left-click on its target to the top.
pub(crate) fn apply_left_click(
    settings: &driftmoor_core::settings::Settings,
    options: &mut Vec<MenuOption>,
) {
    let chosen = options.iter().position(|o| {
        (settings.left_click_for(&o.target_name)).is_some_and(|want| o.label.trim() == want)
    });
    if let Some(i) = chosen {
        let o = options.remove(i);
        options.insert(0, o);
    }
}

/// Shift + right-click: make any other option the left-click on its target, or reset it.
pub(crate) fn left_click_options(
    settings: &driftmoor_core::settings::Settings,
    options: &[MenuOption],
) -> Vec<MenuOption> {
    let mut out: Vec<MenuOption> = Vec::new();
    let mut targets: Vec<&str> = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let verb = o.label.trim();
        if o.target_name.is_empty() || NOT_SWAPPABLE.contains(&verb) {
            continue;
        }
        if !targets.contains(&o.target_name.as_str()) {
            targets.push(&o.target_name);
        }
        let shown = format!("{verb} {}", o.target_name);
        if i == 0 || out.iter().any(|x| x.target_name == shown) {
            continue;
        }
        let set = Command::SetLeftClick(o.target_name.clone(), Some(verb.to_string()));
        out.push(opt("Left-click ", shown, o.target_color, set));
    }
    for t in targets {
        if settings.left_click_for(t).is_some() {
            let reset = Command::SetLeftClick(t.to_string(), None);
            out.push(opt("Reset left-click ", t, WHITE, reset));
        }
    }
    out
}

/// Shift + right-click: mark the tile, the object on it and the monsters under the mouse.
fn marker_options(state: &GameState, hover: &Hover) -> Vec<MenuOption> {
    let markers = &state.settings.markers;
    let mut options = Vec::new();
    let colour = crate::render::markers::NPC_COLOUR;
    for npc in state
        .npcs
        .iter()
        .filter(|n| n.is_alive() && hover.picks_npc(&state.world, n))
    {
        let name = npc.kind.stats().name;
        let label = if markers.npc_tagged(name) {
            "Untag "
        } else {
            "Tag "
        };
        options.push(opt(label, name, colour, Command::TagNpc(name.to_string())));
    }
    if let Some(obj) = picked_object(state, hover) {
        let label = if markers.object_marked(obj.pos) {
            "Unmark "
        } else {
            "Mark "
        };
        options.push(opt(
            label,
            obj.kind.name(),
            crate::render::markers::OBJECT_COLOUR,
            Command::MarkObject(obj.pos),
        ));
    }
    let t = hover.tile;
    if markers.tile(t).is_some() {
        options.push(opt("Unmark tile", "", WHITE, Command::MarkTile(t)));
        options.push(opt("Recolour tile", "", WHITE, Command::RecolourTile(t)));
        options.push(opt("Label tile", "", WHITE, Command::StartTileLabel(t)));
    } else {
        options.push(opt("Mark tile", "", WHITE, Command::MarkTile(t)));
    }
    options
}

/// The object under the mouse: on the hovered tile, or a tall one drawn over it.
fn picked_object<'a>(
    state: &'a GameState,
    hover: &Hover,
) -> Option<&'a driftmoor_core::world::WorldObject> {
    state.world.object_at(hover.tile).or_else(|| {
        state.world.objects.iter().find(|o| {
            o.pos.chebyshev_distance(hover.tile) <= 3
                && o.kind.blocks_movement()
                && hover.cam.is_some_and(|cam| {
                    screen_pick(cam, tile_ground(&state.world, o.pos), 1.2, hover.mouse)
                })
        })
    })
}

/// With an item picked by "Use", the menu offers to use it on the object under the mouse.
fn use_options(
    state: &GameState,
    hover: &Hover,
    slot: usize,
    item: crate::types::ItemId,
) -> Vec<MenuOption> {
    let label = format!("Use {} -> ", item.def().name);
    let mut options = Vec::new();
    let mut objects = Vec::new();
    let mut ignored = Vec::new();
    object_options(state, hover, &mut objects, &mut ignored);
    if let Some(Command::InteractObject(id)) = objects.first().map(|o| o.action.clone()) {
        let obj = state.world.objects.iter().find(|o| o.id == id);
        if let Some(obj) = obj {
            options.push(opt(
                label,
                obj.kind.name(),
                SKYBLUE,
                Command::UseItemOnObject(slot, id),
            ));
        }
    }
    options.push(opt("Walk here", "", WHITE, Command::WalkHere(hover.tile)));
    options.push(opt("Cancel", "", WHITE, Command::SelectUse(None)));
    options
}

/// With a combat spell picked, the menu only offers to cast it at what is under the mouse.
fn spell_options(state: &GameState, hover: &Hover, spell: CombatSpell) -> Vec<MenuOption> {
    let label = format!("Cast {} -> ", spell.name());
    let mut options: Vec<MenuOption> = state
        .npcs
        .iter()
        .filter(|n| {
            n.is_alive()
                && n.kind.stats().attackable
                && hover.picks(&state.world, n.prev_pos, n.pos)
        })
        .map(|n| {
            let stats = n.kind.stats();
            opt(
                label.clone(),
                stats.name,
                YELLOW,
                Command::CastOn(spell, n.id),
            )
            .level(stats.combat_level, state.skills.combat_level())
        })
        .collect();
    options.push(opt("Walk here", "", WHITE, Command::WalkHere(hover.tile)));
    options.push(opt("Cancel", "", WHITE, Command::ArmSpell(None)));
    options
}

/// Puts an Attack option where the player's Attack options setting says.
fn place_attack(
    placement: AttackPlacement,
    attack: MenuOption,
    options: &mut Vec<MenuOption>,
    right_click: &mut Vec<MenuOption>,
) {
    match placement {
        AttackPlacement::LeftClick => options.push(attack),
        AttackPlacement::RightClick => right_click.push(attack),
        AttackPlacement::Hidden => {}
    }
}

fn npc_options(
    state: &GameState,
    hover: &Hover,
    options: &mut Vec<MenuOption>,
    right_click: &mut Vec<MenuOption>,
    examines: &mut Vec<MenuOption>,
) {
    let my_level = state.skills.combat_level();
    let hit = |n: &&Npc| n.is_alive() && hover.picks_npc(&state.world, n);
    for npc in state.npcs.iter().filter(hit) {
        let stats = npc.kind.stats();
        examines.push(opt(
            "Examine ",
            stats.name,
            YELLOW,
            Command::Examine(help::npc_examine(npc.kind)),
        ));
        if stats.attackable {
            place_attack(
                state
                    .settings
                    .npc_attack
                    .placement(stats.combat_level, my_level),
                opt("Attack ", stats.name, YELLOW, Command::AttackNpc(npc.id))
                    .level(stats.combat_level, my_level),
                options,
                right_click,
            );
        } else {
            options.push(opt(
                "Talk-to ",
                stats.name,
                YELLOW,
                Command::TalkNpc(npc.id),
            ));
            if npc.kind == crate::combat::NpcKind::Orrin {
                // The master's quick option: straight to a task, or the one you have.
                options.push(opt(
                    "Assignment ",
                    stats.name,
                    YELLOW,
                    Command::TalkNpc(npc.id),
                ));
                options.push(opt(
                    "Rewards ",
                    stats.name,
                    YELLOW,
                    Command::SlayerRewards(npc.id),
                ));
            }
            if npc.kind == crate::combat::NpcKind::Hollis {
                // Straight to the essence cavern, as talking does.
                options.push(opt(
                    "Teleport ",
                    stats.name,
                    YELLOW,
                    Command::TalkNpc(npc.id),
                ));
            }
            if matches!(npc.kind, crate::combat::NpcKind::Visitor(_)) {
                options.push(opt(
                    "Dismiss ",
                    stats.name,
                    YELLOW,
                    Command::DismissNpc(npc.id),
                ));
            }
        }
    }
}

fn bot_options(
    state: &GameState,
    hover: &Hover,
    options: &mut Vec<MenuOption>,
    right_click: &mut Vec<MenuOption>,
) {
    let can_fight = state.world.is_blightlands(state.player_pos) || state.cw.active;
    let my_level = state.skills.combat_level();
    for bot in (state.bots.iter())
        .filter(|b| !state.bot_hidden(b.id) && hover.picks(&state.world, b.prev_pos, b.pos))
    {
        let level = bot.skills.combat_level();
        let name = bot.name;
        if can_fight {
            place_attack(
                state.settings.player_attack.placement(level, my_level),
                opt("Attack ", name, WHITE, Command::AttackBot(bot.id)).level(level, my_level),
                options,
                right_click,
            );
        }
        // Left-click walks; trading and following are on the right-click menu.
        right_click.push(
            opt("Trade with ", name, WHITE, Command::TradeWithBot(bot.id)).level(level, my_level),
        );
        right_click
            .push(opt("Follow ", name, WHITE, Command::FollowBot(bot.id)).level(level, my_level));
        let label = if state.settings.is_friend(name) {
            "Remove friend "
        } else {
            "Add friend "
        };
        right_click.push(opt(
            label,
            name,
            WHITE,
            Command::ToggleFriend(name.to_string()),
        ));
    }
}

fn object_options(
    state: &GameState,
    hover: &Hover,
    options: &mut Vec<MenuOption>,
    examines: &mut Vec<MenuOption>,
) {
    let Some(obj) = picked_object(state, hover) else {
        return;
    };
    if obj.depleted_ticks == 0 {
        // Say up front when the player's level is too low.
        let short = help::object_requirement(obj.kind)
            .filter(|&(skill, lvl)| state.skills.get_level(skill) < lvl)
            .map(|(skill, lvl)| format!(" (needs {} {})", skill.name(), lvl))
            .unwrap_or_default();
        let color = if short.is_empty() {
            SKYBLUE
        } else {
            Color::new(1.0, 0.45, 0.35, 1.0)
        };
        // Plain scenery (an arena's pillars) has nothing to do but examine.
        // A middle-floor staircase or ladder: Climb asks which way; both ways are listed.
        let both_ways = (state.world.climbs.iter().find(|c| c.object_id == obj.id))
            .filter(|c| c.up.is_some() && c.down.is_some());
        if !obj.kind.default_action().is_empty() {
            let action = if both_ways.is_some() {
                "Climb"
            } else {
                obj.kind.default_action()
            };
            options.push(opt(
                format!("{action} "),
                format!("{}{}", obj.kind.name(), short),
                color,
                Command::InteractObject(obj.id),
            ));
        }
        if both_ways.is_some() {
            let name = obj.kind.name();
            options.push(opt("Climb-up ", name, color, Command::ClimbUp(obj.id)));
            options.push(opt("Climb-down ", name, color, Command::ClimbDown(obj.id)));
        }
        forge_options(state, obj, options);
        if obj.kind == crate::world::ObjectKind::BuildingPlot && obj.depleted_ticks == 0 {
            build_options(state, obj, options);
        }
        // A station offers to go straight back to the last stop taken on its network.
        let stations = &state.world.stations;
        let last = (stations.iter().position(|st| st.object_id == obj.id))
            .and_then(|si| {
                let d = *state.last_trip.get(stations[si].network)?;
                // Only a stop this one leads to (a town lever only goes to the keep).
                let to = driftmoor_core::rules::transport::destinations(stations, si);
                to.contains(&d).then_some(d)
            })
            .and_then(|d| stations.get(d));
        if let Some(dest) = last {
            options.push(opt(
                "Last-destination ",
                dest.name,
                SKYBLUE,
                Command::TravelLast(obj.id),
            ));
        }
    }
    examines.push(opt(
        "Examine ",
        obj.kind.name(),
        SKYBLUE,
        Command::Examine(help::object_examine(obj.kind)),
    ));
}

/// A building plot lists every piece with its planks and nails, red when the level is short.
fn build_options(
    state: &GameState,
    obj: &crate::world::WorldObject,
    options: &mut Vec<MenuOption>,
) {
    use driftmoor_core::rules::construction::PIECES;
    let level = state.skills.get_level(crate::types::Skill::Construction);
    for (i, p) in PIECES.iter().enumerate() {
        options.push(opt(
            "Build ",
            format!("{} ({} planks, {} nails)", p.name, p.planks, p.nails),
            if level >= p.level {
                SKYBLUE
            } else {
                Color::new(1.0, 0.45, 0.35, 1.0)
            },
            Command::Build(obj.id, i),
        ));
    }
}

/// A furnace lists every bar; an anvil lists what can be made from the bars carried.
/// Options the player lacks the level for are shown in red.
fn forge_options(
    state: &GameState,
    obj: &crate::world::WorldObject,
    options: &mut Vec<MenuOption>,
) {
    use driftmoor_core::rules::smithing::{BARS, Job, SMITHS};
    let level = state.skills.get_level(crate::types::Skill::Smithing);
    let color = |need: u32| {
        if level >= need {
            SKYBLUE
        } else {
            Color::new(1.0, 0.45, 0.35, 1.0)
        }
    };
    match obj.kind {
        crate::world::ObjectKind::Furnace => {
            for (i, b) in BARS.iter().enumerate() {
                options.push(opt(
                    "Smelt ",
                    b.bar.def().name,
                    color(b.level),
                    Command::Forge(obj.id, Job::Smelt(i)),
                ));
            }
        }
        crate::world::ObjectKind::Anvil => {
            for (i, r) in SMITHS.iter().enumerate() {
                if !state.inventory.contains(r.bar) {
                    continue;
                }
                let bars = if r.bars == 1 { "bar" } else { "bars" };
                options.push(opt(
                    "Smith ",
                    format!("{} ({} {})", r.item.def().name, r.bars, bars),
                    color(r.level),
                    Command::Forge(obj.id, Job::Smith(i)),
                ));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::NpcKind;
    use driftmoor_core::settings::AttackOption;

    /// The menu for the tile a monster of `kind` stands on.
    fn menu_on(state: &GameState, kind: NpcKind) -> Vec<String> {
        let npc = state.npcs.iter().find(|n| n.kind == kind).expect("npc");
        let hover = Hover {
            cam: None,
            tile: npc.pos,
            mouse: Vec2::ZERO,
            tick_alpha: 1.0,
            shift: false,
        };
        menu_options(state, &hover)
            .iter()
            .map(|o| o.label.trim().to_string())
            .collect()
    }

    #[test]
    fn a_chosen_left_click_moves_to_the_top() {
        let mut state = GameState::new_headless();
        assert_eq!(menu_on(&state, NpcKind::Orrin)[0], "Talk-to");
        state
            .settings
            .set_left_click("Orrin (Slayer Master)", Some("Assignment"));
        let m = menu_on(&state, NpcKind::Orrin);
        assert_eq!(m[0], "Assignment", "{m:?}");
        assert!(m.contains(&"Talk-to".to_string()), "{m:?}");
        state.settings.set_left_click("Orrin (Slayer Master)", None);
        assert_eq!(menu_on(&state, NpcKind::Orrin)[0], "Talk-to");
    }

    #[test]
    fn the_essence_magus_offers_a_teleport() {
        let state = GameState::new_headless();
        let m = menu_on(&state, NpcKind::Hollis);
        assert_eq!(m[0], "Talk-to", "{m:?}");
        assert!(m.contains(&"Teleport".to_string()), "{m:?}");
    }

    #[test]
    fn shift_adds_marker_options_at_the_end() {
        let mut state = GameState::new_headless();
        let npc = state
            .npcs
            .iter()
            .find(|n| n.kind == NpcKind::Goblin)
            .unwrap();
        let mut hover = Hover {
            cam: None,
            tile: npc.pos,
            mouse: Vec2::ZERO,
            tick_alpha: 1.0,
            shift: false,
        };
        let labels = |g: &GameState, h: &Hover| -> Vec<String> {
            menu_options(g, h)
                .iter()
                .map(|o| format!("{}{}", o.label, o.target_name))
                .collect()
        };
        assert!(
            !labels(&state, &hover)
                .iter()
                .any(|l| l.contains("Mark tile"))
        );
        hover.shift = true;
        let m = labels(&state, &hover);
        assert_eq!(m.last().map(String::as_str), Some("Mark tile"), "{m:?}");
        assert!(m.contains(&"Tag Goblin".to_string()), "{m:?}");
        assert!(m[0].starts_with("Attack"), "the left-click stays: {m:?}");
        state.settings.markers.toggle_tile(hover.tile);
        state.settings.markers.toggle_npc_pattern("gob*");
        let m = labels(&state, &hover);
        assert!(m.contains(&"Untag Goblin".to_string()), "{m:?}");
        assert!(m.ends_with(&[
            "Unmark tile".to_string(),
            "Recolour tile".to_string(),
            "Label tile".to_string()
        ]));
    }

    #[test]
    fn walk_here_comes_first_on_stronger_monsters() {
        let mut g = GameState::new_headless();
        // A level-3 player: goblins (level 2) are a left-click, a lesser demon is not.
        let goblin = menu_on(&g, NpcKind::Goblin);
        assert_eq!(goblin[0], "Attack", "{goblin:?}");
        let demon = menu_on(&g, NpcKind::LesserDemon);
        assert_eq!(demon[0], "Walk here", "{demon:?}");
        assert!(demon.contains(&"Attack".to_string()));
        g.settings.npc_attack = AttackOption::LeftClickWhereAvailable;
        assert_eq!(menu_on(&g, NpcKind::LesserDemon)[0], "Attack");
        g.settings.npc_attack = AttackOption::Hidden;
        assert!(!menu_on(&g, NpcKind::Goblin).contains(&"Attack".to_string()));
    }

    #[test]
    fn cheap_hidden_loot_is_taken_below_walk_here() {
        let mut g = GameState::new_headless();
        let tile = g.player_pos;
        let bones = crate::types::ItemStack {
            id: crate::types::ItemId::Bones,
            amount: 1,
            noted: false,
        };
        g.world.spawn_ground_item(bones, tile);
        let hover = Hover {
            cam: None,
            tile,
            mouse: Vec2::ZERO,
            tick_alpha: 1.0,
            shift: false,
        };
        let labels = |g: &GameState| -> Vec<String> {
            menu_options(g, &hover)
                .iter()
                .map(|o| o.label.trim().to_string())
                .collect()
        };
        assert_eq!(labels(&g)[0], "Take", "{:?}", labels(&g));
        g.settings.display.hide_loot_under = 50;
        let menu = labels(&g);
        let walk = menu.iter().position(|l| l == "Walk here").unwrap();
        let take = menu.iter().position(|l| l == "Take").unwrap();
        assert!(walk < take, "{menu:?}");
    }

    #[test]
    fn takes_are_sorted_by_value_collapsed_and_follow_the_lists() {
        use crate::types::{ItemId, ItemStack};
        let mut g = GameState::new_headless();
        let tile = g.player_pos;
        for id in [ItemId::Bones, ItemId::DragonBones, ItemId::Bones] {
            g.world.spawn_ground_item(
                ItemStack {
                    id,
                    amount: 1,
                    noted: false,
                },
                tile,
            );
        }
        let hover = Hover {
            cam: None,
            tile,
            mouse: Vec2::ZERO,
            tick_alpha: 1.0,
            shift: false,
        };
        let menu = |g: &GameState| -> Vec<String> {
            menu_options(g, &hover)
                .iter()
                .map(|o| format!("{}{}", o.label, o.target_name))
                .collect()
        };
        let m = menu(&g);
        assert_eq!(m[0], "Take Dragon bones", "{m:?}");
        assert_eq!(m[1], "Take Bones (2)", "two bones share one Take: {m:?}");
        assert!(m.contains(&"Hide Bones".to_string()), "{m:?}");
        // Hidden bones are taken below Walk here; highlighted ones beat the threshold.
        g.apply_command(Command::ToggleLootHidden(ItemId::Bones));
        let m = menu(&g);
        let walk = m.iter().position(|l| l == "Walk here").unwrap();
        let take = m.iter().position(|l| l == "Take Bones (2)").unwrap();
        assert!(walk < take, "{m:?}");
        assert!(m.contains(&"Unhide Bones".to_string()), "{m:?}");
        g.apply_command(Command::ToggleLootHighlight(ItemId::Bones));
        assert!(
            g.settings.loot_hidden.is_empty(),
            "an item is on one list at a time"
        );
        g.settings.display.hide_loot_under = 5_000;
        let m = menu(&g);
        let walk = m.iter().position(|l| l == "Walk here").unwrap();
        let bones = m.iter().position(|l| l == "Take Bones (2)").unwrap();
        let dragon = m.iter().position(|l| l == "Take Dragon bones").unwrap();
        assert!(bones < walk && walk < dragon, "{m:?}");
    }

    #[test]
    fn left_click_on_a_bot_walks() {
        let g = GameState::new_headless();
        let bot = &g.bots[0];
        let hover = Hover {
            cam: None,
            tile: bot.pos,
            mouse: Vec2::ZERO,
            tick_alpha: 1.0,
            shift: false,
        };
        let menu: Vec<String> = menu_options(&g, &hover)
            .iter()
            .map(|o| o.label.trim().to_string())
            .collect();
        assert!(!g.world.is_blightlands(g.player_pos));
        let walk = menu.iter().position(|l| l == "Walk here").unwrap();
        let trade = menu.iter().position(|l| l == "Trade with").unwrap();
        assert!(walk < trade, "{menu:?}");
        assert!(menu.contains(&"Follow".to_string()), "{menu:?}");
    }

    #[test]
    fn an_armed_spell_casts_at_the_clicked_monster() {
        let mut g = GameState::new_headless();
        g.ui.armed_spell = Some(CombatSpell::GustBolt);
        let goblin = menu_on(&g, NpcKind::Goblin);
        assert_eq!(goblin[0], "Cast Gust Bolt ->", "{goblin:?}");
        assert!(goblin.contains(&"Cancel".to_string()));
        assert!(!goblin.contains(&"Attack".to_string()));
    }
}
