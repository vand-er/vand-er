//! Creative mode (`DRIFTMOOR_CREATIVE=1`): walk through anything, take no damage,
//! teleport with `T` (to the tile under the mouse, or the spot under the mouse on the
//! open world map) or by typing `::tele x,y` in chat, and toggle coordinate / name
//! labels over the world with `G`. See `CREATIVE.md`.

use crate::render::camera::{screen_ray_to_ground, world_to_screen};
use crate::render::text as font;
use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos, in_map};
use crate::{GameState, ui::frame};
use macroquad::prelude::*;
use std::collections::VecDeque;

/// Is creative mode asked for?
pub fn enabled_by_env() -> bool {
    std::env::var("DRIFTMOOR_CREATIVE").is_ok_and(|v| !v.is_empty() && v != "0")
}

/// A straight walk from `from` to `to` that ignores walls (no-clip).
pub fn straight_path(from: TilePos, to: TilePos) -> VecDeque<TilePos> {
    let mut path = VecDeque::new();
    let mut c = from;
    while c != to {
        c = TilePos::new(c.x + (to.x - c.x).signum(), c.y + (to.y - c.y).signum());
        path.push_back(c);
    }
    path
}

/// `::tele x,y` typed in chat. Returns true when the text was a command.
pub fn chat_command(g: &mut GameState, text: &str) -> bool {
    let Some(rest) = text.strip_prefix("::tele") else {
        return false;
    };
    let nums: Vec<i32> = rest
        .split([',', ' '])
        .filter_map(|t| t.trim().parse().ok())
        .collect();
    if let [x, y] = nums[..]
        && in_map(x, y)
    {
        g.teleport_player(TilePos::new(x, y));
        g.log_game(format!("Teleported to {x},{y}."));
        return true;
    }
    g.log_game("Usage: ::tele x,y");
    true
}

/// Keys: T teleports to the mouse, G toggles the labels.
pub fn handle_keys(g: &mut GameState, cam: &Camera3D) {
    if g.ui.typing_chat {
        return;
    }
    if is_key_pressed(KeyCode::G) {
        g.creative_labels = !g.creative_labels;
    }
    if !is_key_pressed(KeyCode::T) {
        return;
    }
    let (mx, my) = mouse_position();
    let target = if let Some(map) = &g.ui.world_map {
        let c = map.center + (vec2(mx, my) - crate::ui::WorldMapView::area().center()) / map.zoom;
        Some(TilePos::new(c.x.floor() as i32, c.y.floor() as i32))
    } else if crate::ui::in_game_view(mx, my) {
        screen_ray_to_ground(cam, &g.world, mx, my)
    } else {
        None
    };
    if let Some(t) = target.filter(|t| in_map(t.x, t.y)) {
        g.ui.world_map = None;
        g.teleport_player(t);
        g.log_game(format!("Teleported to {},{}.", t.x, t.y));
    }
}

fn label(
    cam: &Camera3D,
    world: &driftmoor_core::world::World,
    pos: TilePos,
    height: f32,
    text: &str,
    size: f32,
    col: Color,
) {
    let ground = crate::render::camera::tile_ground(world, pos);
    let Some(s) = world_to_screen(cam, ground + vec3(0.0, height, 0.0)) else {
        return;
    };
    if !crate::ui::in_game_view(s.x, s.y) {
        return;
    }
    let w = font::measure(text, size);
    let (x, px) = (font::centred_x(s.x, w), font::snap_size(size));
    draw_rectangle(
        x - 2.0,
        s.y.round() - px * 0.75,
        w + 4.0,
        px * 0.95,
        Color::new(0.0, 0.0, 0.0, 0.55),
    );
    font::text(text, x, s.y, size, col);
}

/// The status line, and (with G) coordinates and names drawn over the world.
pub fn draw_overlay(g: &GameState, cam: &Camera3D) {
    let free = frame::layout().free;
    if g.creative_labels {
        let pp = g.player_pos;
        let r = 12;
        for y in (pp.y - r).max(0)..=(pp.y + r).min(MAP_HEIGHT - 1) {
            for x in (pp.x - r).max(0)..=(pp.x + r).min(MAP_WIDTH - 1) {
                if x % 5 == 0 && y % 5 == 0 {
                    label(
                        cam,
                        &g.world,
                        TilePos::new(x, y),
                        0.05,
                        &format!("{x},{y}"),
                        13.0,
                        Color::new(0.85, 0.85, 0.85, 1.0),
                    );
                }
            }
        }
        for o in g
            .world
            .objects
            .iter()
            .filter(|o| o.pos.chebyshev_distance(pp) <= 16)
        {
            label(
                cam,
                &g.world,
                o.pos,
                1.3,
                &format!("{} {},{}", o.kind.name(), o.pos.x, o.pos.y),
                13.0,
                SKYBLUE,
            );
        }
        for st in g
            .world
            .stations
            .iter()
            .filter(|s| s.pos.chebyshev_distance(pp) <= 16)
        {
            label(
                cam,
                &g.world,
                st.pos,
                2.0,
                &format!("{} [{}]", st.name, st.network),
                14.0,
                Color::new(0.4, 1.0, 1.0, 1.0),
            );
        }
        for n in g
            .npcs
            .iter()
            .filter(|n| n.is_alive() && n.pos.chebyshev_distance(pp) <= 16)
        {
            label(
                cam,
                &g.world,
                n.pos,
                2.3,
                &format!("{} {},{}", n.kind.stats().name, n.pos.x, n.pos.y),
                14.0,
                YELLOW,
            );
        }
        for l in g
            .world
            .labels
            .iter()
            .filter(|l| l.pos.chebyshev_distance(pp) <= 24)
        {
            label(
                cam,
                &g.world,
                l.pos,
                3.0,
                l.name,
                18.0,
                Color::new(1.0, 0.9, 0.5, 1.0),
            );
        }
    }
    let (mx, my) = mouse_position();
    let mouse = if crate::ui::in_game_view(mx, my) && g.ui.world_map.is_none() {
        screen_ray_to_ground(cam, &g.world, mx, my)
            .map(|t| format!("  mouse {},{} {:?}", t.x, t.y, g.world.get_terrain(t)))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let line = format!(
        "CREATIVE  you {},{}{}  [T] teleport to mouse  [G] labels  ::tele x,y",
        g.player_pos.x, g.player_pos.y, mouse
    );
    draw_rectangle(
        free.x,
        free.y + free.h - 20.0,
        free.w,
        20.0,
        Color::new(0.0, 0.0, 0.0, 0.6),
    );
    font::text(
        &line,
        free.x + 6.0,
        free.y + free.h - 6.0,
        16.0,
        Color::new(1.0, 0.85, 0.3, 1.0),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::command::Command;

    #[test]
    fn creative_walks_through_walls_and_teleports() {
        let mut g = GameState::new_headless();
        g.creative = true;
        // Find a wall tile near the start and walk onto it.
        let start = g.player_pos;
        let wall = (1..40)
            .flat_map(|r| [(r, 0), (-r, 0), (0, r), (0, -r)])
            .map(|(dx, dy)| TilePos::new(start.x + dx, start.y + dy))
            .find(|p| !g.world.get_terrain(*p).is_walkable())
            .expect("a wall near Millbrook");
        g.apply_command(Command::WalkHere(wall));
        for _ in 0..60 {
            g.game_tick();
        }
        assert_eq!(g.player_pos, wall);
        assert!(chat_command(&mut g, "::tele 700,500"));
        assert_eq!(g.player_pos, TilePos::new(700, 500));
        assert!(!chat_command(&mut g, "hello"));
    }
}
