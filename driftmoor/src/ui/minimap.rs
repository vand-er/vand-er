//! The minimap, compass and world map orb.

use super::*;

/// Pixels per tile on the minimap, from the saved zoom.
fn tile_px(v: &HudView) -> f32 {
    v.settings.minimap_zoom as f32 / 10.0
}

/// The minimap with its dots, the compass and the world map orb; clicking it walks there.
pub(super) fn draw_minimap(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
) {
    let HudView {
        player_pos,
        cam_yaw,
        ..
    } = *v;
    let Input {
        mouse,
        mx,
        my,
        left_clicked,
        ..
    } = *input;
    let (map_r, map_cx, map_cy) = (MAP_R, MAP_CX, MAP_CY);
    draw_disc(v);
    draw_rectangle(map_cx - 2.0, map_cy - 2.0, 4.0, 4.0, WHITE);
    frame::compass(COMPASS.0, COMPASS.1, cam_yaw);
    world_map_orb(ui, player_pos, input);
    if (mouse - vec2(COMPASS.0, COMPASS.1)).length() < 20.0 {
        ui.hover_text = "Face north".to_string();
        if left_clicked {
            ui.reset_camera = true;
        } else if input.right_clicked && !input.menu_open {
            let options = ["North", "East", "South", "West"]
                .iter()
                .enumerate()
                .map(|(i, d)| MenuOption {
                    label: format!("Look {d}"),
                    target_name: String::new(),
                    target_color: INK,
                    target_level: None,
                    action: Command::LookDirection(i as u8),
                })
                .collect();
            super::quantity::open_menu(ui, input, options);
        }
    }
    let on_map = (mouse - vec2(map_cx, map_cy)).length() <= map_r;
    let wheel = mouse_wheel().1;
    if on_map && wheel.abs() > 0.01 {
        // One step per wheel event, whatever the platform's units.
        *action = Some(Command::ZoomMinimap(wheel.signum() as i8));
    }
    if left_clicked && on_map {
        let tx = player_pos.x + ((mx - map_cx) / tile_px(v)).round() as i32;
        let ty = player_pos.y + ((my - map_cy) / tile_px(v)).round() as i32;
        let walk = Command::WalkHere(TilePos::new(tx, ty));
        mark_click(ui, mouse, &walk);
        *action = Some(walk);
    }
}

/// The brass ring, the ground around the player one square per tile, and dots for ground
/// items (red), NPCs (yellow) and bots (white).
fn draw_disc(v: &HudView) {
    let HudView {
        world,
        player_pos,
        npcs,
        bots,
        ..
    } = *v;
    let (map_r, map_cx, map_cy) = (MAP_R, MAP_CX, MAP_CY);
    draw_circle(map_cx, map_cy, map_r + 6.0, BRASS_DARK);
    draw_circle(map_cx, map_cy, map_r + 3.0, BRASS);
    draw_circle(map_cx, map_cy, map_r, SLATE_DARK);
    let tile_px = tile_px(v);
    let scan = (map_r / tile_px) as i32;
    for dy in -scan..=scan {
        for dx in -scan..=scan {
            let (px, py) = (dx as f32 * tile_px, dy as f32 * tile_px);
            if px * px + py * py > (map_r - 2.0) * (map_r - 2.0) {
                continue;
            }
            let col = {
                let (r, g, b) = world
                    .get_terrain(TilePos::new(player_pos.x + dx, player_pos.y + dy))
                    .map_rgb();
                Color::from_rgba(r, g, b, 255)
            };
            draw_rectangle(
                map_cx + px - tile_px / 2.0,
                map_cy + py - tile_px / 2.0,
                tile_px,
                tile_px,
                col,
            );
        }
    }
    let dot = |x: i32, y: i32, r: f32, c: Color| {
        let (dx, dy) = (
            (x - player_pos.x) as f32 * tile_px,
            (y - player_pos.y) as f32 * tile_px,
        );
        if dx * dx + dy * dy <= (map_r - 4.0).powi(2) {
            draw_circle(map_cx + dx, map_cy + dy, r, c);
        }
    };
    for g in &world.ground_items {
        dot(g.pos.x, g.pos.y, 1.8, RED);
    }
    for n in npcs.iter().filter(|n| n.is_alive()) {
        dot(n.pos.x, n.pos.y, 2.0, YELLOW);
    }
    for b in bots {
        dot(b.pos.x, b.pos.y, 2.2, WHITE);
    }
}

/// The globe at the bottom right of the minimap opens and closes the world map.
fn world_map_orb(ui: &mut UiState, player_pos: TilePos, input: &Input) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let globe = vec2(MAP_CX + 70.0, MAP_CY + 74.0);
    draw_circle(globe.x, globe.y, 15.0, BRASS_DARK);
    draw_circle(globe.x, globe.y, 13.0, Color::new(0.2, 0.45, 0.75, 1.0));
    draw_circle(
        globe.x - 3.0,
        globe.y - 2.0,
        6.0,
        Color::new(0.3, 0.6, 0.3, 1.0),
    );
    draw_circle(
        globe.x + 5.0,
        globe.y + 4.0,
        3.5,
        Color::new(0.3, 0.6, 0.3, 1.0),
    );
    if (mouse - globe).length() < 15.0 {
        ui.hover_text = "World map".to_string();
        if left_clicked {
            WorldMapView::toggle(&mut ui.world_map, player_pos);
        }
    }
}
