use crate::items::Inventory;
use crate::legacy::legacy;
use crate::types::{ItemId, TilePos};
use serde::{Deserialize, Serialize};

pub const KEEP_THRONE_ROOM: TilePos = legacy(116, 16);
/// Where the Keep Door lets players out of the throne room (beside the door).
pub const KEEP_EXIT: TilePos = legacy(111, 16);

/// Inside the walled throne room.
pub fn in_throne_room(pos: TilePos) -> bool {
    let (a, b) = (legacy(114, 12), legacy(122, 20));
    (a.x..=b.x).contains(&pos.x) && (a.y..=b.y).contains(&pos.y)
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KeepState {
    pub keep_kc: u32,
}

impl KeepState {
    pub fn add_keep_kc(&mut self) -> String {
        self.keep_kc += 1;
        format!("Keep killcount: {}/10", self.keep_kc.min(10))
    }

    pub fn try_enter_grukk_room(&mut self) -> Result<(TilePos, String), &'static str> {
        if self.keep_kc < 10 {
            return Err(
                "You need 10 Keep killcount (slay Goblins or Raiders) to open the Warlord's Keep door!",
            );
        }
        self.keep_kc -= 10;
        Ok((
            KEEP_THRONE_ROOM,
            "You spend 10 Keep killcount and enter Warlord Grukk's Stronghold!".to_string(),
        ))
    }

    pub fn exchange_clash_tickets(inv: &mut Inventory) -> Result<String, &'static str> {
        if !inv.remove_amount(ItemId::ClashTicket, 5) {
            return Err("Pell: You need 5 Banner Clash tickets for Decorative Armour!");
        }
        inv.add_or_overflow(ItemId::DecorativePlatebody, 1);
        Ok("Pell: Here is your Red & Gold Decorative Platebody!".to_string())
    }
}
