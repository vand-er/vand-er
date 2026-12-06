//! Colours for things in the world. The simulation names things (an item, a creature);
//! this file says what colour they are drawn in. See docs/adr/0001.

use crate::combat::NpcKind;
use crate::types::{ItemId, Rgb};
use driftmoor_core::appearance as look;
use driftmoor_core::worldgen::style::Style;
use macroquad::color::colors;
use macroquad::prelude::Color;

/// The colour an item is drawn in: its inventory icon, ground model and held model.
pub fn item_color(id: ItemId) -> Color {
    let (r, g, b, a) = match id {
        ItemId::Wool => (240, 240, 235, 255),
        ItemId::Stake => (150, 105, 60, 255),
        ItemId::LoveLetter => (240, 220, 200, 255),
        ItemId::ReplyLetter => (230, 200, 220, 255),
        ItemId::StrangeTalisman => (180, 190, 200, 255),
        ItemId::ResearchNotes => (220, 210, 170, 255),
        ItemId::Antipoison => (170, 220, 120, 255),
        ItemId::GenieLamp => (245, 205, 55, 255),
        ItemId::Baguette => (215, 165, 95, 255),
        ItemId::Kebab => (165, 115, 65, 255),
        ItemId::Beer => (225, 165, 45, 255),
        ItemId::VenomfangDagger => (175, 35, 35, 255),
        ItemId::VoidlashWhip => (115, 28, 38, 255),
        ItemId::DeathRune => (235, 235, 240, 255),
        ItemId::BloodRune => (195, 25, 35, 255),
        ItemId::Knife => (175, 180, 185, 255),
        ItemId::Needle => (210, 215, 220, 255),
        ItemId::LeatherBody => (125, 82, 48, 255),
        ItemId::GrimySagewort => (65, 95, 45, 255),
        ItemId::CleanSagewort => (55, 155, 55, 255),
        ItemId::VialOfWater => (140, 200, 245, 255),
        ItemId::AttackPotion => (85, 215, 215, 255),
        ItemId::RawEssence => (215, 215, 225, 255),
        ItemId::BoxTrap => (140, 100, 60, 255),
        ItemId::Sparkhopper => (165, 145, 130, 255),
        ItemId::Hammer => (135, 135, 140, 255),
        ItemId::Plank => (185, 140, 85, 255),
        ItemId::Nails => (150, 150, 158, 255),
        ItemId::GlimmerStaff => (120, 200, 210, 255),
        ItemId::SagewortSeed => (95, 135, 65, 255),
        ItemId::ClashTicket => (220, 175, 45, 255),
        ItemId::DecorativePlatebody => (185, 35, 35, 255),
        ItemId::WarlordChestplate => (135, 115, 85, 255),
        ItemId::WarlordTassets => (135, 115, 85, 255),
        ItemId::WarlordGreatsword => (215, 205, 175, 255),
        ItemId::EmberCape => (245, 95, 25, 255),
        ItemId::LeatherGloves => (118, 76, 42, 255),
        ItemId::LeatherBoots => (104, 66, 36, 255),
        ItemId::AmberAmulet => (205, 120, 30, 255),
        ItemId::Leather => (150, 100, 58, 255),
        ItemId::Thread => (225, 222, 210, 255),
        ItemId::TrackingGem => (150, 60, 175, 255),
        ItemId::MorvanesGreataxe => (95, 115, 85, 255),
        ItemId::MorvanesPlatebody => (95, 115, 85, 255),
        ItemId::UlrichsFlail => (155, 145, 115, 255),
        ItemId::KessasWarspear => (120, 125, 110, 255),
        ItemId::AntiDragonShield => (215, 110, 35, 255),
        ItemId::StarmetalPlatebodyG => (235, 195, 55, 255),
        ItemId::StarmetalPlatelegsG => (235, 195, 55, 255),
        ItemId::StarmetalFullHelmG => (235, 195, 55, 255),
        ItemId::Spade => (145, 125, 105, 255),
        ItemId::ClueScroll => (235, 215, 165, 255),
        ItemId::RewardCasket => (185, 130, 45, 255),
        ItemId::DragonBones => (255, 245, 235, 255),
        ItemId::Coins => (245, 200, 30, 255),
        ItemId::BronzeSword => (165, 110, 65, 255),
        ItemId::IronScimitar => (140, 140, 145, 255),
        ItemId::SteelScimitar => (185, 190, 200, 255),
        ItemId::CobaltScimitar => (85, 105, 175, 255),
        ItemId::OrichalcumScimitar => (70, 130, 85, 255),
        ItemId::StarmetalScimitar => (70, 185, 205, 255),
        ItemId::WoodenShield => (145, 95, 50, 255),
        ItemId::IronKiteshield => (135, 135, 140, 255),
        ItemId::StarmetalKiteshield => (70, 185, 205, 255),
        ItemId::BronzePlatebody => (165, 110, 65, 255),
        ItemId::IronPlatebody => (135, 135, 140, 255),
        ItemId::StarmetalPlatebody => (70, 185, 205, 255),
        ItemId::BronzePlatelegs => (165, 110, 65, 255),
        ItemId::IronPlatelegs => (135, 135, 140, 255),
        ItemId::StarmetalPlatelegs => (70, 185, 205, 255),
        ItemId::BronzeFullHelm => (165, 110, 65, 255),
        ItemId::IronFullHelm => (135, 135, 140, 255),
        ItemId::StarmetalFullHelm => (70, 185, 205, 255),
        ItemId::BronzeAxe => (165, 110, 65, 255),
        ItemId::StarmetalAxe => (70, 185, 205, 255),
        ItemId::BronzePickaxe => (165, 110, 65, 255),
        ItemId::StarmetalPickaxe => (70, 185, 205, 255),
        ItemId::SmallFishingNet => (180, 165, 125, 255),
        ItemId::Tinderbox => (130, 90, 55, 255),
        ItemId::Logs => (125, 82, 42, 255),
        ItemId::OakLogs => (148, 102, 54, 255),
        ItemId::WillowLogs => (105, 92, 55, 255),
        ItemId::CopperOre => (195, 115, 65, 255),
        ItemId::TinOre => (180, 185, 190, 255),
        ItemId::IronOre => (95, 65, 58, 255),
        ItemId::Coal => (45, 45, 50, 255),
        ItemId::RawShrimps => (165, 155, 165, 255),
        ItemId::Shrimps => (235, 125, 95, 255),
        ItemId::BurntShrimps => (35, 35, 35, 255),
        ItemId::RawBeef => (195, 65, 65, 255),
        ItemId::CookedMeat => (135, 75, 45, 255),
        ItemId::BurntMeat => (35, 30, 28, 255),
        ItemId::Bones => (235, 230, 215, 255),
        ItemId::BigBones => (245, 240, 225, 255),
        ItemId::Cowhide => (155, 125, 95, 255),
        ItemId::Feather => (245, 245, 250, 255),
        ItemId::GoblinMail => (120, 95, 65, 255),
        ItemId::LawRune => (40, 60, 200, 255),
        ItemId::NatureRune => (50, 140, 50, 255),
        ItemId::ChaosRune => (235, 150, 40, 255),
        ItemId::CosmicRune => (215, 215, 70, 255),
        ItemId::BodyRune => (120, 90, 170, 255),
        ItemId::WoodAsh => (150, 146, 140, 255),
        ItemId::AirRune => (220, 230, 240, 255),
        ItemId::MindRune => (235, 165, 55, 255),
        ItemId::WaterRune => (65, 130, 235, 255),
        ItemId::EarthRune => (120, 95, 55, 255),
        ItemId::FireRune => (225, 65, 45, 255),
        ItemId::Shortbow => (145, 95, 45, 255),
        ItemId::BronzeArrow => (165, 110, 65, 255),
        ItemId::ArrowShaft | ItemId::UnstrungShortbow => (150, 105, 60, 255),
        ItemId::HeadlessArrow => (200, 180, 150, 255),
        ItemId::BronzeArrowtips => (184, 115, 51, 255),
        ItemId::Bowstring => (225, 215, 185, 255),
        ItemId::FineSilk => (200, 60, 120, 255),
        ItemId::SeedDibber => (122, 82, 44, 255),
        ItemId::BronzeBar => (184, 115, 51, 255),
        ItemId::IronBar => (140, 140, 148, 255),
        ItemId::SteelBar => (178, 182, 190, 255),
        ItemId::AttackPotion2 | ItemId::AttackPotion1 => (70, 170, 230, 255),
        ItemId::Vial => (200, 225, 230, 255),
        ItemId::SagewortPotionUnf => (110, 160, 90, 255),
        ItemId::MarshBeetle => (40, 70, 45, 255),
        ItemId::RawAnchovies => (150, 160, 175, 255),
        ItemId::Anchovies => (190, 140, 95, 255),
        ItemId::BurntAnchovies => (45, 35, 30, 255),
        ItemId::PotOfFlour => (240, 235, 225, 255),
        ItemId::BucketOfMilk => (245, 248, 255, 255),
        ItemId::Egg => (235, 215, 195, 255),
        ItemId::Bucket => (150, 150, 160, 255),
        ItemId::BucketOfWater => (80, 140, 225, 255),
    };
    Color::from_rgba(r, g, b, a)
}

/// An NPC's body (clothes or hide) and head (skin) colours. Creatures take theirs from the
/// creature table; named NPCs are listed here.
pub fn npc_colors(kind: NpcKind) -> (Color, Color) {
    let (body, head) = match kind {
        NpcKind::Creature(cr) => return (rgb(cr.def().body), rgb(cr.def().head)),
        NpcKind::Corwin => ((70, 70, 90, 255), (225, 185, 150, 255)),
        NpcKind::NightStalker => ((40, 20, 45, 255), (200, 200, 210, 255)),
        NpcKind::Ada => ((150, 90, 140, 255), (225, 185, 150, 255)),
        NpcKind::Sheep => ((235, 235, 230, 255), (60, 55, 50, 255)),
        NpcKind::Tomas => ((60, 120, 60, 255), (225, 185, 150, 255)),
        NpcKind::Elsie => ((170, 60, 80, 255), (225, 185, 150, 255)),
        NpcKind::Aldwin => ((120, 30, 40, 255), (225, 185, 150, 255)),
        NpcKind::Mirela => ((60, 70, 150, 255), (225, 185, 150, 255)),
        NpcKind::Hollis => ((88, 52, 120, 255), (225, 185, 150, 255)),
        NpcKind::Grubfoot => ((80, 120, 50, 255), (90, 140, 60, 255)),
        NpcKind::EmberImp => ((200, 70, 20, 255), (240, 140, 40, 255)),
        NpcKind::CinderHound => ((70, 40, 30, 255), (230, 90, 30, 255)),
        NpcKind::MagmaGolem => ((90, 40, 30, 255), (255, 120, 30, 255)),
        NpcKind::Pell => ((185, 45, 45, 255), (225, 185, 150, 255)),
        NpcKind::WarlordGrukk => ((110, 95, 70, 255), (95, 80, 60, 255)),
        NpcKind::Orrin => ((135, 35, 35, 255), (225, 185, 150, 255)),
        NpcKind::Morvane
        | NpcKind::Ulrich
        | NpcKind::Kessa
        | NpcKind::Brannoc
        | NpcKind::Sylas
        | NpcKind::Ezrin => ((120, 95, 155, 255), (165, 145, 195, 255)),
        NpcKind::Magmaw => ((215, 75, 25, 255), (245, 145, 35, 255)),
        NpcKind::Vyrnax => ((38, 125, 48, 255), (25, 95, 35, 255)),
        NpcKind::Guildmaster => ((45, 75, 165, 255), (225, 185, 150, 255)),
        NpcKind::Man => ((65, 95, 155, 255), (225, 185, 150, 255)),
        NpcKind::Woman => ((145, 65, 115, 255), (225, 185, 150, 255)),
        NpcKind::Goblin => ((85, 125, 65, 255), (95, 145, 70, 255)),
        NpcKind::Cow => ((235, 230, 225, 255), (70, 50, 40, 255)),
        NpcKind::Chicken => ((245, 245, 240, 255), (220, 45, 35, 255)),
        NpcKind::GiantFrog => ((55, 135, 65, 255), (70, 165, 80, 255)),
        NpcKind::DarkWizard => ((30, 30, 38, 255), (55, 45, 65, 255)),
        NpcKind::Raider => ((155, 110, 70, 255), (215, 165, 120, 255)),
        NpcKind::Guard => ((145, 40, 40, 255), (180, 185, 195, 255)),
        NpcKind::LesserDemon => ((175, 28, 28, 255), (135, 18, 18, 255)),
        NpcKind::Cook => ((245, 245, 245, 255), (225, 185, 150, 255)),
        NpcKind::Banker => ((65, 65, 75, 255), (225, 185, 150, 255)),
        NpcKind::Visitor(_) => ((200, 160, 60, 255), (225, 185, 150, 255)),
        NpcKind::Shopkeeper => ((120, 80, 45, 255), (225, 185, 150, 255)),
        NpcKind::MarketClerk => ((45, 85, 145, 255), (225, 185, 150, 255)),
        NpcKind::Tailor => ((150, 50, 70, 255), (200, 150, 115, 255)),
        NpcKind::Tanner => ((95, 70, 45, 255), (210, 160, 120, 255)),
        NpcKind::Steward(_) => ((40, 90, 70, 255), (220, 180, 145, 255)),
    };
    let rgba = |(r, g, b, a): (u8, u8, u8, u8)| Color::from_rgba(r, g, b, a);
    (rgba(body), rgba(head))
}

/// A stored (r, g, b) appearance colour, opaque.
pub fn rgb((r, g, b): Rgb) -> Color {
    Color::from_rgba(r, g, b, 255)
}

// ---------------------------------------------------------------------------------------
// World: trees, wood, stone, fire and the small details on creatures. Muted earth tones,
// so characters and items stand out against the land (issue #139).
// ---------------------------------------------------------------------------------------

/// An (r, g, b, a) colour in 0-255, usable in a `const`.
const fn rgba8(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::new(
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        a as f32 / 255.0,
    )
}

/// A tree trunk.
pub const BARK: Color = rgba8(96, 70, 46, 255);
/// A felled tree's stump while it grows back.
pub const STUMP: Color = rgba8(84, 64, 44, 255);
/// The pale cut face of a normal tree's stump.
pub const RING_TREE: Color = rgba8(196, 170, 120, 255);
/// The cut face of an oak stump: a warmer tan.
pub const RING_OAK: Color = rgba8(180, 136, 84, 255);
/// The cut face of a willow stump: pale with a green cast.
pub const RING_WILLOW: Color = rgba8(186, 180, 128, 255);
/// A normal tree's canopy: darker than both grass and dark grass, so trees read in a forest.
pub const LEAVES: Color = rgba8(30, 58, 28, 255);
/// An oak's canopy: a touch warmer than a normal tree, still darker than dark grass.
pub const OAK_LEAVES: Color = rgba8(46, 64, 24, 255);
/// A willow's canopy: a soft sage green, lighter than grass.
pub const WILLOW_LEAVES: Color = rgba8(86, 118, 56, 255);
/// A dead tree's bare wood: grey and bleached, so it reads as dead on ash or dark grass.
pub const DEAD_WOOD: Color = rgba8(116, 104, 92, 255);
/// A pine's needles: a cold blue-green, dark against snow.
pub const PINE_NEEDLES: Color = rgba8(34, 66, 54, 255);
/// Snow lying on a pine's boughs.
pub const SNOW_CAP: Color = rgba8(226, 232, 240, 255);
/// The soft shadow under a tree: lighter than a rock's, as light comes through the crown.
pub const TREE_SHADOW: Color = rgba8(0, 0, 0, 52);
/// Worked wood: gates, ladders, the agility log.
pub const WOOD: Color = rgba8(118, 84, 52, 255);
/// Dressed stone: stairs, levers, portals.
pub const STONE: Color = rgba8(120, 116, 108, 255);
/// The churned water of a fishing spot: pale enough to find on any water.
pub const FISHING_FOAM: Color = rgba8(176, 200, 204, 255);
/// The outer tongue of a flame, and the mouth of a range or furnace.
pub const FLAME_OUTER: Color = rgba8(212, 112, 44, 255);
/// The hot core of a flame.
pub const FLAME_INNER: Color = rgba8(236, 188, 96, 255);
/// The warm light a fire throws on the ground.
pub const FIRE_GLOW: Color = rgba8(230, 130, 50, 56);
/// The brick body and chimney of a furnace.
pub const BRICK: Color = rgba8(132, 68, 50, 255);
/// The mortar courses between a furnace's bricks.
pub const MORTAR: Color = rgba8(150, 140, 126, 255);
/// The hob plates on a range.
pub const HOB: Color = rgba8(40, 40, 44, 255);
/// An anvil's body: mid-grey worked iron.
pub const ANVIL_IRON: Color = rgba8(104, 106, 112, 255);
/// The shaded footing of an anvil.
pub const ANVIL_SHADE: Color = rgba8(70, 71, 76, 255);
/// The polished face on top of an anvil.
pub const ANVIL_FACE: Color = rgba8(146, 148, 152, 255);
/// Soot-dark stone of a range or furnace.
pub const HEARTH_STONE: Color = rgba8(78, 74, 70, 255);
/// A mining rock's stone: a pale weathered grey, lighter than any floor a mine sits on.
pub const ORE_STONE: Color = rgba8(146, 141, 132, 255);
/// A mined-out rock: the same stone a shade duller.
pub const ORE_STONE_SPENT: Color = rgba8(134, 130, 122, 255);
/// The shadow a rock throws on the ground under it.
pub const ROCK_SHADOW: Color = rgba8(0, 0, 0, 70);
/// Ore chunks set into a rock.
pub const COPPER_VEIN: Color = rgba8(200, 108, 52, 255);
pub const TIN_VEIN: Color = rgba8(208, 216, 226, 255);
pub const IRON_VEIN: Color = rgba8(150, 74, 54, 255);
pub const COAL_VEIN: Color = rgba8(30, 29, 33, 255);
/// Metal trim: chest bands, booth awnings, finials.
pub const BRASS: Color = rgba8(192, 156, 74, 255);
/// Dark iron: cart wheels, lever handles.
pub const IRON_DARK: Color = rgba8(62, 62, 66, 255);
/// Pale worked stone of an altar.
pub const ALTAR_STONE: Color = rgba8(176, 170, 158, 255);
/// The orb on top of the air runebinding altar.
pub const AIR_ORB: Color = rgba8(150, 188, 206, 255);
/// A cow's horns.
pub const HORN: Color = rgba8(204, 194, 176, 255);
/// A bird's beak and legs.
pub const BEAK: Color = rgba8(200, 130, 52, 255);
/// Amber creature eyes (frogs, dragons, birds of prey).
pub const EYE_AMBER: Color = rgba8(206, 176, 70, 255);
/// Red creature eyes (spiders).
pub const EYE_RED: Color = rgba8(168, 40, 34, 255);
/// The trousers of a named NPC.
pub const TROUSERS: Color = rgba8(66, 62, 58, 255);

// ---------------------------------------------------------------------------------------
// A player's chosen look (`driftmoor_core::appearance`). Each table is sized by the core's
// count, so a choice can never be missing its colour. Index 0 (and skin and hair 2) are
// the look every character had before looks were chosen.

/// Pale to deep brown.
pub const SKIN: [Color; look::SKIN_TONES as usize] = [
    rgba8(250, 215, 185, 255),
    rgba8(240, 202, 168, 255),
    PLAYER_SKIN,
    rgba8(205, 155, 115, 255),
    rgba8(172, 122, 86, 255),
    rgba8(132, 88, 60, 255),
    rgba8(96, 64, 44, 255),
];
/// Black, browns, auburn, ginger, straw, ash, grey and white.
pub const HAIR: [Color; look::HAIR_COLOURS as usize] = [
    rgba8(32, 27, 24, 255),
    rgba8(62, 42, 26, 255),
    PLAYER_HAIR,
    rgba8(132, 58, 30, 255),
    rgba8(184, 98, 42, 255),
    rgba8(204, 172, 98, 255),
    rgba8(146, 136, 116, 255),
    rgba8(170, 170, 166, 255),
    rgba8(226, 222, 212, 255),
];
/// Dyed wool: green, blue, red, mustard, purple, teal, brown, grey, undyed and black.
pub const TOPS: [Color; look::TOP_COLOURS as usize] = [
    PLAYER_SHIRT,
    rgba8(50, 74, 138, 255),
    rgba8(138, 42, 40, 255),
    rgba8(176, 140, 52, 255),
    rgba8(94, 56, 118, 255),
    rgba8(40, 108, 108, 255),
    rgba8(110, 76, 46, 255),
    rgba8(96, 96, 100, 255),
    rgba8(196, 186, 156, 255),
    rgba8(42, 40, 44, 255),
];
/// Brown, slate, navy, olive, tan, maroon, black and moss.
pub const BOTTOMS: [Color; look::BOTTOM_COLOURS as usize] = [
    PLAYER_LEGS,
    rgba8(62, 62, 68, 255),
    rgba8(40, 46, 76, 255),
    rgba8(82, 86, 46, 255),
    rgba8(150, 120, 80, 255),
    rgba8(96, 36, 40, 255),
    rgba8(36, 34, 36, 255),
    rgba8(56, 76, 56, 255),
];
/// Dark brown, black, tan, grey and oxblood leather.
pub const SHOES: [Color; look::SHOE_COLOURS as usize] = [
    rgba8(41, 30, 22, 255),
    rgba8(28, 26, 26, 255),
    rgba8(122, 86, 50, 255),
    rgba8(86, 86, 86, 255),
    rgba8(92, 36, 30, 255),
];

// Trees and plants.

/// A spirit tree's trunk.
pub const SPIRIT_TREE_BARK: Color = rgba8(95, 75, 55, 255);
/// A spirit tree's canopy.
pub const SPIRIT_TREE_LEAVES: Color = rgba8(60, 120, 70, 255);
/// The dark mouth in a spirit tree's trunk.
pub const SPIRIT_TREE_MOUTH: Color = rgba8(30, 20, 15, 255);
/// A spirit tree's glowing eyes.
pub const SPIRIT_TREE_EYES: Color = rgba8(150, 255, 150, 255);
/// The pale mushrooms of a fairy ring.
pub const FAIRY_RING_MUSHROOM: Color = rgba8(230, 210, 240, 255);
/// The faint glow inside a fairy ring.
pub const FAIRY_RING_GLOW: Color = rgba8(170, 120, 220, 120);
/// The turned soil of a herb patch.
pub const HERB_PATCH_SOIL: Color = rgba8(75, 52, 32, 255);
/// The logs a fire burns on.
pub const FIRE_LOG: Color = rgba8(92, 58, 30, 255);

// Stone and metal.

/// The rock face round a cave entrance.
pub const CAVE_ROCK: Color = rgba8(90, 84, 76, 255);
/// The black opening of a cave entrance.
pub const CAVE_MOUTH: Color = rgba8(10, 8, 8, 255);
/// A teleport obelisk's dark stone.
pub const OBELISK: Color = rgba8(70, 60, 80, 255);
/// The gem on top of an obelisk.
pub const OBELISK_GEM: Color = rgba8(150, 90, 220, 255);
/// The swirl inside a portal's stone frame.
pub const PORTAL: Color = rgba8(120, 80, 220, 200);
/// Raw essence in the cavern's outcrops: a pale, faintly blue-white stone.
pub const ESSENCE_STONE: Color = rgba8(206, 210, 222, 255);
/// The outcrops' lower shoulders, a little greyer.
pub const ESSENCE_STONE_DARK: Color = rgba8(176, 180, 194, 255);
/// The crystal slabs rising out of an outcrop.
pub const ESSENCE_CRYSTAL: Color = rgba8(226, 232, 246, 255);
/// The swirl in the essence cavern's way-out portal.
pub const ESSENCE_PORTAL: Color = rgba8(150, 190, 235, 210);
/// A minecart's iron body.
pub const MINECART: Color = rgba8(90, 90, 95, 255);
/// A headstone.
pub const GRAVESTONE: Color = rgba8(150, 150, 140, 255);
/// The fresh earth mound of a grave.
pub const GRAVE_EARTH: Color = rgba8(92, 66, 44, 255);
/// The weathered slopes and tops of a mountain.
pub const MOUNTAIN: Color = rgba8(118, 110, 98, 255);
/// A mountain's steep rock faces, the crags at its edges.
pub const CLIFF: Color = rgba8(92, 84, 75, 255);
/// The bare boulders that stand out on a mountainside.
pub const CRAG_STONE: Color = rgba8(124, 117, 106, 255);
/// Stones lying loose on the Blightlands' ash: darker and colder than mountain stone.
pub const ASH_STONE: Color = rgba8(96, 92, 90, 255);
/// Dead, dry tufts of grass poking out of the ash.
pub const DEAD_TUFT: Color = rgba8(120, 102, 70, 255);
/// The cold blue-grey slabs of a ring of standing stones on a snowy summit.
pub const STANDING_STONE: Color = rgba8(102, 106, 114, 255);

// Buildings, furniture and transport.

/// A bank booth.
pub const BANK_BOOTH: Color = rgba8(130, 90, 45, 255);
/// A market (Trading Post) booth.
pub const MARKET_BOOTH: Color = rgba8(45, 85, 145, 255);
/// The chest in a crypt.
pub const CRYPT_CHEST: Color = rgba8(115, 85, 145, 255);
/// The fiery pool at the mouth of the Ember Pits.
pub const EMBER_PIT_GLOW: Color = rgba8(255, 110, 30, 255);
/// The scorched rim round the Ember Pits' mouth.
pub const EMBER_PIT_RIM: Color = rgba8(60, 35, 30, 255);
/// A keep's door.
pub const KEEP_DOOR: Color = rgba8(95, 75, 55, 255);
/// A plank door in a house or hall doorway.
pub const HOUSE_DOOR: Color = rgba8(112, 74, 42, 255);
/// The barred toll gate.
pub const TOLL_GATE: Color = rgba8(150, 112, 70, 255);
/// The red-painted top rail of the toll gate.
pub const TOLL_GATE_RAIL: Color = rgba8(170, 40, 30, 255);
/// A box trap's body.
pub const BOX_TRAP: Color = rgba8(122, 86, 50, 255);
/// A box trap's lid, set or sprung.
pub const BOX_TRAP_LID: Color = rgba8(140, 100, 60, 255);
/// The stick that props a set box trap open.
pub const BOX_TRAP_STICK: Color = rgba8(84, 55, 30, 255);
/// The lid of a box trap that has caught something, sitting askew.
pub const BOX_TRAP_LID_SHUT: Color = rgba8(150, 110, 66, 255);
/// The fur of what a box trap caught, showing under the lid.
pub const BOX_TRAP_CATCH: Color = rgba8(165, 145, 130, 255);
/// The boards pegged out round a building plot.
pub const PLOT_BOARD: Color = rgba8(150, 112, 66, 255);
/// The legs of the sawhorse on a building plot.
pub const SAWHORSE_LEG: Color = rgba8(112, 80, 46, 255);
/// The top of a plank table built on a plot.
pub const TABLE_TOP: Color = rgba8(176, 130, 80, 255);
/// The legs of a plank table built on a plot.
pub const TABLE_LEG: Color = rgba8(120, 86, 50, 255);
/// The pole of a Banner Clash standard.
pub const STANDARD_POLE: Color = rgba8(90, 62, 35, 255);
/// The sail on a gangplank's mast.
pub const SAIL: Color = rgba8(235, 230, 215, 255);
/// A glider's canvas wings.
pub const GLIDER_WING: Color = rgba8(230, 220, 190, 255);
/// The dark inside of a canoe.
pub const CANOE_INSIDE: Color = rgba8(60, 40, 22, 255);
/// A flying carpet.
pub const CARPET: Color = rgba8(170, 40, 50, 255);
/// A balloon's silk envelope.
pub const BALLOON_SILK: Color = rgba8(200, 60, 60, 255);
/// The red tiled eave along the top of a house wall.
pub const HOUSE_EAVE: Color = Color::new(0.5, 0.18, 0.12, 1.0);

// Regional styles (#104, #295): each kingdom's walls, roofs and ground tint. Each is drawn
// from a medieval British way of building (see `style_look`), never from OSRS's own towns.

/// How a region roofs its houses: what covers the roof, which sets its pitch, its eaves and
/// the eave along a house wall's top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoofKind {
    /// Fired clay tiles: a thin eave that juts out.
    Tiled,
    /// Split stone slates: like tiles, a touch thicker.
    Slate,
    /// Bundled reed or palm: a deep, shaggy eave, steep.
    Thatch,
    /// Turf laid over logs: a thick, low eave.
    Turf,
    /// Heavy stone flags: the lowest pitch, a thick blunt eave.
    Flags,
    /// A flat roof: no overhang, the wall runs straight up into a parapet.
    Flat,
}

/// What a region's house walls are made of, drawn as trim on the plain wall
/// (`render::wall_finish`) in the look's `trim` colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WallFinish {
    /// Limewashed panels in an oak frame: posts, a sill and a middle rail.
    TimberFrame,
    /// Limewashed rubble with dressed corner stones, long and short in turn.
    Quoined,
    /// Earth walls on a stone footing.
    Cob,
    /// Laid logs, a groove between each course.
    Logs,
    /// Limewashed mud brick with a painted band under the roof.
    Mudbrick,
    /// Overlapping tarred boards.
    Weatherboard,
    /// Dressed stone in even courses.
    Ashlar,
    /// Woven stakes: an upright every hand's breadth.
    Wattle,
    /// Rough fieldstone on a heavy footing, with a band of through-stones.
    Rubble,
}

/// A region's look (`driftmoor_core::worldgen::style::Style`): its house walls and what they
/// are made of, its roofs, its doorways and how its open ground is tinted (multiplied into
/// the ground's colour, per channel).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StyleLook {
    pub wall: Color,
    pub finish: WallFinish,
    /// The finish's colour: frame, footing, corner stones, grooves or band.
    pub trim: Color,
    pub roof: Color,
    pub roof_kind: RoofKind,
    /// A hipped roof slopes down on all four sides; otherwise a gable closes each end.
    pub hipped: bool,
    /// A cloth curtain hangs in the doorway in place of a wooden door (the door works the
    /// same). https://oldschool.runescape.wiki/w/Door
    pub curtained: bool,
    pub ground_tint: [f32; 3],
}

/// The look of each regional style (#295). All original palettes, each after a medieval
/// British way of building that suits the land:
/// - Heartland: a southern market town's timber-framed, limewashed houses under red clay tiles.
/// - White kingdom: limewashed rubble with dressed corner stones under grey-brown stone slates.
/// - Westland: West Country cob on a stone footing under deep gabled straw thatch.
/// - Fjord: a Norse settlement's log halls (Orkney, Shetland, York) under low turf.
/// - Desert: limewashed mud brick under flat clay roofs, a painted band, a curtained door.
/// - Haunted: fenland tarred weatherboard under dark purple-grey slate.
/// - Elven: the Welsh west's dressed pale stone under hipped, moss-green slate.
/// - Jungle: wattle stake walls under steep, hipped palm thatch (the old roundhouse way).
/// - Blight: the lawless border's bastle houses, rough rubble under heavy dark slate.
/// - Dwarven: Pennine gritstone, coursed, under low, heavy grey-brown stone flags.
pub fn style_look(style: Style) -> StyleLook {
    let look = |wall, finish, trim, roof, roof_kind, hipped, ground_tint| StyleLook {
        wall,
        finish,
        trim,
        roof,
        roof_kind,
        hipped,
        curtained: style == Style::Desert,
        ground_tint,
    };
    use WallFinish::*;
    match style {
        Style::Heartland | Style::Underground => look(
            HOUSE_WALL,
            TimberFrame,
            rgba8(78, 56, 38, 255),
            HOUSE_EAVE,
            RoofKind::Tiled,
            false,
            [1.0, 1.0, 1.0],
        ),
        Style::WhiteKingdom => look(
            rgba8(214, 212, 204, 255),
            Quoined,
            rgba8(150, 146, 136, 255),
            rgba8(112, 104, 92, 255),
            RoofKind::Slate,
            false,
            [0.98, 1.0, 1.02],
        ),
        Style::Westland => look(
            rgba8(196, 172, 128, 255),
            Cob,
            rgba8(118, 112, 100, 255),
            rgba8(150, 124, 70, 255),
            RoofKind::Thatch,
            false,
            [0.95, 1.04, 0.94],
        ),
        Style::Fjord => look(
            rgba8(108, 80, 56, 255),
            Logs,
            rgba8(66, 48, 34, 255),
            rgba8(82, 104, 60, 255),
            RoofKind::Turf,
            false,
            [0.94, 0.98, 1.06],
        ),
        Style::Desert => look(
            rgba8(222, 208, 182, 255),
            Mudbrick,
            rgba8(160, 92, 62, 255),
            rgba8(178, 136, 96, 255),
            RoofKind::Flat,
            false,
            [1.08, 1.0, 0.86],
        ),
        Style::Haunted => look(
            rgba8(88, 80, 74, 255),
            Weatherboard,
            rgba8(42, 36, 34, 255),
            rgba8(92, 84, 98, 255),
            RoofKind::Slate,
            false,
            [0.9, 0.88, 0.94],
        ),
        Style::Elven => look(
            rgba8(200, 206, 194, 255),
            Ashlar,
            rgba8(160, 166, 154, 255),
            rgba8(78, 104, 90, 255),
            RoofKind::Slate,
            true,
            [0.96, 1.03, 1.0],
        ),
        Style::Jungle => look(
            rgba8(156, 128, 80, 255),
            Wattle,
            rgba8(110, 86, 50, 255),
            rgba8(170, 146, 78, 255),
            RoofKind::Thatch,
            true,
            [0.94, 1.06, 0.9],
        ),
        Style::Blight => look(
            rgba8(92, 84, 80, 255),
            Rubble,
            rgba8(62, 56, 52, 255),
            rgba8(46, 38, 36, 255),
            RoofKind::Slate,
            false,
            [1.0, 1.0, 1.0],
        ),
        Style::Dwarven => look(
            rgba8(126, 110, 92, 255),
            Ashlar,
            rgba8(90, 78, 66, 255),
            rgba8(98, 86, 74, 255),
            RoofKind::Flags,
            false,
            [1.0, 1.0, 1.0],
        ),
    }
}

/// A curtain in a doorway, and the stripe woven across it.
pub const CURTAIN: Color = rgba8(150, 64, 52, 255);
pub const CURTAIN_STRIPE: Color = rgba8(196, 160, 96, 255);
/// The pole a curtain hangs from.
pub const CURTAIN_POLE: Color = rgba8(96, 70, 44, 255);

// Roofs over whole buildings (`render::roofs`).

/// Grey-blue slates, and the dark ridge tiles on top: a tower's spire.
pub const ROOF_SLATE: Color = Color::new(0.36, 0.38, 0.43, 1.0);
pub const ROOF_SLATE_RIDGE: Color = Color::new(0.25, 0.26, 0.30, 1.0);
/// A flat stone roof's paving.
pub const ROOF_STONE: Color = Color::new(0.45, 0.43, 0.40, 1.0);

/// The colours of one roof: its covering, the ridge or rim, and the gable ends.
pub struct RoofColours {
    pub cover: Color,
    pub ridge: Color,
    pub ends: Color,
}

/// How one roof is built: its covering, whether it is hipped, and its colours.
pub struct RoofLook {
    pub kind: RoofKind,
    pub hipped: bool,
    pub colours: RoofColours,
}

/// How a building's roof is built and coloured: by its `RoofStyle` and its kingdom's
/// `Style` (`Building::style`). Per-kingdom roof shapes and colours go in `style_look`
/// (a house's `RoofKind`, form and roof colour) and `roof_look` (halls, banks and towers).
pub fn building_roof(b: &driftmoor_core::buildings::Building) -> RoofLook {
    roof_look(b.roof, style_look(b.style))
}

/// How a roof of `style` in a region that looks like `look` is built and coloured: a house
/// takes its region's roofs and walls; halls, banks and towers are stone everywhere.
pub fn roof_look(style: driftmoor_core::roofs::RoofStyle, look: StyleLook) -> RoofLook {
    use driftmoor_core::roofs::RoofStyle;
    let stone = |kind, cover, ridge| RoofLook {
        kind,
        hipped: false,
        colours: RoofColours {
            cover,
            ridge,
            ends: CASTLE_WALL,
        },
    };
    match style {
        RoofStyle::Gable => {
            let c = look.roof;
            // palette: computed (the ridge a shade darker than the roof)
            let ridge = Color::new(c.r * 0.75, c.g * 0.75, c.b * 0.75, 1.0);
            RoofLook {
                kind: look.roof_kind,
                hipped: look.hipped,
                colours: RoofColours {
                    cover: c,
                    ridge,
                    ends: look.wall,
                },
            }
        }
        RoofStyle::Spire => stone(RoofKind::Slate, ROOF_SLATE, ROOF_SLATE_RIDGE),
        RoofStyle::Flat | RoofStyle::Keep => stone(RoofKind::Flat, ROOF_STONE, CASTLE_WALL),
    }
}

// Wells and fountains.

/// Stone sets for wells and fountains: (block, coping).
pub const WELL_STONES: [[Color; 2]; 3] = [
    // Grey field stone.
    [rgba8(128, 126, 120, 255), rgba8(160, 157, 148, 255)],
    // Warm sandstone.
    [rgba8(176, 150, 112, 255), rgba8(204, 182, 140, 255)],
    // Old mossy granite.
    [rgba8(112, 118, 108, 255), rgba8(142, 150, 132, 255)],
];
/// A well's roof, one per look.
pub const WELL_ROOFS: [Color; 3] = [
    rgba8(122, 72, 46, 255),
    rgba8(88, 92, 80, 255),
    rgba8(140, 96, 52, 255),
];
/// A well's posts and bucket.
pub const WELL_WOOD: Color = rgba8(112, 80, 48, 255);
/// A well's crossbar and winch.
pub const WELL_WOOD_DARK: Color = rgba8(78, 54, 32, 255);
/// A well's rope.
pub const WELL_ROPE: Color = rgba8(170, 150, 104, 255);
/// A well's crank and bucket hoops.
pub const WELL_IRON: Color = rgba8(70, 72, 78, 255);
/// The water in a fountain's basin.
pub const WELL_WATER: Color = rgba8(58, 112, 168, 255);
/// The dark water deep down a well.
pub const WELL_WATER_DEEP: Color = rgba8(22, 34, 52, 255);
/// A fountain's falling spray.
pub const FOUNTAIN_SPRAY: Color = Color::new(0.72, 0.86, 1.0, 0.7);

// Terrain: each tile kind's base colour, looked up by `render::terrain::terrain_color`.

pub const GRASS: Color = Color::new(0.24, 0.44, 0.17, 1.0);
pub const DIRT_PATH: Color = Color::new(0.48, 0.39, 0.27, 1.0);
pub const STONE_FLOOR: Color = Color::new(0.45, 0.45, 0.47, 1.0);
pub const WATER: Color = Color::new(0.14, 0.34, 0.62, 1.0);
/// The bed under open water, seen dimly through it.
pub const WATER_BED: Color = Color::new(0.17, 0.22, 0.22, 1.0);
/// Water over the banks where they slope in: a paler band of shallows along every shore.
pub const WATER_SHALLOW: Color = Color::new(0.30, 0.50, 0.62, 1.0);
pub const SAND: Color = Color::new(0.76, 0.70, 0.46, 1.0);
pub const BRIDGE: Color = Color::new(0.42, 0.27, 0.15, 1.0);
/// Every other plank of a deck, older and greyer than the rest.
pub const BRIDGE_PLANK: Color = Color::new(0.36, 0.25, 0.16, 1.0);
/// The beams along a deck's edges, dark with wet.
pub const BRIDGE_BEAM: Color = Color::new(0.27, 0.17, 0.10, 1.0);
/// The posts a deck stands on, darkest where the water keeps them.
pub const BRIDGE_POST: Color = Color::new(0.22, 0.16, 0.11, 1.0);
/// A bridge's hand rails, worn paler by hands and weather.
pub const BRIDGE_RAIL: Color = Color::new(0.48, 0.34, 0.21, 1.0);
pub const CASTLE_WALL: Color = Color::new(0.58, 0.56, 0.52, 1.0);
pub const BLIGHT_ASH: Color = Color::new(0.22, 0.20, 0.19, 1.0);
/// The floor of the Blightlands ditch: dark, damp dug earth.
pub const BLIGHT_DITCH: Color = Color::new(0.21, 0.15, 0.11, 1.0);
/// The ditch's dug walls, a little lighter and redder than its floor.
pub const DITCH_BANK: Color = Color::new(0.33, 0.22, 0.15, 1.0);
pub const DARK_GRASS: Color = Color::new(0.16, 0.33, 0.13, 1.0);
pub const SWAMP: Color = Color::new(0.26, 0.31, 0.19, 1.0);
pub const WHEAT: Color = Color::new(0.78, 0.66, 0.30, 1.0);
/// The soil wheat grows in, where corners blend.
pub const WHEAT_GROUND: Color = Color::new(0.5, 0.42, 0.22, 1.0);
pub const WOOD_FLOOR: Color = Color::new(0.46, 0.31, 0.18, 1.0);
/// A solid rock outcrop.
pub const ROCK: Color = Color::new(0.42, 0.39, 0.35, 1.0);
pub const HOUSE_WALL: Color = Color::new(0.86, 0.80, 0.66, 1.0);
pub const FENCE: Color = Color::new(0.45, 0.30, 0.16, 1.0);
pub const SNOW: Color = Color::new(0.88, 0.90, 0.93, 1.0);
pub const LAVA: Color = Color::new(0.95, 0.38, 0.08, 1.0);
pub const CAVE_FLOOR: Color = Color::new(0.27, 0.24, 0.21, 1.0);
pub const CAVE_WALL: Color = Color::new(0.20, 0.18, 0.17, 1.0);

// Sky.

/// The daylight sky; the ground fades into it at the edge of the view.
pub const SKY: Color = rgba8(112, 150, 196, 255);
/// Laid over the ground seen from an upper floor, so the floor stands out above it.
pub const BELOW_FLOOR_WASH: Color = rgba8(128, 134, 144, 120);
/// The darkness below ground, in the dungeons.
pub const DUNGEON_DARK: Color = rgba8(8, 7, 6, 255);

// Creatures and characters.

/// The dark patch on a cow's side.
pub const COW_PATCH: Color = rgba8(40, 35, 30, 255);
/// A cow's pink muzzle.
pub const COW_MUZZLE: Color = rgba8(230, 170, 170, 255);
/// A sheep's fleece.
pub const SHEEP_WOOL: Color = rgba8(238, 236, 228, 255);
/// A sheep's face and legs.
pub const SHEEP_FACE: Color = rgba8(60, 55, 50, 255);
/// The glowing tail and eyes of a cinder hound.
pub const CINDER_EMBER: Color = rgba8(255, 120, 30, 255);
/// The lava glowing through a magma golem's cracks.
pub const MAGMA: Color = rgba8(255, 130, 30, 255);
/// Plain iron weapons carried by guards, raiders and Kessa.
pub const NPC_IRON: Color = rgba8(150, 150, 158, 255);
/// Warlord Grukk's greatsword.
pub const GRUKK_BLADE: Color = rgba8(120, 30, 30, 255);
/// Morvane's greataxe.
pub const MORVANE_AXE: Color = rgba8(90, 70, 110, 255);
/// Ulrich's flail.
pub const ULRICH_FLAIL: Color = rgba8(110, 110, 120, 255);
/// A skeleton's bone-pale sword.
pub const SKELETON_SWORD: Color = rgba8(200, 195, 180, 255);
/// A giant's wooden club.
pub const GIANT_CLUB: Color = rgba8(110, 80, 50, 255);
/// The player's starting look.
pub const PLAYER_SHIRT: Color = rgba8(45, 95, 50, 255);
pub const PLAYER_LEGS: Color = rgba8(75, 55, 40, 255);
pub const PLAYER_SKIN: Color = rgba8(230, 190, 155, 255);
pub const PLAYER_HAIR: Color = rgba8(95, 62, 32, 255);
/// A humanoid NPC's hair.
pub const NPC_HAIR: Color = rgba8(60, 45, 30, 255);
/// A goblin's rags, one per look.
pub const GOBLIN_RAGS: [Color; 3] = [
    Color::new(0.43, 0.33, 0.22, 1.0),
    Color::new(0.37, 0.35, 0.24, 1.0),
    Color::new(0.47, 0.28, 0.2, 1.0),
];
/// Dark cloth: goblin and skeleton legs.
pub const DARK_CLOTH: Color = Color::new(0.24, 0.2, 0.18, 1.0);
/// Eye sockets, nostrils and mouths on the rig's heads.
pub const EYE_SOCKET: Color = Color::new(0.08, 0.06, 0.06, 1.0);
/// A goblin's yellow eyes.
pub const GOBLIN_EYE: Color = Color::new(0.95, 0.78, 0.2, 1.0);
/// Teeth and tusks.
pub const TOOTH: Color = Color::new(0.92, 0.9, 0.8, 1.0);

// Effects stay bright on purpose: a projectile, a firework or the walk-to marker has to
// read at a glance against the muted world. They are macroquad's own colours, unchanged.

/// An arrow's head.
pub const FX_ARROWHEAD: Color = colors::LIGHTGRAY;
/// The core of a flame bolt.
pub const FX_FLAME_BOLT: Color = colors::ORANGE;
/// The core of a dragon's breath.
pub const FX_DRAGONFIRE: Color = colors::RED;
/// Firework sparks, alternating.
pub const FX_SPARK_GOLD: Color = colors::YELLOW;
pub const FX_SPARK_RED: Color = colors::RED;
/// The dark edge under a tile outline (the walk destination, hovered and true tile).
pub const FX_PATH_MARKER_EDGE: Color = Color::new(0.0, 0.0, 0.0, 0.6);
/// The red a model flashes when it is hit.
pub const FX_HIT_FLASH: Color = Color::new(0.95, 0.12, 0.1, 1.0);
/// Frost storm: the bolt's core and the ice shards turning round it.
pub const FX_FROST_CORE: Color = rgba8(220, 245, 255, 230);
pub const FX_FROST_SHARD: Color = rgba8(120, 220, 255, 230);
/// Crimson drain: the bolt's core and its halo.
pub const FX_CRIMSON_CORE: Color = rgba8(190, 15, 30, 235);
pub const FX_CRIMSON_HALO: Color = rgba8(255, 40, 60, 110);
/// An arrow's shaft and fletching.
pub const FX_ARROW_SHAFT: Color = rgba8(165, 115, 60, 255);
pub const FX_FLETCHING: Color = rgba8(235, 235, 225, 255);
/// Gust bolt: the bolt's core and its halo.
pub const FX_GUST_CORE: Color = rgba8(225, 240, 255, 235);
pub const FX_GUST_HALO: Color = rgba8(160, 210, 255, 110);
/// The halo round a flame bolt.
pub const FX_FLAME_HALO: Color = rgba8(255, 65, 20, 130);
/// The halo round a dragon's breath.
pub const FX_DRAGONFIRE_HALO: Color = rgba8(255, 140, 0, 150);
/// A splash on the target (its alpha fades as it swells): outer and inner puff.
pub const FX_SPLASH_OUTER: Color = rgba8(150, 175, 230, 255);
pub const FX_SPLASH_INNER: Color = rgba8(220, 230, 255, 255);
/// The puff a spell bursts in as it arrives (its alpha fades).
pub const FX_SPELL_BURST: Color = rgba8(255, 245, 220, 255);
/// The outline on the tile under the mouse (Hovered tile).
pub const FX_HOVERED_TILE: Color = Color::new(0.92, 0.92, 0.92, 0.75);
/// The outline on the tile the player really stands on (True tile).
pub const FX_TRUE_TILE: Color = Color::new(0.35, 0.85, 1.0, 1.0);

/// A tile outline colour chosen in the settings (the destination tile's).
pub fn tile_colour(c: driftmoor_core::settings::TileColour) -> Color {
    use driftmoor_core::settings::TileColour;
    match c {
        TileColour::Yellow => colors::YELLOW,
        TileColour::Red => Color::new(1.0, 0.25, 0.2, 1.0),
        TileColour::Green => Color::new(0.3, 0.95, 0.35, 1.0),
        TileColour::Cyan => Color::new(0.3, 0.9, 0.95, 1.0),
        TileColour::White => colors::WHITE,
    }
}

// Overhead health bar (interface, not world art).

/// The empty part of an overhead health bar.
pub const UI_HP_BAR_BACK: Color = colors::RED;
/// The filled part of an overhead health bar.
pub const UI_HP_BAR_FILL: Color = colors::GREEN;
/// Hitsplats: poison, heal, a zero and damage.
pub const UI_SPLAT_POISON: Color = rgba8(40, 140, 40, 255);
pub const UI_SPLAT_HEAL: Color = rgba8(150, 50, 170, 255);
pub const UI_SPLAT_ZERO: Color = rgba8(30, 80, 195, 255);
pub const UI_SPLAT_DAMAGE: Color = rgba8(195, 25, 25, 255);
/// The number on a hitsplat someone else dealt.
pub const UI_SPLAT_OTHERS_INK: Color = rgba8(200, 196, 188, 255);
/// The gold trim on a max hit.
pub const UI_SPLAT_MAX_TRIM: Color = rgba8(235, 190, 60, 255);
/// The dark outline round a hitsplat.
pub const UI_SPLAT_OUTLINE: Color = rgba8(20, 10, 10, 255);
/// A named bot's name over its head.
pub const UI_NAME_TAG: Color = rgba8(235, 235, 235, 220);
/// Ward icons over the head: the rim, then each ward's backing and mark.
pub const UI_WARD_RIM: Color = rgba8(40, 30, 20, 230);
pub const UI_WARD_MAGIC_BACK: Color = rgba8(25, 45, 90, 255);
pub const UI_WARD_MAGIC: Color = rgba8(110, 170, 255, 255);
pub const UI_WARD_MISSILES_BACK: Color = rgba8(25, 70, 30, 255);
pub const UI_WARD_MISSILES: Color = rgba8(120, 220, 110, 255);
pub const UI_WARD_MELEE_BACK: Color = rgba8(90, 25, 20, 255);
pub const UI_WARD_MELEE: Color = rgba8(240, 120, 100, 255);
/// Ground-item labels: a highlighted item, then each value tier from cheapest up.
pub const UI_LOOT_HIGHLIGHT: Color = rgba8(255, 110, 200, 255);
pub const UI_LOOT_TIERS: [Color; 4] = [
    rgba8(240, 236, 222, 255),
    rgba8(110, 185, 255, 255),
    rgba8(130, 240, 130, 255),
    rgba8(255, 160, 40, 255),
];
/// A respawn or despawn timer pie: its dark disc and its fill.
pub const UI_PIE_BACK: Color = Color::new(0.0, 0.0, 0.0, 0.55);
pub const UI_PIE_FILL: Color = Color::new(1.0, 0.85, 0.2, 0.85);
/// Tile marker colours, stepped through by "Recolour tile": green, blue, white, red.
pub const UI_MARKER_TILES: [Color; 4] = [
    Color::new(0.35, 1.0, 0.55, 1.0),
    Color::new(0.4, 0.63, 1.0, 1.0),
    Color::new(0.95, 0.95, 0.95, 1.0),
    Color::new(1.0, 0.35, 0.35, 1.0),
];
/// An outlined object.
pub const UI_MARKER_OBJECT: Color = Color::new(1.0, 0.67, 0.16, 1.0);
/// A highlighted NPC.
pub const UI_MARKER_NPC: Color = Color::new(0.24, 0.9, 1.0, 1.0);
/// The route guide's dots.
pub const UI_MARKER_ROUTE: Color = Color::new(1.0, 0.85, 0.25, 1.0);
/// Quest guidance: the outline and arrow over a quest step's target.
pub const UI_MARKER_QUEST: Color = Color::new(0.85, 0.5, 1.0, 1.0);
/// The dark edge under a ground outline.
pub const UI_MARKER_EDGE: Color = Color::new(0.0, 0.0, 0.0, 0.55);
/// The dark edge round the quest arrow.
pub const UI_MARKER_ARROW_EDGE: Color = Color::new(0.0, 0.0, 0.0, 0.8);

// Market stalls: counters, awnings and the wares laid on them.
pub const STALL_WOOD: Color = rgba8(122, 86, 52, 255);
pub const STALL_WOOD_DARK: Color = rgba8(84, 58, 36, 255);
pub const STALL_BOARD: Color = rgba8(164, 124, 80, 255);
pub const STALL_CREAM: Color = rgba8(226, 212, 176, 255);
/// Awning stripe colours that go with cream.
pub const STALL_CLOTHS: [Color; 5] = [
    rgba8(164, 52, 44, 255),
    rgba8(72, 116, 70, 255),
    rgba8(58, 84, 138, 255),
    rgba8(194, 142, 50, 255),
    rgba8(120, 72, 52, 255),
];
pub const STALL_SILK_CLOTH: Color = rgba8(124, 58, 138, 255);
pub const STALL_WICKER: Color = rgba8(170, 132, 74, 255);
pub const STALL_STRAW: Color = rgba8(200, 182, 118, 255);
pub const STALL_HESSIAN: Color = rgba8(150, 124, 86, 255);
pub const STALL_CLAY: Color = rgba8(176, 96, 58, 255);
pub const STALL_CLAY_PALE: Color = rgba8(206, 170, 120, 255);
// Signposts: a weathered post on a heap of stones, pale boards with painted names.
pub const SIGNPOST_POST: Color = rgba8(96, 70, 46, 255);
pub const SIGNPOST_POST_DARK: Color = rgba8(72, 52, 34, 255);
/// Board colours: weathered pale wood, a little different post to post.
pub const SIGNPOST_BOARDS: [Color; 3] = [
    rgba8(196, 170, 124, 255),
    rgba8(182, 152, 104, 255),
    rgba8(204, 184, 146, 255),
];
pub const SIGNPOST_PAINT: Color = rgba8(58, 42, 30, 255);
pub const SIGNPOST_STONE: Color = rgba8(128, 124, 116, 255);
pub const SIGNPOST_STONE_DARK: Color = rgba8(104, 100, 94, 255);
// Moored ships, the cutters, empty landings and glider platforms (render/vessels.rs).
/// Hull timber, a different stain ship to ship.
pub const HULL_WOOD: [Color; 3] = [
    rgba8(112, 76, 46, 255),
    rgba8(96, 68, 44, 255),
    rgba8(124, 88, 54, 255),
];
/// The tarred keel, stem and the wale strakes.
pub const HULL_TAR: Color = rgba8(58, 44, 34, 255);
/// The painted band along a hull, and the pennant and sail stripe that match it.
pub const HULL_PAINT: [Color; 4] = [
    rgba8(150, 70, 56, 255),
    rgba8(62, 92, 116, 255),
    rgba8(74, 106, 70, 255),
    rgba8(190, 158, 76, 255),
];
pub const DECK: Color = rgba8(170, 130, 84, 255);
pub const DECK_SEAM: Color = rgba8(128, 94, 60, 255);
/// A patch sewn on an old sail.
pub const SAIL_PATCH: Color = rgba8(206, 194, 166, 255);
pub const ROPE: Color = rgba8(150, 126, 88, 255);
pub const CARGO_CRATE: Color = rgba8(150, 112, 66, 255);
pub const CARGO_BARREL: Color = rgba8(118, 80, 48, 255);
/// The stern lantern's glass.
pub const LANTERN_GLASS: Color = rgba8(240, 200, 110, 255);
// Boss arenas (render/arenas.rs): their skies, and the props that dress them.
/// The sky over Vyrnax's lair: ember-brown.
pub const ARENA_SKY_VOLCANIC: Color = rgba8(70, 40, 32, 255);
/// The Crypts: near-dark.
pub const ARENA_SKY_TOMB: Color = rgba8(18, 16, 20, 255);
/// The Ember Pits: smoky orange-brown.
pub const ARENA_SKY_CRATER: Color = rgba8(92, 52, 36, 255);
pub const SARCOPHAGUS_STONE: Color = rgba8(142, 136, 122, 255);
pub const SARCOPHAGUS_LID: Color = rgba8(158, 152, 136, 255);
pub const SARCOPHAGUS_DARK: Color = rgba8(88, 84, 78, 255);
pub const PILLAR_STONE: Color = rgba8(120, 116, 108, 255);
pub const PILLAR_STONE_DARK: Color = rgba8(92, 88, 82, 255);
/// The coals in a brazier's basket.
pub const BRAZIER_COALS: Color = rgba8(200, 88, 40, 255);
pub const SPIRE_ROCK: Color = rgba8(52, 44, 42, 255);
pub const SPIRE_ROCK_LIGHT: Color = rgba8(70, 60, 56, 255);
/// A glowing crack low on a rock spire.
pub const SPIRE_SEAM: Color = rgba8(220, 110, 52, 255);
pub const BONE: Color = rgba8(214, 204, 180, 255);
pub const BONE_DARK: Color = rgba8(176, 164, 140, 255);
pub const BONE_SOCKET: Color = rgba8(40, 34, 30, 255);
/// The painted wing tips, nose and fin of a glider.
pub const GLIDER_TRIM: Color = rgba8(172, 78, 64, 255);
/// A glider's wing ribs and spars.
pub const GLIDER_RIB: Color = rgba8(120, 88, 56, 255);
pub const WARES_SILK_BOLTS: [Color; 3] = [
    rgba8(160, 70, 170, 255),
    rgba8(60, 140, 150, 255),
    rgba8(212, 172, 64, 255),
];
pub const WARES_BREAD: Color = rgba8(196, 140, 66, 255);
pub const WARES_BREAD_DARK: Color = rgba8(180, 120, 56, 255);
pub const WARES_FRUIT: [Color; 3] = [
    rgba8(186, 44, 36, 255),
    rgba8(120, 168, 58, 255),
    rgba8(222, 190, 60, 255),
];
pub const WARES_FISH: Color = rgba8(150, 164, 176, 255);
pub const WARES_FISH_DARK: Color = rgba8(120, 132, 120, 255);
pub const WARES_SPICES: [Color; 4] = [
    rgba8(196, 64, 30, 255),
    rgba8(222, 170, 40, 255),
    rgba8(170, 96, 36, 255),
    rgba8(110, 120, 50, 255),
];
pub const WARES_PELTS: [Color; 3] = [
    rgba8(120, 84, 54, 255),
    rgba8(150, 146, 136, 255),
    rgba8(206, 196, 170, 255),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// (name, colour, highest allowed HSV saturation) for every world colour.
    const WORLD: &[(&str, Color, f32)] = &[
        ("BARK", BARK, 0.65),
        ("STUMP", STUMP, 0.65),
        ("LEAVES", LEAVES, 0.65),
        ("OAK_LEAVES", OAK_LEAVES, 0.65),
        ("WILLOW_LEAVES", WILLOW_LEAVES, 0.65),
        ("DEAD_WOOD", DEAD_WOOD, 0.65),
        ("PINE_NEEDLES", PINE_NEEDLES, 0.65),
        ("SNOW_CAP", SNOW_CAP, 0.65),
        ("TREE_SHADOW", TREE_SHADOW, 0.65),
        ("WOOD", WOOD, 0.65),
        ("STONE", STONE, 0.65),
        ("FISHING_FOAM", FISHING_FOAM, 0.65),
        ("FLAME_OUTER", FLAME_OUTER, 0.8),
        ("FLAME_INNER", FLAME_INNER, 0.8),
        ("FIRE_GLOW", FIRE_GLOW, 0.8),
        ("HEARTH_STONE", HEARTH_STONE, 0.65),
        ("RING_TREE", RING_TREE, 0.65),
        ("RING_OAK", RING_OAK, 0.65),
        ("RING_WILLOW", RING_WILLOW, 0.65),
        ("BRICK", BRICK, 0.65),
        ("MORTAR", MORTAR, 0.65),
        ("HOB", HOB, 0.65),
        ("ANVIL_IRON", ANVIL_IRON, 0.65),
        ("ANVIL_SHADE", ANVIL_SHADE, 0.65),
        ("ANVIL_FACE", ANVIL_FACE, 0.65),
        ("ORE_STONE", ORE_STONE, 0.65),
        ("ORE_STONE_SPENT", ORE_STONE_SPENT, 0.65),
        ("ROCK_SHADOW", ROCK_SHADOW, 0.65),
        ("MOUNTAIN", MOUNTAIN, 0.65),
        ("CLIFF", CLIFF, 0.65),
        ("CRAG_STONE", CRAG_STONE, 0.65),
        ("STANDING_STONE", STANDING_STONE, 0.65),
        ("COPPER_VEIN", COPPER_VEIN, 0.75),
        ("TIN_VEIN", TIN_VEIN, 0.65),
        ("IRON_VEIN", IRON_VEIN, 0.65),
        ("COAL_VEIN", COAL_VEIN, 0.65),
        ("BRASS", BRASS, 0.65),
        ("IRON_DARK", IRON_DARK, 0.65),
        ("ALTAR_STONE", ALTAR_STONE, 0.65),
        ("AIR_ORB", AIR_ORB, 0.65),
        ("HORN", HORN, 0.65),
        ("BEAK", BEAK, 0.75),
        ("EYE_AMBER", EYE_AMBER, 0.7),
        ("EYE_RED", EYE_RED, 0.8),
        ("TROUSERS", TROUSERS, 0.65),
        ("SPIRIT_TREE_BARK", SPIRIT_TREE_BARK, 0.65),
        ("SPIRIT_TREE_LEAVES", SPIRIT_TREE_LEAVES, 0.65),
        ("SPIRIT_TREE_MOUTH", SPIRIT_TREE_MOUTH, 0.65),
        ("FAIRY_RING_MUSHROOM", FAIRY_RING_MUSHROOM, 0.65),
        ("FAIRY_RING_GLOW", FAIRY_RING_GLOW, 0.65),
        ("HERB_PATCH_SOIL", HERB_PATCH_SOIL, 0.65),
        ("CAVE_ROCK", CAVE_ROCK, 0.65),
        ("CAVE_MOUTH", CAVE_MOUTH, 0.65),
        ("OBELISK", OBELISK, 0.65),
        ("OBELISK_GEM", OBELISK_GEM, 0.65),
        ("PORTAL", PORTAL, 0.65),
        ("MINECART", MINECART, 0.65),
        ("GRAVESTONE", GRAVESTONE, 0.65),
        ("GRAVE_EARTH", GRAVE_EARTH, 0.65),
        ("SIGNPOST_POST", SIGNPOST_POST, 0.65),
        ("SIGNPOST_POST_DARK", SIGNPOST_POST_DARK, 0.65),
        ("SIGNPOST_BOARDS[0]", SIGNPOST_BOARDS[0], 0.65),
        ("SIGNPOST_BOARDS[1]", SIGNPOST_BOARDS[1], 0.65),
        ("SIGNPOST_BOARDS[2]", SIGNPOST_BOARDS[2], 0.65),
        ("SIGNPOST_PAINT", SIGNPOST_PAINT, 0.65),
        ("SIGNPOST_STONE", SIGNPOST_STONE, 0.65),
        ("SIGNPOST_STONE_DARK", SIGNPOST_STONE_DARK, 0.65),
        ("HULL_WOOD[0]", HULL_WOOD[0], 0.65),
        ("HULL_WOOD[1]", HULL_WOOD[1], 0.65),
        ("HULL_WOOD[2]", HULL_WOOD[2], 0.65),
        ("HULL_TAR", HULL_TAR, 0.65),
        ("HULL_PAINT[0]", HULL_PAINT[0], 0.65),
        ("HULL_PAINT[1]", HULL_PAINT[1], 0.65),
        ("HULL_PAINT[2]", HULL_PAINT[2], 0.65),
        ("HULL_PAINT[3]", HULL_PAINT[3], 0.65),
        ("DECK", DECK, 0.65),
        ("DECK_SEAM", DECK_SEAM, 0.65),
        ("SAIL_PATCH", SAIL_PATCH, 0.65),
        ("ROPE", ROPE, 0.65),
        ("CARGO_CRATE", CARGO_CRATE, 0.65),
        ("CARGO_BARREL", CARGO_BARREL, 0.65),
        ("LANTERN_GLASS", LANTERN_GLASS, 0.75),
        ("GLIDER_TRIM", GLIDER_TRIM, 0.65),
        ("ARENA_SKY_VOLCANIC", ARENA_SKY_VOLCANIC, 0.65),
        ("ARENA_SKY_TOMB", ARENA_SKY_TOMB, 0.65),
        ("ARENA_SKY_CRATER", ARENA_SKY_CRATER, 0.65),
        ("SARCOPHAGUS_STONE", SARCOPHAGUS_STONE, 0.65),
        ("SARCOPHAGUS_LID", SARCOPHAGUS_LID, 0.65),
        ("SARCOPHAGUS_DARK", SARCOPHAGUS_DARK, 0.65),
        ("PILLAR_STONE", PILLAR_STONE, 0.65),
        ("PILLAR_STONE_DARK", PILLAR_STONE_DARK, 0.65),
        ("BRAZIER_COALS", BRAZIER_COALS, 0.8),
        ("SPIRE_ROCK", SPIRE_ROCK, 0.65),
        ("SPIRE_ROCK_LIGHT", SPIRE_ROCK_LIGHT, 0.65),
        ("SPIRE_SEAM", SPIRE_SEAM, 0.8),
        ("BONE", BONE, 0.65),
        ("BONE_DARK", BONE_DARK, 0.65),
        ("BONE_SOCKET", BONE_SOCKET, 0.65),
        ("GLIDER_RIB", GLIDER_RIB, 0.65),
        ("CRYPT_CHEST", CRYPT_CHEST, 0.65),
        ("EMBER_PIT_RIM", EMBER_PIT_RIM, 0.65),
        ("KEEP_DOOR", KEEP_DOOR, 0.65),
        ("HOUSE_DOOR", HOUSE_DOOR, 0.65),
        ("TOLL_GATE", TOLL_GATE, 0.65),
        ("BOX_TRAP", BOX_TRAP, 0.65),
        ("BOX_TRAP_LID", BOX_TRAP_LID, 0.65),
        ("BOX_TRAP_STICK", BOX_TRAP_STICK, 0.65),
        ("BOX_TRAP_LID_SHUT", BOX_TRAP_LID_SHUT, 0.65),
        ("BOX_TRAP_CATCH", BOX_TRAP_CATCH, 0.65),
        ("PLOT_BOARD", PLOT_BOARD, 0.65),
        ("SAWHORSE_LEG", SAWHORSE_LEG, 0.65),
        ("TABLE_TOP", TABLE_TOP, 0.65),
        ("TABLE_LEG", TABLE_LEG, 0.65),
        ("STANDARD_POLE", STANDARD_POLE, 0.65),
        ("SAIL", SAIL, 0.65),
        ("GLIDER_WING", GLIDER_WING, 0.65),
        ("CANOE_INSIDE", CANOE_INSIDE, 0.65),
        ("WELL_WOOD", WELL_WOOD, 0.65),
        ("WELL_WOOD_DARK", WELL_WOOD_DARK, 0.65),
        ("WELL_ROPE", WELL_ROPE, 0.65),
        ("WELL_IRON", WELL_IRON, 0.65),
        ("WELL_WATER_DEEP", WELL_WATER_DEEP, 0.65),
        ("GRASS", GRASS, 0.65),
        ("DIRT_PATH", DIRT_PATH, 0.65),
        ("STONE_FLOOR", STONE_FLOOR, 0.65),
        ("SAND", SAND, 0.65),
        ("BRIDGE", BRIDGE, 0.65),
        ("BRIDGE_PLANK", BRIDGE_PLANK, 0.65),
        ("BRIDGE_BEAM", BRIDGE_BEAM, 0.65),
        ("BRIDGE_POST", BRIDGE_POST, 0.65),
        ("BRIDGE_RAIL", BRIDGE_RAIL, 0.65),
        ("WATER_BED", WATER_BED, 0.65),
        ("WATER_SHALLOW", WATER_SHALLOW, 0.65),
        ("CASTLE_WALL", CASTLE_WALL, 0.65),
        ("BLIGHT_ASH", BLIGHT_ASH, 0.65),
        ("BLIGHT_DITCH", BLIGHT_DITCH, 0.65),
        ("DITCH_BANK", DITCH_BANK, 0.65),
        ("ASH_STONE", ASH_STONE, 0.65),
        ("DEAD_TUFT", DEAD_TUFT, 0.65),
        ("DARK_GRASS", DARK_GRASS, 0.65),
        ("SWAMP", SWAMP, 0.65),
        ("WHEAT", WHEAT, 0.65),
        ("WHEAT_GROUND", WHEAT_GROUND, 0.65),
        ("WOOD_FLOOR", WOOD_FLOOR, 0.65),
        ("ROCK", ROCK, 0.65),
        ("HOUSE_WALL", HOUSE_WALL, 0.65),
        ("ROOF_SLATE", ROOF_SLATE, 0.65),
        ("ROOF_SLATE_RIDGE", ROOF_SLATE_RIDGE, 0.65),
        ("ROOF_STONE", ROOF_STONE, 0.65),
        ("FENCE", FENCE, 0.65),
        ("SNOW", SNOW, 0.65),
        ("CAVE_FLOOR", CAVE_FLOOR, 0.65),
        ("CAVE_WALL", CAVE_WALL, 0.65),
        ("SKY", SKY, 0.65),
        ("DUNGEON_DARK", DUNGEON_DARK, 0.65),
        ("COW_PATCH", COW_PATCH, 0.65),
        ("COW_MUZZLE", COW_MUZZLE, 0.65),
        ("SHEEP_WOOL", SHEEP_WOOL, 0.65),
        ("SHEEP_FACE", SHEEP_FACE, 0.65),
        ("NPC_IRON", NPC_IRON, 0.65),
        ("MORVANE_AXE", MORVANE_AXE, 0.65),
        ("ULRICH_FLAIL", ULRICH_FLAIL, 0.65),
        ("SKELETON_SWORD", SKELETON_SWORD, 0.65),
        ("GIANT_CLUB", GIANT_CLUB, 0.65),
        ("PLAYER_SHIRT", PLAYER_SHIRT, 0.65),
        ("PLAYER_LEGS", PLAYER_LEGS, 0.65),
        ("PLAYER_SKIN", PLAYER_SKIN, 0.65),
        ("NPC_HAIR", NPC_HAIR, 0.65),
        ("DARK_CLOTH", DARK_CLOTH, 0.65),
        ("EYE_SOCKET", EYE_SOCKET, 0.65),
        ("TOOTH", TOOTH, 0.65),
        ("WELL_STONES[0][0]", WELL_STONES[0][0], 0.65),
        ("WELL_STONES[0][1]", WELL_STONES[0][1], 0.65),
        ("WELL_STONES[1][0]", WELL_STONES[1][0], 0.65),
        ("WELL_STONES[1][1]", WELL_STONES[1][1], 0.65),
        ("WELL_STONES[2][0]", WELL_STONES[2][0], 0.65),
        ("WELL_STONES[2][1]", WELL_STONES[2][1], 0.65),
        ("WELL_ROOFS[0]", WELL_ROOFS[0], 0.65),
        ("WELL_ROOFS[1]", WELL_ROOFS[1], 0.65),
        ("WELL_ROOFS[2]", WELL_ROOFS[2], 0.65),
        ("GOBLIN_RAGS[0]", GOBLIN_RAGS[0], 0.65),
        ("GOBLIN_RAGS[1]", GOBLIN_RAGS[1], 0.65),
        ("GOBLIN_RAGS[2]", GOBLIN_RAGS[2], 0.65),
    ];

    fn saturation(c: Color) -> f32 {
        let max = c.r.max(c.g).max(c.b);
        let min = c.r.min(c.g).min(c.b);
        if max == 0.0 { 0.0 } else { (max - min) / max }
    }

    fn luminance(c: Color) -> f32 {
        0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
    }

    #[test]
    fn every_region_builds_in_its_own_muted_colours() {
        use driftmoor_core::worldgen::style::Style::*;
        let styles = [
            Heartland,
            WhiteKingdom,
            Westland,
            Fjord,
            Desert,
            Haunted,
            Elven,
            Jungle,
            Blight,
            Dwarven,
        ];
        for (i, &a) in styles.iter().enumerate() {
            let la = style_look(a);
            // Roofs may be a little richer (the red clay tiles are).
            for (c, max_sat) in [(la.wall, 0.65), (la.roof, 0.8)] {
                assert!(saturation(c) <= max_sat, "{a:?} {c:?}");
                assert!(c.r.max(c.g).max(c.b) <= 0.95, "{a:?} {c:?}");
            }
            assert!(la.ground_tint.iter().all(|t| (0.85..=1.1).contains(t)));
            for &b in &styles[i + 1..] {
                let lb = style_look(b);
                let d =
                    |x: Color, y: Color| (x.r - y.r).abs() + (x.g - y.g).abs() + (x.b - y.b).abs();
                assert!(
                    d(la.wall, lb.wall) + d(la.roof, lb.roof) > 0.15,
                    "{a:?} and {b:?} look alike"
                );
            }
        }
    }

    /// The kingdoms (#295) build differently, not only in other colours: no two share their
    /// wall finish, roof covering and roof form all at once.
    #[test]
    fn every_kingdom_builds_its_own_way() {
        use driftmoor_core::worldgen::style::Style::*;
        let kingdoms = [
            Heartland,
            WhiteKingdom,
            Westland,
            Fjord,
            Desert,
            Haunted,
            Elven,
            Jungle,
            Blight,
            Dwarven,
        ];
        let ways: std::collections::HashSet<_> = kingdoms
            .iter()
            .map(|&k| {
                let l = style_look(k);
                (l.finish, l.roof_kind, l.hipped)
            })
            .collect();
        assert_eq!(ways.len(), kingdoms.len());
        // Desert houses hang a curtain in the doorway, the rest a wooden door.
        // https://oldschool.runescape.wiki/w/Door
        for k in kingdoms {
            assert_eq!(style_look(k).curtained, k == Desert, "{k:?}");
        }
    }

    #[test]
    fn world_colours_are_muted_earth_tones() {
        for &(name, c, max_sat) in WORLD {
            let s = saturation(c);
            assert!(s <= max_sat, "{name} saturation {s:.2} > {max_sat}");
            let top = c.r.max(c.g).max(c.b);
            assert!(top <= 0.95, "{name} channel {top:.2} is too bright");
        }
    }

    #[test]
    fn trees_and_fishing_spots_stand_out_from_the_ground() {
        use crate::render::terrain::terrain_color;
        use crate::world::Terrain;
        let ground = terrain_color;
        let differs = |name: &str, c: Color, t: Terrain| {
            let d = (luminance(c) - luminance(ground(t))).abs();
            assert!(d >= 0.04, "{name} is too close to {t:?} ({d:.3})");
        };
        // Normal trees and oaks grow on grass and, thickest, on dark grass (worldgen decorate).
        for (name, leaves) in [("LEAVES", LEAVES), ("OAK_LEAVES", OAK_LEAVES)] {
            differs(name, leaves, Terrain::Grass);
            differs(name, leaves, Terrain::DarkGrass);
        }
        // Willows grow in swamps and in groves on grass.
        differs("WILLOW_LEAVES", WILLOW_LEAVES, Terrain::Swamp);
        differs("WILLOW_LEAVES", WILLOW_LEAVES, Terrain::Grass);
        // Pines grow in snow; dead trees on ash, dark grass and sand.
        differs("PINE_NEEDLES", PINE_NEEDLES, Terrain::Snow);
        for t in [Terrain::BlightAsh, Terrain::DarkGrass, Terrain::Sand] {
            differs("DEAD_WOOD", DEAD_WOOD, t);
        }
        assert!(luminance(FISHING_FOAM) > luminance(ground(Terrain::Water)) + 0.3);
        // A stump's cut face reads against the grass it stands on.
        for (name, ring) in [
            ("RING_TREE", RING_TREE),
            ("RING_OAK", RING_OAK),
            ("RING_WILLOW", RING_WILLOW),
        ] {
            differs(name, ring, Terrain::Grass);
            differs(name, ring, Terrain::Swamp);
        }
        assert!(
            luminance(BARK) < luminance(ground(Terrain::Grass)),
            "trunks read darker than grass"
        );
    }

    /// The files that draw the world, scanned for colours that bypass this palette (their
    /// own test modules are not scanned: see `drawing_code`).
    const WORLD_FILES: &[(&str, &str)] = &[
        ("render/objects.rs", include_str!("objects.rs")),
        ("render/market_stalls.rs", include_str!("market_stalls.rs")),
        ("render/signposts.rs", include_str!("signposts.rs")),
        ("render/vessels.rs", include_str!("vessels.rs")),
        ("render/arenas.rs", include_str!("arenas.rs")),
        ("render/prop_mesh.rs", include_str!("prop_mesh.rs")),
        ("render/terrain.rs", include_str!("terrain.rs")),
        ("render/walls.rs", include_str!("walls.rs")),
        ("render/wall_finish.rs", include_str!("wall_finish.rs")),
        ("render/roofs.rs", include_str!("roofs.rs")),
        ("render/actors.rs", include_str!("actors.rs")),
        ("render/effects.rs", include_str!("effects.rs")),
        ("render/markers.rs", include_str!("markers.rs")),
        ("render/scene.rs", include_str!("scene.rs")),
        (
            "render/water_features.rs",
            include_str!("water_features.rs"),
        ),
        ("render/rocks.rs", include_str!("rocks.rs")),
        ("render/deadland.rs", include_str!("deadland.rs")),
        ("render/lit.rs", include_str!("lit.rs")),
        (
            "assets/creature_models.rs",
            include_str!("../assets/creature_models.rs"),
        ),
        ("assets/bodies.rs", include_str!("../assets/bodies.rs")),
        (
            "assets/appearance.rs",
            include_str!("../assets/appearance.rs"),
        ),
    ];

    /// A world file's source without its test module, whose made-up colours draw nothing.
    /// Matches `\n` and `\r\n` line ends, since Windows checkouts may use either.
    fn drawing_code(src: &str) -> &str {
        let cut = src.match_indices("#[cfg(test)]").find(|&(i, m)| {
            let rest = src[i + m.len()..].trim_start_matches('\r');
            rest.starts_with("\nmod tests")
        });
        cut.map_or(src, |(i, _)| &src[..i])
    }

    #[test]
    fn drawing_code_cuts_the_tests_with_either_line_end() {
        for nl in ["\n", "\r\n"] {
            let src = format!("fn a() {{}}{nl}#[cfg(test)]{nl}mod tests {{}}{nl}");
            assert_eq!(drawing_code(&src).trim_end(), "fn a() {}");
        }
    }

    /// Raw macroquad colour constants are placeholders; world drawing uses this palette.
    #[test]
    fn world_drawing_uses_the_palette_not_raw_constants() {
        const RAW: &[&str] = &[
            "DARKGREEN",
            "GREEN",
            "LIME",
            "SKYBLUE",
            "BLUE",
            "DARKBLUE",
            "ORANGE",
            "YELLOW",
            "GOLD",
            "BROWN",
            "DARKBROWN",
            "RED",
            "MAROON",
            "PURPLE",
            "VIOLET",
            "MAGENTA",
            "PINK",
            "BEIGE",
            "GRAY",
            "DARKGRAY",
            "LIGHTGRAY",
            "DARKPURPLE",
        ];
        for &(file, src) in WORLD_FILES {
            for (n, line) in drawing_code(src).lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                for word in code.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_')) {
                    assert!(
                        !RAW.contains(&word),
                        "{file}:{}: raw colour {word}; add a named colour to render/palette.rs",
                        n + 1
                    );
                }
            }
        }
    }

    /// World drawing names its colours here instead of writing them inline. A colour
    /// worked out from others (a shade, a blend, a fade) is marked `// palette: computed`
    /// on the line before; the marked lines per file are counted, so a new one is a
    /// deliberate choice.
    #[test]
    fn world_drawing_has_no_inline_colour_literals() {
        const MARKER: &str = "// palette: computed";
        const COMPUTED: &[(&str, usize)] = &[
            ("render/objects.rs", 1),
            ("render/terrain.rs", 4),
            ("render/actors.rs", 2),
            ("render/water_features.rs", 1),
            ("render/rocks.rs", 2),
            ("render/lit.rs", 4),
            ("assets/creature_models.rs", 1),
            ("assets/bodies.rs", 1),
            ("assets/appearance.rs", 2),
        ];
        /// Whether `code` builds a colour: `Color::new(`, `from_rgba(`, or a bare `rgb(` or
        /// `rgba(` call (`pal::rgb(` turns stored appearance data into a colour, so it is fine).
        fn builds_colour(code: &str) -> bool {
            if code.contains("Color::new(") || code.contains("from_rgba(") {
                return true;
            }
            ["rgb(", "rgba("].iter().any(|pat| {
                code.match_indices(pat).any(|(i, _)| {
                    let before = code[..i].chars().next_back();
                    !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == ':')
                })
            })
        }
        for &(file, src) in WORLD_FILES {
            let mut marked = 0;
            let mut prev = "";
            for (n, line) in drawing_code(src).lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                if builds_colour(code) {
                    assert!(
                        prev.trim_start().starts_with(MARKER),
                        "{file}:{}: inline colour; add a named colour to render/palette.rs",
                        n + 1
                    );
                    marked += 1;
                }
                prev = line;
            }
            let allowed = COMPUTED.iter().find(|c| c.0 == file).map_or(0, |c| c.1);
            assert_eq!(marked, allowed, "{file}: computed colours marked");
        }
    }
}
