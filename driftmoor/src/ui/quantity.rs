//! How many items a bank, shop or trade click moves: the quantity buttons along a window's
//! foot, and the right-click menus that list every amount.

use super::*;

/// The bank's left-click amounts (All is `u32::MAX`).
pub(super) const BANK: [(&str, u32); 4] = [("1", 1), ("5", 5), ("10", 10), ("All", u32::MAX)];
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

/// Opens a right-click menu of `options` at the mouse.
pub(super) fn open_menu(ui: &mut UiState, input: &Input, options: Vec<MenuOption>) {
    ui.world_menu_at = None;
    ui.context_menu = Some(RightClickMenu {
        x: input.mx.min(FRAME_W - menu_width(&options) - 2.0),
        y: input.my.min(FRAME_H - 24.0 - 22.0 * options.len() as f32),
        options,
    });
}
