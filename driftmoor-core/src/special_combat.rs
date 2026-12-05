use crate::combat::{Npc, calculate_melee_hit};
use crate::items::{Equipment, Inventory};
use crate::projectiles::{Projectile, ProjectileKind};
use crate::rng::gen_range;
use crate::rules::accuracy;
use crate::rules::attack_type::MeleeType;
use crate::types::{
    ActivePrayers, CombatStyle, EquipSlot, HitSplat, ItemId, SkillSet, SplatKind, TilePos,
};
use serde::{Deserialize, Serialize};

/// How long Frost Storm holds a monster in place.
pub const FROST_STORM_FREEZE_TICKS: u8 = 32;

/// Ticks between special attack restores (10% each).
pub const SPEC_REGEN_TICKS: u8 = 50;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialState {
    pub spec_energy: u8, // 0..=100
    pub spec_armed: bool,
    pub regen_tick_counter: u8,
    /// The player's poison.
    pub poison: crate::rules::poison::Poison,
}

impl Default for SpecialState {
    fn default() -> Self {
        Self {
            spec_energy: 100,
            spec_armed: false,
            regen_tick_counter: 0,
            poison: Default::default(),
        }
    }
}

impl SpecialState {
    pub fn tick(&mut self) -> Option<u32> {
        self.regen_tick_counter += 1;
        if self.regen_tick_counter >= SPEC_REGEN_TICKS {
            self.regen_tick_counter = 0;
            if self.spec_energy < 100 {
                self.spec_energy = (self.spec_energy + 10).min(100);
            }
        }

        self.poison.tick()
    }

    pub fn weapon_spec_cost(weapon: Option<ItemId>) -> Option<(u8, &'static str)> {
        match weapon {
            Some(ItemId::VenomfangDagger) => Some((25, "Twin Fang (2x Hit + Poison)")),
            Some(ItemId::VoidlashWhip) => Some((50, "Lash (+25% Acc)")),
            Some(ItemId::WarlordGreatsword) => Some((50, "Earthsplitter (2x Max Hit)")),
            Some(ItemId::StarmetalScimitar) => Some((55, "Rend")),
            _ => None,
        }
    }

    /// What the worn weapon's special attack does, for its tooltip.
    pub fn spec_description(weapon: Option<ItemId>) -> Option<String> {
        let (cost, name) = Self::weapon_spec_cost(weapon)?;
        let name = name.split(" (").next().unwrap_or(name);
        let what = match weapon? {
            ItemId::VenomfangDagger => "Two hits, each 15% harder, and poison if either lands.",
            ItemId::VoidlashWhip => "Rolls to hit twice and keeps the better hit.",
            ItemId::WarlordGreatsword => "One hit 35% harder.",
            _ => "One hit 20% harder.",
        };
        Some(format!("{name}\n{what}\nCost: {cost}% special energy"))
    }

    /// Executes an armed special attack if the equipped weapon has one and enough spec energy is available.
    /// Returns Some((total_damage, message)) if a special attack fired.
    #[allow(clippy::too_many_arguments)]
    pub fn try_fire_melee_spec(
        &mut self,
        skills: &SkillSet,
        equipment: &Equipment,
        style: CombatStyle,
        attack_type: MeleeType,
        prayers: &ActivePrayers,
        target_def_level: u32,
        target_def_bonus: i32,
        hitsplats_out: &mut Vec<HitSplat>,
    ) -> Option<(u32, String)> {
        if !self.spec_armed {
            return None;
        }
        self.spec_armed = false;
        let weapon = equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id);
        let (cost, spec_name) = Self::weapon_spec_cost(weapon)?;
        if self.spec_energy < cost {
            return None;
        }
        self.spec_energy -= cost;
        let bonus = equipment.total_bonuses();

        match weapon {
            Some(ItemId::VenomfangDagger) => {
                // Authentic Venomfang double-hit special attack
                let d1 = calculate_melee_hit(
                    skills,
                    &bonus,
                    style,
                    attack_type,
                    prayers,
                    target_def_level,
                    target_def_bonus,
                    false,
                );
                let d2 = calculate_melee_hit(
                    skills,
                    &bonus,
                    style,
                    attack_type,
                    prayers,
                    target_def_level,
                    target_def_bonus,
                    false,
                );
                let hit1 = ((d1 as f32) * 1.15).ceil() as u32;
                let hit2 = ((d2 as f32) * 1.15).ceil() as u32;
                hitsplats_out.push(HitSplat {
                    damage: hit1,
                    ticks_remaining: 3,
                    kind: SplatKind::Damage,
                });
                hitsplats_out.push(HitSplat {
                    damage: hit2,
                    ticks_remaining: 3,
                    kind: SplatKind::Damage,
                });
                // The poison itself is applied by the caller, and only when the spec lands.
                let poison = if hit1 + hit2 > 0 { 6 } else { 0 };
                Some((
                    hit1 + hit2,
                    format!(
                        "Special Attack ({}): {} + {} (poison {})!",
                        spec_name, hit1, hit2, poison
                    ),
                ))
            }
            Some(ItemId::VoidlashWhip) => {
                // Lash: two accuracy rolls, keep the better one.
                let roll = || {
                    calculate_melee_hit(
                        skills,
                        &bonus,
                        style,
                        attack_type,
                        prayers,
                        target_def_level,
                        target_def_bonus,
                        false,
                    )
                };
                let hit = roll().max(roll());
                hitsplats_out.push(HitSplat {
                    damage: hit,
                    ticks_remaining: 3,
                    kind: SplatKind::Damage,
                });
                Some((
                    hit,
                    format!("Special Attack ({}): {} damage!", spec_name, hit),
                ))
            }
            Some(ItemId::WarlordGreatsword) => {
                let base = calculate_melee_hit(
                    skills,
                    &bonus,
                    style,
                    attack_type,
                    prayers,
                    target_def_level,
                    target_def_bonus,
                    false,
                );
                let hit = ((base as f32) * 1.35).ceil() as u32;
                hitsplats_out.push(HitSplat {
                    damage: hit,
                    ticks_remaining: 3,
                    kind: SplatKind::Damage,
                });
                Some((
                    hit,
                    format!("Special Attack ({}): {} damage!", spec_name, hit),
                ))
            }
            _ => {
                let base = calculate_melee_hit(
                    skills,
                    &bonus,
                    style,
                    attack_type,
                    prayers,
                    target_def_level,
                    target_def_bonus,
                    false,
                );
                let hit = ((base as f32) * 1.20).ceil() as u32;
                hitsplats_out.push(HitSplat {
                    damage: hit,
                    ticks_remaining: 3,
                    kind: SplatKind::Damage,
                });
                Some((
                    hit,
                    format!("Special Attack ({}): {} damage!", spec_name, hit),
                ))
            }
        }
    }
}

/// Casts Elder Arcana Frost Storm (3x3 around the target, max hit 30) or Crimson Drain (one
/// target, heals 25% of the damage) at `npcs[primary_idx]`. Each target rolls accuracy against
/// `attack_roll`; a miss splashes. Returns (damage, heal, message, whether the main target
/// was hit).
pub fn cast_ancient_spell(
    is_ice_barrage: bool,
    player_pos: TilePos,
    primary_idx: usize,
    attack_roll: u32,
    inv: &mut Inventory,
    npcs: &mut [Npc],
    projectiles: &mut Vec<Projectile>,
) -> Result<(u32, u32, String, bool), &'static str> {
    if is_ice_barrage {
        if inv.count(ItemId::DeathRune) < 4
            || inv.count(ItemId::BloodRune) < 2
            || inv.count(ItemId::WaterRune) < 6
        {
            return Err("Frost Storm requires 4 Death runes, 2 Blood runes, and 6 Water runes.");
        }
    } else if inv.count(ItemId::DeathRune) < 2 || inv.count(ItemId::BloodRune) < 4 {
        return Err("Crimson Drain requires 2 Death runes and 4 Blood runes.");
    }

    if is_ice_barrage {
        inv.remove_amount(ItemId::DeathRune, 4);
        inv.remove_amount(ItemId::BloodRune, 2);
        inv.remove_amount(ItemId::WaterRune, 6);
    } else {
        inv.remove_amount(ItemId::DeathRune, 2);
        inv.remove_amount(ItemId::BloodRune, 4);
    }

    let center = npcs[primary_idx].pos;
    let proj_kind = if is_ice_barrage {
        ProjectileKind::FrostStorm
    } else {
        ProjectileKind::CrimsonDrain
    };
    projectiles.push(Projectile::new(proj_kind, player_pos, center));

    let mut total_dmg = 0u32;
    let mut primary_hit = false;
    for (idx, npc) in npcs.iter_mut().enumerate() {
        if !npc.is_alive() || !npc.kind.stats().attackable {
            continue;
        }
        let in_aoe = if is_ice_barrage {
            npc.pos.chebyshev_distance(center) <= 1
        } else {
            idx == primary_idx
        };
        if in_aoe {
            let stats = npc.kind.stats();
            let defence = accuracy::npc_defence_roll(stats.defence, stats.defence_bonus);
            npc.target_player = true;
            if !accuracy::roll_hit(attack_roll, defence) {
                projectiles.push(Projectile::timed(
                    ProjectileKind::Splash,
                    npc.pos,
                    npc.pos,
                    1,
                ));
                continue;
            }
            if idx == primary_idx {
                primary_hit = true;
            }
            let max_hit = if is_ice_barrage { 30 } else { 25 };
            let dmg = gen_range(0, max_hit + 1);
            npc.current_hp = npc.current_hp.saturating_sub(dmg);
            npc.hitsplats.push(HitSplat {
                damage: dmg,
                ticks_remaining: 3,
                kind: SplatKind::Damage,
            });
            if is_ice_barrage && dmg > 0 {
                // Held in place for 32 ticks, as the top ice spell; it can still fight back.
                // https://oldschool.runescape.wiki/w/Ice_Barrage
                npc.freeze(FROST_STORM_FREEZE_TICKS);
            }
            total_dmg += dmg;
        }
    }

    let heal = if !is_ice_barrage { total_dmg / 4 } else { 0 };
    let msg = if is_ice_barrage {
        format!(
            "You cast Frost Storm! Total AoE damage: {} (targets frozen!).",
            total_dmg
        )
    } else {
        format!(
            "You cast Crimson Drain for {} damage and siphon {} Hitpoints!",
            total_dmg, heal
        )
    };
    Ok((total_dmg, heal, msg, primary_hit))
}
