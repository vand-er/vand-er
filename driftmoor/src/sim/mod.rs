//! The simulation: what happens each tick, independent of drawing. Being split out of
//! `main.rs` step by step (see docs/architecture.md, "Getting there without stopping work").

pub(crate) mod alerts;
mod chat_commands;
pub(crate) mod combat;
pub(crate) mod command;
mod commands;
mod crafting;
mod death;
mod essence;
pub(crate) mod hits;
mod interaction;
mod makeover;
pub(crate) mod making;
mod minigames;
mod npc;
mod objects;
pub(crate) mod opponent;
mod player;
mod session;
pub(crate) mod shortcuts;
pub(crate) mod state;
mod teleport;
mod tick;
mod travel;
mod water;
