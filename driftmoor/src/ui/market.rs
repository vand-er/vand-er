//! The Trading Post window: the six offer slots, and the buy screen that finds any item by
//! name and sets the quantity and price (OSRS: the Grand Exchange's buy offer screen).

use super::*;
use driftmoor_core::buy_offer::{self, BuyDraft};
use driftmoor_core::economy::fill_odds;

/// How many search results the buy screen lists.
const RESULTS: usize = 15;

/// Which number the buy screen's typed box sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketField {
    Quantity,
    Price,
}

/// The Trading Post's buy screen.
#[derive(Debug, Default)]
pub struct MarketBuy {
    /// The buy screen is showing instead of the offer slots.
    pub open: bool,
    /// The search text, while the search box takes keys.
    pub search: Option<String>,
    /// The offer being set up. It stays after the offer is placed (or the window closes),
    /// so the last item searched is still there next time (OSRS remembers it too).
    pub draft: Option<BuyDraft>,
    /// A quantity or price being typed (the X buttons).
    pub entry: Option<(MarketField, String)>,
    /// An open offer being changed (Modify offer) instead of a new buy offer.
    pub modify: Option<Modify>,
    /// The last buy offer placed, for Repeat last offer (OSRS: Repeat Offer, Jun 2025).
    pub last: Option<BuyDraft>,
}

/// An open offer being modified: its slot, whether it buys, and the buy offer that was being
/// set up before (put back when the screen closes).
#[derive(Debug, Clone, Copy)]
pub struct Modify {
    pub slot: usize,
    pub is_buy: bool,
    kept: Option<BuyDraft>,
}

impl MarketBuy {
    /// A box on the buy screen is taking keys.
    pub fn typing(&self) -> bool {
        self.search.is_some() || self.entry.is_some()
    }

    /// The box taking keys, and whether it takes a number.
    pub fn text_box(&mut self) -> Option<(&mut String, bool)> {
        match (&mut self.entry, &mut self.search) {
            (Some((_, typed)), _) => Some((typed, true)),
            (None, Some(query)) => Some((query, false)),
            (None, None) => None,
        }
    }

    /// Enter: a typed number sets the quantity or price; in the search it picks the first
    /// item found (as on the OSRS Grand Exchange).
    pub fn enter(&mut self) {
        if let Some((field, typed)) = self.entry.take() {
            if let (Some(n), Some(d)) = (buy_offer::parse_amount(&typed), self.draft.as_mut()) {
                match field {
                    MarketField::Quantity => d.quantity = n,
                    MarketField::Price => d.price = n,
                }
            }
        } else if let Some(query) = &self.search
            && let Some(&item) = buy_offer::search(query, 1).first()
        {
            self.choose(item);
        }
    }

    /// Picks the item to buy: one at its guide price.
    pub fn choose(&mut self, item: ItemId) {
        self.draft = Some(BuyDraft::new(item));
        self.search = None;
        self.entry = None;
    }

    /// Escape stops typing. True if something was being typed.
    pub fn escape(&mut self) -> bool {
        self.entry.take().is_some() || self.search.take().is_some()
    }

    /// Opens the setup screen on an open offer: its item, the part still unfilled and its
    /// price (OSRS: Modify offer).
    pub fn start_modify(&mut self, slot: usize, offer: &crate::economy::MarketOffer) {
        let kept = match self.modify.take() {
            Some(m) => m.kept,
            None => self.draft,
        };
        self.modify = Some(Modify {
            slot,
            is_buy: offer.is_buy,
            kept,
        });
        self.draft = Some(BuyDraft {
            item: offer.item,
            quantity: (offer.quantity_total - offer.quantity_filled).max(1),
            price: offer.price_each,
        });
        self.open = true;
        self.search = None;
        self.entry = None;
    }

    /// Back to the offer slots (the item set up is kept; a modify puts back the buy offer
    /// that was being set up before it).
    pub fn close(&mut self) {
        self.open = false;
        self.search = None;
        self.entry = None;
        if let Some(m) = self.modify.take() {
            self.draft = m.kept;
        }
    }
}

/// The Trading Post window.
pub(super) fn draw_market(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
) {
    let (bw, bh) = (560.0, 330.0);
    let (bx, by, close) = modal("Trading Post", bw, bh, input.mouse, input.left_clicked);
    if close {
        *action = Some(Command::CloseGe);
    }
    if ui.market_buy.open {
        draw_buy_screen(ui, v, input, action, bx, by, bw, bh - 28.0);
    } else {
        draw_offers(ui, v, input, action, bx, by, bw, bh - 28.0);
    }
}

/// A labelled button; true when clicked.
fn button(label: &str, r: Rect, active: bool, input: &Input) -> bool {
    let hover = r.contains(input.mouse);
    frame::button(r.x, r.y, r.w, r.h, active, hover);
    centered(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.0, 14.0, INK);
    input.left_clicked && hover
}

/// The index: Buy, the six offer slots and the collect buttons.
#[allow(clippy::too_many_arguments)]
fn draw_offers(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    bx: f32,
    by: f32,
    bw: f32,
    h: f32,
) {
    let HudView { models, market, .. } = *v;
    let Input {
        mouse,
        left_clicked,
        right_clicked,
        ..
    } = *input;
    if button(
        "Buy...",
        Rect::new(bx + 10.0, by + 8.0, 110.0, 30.0),
        false,
        input,
    ) {
        ui.market_buy.open = true;
        ui.market_buy.search = Some(String::new());
    }
    text(
        "Find anything to buy. Click an inventory item to sell it.",
        bx + 130.0,
        by + 28.0,
        14.0,
        INK,
    );
    text(
        "Your offers (click to collect, right-click to Modify or Abort) - 6 slots",
        bx + 10.0,
        by + 60.0,
        15.0,
        HIGHLIGHT,
    );
    // Repeat last offer: the last buy offer placed, again (OSRS: Repeat Offer, Jun 2025).
    if let Some(last) = ui.market_buy.last {
        let r = Rect::new(bx + 10.0, by + h - 34.0, 120.0, 26.0);
        if button("Repeat last", r, false, input) {
            *action = Some(Command::MarketPlaceBuy(
                last.item,
                last.quantity,
                last.price,
            ));
        }
        if r.contains(mouse) {
            ui.hover_text = format!(
                "Buy {}x {} @ {} gp again",
                commas(last.quantity as u64),
                last.item.def().name,
                commas(last.price as u64)
            );
        }
    }
    // Collect every offer at once, into the inventory or the bank.
    let buttons = [
        ("Collect all", Command::MarketCollectAll(false)),
        ("To bank", Command::MarketCollectAll(true)),
    ];
    for (k, (label, cmd)) in buttons.into_iter().enumerate() {
        let r = Rect::new(bx + bw - 190.0 + k as f32 * 92.0, by + h - 34.0, 88.0, 26.0);
        if button(label, r, false, input) {
            *action = Some(cmd);
        }
    }
    for i in 0..6 {
        let x = bx + 10.0 + (i % 3) as f32 * 180.0;
        let y = by + 68.0 + (i / 3) as f32 * 92.0;
        let r = Rect::new(x, y, 172.0, 86.0);
        draw_rectangle(r.x, r.y, r.w, r.h, SLATE_DARK);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, BRASS_DARK);
        if let Some(offer) = market.offers.get(i) {
            draw_offer(models, offer, x, y);
            if r.contains(mouse) {
                let name = offer.item.def().name;
                ui.hover_text = format!("Collect {name} / right-click for more options");
                if left_clicked {
                    *action = Some(Command::MarketCollectSlot(i));
                } else if right_clicked && !input.menu_open {
                    // Aborting is never one click away (OSRS: Abort offer on the menu).
                    let option = |label: &str, action| MenuOption {
                        label: label.to_string(),
                        target_name: name.to_string(),
                        target_color: Color::new(1.0, 0.56, 0.25, 1.0),
                        target_level: None,
                        action,
                    };
                    let mut options = vec![option("Collect ", Command::MarketCollectSlot(i))];
                    if offer.quantity_filled < offer.quantity_total {
                        // Modify only opens the setup screen; nothing changes until Confirm.
                        options.push(option("Modify offer ", Command::MarketOpenModify(i)));
                    }
                    options.push(option("Abort offer ", Command::MarketAbortSlot(i)));
                    quantity::open_menu(ui, input, options);
                }
            }
        } else {
            centered(
                "Empty",
                x + 86.0,
                y + 48.0,
                15.0,
                Color::new(0.5, 0.52, 0.5, 1.0),
            );
        }
    }
}

/// One of your offers: what, buy or sell, and how much of it has gone through.
fn draw_offer(models: &ItemModels, offer: &crate::economy::MarketOffer, x: f32, y: f32) {
    models.draw_icon(offer.item, x + 4.0, y + 6.0, 40.0);
    text(
        if offer.is_buy { "Buy" } else { "Sell" },
        x + 50.0,
        y + 18.0,
        15.0,
        if offer.is_buy {
            Color::new(0.5, 0.8, 1.0, 1.0)
        } else {
            Color::new(1.0, 0.7, 0.4, 1.0)
        },
    );
    let name: String = offer.item.def().name.chars().take(14).collect();
    text(&name, x + 50.0, y + 34.0, 14.0, INK);
    let pct = offer.quantity_filled as f32 / offer.quantity_total.max(1) as f32;
    // The track shows the whole bar even before anything fills.
    draw_rectangle(x + 4.0, y + 62.0, 164.0, 10.0, SLATE_LIGHT);
    draw_rectangle_lines(x + 4.0, y + 62.0, 164.0, 10.0, 1.0, BRASS_DARK);
    draw_rectangle(
        x + 4.0,
        y + 62.0,
        164.0 * pct,
        10.0,
        if pct >= 1.0 {
            Color::new(0.2, 0.8, 0.3, 1.0)
        } else {
            Color::new(0.9, 0.6, 0.1, 1.0)
        },
    );
    text(
        &format!(
            "{}/{} @ {}gp",
            offer.quantity_filled,
            offer.quantity_total,
            commas(offer.price_each as u64)
        ),
        x + 4.0,
        y + 56.0,
        13.0,
        INK,
    );
    if offer.coins_or_items_ready > 0 {
        text(
            "Ready to collect",
            x + 4.0,
            y + 84.0,
            12.0,
            Color::new(0.4, 1.0, 0.45, 1.0),
        );
    }
}

/// The buy screen: the search box, then either what it finds or the offer being set up.
#[allow(clippy::too_many_arguments)]
fn draw_buy_screen(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    bx: f32,
    by: f32,
    bw: f32,
    h: f32,
) {
    let caret = if (get_time() * 2.0) as i64 % 2 == 0 {
        "_"
    } else {
        " "
    };
    let sr = Rect::new(bx + 10.0, by + 8.0, 360.0, 28.0);
    if ui.market_buy.modify.is_some() {
        // A modified offer keeps its item: no search.
        text(
            "Modify your offer",
            sr.x + 8.0,
            sr.y + 19.0,
            16.0,
            HIGHLIGHT,
        );
        if button(
            "Back",
            Rect::new(bx + bw - 90.0, by + 8.0, 80.0, 28.0),
            false,
            input,
        ) {
            ui.market_buy.close();
            return;
        }
        if let Some(draft) = ui.market_buy.draft {
            draw_setup(ui, v, input, action, draft, bx, by, bw, h, caret);
        }
        return;
    }
    let searching = ui.market_buy.search.is_some();
    frame::button(sr.x, sr.y, sr.w, sr.h, searching, sr.contains(input.mouse));
    let line = match &ui.market_buy.search {
        Some(q) => format!("Search: {q}{caret}"),
        None => "Click to search for an item".to_string(),
    };
    text(&line, sr.x + 8.0, sr.y + 19.0, 15.0, INK);
    if input.left_clicked && sr.contains(input.mouse) && !searching {
        ui.market_buy.search = Some(String::new());
        ui.market_buy.entry = None;
    }
    if button(
        "Back",
        Rect::new(bx + bw - 90.0, by + 8.0, 80.0, 28.0),
        false,
        input,
    ) {
        ui.market_buy.close();
        return;
    }
    if let Some(query) = ui.market_buy.search.clone() {
        draw_results(ui, v.models, input, &query, bx, by + 46.0);
    } else if let Some(draft) = ui.market_buy.draft {
        draw_setup(ui, v, input, action, draft, bx, by, bw, h, caret);
    } else {
        text(
            "Type an item's name, then pick it from the list.",
            bx + 12.0,
            by + 70.0,
            15.0,
            INK,
        );
    }
}

/// Every tradeable item matching the search, three to a row; Enter takes the first.
fn draw_results(ui: &mut UiState, models: &ItemModels, input: &Input, query: &str, x: f32, y: f32) {
    let found = buy_offer::search(query, RESULTS);
    if query.trim().is_empty() {
        text(
            "Type part of an item's name. Enter picks the first match.",
            x + 12.0,
            y + 20.0,
            15.0,
            INK,
        );
        return;
    }
    if found.is_empty() {
        text(
            "Nothing on the Trading Post matches that.",
            x + 12.0,
            y + 20.0,
            15.0,
            INK,
        );
        return;
    }
    for (i, &item) in found.iter().enumerate() {
        let r = Rect::new(
            x + 10.0 + (i % 3) as f32 * 180.0,
            y + (i / 3) as f32 * 40.0,
            172.0,
            36.0,
        );
        let hover = r.contains(input.mouse);
        frame::button(r.x, r.y, r.w, r.h, i == 0, hover);
        models.draw_icon(item, r.x + 3.0, r.y + 3.0, 30.0);
        let name: String = item.def().name.chars().take(21).collect();
        text(&name, r.x + 38.0, r.y + 15.0, 14.0, INK);
        let guide = TradingPost::market_guide_price(item) as u64;
        text(
            &format!("{} gp", commas(guide)),
            r.x + 38.0,
            r.y + 30.0,
            12.0,
            HIGHLIGHT,
        );
        if hover {
            ui.hover_text = format!("Buy {}", item.def().name);
            if input.left_clicked {
                ui.market_buy.choose(item);
            }
        }
    }
}

/// The offer being set up: the item, quantity and price rows, the total and Confirm.
#[allow(clippy::too_many_arguments)]
fn draw_setup(
    ui: &mut UiState,
    v: &HudView,
    input: &Input,
    action: &mut Option<Command>,
    mut d: BuyDraft,
    bx: f32,
    by: f32,
    bw: f32,
    h: f32,
    caret: &str,
) {
    let guide = d.guide();
    let mut coins = v.inventory.count(ItemId::Coins);
    // Modifying: the open offer, which must still be there and unfinished.
    let modify = ui.market_buy.modify;
    let open_offer = modify.and_then(|m| {
        v.market
            .offers
            .get(m.slot)
            .filter(|o| o.item == d.item && o.quantity_filled < o.quantity_total)
    });
    if modify.is_some() && open_offer.is_none() {
        ui.market_buy.close();
        return;
    }
    let is_buy = modify.is_none_or(|m| m.is_buy);
    // What the offer already holds: the coins set aside for a buy, the items for a sell.
    let (held, unfilled) = open_offer.map_or((0, 0), |o| {
        let unfilled = o.quantity_total - o.quantity_filled;
        (unfilled as u64 * o.price_each as u64, unfilled)
    });
    if is_buy {
        coins = coins.saturating_add(held.min(u32::MAX as u64) as u32);
    }
    v.models.draw_icon(d.item, bx + 12.0, by + 46.0, 48.0);
    text(d.item.def().name, bx + 70.0, by + 64.0, 18.0, INK);
    text(
        &format!("Guide price: {} gp each", commas(guide as u64)),
        bx + 70.0,
        by + 86.0,
        14.0,
        HIGHLIGHT,
    );
    let entry = ui.market_buy.entry.clone();
    // Quantity: the number (click to type one), then the step buttons.
    let qy = by + 106.0;
    let typed = |field| match &entry {
        Some((f, t)) if *f == field => Some(format!("{t}{caret}")),
        _ => None,
    };
    let qty_text = typed(MarketField::Quantity).unwrap_or_else(|| commas(d.quantity as u64));
    if number_row(
        "Quantity:",
        &qty_text,
        bx + 12.0,
        qy,
        entry.as_ref().is_some_and(|e| e.0 == MarketField::Quantity),
        input,
    ) {
        ui.market_buy.entry = Some((MarketField::Quantity, String::new()));
    }
    let steps: [(&str, i64); 5] = [
        ("-1", -1),
        ("+1", 1),
        ("+10", 10),
        ("+100", 100),
        ("+1k", 1000),
    ];
    let mut x = bx + 232.0;
    for (label, n) in steps {
        if button(label, Rect::new(x, qy, 44.0, 28.0), false, input) {
            d.add_quantity(n);
        }
        x += 48.0;
    }
    if button("All", Rect::new(x, qy, 44.0, 28.0), false, input) {
        if is_buy {
            // As many as the coins in the pack (and set aside) pay for.
            d.all_affordable(coins);
        } else {
            // Everything in the offer and the pack.
            d.quantity = unfilled + v.inventory.count(d.item);
        }
    }
    // Price: the number, then -5%, Guide and +5%.
    let py = by + 144.0;
    let price_text =
        typed(MarketField::Price).unwrap_or_else(|| format!("{} gp", commas(d.price as u64)));
    if number_row(
        "Price each:",
        &price_text,
        bx + 12.0,
        py,
        entry.as_ref().is_some_and(|e| e.0 == MarketField::Price),
        input,
    ) {
        ui.market_buy.entry = Some((MarketField::Price, String::new()));
    }
    if button("-5%", Rect::new(bx + 232.0, py, 60.0, 28.0), false, input) {
        d.step_price(false);
    }
    if button(
        "Guide",
        Rect::new(bx + 296.0, py, 60.0, 28.0),
        d.price == guide,
        input,
    ) {
        d.price = guide;
    }
    if button("+5%", Rect::new(bx + 360.0, py, 60.0, 28.0), false, input) {
        d.step_price(true);
    }
    // The cost, and how the price stands against the guide.
    let (short, total_line) = if is_buy {
        let note = if modify.is_some() {
            "with the offer's"
        } else {
            "you have"
        };
        (
            d.total() > coins as u64,
            format!(
                "Total: {} gp   ({note} {} coins)",
                commas(d.total()),
                commas(coins as u64)
            ),
        )
    } else {
        let have = unfilled + v.inventory.count(d.item);
        (
            d.quantity > have,
            format!(
                "Total: {} gp   (you have {} to sell)",
                commas(d.total()),
                commas(have as u64)
            ),
        )
    };
    text(
        &total_line,
        bx + 12.0,
        by + 202.0,
        16.0,
        if short {
            Color::new(1.0, 0.45, 0.4, 1.0)
        } else {
            INK
        },
    );
    let pace = match (is_buy, fill_odds(is_buy, d.price, guide)) {
        (true, Some(2)) => {
            "Above the guide price: sells to you fast, and you get the difference back."
        }
        (false, Some(2)) => "Under the guide price: buyers take it fast.",
        (_, Some(5)) => "At the guide price: fills at the usual pace.",
        (true, Some(_)) => "A little under the guide price: fills slowly.",
        (false, Some(_)) => "A little over the guide price: fills slowly.",
        (true, None) => "Too far under the guide price: nobody will sell at that.",
        (false, None) => "Too far over the guide price: nobody will buy at that.",
    };
    text(pace, bx + 12.0, by + 224.0, 14.0, HIGHLIGHT);
    if ui.market_buy.draft.is_some_and(|old| old.item == d.item) {
        ui.market_buy.draft = Some(d);
    }
    let cr = Rect::new(bx + bw / 2.0 - 70.0, by + h - 40.0, 140.0, 30.0);
    if button("Confirm", cr, false, input) {
        *action = Some(match modify {
            Some(m) => Command::MarketModifySlot(m.slot, d.quantity, d.price),
            None => {
                ui.market_buy.last = Some(d);
                Command::MarketPlaceBuy(d.item, d.quantity, d.price)
            }
        });
        // Back to the offer slots, as in OSRS once an offer is placed.
        ui.market_buy.close();
    }
}

/// "Label: [number]" with the number in a box; true when the box is clicked (to type one).
fn number_row(label: &str, value: &str, x: f32, y: f32, typing: bool, input: &Input) -> bool {
    text(label, x, y + 19.0, 15.0, INK);
    let r = Rect::new(x + 90.0, y, 120.0, 28.0);
    let hover = r.contains(input.mouse);
    frame::button(r.x, r.y, r.w, r.h, typing, hover);
    text(value, r.x + 8.0, r.y + 19.0, 15.0, INK);
    input.left_clicked && hover && !typing
}
