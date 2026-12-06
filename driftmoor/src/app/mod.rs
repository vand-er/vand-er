//! The running game: the window's frame loop, from the login screen through each frame of
//! play (input, ticks, drawing, interface) to saving on quit.

use crate::assets::item_models::{self, ItemModels};
use crate::render::actors::{Animators, draw_labels};
use crate::render::scene::{Scene, draw_world};
use crate::sim::command::Command;
use crate::tools::{self, demo::Demo, tour::Tour};
use crate::types::TICK_DURATION;
use crate::ui::clash_hud;
use crate::ui::frame;
use crate::ui::{HudView, draw_hud_and_handle_ui};
use crate::{GameState, input};
use macroquad::prelude::*;

pub(crate) mod login;
pub(crate) mod screenshot;

/// Seconds between autosaves.
#[cfg(not(target_arch = "wasm32"))]
const AUTOSAVE_SECS: f64 = 60.0;
/// In a browser, closing the tab gives the game no chance to save, so save more often.
#[cfg(target_arch = "wasm32")]
const AUTOSAVE_SECS: f64 = 15.0;

pub(crate) struct App {
    state: GameState,
    models: ItemModels,
    icons_built: bool,
    tour: Option<Tour>,
    demo: Option<Demo>,
    tick_accumulator: f32,
    /// Showing while nobody is logged in.
    login: Option<login::LoginScreen>,
    next_autosave: f64,
    anims: Animators,
}

/// What the rest of a frame should do.
enum Flow {
    Draw,
    /// Something else filled this frame (the login screen, a tour picture).
    Skip,
    Quit,
}

impl App {
    pub(crate) async fn new() -> Self {
        crate::rng::seed((macroquad::miniquad::date::now() * 1000.0) as u64);
        // Building the world takes a moment: show a message first (in a browser nothing
        // appears at all until a frame has been presented).
        for _ in 0..2 {
            clear_background(Color::from_rgba(20, 16, 12, 255));
            let msg = "Driftmoor - building the world...";
            let ink = Color::from_rgba(230, 220, 190, 255);
            crate::render::text::centred(
                msg,
                screen_width() / 2.0,
                screen_height() / 2.0,
                28.0,
                ink,
            );
            next_frame().await;
        }
        let mut state = GameState::new().await;
        state.creative = tools::creative::enabled_by_env();
        state.creative_labels = state.creative;
        App {
            state,
            models: ItemModels::new(),
            icons_built: false,
            tour: Tour::from_env(),
            demo: Demo::from_env(),
            tick_accumulator: 0.0,
            login: Some(login::LoginScreen::new()),
            next_autosave: 0.0,
            anims: Animators::new(),
        }
    }

    pub(crate) async fn run(mut self) {
        // Closing the window saves first.
        prevent_quit();
        loop {
            match self.before_play() {
                Flow::Quit => break,
                Flow::Skip => {}
                Flow::Draw => self.play_frame(),
            }
            next_frame().await;
        }
    }

    /// Icons on the first frame, the login screen, quitting, autosave and the tools' turn.
    fn before_play(&mut self) -> Flow {
        self.place_interface();
        if !self.icons_built {
            self.models.build_icons(&item_models::all_items());
            self.icons_built = true;
        }
        if self.login.is_some() {
            return self.login_frame();
        }
        let state = &mut self.state;
        if is_quit_requested() {
            state.save_on_quit();
            return Flow::Quit;
        }
        if get_time() >= self.next_autosave {
            self.next_autosave = get_time() + AUTOSAVE_SECS;
            state.autosave();
        }
        if let Some(d) = &mut self.demo {
            d.before_frame(state);
        }
        if let Some(t) = &mut self.tour {
            t.before_frame(state);
            if t.showing_gallery() {
                Tour::draw_gallery(&self.models);
                t.after_frame();
                return Flow::Skip;
            }
            if t.showing_world_map() {
                Tour::draw_world_map(&state.world);
                t.after_frame();
                return Flow::Skip;
            }
        }
        Flow::Draw
    }

    /// Lays out the window for this frame: the login screen is always in the fixed frame
    /// (settings belong to a character), a bare demo frame has no interface, and play
    /// follows the character's "Game client layout" setting.
    fn place_interface(&self) {
        use crate::ui::layout::{Mode, layout};
        use driftmoor_core::settings::ClientLayout;
        let mode = if self.login.is_some() {
            Mode::Fixed
        } else if frame::full_view() {
            Mode::Bare
        } else {
            match self.state.settings.display.layout {
                ClientLayout::Fixed => Mode::Fixed,
                ClientLayout::Resizable => Mode::Resizable,
            }
        };
        frame::set_layout(layout(mode, screen_width(), screen_height()));
    }

    /// The login screen; picking a character starts the session.
    fn login_frame(&mut self) -> Flow {
        let (state, tour, demo) = (&mut self.state, &mut self.tour, &self.demo);
        let Some(screen) = &mut self.login else {
            return Flow::Draw;
        };
        if is_quit_requested() {
            return Flow::Quit;
        }
        let shot = tour
            .as_mut()
            .is_some_and(|t| t.before_login_frame(screen, state));
        let mut choice = screen.frame(&state.world, &mut state.ui.world_map_tex);
        if let Some(t) = tour.as_mut() {
            if shot {
                t.after_frame();
            } else if choice.is_none() {
                choice = Some(login::LoginChoice::Play {
                    name: "Tourist".to_string(),
                    data: None,
                    look: None,
                });
            }
        }
        if let Some(d) = demo.as_ref().filter(|_| choice.is_none()) {
            choice = Some(login::LoginChoice::Play {
                name: d.name(),
                data: None,
                look: None,
            });
        }
        if let Some(login::LoginChoice::Play { name, data, look }) = choice {
            state.start_session(name, data);
            if let Some(look) = look {
                state.appearance = look;
            }
            // A fresh character (or the same one, re-logged) starts its animation afresh.
            self.anims = Animators::new();
            self.login = None;
            self.tick_accumulator = 0.0;
            self.next_autosave = get_time() + AUTOSAVE_SECS;
        }
        Flow::Skip
    }

    /// One frame of play: run the ticks that are due, take input, draw the world and the
    /// interface, then let the tools and the sound have their turn.
    fn play_frame(&mut self) {
        // Again, after the tools' turn: a demo may have just asked for a bare frame.
        self.place_interface();
        let dt = get_frame_time().min(0.1);
        let tick_alpha = self.advance_ticks(dt);
        let state = &mut self.state;
        state.projectiles.retain_mut(|p| p.update(dt));
        input::handle(state, dt);
        let scene = Scene::new(
            state,
            &mut self.anims.player,
            self.demo.as_ref(),
            dt,
            tick_alpha,
        );
        if state.creative {
            tools::creative::handle_keys(state, &scene.cam);
        }
        draw_world(
            state,
            &mut self.models,
            &mut self.anims,
            &scene,
            self.demo.as_ref(),
        );
        input::menus::world_click(state, &scene.cam, tick_alpha);
        set_default_camera();
        if state.settings.display.respawn_timers {
            crate::render::objects::draw_respawn_timers(
                &state.world,
                state.player_pos,
                scene.view_r,
                &scene.cam,
            );
        }
        if state.settings.display.ground_timers {
            crate::render::objects::draw_ground_timers(
                &state.world,
                state.player_pos,
                scene.view_r,
                &scene.cam,
                &state.settings,
            );
        }
        if state.settings.display.loot_labels {
            crate::render::objects::draw_loot_labels(
                &state.world,
                state.player_pos,
                scene.view_r,
                &scene.cam,
                &state.settings,
            );
        }
        crate::render::markers::draw_marker_text(state, &scene.cam, scene.view_r, tick_alpha);
        draw_labels(state, &scene);
        if state.creative {
            tools::creative::draw_overlay(state, &scene.cam);
        }
        self.draw_interface(dt);
        // F8, or an automatic shot asked for last frame (so this frame shows the moment).
        if let Some(tag) = self.state.ui.screenshot_due.take() {
            let msg = screenshot::take(&self.state.profile, tag);
            self.state.log_game(msg);
        }
        if let Some(t) = &mut self.tour {
            t.after_frame();
        }
        if let Some(d) = &mut self.demo {
            d.after_frame(&scene.cam, scene.player_world);
        }
        self.state.play_events();
    }

    /// Runs every game tick that is due; returns how far through the next tick we are (0..1).
    fn advance_ticks(&mut self, dt: f32) -> f32 {
        if self.tour.as_ref().is_some_and(|t| t.freeze) {
            return 0.0;
        }
        self.tick_accumulator += dt;
        while self.tick_accumulator >= TICK_DURATION {
            self.tick_accumulator -= TICK_DURATION;
            self.state.game_tick();
        }
        (self.tick_accumulator / TICK_DURATION).clamp(0.0, 1.0)
    }

    /// The fixed interface around the view, help windows, the Banner Clash box and XP drops.
    fn draw_interface(&mut self, dt: f32) {
        let state = &mut self.state;
        let models = &self.models;
        let region = state.world.current_region(state.player_pos);
        // A bare demo frame (banner art) draws the world only, no interface.
        let bare = frame::full_view();
        let ui_action = if bare {
            None
        } else {
            let opponent = state.opponent();
            let slayer = state.slayer_line();
            let timers = state.timers();
            let special_tip = driftmoor_core::special_combat::SpecialState::spec_description(
                state
                    .equipment
                    .worn
                    .get(&crate::types::EquipSlot::Weapon)
                    .map(|w| w.id),
            );
            let v = HudView {
                player_name: &state.profile,
                models,
                world: &state.world,
                player_pos: state.player_pos,
                npcs: &state.npcs,
                bots: &state.bots,
                skills: &state.skills,
                current_hp: state.player_hp,
                prayer_points: state.prayer_points,
                run_energy: state.run_energy as f32 / 100.0,
                inventory: &state.inventory,
                equipment: &state.equipment,
                bank: &state.bank,
                bank_tabs: &state.bank_tabs,
                fairy_log: &state.fairy_log,
                music: &state.music,
                music_track: state.music_pick.or(state.music_area),
                music_manual: state.music_pick.is_some(),
                shop: &state.shop,
                market: &state.market,
                active_trade: state.active_trade.as_ref(),
                active_prayers: &state.active_prayers,
                combat_style: state.combat_style,
                quests: &state.quests,
                chat_log: &state.chat_log,
                region_name: region,
                settings: &state.settings,
                spec_energy: state.spec.spec_energy,
                spec_armed: state.spec.spec_armed,
                special: driftmoor_core::special_combat::SpecialState::weapon_spec_cost(
                    state
                        .equipment
                        .worn
                        .get(&crate::types::EquipSlot::Weapon)
                        .map(|w| w.id),
                )
                .map(|(_, name)| name),
                poisoned: state.spec.poison.is_active(),
                hp_regen: state.hp_regen_progress(),
                spec_regen: state.spec_regen_progress(),
                cam_yaw: state.cam_yaw,
                opponent: opponent.as_ref(),
                slayer: slayer.as_deref(),
                special_tip: special_tip.as_deref(),
                timers: &timers,
                pvm: &state.pvm,
                loot: &state.pvm.loot,
                xp_tracker: &state.xp_tracker,
                tick: state.tick_count,
                destination: state.player_path.back().copied(),
                clue_target: state.clue_target(),
                quest_target: state.quest_target().map(|(p, _)| p),
                route: &state.route,
            };
            draw_hud_and_handle_ui(&mut state.ui, &v, &mut state.running)
        };
        if let Some(ui_action) = ui_action {
            let logout = matches!(ui_action, Command::Logout) && !state.logout_blocked();
            input::apply_click(state, ui_action);
            if logout {
                self.login = Some(login::LoginScreen::new());
            }
        }
        state.help.update_region(region);
        // The tracker, area banner and XP drops stay out of the way of any open window.
        let view_covered = bare || state.ui.covers_view(state.active_trade.is_some());
        state
            .help
            .draw(&state.quests, &state.inventory, view_covered);
        if !view_covered {
            clash_hud::draw_clash_hud(&state.cw);
        }
        if state.settings.xp_drops {
            state.xp_drops.check(&state.skills);
        } else {
            state.xp_drops.reset(&state.skills);
        }
        if !view_covered {
            state.xp_drops.draw(dt, &state.skills);
        }
        state.xp_globes.check(&state.skills);
        state.xp_globes.age(dt);
        if state.settings.display.xp_globes && !view_covered {
            state
                .xp_globes
                .draw(&state.skills, Vec2::from(mouse_position()));
        }
        if std::mem::take(&mut state.ui.reset_camera) {
            state.cam_yaw = crate::render::camera::NORTH_YAW;
        }
    }
}
