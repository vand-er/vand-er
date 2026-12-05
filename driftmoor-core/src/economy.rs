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
    /// A buy offer priced above what it filled at: the difference, ready to collect with the
    /// items (OSRS: the buyer gets gold back).
    #[serde(default)]
    pub coins_back: u32,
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

    /// Puts in a buy offer for `qty` of any tradeable item at `price` coins each, setting the
    /// whole cost aside from the inventory's coins.
    pub fn create_buy_offer(
        &mut self,
        item: ItemId,
        qty: u32,
        price: u32,
        inv: &mut Inventory,
    ) -> Result<String, &'static str> {
        if self.offers.len() >= 6 {
            return Err("All 6 Trading Post slots are full.");
        }
        if !crate::buy_offer::tradeable(item) {
            return Err("That item can't be traded on the Trading Post.");
        }
        if qty == 0 || price == 0 {
            return Err("Choose how many to buy and a price of at least 1 coin.");
        }
        let total_cost = qty
            .checked_mul(price)
            .ok_or("That offer costs more coins than you can hold.")?;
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
            coins_back: 0,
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
            coins_back: 0,
        });
        Ok(format!(
            "Placed Trading Post Sell offer: {}x {} @ {} gp ea.",
            qty,
            item.def().name,
            price
        ))
    }

    /// Simulated MMO bots gradually buy & sell items into active player Trading Post offers each tick.
    /// The other side trades at the guide price: a better offer fills sooner, a worse one
    /// slowly or never (`fill_odds`). A buy above the guide price pays the guide price and
    /// gets the difference back (OSRS: the buyer gets gold back).
    pub fn tick_market(&mut self) {
        for offer in &mut self.offers {
            let guide = Self::market_guide_price(offer.item);
            let Some(odds) = fill_odds(offer.is_buy, offer.price_each, guide) else {
                continue;
            };
            if offer.quantity_filled < offer.quantity_total && gen_range(0, odds) == 0 {
                let remaining = offer.quantity_total - offer.quantity_filled;
                let fill = gen_range(1, remaining.min(4) + 1);
                offer.quantity_filled += fill;
                if offer.is_buy {
                    offer.coins_or_items_ready += fill;
                    offer.coins_back += fill * offer.price_each.saturating_sub(guide);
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

    /// Changes the unfilled part of an open offer to `remaining` more at `price` each, keeping
    /// what has already gone through (and anything ready to collect) in the slot. A buy offer
    /// gets the old unfilled coins back and sets the new cost aside; a sell offer returns or
    /// takes items to match. Nothing changes if the new offer can't be paid for.
    /// OSRS: Modify offer on a Grand Exchange slot (Poll 84, Jun 2025).
    pub fn modify_offer(
        &mut self,
        idx: usize,
        remaining: u32,
        price: u32,
        inv: &mut Inventory,
    ) -> Result<String, &'static str> {
        let Some(offer) = self.offers.get(idx) else {
            return Err("There is no offer in that slot.");
        };
        if offer.quantity_filled >= offer.quantity_total {
            return Err("That offer has finished: collect it instead.");
        }
        if remaining == 0 || price == 0 {
            return Err("Choose a quantity and a price of at least 1 coin.");
        }
        let unfilled = offer.quantity_total - offer.quantity_filled;
        let total = offer
            .quantity_filled
            .checked_add(remaining)
            .ok_or("That offer is too big.")?;
        if offer.is_buy {
            let refund = unfilled as u64 * offer.price_each as u64;
            let cost = remaining as u64 * price as u64;
            if cost > u32::MAX as u64 {
                return Err("That offer costs more coins than you can hold.");
            }
            let have = inv.count(ItemId::Coins) as u64 + refund;
            if have < cost {
                return Err("You don't have enough coins for this Trading Post offer.");
            }
            if cost >= refund {
                inv.remove_amount(ItemId::Coins, (cost - refund) as u32);
            } else {
                inv.add_or_overflow(ItemId::Coins, (refund - cost) as u32);
            }
        } else if remaining > unfilled {
            let more = remaining - unfilled;
            if inv.count(offer.item) < more {
                return Err("You don't have that many to sell.");
            }
            inv.remove_amount(offer.item, more);
        } else if remaining < unfilled {
            inv.add_or_overflow(offer.item, unfilled - remaining);
        }
        let offer = &mut self.offers[idx];
        offer.quantity_total = total;
        offer.price_each = price;
        Ok(format!(
            "Modified Trading Post {} offer: {}x {} @ {} gp ea.",
            if offer.is_buy { "Buy" } else { "Sell" },
            remaining,
            offer.item.def().name,
            price
        ))
    }

    /// Hands over an offer's ready items or coins, removing the offer once it is finished.
    /// Takes everything ready from every offer, for the bank (OSRS: Collect to bank).
    /// Finished offers leave their slots.
    pub fn collect_all_ready(&mut self) -> Vec<ItemStack> {
        let mut out: Vec<ItemStack> = Vec::new();
        for o in &mut self.offers {
            let ready = std::mem::take(&mut o.coins_or_items_ready);
            let back = std::mem::take(&mut o.coins_back);
            if back > 0 {
                match out.iter_mut().find(|s| s.id == ItemId::Coins) {
                    Some(s) => s.amount += back,
                    None => out.push(ItemStack {
                        id: ItemId::Coins,
                        amount: back,
                        noted: false,
                    }),
                }
            }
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
            let back = std::mem::take(&mut self.offers[idx].coins_back);
            if back > 0 {
                inv.add_or_overflow(ItemId::Coins, back);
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

/// One chance in how many, each tick, that the market's bots trade into an offer, or None
/// when they never will. They trade at the guide price: an offer at it fills at the usual
/// pace, one 5% or more on the better side fills fast, one up to 5% on the worse side fills
/// slowly (somebody undercuts now and then), and anything worse waits forever.
pub fn fill_odds(is_buy: bool, price: u32, guide: u32) -> Option<u32> {
    // How far the offer is on the bots' good side, in hundredths of a coin.
    let (price, guide) = (price as i64 * 100, guide.max(1) as i64 * 100);
    let better = if is_buy { price - guide } else { guide - price };
    let five = guide / 20;
    if better >= five {
        Some(2)
    } else if better >= 0 {
        Some(5)
    } else if better >= -five {
        Some(20)
    } else {
        None
    }
}

#[cfg(test)]
mod fill_tests {
    use super::*;

    #[test]
    fn better_offers_fill_sooner_and_poor_ones_never() {
        assert_eq!(fill_odds(true, 100, 100), Some(5));
        assert_eq!(fill_odds(true, 105, 100), Some(2));
        assert_eq!(fill_odds(true, 95, 100), Some(20));
        assert_eq!(fill_odds(true, 94, 100), None);
        // Selling is the mirror image.
        assert_eq!(fill_odds(false, 95, 100), Some(2));
        assert_eq!(fill_odds(false, 106, 100), None);
    }

    #[test]
    fn an_overpriced_buy_gets_the_difference_back() {
        let mut inv = Inventory::default();
        inv.add_or_overflow(ItemId::Coins, 10_000);
        let guide = TradingPost::market_guide_price(ItemId::Logs);
        let mut post = TradingPost::default();
        post.create_buy_offer(ItemId::Logs, 3, guide * 2, &mut inv)
            .unwrap();
        assert_eq!(inv.count(ItemId::Coins), 10_000 - 3 * guide * 2);
        for _ in 0..200 {
            post.tick_market();
        }
        post.collect_offer(0, &mut inv).unwrap();
        assert_eq!(inv.count(ItemId::Logs), 3);
        assert_eq!(inv.count(ItemId::Coins), 10_000 - 3 * guide);
        assert!(post.offers.is_empty());
    }

    #[test]
    fn a_buy_offer_refuses_untradeables_and_overflow() {
        let mut inv = Inventory::default();
        inv.add_or_overflow(ItemId::Coins, 1_000);
        let mut post = TradingPost::default();
        assert!(
            post.create_buy_offer(ItemId::ClueScroll, 1, 1, &mut inv)
                .is_err()
        );
        assert!(post.create_buy_offer(ItemId::Logs, 0, 1, &mut inv).is_err());
        assert!(
            post.create_buy_offer(ItemId::Logs, u32::MAX, 2, &mut inv)
                .is_err()
        );
        assert!(
            post.create_buy_offer(ItemId::Logs, 1, 1_001, &mut inv)
                .is_err()
        );
        assert_eq!(inv.count(ItemId::Coins), 1_000);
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
