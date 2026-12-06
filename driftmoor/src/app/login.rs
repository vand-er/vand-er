//! The login screen: pick a saved character, create a new one, or delete one.

use crate::render::text::{centred_shadow, measure, shadow_text, text as plain_text};
use crate::save::{self, MAX_NAME_LEN, ProfileSummary, SaveData};
use crate::ui::frame::{self, BRASS, HIGHLIGHT, INK, SLATE_DARK, SLATE_LIGHT};
use crate::ui::makeover::Creator;
use crate::world::World;
use driftmoor_core::appearance::Appearance;
use macroquad::prelude::*;

/// Character rows visible at once (the wheel scrolls the rest).
const VISIBLE_ROWS: usize = 6;

pub enum LoginChoice {
    /// Play this character; `data` is None for a new one, which comes with the `look`
    /// picked in the creator.
    Play {
        name: String,
        data: Option<SaveData>,
        look: Option<Appearance>,
    },
}

enum Mode {
    List,
    NewName {
        input: String,
        error: Option<String>,
    },
    /// The character creator, for a new character already named.
    Look {
        name: String,
        creator: Creator,
    },
    ConfirmDelete(String),
}

pub struct LoginScreen {
    profiles: Vec<ProfileSummary>,
    mode: Mode,
    scroll: usize,
    message: Option<String>,
}

fn button(label: &str, r: Rect, mouse: Vec2, clicked: bool) -> bool {
    let hover = r.contains(mouse);
    frame::button(r.x, r.y, r.w, r.h, false, hover);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, frame::BRASS_DARK);
    centred_shadow(
        label,
        r.x + r.w / 2.0,
        r.y + r.h / 2.0 + 6.0,
        18.0,
        if hover { HIGHLIGHT } else { INK },
    );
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
            s.mode = Mode::NewName {
                input: String::new(),
                error: None,
            };
        }
        s
    }

    fn reload(&mut self) {
        self.profiles = save::list_profiles();
        self.scroll = self
            .scroll
            .min(self.profiles.len().saturating_sub(VISIBLE_ROWS));
    }

    /// For the visual tour: show the name box with some text typed in.
    pub fn show_new_name(&mut self, input: &str, error: Option<&str>) {
        self.mode = Mode::NewName {
            input: input.to_string(),
            error: error.map(str::to_string),
        };
    }

    /// For the visual tour: show the creator for `name`, held still at `yaw`.
    pub fn show_creator(&mut self, name: &str, look: Appearance, yaw: f32) {
        let mut creator = Creator::new(look);
        creator.hold(yaw);
        self.mode = Mode::Look {
            name: name.to_string(),
            creator,
        };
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
        // Centred across the window, with the classic frame's spacing from the top.
        let l = frame::layout();
        let (sw, sh) = (l.screen.w, l.screen.h);
        let top = l.framed.map_or(0.0, |f| f.y);

        // Title.
        let t = "DRIFTMOOR";
        let size = 64.0;
        let w = measure(t, size);
        let x = (sw - w) / 2.0;
        plain_text(
            t,
            x + 3.0,
            top + 86.0 + 3.0,
            size,
            Color::new(0.0, 0.0, 0.0, 0.8),
        );
        plain_text(t, x, top + 86.0, size, Color::new(1.0, 0.82, 0.3, 1.0));
        centred_shadow(
            "A tale of skill and adventure",
            sw / 2.0,
            top + 114.0,
            18.0,
            INK,
        );

        let panel = Rect::new(((sw - 460.0) / 2.0).floor(), top + 140.0, 460.0, 440.0);
        frame::wood(panel.x - 6.0, panel.y - 6.0, panel.w + 12.0, panel.h + 12.0);
        frame::brass_border(panel.x - 6.0, panel.y - 6.0, panel.w + 12.0, panel.h + 12.0);
        frame::slate(
            panel.x + 6.0,
            panel.y + 40.0,
            panel.w - 12.0,
            panel.h - 46.0,
        );

        let mut choice = None;
        let mut next_mode = None;
        match &mut self.mode {
            Mode::List => {
                centred_shadow(
                    "Choose your character",
                    panel.x + panel.w / 2.0,
                    panel.y + 31.0,
                    24.0,
                    HIGHLIGHT,
                );
                let list_y = panel.y + 52.0;
                let row_h = 50.0;
                if !self.profiles.is_empty() {
                    centred_shadow(
                        "Click a character to log in",
                        panel.x + panel.w / 2.0,
                        panel.y + panel.h - 62.0,
                        15.0,
                        INK,
                    );
                }
                if self.profiles.is_empty() {
                    centred_shadow(
                        "No characters yet.",
                        panel.x + panel.w / 2.0,
                        list_y + 60.0,
                        18.0,
                        INK,
                    );
                    centred_shadow(
                        "Create one to begin your adventure.",
                        panel.x + panel.w / 2.0,
                        list_y + 84.0,
                        18.0,
                        INK,
                    );
                }
                let wheel = mouse_wheel().1;
                if wheel < -0.1 && self.scroll + VISIBLE_ROWS < self.profiles.len() {
                    self.scroll += 1;
                } else if wheel > 0.1 && self.scroll > 0 {
                    self.scroll -= 1;
                }
                for (i, p) in self
                    .profiles
                    .iter()
                    .enumerate()
                    .skip(self.scroll)
                    .take(VISIBLE_ROWS)
                {
                    let y = list_y + (i - self.scroll) as f32 * row_h;
                    let row = Rect::new(panel.x + 16.0, y, panel.w - 32.0, row_h - 6.0);
                    let del = Rect::new(row.x + row.w - 74.0, y + 10.0, 64.0, 24.0);
                    let over_del = del.contains(mouse);
                    let hover = row.contains(mouse) && !over_del;
                    draw_rectangle(
                        row.x,
                        row.y,
                        row.w,
                        row.h,
                        if hover { SLATE_LIGHT } else { SLATE_DARK },
                    );
                    draw_rectangle_lines(
                        row.x,
                        row.y,
                        row.w,
                        row.h,
                        1.0,
                        if hover { BRASS } else { frame::BRASS_DARK },
                    );
                    shadow_text(&p.name, row.x + 12.0, y + 21.0, 22.0, HIGHLIGHT);
                    // When it was played sits right of the name: the text is drawn at the
                    // font's native size, so one line can't hold it all.
                    let ago = played_ago(p.age_secs);
                    shadow_text(
                        &ago,
                        del.x - 10.0 - measure(&ago, 14.0),
                        y + 21.0,
                        14.0,
                        INK,
                    );
                    let info = format!(
                        "Combat {}  -  Total level {}",
                        p.combat_level, p.total_level
                    );
                    shadow_text(&info, row.x + 12.0, y + 38.0, 14.0, INK);
                    frame::button(del.x, del.y, del.w, del.h, false, over_del);
                    centred_shadow(
                        "Delete",
                        del.x + del.w / 2.0,
                        del.y + 17.0,
                        15.0,
                        Color::new(1.0, 0.55, 0.45, 1.0),
                    );
                    if clicked && over_del {
                        next_mode = Some(Mode::ConfirmDelete(p.name.clone()));
                    } else if clicked && hover {
                        match save::load_profile(&p.name) {
                            Ok(data) => {
                                choice = Some(LoginChoice::Play {
                                    name: p.name.clone(),
                                    data: Some(data),
                                    look: None,
                                })
                            }
                            Err(e) => {
                                self.message = Some(format!("Couldn't load {}: {}", p.name, e))
                            }
                        }
                    }
                }
                if self.profiles.len() > VISIBLE_ROWS {
                    centred_shadow(
                        &format!("Scroll for more ({} characters)", self.profiles.len()),
                        panel.x + panel.w / 2.0,
                        list_y + VISIBLE_ROWS as f32 * row_h + 4.0,
                        14.0,
                        INK,
                    );
                }
                let by = panel.y + panel.h - 50.0;
                if button(
                    "New character",
                    Rect::new(panel.x + panel.w / 2.0 - 100.0, by, 200.0, 34.0),
                    mouse,
                    clicked,
                ) {
                    next_mode = Some(Mode::NewName {
                        input: String::new(),
                        error: None,
                    });
                    self.message = None;
                }
            }
            Mode::NewName { input, error } => {
                centred_shadow(
                    "Create a new character",
                    panel.x + panel.w / 2.0,
                    panel.y + 31.0,
                    24.0,
                    HIGHLIGHT,
                );
                shadow_text(
                    "Character name:",
                    panel.x + 40.0,
                    panel.y + 100.0,
                    18.0,
                    INK,
                );
                while let Some(c) = get_char_pressed() {
                    if (c.is_ascii_alphanumeric() || c == ' ')
                        && input.chars().count() < MAX_NAME_LEN
                    {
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
                let cursor = if (get_time() * 2.0) as i64 % 2 == 0 {
                    "|"
                } else {
                    ""
                };
                shadow_text(
                    &format!("{}{}", input, cursor),
                    bx.x + 10.0,
                    bx.y + 27.0,
                    26.0,
                    Color::new(1.0, 1.0, 0.6, 1.0),
                );
                shadow_text(
                    &format!(
                        "{}/{} - letters, digits and spaces",
                        input.chars().count(),
                        MAX_NAME_LEN
                    ),
                    bx.x,
                    bx.y + 60.0,
                    15.0,
                    INK,
                );
                if let Some(e) = error {
                    shadow_text(e, bx.x, bx.y + 86.0, 17.0, Color::new(1.0, 0.45, 0.35, 1.0));
                }
                centred_shadow(
                    "You start in Millbrook at level 1 with a starter kit.",
                    panel.x + panel.w / 2.0,
                    panel.y + 260.0,
                    16.0,
                    INK,
                );
                let by = panel.y + panel.h - 50.0;
                let create = button(
                    "Create",
                    Rect::new(panel.x + panel.w / 2.0 + 10.0, by, 140.0, 34.0),
                    mouse,
                    clicked,
                ) || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::KpEnter);
                let back = !self.profiles.is_empty()
                    && (button(
                        "Back",
                        Rect::new(panel.x + panel.w / 2.0 - 150.0, by, 140.0, 34.0),
                        mouse,
                        clicked,
                    ) || is_key_pressed(KeyCode::Escape));
                if create {
                    let existing: Vec<String> =
                        self.profiles.iter().map(|p| p.name.clone()).collect();
                    // A file left behind by another tool also counts as taken.
                    match save::validate_new_name(input, &existing) {
                        Ok(name) if save::profile_exists(&name) => {
                            *error = Some(format!("A character called {} already exists.", name))
                        }
                        Ok(name) => {
                            // Each name starts from its own look; Shuffle and the rows go from there.
                            let seed = name
                                .bytes()
                                .fold(7u64, |h, b| h.wrapping_mul(131).wrapping_add(b as u64));
                            next_mode = Some(Mode::Look {
                                name,
                                creator: Creator::new(Appearance::from_seed(seed)),
                            });
                        }
                        Err(e) => *error = Some(e),
                    }
                } else if back {
                    next_mode = Some(Mode::List);
                }
            }
            Mode::Look { name, creator } => {
                centred_shadow(
                    &format!("How does {name} look?"),
                    panel.x + panel.w / 2.0,
                    panel.y + 31.0,
                    24.0,
                    HIGHLIGHT,
                );
                let rows_h = crate::ui::makeover::rows_height();
                let preview = Rect::new(panel.x + 18.0, panel.y + 54.0, 170.0, rows_h + 20.0);
                let rows = Rect::new(panel.x + 202.0, panel.y + 60.0, panel.w - 220.0, rows_h);
                creator.draw(preview, rows, mouse, clicked);
                centred_shadow(
                    "Drag the figure to turn it. A tailor in Millbrook can change this later.",
                    panel.x + panel.w / 2.0,
                    panel.y + panel.h - 64.0,
                    14.0,
                    INK,
                );
                let by = panel.y + panel.h - 50.0;
                let w3 = (panel.w - 48.0) / 3.0;
                let bx = |i: f32| panel.x + 16.0 + i * (w3 + 8.0);
                if button("Back", Rect::new(bx(0.0), by, w3, 34.0), mouse, clicked)
                    || is_key_pressed(KeyCode::Escape)
                {
                    next_mode = Some(Mode::NewName {
                        input: name.clone(),
                        error: None,
                    });
                } else if button("Shuffle", Rect::new(bx(1.0), by, w3, 34.0), mouse, clicked) {
                    creator.shuffle(get_time().to_bits());
                } else if button("Begin", Rect::new(bx(2.0), by, w3, 34.0), mouse, clicked)
                    || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::KpEnter)
                {
                    choice = Some(LoginChoice::Play {
                        name: name.clone(),
                        data: None,
                        look: Some(creator.look),
                    });
                }
            }
            Mode::ConfirmDelete(name) => {
                centred_shadow(
                    "Delete character",
                    panel.x + panel.w / 2.0,
                    panel.y + 31.0,
                    24.0,
                    HIGHLIGHT,
                );
                centred_shadow(
                    &format!("Really delete {}?", name),
                    panel.x + panel.w / 2.0,
                    panel.y + 140.0,
                    24.0,
                    INK,
                );
                centred_shadow(
                    "Their skills, items and bank will be lost for good.",
                    panel.x + panel.w / 2.0,
                    panel.y + 172.0,
                    17.0,
                    Color::new(1.0, 0.55, 0.45, 1.0),
                );
                let by = panel.y + panel.h - 50.0;
                if button(
                    "Delete",
                    Rect::new(panel.x + panel.w / 2.0 + 10.0, by, 140.0, 34.0),
                    mouse,
                    clicked,
                ) {
                    self.message = match save::delete_profile(name) {
                        Ok(()) => Some(format!("{} was deleted.", name)),
                        Err(e) => Some(format!("Couldn't delete {}: {}", name, e)),
                    };
                    next_mode = Some(Mode::List);
                } else if button(
                    "Cancel",
                    Rect::new(panel.x + panel.w / 2.0 - 150.0, by, 140.0, 34.0),
                    mouse,
                    clicked,
                ) || is_key_pressed(KeyCode::Escape)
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
                    self.mode = Mode::NewName {
                        input: String::new(),
                        error: None,
                    };
                }
            }
        }
        if let Some(msg) = &self.message {
            centred_shadow(msg, sw / 2.0, panel.y + panel.h + 30.0, 18.0, HIGHLIGHT);
        }
        centred_shadow(
            &format!("Characters are saved in {}", save::storage_location()),
            sw / 2.0,
            sh - 12.0,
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
    let home = world.anchor("Millbrook start");
    let screen = frame::layout().screen;
    let (w, h) = (screen.w / 1.6, screen.h / 1.6);
    let src = Rect::new(home.x as f32 - w / 2.0, home.y as f32 - h / 2.0, w, h);
    draw_texture_ex(
        tex,
        0.0,
        0.0,
        Color::new(0.42, 0.38, 0.34, 1.0),
        DrawTextureParams {
            dest_size: Some(screen.size()),
            source: Some(src),
            ..Default::default()
        },
    );
    draw_rectangle(
        0.0,
        0.0,
        screen.w,
        screen.h,
        Color::new(0.05, 0.03, 0.02, 0.35),
    );
}
