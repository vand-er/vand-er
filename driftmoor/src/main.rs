// No console window behind the game on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use driftmoor_core::{
    banner_clash, bots, clues, combat, creatures, economy, event, items, keep, legacy, projectiles, pvm, quests, random_events, rng, skilling_expanded, special_combat, spells, trade, types, world, worldgen,
};

mod render;
mod app;
mod assets;
mod input;
mod tools;
mod audio;
mod clash_hud;
#[cfg(test)]
mod feature_tests;
mod frame;
mod save;
mod sim;
use sim::state::{GameState, PendingInteraction};
mod help;
mod login;
#[cfg(test)]
mod tests;
mod xp_drops;
mod ui;
#[cfg(test)]
mod worldgen_tests;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Driftmoor".to_string(),
        // Fixed frame: the interface is laid out for exactly this size.
        window_width: frame::FRAME_W as i32,
        window_height: frame::FRAME_H as i32,
        window_resizable: false,
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
async fn main() {
    app::App::new().await.run().await;
}
