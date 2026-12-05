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
}

fn default_shop_name() -> String {
    "Millbrook General Store".to_string()
}

impl Default for GeneralStore {
    fn default() -> Self {
        Self {
            name: default_shop_name(),
            stock: vec![
                ItemStack {
                    id: ItemId::BronzeAxe,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::BronzePickaxe,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::SmallFishingNet,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::Tinderbox,
                    amount: 10,
                },
                ItemStack {
                    id: ItemId::BronzeSword,
                    amount: 4,
                },
                ItemStack {
                    id: ItemId::IronScimitar,
                    amount: 2,
                },
                ItemStack {
                    id: ItemId::SteelScimitar,
                    amount: 1,
                },
                ItemStack {
                    id: ItemId::WoodenShield,
                    amount: 4,
                },
                ItemStack {
                    id: ItemId::IronFullHelm,
                    amount: 2,
                },
                ItemStack {
                    id: ItemId::IronPlatebody,
                    amount: 2,
                },
                ItemStack {
                    id: ItemId::IronPlatelegs,
                    amount: 2,
                },
                ItemStack {
                    id: ItemId::Shortbow,
                    amount: 6,
                },
                ItemStack {
                    id: ItemId::BronzeArrow,
                    amount: 750,
                },
                ItemStack {
                    id: ItemId::AirRune,
                    amount: 300,
                },
                ItemStack {
                    id: ItemId::MindRune,
                    amount: 300,
                },
                ItemStack {
                    id: ItemId::WaterRune,
                    amount: 200,
                },
                ItemStack {
                    id: ItemId::EarthRune,
                    amount: 200,
                },
                ItemStack {
                    id: ItemId::FireRune,
                    amount: 200,
                },
                ItemStack {
                    id: ItemId::Shrimps,
                    amount: 25,
                },
                ItemStack {
                    id: ItemId::Egg,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::BucketOfMilk,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::PotOfFlour,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::Knife,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::Needle,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::GrimySagewort,
                    amount: 15,
                },
                ItemStack {
                    id: ItemId::VialOfWater,
                    amount: 15,
                },
                ItemStack {
                    id: ItemId::RawEssence,
                    amount: 50,
                },
                ItemStack {
                    id: ItemId::BoxTrap,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::Hammer,
                    amount: 5,
                },
                ItemStack {
                    id: ItemId::Plank,
                    amount: 25,
                },
                ItemStack {
                    id: ItemId::SagewortSeed,
                    amount: 15,
                },
                ItemStack {
                    id: ItemId::Spade,
                    amount: 10,
                },
                ItemStack {
                    id: ItemId::ClueScroll,
                    amount: 3,
                },
                ItemStack {
                    id: ItemId::Feather,
                    amount: 500,
                },
                ItemStack {
                    id: ItemId::Antipoison,
                    amount: 10,
                },
            ],
        }
    }
}

impl GeneralStore {
    /// A shop with a name and its starting stock.
    pub fn named(name: &str, stock: &[(ItemId, u32)]) -> Self {
        Self {
            name: name.to_string(),
            stock: stock
                .iter()
                .map(|&(id, amount)| ItemStack { id, amount })
                .collect(),
        }
    }

    pub fn buy_from_shop(
        &mut self,
        stock_idx: usize,
        inv: &mut Inventory,
    ) -> Result<String, &'static str> {
        if stock_idx >= self.stock.len() {
            return Err("Invalid shop item.");
        }
        let item = self.stock[stock_idx].id;
        let price = item.def().value.max(1);
        if self.stock[stock_idx].amount == 0 {
            return Err("The shop has run out of stock.");
        }
        if inv.count(ItemId::Coins) < price {
            return Err("You don't have enough coins.");
        }
        if !inv.add(item, 1) {
            return Err("You don't have enough inventory space.");
        }
        inv.remove_amount(ItemId::Coins, price);
        self.stock[stock_idx].amount -= 1;
        Ok(format!(
            "You bought 1x {} for {} coins.",
            item.def().name,
            price
        ))
    }

    pub fn sell_to_shop(
        &mut self,
        inv_idx: usize,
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
        let sell_price = (stack.id.def().value / 2).max(1);
        inv.remove_one_at(inv_idx);
        inv.add_or_overflow(ItemId::Coins, sell_price);
        if let Some(existing) = self.stock.iter_mut().find(|s| s.id == stack.id) {
            existing.amount += 1;
        } else {
            self.stock.push(ItemStack {
                id: stack.id,
                amount: 1,
            });
        }
        Ok(format!(
            "You sold 1x {} for {} coins.",
            stack.id.def().name,
            sell_price
        ))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradingPost {
    pub offers: Vec<MarketOffer>,
}

impl TradingPost {
    pub fn market_guide_price(item: ItemId) -> u32 {
        match item {
            ItemId::Cowhide => 100,
            ItemId::WillowLogs => 35,
            ItemId::OakLogs => 25,
            ItemId::Logs => 15,
            ItemId::StarmetalScimitar => 25500,
            ItemId::StarmetalPlatebody => 64000,
            ItemId::StarmetalPlatelegs => 62000,
            ItemId::StarmetalFullHelm => 34000,
            ItemId::StarmetalKiteshield => 52000,
            ItemId::Shrimps => 15,
            ItemId::Bones => 45,
            ItemId::BigBones => 180,
            _ => item.def().value.max(5),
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

    /// Collects what an offer has made so far. An offer with nothing ready that
    /// hasn't completed is aborted instead: its unfilled part is refunded.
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
            let offer = self.offers.remove(idx);
            let unfilled = offer.quantity_total - offer.quantity_filled;
            if unfilled == 0 {
                return Err("There is nothing to collect.");
            }
            return Ok(if offer.is_buy {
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
            });
        }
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
