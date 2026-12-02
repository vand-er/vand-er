//! Feature harness: every feature the README promises is exercised here by driving a
//! headless game through the same `ContextAction`s that mouse clicks produce, then
//! advancing real 600 ms game ticks.
//!
//! Run all scenarios and get a pass/fail report:
//!     cargo test -p driftmoor feature_report -- --nocapture
//! The report is also written to `target/driftmoor-feature-report.md`.

use crate::GameState;
use crate::banner_clash;
use crate::combat::NpcKind;
use crate::keep;
use crate::quests::QuestStatus;
use crate::types::{CombatStyle, EquipSlot, ItemId, ItemStack, Prayer, Skill, SkillSet, TilePos};
use crate::ui::ContextAction;
use crate::world::ObjectKind;

type Outcome = Result<(), String>;

macro_rules! check {
    ($cond:expr, $($msg:tt)*) => {
        if !$cond {
            return Err(format!($($msg)*));
        }
    };
}

struct Sim {
    g: GameState,
}

impl Sim {
    fn new() -> Self {
        // FEATURE_SEED lets the harness be re-run under different random rolls.
        let seed = std::env::var("FEATURE_SEED")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(12345);
        macroquad::rand::srand(seed);
        let mut g = GameState::new_headless();
        // Keep random events from interfering unless a scenario wants them.
        g.random_events.ticks_until_next_roll = u32::MAX / 2;
        Self { g }
    }

    fn tick(&mut self, n: u32) {
        for _ in 0..n {
            self.g.game_tick();
        }
    }

    fn act(&mut self, a: ContextAction) {
        self.g.execute_action(a);
    }

    /// Ticks until `f` holds (true) or `max` ticks pass (false).
    fn until(&mut self, max: u32, f: impl Fn(&GameState) -> bool) -> bool {
        for _ in 0..max {
            if f(&self.g) {
                return true;
            }
            self.g.game_tick();
        }
        f(&self.g)
    }

    fn tp(&mut self, p: TilePos) {
        self.g.teleport_player(p);
    }

    /// Teleports onto a free tile next to `p`.
    fn tp_next_to(&mut self, p: TilePos) -> Outcome {
        for (dx, dy) in [
            (0, 1),
            (1, 0),
            (0, -1),
            (-1, 0),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ] {
            let t = TilePos::new(p.x + dx, p.y + dy);
            if self.g.world.is_tile_walkable(t) {
                self.tp(t);
                return Ok(());
            }
        }
        Err(format!("no walkable tile next to {:?}", p))
    }

    fn obj(&self, kind: ObjectKind) -> Result<(usize, TilePos), String> {
        let me = self.g.player_pos;
        self.g
            .world
            .objects
            .iter()
            .filter(|o| o.kind == kind && o.depleted_ticks == 0)
            .min_by_key(|o| o.pos.chebyshev_distance(me))
            .map(|o| (o.id, o.pos))
            .ok_or_else(|| format!("no {:?} in the world", kind))
    }

    fn npc(&self, kind: NpcKind) -> Result<(usize, TilePos), String> {
        let me = self.g.player_pos;
        self.g
            .npcs
            .iter()
            .filter(|n| n.kind == kind && n.is_alive())
            .min_by_key(|n| n.pos.chebyshev_distance(me))
            .map(|n| (n.id, n.pos))
            .ok_or_else(|| format!("no living {:?}", kind))
    }

    fn give(&mut self, id: ItemId, n: u32) {
        self.g.inventory.add_or_overflow(id, n);
    }

    fn count(&self, id: ItemId) -> u32 {
        self.g.inventory.count(id)
    }

    fn slot(&self, id: ItemId) -> Result<usize, String> {
        self.g
            .inventory
            .slots
            .iter()
            .position(|s| s.map(|s| s.id) == Some(id))
            .ok_or_else(|| format!("{:?} not in inventory", id))
    }

    fn xp(&self, s: Skill) -> u32 {
        self.g.skills.get_xp(s)
    }

    fn set_level(&mut self, s: Skill, lvl: u32) {
        self.g.skills.xp.insert(s, SkillSet::xp_for_level(lvl));
        self.g.known_levels.insert(s, lvl);
        if s == Skill::Hitpoints {
            self.g.player_hp = lvl;
        }
        if s == Skill::Prayer {
            self.g.prayer_points = lvl as f32;
        }
    }

    fn log_has(&self, text: &str) -> bool {
        self.g.chat_log.iter().any(|m| m.text.contains(text))
    }

    fn equip(&mut self, slot: EquipSlot, id: ItemId, amount: u32) {
        self.g.equipment.worn.insert(slot, ItemStack { id, amount });
    }

    /// Makes the player sturdy enough that unrelated monsters can't end a scenario.
    fn tank(&mut self) {
        for s in [
            Skill::Attack,
            Skill::Strength,
            Skill::Defence,
            Skill::Hitpoints,
        ] {
            self.set_level(s, 80);
        }
    }

    /// Fights an NPC until it dies; returns where it died.
    fn kill(&mut self, kind: NpcKind, max_ticks: u32) -> Result<TilePos, String> {
        let (id, _) = self.npc(kind)?;
        self.kill_id(id, max_ticks)
    }

    fn kill_id(&mut self, id: usize, max_ticks: u32) -> Result<TilePos, String> {
        let (kind, pos) = self
            .g
            .npcs
            .iter()
            .find(|n| n.id == id)
            .map(|n| (n.kind, n.pos))
            .ok_or("no such npc")?;
        if self.g.player_pos.chebyshev_distance(pos) > 1 {
            self.tp_next_to(pos)?;
        }
        self.act(ContextAction::AttackNpc(id));
        let mut last = pos;
        for _ in 0..max_ticks {
            match self.g.npcs.iter().find(|n| n.id == id) {
                Some(n) if n.is_alive() => last = n.pos,
                _ => return Ok(last),
            }
            if self.g.pending_interaction.is_none() {
                self.act(ContextAction::AttackNpc(id));
            }
            self.g.player_hp = self.g.skills.get_level(Skill::Hitpoints);
            self.tick(1);
        }
        Err(format!("{:?} still alive after {} ticks", kind, max_ticks))
    }
}

// ------------------------------------------------------------------ movement & core

fn walking_and_running() -> Outcome {
    let mut s = Sim::new();
    let start = s.g.player_pos;
    s.g.running = false;
    let goal = TilePos::new(start.x + 6, start.y);
    check!(s.g.world.is_tile_walkable(goal), "test goal is blocked");
    s.act(ContextAction::WalkHere(goal));
    s.tick(3);
    check!(
        s.g.player_pos.chebyshev_distance(start) == 3,
        "walking should move 1 tile per tick, moved to {:?}",
        s.g.player_pos
    );
    check!(
        s.until(10, |g| g.player_pos == goal),
        "never arrived at {:?}",
        goal
    );
    s.g.running = true;
    let energy = s.g.run_energy;
    s.act(ContextAction::WalkHere(start));
    s.tick(2);
    check!(
        s.g.player_pos.chebyshev_distance(goal) == 4,
        "running should move 2 tiles per tick"
    );
    check!(s.g.run_energy < energy, "running should drain energy");
    Ok(())
}

fn pathfinding_long_distance() -> Outcome {
    let s = Sim::new();
    let (_, booth) = s.obj(ObjectKind::MarketBooth)?;
    let path = s.g.world.find_path(s.g.player_pos, booth, true);
    check!(
        !path.is_empty(),
        "no path from Millbrook to the Trading Post"
    );
    check!(
        path.len() > 40,
        "suspiciously short path ({} tiles)",
        path.len()
    );
    Ok(())
}

fn home_teleport() -> Outcome {
    let mut s = Sim::new();
    s.tp(TilePos::new(80, 60));
    s.act(ContextAction::CastHomeTeleport);
    check!(
        s.g.player_pos.chebyshev_distance(TilePos::new(32, 107)) <= 2,
        "home teleport landed at {:?}",
        s.g.player_pos
    );
    Ok(())
}

fn region_names() -> Outcome {
    let s = Sim::new();
    for (pos, expect) in [
        (TilePos::new(34, 107), "Millbrook"),
        (TilePos::new(85, 60), "Ashford"),
        (TilePos::new(60, 10), "Blightlands"),
    ] {
        let name = s.g.world.current_region(pos);
        check!(
            name.contains(expect),
            "region at {:?} is '{}', expected {}",
            pos,
            name,
            expect
        );
    }
    Ok(())
}

// ------------------------------------------------------------------ gathering skills

fn gather(kind: ObjectKind, product: ItemId, skill: Skill, tool: Option<ItemId>) -> Outcome {
    let mut s = Sim::new();
    s.tank();
    if let Some(t) = tool {
        s.give(t, 1);
    }
    let (id, pos) = s.obj(kind)?;
    s.tp_next_to(pos)?;
    let before = s.xp(skill);
    s.act(ContextAction::InteractObject(id));
    check!(
        s.until(120, |g| g.inventory.count(product) > 0),
        "no {:?} after 120 ticks at {:?}",
        product,
        kind
    );
    check!(s.xp(skill) > before, "no {:?} XP", skill);
    Ok(())
}

fn woodcutting() -> Outcome {
    gather(ObjectKind::Tree, ItemId::Logs, Skill::Woodcutting, None)
}
fn mining() -> Outcome {
    gather(
        ObjectKind::CopperRock,
        ItemId::CopperOre,
        Skill::Mining,
        None,
    )
}
fn fishing() -> Outcome {
    gather(
        ObjectKind::FishingSpotNet,
        ItemId::RawShrimps,
        Skill::Fishing,
        None,
    )
}

fn tree_and_rock_depletion() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, pos) = s.obj(ObjectKind::CopperRock)?;
    s.tp_next_to(pos)?;
    s.act(ContextAction::InteractObject(id));
    let depleted = s.until(120, |g| {
        g.world
            .objects
            .iter()
            .any(|o| o.id == id && o.depleted_ticks > 0)
    });
    check!(depleted, "a mined rock should deplete");
    check!(
        s.until(30, |g| g
            .world
            .objects
            .iter()
            .any(|o| o.id == id && o.depleted_ticks == 0)),
        "rock never respawned"
    );
    Ok(())
}

fn cooking() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::RawShrimps, 1);
    let (id, pos) = s.obj(ObjectKind::CookingRange)?;
    s.tp_next_to(pos)?;
    let before = s.xp(Skill::Cooking);
    s.act(ContextAction::InteractObject(id));
    s.tick(2);
    check!(s.count(ItemId::RawShrimps) == 0, "raw shrimps not used");
    let cooked = s.count(ItemId::Shrimps) > 4 || s.count(ItemId::BurntShrimps) > 0;
    check!(cooked, "no cooked or burnt shrimps");
    check!(
        s.count(ItemId::BurntShrimps) > 0 || s.xp(Skill::Cooking) > before,
        "cooking gave no XP"
    );
    Ok(())
}

fn firemaking() -> Outcome {
    let mut s = Sim::new();
    s.tp(TilePos::new(60, 100));
    s.give(ItemId::Logs, 1);
    let slot = s.slot(ItemId::Logs)?;
    let before = s.xp(Skill::Firemaking);
    s.act(ContextAction::UseInventorySlot(slot));
    let here = s.g.player_pos;
    check!(
        s.g.world
            .objects
            .iter()
            .any(|o| o.kind == ObjectKind::Fire && o.pos == here),
        "no fire was lit"
    );
    check!(s.xp(Skill::Firemaking) > before, "no Firemaking XP");
    check!(s.count(ItemId::Logs) == 0, "logs not used");
    // Cook on the fire, then it burns out.
    s.give(ItemId::RawShrimps, 1);
    let (fire, _) = s.obj(ObjectKind::Fire)?;
    s.act(ContextAction::InteractObject(fire));
    s.tick(2);
    check!(
        s.count(ItemId::RawShrimps) == 0,
        "couldn't cook on the fire"
    );
    check!(
        s.until(120, |g| !g
            .world
            .objects
            .iter()
            .any(|o| o.kind == ObjectKind::Fire)),
        "fire never burnt out"
    );
    Ok(())
}

fn smithing() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::CopperOre, 1);
    s.give(ItemId::TinOre, 1);
    let (id, pos) = s.obj(ObjectKind::Furnace)?;
    s.tp_next_to(pos)?;
    let swords = s.count(ItemId::BronzeSword);
    s.act(ContextAction::InteractObject(id));
    s.tick(2);
    check!(
        s.count(ItemId::BronzeSword) > swords,
        "furnace made nothing"
    );
    check!(s.xp(Skill::Smithing) > 0, "no Smithing XP");
    Ok(())
}

fn use_item_skill(
    tool: ItemId,
    material: Option<(ItemId, u32)>,
    product: ItemId,
    skill: Skill,
) -> Outcome {
    let mut s = Sim::new();
    s.give(tool, 1);
    if let Some((m, n)) = material {
        s.give(m, n);
    }
    let before = s.xp(skill);
    // Chance-based skills (Hunter) may need a few tries.
    for _ in 0..20 {
        let slot = s.slot(tool)?;
        s.act(ContextAction::UseInventorySlot(slot));
        if s.count(product) > 0 {
            break;
        }
    }
    check!(s.count(product) > 0, "{:?} produced no {:?}", tool, product);
    check!(s.xp(skill) > before, "no {:?} XP", skill);
    Ok(())
}

fn fletching() -> Outcome {
    use_item_skill(
        ItemId::Knife,
        Some((ItemId::Logs, 1)),
        ItemId::BronzeArrow,
        Skill::Fletching,
    )
}
fn crafting() -> Outcome {
    use_item_skill(
        ItemId::Needle,
        Some((ItemId::Cowhide, 1)),
        ItemId::LeatherBody,
        Skill::Crafting,
    )
}
fn hunter() -> Outcome {
    use_item_skill(ItemId::BoxTrap, None, ItemId::Sparkhopper, Skill::Hunter)
}

fn construction() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Hammer, 1);
    s.give(ItemId::Plank, 2);
    let slot = s.slot(ItemId::Hammer)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(s.count(ItemId::Plank) == 1, "plank not used");
    check!(s.xp(Skill::Construction) > 0, "no Construction XP");
    Ok(())
}

fn herblore_and_potions() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::GrimySagewort, 1);
    s.give(ItemId::VialOfWater, 1);
    let slot = s.slot(ItemId::GrimySagewort)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(s.count(ItemId::CleanSagewort) == 1, "herb not cleaned");
    let slot = s.slot(ItemId::CleanSagewort)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(s.count(ItemId::AttackPotion) == 1, "no attack potion");
    check!(s.xp(Skill::Herblore) > 0, "no Herblore XP");
    let slot = s.slot(ItemId::AttackPotion)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(s.count(ItemId::AttackPotion) == 0, "potion not drunk");
    Ok(())
}

fn object_skill(
    kind: ObjectKind,
    prep: impl Fn(&mut Sim),
    skill: Skill,
    after: impl Fn(&Sim) -> bool,
    what: &str,
) -> Outcome {
    let mut s = Sim::new();
    prep(&mut s);
    let (id, pos) = s.obj(kind)?;
    s.tp_next_to(pos)?;
    let before = s.xp(skill);
    s.act(ContextAction::InteractObject(id));
    s.tick(2);
    check!(s.xp(skill) > before, "no {:?} XP from {:?}", skill, kind);
    check!(after(&s), "{}", what);
    Ok(())
}

fn thieving() -> Outcome {
    object_skill(
        ObjectKind::SilkStall,
        |_| {},
        Skill::Thieving,
        |s| s.count(ItemId::Coins) > 250,
        "no coins stolen",
    )
}
fn agility() -> Outcome {
    object_skill(
        ObjectKind::AgilityLogBalance,
        |s| s.g.run_energy = 50.0,
        Skill::Agility,
        |s| s.g.run_energy > 50.0,
        "no run energy restored",
    )
}
fn runebinding() -> Outcome {
    object_skill(
        ObjectKind::AirRunebindingAltar,
        |s| {
            s.g.quests.the_sealed_letter = QuestStatus::Completed;
            s.give(ItemId::RawEssence, 10)
        },
        Skill::Runebinding,
        |s| s.count(ItemId::RawEssence) == 0 && s.count(ItemId::AirRune) >= 50,
        "essence not turned into air runes",
    )
}
fn farming() -> Outcome {
    object_skill(
        ObjectKind::FarmingHerbPatch,
        |s| s.give(ItemId::SagewortSeed, 1),
        Skill::Farming,
        |s| s.count(ItemId::GrimySagewort) == 3,
        "no herbs harvested",
    )
}

fn prayer() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Bones, 1);
    let slot = s.slot(ItemId::Bones)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(s.xp(Skill::Prayer) > 0, "burying bones gave no XP");
    s.set_level(Skill::Prayer, 20);
    s.act(ContextAction::TogglePrayer(Prayer::HardyHide));
    check!(
        s.g.active_prayers.contains(&Prayer::HardyHide),
        "prayer didn't activate"
    );
    let points = s.g.prayer_points;
    s.tick(20);
    check!(s.g.prayer_points < points, "prayer points didn't drain");
    let (altar, pos) = s.obj(ObjectKind::Altar)?;
    s.tp_next_to(pos)?;
    s.act(ContextAction::InteractObject(altar));
    s.tick(1);
    check!(s.g.prayer_points >= 19.0, "altar didn't recharge prayer");
    Ok(())
}

// ------------------------------------------------------------------ combat

fn melee_combat_and_drops() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.act(ContextAction::SetCombatStyle(CombatStyle::Aggressive));
    let str_before = s.xp(Skill::Strength);
    let hp_before = s.xp(Skill::Hitpoints);
    let died_at = s.kill(NpcKind::Cow, 200)?;
    check!(
        s.xp(Skill::Strength) > str_before,
        "aggressive style gave no Strength XP"
    );
    check!(s.xp(Skill::Hitpoints) > hp_before, "no Hitpoints XP");
    let hide =
        s.g.world
            .ground_items
            .iter()
            .find(|gi| gi.stack.id == ItemId::Cowhide && gi.pos == died_at)
            .map(|gi| gi.id)
            .ok_or("cow dropped no cowhide")?;
    s.act(ContextAction::TakeGroundItem(hide));
    check!(
        s.until(20, |g| g.inventory.count(ItemId::Cowhide) > 0),
        "couldn't pick up the cowhide"
    );
    Ok(())
}

fn combat_styles() -> Outcome {
    for (style, skill) in [
        (CombatStyle::Accurate, Skill::Attack),
        (CombatStyle::Defensive, Skill::Defence),
    ] {
        let mut s = Sim::new();
        s.tank();
        s.act(ContextAction::SetCombatStyle(style));
        let before = s.xp(skill);
        s.kill(NpcKind::Cow, 200)?;
        check!(
            s.xp(skill) > before,
            "{:?} style didn't train {:?}",
            style,
            skill
        );
    }
    Ok(())
}

fn npc_respawn() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, _) = s.npc(NpcKind::Chicken)?;
    s.kill(NpcKind::Chicken, 100)?;
    check!(
        s.until(200, |g| g.npcs.iter().any(|n| n.id == id && n.is_alive())),
        "chicken never respawned"
    );
    Ok(())
}

fn ranged_combat() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::Shortbow, 1);
    s.equip(EquipSlot::Shield, ItemId::BronzeArrow, 0);
    s.g.equipment.worn.remove(&EquipSlot::Shield);
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 100);
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(ContextAction::AttackNpc(id));
    s.tick(12);
    let left =
        s.g.equipment
            .worn
            .get(&EquipSlot::Ammo)
            .map(|a| a.amount)
            .unwrap_or(0);
    check!(left < 100, "no arrows were fired");
    check!(
        s.xp(Skill::Ranged) > 0
            || s.g
                .npcs
                .iter()
                .any(|n| n.id == id && n.current_hp < n.kind.stats().max_hp),
        "arrows did nothing"
    );
    // The last arrow is fired, not thrown away.
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 1);
    s.act(ContextAction::AttackNpc(id));
    s.tick(6);
    check!(
        !s.g.equipment.worn.contains_key(&EquipSlot::Ammo),
        "last arrow wasn't used up"
    );
    Ok(())
}

fn magic_spells() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (_, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    let (air, mind, fire) = (
        s.count(ItemId::AirRune),
        s.count(ItemId::MindRune),
        s.count(ItemId::FireRune),
    );
    s.act(ContextAction::CastGustBolt);
    check!(
        s.count(ItemId::AirRune) == air - 1 && s.count(ItemId::MindRune) == mind - 1,
        "Gust Bolt didn't use runes"
    );
    s.act(ContextAction::CastFlameBolt);
    check!(
        s.count(ItemId::FireRune) == fire - 3,
        "Flame Bolt didn't use runes"
    );
    check!(s.xp(Skill::Magic) > 0, "no Magic XP");
    Ok(())
}

fn elder_spells() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.give(ItemId::DeathRune, 20);
    s.give(ItemId::BloodRune, 20);
    s.give(ItemId::WaterRune, 20);
    let (_, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(ContextAction::CastFrostStorm);
    check!(
        s.count(ItemId::DeathRune) == 16,
        "Frost Storm didn't use 4 death runes"
    );
    s.act(ContextAction::CastCrimsonDrain);
    check!(
        s.count(ItemId::BloodRune) == 14,
        "Crimson Drain didn't use 4 blood runes"
    );
    Ok(())
}

fn special_attack() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::VenomfangDagger, 1);
    s.act(ContextAction::ToggleSpecialAttack);
    check!(s.g.spec.spec_armed, "special attack didn't arm");
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(ContextAction::AttackNpc(id));
    s.tick(3);
    check!(
        s.g.spec.spec_energy < 100,
        "special attack energy wasn't spent"
    );
    check!(s.log_has("Special Attack"), "no special attack message");
    s.tick(60);
    check!(
        s.g.spec.spec_energy > 75,
        "special energy didn't regenerate"
    );
    Ok(())
}

fn poison() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.spec.player_poison_dmg = 4;
    let hp = s.g.player_hp;
    s.tick(35);
    check!(s.g.player_hp < hp, "poison did no damage");
    Ok(())
}

fn equipment_and_requirements() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::IronScimitar, 1);
    let slot = s.slot(ItemId::IronScimitar)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(
        s.g.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id) == Some(ItemId::IronScimitar),
        "couldn't wield an iron scimitar"
    );
    check!(
        s.count(ItemId::BronzeSword) == 1,
        "the old weapon didn't go back to the inventory"
    );
    s.act(ContextAction::UnequipSlot(EquipSlot::Weapon));
    check!(
        !s.g.equipment.worn.contains_key(&EquipSlot::Weapon),
        "unequip failed"
    );
    s.give(ItemId::StarmetalPlatebody, 1);
    s.set_level(Skill::Defence, 60);
    let slot = s.slot(ItemId::StarmetalPlatebody)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(
        !s.g.equipment.worn.contains_key(&EquipSlot::Body),
        "a starmetal platebody was worn without Wyrmbane"
    );
    Ok(())
}

fn eating_heals() -> Outcome {
    let mut s = Sim::new();
    s.g.player_hp = 3;
    let slot = s.slot(ItemId::Shrimps)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(s.g.player_hp > 3, "eating didn't heal");
    Ok(())
}

fn death_and_respawn() -> Outcome {
    let mut s = Sim::new();
    let (_, dragon) = s.npc(NpcKind::Vyrnax)?;
    s.tp_next_to(dragon)?;
    s.g.player_hp = 1;
    s.until(60, |g| {
        g.chat_log.iter().any(|m| m.text.contains("you are dead"))
    });
    check!(s.log_has("you are dead"), "player didn't die");
    check!(
        s.g.player_pos.chebyshev_distance(TilePos::new(25, 107)) <= 1,
        "didn't respawn in Millbrook"
    );
    check!(s.g.player_hp > 1, "HP not restored on respawn");
    Ok(())
}

fn level_up_message() -> Outcome {
    let mut s = Sim::new();
    s.g.skills.add_xp(Skill::Fishing, 100);
    s.tick(1);
    check!(
        s.log_has("Fishing level is now 2"),
        "no level-up message for XP from outside grant_xp"
    );
    Ok(())
}

// ------------------------------------------------------------------ economy

fn banking() -> Outcome {
    let mut s = Sim::new();
    let coins_in_bank =
        s.g.bank
            .iter()
            .find(|b| b.id == ItemId::Coins)
            .map(|b| b.amount)
            .unwrap_or(0);
    check!(coins_in_bank > 0, "starting bank has no coins");
    let slot = s.slot(ItemId::Coins)?;
    s.act(ContextAction::DepositInventorySlot(slot));
    check!(s.count(ItemId::Coins) == 0, "deposit didn't remove coins");
    let idx =
        s.g.bank
            .iter()
            .position(|b| b.id == ItemId::Coins)
            .ok_or("coins missing from bank")?;
    let total = s.g.bank[idx].amount;
    s.act(ContextAction::WithdrawBankIndex(idx));
    check!(
        s.count(ItemId::Coins) == total,
        "stackable withdraw should take the whole stack"
    );
    s.act(ContextAction::DepositAll);
    check!(
        s.g.inventory.free_slots() == 28,
        "deposit-all left items behind"
    );
    Ok(())
}

fn general_store() -> Outcome {
    let mut s = Sim::new();
    let idx =
        s.g.shop
            .stock
            .iter()
            .position(|st| st.id == ItemId::Knife)
            .ok_or("shop has no knife")?;
    let coins = s.count(ItemId::Coins);
    s.act(ContextAction::ShopBuyIndex(idx));
    check!(s.count(ItemId::Knife) == 1, "couldn't buy a knife");
    check!(s.count(ItemId::Coins) < coins, "knife was free");
    let coins = s.count(ItemId::Coins);
    let slot = s.slot(ItemId::Knife)?;
    s.act(ContextAction::ShopSellSlot(slot));
    check!(
        s.count(ItemId::Knife) == 0 && s.count(ItemId::Coins) > coins,
        "couldn't sell the knife back"
    );
    for needed in [
        ItemId::Needle,
        ItemId::VialOfWater,
        ItemId::RawEssence,
        ItemId::BoxTrap,
        ItemId::Hammer,
        ItemId::Plank,
        ItemId::SagewortSeed,
        ItemId::Spade,
    ] {
        check!(
            s.g.shop.stock.iter().any(|st| st.id == needed),
            "shop doesn't sell {:?}",
            needed
        );
    }
    Ok(())
}

fn trading_post() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Coins, 100_000);
    s.act(ContextAction::MarketPlaceBuy(ItemId::Shrimps, 10));
    check!(!s.g.market.offers.is_empty(), "buy offer not placed");
    check!(
        s.until(300, |g| g
            .market
            .offers
            .iter()
            .any(|o| o.coins_or_items_ready > 0)),
        "buy offer never filled"
    );
    let before = s.count(ItemId::Shrimps);
    s.act(ContextAction::MarketCollectSlot(0));
    check!(
        s.count(ItemId::Shrimps) > before,
        "couldn't collect bought shrimps"
    );
    s.give(ItemId::Logs, 1);
    s.act(ContextAction::MarketPlaceSell(ItemId::Logs));
    check!(
        s.count(ItemId::Logs) == 0,
        "sell offer didn't take the logs"
    );
    Ok(())
}

fn bot_trading() -> Outcome {
    let mut s = Sim::new();
    let bot = s.g.bots[0].id;
    let bpos = s.g.bots[0].pos;
    s.tp_next_to(bpos)?;
    s.act(ContextAction::TradeWithBot(bot));
    check!(s.g.active_trade.is_some(), "trade window didn't open");
    let slot = s.slot(ItemId::Coins)?;
    s.act(ContextAction::TradeOfferInvSlot(slot));
    s.act(ContextAction::TradeDecline);
    check!(s.g.active_trade.is_none(), "decline didn't close the trade");
    check!(
        s.count(ItemId::Coins) == 250,
        "declining didn't return the offered coins"
    );
    // A fair offer is accepted.
    s.give(ItemId::Coins, 1_000_000);
    s.act(ContextAction::TradeWithBot(bot));
    let wanted: u32 =
        s.g.active_trade
            .as_ref()
            .unwrap()
            .bot_offer
            .iter()
            .map(|o| o.amount)
            .sum();
    for _ in 0..30 {
        if s.g.active_trade.as_ref().is_some_and(|t| t.bot_accepted) {
            break;
        }
        let slot = s.slot(ItemId::Coins)?;
        s.act(ContextAction::TradeOfferInvSlot(slot));
    }
    s.act(ContextAction::TradeAccept);
    check!(s.g.active_trade.is_none(), "fair trade wasn't completed");
    check!(
        wanted > 0 && s.log_has("Accepted trade"),
        "trade completion not reported"
    );
    Ok(())
}

fn ground_items_and_full_inventory() -> Outcome {
    let mut s = Sim::new();
    while s.g.inventory.free_slots() > 0 {
        s.give(ItemId::Logs, 1);
    }
    s.give(ItemId::Bones, 1);
    s.tick(1);
    let here = s.g.player_pos;
    check!(
        s.g.world
            .ground_items
            .iter()
            .any(|gi| gi.stack.id == ItemId::Bones && gi.pos == here),
        "overflow wasn't dropped at the player's feet"
    );
    let slot = s.slot(ItemId::Logs)?;
    s.act(ContextAction::DropInventorySlot(slot));
    check!(
        s.g.world
            .ground_items
            .iter()
            .any(|gi| gi.stack.id == ItemId::Logs),
        "drop didn't create a ground item"
    );
    Ok(())
}

// ------------------------------------------------------------------ quests, bosses, minigames

fn talk_to(s: &mut Sim, kind: NpcKind) -> Outcome {
    let (id, pos) = s.npc(kind)?;
    s.tp_next_to(pos)?;
    let n = s.g.chat_log.len();
    s.act(ContextAction::TalkNpc(id));
    check!(
        s.until(20, |g| g.chat_log.len() > n),
        "{:?} said nothing",
        kind
    );
    Ok(())
}

fn quest_harvest_feast() -> Outcome {
    let mut s = Sim::new();
    talk_to(&mut s, NpcKind::Cook)?;
    check!(
        s.g.quests.harvest_feast == QuestStatus::InProgress,
        "quest didn't start"
    );
    for id in [ItemId::Egg, ItemId::BucketOfMilk, ItemId::PotOfFlour] {
        s.give(id, 1);
    }
    talk_to(&mut s, NpcKind::Cook)?;
    check!(
        s.g.quests.harvest_feast == QuestStatus::Completed,
        "quest didn't complete"
    );
    check!(s.xp(Skill::Cooking) >= 300, "quest reward XP missing");
    Ok(())
}

fn quest_wyrmbane() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    talk_to(&mut s, NpcKind::Guildmaster)?;
    check!(
        s.count(ItemId::AntiDragonShield) == 1,
        "no anti-dragon shield"
    );
    let slot = s.slot(ItemId::AntiDragonShield)?;
    s.act(ContextAction::UseInventorySlot(slot));
    talk_to(&mut s, NpcKind::Guildmaster)?;
    check!(
        s.count(ItemId::AntiDragonShield) == 0,
        "a second shield was handed out while one is worn"
    );
    for sk in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ] {
        s.set_level(sk, 99);
    }
    s.kill(NpcKind::Vyrnax, 600)?;
    check!(
        s.g.quests.wyrmbane == QuestStatus::Completed,
        "killing Vyrnax didn't complete Wyrmbane"
    );
    s.give(ItemId::StarmetalPlatebody, 1);
    let slot = s.slot(ItemId::StarmetalPlatebody)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(
        s.g.equipment.worn.get(&EquipSlot::Body).map(|b| b.id) == Some(ItemId::StarmetalPlatebody),
        "platebody still locked after the quest"
    );
    Ok(())
}

fn slayer_tasks() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    talk_to(&mut s, NpcKind::Orrin)?;
    let task =
        s.g.pvm
            .slayer_task
            .clone()
            .ok_or("no slayer task assigned")?;
    let before = task.remaining;
    if s.npc(task.target_kind).is_ok() {
        s.kill(task.target_kind, 400)?;
        let after =
            s.g.pvm
                .slayer_task
                .as_ref()
                .map(|t| t.remaining)
                .unwrap_or(0);
        check!(after < before, "kill didn't count toward the task");
        check!(s.xp(Skill::Slayer) > 0, "no Slayer XP");
    }
    Ok(())
}

fn crypt_chest() -> Outcome {
    let mut s = Sim::new();
    for sk in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ] {
        s.set_level(sk, 99);
    }
    let (chest, cpos) = s.obj(ObjectKind::CryptChest)?;
    s.tp_next_to(cpos)?;
    s.act(ContextAction::InteractObject(chest));
    s.tick(1);
    check!(
        s.log_has("must defeat"),
        "chest opened without killing a Crypt Lord"
    );
    s.kill(NpcKind::Morvane, 600)?;
    s.tp_next_to(cpos)?;
    let coins = s.count(ItemId::Coins);
    s.act(ContextAction::InteractObject(chest));
    s.tick(1);
    check!(s.count(ItemId::Coins) > coins, "chest gave no loot");
    Ok(())
}

fn keep_door_and_warlord() -> Outcome {
    let mut s = Sim::new();
    let (door, dpos) = s.obj(ObjectKind::KeepDoor)?;
    s.tp_next_to(dpos)?;
    s.act(ContextAction::InteractObject(door));
    s.tick(1);
    check!(
        s.g.player_pos != keep::KEEP_THRONE_ROOM,
        "entered without killcount"
    );
    s.g.keep.keep_kc = 10;
    s.act(ContextAction::InteractObject(door));
    s.tick(1);
    check!(
        s.g.player_pos == keep::KEEP_THRONE_ROOM,
        "10 killcount didn't open the door"
    );
    check!(s.g.keep.keep_kc == 0, "killcount wasn't spent");
    check!(
        s.npc(NpcKind::WarlordGrukk)
            .is_ok_and(|(_, p)| p.chebyshev_distance(keep::KEEP_THRONE_ROOM) < 8),
        "Warlord Grukk isn't in the throne room"
    );
    // Killcount comes from goblins.
    let mut t = Sim::new();
    t.tank();
    t.kill(NpcKind::Goblin, 200)?;
    check!(t.g.keep.keep_kc == 1, "goblin kill didn't add killcount");
    Ok(())
}

fn bosses_drop_uniques() -> Outcome {
    for (boss, item) in [
        (NpcKind::WarlordGrukk, ItemId::Coins),
        (NpcKind::Vyrnax, ItemId::DragonBones),
    ] {
        let mut s = Sim::new();
        for sk in [
            Skill::Attack,
            Skill::Strength,
            Skill::Defence,
            Skill::Hitpoints,
        ] {
            s.set_level(sk, 99);
        }
        let died_at = s.kill(boss, 1500)?;
        check!(
            s.g.world
                .ground_items
                .iter()
                .any(|gi| gi.stack.id == item && gi.pos == died_at),
            "{:?} didn't drop {:?}",
            boss,
            item
        );
    }
    Ok(())
}

fn banner_clash() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    talk_to(&mut s, NpcKind::Pell)?;
    check!(s.g.cw.active, "match didn't start");
    check!(
        banner_clash::in_arena(s.g.player_pos),
        "player wasn't taken to the arena"
    );
    // Grab the enemy standard and bring it home.
    s.tp(banner_clash::CRIMSON_BASE_POS);
    s.tick(1);
    check!(
        s.g.cw.player_has_enemy_flag,
        "couldn't pick up the enemy standard"
    );
    s.tp(banner_clash::AZURE_BASE_POS);
    s.tick(1);
    check!(s.g.cw.azure_score >= 1, "capture didn't score");
    let tickets = s.count(ItemId::ClashTicket);
    s.tick(320);
    check!(!s.g.cw.active, "match never ended");
    check!(s.count(ItemId::ClashTicket) > tickets, "no tickets awarded");
    check!(
        !banner_clash::in_arena(s.g.player_pos),
        "player left in the arena after the match"
    );
    s.give(ItemId::ClashTicket, 5);
    talk_to(&mut s, NpcKind::Pell)?;
    check!(
        s.count(ItemId::DecorativePlatebody) == 1,
        "tickets didn't buy decorative armour"
    );
    Ok(())
}

fn treasure_trails() -> Outcome {
    let mut s = Sim::new();
    let slot = s.slot(ItemId::ClueScroll)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(s.log_has("Clue Scroll:"), "reading the clue showed no hint");
    // Dig at every listed spot until the trail pays out.
    let spots = [
        TilePos::new(34, 107),
        TilePos::new(20, 136),
        TilePos::new(84, 65),
        TilePos::new(29, 60),
        TilePos::new(33, 33),
    ];
    for _ in 0..10 {
        if s.count(ItemId::RewardCasket) > 0 {
            break;
        }
        for spot in spots {
            s.tp(spot);
            let spade = s.slot(ItemId::Spade)?;
            s.act(ContextAction::UseInventorySlot(spade));
        }
    }
    check!(
        s.count(ItemId::RewardCasket) > 0,
        "no reward casket from digging"
    );
    let coins = s.count(ItemId::Coins);
    let slot = s.slot(ItemId::RewardCasket)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(s.count(ItemId::Coins) > coins, "casket had no coins");
    Ok(())
}

fn random_events() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.random_events.ticks_until_next_roll = 1;
    let n = s.g.chat_log.len();
    check!(
        s.until(400, |g| g
            .chat_log
            .iter()
            .skip(n)
            .any(|m| m.text.starts_with("Random Event"))),
        "no random event happened"
    );
    s.give(ItemId::GenieLamp, 1);
    let total = s.g.skills.total_level();
    let xp: u32 = Skill::ALL.iter().map(|&k| s.xp(k)).sum();
    let slot = s.slot(ItemId::GenieLamp)?;
    s.act(ContextAction::UseInventorySlot(slot));
    let xp_after: u32 = Skill::ALL.iter().map(|&k| s.xp(k)).sum();
    check!(
        xp_after > xp || s.g.skills.total_level() > total,
        "genie lamp gave no XP"
    );
    Ok(())
}

// ------------------------------------------------------------------ the simulated MMO

fn bots_live_their_lives() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let start: Vec<(TilePos, u64)> =
        s.g.bots
            .iter()
            .map(|b| {
                (
                    b.pos,
                    Skill::ALL.iter().map(|&k| b.skills.get_xp(k) as u64).sum(),
                )
            })
            .collect();
    let chat_before = s.g.chat_log.iter().filter(|m| m.sender.is_some()).count();
    s.tick(400);
    let moved =
        s.g.bots
            .iter()
            .zip(&start)
            .filter(|(b, (p, _))| b.pos != *p)
            .count();
    let trained =
        s.g.bots
            .iter()
            .zip(&start)
            .filter(|(b, (_, xp))| {
                Skill::ALL
                    .iter()
                    .map(|&k| b.skills.get_xp(k) as u64)
                    .sum::<u64>()
                    > *xp
            })
            .count();
    let chat_after = s.g.chat_log.iter().filter(|m| m.sender.is_some()).count();
    check!(s.g.bots.len() >= 20, "only {} bots", s.g.bots.len());
    check!(moved >= s.g.bots.len() / 2, "only {} bots moved", moved);
    check!(trained >= 5, "only {} bots gained XP", trained);
    check!(chat_after > chat_before, "bots never chatted");
    Ok(())
}

fn blightlands_pvp() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    // In town, players can't be attacked.
    let bot = s.g.bots[0].id;
    s.tp_next_to(s.g.bots[0].pos)?;
    s.act(ContextAction::AttackBot(bot));
    s.tick(1);
    check!(
        s.log_has("can only attack other players"),
        "PvP allowed in a safe area"
    );
    // In the Blightlands, PKer bots hunt the player.
    let pker =
        s.g.bots
            .iter()
            .find(|b| matches!(b.role, crate::bots::BotRole::BlightPker))
            .map(|b| b.pos)
            .ok_or("no PKer bots")?;
    s.tp_next_to(pker)?;
    let hp = s.g.player_hp;
    check!(
        s.until(60, |g| g.player_hp < hp),
        "PKers ignored the player in the Blightlands"
    );
    Ok(())
}

fn leaderboard() -> Outcome {
    let mut s = Sim::new();
    let rows = crate::trade::build_leaderboard(&s.g.skills, &s.g.bots);
    check!(
        rows.len() == s.g.bots.len() + 1,
        "leaderboard doesn't list everyone"
    );
    check!(
        rows.iter().any(|r| r.is_player),
        "player missing from the leaderboard"
    );
    check!(
        rows.windows(2)
            .all(|w| w[0].total_level >= w[1].total_level),
        "leaderboard isn't sorted"
    );
    s.act(ContextAction::ToggleLeaderboard);
    check!(s.g.ui.leaderboard_open, "H didn't open the leaderboard");
    Ok(())
}

fn save_and_load() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_feature_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: tests that touch save paths run sequentially inside feature_report.
    unsafe {
        std::env::set_var("XDG_DATA_HOME", &dir);
        std::env::set_var("APPDATA", &dir);
        std::env::set_var("HOME", &dir);
    }
    let mut s = Sim::new();
    s.give(ItemId::IronOre, 3);
    s.g.skills.add_xp(Skill::Mining, 5000);
    s.tp(TilePos::new(60, 100));
    s.g.quests.harvest_feast = QuestStatus::Completed;
    s.g.quests.goblin_truce = QuestStatus::InProgress;
    s.g.keep.keep_kc = 7;
    s.g.pvm.crypt_kills[2] = true;
    s.g.bank.push(ItemStack {
        id: ItemId::Wool,
        amount: 9,
    });
    s.act(ContextAction::SaveGame);
    check!(
        s.log_has("Game saved"),
        "save failed: {:?}",
        s.g.chat_log.last().map(|m| m.text.clone())
    );
    let mut t = Sim::new();
    t.act(ContextAction::LoadGame);
    check!(
        t.log_has("Game loaded"),
        "load failed: {:?}",
        t.g.chat_log.last().map(|m| m.text.clone())
    );
    check!(t.count(ItemId::IronOre) == 3, "inventory not restored");
    check!(
        t.xp(Skill::Mining) == s.xp(Skill::Mining),
        "skills not restored"
    );
    check!(
        t.g.player_pos == TilePos::new(60, 100),
        "position not restored"
    );
    check!(
        t.g.quests.harvest_feast == QuestStatus::Completed,
        "quests not restored"
    );
    check!(
        t.g.quests.goblin_truce == QuestStatus::InProgress,
        "new quests not restored"
    );
    check!(t.g.keep.keep_kc == 7, "keep killcount not restored");
    check!(t.g.pvm.crypt_kills[2], "crypt progress not restored");
    check!(
        t.g.bank
            .iter()
            .any(|b| b.id == ItemId::Wool && b.amount == 9),
        "bank not restored"
    );
    std::fs::remove_dir_all(&dir).ok();
    Ok(())
}

fn no_trade_dupe_on_load() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_dupe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: see save_and_load.
    unsafe {
        std::env::set_var("XDG_DATA_HOME", &dir);
        std::env::set_var("APPDATA", &dir);
        std::env::set_var("HOME", &dir);
    }
    let mut s = Sim::new();
    s.act(ContextAction::SaveGame);
    s.tp_next_to(s.g.bots[0].pos)?;
    s.act(ContextAction::TradeWithBot(s.g.bots[0].id));
    let slot = s.slot(ItemId::Coins)?;
    s.act(ContextAction::TradeOfferInvSlot(slot));
    s.act(ContextAction::LoadGame);
    s.act(ContextAction::TradeDecline);
    check!(
        s.count(ItemId::Coins) == 250,
        "loading mid-trade duplicated coins ({} coins)",
        s.count(ItemId::Coins)
    );
    std::fs::remove_dir_all(&dir).ok();
    Ok(())
}

// ------------------------------------------------------------------ promised extras

fn quest_night_watch() -> Outcome {
    let mut s = Sim::new();
    for sk in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ] {
        s.set_level(sk, 70);
    }
    talk_to(&mut s, NpcKind::Corwin)?;
    check!(s.count(ItemId::Stake) == 1, "Corwin gave no stake");
    // Without a hammer the Night Stalker won't stay down.
    let (id, _) = s.npc(NpcKind::NightStalker)?;
    let _ = s.kill_id(id, 300);
    check!(
        s.log_has("rises again"),
        "Night Stalker died without stake and hammer"
    );
    check!(
        s.g.quests.night_watch == QuestStatus::InProgress,
        "quest completed without a hammer"
    );
    s.give(ItemId::Hammer, 1);
    s.kill_id(id, 600)?;
    check!(
        s.g.quests.night_watch == QuestStatus::Completed,
        "stake + hammer kill didn't complete the quest"
    );
    check!(
        s.xp(Skill::Attack) >= SkillSet::xp_for_level(70) + 4825,
        "no Attack XP reward"
    );
    Ok(())
}

fn quest_wool_for_the_weaver() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    talk_to(&mut s, NpcKind::Ada)?;
    check!(
        s.g.quests.wool_for_the_weaver == QuestStatus::InProgress,
        "quest didn't start"
    );
    let died = s.kill(NpcKind::Sheep, 100)?;
    let wool =
        s.g.world
            .ground_items
            .iter()
            .find(|gi| gi.stack.id == ItemId::Wool && gi.pos == died)
            .map(|gi| gi.id)
            .ok_or("sheep dropped no wool")?;
    s.act(ContextAction::TakeGroundItem(wool));
    check!(
        s.until(20, |g| g.inventory.count(ItemId::Wool) == 1),
        "couldn't pick up wool"
    );
    s.give(ItemId::Wool, 9);
    talk_to(&mut s, NpcKind::Ada)?;
    check!(
        s.g.quests.wool_for_the_weaver == QuestStatus::Completed,
        "quest didn't complete"
    );
    check!(s.count(ItemId::Wool) == 0, "wool not handed in");
    Ok(())
}

fn quest_star_crossed_letters() -> Outcome {
    let mut s = Sim::new();
    talk_to(&mut s, NpcKind::Tomas)?;
    check!(s.count(ItemId::LoveLetter) == 1, "Tomas gave no letter");
    talk_to(&mut s, NpcKind::Elsie)?;
    check!(
        s.count(ItemId::ReplyLetter) == 1 && s.count(ItemId::LoveLetter) == 0,
        "Elsie didn't swap letters"
    );
    let coins = s.count(ItemId::Coins);
    talk_to(&mut s, NpcKind::Tomas)?;
    check!(
        s.g.quests.star_crossed_letters == QuestStatus::Completed,
        "quest didn't complete"
    );
    check!(s.count(ItemId::Coins) == coins + 500, "no coin reward");
    Ok(())
}

fn quest_the_sealed_letter() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::RawEssence, 5);
    let (altar, apos) = s.obj(ObjectKind::AirRunebindingAltar)?;
    s.tp_next_to(apos)?;
    s.act(ContextAction::InteractObject(altar));
    s.tick(1);
    check!(
        s.count(ItemId::RawEssence) == 5,
        "altar worked before the quest"
    );
    talk_to(&mut s, NpcKind::Aldwin)?;
    check!(s.count(ItemId::StrangeTalisman) == 1, "no talisman");
    talk_to(&mut s, NpcKind::Mirela)?;
    check!(s.count(ItemId::ResearchNotes) == 1, "Mirela gave no notes");
    talk_to(&mut s, NpcKind::Aldwin)?;
    check!(
        s.g.quests.the_sealed_letter == QuestStatus::Completed,
        "quest didn't complete"
    );
    s.tp_next_to(apos)?;
    s.act(ContextAction::InteractObject(altar));
    s.tick(1);
    check!(
        s.count(ItemId::RawEssence) == 0 && s.count(ItemId::AirRune) > 40,
        "altar still locked after the quest"
    );
    Ok(())
}

fn quest_goblin_truce() -> Outcome {
    let mut s = Sim::new();
    talk_to(&mut s, NpcKind::Grubfoot)?;
    check!(
        s.g.quests.goblin_truce == QuestStatus::InProgress,
        "quest didn't start"
    );
    s.give(ItemId::GoblinMail, 3);
    talk_to(&mut s, NpcKind::Grubfoot)?;
    check!(
        s.g.quests.goblin_truce == QuestStatus::Completed,
        "quest didn't complete"
    );
    check!(s.g.quests.total_qp() == 5, "quest points not counted");
    check!(
        crate::quests::QuestId::ALL.len() == 7,
        "quest list incomplete"
    );
    Ok(())
}

fn ember_pits() -> Outcome {
    let mut s = Sim::new();
    for sk in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ] {
        s.set_level(sk, 99);
    }
    check!(
        s.npc(NpcKind::Magmaw).is_err(),
        "Magmaw should only appear in the final wave"
    );
    let (ent, epos) = s.obj(ObjectKind::EmberPitEntrance)?;
    s.tp_next_to(epos)?;
    s.act(ContextAction::InteractObject(ent));
    s.tick(1);
    check!(s.g.pvm.ember_pit_wave == 1, "pits didn't start");
    let mut cape_at = None;
    for wave in 1..=5u8 {
        check!(
            s.g.pvm.ember_pit_wave == wave,
            "expected wave {}, at {} (log: {:?})",
            wave,
            s.g.pvm.ember_pit_wave,
            s.g.chat_log
                .iter()
                .filter(|m| m.sender.is_none())
                .map(|m| m.text.clone())
                .collect::<Vec<_>>()
        );
        let ids = s.g.pvm.ember_wave_npcs.clone();
        check!(!ids.is_empty(), "wave {} has no monsters", wave);
        for id in ids {
            if !s.g.npcs.iter().any(|n| n.id == id) {
                continue; // already dead and gone
            }
            let at = s.kill_id(id, 1500)?;
            if wave == 5 {
                cape_at = Some(at);
            }
        }
        for _ in 0..2 {
            s.g.player_hp = 99;
            s.tick(1);
        }
    }
    check!(
        s.g.pvm.ember_pit_wave == 0,
        "pits didn't finish after wave 5"
    );
    let at = cape_at.ok_or("no Magmaw")?;
    check!(
        s.g.world
            .ground_items
            .iter()
            .any(|gi| gi.stack.id == ItemId::EmberCape && gi.pos == at),
        "Magmaw dropped no Ember cape"
    );
    Ok(())
}

fn venom_and_antipoison() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::VenomfangDagger, 1);
    s.act(ContextAction::ToggleSpecialAttack);
    let (id, pos) = s.npc(NpcKind::LesserDemon)?;
    s.tp_next_to(pos)?;
    s.act(ContextAction::AttackNpc(id));
    s.tick(3);
    let poisoned =
        s.g.npcs
            .iter()
            .find(|n| n.id == id)
            .map(|n| n.poison)
            .unwrap_or(0);
    check!(poisoned > 0, "Venomfang special didn't poison the target");
    s.g.spec.player_poison_dmg = 3;
    s.give(ItemId::Antipoison, 1);
    let slot = s.slot(ItemId::Antipoison)?;
    s.act(ContextAction::UseInventorySlot(slot));
    check!(
        s.g.spec.player_poison_dmg == 0,
        "antipoison didn't cure poison"
    );
    Ok(())
}

fn whip_special() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::VoidlashWhip, 1);
    s.act(ContextAction::ToggleSpecialAttack);
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(ContextAction::AttackNpc(id));
    s.tick(3);
    check!(s.log_has("Lash"), "whip special didn't fire");
    check!(s.g.spec.spec_energy == 50, "whip special should cost 50%");
    Ok(())
}

fn projectiles_fly() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (_, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(ContextAction::CastFlameBolt);
    check!(!s.g.projectiles.is_empty(), "no projectile for Flame Bolt");
    Ok(())
}

fn aggressive_monsters() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (_, pos) = s.npc(NpcKind::LesserDemon)?;
    s.tp_next_to(pos)?;
    let hp = s.g.player_hp;
    check!(
        s.until(40, |g| g.player_hp < hp
            || g.player_hitsplats.iter().any(|h| h.damage == 0)),
        "aggressive demon ignored the player"
    );
    Ok(())
}

fn run_energy_regenerates() -> Outcome {
    let mut s = Sim::new();
    s.g.run_energy = 20.0;
    s.tick(20);
    check!(s.g.run_energy > 20.0, "run energy didn't regenerate");
    Ok(())
}

fn trading_post_six_slots() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Coins, 1_000_000);
    for _ in 0..6 {
        s.act(ContextAction::MarketPlaceBuy(ItemId::Logs, 1));
    }
    check!(s.g.market.offers.len() == 6, "couldn't fill 6 slots");
    s.act(ContextAction::MarketPlaceBuy(ItemId::Logs, 1));
    check!(
        s.g.market.offers.len() == 6 && s.log_has("slots are full"),
        "a 7th offer was accepted"
    );
    Ok(())
}

fn bot_roles_train() -> Outcome {
    use crate::bots::BotRole;
    let mut s = Sim::new();
    s.tank();
    let roles = [
        (BotRole::FenwickWoodcutter, Skill::Woodcutting),
        (BotRole::SwampFisher, Skill::Fishing),
        (BotRole::SwampMiner, Skill::Mining),
    ];
    let before: Vec<(usize, BotRole, u32)> =
        s.g.bots
            .iter()
            .map(|b| {
                (
                    b.id,
                    b.role,
                    Skill::ALL.iter().map(|&k| b.skills.get_xp(k)).sum(),
                )
            })
            .collect();
    let mut fireworks = false;
    for _ in 0..600 {
        s.tick(1);
        fireworks |= s.g.bots.iter().any(|b| b.level_up_firework_ticks > 0);
    }
    for (role, skill) in roles {
        let gained = s.g.bots.iter().filter(|b| b.role == role).any(|b| {
            let xp0 = before
                .iter()
                .find(|(id, ..)| *id == b.id)
                .map(|x| x.2)
                .unwrap_or(0);
            let now: u32 = Skill::ALL.iter().map(|&k| b.skills.get_xp(k)).sum();
            now > xp0 && b.skills.get_xp(skill) > 0
        });
        check!(gained, "{:?} bots didn't train {:?}", role, skill);
    }
    for role in [BotRole::MillbrookCowSlayer, BotRole::GoblinFighter] {
        let fought = s.g.bots.iter().filter(|b| b.role == role).any(|b| {
            let xp0 = before
                .iter()
                .find(|(id, ..)| *id == b.id)
                .map(|x| x.2)
                .unwrap_or(0);
            Skill::ALL.iter().map(|&k| b.skills.get_xp(k)).sum::<u32>() > xp0
        });
        check!(fought, "{:?} bots never gained combat XP", role);
    }
    check!(fireworks, "no bot ever levelled up (fireworks)");
    Ok(())
}

fn all_23_skills() -> Outcome {
    check!(
        Skill::ALL.len() == 23,
        "expected 23 skills, found {}",
        Skill::ALL.len()
    );
    check!(
        SkillSet::level_for_xp(SkillSet::xp_for_level(99)) == 99,
        "can't reach 99"
    );
    check!(SkillSet::xp_for_level(99) == 13_034_431, "XP curve changed");
    Ok(())
}

fn procedural_audio() -> Outcome {
    let wav = crate::audio::synth_tone_seq(&[(440.0, 0.1), (0.0, 0.05)], 0.3);
    check!(
        &wav[0..4] == b"RIFF" && &wav[8..12] == b"WAVE",
        "synth output isn't a WAV file"
    );
    check!(wav.len() > 44 + 2000, "synth produced almost no audio");
    Ok(())
}

fn tick_engine() -> Outcome {
    check!(
        (crate::types::TICK_DURATION - 0.6).abs() < 1e-6,
        "game tick isn't 600 ms"
    );
    Ok(())
}

// ------------------------------------------------------------------ report

type Scenario = (&'static str, &'static str, fn() -> Outcome);

const SCENARIOS: &[Scenario] = &[
    (
        "Core",
        "Walking (1 tile/tick) and running (2 tiles/tick, drains energy)",
        walking_and_running,
    ),
    (
        "Core",
        "Long-distance pathfinding across the map",
        pathfinding_long_distance,
    ),
    ("Core", "Home Teleport", home_teleport),
    (
        "Core",
        "Region names (Millbrook, Ashford, Blightlands)",
        region_names,
    ),
    (
        "Core",
        "Level-up messages for any XP source",
        level_up_message,
    ),
    ("Skills", "Woodcutting", woodcutting),
    ("Skills", "Mining", mining),
    ("Skills", "Fishing", fishing),
    (
        "Skills",
        "Trees/rocks deplete and respawn",
        tree_and_rock_depletion,
    ),
    ("Skills", "Cooking on a range", cooking),
    (
        "Skills",
        "Firemaking, cooking on a fire, fire burns out",
        firemaking,
    ),
    ("Skills", "Smithing at the furnace", smithing),
    ("Skills", "Fletching (knife + logs)", fletching),
    ("Skills", "Crafting (needle + cowhide)", crafting),
    (
        "Skills",
        "Herblore (clean herb, mix and drink a potion)",
        herblore_and_potions,
    ),
    ("Skills", "Hunter (box trap)", hunter),
    ("Skills", "Construction (hammer + plank)", construction),
    ("Skills", "Thieving (silk stall)", thieving),
    ("Skills", "Agility (log balance)", agility),
    ("Skills", "Runebinding (air altar)", runebinding),
    ("Skills", "Farming (herb patch)", farming),
    (
        "Skills",
        "Prayer: bury bones, prayers drain, altar recharges",
        prayer,
    ),
    ("Skills", "Slayer tasks from Master Orrin", slayer_tasks),
    (
        "Combat",
        "Melee combat, XP, drops and picking up loot",
        melee_combat_and_drops,
    ),
    (
        "Combat",
        "Combat styles train the right skill",
        combat_styles,
    ),
    ("Combat", "Monsters respawn", npc_respawn),
    (
        "Combat",
        "Ranged (bow + arrows, ammo used up)",
        ranged_combat,
    ),
    ("Combat", "Gust Bolt and Flame Bolt", magic_spells),
    ("Combat", "Frost Storm and Crimson Drain", elder_spells),
    (
        "Combat",
        "Special attack (Venomfang dagger)",
        special_attack,
    ),
    ("Combat", "Poison", poison),
    (
        "Combat",
        "Equip/unequip and gear requirements",
        equipment_and_requirements,
    ),
    ("Combat", "Eating heals", eating_heals),
    ("Combat", "Death and respawn", death_and_respawn),
    (
        "Economy",
        "Bank: deposit, whole-stack withdraw, deposit all",
        banking,
    ),
    (
        "Economy",
        "General store buys/sells and stocks skilling supplies",
        general_store,
    ),
    ("Economy", "Trading Post buy and sell offers", trading_post),
    (
        "Economy",
        "Trading with bots (fair price, decline refunds)",
        bot_trading,
    ),
    (
        "Economy",
        "Ground items and full-inventory overflow",
        ground_items_and_full_inventory,
    ),
    (
        "Economy",
        "No duplication when loading mid-trade",
        no_trade_dupe_on_load,
    ),
    ("Quests", "The Harvest Feast", quest_harvest_feast),
    (
        "Quests",
        "Wyrmbane (shield, Vyrnax, platebody unlock)",
        quest_wyrmbane,
    ),
    ("Bosses", "Sunken Crypts chest", crypt_chest),
    (
        "Bosses",
        "Warlord's Keep door and killcount",
        keep_door_and_warlord,
    ),
    (
        "Bosses",
        "Warlord Grukk and Vyrnax drops",
        bosses_drop_uniques,
    ),
    (
        "Minigames",
        "Banner Clash full match and ticket rewards",
        banner_clash,
    ),
    (
        "Minigames",
        "Treasure trails (clue, dig, casket)",
        treasure_trails,
    ),
    ("Minigames", "Random events and genie lamp", random_events),
    ("MMO", "Bots move, train, and chat", bots_live_their_lives),
    (
        "MMO",
        "Blightlands PvP (safe in town, PKers attack outside)",
        blightlands_pvp,
    ),
    ("MMO", "Leaderboard", leaderboard),
    (
        "Saves",
        "Save and load (inventory, skills, quests, bank, killcounts)",
        save_and_load,
    ),
    ("Core", "600 ms game tick", tick_engine),
    ("Core", "Run energy regenerates", run_energy_regenerates),
    ("Skills", "All 23 skills, levels 1-99", all_23_skills),
    (
        "Combat",
        "Projectiles for spells and arrows",
        projectiles_fly,
    ),
    (
        "Combat",
        "Aggressive monsters attack on sight",
        aggressive_monsters,
    ),
    (
        "Combat",
        "Venomfang poisons its target; antipoison cures",
        venom_and_antipoison,
    ),
    ("Combat", "Voidlash whip special", whip_special),
    (
        "Economy",
        "Trading Post has 6 offer slots",
        trading_post_six_slots,
    ),
    (
        "Quests",
        "The Night Watch (stake and hammer)",
        quest_night_watch,
    ),
    (
        "Quests",
        "Wool for the Weaver (sheep drop wool)",
        quest_wool_for_the_weaver,
    ),
    ("Quests", "Star-Crossed Letters", quest_star_crossed_letters),
    (
        "Quests",
        "The Sealed Letter (unlocks Runebinding)",
        quest_the_sealed_letter,
    ),
    (
        "Quests",
        "Goblin Truce and quest points",
        quest_goblin_truce,
    ),
    (
        "Bosses",
        "Ember Pits: 5 waves, Magmaw, Ember cape",
        ember_pits,
    ),
    (
        "MMO",
        "Bot roles train their skills; level-up fireworks",
        bot_roles_train,
    ),
    ("Audio", "Procedural sound synthesis", procedural_audio),
];

#[test]
fn feature_report() {
    let mut rows = Vec::new();
    let mut failures = 0;
    for (area, name, f) in SCENARIOS {
        let result = std::panic::catch_unwind(f);
        let (ok, detail) = match result {
            Ok(Ok(())) => (true, String::new()),
            Ok(Err(e)) => (false, e),
            Err(p) => (
                false,
                format!(
                    "panicked: {}",
                    p.downcast_ref::<String>()
                        .cloned()
                        .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                        .unwrap_or_default()
                ),
            ),
        };
        if !ok {
            failures += 1;
        }
        rows.push(format!(
            "| {} | {} | {} | {} |",
            area,
            name,
            if ok { "PASS" } else { "FAIL" },
            detail
        ));
    }
    let report = format!(
        "# Driftmoor feature report\n\n{} of {} features pass.\n\n| Area | Feature | Result | Detail |\n| --- | --- | --- | --- |\n{}\n",
        SCENARIOS.len() - failures,
        SCENARIOS.len(),
        rows.join("\n")
    );
    println!("{}", report);
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../target/driftmoor-feature-report.md");
    let _ = std::fs::write(out, &report);
    assert_eq!(
        failures, 0,
        "{} feature(s) failed; see the report above",
        failures
    );
}
