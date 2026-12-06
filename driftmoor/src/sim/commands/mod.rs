//! Applies a `Command` to the game. Every way a player changes the world (a UI click, a key
//! press, the demo's scripted hand) arrives here and is routed to the handler for its domain.

mod bank;
mod combat;
mod items;
mod magic;
mod session;
mod shops;
mod slayer;
mod targeting;
mod trade;

use crate::GameState;
use crate::sim::command::Command;

impl GameState {
    pub(crate) fn apply_command(&mut self, command: Command) {
        if self.ignored_while_dying(&command) {
            return;
        }
        if self.uses_a_note(&command) {
            self.log_game("A bank note can't be used like that; a bank swaps it back.");
            return;
        }
        match command {
            // Targeting: set what the player is walking to and why.
            Command::WalkHere(tile) => self.walk_here(tile),
            Command::InteractObject(id) => self.queue_object(id),
            Command::Forge(id, job) => {
                self.queue_object(id);
                self.forge_choice = Some(job);
            }
            Command::Build(id, piece) => {
                self.queue_object(id);
                self.build_choice = Some(piece);
            }
            Command::AttackNpc(id) => self.queue_attack_npc(id),
            Command::AttackBot(id) => self.queue_attack_bot(id),
            Command::TalkNpc(id) => self.queue_talk_npc(id),
            Command::SlayerRewards(id) => self.queue_slayer_rewards(id),
            Command::SlayerCancelTask => self.slayer_deal(|p, _| p.cancel_task()),
            Command::SlayerBlockTask => self.slayer_deal(|p, _| p.block_task()),
            Command::SlayerUnblock(slot) => self.slayer_deal(|p, _| p.unblock(slot)),
            Command::SlayerUnlock(u) => self.slayer_deal(|p, _| p.unlock(u)),
            Command::SlayerBuy(i) => self.slayer_deal(|p, inv| p.buy_reward(i, inv)),
            Command::CloseSlayerRewards => self.ui.slayer_rewards = None,
            Command::TakeGroundItem(id) => self.queue_take_ground_item(id),
            // Trading with bots.
            Command::TradeWithBot(id) => self.offer_trade(id),
            Command::FollowBot(id) => {
                self.player_path.clear();
                self.path_goal = None;
                self.pending_interaction = Some(crate::PendingInteraction::FollowBot(id));
            }
            Command::TradeRemoveOffer(idx, n) => {
                if let Some(trade) = &mut self.active_trade {
                    trade.remove_player_item(idx, n, &mut self.inventory);
                }
            }
            Command::TradeOfferInvSlot(idx, n) => self.trade_offer_slot(idx, n),
            Command::Fletch(recipe) => self.fletch(recipe),
            Command::SelectUse(slot) => {
                self.ui.selected_use = slot.and_then(|i| {
                    self.inventory
                        .slots
                        .get(i)
                        .copied()
                        .flatten()
                        .map(|s| (i, s.id))
                })
            }
            Command::UseItemOn(a, b) => self.use_item_on_item(a, b),
            Command::Make(job, amount) => {
                self.settings.make_amount = amount;
                self.start_making(job, amount);
            }
            Command::SetMakeAmount(amount) => self.settings.make_amount = amount,
            Command::UseItemOnObject(slot, obj) => self.use_item_on_object_queued(slot, obj),
            Command::TradeAccept => self.accept_trade(),
            Command::TradeDecline => self.decline_trade(),
            // Inventory and equipment.
            Command::UseInventorySlot(idx) => self.use_inventory_slot(idx),
            Command::DropInventorySlot(idx) => self.drop_inventory_slot(idx),
            Command::SwapInventorySlots(a, b) => self.inventory.swap(a, b),
            Command::UnequipSlot(slot) => self.unequip(slot),
            Command::RubLamp(skill) => self.rub_lamp(skill),
            Command::CloseLamp => self.ui.lamp_open = false,
            Command::SetAppearance(look) => self.set_appearance(look),
            Command::CloseMakeover => self.ui.makeover = None,
            Command::DismissNpc(id) => self.dismiss_visitor(id),
            // Bank.
            Command::DepositInventorySlot(idx, n) => self.deposit_slot(idx, n),
            Command::WithdrawBankIndex(idx, n) => {
                let keep = self.settings.bank_placeholders;
                self.withdraw(idx, n, keep, self.settings.bank_withdraw_noted)
            }
            Command::BankAskX(target) => self.ui.bank_x = Some((target, String::new())),
            Command::BankEnterX(target, n) => self.bank_enter_x(target, n),
            Command::WithdrawPlaceholder(idx) => {
                self.withdraw(idx, u32::MAX, true, self.settings.bank_withdraw_noted)
            }
            Command::SetBankTab(id, tab) => self.bank_tabs.set(id, tab),
            Command::SaveLoadout => self.save_loadout(),
            Command::DeleteLoadout(i) => {
                if i < self.settings.loadouts.len() {
                    let gone = self.settings.loadouts.remove(i);
                    self.ui.bank_loadout = None;
                    self.log_game(format!("Deleted {}.", gone.name));
                }
            }
            Command::ShowLoadout(i) => self.ui.bank_loadout = i,
            Command::SetLeftClick(target, option) => {
                self.settings.set_left_click(&target, option.as_deref());
                self.log_game(match option {
                    Some(o) => format!("Left-click on {target} is now {}.", o.trim()),
                    None => format!("Left-click on {target} is back to normal."),
                });
            }
            Command::SetRoute(goal) => self.set_route(goal),
            Command::ToggleBankPlaceholders => {
                self.settings.bank_placeholders = !self.settings.bank_placeholders
            }
            Command::ToggleBankNoted => {
                self.settings.bank_withdraw_noted = !self.settings.bank_withdraw_noted
            }
            Command::ReleasePlaceholders(idx) => self.release_placeholders(idx),
            Command::DepositAll => self.deposit_all(),
            Command::DepositWorn => self.deposit_worn(),
            Command::CloseBank => {
                self.ui.bank_open = false;
                self.ui.bank_search = None;
                self.ui.bank_x = None;
            }
            // Shop and Trading Post.
            Command::ShopBuyIndex(idx, n) => self.shop_buy(idx, n),
            Command::ShopSellSlot(idx, n) => self.shop_sell(idx, n),
            Command::CloseShop => self.ui.shop_open = false,
            Command::MarketPlaceBuy(item, qty, price) => self.market_buy(item, qty, price),
            Command::MarketPlaceSell(item) => self.market_sell(item),
            Command::MarketCollectSlot(idx) => self.market_collect(idx),
            Command::MarketAbortSlot(idx) => self.market_abort(idx),
            Command::MarketOpenModify(idx) => {
                if let Some(offer) = self.market.offers.get(idx).cloned() {
                    self.ui.market_buy.start_modify(idx, &offer);
                }
            }
            Command::MarketModifySlot(idx, qty, price) => self.market_modify(idx, qty, price),
            Command::MarketCollectAll(to_bank) => self.market_collect_all(to_bank),
            Command::CloseGe => {
                self.ui.market_open = false;
                self.ui.market_buy.close();
            }
            // Combat options.
            Command::TogglePrayer(p) => self.toggle_prayer(p),
            Command::ToggleQuickPrayers => self.toggle_quick_prayers(),
            Command::SetupQuickPrayers => {
                self.ui.active_tab = crate::types::SidebarTab::Prayer;
                self.ui.quick_prayer_setup = true;
            }
            Command::PickQuickPrayer(p) => self.pick_quick_prayer(p),
            Command::SetCombatStyle(style) => self.combat_style = style,
            Command::ToggleSpecialAttack => self.toggle_special_attack(),
            Command::CurePoison => self.cure_from_orb(),
            Command::ToggleRun => self.toggle_run(),
            // Magic.
            Command::CastTeleport(i) => self.cast_teleport(i),
            Command::CastHomeTeleport => self.cast_home_teleport(),
            Command::CastMinigameTeleport(i) => self.cast_minigame_teleport(i),
            Command::ArmSpell(spell) => self.arm_spell(spell),
            Command::CastOn(spell, npc_id) => self.cast_on(spell, npc_id),
            // Session, travel and the rest.
            Command::Travel(dest) => self.travel(dest),
            Command::DialFairyRing(code) => self.dial_fairy_ring(code),
            Command::TravelLast(obj) => {
                self.queue_object(obj);
                self.travel_last = true;
            }
            Command::ClimbUp(obj) => {
                self.queue_object(obj);
                self.climb_dir = Some(true);
            }
            Command::ClimbDown(obj) => {
                self.queue_object(obj);
                self.climb_dir = Some(false);
            }
            Command::Examine(text) => self.log_game(text),
            Command::ToggleLeaderboard => self.toggle_leaderboard(),
            Command::ToggleMuteMusic => self.toggle_music(),
            Command::PlayTrack(t) => self.pick_track(t),
            Command::ToggleAutoRetaliate => {
                self.settings.auto_retaliate = !self.settings.auto_retaliate
            }
            Command::SetChatFilter(f) => self.settings.chat_filter = f,
            Command::CycleGameFilter => {
                self.settings.game_filter = self.settings.game_filter.next();
                self.settings.chat_filter = driftmoor_core::settings::ChatFilter::Game;
            }
            Command::CyclePublicFilter => {
                self.settings.public_filter = self.settings.public_filter.next()
            }
            Command::CycleTradeFilter => {
                self.settings.trade_filter = self.settings.trade_filter.next()
            }
            Command::ToggleFriend(name) => self.settings.toggle_friend(&name),
            Command::ToggleChatTimestamps => {
                self.settings.chat_timestamps = !self.settings.chat_timestamps
            }
            Command::CycleNpcAttackOption => {
                self.settings.npc_attack = self.settings.npc_attack.next()
            }
            Command::ToggleShiftDrop => self.settings.shift_drop = !self.settings.shift_drop,
            Command::MarkTile(p) => self.settings.markers.toggle_tile(p),
            Command::RecolourTile(p) => self.settings.markers.recolour_tile(p),
            Command::StartTileLabel(p) => {
                self.ui.labelling_tile = Some(p);
                self.ui.typing_chat = true;
                self.ui.chat_input = self
                    .settings
                    .markers
                    .tile(p)
                    .map(|t| t.label.clone())
                    .unwrap_or_default();
            }
            Command::LabelTile(p, text) => self.settings.markers.label_tile(p, &text),
            Command::MarkObject(p) => self.settings.markers.toggle_object(p),
            Command::TagItem(id, colour) => self.settings.markers.tag_item(id, colour),
            Command::TagNpc(name) => self.settings.markers.toggle_npc(&name),
            Command::TagNpcPattern(p) => {
                let on = self.settings.markers.toggle_npc_pattern(&p);
                let p = p.trim().to_lowercase();
                self.log_game(if on {
                    format!("Highlighting monsters matching '{p}'.")
                } else {
                    format!("No longer highlighting '{p}'.")
                });
            }
            Command::ToggleAutoShot(i) => self.settings.auto_shots.toggle(i),
            Command::BindKey(id, key) => self.settings.keybinds.bind(&id, &key),
            Command::ResetKeys => self.settings.keybinds.reset(),
            Command::ToggleWasdCamera => {
                let k = &mut self.settings.keybinds;
                k.wasd_camera = !k.wasd_camera;
            }
            Command::ToggleDirectChat => {
                self.settings.direct_chat = !self.settings.direct_chat;
                self.ui.typing_chat = false;
                self.ui.chat_input.clear();
            }
            Command::ToggleMaxHitTrim => self.settings.max_hit_trim = !self.settings.max_hit_trim,
            Command::ToggleXpDrops => self.settings.xp_drops = !self.settings.xp_drops,
            Command::ToggleSpellFilter => self.settings.spell_filter = !self.settings.spell_filter,
            Command::CycleBotNames => self.settings.bot_names = self.settings.bot_names.next(),
            Command::ToggleHideBots => self.settings.hide_bots = !self.settings.hide_bots,
            Command::CycleDestinationColour => {
                let d = &mut self.settings.display;
                d.destination_colour = d.destination_colour.next();
            }
            Command::ToggleBotChatter => self.settings.bot_chatter = !self.settings.bot_chatter,
            Command::ViewDistance(steps) => self.settings.step_view_distance(steps),
            Command::ToggleDisplay(t) => self.settings.display.toggle(t),
            Command::SetClientLayout(l) => self.settings.display.layout = l,
            Command::LootThreshold(steps) => self.settings.display.step_loot_threshold(steps),
            Command::Volume(music, steps) => self.settings.step_volume(music, steps),
            Command::ToggleInvertDrag => {
                self.settings.camera.invert_drag = !self.settings.camera.invert_drag
            }
            Command::ToggleFarZoom => {
                let cam = &mut self.settings.camera;
                cam.far_zoom = !cam.far_zoom;
                // Turning it off pulls a far camera back in.
                let max = crate::render::camera::max_dist(cam);
                self.cam_dist_target = self.cam_dist_target.min(max);
            }
            Command::ZoomSpeed(steps) => self.settings.camera.step_zoom_speed(steps),
            Command::ToggleLootHighlight(id) => self.settings.toggle_loot_list(id, false),
            Command::ToggleLootHidden(id) => self.settings.toggle_loot_list(id, true),
            Command::ToggleAlert(which) => {
                let a = &mut self.settings.alerts;
                match which {
                    0 => a.idle = !a.idle,
                    1 => a.inventory_full = !a.inventory_full,
                    _ => a.low_hp = !a.low_hp,
                }
            }
            Command::LookDirection(dir) => self.cam_yaw = crate::render::camera::look_yaw(dir),
            Command::ZoomMinimap(steps) => self.settings.zoom_minimap(steps),
            Command::ResetXpTracker => self.xp_tracker.reset(&self.skills),
            Command::ResetLootTracker => self.pvm.loot = Default::default(),
            Command::ToggleOpponentInfo => {
                self.settings.opponent_info = !self.settings.opponent_info
            }
            Command::CyclePlayerAttackOption => {
                self.settings.player_attack = self.settings.player_attack.next()
            }
            Command::SaveGame => self.save_game(),
            Command::LoadGame => self.load_game(),
            Command::Logout => self.logout(),
        }
    }
}
