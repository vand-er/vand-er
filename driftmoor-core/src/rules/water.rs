//! Wells and fountains: using an empty container on one fills it, one container a tick, in
//! the slot it sat in, until none are left.
//!
//! - A well fills buckets only: https://oldschool.runescape.wiki/w/Well
//! - A fountain fills buckets and vials: https://oldschool.runescape.wiki/w/Fountain
//! - A vial fills at any water source but a well, in 1 tick:
//!   https://oldschool.runescape.wiki/w/Vial_of_water

use crate::items::Inventory;
use crate::types::ItemId;
use crate::world::ObjectKind;

/// The kinds of water source a container can be filled at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Well,
    Fountain,
}

/// Ticks to fill one container.
pub const FILL_TICKS: u8 = 1;

/// One container: empty, full, and whether a well fills it.
struct Fill {
    empty: ItemId,
    full: ItemId,
    at_well: bool,
}

const FILLS: &[Fill] = &[
    Fill {
        empty: ItemId::Bucket,
        full: ItemId::BucketOfWater,
        at_well: true,
    },
    Fill {
        empty: ItemId::Vial,
        full: ItemId::VialOfWater,
        at_well: false,
    },
];

/// The water source an object is, if any.
pub fn source(kind: ObjectKind) -> Option<Source> {
    match kind {
        ObjectKind::Well => Some(Source::Well),
        ObjectKind::Fountain(_) => Some(Source::Fountain),
        _ => None,
    }
}

/// What `empty` becomes when filled at `at`, or `None` if it can't be filled there.
pub fn filled(at: Source, empty: ItemId) -> Option<ItemId> {
    FILLS
        .iter()
        .find(|f| f.empty == empty && (at == Source::Fountain || f.at_well))
        .map(|f| f.full)
}

/// Whether `item` is a container some water source fills (a well or a fountain).
pub fn is_container(item: ItemId) -> bool {
    FILLS.iter().any(|f| f.empty == item)
}

/// Fills the first container in the pack that `at` can fill (only `only` when given), in
/// its own slot. Returns what was filled and what it became.
pub fn fill_one(at: Source, inv: &mut Inventory, only: Option<ItemId>) -> Option<(ItemId, ItemId)> {
    for stack in inv.slots.iter_mut().flatten() {
        // Containers never stack; a pile (or a note) isn't one container to fill.
        if stack.noted || stack.amount != 1 || only.is_some_and(|o| o != stack.id) {
            continue;
        }
        if let Some(full) = filled(at, stack.id) {
            let empty = stack.id;
            stack.id = full;
            return Some((empty, full));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Basin;

    #[test]
    fn wells_fill_buckets_but_not_vials() {
        assert_eq!(
            filled(Source::Well, ItemId::Bucket),
            Some(ItemId::BucketOfWater)
        );
        assert_eq!(filled(Source::Well, ItemId::Vial), None);
    }

    #[test]
    fn fountains_fill_both() {
        assert_eq!(
            filled(Source::Fountain, ItemId::Bucket),
            Some(ItemId::BucketOfWater)
        );
        assert_eq!(
            filled(Source::Fountain, ItemId::Vial),
            Some(ItemId::VialOfWater)
        );
        assert_eq!(filled(Source::Fountain, ItemId::Logs), None);
    }

    #[test]
    fn sources_are_wells_and_fountain_tiles() {
        let b = Basin {
            w: 2,
            h: 2,
            dx: 1,
            dy: 0,
        };
        assert_eq!(source(ObjectKind::Fountain(b)), Some(Source::Fountain));
        assert_eq!(source(ObjectKind::Well), Some(Source::Well));
        assert_eq!(source(ObjectKind::Anvil), None);
    }

    #[test]
    fn fill_one_fills_in_place_and_respects_the_choice() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Logs, 1);
        inv.add(ItemId::Vial, 1);
        inv.add(ItemId::Bucket, 1);
        let slot_of =
            |inv: &Inventory, id| inv.slots.iter().position(|s| s.is_some_and(|s| s.id == id));
        let vial_slot = slot_of(&inv, ItemId::Vial);
        assert_eq!(
            fill_one(Source::Fountain, &mut inv, Some(ItemId::Bucket)),
            Some((ItemId::Bucket, ItemId::BucketOfWater))
        );
        assert_eq!(
            fill_one(Source::Fountain, &mut inv, None),
            Some((ItemId::Vial, ItemId::VialOfWater))
        );
        assert_eq!(
            slot_of(&inv, ItemId::VialOfWater),
            vial_slot,
            "filled where it lay"
        );
        assert_eq!(fill_one(Source::Fountain, &mut inv, None), None);
    }

    #[test]
    fn a_well_leaves_vials_alone() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Vial, 1);
        assert_eq!(fill_one(Source::Well, &mut inv, None), None);
        assert!(inv.contains(ItemId::Vial));
    }
}
