//! Where the game view and each part of the interface sit in the window, for the two game
//! client layouts (see `docs/adr/0003-client-layout.md`).
//!
//! The interface is designed once, at the fixed frame's size (`FRAME_W` x `FRAME_H`): the
//! private constants below are those design positions. A `Layout` places three clusters
//! of it in the window by an offset each, and never scales them:
//! - the minimap cluster (compass, minimap, orbs, world map globe),
//! - the side cluster (both tab rows and the side panel),
//! - the chat cluster (chat box and filter buttons).
//!
//! Fixed keeps the frame whole and centres it in a bigger window. Resizable fills the
//! window with the game view and pins the minimap to the top-right corner, the side panel
//! to the bottom-right and the chat to the bottom-left, as OSRS's resizable mode does.
//! https://oldschool.runescape.wiki/w/Update:Resizable_Mode
//!
//! Pure: `layout` only does arithmetic, so the tests below can check every arrangement.
//! The interface reads the current one through `frame::layout()`.

use macroquad::math::{Rect, Vec2, vec2};

/// The fixed frame's size, which is also the smallest window the interface fits.
pub const FRAME_W: f32 = 1020.0;
pub const FRAME_H: f32 = 671.0;
/// Sizes of the interface parts (the same in every layout).
pub const CHAT_W: f32 = 674.0;
pub const CHAT_H: f32 = 174.0;
pub const FILTER_H: f32 = 28.0;
pub const SIDE_W: f32 = 320.0;
pub const MAP_R: f32 = 88.0;
pub const TAB_H: f32 = 46.0;
pub const PANEL_H: f32 = 351.0;
/// The usable width inside the side panel.
pub const PANEL_INNER_W: f32 = 246.0;

// Design positions inside the fixed frame. Use the `Layout` methods, which add the offset
// of the cluster each belongs to.
const VIEW: Rect = Rect::new(5.0, 5.0, 683.0, 445.0);
const CHAT_X: f32 = 9.0;
const CHAT_Y: f32 = 459.0;
/// The filter buttons' row starts at this x, under the chat box.
const FILTER_X: f32 = 2.0;
const FILTER_Y: f32 = 640.0;
const SIDE_X: f32 = 696.0;
const MAP_C: Vec2 = vec2(864.0, 108.0);
const COMPASS: Vec2 = vec2(750.0, 28.0);
/// Hitpoints, Prayer, run energy and special attack orbs.
const ORBS: [Vec2; 4] = [
    vec2(744.0, 78.0),
    vec2(744.0, 120.0),
    vec2(758.0, 162.0),
    vec2(784.0, 200.0),
];
/// The world map globe at the minimap's bottom right.
const GLOBE: Vec2 = vec2(934.0, 182.0);
const TOP_TABS_Y: f32 = 224.0;
const PANEL_Y: f32 = TOP_TABS_Y + TAB_H;
const BOTTOM_TABS_Y: f32 = PANEL_Y + PANEL_H;
const PANEL_INNER_X: f32 = 733.0;
/// Each cluster's whole area, brass rims included.
const MAP_CLUSTER: Rect = Rect::new(SIDE_X - 3.0, 0.0, FRAME_W - SIDE_X + 3.0, TOP_TABS_Y - 3.0);
const SIDE_CLUSTER: Rect = Rect::new(
    SIDE_X - 3.0,
    TOP_TABS_Y - 3.0,
    FRAME_W - SIDE_X + 3.0,
    FRAME_H - TOP_TABS_Y + 3.0,
);
const CHAT_CLUSTER: Rect = Rect::new(0.0, CHAT_Y - 3.0, SIDE_X - 3.0, FRAME_H - CHAT_Y + 3.0);

/// How the window is arranged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The classic frame at its design size.
    Fixed,
    /// The game view fills the window; the interface sits over it in the corners.
    Resizable,
    /// The game view fills the window and no interface is drawn (demo banner art).
    Bare,
}

/// Where everything is this frame. Build one with `layout`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub mode: Mode,
    /// The window, at least the fixed frame's size.
    pub screen: Rect,
    /// Where the 3D game view is drawn.
    pub view: Rect,
    /// The wooden frame, in Fixed.
    pub framed: Option<Rect>,
    /// The part of the view no interface covers: windows, the world map and the overlays
    /// (tracker, XP drops, infoboxes) go here.
    pub free: Rect,
    /// How far each cluster sits from its spot in the fixed frame.
    map: Vec2,
    side: Vec2,
    chat: Vec2,
}

/// The arrangement for `mode` in a window of `sw` x `sh` (clamped to the fixed size).
pub fn layout(mode: Mode, sw: f32, sh: f32) -> Layout {
    let (sw, sh) = (sw.max(FRAME_W), sh.max(FRAME_H));
    let screen = Rect::new(0.0, 0.0, sw, sh);
    match mode {
        Mode::Fixed => {
            // Whole pixels, so text and lines stay sharp; at the fixed size this is zero.
            let o = vec2(
                ((sw - FRAME_W) / 2.0).floor(),
                ((sh - FRAME_H) / 2.0).floor(),
            );
            Layout {
                mode,
                screen,
                view: VIEW.offset(o),
                framed: Some(Rect::new(o.x, o.y, FRAME_W, FRAME_H)),
                free: VIEW.offset(o),
                map: o,
                side: o,
                chat: o,
            }
        }
        Mode::Resizable | Mode::Bare => {
            let (dx, dy) = (sw - FRAME_W, sh - FRAME_H);
            Layout {
                mode,
                screen,
                view: screen,
                framed: None,
                free: if mode == Mode::Bare {
                    screen
                } else {
                    Rect::new(VIEW.x, VIEW.y, VIEW.w + dx, VIEW.h + dy)
                },
                map: vec2(dx, 0.0),
                side: vec2(dx, dy),
                chat: vec2(0.0, dy),
            }
        }
    }
}

impl Default for Layout {
    fn default() -> Self {
        layout(Mode::Fixed, FRAME_W, FRAME_H)
    }
}

impl Layout {
    pub fn chat_x(&self) -> f32 {
        CHAT_X + self.chat.x
    }
    pub fn chat_y(&self) -> f32 {
        CHAT_Y + self.chat.y
    }
    pub fn chat(&self) -> Rect {
        Rect::new(self.chat_x(), self.chat_y(), CHAT_W, CHAT_H)
    }
    /// Where the chat filter buttons' row starts (left edge, top).
    pub fn filter_row(&self) -> Vec2 {
        vec2(FILTER_X, FILTER_Y) + self.chat
    }
    /// The width the filter row is split over.
    pub fn filter_row_w(&self) -> f32 {
        VIEW.x * 2.0 + VIEW.w
    }
    /// The side column's left edge (tab rows and side panel).
    pub fn side_x(&self) -> f32 {
        SIDE_X + self.side.x
    }
    pub fn top_tabs_y(&self) -> f32 {
        TOP_TABS_Y + self.side.y
    }
    pub fn panel_y(&self) -> f32 {
        PANEL_Y + self.side.y
    }
    pub fn bottom_tabs_y(&self) -> f32 {
        BOTTOM_TABS_Y + self.side.y
    }
    pub fn panel_inner_x(&self) -> f32 {
        PANEL_INNER_X + self.side.x
    }
    pub fn map_center(&self) -> Vec2 {
        MAP_C + self.map
    }
    pub fn compass(&self) -> Vec2 {
        COMPASS + self.map
    }
    /// The centre of status orb `i`: 0 Hitpoints, 1 Prayer, 2 run energy, 3 special attack.
    pub fn orb(&self, i: usize) -> Vec2 {
        ORBS[i] + self.map
    }
    /// The world map globe's centre.
    pub fn globe(&self) -> Vec2 {
        GLOBE + self.map
    }
    /// The areas the interface covers: minimap cluster, side cluster, chat cluster (none
    /// in a bare frame).
    pub fn hud_rects(&self) -> Vec<Rect> {
        if self.mode == Mode::Bare {
            return Vec::new();
        }
        vec![
            MAP_CLUSTER.offset(self.map),
            SIDE_CLUSTER.offset(self.side),
            CHAT_CLUSTER.offset(self.chat),
        ]
    }
    /// True over a part of the interface, so a click there is not a click on the world.
    pub fn over_hud(&self, p: Vec2) -> bool {
        self.hud_rects().iter().any(|r| r.contains(p))
    }
    /// True where a click or a wheel turn reaches the game world.
    pub fn in_view(&self, p: Vec2) -> bool {
        self.view.contains(p) && !self.over_hud(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Overlap with some area (touching edges do not count).
    fn overlap(a: Rect, b: Rect) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }

    #[test]
    fn fixed_at_the_frame_size_is_the_classic_frame() {
        let l = layout(Mode::Fixed, FRAME_W, FRAME_H);
        assert_eq!(l, Layout::default());
        assert_eq!(l.view, Rect::new(5.0, 5.0, 683.0, 445.0));
        assert_eq!(l.free, l.view);
        assert_eq!(l.framed, Some(Rect::new(0.0, 0.0, FRAME_W, FRAME_H)));
        assert_eq!((l.chat_x(), l.chat_y()), (9.0, 459.0));
        assert_eq!(l.filter_row(), vec2(2.0, 640.0));
        assert_eq!(l.side_x(), 696.0);
        assert_eq!(l.top_tabs_y(), 224.0);
        assert_eq!(l.panel_y(), 270.0);
        assert_eq!(l.bottom_tabs_y(), 621.0);
        assert_eq!(l.panel_inner_x(), 733.0);
        assert_eq!(l.map_center(), vec2(864.0, 108.0));
        assert_eq!(l.compass(), vec2(750.0, 28.0));
        assert_eq!(l.orb(0), vec2(744.0, 78.0));
        assert_eq!(l.orb(1), vec2(744.0, 120.0));
        assert_eq!(l.orb(2), vec2(758.0, 162.0));
        assert_eq!(l.orb(3), vec2(784.0, 200.0));
        assert_eq!(l.globe(), vec2(934.0, 182.0));
        // The interface never sits on the view.
        for r in l.hud_rects() {
            assert!(!overlap(r, l.view), "{r:?}");
        }
    }

    #[test]
    fn fixed_in_a_bigger_window_is_centred_on_whole_pixels() {
        let l = layout(Mode::Fixed, 1600.0, 1000.0);
        let o = vec2(290.0, 164.0);
        assert_eq!(l.framed, Some(Rect::new(o.x, o.y, FRAME_W, FRAME_H)));
        assert_eq!(l.view, Rect::new(5.0 + o.x, 5.0 + o.y, 683.0, 445.0));
        assert_eq!(l.map_center(), vec2(864.0, 108.0) + o);
        assert_eq!(l.chat_y(), 459.0 + o.y);
        assert_eq!(l.side_x(), 696.0 + o.x);
        let odd = layout(Mode::Fixed, 1021.0, 672.0);
        assert_eq!(odd.view, layout(Mode::Fixed, FRAME_W, FRAME_H).view);
    }

    #[test]
    fn resizable_fills_the_window_and_pins_the_interface_to_its_corners() {
        let (sw, sh) = (1600.0, 900.0);
        let l = layout(Mode::Resizable, sw, sh);
        assert_eq!(l.view, Rect::new(0.0, 0.0, sw, sh));
        assert_eq!(l.framed, None);
        let [map, side, chat] = l.hud_rects()[..] else {
            panic!("three clusters")
        };
        // Minimap top-right, side panel bottom-right, chat bottom-left.
        assert_eq!((map.right(), map.top()), (sw, 0.0));
        assert_eq!((side.right(), side.bottom()), (sw, sh));
        assert_eq!((chat.left(), chat.bottom()), (0.0, sh));
        assert_eq!(l.map_center(), vec2(864.0 + 580.0, 108.0));
        assert_eq!(l.panel_y(), 270.0 + 229.0);
        assert_eq!(l.chat_x(), 9.0);
        // The clusters keep their size and apart from each other; the free area is clear.
        assert_eq!(side.size(), SIDE_CLUSTER.size());
        for (i, a) in l.hud_rects().iter().enumerate() {
            assert!(!overlap(*a, l.free), "{a:?} covers the free area");
            for b in &l.hud_rects()[i + 1..] {
                assert!(!overlap(*a, *b), "{a:?} and {b:?}");
            }
        }
        assert!(l.free.w > 1200.0 && l.free.h > 600.0);
    }

    #[test]
    fn resizable_at_the_smallest_size_matches_the_fixed_arrangement() {
        let r = layout(Mode::Resizable, FRAME_W, FRAME_H);
        let f = layout(Mode::Fixed, FRAME_W, FRAME_H);
        assert_eq!(r.free, f.view);
        assert_eq!(r.hud_rects(), f.hud_rects());
        assert_eq!(
            (r.map_center(), r.panel_y(), r.chat_y()),
            (f.map_center(), f.panel_y(), f.chat_y())
        );
    }

    #[test]
    fn a_window_below_the_smallest_size_is_laid_out_at_it() {
        for mode in [Mode::Fixed, Mode::Resizable] {
            assert_eq!(layout(mode, 640.0, 480.0), layout(mode, FRAME_W, FRAME_H));
        }
    }

    #[test]
    fn clicks_on_the_interface_do_not_reach_the_world() {
        let l = layout(Mode::Resizable, 1600.0, 1000.0);
        let inventory = vec2(l.panel_inner_x() + 20.0, l.panel_y() + 20.0);
        assert!(l.over_hud(inventory) && !l.in_view(inventory));
        for p in [
            l.map_center(),
            l.orb(3),
            l.globe(),
            l.compass(),
            vec2(l.chat_x() + 50.0, l.chat_y() + 50.0),
        ] {
            assert!(!l.in_view(p), "{p:?}");
        }
        let middle = l.free.center();
        assert!(!l.over_hud(middle) && l.in_view(middle));
        // Bare has no interface: the whole window is the world.
        let bare = layout(Mode::Bare, FRAME_W, FRAME_H);
        assert!(bare.in_view(vec2(900.0, 600.0)));
    }
}
