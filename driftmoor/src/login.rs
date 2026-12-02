//! The login screen: pick a saved character, create a new one, or delete one.

use crate::frame::{self, BRASS, FRAME_H, FRAME_W, HIGHLIGHT, INK, SLATE_DARK, SLATE_LIGHT};
use crate::save::{self, MAX_NAME_LEN, ProfileSummary, SaveData};
use crate::world::World;
use macroquad::prelude::*;

/// Character rows visible at once (the wheel scrolls the rest).
const VISIBLE_ROWS: usize = 6;

pub enum LoginChoice {
    /// Play this character; `data` is None for a new one.
    Play { name: String, data: Option<SaveData> },
}

enum Mode {
    List,
    NewName { input: String, error: Option<String> },
    ConfirmDelete(String),
}

pub struct LoginScreen {
    profiles: Vec<ProfileSummary>,
    mode: Mode,
    scroll: usize,
    message: Option<String>,
}

/// Text at whole pixels: the default font smears thin letters at fractional positions.
fn sharp_text(t: &str, x: f32, y: f32, size: f32, col: Color) {
    draw_text(t, x.round(), y.round(), size, col);
}

fn text(t: &str, x: f32, y: f32, size: f32, col: Color) {
    sharp_text(t, x + 1.0, y + 1.0, size, Color::new(0.0, 0.0, 0.0, 0.75));
    sharp_text(t, x, y, size, col);
}

fn centered(t: &str, cx: f32, y: f32, size: f32, col: Color) {
    let w = measure_text(t, None, size as u16, 1.0).width;
    text(t, cx - w / 2.0, y, size, col);
}

fn button(label: &str, r: Rect, mouse: Vec2, clicked: bool) -> bool {
    let hover = r.contains(mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, frame::BRASS_DARK);
    centered(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 6.0, 18.0, if hover { HIGHLIGHT } else { INK });
    hover && clicked
}

fn played_ago(secs: Option<u64>) -> String {
    match secs {
        None => String::new(),
        Some(s) if s < 120 => "played just now".to_string(),
        Some(s) if s < 7200 => format!("played {} minutes ago", s / 60),
        Some(s) if s < 172_800 => format!("played {} hours ago", s / 3600),
        Some(s) => format!("played {} days ago", s / 86_400),
    }
}

impl LoginScreen {
    pub fn new() -> Self {
        let mut s = Self {
            profiles: Vec::new(),
            mode: Mode::List,
            scroll: 0,
            message: None,
        };
        s.reload();
        if s.profiles.is_empty() {
            // Nothing to choose from: go straight to naming a character.
            s.mode = Mode::NewName { input: String::new(), error: None };
        }
        s
    }

    fn reload(&mut self) {
        self.profiles = save::list_profiles();
        self.scroll = self.scroll.min(self.profiles.len().saturating_sub(VISIBLE_ROWS));
    }

    /// For the visual tour: show the name box with some text typed in.
    pub fn show_new_name(&mut self, input: &str, error: Option<&str>) {
        self.mode = Mode::NewName { input: input.to_string(), error: error.map(str::to_string) };
    }

    /// For the visual tour: show the delete confirmation for the first character.
    pub fn show_delete_confirm(&mut self) {
        if let Some(p) = self.profiles.first() {
            self.mode = Mode::ConfirmDelete(p.name.clone());
        }
    }

    pub fn show_list(&mut self) {
        self.reload();
        self.mode = Mode::List;
    }

    /// Draws the screen and handles input for one frame.
    pub fn frame(&mut self, world: &World, map_tex: &mut Option<Texture2D>) -> Option<LoginChoice> {
        let mouse = Vec2::from(mouse_position());
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        draw_background(world, map_tex);

        // Title.
        let t = "DRIFTMOOR";
        let size = 64.0;
        let w = measure_text(t, None, size as u16, 1.0).width;
        sharp_text(t, (FRAME_W - w) / 2.0 + 3.0, 86.0 + 3.0, size, Color::new(0.0, 0.0, 0.0, 0.8));
        sharp_text(t, (FRAME_W - w) / 2.0, 86.0, size, Color::new(1.0, 0.82, 0.3, 1.0));
        centered("A tale of skill and adventure", FRAME_W / 2.0, 114.0, 18.0, INK);

        let panel = Rect::new((FRAME_W - 460.0) / 2.0, 140.0, 460.0, 440.0);
        frame::wood(panel.x - 6.0, panel.y - 6.0, panel.w + 12.0, panel.h + 12.0);
        frame::brass_border(panel.x - 6.0, panel.y - 6.0, panel.w + 12.0, panel.h + 12.0);
        frame::slate(panel.x + 6.0, panel.y + 40.0, panel.w - 12.0, panel.h - 46.0);

        let mut choice = None;
        let mut next_mode = None;
        match &mut self.mode {
            Mode::List => {
                centered("Choose your character", panel.x + panel.w / 2.0, panel.y + 27.0, 22.0, HIGHLIGHT);
                let list_y = panel.y + 52.0;
                let row_h = 50.0;
                if !self.profiles.is_empty() {
                    centered(
                        "Click a character to log in",
                        panel.x + panel.w / 2.0,
                        panel.y + panel.h - 62.0,
                        15.0,
                        INK,
                    );
                }
                if self.profiles.is_empty() {
                    centered("No characters yet.", panel.x + panel.w / 2.0, list_y + 60.0, 18.0, INK);
                    centered("Create one to begin your adventure.", panel.x + panel.w / 2.0, list_y + 84.0, 18.0, INK);
                }
                let wheel = mouse_wheel().1;
                if wheel < -0.1 && self.scroll + VISIBLE_ROWS < self.profiles.len() {
                    self.scroll += 1;
                } else if wheel > 0.1 && self.scroll > 0 {
                    self.scroll -= 1;
                }
                for (i, p) in self.profiles.iter().enumerate().skip(self.scroll).take(VISIBLE_ROWS) {
                    let y = list_y + (i - self.scroll) as f32 * row_h;
                    let row = Rect::new(panel.x + 16.0, y, panel.w - 32.0, row_h - 6.0);
                    let del = Rect::new(row.x + row.w - 74.0, y + 10.0, 64.0, 24.0);
                    let over_del = del.contains(mouse);
                    let hover = row.contains(mouse) && !over_del;
                    draw_rectangle(row.x, row.y, row.w, row.h, if hover { SLATE_LIGHT } else { SLATE_DARK });
                    draw_rectangle_lines(row.x, row.y, row.w, row.h, 1.0, if hover { BRASS } else { frame::BRASS_DARK });
                    text(&p.name, row.x + 12.0, y + 21.0, 22.0, HIGHLIGHT);
                    let info = format!(
                        "Combat {}  -  Total level {}   {}",
                        p.combat_level,
                        p.total_level,
                        played_ago(p.age_secs)
                    );
                    text(&info, row.x + 12.0, y + 38.0, 14.0, INK);
                    frame::button(del.x, del.y, del.w, del.h, false, over_del);
                    centered("Delete", del.x + del.w / 2.0, del.y + 17.0, 15.0, Color::new(1.0, 0.55, 0.45, 1.0));
                    if clicked && over_del {
                        next_mode = Some(Mode::ConfirmDelete(p.name.clone()));
                    } else if clicked && hover {
                        match save::load_profile(&p.name) {
                            Ok(data) => {
                                choice = Some(LoginChoice::Play { name: p.name.clone(), data: Some(data) })
                            }
                            Err(e) => self.message = Some(format!("Couldn't load {}: {}", p.name, e)),
                        }
                    }
                }
                if self.profiles.len() > VISIBLE_ROWS {
                    centered(
                        &format!("Scroll for more ({} characters)", self.profiles.len()),
                        panel.x + panel.w / 2.0,
                        list_y + VISIBLE_ROWS as f32 * row_h + 4.0,
                        14.0,
                        INK,
                    );
                }
                let by = panel.y + panel.h - 50.0;
                if button("New character", Rect::new(panel.x + panel.w / 2.0 - 100.0, by, 200.0, 34.0), mouse, clicked) {
                    next_mode = Some(Mode::NewName { input: String::new(), error: None });
                    self.message = None;
                }
            }
            Mode::NewName { input, error } => {
                centered("Create a new character", panel.x + panel.w / 2.0, panel.y + 27.0, 22.0, HIGHLIGHT);
                text("Character name:", panel.x + 40.0, panel.y + 100.0, 18.0, INK);
                while let Some(c) = get_char_pressed() {
                    if (c.is_ascii_alphanumeric() || c == ' ') && input.chars().count() < MAX_NAME_LEN {
                        input.push(c);
                        *error = None;
                    } else if !c.is_control() {
                        *error = Some("Use only letters, digits and spaces.".to_string());
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    input.pop();
                    *error = None;
                }
                let bx = Rect::new(panel.x + 40.0, panel.y + 112.0, panel.w - 80.0, 38.0);
                draw_rectangle(bx.x, bx.y, bx.w, bx.h, Color::new(0.06, 0.06, 0.06, 1.0));
                draw_rectangle_lines(bx.x, bx.y, bx.w, bx.h, 2.0, BRASS);
                let cursor = if (get_time() * 2.0) as i64 % 2 == 0 { "|" } else { "" };
                text(&format!("{}{}", input, cursor), bx.x + 10.0, bx.y + 27.0, 26.0, Color::new(1.0, 1.0, 0.6, 1.0));
                text(
                    &format!("{}/{} - letters, digits and spaces", input.chars().count(), MAX_NAME_LEN),
                    bx.x,
                    bx.y + 60.0,
                    15.0,
                    INK,
                );
                if let Some(e) = error {
                    text(e, bx.x, bx.y + 86.0, 17.0, Color::new(1.0, 0.45, 0.35, 1.0));
                }
                centered(
                    "You start in Millbrook at level 1 with a starter kit.",
                    panel.x + panel.w / 2.0,
                    panel.y + 260.0,
                    16.0,
                    INK,
                );
                let by = panel.y + panel.h - 50.0;
                let create = button("Create", Rect::new(panel.x + panel.w / 2.0 + 10.0, by, 140.0, 34.0), mouse, clicked)
                    || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::KpEnter);
                let back = !self.profiles.is_empty()
                    && (button("Back", Rect::new(panel.x + panel.w / 2.0 - 150.0, by, 140.0, 34.0), mouse, clicked)
                        || is_key_pressed(KeyCode::Escape));
                if create {
                    let existing: Vec<String> = self.profiles.iter().map(|p| p.name.clone()).collect();
                    // A file left behind by another tool also counts as taken.
                    match save::validate_new_name(input, &existing) {
                        Ok(name) if save::profile_path(&name).exists() => {
                            *error = Some(format!("A character called {} already exists.", name))
                        }
                        Ok(name) => choice = Some(LoginChoice::Play { name, data: None }),
                        Err(e) => *error = Some(e),
                    }
                } else if back {
                    next_mode = Some(Mode::List);
                }
            }
            Mode::ConfirmDelete(name) => {
                centered("Delete character", panel.x + panel.w / 2.0, panel.y + 27.0, 22.0, HIGHLIGHT);
                centered(&format!("Really delete {}?", name), panel.x + panel.w / 2.0, panel.y + 140.0, 24.0, INK);
                centered(
                    "Their skills, items and bank will be lost for good.",
                    panel.x + panel.w / 2.0,
                    panel.y + 172.0,
                    17.0,
                    Color::new(1.0, 0.55, 0.45, 1.0),
                );
                let by = panel.y + panel.h - 50.0;
                if button("Delete", Rect::new(panel.x + panel.w / 2.0 + 10.0, by, 140.0, 34.0), mouse, clicked) {
                    self.message = match save::delete_profile(name) {
                        Ok(()) => Some(format!("{} was deleted.", name)),
                        Err(e) => Some(format!("Couldn't delete {}: {}", name, e)),
                    };
                    next_mode = Some(Mode::List);
                } else if button("Cancel", Rect::new(panel.x + panel.w / 2.0 - 150.0, by, 140.0, 34.0), mouse, clicked)
                    || is_key_pressed(KeyCode::Escape)
                {
                    next_mode = Some(Mode::List);
                }
            }
        }
        if let Some(m) = next_mode {
            let to_list = matches!(m, Mode::List);
            self.mode = m;
            if to_list {
                self.reload();
                if self.profiles.is_empty() {
                    self.mode = Mode::NewName { input: String::new(), error: None };
                }
            }
        }
        if let Some(msg) = &self.message {
            centered(msg, FRAME_W / 2.0, panel.y + panel.h + 30.0, 18.0, HIGHLIGHT);
        }
        centered(
            &format!("Characters are saved in {}", save::profiles_dir().display()),
            FRAME_W / 2.0,
            FRAME_H - 12.0,
            14.0,
            Color::new(0.85, 0.85, 0.8, 0.8),
        );
        choice
    }
}

/// The continent around Millbrook, darkened, behind the login box.
fn draw_background(world: &World, map_tex: &mut Option<Texture2D>) {
    clear_background(Color::from_rgba(20, 16, 12, 255));
    let tex = map_tex.get_or_insert_with(|| crate::ui::build_world_map(world));
    let home = crate::legacy::legacy(34, 107);
    let (w, h) = (FRAME_W / 1.6, FRAME_H / 1.6);
    let src = Rect::new(home.x as f32 - w / 2.0, home.y as f32 - h / 2.0, w, h);
    draw_texture_ex(
        tex,
        0.0,
        0.0,
        Color::new(0.42, 0.38, 0.34, 1.0),
        DrawTextureParams { dest_size: Some(vec2(FRAME_W, FRAME_H)), source: Some(src), ..Default::default() },
    );
    draw_rectangle(0.0, 0.0, FRAME_W, FRAME_H, Color::new(0.05, 0.03, 0.02, 0.35));
}
