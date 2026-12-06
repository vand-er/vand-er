//! The full world map: its view state, its picture, and drawing it.

use super::*;
use crate::render::text as font;

/// Pan and zoom of the open world map.
pub struct WorldMapView {
    /// Map tiles per screen pixel is 1 / zoom.
    pub zoom: f32,
    /// The tile at the centre of the view.
    pub center: Vec2,
    pub drag_from: Option<Vec2>,
    /// The search box's text while it is being typed in.
    pub search: Option<String>,
    /// The Key of icons is open.
    pub key_open: bool,
    /// Icon kinds switched off in the Key (`IconKind::bit`).
    pub hidden: u16,
}

/// Height of the world map's title bar; the map itself is drawn below it.
const MAP_BAR_H: f32 = 26.0;

impl WorldMapView {
    /// Opens the map centred on `around`, or closes it if it is open.
    pub fn toggle(slot: &mut Option<WorldMapView>, around: TilePos) {
        *slot = match slot {
            Some(_) => None,
            None => Some(WorldMapView {
                zoom: 1.0,
                center: vec2(around.x as f32, around.y as f32),
                ..Self::whole()
            }),
        };
    }

    /// The map area of the game view (below the title bar).
    pub fn area() -> Rect {
        let free = frame::layout().free;
        Rect::new(free.x, free.y + MAP_BAR_H, free.w, free.h - MAP_BAR_H)
    }

    /// The zoom at which the whole continent fits the map area.
    pub fn fit_zoom() -> f32 {
        let a = Self::area();
        (a.w / crate::types::MAP_WIDTH as f32).min(a.h / crate::types::SURFACE_H as f32)
    }

    /// The whole continent at once.
    pub fn whole() -> Self {
        Self {
            zoom: Self::fit_zoom(),
            center: Self::world_center(),
            drag_from: None,
            search: None,
            key_open: false,
            hidden: 0,
        }
    }

    /// Toggles between the whole continent and a closer look around `home`.
    pub fn toggle_whole(&mut self, home: Vec2) {
        if self.zoom <= Self::fit_zoom() + 1e-3 {
            self.zoom = 1.0;
            self.center = home;
        } else {
            self.zoom = Self::fit_zoom();
            self.center = Self::world_center();
        }
    }

    fn world_center() -> Vec2 {
        vec2(
            crate::types::MAP_WIDTH as f32 / 2.0,
            crate::types::SURFACE_H as f32 / 2.0,
        )
    }
}

/// Build the world map picture: one pixel per surface tile, objects as darker dots. A
/// tile with a wall on an edge takes the wall's colour, and doors are red.
pub fn build_world_map(world: &World) -> Texture2D {
    let (w, h) = (
        crate::types::MAP_WIDTH as u16,
        crate::types::SURFACE_H as u16,
    );
    let mut img = Image::gen_image_color(w, h, BLACK);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let p = TilePos::new(x, y);
            let edges = world.edges_at(p);
            let (r, g, b) = if edges & driftmoor_core::walls::WALLS != 0 {
                use driftmoor_core::walls::Material;
                let wall = match Material::of(edges) {
                    Material::Timber => crate::world::Terrain::HouseWall,
                    Material::Stone => crate::world::Terrain::CastleWall,
                    Material::Fence => crate::world::Terrain::Fence,
                };
                wall.map_rgb()
            } else {
                world.get_terrain(p).map_rgb()
            };
            img.set_pixel(x as u32, y as u32, Color::from_rgba(r, g, b, 255));
        }
    }
    for o in &world.objects {
        if o.pos.y >= 0 && o.pos.y < h as i32 && o.pos.x >= 0 && o.pos.x < w as i32 {
            let c = match o.kind {
                crate::world::ObjectKind::Transport(_) => Color::from_rgba(120, 220, 255, 255),
                crate::world::ObjectKind::BankBooth => Color::from_rgba(255, 215, 60, 255),
                crate::world::ObjectKind::Well | crate::world::ObjectKind::Fountain(_) => {
                    Color::from_rgba(60, 110, 200, 255)
                }
                crate::world::ObjectKind::Door(..) => Color::from_rgba(230, 40, 25, 255),
                _ => Color::from_rgba(25, 60, 25, 255),
            };
            img.set_pixel(o.pos.x as u32, o.pos.y as u32, c);
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}

/// The full-screen (game view) world map: drag to pan, scroll to zoom, and the
/// "whole map" button (or F) fits the entire continent in view.
pub(super) fn draw_world_map(
    ui: &mut UiState,
    world: &World,
    player_pos: TilePos,
    clue: Option<TilePos>,
    quest: Option<TilePos>,
    quest_icons: Vec<driftmoor_core::map_icons::MapIcon>,
    route: &[TilePos],
    input: &Input,
) {
    let free = frame::layout().free;
    let (mouse, clicked) = (input.mouse, input.left_clicked);
    if ui.world_map_tex.is_none() {
        ui.world_map_tex = Some(build_world_map(world));
    }
    let tex = ui.world_map_tex.clone().unwrap();
    let view = WorldMapView::area();
    let home = vec2(
        player_pos.x as f32,
        player_pos.y.min(crate::types::SURFACE_H - 1) as f32,
    );
    let map = ui.world_map.as_mut().unwrap();
    let min_zoom = WorldMapView::fit_zoom();
    pan_and_zoom(map, view, mouse, min_zoom);
    let (mw, mh) = (
        crate::types::MAP_WIDTH as f32,
        crate::types::SURFACE_H as f32,
    );
    let (zoom, center) = (map.zoom, map.center);
    let to_screen = |p: Vec2| {
        vec2(
            view.x + view.w / 2.0 + (p.x - center.x) * zoom,
            view.y + view.h / 2.0 + (p.y - center.y) * zoom,
        )
    };
    draw_rectangle(
        free.x,
        free.y,
        free.w,
        free.h,
        Color::new(0.08, 0.16, 0.3, 1.0),
    );
    // Only the part of the map that is on screen (all of it when zoomed right out).
    let tl = to_screen(vec2(0.0, 0.0)).max(view.point());
    let br = to_screen(vec2(mw, mh)).min(view.point() + view.size());
    let src_tl = center + (tl - view.center()) / zoom;
    let src_br = center + (br - view.center()) / zoom;
    draw_texture_ex(
        &tex,
        tl.x,
        tl.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(br - tl),
            source: Some(Rect::new(
                src_tl.x,
                src_tl.y,
                src_br.x - src_tl.x,
                src_br.y - src_tl.y,
            )),
            ..Default::default()
        },
    );
    draw_labels(world, view, zoom, &to_screen);
    let mut icons = map_icons::cached(&mut ui.map_icons, world).to_vec();
    icons.extend(quest_icons);
    draw_route(route, view, &to_screen);
    let map = ui.world_map.as_mut().unwrap();
    let on_key =
        map.key_open || Rect::new(view.x, view.y + view.h - 36.0, 72.0, 36.0).contains(mouse);
    let flash = draw_key(map, mouse, clicked);
    draw_icons(&icons, map.hidden, flash, view, zoom, mouse, &to_screen);
    // The carried clue's dig spot.
    if let Some(clue) = clue {
        let at = to_screen(vec2(clue.x as f32 + 0.5, clue.y as f32 + 0.5));
        if view.contains(at) {
            frame::spade(at.x, at.y, 1.4);
        }
    }
    // Quest guidance: an arrow over the step's target (surface only).
    if let Some(q) = quest.filter(|q| q.y < crate::types::SURFACE_H) {
        let at = to_screen(vec2(q.x as f32 + 0.5, q.y as f32 + 0.5));
        if view.contains(at) {
            crate::render::markers::down_arrow(at, crate::render::markers::QUEST_COLOUR);
        }
    }
    // You are here (or, underground, at the way in).
    let me = to_screen(home + vec2(0.5, 0.5));
    if view.contains(me) {
        draw_circle(me.x, me.y, 5.0, BLACK);
        draw_circle(me.x, me.y, 3.5, WHITE);
    }
    // Right-click the map: walk a route there (Set route here), or clear it.
    if input.right_clicked && !input.menu_open && view.contains(mouse) && !on_key {
        let t = center + (mouse - view.center()) / zoom;
        let tile = TilePos::new(t.x.floor() as i32, t.y.floor() as i32);
        let white = WHITE;
        let mut options = vec![MenuOption {
            label: "Set route here".to_string(),
            target_name: String::new(),
            target_color: white,
            target_level: None,
            action: Command::SetRoute(Some(tile)),
        }];
        if !route.is_empty() {
            options.push(MenuOption {
                label: "Clear route".to_string(),
                target_name: String::new(),
                target_color: white,
                target_level: None,
                action: Command::SetRoute(None),
            });
        }
        quantity::open_menu(ui, input, options);
    }
    let (close, whole) = draw_title_bar(mouse, zoom <= min_zoom + 1e-3);
    let map = ui.world_map.as_mut().unwrap();
    if let Some(pos) = draw_search(map, world, &icons, whole, mouse, clicked) {
        map.center = vec2(pos.x as f32 + 0.5, pos.y as f32 + 0.5);
        map.zoom = map.zoom.max(2.0);
        map.search = None;
    }
    if clicked && whole.contains(mouse) {
        map.toggle_whole(home);
    }
    if clicked && close.contains(mouse) {
        ui.world_map = None;
    }
}

/// Wheel zooms and dragging pans; the map is kept in view, and centred when smaller than it.
fn pan_and_zoom(map: &mut WorldMapView, view: Rect, mouse: Vec2, min_zoom: f32) {
    if view.contains(mouse) {
        let wheel = mouse_wheel().1;
        if wheel > 0.0 {
            map.zoom = (map.zoom * 1.5).min(8.0);
        } else if wheel < 0.0 {
            map.zoom = (map.zoom / 1.5).max(min_zoom);
        }
        if is_mouse_button_down(MouseButton::Left) {
            if let Some(from) = map.drag_from {
                map.center -= (mouse - from) / map.zoom;
            }
            map.drag_from = Some(mouse);
        } else {
            map.drag_from = None;
        }
    }
    map.zoom = map.zoom.max(min_zoom);
    let (mw, mh) = (
        crate::types::MAP_WIDTH as f32,
        crate::types::SURFACE_H as f32,
    );
    let half = vec2(view.w, view.h) / (2.0 * map.zoom);
    // Keep the map in view; when it is smaller than the view, centre it.
    map.center.x = if half.x * 2.0 >= mw {
        mw / 2.0
    } else {
        map.center.x.clamp(half.x, mw - half.x)
    };
    map.center.y = if half.y * 2.0 >= mh {
        mh / 2.0
    } else {
        map.center.y.clamp(half.y, mh - half.y)
    };
}

/// Place names, more of them the further in the map is zoomed. Bigger places win: a
/// label that would overlap one already placed is left out.
fn draw_labels(world: &World, view: Rect, zoom: f32, to_screen: &dyn Fn(Vec2) -> Vec2) {
    use crate::worldgen::LabelKind;
    // (rank, name, where, size, colour): rank 0 is a city.
    let mut cands = Vec::new();
    for l in &world.labels {
        let show = match l.kind {
            LabelKind::City => true,
            LabelKind::Town => zoom >= 0.9,
            LabelKind::Area | LabelKind::Dungeon => zoom >= 1.4,
            LabelKind::Boss => zoom >= 2.2,
        };
        if !show || l.pos.y >= crate::types::SURFACE_H {
            continue;
        }
        let p = to_screen(vec2(l.pos.x as f32 + 0.5, l.pos.y as f32 + 0.5));
        if !view.contains(p) {
            continue;
        }
        // Zoomed right out, city names shrink so they don't cover each other.
        let small = zoom < 0.6;
        let (rank, size, col) = match l.kind {
            LabelKind::City => (
                0,
                if small { 14.0 } else { 18.0 },
                Color::new(1.0, 0.95, 0.7, 1.0),
            ),
            LabelKind::Town => (1, 15.0, WHITE),
            LabelKind::Area => (2, 13.0, Color::new(0.85, 0.95, 0.85, 1.0)),
            LabelKind::Dungeon => (3, 13.0, Color::new(1.0, 0.75, 0.5, 1.0)),
            LabelKind::Boss => (4, 12.0, Color::new(1.0, 0.45, 0.4, 1.0)),
        };
        // Overlap is judged at the size the text is really drawn at.
        let (w, px) = (font::measure(l.name, size), font::snap_size(size));
        let r = Rect::new(p.x - w / 2.0, p.y - px * 0.75, w, px);
        // Whole labels only: the interface sits right beside the map in Resizable.
        if !view.contains(r.point()) || !view.contains(r.point() + r.size()) {
            continue;
        }
        cands.push((rank, r, l.name, size, col));
    }
    let rects: Vec<(u8, Rect)> = cands.iter().map(|c| (c.0, c.1)).collect();
    for i in place_labels(&rects) {
        let (_, r, name, size, col) = cands[i];
        let y = r.y + font::snap_size(size) * 0.75;
        font::hard_shadow_text(name, r.x, y, size, col);
    }
}

/// Which labels to draw: by rank (lowest first, ties in list order), skipping any that
/// would overlap one already placed (with a little room round each).
fn place_labels(labels: &[(u8, Rect)]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..labels.len()).collect();
    order.sort_by_key(|&i| labels[i].0);
    let mut placed: Vec<Rect> = Vec::new();
    let mut out = Vec::new();
    for i in order {
        let r = labels[i].1;
        let padded = Rect::new(r.x - 3.0, r.y - 2.0, r.w + 6.0, r.h + 4.0);
        if placed.iter().all(|p| !p.overlaps(&padded)) {
            placed.push(r);
            out.push(i);
        }
    }
    out
}

#[cfg(test)]
mod label_tests {
    use super::*;

    #[test]
    fn bigger_places_win_overlaps() {
        let labels = [
            (2, Rect::new(10.0, 10.0, 60.0, 13.0)),  // an area
            (0, Rect::new(20.0, 12.0, 80.0, 18.0)),  // a city on top of it
            (1, Rect::new(200.0, 10.0, 50.0, 15.0)), // a town well away
        ];
        let mut shown = place_labels(&labels);
        shown.sort();
        assert_eq!(shown, vec![1, 2]);
    }
}

/// The bar across the top with its "whole map" and close buttons; returns their rectangles.
fn draw_title_bar(mouse: Vec2, showing_all: bool) -> (Rect, Rect) {
    let free = frame::layout().free;
    draw_rectangle(
        free.x,
        free.y,
        free.w,
        MAP_BAR_H,
        Color::new(0.08, 0.06, 0.04, 1.0),
    );
    text("World map", free.x + 8.0, free.y + 18.0, 16.0, HIGHLIGHT);
    let close = Rect::new(free.x + free.w - 30.0, free.y + 2.0, 26.0, 22.0);
    frame::button(
        close.x,
        close.y,
        close.w,
        close.h,
        false,
        close.contains(mouse),
    );
    centered("x", close.x + close.w / 2.0, close.y + 16.0, 20.0, INK);
    let whole = Rect::new(close.x - 128.0, close.y, 124.0, 22.0);
    frame::button(
        whole.x,
        whole.y,
        whole.w,
        whole.h,
        showing_all,
        whole.contains(mouse),
    );
    centered(
        if showing_all {
            "zoom back (F)"
        } else {
            "whole map (F)"
        },
        whole.x + whole.w / 2.0,
        whole.y + 16.0,
        16.0,
        INK,
    );
    (close, whole)
}

/// Icons smaller than this many pixels across are not drawn (unless flashed by the Key).
const ICON_MIN_ZOOM: f32 = 0.9;

/// The map icons in view, minus kinds switched off in the Key. The kind hovered in the Key
/// flashes, at any zoom. Hovering an icon names it.
fn draw_icons(
    icons: &[driftmoor_core::map_icons::MapIcon],
    hidden: u16,
    flash: Option<driftmoor_core::map_icons::IconKind>,
    view: Rect,
    zoom: f32,
    mouse: Vec2,
    to_screen: &dyn Fn(Vec2) -> Vec2,
) {
    let r = (zoom * 3.0).clamp(5.0, 8.0);
    let blink = (get_time() * 6.0).sin() > 0.0;
    let mut hovered = None;
    for icon in icons {
        let flashing = flash == Some(icon.kind);
        let shown = icon.kind.bit() & hidden == 0 && zoom >= ICON_MIN_ZOOM;
        if icon.pos.y >= crate::types::SURFACE_H || !(shown || flashing) {
            continue;
        }
        let at = to_screen(vec2(icon.pos.x as f32 + 0.5, icon.pos.y as f32 + 0.5));
        if !view.contains(at - Vec2::splat(r)) || !view.contains(at + Vec2::splat(r)) {
            continue;
        }
        if flashing && blink {
            draw_circle_lines(at.x, at.y, r + 4.0, 2.0, WHITE);
        }
        map_icons::draw_icon(icon.kind, icon.quest, at, r);
        if at.distance(mouse) <= r + 1.0 {
            hovered = Some((icon, at));
        }
    }
    if let Some((icon, at)) = hovered {
        let label = match icon.quest {
            Some(q) => format!("{} ({})", icon.name, quest_status_word(q)),
            None => icon.name.clone(),
        };
        let w = font::measure(&label, 15.0) + 10.0;
        let x = (at.x + 10.0).min(view.x + view.w - w - 2.0);
        let y = (at.y - 24.0).max(view.y + 2.0);
        draw_rectangle(x, y, w, 20.0, Color::new(0.05, 0.04, 0.03, 0.9));
        draw_rectangle_lines(x, y, w, 20.0, 1.0, BRASS_DARK);
        text(&label, x + 5.0, y + 15.0, 15.0, WHITE);
    }
}

fn quest_status_word(q: crate::quests::QuestStatus) -> &'static str {
    match q {
        crate::quests::QuestStatus::NotStarted => "not started",
        crate::quests::QuestStatus::InProgress => "in progress",
        crate::quests::QuestStatus::Completed => "complete",
    }
}

/// The Key button at the bottom left and, when open, a line per icon kind: click one to
/// show or hide it. Returns the kind under the mouse, which flashes on the map.
fn draw_key(
    map: &mut WorldMapView,
    mouse: Vec2,
    clicked: bool,
) -> Option<driftmoor_core::map_icons::IconKind> {
    use driftmoor_core::map_icons::IconKind;
    let view = WorldMapView::area();
    let button = Rect::new(view.x + 6.0, view.y + view.h - 30.0, 60.0, 24.0);
    frame::button(
        button.x,
        button.y,
        button.w,
        button.h,
        map.key_open,
        button.contains(mouse),
    );
    centered("Key", button.x + button.w / 2.0, button.y + 17.0, 16.0, INK);
    if clicked && button.contains(mouse) {
        map.key_open = !map.key_open;
    }
    if !map.key_open {
        return None;
    }
    let (row_h, w) = (22.0, 170.0);
    let h = 8.0 + IconKind::ALL.len() as f32 * row_h;
    let panel = Rect::new(button.x, button.y - 6.0 - h, w, h);
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        Color::new(0.08, 0.06, 0.04, 0.92),
    );
    draw_rectangle_lines(panel.x, panel.y, panel.w, panel.h, 1.5, BRASS_DARK);
    let mut flash = None;
    for (i, kind) in IconKind::ALL.into_iter().enumerate() {
        let row = Rect::new(
            panel.x + 4.0,
            panel.y + 4.0 + i as f32 * row_h,
            w - 8.0,
            row_h,
        );
        let on = kind.bit() & map.hidden == 0;
        if row.contains(mouse) {
            draw_rectangle(row.x, row.y, row.w, row.h, Color::new(1.0, 1.0, 1.0, 0.08));
            flash = Some(kind);
            if clicked {
                map.hidden ^= kind.bit();
            }
        }
        let quest = (kind == IconKind::Quest).then_some(crate::quests::QuestStatus::NotStarted);
        map_icons::draw_icon(kind, quest, vec2(row.x + 11.0, row.y + row_h / 2.0), 7.0);
        let col = if on {
            WHITE
        } else {
            Color::new(0.5, 0.5, 0.5, 1.0)
        };
        text(kind.label(), row.x + 24.0, row.y + 16.0, 15.0, col);
    }
    flash
}

/// The search box in the title bar, left of `whole`: click it to type a place, shop or
/// station; matches are listed under it. Enter or a click on a match returns where it is.
fn draw_search(
    map: &mut WorldMapView,
    world: &World,
    icons: &[driftmoor_core::map_icons::MapIcon],
    whole: Rect,
    mouse: Vec2,
    clicked: bool,
) -> Option<TilePos> {
    let bx = Rect::new(whole.x - 196.0, whole.y, 190.0, 22.0);
    draw_rectangle(bx.x, bx.y, bx.w, bx.h, Color::new(0.16, 0.13, 0.1, 1.0));
    draw_rectangle_lines(bx.x, bx.y, bx.w, bx.h, 1.0, BRASS_DARK);
    if clicked && bx.contains(mouse) && map.search.is_none() {
        map.search = Some(String::new());
    }
    let Some(query) = map.search.clone() else {
        text(
            "Search...",
            bx.x + 6.0,
            bx.y + 16.0,
            15.0,
            Color::new(0.6, 0.55, 0.45, 1.0),
        );
        return None;
    };
    let caret = if (get_time() * 2.0).fract() < 0.5 {
        "|"
    } else {
        ""
    };
    text(
        &format!("{query}{caret}"),
        bx.x + 6.0,
        bx.y + 16.0,
        15.0,
        WHITE,
    );
    let found = driftmoor_core::map_icons::search(world, icons, &query, 8);
    if is_key_pressed(KeyCode::Enter) {
        return found.first().map(|(_, p)| *p);
    }
    for (i, (name, pos)) in found.iter().enumerate() {
        let r = Rect::new(bx.x, bx.y + bx.h + 2.0 + i as f32 * 22.0, 260.0, 22.0);
        let over = r.contains(mouse);
        let bg = if over { 0.22 } else { 0.1 };
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            Color::new(bg, bg * 0.85, bg * 0.6, 0.95),
        );
        text(
            name,
            r.x + 6.0,
            r.y + 16.0,
            15.0,
            if over { HIGHLIGHT } else { WHITE },
        );
        if over && clicked {
            return Some(*pos);
        }
    }
    None
}

/// The route guide's way ahead: a dotted line on the map, ringed at the goal.
fn draw_route(route: &[TilePos], view: Rect, to_screen: &dyn Fn(Vec2) -> Vec2) {
    let Some(goal) = route.last() else {
        return;
    };
    let col = Color::new(1.0, 0.85, 0.25, 1.0);
    let at = |p: &TilePos| to_screen(vec2(p.x as f32 + 0.5, p.y as f32 + 0.5));
    let mut last: Option<Vec2> = None;
    for p in route.iter().filter(|p| p.y < crate::types::SURFACE_H) {
        let s = at(p);
        // A dot every few pixels however far the map is zoomed.
        if last.is_some_and(|l| l.distance(s) < 5.0) || !view.contains(s) {
            continue;
        }
        draw_circle(s.x, s.y, 2.2, BLACK);
        draw_circle(s.x, s.y, 1.5, col);
        last = Some(s);
    }
    let g = at(goal);
    if view.contains(g) {
        draw_circle_lines(g.x, g.y, 6.0, 2.0, col);
    }
}
