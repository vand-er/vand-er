//! The simulation: what happens each tick, independent of drawing. Being split out of
//! `main.rs` step by step (see docs/architecture.md, "Getting there without stopping work").

pub(crate) mod command;
mod commands;
mod interaction;
mod minigames;
mod npc;
mod objects;
mod player;
mod tick;
