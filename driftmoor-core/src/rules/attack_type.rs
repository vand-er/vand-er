//! Melee attack types. Each combat style of a weapon attacks with stab, slash or crush; the
//! attack roll uses the attacker's bonus for that type and the target's defence against it.
//! https://oldschool.runescape.wiki/w/Attack_types
//! https://oldschool.runescape.wiki/w/Combat_Options

use crate::items::EquipmentBonus;
use crate::types::{CombatStyle, ItemId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeleeType {
    Stab,
    Slash,
    Crush,
}

impl MeleeType {
    pub fn name(self) -> &'static str {
        match self {
            MeleeType::Stab => "Stab",
            MeleeType::Slash => "Slash",
            MeleeType::Crush => "Crush",
        }
    }
}

/// The weapon families, each with its own style-to-type table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Category {
    Unarmed,
    SlashSword,
    StabSword,
    Whip,
    TwoHandedSword,
    Axe,
    Blunt,
    Spear,
    Pickaxe,
}

fn category(weapon: Option<ItemId>) -> Category {
    use ItemId as I;
    match weapon {
        None => Category::Unarmed,
        Some(
            I::IronScimitar
            | I::SteelScimitar
            | I::CobaltScimitar
            | I::OrichalcumScimitar
            | I::StarmetalScimitar,
        ) => Category::SlashSword,
        Some(I::BronzeSword | I::VenomfangDagger) => Category::StabSword,
        Some(I::VoidlashWhip) => Category::Whip,
        Some(I::WarlordGreatsword) => Category::TwoHandedSword,
        Some(I::MorvanesGreataxe | I::BronzeAxe | I::StarmetalAxe) => Category::Axe,
        Some(I::UlrichsFlail | I::Baguette | I::GlimmerStaff) => Category::Blunt,
        Some(I::KessasWarspear) => Category::Spear,
        Some(I::BronzePickaxe | I::StarmetalPickaxe) => Category::Pickaxe,
        Some(_) => Category::Unarmed,
    }
}

/// The attack type of a weapon in a combat style. Every weapon here offers all four styles,
/// so a style the OSRS weapon lacks takes the family's nearest option (the third option for
/// Controlled, the first for the rest).
pub fn weapon_melee_type(weapon: Option<ItemId>, style: CombatStyle) -> MeleeType {
    use CombatStyle::*;
    use MeleeType::*;
    // (Accurate, Aggressive, Controlled, Defensive)
    let table = match category(weapon) {
        // Punch, kick, block.
        Category::Unarmed => [Crush, Crush, Crush, Crush],
        // Chop, slash, lunge, block.
        Category::SlashSword => [Slash, Slash, Stab, Slash],
        // Stab, lunge, slash, block.
        Category::StabSword => [Stab, Stab, Slash, Stab],
        // Flick, lash, deflect.
        Category::Whip => [Slash, Slash, Slash, Slash],
        // Chop, slash, smash, block.
        Category::TwoHandedSword => [Slash, Slash, Crush, Slash],
        // Chop, hack, smash, block.
        Category::Axe => [Slash, Slash, Crush, Slash],
        // Pound, pummel, block.
        Category::Blunt => [Crush, Crush, Crush, Crush],
        // Lunge, swipe, pound, block.
        Category::Spear => [Stab, Slash, Crush, Stab],
        // Spike, impale, smash, block.
        Category::Pickaxe => [Stab, Stab, Crush, Stab],
    };
    table[match style {
        Accurate => 0,
        Aggressive => 1,
        Controlled => 2,
        Defensive => 3,
    }]
}

/// Whether the weapon shoots instead of striking.
pub fn is_ranged_weapon(weapon: Option<ItemId>) -> bool {
    weapon == Some(ItemId::Shortbow)
}

/// The style buttons a weapon offers, as (style slot, button name), in button order. Bows
/// use the Accurate, Aggressive and Defensive slots for Accurate, Rapid and Longrange.
/// https://oldschool.runescape.wiki/w/Combat_Options
pub fn style_buttons(weapon: Option<ItemId>) -> Vec<(CombatStyle, &'static str)> {
    use CombatStyle::*;
    if is_ranged_weapon(weapon) {
        return vec![
            (Accurate, "Accurate"),
            (Aggressive, "Rapid"),
            (Defensive, "Longrange"),
        ];
    }
    match category(weapon) {
        Category::Unarmed => vec![
            (Accurate, "Punch"),
            (Aggressive, "Kick"),
            (Defensive, "Block"),
        ],
        Category::SlashSword => vec![
            (Accurate, "Chop"),
            (Aggressive, "Slash"),
            (Controlled, "Lunge"),
            (Defensive, "Block"),
        ],
        Category::StabSword => vec![
            (Accurate, "Stab"),
            (Aggressive, "Lunge"),
            (Controlled, "Slash"),
            (Defensive, "Block"),
        ],
        Category::Whip => vec![
            (Accurate, "Flick"),
            (Controlled, "Lash"),
            (Defensive, "Deflect"),
        ],
        Category::TwoHandedSword => vec![
            (Accurate, "Chop"),
            (Aggressive, "Slash"),
            (Controlled, "Smash"),
            (Defensive, "Block"),
        ],
        Category::Axe => vec![
            (Accurate, "Chop"),
            (Aggressive, "Hack"),
            (Controlled, "Smash"),
            (Defensive, "Block"),
        ],
        Category::Blunt => vec![
            (Accurate, "Pound"),
            (Aggressive, "Pummel"),
            (Defensive, "Block"),
        ],
        Category::Spear => vec![
            (Accurate, "Lunge"),
            (Aggressive, "Swipe"),
            (Controlled, "Pound"),
            (Defensive, "Block"),
        ],
        Category::Pickaxe => vec![
            (Accurate, "Spike"),
            (Aggressive, "Impale"),
            (Controlled, "Smash"),
            (Defensive, "Block"),
        ],
    }
}

/// How a style slot trains and boosts on this weapon. Only some weapons have a true
/// Controlled style: on the others the third button is a second aggressive attack, and a
/// slot the weapon lacks falls back to its nearest option. Every spear style is
/// Controlled. For bows the slot is returned as is (Accurate, Rapid, Longrange).
pub fn effective_style(weapon: Option<ItemId>, style: CombatStyle) -> CombatStyle {
    use CombatStyle::*;
    if is_ranged_weapon(weapon) {
        return if style == Controlled { Accurate } else { style };
    }
    match (category(weapon), style) {
        (Category::Spear, Accurate | Aggressive | Controlled) => Controlled,
        (Category::Whip, Aggressive) => Controlled,
        (Category::SlashSword | Category::Whip | Category::Spear, s) => s,
        (_, Controlled) => Aggressive,
        (_, s) => s,
    }
}

impl EquipmentBonus {
    pub fn attack_bonus(&self, t: MeleeType) -> i32 {
        match t {
            MeleeType::Stab => self.attack_stab,
            MeleeType::Slash => self.attack_slash,
            MeleeType::Crush => self.attack_crush,
        }
    }

    pub fn defence_bonus(&self, t: MeleeType) -> i32 {
        match t {
            MeleeType::Stab => self.defence_stab,
            MeleeType::Slash => self.defence_slash,
            MeleeType::Crush => self.defence_crush,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_some_weapons_have_controlled() {
        let has_controlled = |w| {
            style_buttons(w)
                .iter()
                .any(|&(s, _)| effective_style(w, s) == CombatStyle::Controlled)
        };
        assert!(has_controlled(Some(ItemId::SteelScimitar)));
        assert!(has_controlled(Some(ItemId::VoidlashWhip)));
        assert!(!has_controlled(None));
        assert!(!has_controlled(Some(ItemId::WarlordGreatsword)));
        assert!(!has_controlled(Some(ItemId::Shortbow)));
        // The greatsword's Smash is a second aggressive attack.
        assert_eq!(
            effective_style(Some(ItemId::WarlordGreatsword), CombatStyle::Controlled),
            CombatStyle::Aggressive
        );
        let bow: Vec<&str> = style_buttons(Some(ItemId::Shortbow))
            .iter()
            .map(|b| b.1)
            .collect();
        assert_eq!(bow, ["Accurate", "Rapid", "Longrange"]);
    }

    #[test]
    fn scimitar_lunge_stabs() {
        // The wiki's slash sword table: chop/slash/block are slash, lunge is stab.
        let s = Some(ItemId::SteelScimitar);
        assert_eq!(
            weapon_melee_type(s, CombatStyle::Accurate),
            MeleeType::Slash
        );
        assert_eq!(
            weapon_melee_type(s, CombatStyle::Aggressive),
            MeleeType::Slash
        );
        assert_eq!(
            weapon_melee_type(s, CombatStyle::Controlled),
            MeleeType::Stab
        );
        assert_eq!(
            weapon_melee_type(s, CombatStyle::Defensive),
            MeleeType::Slash
        );
    }

    #[test]
    fn fists_crush_and_spears_do_all_three() {
        for style in [
            CombatStyle::Accurate,
            CombatStyle::Aggressive,
            CombatStyle::Controlled,
            CombatStyle::Defensive,
        ] {
            assert_eq!(weapon_melee_type(None, style), MeleeType::Crush);
        }
        let spear = Some(ItemId::KessasWarspear);
        assert_eq!(
            weapon_melee_type(spear, CombatStyle::Accurate),
            MeleeType::Stab
        );
        assert_eq!(
            weapon_melee_type(spear, CombatStyle::Aggressive),
            MeleeType::Slash
        );
        assert_eq!(
            weapon_melee_type(spear, CombatStyle::Controlled),
            MeleeType::Crush
        );
    }
}
