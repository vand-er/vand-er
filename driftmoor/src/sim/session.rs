//! Sessions: starting a game for a profile, saving, autosaving and loading.

use crate::audio::SoundBank;
use crate::banner_clash::BannerClashMatch;
use crate::save;
use crate::save::SaveData;
use crate::sim::state::GameState;
use crate::types::ItemId;

impl GameState {
    /// Everything that is kept between sessions.
    pub(crate) fn save_data(&self) -> SaveData {
        SaveData {
            player_name: self.profile.clone(),
            pos: self.player_pos,
            current_hp: self.player_hp,
            prayer_points: self.prayer_points,
            run_energy: self.run_energy as f32 / 100.0,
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
            settings: self.settings.clone(),
            grave: self.grave.clone(),
            death_storage: self.death_storage.clone(),
            home_teleport_cooldown: self.home_teleport_cooldown,
            minigame_teleport_cooldown: self.minigame_teleport_cooldown,
            bank_tabs: self.bank_tabs.clone(),
            fairy_log: self.fairy_log.clone(),
            thread_used: self.thread_used,
            music: self.music.clone(),
            appearance: self.appearance,
            herb_patches: self.herb_patches.clone(),
        }
    }

    /// Writes the current character's save file.
    pub(crate) fn save_profile(&mut self) -> Result<(), String> {
        save::save_profile(&self.profile, &self.save_data())
    }

    /// Autosave: quiet unless it fails; skipped mid-trade and while dying.
    pub(crate) fn autosave(&mut self) {
        // Mid-trade the items are in escrow; mid-death they are not lost yet.
        if self.active_trade.is_none() && self.dying_ticks == 0 {
            if let Err(e) = self.save_profile() {
                self.log_game(format!("Autosave failed: {}", e));
            }
        }
    }

    /// Replaces the character with a saved one.
    pub(crate) fn apply_save(&mut self, data: SaveData) {
        // Older saves were brought up to date when they were read (`save::from_json`).
        let pos = data.pos;
        self.player_pos = pos;
        self.player_prev_pos = pos;
        self.player_mid_pos = None;
        self.player_path.clear();
        self.player_hp = data.current_hp;
        self.prayer_points = data.prayer_points;
        self.run_energy = (data.run_energy.clamp(0.0, 100.0) * 100.0) as u32;
        self.skills = data.skills;
        self.xp_drops.reset(&self.skills);
        self.xp_globes.reset(&self.skills);
        self.xp_tracker.reset(&self.skills);
        self.inventory = data.inventory;
        self.equipment = data.equipment;
        self.bank = data.bank;
        self.market = data.market;
        self.combat_style = data.combat_style;
        self.quests = data.quests;
        self.quest_points_seen = self.quests.total_qp();
        self.quest_status_seen = crate::quests::QuestId::ALL
            .iter()
            .map(|&q| (q, self.quests.status(q)))
            .collect();
        self.clues = data.clues;
        // Clear out the current Ember Pits run before taking the saved one;
        // a saved run is resumed by rebuilding its wave.
        self.end_ember_pits();
        self.pvm = data.pvm;
        if self.pvm.ember_pit_wave > 0 {
            self.spawn_ember_wave();
        }
        self.keep = data.keep;
        if data.shops.len() == self.shops.len() {
            // Saves from before usual stock was stored take it from the world.
            let mut shops = data.shops;
            for (saved, fresh) in shops.iter_mut().zip(&self.shops) {
                if saved.base.is_empty() {
                    saved.base = fresh.base.clone();
                }
            }
            self.shops = shops;
            self.shop_index = data.shop_index.min(self.shops.len() - 1);
            self.shop = data.shop;
            if self.shop.base.is_empty() {
                self.shop.base = self.shops[self.shop_index].base.clone();
            }
        } else {
            self.shop = data.shop;
            self.shop_index = 0;
            if self.shop.base.is_empty() {
                self.shop.base = self.shops[0].base.clone();
            }
        }
        // No shop sells raw essence any more (it is mined in the essence cavern); saves
        // from before then still list it.
        for shop in self.shops.iter_mut().chain(std::iter::once(&mut self.shop)) {
            shop.base.retain(|s| s.id != ItemId::RawEssence);
            shop.stock.retain(|s| s.id != ItemId::RawEssence);
        }
        // Visitors aren't saved.
        self.remove_visitor();
        // Ground items aren't saved; piles made after the save must go.
        self.world.ground_items.clear();
        self.pending_drops.clear();
        if let Some((id, _)) = self.laid_trap.take() {
            self.world.remove_object(id);
        }
        self.agility_ticks = 0;
        // The loaded inventory replaces any escrowed trade items.
        self.active_trade = None;
        self.known_levels.clear();
        self.known_qp = None;
        self.pending_interaction = None;
        self.active_prayers.clear();
        self.cw = BannerClashMatch::default();
        self.close_windows();
        self.ui.context_menu = None;
        self.help.guide_seen = data.guide_seen;
        self.settings = data.settings;
        self.death_storage = data.death_storage;
        self.home_teleport_cooldown = data.home_teleport_cooldown;
        self.minigame_teleport_cooldown = data.minigame_teleport_cooldown;
        self.bank_tabs = data.bank_tabs;
        self.fairy_log = data.fairy_log;
        self.thread_used = data.thread_used;
        self.music = data.music;
        self.music_area = None;
        self.music_pick = None;
        self.appearance = data.appearance.normalised();
        self.herb_patches = data.herb_patches;
        self.teleporting = None;
        // Nothing from the moment before the load carries over: no hits or spells in flight,
        // no poison, no half-done action or fight.
        self.spec.poison.cure();
        self.projectiles.clear();
        self.pending_hits.clear();
        self.player_path.clear();
        self.player_hitsplats.clear();
        self.action = Default::default();
        self.fighting = None;
        self.attacked_by = None;
        self.last_attacked = None;
        self.firemaking = None;
        self.forging = None;
        self.forge_choice = None;
        self.build_choice = None;
        self.making = None;
        self.ui.armed_spell = None;
        self.set_grave(data.grave);
        self.help.guide_page = if data.guide_seen { None } else { Some(0) };
    }

    /// Starts playing a character: a fresh world, then the saved game if there is one
    /// (a new character starts with the guide open).
    pub(crate) fn start_session(&mut self, name: String, data: Option<SaveData>) {
        // The music keeps playing (or stays stopped) across characters until a
        // character's own setting says otherwise.
        let was_muted = self.settings.music_muted;
        if self.session_started {
            let sfx = std::mem::replace(&mut self.sfx, SoundBank::silent());
            let map_tex = self.ui.world_map_tex.take();
            let (creative, labels) = (self.creative, self.creative_labels);
            *self = GameState::with_sound(sfx);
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
        if self.settings.music_muted != was_muted {
            self.emit(crate::event::Event::Music(!self.settings.music_muted));
        }
        self.log_game(format!("Welcome, {}.", self.profile));
    }
}
