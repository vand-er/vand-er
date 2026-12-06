use crate::anchors::anchor;
use crate::items::Inventory;
use crate::types::{ItemId, TilePos};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// Where players stand once the Keep Door lets them into the throne room.
pub fn throne_room() -> TilePos {
    anchor("Keep throne room")
}

/// Where the Keep Door lets players out of the throne room (beside the door).
pub fn exit() -> TilePos {
    anchor("Keep exit")
}

/// The walled throne room's corners (inclusive), looked up once: rendering asks per tile.
static THRONE_ROOM: LazyLock<(TilePos, TilePos)> = LazyLock::new(|| {
    (
        anchor("Keep throne room north-west corner"),
        anchor("Keep throne room south-east corner"),
    )
});

/// Inside the walled throne room.
pub fn in_throne_room(pos: TilePos) -> bool {
    let (a, b) = *THRONE_ROOM;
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
            throne_room(),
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
