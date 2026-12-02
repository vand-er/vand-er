#[cfg(test)]
mod tests {
    use crate::bots::SimBot;
    use crate::clues::ClueState;
    use crate::combat::calculate_melee_hit;
    use crate::economy::{GeneralStore, TradingPost};
    use crate::items::{EquipmentBonus, Inventory};
    use crate::pvm::PvmState;
    use crate::random_events::RandomEventManager;
    use crate::types::{CombatStyle, ItemId, Skill, SkillSet, TilePos};
    use crate::world::World;
    use std::collections::HashSet;

    #[test]
    fn test_xp_curve_and_combat_level() {
        assert_eq!(SkillSet::xp_for_level(1), 0);
        assert_eq!(SkillSet::xp_for_level(2), 83);
        assert_eq!(SkillSet::xp_for_level(40), 37224);
        assert_eq!(SkillSet::xp_for_level(99), 13034431);

        let skills = SkillSet::default();
        assert_eq!(skills.get_level(Skill::Hitpoints), 10);
        assert_eq!(skills.combat_level(), 3);
        assert_eq!(skills.total_level(), 32);
    }

    #[test]
    fn test_world_bfs_pathfinding_around_river() {
        let world = World::new();
        // Path across Millbrook Bridge from courtyard (35, 107) to Goblin field (53, 107)
        let path = world.find_path(TilePos::new(35, 107), TilePos::new(53, 107), false);
        assert!(!path.is_empty(), "BFS should route across Millbrook bridge");
        assert_eq!(*path.back().unwrap(), TilePos::new(53, 107));
    }

    #[test]
    fn test_combat_damage_bounds() {
        let mut skills = SkillSet::default();
        skills.add_xp(Skill::Attack, SkillSet::xp_for_level(40));
        skills.add_xp(Skill::Strength, SkillSet::xp_for_level(40));
        let bonus = EquipmentBonus {
            attack_slash: 45,
            melee_strength: 44,
            ..Default::default()
        };
        let prayers = HashSet::new();
        for _ in 0..50 {
            let dmg = calculate_melee_hit(
                &skills,
                &bonus,
                CombatStyle::Aggressive,
                &prayers,
                1,
                0,
                false,
            );
            assert!(
                dmg <= 14,
                "Max hit at 40 str + Starmetal scimitar should never exceed 14"
            );
        }
    }

    #[test]
    fn test_general_store_and_trading_post() {
        let mut inv = Inventory::default();
        inv.add_or_overflow(ItemId::Coins, 1000);
        let mut shop = GeneralStore::default();
        assert!(shop.buy_from_shop(0, &mut inv).is_ok());
        assert!(inv.contains(ItemId::BronzeAxe));

        let mut market = TradingPost::default();
        assert!(
            market
                .create_buy_offer(ItemId::Shrimps, 5, &mut inv)
                .is_ok()
        );
        for _ in 0..40 {
            market.tick_market();
        }
        assert!(market.collect_offer(0, &mut inv).is_ok());
        assert_eq!(inv.count(ItemId::Shrimps), 5);
    }

    #[test]
    fn test_clues_slayer_and_genie_lamp() {
        let mut inv = Inventory::default();
        inv.add_or_overflow(ItemId::ClueScroll, 1);
        let mut clues = ClueState {
            current_step_idx: 0,
            steps_remaining: 1,
        };
        let msg = clues.try_dig(TilePos::new(34, 107), &mut inv);
        assert!(msg.contains("Reward Casket"));
        assert!(inv.contains(ItemId::RewardCasket));

        let mut skills = SkillSet::default();
        let mut pvm = PvmState::default();
        let assign_msg = pvm.assign_slayer_task(&skills);
        assert!(assign_msg.contains("Orrin"));

        let (skill, xp, _) = RandomEventManager::rub_genie_lamp(&mut skills);
        assert!(xp >= 10);
        skills.add_xp(skill, xp);
    }

    #[test]
    fn test_mmo_bot_population() {
        let bots = SimBot::spawn_mmo_population();
        assert_eq!(bots.len(), 24);
        assert_eq!(bots[0].name, "Moorlord_Aldric");
    }

    #[test]
    fn inventory_overflow_keeps_items() {
        let mut inv = Inventory::default();
        for _ in 0..28 {
            inv.add_or_overflow(ItemId::Logs, 1);
        }
        assert!(inv.is_full());
        inv.add_or_overflow(ItemId::Logs, 3);
        inv.add_or_overflow(ItemId::Coins, 50);
        assert_eq!(inv.overflow.len(), 4, "3 logs + 1 coin stack overflow");
        assert_eq!(inv.count(ItemId::Logs), 28);
    }

    #[test]
    fn bot_trades_require_fair_value() {
        let bots = SimBot::spawn_mmo_population();
        let mut inv = Inventory::default();
        inv.add_or_overflow(ItemId::Coins, 1_000_000);
        for bot in &bots {
            let mut t = crate::trade::TradeSession::start_with_bot(bot);
            let want: u32 = t
                .bot_offer
                .iter()
                .map(|s| {
                    if s.id == ItemId::Coins {
                        1
                    } else {
                        crate::economy::TradingPost::market_guide_price(s.id)
                    }
                } * s.amount)
                .sum();
            // Offering one coin less than the goods are worth is refused...
            if want > 1 {
                t.player_offer = vec![crate::types::ItemStack {
                    id: ItemId::Coins,
                    amount: want - 1,
                }];
                t.update_bot_acceptance();
                assert!(
                    !t.bot_accepted,
                    "{} accepted an underpriced offer",
                    bot.name
                );
            }
            // ...and full price is accepted.
            t.player_offer = vec![crate::types::ItemStack {
                id: ItemId::Coins,
                amount: want,
            }];
            t.update_bot_acceptance();
            assert!(t.bot_accepted);
        }
    }

    #[test]
    fn keep_throne_room_is_walled() {
        let world = World::new();
        let door_side = TilePos::new(110, 16);
        assert!(world.is_tile_walkable(door_side));
        let inside = crate::keep::KEEP_THRONE_ROOM;
        assert!(world.is_tile_walkable(inside));
        assert!(
            world.find_path(door_side, inside, false).is_empty(),
            "the throne room must only be reachable through the Keep Door"
        );
    }

    #[test]
    fn cow_pen_bots_can_reach_the_bank() {
        let world = World::new();
        let bots = SimBot::spawn_mmo_population();
        let bank = TilePos::new(14, 125);
        for bot in &bots {
            if matches!(bot.role, crate::bots::BotRole::MillbrookCowSlayer) {
                assert!(
                    !world.find_path(bot.spawn_pos, bank, true).is_empty(),
                    "{} is stuck in the cow pen",
                    bot.name
                );
            }
        }
    }

    #[test]
    fn banner_clash_arena_is_not_blightlands() {
        let world = World::new();
        assert!(!world.is_blightlands(crate::banner_clash::AZURE_BASE_POS));
        assert!(!world.is_blightlands(crate::banner_clash::CRIMSON_BASE_POS));
        assert!(world.is_blightlands(TilePos::new(60, 10)));
    }
}
