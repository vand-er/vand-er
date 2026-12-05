//! Setting up a Trading Post buy offer: find any item by name, then choose how many and the
//! price each (the guide price, 5% steps, or a typed amount).
//!
//! OSRS: the Grand Exchange's buy screen searches every tradeable item by name (Enter takes
//! the first match), and sets the quantity (+1/+10/+100/...) and price (guide price, -5%/+5%,
//! or a typed price), and remembers the last item searched.
//! https://oldschool.runescape.wiki/w/Grand_Exchange
//! https://oldschool.runescape.wiki/w/Update:The_Grand_Exchange

use crate::economy::TradingPost;
use crate::types::ItemId;

/// Items that can't go through the Trading Post: coins themselves, quest papers, clue
/// rewards and tickets bound to the player.
const UNTRADEABLE: [ItemId; 8] = [
    ItemId::Coins,
    ItemId::LoveLetter,
    ItemId::ReplyLetter,
    ItemId::StrangeTalisman,
    ItemId::ResearchNotes,
    ItemId::ClueScroll,
    ItemId::RewardCasket,
    ItemId::ClashTicket,
];

/// Can the item be bought and sold on the Trading Post?
pub fn tradeable(item: ItemId) -> bool {
    !UNTRADEABLE.contains(&item)
}

/// Tradeable items whose name holds `query` (any case), best first: names that start with
/// it, then a word that starts with it, then anywhere; alphabetical within each. An empty
/// query finds nothing.
pub fn search(query: &str, limit: usize) -> Vec<ItemId> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(u8, &'static str, ItemId)> = ItemId::ALL
        .iter()
        .filter(|&&id| tradeable(id))
        .filter_map(|&id| {
            let name = id.def().name;
            let lower = name.to_lowercase();
            let rank = if lower.starts_with(&q) {
                0
            } else if lower.split([' ', '-', '(']).any(|w| w.starts_with(&q)) {
                1
            } else if lower.contains(&q) {
                2
            } else {
                return None;
            };
            Some((rank, name, id))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(b.1)));
    found.into_iter().take(limit).map(|(_, _, id)| id).collect()
}

/// The price one 5% step up or down from `price`, at least 1 coin per step and never
/// below 1 coin (OSRS: the -5% and +5% buttons).
pub fn step_price(price: u32, up: bool) -> u32 {
    let step = (price as u64 * 5).div_ceil(100).max(1) as u32;
    if up {
        price.saturating_add(step)
    } else {
        price.saturating_sub(step).max(1)
    }
}

/// A typed amount: digits, optionally ending in k (thousand) or m (million), as in "25k".
/// None for nothing, zero, or more than fits.
pub fn parse_amount(typed: &str) -> Option<u32> {
    let t = typed.trim().to_lowercase();
    let (digits, times) = match t.chars().last()? {
        'k' => (&t[..t.len() - 1], 1_000u64),
        'm' => (&t[..t.len() - 1], 1_000_000u64),
        _ => (t.as_str(), 1u64),
    };
    let n: u64 = digits.parse().ok()?;
    u32::try_from(n.checked_mul(times)?).ok().filter(|&n| n > 0)
}

/// A buy offer being set up: the item, how many and the price each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuyDraft {
    pub item: ItemId,
    pub quantity: u32,
    pub price: u32,
}

impl BuyDraft {
    /// One of `item` at its guide price.
    pub fn new(item: ItemId) -> Self {
        Self {
            item,
            quantity: 1,
            price: TradingPost::market_guide_price(item),
        }
    }

    pub fn guide(&self) -> u32 {
        TradingPost::market_guide_price(self.item)
    }

    /// Adds `n` to the quantity (a negative `n` takes away, down to 1).
    pub fn add_quantity(&mut self, n: i64) {
        self.quantity = (self.quantity as i64 + n).clamp(1, u32::MAX as i64) as u32;
    }

    /// As many as `coins` pay for at the current price (at least 1).
    pub fn all_affordable(&mut self, coins: u32) {
        self.quantity = (coins / self.price.max(1)).max(1);
    }

    pub fn step_price(&mut self, up: bool) {
        self.price = step_price(self.price, up);
    }

    /// The coins the offer sets aside.
    pub fn total(&self) -> u64 {
        self.quantity as u64 * self.price as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_finds_any_tradeable_item_best_match_first() {
        // Names starting with the text come before names holding it elsewhere.
        let found = search("logs", 10);
        assert_eq!(found.first(), Some(&ItemId::Logs));
        assert!(found.contains(&ItemId::OakLogs) && found.contains(&ItemId::WillowLogs));
        // Any case, and a word inside the name counts.
        assert!(search("SCIMITAR", 10).contains(&ItemId::StarmetalScimitar));
        assert_eq!(search("rune", 3).len(), 3, "the limit caps the list");
        assert!(search("", 10).is_empty());
        assert!(search("zzzz", 10).is_empty());
    }

    #[test]
    fn search_leaves_out_untradeables() {
        assert!(search("coins", 10).is_empty());
        assert!(!search("letter", 10).contains(&ItemId::LoveLetter));
        assert!(tradeable(ItemId::Shrimps) && !tradeable(ItemId::ClueScroll));
    }

    #[test]
    fn price_steps_are_five_percent_and_at_least_a_coin() {
        assert_eq!(step_price(1000, true), 1050);
        assert_eq!(step_price(1000, false), 950);
        // Rounds up, so a cheap item still moves.
        assert_eq!(step_price(10, true), 11);
        assert_eq!(step_price(1, false), 1);
        assert_eq!(step_price(u32::MAX, true), u32::MAX);
    }

    #[test]
    fn typed_amounts_take_k_and_m() {
        assert_eq!(parse_amount("250"), Some(250));
        assert_eq!(parse_amount("25k"), Some(25_000));
        assert_eq!(parse_amount("2M"), Some(2_000_000));
        assert_eq!(parse_amount("0"), None);
        assert_eq!(parse_amount(""), None);
        assert_eq!(parse_amount("k"), None);
        assert_eq!(parse_amount("99999m"), None);
    }

    #[test]
    fn a_draft_starts_at_one_at_the_guide_price() {
        let mut d = BuyDraft::new(ItemId::StarmetalScimitar);
        assert_eq!((d.quantity, d.price), (1, d.guide()));
        d.add_quantity(100);
        d.add_quantity(-1000);
        assert_eq!(d.quantity, 1, "quantity never drops below 1");
        d.price = 100;
        d.all_affordable(1_050);
        assert_eq!((d.quantity, d.total()), (10, 1_000));
    }
}
