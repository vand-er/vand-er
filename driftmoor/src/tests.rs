#[cfg(test)]
mod tests {
    use crate::bots::SimBot;
    use crate::clues::ClueState;
    use crate::combat::calculate_melee_hit;
    use crate::economy::{GeneralStore, TradingPost};
    use crate::items::{EquipmentBonus, Inventory};
    use crate::pvm::PvmState;
    use crate::random_events::RandomEventManager;
    use crate::types::{ActivePrayers, CombatStyle, ItemId, Skill, SkillSet};
    use crate::world::World;

    /// Everything random goes through `crate::rng`, so the same seed replays the same game.
    #[test]
    fn same_seed_replays_the_same_ticks() {
        fn run(seed: u64) -> String {
            crate::rng::seed(seed);
            let mut g = crate::GameState::new_headless();
            for _ in 0..400 {
                g.game_tick();
            }
            let bots: Vec<_> = g.bots.iter().map(|b| (b.pos, b.current_hp)).collect();
            let npcs: Vec<_> = g.npcs.iter().map(|n| (n.pos, n.current_hp)).collect();
            let chat: Vec<_> = g.chat_log.iter().map(|m| m.text.clone()).collect();
            format!("{:?} {:?} {:?} {:?}", g.player_pos, bots, npcs, chat)
        }
        assert_eq!(run(7), run(7));
        assert_ne!(run(7), run(8), "the seed should matter");
    }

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
        // Path across Millbrook Bridge from the courtyard to the goblin field.
        let field = world.anchor("Millbrook goblin field");
        let path = world.find_path(world.anchor("Millbrook start"), field, false);
        assert!(!path.is_empty(), "BFS should route across Millbrook bridge");
        assert_eq!(*path.back().unwrap(), field);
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
        let prayers = ActivePrayers::new();
        for _ in 0..50 {
            let dmg = calculate_melee_hit(
                &skills,
                &bonus,
                CombatStyle::Aggressive,
                crate::rules::attack_type::MeleeType::Slash,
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
        assert!(shop.buy_from_shop(0, 1, &mut inv).is_ok());
        assert!(inv.contains(ItemId::BronzeAxe));

        let mut market = TradingPost::default();
        assert!(
            market
                .create_buy_offer(
                    ItemId::Shrimps,
                    5,
                    TradingPost::market_guide_price(ItemId::Shrimps),
                    &mut inv
                )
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
        let msg = clues.try_dig(crate::clues::CLUE_STEPS[0].target(), &mut inv);
        assert!(msg.contains("Reward Casket"));
        assert!(inv.contains(ItemId::RewardCasket));

        let skills = SkillSet::default();
        let mut pvm = PvmState::default();
        let assign_msg = pvm.assign_slayer_task(&skills);
        assert!(assign_msg.contains("Orrin"));

        let (xp, _) = RandomEventManager::rub_genie_lamp(&skills, Skill::Cooking);
        assert_eq!(xp, 10);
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
                    noted: false,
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
                noted: false,
            }];
            t.update_bot_acceptance();
            assert!(t.bot_accepted);
        }
    }

    #[test]
    fn keep_throne_room_is_walled() {
        let world = World::new();
        let door_side = world.anchor("Keep exit");
        assert!(world.is_tile_walkable(door_side));
        let inside = crate::keep::throne_room();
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
        let bank = world.anchor("Fenwick bank front");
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

    /// Bots that train a skill run their town's loop from the loop sheet data (#344): the
    /// marsh fishers net at Millbrook's marsh spot and carry the catch to the castle range,
    /// the station on Millbrook's loop, and cook it there.
    #[test]
    fn marsh_fishers_run_millbrooks_fishing_loop() {
        use driftmoor_core::data::loop_sheets::{
            MILLBROOK_CASTLE_RANGE, MILLBROOK_MARSH_FISHING_SPOT,
        };
        crate::rng::seed(344);
        let mut g = crate::GameState::new_headless();
        let range = g.world.anchor(MILLBROOK_CASTLE_RANGE);
        let spot = g.world.anchor(MILLBROOK_MARSH_FISHING_SPOT);
        let fishers: Vec<usize> = (g.bots.iter())
            .filter(|b| b.role == crate::bots::BotRole::SwampFisher)
            .map(|b| b.id)
            .collect();
        assert!(!fishers.is_empty());
        let (mut fished_by_spot, mut cooked) = (false, false);
        for _ in 0..1_500 {
            g.game_tick();
            for b in g.bots.iter().filter(|b| fishers.contains(&b.id)) {
                let town = b.loop_run.as_ref().map(|r| r.town);
                assert_eq!(town, Some("Millbrook"), "{} has no town loop", b.name);
                fished_by_spot |= b.pos.chebyshev_distance(spot) <= 10;
                cooked |= b.pos.chebyshev_distance(range) <= 1;
            }
            if fished_by_spot && cooked {
                return;
            }
        }
        panic!("marsh fishers: by the loop's fishing spot {fished_by_spot}, at its range {cooked}");
    }

    #[test]
    fn banner_clash_arena_is_not_blightlands() {
        let world = World::new();
        assert!(!world.is_blightlands(crate::banner_clash::azure_base()));
        assert!(!world.is_blightlands(crate::banner_clash::crimson_base()));
        assert!(world.is_blightlands(world.anchor("Blightlands demons")));
    }

    /// The tick has to come out the same every run (architecture rule 4). Summing the f32
    /// drains in hash order rounds differently from one set to the next.
    #[test]
    fn prayer_drain_is_the_same_every_run() {
        use crate::types::Prayer;
        let all = [
            Prayer::HardyHide,
            Prayer::SurgeOfMight,
            Prayer::KeenMind,
            Prayer::StoneHide,
            Prayer::TitansMight,
            Prayer::QuickenedMind,
            Prayer::WardMagic,
            Prayer::WardMissiles,
            Prayer::WardMelee,
        ];
        let first: ActivePrayers = all.iter().copied().collect();
        let expected = Prayer::total_drain(&first);
        for _ in 0..200 {
            let set: ActivePrayers = all.iter().rev().copied().collect();
            assert_eq!(Prayer::total_drain(&set), expected);
        }
    }
}

/// `DRIFTMOOR_MAP_PNG=<file> cargo test -p driftmoor export_map_png` writes the surface
/// as a picture (one pixel per tile) for checking the geography.
#[cfg(test)]
mod export {
    #[test]
    fn export_map_png() {
        let Some(path) = std::env::var_os("DRIFTMOOR_MAP_PNG") else {
            return;
        };
        let w = crate::world::World::new();
        let (mw, mh) = (
            crate::types::MAP_WIDTH as u16,
            crate::types::MAP_HEIGHT as u16,
        );
        let mut img = macroquad::texture::Image::gen_image_color(mw, mh, macroquad::color::BLACK);
        for y in 0..mh as i32 {
            for x in 0..mw as i32 {
                let (r, g, b) = w.get_terrain(crate::types::TilePos::new(x, y)).map_rgb();
                img.set_pixel(
                    x as u32,
                    y as u32,
                    macroquad::color::Color::from_rgba(r, g, b, 255),
                );
            }
        }
        for o in &w.objects {
            let c = match o.kind {
                crate::world::ObjectKind::Transport(_) => {
                    macroquad::color::Color::from_rgba(0, 255, 255, 255)
                }
                crate::world::ObjectKind::BankBooth => {
                    macroquad::color::Color::from_rgba(255, 220, 0, 255)
                }
                _ => macroquad::color::Color::from_rgba(20, 55, 20, 255),
            };
            img.set_pixel(o.pos.x as u32, o.pos.y as u32, c);
        }
        for (_, p) in &w.npc_spawns {
            img.set_pixel(
                p.x as u32,
                p.y as u32,
                macroquad::color::Color::from_rgba(255, 0, 255, 255),
            );
        }
        img.export_png(&path.to_string_lossy());
    }
}
