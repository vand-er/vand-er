//! Driftmoor's simulation core: the rules, content and world, with no graphics or sound.
//! The game binary (`driftmoor`) draws it and feeds it input. See docs/adr/0001 and
//! driftmoor/docs/architecture.md.

pub mod appearance;
pub mod arenas;
pub mod bank_tabs;
pub mod banner_clash;
pub mod bot_gear;
pub mod bots;
pub mod buy_offer;
pub mod chat_effects;
pub mod clues;
pub mod combat;
pub mod creatures;
pub mod economy;
pub mod event;
pub mod heightfield;
pub mod items;
pub mod keep;
pub mod keybinds;
pub mod landscape;
pub mod legacy;
pub mod loadouts;
pub mod map_icons;
pub mod markers;
pub mod moorings;
pub mod projectiles;
pub mod pvm;
pub mod quests;
pub mod respawn;
pub mod random_events;
pub mod rules;
pub mod rng;
pub mod save;
pub mod settings;
pub mod shortcuts;
pub mod signposts;
pub mod skilling_expanded;
pub mod special_combat;
pub mod spells;
pub mod stalls;
pub mod text;
pub mod trackers;
pub mod trade;
pub mod types;
pub mod world;
pub mod worldgen;
