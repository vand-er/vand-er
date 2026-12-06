//! Crystalspire, the town whose counterpart is Prifddinas.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

pub(super) fn build(b: &mut Builder) {
    let (x0, y0, x1, y1) = (36, 508, 110, 568);
    // Elven gardens inside the walls.
    for y in y0..=y1 {
        for x in x0..=x1 {
            b.ground(p(x, y), Terrain::Grass);
        }
    }
    // The river runs through the city as a straight canal between paved quays.
    b.fill(p(72, y0 + 1), p(74, y1 - 1), Terrain::StoneFloor);
    b.fill(p(79, y0 + 1), p(83, y1 - 1), Terrain::StoneFloor);
    b.fill(p(75, y0 + 1), p(78, y1 - 1), Terrain::Water);

    // Streets: the grand avenue, two cross streets, two north-south streets.
    b.street(&[p(x0, 538), p(x1, 538)], 5);
    b.street(&[p(x0 + 1, 522), p(x1 - 1, 522)], 3);
    b.street(&[p(x0 + 1, 554), p(x1 - 1, 554)], 3);
    b.street(&[p(54, y0), p(54, y1)], 3);
    b.street(&[p(97, y0 + 1), p(97, y1)], 3);
    // Quays connect along the inside of the north and south walls.
    b.street(&[p(56, 509), p(71, 509)], 1);

    b.town_wall(
        p(x0, y0),
        p(x1, y1),
        &[p(x0, 538), p(x1, 538), p(54, y0), p(54, y1), p(97, y1)],
    );
    // Gate towers.
    for g in [p(x0, 538), p(x1, 538)] {
        for dy in [-4, 4] {
            b.block(p(g.x, g.y + dy), Terrain::CastleWall);
        }
    }

    // Roads out of the gates: east to the Arandar pass, north to the fishing pier,
    // south-west to the poison waste, south-east to Leafhaven.
    b.road(&[p(x1 + 1, 538), p(122, 550), p(126, 573)], 3);
    b.road(&[p(54, y0 - 1), p(54, 484)], 3);
    b.road(&[p(54, y1 + 1), p(52, 620), p(48, 680), p(44, 738)], 3);
    b.road(&[p(97, y1 + 1), p(92, 598), p(100, 622), p(104, 630)], 3);
    // The fishing pier on the north shore.
    for y in 470..=484 {
        for x in 52..=56 {
            match b.get(p(x, y)) {
                Some(Terrain::Water) => b.set(p(x, y), Terrain::Bridge),
                Some(t) if crate::worldgen::is_soft(t) => b.set(p(x, y), Terrain::DirtPath),
                _ => {}
            }
        }
    }
    for s in [p(52, 472), p(56, 472), p(52, 475), p(56, 475)] {
        b.object(s, O::FishingSpotNet);
    }
    // Fishing off the quays.
    for s in [p(74, 512), p(74, 515), p(79, 562), p(79, 565)] {
        b.object(s, O::FishingSpotNet);
    }

    // --- West quarter
    // North-west: the first bank.
    b.bank(p(38, 510), p(51, 520));
    // Rune shop (a mage's hall) and the herbalist.
    b.hall(p(38, 524), p(45, 533), &[p(41, 524)]);
    b.shop(
        "Spirewright Runes",
        p(42, 530),
        &[
            (ItemId::AirRune, 2000),
            (ItemId::MindRune, 2000),
            (ItemId::WaterRune, 1000),
            (ItemId::EarthRune, 1000),
            (ItemId::FireRune, 1000),
            (ItemId::DeathRune, 150),
            (ItemId::BloodRune, 80),
        ],
    );
    b.item_spawn(p(39, 532), ItemId::MindRune, 5, 100);
    b.house(p(47, 524), p(52, 533), p(49, 524));
    b.shop(
        "Glade Herbalist",
        p(49, 530),
        &[
            (ItemId::GrimySagewort, 20),
            (ItemId::CleanSagewort, 10),
            (ItemId::SagewortSeed, 30),
            (ItemId::VialOfWater, 50),
            (ItemId::MarshBeetle, 30),
            (ItemId::AttackPotion, 5),
            (ItemId::Antipoison, 10),
        ],
    );
    // South-west: the armoury and the smithy.
    b.hall(p(38, 541), p(46, 551), &[p(42, 541)]);
    b.shop(
        "Crystalspire Armoury",
        p(42, 547),
        &[
            (ItemId::BronzeFullHelm, 5),
            (ItemId::BronzePlatebody, 5),
            (ItemId::BronzePlatelegs, 5),
            (ItemId::IronFullHelm, 4),
            (ItemId::IronPlatebody, 3),
            (ItemId::IronPlatelegs, 3),
            (ItemId::IronKiteshield, 3),
            (ItemId::WoodenShield, 5),
            (ItemId::IronScimitar, 3),
            (ItemId::SteelScimitar, 2),
        ],
    );
    b.hall(p(47, 541), p(52, 550), &[p(49, 541)]);
    b.object(p(48, 548), O::Furnace);
    b.object(p(51, 546), O::Anvil);
    b.item_spawn(p(51, 548), ItemId::Hammer, 1, 200);
    b.house(p(38, 556), p(44, 566), p(41, 556));
    b.house(p(46, 556), p(52, 566), p(49, 556));
    b.object(p(39, 565), O::CookingRange);
    b.npc(crate::combat::NpcKind::Woman, p(42, 561));

    // North of the spire: the Hall of Song, a library of the elders.
    b.hall(p(57, 510), p(70, 520), &[p(63, 520)]);
    b.item_spawn(p(59, 512), ItemId::AirRune, 8, 100);
    b.item_spawn(p(68, 512), ItemId::ResearchNotes, 1, 300);
    b.npc(crate::combat::NpcKind::Man, p(64, 515));
    // The grand plaza with the crystal spire in its middle.
    b.plaza(p(56, 524), p(71, 552));
    for t in [p(57, 525), p(70, 525), p(57, 551), p(70, 551)] {
        b.object(t, O::OakTree);
    }
    b.tower(p(64, 538), 6, p(58, 538));
    b.tower(p(64, 538), 3, p(61, 538));
    // South: provisions and the general store.
    b.house(p(57, 556), p(63, 566), p(60, 556));
    b.shop(
        "Silverleaf Provisions",
        p(60, 561),
        &[
            (ItemId::CookedMeat, 20),
            (ItemId::Shrimps, 20),
            (ItemId::Baguette, 10),
            (ItemId::Kebab, 10),
            (ItemId::Beer, 10),
            (ItemId::Egg, 10),
            (ItemId::PotOfFlour, 10),
            (ItemId::BucketOfMilk, 10),
        ],
    );
    b.house(p(65, 556), p(71, 566), p(68, 556));
    b.shop(
        "Crystalspire General Store",
        p(68, 561),
        &[
            (ItemId::Knife, 5),
            (ItemId::Hammer, 5),
            (ItemId::Tinderbox, 5),
            (ItemId::Spade, 3),
            (ItemId::BronzeAxe, 5),
            (ItemId::BronzePickaxe, 5),
            (ItemId::SmallFishingNet, 5),
            (ItemId::Needle, 5),
            (ItemId::Thread, 20),
            (ItemId::VialOfWater, 20),
            (ItemId::BoxTrap, 5),
        ],
    );

    // --- East quarter
    b.bank(p(84, 510), p(95, 520));
    b.house(p(84, 524), p(94, 534), p(89, 524));
    b.shop(
        "Starbough Fletchery",
        p(89, 530),
        &[
            (ItemId::Shortbow, 5),
            (ItemId::BronzeArrow, 1000),
            (ItemId::Feather, 500),
            (ItemId::Logs, 50),
        ],
    );
    // The market square with a fountain and stalls.
    b.plaza(p(84, 541), p(109, 552));
    b.fountain(p(90, 545), 2, 2);
    b.object(p(86, 543), O::SilkStall);
    b.object(p(86, 550), O::MarketStall(crate::stalls::Wares::Fruit));
    b.object(p(103, 543), O::MarketStall(crate::stalls::Wares::Pottery));
    b.object(p(103, 550), O::SilkStall);
    b.npc(crate::combat::NpcKind::Man, p(88, 548));
    b.npc(crate::combat::NpcKind::Woman, p(101, 546));
    b.house(p(84, 556), p(94, 566), p(89, 556));
    b.npc(crate::combat::NpcKind::Man, p(88, 561));
    // The guard barracks and the temple.
    b.hall(p(99, 510), p(109, 520), &[p(104, 520)]);
    b.item_spawn(p(101, 512), ItemId::BronzeArrow, 15, 100);
    elf(b, p(103, 514));
    elf(b, p(106, 516));
    b.hall(p(99, 524), p(109, 534), &[p(104, 524)]);
    b.object(p(104, 530), O::Altar);
    b.house(p(99, 556), p(109, 566), p(104, 556));
    b.object(p(107, 564), O::CookingRange);
    b.item_spawn(p(101, 564), ItemId::Knife, 1, 150);

    // Elven guards on the gates, the avenue and the quays.
    for g in [
        p(38, 536),
        p(38, 540),
        p(108, 536),
        p(108, 540),
        p(52, 510),
        p(56, 566),
        p(95, 566),
        p(81, 538),
        p(73, 530),
        p(80, 548),
        p(66, 530),
    ] {
        elf(b, g);
    }

    b.label("Crystalspire", p(64, 530), LabelKind::City);
    b.label("Crystal Caverns", p(64, 541), LabelKind::Dungeon);
    // A small mine on stony ground in the foothills north-east of the city.
    b.blob(p(126, 500), 8, 6, Terrain::CaveFloor, true);
    b.mine(
        p(126, 500),
        &[
            (O::IronRock, 5),
            (O::CoalRock, 4),
            (O::CopperRock, 3),
            (O::TinRock, 3),
        ],
    );
}
