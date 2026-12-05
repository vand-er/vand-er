//! Sessions: starting a game for a profile, saving, autosaving and loading.

use crate::audio::SoundBank;
use crate::banner_clash::BannerClashMatch;
use crate::legacy::legacy;
use crate::save;
use crate::save::SaveData;
use crate::sim::state::GameState;
use crate::types::{ItemId, TilePos};

impl GameState {
    /// Everything that is kept between sessions.
    pub(crate) fn save_data(&self) -> SaveData {
        SaveData {
            player_name: self.profile.clone(),
            pos: self.player_pos,
            current_hp: self.player_hp,
            prayer_points: self.prayer_points,
            run_energy: self.run_energy,
            skills: self.skills.clone(),
            inventory: {
                // A box trap that is still laid out goes back in the pack.
                let mut inv = self.inventory.clone();
                if self.laid_trap.is_some() {
                    inv.add_or_overflow(ItemId::BoxTrap, 1);
                }
                inv
            },
            equipment: self.equipment.clone(),
            bank: self.bank.clone(),
            market: self.market.clone(),
            combat_style: self.combat_style,
            quests: self.quests.clone(),
            clues: self.clues.clone(),
            pvm: self.pvm.clone(),
            keep: self.keep.clone(),
            shop: self.shop.clone(),
            version: crate::save::SAVE_VERSION,
            shops: self.all_shops(),
            shop_index: self.shop_index,
            guide_seen: self.help.guide_seen,
        }
    }

    /// Writes the current character's save file.
    pub(crate) fn save_profile(&mut self) -> Result<(), String> {
        save::save_profile(&self.profile, &self.save_data())
    }

    /// Autosave: quiet unless it fails; skipped mid-trade (items are in escrow).
    pub(crate) fn autosave(&mut self) {
        if self.active_trade.is_none() {
            if let Err(e) = self.save_profile() {
                self.log_game(format!("Autosave failed: {}", e));
            }
        }
    }

    /// Replaces the character with a saved one.
    pub(crate) fn apply_save(&mut self, data: SaveData) {
        // Saves from the original small map: move the player to the same
        // spot in the continent (or home if it no longer exists).
        let pos = if data.version < 2 {
            crate::legacy::site_of(data.pos.x, data.pos.y)
                .map(|s| TilePos::new(data.pos.x + s.dx, data.pos.y + s.dy))
                .unwrap_or(legacy(34, 107))
        } else {
            data.pos
        };
        self.player_pos = pos;
        self.player_prev_pos = pos;
        self.player_path.clear();
        self.player_hp = data.current_hp;
        self.prayer_points = data.prayer_points;
        self.run_energy = data.run_energy;
        self.skills = data.skills;
        self.xp_drops.reset(&self.skills);
        self.inventory = data.inventory;
        self.equipment = data.equipment;
        self.bank = data.bank;
        self.market = data.market;
        self.combat_style = data.combat_style;
        self.quests = data.quests;
        self.clues = data.clues;
        // Clear out the current Ember Pits run before taking the saved one;
        // a saved run is resumed by rebuilding its wave.
        self.end_ember_pits();
        self.pvm = data.pvm;
        if self.pvm.ember_pit_wave > 0 {
            self.spawn_ember_wave();
        }
        self.keep = data.keep;
        self.shop = data.shop;
        if data.shops.len() == self.shops.len() {
            self.shops = data.shops;
            self.shop_index = data.shop_index.min(self.shops.len() - 1);
        } else {
            self.shop_index = 0;
        }
        // Ground items aren't saved; piles made after the save must go.
        self.world.ground_items.clear();
        self.laid_trap = None;
        self.agility_ticks = 0;
        // The loaded inventory replaces any escrowed trade items.
        self.active_trade = None;
        self.known_levels.clear();
        self.pending_interaction = None;
        self.active_prayers.clear();
        self.cw = BannerClashMatch::default();
        self.close_windows();
        self.ui.context_menu = None;
        self.help.guide_seen = data.guide_seen;
        self.help.guide_page = if data.guide_seen { None } else { Some(0) };
    }

    /// Starts playing a character: a fresh world, then the saved game if there is one
    /// (a new character starts with the guide open).
    pub(crate) fn start_session(&mut self, name: String, data: Option<SaveData>) {
        if self.session_started {
            let sfx = std::mem::replace(&mut self.sfx, SoundBank::silent());
            let muted = self.music_muted;
            let map_tex = self.ui.world_map_tex.take();
            let (creative, labels) = (self.creative, self.creative_labels);
            *self = GameState::with_sound(sfx);
            self.music_muted = muted;
            self.creative = creative;
            self.creative_labels = labels;
            self.ui.world_map_tex = map_tex;
        }
        self.session_started = true;
        self.profile = name;
        match data {
            Some(d) => self.apply_save(d),
            None => {
                self.help.guide_seen = false;
                self.help.guide_page = Some(0);
            }
        }
        self.log_game(format!("Welcome, {}.", self.profile));
    }
}
