//! Trading with a bot over two screens: first both sides offer items (yours can be taken
//! back) with a value line for each; once the bot accepts, a second screen lists the
//! whole deal to confirm before anything changes hands.
//! https://oldschool.runescape.wiki/w/Trading

use crate::bots::{BotRole, SimBot};
use crate::items::Inventory;
use crate::rng::gen_range;
use crate::types::{ItemId, ItemStack, SkillSet};

#[derive(Debug, Clone)]
pub struct TradeSession {
    pub bot_id: usize,
    pub bot_name: String,
    pub player_offer: Vec<ItemStack>,
    pub bot_offer: Vec<ItemStack>,
    pub player_accepted: bool,
    pub bot_accepted: bool,
    /// On the second screen, checking the deal before it is made.
    pub confirming: bool,
}

impl TradeSession {
    pub fn start_with_bot(bot: &SimBot) -> Self {
        let bot_offer = match bot.role {
            BotRole::FenwickWoodcutter => vec![
                ItemStack {
                    id: ItemId::WillowLogs,
                    amount: gen_range(5, 16),
                },
                ItemStack {
                    id: ItemId::OakLogs,
                    amount: gen_range(2, 8),
                },
            ],
            BotRole::MillbrookCowSlayer => vec![
                ItemStack {
                    id: ItemId::Cowhide,
                    amount: gen_range(4, 14),
                },
                ItemStack {
                    id: ItemId::RawBeef,
                    amount: gen_range(2, 7),
                },
            ],
            BotRole::SwampFisher => vec![ItemStack {
                id: ItemId::Shrimps,
                amount: gen_range(6, 18),
            }],
            BotRole::SwampMiner => vec![
                ItemStack {
                    id: ItemId::CopperOre,
                    amount: gen_range(4, 10),
                },
                ItemStack {
                    id: ItemId::TinOre,
                    amount: gen_range(4, 10),
                },
                ItemStack {
                    id: ItemId::IronOre,
                    amount: gen_range(1, 5),
                },
            ],
            BotRole::MarketTrader | BotRole::BankStanderMerchant => vec![
                ItemStack {
                    id: ItemId::StarmetalScimitar,
                    amount: 1,
                },
                ItemStack {
                    id: ItemId::AirRune,
                    amount: 50,
                },
                ItemStack {
                    id: ItemId::MindRune,
                    amount: 50,
                },
            ],
            BotRole::GoblinFighter | BotRole::RaiderBrawler | BotRole::BlightPker => vec![
                ItemStack {
                    id: ItemId::Coins,
                    amount: gen_range(150, 850),
                },
                ItemStack {
                    id: ItemId::BigBones,
                    amount: gen_range(1, 4),
                },
            ],
        };

        Self {
            bot_id: bot.id,
            bot_name: bot.name.to_string(),
            player_offer: Vec::new(),
            bot_offer,
            player_accepted: false,
            bot_accepted: false,
            confirming: false,
        }
    }

    /// Takes up to `amount` of offered line `offer_idx` back into the pack. Changing the
    /// offer goes back to the first screen.
    pub fn remove_player_item(&mut self, offer_idx: usize, amount: u32, inv: &mut Inventory) {
        let Some(line) = self.player_offer.get(offer_idx).copied() else {
            return;
        };
        let n = amount.min(line.amount);
        inv.add_or_overflow(line.id, n);
        if n == line.amount {
            self.player_offer.remove(offer_idx);
        } else {
            self.player_offer[offer_idx].amount -= n;
        }
        self.player_accepted = false;
        self.confirming = false;
        self.update_bot_acceptance();
    }

    /// What each side's offer is worth to the bot: (yours, theirs).
    pub fn values(&self) -> (u32, u32) {
        (
            offer_value(&self.player_offer),
            offer_value(&self.bot_offer),
        )
    }

    /// Offers up to `amount` of the item in inventory slot `inv_idx` (from every slot
    /// holding it).
    pub fn add_player_item(&mut self, inv_idx: usize, amount: u32, inv: &mut Inventory) {
        if let Some(stack) = inv.slots.get(inv_idx).and_then(|s| *s) {
            let take_amt = amount.min(inv.count(stack.id));
            if inv.remove_amount(stack.id, take_amt) {
                if let Some(existing) = self.player_offer.iter_mut().find(|s| s.id == stack.id) {
                    existing.amount += take_amt;
                } else {
                    self.player_offer.push(ItemStack {
                        id: stack.id,
                        amount: take_amt,
                    });
                }
                self.player_accepted = false;
                self.confirming = false;
                self.update_bot_acceptance();
            }
        }
    }

    pub fn update_bot_acceptance(&mut self) {
        let (player_val, bot_val) = self.values();
        // Bots want a fair deal: at least the full value of what they give.
        self.bot_accepted = player_val >= bot_val;
    }

    pub fn cancel(self, inv: &mut Inventory) {
        for item in self.player_offer {
            inv.add_or_overflow(item.id, item.amount);
        }
    }

    pub fn complete(self, inv: &mut Inventory) -> String {
        for item in self.bot_offer {
            inv.add_or_overflow(item.id, item.amount);
        }
        format!("Accepted trade with {}.", self.bot_name)
    }
}

pub struct LeaderboardRow {
    pub rank: usize,
    pub name: String,
    pub total_level: u32,
    pub combat_level: u32,
    pub is_player: bool,
}

pub fn build_leaderboard(
    player_name: &str,
    player_skills: &SkillSet,
    bots: &[SimBot],
) -> Vec<LeaderboardRow> {
    let mut entries: Vec<(String, u32, u32, bool)> = Vec::with_capacity(bots.len() + 1);
    entries.push((
        format!("{player_name} (you)"),
        player_skills.total_level(),
        player_skills.combat_level(),
        true,
    ));
    for bot in bots {
        entries.push((
            bot.name.to_string(),
            bot.skills.total_level(),
            bot.skills.combat_level(),
            false,
        ));
    }
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.2.cmp(&a.2)));
    entries
        .into_iter()
        .enumerate()
        .map(
            |(i, (name, total_level, combat_level, is_player))| LeaderboardRow {
                rank: i + 1,
                name,
                total_level,
                combat_level,
                is_player,
            },
        )
        .collect()
}

/// What a list of items is worth to a bot.
pub fn offer_value(items: &[ItemStack]) -> u32 {
    items
        .iter()
        .map(|s| trade_value(s.id).saturating_mul(s.amount))
        .fold(0u32, u32::saturating_add)
}

/// What a bot thinks an item is worth in coins.
fn trade_value(id: ItemId) -> u32 {
    if id == ItemId::Coins {
        1
    } else {
        // The same price the Trading Post pays, so bot trades can't be flipped for profit.
        crate::economy::TradingPost::market_guide_price(id)
    }
}
