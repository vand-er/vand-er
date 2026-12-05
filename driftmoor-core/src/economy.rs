use crate::items::Inventory;
use crate::rng::gen_range;
use crate::types::{ItemId, ItemStack};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketOffer {
    pub slot: usize,
    pub item: ItemId,
    pub is_buy: bool,
    pub price_each: u32,
    pub quantity_total: u32,
    pub quantity_filled: u32,
    pub coins_or_items_ready: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralStore {
    #[serde(default = "default_shop_name")]
    pub name: String,
    pub stock: Vec<ItemStack>,
    /// The shop's usual stock, which `restock` moves back toward. Empty in old saves; the
    /// loader fills it in from the world.
    #[serde(default)]
    pub base: Vec<ItemStack>,
}

/// Shop prices move by 3% of the item's value for each item above or below usual stock.
/// https://oldschool.runescape.wiki/w/General_store
const CHANGE_PERCENT: i64 = 3;
/// A shop pays 40% of value at usual stock, never under 10%.
const SELL_PERCENT: i64 = 40;
const MIN_SELL_PERCENT: i64 = 10;
/// A shop never sells for less than 30% of value, nor more than 130%.
const MIN_BUY_PERCENT: i64 = 30;
const MAX_BUY_PERCENT: i64 = 130;
/// Shops restock and destock once a minute.
pub const RESTOCK_TICKS: u64 = 100;

fn default_shop_name() -> String {
    "Millbrook Castle Provisions".to_string()
}

impl Default for GeneralStore {
    fn default() -> Self {
        Self::with_base(
            default_shop_name(),
            vec![
                ItemStack {
                    id: ItemId::BronzeAxe,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::BronzePickaxe,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::SmallFishingNet,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Tinderbox,
                    amount: 10,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::BronzeSword,
                    amount: 4,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::IronScimitar,
                    amount: 2,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::SteelScimitar,
                    amount: 1,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::WoodenShield,
                    amount: 4,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::IronFullHelm,
                    amount: 2,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::IronPlatebody,
                    amount: 2,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::IronPlatelegs,
                    amount: 2,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Shortbow,
                    amount: 6,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::BronzeArrow,
                    amount: 750,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::AirRune,
                    amount: 300,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::MindRune,
                    amount: 300,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::WaterRune,
                    amount: 200,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::EarthRune,
                    amount: 200,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::FireRune,
                    amount: 200,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Shrimps,
                    amount: 25,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Egg,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::BucketOfMilk,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::PotOfFlour,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Knife,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Needle,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::GrimySagewort,
                    amount: 15,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::VialOfWater,
                    amount: 15,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::RawEssence,
                    amount: 50,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::BoxTrap,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Hammer,
                    amount: 5,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Plank,
                    amount: 25,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Nails,
                    amount: 500,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::SagewortSeed,
                    amount: 15,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Spade,
                    amount: 10,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::SeedDibber,
                    amount: 10,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::ClueScroll,
                    amount: 3,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Feather,
                    amount: 500,
                    noted: false,
                },
                ItemStack {
                    id: ItemId::Antipoison,
                    amount: 10,
                    noted: false,
                },
            ],
        )
    }
}

impl GeneralStore {
    /// A shop with a name and its starting stock.
    pub fn named(name: &str, stock: &[(ItemId, u32)]) -> Self {
        Self::with_base(
            name.to_string(),
            stock
                .iter()
                .map(|&(id, amount)| ItemStack {
                    id,
                    amount,
                    noted: false,
                })
                .collect(),
        )
    }

    fn with_base(name: String, stock: Vec<ItemStack>) -> Self {
        Self {
            name,
            base: stock.clone(),
            stock,
        }
    }

    fn usual(&self, id: ItemId) -> i64 {
        self.base
            .iter()
            .find(|s| s.id == id)
            .map_or(0, |s| s.amount as i64)
    }

    fn held(&self, id: ItemId) -> i64 {
        self.stock
            .iter()
            .find(|s| s.id == id)
            .map_or(0, |s| s.amount as i64)
    }

    /// What the shop charges for one `id` now: dearer when stock is short, cheaper when the
    /// shop is overstocked.
    pub fn buy_price(&self, id: ItemId) -> u32 {
        let over = self.held(id) - self.usual(id);
        let pct = (100 - CHANGE_PERCENT * over).clamp(MIN_BUY_PERCENT, MAX_BUY_PERCENT);
        ((id.def().value as i64 * pct / 100) as u32).max(1)
    }

    /// What the shop pays for one `id` now: 40% of value, 3% less for each one it already
    /// has beyond its usual stock, never under 10%.
    pub fn sell_price(&self, id: ItemId) -> u32 {
        let over = (self.held(id) - self.usual(id)).max(0);
        let pct = (SELL_PERCENT - CHANGE_PERCENT * over).max(MIN_SELL_PERCENT);
        ((id.def().value as i64 * pct / 100) as u32).max(1)
    }

    /// One restock step: each item moves toward its usual stock, by a tenth of it (at least
    /// one) when short and by one when overstocked. Lines the shop doesn't usually carry go
    /// once they reach 0.
    pub fn restock(&mut self) {
        for b in &self.base {
            if !self.stock.iter().any(|s| s.id == b.id) {
                self.stock.push(ItemStack {
                    id: b.id,
                    amount: 0,
                    noted: false,
                });
            }
        }
        let base = self.base.clone();
        let usual = |id| base.iter().find(|b| b.id == id).map_or(0, |b| b.amount);
        for s in &mut self.stock {
            let want = usual(s.id);
            if s.amount < want {
                s.amount = (s.amount + (want / 10).max(1)).min(want);
            } else if s.amount > want {
                s.amount -= 1;
            }
        }
        self.stock
            .retain(|s| s.amount > 0 || base.iter().any(|b| b.id == s.id));
    }

    /// Buys up to `amount` of stock line `stock_idx`, one at a time at the price of the
    /// moment (each one bought raises the next price). Stops early when the stock, the coins
    /// or the inventory run out; it is only an error when not even one could be bought.
    pub fn buy_from_shop(
        &mut self,
        stock_idx: usize,
        amount: u32,
        inv: &mut Inventory,
    ) -> Result<String, &'static str> {
        if stock_idx >= self.stock.len() {
            return Err("Invalid shop item.");
        }
        let item = self.stock[stock_idx].id;
        let (mut bought, mut spent) = (0, 0);
        let mut why = "";
        while bought < amount {
            let price = self.buy_price(item);
            if self.stock[stock_idx].amount == 0 {
                why = "The shop has run out of stock.";
                break;
            }
            if inv.count(ItemId::Coins) < price {
                why = "You don't have enough coins.";
                break;
            }
            if !inv.add(item, 1) {
                why = "You don't have enough inventory space.";
                break;
            }
            inv.remove_amount(ItemId::Coins, price);
            self.stock[stock_idx].amount -= 1;
            bought += 1;
            spent += price;
        }
        if bought == 0 {
            return Err(why);
        }
        Ok(format!(
            "You bought {}x {} for {} coins.",
            bought,
            item.def().name,
            spent
        ))
    }

    /// Sells up to `amount` of the item in inventory slot `inv_idx` (from any slot holding
    /// it), one at a time at the price of the moment.
    pub fn sell_to_shop(
        &mut self,
        inv_idx: usize,
        amount: u32,
        inv: &mut Inventory,
    ) -> Result<String, &'static str> {
        let stack = inv
            .slots
            .get(inv_idx)
            .and_then(|s| *s)
            .ok_or("Empty slot.")?;
        if stack.id == ItemId::Coins {
            return Err("You can't sell coins to a shop!");
        }
        let (mut sold, mut earned) = (0, 0);
        while sold < amount {
            let slot = if inv.slots[inv_idx].is_some_and(|s| s.id == stack.id) {
                Some(inv_idx)
            } else {
                inv.slots
                    .iter()
                    .position(|s| s.is_some_and(|s| s.id == stack.id))
            };
            let Some(slot) = slot else { break };
            let price = self.sell_price(stack.id);
            inv.remove_one_at(slot);
            inv.add_or_overflow(ItemId::Coins, price);
            if let Some(existing) = self.stock.iter_mut().find(|s| s.id == stack.id) {
                existing.amount += 1;
            } else {
                self.stock.push(ItemStack {
                    id: stack.id,
                    amount: 1,
                    noted: false,
                });
            }
            sold += 1;
            earned += price;
        }
        Ok(format!(
            "You sold {}x {} for {} coins.",
            sold,
            stack.id.def().name,
            earned
        ))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradingPost {
    pub offers: Vec<MarketOffer>,
}

impl TradingPost {
    /// The Trading Post price. Anything a shop stocks trades at its shop value, so buying from
    /// a shop to sell here makes nothing.
    /// What a pile of items is worth at Trading Post prices (coins count at face value).
    pub fn value_of(stacks: &[ItemStack]) -> u64 {
        stacks
            .iter()
            .map(|s| {
                let each = match s.id {
                    ItemId::Coins => 1,
                    id => Self::market_guide_price(id),
                };
                each as u64 * s.amount as u64
            })
            .sum()
    }

    pub fn market_guide_price(item: ItemId) -> u32 {
        match item {
            ItemId::WillowLogs => 35,
            ItemId::OakLogs => 25,
            ItemId::StarmetalScimitar => 25500,
            ItemId::StarmetalPlatebody => 64000,
            ItemId::StarmetalPlatelegs => 62000,
            ItemId::StarmetalFullHelm => 34000,
            ItemId::StarmetalKiteshield => 52000,
            ItemId::BigBones => 180,
            _ => item.def().value.max(1),
        }
    }

    pub fn create_buy_offer(
        &mut self,
        item: ItemId,
        qty: u32,
        inv: &mut Inventory,
    ) -> Result<String, &'static str> {
        if self.offers.len() >= 6 {
            return Err("All 6 Trading Post slots are full.");
        }
        let price = Self::market_guide_price(item);
        let total_cost = price * qty;
        if inv.count(ItemId::Coins) < total_cost {
            return Err("You don't have enough coins for this Trading Post offer.");
        }
        inv.remove_amount(ItemId::Coins, total_cost);
        let slot = self.offers.len();
        self.offers.push(MarketOffer {
            slot,
            item,
            is_buy: true,
            price_each: price,
            quantity_total: qty,
            quantity_filled: 0,
            coins_or_items_ready: 0,
        });
        Ok(format!(
            "Placed Trading Post Buy offer: {}x {} @ {} gp ea.",
            qty,
            item.def().name,
            price
        ))
    }

    pub fn create_sell_offer(
        &mut self,
        item: ItemId,
        inv: &mut Inventory,
    ) -> Result<String, &'static str> {
        if self.offers.len() >= 6 {
            return Err("All 6 Trading Post slots are full.");
        }
        let qty = inv.count(item);
        if qty == 0 || item == ItemId::Coins {
            return Err("You don't have any of that item to sell.");
        }
        let price = Self::market_guide_price(item);
        inv.remove_amount(item, qty);
        let slot = self.offers.len();
        self.offers.push(MarketOffer {
            slot,
            item,
            is_buy: false,
            price_each: price,
            quantity_total: qty,
            quantity_filled: 0,
            coins_or_items_ready: 0,
        });
        Ok(format!(
            "Placed Trading Post Sell offer: {}x {} @ {} gp ea.",
            qty,
            item.def().name,
            price
        ))
    }

    /// Simulated MMO bots gradually buy & sell items into active player Trading Post offers each tick.
    pub fn tick_market(&mut self) {
        for offer in &mut self.offers {
            if offer.quantity_filled < offer.quantity_total && gen_range(0, 5) == 0 {
                let remaining = offer.quantity_total - offer.quantity_filled;
                let fill = gen_range(1, remaining.min(4) + 1);
                offer.quantity_filled += fill;
                if offer.is_buy {
                    offer.coins_or_items_ready += fill;
                } else {
                    offer.coins_or_items_ready += fill * offer.price_each;
                }
            }
        }
    }

    /// Collects what an offer has made so far. Nothing ready leaves the offer as it is;
    /// aborting is its own action (`abort_offer`), as on the OSRS Grand Exchange.
    pub fn collect_offer(
        &mut self,
        idx: usize,
        inv: &mut Inventory,
    ) -> Result<String, &'static str> {
        if idx >= self.offers.len() {
            return Err("There is no offer in that slot.");
        }
        let ready = self.offers[idx].coins_or_items_ready;
        if ready == 0 {
            let offer = &self.offers[idx];
            if offer.quantity_filled >= offer.quantity_total {
                self.offers.remove(idx);
            }
            return Err("There is nothing to collect yet.");
        }
        self.collect_ready(idx, inv)
    }

    /// Aborts an offer: collects anything ready, then refunds the unfilled part.
    pub fn abort_offer(&mut self, idx: usize, inv: &mut Inventory) -> Result<String, &'static str> {
        if idx >= self.offers.len() {
            return Err("There is no offer in that slot.");
        }
        let mut msg = String::new();
        if self.offers[idx].coins_or_items_ready > 0 {
            let offers = self.offers.len();
            msg = self.collect_ready(idx, inv)?;
            if self.offers.len() < offers {
                // That finished it.
                return Ok(msg);
            }
            if self.offers[idx].coins_or_items_ready > 0 {
                return Err("You don't have enough inventory space.");
            }
            msg.push(' ');
        }
        let offer = self.offers.remove(idx);
        let unfilled = offer.quantity_total - offer.quantity_filled;
        if unfilled == 0 {
            return Ok(msg.trim_end().to_string());
        }
        Ok(msg
            + &if offer.is_buy {
                inv.add_or_overflow(ItemId::Coins, unfilled * offer.price_each);
                format!(
                    "Aborted Trading Post offer: refunded {} coins.",
                    unfilled * offer.price_each
                )
            } else {
                inv.add_or_overflow(offer.item, unfilled);
                format!(
                    "Aborted Trading Post offer: {}x {} returned.",
                    unfilled,
                    offer.item.def().name
                )
            })
    }

    /// Hands over an offer's ready items or coins, removing the offer once it is finished.
    /// Takes everything ready from every offer, for the bank (OSRS: Collect to bank).
    /// Finished offers leave their slots.
    pub fn collect_all_ready(&mut self) -> Vec<ItemStack> {
        let mut out: Vec<ItemStack> = Vec::new();
        for o in &mut self.offers {
            let ready = std::mem::take(&mut o.coins_or_items_ready);
            if ready > 0 {
                let id = if o.is_buy { o.item } else { ItemId::Coins };
                match out.iter_mut().find(|s| s.id == id) {
                    Some(s) => s.amount += ready,
                    None => out.push(ItemStack {
                        id,
                        amount: ready,
                        noted: false,
                    }),
                }
            }
        }
        self.offers
            .retain(|o| o.quantity_filled < o.quantity_total || o.coins_or_items_ready > 0);
        out
    }

    fn collect_ready(&mut self, idx: usize, inv: &mut Inventory) -> Result<String, &'static str> {
        let ready = self.offers[idx].coins_or_items_ready;
        if self.offers[idx].is_buy {
            let item = self.offers[idx].item;
            let mut collected = 0;
            for _ in 0..ready {
                if inv.add(item, 1) {
                    collected += 1;
                } else {
                    break;
                }
            }
            if collected == 0 {
                return Err("You don't have enough inventory space.");
            }
            self.offers[idx].coins_or_items_ready -= collected;
            if self.offers[idx].quantity_filled >= self.offers[idx].quantity_total
                && self.offers[idx].coins_or_items_ready == 0
            {
                self.offers.remove(idx);
            }
            Ok(format!(
                "Collected {}x {} from Trading Post.",
                collected,
                item.def().name
            ))
        } else {
            inv.add_or_overflow(ItemId::Coins, ready);
            self.offers[idx].coins_or_items_ready = 0;
            if self.offers[idx].quantity_filled >= self.offers[idx].quantity_total {
                self.offers.remove(idx);
            }
            Ok(format!("Collected {} coins from Trading Post.", ready))
        }
    }
}

#[cfg(test)]
mod value_tests {
    use super::*;

    #[test]
    fn a_pile_is_worth_its_trading_post_price() {
        let pile = [
            ItemStack {
                id: ItemId::Coins,
                amount: 1500,
                noted: false,
            },
            ItemStack {
                id: ItemId::WillowLogs,
                amount: 10,
                noted: false,
            },
        ];
        let logs = TradingPost::market_guide_price(ItemId::WillowLogs) as u64;
        assert_eq!(TradingPost::value_of(&pile), 1500 + 10 * logs);
        assert_eq!(TradingPost::value_of(&[]), 0);
    }
}
