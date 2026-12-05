//! Colours for things in the world. The simulation names things (an item, a creature);
//! this file says what colour they are drawn in. See docs/adr/0001.

use crate::combat::NpcKind;
use crate::types::{ItemId, Rgb};
use driftmoor_core::appearance as look;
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
    rgba8(230, 190, 155, 255),
    rgba8(205, 155, 115, 255),
    rgba8(172, 122, 86, 255),
    rgba8(132, 88, 60, 255),
    rgba8(96, 64, 44, 255),
];
/// Black, browns, auburn, ginger, straw, ash, grey and white.
pub const HAIR: [Color; look::HAIR_COLOURS as usize] = [
    rgba8(32, 27, 24, 255),
    rgba8(62, 42, 26, 255),
    rgba8(95, 62, 32, 255),
    rgba8(132, 58, 30, 255),
    rgba8(184, 98, 42, 255),
    rgba8(204, 172, 98, 255),
    rgba8(146, 136, 116, 255),
    rgba8(170, 170, 166, 255),
    rgba8(226, 222, 212, 255),
];
/// Dyed wool: green, blue, red, mustard, purple, teal, brown, grey, undyed and black.
pub const TOPS: [Color; look::TOP_COLOURS as usize] = [
    rgba8(45, 95, 50, 255),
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
    rgba8(75, 55, 40, 255),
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
/// The outline round the tile the player is walking to.
pub const FX_PATH_MARKER: Color = colors::YELLOW;

// Overhead health bar (interface, not world art).

/// The empty part of an overhead health bar.
pub const UI_HP_BAR_BACK: Color = colors::RED;
/// The filled part of an overhead health bar.
pub const UI_HP_BAR_FILL: Color = colors::GREEN;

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
        let ground = |t| terrain_color(t, 0.0);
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
        let files = [
            ("render/objects.rs", include_str!("objects.rs")),
            ("render/terrain.rs", include_str!("terrain.rs")),
            ("render/actors.rs", include_str!("actors.rs")),
            ("render/effects.rs", include_str!("effects.rs")),
            ("render/markers.rs", include_str!("markers.rs")),
            ("render/scene.rs", include_str!("scene.rs")),
            (
                "assets/creature_models.rs",
                include_str!("../assets/creature_models.rs"),
            ),
        ];
        for (file, src) in files {
            for (n, line) in src.lines().enumerate() {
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
}
