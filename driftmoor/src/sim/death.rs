//! Dying, the way OSRS does it now: the death plays on the spot, then the player respawns in
//! Millbrook with every stat restored. An unsafe death keeps the 3 most valuable items; the
//! rest wait in a grave where the player fell, or lie on the floor in the Blightlands.
//! Minigame deaths are safe.
//! https://oldschool.runescape.wiki/w/Death
//! https://oldschool.runescape.wiki/w/Items_Kept_on_Death
//! https://oldschool.runescape.wiki/w/Grave

use crate::GameState;
use crate::assets::anim::Act;
use crate::banner_clash::BannerClashMatch;
use crate::legacy::legacy;
use crate::rules::death::{
    DYING_TICKS, GRAVE_TICKS, Grave, ITEMS_KEPT, grave_fee, kept_counts, merge_into, storage_fee,
};
use crate::sim::command::Command;
use crate::types::{EquipSlot, ItemId, ItemStack, Skill};
use crate::world::ObjectKind;

fn value(s: &ItemStack) -> u32 {
    s.id.def().value
}

/// Where a carried stack sits.
enum Held {
    Pack(usize),
    Worn(EquipSlot),
}

impl GameState {
    /// Hitpoints reached 0: the death starts playing where the player stands.
    pub(super) fn start_dying(&mut self) {
        self.log_game("Your legs give way and the world goes dark...");
        self.dying_ticks = DYING_TICKS;
        self.action
            .play(Act::Death, Some(self.player_pos), DYING_TICKS);
        self.player_path.clear();
        self.pending_interaction = None;
        self.attacked_by = None;
        self.fighting = None;
        self.active_prayers.clear();
        self.close_windows();
        for npc in &mut self.npcs {
            npc.target_player = false;
        }
    }

    /// While dying the player can't be hit and doesn't act; at the end, respawn.
    pub(super) fn tick_dying(&mut self) {
        if self.dying_ticks == 0 {
            return;
        }
        self.dying_ticks -= 1;
        if self.dying_ticks == 0 {
            self.respawn();
        }
    }

    /// Clicks that would make a dying player act. Windows can still close and options change.
    pub(super) fn ignored_while_dying(&self, command: &Command) -> bool {
        self.dying_ticks > 0
            && !matches!(
                command,
                Command::CloseBank
                    | Command::CloseLamp
                    | Command::CloseShop
                    | Command::CloseGe
                    | Command::MarketOpenModify(_)
                    | Command::TradeDecline
                    | Command::SetCombatStyle(_)
                    | Command::Examine(_)
                    | Command::ToggleLeaderboard
                    | Command::ToggleMuteMusic
                    | Command::ToggleAutoRetaliate
                    | Command::CycleNpcAttackOption
                    | Command::ToggleShiftDrop
                    | Command::ToggleDirectChat
                    | Command::ToggleAutoShot(_)
                    | Command::BindKey(..)
                    | Command::ResetKeys
                    | Command::ToggleWasdCamera
                    | Command::MarkTile(_)
                    | Command::RecolourTile(_)
                    | Command::StartTileLabel(_)
                    | Command::LabelTile(..)
                    | Command::MarkObject(_)
                    | Command::TagNpc(_)
                    | Command::TagNpcPattern(_)
                    | Command::TagItem(..)
                    | Command::ToggleMaxHitTrim
                    | Command::ToggleOpponentInfo
                    | Command::ToggleXpDrops
                    | Command::ToggleSpellFilter
                    | Command::CycleBotNames
                    | Command::ToggleBotChatter
                    | Command::ToggleHideBots
                    | Command::CycleDestinationColour
                    | Command::ViewDistance(_)
                    | Command::ToggleAlert(_)
                    | Command::ToggleDisplay(_)
                    | Command::SetClientLayout(_)
                    | Command::LootThreshold(_)
                    | Command::Volume(..)
                    | Command::ToggleInvertDrag
                    | Command::ToggleFarZoom
                    | Command::ZoomSpeed(_)
                    | Command::ToggleLootHighlight(_)
                    | Command::ToggleLootHidden(_)
                    | Command::SetMakeAmount(_)
                    | Command::LookDirection(_)
                    | Command::ZoomMinimap(_)
                    | Command::ResetXpTracker
                    | Command::ResetLootTracker
                    | Command::SetupQuickPrayers
                    | Command::PickQuickPrayer(_)
                    | Command::CyclePlayerAttackOption
                    | Command::SetChatFilter(_)
                    | Command::CycleGameFilter
                    | Command::CyclePublicFilter
                    | Command::CycleTradeFilter
                    | Command::ToggleFriend(_)
                    | Command::ToggleChatTimestamps
                    | Command::SwapInventorySlots(..)
            )
    }

    fn respawn(&mut self) {
        let died_at = self.player_pos;
        let mut safe = false;
        if self.pvm.ember_pit_wave > 0 {
            safe = true;
            self.end_ember_pits();
            self.log_game("You were driven out of the Ember Pits.");
        }
        if self.cw.active {
            // Dying forfeits the match and drops any carried standard.
            safe = true;
            self.cw = BannerClashMatch::default();
            self.log_game("You were knocked out of the Banner Clash match.");
        }
        if !safe {
            self.lose_items(died_at);
        }
        let home = self.respawn_tile();
        self.teleport_player(home);
        self.player_path.clear();
        self.pending_interaction = None;
        self.attacked_by = None;
        self.fighting = None;
        self.player_hp = self.skills.get_level(Skill::Hitpoints);
        self.prayer_points = self.skills.get_level(Skill::Prayer) as f32;
        self.spec.spec_energy = 100;
        self.run_energy = crate::rules::energy::MAX;
        self.active_prayers.clear();
        self.spec.poison.cure();
        let town = self.pvm.respawn.town();
        self.log_game(format!("You wake in {town}."));
    }

    /// A free tile beside the waystone the player is attuned to (Millbrook Castle's
    /// courtyard by default).
    pub(crate) fn respawn_tile(&self) -> crate::types::TilePos {
        let point = self.pvm.respawn.point;
        if point == 0 {
            return legacy(25, 107);
        }
        let stone = (self.world.objects.iter())
            .find(|o| o.kind == crate::world::ObjectKind::Waystone(point))
            .map(|o| o.pos);
        stone
            .and_then(|s| {
                [
                    (0, 1),
                    (1, 0),
                    (0, -1),
                    (-1, 0),
                    (1, 1),
                    (-1, 1),
                    (1, -1),
                    (-1, -1),
                ]
                .into_iter()
                .map(|(dx, dy)| crate::types::TilePos::new(s.x + dx, s.y + dy))
                .find(|&p| self.world.is_tile_walkable(p))
            })
            .unwrap_or(legacy(25, 107))
    }

    /// Keeps the 3 most valuable items where they are (worn items stay worn) and sends the
    /// rest to the grave, or to the floor in the Blightlands.
    fn lose_items(&mut self, died_at: crate::types::TilePos) {
        let mut held = Vec::new();
        let mut stacks = Vec::new();
        for (i, slot) in self.inventory.slots.iter().enumerate() {
            if let Some(s) = slot {
                held.push(Held::Pack(i));
                stacks.push(*s);
            }
        }
        for (slot, s) in &self.equipment.worn {
            held.push(Held::Worn(*slot));
            stacks.push(*s);
        }
        let kept = kept_counts(&stacks, ITEMS_KEPT, value);
        let mut lost = Vec::new();
        for ((where_, stack), keep) in held.iter().zip(&stacks).zip(kept) {
            if stack.amount == keep {
                continue;
            }
            merge_into(
                &mut lost,
                ItemStack {
                    amount: stack.amount - keep,
                    ..*stack
                },
            );
            let left = (keep > 0).then_some(ItemStack {
                amount: keep,
                ..*stack
            });
            match where_ {
                Held::Pack(i) => self.inventory.slots[*i] = left,
                Held::Worn(slot) => match left {
                    Some(s) => {
                        self.equipment.worn.insert(*slot, s);
                    }
                    None => {
                        self.equipment.worn.remove(slot);
                    }
                },
            }
        }
        if lost.is_empty() {
            return;
        }
        if self.world.is_blightlands(died_at) {
            for s in lost {
                self.world.spawn_ground_item(s, died_at);
            }
            self.log_game("You keep your 3 most valuable items. The rest lie where you fell.");
            return;
        }
        // Dying with a grave already out adds to that grave, wherever it is, and restarts
        // its timer.
        let grave = match self.grave.take() {
            Some(mut g) => {
                for s in lost {
                    merge_into(&mut g.items, s);
                }
                g.ticks_left = GRAVE_TICKS;
                g
            }
            None => Grave {
                pos: died_at,
                items: lost,
                ticks_left: GRAVE_TICKS,
            },
        };
        self.set_grave(Some(grave));
        self.log_game(
            "You keep your 3 most valuable items. The rest wait in a grave where you fell, \
             for 15 minutes.",
        );
    }

    /// Replaces the grave, and the object that shows it.
    pub(crate) fn set_grave(&mut self, grave: Option<Grave>) {
        if let Some(id) = self.grave_obj.take() {
            self.world.remove_object(id);
        }
        if let Some(g) = &grave {
            self.grave_obj = Some(self.world.place_object(ObjectKind::Grave, g.pos));
        }
        self.grave = grave;
    }

    /// Counts the grave down; when it runs out its items go to storage.
    pub(super) fn tick_grave(&mut self) {
        let Some(g) = &mut self.grave else {
            return;
        };
        g.ticks_left = g.ticks_left.saturating_sub(1);
        if g.ticks_left > 0 {
            return;
        }
        let items = std::mem::take(&mut g.items);
        for s in items {
            merge_into(&mut self.death_storage, s);
        }
        self.set_grave(None);
        self.log_game("Your grave has crumbled. Any banker can return what was in it, for a fee.");
    }

    /// Takes back what fits from the grave. Items worth 100k or more cost a fee, paid from
    /// coins carried, then from the bank.
    pub(super) fn loot_grave(&mut self) {
        let Some(grave) = self.grave.take() else {
            return;
        };
        self.action.play(Act::Bank, Some(grave.pos), 2);
        let mut taken: Vec<ItemStack> = Vec::new();
        let mut left = Vec::new();
        let mut short_of_coins = false;
        for s in grave.items.iter().copied() {
            let mut with = taken.clone();
            with.push(s);
            let fee = grave_fee(&with, value) - grave_fee(&taken, value);
            if self.coins_available() < fee {
                short_of_coins = true;
                left.push(s);
            } else if self.inventory.add_stack(s) {
                self.pay_coins(fee);
                taken.push(s);
            } else {
                left.push(s);
            }
        }
        if left.is_empty() {
            self.set_grave(None);
            self.log_game("You take your items back from the grave.");
        } else {
            self.set_grave(Some(Grave {
                items: left,
                ..grave
            }));
            self.log_game(if short_of_coins {
                "You can't afford the fee for everything in the grave."
            } else {
                "You have no room for everything in the grave."
            });
        }
    }

    /// A banker hands over items from graves that ran out, for 5% of anything worth 100k.
    pub(super) fn collect_death_storage(&mut self) {
        if self.death_storage.is_empty() {
            return;
        }
        let fee = storage_fee(&self.death_storage, value);
        if self.coins_available() < fee {
            self.log_game(format!(
                "The banker holds the items from your grave. Collecting them costs {} coins.",
                fee
            ));
            return;
        }
        self.pay_coins(fee);
        for s in std::mem::take(&mut self.death_storage) {
            self.add_to_bank(s);
        }
        self.log_game(if fee > 0 {
            format!(
                "The banker puts the items from your grave in your bank, for {} coins.",
                fee
            )
        } else {
            "The banker puts the items from your grave in your bank.".to_string()
        });
    }

    fn coins_available(&self) -> u32 {
        let banked: u32 = self
            .bank
            .iter()
            .filter(|b| b.id == ItemId::Coins)
            .map(|b| b.amount)
            .sum();
        self.inventory.count(ItemId::Coins).saturating_add(banked)
    }

    /// Takes coins from the pack first, then the bank. Check `coins_available` first.
    fn pay_coins(&mut self, amount: u32) {
        let from_pack = self.inventory.count(ItemId::Coins).min(amount);
        self.inventory.remove_amount(ItemId::Coins, from_pack);
        let mut rest = amount - from_pack;
        if let Some(b) = self.bank.iter_mut().find(|b| b.id == ItemId::Coins) {
            let take = b.amount.min(rest);
            b.amount -= take;
            rest -= take;
        }
        if !self.settings.bank_placeholders {
            self.bank.retain(|b| b.amount > 0 || b.id != ItemId::Coins);
        }
        debug_assert_eq!(rest, 0, "paid more coins than there were");
    }
}
