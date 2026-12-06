//! The minimap, compass and world map orb.

use super::*;
use driftmoor_core::walls::Side;

/// Pixels per tile on the minimap, from the saved zoom.
fn tile_px(v: &HudView) -> f32 {
    v.settings.minimap_zoom as f32 / 10.0
}

/// The minimap turns with the camera, so its top is the way the camera faces: where world
/// east and world north point on it (unit vectors, y down) at this camera yaw.
/// https://oldschool.runescape.wiki/w/Minimap
pub(crate) fn map_axes(yaw: f32) -> (Vec2, Vec2) {
    let north = crate::render::camera::north_on_screen(yaw);
    (vec2(-north.y, north.x), north)
}

/// Pixels from the minimap's centre for a tile offset (dx east, dy south).
pub(crate) fn to_map(dx: f32, dy: f32, yaw: f32, px: f32) -> Vec2 {
    let (east, north) = map_axes(yaw);
    (east * dx - north * dy) * px
}

/// The tile offset (dx east, dy south) under a point `d` pixels from the minimap's centre.
pub(crate) fn from_map(d: Vec2, yaw: f32, px: f32) -> (i32, i32) {
    let (east, north) = map_axes(yaw);
    let d = d / px;
    (d.dot(east).round() as i32, (-d.dot(north)).round() as i32)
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
    let l = frame::layout();
    let (map_r, map_cx, map_cy) = (MAP_R, l.map_center().x, l.map_center().y);
    draw_disc(v);
    draw_rectangle(map_cx - 2.0, map_cy - 2.0, 4.0, 4.0, WHITE);
    let at = |p: TilePos| {
        to_map(
            (p.x - player_pos.x) as f32,
            (p.y - player_pos.y) as f32,
            cam_yaw,
            tile_px(v),
        )
    };
    // Map icons near the player (and in the same area: surface or a dungeon).
    let mut icons = super::map_icons::cached(&mut ui.map_icons, v.world).to_vec();
    icons.extend(super::map_icons::quest_icons(v));
    for icon in &icons {
        let d = at(icon.pos);
        if d.length() < map_r - 8.0 && crate::worldgen::same_area(icon.pos, player_pos) {
            let p = vec2(map_cx + d.x, map_cy + d.y);
            super::map_icons::draw_icon(icon.kind, icon.quest, p, 5.0);
        }
    }
    // The route guide's next stretch, as dots.
    for p in v.route.iter().step_by(2) {
        let d = at(*p);
        if d.length() < map_r - 4.0 && crate::worldgen::same_area(*p, player_pos) {
            draw_circle(
                map_cx + d.x,
                map_cy + d.y,
                1.6,
                Color::new(1.0, 0.85, 0.25, 1.0),
            );
        }
    }
    if let Some(dest) = v.destination {
        let d = at(dest);
        if d.length() < map_r - 4.0 {
            draw_flag(map_cx + d.x, map_cy + d.y);
        }
    }
    // The clue's dig spot: a spade on the map, or an arrow on the rim pointing to it.
    if let Some(clue) = v.clue_target {
        let d = at(clue);
        if d.length() < map_r - 6.0 {
            frame::spade(map_cx + d.x, map_cy + d.y, 1.0);
        } else if d.length() > 0.0 {
            rim_arrow(map_cx, map_cy, map_r, d.normalize(), CLUE_ARROW);
        }
    }
    // Quest guidance: an arrow over the target, or on the rim pointing to it.
    if let Some(q) = v.quest_target {
        let d = at(q);
        let col = crate::render::markers::QUEST_COLOUR;
        if d.length() < map_r - 6.0 {
            crate::render::markers::down_arrow(vec2(map_cx + d.x, map_cy + d.y - 2.0), col);
        } else if d.length() > 0.0 {
            rim_arrow(map_cx, map_cy, map_r, d.normalize(), col);
        }
    }
    let compass = l.compass();
    frame::compass(compass.x, compass.y, cam_yaw);
    world_map_orb(ui, player_pos, input);
    if (mouse - compass).length() < 20.0 {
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
        let (dx, dy) = from_map(vec2(mx - map_cx, my - map_cy), cam_yaw, tile_px(v));
        let walk = Command::WalkHere(TilePos::new(player_pos.x + dx, player_pos.y + dy));
        mark_click(ui, mouse, &walk);
        *action = Some(walk);
    }
}

/// The brass ring, the ground around the player one square per tile (turned with the
/// camera, open ground in its region's tint), walls and fences as white lines, gates and
/// doors as red ones, and dots for ground items (red), NPCs (yellow) and bots (white).
fn draw_disc(v: &HudView) {
    let HudView {
        world,
        player_pos,
        npcs,
        bots,
        cam_yaw,
        ..
    } = *v;
    let (map_r, c) = (MAP_R, frame::layout().map_center());
    draw_circle(c.x, c.y, map_r + 6.0, BRASS_DARK);
    draw_circle(c.x, c.y, map_r + 3.0, BRASS);
    draw_circle(c.x, c.y, map_r, SLATE_DARK);
    let px = tile_px(v);
    let at = |dx: f32, dy: f32| c + to_map(dx, dy, cam_yaw, px);
    let inside = |dx: f32, dy: f32, margin: f32| {
        (dx * dx + dy * dy) * px * px <= (map_r - margin) * (map_r - margin)
    };
    let scan = (map_r / px) as i32 + 1;
    let tile = |dx: i32, dy: i32| TilePos::new(player_pos.x + dx, player_pos.y + dy);
    let shown = |p: TilePos| crate::worldgen::same_area(p, player_pos);
    let terrain = |p: TilePos| world.get_terrain(p);
    let mut styles = crate::render::ground::StyleField::default();
    // Ground: each tile a square turned with the camera (a touch oversized so no seams
    // show). A wall or fence takes the colour of the ground beside it; its line comes after.
    for dy in -scan..=scan {
        for dx in -scan..=scan {
            let (fx, fy) = (dx as f32, dy as f32);
            if !inside(fx, fy, -3.0) {
                continue;
            }
            let p = tile(dx, dy);
            let col = if !shown(p) {
                BLACK
            } else {
                let mut t = terrain(p);
                if t.is_barrier() {
                    let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .map(|(x, y)| terrain(TilePos::new(p.x + x, p.y + y)));
                    if let Some(&floor) = beside.iter().find(|t| t.is_walkable()) {
                        t = floor;
                    }
                }
                let (r, g, b) = t.map_rgb();
                let col = Color::from_rgba(r, g, b, 255);
                // Open ground takes its region's tint, as in the 3D view.
                if crate::render::terrain::blends(t) {
                    styles.tinted(col, p.x, p.y)
                } else {
                    col
                }
            };
            let h = 0.53;
            let (a, b, cc, d) = (
                at(fx - h, fy - h),
                at(fx + h, fy - h),
                at(fx + h, fy + h),
                at(fx - h, fy + h),
            );
            draw_triangle(a, b, cc, col);
            draw_triangle(a, cc, d, col);
        }
    }
    // The brass rim goes over the ground so the turned squares' corners stay inside.
    draw_arc(c.x, c.y, 96, map_r - 1.0, 0.0, 4.0, 360.0, BRASS);
    draw_arc(c.x, c.y, 96, map_r + 3.0, 0.0, 4.0, 360.0, BRASS_DARK);
    // Walls and fences: a white line from each to the next along its run.
    let wall_white = Color::new(0.95, 0.95, 0.92, 1.0);
    let barrier = |p: TilePos| shown(p) && terrain(p).is_barrier();
    for dy in -scan..=scan {
        for dx in -scan..=scan {
            let (fx, fy) = (dx as f32, dy as f32);
            let p = tile(dx, dy);
            if !inside(fx, fy, 4.0) || !barrier(p) {
                continue;
            }
            let mut joined = false;
            for (ox, oy) in [(1, 0), (0, 1), (1, 1), (1, -1)] {
                let q = TilePos::new(p.x + ox, p.y + oy);
                // A diagonal only links two wall tiles that share no straight neighbour.
                let diagonal_gap = ox != 0
                    && oy != 0
                    && (barrier(TilePos::new(p.x + ox, p.y))
                        || barrier(TilePos::new(p.x, p.y + oy)));
                if barrier(q) && !diagonal_gap && inside(fx + ox as f32, fy + oy as f32, 4.0) {
                    let (a, b) = (at(fx, fy), at(fx + ox as f32, fy + oy as f32));
                    draw_line(a.x, a.y, b.x, b.y, 1.5, wall_white);
                    joined = true;
                }
            }
            let left = barrier(TilePos::new(p.x - 1, p.y)) || barrier(TilePos::new(p.x, p.y - 1));
            if !joined && !left {
                let a = at(fx, fy);
                draw_circle(a.x, a.y, 1.0, wall_white);
            }
        }
    }
    // Walls on tile edges: a white line along each, drawn by the tile south or east of it.
    for dy in -scan..=scan {
        for dx in -scan..=scan {
            let (fx, fy) = (dx as f32, dy as f32);
            let p = tile(dx, dy);
            let edges = world.edges_at(p);
            if edges & driftmoor_core::walls::WALLS == 0 || !shown(p) || !inside(fx, fy, 4.0) {
                continue;
            }
            for side in [Side::N, Side::W] {
                if edges & side.bit() != 0 {
                    let (a, b) = edge_line(side, fx, fy);
                    let (a, b) = (at(a.0, a.1), at(b.0, b.1));
                    draw_line(a.x, a.y, b.x, b.y, 1.5, wall_white);
                }
            }
        }
    }
    let door_red = Color::new(0.9, 0.15, 0.1, 1.0);
    // Gates and doors: a red line across the tile, along the wall they sit in. A door in an
    // edge wall is a red mark on its edge.
    for o in &world.objects {
        use driftmoor_core::world::ObjectKind;
        if let ObjectKind::Door(side, _) = o.kind {
            let (fx, fy) = (
                (o.pos.x - player_pos.x) as f32,
                (o.pos.y - player_pos.y) as f32,
            );
            if shown(o.pos) && inside(fx, fy, 4.0) {
                let (a, b) = edge_line(side, fx, fy);
                let (a, b) = (at(a.0, a.1), at(b.0, b.1));
                draw_line(a.x, a.y, b.x, b.y, 2.0, door_red);
            }
            continue;
        }
        if !matches!(
            o.kind,
            ObjectKind::GateClosed
                | ObjectKind::GateOpen
                | ObjectKind::KeepDoor
                | ObjectKind::TollGate
        ) || !shown(o.pos)
        {
            continue;
        }
        let (fx, fy) = (
            (o.pos.x - player_pos.x) as f32,
            (o.pos.y - player_pos.y) as f32,
        );
        if !inside(fx, fy, 4.0) {
            continue;
        }
        let along_x = barrier(TilePos::new(o.pos.x - 1, o.pos.y))
            || barrier(TilePos::new(o.pos.x + 1, o.pos.y))
            || !(barrier(TilePos::new(o.pos.x, o.pos.y - 1))
                || barrier(TilePos::new(o.pos.x, o.pos.y + 1)));
        let (a, b) = if along_x {
            (at(fx - 0.5, fy), at(fx + 0.5, fy))
        } else {
            (at(fx, fy - 0.5), at(fx, fy + 0.5))
        };
        draw_line(a.x, a.y, b.x, b.y, 2.0, door_red);
    }
    let dot = |x: i32, y: i32, r: f32, col: Color| {
        let (dx, dy) = ((x - player_pos.x) as f32, (y - player_pos.y) as f32);
        if shown(TilePos::new(x, y)) && inside(dx, dy, 4.0) {
            map_dot(at(dx, dy), r, col);
        }
    };
    // Marked tiles: a small square in their colour.
    for t in &v.settings.markers.tiles {
        let (dx, dy) = (
            (t.pos.x - player_pos.x) as f32,
            (t.pos.y - player_pos.y) as f32,
        );
        if shown(t.pos) && inside(dx, dy, 4.0) {
            let p = at(dx, dy);
            let col = crate::render::markers::tile_colour(t.colour);
            draw_rectangle(p.x - 2.0, p.y - 2.0, 4.0, 4.0, col);
        }
    }
    for g in &world.ground_items {
        dot(g.pos.x, g.pos.y, 1.5, RED);
    }
    for n in npcs.iter().filter(|n| n.is_alive()) {
        dot(n.pos.x, n.pos.y, 1.5, YELLOW);
    }
    for b in bots {
        dot(b.pos.x, b.pos.y, 1.5, WHITE);
    }
}

/// A minimap dot: a small square (`half` pixels from its centre to each side) with a
/// one-pixel dark outline, so dots in a crowd stay apart instead of running together.
fn map_dot(p: Vec2, half: f32, col: Color) {
    let (x, y) = (p.x.round(), p.y.round());
    let s = half * 2.0;
    draw_rectangle(
        x - half - 1.0,
        y - half - 1.0,
        s + 2.0,
        s + 2.0,
        MAP_DOT_OUTLINE,
    );
    draw_rectangle(x - half, y - half, s, s, col);
}

const MAP_DOT_OUTLINE: Color = Color::new(0.05, 0.04, 0.03, 1.0);

/// The globe at the bottom right of the minimap opens and closes the world map.
fn world_map_orb(ui: &mut UiState, player_pos: TilePos, input: &Input) {
    let Input {
        mouse,
        left_clicked,
        ..
    } = *input;
    let globe = frame::layout().globe();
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

/// The red flag on the minimap where the player is walking to: a pole with its foot on the
/// tile and a pennant to the right.
const CLUE_ARROW: Color = Color::new(1.0, 0.85, 0.2, 1.0);

/// An arrow just inside the minimap's rim, pointing along `dir`.
fn rim_arrow(cx: f32, cy: f32, r: f32, dir: Vec2, col: Color) {
    let tip = vec2(cx, cy) + dir * (r - 3.0);
    let back = tip - dir * 11.0;
    let side = vec2(-dir.y, dir.x) * 6.0;
    let (a, b) = (back + side, back - side);
    draw_triangle(tip, a, b, col);
    draw_triangle_lines(tip, a, b, 1.0, BLACK);
}

fn draw_flag(x: f32, y: f32) {
    let (x, y) = (x.round(), y.round());
    draw_line(x, y + 1.0, x, y - 11.0, 3.0, BLACK);
    draw_line(x, y, x, y - 10.0, 1.0, Color::new(0.85, 0.85, 0.8, 1.0));
    let red = Color::new(0.9, 0.12, 0.1, 1.0);
    draw_triangle(
        vec2(x + 1.0, y - 11.0),
        vec2(x + 1.0, y - 5.0),
        vec2(x + 8.0, y - 8.0),
        red,
    );
    draw_triangle_lines(
        vec2(x + 1.0, y - 11.0),
        vec2(x + 1.0, y - 5.0),
        vec2(x + 8.0, y - 8.0),
        1.0,
        BLACK,
    );
}

/// The ends of the `side` edge of the tile centred at (fx, fy), in tiles from the player.
fn edge_line(side: Side, fx: f32, fy: f32) -> ((f32, f32), (f32, f32)) {
    let (ox, oy) = side.delta();
    let (cx, cy) = (fx + ox as f32 * 0.5, fy + oy as f32 * 0.5);
    if oy != 0 {
        ((cx - 0.5, cy), (cx + 0.5, cy))
    } else {
        ((cx, cy - 0.5), (cx, cy + 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::camera::NORTH_YAW;

    #[test]
    fn north_up_at_the_north_yaw() {
        assert!((to_map(0.0, -1.0, NORTH_YAW, 1.0) - vec2(0.0, -1.0)).length() < 1e-5);
        assert!((to_map(1.0, 0.0, NORTH_YAW, 1.0) - vec2(1.0, 0.0)).length() < 1e-5);
    }

    #[test]
    fn a_click_straight_up_walks_the_way_the_camera_faces() {
        for k in 0..16 {
            let yaw = k as f32 * 0.4;
            let (dx, dy) = from_map(vec2(0.0, -50.0), yaw, 5.0);
            // The camera sits at (cos yaw, sin yaw) from the player and looks the other way.
            let forward = vec2(-yaw.cos(), -yaw.sin());
            let got = vec2(dx as f32, dy as f32).normalize();
            assert!(got.dot(forward) > 0.98, "yaw {yaw}: walked {dx},{dy}");
        }
    }

    #[test]
    fn clicks_land_on_the_tile_drawn_there() {
        for k in 0..12 {
            let yaw = 0.3 + k as f32 * 0.5;
            for (dx, dy) in [(3, -7), (-12, 4), (0, 9), (15, 15)] {
                let p = to_map(dx as f32, dy as f32, yaw, 4.6);
                assert_eq!(from_map(p, yaw, 4.6), (dx, dy), "yaw {yaw}");
            }
        }
    }
}
