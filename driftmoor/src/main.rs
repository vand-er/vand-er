// No console window behind the game on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use driftmoor_core::{
    banner_clash, bots, clues, combat, creatures, economy, event, items, keep, legacy, projectiles,
    pvm, quests, random_events, rng, rules, skilling_expanded, special_combat, spells, trade,
    types, world, worldgen,
};

mod app;
mod assets;
mod audio;
#[cfg(test)]
mod feature_tests;
mod input;
mod render;
mod save;
mod sim;
mod tools;
use sim::state::{GameState, PendingInteraction};
#[cfg(test)]
mod loop_sheet_tests;
#[cfg(test)]
mod tests;
mod ui;
#[cfg(test)]
mod worldgen_tests;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    // The fixed frame's size, or `DRIFTMOOR_WINDOW=WxH` (for screenshots of a bigger window).
    let (w, h) = std::env::var("DRIFTMOOR_WINDOW")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
        })
        .unwrap_or((ui::frame::FRAME_W as i32, ui::frame::FRAME_H as i32));
    Conf {
        window_title: "Driftmoor".to_string(),
        window_width: w,
        window_height: h,
        // Fixed mode centres the frame in a bigger window; Resizable fills it.
        window_resizable: true,
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
async fn main() {
    app::App::new().await.run().await;
}
