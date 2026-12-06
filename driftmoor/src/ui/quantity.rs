//! How many items a bank, shop or trade click moves: the quantity buttons along a window's
//! foot, and the right-click menus that list every amount.

use super::*;
use crate::sim::command::BankX;

/// The bank's left-click amounts (All is `u32::MAX`).
pub(super) const BANK: [(&str, u32); 4] = [("1", 1), ("5", 5), ("10", 10), ("All", u32::MAX)];
/// The bank's quantity buttons, in the order they are drawn.
pub(super) const BANK_ROW: [(&str, u32); 5] = [
    ("1", 1),
    ("5", 5),
    ("10", 10),
    ("X", BANK_LAST_X),
    ("All", u32::MAX),
];
/// The shop's left-click amounts.
pub(super) const SHOP: [(&str, u32); 4] = [("1", 1), ("5", 5), ("10", 10), ("50", 50)];

/// The trade window's amounts.
pub(super) const TRADE: [(&str, u32); 6] = [
    ("1", 1),
    ("5", 5),
    ("10", 10),
    ("100", 100),
    ("1000", 1000),
    ("All", u32::MAX),
];

/// A row of quantity buttons at (x, y); clicking one makes it the left-click amount.
/// Returns the row's width.
pub(super) fn row(
    x: f32,
    y: f32,
    choices: &[(&str, u32)],
    current: &mut u32,
    input: &Input,
) -> f32 {
    let (w, h, gap) = (40.0, 26.0, 4.0);
    text("Quantity:", x, y + 18.0, 15.0, INK);
    let x = x + 68.0;
    for (i, &(label, n)) in choices.iter().enumerate() {
        let bx = x + i as f32 * (w + gap);
        let hover = Rect::new(bx, y, w, h).contains(input.mouse);
        frame::button(bx, y, w, h, *current == n, hover);
        centered(label, bx + w / 2.0, y + 18.0, 15.0, INK);
        if hover && input.left_clicked {
            *current = n;
        }
    }
    68.0 + choices.len() as f32 * (w + gap)
}

/// "Verb-1", "Verb-5"... for each amount, plus "Verb-All-but-1" when `all_but_one` holds
/// the item count (and it is more than one).
pub(super) fn options(
    verb: &str,
    name: &str,
    choices: &[(&str, u32)],
    all_but_one: Option<u32>,
    make: impl Fn(u32) -> Command,
) -> Vec<MenuOption> {
    let option = |label: String, n: u32| MenuOption {
        label,
        target_name: name.to_string(),
        target_color: Color::new(1.0, 0.56, 0.25, 1.0),
        target_level: None,
        action: make(n),
    };
    let mut out: Vec<_> = choices
        .iter()
        .map(|&(label, n)| option(format!("{verb}-{label} "), n))
        .collect();
    if let Some(count) = all_but_one.filter(|&c| c > 1) {
        out.push(option(format!("{verb}-All-but-1 "), count - 1));
    }
    out
}

/// The bank's amounts: Verb-1, -5, -10, then the last typed amount (once there is one),
/// Verb-X to type a new one, Verb-All and Verb-All-but-1.
/// https://oldschool.runescape.wiki/w/Bank#Withdrawals
pub(super) fn bank_options(
    verb: &str,
    name: &str,
    last_x: u32,
    all_but_one: Option<u32>,
    make: impl Fn(u32) -> Command,
    ask: BankX,
) -> Vec<MenuOption> {
    let option = |label: String, action: Command| MenuOption {
        label,
        target_name: name.to_string(),
        target_color: Color::new(1.0, 0.56, 0.25, 1.0),
        target_level: None,
        action,
    };
    let mut out = options(verb, name, &BANK[..3], None, &make);
    if last_x > 0 {
        out.push(option(format!("{verb}-{last_x} "), make(last_x)));
    }
    out.push(option(format!("{verb}-X "), Command::BankAskX(ask)));
    out.extend(options(verb, name, &BANK[3..], all_but_one, &make));
    out
}

/// Opens a right-click menu of `options` at the mouse.
pub(super) fn open_menu(ui: &mut UiState, input: &Input, options: Vec<MenuOption>) {
    ui.world_menu_at = None;
    let screen = frame::layout().screen;
    ui.context_menu = Some(RightClickMenu {
        x: input.mx.min(screen.w - menu_width(&options) - 2.0),
        y: input.my.min(screen.h - 24.0 - 22.0 * options.len() as f32),
        options,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(last_x: u32) -> Vec<String> {
        bank_options(
            "Withdraw",
            "Coins",
            last_x,
            Some(50),
            |n| Command::WithdrawBankIndex(0, n),
            BankX::Withdraw(0),
        )
        .into_iter()
        .map(|o| o.label.trim().to_string())
        .collect()
    }

    #[test]
    fn bank_menus_offer_x_and_then_the_last_x() {
        assert_eq!(
            labels(0),
            [
                "Withdraw-1",
                "Withdraw-5",
                "Withdraw-10",
                "Withdraw-X",
                "Withdraw-All",
                "Withdraw-All-but-1"
            ]
        );
        let with_last = labels(2500);
        assert_eq!(with_last[3], "Withdraw-2500");
        assert_eq!(with_last[4], "Withdraw-X");
    }
}
