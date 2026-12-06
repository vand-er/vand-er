//! Leafhaven, the town whose counterpart is Lletya.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    // The road from the pass ends at the hidden town's north gate.
    b.road(&[p(104, 630), p(102, 642), p(102, 650)], 3);
    // The green with the great tree, ringed by a path.
    b.ellipse_ground(p(111, 656), 9, 7, Terrain::Grass);
    b.road(
        &[
            p(102, 649),
            p(121, 649),
            p(121, 665),
            p(102, 665),
            p(102, 649),
        ],
        2,
    );
    b.object(p(111, 656), O::OakTree);
    // West road over the river to the swamp road.
    b.road(&[p(101, 657), p(80, 662), p(60, 668), p(48, 676)], 3);
    // South trail into Isafdar.
    b.road(
        &[
            p(112, 665),
            p(112, 678),
            p(118, 700),
            p(108, 730),
            p(114, 768),
        ],
        2,
    );
    b.road(&[p(108, 730), p(86, 742)], 2);

    // The bank.
    b.bank(p(105, 639), p(117, 647));
    // Treehouses: general store, bowyer, larder and homes.
    treehouse(b, p(123, 643), p(130, 652), p(123, 648), p(131, 647));
    b.shop(
        "Leafhaven Stores",
        p(126, 646),
        &[
            (ItemId::Knife, 5),
            (ItemId::Hammer, 3),
            (ItemId::Tinderbox, 5),
            (ItemId::Spade, 2),
            (ItemId::BronzeAxe, 5),
            (ItemId::BronzePickaxe, 3),
            (ItemId::SmallFishingNet, 3),
            (ItemId::VialOfWater, 20),
        ],
    );
    treehouse(b, p(123, 657), p(130, 666), p(123, 661), p(131, 662));
    b.shop(
        "Greenstring Bowyer",
        p(126, 659),
        &[
            (ItemId::Shortbow, 8),
            (ItemId::BronzeArrow, 1500),
            (ItemId::Feather, 300),
            (ItemId::Logs, 30),
        ],
    );
    treehouse(b, p(113, 668), p(120, 676), p(116, 668), p(118, 677));
    b.shop(
        "Leafhaven Larder",
        p(116, 672),
        &[
            (ItemId::CookedMeat, 15),
            (ItemId::Shrimps, 15),
            (ItemId::Baguette, 8),
            (ItemId::Beer, 8),
        ],
    );
    b.object(p(119, 675), O::CookingRange);
    b.item_spawn(p(114, 675), ItemId::Knife, 1, 150);
    treehouse(b, p(102, 668), p(109, 676), p(105, 668), p(107, 677));
    b.npc(crate::combat::NpcKind::Woman, p(104, 671));
    treehouse(b, p(91, 647), p(98, 655), p(98, 651), p(90, 651));
    b.npc(crate::combat::NpcKind::Man, p(96, 649));
    treehouse(b, p(91, 659), p(98, 667), p(98, 663), p(90, 663));
    // A herb garden.
    b.fenced(p(90, 669), p(99, 677), p(99, 673), Some(Terrain::Grass));
    for h in [p(92, 671), p(92, 675), p(96, 671)] {
        b.object(h, O::FarmingHerbPatch);
    }
    for g in [
        p(101, 636),
        p(105, 636),
        p(107, 662),
        p(120, 656),
        p(112, 679),
    ] {
        elf(b, g);
    }
    // The hiding trees all around the town.
    let kinds = [O::OakTree, O::Tree, O::Tree];
    b.forest(p(84, 624), p(136, 637), 60, None, &kinds);
    b.forest(p(84, 678), p(136, 686), 60, None, &kinds);
    b.forest(p(82, 638), p(89, 678), 60, None, &kinds);
    b.forest(p(132, 638), p(136, 678), 60, None, &kinds);
    b.label("Leafhaven", p(111, 652), LabelKind::Town);
}

/// A timber house leaning against a living oak (`trunk` stands just outside a wall).
fn treehouse(b: &mut Builder, a: TilePos, c: TilePos, door: TilePos, trunk: TilePos) {
    b.house(a, c, door);
    b.object(trunk, O::OakTree);
}
