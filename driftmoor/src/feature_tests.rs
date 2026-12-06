//! Feature harness: every feature the README promises is exercised here by driving a
//! headless game through the same `Command`s that mouse clicks produce, then
//! advancing real 600 ms game ticks.
//!
//! Run all scenarios and get a pass/fail report:
//!     cargo test -p driftmoor feature_report -- --nocapture
//! The report is also written to `target/driftmoor-feature-report.md`.

use crate::banner_clash;
use crate::combat::NpcKind;
use crate::keep;
use crate::quests::QuestStatus;
use crate::sim::command::Command;
use crate::types::{CombatStyle, EquipSlot, ItemId, ItemStack, Prayer, Skill, SkillSet, TilePos};
use crate::world::{ObjectKind, TrapState};
use crate::{GameState, PendingInteraction};
use driftmoor_core::rules::smithing::Job;
use driftmoor_core::settings::{ChatFilter, Settings};
use driftmoor_core::spells::CombatSpell;
use driftmoor_core::walls::{DoorState, Side};

type Outcome = Result<(), String>;

/// An item's Trading Post guide price.
fn guide(item: ItemId) -> u32 {
    driftmoor_core::economy::TradingPost::market_guide_price(item)
}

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
        crate::rng::seed(seed);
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

    fn act(&mut self, a: Command) {
        self.g.apply_command(a);
    }

    /// Loads the last save, confirming the load as the game asks.
    fn load(&mut self) {
        self.act(Command::LoadGame);
        self.act(Command::LoadGame);
    }

    /// Casts a combat spell at an NPC now, as a click on it does once in range.
    fn cast(&mut self, spell: CombatSpell, id: usize) {
        self.act(Command::CastOn(spell, id));
        self.g.cast_at_npc(spell, id);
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
            // Never under a big monster standing at `p`.
            let under = self
                .g
                .npcs
                .iter()
                .any(|n| n.is_alive() && n.pos == p && n.footprint().contains(t));
            // And on the same side of any wall.
            if self.g.world.is_tile_walkable(t) && !under && self.g.world.edges_open(t, p) {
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

    /// The object of `kind` on the named anchor `name` (panics if no place declared it).
    fn anchored(&self, name: &str, kind: ObjectKind) -> Result<(usize, TilePos), String> {
        let p = self.g.world.anchor(name);
        self.g
            .world
            .object_at(p)
            .filter(|o| o.kind == kind)
            .map(|o| (o.id, o.pos))
            .ok_or_else(|| format!("no {kind:?} on the anchor {name:?} at {p:?}"))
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
        self.g.skills.set_xp(s, SkillSet::xp_for_level(lvl));
        self.g.known_levels.insert(s, lvl);
        if s == Skill::Hitpoints {
            self.g.player_hp = lvl;
        }
        if s == Skill::Prayer {
            self.g.prayer_points = lvl as f32;
        }
    }

    /// Copies a bot's melee levels onto the player, so the two are in Blightlands range.
    fn match_bot(&mut self, bot_id: usize) {
        let bot = self
            .g
            .bots
            .iter()
            .find(|b| b.id == bot_id)
            .map(|b| b.skills.clone());
        for k in [
            Skill::Attack,
            Skill::Strength,
            Skill::Defence,
            Skill::Hitpoints,
        ] {
            let lvl = bot.as_ref().map_or(1, |b| b.get_level(k));
            self.set_level(k, lvl);
        }
    }

    fn log_has(&self, text: &str) -> bool {
        self.g.chat_log.iter().any(|m| m.text.contains(text))
    }

    fn equip(&mut self, slot: EquipSlot, id: ItemId, amount: u32) {
        self.g.equipment.worn.insert(
            slot,
            ItemStack {
                id,
                amount,
                noted: false,
            },
        );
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

    /// Fights an NPC until it dies, then waits for its loot to land; returns where it died.
    fn kill_id(&mut self, id: usize, max_ticks: u32) -> Result<TilePos, String> {
        let fell = self.fight_to_death(id, max_ticks)?;
        self.tick(crate::sim::combat::DROP_DELAY_TICKS as u32);
        Ok(fell)
    }

    /// Fights an NPC until the tick it dies; returns where it died.
    fn fight_to_death(&mut self, id: usize, max_ticks: u32) -> Result<TilePos, String> {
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
        self.act(Command::AttackNpc(id));
        let mut last = pos;
        for _ in 0..max_ticks {
            match self.g.npcs.iter().find(|n| n.id == id) {
                Some(n) if n.is_alive() => last = n.pos,
                _ => return Ok(last),
            }
            if self.g.pending_interaction.is_none() {
                self.act(Command::AttackNpc(id));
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
    s.act(Command::WalkHere(goal));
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
    s.act(Command::WalkHere(start));
    s.tick(2);
    check!(
        s.g.player_pos.chebyshev_distance(goal) == 4,
        "running should move 2 tiles per tick"
    );
    check!(s.g.run_energy < energy, "running should drain energy");
    // A 2-tile run step remembers the tile in between, so it is drawn through it.
    let mid = s.g.player_mid_pos;
    check!(
        mid.is_some_and(|m| m.chebyshev_distance(s.g.player_prev_pos) == 1
            && m.chebyshev_distance(s.g.player_pos) == 1),
        "a run step didn't record its middle tile: {mid:?}"
    );
    Ok(())
}

/// Bridges are raised decks over their rivers (#75): walking across one, the player
/// climbs its end ramp onto the span, stands high above the water there, and comes down
/// to the far bank's ground.
fn walking_over_a_raised_bridge() -> Outcome {
    use driftmoor_core::worldgen::heights::BRIDGE_RISE;
    let mut s = Sim::new();
    let me = s.g.player_pos;
    // The nearest bridge tile at its full rise on a bridge that runs east-west.
    let heights = s.g.world.heights.clone();
    let span = (0..crate::types::MAP_HEIGHT)
        .flat_map(|y| (0..crate::types::MAP_WIDTH).map(move |x| TilePos::new(x, y)))
        .filter(|p| {
            heights
                .deck(p.x, p.y)
                .is_some_and(|d| d.bridge && d.along_x && d.center() >= BRIDGE_RISE - 0.01)
        })
        .min_by_key(|p| p.chebyshev_distance(me))
        .ok_or("no raised bridge on the map")?;
    let end = |dx: i32| {
        let mut x = span.x;
        while heights.deck(x, span.y).is_some() {
            x += dx;
        }
        TilePos::new(x, span.y)
    };
    let (west, east) = (end(-1), end(1));
    check!(
        s.g.world.is_tile_walkable(west) && s.g.world.is_tile_walkable(east),
        "the bridge at {span:?} has no banks"
    );
    s.tp(west);
    s.g.running = false;
    s.act(Command::WalkHere(east));
    let ground = |g: &GameState| {
        let p = crate::render::camera::interp_run_vec3(
            g.player_prev_pos,
            g.player_mid_pos,
            g.player_pos,
            1.0,
        );
        (
            g.player_pos,
            crate::render::camera::on_ground(&g.world, p).y,
        )
    };
    let mut walk = vec![ground(&s.g)];
    for _ in 0..(east.x - west.x + 6) {
        s.tick(1);
        walk.push(ground(&s.g));
    }
    check!(s.g.player_pos == east, "never crossed: {walk:?}");
    let bank = |p: TilePos| s.g.world.height_at(p.x as f32 + 0.5, p.y as f32 + 0.5);
    let top = walk.iter().map(|w| w.1).fold(f32::MIN, f32::max);
    check!(
        top >= bank(west).min(bank(east)) + BRIDGE_RISE - 0.01,
        "the span is not raised: {walk:?}"
    );
    check!(
        (walk.last().unwrap().1 - bank(east)).abs() < 1e-4,
        "not back on the ground: {walk:?}"
    );
    for (p, y) in &walk {
        if let Some(level) = s.g.world.heights.water_level(p.x, p.y) {
            check!(*y > level, "in the water at {p:?}: {walk:?}");
        }
    }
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

/// Home Teleport channels for 24 ticks, is cancelled by a step or a hit, can't start in
/// combat or deep in the Blightlands, and then waits 30 minutes; city teleports land 3 ticks
/// after the cast (OSRS wiki: Lumbridge Home Teleport, Varrock Teleport).
fn home_teleport() -> Outcome {
    use driftmoor_core::rules::teleport::{CITY_TICKS, HOME_COOLDOWN, HOME_TICKS};
    let mut s = Sim::new();
    let home = s.g.world.anchor("Millbrook home teleport");
    let at_home = |g: &GameState| g.player_pos.chebyshev_distance(home) <= 2;
    let start = s.g.world.anchor("Ashford square");
    s.tp(start);
    s.act(Command::CastHomeTeleport);
    s.tick(HOME_TICKS - 1);
    check!(s.g.player_pos == start, "home teleport landed early");
    check!(
        s.until(2, at_home),
        "home teleport landed at {:?}",
        s.g.player_pos
    );
    // The cooldown.
    s.tp(start);
    s.act(Command::CastHomeTeleport);
    s.tick(HOME_TICKS + 2);
    check!(
        s.g.player_pos == start && s.log_has("wait another 30 minutes"),
        "home teleport worked again straight away"
    );
    s.g.home_teleport_cooldown = 0;
    // A step cancels it.
    s.act(Command::CastHomeTeleport);
    s.tick(3);
    let step = tile_in_line(&s, start, 2)?;
    s.act(Command::WalkHere(step));
    s.tick(HOME_TICKS);
    check!(
        !at_home(&s.g) && s.log_has("teleport was interrupted"),
        "walking didn't cancel home teleport"
    );
    // A hit cancels it.
    s.tp(start);
    s.act(Command::CastHomeTeleport);
    s.tick(3);
    s.g.pending_hits.push(crate::sim::hits::PendingHit {
        target: crate::sim::hits::HitTarget::Player,
        damage: 1,
        land_tick: s.g.tick_count + 1,
    });
    s.tick(HOME_TICKS);
    check!(!at_home(&s.g), "a hit didn't cancel home teleport");
    // Not in combat.
    s.g.fighting = Some((PendingInteraction::AttackNpc(0), s.g.tick_count));
    s.act(Command::CastHomeTeleport);
    check!(
        s.g.teleporting.is_none() && s.log_has("can't use that in combat"),
        "home teleport started in combat"
    );
    s.g.fighting = None;
    // City teleports land 3 ticks after the cast.
    s.set_level(Skill::Magic, 99);
    s.give(ItemId::LawRune, 5);
    s.give(ItemId::AirRune, 15);
    s.give(ItemId::FireRune, 5);
    s.give(ItemId::EarthRune, 5);
    s.tp(start);
    s.act(Command::CastTeleport(0));
    check!(s.g.teleporting.is_some(), "the city teleport didn't start");
    s.tick(CITY_TICKS - 1);
    check!(s.g.player_pos == start, "the city teleport landed early");
    s.tick(1);
    check!(s.g.player_pos != start, "the city teleport never landed");
    check!(
        HOME_COOLDOWN == 3000,
        "home teleport cooldown isn't 30 minutes"
    );
    Ok(())
}

fn region_names() -> Outcome {
    let s = Sim::new();
    for (place, expect) in [
        ("Millbrook start", "Millbrook"),
        ("Ashford square", "Ashford"),
        ("Blightlands demons", "Blightlands"),
    ] {
        let pos = s.g.world.anchor(place);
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
    s.act(Command::InteractObject(id));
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

/// Ticks from the click to the first success at level 99. Each case must be certain at 99 (a
/// bronze axe on a tree is not, so trees use starmetal). The tool sets the interval for mining;
/// trees and nets have a fixed one (OSRS wiki: Woodcutting, Pickaxe, Game tick/Action lengths).
fn first_success_tick(
    kind: ObjectKind,
    product: ItemId,
    skill: Skill,
    tool: Option<ItemId>,
) -> Result<u32, String> {
    let mut s = Sim::new();
    s.tank();
    s.set_level(skill, 99);
    if let Some(t) = tool {
        s.give(t, 1);
    }
    let (id, pos) = s.obj(kind)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    for t in 1..=20 {
        s.tick(1);
        // A net at 99 catches anchovies or, failing that, shrimps: either is a success.
        let anchovies = product == ItemId::RawShrimps && s.count(ItemId::RawAnchovies) > 0;
        if s.count(product) > 0 || anchovies {
            return Ok(t);
        }
    }
    Err(format!("no {:?} in 20 ticks at level 99", product))
}

fn gathering_roll_intervals() -> Outcome {
    let cases = [
        (
            ObjectKind::Tree,
            ItemId::Logs,
            Skill::Woodcutting,
            Some(ItemId::StarmetalAxe),
            4,
        ),
        (
            ObjectKind::CopperRock,
            ItemId::CopperOre,
            Skill::Mining,
            None,
            8,
        ),
        (
            ObjectKind::CopperRock,
            ItemId::CopperOre,
            Skill::Mining,
            Some(ItemId::StarmetalPickaxe),
            3,
        ),
        (
            ObjectKind::FishingSpotNet,
            ItemId::RawShrimps,
            Skill::Fishing,
            None,
            6,
        ),
    ];
    for (kind, product, skill, tool, want) in cases {
        let got = first_success_tick(kind, product, skill, tool)?;
        check!(
            got == want,
            "{:?} with {:?}: first success on tick {}, expected {}",
            kind,
            tool,
            got,
            want
        );
    }
    Ok(())
}

/// Oak logs gathered in `ticks` at `level`, clicking the nearest oak again whenever it falls.
fn oak_logs_in(ticks: u32, level: u32, axe: Option<ItemId>) -> Result<u32, String> {
    let mut s = Sim::new();
    s.tank();
    s.set_level(Skill::Woodcutting, level);
    if let Some(a) = axe {
        s.give(a, 1);
    }
    let (id, pos) = s.obj(ObjectKind::OakTree)?;
    s.tp_next_to(pos)?;
    let mut logs = 0;
    for _ in 0..ticks {
        if s.g.pending_interaction.is_none() {
            s.act(Command::InteractObject(id));
        }
        s.tick(1);
        // Put logs aside so the pack never fills.
        let n = s.count(ItemId::OakLogs);
        s.g.inventory.remove_amount(ItemId::OakLogs, n);
        logs += n;
    }
    Ok(logs)
}

/// Success chance rises with level and axe tier (OSRS wiki: Skilling success rate, Oak tree).
fn gathering_level_and_tool_matter() -> Outcome {
    let low = oak_logs_in(300, 15, None)?;
    let high = oak_logs_in(300, 99, None)?;
    let bronze_41 = oak_logs_in(300, 41, None)?;
    let starmetal = oak_logs_in(300, 41, Some(ItemId::StarmetalAxe))?;
    check!(
        high > low,
        "level 99 cut {} oak logs, level 15 cut {}",
        high,
        low
    );
    check!(
        starmetal > bronze_41,
        "starmetal axe cut {} oak logs, bronze cut {}",
        starmetal,
        bronze_41
    );
    Ok(())
}

/// The burn chance falls with Cooking level; shrimps never burn from level 34 on a fire or
/// range (OSRS wiki: Shrimps).
fn cooking_burn_chance() -> Outcome {
    fn burnt_of(level: u32, n: u32) -> Result<u32, String> {
        let mut s = Sim::new();
        s.set_level(Skill::Cooking, level);
        s.give(ItemId::RawShrimps, n);
        let (_, pos) = s.obj(ObjectKind::CookingRange)?;
        s.tp_next_to(pos)?;
        let job = crate::sim::making::MakeJob::Cook(ItemId::RawShrimps, pos);
        s.act(Command::Make(job, 0));
        s.until(n * 4 + 4, |g| g.inventory.count(ItemId::RawShrimps) == 0);
        check!(
            s.count(ItemId::RawShrimps) == 0,
            "not all shrimps were cooked"
        );
        Ok(s.count(ItemId::BurntShrimps))
    }
    let at_1 = burnt_of(1, 20)?;
    let at_34 = burnt_of(34, 20)?;
    check!(at_1 > 0, "no shrimps burnt at Cooking 1");
    check!(at_34 == 0, "{} shrimps burnt at Cooking 34", at_34);
    // Meat burns too, until level 34.
    for (level, burns) in [(1, true), (34, false)] {
        let mut s = Sim::new();
        s.set_level(Skill::Cooking, level);
        s.give(ItemId::RawBeef, 20);
        let (_, pos) = s.obj(ObjectKind::CookingRange)?;
        s.tp_next_to(pos)?;
        let job = crate::sim::making::MakeJob::Cook(ItemId::RawBeef, pos);
        s.act(Command::Make(job, 0));
        s.until(90, |g| g.inventory.count(ItemId::RawBeef) == 0);
        let burnt = s.count(ItemId::BurntMeat);
        check!(
            (burnt > 0) == burns,
            "{} meat burnt at Cooking {}",
            burnt,
            level
        );
    }
    Ok(())
}

fn tree_and_rock_depletion() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, pos) = s.obj(ObjectKind::CopperRock)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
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
    // New characters already carry a few cooked shrimps.
    let shrimps_before = s.count(ItemId::Shrimps);
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(s.count(ItemId::RawShrimps) == 0, "raw shrimps not used");
    let cooked = s.count(ItemId::Shrimps) > shrimps_before || s.count(ItemId::BurntShrimps) > 0;
    check!(cooked, "no cooked or burnt shrimps");
    check!(
        s.count(ItemId::BurntShrimps) > 0 || s.xp(Skill::Cooking) > before,
        "cooking gave no XP"
    );
    Ok(())
}

/// Lighting takes chance rolls every 4 ticks; once lit, the player steps west off the fire,
/// so logs go down in a line; oaks need level 15 (OSRS wiki: Firemaking).
fn firemaking() -> Outcome {
    let mut s = Sim::new();
    s.tp(s.g.world.anchor("Millbrook farm strip"));
    s.give(ItemId::OakLogs, 1);
    let slot = s.slot(ItemId::OakLogs)?;
    s.act(Command::UseInventorySlot(slot));
    s.tick(10);
    check!(
        s.count(ItemId::OakLogs) == 1 && s.log_has("Firemaking level of 15"),
        "oak logs burnt at Firemaking 1"
    );
    s.g.inventory.remove_amount(ItemId::OakLogs, 1);
    s.give(ItemId::Logs, 3);
    let slot = s.slot(ItemId::Logs)?;
    let before = s.xp(Skill::Firemaking);
    let here = s.g.player_pos;
    let fire_at = |g: &GameState, p: TilePos| {
        g.world
            .objects
            .iter()
            .any(|o| o.kind == ObjectKind::Fire && o.pos == p)
    };
    s.act(Command::UseInventorySlot(slot));
    s.tick(3);
    check!(
        !fire_at(&s.g, here),
        "the fire caught before the first attempt"
    );
    check!(s.until(80, |g| fire_at(g, here)), "no fire was lit");
    let west = TilePos::new(here.x - 1, here.y);
    if s.g.world.is_tile_walkable(west) {
        check!(
            s.until(2, |g| g.player_pos == west),
            "the player didn't step west off the fire, but to {:?}",
            s.g.player_pos
        );
        // A second log from there goes down beside the first.
        let slot = s.slot(ItemId::Logs)?;
        s.act(Command::UseInventorySlot(slot));
        check!(
            s.until(80, |g| fire_at(g, west)),
            "the second fire wasn't lit in line"
        );
    }
    check!(s.xp(Skill::Firemaking) > before, "no Firemaking XP");
    check!(s.count(ItemId::Logs) < 3, "logs not used");
    // Cook on the fire, then it burns out.
    s.give(ItemId::RawShrimps, 1);
    let (fire, _) = s.obj(ObjectKind::Fire)?;
    s.act(Command::InteractObject(fire));
    s.tick(2);
    check!(
        s.count(ItemId::RawShrimps) == 0,
        "couldn't cook on the fire"
    );
    // It burns for 100 to 198 ticks from lighting (a seeded roll): wait out what's left.
    let left =
        s.g.world
            .fire_left(here)
            .ok_or("the first fire is already out")?;
    check!(
        s.until(left + 1, |g| !g
            .world
            .objects
            .iter()
            .any(|o| o.kind == ObjectKind::Fire && o.pos == here)),
        "fire never burnt out"
    );
    Ok(())
}

fn smithing() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::CopperOre, 3);
    s.give(ItemId::TinOre, 3);
    let (id, pos) = s.obj(ObjectKind::Furnace)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.count(ItemId::BronzeBar) == 1,
        "first bar not made at once"
    );
    check!(
        s.count(ItemId::BronzeSword) == 0,
        "the furnace made a sword"
    );
    // One bar every 4 ticks until the ore runs out.
    check!(
        s.until(12, |g| g.inventory.count(ItemId::BronzeBar) == 3),
        "didn't keep smelting"
    );
    check!(s.count(ItemId::CopperOre) == 0, "ore not used");
    s.tick(5);
    check!(s.log_has("run out of ore"), "no out-of-ore message");
    // 3 x 6.2 XP.
    check!(
        s.xp(Skill::Smithing) == 18,
        "smelt XP {}",
        s.xp(Skill::Smithing)
    );
    // Steel needs level 30: shown in the menu, refused at the furnace.
    s.give(ItemId::IronOre, 1);
    s.give(ItemId::Coal, 2);
    s.act(Command::Forge(id, Job::Smelt(2)));
    s.tick(2);
    check!(s.log_has("Smithing level of 30"), "steel smelted below 30");
    check!(s.count(ItemId::Coal) == 2, "coal used anyway");

    // The anvil needs a hammer, then smiths the chosen item from the bars.
    let (anvil, apos) = s.obj(ObjectKind::Anvil)?;
    s.tp_next_to(apos)?;
    s.act(Command::InteractObject(anvil));
    s.tick(2);
    check!(s.log_has("need a hammer"), "smithed without a hammer");
    s.give(ItemId::Hammer, 1);
    s.set_level(Skill::Smithing, 7);
    let helm = driftmoor_core::rules::smithing::SMITHS
        .iter()
        .position(|r| r.item == ItemId::BronzeFullHelm)
        .ok_or("no helm recipe")?;
    let xp = s.xp(Skill::Smithing);
    s.act(Command::Forge(anvil, Job::Smith(helm)));
    s.tick(2);
    check!(
        s.count(ItemId::BronzeFullHelm) == 1 && s.count(ItemId::BronzeBar) == 1,
        "helm not smithed from 2 bars"
    );
    check!(s.xp(Skill::Smithing) == xp + 25, "helm should give 25 XP");
    // Walking away stops the job; one bar is not enough for a second helm anyway.
    s.tick(6);
    check!(s.log_has("enough bars"), "no out-of-bars message");
    check!(s.g.forging.is_none(), "still forging");
    Ok(())
}

/// Logs -> arrow shafts -> headless arrows -> bronze arrows, and an unstrung bow strung,
/// each step with its level and XP. The knife asks when there is more than one thing it
/// could make (#162, #91).
fn fletching() -> Outcome {
    use crate::rules::fletching::RECIPES;
    let recipe = |label: &str| RECIPES.iter().position(|r| r.label.contains(label));
    let mut s = Sim::new();
    s.g.inventory = crate::items::Inventory::default();
    s.give(ItemId::Knife, 1);
    s.give(ItemId::Logs, 2);
    s.give(ItemId::Feather, 20);
    s.give(ItemId::BronzeArrowtips, 10);
    s.give(ItemId::Bowstring, 1);
    let xp = s.xp(Skill::Fletching);
    // The knife offers shafts and the (greyed) bow; one batch of shafts is picked.
    let knife = s.slot(ItemId::Knife)?;
    s.act(Command::UseInventorySlot(knife));
    let menu =
        s.g.ui
            .make_menu
            .clone()
            .ok_or("the knife didn't open the menu")?;
    check!(
        menu.len() == 2 && menu[0].can && !menu[1].can,
        "the knife's menu at level 1 is {menu:?}"
    );
    s.act(Command::Make(menu[0].job, 1));
    check!(
        s.count(ItemId::ArrowShaft) == 15 && s.count(ItemId::Logs) == 1,
        "one log should make 15 arrow shafts"
    );
    check!(s.xp(Skill::Fletching) == xp + 5, "shafts should give 5 XP");
    s.give(ItemId::OakLogs, 1);
    s.act(Command::Fletch(recipe("Oak logs").ok_or("no oak recipe")?));
    check!(
        s.log_has("Fletching level of 15") && s.count(ItemId::OakLogs) == 1,
        "oak shafts should need level 15"
    );
    let feather = s.slot(ItemId::Feather)?;
    s.act(Command::UseInventorySlot(feather));
    check!(
        s.count(ItemId::HeadlessArrow) == 15
            && s.count(ItemId::ArrowShaft) == 0
            && s.count(ItemId::Feather) == 5,
        "15 feathers on 15 shafts should make 15 headless arrows"
    );
    check!(
        s.xp(Skill::Fletching) == xp + 20,
        "headless arrows should give 15 XP"
    );
    let tips = s.slot(ItemId::BronzeArrowtips)?;
    s.act(Command::UseInventorySlot(tips));
    check!(
        s.count(ItemId::BronzeArrow) == 10 && s.count(ItemId::HeadlessArrow) == 5,
        "10 tips should make a short batch of 10 arrows"
    );
    s.set_level(Skill::Fletching, 5);
    let knife = s.slot(ItemId::Knife)?;
    s.act(Command::UseInventorySlot(knife));
    check!(
        s.g.ui
            .make_menu
            .as_ref()
            .is_some_and(|m| m.iter().filter(|c| c.can).count() == 2)
            && s.count(ItemId::Logs) == 1,
        "with two choices the knife should ask, not pick"
    );
    s.act(Command::Fletch(
        recipe("Unstrung shortbow").ok_or("no bow recipe")?,
    ));
    let string = s.slot(ItemId::Bowstring)?;
    s.act(Command::UseInventorySlot(string));
    check!(
        s.count(ItemId::Shortbow) == 1 && s.count(ItemId::UnstrungShortbow) == 0,
        "the bowstring should string the bow"
    );
    Ok(())
}
/// Cowhide -> leather at the tanner for a coin each -> gloves, boots or a body with a needle
/// and thread, each at its Crafting level; a spool of thread lasts five items (#91).
fn crafting() -> Outcome {
    use crate::sim::making::MakeJob;
    let mut s = Sim::new();
    s.g.inventory = crate::items::Inventory::default();
    s.give(ItemId::Needle, 1);
    s.give(ItemId::Cowhide, 6);
    s.give(ItemId::Coins, 10);
    // A raw hide can't be sewn.
    s.act(Command::UseItemOn(
        s.slot(ItemId::Needle)?,
        s.slot(ItemId::Cowhide)?,
    ));
    check!(
        s.log_has("tanned") && s.count(ItemId::Cowhide) == 6 && s.xp(Skill::Crafting) == 0,
        "a needle on a raw hide should say to tan it first"
    );
    let (id, pos) = s.npc(NpcKind::Tanner)?;
    s.tp_next_to(pos)?;
    s.act(Command::TalkNpc(id));
    check!(
        s.until(10, |g| g.inventory.count(ItemId::Leather) == 6),
        "the tanner didn't tan the hides"
    );
    check!(
        s.count(ItemId::Cowhide) == 0 && s.count(ItemId::Coins) == 4,
        "tanning six hides should cost six coins, left {}",
        s.count(ItemId::Coins)
    );
    // No thread, no sewing.
    s.act(Command::UseInventorySlot(s.slot(ItemId::Needle)?));
    check!(
        s.log_has("thread") && s.g.ui.make_menu.is_none(),
        "sewing without thread should say so"
    );
    s.give(ItemId::Thread, 1);
    s.act(Command::UseItemOn(
        s.slot(ItemId::Leather)?,
        s.slot(ItemId::Thread)?,
    ));
    let menu =
        s.g.ui
            .make_menu
            .clone()
            .ok_or("leather and thread opened no menu")?;
    let products: Vec<_> = menu.iter().map(|c| (c.product, c.can)).collect();
    check!(
        products
            == vec![
                (ItemId::LeatherGloves, true),
                (ItemId::LeatherBoots, false),
                (ItemId::LeatherBody, false),
            ],
        "at Crafting 1 the menu is {products:?}"
    );
    // Make All gloves: the one spool runs out after five.
    s.act(Command::Make(menu[0].job, 0));
    s.tick(20);
    check!(
        s.count(ItemId::LeatherGloves) == 5
            && s.count(ItemId::Thread) == 0
            && s.count(ItemId::Leather) == 1,
        "one spool should sew five gloves, made {}",
        s.count(ItemId::LeatherGloves)
    );
    check!(
        s.xp(Skill::Crafting) == 69,
        "five gloves should give 69 XP, got {}",
        s.xp(Skill::Crafting)
    );
    // A body needs Crafting 14.
    s.give(ItemId::Thread, 1);
    let body = MakeJob::Sew(2);
    s.act(Command::Make(body, 1));
    check!(
        s.log_has("Crafting level of 14") && s.count(ItemId::LeatherBody) == 0,
        "a leather body was sewn below level 14"
    );
    s.set_level(Skill::Crafting, 14);
    let xp = s.xp(Skill::Crafting);
    s.act(Command::Make(body, 1));
    check!(
        s.count(ItemId::LeatherBody) == 1 && s.xp(Skill::Crafting) == xp + 25,
        "a leather body should give 25 XP"
    );
    check!(
        s.g.save_data().thread_used == 1 && s.count(ItemId::Needle) == 1,
        "the spool's use should be saved and the needle kept"
    );
    Ok(())
}
fn hunter() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::BoxTrap, 1);
    // The trap goes on the ground, prey comes by, and the player checks it.
    let mut caught = false;
    for _ in 0..20 {
        let here = s.g.player_pos;
        let slot = s.slot(ItemId::BoxTrap)?;
        s.act(Command::UseInventorySlot(slot));
        check!(s.count(ItemId::BoxTrap) == 0, "box trap wasn't laid");
        let trap =
            s.g.world
                .objects
                .iter()
                .find(|o| o.pos == here && matches!(o.kind, ObjectKind::BoxTrap(_)))
                .map(|o| o.id)
                .ok_or("no trap object on the ground")?;
        check!(
            s.until(25, |g| g.world.objects.iter().any(
                |o| o.id == trap && o.kind != ObjectKind::BoxTrap(TrapState::Set)
            )),
            "nothing came by the trap"
        );
        s.tick(10);
        check!(
            s.count(ItemId::BoxTrap) == 0,
            "the trap came back on its own"
        );
        let full =
            s.g.world
                .objects
                .iter()
                .any(|o| o.id == trap && o.kind == ObjectKind::BoxTrap(TrapState::Caught));
        // Step off the tile, then check or pick up the trap.
        let off = tile_in_line(&s, here, 1)?;
        s.tp(off);
        s.act(Command::InteractObject(trap));
        check!(
            s.until(10, |g| g.inventory.contains(ItemId::BoxTrap)),
            "couldn't pick the trap up"
        );
        check!(
            !s.g.world.objects.iter().any(|o| o.id == trap),
            "trap object left behind"
        );
        if full {
            caught = true;
            break;
        }
    }
    check!(caught, "box trap caught nothing in 20 tries");
    check!(s.count(ItemId::Sparkhopper) == 1, "no sparkhopper");
    check!(s.xp(Skill::Hunter) == 95, "no Hunter XP");
    Ok(())
}

fn construction() -> Outcome {
    use driftmoor_core::rules::construction::{PIECES, STANDS_FOR};
    let mut s = Sim::new();
    s.give(ItemId::Hammer, 1);
    s.give(ItemId::Plank, 6);
    s.give(ItemId::Nails, 3);
    // A hammer on its own builds nothing and gives no XP.
    let slot = s.slot(ItemId::Hammer)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.count(ItemId::Plank) == 6 && s.xp(Skill::Construction) == 0,
        "hammering a plank still gives free XP"
    );
    // A plot builds the best piece the level allows: a rough stool at level 1.
    let (id, pos) = s.obj(ObjectKind::BuildingPlot)?;
    s.tp_next_to(pos)?;
    s.act(Command::Build(id, 1));
    s.tick(3);
    check!(
        s.log_has("level of 4") && s.count(ItemId::Plank) == 6,
        "a bookshelf was built below its level"
    );
    s.act(Command::InteractObject(id));
    check!(
        s.until(10, |g| g.inventory.count(ItemId::Plank) == 4),
        "no stool was built"
    );
    check!(
        s.count(ItemId::Nails) == 1 && s.xp(Skill::Construction) == PIECES[0].xp,
        "the stool should take 2 nails and give {} XP",
        PIECES[0].xp
    );
    let built = |s: &Sim| {
        s.g.world
            .objects
            .iter()
            .any(|o| o.id == id && o.depleted_ticks > 0)
    };
    check!(built(&s), "the plot doesn't show the stool");
    // While the stool stands nothing more is built there.
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(s.count(ItemId::Plank) == 4, "built on an occupied plot");
    check!(
        s.until(STANDS_FOR + 5, |g| !g
            .world
            .objects
            .iter()
            .any(|o| o.id == id && o.depleted_ticks > 0)),
        "the stool was never carted away"
    );
    // One nail short: nothing is built.
    s.act(Command::InteractObject(id));
    s.tick(3);
    check!(
        s.count(ItemId::Plank) == 4 && s.log_has("nails"),
        "built without enough nails"
    );
    Ok(())
}

fn herblore_and_potions() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::GrimySagewort, 1);
    s.give(ItemId::VialOfWater, 1);
    s.give(ItemId::MarshBeetle, 1);
    let slot = s.slot(ItemId::GrimySagewort)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.log_has("Herblore level of 3"), "cleaned below Herblore 3");
    check!(s.count(ItemId::GrimySagewort) == 1, "herb cleaned anyway");
    s.set_level(Skill::Herblore, 3);
    let xp = s.xp(Skill::Herblore);
    s.act(Command::UseInventorySlot(slot));
    check!(s.count(ItemId::CleanSagewort) == 1, "herb not cleaned");
    let slot = s.slot(ItemId::CleanSagewort)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.count(ItemId::SagewortPotionUnf) == 1 && s.count(ItemId::VialOfWater) == 0,
        "no unfinished potion"
    );
    let slot = s.slot(ItemId::MarshBeetle)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.count(ItemId::AttackPotion) == 1, "no attack potion");
    // 2.5 + 25 XP.
    check!(
        s.xp(Skill::Herblore) == xp + 27,
        "herblore XP {}",
        s.xp(Skill::Herblore) - xp
    );

    // A dose boosts Attack by 3 + 10% without any XP, and wears off a level a minute.
    s.set_level(Skill::Attack, 60);
    let att_xp = s.xp(Skill::Attack);
    let slot = s.slot(ItemId::AttackPotion)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.count(ItemId::AttackPotion2) == 1, "dose not used");
    check!(s.xp(Skill::Attack) == att_xp, "the potion gave XP");
    check!(
        s.g.skills.boosted_level(Skill::Attack) == 69,
        "boosted to {}",
        s.g.skills.boosted_level(Skill::Attack)
    );
    check!(
        s.g.skills.get_level(Skill::Attack) == 60,
        "base level changed"
    );
    s.tick(101);
    check!(
        s.g.skills.boosted_level(Skill::Attack) == 68,
        "boost didn't wear off"
    );
    // A second dose tops the boost back up but doesn't stack.
    let slot = s.slot(ItemId::AttackPotion2)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.g.skills.boosted_level(Skill::Attack) == 69,
        "dose stacked"
    );
    s.tick(3);
    let slot = s.slot(ItemId::AttackPotion1)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.count(ItemId::Vial) == 1 && s.log_has("finished your potion"),
        "last dose didn't leave a vial"
    );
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
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(s.xp(skill) > before, "no {:?} XP from {:?}", skill, kind);
    check!(after(&s), "{}", what);
    Ok(())
}

/// The silk stall needs Thieving 20 and gives a roll of silk for 24 XP; a guard who sees
/// the theft stops it and attacks (#187).
fn thieving() -> Outcome {
    use crate::world::ObjectKind;
    let mut s = Sim::new();
    // Guards are kept out of the way until the end.
    let mut guard =
        s.g.npcs
            .iter()
            .find(|n| n.kind == NpcKind::Guard)
            .cloned()
            .ok_or("no guard in the world")?;
    s.g.npcs.retain(|n| n.kind != NpcKind::Guard);
    let (id, pos) = s.obj(ObjectKind::SilkStall)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.log_has("Thieving level of 20") && s.count(ItemId::FineSilk) == 0,
        "a level 1 thief stole silk"
    );
    s.set_level(Skill::Thieving, 20);
    let before = s.xp(Skill::Thieving);
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(s.count(ItemId::FineSilk) == 1, "no silk stolen");
    check!(
        s.xp(Skill::Thieving) == before + 24,
        "silk should give 24 XP"
    );
    // A guard two tiles from the thief, in plain sight.
    let me = s.g.player_pos;
    let watch = [(2, 0), (-2, 0), (0, 2), (0, -2)]
        .into_iter()
        .map(|(dx, dy)| TilePos::new(me.x + dx, me.y + dy))
        .find(|&t| s.g.world.is_tile_walkable(t) && s.g.world.has_line_of_sight(t, me))
        .ok_or("nowhere for the guard to stand")?;
    guard.pos = watch;
    guard.prev_pos = watch;
    guard.spawn_pos = watch;
    let gid = guard.id;
    s.g.npcs.push(guard);
    s.until(12, |g| {
        g.world
            .objects
            .iter()
            .any(|o| o.id == id && o.depleted_ticks == 0)
    });
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.count(ItemId::FineSilk) == 1 && s.log_has("Get your hands off"),
        "the guard didn't stop the theft"
    );
    check!(
        s.g.npcs.iter().any(|n| n.id == gid && n.target_player),
        "the guard didn't go after the thief"
    );
    Ok(())
}
fn agility() -> Outcome {
    object_skill(
        ObjectKind::AgilityLogBalance,
        |s| s.g.run_energy = 5000,
        Skill::Agility,
        // Crossing an obstacle gives XP, not run energy (#204).
        |s| s.g.run_energy <= 5000 + 2 * 15,
        "crossing the log restored run energy",
    )
}
fn runebinding() -> Outcome {
    object_skill(
        ObjectKind::AirRunebindingAltar,
        |s| {
            s.g.quests.the_sealed_letter = QuestStatus::Completed;
            let air = s.count(ItemId::AirRune);
            s.g.inventory.remove_amount(ItemId::AirRune, air);
            s.give(ItemId::RawEssence, 10)
        },
        Skill::Runebinding,
        |s| s.count(ItemId::RawEssence) == 0 && s.count(ItemId::AirRune) >= 10,
        "essence not turned into air runes",
    )
}
/// A herb patch is planted with a dibber at Farming 9, grows through 4 stages of 20
/// minutes, and is picked with a spade until its harvest lives run out (#188).
fn farming() -> Outcome {
    use crate::rules::farming::{STAGE_TICKS, STAGES};
    use crate::world::ObjectKind;
    let dir = std::env::temp_dir().join(format!("driftmoor_farm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: tests that touch save paths run sequentially inside feature_report.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    let mut s = Sim::new();
    let (id, pos) = s.obj(ObjectKind::FarmingHerbPatch)?;
    s.tp_next_to(pos)?;
    s.give(ItemId::SagewortSeed, 1);
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.log_has("Farming level of 9"),
        "a level 1 farmer could plant"
    );
    s.set_level(Skill::Farming, 9);
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(s.log_has("seed dibber"), "planting didn't need a dibber");
    s.give(ItemId::SeedDibber, 1);
    let xp = s.xp(Skill::Farming);
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.count(ItemId::SagewortSeed) == 0 && s.xp(Skill::Farming) == xp + 11,
        "planting should use the seed and give 11 XP"
    );
    check!(s.count(ItemId::GrimySagewort) == 0, "herbs came up at once");
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.log_has("still growing"),
        "a young patch didn't say it was growing"
    );
    // Saved and loaded while growing.
    s.act(Command::SaveGame);
    s.load();
    check!(
        s.g.herb_patches.len() == 1,
        "the growing patch wasn't saved"
    );
    // Skip ahead to a tick before it is grown.
    s.g.herb_patches[0].grown = STAGES * STAGE_TICKS - 1;
    s.tick(1);
    check!(
        s.g.herb_patches[0].ready(),
        "the patch didn't finish growing"
    );
    s.g.inventory = crate::items::Inventory::default();
    s.give(ItemId::Spade, 1);
    let xp = s.xp(Skill::Farming);
    s.act(Command::InteractObject(id));
    check!(
        s.until(200, |g| g.herb_patches.is_empty()),
        "the patch was never picked clean"
    );
    let herbs = s.count(ItemId::GrimySagewort);
    check!(herbs >= 3, "a grown patch gave only {herbs} herbs");
    check!(
        s.xp(Skill::Farming) - xp == herbs * 125 / 10,
        "each herb should give 12.5 XP"
    );
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

fn prayer() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Bones, 1);
    let slot = s.slot(ItemId::Bones)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.xp(Skill::Prayer) > 0, "burying bones gave no XP");
    s.set_level(Skill::Prayer, 20);
    s.act(Command::TogglePrayer(Prayer::HardyHide));
    check!(
        s.g.active_prayers.contains(&Prayer::HardyHide),
        "prayer didn't activate"
    );
    let points = s.g.prayer_points;
    s.tick(70);
    check!(s.g.prayer_points < points, "prayer points didn't drain");
    let (altar, pos) = s.obj(ObjectKind::Altar)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(altar));
    s.tick(1);
    check!(s.g.prayer_points >= 19.0, "altar didn't recharge prayer");
    Ok(())
}

// ------------------------------------------------------------------ combat

fn melee_combat_and_drops() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.act(Command::SetCombatStyle(CombatStyle::Aggressive));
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
    s.act(Command::TakeGroundItem(hide));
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
        s.act(Command::SetCombatStyle(style));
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
    s.act(Command::AttackNpc(id));
    s.tick(12);
    let left =
        s.g.equipment
            .worn
            .get(&EquipSlot::Ammo)
            .map(|a| a.amount)
            .unwrap_or(0);
    check!(left < 100, "no arrows were fired");
    // Arrows can miss; keep shooting until one lands.
    check!(
        s.until(60, |g| {
            if g.pending_interaction.is_none() {
                return true;
            }
            g.skills.get_xp(Skill::Ranged) > 0
        }) && s.xp(Skill::Ranged) > 0,
        "arrows did nothing ({} fired)",
        100 - left
    );
    // The last arrow is fired, not thrown away.
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 1);
    // Keep shooting the same cow; if it died, let combat clear and pick a living one.
    let alive = s.g.npcs.iter().any(|n| n.id == id && n.is_alive());
    let (id, pos) = if alive {
        (
            id,
            s.g.npcs.iter().find(|n| n.id == id).map(|n| n.pos).unwrap(),
        )
    } else {
        s.tick(20);
        s.npc(NpcKind::Cow)?
    };
    s.tp_next_to(pos)?;
    s.act(Command::AttackNpc(id));
    s.until(10, |g| !g.equipment.worn.contains_key(&EquipSlot::Ammo));
    check!(
        !s.g.equipment.worn.contains_key(&EquipSlot::Ammo),
        "last arrow wasn't used up (pending {:?}, log {:?})",
        s.g.pending_interaction,
        s.g.chat_log
            .iter()
            .rev()
            .take(4)
            .map(|m| &m.text)
            .collect::<Vec<_>>()
    );
    Ok(())
}

fn magic_spells() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.give(ItemId::FireRune, 10);
    // The cow fights back; keep the player from swinging at it so the spell delay is all
    // that's measured.
    s.act(Command::ToggleAutoRetaliate);
    let (cow, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.set_level(Skill::Magic, 13);
    let (air, mind, fire) = (
        s.count(ItemId::AirRune),
        s.count(ItemId::MindRune),
        s.count(ItemId::FireRune),
    );
    s.cast(CombatSpell::GustBolt, cow);
    check!(
        s.count(ItemId::AirRune) == air - 1 && s.count(ItemId::MindRune) == mind - 1,
        "Gust Bolt didn't use runes"
    );
    check!(
        s.until(10, |g| g.attack_cooldown == 0),
        "spell delay never ended"
    );
    s.cast(CombatSpell::FlameBolt, cow);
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
    s.set_level(Skill::Magic, 94);
    let (cow, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    // Sturdy enough to take both spells, and not fought back with melee.
    s.act(Command::ToggleAutoRetaliate);
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == cow) {
        n.current_hp = 1000;
    }
    s.cast(CombatSpell::FrostStorm, cow);
    check!(
        s.count(ItemId::DeathRune) == 16,
        "Frost Storm didn't use 4 death runes"
    );
    check!(
        s.until(10, |g| g.attack_cooldown == 0),
        "spell delay never ended"
    );
    s.cast(CombatSpell::CrimsonDrain, cow);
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
    s.act(Command::ToggleSpecialAttack);
    check!(s.g.spec.spec_armed, "special attack didn't arm");
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(Command::AttackNpc(id));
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
    s.g.spec.poison.inflict(4);
    let hp = s.g.player_hp;
    s.tick(35);
    check!(s.g.player_hp < hp, "poison did no damage");
    Ok(())
}

/// Each visible worn item changes how the character is drawn
/// (https://oldschool.runescape.wiki/w/Equipment).
fn worn_gear_shows() -> Outcome {
    use crate::assets::armour::gear_of;
    let mut s = Sim::new();
    let shown = |s: &Sim| gear_of(s.g.equipment.worn.values().map(|w| w.id));
    check!(
        shown(&s).helm.is_none() && shown(&s).gloves.is_none(),
        "a fresh player already wears a helm or gloves"
    );
    for id in [
        ItemId::BronzeFullHelm,
        ItemId::LeatherGloves,
        ItemId::LeatherBoots,
        ItemId::AmberAmulet,
    ] {
        s.give(id, 1);
        let slot = s.slot(id)?;
        s.act(Command::UseInventorySlot(slot));
    }
    let g = shown(&s);
    check!(g.helm.is_some(), "the helm doesn't show");
    check!(
        g.gloves.is_some() && g.boots.is_some(),
        "gloves or boots don't show"
    );
    check!(g.amulet.is_some(), "the amulet doesn't show");
    s.act(Command::UnequipSlot(EquipSlot::Head));
    check!(
        shown(&s).helm.is_none(),
        "the helm still shows after taking it off"
    );
    check!(
        s.g.bots
            .iter()
            .all(|b| !gear_of(b.worn.iter().map(|w| w.1)).eq(&crate::assets::armour::Gear::NONE)),
        "a bot wears nothing that shows"
    );
    Ok(())
}

/// A new look is taken at the tailor, free, and kept with the save
/// (https://oldschool.runescape.wiki/w/Makeover).
fn tailor_makeover_is_saved() -> Outcome {
    use driftmoor_core::appearance::{Appearance, Build};
    let mut s = Sim::new();
    s.g.start_session("Dressed".to_string(), None);
    let old = s.g.appearance;
    let new = Appearance {
        build: Build::Slight,
        hair_style: 4,
        beard: 2,
        top: 3,
        ..old
    };
    // Only the open makeover window can change the look.
    s.act(Command::SetAppearance(new));
    check!(
        s.g.appearance == old,
        "the look changed without visiting the tailor"
    );
    let (id, pos) = s.npc(NpcKind::Tailor)?;
    check!(
        pos.chebyshev_distance(s.g.world.anchor("Millbrook start")) <= 8,
        "the tailor isn't near Millbrook's start: {pos:?}"
    );
    s.tp_next_to(pos)?;
    let coins = s.count(ItemId::Coins);
    s.act(Command::TalkNpc(id));
    check!(
        s.until(10, |g| g.ui.makeover.is_some()),
        "talking to the tailor didn't open the makeover"
    );
    check!(
        s.g.ui.makeover.as_ref().is_some_and(|c| c.look == old),
        "the makeover doesn't start from the current look"
    );
    s.act(Command::SetAppearance(new));
    check!(s.g.appearance == new, "the new look wasn't taken");
    check!(
        s.g.ui.makeover.is_none(),
        "the window stayed open after Done"
    );
    check!(s.count(ItemId::Coins) == coins, "the makeover cost coins");
    // Closing without Done keeps the look.
    s.act(Command::TalkNpc(id));
    check!(
        s.until(10, |g| g.ui.makeover.is_some()),
        "the makeover didn't reopen"
    );
    s.act(Command::CloseMakeover);
    check!(
        s.g.appearance == new && s.g.ui.makeover.is_none(),
        "closing changed the look"
    );
    // Kept with the character.
    let data = s.g.save_data();
    s.g.start_session("Other".to_string(), None);
    check!(
        s.g.appearance == Appearance::default(),
        "a new character took the old look"
    );
    s.g.start_session("Dressed".to_string(), Some(data));
    check!(s.g.appearance == new, "the look wasn't restored on login");
    Ok(())
}

fn equipment_and_requirements() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::IronScimitar, 1);
    let slot = s.slot(ItemId::IronScimitar)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.g.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id) == Some(ItemId::IronScimitar),
        "couldn't wield an iron scimitar"
    );
    check!(
        s.count(ItemId::BronzeSword) == 1,
        "the old weapon didn't go back to the inventory"
    );
    s.act(Command::UnequipSlot(EquipSlot::Weapon));
    check!(
        !s.g.equipment.worn.contains_key(&EquipSlot::Weapon),
        "unequip failed"
    );
    s.give(ItemId::StarmetalPlatebody, 1);
    s.set_level(Skill::Defence, 60);
    let slot = s.slot(ItemId::StarmetalPlatebody)?;
    s.act(Command::UseInventorySlot(slot));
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
    s.act(Command::UseInventorySlot(slot));
    check!(s.g.player_hp > 3, "eating didn't heal");
    Ok(())
}

/// Food has a 3-tick eat delay and pushes the next attack back 3 ticks (OSRS wiki: Food).
fn eat_delay() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Shrimps, 3);
    s.g.player_hp = 1;
    let food = s.count(ItemId::Shrimps);
    s.g.attack_cooldown = 0;
    let slot = s.slot(ItemId::Shrimps)?;
    s.act(Command::UseInventorySlot(slot));
    let after_one = s.g.player_hp;
    let slot = s.slot(ItemId::Shrimps)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.g.player_hp == after_one,
        "two eats in one tick both healed"
    );
    check!(
        s.count(ItemId::Shrimps) == food - 1,
        "second eat used up food"
    );
    // Ready to attack this tick before eating; now it waits 3 more ticks.
    check!(
        s.g.attack_cooldown == 4,
        "attack cooldown after eating is {}, expected 4",
        s.g.attack_cooldown
    );
    s.tick(2);
    let slot = s.slot(ItemId::Shrimps)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.count(ItemId::Shrimps) == food - 1,
        "ate again after 2 ticks"
    );
    s.tick(1);
    let slot = s.slot(ItemId::Shrimps)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.count(ItemId::Shrimps) == food - 2,
        "couldn't eat after 3 ticks"
    );
    // Mid-swing, eating adds 3 ticks to what was left.
    s.tick(3);
    s.g.attack_cooldown = 2;
    let slot = s.slot(ItemId::Shrimps)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.g.attack_cooldown == 5,
        "attack cooldown after eating mid-swing is {}, expected 5",
        s.g.attack_cooldown
    );
    Ok(())
}

/// Burying takes 2 ticks per bone (OSRS wiki: Game tick/Action lengths).
fn bury_delay() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Bones, 3);
    s.g.attack_cooldown = 0;
    for _ in 0..3 {
        let slot = s.slot(ItemId::Bones)?;
        s.act(Command::UseInventorySlot(slot));
    }
    check!(
        s.count(ItemId::Bones) == 2,
        "buried more than one bone in a tick"
    );
    check!(s.g.attack_cooldown == 0, "burying delayed the next attack");
    s.tick(1);
    let slot = s.slot(ItemId::Bones)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.count(ItemId::Bones) == 2, "buried again after 1 tick");
    s.tick(1);
    let slot = s.slot(ItemId::Bones)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.count(ItemId::Bones) == 1, "couldn't bury after 2 ticks");
    Ok(())
}

/// An idle player hit by an NPC fights back the next tick while Auto Retaliate is on (the
/// default), and only stands there when it's off (OSRS wiki: Auto Retaliate).
fn auto_retaliate() -> Outcome {
    fn hit_while_idle(retaliate: bool) -> Result<(GameState, usize), String> {
        let mut s = Sim::new();
        s.tank();
        if !retaliate {
            s.act(Command::ToggleAutoRetaliate);
        }
        let (id, pos) = s.npc(NpcKind::Goblin)?;
        s.tp_next_to(pos)?;
        if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
            n.target_player = true;
            n.attack_cooldown = 0;
        }
        s.tick(1);
        Ok((s.g, id))
    }
    let (g, id) = hit_while_idle(true)?;
    check!(
        g.settings.auto_retaliate,
        "Auto Retaliate should default to on"
    );
    check!(
        matches!(g.pending_interaction, Some(PendingInteraction::AttackNpc(n)) if n == id),
        "the player didn't target the goblin that hit them"
    );
    let mut s = Sim { g };
    let hp = |s: &Sim| {
        s.g.npcs
            .iter()
            .find(|n| n.id == id)
            .map(|n| (n.current_hp, n.hitsplats.len()))
    };
    let before = hp(&s);
    check!(
        s.until(20, |g| g
            .npcs
            .iter()
            .find(|n| n.id == id)
            .map(|n| (n.current_hp, n.hitsplats.len()))
            != before),
        "the player never swung back"
    );
    let (g, _) = hit_while_idle(false)?;
    check!(!g.settings.auto_retaliate, "the toggle didn't turn it off");
    check!(
        g.pending_interaction.is_none(),
        "retaliated with Auto Retaliate off"
    );
    Ok(())
}

/// A player who is walking somewhere keeps walking when hit: they pass right beside a
/// goblin held in place, which swings at them on the way.
fn no_retaliate_while_busy() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.running = false;
    let (id, home) = s.npc(NpcKind::Goblin)?;
    let w = |s: &Sim, x: i32, y: i32| s.g.world.is_tile_walkable(TilePos::new(x, y));
    // A goblin tile with an open row of ground just north of it.
    let mut spot = None;
    'search: for r in 0..40 {
        for y in home.y - r..=home.y + r {
            for x in home.x - r..=home.x + r {
                if w(&s, x, y) && (-3..=5).all(|dx| w(&s, x + dx, y + 1)) {
                    spot = Some(TilePos::new(x, y));
                    break 'search;
                }
            }
        }
    }
    let g = spot.ok_or("no open row next to a goblin")?;
    stage_npc(&mut s, id, g, TilePos::new(g.x - 3, g.y + 1));
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.target_player = true;
        n.attack_cooldown = 0;
        n.frozen_ticks = 30;
    }
    s.act(Command::WalkHere(TilePos::new(g.x + 5, g.y + 1)));
    for _ in 0..12 {
        s.tick(1);
        if !s.g.player_hitsplats.is_empty() && !s.g.player_path.is_empty() {
            check!(
                s.g.pending_interaction.is_none(),
                "a walking player was pulled into a fight"
            );
            return Ok(());
        }
    }
    Err("the goblin never hit the player mid-walk".into())
}

/// Hitpoints regenerate 1 every 100 ticks below the maximum (OSRS wiki: Hitpoints).
fn hp_regenerates() -> Outcome {
    let mut s = Sim::new();
    s.g.player_hp = 1;
    s.tick(99);
    check!(
        s.g.player_hp == 1,
        "healed before 100 ticks (hp {})",
        s.g.player_hp
    );
    s.tick(1);
    check!(
        s.g.player_hp == 2,
        "no hitpoint back after 100 ticks (hp {})",
        s.g.player_hp
    );
    // Full health doesn't bank time toward a later heal.
    let max = s.g.skills.get_level(Skill::Hitpoints);
    s.g.player_hp = max;
    s.tick(60);
    s.g.player_hp = max - 1;
    s.tick(50);
    check!(
        s.g.player_hp == max - 1,
        "time spent at full health counted toward regen"
    );
    Ok(())
}

/// The overhead health bar shows only for a few ticks after a hit, not whenever HP is low.
fn hp_bar_fades_after_combat() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, pos) = s.npc(NpcKind::Goblin)?;
    s.tp_next_to(pos)?;
    s.act(Command::ToggleAutoRetaliate);
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.target_player = true;
        n.attack_cooldown = 0;
    }
    s.tick(1);
    check!(
        s.g.shows_hp_bar(),
        "no health bar right after being attacked"
    );
    // The fight ends: the goblin dies and nothing else attacks.
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.die();
    }
    s.g.player_hp = 5;
    s.tick(20);
    check!(
        !s.g.shows_hp_bar(),
        "the health bar stayed up after the fight"
    );
    Ok(())
}

/// Puts the NPC on `npc_at` with no leash pull and the player on `player_at`.
fn stage_npc(s: &mut Sim, id: usize, npc_at: TilePos, player_at: TilePos) {
    s.tp(player_at);
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.pos = npc_at;
        n.prev_pos = npc_at;
        n.spawn_pos = npc_at;
    }
}

/// A walkable tile diagonal to `p` whose two shared neighbours are also walkable.
fn open_diagonal(s: &Sim, p: TilePos) -> Result<TilePos, String> {
    let w = |t: TilePos| s.g.world.is_tile_walkable(t);
    [(1, 1), (-1, 1), (1, -1), (-1, -1)]
        .into_iter()
        .map(|(dx, dy)| TilePos::new(p.x + dx, p.y + dy))
        .find(|d| w(*d) && w(TilePos::new(d.x, p.y)) && w(TilePos::new(p.x, d.y)))
        .ok_or_else(|| format!("no open diagonal next to {:?}", p))
}

/// Melee can't reach diagonally: the player steps beside the target before swinging
/// (OSRS wiki: Attack range).
fn no_diagonal_melee_player() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, pos) = s.npc(NpcKind::Cow)?;
    let diag = open_diagonal(&s, pos)?;
    stage_npc(&mut s, id, pos, diag);
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.frozen_ticks = 50;
    }
    check!(!s.g.in_attack_reach(pos), "melee reaches a diagonal tile");
    s.act(Command::AttackNpc(id));
    let hit = s.until(10, |g| {
        g.npcs.iter().any(|n| n.id == id && !n.hitsplats.is_empty())
    });
    check!(hit, "the player never got a swing in");
    check!(
        s.g.player_pos.manhattan_distance(pos) == 1,
        "the player swung from {:?}, not beside the cow at {:?}",
        s.g.player_pos,
        pos
    );
    Ok(())
}

/// An NPC held on a diagonal tile can't hit the player.
fn no_diagonal_melee_npc() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.act(Command::ToggleAutoRetaliate);
    let (id, pos) = s.npc(NpcKind::Goblin)?;
    let diag = open_diagonal(&s, pos)?;
    stage_npc(&mut s, id, pos, diag);
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.target_player = true;
        n.attack_cooldown = 0;
        n.frozen_ticks = 20;
    }
    s.tick(10);
    check!(
        s.g.player_hitsplats.is_empty(),
        "a frozen goblin hit the player diagonally"
    );
    Ok(())
}

/// NPCs step straight at their target and don't walk around obstacles, so a blocked tile
/// between them is a safespot (OSRS wiki: Safespot).
fn safespot_blocks_npc() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.act(Command::ToggleAutoRetaliate);
    let (id, home) = s.npc(NpcKind::Goblin)?;
    let w = |s: &Sim, x: i32, y: i32| s.g.world.is_tile_walkable(TilePos::new(x, y));
    // A blocked tile with open ground either side along x, and a way around it (so a
    // route-finder would get through), away from other NPCs.
    let mut spot = None;
    'search: for r in 2..60 {
        for y in home.y - r..=home.y + r {
            for x in home.x - r..=home.x + r {
                if !w(&s, x, y)
                    && w(&s, x - 1, y)
                    && w(&s, x + 1, y)
                    && w(&s, x - 1, y + 1)
                    && w(&s, x, y + 1)
                    && w(&s, x + 1, y + 1)
                    && !s
                        .g
                        .npcs
                        .iter()
                        .any(|n| n.id != id && n.pos.chebyshev_distance(TilePos::new(x, y)) < 10)
                {
                    spot = Some(TilePos::new(x, y));
                    break 'search;
                }
            }
        }
    }
    let rock = spot.ok_or("no blocked tile to safespot behind")?;
    let npc_at = TilePos::new(rock.x - 1, rock.y);
    stage_npc(&mut s, id, npc_at, TilePos::new(rock.x + 1, rock.y));
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.target_player = true;
        n.attack_cooldown = 0;
    }
    s.tick(10);
    let goblin = s.g.npcs.iter().find(|n| n.id == id).ok_or("goblin gone")?;
    check!(
        goblin.pos == npc_at,
        "the goblin walked around the obstacle to {:?}",
        goblin.pos
    );
    check!(
        s.g.player_hitsplats.is_empty(),
        "the goblin hit a safespotted player"
    );
    Ok(())
}

/// A tile `d` tiles from `p` in a straight line, with open ground and line of sight between.
fn tile_in_line(s: &Sim, p: TilePos, d: i32) -> Result<TilePos, String> {
    [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .map(|(dx, dy)| {
            (
                TilePos::new(p.x + dx * d, p.y + dy * d),
                (1..=d).all(|k| {
                    s.g.world
                        .is_tile_walkable(TilePos::new(p.x + dx * k, p.y + dy * k))
                }),
            )
        })
        .find(|(t, open)| *open && s.g.world.has_line_of_sight(*t, p))
        .map(|(t, _)| t)
        .ok_or_else(|| format!("no open line of {} tiles from {:?}", d, p))
}

fn hitsplats_on(g: &GameState, id: usize) -> usize {
    g.npcs
        .iter()
        .find(|n| n.id == id)
        .map_or(0, |n| n.hitsplats.len())
}

/// An arrow from 7 tiles lands 2 ticks after it is loosed (OSRS wiki: Hit delay).
fn arrow_hit_delay() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.set_level(Skill::Ranged, 99);
    s.equip(EquipSlot::Weapon, ItemId::Shortbow, 1);
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 100);
    let (id, pos) = s.npc(NpcKind::Cow)?;
    let from = tile_in_line(&s, pos, 7)?;
    stage_npc(&mut s, id, pos, from);
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.frozen_ticks = 50;
    }
    s.act(Command::AttackNpc(id));
    let fired = |g: &GameState| {
        g.equipment
            .worn
            .get(&EquipSlot::Ammo)
            .map_or(0, |a| a.amount)
            < 100
    };
    check!(s.until(5, fired), "no arrow was loosed");
    check!(
        hitsplats_on(&s.g, id) == 0,
        "the arrow landed the tick it was loosed"
    );
    s.tick(1);
    check!(
        hitsplats_on(&s.g, id) == 0,
        "the arrow landed after 1 tick, not 2"
    );
    s.tick(1);
    check!(
        hitsplats_on(&s.g, id) == 1,
        "the arrow hadn't landed 2 ticks after it was loosed"
    );
    Ok(())
}

/// Gust Bolt lands 1 + floor((1 + distance) / 3) ticks after the cast (OSRS wiki: Hit delay).
fn spell_hit_delay() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.act(Command::ToggleAutoRetaliate);
    let (id, pos) = s.npc(NpcKind::Cow)?;
    let from = tile_in_line(&s, pos, 5)?;
    stage_npc(&mut s, id, pos, from);
    for n in s.g.npcs.iter_mut() {
        n.frozen_ticks = 50;
    }
    s.cast(CombatSpell::GustBolt, id);
    // Hit or splash, the bolt lands after the delay.
    let target = id;
    let in_flight = |g: &GameState| {
        g.pending_hits.iter().any(|h| {
            matches!(h.target, crate::sim::hits::HitTarget::Npc(i)
                | crate::sim::hits::HitTarget::Splash(i) if i == target)
        })
    };
    check!(in_flight(&s.g), "no bolt in flight after the cast");
    let d =
        s.g.npcs
            .iter()
            .find(|n| n.id == target)
            .map(|n| n.pos.chebyshev_distance(from) as u32)
            .ok_or("target gone")?;
    let want = driftmoor_core::rules::hit_delay::magic(d);
    for t in 0..want {
        check!(
            in_flight(&s.g),
            "a bolt from {} tiles landed after {} ticks, expected {}",
            d,
            t,
            want
        );
        s.tick(1);
    }
    check!(
        !in_flight(&s.g),
        "a bolt from {} tiles hadn't landed after {} ticks",
        d,
        want
    );
    Ok(())
}

/// With an empty quiver the bow does nothing but say so: no swing, no splat, no delay.
fn empty_quiver_does_nothing() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::Shortbow, 1);
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(Command::AttackNpc(id));
    s.tick(3);
    check!(s.log_has("no ammo"), "no message about the empty quiver");
    check!(
        hitsplats_on(&s.g, id) == 0,
        "an empty bow put a hitsplat on the cow"
    );
    check!(
        s.g.attack_cooldown == 0,
        "an empty bow started the attack delay"
    );
    Ok(())
}

/// Ranged rolls accuracy against the target's defence: a level 99 archer lands far more
/// arrows than a level 1 one on the same target (OSRS wiki: Damage per second/Ranged).
fn ranged_accuracy() -> Outcome {
    fn landed(level: u32) -> Result<usize, String> {
        let mut s = Sim::new();
        s.tank();
        s.set_level(Skill::Ranged, level);
        s.equip(EquipSlot::Weapon, ItemId::Shortbow, 1);
        s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 1000);
        let (id, pos) = s.npc(NpcKind::Goblin)?;
        s.tp_next_to(pos)?;
        let mut hits = 0;
        for _ in 0..40 {
            if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
                n.current_hp = 10_000;
                n.frozen_ticks = 10;
                n.attack_cooldown = 10;
                n.hitsplats.clear();
            }
            s.g.attack_cooldown = 0;
            s.act(Command::AttackNpc(id));
            s.tick(3);
            let n = s.g.npcs.iter().find(|n| n.id == id).ok_or("goblin gone")?;
            hits += n.hitsplats.iter().filter(|h| h.damage > 0).count();
        }
        Ok(hits)
    }
    let low = landed(1)?;
    let high = landed(99)?;
    check!(
        high > low + 5,
        "Ranged 99 landed {} arrows, Ranged 1 landed {}",
        high,
        low
    );
    Ok(())
}

/// Empties the inventory and takes off everything worn.
fn strip(s: &mut Sim) {
    s.g.inventory.slots.iter_mut().for_each(|slot| *slot = None);
    s.g.equipment.worn.clear();
}

/// Stands the player beside a tree, away from towns and the Blightlands.
fn stand_in_the_wild(s: &mut Sim) -> Result<TilePos, String> {
    let (_, tree) = s.obj(ObjectKind::Tree)?;
    s.tp_next_to(tree)?;
    Ok(s.g.player_pos)
}

/// Lands a killing blow on the player next tick and waits for the death message.
fn die(s: &mut Sim) -> Outcome {
    s.g.pending_hits.push(crate::sim::hits::PendingHit {
        target: crate::sim::hits::HitTarget::Player,
        damage: 999,
        land_tick: s.g.tick_count + 1,
    });
    check!(
        s.until(3, |g| g.dying_ticks > 0),
        "the killing blow didn't kill"
    );
    check!(s.log_has("the world goes dark"), "no death message");
    Ok(())
}

fn respawned(g: &GameState) -> bool {
    let wake = g.world.anchor("Millbrook respawn");
    g.dying_ticks == 0 && g.player_pos.chebyshev_distance(wake) <= 1
}

/// Everything carried: inventory and worn items, as (item, amount) totals.
fn carried(s: &Sim) -> Vec<ItemId> {
    let mut all: Vec<ItemId> = s.g.inventory.slots.iter().flatten().map(|i| i.id).collect();
    all.extend(s.g.equipment.worn.values().map(|i| i.id));
    all.sort_by_key(|i| format!("{:?}", i));
    all
}

fn sorted(mut v: Vec<ItemId>) -> Vec<ItemId> {
    v.sort_by_key(|i| format!("{:?}", i));
    v
}

fn death_plays_in_place() -> Outcome {
    let mut s = Sim::new();
    let here = stand_in_the_wild(&mut s)?;
    die(&mut s)?;
    // The death plays out on the spot; clicks are ignored and nothing more lands.
    let away = TilePos::new(here.x + 3, here.y);
    s.act(Command::WalkHere(away));
    for t in 1..driftmoor_core::rules::death::DYING_TICKS {
        check!(s.g.player_pos == here, "moved {} tick(s) into dying", t);
        s.g.pending_hits.push(crate::sim::hits::PendingHit {
            target: crate::sim::hits::HitTarget::Player,
            damage: 5,
            land_tick: s.g.tick_count + 1,
        });
        s.tick(1);
    }
    check!(
        s.until(3, respawned),
        "didn't respawn in Millbrook after the death played"
    );
    check!(
        s.g.player_hp == s.g.skills.get_level(Skill::Hitpoints),
        "respawned hurt ({} HP)",
        s.g.player_hp
    );
    Ok(())
}

fn death_keeps_three_most_valuable() -> Outcome {
    let mut s = Sim::new();
    strip(&mut s);
    s.equip(EquipSlot::Head, ItemId::StarmetalFullHelm, 1);
    s.equip(EquipSlot::Weapon, ItemId::SteelScimitar, 1);
    for id in [
        ItemId::Logs,
        ItemId::BronzeAxe,
        ItemId::CobaltScimitar,
        ItemId::Shortbow,
    ] {
        s.give(id, 1);
    }
    let here = stand_in_the_wild(&mut s)?;
    die(&mut s)?;
    check!(s.until(10, respawned), "didn't respawn");
    let kept = sorted(vec![
        ItemId::StarmetalFullHelm,
        ItemId::SteelScimitar,
        ItemId::CobaltScimitar,
    ]);
    check!(
        carried(&s) == kept,
        "kept {:?}, wanted {:?}",
        carried(&s),
        kept
    );
    check!(
        s.g.equipment.worn.get(&EquipSlot::Head).map(|i| i.id) == Some(ItemId::StarmetalFullHelm),
        "a kept worn item came off"
    );
    let Some(grave) = s.g.grave.as_ref() else {
        return Err("no grave".into());
    };
    check!(
        grave.pos == here,
        "grave at {:?}, died at {:?}",
        grave.pos,
        here
    );
    let lost = sorted(grave.items.iter().map(|i| i.id).collect());
    let want = sorted(vec![ItemId::Logs, ItemId::BronzeAxe, ItemId::Shortbow]);
    check!(lost == want, "grave holds {:?}, wanted {:?}", lost, want);
    check!(
        s.g.world
            .objects
            .iter()
            .any(|o| o.kind == ObjectKind::Grave && o.pos == here),
        "no grave to click on"
    );
    Ok(())
}

fn grave_reclaim() -> Outcome {
    let mut s = Sim::new();
    strip(&mut s);
    s.g.bank.push(ItemStack {
        id: ItemId::Coins,
        amount: 5000,
        noted: false,
    });
    for _ in 0..3 {
        s.give(ItemId::VoidlashWhip, 1);
    }
    s.give(ItemId::UlrichsFlail, 1);
    s.give(ItemId::Logs, 1);
    stand_in_the_wild(&mut s)?;
    die(&mut s)?;
    check!(s.until(10, respawned), "didn't respawn");
    check!(s.count(ItemId::UlrichsFlail) == 0, "the flail wasn't lost");
    let (gid, gpos) = s.obj(ObjectKind::Grave)?;
    s.tp_next_to(gpos)?;
    s.act(Command::InteractObject(gid));
    check!(
        s.until(10, |g| g.grave.is_none()),
        "grave still there after looting it"
    );
    check!(
        s.count(ItemId::UlrichsFlail) == 1 && s.count(ItemId::Logs) == 1,
        "items not back from the grave"
    );
    let coins: u32 =
        s.g.bank
            .iter()
            .filter(|b| b.id == ItemId::Coins)
            .map(|b| b.amount)
            .sum();
    check!(
        coins == 4000,
        "paid {} for a 320k item (want 1000)",
        5000 - coins
    );
    check!(
        !s.g.world
            .objects
            .iter()
            .any(|o| o.kind == ObjectKind::Grave),
        "the grave object stayed"
    );
    Ok(())
}

fn grave_expires_to_storage() -> Outcome {
    let mut s = Sim::new();
    strip(&mut s);
    for id in [
        ItemId::Logs,
        ItemId::BronzeAxe,
        ItemId::CobaltScimitar,
        ItemId::Shortbow,
    ] {
        s.give(id, 1);
    }
    stand_in_the_wild(&mut s)?;
    die(&mut s)?;
    check!(s.until(10, respawned), "didn't respawn");
    // A second death adds to the same grave and restarts its timer.
    s.give(ItemId::Hammer, 1);
    s.give(ItemId::Beer, 1);
    s.give(ItemId::Plank, 1);
    s.give(ItemId::WillowLogs, 1);
    die(&mut s)?;
    check!(s.until(10, respawned), "didn't respawn the second time");
    // First death: kept cobalt, shortbow, axe; lost logs. Second: kept cobalt, plank,
    // shortbow; lost axe, hammer, beer, willow logs.
    let n = s.g.grave.as_ref().map_or(0, |g| g.items.len());
    check!(n == 5, "grave holds {} stacks after two deaths (want 5)", n);
    check!(
        s.g.grave.as_ref().is_some_and(|g| g.ticks_left > 1400),
        "grave timer not refreshed"
    );
    s.g.grave.as_mut().unwrap().ticks_left = 2;
    check!(s.until(5, |g| g.grave.is_none()), "the grave never expired");
    check!(s.g.death_storage.len() == 5, "items not sent to storage");
    let (bid, bpos) = s.npc(NpcKind::Banker)?;
    s.tp_next_to(bpos)?;
    s.act(Command::TalkNpc(bid));
    check!(
        s.until(10, |g| g.death_storage.is_empty()),
        "the banker didn't hand back stored items"
    );
    check!(
        s.g.bank.iter().any(|b| b.id == ItemId::BronzeAxe),
        "stored items didn't reach the bank"
    );
    Ok(())
}

fn blightlands_death_drops_items() -> Outcome {
    let mut s = Sim::new();
    strip(&mut s);
    for id in [
        ItemId::Logs,
        ItemId::BronzeAxe,
        ItemId::CobaltScimitar,
        ItemId::Shortbow,
        ItemId::SteelScimitar,
    ] {
        s.give(id, 1);
    }
    let w = &s.g.world;
    let spot = (0..30)
        .flat_map(|dy| (0..60).map(move |dx| (dx, dy)))
        .map(|(dx, dy)| {
            TilePos::new(
                crate::world::BLIGHT_WEST + 40 + dx,
                crate::world::BLIGHT_DITCH_Y - 4 - dy,
            )
        })
        .find(|&t| w.is_blightlands(t) && w.is_tile_walkable(t))
        .ok_or("no walkable Blightlands tile")?;
    s.tp(spot);
    die(&mut s)?;
    check!(s.until(10, respawned), "didn't respawn");
    check!(s.g.grave.is_none(), "a Blightlands death made a grave");
    for id in [ItemId::Logs, ItemId::BronzeAxe] {
        check!(
            s.g.world
                .ground_items
                .iter()
                .any(|gi| gi.stack.id == id && gi.pos == spot),
            "{:?} not dropped where the player fell",
            id
        );
    }
    check!(carried(&s).len() == 3, "kept {:?}", carried(&s));
    Ok(())
}

fn minigame_death_is_safe() -> Outcome {
    let mut s = Sim::new();
    let (ent, epos) = s.obj(ObjectKind::EmberPitEntrance)?;
    s.tp_next_to(epos)?;
    s.act(Command::InteractObject(ent));
    s.tick(1);
    check!(s.g.pvm.ember_pit_wave == 1, "pits didn't start");
    strip(&mut s);
    for id in [
        ItemId::Logs,
        ItemId::BronzeAxe,
        ItemId::CobaltScimitar,
        ItemId::Shortbow,
        ItemId::SteelScimitar,
    ] {
        s.give(id, 1);
    }
    die(&mut s)?;
    check!(s.until(10, respawned), "didn't respawn");
    check!(
        carried(&s).len() == 5,
        "lost items in a safe minigame: {:?}",
        carried(&s)
    );
    check!(s.g.grave.is_none(), "a safe death made a grave");
    Ok(())
}

fn respawn_restores_stats() -> Outcome {
    let mut s = Sim::new();
    s.set_level(Skill::Prayer, 43);
    s.g.prayer_points = 0.0;
    s.g.spec.spec_energy = 0;
    s.g.run_energy = 0;
    stand_in_the_wild(&mut s)?;
    die(&mut s)?;
    check!(s.until(10, respawned), "didn't respawn");
    check!(s.g.prayer_points == 43.0, "prayer is {}", s.g.prayer_points);
    check!(
        s.g.spec.spec_energy == 100,
        "special attack is {}",
        s.g.spec.spec_energy
    );
    check!(s.g.run_energy == 10_000, "run energy is {}", s.g.run_energy);
    Ok(())
}

fn bot_death_plays_in_place() -> Outcome {
    let mut s = Sim::new();
    let (bid, fell_at, home) = {
        let b = s.g.bots.first().ok_or("no bots")?;
        (b.id, b.pos, b.spawn_pos)
    };
    s.g.bots[0].current_hp = 1;
    s.g.land_hit_on_bot(bid, 5);
    check!(s.log_has("You have defeated"), "the bot wasn't defeated");
    for t in 1..driftmoor_core::rules::death::DYING_TICKS {
        let b = &s.g.bots[0];
        check!(b.pos == fell_at, "the bot moved {} tick(s) into dying", t);
        // Nothing lands on a bot that is already dying.
        let hp = b.current_hp;
        s.g.land_hit_on_bot(bid, 5);
        check!(s.g.bots[0].current_hp == hp, "a dying bot took another hit");
        s.tick(1);
    }
    check!(
        s.until(3, |g| g.bots[0].dying_ticks == 0 && g.bots[0].pos == home),
        "the bot didn't go home after its death played"
    );
    check!(
        s.g.bots[0].current_hp == s.g.bots[0].max_hp,
        "the bot came back hurt"
    );
    Ok(())
}

fn poison_hits_every_30_ticks_and_fades() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.spec.poison.inflict(2);
    let hp = s.g.player_hp;
    s.tick(29);
    check!(s.g.player_hp == hp, "poison hit before 30 ticks");
    s.tick(1);
    check!(
        s.g.player_hp == hp - 2,
        "first poison hit wasn't 2 at tick 30"
    );
    // Severity 10: five hits of 2, then five of 1, then cured. Hold off HP regeneration.
    for _ in 0..30 * 9 {
        s.g.hp_regen_ticks = 0;
        s.tick(1);
    }
    check!(
        s.g.player_hp == hp - 15,
        "poison starting at 2 dealt {} (want 15)",
        hp - s.g.player_hp
    );
    check!(!s.g.spec.poison.is_active(), "poison never wore off");
    Ok(())
}

fn poison_can_kill() -> Outcome {
    let mut s = Sim::new();
    stand_in_the_wild(&mut s)?;
    s.g.player_hp = 3;
    s.g.spec.poison.inflict(4);
    check!(
        s.until(40, |g| g.dying_ticks > 0),
        "poison left the player on {} HP",
        s.g.player_hp
    );
    Ok(())
}

fn poison_splats_are_green() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.spec.poison.inflict(3);
    s.tick(30);
    check!(
        s.g.player_hitsplats
            .iter()
            .any(|h| h.kind == crate::types::SplatKind::Poison && h.damage == 3),
        "no green poison splat on the player"
    );
    // A guard: bots hunt cows and goblins, which could die and drop the poison.
    let (gid, _) = s.npc(NpcKind::Guard)?;
    let n = s.g.npcs.iter_mut().find(|n| n.id == gid).unwrap();
    n.poison.inflict(2);
    s.tick(30);
    let n = s.g.npcs.iter().find(|n| n.id == gid).unwrap();
    check!(
        n.hitsplats
            .iter()
            .any(|h| h.kind == crate::types::SplatKind::Poison && h.damage == 2),
        "no green poison splat on the guard at tick 30"
    );
    Ok(())
}

/// Stages an aggressive distance attacker 4 tiles from the player, in line of sight.
fn stage_caster(s: &mut Sim, kind: NpcKind) -> Result<usize, String> {
    // Stand still: fighting back would walk the player into other monsters.
    s.g.settings.auto_retaliate = false;
    let (id, pos) = s.npc(kind)?;
    let from = tile_in_line(s, pos, 4)?;
    stage_npc(s, id, pos, from);
    for n in s.g.npcs.iter_mut() {
        if n.id == id {
            n.target_player = true;
        } else if n.pos.chebyshev_distance(pos) <= 20 {
            // Clear out the guards around a boss so only the attacker under test hits.
            n.die();
            n.respawn_timer = u32::MAX / 2;
        }
    }
    Ok(id)
}

/// Total damage the player takes over `ticks`, keeping them alive and the attacker put.
fn damage_taken(s: &mut Sim, id: usize, ticks: u32) -> Result<u32, String> {
    let at =
        s.g.npcs
            .iter()
            .find(|n| n.id == id)
            .map(|n| n.pos)
            .ok_or("no npc")?;
    let mut taken = 0;
    for _ in 0..ticks {
        // Far above any max hit, so nothing here can kill.
        s.g.player_hp = 1000;
        s.tick(1);
        taken += 1000 - s.g.player_hp;
        s.g.prayer_points = 99.0;
        check!(s.g.player_path.is_empty(), "the player walked off");
        let n = s.g.npcs.iter().find(|n| n.id == id).ok_or("npc gone")?;
        check!(
            n.pos == at,
            "{} walked up instead of attacking from range",
            n.kind.stats().name
        );
    }
    Ok(taken)
}

fn wizards_cast_from_range() -> Outcome {
    let mut s = Sim::new();
    s.set_level(Skill::Hitpoints, 40);
    let id = stage_caster(&mut s, NpcKind::DarkWizard)?;
    let taken = damage_taken(&mut s, id, 60)?;
    check!(
        taken > 0,
        "a dark wizard 4 tiles away never hurt the player"
    );
    Ok(())
}

fn ward_against_magic_blocks_wizards() -> Outcome {
    let mut s = Sim::new();
    s.set_level(Skill::Hitpoints, 40);
    s.set_level(Skill::Prayer, 99);
    s.act(Command::TogglePrayer(Prayer::WardMagic));
    check!(
        s.g.active_prayers.contains(&Prayer::WardMagic),
        "Ward against Magic didn't switch on"
    );
    let id = stage_caster(&mut s, NpcKind::DarkWizard)?;
    let taken = damage_taken(&mut s, id, 60)?;
    check!(
        taken == 0,
        "took {} from a dark wizard through Ward against Magic",
        taken
    );
    Ok(())
}

fn ward_against_missiles_blocks_archers() -> Outcome {
    use crate::creatures::Cr;
    let mut s = Sim::new();
    s.set_level(Skill::Hitpoints, 99);
    s.set_level(Skill::Prayer, 99);
    let archer = NpcKind::Creature(Cr::Skywarden);
    let id = stage_caster(&mut s, archer)?;
    let taken = damage_taken(&mut s, id, 30)?;
    check!(taken > 0, "the Skywarden never shot the player");
    s.act(Command::TogglePrayer(Prayer::WardMissiles));
    // Let hits already in flight land first.
    damage_taken(&mut s, id, 6)?;
    let taken = damage_taken(&mut s, id, 40)?;
    check!(taken == 0, "took {} through Ward against Missiles", taken);
    Ok(())
}

/// Loot lands once the death animation has played, not on the killing tick.
fn loot_after_death_animation() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, _) = s.npc(NpcKind::Goblin)?;
    let bones_at = |g: &GameState, p: TilePos| {
        g.world
            .ground_items
            .iter()
            .filter(|gi| gi.pos == p && gi.stack.id == ItemId::Bones)
            .count()
    };
    s.g.world.ground_items.clear();
    let fell = s.fight_to_death(id, 300)?;
    let before = 0;
    check!(
        bones_at(&s.g, fell) == before,
        "bones dropped on the killing tick"
    );
    check!(
        s.g.npcs
            .iter()
            .any(|n| n.id == id && !n.hitsplats.is_empty()),
        "the killing hitsplat vanished with the monster"
    );
    for t in 1..crate::sim::combat::DROP_DELAY_TICKS {
        s.tick(1);
        check!(
            bones_at(&s.g, fell) == before,
            "bones dropped {} tick(s) after the kill",
            t
        );
    }
    check!(
        s.until(2, |g| bones_at(g, fell) > before),
        "no bones once the death had played"
    );
    Ok(())
}

/// Frost Storm freezes for 32 ticks; a frozen monster can't move but still fights, and
/// can't be frozen again for 5 ticks after it thaws (OSRS wiki: Freeze, Ice Barrage).
fn frost_storm_freeze() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.set_level(Skill::Magic, 99);
    s.give(ItemId::DeathRune, 200);
    s.give(ItemId::BloodRune, 200);
    s.give(ItemId::WaterRune, 300);
    let (id, pos) = s.npc(NpcKind::Guard)?;
    let from = tile_in_line(&s, pos, 3)?;
    stage_npc(&mut s, id, pos, from);
    // Only this guard in reach, so it is the spell's target.
    for n in s.g.npcs.iter_mut() {
        if n.id != id && n.pos.chebyshev_distance(pos) <= 12 {
            n.die();
            n.respawn_timer = u32::MAX / 2;
        }
    }
    let guard = |g: &GameState| g.npcs.iter().find(|n| n.id == id).cloned();
    let mut frozen = false;
    for _ in 0..40 {
        if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
            n.current_hp = 1000;
            n.target_player = true;
        }
        s.g.attack_cooldown = 0;
        s.cast(CombatSpell::FrostStorm, id);
        if guard(&s.g).is_some_and(|n| n.frozen_ticks > 0) {
            frozen = true;
            break;
        }
        s.tick(1);
    }
    check!(frozen, "Frost Storm never froze the guard");
    let n = guard(&s.g).ok_or("guard gone")?;
    check!(
        n.frozen_ticks == 32,
        "frozen for {} ticks (want 32)",
        n.frozen_ticks
    );
    let at = n.pos;
    // Step beside it: frozen, it can't move but still swings.
    let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .map(|(dx, dy)| TilePos::new(at.x + dx, at.y + dy))
        .find(|t| s.g.world.is_tile_walkable(*t))
        .ok_or("nowhere to stand beside the guard")?;
    s.g.settings.auto_retaliate = false;
    s.tp(beside);
    s.g.player_hitsplats.clear();
    let mut swung = false;
    for _ in 0..12 {
        s.tick(1);
        swung |= !s.g.player_hitsplats.is_empty();
    }
    check!(swung, "a frozen guard stopped attacking");
    s.tp(from);
    for _ in 0..18 {
        s.tick(1);
        check!(
            guard(&s.g).is_some_and(|n| n.pos == at),
            "the guard moved while frozen"
        );
    }
    check!(
        s.until(4, |g| g
            .npcs
            .iter()
            .any(|n| n.id == id && n.frozen_ticks == 0)),
        "the freeze outlasted 32 ticks"
    );
    let n = guard(&s.g).ok_or("guard gone")?;
    check!(
        n.freeze_immune_ticks > 0,
        "no freeze immunity after thawing"
    );
    Ok(())
}

/// A two-hit special shows two hitsplats, one per hit (OSRS wiki: Hitsplat).
fn spec_hits_splat_separately() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::VenomfangDagger, 1);
    let (id, pos) = s.npc(NpcKind::Guard)?;
    s.tp_next_to(pos)?;
    s.act(Command::ToggleSpecialAttack);
    check!(s.g.spec.spec_armed, "the special didn't arm");
    for _ in 0..20 {
        if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
            n.current_hp = 1000;
            n.hitsplats.clear();
        }
        if s.g.pending_interaction.is_none() {
            s.act(Command::AttackNpc(id));
        }
        s.tick(1);
        if !s.g.spec.spec_armed {
            let n = s.g.npcs.iter().find(|n| n.id == id).ok_or("guard gone")?;
            check!(
                n.hitsplats.len() == 2,
                "the double hit showed {} hitsplat(s)",
                n.hitsplats.len()
            );
            return Ok(());
        }
    }
    Err("the special never fired".into())
}

/// Whether the dark wizard nearest the player picks a fight within `ticks`.
fn wizard_aggroes(s: &mut Sim, ticks: u32) -> Result<bool, String> {
    let (id, _) = s.npc(NpcKind::DarkWizard)?;
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.target_player = false;
    }
    for _ in 0..ticks {
        s.g.player_hp = 1000;
        s.tick(1);
        if s.g.npcs.iter().any(|n| n.id == id && n.target_player) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn strong_players_are_ignored() -> Outcome {
    let mut s = Sim::new();
    s.g.settings.auto_retaliate = false;
    let (_, pos) = s.npc(NpcKind::DarkWizard)?;
    s.tp_next_to(pos)?;
    check!(
        wizard_aggroes(&mut s, 10)?,
        "a dark wizard ignored a level-3 player"
    );
    let mut s = Sim::new();
    s.g.settings.auto_retaliate = false;
    for sk in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ] {
        s.set_level(sk, 99);
    }
    let (_, pos) = s.npc(NpcKind::DarkWizard)?;
    s.tp_next_to(pos)?;
    check!(
        !wizard_aggroes(&mut s, 10)?,
        "a level-7 dark wizard attacked a combat-{} player",
        s.g.skills.combat_level()
    );
    Ok(())
}

fn monsters_grow_tolerant() -> Outcome {
    let mut s = Sim::new();
    s.g.settings.auto_retaliate = false;
    let (_, pos) = s.npc(NpcKind::DarkWizard)?;
    s.tp_next_to(pos)?;
    let here = s.g.player_pos;
    for _ in 0..driftmoor_core::rules::aggression::TOLERANCE_TICKS {
        s.g.player_hp = 1000;
        s.tick(1);
    }
    for n in s.g.npcs.iter_mut() {
        n.target_player = false;
    }
    check!(
        !wizard_aggroes(&mut s, 10)?,
        "still attacked after 10 minutes in the area"
    );
    // Leave and come back: aggressive again.
    s.tp(TilePos::new(here.x + 40, here.y));
    s.tick(2);
    s.tp(here);
    check!(
        wizard_aggroes(&mut s, 10)?,
        "no aggression after leaving and coming back"
    );
    Ok(())
}

fn styles_pick_attack_types() -> Outcome {
    use driftmoor_core::rules::attack_type::MeleeType;
    let mut s = Sim::new();
    s.equip(EquipSlot::Weapon, ItemId::SteelScimitar, 1);
    for (style, want) in [
        (CombatStyle::Accurate, MeleeType::Slash),
        (CombatStyle::Controlled, MeleeType::Stab),
    ] {
        s.act(Command::SetCombatStyle(style));
        s.tick(1);
        let got = s.g.melee_attack_type();
        check!(
            got == want,
            "a scimitar on {:?} attacks with {:?}",
            style,
            got
        );
    }
    s.g.equipment.worn.remove(&EquipSlot::Weapon);
    check!(
        s.g.melee_attack_type() == MeleeType::Crush,
        "fists don't crush"
    );
    Ok(())
}

/// Shop prices follow stock: each one bought makes the next dearer, each one sold makes the
/// shop pay less (OSRS wiki: General store).
fn shop_prices_follow_stock() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Coins, 100_000);
    let idx =
        s.g.shop
            .stock
            .iter()
            .position(|st| st.id == ItemId::IronScimitar)
            .ok_or("shop has no iron scimitar")?;
    let value = ItemId::IronScimitar.def().value;
    check!(
        s.g.shop.buy_price(ItemId::IronScimitar) == value,
        "at usual stock an iron scimitar costs {} (value {})",
        s.g.shop.buy_price(ItemId::IronScimitar),
        value
    );
    let coins = s.count(ItemId::Coins);
    s.act(Command::ShopBuyIndex(idx, 1));
    check!(
        coins - s.count(ItemId::Coins) == value,
        "the first one cost the wrong amount"
    );
    check!(
        s.g.shop.buy_price(ItemId::IronScimitar) > value,
        "buying one didn't raise the price"
    );
    // Selling: 40% of value, then 3% less for each one beyond usual stock.
    let item = ItemId::StarmetalScimitar;
    let v = item.def().value;
    let mut paid = Vec::new();
    for _ in 0..3 {
        s.give(item, 1);
        let coins = s.count(ItemId::Coins);
        let slot = s.slot(item)?;
        s.act(Command::ShopSellSlot(slot, 1));
        paid.push(s.count(ItemId::Coins) - coins);
    }
    let want = vec![v * 40 / 100, v * 37 / 100, v * 34 / 100];
    check!(paid == want, "paid {:?} for three, want {:?}", paid, want);
    Ok(())
}

/// Bought-out stock comes back, and what players sold drains away, once a minute.
fn shops_restock() -> Outcome {
    use driftmoor_core::economy::RESTOCK_TICKS;
    let mut s = Sim::new();
    s.give(ItemId::Coins, 100_000);
    let idx =
        s.g.shop
            .stock
            .iter()
            .position(|st| st.id == ItemId::SteelScimitar)
            .ok_or("shop has no steel scimitar")?;
    let usual = s.g.shop.stock[idx].amount;
    for _ in 0..usual {
        s.act(Command::ShopBuyIndex(idx, 1));
    }
    check!(
        s.g.shop.stock[idx].amount == 0,
        "couldn't buy out the stock"
    );
    s.give(ItemId::StarmetalScimitar, 1);
    let slot = s.slot(ItemId::StarmetalScimitar)?;
    s.act(Command::ShopSellSlot(slot, 1));
    s.tick(RESTOCK_TICKS as u32 + 1);
    let held = |s: &Sim, id| {
        s.g.shop
            .stock
            .iter()
            .find(|st| st.id == id)
            .map_or(0, |st| st.amount)
    };
    check!(
        held(&s, ItemId::SteelScimitar) > 0,
        "nothing restocked after a minute"
    );
    check!(
        held(&s, ItemId::StarmetalScimitar) == 0,
        "the sold scimitar didn't destock"
    );
    // The other shops restock too, not only the one last browsed.
    let other =
        s.g.shops
            .iter()
            .position(|sh| !sh.base.is_empty() && sh.name != s.g.shop.name)
            .ok_or("only one shop")?;
    let item = s.g.shops[other].base[0].id;
    s.g.shops[other]
        .stock
        .iter_mut()
        .filter(|st| st.id == item)
        .for_each(|st| st.amount = 0);
    s.tick(RESTOCK_TICKS as u32 + 1);
    check!(
        s.g.shops[other]
            .stock
            .iter()
            .any(|st| st.id == item && st.amount > 0),
        "a shop not being browsed never restocked"
    );
    Ok(())
}

/// Buying from a shop and selling on the Trading Post makes no money (#158).
fn no_shop_to_market_profit() -> Outcome {
    use driftmoor_core::economy::TradingPost;
    let s = Sim::new();
    for shop in s.g.all_shops() {
        for b in &shop.base {
            let guide = TradingPost::market_guide_price(b.id);
            check!(
                guide <= shop.buy_price(b.id),
                "{} sells {:?} for {} but the Trading Post pays {}",
                shop.name,
                b.id,
                shop.buy_price(b.id),
                guide
            );
        }
    }
    Ok(())
}

/// Stages a bowman `dist` tiles in line from a cow that can't move.
fn stage_archer(s: &mut Sim, dist: i32, style: CombatStyle) -> Result<usize, String> {
    s.tank();
    s.set_level(Skill::Ranged, 99);
    s.equip(EquipSlot::Weapon, ItemId::Shortbow, 1);
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 1000);
    s.act(Command::SetCombatStyle(style));
    let (id, pos) = s.npc(NpcKind::Cow)?;
    let from = tile_in_line(s, pos, dist)?;
    stage_npc(s, id, pos, from);
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.frozen_ticks = 200;
    }
    Ok(id)
}

fn arrows_left(g: &GameState) -> u32 {
    g.equipment
        .worn
        .get(&EquipSlot::Ammo)
        .map_or(0, |a| a.amount)
}

/// Longrange shoots from 9 tiles and splits the XP between Ranged and Defence.
fn longrange_bow() -> Outcome {
    let mut s = Sim::new();
    let id = stage_archer(&mut s, 9, CombatStyle::Defensive)?;
    let here = s.g.player_pos;
    let (rng0, def0) = (s.xp(Skill::Ranged), s.xp(Skill::Defence));
    s.act(Command::AttackNpc(id));
    for _ in 0..40 {
        if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
            n.current_hp = 1000;
        }
        s.tick(1);
        if s.xp(Skill::Defence) > def0 {
            break;
        }
    }
    check!(
        s.g.player_pos == here,
        "walked in from 9 tiles on Longrange"
    );
    let (rng, def) = (s.xp(Skill::Ranged) - rng0, s.xp(Skill::Defence) - def0);
    check!(
        def > 0 && rng == def,
        "Longrange gave {} Ranged and {} Defence XP",
        rng,
        def
    );
    // Accurate only reaches 7, so the player walks in.
    let mut s = Sim::new();
    let id = stage_archer(&mut s, 9, CombatStyle::Accurate)?;
    let here = s.g.player_pos;
    s.act(Command::AttackNpc(id));
    s.tick(3);
    check!(s.g.player_pos != here, "shot from 9 tiles on Accurate");
    Ok(())
}

/// Rapid shoots one tick sooner than Accurate.
fn rapid_bow() -> Outcome {
    let mut shots = Vec::new();
    for style in [CombatStyle::Accurate, CombatStyle::Aggressive] {
        let mut s = Sim::new();
        let id = stage_archer(&mut s, 4, style)?;
        s.act(Command::AttackNpc(id));
        for _ in 0..60 {
            if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
                n.current_hp = 1000;
            }
            if s.g.pending_interaction.is_none() {
                s.act(Command::AttackNpc(id));
            }
            s.tick(1);
        }
        shots.push(1000 - arrows_left(&s.g));
    }
    let speed = ItemId::Shortbow.def().attack_speed_ticks as u32;
    check!(
        shots[1] > shots[0] && shots[1] >= 60 / speed,
        "Accurate loosed {} arrows and Rapid {} in 60 ticks",
        shots[0],
        shots[1]
    );
    Ok(())
}

/// A Controlled hit pays 1.33 XP per damage in each skill; only some weapons have it.
fn controlled_xp() -> Outcome {
    let mut s = Sim::new();
    s.equip(EquipSlot::Weapon, ItemId::SteelScimitar, 1);
    s.act(Command::SetCombatStyle(CombatStyle::Controlled));
    let before: Vec<u32> = [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ]
    .iter()
    .map(|&k| s.xp(k))
    .collect();
    s.g.grant_combat_xp(3, false);
    let gained: Vec<u32> = [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ]
    .iter()
    .zip(&before)
    .map(|(&k, b)| s.xp(k) - b)
    .collect();
    check!(
        gained == vec![4, 4, 4, 4],
        "a 3-damage Controlled hit gave {:?}",
        gained
    );
    // The greatsword's third button is an aggressive Smash: Strength only.
    s.equip(EquipSlot::Weapon, ItemId::WarlordGreatsword, 1);
    let (att, str_) = (s.xp(Skill::Attack), s.xp(Skill::Strength));
    s.g.grant_combat_xp(3, false);
    check!(
        s.xp(Skill::Attack) == att && s.xp(Skill::Strength) - str_ == 12,
        "the greatsword's Smash didn't train Strength alone"
    );
    Ok(())
}

/// Chops (or mines) `kind` at level 99 until it empties; returns (products, ticks taken,
/// respawn ticks it was given).
fn deplete(
    kind: ObjectKind,
    product: ItemId,
    skill: Skill,
    tool: ItemId,
) -> Result<(u32, u32, u32), String> {
    let mut s = Sim::new();
    s.tank();
    s.set_level(skill, 99);
    s.g.inventory.slots.iter_mut().for_each(|x| *x = None);
    s.give(tool, 1);
    let (id, pos) = s.obj(kind)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    for t in 1..=120 {
        s.tick(1);
        let o =
            s.g.world
                .objects
                .iter()
                .find(|o| o.id == id)
                .ok_or("object gone")?;
        if o.depleted_ticks > 0 {
            return Ok((s.count(product), t, o.depleted_ticks));
        }
    }
    let o =
        s.g.world
            .objects
            .iter()
            .find(|o| o.id == id)
            .ok_or("object gone")?;
    Err(format!(
        "{:?} never emptied ({} {:?} cut, timer {}, last message {:?})",
        kind,
        s.count(product),
        product,
        o.cut_ticks,
        s.g.chat_log.last().map(|m| m.text.clone())
    ))
}

/// A regular tree falls after one log; an oak lasts its 45-tick timer (OSRS wiki: Woodcutting).
fn trees_fall_by_the_rules() -> Outcome {
    let (logs, _, back) = deplete(
        ObjectKind::Tree,
        ItemId::Logs,
        Skill::Woodcutting,
        ItemId::StarmetalAxe,
    )?;
    check!(
        logs == 1,
        "a regular tree gave {} logs before falling",
        logs
    );
    check!(
        (59..=100).contains(&back),
        "a regular tree grows back in {} ticks",
        back
    );
    let (logs, ticks, back) = deplete(
        ObjectKind::OakTree,
        ItemId::OakLogs,
        Skill::Woodcutting,
        ItemId::StarmetalAxe,
    )?;
    check!(
        logs >= 5 && ticks >= 40,
        "an oak fell after {} logs in {} ticks",
        logs,
        ticks
    );
    check!(back <= 14, "an oak grows back in {} ticks", back);
    Ok(())
}

/// Each ore has its own respawn: copper 4 ticks, coal 50.
fn rock_respawn_times() -> Outcome {
    let (_, _, copper) = deplete(
        ObjectKind::CopperRock,
        ItemId::CopperOre,
        Skill::Mining,
        ItemId::StarmetalPickaxe,
    )?;
    let (_, _, coal) = deplete(
        ObjectKind::CoalRock,
        ItemId::Coal,
        Skill::Mining,
        ItemId::StarmetalPickaxe,
    )?;
    check!(
        copper <= 4 && coal >= 45,
        "copper back in {} ticks, coal in {}",
        copper,
        coal
    );
    Ok(())
}

/// A starmetal axe needs Woodcutting 41; below that the bronze axe is used, or nothing.
fn tools_need_their_level() -> Outcome {
    let mut s = Sim::new();
    s.g.inventory = crate::items::Inventory::default();
    s.g.equipment.worn.remove(&EquipSlot::Weapon);
    s.set_level(Skill::Woodcutting, 30);
    s.give(ItemId::StarmetalAxe, 1);
    let (id, pos) = s.obj(ObjectKind::Tree)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.log_has("You need a Woodcutting level of 41"),
        "chopped with a starmetal axe at level 30"
    );
    check!(s.count(ItemId::Logs) == 0, "got logs without a usable axe");
    s.give(ItemId::BronzeAxe, 1);
    s.act(Command::InteractObject(id));
    check!(
        s.until(60, |g| g.inventory.count(ItemId::Logs) > 0),
        "the bronze axe wasn't used"
    );
    Ok(())
}

/// A random event is a visitor beside the player: talk for a gift, dismiss them, or let
/// them leave after about a minute (OSRS wiki: Random events).
fn random_event_visitors() -> Outcome {
    use driftmoor_core::random_events::VISIT_TICKS;
    let visitor = |s: &Sim| s.g.visitor.map(|(id, _)| id);
    // Talking to them hands over the gift.
    let mut s = Sim::new();
    s.tank();
    s.g.random_events.ticks_until_next_roll = 1;
    check!(s.until(5, |g| g.visitor.is_some()), "no visitor came");
    let id = visitor(&s).ok_or("no visitor")?;
    let npc =
        s.g.npcs
            .iter()
            .find(|n| n.id == id)
            .ok_or("visitor not in the world")?;
    check!(
        npc.pos.chebyshev_distance(s.g.player_pos) <= 1,
        "the visitor isn't beside the player"
    );
    check!(npc.overhead_text.is_some(), "the visitor says nothing");
    let free = s.g.inventory.free_slots();
    s.act(Command::TalkNpc(id));
    check!(
        s.until(5, |g| g.visitor.is_none()),
        "the visitor stayed after the talk"
    );
    check!(s.g.inventory.free_slots() < free, "no gift");
    check!(
        !s.g.npcs.iter().any(|n| n.id == id),
        "the visitor is still standing there"
    );
    // Dismissing sends them off empty-handed.
    s.g.random_events.ticks_until_next_roll = 1;
    check!(s.until(5, |g| g.visitor.is_some()), "no second visitor");
    let id = visitor(&s).ok_or("no visitor")?;
    let free = s.g.inventory.free_slots();
    s.act(Command::DismissNpc(id));
    check!(
        s.g.visitor.is_none() && s.g.inventory.free_slots() == free,
        "dismissing failed"
    );
    // Ignored, they leave after about a minute.
    s.g.random_events.ticks_until_next_roll = 1;
    check!(s.until(5, |g| g.visitor.is_some()), "no third visitor");
    s.tick(VISIT_TICKS as u32 - 5);
    check!(s.g.visitor.is_some(), "the visitor left early");
    check!(
        s.until(10, |g| g.visitor.is_none()),
        "the visitor never left"
    );
    Ok(())
}

/// Outside multicombat areas only one monster fights the player at a time; in the Ember Pits
/// they all can (OSRS wiki: Single-way combat).
fn single_way_combat() -> Outcome {
    use driftmoor_core::rules::multi;
    // Who swings at the player over 30 ticks, with two goblins on either side.
    fn attackers(s: &mut Sim, centre: TilePos) -> Result<Vec<usize>, String> {
        let around: Vec<TilePos> = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .map(|&(dx, dy)| TilePos::new(centre.x + dx, centre.y + dy))
            .filter(|&t| s.g.world.is_tile_walkable(t))
            .collect();
        check!(around.len() >= 2, "no room for two goblins at {:?}", centre);
        let ids: Vec<usize> =
            s.g.npcs
                .iter()
                .filter(|n| n.kind == NpcKind::Goblin && n.is_alive())
                .take(2)
                .map(|n| n.id)
                .collect();
        check!(ids.len() == 2, "fewer than two goblins");
        // Staggered, so each swing shows as the latest fight.
        for (i, (&id, &at)) in ids.iter().zip(&around).enumerate() {
            stage_npc(s, id, at, centre);
            let n =
                s.g.npcs
                    .iter_mut()
                    .find(|n| n.id == id)
                    .ok_or("goblin gone")?;
            n.target_player = true;
            n.attack_cooldown = 2 * i as u8;
        }
        s.g.fighting = None;
        let mut seen = Vec::new();
        for _ in 0..30 {
            s.tick(1);
            if let Some((PendingInteraction::AttackNpc(id), _)) = &s.g.fighting
                && !seen.contains(id)
            {
                seen.push(*id);
            }
        }
        Ok(seen)
    }
    let mut s = Sim::new();
    s.tank();
    s.g.settings.auto_retaliate = false;
    let (_, gob) = s.npc(NpcKind::Goblin)?;
    let field = [(0, 0), (2, 0), (0, 2), (-2, 0), (0, -2), (3, 3)]
        .iter()
        .map(|&(dx, dy)| TilePos::new(gob.x + dx, gob.y + dy))
        .find(|&t| {
            !multi::is_multi(t)
                && s.g.world.is_tile_walkable(t)
                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .filter(|&&(dx, dy)| {
                        s.g.world.is_tile_walkable(TilePos::new(t.x + dx, t.y + dy))
                    })
                    .count()
                    >= 2
        })
        .ok_or("no open tile near the goblins")?;
    let seen = attackers(&mut s, field)?;
    check!(
        seen.len() == 1,
        "{} goblins fought the player at once outside multi",
        seen.len()
    );
    // The player can't pick a second fight either.
    let other =
        s.g.npcs
            .iter()
            .find(|n| n.kind == NpcKind::Goblin && n.is_alive() && n.id != seen[0])
            .map(|n| n.id)
            .ok_or("no second goblin")?;
    s.act(Command::AttackNpc(other));
    s.tick(3);
    check!(
        s.log_has("already fighting something else"),
        "the player attacked a second monster in single-way combat"
    );
    // In the Ember Pits both swing.
    let mut s = Sim::new();
    s.tank();
    s.g.settings.auto_retaliate = false;
    let seen = attackers(&mut s, driftmoor_core::pvm::ember_pit_arena())?;
    check!(
        seen.len() == 2,
        "only {} goblin fought in the Ember Pits",
        seen.len()
    );
    Ok(())
}

/// Combat spells are aimed: pick one, click a target, walk into range and cast. They need
/// their Magic level, and a miss splashes for the base XP only (OSRS wiki: Magic, Splashing).
fn aimed_spells() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.act(Command::ToggleAutoRetaliate);
    // Too low a level: the spell won't even arm.
    s.act(Command::ArmSpell(Some(CombatSpell::FlameBolt)));
    check!(
        s.g.ui.armed_spell.is_none() && s.log_has("Magic level of 13"),
        "Flame Bolt armed at Magic 1"
    );
    s.act(Command::ArmSpell(Some(CombatSpell::GustBolt)));
    check!(
        s.g.ui.armed_spell == Some(CombatSpell::GustBolt),
        "Gust Bolt didn't arm"
    );
    // Clicking a cow out of range walks into range, then casts at that cow.
    let (cow, pos) = s.npc(NpcKind::Cow)?;
    let from = tile_in_line(&s, pos, 4)?;
    let far = TilePos::new(from.x + (from.x - pos.x) * 3, from.y + (from.y - pos.y) * 3);
    let start = [far, tile_in_line(&s, pos, 8)?]
        .into_iter()
        .find(|&t| s.g.world.is_tile_walkable(t) && !s.g.world.find_path(t, pos, true).is_empty())
        .ok_or("nowhere to stand")?;
    stage_npc(&mut s, cow, pos, start);
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == cow) {
        n.frozen_ticks = 100;
    }
    s.act(Command::CastOn(CombatSpell::GustBolt, cow));
    check!(
        s.g.ui.armed_spell.is_none(),
        "the spell stayed armed after the click"
    );
    let aimed = |g: &GameState| {
        g.pending_hits.iter().any(|h| {
            matches!(h.target, crate::sim::hits::HitTarget::Npc(i)
                | crate::sim::hits::HitTarget::Splash(i) if i == cow)
        })
    };
    check!(s.until(30, aimed), "no bolt at the clicked cow");
    check!(
        s.g.player_pos.chebyshev_distance(pos) <= driftmoor_core::spells::SPELL_RANGE,
        "cast from out of range"
    );
    // At Magic 1 against a guard many bolts splash: no hitsplat, 6 XP each.
    let (gid, gpos) = s.npc(NpcKind::Guard)?;
    s.tp_next_to(gpos)?;
    let mut splashes = 0;
    for _ in 0..40 {
        s.give(ItemId::AirRune, 1);
        s.give(ItemId::MindRune, 1);
        s.g.attack_cooldown = 0;
        s.g.fighting = None;
        let xp = s.xp(Skill::Magic);
        let n = s.g.pending_hits.len();
        s.cast(CombatSpell::GustBolt, gid);
        let splashed =
            s.g.pending_hits
                .iter()
                .skip(n)
                .any(|h| matches!(h.target, crate::sim::hits::HitTarget::Splash(_)));
        if splashed {
            splashes += 1;
            check!(
                s.xp(Skill::Magic) - xp == 6,
                "a splash gave {} XP",
                s.xp(Skill::Magic) - xp
            );
        }
    }
    check!(
        splashes > 0,
        "40 bolts at Magic 1 never splashed on a guard"
    );
    let before =
        s.g.npcs
            .iter()
            .find(|n| n.id == gid)
            .map_or(0, |n| n.hitsplats.len());
    s.g.pending_hits
        .retain(|h| matches!(h.target, crate::sim::hits::HitTarget::Splash(_)));
    s.tick(6);
    let after =
        s.g.npcs
            .iter()
            .find(|n| n.id == gid)
            .map_or(0, |n| n.hitsplats.len());
    check!(after <= before, "a splash drew a hitsplat");
    check!(
        s.g.projectiles
            .iter()
            .any(|p| p.kind == driftmoor_core::projectiles::ProjectileKind::Splash),
        "no splash shown"
    );
    Ok(())
}

/// Running drains 59 units a tick at Agility 1 and 40 at 99 (10,000 is 100%); walking or
/// standing restores floor(Agility / 10) + 15 a tick (OSRS wiki: Energy).
fn run_energy_formulas() -> Outcome {
    use driftmoor_core::rules::energy::MAX;
    let mut s = Sim::new();
    // Back and forth along a straight run, so there is always a path.
    let a = s.g.player_pos;
    let b = tile_in_line(&s, a, 6)?;
    for (agility, drain) in [(1, 59), (99, 40)] {
        s.set_level(Skill::Agility, agility);
        s.g.run_energy = MAX;
        s.g.running = true;
        s.act(Command::WalkHere(b));
        let before = s.g.run_energy;
        s.tick(1);
        check!(
            before - s.g.run_energy == drain,
            "a running tick at Agility {} cost {} units",
            agility,
            before - s.g.run_energy
        );
        s.tp(a);
        s.g.player_path.clear();
    }
    for (agility, regen) in [(1, 15), (50, 20), (99, 24)] {
        s.set_level(Skill::Agility, agility);
        s.g.run_energy = 0;
        s.tick(10);
        check!(
            s.g.run_energy == 10 * regen,
            "10 idle ticks at Agility {} restored {} units",
            agility,
            s.g.run_energy
        );
    }
    Ok(())
}

/// Chasing a moving target re-paths as soon as it moves, instead of walking to where it was
/// (OSRS wiki: Pathfinding).
fn chase_repaths_to_a_moving_target() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (cow, pos) = s.npc(NpcKind::Cow)?;
    let start = tile_in_line(&s, pos, 8)?;
    stage_npc(&mut s, cow, pos, start);
    s.act(Command::AttackNpc(cow));
    s.tick(1);
    // Move the cow somewhere open, a few tiles from where it was.
    let moved = [
        (3, 3),
        (-3, 3),
        (3, -3),
        (-3, -3),
        (4, 0),
        (0, 4),
        (-4, 0),
        (0, -4),
    ]
    .iter()
    .map(|&(dx, dy)| TilePos::new(pos.x + dx, pos.y + dy))
    .find(|&t| {
        s.g.world.is_tile_walkable(t)
            && t.chebyshev_distance(start) > 2
            && !s.g.world.find_path_to_melee(s.g.player_pos, t).is_empty()
    })
    .ok_or("nowhere to move the cow")?;
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == cow) {
        n.pos = moved;
        n.prev_pos = moved;
        n.spawn_pos = moved;
        n.frozen_ticks = 50;
    }
    s.tick(1);
    let end =
        s.g.player_path
            .back()
            .copied()
            .ok_or("no path after the cow moved")?;
    check!(
        end.chebyshev_distance(moved) <= 1,
        "the path still ends at {:?}, by the old spot {:?}, not the cow at {:?}",
        end,
        pos,
        moved
    );
    check!(
        s.until(30, |g| g.player_pos.is_cardinal_to(moved)),
        "never caught up with the cow"
    );
    Ok(())
}

/// Prayers drain through a counter: a Ward adds 12 a tick and a point goes each time the
/// counter passes 60, plus 2 per point of prayer bonus (OSRS wiki: Prayer).
fn prayer_drain_rates() -> Outcome {
    // Ticks for 10 points to drain with Ward Melee on.
    fn ten_points(s: &mut Sim) -> Result<u32, String> {
        s.set_level(Skill::Prayer, 70);
        s.g.active_prayers.clear();
        s.g.prayer_drain = 0;
        s.act(Command::TogglePrayer(Prayer::WardMelee));
        let start = s.g.prayer_points;
        for t in 1..=200 {
            s.tick(1);
            if s.g.prayer_points <= start - 10.0 {
                return Ok(t);
            }
        }
        Err("10 points never drained".into())
    }
    let mut s = Sim::new();
    let bare = ten_points(&mut s)?;
    check!(
        bare == 51,
        "10 points went in {} ticks with no prayer bonus, want 51",
        bare
    );
    // A +8 prayer bonus raises the resistance to 76.
    s.equip(EquipSlot::Weapon, ItemId::WarlordGreatsword, 1);
    check!(
        s.g.equipment.total_bonuses().prayer_bonus == 8,
        "the greatsword's prayer bonus isn't 8"
    );
    let blessed = ten_points(&mut s)?;
    check!(
        blessed == 64,
        "10 points went in {} ticks with +8 prayer bonus, want 64",
        blessed
    );
    Ok(())
}

/// Idle NPCs wander within their own range (bankers stay put) and never stand on each
/// other's tiles (OSRS wiki: Non-player character, Safespot).
fn npcs_wander_and_never_stack() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.settings.auto_retaliate = false;
    let (bid, bpos) = s.npc(NpcKind::Banker)?;
    let (cid, _) = s.npc(NpcKind::Cow)?;
    let cow_home =
        s.g.npcs
            .iter()
            .find(|n| n.id == cid)
            .ok_or("cow gone")?
            .spawn_pos;
    let mut cow_tiles = std::collections::HashSet::new();
    for _ in 0..300 {
        s.tick(1);
        let banker = s.g.npcs.iter().find(|n| n.id == bid).ok_or("banker gone")?;
        check!(
            banker.pos == bpos,
            "the banker wandered to {:?}",
            banker.pos
        );
        let cow = s.g.npcs.iter().find(|n| n.id == cid).ok_or("cow gone")?;
        if !cow.target_player && cow.is_alive() {
            check!(
                cow.pos.chebyshev_distance(cow_home) <= NpcKind::Cow.wander_radius(),
                "the cow wandered {} tiles from home",
                cow.pos.chebyshev_distance(cow_home)
            );
            cow_tiles.insert(cow.pos);
        }
    }
    check!(
        cow_tiles.len() >= 3,
        "the cow only ever stood on {} tiles",
        cow_tiles.len()
    );
    // Three goblins chasing the player end up on three tiles, not one.
    let (_, gpos) = s.npc(NpcKind::Goblin)?;
    let player_at = tile_in_line(&s, gpos, 5)?;
    let ids: Vec<usize> =
        s.g.npcs
            .iter()
            .filter(|n| n.kind == NpcKind::Goblin && n.is_alive())
            .take(3)
            .map(|n| n.id)
            .collect();
    check!(ids.len() == 3, "fewer than three goblins");
    let starts: Vec<TilePos> = [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1), (1, 1)]
        .iter()
        .map(|&(dx, dy)| TilePos::new(gpos.x + dx, gpos.y + dy))
        .filter(|&t| s.g.world.is_tile_walkable(t) && t != player_at)
        .take(3)
        .collect();
    check!(starts.len() == 3, "no room for three goblins");
    // Nobody fights them (no bots, no auto-retaliate), so all three are still standing at
    // the end: a bot hunting goblins used to finish one off, depending on the rolls.
    s.g.settings.auto_retaliate = false;
    s.g.bots.clear();
    s.tp(player_at);
    for (&id, &at) in ids.iter().zip(&starts) {
        let n =
            s.g.npcs
                .iter_mut()
                .find(|n| n.id == id)
                .ok_or("goblin gone")?;
        n.pos = at;
        n.prev_pos = at;
        n.spawn_pos = at;
        n.target_player = true;
    }
    s.tick(15);
    let tiles: std::collections::HashSet<TilePos> =
        s.g.npcs
            .iter()
            .filter(|n| ids.contains(&n.id) && n.is_alive())
            .map(|n| n.pos)
            .collect();
    check!(
        tiles.len() == 3,
        "three chasing goblins stood on {} tile(s)",
        tiles.len()
    );
    Ok(())
}

/// Walking away ends the action, so the player faces the way they walk, not the old target.
fn walking_away_drops_the_target() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.settings.auto_retaliate = false;
    let (id, pos) = s.npc(NpcKind::Goblin)?;
    s.tp_next_to(pos)?;
    s.act(Command::AttackNpc(id));
    check!(
        s.until(5, |g| g.action.target.is_some()),
        "attacking set no target to face"
    );
    let behind = tile_in_line(&s, s.g.player_pos, 3)?;
    s.act(Command::WalkHere(behind));
    s.tick(1);
    check!(
        s.g.action.target.is_none(),
        "still facing {:?} while walking away",
        s.g.action.target
    );
    Ok(())
}

/// Logging out or loading waits 16 ticks after the last attack, a load asks for a second
/// press, and nothing in flight survives a load (OSRS wiki: Logout button).
fn no_logout_in_combat() -> Outcome {
    let mut s = Sim::new();
    s.act(Command::SaveGame);
    s.g.last_attacked = Some(s.g.tick_count);
    let at = s.g.player_pos;
    s.act(Command::Logout);
    check!(
        s.log_has("can't log out until 10 seconds after"),
        "logged out straight after being attacked"
    );
    check!(s.g.logout_blocked(), "the logout lock isn't on");
    s.tick(16);
    check!(
        !s.g.logout_blocked(),
        "still locked 16 ticks after the attack"
    );
    // One press of Load only asks.
    s.tp(tile_in_line(&s, at, 3)?);
    let moved = s.g.player_pos;
    s.act(Command::LoadGame);
    check!(
        s.g.player_pos == moved,
        "a single Load press loaded the save"
    );
    check!(s.log_has("Load again to confirm"), "no confirmation asked");
    s.g.spec.poison.inflict(4);
    s.g.pending_hits.push(crate::sim::hits::PendingHit {
        target: crate::sim::hits::HitTarget::Player,
        damage: 5,
        land_tick: s.g.tick_count + 2,
    });
    s.act(Command::LoadGame);
    check!(s.g.player_pos == at, "the confirmed load didn't load");
    check!(
        !s.g.spec.poison.is_active() && s.g.pending_hits.is_empty(),
        "poison or a hit in flight survived the load"
    );
    Ok(())
}

/// Bank, shop and trade clicks move 1, 5, 10, All or All-but-1, as far as there is room
/// (#170, #18, #58).
fn quantities() -> Outcome {
    let mut s = Sim::new();
    s.g.inventory = crate::items::Inventory::default();
    s.g.bank = vec![ItemStack {
        id: ItemId::Logs,
        amount: 30,
        noted: false,
    }];
    let banked = |s: &Sim| {
        s.g.bank
            .iter()
            .find(|b| b.id == ItemId::Logs)
            .map_or(0, |b| b.amount)
    };
    s.act(Command::WithdrawBankIndex(0, u32::MAX));
    check!(
        s.count(ItemId::Logs) == 28 && banked(&s) == 2,
        "Withdraw-All should fill the 28 slots and leave 2 ({} held, {} banked)",
        s.count(ItemId::Logs),
        banked(&s)
    );
    let slot = s.slot(ItemId::Logs)?;
    s.act(Command::DepositInventorySlot(slot, 5));
    check!(
        s.count(ItemId::Logs) == 23 && banked(&s) == 7,
        "Deposit-5 moved the wrong amount"
    );
    let slot = s.slot(ItemId::Logs)?;
    s.act(Command::DepositInventorySlot(
        slot,
        s.count(ItemId::Logs) - 1,
    ));
    check!(
        s.count(ItemId::Logs) == 1,
        "Deposit-All-but-1 should keep one"
    );
    // The shop: Buy-5 buys five, Sell-10 sells what there is.
    s.g.inventory = crate::items::Inventory::default();
    s.give(ItemId::Coins, 10_000);
    let idx =
        s.g.shop
            .stock
            .iter()
            .position(|st| st.amount >= 5 && !st.id.def().stackable)
            .ok_or("no shop line with 5 in stock")?;
    let item = s.g.shop.stock[idx].id;
    s.act(Command::ShopBuyIndex(idx, 5));
    check!(s.count(item) == 5, "Buy-5 bought {}", s.count(item));
    check!(
        s.log_has("You bought 5x"),
        "the buy wasn't reported as one deal"
    );
    let slot = s.slot(item)?;
    s.act(Command::ShopSellSlot(slot, 10));
    check!(s.count(item) == 0, "Sell-10 should sell all five");
    check!(
        s.log_has("You sold 5x"),
        "the sale wasn't reported as one deal"
    );
    // The trade window: Offer-10 coins.
    s.tp_next_to(s.g.bots[0].pos)?;
    s.act(Command::TradeWithBot(s.g.bots[0].id));
    let slot = s.slot(ItemId::Coins)?;
    let coins = s.count(ItemId::Coins);
    s.act(Command::TradeOfferInvSlot(slot, 10));
    check!(
        s.count(ItemId::Coins) == coins - 10,
        "Offer-10 didn't offer 10 coins"
    );
    Ok(())
}

/// The chat log keeps its newest 500 lines for the chat box to scroll back through (#169).
fn chat_log_is_capped() -> Outcome {
    let mut s = Sim::new();
    for i in 0..600 {
        s.g.log_game(format!("line {i}"));
    }
    s.tick(1);
    let log = &s.g.chat_log;
    check!(
        log.len() == crate::sim::state::CHAT_LOG_MAX,
        "the log kept {} lines",
        log.len()
    );
    check!(
        log.iter().any(|m| m.text == "line 599") && !log.iter().any(|m| m.text == "line 0"),
        "the oldest lines should go first"
    );
    Ok(())
}

/// Trees, rocks and other tall scenery block line of sight, and sight is the same both ways
/// (#172): a spell cast at a cow behind a tree walks round it before it is cast.
fn trees_block_line_of_sight() -> Outcome {
    let mut s = Sim::new();
    let w = |s: &Sim, x: i32, y: i32| s.g.world.is_tile_walkable(TilePos::new(x, y));
    let tree =
        s.g.world
            .objects
            .iter()
            .filter(|o| o.kind == crate::world::ObjectKind::Tree)
            .map(|o| o.pos)
            .find(|p| {
                (1..=3).all(|k| w(&s, p.x - k, p.y) && w(&s, p.x + k, p.y))
                    && w(&s, p.x, p.y + 1)
                    && w(&s, p.x, p.y - 1)
            })
            .ok_or("no tree with open ground around it")?;
    let (west, east) = (
        TilePos::new(tree.x - 2, tree.y),
        TilePos::new(tree.x + 2, tree.y),
    );
    check!(
        !s.g.world.has_line_of_sight(west, east) && !s.g.world.has_line_of_sight(east, west),
        "a tree didn't block the line of sight across it"
    );
    // Symmetric for every pair of tiles around the tree.
    for ax in -3..=3 {
        for ay in -3..=3 {
            for bx in -3..=3 {
                for by in -3..=3 {
                    let a = TilePos::new(tree.x + ax, tree.y + ay);
                    let b = TilePos::new(tree.x + bx, tree.y + by);
                    check!(
                        s.g.world.has_line_of_sight(a, b) == s.g.world.has_line_of_sight(b, a),
                        "line of sight {:?} -> {:?} differs from the way back",
                        a,
                        b
                    );
                }
            }
        }
    }
    s.set_level(Skill::Magic, 1);
    s.give(ItemId::AirRune, 10);
    s.give(ItemId::MindRune, 10);
    let (id, _) = s.npc(NpcKind::Cow)?;
    stage_npc(&mut s, id, east, west);
    s.g.npcs
        .iter_mut()
        .find(|n| n.id == id)
        .ok_or("cow")?
        .wander_to = None;
    s.cast(CombatSpell::GustBolt, id);
    check!(
        s.until(10, |g| g.player_pos != west),
        "the player cast through a tree instead of walking round it"
    );
    Ok(())
}

/// Clicking out on a lake walks to the closest reachable tile on the shore instead of doing
/// nothing (#173, #14, #73).
fn unreachable_click_walks_to_the_shore() -> Outcome {
    use crate::world::Terrain;
    let mut s = Sim::new();
    let w = |s: &Sim, p: TilePos| s.g.world.is_tile_walkable(p);
    let water =
        |s: &Sim, x: i32, y: i32| s.g.world.get_terrain(TilePos::new(x, y)) == Terrain::Water;
    // Deep water: 5 tiles of it every way, with dry land within the 21x21 square.
    let start = s.g.player_pos;
    let mut lake = None;
    'search: for r in 5..200 {
        for y in start.y - r..=start.y + r {
            for x in start.x - r..=start.x + r {
                if (y - start.y).abs() != r && (x - start.x).abs() != r {
                    continue;
                }
                let deep = (-5..=5).all(|dy| (-5..=5).all(|dx| water(&s, x + dx, y + dy)));
                let shore = (-10..=10)
                    .flat_map(|dy| (-10..=10).map(move |dx| TilePos::new(x + dx, y + dy)))
                    .find(|&p| w(&s, p));
                if let (true, Some(shore)) = (deep, shore) {
                    lake = Some((TilePos::new(x, y), shore));
                    break 'search;
                }
            }
        }
    }
    let (goal, shore) = lake.ok_or("no lake")?;
    s.tp(shore);
    let best = (-10..=10)
        .flat_map(|dy| (-10..=10).map(move |dx| TilePos::new(goal.x + dx, goal.y + dy)))
        .filter(|&p| {
            w(&s, p) && (p == shore || s.g.world.find_path(shore, p, false).back() == Some(&p))
        })
        .map(|p| (p.x - goal.x).pow(2) + (p.y - goal.y).pow(2))
        .min()
        .ok_or("no reachable tile")?;
    s.act(Command::WalkHere(goal));
    s.until(60, |g| g.player_path.is_empty());
    let p = s.g.player_pos;
    check!(w(&s, p), "the player ended up in the water at {:?}", p);
    check!(
        (p.x - goal.x).pow(2) + (p.y - goal.y).pow(2) == best,
        "the player stopped at {:?}, not the closest reachable tile to {:?}",
        p,
        goal
    );
    Ok(())
}

/// Run won't go on under 1% energy, and Ctrl on a click runs or walks that trip once
/// against the setting (#178).
fn run_toggle_and_ctrl_click() -> Outcome {
    use driftmoor_core::rules::energy::MAX;
    let mut s = Sim::new();
    s.g.running = false;
    s.g.run_energy = MAX / 100 - 1;
    s.act(Command::ToggleRun);
    check!(
        !s.g.running && s.log_has("too tired to run"),
        "run went on with under 1% energy"
    );
    s.g.run_energy = MAX;
    s.act(Command::ToggleRun);
    check!(s.g.running, "run didn't go on with full energy");
    s.act(Command::ToggleRun);
    // Walking, but Ctrl held on the click: this trip runs.
    let a = s.g.player_pos;
    let b = tile_in_line(&s, a, 6)?;
    s.act(Command::WalkHere(b));
    s.g.run_invert = true;
    s.tick(1);
    check!(
        s.g.player_pos.chebyshev_distance(a) == 2,
        "a Ctrl-click should run while run is off"
    );
    s.until(10, |g| g.player_path.is_empty());
    check!(!s.g.run_invert, "the one-off run outlasted the trip");
    s.act(Command::WalkHere(a));
    s.tick(1);
    check!(
        s.g.player_pos.chebyshev_distance(b) == 1,
        "an ordinary click should walk again"
    );
    Ok(())
}

/// Fishing spots move to nearby water every 250 to 530 ticks, and whoever was fishing one
/// stops (#186).
fn fishing_spots_move() -> Outcome {
    use crate::world::ObjectKind;
    let mut s = Sim::new();
    s.tick(1);
    let timers = s.g.world.spot_timers.clone();
    check!(!timers.is_empty(), "no fishing spot timers");
    check!(
        // Set to 250-530 on the first tick, and one tick has run down since.
        timers.iter().all(|&(_, _, t)| (249..=529).contains(&t)),
        "a spot timer is out of the 250-530 range"
    );
    // Fish a spot whose timer is about to run out.
    let spot =
        s.g.world
            .objects
            .iter()
            .find(|o| o.kind == ObjectKind::FishingSpotNet)
            .map(|o| (o.id, o.pos))
            .ok_or("no fishing spot")?;
    s.give(ItemId::SmallFishingNet, 1);
    s.tp_next_to(spot.1)?;
    s.act(Command::InteractObject(spot.0));
    s.tick(2);
    check!(
        s.g.pending_interaction == Some(PendingInteraction::Object(spot.0)),
        "the player isn't fishing"
    );
    for t in &mut s.g.world.spot_timers {
        if t.0 == spot.0 {
            t.2 = 1;
        }
    }
    s.tick(1);
    let now =
        s.g.world
            .objects
            .iter()
            .find(|o| o.id == spot.0)
            .ok_or("spot gone")?;
    check!(now.pos != spot.1, "the spot didn't move");
    check!(
        now.pos.chebyshev_distance(spot.1) <= 4,
        "the spot moved too far ({:?} -> {:?})",
        spot.1,
        now.pos
    );
    check!(
        s.g.pending_interaction.is_none(),
        "the player kept fishing a spot that moved away"
    );
    Ok(())
}

/// A trade closes when the player and the bot end up more than 4 tiles apart, a teleport
/// included, and the offer comes back (#257).
fn trade_closes_when_apart() -> Outcome {
    let mut s = Sim::new();
    s.tp_next_to(s.g.bots[0].pos)?;
    s.act(Command::TradeWithBot(s.g.bots[0].id));
    check!(s.g.active_trade.is_some(), "the trade didn't open");
    let coins = s.count(ItemId::Coins);
    let slot = s.slot(ItemId::Coins)?;
    s.act(Command::TradeOfferInvSlot(slot, 10));
    let far = TilePos::new(s.g.bots[0].pos.x + 30, s.g.bots[0].pos.y);
    s.g.player_pos = far;
    s.tick(1);
    check!(s.g.active_trade.is_none(), "the trade survived a teleport");
    check!(
        s.count(ItemId::Coins) == coins,
        "the offered coins didn't come back"
    );
    Ok(())
}

fn quest_completion_restores() -> Outcome {
    let mut s = Sim::new();
    talk_to(&mut s, NpcKind::Tomas)?;
    talk_to(&mut s, NpcKind::Elsie)?;
    s.g.run_energy = 1000;
    s.g.spec.poison.inflict(4);
    talk_to(&mut s, NpcKind::Tomas)?;
    check!(
        s.g.quests.star_crossed_letters == QuestStatus::Completed,
        "quest didn't complete"
    );
    s.tick(1);
    check!(
        s.g.run_energy >= driftmoor_core::rules::energy::MAX - 50,
        "run energy not restored: {}",
        s.g.run_energy
    );
    check!(!s.g.spec.poison.is_active(), "poison not cured");
    Ok(())
}

fn ember_pits_forfeit_on_leaving() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (ent, epos) = s.obj(ObjectKind::EmberPitEntrance)?;
    s.tp_next_to(epos)?;
    s.act(Command::InteractObject(ent));
    s.tick(1);
    check!(s.g.pvm.ember_pit_wave == 1, "pits didn't start");
    let far = driftmoor_core::pvm::ember_pit_arena();
    s.tp(TilePos::new(far.x + 30, far.y));
    s.tick(2);
    check!(s.g.pvm.ember_pit_wave == 0, "run not forfeited");
    check!(s.log_has("the run is over"), "no forfeit message");
    s.tp_next_to(epos)?;
    s.act(Command::InteractObject(ent));
    s.tick(1);
    check!(s.g.pvm.ember_pit_wave == 1, "couldn't re-enter the pits");
    Ok(())
}

fn original_wording() -> Outcome {
    let mut s = Sim::new();
    s.g.skills.add_xp(Skill::Cooking, 200);
    s.tick(1);
    check!(
        !s.log_has("Congratulations, you just advanced"),
        "OSRS level-up text"
    );
    for step in driftmoor_core::clues::CLUE_STEPS {
        check!(
            !step.hint.contains("(around"),
            "clue hint shows coordinates: {}",
            step.hint
        );
    }
    Ok(())
}

fn prayer_groups_exclusive() -> Outcome {
    let mut s = Sim::new();
    for sk in [Skill::Prayer, Skill::Defence] {
        s.set_level(sk, 99);
    }
    s.g.prayer_points = 99.0;
    s.act(Command::TogglePrayer(Prayer::HardyHide));
    s.act(Command::TogglePrayer(Prayer::KeenMind));
    s.act(Command::TogglePrayer(Prayer::StoneHide));
    let on = &s.g.active_prayers;
    check!(
        on.contains(&Prayer::StoneHide) && !on.contains(&Prayer::HardyHide),
        "two Defence prayers on together: {on:?}"
    );
    check!(
        on.contains(&Prayer::KeenMind),
        "an Attack prayer was turned off"
    );
    s.act(Command::TogglePrayer(Prayer::WardMelee));
    s.act(Command::TogglePrayer(Prayer::WardMagic));
    let on = &s.g.active_prayers;
    check!(
        on.contains(&Prayer::WardMagic) && !on.contains(&Prayer::WardMelee),
        "two Wards on together: {on:?}"
    );
    Ok(())
}

fn shift_drop_setting() -> Outcome {
    let mut s = Sim::new();
    check!(
        s.g.settings.shift_drop,
        "shift-click drop should be on by default"
    );
    s.act(Command::ToggleShiftDrop);
    check!(!s.g.settings.shift_drop, "the toggle didn't turn it off");
    s.give(ItemId::Logs, 1);
    let slot = s.slot(ItemId::Logs)?;
    s.act(Command::DropInventorySlot(slot));
    s.tick(1);
    check!(s.count(ItemId::Logs) == 0, "drop didn't drop");
    Ok(())
}

fn pker_hits_respect_defence() -> Outcome {
    let s = Sim::new();
    let pker =
        s.g.bots
            .iter()
            .find(|b| matches!(b.role, crate::bots::BotRole::BlightPker))
            .ok_or("no PKer")?;
    let total = |lvl: u32, bonus: i32, ward: bool| -> u32 {
        (0..3000).map(|_| pker.pker_hit(lvl, bonus, ward)).sum()
    };
    let naked = total(1, 0, false);
    let armoured = total(99, 250, false);
    let warded = total(1, 0, true);
    check!(naked > 0, "PKers never hit");
    check!(
        armoured * 2 < naked,
        "Defence and armour barely help: {armoured} vs {naked}"
    );
    check!(
        warded * 10 < naked * 8,
        "Ward against Melee doesn't cut PKer hits: {warded} vs {naked}"
    );
    Ok(())
}

fn eat_and_equip_at_the_bank() -> Outcome {
    let mut s = Sim::new();
    let (booth, bpos) = s.obj(ObjectKind::BankBooth)?;
    s.tp_next_to(bpos)?;
    s.act(Command::InteractObject(booth));
    s.tick(2);
    check!(s.g.ui.bank_open, "bank didn't open");
    s.g.player_hp = 3;
    s.give(ItemId::Shrimps, 1);
    s.give(ItemId::BronzeSword, 1);
    let slot = s.slot(ItemId::Shrimps)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.g.player_hp > 3, "couldn't eat with the bank open");
    let slot = s.slot(ItemId::BronzeSword)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.g.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id) == Some(ItemId::BronzeSword),
        "couldn't wield with the bank open"
    );
    s.tick(1);
    check!(s.g.ui.bank_open, "using an item closed the bank");
    Ok(())
}

fn talk_from_beside() -> Outcome {
    let mut s = Sim::new();
    // From two tiles off, the player walks up beside the NPC before talking.
    let (id, pos) = s.npc(NpcKind::Ada)?;
    let start = TilePos::new(pos.x + 2, pos.y + 2);
    check!(s.g.world.is_tile_walkable(start), "test tile blocked");
    s.tp(start);
    s.act(Command::TalkNpc(id));
    s.tick(1);
    check!(
        s.g.pending_interaction.is_some() || s.g.player_pos != start,
        "talked from two tiles away"
    );
    check!(
        s.until(20, |g| g.pending_interaction.is_none()),
        "never reached the NPC"
    );
    // NPCs move after the player in a tick, so the NPC may have stepped on since.
    let npc = s.g.npcs.iter().find(|n| n.id == id).ok_or("NPC gone")?;
    let (prev, npos) = (npc.prev_pos, npc.pos);
    check!(
        s.g.player_pos.is_cardinal_to(prev) || s.g.player_pos.is_cardinal_to(npos),
        "talked from {:?}, not beside {:?}",
        s.g.player_pos,
        prev
    );
    // A banker is talked to across the counter.
    let (banker, bpos) = s.npc(NpcKind::Banker)?;
    let booth =
        s.g.world
            .objects
            .iter()
            .find(|o| o.kind == ObjectKind::BankBooth && o.pos.is_cardinal_to(bpos))
            .map(|o| o.pos)
            .ok_or("no booth beside a banker")?;
    let front = TilePos::new(2 * booth.x - bpos.x, 2 * booth.y - bpos.y);
    check!(
        s.g.world.is_tile_walkable(front),
        "no tile in front of the booth"
    );
    s.tp(front);
    s.act(Command::TalkNpc(banker));
    s.tick(1);
    check!(s.g.ui.bank_open, "banker not reachable over the counter");
    Ok(())
}

fn follow_a_bot() -> Outcome {
    let mut s = Sim::new();
    let (id, bpos) =
        s.g.bots
            .iter()
            .find(|b| matches!(b.role, crate::bots::BotRole::FenwickWoodcutter))
            .map(|b| (b.id, b.pos))
            .ok_or("no woodcutter bot")?;
    s.tp_next_to(bpos)?;
    s.act(Command::FollowBot(id));
    let mut far = 0;
    let mut moved = false;
    for _ in 0..120 {
        s.tick(1);
        let b = s.g.bots.iter().find(|b| b.id == id).ok_or("bot gone")?;
        moved |= b.pos != bpos;
        if s.g.player_pos.chebyshev_distance(b.pos) > 3 {
            far += 1;
        }
    }
    check!(moved, "the bot never moved, so following wasn't tested");
    check!(far < 10, "fell behind the bot for {far} ticks");
    check!(
        matches!(
            s.g.pending_interaction,
            Some(PendingInteraction::FollowBot(_))
        ),
        "stopped following on its own"
    );
    s.act(Command::WalkHere(s.g.player_pos));
    check!(
        s.g.pending_interaction.is_none(),
        "a click didn't stop following"
    );
    Ok(())
}

fn millbrook_has_a_bank() -> Outcome {
    let s = Sim::new();
    let spawn = s.g.world.anchor("Millbrook respawn");
    let bank = s.g.world.anchor("Millbrook bank");
    check!(
        s.g.world.object_at(bank).map(|o| o.kind) == Some(ObjectKind::BankBooth),
        "the Millbrook bank anchor {bank:?} isn't a bank booth"
    );
    let booth = bank.chebyshev_distance(spawn);
    check!(
        booth <= 40,
        "Millbrook bank is {booth} tiles from the spawn"
    );
    let names: Vec<&str> = s.g.shops.iter().map(|sh| sh.name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    sorted.dedup();
    check!(
        sorted.len() == names.len(),
        "two shops share a name: {names:?}"
    );
    Ok(())
}

fn net_fishing_anchovies() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::SmallFishingNet, 1);
    s.set_level(Skill::Fishing, 40);
    let (id, pos) = s.obj(ObjectKind::FishingSpotNet)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    check!(
        s.until(400, |g| g.inventory.count(ItemId::RawAnchovies) > 0
            && g.inventory.count(ItemId::RawShrimps) > 0),
        "a level-40 net never caught both anchovies and shrimps"
    );
    // Below 15, never anchovies.
    let mut s = Sim::new();
    s.give(ItemId::SmallFishingNet, 1);
    let (id, pos) = s.obj(ObjectKind::FishingSpotNet)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    s.tick(200);
    check!(s.count(ItemId::RawShrimps) > 0, "caught nothing at level 1");
    check!(
        s.count(ItemId::RawAnchovies) == 0,
        "anchovies below level 15"
    );
    // They cook like shrimps.
    let shrimps = s.count(ItemId::RawShrimps);
    s.g.inventory.remove_amount(ItemId::RawShrimps, shrimps);
    s.give(ItemId::RawAnchovies, 1);
    s.set_level(Skill::Cooking, 40);
    let (fire, fpos) = s.obj(ObjectKind::CookingRange)?;
    s.tp_next_to(fpos)?;
    s.act(Command::InteractObject(fire));
    s.tick(3);
    check!(s.count(ItemId::Anchovies) == 1, "anchovies didn't cook");
    Ok(())
}

fn aggression_from_spawn_and_walk_home() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, pos) = s.npc(NpcKind::LesserDemon)?;
    // The demon has wandered 6 tiles from home; a player beside it but 9 tiles from home is
    // outside its aggression range and is left alone.
    let _ = pos;
    let spawn =
        s.g.npcs
            .iter()
            .find(|n| n.id == id)
            .map(|n| n.spawn_pos)
            .unwrap();
    let walk = |t: TilePos| s.g.world.is_tile_walkable(t);
    let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .find(|&(dx, dy)| (0..=14).all(|d| walk(TilePos::new(spawn.x + dx * d, spawn.y + dy * d))))
        .ok_or("no open ground around the demon's spawn")?;
    let line = |d: i32| TilePos::new(spawn.x + dx * d, spawn.y + dy * d);
    // Just this demon: the rest of its pack would get in the way.
    s.g.npcs
        .retain(|n| n.id == id || n.pos.chebyshev_distance(spawn) > 30);
    stage_npc(&mut s, id, line(6), line(9));
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.spawn_pos = spawn;
    }
    s.tick(5);
    let demon = s.g.npcs.iter().find(|n| n.id == id).unwrap();
    check!(
        !demon.target_player,
        "attacked from outside its aggression range"
    );
    // Chased out past the leash, it gives up and walks home.
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
        n.pos = line(12);
        n.prev_pos = line(12);
        n.target_player = true;
    }
    s.tp(line(14));
    s.tick(1);
    let demon = s.g.npcs.iter().find(|n| n.id == id).unwrap();
    check!(!demon.target_player, "kept chasing past the leash");
    check!(
        s.until(30, |g| g
            .npcs
            .iter()
            .find(|n| n.id == id)
            .is_some_and(|n| n.pos.chebyshev_distance(spawn) <= 2)),
        "didn't walk back home"
    );
    Ok(())
}

fn hp_orb_cures_poison() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Antipoison, 1);
    // Not poisoned: the click does nothing and the potion stays.
    s.act(Command::CurePoison);
    check!(
        s.count(ItemId::Antipoison) == 1,
        "orb click drank a cure while healthy"
    );
    s.g.spec.poison.inflict(3);
    s.act(Command::CurePoison);
    check!(
        !s.g.spec.poison.is_active(),
        "orb click didn't cure the poison"
    );
    check!(s.count(ItemId::Antipoison) == 0, "the cure wasn't used up");
    s.g.spec.poison.inflict(3);
    s.act(Command::CurePoison);
    check!(s.g.spec.poison.is_active(), "cured with nothing to drink");
    check!(s.log_has("nothing to cure"), "no message without a cure");
    Ok(())
}

fn special_attack_has_its_own_move() -> Outcome {
    use crate::assets::anim::{Act, Spec};
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::VoidlashWhip, 1);
    s.act(Command::ToggleSpecialAttack);
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(Command::AttackNpc(id));
    let fired = s.until(4, |g| g.action.act == Act::Special(Spec::Lash));
    check!(fired, "the whip special didn't play its own move");
    // A plain weapon has no special: arming it does nothing.
    s.tick(10);
    s.equip(EquipSlot::Weapon, ItemId::BronzeSword, 1);
    s.act(Command::ToggleSpecialAttack);
    check!(
        !s.g.spec.spec_armed,
        "armed a special on a weapon without one"
    );
    Ok(())
}

fn max_hits_get_a_trimmed_splat() -> Outcome {
    use crate::types::SplatKind;
    let mut s = Sim::new();
    s.tank();
    s.set_level(Skill::Strength, 99);
    check!(
        s.g.settings.max_hit_trim,
        "the max-hit trim should be on by default"
    );
    let max = crate::combat::melee_max_hit(
        &s.g.skills,
        &s.g.equipment.total_bonuses(),
        s.g.effective_style(),
        &s.g.active_prayers,
    );
    check!(max >= 10, "max hit {max} is under the trim threshold");
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(Command::AttackNpc(id));
    let mut seen = Vec::new();
    for _ in 0..600 {
        if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == id) {
            n.current_hp = 200;
            seen.extend(n.hitsplats.iter().map(|h| (h.damage, h.kind)));
            n.hitsplats.clear();
        }
        if s.g.pending_interaction.is_none() {
            s.act(Command::AttackNpc(id));
        }
        s.tick(1);
        if seen.iter().any(|&(_, k)| k == SplatKind::MaxHit) {
            break;
        }
    }
    check!(
        seen.iter()
            .any(|&(d, k)| k == SplatKind::MaxHit && d == max),
        "no trimmed splat for a max hit of {max}: {seen:?}"
    );
    check!(
        seen.iter()
            .all(|&(d, k)| (k == SplatKind::MaxHit) == (d == max)),
        "a trimmed splat on a non-max hit, or a plain one on a max: {seen:?}"
    );
    s.act(Command::ToggleMaxHitTrim);
    check!(
        !s.g.settings.max_hit_trim,
        "the toggle didn't turn the trim off"
    );
    Ok(())
}

/// Stands at station `from` and takes the trip to station `to`.
fn trip(s: &mut Sim, from: usize, to: usize) {
    let st = s.g.world.stations[from].clone();
    s.tp(st.arrive);
    s.g.use_station(st.object_id);
    s.g.ui.context_menu = None;
    s.act(Command::Travel(to));
}

fn transport_fares() -> Outcome {
    let mut s = Sim::new();
    let net = |s: &Sim, n: &str| -> Vec<usize> {
        (0..s.g.world.stations.len())
            .filter(|&i| s.g.world.stations[i].network == n)
            .collect()
    };
    // Charter ships charge by distance, in OSRS's 200-5,200 range.
    let ch = net(&s, "Charter ships");
    check!(ch.len() >= 2, "no charter ships");
    let (a, b) = (ch[0], ch[ch.len() - 1]);
    let coins = s.count(ItemId::Coins);
    s.give(ItemId::Coins, 6000);
    trip(&mut s, a, b);
    let paid = coins + 6000 - s.count(ItemId::Coins);
    check!(
        (200..=5200).contains(&paid) && paid % 100 == 0,
        "charter fare {paid} out of range"
    );
    check!(
        s.g.player_pos == s.g.world.stations[b].arrive,
        "didn't arrive by charter"
    );
    // Gliders won't fly anyone before Star-Crossed Letters, then they're free.
    // Their network keeps an original name (no OSRS "gnome gliders" in game text).
    let gl = net(&s, "Treetop gliders");
    check!(
        (s.g.world.stations.iter())
            .all(|st| !st.network.contains("Gnome") && !st.name.contains("Gnome")),
        "a network or stop still has an OSRS name"
    );
    trip(&mut s, gl[0], gl[1]);
    check!(
        s.g.player_pos == s.g.world.stations[gl[0]].arrive
            && s.log_has("complete Star-Crossed Letters before the treetop gliders"),
        "a glider flew before its quest was done"
    );
    s.g.quests.star_crossed_letters = QuestStatus::Completed;
    let coins = s.count(ItemId::Coins);
    trip(&mut s, gl[0], gl[1]);
    check!(s.count(ItemId::Coins) == coins, "the glider charged");
    check!(
        s.g.player_pos == s.g.world.stations[gl[1]].arrive,
        "glider didn't fly"
    );
    // Balloons burn a log and need the Firemaking level.
    let bl = net(&s, "Balloons");
    let druid = *bl
        .iter()
        .find(|&&i| s.g.world.stations[i].name == "Druidmere")
        .ok_or("no Druidmere balloon")?;
    let from = *bl.iter().find(|&&i| i != druid).unwrap();
    s.set_level(Skill::Firemaking, 1);
    s.give(ItemId::Logs, 2);
    trip(&mut s, from, druid);
    check!(
        s.log_has("Firemaking level of 20"),
        "flew without the Firemaking level"
    );
    s.set_level(Skill::Firemaking, 20);
    trip(&mut s, from, druid);
    check!(
        s.count(ItemId::Logs) == 1,
        "the balloon didn't burn one log"
    );
    check!(
        s.g.player_pos == s.g.world.stations[druid].arrive,
        "balloon didn't fly"
    );
    // Canoes: an axe and the Woodcutting level for how far the canoe goes.
    let cn = net(&s, "Canoes");
    check!(cn.len() >= 4, "too few canoe landings");
    s.g.inventory.remove_amount(ItemId::BronzeAxe, 1);
    s.g.equipment.worn.remove(&EquipSlot::Weapon);
    s.set_level(Skill::Woodcutting, 12);
    trip(&mut s, cn[0], cn[1]);
    check!(s.log_has("need an axe"), "shaped a canoe with no axe");
    s.give(ItemId::BronzeAxe, 1);
    trip(&mut s, cn[0], cn[3]);
    check!(
        s.log_has("Woodcutting level of 42"),
        "a level-12 canoe went three stops"
    );
    let before = s.xp(Skill::Woodcutting);
    trip(&mut s, cn[0], cn[1]);
    check!(
        s.g.player_pos == s.g.world.stations[cn[1]].arrive,
        "canoe didn't go"
    );
    check!(
        s.xp(Skill::Woodcutting) == before + 30,
        "no XP for the hollow log"
    );
    // Last-destination goes straight back to the last stop taken on the network.
    s.tp(s.g.world.stations[cn[2]].arrive);
    let obj = s.g.world.stations[cn[2]].object_id;
    s.act(Command::TravelLast(obj));
    s.tick(3);
    check!(
        s.g.player_pos == s.g.world.stations[cn[1]].arrive,
        "Last-destination didn't go to the last stop"
    );
    Ok(())
}

fn quest_start_is_announced() -> Outcome {
    let mut s = Sim::new();
    s.tick(1);
    s.g.quests.harvest_feast = QuestStatus::InProgress;
    s.tick(1);
    check!(
        s.log_has("You've started a new quest: The Harvest Feast."),
        "no chat line naming the started quest"
    );
    check!(
        !s.log_has("recommends a combat level"),
        "a warning on a quest with no fight"
    );
    s.g.quests.wyrmbane = QuestStatus::InProgress;
    s.tick(1);
    check!(
        s.log_has("recommends a combat level of 60"),
        "no warning for a level-3 player starting Wyrmbane"
    );
    Ok(())
}

fn boss_kill_counts_and_valuable_drops() -> Outcome {
    let mut s = Sim::new();
    let at = s.g.player_pos;
    s.g.handle_npc_death(NpcKind::Vyrnax, at);
    s.g.handle_npc_death(NpcKind::Vyrnax, at);
    check!(
        s.log_has("Your Vyrnax kill count is now 2."),
        "no boss kill count line"
    );
    check!(
        s.g.pvm.boss_kc.get("Vyrnax") == Some(&2),
        "kill count not kept: {:?}",
        s.g.pvm.boss_kc
    );
    s.g.handle_npc_death(NpcKind::Cow, at);
    check!(!s.log_has("Cow kill count"), "a cow counted as a boss");
    // A boss drop worth 1,000 gp or more is called out.
    for _ in 0..200 {
        if s.log_has("Valuable drop:") {
            break;
        }
        s.g.handle_npc_death(NpcKind::Vyrnax, at);
    }
    check!(
        s.log_has("Valuable drop:"),
        "no valuable-drop line in 200 boss kills"
    );
    Ok(())
}

fn chat_filter_timestamps_and_commands() -> Outcome {
    let mut s = Sim::new();
    s.g.log_spam("You catch some shrimps.");
    s.g.log_game("Welcome to Driftmoor.");
    s.tick(1);
    let spam =
        s.g.chat_log
            .iter()
            .rev()
            .find(|m| m.text.contains("shrimps"));
    check!(
        spam.is_some_and(|m| m.spam),
        "a catch line is not marked as spam"
    );
    check!(
        s.g.chat_log.iter().all(|m| m.tick.is_some()),
        "chat lines have no timestamp after a tick"
    );
    let filter = s.g.settings.game_filter;
    check!(
        !filter.shows(true) && filter.shows(false),
        "the default Game filter does not hide only spam"
    );
    s.act(Command::CycleGameFilter);
    check!(
        s.g.settings.game_filter != filter,
        "cycling the Game filter did nothing"
    );
    s.act(Command::ToggleChatTimestamps);
    check!(s.g.settings.chat_timestamps, "timestamps did not turn on");

    let lvl = s.g.chat_command("!lvl wc");
    check!(
        lvl.as_deref()
            .is_some_and(|a| a.starts_with("Level Woodcutting: 1")),
        "!lvl wc gave {lvl:?}"
    );
    let total = s.g.chat_command("!total");
    check!(
        total
            .as_deref()
            .is_some_and(|a| a.starts_with("Total level:")),
        "!total gave {total:?}"
    );
    check!(
        s.g.chat_command("!qp")
            .is_some_and(|a| a.starts_with("Quest points:")),
        "!qp gave no answer"
    );
    s.g.handle_npc_death(NpcKind::Vyrnax, s.g.player_pos);
    let kc = s.g.chat_command("!kc vyr");
    check!(
        kc.as_deref() == Some("Vyrnax kill count: 1"),
        "!kc gave {kc:?}"
    );
    let price = s.g.chat_command("!price logs");
    check!(
        price
            .as_deref()
            .is_some_and(|a| a.starts_with("Logs:") && a.contains("gp")),
        "!price logs gave {price:?}"
    );
    check!(
        s.g.chat_command("hello").is_none(),
        "a normal line got an answer"
    );
    Ok(())
}

fn opponent_box_and_slayer_task() -> Outcome {
    let mut s = Sim::new();
    let (id, pos) = s.npc(NpcKind::Goblin)?;
    s.tp_next_to(pos)?;
    // A fresh level-3 player can't one-hit it, so the box is up mid-fight.
    s.act(Command::AttackNpc(id));
    check!(
        s.until(20, |g| g.opponent().is_some()),
        "no opponent box after attacking a goblin"
    );
    let foe = s.g.opponent().unwrap();
    check!(
        foe.name == "Goblin" && foe.max_hp > 0 && !foe.boss,
        "opponent box shows {foe:?}"
    );
    // Walk off: the box goes about 10 seconds after the last swing.
    let id_now = id;
    s.g.npcs.retain(|n| n.id != id_now);
    s.tick(1);
    check!(
        s.g.opponent().is_none(),
        "box stays for a goblin that's gone"
    );

    check!(s.g.slayer_line().is_none(), "a Slayer line with no task");
    let msg = s.g.pvm.assign_slayer_task(&s.g.skills);
    let line = s.g.slayer_line();
    check!(
        line.as_deref()
            .is_some_and(|l| l.starts_with("Slayer: ") && l.contains(" left")),
        "after \"{msg}\" the task line is {line:?}"
    );
    Ok(())
}

fn quick_prayers_from_the_orb() -> Outcome {
    let mut s = Sim::new();
    s.set_level(Skill::Prayer, 45);
    s.g.prayer_points = 45.0;
    s.act(Command::ToggleQuickPrayers);
    check!(
        s.g.active_prayers.is_empty() && s.log_has("haven't selected any quick-prayers"),
        "the orb did something with no quick-prayers chosen"
    );
    s.act(Command::SetupQuickPrayers);
    check!(s.g.ui.quick_prayer_setup, "Setup did not open the chooser");
    s.act(Command::PickQuickPrayer(Prayer::HardyHide));
    s.act(Command::PickQuickPrayer(Prayer::StoneHide));
    s.act(Command::PickQuickPrayer(Prayer::WardMelee));
    check!(
        s.g.settings.quick_prayers.len() == 2
            && s.g.settings.quick_prayers.contains(&Prayer::StoneHide),
        "two defence prayers both chosen: {:?}",
        s.g.settings.quick_prayers
    );
    s.act(Command::ToggleQuickPrayers);
    check!(
        s.g.active_prayers.contains(&Prayer::StoneHide)
            && s.g.active_prayers.contains(&Prayer::WardMelee),
        "the orb turned on {:?}",
        s.g.active_prayers
    );
    s.act(Command::ToggleQuickPrayers);
    check!(
        s.g.active_prayers.is_empty(),
        "a second click left prayers on"
    );
    Ok(())
}

fn poison_and_boost_timers() -> Outcome {
    let mut s = Sim::new();
    check!(s.g.timers().is_empty(), "timers with nothing going on");
    s.g.spec.poison.inflict(4);
    s.give(ItemId::AttackPotion, 1);
    let slot = s.slot(ItemId::AttackPotion)?;
    s.act(Command::UseInventorySlot(slot));
    s.tick(5);
    let timers = s.g.timers();
    let poison = timers.iter().find(|t| t.poison);
    check!(
        poison.is_some_and(|t| t.value == "4" && t.secs == 15),
        "poison timer after 5 ticks: {poison:?}"
    );
    let boost = timers.iter().find(|t| t.name == "Attack");
    check!(
        boost.is_some_and(|t| t.value.starts_with('+')),
        "no Attack boost timer: {timers:?}"
    );
    s.give(ItemId::Antipoison, 1);
    s.act(Command::CurePoison);
    s.tick(1);
    check!(
        !s.g.timers().iter().any(|t| t.poison),
        "the poison timer stays after a cure"
    );
    Ok(())
}

fn loot_and_xp_trackers() -> Outcome {
    let mut s = Sim::new();
    let at = s.g.player_pos;
    s.g.handle_npc_death(NpcKind::Goblin, at);
    s.g.handle_npc_death(NpcKind::Goblin, at);
    s.g.handle_npc_death(NpcKind::Cow, at);
    let goblin = s.g.pvm.loot.get("Goblin").map(|g| g.kills);
    check!(goblin == Some(2), "goblin kills tracked as {goblin:?}");
    check!(
        s.g.pvm.loot.sources[0].name == "Cow",
        "the latest kill is not listed first"
    );
    let kc = s.g.chat_command("!kc gob");
    check!(
        kc.as_deref() == Some("Goblin kill count: 2"),
        "!kc gob gave {kc:?}"
    );
    s.act(Command::ResetLootTracker);
    check!(s.g.pvm.loot.sources.is_empty(), "Reset left loot behind");

    s.tick(1);
    s.g.skills.add_xp(Skill::Fishing, 10);
    s.tick(1);
    s.g.skills.add_xp(Skill::Fishing, 10);
    s.tick(100);
    let fishing = s.g.xp_tracker.skills.get(&Skill::Fishing).copied();
    check!(
        fishing.is_some_and(|t| t.gained() == 20 && t.last_gain == 10),
        "fishing tracked as {fishing:?}"
    );
    let rate = fishing.unwrap().xp_per_hour(s.g.tick_count);
    check!(
        rate > 1000 && rate < 1300,
        "20 XP in about a minute is {rate}/hr"
    );
    s.act(Command::ResetXpTracker);
    check!(s.g.xp_tracker.skills.is_empty(), "Reset left XP behind");
    s.act(Command::ToggleXpDrops);
    check!(!s.g.settings.xp_drops, "XP drops did not turn off");
    Ok(())
}

fn deposit_worn_and_collect_all() -> Outcome {
    let mut s = Sim::new();
    s.equip(EquipSlot::Weapon, ItemId::BronzeSword, 1);
    s.equip(EquipSlot::Body, ItemId::LeatherBody, 1);
    s.act(Command::DepositWorn);
    check!(
        s.g.equipment.worn.is_empty()
            && s.g.bank.iter().any(|b| b.id == ItemId::BronzeSword)
            && s.g.bank.iter().any(|b| b.id == ItemId::LeatherBody),
        "worn items did not go to the bank (bank: {:?})",
        s.g.bank
    );

    // Two offers with something ready: Collect all to the bank takes both.
    s.g.market.offers = vec![
        crate::economy::MarketOffer {
            slot: 0,
            item: ItemId::Shrimps,
            is_buy: true,
            price_each: 5,
            quantity_total: 10,
            quantity_filled: 10,
            coins_or_items_ready: 10,
            coins_back: 0,
        },
        crate::economy::MarketOffer {
            slot: 1,
            item: ItemId::Logs,
            is_buy: false,
            price_each: 4,
            quantity_total: 5,
            quantity_filled: 2,
            coins_or_items_ready: 8,
            coins_back: 0,
        },
    ];
    let coins =
        s.g.bank
            .iter()
            .find(|b| b.id == ItemId::Coins)
            .map_or(0, |b| b.amount);
    s.act(Command::MarketCollectAll(true));
    let banked = |g: &GameState, id| g.bank.iter().find(|b| b.id == id).map_or(0, |b| b.amount);
    check!(
        banked(&s.g, ItemId::Shrimps) == 10 && banked(&s.g, ItemId::Coins) == coins + 8,
        "collect to bank gave {:?}",
        s.g.bank
    );
    check!(
        s.g.market.offers.len() == 1 && s.g.market.offers[0].coins_or_items_ready == 0,
        "the finished offer stayed or the open one lost its slot: {:?}",
        s.g.market.offers
    );
    // Collect all to the inventory.
    s.g.market.offers[0].coins_or_items_ready = 4;
    let before = s.count(ItemId::Coins);
    s.act(Command::MarketCollectAll(false));
    check!(
        s.count(ItemId::Coins) == before + 4,
        "collect all to the inventory"
    );
    Ok(())
}

fn level_ups_name_unlocks() -> Outcome {
    let mut s = Sim::new();
    let xp = SkillSet::xp_for_level(15) - s.g.skills.get_xp(Skill::Woodcutting);
    s.g.skills.add_xp(Skill::Woodcutting, xp);
    s.tick(1);
    check!(s.log_has("Woodcutting level is now 15"), "no level-up line");
    check!(s.log_has("Oak trees"), "the level-up didn't name Oak trees");
    check!(
        s.g.ui.level_up_popup == Some((Skill::Woodcutting, 15)),
        "no level-up box over the chat"
    );
    s.g.ui.skill_guide = Some(Skill::Woodcutting);
    s.g.close_windows();
    check!(
        s.g.ui.skill_guide.is_none(),
        "closing windows left the guide open"
    );
    Ok(())
}

fn drag_swaps_inventory_slots() -> Outcome {
    let mut s = Sim::new();
    s.g.inventory.slots[0] = Some(ItemStack {
        id: ItemId::Logs,
        amount: 1,
        noted: false,
    });
    s.g.inventory.slots[5] = Some(ItemStack {
        id: ItemId::Shrimps,
        amount: 1,
        noted: false,
    });
    s.act(Command::SwapInventorySlots(0, 5));
    check!(
        s.g.inventory.slots[0].map(|x| x.id) == Some(ItemId::Shrimps)
            && s.g.inventory.slots[5].map(|x| x.id) == Some(ItemId::Logs),
        "the two slots didn't swap"
    );
    s.g.inventory.slots[7] = None;
    s.act(Command::SwapInventorySlots(5, 7));
    check!(
        s.g.inventory.slots[5].is_none()
            && s.g.inventory.slots[7].map(|x| x.id) == Some(ItemId::Logs),
        "dragging onto an empty slot didn't move the item"
    );
    Ok(())
}

fn fires_burn_out_to_ashes() -> Outcome {
    let mut s = Sim::new();
    let at = TilePos {
        x: s.g.player_pos.x + 2,
        y: s.g.player_pos.y,
    };
    check!(s.g.world.light_fire(at), "couldn't light a fire");
    let left = s.g.world.fire_left(at).unwrap_or(0);
    check!(
        (100..=198).contains(&left),
        "fire lasts {left} ticks, not 1-2 minutes"
    );
    s.tick(left + 2);
    check!(
        s.g.world.fire_left(at).is_none(),
        "the fire never burned out"
    );
    check!(
        s.g.world
            .ground_items
            .iter()
            .any(|g| g.pos == at && g.stack.id == ItemId::WoodAsh),
        "no ashes where the fire burned"
    );
    Ok(())
}

fn dungeons_hide_the_surface() -> Outcome {
    let s = Sim::new();
    let below = TilePos { x: 441, y: 1072 };
    let above = TilePos { x: 441, y: 1035 };
    check!(
        !crate::worldgen::same_area(below, above),
        "a dungeon and the surface just above it count as one area"
    );
    let name = s.g.world.current_region(below);
    let surface_name =
        s.g.world
            .region_names
            .iter()
            .any(|r| r.name == name && r.pos.y < crate::worldgen::DUNGEON_Y);
    check!(
        !surface_name,
        "the dungeon is named after the surface place {name}"
    );
    check!(
        s.g.world.current_region(above) != "Underground",
        "the surface took the dungeon fallback name"
    );
    Ok(())
}

fn view_distance_setting() -> Outcome {
    let mut s = Sim::new();
    check!(
        s.g.settings.view_distance == 26,
        "the default view distance isn't 26 tiles"
    );
    s.act(Command::ViewDistance(2));
    check!(
        s.g.settings.view_distance == 30,
        "+ twice didn't draw 4 tiles further"
    );
    for _ in 0..40 {
        s.act(Command::ViewDistance(-1));
    }
    check!(
        s.g.settings.view_distance == 20,
        "the view distance went below 20"
    );
    Ok(())
}

fn alerts_chime_once() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.settings.alerts.idle = true;
    s.g.settings.alerts.low_hp = true;
    let (id, pos) = s.obj(ObjectKind::Tree)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    check!(
        s.until(120, |g| g.inventory.count(ItemId::Logs) > 0),
        "no logs"
    );
    s.tick(5);
    let idle = |s: &Sim| {
        (s.g.chat_log.iter())
            .filter(|m| m.text.contains("now idle"))
            .count()
    };
    check!(
        idle(&s) == 1,
        "{} idle alerts when the tree fell, not 1",
        idle(&s)
    );
    check!(
        s.g.events.contains(&driftmoor_core::event::Event::Alert),
        "the idle alert didn't flash the view"
    );
    // The inventory filling up alerts by default.
    let free = s.g.inventory.free_slots() as u32;
    s.give(ItemId::Bones, free);
    s.tick(1);
    check!(
        s.log_has("Your inventory is full"),
        "no full-inventory alert"
    );
    s.g.player_hp = 1;
    s.tick(1);
    check!(s.log_has("running low"), "no low-Hitpoints alert");
    Ok(())
}

fn clue_target_is_marked() -> Outcome {
    let mut s = Sim::new();
    check!(
        s.g.clue_target().is_none(),
        "a dig spot is marked without a clue"
    );
    s.give(ItemId::ClueScroll, 1);
    let want = crate::clues::CLUE_STEPS[0].target();
    check!(
        s.g.clue_target() == Some(want),
        "the marker isn't on the clue's dig spot"
    );
    check!(
        !s.g.clues.current_hint().chars().any(|c| c.is_ascii_digit()),
        "the clue hint gives coordinates"
    );
    Ok(())
}

fn toll_gate_charges_ten_coins() -> Outcome {
    let mut s = Sim::new();
    let gates: Vec<_> = (s.g.world.objects.iter())
        .filter(|o| o.kind == ObjectKind::TollGate)
        .map(|o| (o.id, o.pos))
        .collect();
    check!(gates.len() == 3, "{} toll gate tiles, not 3", gates.len());
    let (id, gate) = gates[1];
    for g in &gates {
        check!(
            !s.g.world.is_tile_walkable(g.1),
            "a toll gate tile can be walked through"
        );
    }
    // The border fence (on the tile edges) runs right up to the gate.
    for y in [gates[0].1.y - 1, gates[2].1.y + 1] {
        let (w, at, e) = (
            TilePos::new(gate.x - 1, y),
            TilePos::new(gate.x, y),
            TilePos::new(gate.x + 1, y),
        );
        let world = &s.g.world;
        check!(
            world.wall_between(w, at) || world.wall_between(at, e),
            "the fence doesn't meet the gate at y {y}"
        );
    }
    let west = TilePos::new(gate.x - 1, gate.y);
    s.tp(west);
    let coins = s.count(ItemId::Coins);
    s.g.inventory.remove_amount(ItemId::Coins, coins);
    s.act(Command::InteractObject(id));
    s.tick(3);
    check!(
        s.log_has("You need 10 coins"),
        "went through without paying"
    );
    check!(s.g.player_pos == west, "moved without paying");
    s.give(ItemId::Coins, 25);
    s.act(Command::InteractObject(id));
    check!(
        s.until(5, |g| g.player_pos == TilePos::new(gate.x + 1, gate.y)),
        "didn't pass to the far side, at {:?}",
        s.g.player_pos
    );
    check!(s.count(ItemId::Coins) == 15, "the toll wasn't 10 coins");
    Ok(())
}

fn steward_sets_respawn() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let stewards = (s.g.npcs.iter())
        .filter(|n| matches!(n.kind, NpcKind::Steward(_)))
        .count();
    check!(stewards == 4, "{stewards} stewards in the world, not 4");
    let coins = s.count(ItemId::Coins);
    s.g.inventory.remove_amount(ItemId::Coins, coins);
    talk_to(&mut s, NpcKind::Steward(1))?;
    check!(
        s.log_has("5,000 coins, once"),
        "changed the respawn without paying"
    );
    check!(
        s.g.pvm.respawn.town() == "Millbrook",
        "the respawn moved for free"
    );
    s.give(ItemId::Coins, 5_000);
    talk_to(&mut s, NpcKind::Steward(1))?;
    check!(
        s.g.pvm.respawn.town() == "Fenwick",
        "the steward didn't set it"
    );
    check!(s.count(ItemId::Coins) == 0, "the fee wasn't 5,000 coins");
    let point = driftmoor_core::respawn::RESPAWN_POINTS[1].at(&s.g.world);
    die(&mut s)?;
    check!(
        s.until(20, |g| g.dying_ticks == 0
            && g.player_pos.chebyshev_distance(point) <= 9),
        "woke at {:?}, not in Fenwick",
        s.g.player_pos
    );
    check!(s.log_has("You wake in Fenwick"), "no wake-up line");
    Ok(())
}

fn respawn_timer_counts_down() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    check!(
        s.g.settings.display.respawn_timers,
        "respawn timers are off by default"
    );
    let (id, pos) = s.obj(ObjectKind::CopperRock)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    let left = |s: &Sim| {
        (s.g.world.objects.iter())
            .find(|o| o.id == id)
            .map_or(0.0, |o| o.respawn_left())
    };
    check!(
        s.until(120, |g| g.inventory.count(ItemId::CopperOre) > 0),
        "no ore"
    );
    let full = left(&s);
    check!(
        full > 0.5,
        "the rock's timer starts at {full}, not near full"
    );
    s.tick(2);
    check!(left(&s) < full, "the timer didn't count down");
    s.act(Command::ToggleDisplay(
        driftmoor_core::settings::DisplayToggle::RespawnTimers,
    ));
    check!(
        !s.g.settings.display.respawn_timers,
        "the Display switch didn't turn it off"
    );
    Ok(())
}

fn status_bars_toggle() -> Outcome {
    let mut s = Sim::new();
    use driftmoor_core::settings::DisplayToggle;
    check!(
        !s.g.settings.display.status_bars,
        "status bars are on by default"
    );
    for t in DisplayToggle::ALL {
        let before = s.g.settings.display.get(t);
        s.act(Command::ToggleDisplay(t));
        check!(
            s.g.settings.display.get(t) != before,
            "{} didn't flip",
            t.label()
        );
    }
    check!(
        s.g.settings.display.status_bars,
        "the Display switch didn't turn status bars on"
    );
    Ok(())
}

fn dropped_loot_times_out_and_hides_when_cheap() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Bones, 1);
    let slot = (s.g.inventory.slots.iter())
        .position(|x| x.is_some_and(|st| st.id == ItemId::Bones))
        .ok_or("no bones in the pack")?;
    s.act(Command::DropInventorySlot(slot));
    let at = s.g.player_pos;
    let pile = |s: &Sim| {
        (s.g.world.ground_items.iter())
            .find(|g| g.stack.id == ItemId::Bones && g.pos == at)
            .cloned()
    };
    let g = pile(&s).ok_or("the bones weren't dropped")?;
    check!(
        g.despawn_left() > 0.9,
        "a fresh pile's timer is {}",
        g.despawn_left()
    );
    s.tick(100);
    let half = pile(&s).ok_or("the bones vanished early")?.despawn_left();
    check!(
        (0.4..0.6).contains(&half),
        "after a minute the timer is {half}, not half"
    );
    s.act(Command::LootThreshold(2));
    check!(
        s.g.settings.display.hide_loot_under == 50,
        "the threshold is {}",
        s.g.settings.display.hide_loot_under
    );
    check!(
        pile(&s).is_some_and(|g| g.hidden_under(50)),
        "1-coin bones aren't hidden under 50 gp"
    );
    s.tick(110);
    check!(pile(&s).is_none(), "the bones never vanished");
    Ok(())
}

fn two_level_ups_play_one_jingle_and_volume_steps() -> Outcome {
    use driftmoor_core::event::{Event, Sfx};
    let mut s = Sim::new();
    s.tick(1);
    s.g.events.clear();
    s.g.skills.add_xp(Skill::Mining, 200);
    s.g.skills.add_xp(Skill::Fishing, 200);
    s.tick(1);
    let jingles = (s.g.events.iter())
        .filter(|e| **e == Event::Sound(Sfx::LevelUp))
        .count();
    check!(jingles == 1, "{jingles} level-up jingles for two levels");
    let full = driftmoor_core::settings::VOLUME_STEPS;
    check!(
        s.g.settings.sfx_volume == full && s.g.settings.music_volume == full,
        "the volumes don't start full"
    );
    s.act(Command::Volume(false, -3));
    s.act(Command::Volume(true, -20));
    check!(
        s.g.settings.sfx_volume == full - 3,
        "effects volume is {}",
        s.g.settings.sfx_volume
    );
    check!(
        s.g.settings.music_volume == 0,
        "music volume went to {}",
        s.g.settings.music_volume
    );
    s.act(Command::Volume(false, 20));
    check!(
        s.g.settings.sfx_volume == full,
        "effects volume went past full"
    );
    Ok(())
}

fn camera_options_change_zoom_and_drag() -> Outcome {
    use crate::render::camera::{FAR_MAX_DIST, MAX_DIST, drag_rotate, zoom_target};
    let mut s = Sim::new();
    let far = zoom_target(20.0, -100.0, &s.g.settings.camera);
    check!(far == MAX_DIST, "the usual zoom reaches {far}");
    s.act(Command::ToggleFarZoom);
    let far = zoom_target(20.0, -100.0, &s.g.settings.camera);
    check!(far == FAR_MAX_DIST, "far zoom reaches {far}");
    s.g.cam_dist_target = far;
    s.act(Command::ToggleFarZoom);
    check!(
        s.g.cam_dist_target == MAX_DIST,
        "turning far zoom off left the camera at {}",
        s.g.cam_dist_target
    );
    let step = |s: &Sim| 20.0 - zoom_target(20.0, 1.0, &s.g.settings.camera);
    let usual = step(&s);
    s.act(Command::ZoomSpeed(1));
    check!(step(&s) > usual, "a faster zoom speed didn't zoom further");
    let (yaw, _) = drag_rotate(1.0, 0.7, 50.0, 0.0, &s.g.settings.camera);
    check!(yaw > 1.0, "dragging right turned the wrong way");
    s.act(Command::ToggleInvertDrag);
    let (yaw, _) = drag_rotate(1.0, 0.7, 50.0, 0.0, &s.g.settings.camera);
    check!(yaw < 1.0, "inverted drag still turns the same way");
    Ok(())
}

fn loot_lists_hide_and_highlight_piles() -> Outcome {
    let mut s = Sim::new();
    let at = s.g.player_pos;
    let bones = ItemStack {
        id: ItemId::Bones,
        amount: 1,
        noted: false,
    };
    s.g.world.spawn_ground_item(bones, at);
    let pile = |s: &Sim| {
        (s.g.world.ground_items.iter())
            .find(|g| g.stack.id == ItemId::Bones && g.pos == at)
            .cloned()
    };
    let g = pile(&s).ok_or("no bones pile")?;
    check!(
        s.g.settings.display.loot_labels,
        "loot labels are off by default"
    );
    check!(!s.g.settings.hides_pile(&g), "bones start hidden");
    s.act(Command::ToggleLootHidden(ItemId::Bones));
    check!(
        s.g.settings.hides_pile(&g),
        "the hide list didn't hide bones"
    );
    s.act(Command::ToggleLootHidden(ItemId::Bones));
    check!(
        !s.g.settings.hides_pile(&g),
        "Unhide didn't bring them back"
    );
    s.act(Command::LootThreshold(1));
    check!(s.g.settings.hides_pile(&g), "1-coin bones show under 10 gp");
    s.act(Command::ToggleLootHighlight(ItemId::Bones));
    check!(
        !s.g.settings.hides_pile(&g),
        "highlighted bones are still hidden by the threshold"
    );
    check!(
        driftmoor_core::world::value_tier(2_000) == 1
            && driftmoor_core::world::value_tier(150_000) == 3,
        "value tiers are off"
    );
    Ok(())
}

/// "Use" one item on another, or on an object (OSRS wiki: Choose Option).
fn use_item_on_items_and_objects() -> Outcome {
    let mut s = Sim::new();
    s.tp(s.g.world.anchor("Millbrook farm strip"));
    // Knife on logs at Fletching 1: the menu offers shafts (and a greyed bow).
    s.give(ItemId::Knife, 1);
    s.give(ItemId::Logs, 1);
    let shafts = s.count(ItemId::ArrowShaft);
    let (knife, logs) = (s.slot(ItemId::Knife)?, s.slot(ItemId::Logs)?);
    s.act(Command::SelectUse(Some(logs)));
    check!(
        s.g.ui.selected_use == Some((logs, ItemId::Logs)),
        "Use didn't pick the logs"
    );
    s.act(Command::UseItemOn(logs, knife));
    let menu =
        s.g.ui
            .make_menu
            .clone()
            .ok_or("logs on a knife opened no menu")?;
    s.act(Command::Make(menu[0].job, 1));
    check!(
        s.count(ItemId::ArrowShaft) == shafts + 15 && s.count(ItemId::Logs) == 0,
        "logs on a knife made {} shafts",
        s.count(ItemId::ArrowShaft) - shafts
    );
    check!(s.g.ui.selected_use.is_none(), "the pick stayed after use");
    // A pair that does nothing says so.
    s.give(ItemId::Logs, 1);
    let (logs, coins) = (s.slot(ItemId::Logs)?, s.slot(ItemId::Coins)?);
    s.act(Command::UseItemOn(logs, coins));
    check!(
        s.log_has("use those together") && s.count(ItemId::Logs) == 1,
        "logs on coins did something"
    );
    // Tinderbox on logs starts lighting them.
    let (tinder, logs) = (s.slot(ItemId::Tinderbox)?, s.slot(ItemId::Logs)?);
    s.act(Command::UseItemOn(tinder, logs));
    check!(
        s.g.firemaking.is_some_and(|(id, _)| id == ItemId::Logs),
        "a tinderbox on logs didn't start a fire"
    );
    // Raw beef on a range cooks the beef, even with shrimps first in the pack.
    let mut s = Sim::new();
    s.give(ItemId::RawShrimps, 1);
    s.give(ItemId::RawBeef, 1);
    let (range, pos) = s.obj(ObjectKind::CookingRange)?;
    s.tp_next_to(pos)?;
    let beef = s.slot(ItemId::RawBeef)?;
    s.act(Command::UseItemOnObject(beef, range));
    s.tick(2);
    check!(
        s.count(ItemId::RawBeef) == 0 && s.count(ItemId::RawShrimps) == 1,
        "beef on the range cooked the wrong food"
    );
    // Ore on a furnace smelts it; logs on a furnace do nothing.
    let mut s = Sim::new();
    s.give(ItemId::CopperOre, 1);
    s.give(ItemId::TinOre, 1);
    let (furnace, pos) = s.obj(ObjectKind::Furnace)?;
    s.tp_next_to(pos)?;
    let tin = s.slot(ItemId::TinOre)?;
    s.act(Command::UseItemOnObject(tin, furnace));
    s.tick(2);
    check!(
        s.count(ItemId::BronzeBar) == 1,
        "tin on a furnace made no bar"
    );
    s.give(ItemId::Logs, 1);
    let logs = s.slot(ItemId::Logs)?;
    s.act(Command::UseItemOnObject(logs, furnace));
    s.tick(2);
    check!(
        s.log_has("use that there") && s.count(ItemId::Logs) == 1,
        "logs on a furnace did something"
    );
    Ok(())
}

/// Market stalls are counters under striped awnings, facing the street. Ardenmoor's
/// square has a few mixed stalls instead of rows of one kind; browsing one says what's on
/// it and changes nothing (#224). https://oldschool.runescape.wiki/w/Market_stall
fn market_stalls_are_mixed_and_face_the_square() -> Outcome {
    use driftmoor_core::stalls::{self, Wares};
    let wares = |k: ObjectKind| match k {
        ObjectKind::SilkStall => Some(Wares::Silk),
        ObjectKind::MarketStall(w) => Some(w),
        _ => None,
    };
    let mut s = Sim::new();
    let all: Vec<(TilePos, Wares)> = (s.g.world.objects.iter())
        .filter_map(|o| Some((o.pos, wares(o.kind)?)))
        .collect();

    // Ardenmoor's square: four to six stalls, at least four kinds, all facing in.
    let (centre, square) = (TilePos::new(386, 552), |p: &TilePos| {
        (370..=402).contains(&p.x) && (542..=562).contains(&p.y)
    });
    let market: Vec<_> = all.iter().filter(|(p, _)| square(p)).collect();
    check!(
        (4..=6).contains(&market.len()),
        "{} stalls in Ardenmoor",
        market.len()
    );
    let kinds: std::collections::HashSet<_> = market.iter().map(|(_, w)| *w).collect();
    check!(
        kinds.len() >= 4,
        "only {} kinds of stall in Ardenmoor",
        kinds.len()
    );
    for (p, w) in &market {
        let (dx, dy) = stalls::front(&s.g.world, *p).offset();
        let inward = dx * (centre.x - p.x) + dy * (centre.y - p.y);
        check!(
            inward > 0,
            "the {w:?} stall at {p:?} turns its back on the square"
        );
    }

    // Everywhere: a stall's front is open ground, and no town lines up three of a kind.
    for (p, w) in &all {
        let (dx, dy) = stalls::front(&s.g.world, *p).offset();
        let before = TilePos::new(p.x + dx, p.y + dy);
        check!(
            s.g.world.get_terrain(before).is_walkable(),
            "the {w:?} stall at {p:?} faces a wall"
        );
        let near = (all.iter())
            .filter(|(q, v)| v == w && q.chebyshev_distance(*p) <= 12)
            .count();
        check!(near <= 2, "{near} {w:?} stalls within 12 tiles of {p:?}");
    }

    // Browsing: the stall's line in the chat, nothing taken.
    let (id, pos) = s.obj(ObjectKind::MarketStall(Wares::Fish))?;
    s.tp_next_to(pos)?;
    let before = format!("{:?}", s.g.inventory);
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.log_has(Wares::Fish.browse_line()),
        "browsing the fish stall said nothing"
    );
    check!(
        format!("{:?}", s.g.inventory) == before,
        "browsing changed the inventory"
    );
    check!(s.g.pending_interaction.is_none(), "browsing kept going");
    Ok(())
}

/// Signposts stand beside road junctions, one arm per road that reaches a named place;
/// Read lists them north first and changes nothing (#226).
/// https://oldschool.runescape.wiki/w/Signpost
fn signposts_stand_at_junctions_and_read_out_their_roads() -> Outcome {
    use driftmoor_core::signposts::is_road;
    let mut s = Sim::new();
    let world = &s.g.world;
    let signs = &world.signposts;
    check!(signs.len() >= 40, "only {} signposts", signs.len());
    for (i, sign) in signs.iter().enumerate() {
        let obj = world.object_at(sign.pos);
        check!(
            obj.map(|o| o.kind) == Some(ObjectKind::Signpost(i as u16)),
            "signpost {i} isn't on its tile {:?}",
            sign.pos
        );
        // On the verge, touching the road, close to the junction.
        let t = world.get_terrain(sign.pos);
        check!(
            t.is_walkable() && !is_road(t),
            "signpost on {t:?} at {:?}",
            sign.pos
        );
        let by_road = [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().any(|&(dx, dy)| {
            is_road(world.get_terrain(TilePos::new(sign.pos.x + dx, sign.pos.y + dy)))
        });
        check!(by_road, "signpost at {:?} isn't beside a road", sign.pos);
        check!(
            sign.pos.chebyshev_distance(sign.junction) <= 5,
            "signpost far from its junction"
        );
        // Two or more arms, each to a different place that isn't where the post stands.
        let names: Vec<&str> = sign.named_arms().map(|(_, a)| a.to).collect();
        check!(
            names.len() >= 2,
            "signpost at {:?} has {} arms",
            sign.pos,
            names.len()
        );
        let distinct: std::collections::HashSet<_> = names.iter().collect();
        check!(distinct.len() == names.len(), "repeated arms {names:?}");
        check!(
            !names.contains(&world.current_region(sign.junction)),
            "signpost at {:?} points to where it stands",
            sign.pos
        );
        for other in &signs[i + 1..] {
            check!(
                other.junction.chebyshev_distance(sign.junction) >= 24,
                "signposts at {:?} and {:?} crowd each other",
                sign.pos,
                other.pos
            );
        }
    }
    for town in ["Ardenmoor", "Seer's Rest", "Fenwick", "Sandport"] {
        check!(
            signs
                .iter()
                .any(|g| g.named_arms().any(|(_, a)| a.to == town)),
            "no signpost points to {town}"
        );
    }

    // Reading one: its arms in the chat, nothing else changes.
    let sign = signs.iter().find(|g| g.named_arms().count() >= 3).cloned();
    let sign = sign.ok_or("no three-armed signpost")?;
    let id = (s.g.world.object_at(sign.pos))
        .map(|o| o.id)
        .ok_or("no post")?;
    s.tp_next_to(sign.pos)?;
    let before = format!("{:?}", s.g.inventory);
    s.act(Command::InteractObject(id));
    s.tick(3);
    check!(
        s.log_has(&sign.reading()),
        "reading the signpost said nothing"
    );
    let first = sign.named_arms().next().map(|(_, a)| a.to).unwrap_or("");
    check!(
        sign.reading().contains(&format!(": {first}.")),
        "{}",
        sign.reading()
    );
    check!(
        format!("{:?}", s.g.inventory) == before,
        "reading changed the inventory"
    );
    check!(s.g.pending_interaction.is_none(), "reading kept going");
    Ok(())
}

/// Ships lie alongside the gangplanks that have water beside them, as ship routes leave
/// from a dock with a moored ship in OSRS (https://oldschool.runescape.wiki/w/Charter_ship).
/// Each hull floats, covers nothing you could click, and keeps clear of the other hulls.
fn ships_moor_at_the_gangplanks() -> Outcome {
    use crate::world::{Terrain, TransportKind};
    use driftmoor_core::moorings::berth;
    let s = Sim::new();
    let world = &s.g.world;
    let planks: Vec<_> = world
        .stations
        .iter()
        .filter(|st| {
            world.object_at(st.pos).map(|o| o.kind)
                == Some(ObjectKind::Transport(TransportKind::Gangplank))
        })
        .collect();
    check!(planks.len() >= 20, "only {} gangplanks", planks.len());
    let mut hulls: Vec<(TilePos, Vec<TilePos>)> = Vec::new();
    for st in &planks {
        let Some(b) = berth(world, st.pos) else {
            continue;
        };
        let tiles: Vec<TilePos> = b.hull_tiles(st.pos).collect();
        let wet = tiles
            .iter()
            .filter(|&&p| world.get_terrain(p) == Terrain::Water)
            .count();
        check!(
            wet * 7 >= tiles.len() * 6,
            "{} ship at {:?} is aground",
            st.name,
            st.pos
        );
        for &p in &tiles {
            check!(
                world.object_at(p).is_none(),
                "{} ship covers {:?} at {p:?}",
                st.name,
                world.object_at(p).map(|o| o.kind)
            );
        }
        // The ramp crosses only quay to reach the hull: nothing is in the way.
        let (dx, dy) = b.side.offset();
        for g in 1..=b.gap {
            let p = TilePos::new(st.pos.x + dx * g, st.pos.y + dy * g);
            check!(
                world.get_terrain(p) != Terrain::Water && world.object_at(p).is_none(),
                "{} ramp blocked at {p:?}",
                st.name
            );
        }
        for (other, theirs) in &hulls {
            check!(
                !tiles.iter().any(|p| theirs.contains(p)),
                "ships at {:?} and {other:?} overlap",
                st.pos
            );
        }
        hulls.push((st.pos, tiles));
    }
    check!(
        hulls.len() >= 15,
        "only {} of {} gangplanks have a ship",
        hulls.len(),
        planks.len()
    );
    for port in [
        "Hearthcoast",
        "Palmreach",
        "Brimharbour",
        "Corsair Isle",
        "Saltmouth ferry",
    ] {
        let st = planks.iter().find(|st| st.name == port);
        check!(
            st.is_some_and(|st| berth(world, st.pos).is_some()),
            "no ship at {port}"
        );
    }
    // Fishing spots roam the shore water, but never in under a moored hull.
    let mut world = world.clone();
    for _ in 0..2_000 {
        world.tick();
        for o in world
            .objects
            .iter()
            .filter(|o| o.kind == ObjectKind::FishingSpotNet)
        {
            check!(
                !driftmoor_core::moorings::under_hull(&world, o.pos),
                "fishing spot under a ship at {:?}",
                o.pos
            );
        }
    }
    Ok(())
}

/// Boss arenas are enclosed and themed: walls all round with only their gates open, every
/// bit of floor reachable from the boss, bosses and Ember Pits waves on the floor, nothing
/// else shut in with them, and the props searchable or plain scenery.
/// https://oldschool.runescape.wiki/w/TzHaar_Fight_Cave (a closed space, one way in)
/// Walking into an area unlocks its track once, with a chat line, and fades the music over
/// to it; a track picked from the list plays until Area mode is back; unlocks are saved.
/// https://oldschool.runescape.wiki/w/Music
fn music_tracks_unlock_as_you_explore() -> Outcome {
    use driftmoor_core::event::Event;
    use driftmoor_core::music::{CAVES, MOOR, TRACKS, track_at};
    let mut s = Sim::new();
    s.g.start_session("Alice".to_string(), None);
    let place = |s: &Sim, name: &str| {
        s.g.world
            .region_names
            .iter()
            .find(|r| r.name == name)
            .map(|r| r.pos)
            .unwrap()
    };
    // Out on the moor: the starting track, already unlocked.
    let moor = (0..400)
        .map(|x| TilePos::new(700 + x, 560))
        .find(|&p| track_at(&s.g.world, p) == MOOR && s.g.world.is_tile_walkable(p))
        .ok_or("no open moor")?;
    s.g.player_pos = moor;
    s.tick(1);
    check!(
        s.g.music.count() == 1,
        "{} tracks unlocked at the start",
        s.g.music.count()
    );
    check!(
        s.g.events.contains(&Event::Track(MOOR)),
        "the moor's track didn't start"
    );
    check!(
        !s.log_has("unlocked a new music track"),
        "the starting track was announced"
    );

    // Into a town: its kingdom's track unlocks, once.
    let town = place(&s, "Sandport");
    let t = track_at(&s.g.world, town);
    s.g.events.clear();
    s.g.player_pos = town;
    s.tick(1);
    let line = format!("You have unlocked a new music track: {}.", TRACKS[t].name);
    check!(s.log_has(&line), "no unlock message for {}", TRACKS[t].name);
    check!(
        s.g.events.contains(&Event::Track(t)),
        "the music didn't follow the player"
    );
    check!(
        s.g.music.is_unlocked(t) && s.g.music.count() == 2,
        "the track didn't unlock"
    );
    s.g.player_pos = moor;
    s.tick(1);
    s.g.player_pos = town;
    s.tick(1);
    let told = s.g.chat_log.iter().filter(|m| m.text == line).count();
    check!(told == 1, "the unlock was announced {told} times");

    // Manual: a locked track won't play; an unlocked one plays wherever the player goes.
    s.act(Command::PlayTrack(Some(CAVES)));
    check!(s.g.music_pick.is_none(), "a locked track was picked");
    s.g.events.clear();
    s.act(Command::PlayTrack(Some(MOOR)));
    check!(
        s.g.events.contains(&Event::Track(MOOR)),
        "the picked track didn't play"
    );
    s.g.events.clear();
    s.g.player_pos = TilePos::new(town.x, crate::worldgen::DUNGEON_Y + 40);
    s.tick(1);
    check!(
        s.g.music.is_unlocked(CAVES),
        "going underground didn't unlock the caves"
    );
    check!(
        !s.g.events.iter().any(|e| matches!(e, Event::Track(_))),
        "Manual mode changed track"
    );
    s.act(Command::PlayTrack(None));
    check!(
        s.g.events.contains(&Event::Track(CAVES)),
        "Area mode didn't return"
    );

    // Saved and loaded with the character.
    let data = s.g.save_data();
    s.g.start_session("Other".to_string(), None);
    check!(s.g.music.count() == 1, "a new character kept the unlocks");
    s.g.start_session("Again".to_string(), Some(data));
    check!(
        s.g.music.count() == 3,
        "{} tracks after loading",
        s.g.music.count()
    );
    Ok(())
}

fn boss_arenas_are_enclosed() -> Outcome {
    use driftmoor_core::arenas::{ARENAS, Prop, arena_at};
    let mut s = Sim::new();
    let world = s.g.world.clone();
    let open = |p: TilePos| world.is_tile_walkable(p);
    // A step across a tile edge with no wall on it (the Crypts' walls stand on edges).
    let step = |p: TilePos, n: TilePos| open(n) && !world.wall_between(p, n);
    for a in ARENAS {
        let tiles: Vec<TilePos> = (a.min.y..=a.max.y)
            .flat_map(|y| (a.min.x..=a.max.x).map(move |x| TilePos::new(x, y)))
            .filter(|&p| a.contains(p))
            .collect();
        // The only ways out are the gates.
        for &p in tiles.iter().filter(|&&p| open(p)) {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = TilePos::new(p.x + dx, p.y + dy);
                check!(
                    a.contains(n) || !step(p, n) || a.in_gate(p),
                    "{}: a way out at {p:?} -> {n:?}",
                    a.name
                );
            }
            // Stone walls stand on the edges, so their tiles are floor; rock stays rock.
            let on_edges = a.wall == crate::world::Terrain::CastleWall;
            check!(
                a.in_floor(p) || a.in_gate(p) || on_edges,
                "{}: open wall tile {p:?}",
                a.name
            );
        }
        // From the first kept spot, the whole floor and every gate can be reached.
        let start = a.keep_clear[0];
        let mut seen = vec![start];
        let mut i = 0;
        while i < seen.len() {
            let p = seen[i];
            i += 1;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = TilePos::new(p.x + dx, p.y + dy);
                if a.contains(n) && step(p, n) && !seen.contains(&n) {
                    seen.push(n);
                }
            }
        }
        for &p in tiles.iter().filter(|&&p| open(p)) {
            check!(
                seen.contains(&p),
                "{}: {p:?} is cut off from the middle",
                a.name
            );
        }
        for &k in a.keep_clear {
            check!(open(k), "{}: kept spot {k:?} is blocked", a.name);
        }
        let gate_reached = tiles.iter().any(|&p| a.in_gate(p) && seen.contains(&p));
        check!(gate_reached, "{}: no gate reachable from inside", a.name);
        // Dressed with its props, and lava (or none) as written.
        for &(prop, p) in a.props {
            check!(
                world.object_at(p).map(|o| o.kind) == Some(ObjectKind::ArenaProp(prop)),
                "{}: no {prop:?} at {p:?}",
                a.name
            );
        }
        let lava = tiles
            .iter()
            .filter(|&&p| world.get_terrain(p) == crate::world::Terrain::Lava)
            .count();
        check!((lava > 0) == (a.lava > 0), "{}: {lava} lava tiles", a.name);
    }
    // The bosses stand on their arena floors, and nothing else is shut in with them.
    let bosses = [
        NpcKind::Vyrnax,
        NpcKind::Morvane,
        NpcKind::Ulrich,
        NpcKind::Kessa,
        NpcKind::Brannoc,
        NpcKind::Sylas,
        NpcKind::Ezrin,
    ];
    for n in &s.g.npcs {
        let Some(a) = arena_at(n.spawn_pos) else {
            continue;
        };
        check!(
            bosses.contains(&n.kind),
            "a {:?} is shut in {}",
            n.kind,
            a.name
        );
        check!(
            a.in_floor(n.spawn_pos),
            "{:?} spawns in the wall of {}",
            n.kind,
            a.name
        );
    }
    for kind in bosses {
        let n = s.g.npcs.iter().find(|n| n.kind == kind);
        check!(
            n.is_some_and(|n| arena_at(n.spawn_pos).is_some()),
            "{kind:?} has no arena"
        );
    }
    // The crypt chest stands at the head of the hall and can be reached.
    let (_, chest) = s.obj(ObjectKind::CryptChest)?;
    check!(
        arena_at(chest).is_some_and(|a| a.name == "the Crypts"),
        "the chest is outside the Crypts"
    );
    // Every Ember Pits wave stands on the crater floor, not bunched on the middle.
    s.tp_next_to(crate::pvm::ember_pit_entrance())?;
    s.act(Command::InteractObject(
        world
            .object_at(crate::pvm::ember_pit_entrance())
            .map(|o| o.id)
            .ok_or("no pit entrance")?,
    ));
    check!(
        s.until(60, |g| g.pvm.ember_pit_wave > 0),
        "the Ember Pits never started"
    );
    let pit = arena_at(crate::pvm::ember_pit_arena()).ok_or("no Ember Pits arena")?;
    let wave: Vec<TilePos> =
        s.g.npcs
            .iter()
            .filter(|n| s.g.pvm.ember_wave_npcs.contains(&n.id))
            .map(|n| n.pos)
            .collect();
    check!(
        wave.len() >= 2 && wave.iter().all(|&p| pit.in_floor(p)),
        "wave at {wave:?}"
    );
    check!(
        wave[0] != wave[1],
        "the wave is bunched up at {:?}",
        wave[0]
    );
    s.g.end_ember_pits();
    // Searching a sarcophagus says something; a pillar offers only Examine.
    let (id, pos) = (s.g.world.objects.iter())
        .find(|o| o.kind == ObjectKind::ArenaProp(Prop::Sarcophagus))
        .map(|o| (o.id, o.pos))
        .ok_or("no sarcophagus")?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    s.tick(3);
    check!(
        s.log_has(Prop::Sarcophagus.search_line()),
        "searching the sarcophagus said nothing"
    );
    check!(
        ObjectKind::ArenaProp(Prop::Pillar)
            .default_action()
            .is_empty(),
        "a pillar has a click action"
    );
    Ok(())
}

/// Wells fill buckets; fountains fill buckets and vials; one container a tick, in its slot.
/// https://oldschool.runescape.wiki/w/Well, https://oldschool.runescape.wiki/w/Vial_of_water
fn wells_and_fountains_fill_containers() -> Outcome {
    let full = |g: &GameState, id: ItemId| g.inventory.count(id);
    // Every fountain tile can be reached from a free tile beside it.
    let s0 = Sim::new();
    let world = &s0.g.world;
    let fountains: Vec<TilePos> = (world.objects.iter())
        .filter(|o| matches!(o.kind, ObjectKind::Fountain(_)))
        .map(|o| o.pos)
        .collect();
    check!(
        fountains.len() >= 4 * 4,
        "only {} fountain tiles",
        fountains.len()
    );
    for &f in &fountains {
        let mut open = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)));
        let reachable =
            open.any(|(dx, dy)| world.is_tile_walkable(TilePos::new(f.x + dx, f.y + dy)));
        check!(reachable, "fountain tile {f:?} can't be reached");
    }

    // The well: Fill fills the buckets, one a tick, and leaves the vial alone.
    let mut s = Sim::new();
    let (well, pos) = s.obj(ObjectKind::Well)?;
    s.tp_next_to(pos)?;
    s.give(ItemId::Bucket, 2);
    s.give(ItemId::Vial, 1);
    s.act(Command::InteractObject(well));
    check!(
        s.until(4, |g| full(g, ItemId::BucketOfWater) >= 1),
        "the well filled nothing"
    );
    check!(
        full(&s.g, ItemId::BucketOfWater) == 1,
        "both buckets filled in one tick"
    );
    s.tick(1);
    check!(
        full(&s.g, ItemId::BucketOfWater) == 2,
        "the second bucket didn't fill next tick"
    );
    s.tick(2);
    check!(
        s.count(ItemId::Vial) == 1 && s.g.pending_interaction.is_none(),
        "the well touched the vial or kept going"
    );
    let vial = s.slot(ItemId::Vial)?;
    s.act(Command::UseItemOnObject(vial, well));
    s.tick(2);
    check!(
        s.log_has("vial won't reach") && s.count(ItemId::Vial) == 1,
        "a vial on a well didn't say why it can't be filled"
    );

    // A fountain: a vial used on it fills only vials; Fill then does the bucket.
    let mut s = Sim::new();
    let (fountain, pos) = (s.g.world.objects.iter())
        .filter(|o| matches!(o.kind, ObjectKind::Fountain(_)))
        .min_by_key(|o| o.pos.chebyshev_distance(s.g.player_pos))
        .map(|o| (o.id, o.pos))
        .ok_or("no fountain")?;
    s.tp_next_to(pos)?;
    s.give(ItemId::Vial, 2);
    s.give(ItemId::Bucket, 1);
    let vial = s.slot(ItemId::Vial)?;
    s.act(Command::UseItemOnObject(vial, fountain));
    check!(
        s.until(6, |g| full(g, ItemId::VialOfWater) == 2),
        "the fountain didn't fill both vials"
    );
    check!(
        s.count(ItemId::Bucket) == 1,
        "a vial used on the fountain filled the bucket too"
    );
    s.tick(2);
    check!(s.g.pending_interaction.is_none(), "filling didn't stop");
    s.act(Command::InteractObject(fountain));
    check!(
        s.until(4, |g| full(g, ItemId::BucketOfWater) == 1),
        "Fill at the fountain skipped the bucket"
    );
    // With nothing left to fill, a fresh click says so.
    s.tick(2);
    s.act(Command::InteractObject(fountain));
    s.tick(2);
    check!(
        s.log_has("nothing to fill"),
        "an empty-handed Fill said nothing"
    );
    Ok(())
}

/// Make-X: ten raw shrimps on a range, made 1, 5 or All at a time, one every 4 ticks,
/// stopped by walking off (OSRS wiki: Make-All).
fn make_x_cooks_a_batch() -> Outcome {
    let mut s = Sim::new();
    s.set_level(Skill::Cooking, 40);
    let cooked0 = s.count(ItemId::Shrimps);
    s.give(ItemId::RawShrimps, 10);
    let (range, pos) = s.obj(ObjectKind::CookingRange)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(range));
    s.tick(2);
    let menu =
        s.g.ui
            .make_menu
            .clone()
            .ok_or("ten shrimps opened no menu")?;
    check!(
        menu.len() == 1 && menu[0].product == ItemId::Shrimps,
        "the menu is {menu:?}"
    );
    check!(
        s.count(ItemId::RawShrimps) == 10,
        "something cooked before a choice"
    );
    s.act(Command::Make(menu[0].job, 5));
    check!(
        s.g.settings.make_amount == 5,
        "the amount wasn't remembered"
    );
    s.tick(30);
    check!(
        s.count(ItemId::Shrimps) == cooked0 + 5 && s.count(ItemId::RawShrimps) == 5,
        "Make 5 cooked {}",
        s.count(ItemId::Shrimps) - cooked0
    );
    s.act(Command::Make(menu[0].job, 0));
    s.tick(5);
    let partway = s.count(ItemId::RawShrimps);
    check!(
        partway < 5 && partway > 0,
        "All cooked {partway} left after 5 ticks"
    );
    let at = s.g.player_pos;
    s.act(Command::WalkHere(TilePos::new(at.x + 3, at.y)));
    s.tick(12);
    check!(
        s.count(ItemId::RawShrimps) == partway,
        "walking off didn't stop the cooking"
    );
    // One raw food is cooked straight away, without the menu.
    let mut s = Sim::new();
    s.give(ItemId::RawBeef, 1);
    let (range, pos) = s.obj(ObjectKind::CookingRange)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(range));
    s.tick(2);
    check!(
        s.g.ui.make_menu.is_none() && s.count(ItemId::RawBeef) == 0,
        "one beef opened a menu"
    );
    Ok(())
}

fn big_monsters_fill_several_tiles() -> Outcome {
    let mut s = Sim::new();
    let (id, _) = s.npc(NpcKind::Vyrnax)?;
    let fp = |g: &GameState| g.npcs.iter().find(|n| n.id == id).map(|n| n.footprint());
    let f = fp(&s.g).ok_or("no dragon")?;
    check!(
        f.size == 3,
        "Vyrnax should stand on 3x3 tiles, got {}",
        f.size
    );
    // Start under the dragon: attacking steps out first, then melee lands from an edge.
    s.tp(TilePos::new(f.sw.x + 1, f.sw.y - 1));
    s.set_level(Skill::Attack, 99);
    s.set_level(Skill::Strength, 99);
    s.set_level(Skill::Hitpoints, 99);
    s.g.player_hp = 99;
    let hp0 =
        s.g.npcs
            .iter()
            .find(|n| n.id == id)
            .map(|n| n.current_hp)
            .unwrap();
    s.act(Command::AttackNpc(id));
    let mut hit_from_edge = false;
    for _ in 0..40 {
        s.tick(1);
        let Some(f) = fp(&s.g) else { break };
        let me = s.g.player_pos;
        let hp =
            s.g.npcs
                .iter()
                .find(|n| n.id == id)
                .map(|n| n.current_hp)
                .unwrap_or(0);
        if hp < hp0 {
            check!(
                f.in_melee_reach(me),
                "hit landed from {:?}, not beside {:?}",
                me,
                f
            );
            hit_from_edge = true;
            break;
        }
        if s.g.player_path.is_empty() {
            check!(
                !f.contains(me),
                "player stood still under the dragon at {:?}",
                me
            );
        }
    }
    check!(hit_from_edge, "no melee hit landed on the dragon");
    // A ranged hit lands from a distance on the nearest edge, and a click on any of its
    // tiles is the dragon.
    check!(
        f.contains(TilePos::new(f.sw.x + 2, f.sw.y - 2)),
        "far corner not in footprint"
    );
    check!(
        !f.contains(TilePos::new(f.sw.x + 3, f.sw.y)),
        "tile east of it in footprint"
    );
    Ok(())
}

fn player_paths_take_fewest_ticks() -> Outcome {
    use driftmoor_core::types::{MAP_WIDTH, tile_index};
    use driftmoor_core::world::Terrain;
    let mut s = Sim::new();
    // A maze where weighting diagonals (14/10) picks a 15-tile route though 14 will do.
    const MAZE: [&str; 9] = [
        "........#",
        ".#.#.....",
        "..#.#....",
        "#.#..#...",
        "...#..#..",
        "#..#.#..#",
        "..#.##.#.",
        ".........",
        "....#....",
    ];
    // Carve it out of the open sea, walled in by water.
    let o = (1..MAP_WIDTH - 12)
        .flat_map(|y| (1..MAP_WIDTH - 12).map(move |x| TilePos::new(x, y)))
        .step_by(7)
        .find(|o| {
            (-1..10).all(|dy| {
                (-1..10).all(|dx| {
                    let t = TilePos::new(o.x + dx, o.y + dy);
                    s.g.world.get_terrain(t) == Terrain::Water && s.g.world.object_at(t).is_none()
                })
            })
        })
        .ok_or("no open sea for the maze")?;
    for (y, row) in MAZE.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let i = tile_index(o.x + x as i32, o.y + y as i32);
            s.g.world.tiles[i] = if c == '.' {
                Terrain::Grass
            } else {
                Terrain::Water
            };
            s.g.world.collision[i] &= !driftmoor_core::walls::OBJECT;
        }
    }
    let goal = TilePos::new(o.x + 8, o.y + 8);
    let route = s.g.world.player_path(o, goal, false);
    check!(
        route.back() == Some(&goal) && route.len() == 14,
        "route through the maze took {} steps, not 14",
        route.len()
    );
    check!(
        s.g.world.find_path(o, goal, false).len() == 15,
        "the weighted search should take 15 steps here"
    );
    // Every step is to a neighbour the player can walk onto.
    let mut at = o;
    for &t in &route {
        check!(
            s.g.world.can_step(at, t),
            "illegal step {:?} -> {:?}",
            at,
            t
        );
        at = t;
    }
    // Neighbours are tried west, east, south, north first: two east and one south goes
    // east, then south-east.
    let open = TilePos::new(o.x + 4, o.y + 7);
    let r: Vec<_> =
        s.g.world
            .player_path(open, TilePos::new(open.x + 2, open.y + 1), false)
            .into();
    check!(
        r == vec![
            TilePos::new(open.x + 1, open.y),
            TilePos::new(open.x + 2, open.y + 1)
        ],
        "open-ground route took {:?}",
        r
    );
    // Walking it takes one tick a step.
    s.tp(o);
    s.act(Command::WalkHere(goal));
    check!(
        s.until(14, |g| g.player_pos == goal),
        "walking the maze took more than 14 ticks"
    );
    Ok(())
}

fn direct_chat_sends_without_opening() -> Outcome {
    let mut s = Sim::new();
    check!(!s.g.settings.direct_chat, "direct chat should start off");
    // Off: the first Enter only opens the chat line.
    s.g.ui.chat_input = "stray".into();
    crate::input::chat::enter_pressed(&mut s.g);
    check!(s.g.ui.typing_chat, "Enter didn't open the chat line");
    s.g.ui.typing_chat = false;
    s.act(Command::ToggleDirectChat);
    check!(
        s.g.settings.direct_chat,
        "the toggle didn't turn direct chat on"
    );
    check!(
        s.g.ui.chat_input.is_empty(),
        "turning it on kept a half-typed line"
    );
    // On: what was typed goes out on the first Enter, and the line stays open.
    s.g.ui.chat_input = "anyone fishing?".into();
    crate::input::chat::enter_pressed(&mut s.g);
    let me = s.g.profile.clone();
    check!(
        s.g.chat_log
            .iter()
            .any(|m| m.sender.as_deref() == Some(me.as_str()) && m.text == "anyone fishing?"),
        "the typed line wasn't sent"
    );
    check!(
        s.g.ui.chat_input.is_empty() && !s.g.ui.typing_chat,
        "the chat line wasn't cleared after sending"
    );
    s.act(Command::ToggleDirectChat);
    check!(
        !s.g.settings.direct_chat,
        "the toggle didn't turn it back off"
    );
    Ok(())
}

fn markers_tag_tiles_objects_and_monsters() -> Outcome {
    let mut s = Sim::new();
    s.g.start_session("Marker".to_string(), None);
    let tile = s.g.player_pos;
    s.act(Command::MarkTile(tile));
    s.act(Command::RecolourTile(tile));
    // "Label tile" types the label in the chat line; Enter sets it instead of chatting.
    s.act(Command::StartTileLabel(tile));
    check!(s.g.ui.typing_chat, "Label tile didn't open the chat line");
    s.g.ui.chat_input = "bank run".into();
    let said = s.g.chat_log.len();
    crate::input::chat::enter_pressed(&mut s.g);
    check!(s.g.chat_log.len() == said, "the label went out as chat");
    let t =
        s.g.settings
            .markers
            .tile(tile)
            .cloned()
            .ok_or("tile not marked")?;
    check!(
        t.colour == 1 && t.label == "bank run",
        "tile marker is {:?}",
        t
    );
    let (_, tree) = s.obj(ObjectKind::Tree)?;
    s.act(Command::MarkObject(tree));
    check!(
        s.g.settings.markers.object_marked(tree),
        "the tree wasn't marked"
    );
    // Typing "!tag gob*" highlights goblins by pattern; the menu's Untag clears it.
    s.g.ui.typing_chat = true;
    s.g.ui.chat_input = "!tag gob*".into();
    crate::input::chat::enter_pressed(&mut s.g);
    check!(
        s.g.settings.markers.npc_tagged("Goblin"),
        "'gob*' didn't highlight goblins"
    );
    check!(
        !s.g.settings.markers.npc_tagged("Cow"),
        "'gob*' highlighted cows"
    );
    check!(
        s.log_has("Highlighting monsters matching 'gob*'."),
        "no note for !tag"
    );
    s.act(Command::TagNpc("Cow".to_string()));
    check!(
        s.g.settings.markers.npc_tagged("Cow"),
        "Tag Cow didn't highlight cows"
    );
    // They are kept with the character.
    let data = s.g.save_data();
    s.g.start_session("Other".to_string(), None);
    check!(
        s.g.settings.markers.tiles.is_empty(),
        "markers leaked to another character"
    );
    s.g.start_session("Marker".to_string(), Some(data));
    let m = &s.g.settings.markers;
    check!(
        m.tile(tile).is_some() && m.object_marked(tree) && m.npc_tagged("Goblin"),
        "markers weren't restored on login"
    );
    s.act(Command::TagNpc("Goblin".to_string()));
    s.act(Command::MarkTile(tile));
    let m = &s.g.settings.markers;
    check!(
        !m.npc_tagged("Goblin") && m.tile(tile).is_none(),
        "untag/unmark didn't clear"
    );
    Ok(())
}

fn inventory_items_take_colour_tags() -> Outcome {
    let mut s = Sim::new();
    s.g.start_session("Tagger".to_string(), None);
    s.act(Command::TagItem(ItemId::Shrimps, Some(3)));
    s.act(Command::TagItem(ItemId::Logs, Some(1)));
    check!(
        s.g.settings.markers.item_tag(ItemId::Shrimps) == Some(3),
        "shrimps not tagged red"
    );
    // A new colour replaces the old one rather than adding a second tag.
    s.act(Command::TagItem(ItemId::Shrimps, Some(0)));
    check!(
        s.g.settings.markers.item_tag(ItemId::Shrimps) == Some(0)
            && s.g.settings.markers.items.len() == 2,
        "retagging didn't replace the colour: {:?}",
        s.g.settings.markers.items
    );
    let data = s.g.save_data();
    s.g.start_session("Tagger".to_string(), Some(data));
    check!(
        s.g.settings.markers.item_tag(ItemId::Logs) == Some(1),
        "tags not kept on login"
    );
    s.act(Command::TagItem(ItemId::Logs, None));
    check!(
        s.g.settings.markers.item_tag(ItemId::Logs).is_none(),
        "untag didn't clear"
    );
    Ok(())
}

fn minigame_teleport_has_its_own_cooldown() -> Outcome {
    use crate::rules::teleport::{HOME_TICKS, MINIGAME_COOLDOWN, minigames};
    let mut s = Sim::new();
    for (name, dest) in minigames() {
        check!(
            s.g.world.is_tile_walkable(dest),
            "{name} teleport lands on a blocked tile"
        );
    }
    let start = s.g.player_pos;
    let (name, pits) = minigames()[1];
    s.act(Command::CastMinigameTeleport(1));
    check!(
        s.log_has(&format!("You begin to teleport to {name}.")),
        "no cast message"
    );
    s.tick(HOME_TICKS - 1);
    check!(s.g.player_pos == start, "minigame teleport landed early");
    check!(
        s.until(2, |g| g.player_pos == pits),
        "didn't land at the Ember Pits"
    );
    check!(
        s.g.minigame_teleport_cooldown + 2 >= MINIGAME_COOLDOWN,
        "no 20-minute cooldown after landing"
    );
    // The cooldown is its own: Minigame Teleport waits, Home Teleport still works.
    s.act(Command::CastMinigameTeleport(0));
    check!(
        s.g.teleporting.is_none() && s.log_has("wait another 20 minutes"),
        "minigame teleport worked again straight away"
    );
    s.act(Command::CastHomeTeleport);
    check!(
        s.g.teleporting.is_some(),
        "Home Teleport shared the minigame cooldown"
    );
    s.g.teleporting = None;
    // A step cancels it, like Home Teleport, and it survives a save.
    s.g.minigame_teleport_cooldown = 0;
    s.tp(start);
    s.act(Command::CastMinigameTeleport(0));
    s.tick(2);
    let step = tile_in_line(&s, start, 2)?;
    s.act(Command::WalkHere(step));
    s.tick(HOME_TICKS);
    check!(
        s.log_has("teleport was interrupted"),
        "walking didn't cancel it"
    );
    s.g.minigame_teleport_cooldown = 1234;
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        s.g.minigame_teleport_cooldown == 1234,
        "the cooldown wasn't saved"
    );
    Ok(())
}

fn screenshots_are_asked_for_at_big_moments() -> Outcome {
    use driftmoor_core::event::{Event, Shot};
    let mut s = Sim::new();
    let shots = |g: &GameState| -> Vec<Shot> {
        (g.events.iter())
            .filter_map(|e| match e {
                Event::Screenshot(r) => Some(*r),
                _ => None,
            })
            .collect()
    };
    s.tick(1);
    s.g.events.clear();
    // Two skills levelled at once ask for one shot.
    s.g.skills.add_xp(Skill::Fishing, 100);
    s.g.skills.add_xp(Skill::Cooking, 100);
    s.tick(1);
    check!(
        shots(&s.g) == vec![Shot::LevelUp],
        "level-ups asked for {:?}",
        shots(&s.g)
    );
    s.g.events.clear();
    // A finished quest (its points go up).
    s.g.quests.harvest_feast = crate::quests::QuestStatus::Completed;
    s.tick(1);
    check!(
        shots(&s.g) == vec![Shot::Quest],
        "a finished quest asked for {:?}",
        shots(&s.g)
    );
    s.g.events.clear();
    // A boss kill.
    let at = s.g.player_pos;
    s.g.handle_npc_death(NpcKind::Vyrnax, at);
    check!(
        shots(&s.g).contains(&Shot::BossKill),
        "a boss kill asked for no shot"
    );
    // Loading a character doesn't count its quests as new.
    s.g.events.clear();
    let data = s.g.save_data();
    s.g.start_session("Shots".to_string(), Some(data));
    s.tick(1);
    check!(
        !shots(&s.g).contains(&Shot::Quest),
        "a load counted as a finished quest"
    );
    // All three are off until switched on, one at a time.
    check!(
        !s.g.settings.auto_shots.wants(Shot::LevelUp),
        "auto screenshots should start off"
    );
    s.act(Command::ToggleAutoShot(2));
    let a = s.g.settings.auto_shots;
    check!(
        a.wants(Shot::BossKill) && !a.wants(Shot::Quest) && !a.wants(Shot::LevelUp),
        "the Bosses switch flipped the wrong one: {:?}",
        a
    );
    Ok(())
}

fn keys_rebind_and_follow_the_character() -> Outcome {
    let mut s = Sim::new();
    s.g.start_session("Keys".to_string(), None);
    let b = |g: &GameState, id: &str| g.settings.keybinds.key(id).to_string();
    check!(
        b(&s.g, "help") == "F1" && b(&s.g, "tab_inventory") == "Shift+F4",
        "odd defaults"
    );
    // Taking help's key moves it: help is left unbound rather than sharing it.
    s.act(Command::BindKey("tab_inventory".into(), "F1".into()));
    check!(b(&s.g, "tab_inventory") == "F1", "inventory didn't take F1");
    check!(b(&s.g, "help").is_empty(), "help still on F1 too");
    s.act(Command::BindKey("help".into(), "Shift+F12".into()));
    s.act(Command::ToggleWasdCamera);
    let data = s.g.save_data();
    s.g.start_session("Keys".to_string(), Some(data));
    check!(
        b(&s.g, "help") == "Shift+F12" && s.g.settings.keybinds.wasd_camera,
        "bindings weren't kept with the character"
    );
    s.act(Command::ResetKeys);
    check!(
        b(&s.g, "help") == "F1" && b(&s.g, "tab_inventory") == "Shift+F4",
        "reset failed"
    );
    Ok(())
}

fn region_names_have_bounds() -> Outcome {
    let s = Sim::new();
    let w = &s.g.world;
    // A small place inside a town takes its own name; the town keeps the rest.
    let market = TilePos::new(773, 590);
    let fenwick = TilePos::new(745, 598);
    check!(
        w.current_region(market) == "Fenwick market",
        "the market reads {}",
        w.current_region(market)
    );
    check!(
        w.current_region(fenwick).starts_with("Fenwick")
            && w.current_region(fenwick) != "Fenwick market",
        "Fenwick reads {}",
        w.current_region(fenwick)
    );
    // Open country far from every name is just Driftmoor, not the nearest town.
    let far = (40..crate::worldgen::DUNGEON_Y - 40)
        .step_by(20)
        .flat_map(|y| (40..1360).step_by(20).map(move |x| TilePos::new(x, y)))
        .find(|&p| {
            w.is_tile_walkable(p)
                && !w.is_blightlands(p)
                && w.region_names
                    .iter()
                    .all(|r| (r.pos.x - p.x).abs().max((r.pos.y - p.y).abs()) > r.reach + 20)
        });
    let Some(far) = far else {
        return Err("no open country found".into());
    };
    check!(
        w.current_region(far) == "Driftmoor",
        "open country at {far:?} reads {}",
        w.current_region(far)
    );
    // Walking straight across the castle river by the cow field the name changes at
    // most once each way, rather than flipping tile by tile.
    let mut changes = 0;
    let mut last = w.current_region(TilePos::new(845, 570));
    for x in 846..=880 {
        let name = w.current_region(TilePos::new(x, 570));
        if name != last {
            changes += 1;
            last = name;
        }
    }
    check!(
        changes <= 2,
        "the name changed {changes} times crossing the river"
    );
    Ok(())
}

fn bank_placeholders_keep_slots() -> Outcome {
    let mut s = Sim::new();
    s.g.bank.clear();
    for id in [ItemId::Wool, ItemId::Needle, ItemId::Plank] {
        s.g.bank.push(ItemStack {
            id,
            amount: 3,
            noted: false,
        });
    }
    let free = s.g.inventory.free_slots();
    check!(free >= 6, "the pack needs room ({free} free)");
    // Off by default: emptying a line closes the gap.
    s.act(Command::WithdrawBankIndex(0, u32::MAX));
    check!(
        s.g.bank.iter().map(|l| l.id).collect::<Vec<_>>() == vec![ItemId::Needle, ItemId::Plank],
        "with placeholders off the emptied line should go"
    );
    // The Placeholder option keeps the slot even with the switch off.
    s.act(Command::WithdrawPlaceholder(0));
    check!(
        s.g.bank[0]
            == ItemStack {
                id: ItemId::Needle,
                amount: 0,
                noted: false
            }
            && s.count(ItemId::Needle) == 3,
        "Placeholder should withdraw all and leave an empty line: {:?}",
        s.g.bank[0]
    );
    // A placeholder can't be withdrawn from.
    s.act(Command::WithdrawBankIndex(0, 1));
    check!(
        s.count(ItemId::Needle) == 3 && s.log_has("placeholder"),
        "withdrawing a placeholder should say so"
    );
    // With the switch on, emptying a line always leaves one; deposits fill them in place.
    s.act(Command::ToggleBankPlaceholders);
    s.act(Command::WithdrawBankIndex(1, u32::MAX));
    check!(
        s.g.bank.len() == 2 && s.g.bank[1].amount == 0,
        "planks left no placeholder"
    );
    let slot = s.slot(ItemId::Needle)?;
    s.act(Command::DepositInventorySlot(slot, u32::MAX));
    check!(
        s.g.bank[0]
            == ItemStack {
                id: ItemId::Needle,
                amount: 3,
                noted: false
            },
        "the deposit should fill the needle placeholder, not append: {:?}",
        s.g.bank
    );
    // Placeholders and the switch survive a save.
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        s.g.settings.bank_placeholders && s.g.bank[1].amount == 0,
        "placeholders were lost on load"
    );
    s.act(Command::WithdrawBankIndex(0, u32::MAX));
    s.act(Command::ReleasePlaceholders(Some(1)));
    check!(s.g.bank.len() == 1, "Release should remove one placeholder");
    s.act(Command::ReleasePlaceholders(None));
    check!(
        s.g.bank.is_empty(),
        "Release all should leave an empty bank"
    );
    Ok(())
}

fn bank_tabs_sort_the_bank() -> Outcome {
    let mut s = Sim::new();
    s.g.bank.clear();
    for id in [
        ItemId::Wool,
        ItemId::Needle,
        ItemId::Plank,
        ItemId::Hammer,
        ItemId::Knife,
    ] {
        s.g.bank.push(ItemStack {
            id,
            amount: 2,
            noted: false,
        });
    }
    for id in [ItemId::Needle, ItemId::Hammer, ItemId::Knife] {
        s.act(Command::SetBankTab(id, 1));
    }
    let names = |s: &Sim, tab: u8| -> Vec<ItemId> {
        s.g.bank_tabs
            .view(&s.g.bank, tab)
            .into_iter()
            .map(|i| s.g.bank[i].id)
            .collect()
    };
    check!(
        names(&s, 1) == vec![ItemId::Needle, ItemId::Hammer, ItemId::Knife],
        "tab 1 shows {:?}",
        names(&s, 1)
    );
    check!(
        names(&s, 0)[..2] == [ItemId::Wool, ItemId::Plank],
        "All should list untabbed items first: {:?}",
        names(&s, 0)
    );
    // A withdrawn item keeps its tab, so depositing it puts it back there.
    let idx =
        s.g.bank
            .iter()
            .position(|l| l.id == ItemId::Hammer)
            .ok_or("no hammer")?;
    s.act(Command::WithdrawBankIndex(idx, u32::MAX));
    let slot = s.slot(ItemId::Hammer)?;
    s.act(Command::DepositInventorySlot(slot, u32::MAX));
    check!(
        names(&s, 1).contains(&ItemId::Hammer),
        "the hammer lost its tab"
    );
    // Tabs are saved with the character.
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(names(&s, 1).len() == 3, "tabs were lost on load");
    s.act(Command::SetBankTab(ItemId::Knife, 0));
    check!(
        names(&s, 1).len() == 2,
        "taking the knife out of its tab failed"
    );
    Ok(())
}

fn chat_effect_prefixes() -> Outcome {
    use driftmoor_core::chat_effects::{ChatColour, ChatMotion, parse};
    let mut s = Sim::new();
    s.g.ui.typing_chat = true;
    s.g.ui.chat_input = "red:wave:anyone for the crypts?".to_string();
    crate::input::chat::enter_pressed(&mut s.g);
    let said =
        s.g.chat_log
            .iter()
            .rev()
            .find(|m| m.sender.is_some())
            .ok_or("nothing said")?;
    check!(
        said.text == "anyone for the crypts?",
        "the chat box shows the prefixes: {}",
        said.text
    );
    let overhead = s.g.player_overhead.as_ref().ok_or("no overhead text")?;
    let styled = parse(&overhead.0);
    check!(
        styled.colour == ChatColour::Red && styled.motion == ChatMotion::Wave,
        "the overhead line lost its effects: {}",
        overhead.0
    );
    // Bots use effects too, and their chat-box lines are plain as well.
    let mut log = Vec::new();
    s.g.bots[0].say("glow1:scroll:selling logs", &mut log, true);
    check!(
        log[0].text == "selling logs",
        "a bot's chat line kept its prefixes"
    );
    Ok(())
}

fn fairy_rings_are_dialled() -> Outcome {
    use driftmoor_core::rules::fairy_rings::code_of;
    let mut s = Sim::new();
    let ring = |s: &Sim, name: &str| {
        (s.g.world.stations.iter())
            .find(|st| st.name == name)
            .map(|st| (st.object_id, st.pos, st.arrive))
            .ok_or(format!("no {name}"))
    };
    let (obj, pos, _) = ring(&s, "Ring of the castle swamp")?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(obj));
    check!(
        s.until(5, |g| g.ui.fairy_dial.is_some()),
        "the dial window didn't open"
    );
    let jungle = code_of("Ring of the jungle").ok_or("no jungle code")?;
    let here = s.g.player_pos;
    // No staff in hand: the ring doesn't stir.
    s.act(Command::DialFairyRing(jungle));
    check!(
        s.g.player_pos == here && s.log_has("glimmer staff"),
        "travelled without a glimmer staff"
    );
    s.give(ItemId::GlimmerStaff, 1);
    let slot = s.slot(ItemId::GlimmerStaff)?;
    s.act(Command::UseInventorySlot(slot));
    // A code that matches no ring does nothing.
    s.act(Command::InteractObject(obj));
    s.tick(2);
    s.act(Command::DialFairyRing([3, 3, 3]));
    check!(
        s.g.player_pos == here && s.log_has("nothing answers"),
        "a dead code went somewhere"
    );
    s.act(Command::InteractObject(obj));
    s.tick(2);
    s.act(Command::DialFairyRing(jungle));
    let (_, _, arrive) = ring(&s, "Ring of the jungle")?;
    check!(
        s.g.player_pos == arrive,
        "the jungle code didn't lead to the jungle ring"
    );
    // Both rings are in the travel log, which is saved.
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        s.g.fairy_log
            .iter()
            .any(|n| n == "Ring of the castle swamp")
            && s.g.fairy_log.iter().any(|n| n == "Ring of the jungle"),
        "the travel log has {:?}",
        s.g.fairy_log
    );
    Ok(())
}

/// Loadouts work like OSRS's bank tag layouts: showing one filters the bank and outlines what
/// differs, but nothing is withdrawn or worn by itself (one-click presets are RS3).
/// https://oldschool.runescape.wiki/w/Bank (17 June 2026: bank tags)
fn loadouts_show_but_never_withdraw() -> Outcome {
    use crate::types::EquipSlot;
    let mut s = Sim::new();
    s.g.bank.clear();
    s.g.equipment.worn.clear();
    s.g.inventory = crate::items::Inventory::default();
    s.give(ItemId::BronzeSword, 1);
    let slot = s.slot(ItemId::BronzeSword)?;
    s.act(Command::UseInventorySlot(slot));
    s.give(ItemId::Shrimps, 1);
    s.give(ItemId::Shrimps, 1);
    s.give(ItemId::Coins, 50);
    s.g.inventory.slots.swap(2, 5);
    s.g.ui.bank_open = true;
    s.act(Command::SaveLoadout);
    check!(s.g.settings.loadouts.len() == 1, "no loadout saved");
    // Bank everything, worn gear too, then show the loadout.
    s.act(Command::DepositAll);
    s.act(Command::DepositWorn);
    s.give(ItemId::Logs, 1);
    s.act(Command::ShowLoadout(Some(0)));
    check!(s.g.ui.bank_loadout == Some(0), "the loadout isn't shown");
    let l = s.g.settings.loadouts[0].clone();
    check!(
        l.mismatched(&s.g.inventory).contains(&0),
        "the stray logs aren't outlined as a mismatch"
    );
    check!(
        l.missing(&s.g.bank, &s.g.equipment, &s.g.inventory)
            .is_empty(),
        "everything is banked, yet something is listed as missing"
    );
    // Showing it took nothing out and put nothing on.
    check!(
        s.g.equipment.worn.get(&EquipSlot::Weapon).is_none(),
        "showing the loadout wore the sword"
    );
    check!(
        s.count(ItemId::Shrimps) == 0 && s.count(ItemId::Coins) == 0,
        "showing the loadout withdrew items"
    );
    // Withdrawing by hand clears the outline for that slot.
    let line = (s.g.bank.iter())
        .position(|b| b.id == ItemId::Shrimps)
        .ok_or("no shrimps in the bank")?;
    let slot = s.slot(ItemId::Logs)?;
    s.act(Command::DepositInventorySlot(slot, u32::MAX));
    s.act(Command::WithdrawBankIndex(line, 1));
    check!(
        !l.mismatched(&s.g.inventory).contains(&0),
        "the hand-withdrawn shrimps in slot 0 are still outlined"
    );
    // Loadouts are kept with the character.
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        s.g.settings.loadouts.len() == 1,
        "the loadout was lost on load"
    );
    s.act(Command::DeleteLoadout(0));
    check!(s.g.settings.loadouts.is_empty(), "Delete left the loadout");
    Ok(())
}

fn left_click_swaps_persist() -> Outcome {
    let mut s = Sim::new();
    let orrin =
        s.g.npcs
            .iter()
            .find(|n| n.kind == crate::combat::NpcKind::Orrin)
            .map(|n| n.pos)
            .expect("Orrin");
    let menu = |s: &Sim, shift| crate::input::menus::labels_at(&s.g, orrin, shift);
    check!(
        menu(&s, false)[0] == "Talk-to Orrin (Slayer Master)",
        "Talk-to is not the default: {:?}",
        menu(&s, false)
    );
    check!(
        menu(&s, true).contains(&"Left-click Assignment Orrin (Slayer Master)".to_string()),
        "Shift + right-click offers no swap: {:?}",
        menu(&s, true)
    );
    s.act(Command::SetLeftClick(
        "Orrin (Slayer Master)".to_string(),
        Some("Assignment".to_string()),
    ));
    check!(
        menu(&s, false)[0] == "Assignment Orrin (Slayer Master)",
        "the swap did not move Assignment first: {:?}",
        menu(&s, false)
    );
    check!(
        menu(&s, true).contains(&"Reset left-click Orrin (Slayer Master)".to_string()),
        "no reset offered"
    );
    s.act(Command::SetLeftClick(
        "Shrimps".to_string(),
        Some("Drop".to_string()),
    ));
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        menu(&s, false)[0] == "Assignment Orrin (Slayer Master)",
        "the swap was lost on load"
    );
    check!(
        s.g.settings.left_click_for("Shrimps") == Some("Drop"),
        "the item swap was lost on load"
    );
    s.act(Command::SetLeftClick(
        "Orrin (Slayer Master)".to_string(),
        None,
    ));
    check!(
        menu(&s, false)[0] == "Talk-to Orrin (Slayer Master)",
        "reset did not put Talk-to back"
    );
    Ok(())
}

fn quest_guidance_points_at_the_next_step() -> Outcome {
    let mut s = Sim::new();
    check!(
        s.g.quest_target().is_none(),
        "a target with no quest started"
    );
    let kind_of = |s: &Sim| {
        let (pos, id) = s.g.quest_target()?;
        let n = s.g.npcs.iter().find(|n| n.id == id)?;
        (n.pos == pos).then_some(n.kind)
    };
    talk_to(&mut s, NpcKind::Tomas)?;
    check!(
        kind_of(&s) == Some(NpcKind::Elsie),
        "with the letter, guidance should point at Elsie: {:?}",
        kind_of(&s)
    );
    talk_to(&mut s, NpcKind::Elsie)?;
    check!(
        kind_of(&s) == Some(NpcKind::Tomas),
        "with the reply, guidance should point back at Tomas: {:?}",
        kind_of(&s)
    );
    s.g.settings.display.quest_guidance = false;
    check!(
        s.g.quest_target().is_none(),
        "Quest guidance off still points"
    );
    s.g.settings.display.quest_guidance = true;
    talk_to(&mut s, NpcKind::Tomas)?;
    check!(
        s.g.quest_target().is_none(),
        "a finished quest still points"
    );
    // Gathering steps point at what drops the items, then at who wants them.
    s.g.quests.goblin_truce = QuestStatus::InProgress;
    check!(
        kind_of(&s) == Some(NpcKind::Goblin),
        "not pointing at goblins"
    );
    s.give(ItemId::GoblinMail, 3);
    check!(
        kind_of(&s) == Some(NpcKind::Grubfoot),
        "not pointing at Grubfoot"
    );
    let items = crate::ui::help::quest_items(crate::quests::QuestId::GoblinTruce);
    check!(
        items == [(ItemId::GoblinMail, 3)],
        "checklist wrong: {items:?}"
    );
    Ok(())
}

fn map_icons_mark_services_and_quests() -> Outcome {
    use driftmoor_core::map_icons::{IconKind, quest_icons, search, world_icons};
    let mut s = Sim::new();
    let icons = world_icons(&s.g.world);
    let count = |k: IconKind| icons.iter().filter(|i| i.kind == k).count();
    let counts: Vec<_> = IconKind::ALL.iter().map(|&k| (k, count(k))).collect();
    eprintln!("map icons: {counts:?}");
    for k in [
        IconKind::Bank,
        IconKind::Shop,
        IconKind::Altar,
        IconKind::Anvil,
        IconKind::Furnace,
        IconKind::Range,
        IconKind::Transport,
        IconKind::Dungeon,
        IconKind::Water,
    ] {
        check!(count(k) > 0, "no {k:?} icons: {counts:?}");
    }
    // A bank's booths share one icon.
    for a in icons.iter().filter(|i| i.kind == IconKind::Bank) {
        let close = (icons.iter())
            .filter(|b| b.kind == IconKind::Bank && b.pos != a.pos)
            .any(|b| (a.pos.x - b.pos.x).abs().max((a.pos.y - b.pos.y).abs()) <= 8);
        check!(!close, "two bank icons at {:?}", a.pos);
    }
    // Quest starts follow the quest's progress.
    let tomas = |s: &Sim| {
        quest_icons(s.g.npcs.iter().map(|n| (n.kind, n.pos)), &s.g.quests)
            .into_iter()
            .find(|i| i.name == "Star-Crossed Letters")
            .and_then(|i| i.quest)
    };
    check!(
        tomas(&s) == Some(QuestStatus::NotStarted),
        "no quest-start icon: {:?}",
        tomas(&s)
    );
    talk_to(&mut s, NpcKind::Tomas)?;
    check!(
        tomas(&s) == Some(QuestStatus::InProgress),
        "the icon did not change"
    );
    // Search finds places by part of their name, any case.
    let found = search(&s.g.world, &icons, "MILLB", 8);
    check!(
        found.first().is_some_and(|(n, _)| n == "Millbrook"),
        "search for MILLB: {found:?}"
    );
    check!(
        search(&s.g.world, &icons, "  ", 8).is_empty(),
        "blank search matched"
    );
    Ok(())
}

fn route_guide_leads_to_the_goal() -> Outcome {
    let mut s = Sim::new();
    let start = s.g.player_pos;
    // Somewhere a long walk away: a town label far from the start.
    let far = (s.g.world.labels.iter())
        .filter(|l| l.pos.y < crate::types::SURFACE_H)
        .map(|l| l.pos)
        .filter(|p| start.manhattan_distance(*p) > 150)
        // Not inside a building, whose door would have to be opened on the way.
        .filter(|p| {
            !matches!(
                s.g.world.get_terrain(*p),
                crate::world::Terrain::WoodFloor | crate::world::Terrain::StoneFloor
            )
        })
        .find(|p| s.g.world.is_tile_walkable(*p))
        .ok_or("no far walkable label")?;
    s.act(Command::SetRoute(Some(far)));
    check!(!s.g.route.is_empty(), "no route planned to {far:?}");
    let first = s.g.route.len();
    check!(first > 100, "a route of only {first} tiles");
    check!(
        s.g.route
            .last()
            .is_some_and(|g| g.manhattan_distance(far) <= 2),
        "the route does not end at the goal"
    );
    // Walking along it eats the route up, and arriving clears it.
    for _ in 0..4000 {
        if s.g.route.is_empty() {
            break;
        }
        let next = s.g.route[s.g.route.len().min(20) - 1];
        s.act(Command::WalkHere(next));
        s.tick(6);
    }
    check!(
        s.g.route.is_empty(),
        "the route never finished: {} left",
        s.g.route.len()
    );
    check!(
        s.g.player_pos.manhattan_distance(far) <= 3,
        "the walk ended at {:?}, not {far:?}",
        s.g.player_pos
    );
    check!(s.log_has("end of your route"), "no arrival message");
    s.act(Command::SetRoute(Some(start)));
    check!(!s.g.route.is_empty(), "no route back");
    s.act(Command::SetRoute(None));
    check!(s.g.route.is_empty(), "Clear route left dots");
    Ok(())
}

/// The bank's Note switch: unstackable items come out as one stack of notes that can't be
/// eaten, worn or used, and a deposit or a booth turns them back into items.
/// https://oldschool.runescape.wiki/w/Bank_note
fn bank_notes_withdraw_as_one_stack() -> Outcome {
    use crate::types::EquipSlot;
    let mut s = Sim::new();
    let (booth, bpos) = s.obj(ObjectKind::BankBooth)?;
    s.tp_next_to(bpos)?;
    s.g.inventory = crate::items::Inventory::default();
    s.g.bank = vec![
        ItemStack {
            id: ItemId::Shrimps,
            amount: 40,
            noted: false,
        },
        ItemStack {
            id: ItemId::BronzeSword,
            amount: 2,
            noted: false,
        },
        ItemStack {
            id: ItemId::Coins,
            amount: 100,
            noted: false,
        },
    ];
    let line = |s: &Sim, id| {
        s.g.bank
            .iter()
            .position(|l| l.id == id)
            .unwrap_or(usize::MAX)
    };
    s.g.ui.bank_open = true;
    s.act(Command::ToggleBankNoted);
    check!(
        s.g.settings.bank_withdraw_noted,
        "the Note switch didn't turn on"
    );
    s.act(Command::WithdrawBankIndex(
        line(&s, ItemId::Shrimps),
        u32::MAX,
    ));
    let held: Vec<ItemStack> = s.g.inventory.slots.iter().flatten().copied().collect();
    check!(
        held == vec![ItemStack {
            id: ItemId::Shrimps,
            amount: 40,
            noted: true
        }],
        "40 shrimps didn't come out as one stack of notes: {held:?}"
    );
    check!(s.count(ItemId::Shrimps) == 0, "notes count as shrimps");
    // Each withdrawal joins the same note stack; coins have no note and come as coins.
    s.act(Command::WithdrawBankIndex(line(&s, ItemId::BronzeSword), 1));
    s.act(Command::WithdrawBankIndex(line(&s, ItemId::BronzeSword), 1));
    s.act(Command::WithdrawBankIndex(
        line(&s, ItemId::Coins),
        u32::MAX,
    ));
    check!(
        s.g.inventory.count_noted(ItemId::BronzeSword) == 2 && s.g.inventory.free_slots() == 25,
        "two sword notes didn't share a slot: {:?}",
        s.g.inventory.slots.iter().flatten().collect::<Vec<_>>()
    );
    check!(s.count(ItemId::Coins) == 100, "coins came out as notes");
    // Notes can't be eaten, worn or used on another item.
    s.g.player_hp = 3;
    let shrimp = s.slot(ItemId::Shrimps)?;
    let sword = s.slot(ItemId::BronzeSword)?;
    s.act(Command::UseInventorySlot(shrimp));
    check!(
        s.g.player_hp == 3 && s.g.inventory.count_noted(ItemId::Shrimps) == 40,
        "a shrimp note was eaten"
    );
    let wielded = s.g.equipment.worn.get(&EquipSlot::Weapon).copied();
    s.act(Command::UseInventorySlot(sword));
    check!(
        s.g.equipment.worn.get(&EquipSlot::Weapon).copied() == wielded
            && s.g.inventory.count_noted(ItemId::BronzeSword) == 2,
        "a sword note was wielded"
    );
    s.act(Command::UseItemOn(shrimp, sword));
    check!(
        s.g.inventory.count_noted(ItemId::BronzeSword) == 2,
        "a note was used on another"
    );
    // Depositing turns notes back into items in the bank.
    s.act(Command::DepositInventorySlot(shrimp, u32::MAX));
    check!(
        s.g.bank.iter().any(|l| *l
            == ItemStack {
                id: ItemId::Shrimps,
                amount: 40,
                noted: false
            }),
        "the deposited notes aren't 40 shrimps in the bank: {:?}",
        s.g.bank
    );
    // Using notes on a booth swaps them back too.
    s.g.ui.bank_open = false;
    s.act(Command::UseItemOnObject(sword, booth));
    s.tick(3);
    check!(
        s.count(ItemId::BronzeSword) == 2 && s.g.inventory.count_noted(ItemId::BronzeSword) == 0,
        "the booth didn't swap the sword notes back"
    );
    // The switch and any notes carried are kept with the character.
    s.act(Command::WithdrawBankIndex(
        line(&s, ItemId::Shrimps),
        u32::MAX,
    ));
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        s.g.settings.bank_withdraw_noted,
        "the Note switch was lost on load"
    );
    check!(
        s.g.inventory.count_noted(ItemId::Shrimps) == 40,
        "the shrimp notes were lost on load"
    );
    // Back on Item, withdrawals are items again.
    s.act(Command::DepositAll);
    s.act(Command::ToggleBankNoted);
    s.act(Command::WithdrawBankIndex(line(&s, ItemId::Shrimps), 3));
    check!(
        s.count(ItemId::Shrimps) == 3 && s.g.inventory.free_slots() == 25,
        "Item mode didn't withdraw 3 shrimps"
    );
    Ok(())
}

/// The Trading Post buys anything by name: search finds an item the player has never
/// held, the quantity and price are set on the buy screen, and the whole cost is set aside.
/// The market's bots sell at the guide price, so a buy 5% over it fills and pays the
/// difference back, and a lowball never fills (OSRS: Grand Exchange buy offers).
fn trading_post_buys_anything_by_search() -> Outcome {
    use crate::ui::market::MarketField;
    let mut s = Sim::new();
    let item = ItemId::StarmetalScimitar;
    check!(s.count(item) == 0, "already had a scimitar");
    s.give(ItemId::Coins, 100_000);
    let start = s.count(ItemId::Coins);
    s.g.ui.market_open = true;
    let buy = &mut s.g.ui.market_buy;
    buy.open = true;
    buy.search = Some("starmetal sc".to_string());
    // Enter takes the first match, at one for the guide price.
    buy.enter();
    let each = guide(item);
    let d = buy.draft.ok_or("Enter didn't pick an item")?;
    check!(
        d.item == item && d.quantity == 1 && d.price == each,
        "search set up {d:?}"
    );
    // Type a quantity, then +5% on the price.
    buy.entry = Some((MarketField::Quantity, "3".to_string()));
    buy.enter();
    let d = buy.draft.as_mut().ok_or("draft lost")?;
    d.step_price(true);
    let d = *d;
    check!(
        d.quantity == 3 && d.price == each + each / 20,
        "quantity/price not set: {d:?}"
    );
    s.act(Command::MarketPlaceBuy(d.item, d.quantity, d.price));
    check!(
        s.count(ItemId::Coins) == start - 3 * d.price,
        "offer set aside {} coins, not {}",
        start - s.count(ItemId::Coins),
        3 * d.price
    );
    check!(
        s.until(200, |g| g.market.offers[0].quantity_filled == 3),
        "a buy over the guide price never filled"
    );
    s.act(Command::MarketCollectSlot(0));
    check!(
        s.count(item) == 3 && s.count(ItemId::Coins) == start - 3 * each,
        "collected {} scimitars and {} coins; the overpay should come back",
        s.count(item),
        s.count(ItemId::Coins)
    );
    // A lowball (half the guide price) sits unfilled; aborting refunds all of it.
    let coins = s.count(ItemId::Coins);
    let low = guide(ItemId::BigBones) / 2;
    s.act(Command::MarketPlaceBuy(ItemId::BigBones, 10, low));
    check!(
        s.count(ItemId::Coins) == coins - 10 * low,
        "lowball not placed"
    );
    s.tick(300);
    check!(
        s.g.market.offers.first().map(|o| o.quantity_filled) == Some(0),
        "a buy at half the guide price filled"
    );
    s.act(Command::MarketAbortSlot(0));
    check!(
        s.count(ItemId::Coins) == coins,
        "abort didn't refund the lowball"
    );
    // Coins and quest items aren't for sale.
    check!(
        driftmoor_core::buy_offer::search("coins", 5).is_empty(),
        "search offers coins"
    );
    Ok(())
}

/// Blightlands PKers only fight players within the Blightlands level of their own combat
/// level, both ways: far out of range, neither side can attack; level-matched, they can.
/// https://oldschool.runescape.wiki/w/Wilderness#Wilderness_levels
fn pkers_respect_combat_range() -> Outcome {
    let mut s = Sim::new();
    for k in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
        Skill::Prayer,
        Skill::Ranged,
        Skill::Magic,
    ] {
        s.set_level(k, 99);
    }
    let (bid, bpos, bot_cb) =
        s.g.bots
            .iter()
            .find(|b| matches!(b.role, crate::bots::BotRole::BlightPker))
            .map(|b| (b.id, b.pos, b.skills.combat_level()))
            .ok_or("no PKer")?;
    let gap = s.g.skills.combat_level() - bot_cb;
    check!(
        gap > 56,
        "test needs a gap past the deepest level, got {gap}"
    );
    s.tp_next_to(bpos)?;
    let hp = s.g.player_hp;
    check!(
        !s.until(40, |g| g.player_hp < hp),
        "a PKer {gap} combat levels away attacked at Blightlands level {}",
        s.g.world.blight_level(s.g.player_pos)
    );
    s.act(Command::AttackBot(bid));
    s.tick(2);
    check!(
        s.log_has("level difference is too great"),
        "the player attacked a bot out of combat range"
    );
    // Level-matched, the same PKer hunts the player down.
    s.match_bot(bid);
    for k in [Skill::Prayer, Skill::Ranged, Skill::Magic] {
        s.set_level(k, 1);
    }
    let bpos =
        s.g.bots
            .iter()
            .find(|b| b.id == bid)
            .ok_or("PKer gone")?
            .pos;
    s.tp_next_to(bpos)?;
    let hp = s.g.player_hp;
    check!(
        s.until(60, |g| g.player_hp < hp),
        "a level-matched PKer ignored the player"
    );
    Ok(())
}

/// No random events in boss lairs or minigame areas, and a visitor who follows the player
/// into one leaves.
/// https://oldschool.runescape.wiki/w/Random_events#Locations_without_random_events
fn no_random_events_in_boss_lairs() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let home = s.g.player_pos;
    let lair =
        s.g.npcs
            .iter()
            .find(|n| n.kind.is_boss())
            .map(|n| n.spawn_pos)
            .ok_or("no boss")?;
    let event_since = |g: &GameState, n: usize| {
        g.chat_log
            .iter()
            .skip(n)
            .any(|m| m.text.starts_with("Random Event"))
    };
    s.tp(TilePos::new(lair.x, lair.y + 6));
    s.g.random_events.ticks_until_next_roll = 1;
    let n = s.g.chat_log.len();
    s.tick(5);
    check!(
        !event_since(&s.g, n),
        "a random event turned up in a boss lair"
    );
    check!(s.g.visitor.is_none(), "a visitor spawned in a boss lair");
    // A visitor met in town leaves when the player walks into the lair.
    s.tp(home);
    s.g.random_events.ticks_until_next_roll = 1;
    check!(
        s.until(5, |g| g.visitor.is_some()),
        "no random event in town"
    );
    s.tp(TilePos::new(lair.x, lair.y + 6));
    s.tick(1);
    check!(
        s.g.visitor.is_none(),
        "the visitor followed the player into a boss lair"
    );
    Ok(())
}

/// Run energy doesn't come back while crossing an agility obstacle.
/// https://oldschool.runescape.wiki/w/Energy
fn no_run_energy_on_obstacles() -> Outcome {
    let mut s = Sim::new();
    let (id, pos) = s.obj(ObjectKind::AgilityLogBalance)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(id));
    check!(
        s.until(10, |g| g.agility_ticks > 0),
        "never started crossing the log"
    );
    s.g.run_energy = 5000;
    let mut ticks = 0;
    while s.g.agility_ticks > 0 && ticks < 10 {
        s.tick(1);
        ticks += 1;
        if s.g.agility_ticks > 0 {
            check!(
                s.g.run_energy == 5000,
                "run energy went to {} on the obstacle",
                s.g.run_energy
            );
        }
    }
    check!(ticks >= 3, "the crossing took only {ticks} ticks");
    s.tick(2);
    check!(
        s.g.run_energy > 5000,
        "run energy didn't come back after the log"
    );
    Ok(())
}

/// The bank's X amount: Withdraw-X and Deposit-X ask for a number ("2k" is 2,000), which is
/// remembered as the last X, kept with the character, and offered as Withdraw-n after.
/// https://oldschool.runescape.wiki/w/Bank#Withdrawals
fn bank_x_amounts() -> Outcome {
    use crate::sim::command::BankX;
    let mut s = Sim::new();
    let (_, bpos) = s.obj(ObjectKind::BankBooth)?;
    s.tp_next_to(bpos)?;
    s.g.inventory = crate::items::Inventory::default();
    s.g.bank = vec![
        ItemStack {
            id: ItemId::Coins,
            amount: 5000,
            noted: false,
        },
        ItemStack {
            id: ItemId::Logs,
            amount: 30,
            noted: false,
        },
    ];
    s.g.ui.bank_open = true;
    s.act(Command::BankAskX(BankX::Withdraw(0)));
    check!(
        s.g.ui.bank_x == Some((BankX::Withdraw(0), String::new())),
        "no X prompt opened"
    );
    let typed = driftmoor_core::buy_offer::parse_amount("2k");
    check!(typed == Some(2000), "2k didn't read as 2,000: {typed:?}");
    s.act(Command::BankEnterX(BankX::Withdraw(0), 2000));
    check!(s.g.ui.bank_x.is_none(), "the prompt stayed open");
    check!(
        s.count(ItemId::Coins) == 2000,
        "Withdraw-X 2k took {} coins",
        s.count(ItemId::Coins)
    );
    check!(
        s.g.bank[0].amount == 3000,
        "the bank kept {} coins",
        s.g.bank[0].amount
    );
    check!(
        s.g.settings.bank_last_x == 2000,
        "the X amount wasn't remembered"
    );
    // Deposit-X: 7 logs out with Withdraw-X, then 3 back with Deposit-X.
    s.act(Command::BankEnterX(BankX::Withdraw(1), 7));
    check!(
        s.count(ItemId::Logs) == 7,
        "Withdraw-X 7 took {} logs",
        s.count(ItemId::Logs)
    );
    let logs = s.slot(ItemId::Logs)?;
    s.act(Command::BankEnterX(BankX::Deposit(logs), 3));
    check!(
        s.count(ItemId::Logs) == 4,
        "Deposit-X 3 left {} logs",
        s.count(ItemId::Logs)
    );
    check!(
        s.g.settings.bank_last_x == 3,
        "the last X isn't the newest amount"
    );
    // The X button: left-clicks then move the last X.
    s.act(Command::BankEnterX(BankX::LeftClick, 5));
    check!(
        s.g.ui.bank_quantity == crate::ui::BANK_LAST_X && s.g.ui.bank_amount(&s.g.settings) == 5,
        "the X button doesn't move the last X"
    );
    // Withdraw-All with 28 free slots and 30 logs moves 28.
    s.act(Command::DepositAll);
    s.act(Command::WithdrawBankIndex(1, u32::MAX));
    check!(
        s.count(ItemId::Logs) == 28,
        "Withdraw-All moved {} logs",
        s.count(ItemId::Logs)
    );
    // The last X is kept with the character.
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(s.g.settings.bank_last_x == 5, "the last X was lost on load");
    Ok(())
}

/// Fishing spots are moving water beside a walkable shore, fished from the land.
/// https://oldschool.runescape.wiki/w/Fishing_spot
fn fishing_spots_sit_on_water() -> Outcome {
    let s = Sim::new();
    let w = &s.g.world;
    let spots: Vec<TilePos> = w
        .objects
        .iter()
        .filter(|o| o.kind == ObjectKind::FishingSpotNet)
        .map(|o| o.pos)
        .collect();
    check!(spots.len() >= 20, "only {} fishing spots", spots.len());
    for p in spots {
        check!(
            w.get_terrain(p) == crate::world::Terrain::Water,
            "the spot at {p:?} sits on {:?}",
            w.get_terrain(p)
        );
        check!(
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| w.is_tile_walkable(TilePos::new(p.x + dx, p.y + dy))),
            "no shore to fish the spot at {p:?} from"
        );
    }
    Ok(())
}

/// A monster's health bar shows only in combat, not whenever its HP is below max (#53).
fn npc_hp_bar_only_in_combat() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, pos) = s.npc(NpcKind::Goblin)?;
    let idx =
        s.g.npcs
            .iter()
            .position(|n| n.id == id)
            .ok_or("no goblin")?;
    s.g.npcs[idx].current_hp = s.g.npcs[idx].kind.stats().max_hp - 1;
    s.tick(1);
    check!(
        !s.g.npcs[idx].shows_hp_bar(),
        "a hurt goblin out of combat shows its health bar"
    );
    s.tp_next_to(pos)?;
    s.act(Command::AttackNpc(id));
    let mut seen = false;
    for _ in 0..20 {
        s.g.npcs[idx].current_hp = s.g.npcs[idx].current_hp.max(2);
        s.tick(1);
        if !s.g.npcs[idx].hitsplats.is_empty() {
            seen = true;
            break;
        }
    }
    check!(seen, "the goblin was never hit");
    check!(
        s.g.npcs[idx].shows_hp_bar(),
        "no health bar on a goblin being hit"
    );
    // Walk off: the fight ends and the bar fades though its HP is still down.
    s.act(Command::ToggleAutoRetaliate);
    s.g.pending_interaction = None;
    s.g.fighting = None;
    s.g.npcs[idx].target_player = false;
    s.g.npcs[idx].current_hp = 1;
    s.tick(20);
    check!(
        !s.g.npcs[idx].shows_hp_bar(),
        "the goblin's health bar stayed up after the fight"
    );
    Ok(())
}

/// The Display page's "Game client layout": Fixed (the default) or Resizable, saved with
/// the character. https://oldschool.runescape.wiki/w/Update:Resizable_Mode
fn client_layout_switches_and_is_saved() -> Outcome {
    use driftmoor_core::settings::ClientLayout;
    let mut s = Sim::new();
    check!(
        s.g.settings.display.layout == ClientLayout::Fixed,
        "a new character doesn't start in Fixed"
    );
    s.act(Command::SetClientLayout(ClientLayout::Resizable));
    check!(
        s.g.settings.display.layout == ClientLayout::Resizable,
        "choosing Resizable didn't change the layout"
    );
    let json = driftmoor_core::save::to_json(&s.g.save_data())?;
    let data = driftmoor_core::save::from_json(&json)?;
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        s.g.settings.display.layout == ClientLayout::Resizable,
        "the layout was lost on load"
    );
    s.act(Command::SetClientLayout(ClientLayout::Fixed));
    check!(
        s.g.settings.display.layout == ClientLayout::Fixed,
        "choosing Fixed didn't put the fixed frame back"
    );
    Ok(())
}

/// Modify offer changes an open Trading Post offer's quantity and price without aborting it:
/// a buy gets its unfilled coins back and sets the new cost aside, a sell returns the items it
/// no longer offers, and Collect on an unfilled offer leaves it alone (OSRS: Modify Offer,
/// Poll 84, Jun 2025) (#59).
fn trading_post_modify_offer() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Coins, 100_000);
    let coins = s.count(ItemId::Coins);
    let bones = ItemId::BigBones;
    let low = guide(bones) / 2;
    s.act(Command::MarketPlaceBuy(bones, 10, low));
    s.tick(100);
    // Clicking an unfilled offer collects nothing and keeps it.
    s.act(Command::MarketCollectSlot(0));
    check!(
        s.g.market
            .offers
            .first()
            .map(|o| (o.quantity_filled, o.quantity_total))
            == Some((0, 10)),
        "a click on a fresh offer changed it: {:?}",
        s.g.market.offers.first()
    );
    // Modify opens the setup screen on the offer, with what is left and its price.
    s.act(Command::MarketOpenModify(0));
    let d = s.g.ui.market_buy.draft.ok_or("Modify opened no offer")?;
    check!(
        s.g.ui.market_buy.open && (d.item, d.quantity, d.price) == (bones, 10, low),
        "Modify set up {d:?}"
    );
    // Fewer at a price over the guide: the old coins come back, the new cost is set aside.
    let high = guide(bones) * 2;
    s.act(Command::MarketModifySlot(0, 4, high));
    check!(
        s.count(ItemId::Coins) == coins - 4 * high,
        "modify left {} coins, not {}",
        s.count(ItemId::Coins),
        coins - 4 * high
    );
    check!(
        s.g.market.offers.len() == 1 && s.g.market.offers[0].price_each == high,
        "the offer wasn't modified in place: {:?}",
        s.g.market.offers
    );
    check!(
        s.until(300, |g| g.market.offers[0].quantity_filled == 4),
        "the modified offer never filled"
    );
    s.act(Command::MarketCollectSlot(0));
    check!(
        s.count(bones) == 4 && s.count(ItemId::Coins) == coins - 4 * guide(bones),
        "collected {} bones and {} coins",
        s.count(bones),
        s.count(ItemId::Coins)
    );
    check!(s.g.market.offers.is_empty(), "the finished offer stayed");
    // A modify the coins can't pay for changes nothing.
    let before = s.count(ItemId::Coins);
    s.act(Command::MarketPlaceBuy(bones, 1, low));
    s.act(Command::MarketModifySlot(0, 1_000, 1_000));
    check!(
        s.count(ItemId::Coins) == before - low && s.g.market.offers[0].quantity_total == 1,
        "an unaffordable modify went through"
    );
    s.act(Command::MarketAbortSlot(0));
    // A sell offer: offering fewer gives the rest back.
    s.act(Command::MarketPlaceSell(bones));
    check!(s.count(bones) == 0, "the sell offer didn't take the bones");
    s.act(Command::MarketModifySlot(0, 1, guide(bones) * 10));
    check!(
        s.count(bones) == 3 && s.g.market.offers[0].quantity_total == 1,
        "modifying the sell offer returned {} bones",
        s.count(bones)
    );
    Ok(())
}

fn chat_public_and_trade_modes() -> Outcome {
    use driftmoor_core::settings::{PublicFilter, TradeFilter};
    let mut s = Sim::new();
    let me = s.g.profile.clone();
    let name = s.g.bots[0].name;
    {
        let GameState { bots, chat_log, .. } = &mut s.g;
        bots[0].say("anyone up for a fight?", chat_log, false);
        bots[0].say("selling oak logs 20 ea", chat_log, true);
    }
    s.tick(1);
    let line = |s: &Sim, trade: bool| {
        (s.g.chat_log.iter().rev())
            .find(|m| m.sender.as_deref() == Some(name) && m.is_trade == trade)
            .cloned()
            .expect("the bot's line")
    };
    let (public, offer) = (line(&s, false), line(&s, true));
    let shows = |s: &Sim, tab, m| s.g.settings.chat_shows(tab, m, &me);
    check!(
        shows(&s, ChatFilter::All, &public) && shows(&s, ChatFilter::Trade, &offer),
        "public chat and trade offers are not shown by default"
    );
    s.act(Command::CyclePublicFilter);
    check!(
        s.g.settings.public_filter == PublicFilter::Friends,
        "Public did not step to friends"
    );
    check!(
        !shows(&s, ChatFilter::Public, &public),
        "a stranger's line shows on friends"
    );
    check!(
        !s.g.settings.overhead_shows(name),
        "a stranger's overhead shows on friends"
    );
    s.act(Command::ToggleFriend(name.to_string()));
    check!(
        shows(&s, ChatFilter::Public, &public),
        "a friend's line is hidden on friends"
    );
    s.act(Command::CyclePublicFilter);
    s.act(Command::CyclePublicFilter);
    check!(
        s.g.settings.public_filter == PublicFilter::Hide,
        "Public did not reach hide"
    );
    check!(
        !shows(&s, ChatFilter::All, &public) && s.g.settings.overhead_shows(name),
        "hide should keep chat overhead only"
    );
    s.act(Command::CycleTradeFilter);
    s.act(Command::CycleTradeFilter);
    check!(
        s.g.settings.trade_filter == TradeFilter::Off,
        "Trade did not reach off"
    );
    check!(
        !shows(&s, ChatFilter::Trade, &offer),
        "trade offers show with Trade off"
    );
    // The modes and the friend are kept with the character.
    let data = s.g.save_data();
    s.g.start_session(me.clone(), Some(data));
    check!(
        s.g.settings.trade_filter == TradeFilter::Off
            && s.g.settings.public_filter == PublicFilter::Hide
            && s.g.settings.is_friend(name),
        "chat modes or friends were not restored on login"
    );
    Ok(())
}

fn hide_bots_except_your_foe() -> Outcome {
    use driftmoor_core::settings::NameLabels;
    let mut s = Sim::new();
    let (id, tile, name) = (s.g.bots[0].id, s.g.bots[0].pos, s.g.bots[0].name);
    let menu = |s: &Sim| crate::input::menus::labels_at(&s.g, tile, false);
    let trade = format!("Trade with {name}");
    check!(
        menu(&s).contains(&trade),
        "no Trade with on the bot: {:?}",
        menu(&s)
    );
    check!(
        menu(&s).contains(&format!("Add friend {name}")),
        "no Add friend: {:?}",
        menu(&s)
    );
    s.act(Command::ToggleFriend(name.to_string()));
    check!(
        menu(&s).contains(&format!("Remove friend {name}")),
        "no Remove friend: {:?}",
        menu(&s)
    );
    // Hidden bots are neither drawn nor clickable.
    s.act(Command::ToggleHideBots);
    check!(s.g.bot_hidden(id), "Hide bots did not hide the bot");
    check!(
        !menu(&s).contains(&trade),
        "a hidden bot still has a menu: {:?}",
        menu(&s)
    );
    // ...except one fighting the player.
    s.g.fighting = Some((PendingInteraction::AttackBot(id), s.g.tick_count));
    check!(!s.g.bot_hidden(id), "the bot fighting you was hidden");
    check!(
        menu(&s).contains(&trade),
        "the bot fighting you has no menu"
    );
    s.tick(crate::sim::opponent::OPPONENT_SHOW_TICKS as u32 + 2);
    check!(
        s.g.bot_hidden(id),
        "the bot stayed shown after the fight ended"
    );
    // Name labels: off, friends, all.
    check!(
        s.g.settings.bot_names == NameLabels::Off,
        "bot names are on by default"
    );
    s.act(Command::CycleBotNames);
    check!(
        s.g.settings.bot_names == NameLabels::Friends
            && s.g.settings.bot_names.names(s.g.settings.is_friend(name))
            && !s.g.settings.bot_names.names(false),
        "Friends mode does not name only friends"
    );
    s.act(Command::CycleBotNames);
    check!(
        s.g.settings.bot_names == NameLabels::All,
        "names did not step to all"
    );
    Ok(())
}

fn tile_outlines_and_destination_colour() -> Outcome {
    use driftmoor_core::settings::{DisplayToggle, TileColour};
    let mut s = Sim::new();
    let d = s.g.settings.display;
    check!(
        !d.hovered_tile && !d.true_tile,
        "tile outlines are on by default"
    );
    s.act(Command::ToggleDisplay(DisplayToggle::HoveredTile));
    s.act(Command::ToggleDisplay(DisplayToggle::TrueTile));
    s.act(Command::CycleDestinationColour);
    let d = s.g.settings.display;
    check!(
        d.hovered_tile && d.true_tile,
        "the outlines did not switch on"
    );
    check!(
        d.destination_colour == TileColour::Red,
        "the colour did not step: {:?}",
        d.destination_colour
    );
    let data = s.g.save_data();
    let me = s.g.profile.clone();
    s.g.start_session(me, Some(data));
    check!(s.g.settings.display == d, "tile options were not kept");
    Ok(())
}

/// The axe and pickaxe drawn in the hands are the ones the chop and mine rules use: the
/// best one carried that the player has the level for. https://oldschool.runescape.wiki/w/Axe
fn held_tool_matches_the_one_used() -> Outcome {
    let mut s = Sim::new();
    s.g.inventory = crate::items::Inventory::default();
    check!(
        s.g.tool_in_use(Skill::Woodcutting).is_none(),
        "an axe in use with none carried"
    );
    s.give(ItemId::BronzeAxe, 1);
    s.give(ItemId::StarmetalAxe, 1);
    s.give(ItemId::StarmetalPickaxe, 1);
    s.set_level(Skill::Woodcutting, 1);
    check!(
        s.g.tool_in_use(Skill::Woodcutting) == Some(ItemId::BronzeAxe),
        "a starmetal axe used below its level"
    );
    check!(
        s.g.tool_in_use(Skill::Mining).is_none(),
        "a starmetal pickaxe used below its level"
    );
    s.set_level(Skill::Woodcutting, 41);
    s.set_level(Skill::Mining, 41);
    check!(
        s.g.tool_in_use(Skill::Woodcutting) == Some(ItemId::StarmetalAxe),
        "the better axe isn't the one swung"
    );
    check!(
        s.g.tool_in_use(Skill::Mining) == Some(ItemId::StarmetalPickaxe),
        "the starmetal pickaxe isn't the one swung"
    );
    check!(
        s.g.tool_in_use(Skill::Fishing).is_none(),
        "fishing has no axe or pickaxe"
    );
    Ok(())
}

/// XP is kept to one decimal but shown whole: bones give 4.5 Prayer XP, so the first shows
/// as 4 and the second brings it to 9; the tenths survive a save and reload
/// (OSRS wiki: Experience).
fn xp_keeps_tenths() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Bones, 2);
    let slot = s.slot(ItemId::Bones)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.xp(Skill::Prayer) == 4 && s.g.skills.get_xp_tenths(Skill::Prayer) == 45,
        "one bone gave {} tenths, not 45",
        s.g.skills.get_xp_tenths(Skill::Prayer)
    );
    s.tick(2);
    let slot = s.slot(ItemId::Bones)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        s.xp(Skill::Prayer) == 9,
        "two bones showed {} XP, not 9",
        s.xp(Skill::Prayer)
    );
    s.g.skills.add_xp_tenths(Skill::Prayer, 5);
    let data = s.g.save_data();
    s.g.start_session("Other".to_string(), None);
    s.g.start_session("Player".to_string(), Some(data));
    check!(
        s.g.skills.get_xp_tenths(Skill::Prayer) == 95,
        "the tenths were lost on reload: {}",
        s.g.skills.get_xp_tenths(Skill::Prayer)
    );
    Ok(())
}

/// The spellbook darkens spells the player lacks the level or runes for, a cast uses the
/// runes the book lists, and the filter that hides uncastable spells is kept with the save
/// (https://oldschool.runescape.wiki/w/Standard_spellbook).
fn spellbook_shows_what_you_can_cast() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.start_session("Caster".to_string(), None);
    for id in [ItemId::AirRune, ItemId::MindRune, ItemId::FireRune] {
        let n = s.count(id);
        s.g.inventory.remove_amount(id, n);
    }
    let can = |s: &Sim, spell: CombatSpell| {
        spell.castable(s.g.skills.get_level(Skill::Magic), &s.g.inventory)
    };
    check!(
        !can(&s, CombatSpell::GustBolt),
        "Gust Bolt castable with no runes"
    );
    s.give(ItemId::AirRune, 1);
    check!(
        !can(&s, CombatSpell::GustBolt),
        "Gust Bolt castable without a Mind rune"
    );
    s.give(ItemId::MindRune, 1);
    check!(
        can(&s, CombatSpell::GustBolt),
        "Gust Bolt not castable with its runes"
    );
    for &(id, n) in CombatSpell::FlameBolt.runes() {
        s.give(id, n);
    }
    check!(
        !can(&s, CombatSpell::FlameBolt),
        "Flame Bolt castable below its level"
    );
    s.set_level(Skill::Magic, CombatSpell::FlameBolt.level());
    check!(
        can(&s, CombatSpell::FlameBolt),
        "Flame Bolt not castable with level and runes"
    );
    // A cast takes exactly the runes the book shows.
    s.act(Command::ToggleAutoRetaliate);
    let (cow, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    let before: Vec<u32> = CombatSpell::FlameBolt
        .runes()
        .iter()
        .map(|&(id, _)| s.count(id))
        .collect();
    s.cast(CombatSpell::FlameBolt, cow);
    for (&(id, n), had) in CombatSpell::FlameBolt.runes().iter().zip(before) {
        check!(
            s.count(id) + n == had,
            "Flame Bolt took {} of {id:?}, not {n}",
            had - s.count(id)
        );
    }
    check!(
        !can(&s, CombatSpell::FlameBolt),
        "Flame Bolt still castable after using its runes"
    );
    // The filter is a saved setting.
    check!(!s.g.settings.spell_filter, "the spell filter starts on");
    s.act(Command::ToggleSpellFilter);
    check!(s.g.settings.spell_filter, "the filter didn't turn on");
    let data = s.g.save_data();
    s.g.start_session("Other".to_string(), None);
    check!(
        !s.g.settings.spell_filter,
        "a new character has the filter on"
    );
    s.g.start_session("Caster".to_string(), Some(data));
    check!(
        s.g.settings.spell_filter,
        "the filter wasn't kept with the save"
    );
    Ok(())
}

/// The nearest door of a house (closed) or a bank (fixed open): (id, doorway tile, side).
fn find_door(s: &Sim, state: DoorState) -> Result<(usize, TilePos, Side), String> {
    let me = s.g.player_pos;
    s.g.world
        .objects
        .iter()
        .filter_map(|o| match o.kind {
            ObjectKind::Door(side, st) if st == state => Some((o.id, o.pos, side)),
            _ => None,
        })
        .min_by_key(|(_, p, _)| p.chebyshev_distance(me))
        .ok_or_else(|| format!("no {state:?} door in the world"))
}

/// Walls stand on tile edges: the tiles along a house's walls are floor you can stand on,
/// and nothing walks, sees or hits across the wall.
/// https://oldschool.runescape.wiki/w/Pathfinding
fn edge_walls_block_but_keep_their_tiles() -> Outcome {
    let s = Sim::new();
    let (_, door, side) = find_door(&s, DoorState::Closed)?;
    let w = &s.g.world;
    // The border tile beside the doorway, along the wall, and the tile outside it.
    let along = match side {
        Side::N | Side::S => TilePos::new(door.x + 1, door.y),
        Side::E | Side::W => TilePos::new(door.x, door.y + 1),
    };
    let outside = side.beyond(along);
    check!(
        w.is_tile_walkable(along),
        "the tile inside the wall at {along:?} is not floor"
    );
    check!(
        w.is_tile_walkable(outside),
        "the tile outside the wall at {outside:?} is blocked"
    );
    check!(
        w.wall_between(along, outside),
        "no wall between {along:?} and {outside:?}"
    );
    check!(!w.can_step(outside, along), "walked through the wall");
    check!(!w.can_step(along, outside), "walked out through the wall");
    check!(!w.has_line_of_sight(outside, along), "saw through the wall");
    check!(!w.melee_reach(outside, along), "reached through the wall");
    // No cutting the corner of the doorway either: from outside the door, diagonally in.
    let door_out = side.beyond(door);
    check!(!w.can_step(door_out, along), "cut the corner of the wall");
    // Inside, the tiles along the wall join up as one room.
    let inner = side.opposite().beyond(along);
    check!(
        w.can_step(along, inner),
        "the border tile is cut off from the room"
    );
    // And the player's route in goes round to the door, never through the wall.
    let path = w.find_path(outside, inner, false);
    check!(path.is_empty(), "a route in with the door shut: {path:?}");
    let path = w.long_route(outside, inner);
    check!(
        path.contains(&door),
        "the route guide doesn't go in by the door: {path:?}"
    );
    Ok(())
}

/// Doors: a closed door blocks the doorway until the player opens it; the player can
/// close it again, it swings shut by itself after 300 seconds, and a bank's door can't be
/// closed. https://oldschool.runescape.wiki/w/Door
fn doors_open_close_and_block() -> Outcome {
    let mut s = Sim::new();
    let (id, door, side) = find_door(&s, DoorState::Closed)?;
    let outside = side.beyond(door);
    s.tp(outside);
    // Shut, the pathfinder won't go through it.
    s.act(Command::WalkHere(door));
    s.tick(5);
    check!(s.g.player_pos != door, "walked through a closed door");
    let state = |s: &Sim| {
        s.g.world
            .objects
            .iter()
            .find(|o| o.id == id)
            .map(|o| o.kind)
    };
    // Open it (Open is its first option), then walk in.
    check!(
        state(&s).is_some_and(|k| k.default_action() == "Open"),
        "a closed door's option is not Open"
    );
    s.tp(outside);
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        state(&s) == Some(ObjectKind::Door(side, DoorState::Open)),
        "the door didn't open: {:?}",
        state(&s)
    );
    s.act(Command::WalkHere(door));
    check!(
        s.until(5, |g| g.player_pos == door),
        "couldn't walk through the open door"
    );
    // Close it behind you, from inside: now you can't walk out.
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        state(&s) == Some(ObjectKind::Door(side, DoorState::Closed)),
        "the door didn't close"
    );
    s.act(Command::WalkHere(outside));
    s.tick(5);
    check!(
        s.g.player_pos != outside,
        "walked out through the closed door"
    );
    // Opened and left alone, it swings shut after 500 ticks.
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        state(&s) == Some(ObjectKind::Door(side, DoorState::Open)),
        "the door didn't open again"
    );
    s.tick(driftmoor_core::walls::DOOR_RESET_TICKS - 10);
    check!(
        state(&s) == Some(ObjectKind::Door(side, DoorState::Open)),
        "the door closed early"
    );
    s.tick(20);
    check!(
        state(&s) == Some(ObjectKind::Door(side, DoorState::Closed)),
        "the door never swung shut"
    );
    check!(
        !s.g.world.can_step(door, outside),
        "a swung-shut door doesn't block"
    );
    // A bank's door stands open for good.
    let (bank_id, bank_door, bank_side) = find_door(&s, DoorState::Fixed)?;
    s.tp(bank_side.beyond(bank_door));
    s.act(Command::InteractObject(bank_id));
    s.tick(2);
    check!(
        s.g.world
            .objects
            .iter()
            .any(|o| o.id == bank_id && o.kind == ObjectKind::Door(bank_side, DoorState::Fixed)),
        "the bank door moved"
    );
    check!(
        s.log_has("can't be closed"),
        "no word that the bank door won't close"
    );
    check!(
        s.g.world.can_step(bank_side.beyond(bank_door), bank_door),
        "the bank's doorway is blocked"
    );
    Ok(())
}

/// Buildings are recorded with their doors (#292): the player walks in by a building's
/// front door, opening it first if it is shut (characters never open doors by walking
/// into them). Checked on the nearest timber house, whose door starts shut, and the
/// nearest door that stands open (a bank, a hall or an older house).
/// https://oldschool.runescape.wiki/w/Door
fn walking_in_by_a_buildings_front_door() -> Outcome {
    let me = Sim::new().g.player_pos;
    let world = &driftmoor_core::world::World::template();
    let door_state = |d: driftmoor_core::buildings::Door| match world.object_at(d.pos)?.kind {
        ObjectKind::Door(side, state) if side == d.side => Some(state),
        _ => None,
    };
    for want in [DoorState::Closed, DoorState::Fixed] {
        let door = (world.buildings.iter())
            .filter_map(|b| b.door())
            .filter(|&d| door_state(d) == Some(want))
            .min_by_key(|d| d.pos.chebyshev_distance(me))
            .ok_or_else(|| format!("no building with a {want:?} front door"))?;
        let id = world.object_at(door.pos).map(|o| o.id).unwrap_or_default();
        let mut s = Sim::new();
        s.tp(door.outside());
        if want == DoorState::Closed {
            s.act(Command::InteractObject(id));
            s.tick(2);
        }
        let inside = door.side.opposite().beyond(door.pos);
        s.act(Command::WalkHere(inside));
        check!(
            s.until(10, |g| g.player_pos == inside),
            "couldn't walk in by the {want:?} door at {:?} (at {:?})",
            door.pos,
            s.g.player_pos
        );
    }
    Ok(())
}

/// Agility shortcuts over, round and through the rock. Below the level the player is told
/// the level they need and stays put; at it they cross to the far end in a few ticks
/// (a walk clicked mid-way waits), get the XP, and can cross back. A climb goes over
/// ground higher than either end.
/// https://oldschool.runescape.wiki/w/Shortcuts
fn agility_shortcuts() -> Outcome {
    use driftmoor_core::shortcuts::{CROSSING_TICKS, SPOTS, ShortcutKind};
    let mut s = Sim::new();
    let placed = s.g.world.shortcuts.clone();
    check!(
        placed.len() == SPOTS.len(),
        "{} of {} shortcuts placed",
        placed.len(),
        SPOTS.len()
    );
    for kind in [
        ShortcutKind::Climb,
        ShortcutKind::Ledge,
        ShortcutKind::Squeeze,
    ] {
        let (i, sc) = placed
            .iter()
            .enumerate()
            .find(|(_, sc)| sc.kind == kind)
            .ok_or(format!("no {kind:?} shortcut"))?;
        let end_obj = |s: &Sim, at: TilePos| {
            s.g.world
                .objects
                .iter()
                .find(|o| o.pos == at && o.kind == ObjectKind::Shortcut(kind, i as u16))
                .map(|o| o.id)
                .ok_or(format!("no {kind:?} object at {at:?}"))
        };
        let [a, b] = sc.ends;
        // Every climb goes up or down a rock face, or over a ridge.
        for c in placed.iter().filter(|c| c.kind == ShortcutKind::Climb) {
            let h = |p: TilePos| s.g.world.height_at(p.x as f32 + 0.5, p.y as f32 + 0.5);
            let [ca, cb] = c.ends;
            let top = c.gap().map(h).fold(f32::MIN, f32::max);
            check!(
                (h(ca) - h(cb)).abs() >= 0.5 || top > h(ca).max(h(cb)) + 0.3,
                "the climb at {ca:?} crosses no height (ends {} and {}, top {top})",
                h(ca),
                h(cb)
            );
        }
        // Too low: told the level, no move, no XP.
        s.set_level(Skill::Agility, sc.level - 1);
        s.tp(a);
        let xp0 = s.xp(Skill::Agility);
        s.act(Command::InteractObject(end_obj(&s, a)?));
        s.tick(3);
        check!(
            s.log_has(&format!("You need an Agility level of {}", sc.level)),
            "no level message for the {kind:?}"
        );
        check!(
            s.g.player_pos == a && s.xp(Skill::Agility) == xp0,
            "crossed the {kind:?} below its level"
        );
        // At the level: across in one go, held there while crossing.
        s.set_level(Skill::Agility, sc.level);
        let xp0 = s.xp(Skill::Agility);
        s.act(Command::InteractObject(end_obj(&s, a)?));
        check!(
            s.until(3, |g| g.player_pos == b),
            "the {kind:?} didn't take the player from {a:?} to {b:?} (at {:?})",
            s.g.player_pos
        );
        check!(
            s.g.agility_ticks > 0 && s.g.action.from.is_some(),
            "the {kind:?} crossing wasn't shown as a crossing"
        );
        s.act(Command::WalkHere(a));
        for _ in 1..CROSSING_TICKS {
            s.tick(1);
            if s.g.agility_ticks > 0 {
                check!(
                    s.g.player_pos == b,
                    "walked off mid-way across the {kind:?}"
                );
            }
        }
        check!(s.xp(Skill::Agility) > xp0, "no Agility XP for the {kind:?}");
        // And back the other way.
        s.tick(3);
        s.tp(b);
        s.act(Command::InteractObject(end_obj(&s, b)?));
        check!(
            s.until(3, |g| g.player_pos == a),
            "couldn't cross the {kind:?} back to {a:?}"
        );
        s.tick(CROSSING_TICKS as u32);
    }
    Ok(())
}

/// The collision grid is kept up as things change, not rebuilt every tick: after a door
/// opens and closes, a gate swings and a tree falls, it matches one built from scratch.
/// https://oldschool.runescape.wiki/w/Pathfinding (#198)
fn collision_grid_follows_doors_gates_and_trees() -> Outcome {
    use driftmoor_core::types::MAP_WIDTH;
    use driftmoor_core::walls::{OBJECT, OBJECT_SIGHT};
    let mut s = Sim::new();
    s.tank();
    let fresh = |s: &Sim, what: &str| -> Outcome {
        let mut w = s.g.world.clone();
        w.rebuild_collision();
        let bad = (0..w.collision.len())
            .find(|&i| w.collision[i] != s.g.world.collision[i])
            .map(|i| TilePos::new(i as i32 % MAP_WIDTH, i as i32 / MAP_WIDTH));
        match bad {
            Some(p) => Err(format!("after {what} the grid is stale at {p:?}")),
            None => Ok(()),
        }
    };
    fresh(&s, "a new game")?;
    // A door: opened, the doorway is open; closed again, shut.
    let (id, door, side) = find_door(&s, DoorState::Closed)?;
    let outside = side.beyond(door);
    s.tp(outside);
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        s.g.world.can_step(outside, door),
        "the opened door still blocks"
    );
    fresh(&s, "opening a door")?;
    s.act(Command::InteractObject(id));
    s.tick(2);
    check!(
        !s.g.world.can_step(outside, door),
        "the closed door lets you through"
    );
    fresh(&s, "closing a door")?;
    // A gate: an open one leaves its tile free; swung shut, it fills it.
    let (gate, at) = s.obj(ObjectKind::GateOpen)?;
    check!(s.g.world.is_tile_walkable(at), "an open gate blocks");
    s.tp_next_to(at)?;
    s.act(Command::InteractObject(gate));
    s.tick(3);
    check!(
        s.g.world.edges_at(at) & (OBJECT | OBJECT_SIGHT) == OBJECT | OBJECT_SIGHT,
        "the closed gate doesn't block"
    );
    fresh(&s, "closing a gate")?;
    // A tree felled: its stump still stands in the way, and the grid hasn't drifted.
    s.set_level(Skill::Woodcutting, 99);
    s.give(ItemId::StarmetalAxe, 1);
    let (tree, pos) = s.obj(ObjectKind::Tree)?;
    s.tp_next_to(pos)?;
    s.act(Command::InteractObject(tree));
    let felled =
        |g: &GameState| (g.world.objects.iter()).any(|o| o.id == tree && o.depleted_ticks > 0);
    check!(s.until(60, felled), "the tree never fell");
    check!(
        !s.g.world.is_tile_walkable(pos),
        "a stump can be walked through"
    );
    fresh(&s, "felling a tree")?;
    // A fire lit and burnt out leaves the grid as it found it.
    let here = s.g.player_pos;
    check!(s.g.world.light_fire(here), "couldn't light a fire");
    fresh(&s, "lighting a fire")?;
    s.tick(200);
    fresh(&s, "a fire burning out")?;
    Ok(())
}

/// Every building has a roof. The one over the player hides while they are inside
/// (selective) and shows again outside; one between the default camera and the player
/// hides too; with "Hide roofs" on, none show.
/// https://oldschool.runescape.wiki/w/Settings (#31, #39, #293)
fn roofs_hide_over_the_player() -> Outcome {
    use driftmoor_core::roofs::RoofStyle;
    use driftmoor_core::settings::DisplayToggle;
    use driftmoor_core::sight::Sight;
    let mut s = Sim::new();
    let buildings = s.g.world.buildings.clone();
    for style in [
        RoofStyle::Gable,
        RoofStyle::Flat,
        RoofStyle::Spire,
        RoofStyle::Keep,
    ] {
        check!(
            buildings.iter().any(|b| b.roof == style),
            "no {style:?} roof in the world"
        );
    }
    check!(
        buildings.len() > 100,
        "only {} buildings in the world",
        buildings.len()
    );
    // A roof's top, a little over a house's walls.
    const TOP: f32 = 4.0;
    // The sight from straight above `p` (only the roof over it can be in the way), and
    // from the game's camera (south-east of the player at the start).
    let overhead = |p: TilePos| {
        let feet = [p.x as f32 + 0.5, 0.0, p.y as f32 + 0.5];
        Sight::new([feet[0], 30.0, feet[2]], feet)
    };
    let camera = |s: &Sim, p: TilePos| {
        let eye = crate::render::camera::eye_offset(s.g.cam_yaw, s.g.cam_pitch, s.g.cam_dist);
        let feet = [p.x as f32 + 0.5, 0.0, p.y as f32 + 0.5];
        Sight::new([feet[0] + eye.x, eye.y, feet[2] + eye.z], feet)
    };
    let (id, door, side) = find_door(&s, DoorState::Closed)?;
    let house = (buildings.iter())
        .find(|b| b.covers(door))
        .ok_or("the house behind the nearest door has no roof")?;
    check!(
        buildings.iter().filter(|b| b.covers(door)).count() == 1,
        "two roofs over one house"
    );
    let outside = side.beyond(door);
    let shown = |s: &Sim, b: &driftmoor_core::buildings::Building| {
        let p = s.g.player_pos;
        b.roof_shown(p, s.g.settings.display.hide_roofs, &overhead(p), TOP)
    };
    s.tp(outside);
    s.tick(1);
    check!(shown(&s, house), "the roof is hidden from outside");
    // Open the door and walk in: the roof over you lifts.
    s.act(Command::InteractObject(id));
    s.tick(2);
    s.act(Command::WalkHere(door));
    check!(s.until(5, |g| g.player_pos == door), "couldn't walk in");
    check!(!shown(&s, house), "the roof shows over the player inside");
    let other = (buildings.iter())
        .find(|b| *b != house && !b.covers(door))
        .ok_or("one building")?;
    check!(shown(&s, other), "another building's roof hid too");
    s.act(Command::WalkHere(outside));
    check!(s.until(5, |g| g.player_pos == outside), "couldn't walk out");
    check!(shown(&s, house), "the roof didn't come back outside");
    // Just outside the house's north-west corner, the default camera looks across it.
    let nw = TilePos::new(house.min.x - 1, house.min.y - 1);
    check!(
        !house.roof_shown(nw, false, &camera(&s, nw), TOP),
        "the roof between the camera and the player still shows"
    );
    let se = TilePos::new(house.max.x + 1, house.max.y + 1);
    check!(
        house.roof_shown(se, false, &camera(&s, se), TOP),
        "a roof behind the player hid"
    );
    // "Hide roofs" on: every roof is hidden, wherever you stand.
    s.act(Command::ToggleDisplay(DisplayToggle::HideRoofs));
    check!(
        buildings.iter().all(|b| !shown(&s, b)),
        "Hide roofs left a roof showing"
    );
    Ok(())
}

/// Upper floors (OSRS planes): a staircase moves you one plane up or down, landing beside
/// it over the same spot of the building; a middle floor's staircase or ladder asks
/// Climb-up or Climb-down; a save made upstairs loads upstairs, and saves from before the
/// tower's floors were rebuilt land at its stairs (#40, #192).
/// https://oldschool.runescape.wiki/w/Staircase
fn upper_floors_climb_one_plane_at_a_time() -> Outcome {
    use driftmoor_core::floors::{ground_of, plane};
    let mut s = Sim::new();
    let stair = |s: &Sim, at: TilePos, p: u8| {
        (s.g.world.climbs.iter())
            .find(|c| ground_of(c.pos) == at && plane(c.pos) == p)
            .copied()
    };
    // Climbs with `cmd`, waiting for the walk and the climb.
    let climb = |s: &mut Sim, cmd: Command, want: u8| -> Outcome {
        s.act(cmd);
        for _ in 0..8 {
            s.tick(1);
            if plane(s.g.player_pos) == want {
                return Ok(());
            }
        }
        Err(format!(
            "never reached plane {want} (on {})",
            plane(s.g.player_pos)
        ))
    };
    let castle = TilePos::new(844, 611);
    let ground = stair(&s, castle, 0).ok_or("no staircase in Millbrook Castle")?;
    check!(
        ground.down.is_none(),
        "the ground-floor staircase goes down"
    );
    s.tp(TilePos::new(840, 613));
    climb(&mut s, Command::InteractObject(ground.object_id), 1)?;
    check!(s.log_has("You climb up."), "no line for climbing up");
    check!(
        ground_of(s.g.player_pos).chebyshev_distance(castle) <= 1,
        "landed away from the stairs: {:?} is over {:?}",
        s.g.player_pos,
        ground_of(s.g.player_pos)
    );
    check!(
        s.g.world.current_region(s.g.player_pos) == "Millbrook Castle, first floor",
        "the first floor is called {}",
        s.g.world.current_region(s.g.player_pos)
    );
    check!(
        s.g.world.is_tile_walkable(s.g.player_pos),
        "landed on a tile you can't stand on"
    );
    // The middle staircase asks which way.
    let mid = stair(&s, castle, 1).ok_or("no staircase on the first floor")?;
    check!(
        mid.up.is_some() && mid.down.is_some(),
        "the middle staircase goes one way"
    );
    s.act(Command::InteractObject(mid.object_id));
    s.tick(2);
    check!(
        plane(s.g.player_pos) == 1,
        "a plain Climb on the middle stairs went somewhere"
    );
    let asks = s.g.ui.context_menu.as_ref().is_some_and(|m| {
        m.options.iter().any(|o| o.label.starts_with("Climb-up"))
            && m.options.iter().any(|o| o.label.starts_with("Climb-down"))
    });
    check!(
        asks,
        "the middle staircase didn't ask Climb-up or Climb-down"
    );
    s.g.ui.context_menu = None;
    climb(&mut s, Command::ClimbUp(mid.object_id), 2)?;
    let top = stair(&s, castle, 2).ok_or("no staircase on the second floor")?;
    check!(top.up.is_none(), "the top staircase goes up");
    climb(&mut s, Command::InteractObject(top.object_id), 1)?;
    // A save made upstairs loads upstairs.
    let pos = s.g.player_pos;
    let json = driftmoor_core::save::to_json(&s.g.save_data())?;
    s.g.start_session(
        "Tester".to_string(),
        Some(driftmoor_core::save::from_json(&json)?),
    );
    check!(
        s.g.player_pos == pos,
        "loaded at {:?}, saved at {:?}",
        s.g.player_pos,
        pos
    );
    climb(&mut s, Command::ClimbDown(mid.object_id), 0)?;
    check!(
        s.g.player_pos.chebyshev_distance(castle) <= 1,
        "climbed down to {:?}, away from the stairs",
        s.g.player_pos
    );
    // The tower: its staircase to the first floor, then a ladder to the top.
    let foot = TilePos::new(1016, 353);
    let stairs = stair(&s, foot, 0).ok_or("no staircase in the tower")?;
    s.tp(TilePos::new(1016, 355));
    climb(&mut s, Command::InteractObject(stairs.object_id), 1)?;
    let ladder = TilePos::new(1016, 368);
    let l1 = stair(&s, ladder, 1).ok_or("no ladder on the tower's first floor")?;
    climb(&mut s, Command::InteractObject(l1.object_id), 2)?;
    let l2 = stair(&s, ladder, 2).ok_or("no ladder on the tower's second floor")?;
    climb(&mut s, Command::ClimbUp(l2.object_id), 3)?;
    check!(
        s.g.world.current_region(s.g.player_pos) == "Tower of Torment, top floor",
        "the top is called {}",
        s.g.world.current_region(s.g.player_pos)
    );
    // A save from before the rebuild, standing in an old floor hall.
    let mut old = s.g.save_data();
    old.version = 15;
    old.pos = TilePos::new(300, 1250);
    let data = driftmoor_core::save::from_json(&driftmoor_core::save::to_json(&old)?)?;
    check!(
        data.pos == TilePos::new(1016, 354),
        "an old tower-floor save loaded at {:?}",
        data.pos
    );
    Ok(())
}

/// Every bank has an unbroken counter: no gap between its booths, a banker behind each
/// booth, and the staff aisle out of the player's reach. You bank across the booths,
/// the open-air banks of the old towns included.
/// https://oldschool.runescape.wiki/w/Bank_booth (#131)
fn bank_counters_are_unbroken() -> Outcome {
    let mut s = Sim::new();
    let w = &s.g.world;
    let booths: std::collections::HashSet<TilePos> = w
        .objects
        .iter()
        .filter(|o| o.kind == ObjectKind::BankBooth)
        .map(|o| o.pos)
        .collect();
    check!(booths.len() > 50, "only {} bank booths", booths.len());
    let seen = crate::worldgen_tests::reach::reachable(w, w.anchor("Millbrook start"));
    let reached = |p: TilePos| seen[crate::types::tile_index(p.x, p.y)];
    let bankers: Vec<TilePos> =
        s.g.npcs
            .iter()
            .filter(|n| n.kind == NpcKind::Banker)
            .map(|n| n.pos)
            .collect();
    for &b in &booths {
        // No one-tile gap you could step through between two booths of a counter.
        for (dx, dy) in [(1, 0), (0, 1)] {
            let gap = TilePos::new(b.x + dx, b.y + dy);
            let other = TilePos::new(b.x + 2 * dx, b.y + 2 * dy);
            check!(
                !(booths.contains(&other) && w.is_tile_walkable(gap) && !booths.contains(&gap)),
                "a gap in the counter at {gap:?}"
            );
        }
        check!(
            bankers.iter().any(|p| p.chebyshev_distance(b) <= 1),
            "no banker behind the booth at {b:?}"
        );
    }
    for &p in &bankers {
        check!(!reached(p), "players can walk behind the counter to {p:?}");
    }
    // The old open-air bank in Edgemere: a booth on every tile of its counter, a banker
    // behind each, and you bank across it.
    let mid = w.anchor("Edgemere bank");
    for dx in -3..=3 {
        let booth = TilePos::new(mid.x + dx, mid.y);
        check!(
            booths.contains(&booth),
            "Edgemere's counter breaks at {booth:?}"
        );
        let staff = TilePos::new(booth.x, booth.y - 1);
        check!(bankers.contains(&staff), "no banker behind {booth:?}");
    }
    let behind_mid = TilePos::new(mid.x, mid.y - 1);
    let (banker, bpos) =
        s.g.npcs
            .iter()
            .find(|n| n.kind == NpcKind::Banker && n.pos == behind_mid)
            .map(|n| (n.id, n.pos))
            .ok_or("no banker in Edgemere")?;
    s.tp(TilePos::new(bpos.x, bpos.y + 2));
    s.act(Command::TalkNpc(banker));
    s.tick(1);
    check!(s.g.ui.bank_open, "can't bank across Edgemere's counter");
    Ok(())
}

/// Slayer as in OSRS: each task kill is worth the monster's Hitpoints in Slayer XP, and a
/// finished task pays Slayer reward points by streak (none for the first four, 5x on every
/// 10th), not bonus XP. https://oldschool.runescape.wiki/w/Slayer
/// https://oldschool.runescape.wiki/w/Slayer_reward_point
fn slayer_xp_is_hitpoints_and_tasks_pay_points() -> Outcome {
    use driftmoor_core::pvm::{SLAYER_POINTS_PER_TASK, SlayerTask};
    let mut s = Sim::new();
    s.tank();
    s.g.pvm.slayer_task = Some(SlayerTask {
        target_kind: NpcKind::Goblin,
        target_name: "Goblin".to_string(),
        remaining: 2,
    });
    s.g.pvm.slayer_streak = 9;
    let hp = NpcKind::Goblin.stats().max_hp;
    let before = s.xp(Skill::Slayer);
    s.kill(NpcKind::Goblin, 400)?;
    check!(
        s.xp(Skill::Slayer) - before == hp,
        "a goblin gave {} Slayer XP, not its {hp} Hitpoints",
        s.xp(Skill::Slayer) - before
    );
    s.kill(NpcKind::Goblin, 400)?;
    check!(
        s.xp(Skill::Slayer) - before == 2 * hp,
        "finishing the task gave bonus Slayer XP ({} in all)",
        s.xp(Skill::Slayer) - before
    );
    check!(s.g.pvm.slayer_task.is_none(), "the task didn't finish");
    check!(
        s.g.pvm.slayer_points == 5 * SLAYER_POINTS_PER_TASK,
        "the 10th task in a row paid {} points",
        s.g.pvm.slayer_points
    );
    check!(s.log_has("Slayer points"), "no message about the points");
    let line = s.g.slayer_line();
    check!(
        line.as_deref() == Some(&*format!("Slayer points: {}", 5 * SLAYER_POINTS_PER_TASK)),
        "between tasks the Slayer line is {line:?}"
    );
    // Points are kept with the character.
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        s.g.pvm.slayer_points == 5 * SLAYER_POINTS_PER_TASK,
        "the points were lost on load"
    );
    Ok(())
}

/// Obelisks send you to a random other obelisk, with no choice; each town lever goes only to
/// the keep in the deep Blightlands, and the keep lever back to either town.
/// https://oldschool.runescape.wiki/w/Wilderness_Obelisk https://oldschool.runescape.wiki/w/Lever
fn obelisks_are_random_and_levers_go_through_the_keep() -> Outcome {
    let mut s = Sim::new();
    let find = |s: &Sim, name: &str| -> Result<usize, String> {
        (s.g.world.stations.iter())
            .position(|st| st.name == name)
            .ok_or(format!("no {name}"))
    };
    let obelisks: Vec<usize> = (0..s.g.world.stations.len())
        .filter(|&i| s.g.world.stations[i].network == "Obelisks")
        .collect();
    check!(obelisks.len() >= 3, "too few obelisks");
    let from = obelisks[0];
    let mut landed = std::collections::BTreeSet::new();
    for seed in 0..12 {
        crate::rng::seed(seed);
        let st = s.g.world.stations[from].clone();
        s.tp(st.arrive);
        s.g.use_station(st.object_id);
        check!(
            s.g.ui.context_menu.is_none(),
            "an obelisk offered a choice of destination"
        );
        let at = (obelisks.iter().copied())
            .find(|&o| s.g.world.stations[o].arrive == s.g.player_pos)
            .ok_or("the obelisk didn't send the player to an obelisk")?;
        check!(at != from, "the obelisk sent the player back to itself");
        landed.insert(at);
    }
    check!(landed.len() >= 2, "every trip landed at the same obelisk");
    check!(
        s.g.last_trip.get("Obelisks").is_none(),
        "an obelisk remembered a last destination"
    );
    // The same seed lands in the same place.
    let trip_with = |s: &mut Sim, seed: u64| {
        crate::rng::seed(seed);
        let st = s.g.world.stations[from].clone();
        s.tp(st.arrive);
        s.g.use_station(st.object_id);
        s.g.player_pos
    };
    check!(
        trip_with(&mut s, 7) == trip_with(&mut s, 7),
        "one seed gave two destinations"
    );
    // Levers: a town lever goes straight to the keep.
    let (edge, arden, keep) = (
        find(&s, "Edgemere lever")?,
        find(&s, "Ardenmoor lever")?,
        find(&s, driftmoor_core::rules::transport::KEEP_LEVER)?,
    );
    let st = s.g.world.stations[edge].clone();
    s.tp(st.arrive);
    s.g.use_station(st.object_id);
    check!(
        s.g.player_pos == s.g.world.stations[keep].arrive,
        "the Edgemere lever didn't go to the keep"
    );
    // Asking a town lever for the other town is refused.
    let st = s.g.world.stations[edge].clone();
    s.tp(st.arrive);
    s.g.travel_from = Some(edge);
    s.act(Command::Travel(arden));
    check!(
        s.g.player_pos == st.arrive && s.log_has("doesn't lead there"),
        "the Edgemere lever went straight to Ardenmoor"
    );
    // The keep lever offers both towns.
    let st = s.g.world.stations[keep].clone();
    s.tp(st.arrive);
    s.g.use_station(st.object_id);
    let menu =
        s.g.ui
            .context_menu
            .take()
            .ok_or("the keep lever gave no choice")?;
    let to: Vec<usize> = (menu.options.iter())
        .filter_map(|o| match o.action {
            Command::Travel(d) => Some(d),
            _ => None,
        })
        .collect();
    check!(
        to.contains(&edge) && to.contains(&arden) && !to.contains(&keep),
        "the keep lever offers {:?}",
        menu.options
            .iter()
            .map(|o| &o.target_name)
            .collect::<Vec<_>>()
    );
    s.act(Command::Travel(arden));
    check!(
        s.g.player_pos == s.g.world.stations[arden].arrive,
        "the keep lever didn't go to Ardenmoor"
    );
    Ok(())
}

/// The essence cavern: no shop sells raw essence; Magus Hollis sends you in once The Sealed
/// Letter is done; any pickaxe (here a wielded one) mines an outcrop at Mining 1 for 5 XP an
/// essence, on and on until the pack is full, and the rock is never used up; the portal
/// brings you back. https://oldschool.runescape.wiki/w/Rune_essence_mine
fn essence_cavern_mining() -> Outcome {
    use driftmoor_core::essence_mine as ess;
    let mut s = Sim::new();
    let sells = |st: &crate::economy::GeneralStore| {
        st.stock
            .iter()
            .chain(&st.base)
            .any(|i| i.id == ItemId::RawEssence)
    };
    check!(
        !s.g.shops
            .iter()
            .chain(std::iter::once(&s.g.shop))
            .any(sells)
            && !s.g.world.shops.iter().any(|d| sells(&d.store)),
        "a shop still sells raw essence"
    );
    talk_to(&mut s, NpcKind::Hollis)?;
    s.tick(5);
    check!(
        s.g.player_pos.y < crate::worldgen::DUNGEON_Y,
        "Hollis sent the player before The Sealed Letter"
    );
    s.g.quests.the_sealed_letter = QuestStatus::Completed;
    talk_to(&mut s, NpcKind::Hollis)?;
    check!(
        s.until(10, |g| g.player_pos == ess::ARRIVE),
        "Hollis didn't send the player to the cavern, at {:?}",
        s.g.player_pos
    );
    // No pickaxe, no essence.
    s.g.inventory.remove_amount(ItemId::BronzePickaxe, 1);
    let (rock, _) = s.obj(ObjectKind::EssenceRock)?;
    s.act(Command::InteractObject(rock));
    check!(
        s.until(30, |g| g.pending_interaction.is_none()) && s.log_has("You need a pickaxe"),
        "mined essence without a pickaxe"
    );
    // A wielded pickaxe does, at Mining 1, until the pack is full.
    s.equip(EquipSlot::Weapon, ItemId::BronzePickaxe, 1);
    check!(s.g.skills.get_level(Skill::Mining) == 1, "not Mining 1");
    let free = s.g.inventory.slots.iter().filter(|x| x.is_none()).count() as u32;
    let xp = s.g.skills.get_xp_tenths(Skill::Mining);
    s.act(Command::InteractObject(rock));
    check!(
        s.until(free * 8 + 40, |g| g.inventory.is_full()
            && g.pending_interaction.is_none()),
        "mining stopped early with {} essence",
        s.count(ItemId::RawEssence)
    );
    check!(
        s.count(ItemId::RawEssence) == free,
        "{} essence for {} free slots",
        s.count(ItemId::RawEssence),
        free
    );
    check!(
        s.g.skills.get_xp_tenths(Skill::Mining) - xp == free * ess::XP_TENTHS,
        "{} tenths of Mining XP for {} essence",
        s.g.skills.get_xp_tenths(Skill::Mining) - xp,
        free
    );
    check!(
        s.log_has("too full to hold any more essence"),
        "no full-pack message"
    );
    check!(
        s.g.world
            .objects
            .iter()
            .any(|o| o.id == rock && o.depleted_ticks == 0),
        "the essence rock ran out"
    );
    let (portal, _) = s.obj(ObjectKind::EssencePortal)?;
    s.act(Command::InteractObject(portal));
    check!(
        s.until(30, |g| g.player_pos == ess::return_spot()),
        "the portal didn't lead back to Hollis, at {:?}",
        s.g.player_pos
    );
    Ok(())
}

/// Orrin's Slayer rewards: Rewards on his menu opens the window; points cancel a task (the
/// streak kept), block a monster he then never assigns, buy items and unlocks, and all of it
/// is saved. https://oldschool.runescape.wiki/w/Slayer_Rewards
fn slayer_rewards_shop() -> Outcome {
    use driftmoor_core::slayer_rewards::{BLOCK_COST, BUY, CANCEL_COST, Unlock};
    let mut s = Sim::new();
    let (id, pos) = s.npc(NpcKind::Orrin)?;
    let labels = crate::input::menus::labels_at(&s.g, pos, false);
    check!(
        labels.contains(&"Rewards Orrin (Slayer Master)".to_string()),
        "no Rewards option on Orrin: {labels:?}"
    );
    s.tp_next_to(pos)?;
    s.act(Command::SlayerRewards(id));
    check!(
        s.until(20, |g| g.ui.slayer_rewards.is_some()),
        "Rewards didn't open the window"
    );
    s.act(Command::CloseSlayerRewards);
    check!(s.g.ui.slayer_rewards.is_none(), "the window didn't close");

    // Earned points, then a task to cancel: 30 points, and the streak stays.
    s.g.pvm.slayer_points = 300;
    s.g.pvm.slayer_streak = 12;
    s.act(Command::SlayerCancelTask);
    check!(
        s.g.pvm.slayer_points == 300,
        "cancelling no task took points"
    );
    talk_to(&mut s, NpcKind::Orrin)?;
    check!(s.g.pvm.slayer_task.is_some(), "Orrin gave no task");
    s.act(Command::SlayerCancelTask);
    check!(
        s.g.pvm.slayer_task.is_none() && s.g.pvm.slayer_points == 300 - CANCEL_COST,
        "cancel left the task or took {} points",
        300 - s.g.pvm.slayer_points
    );
    check!(s.g.pvm.slayer_streak == 12, "cancelling reset the streak");

    // Block the next task: that monster never comes again.
    talk_to(&mut s, NpcKind::Orrin)?;
    let blocked = (s.g.pvm.slayer_task.as_ref().map(|t| t.target_kind)).ok_or("no task")?;
    s.act(Command::SlayerBlockTask);
    let left = 300 - CANCEL_COST - BLOCK_COST;
    check!(
        s.g.pvm.slayer_points == left && s.g.pvm.rewards.blocked == vec![blocked],
        "block cost {} points and blocked {:?}",
        300 - CANCEL_COST - s.g.pvm.slayer_points,
        s.g.pvm.rewards.blocked
    );
    for _ in 0..12 {
        talk_to(&mut s, NpcKind::Orrin)?;
        let got = s.g.pvm.slayer_task.as_ref().map(|t| t.target_kind);
        check!(
            got.is_some() && got != Some(blocked),
            "Orrin assigned {got:?}"
        );
        s.g.pvm.slayer_task = None;
    }

    // Buy a tracking gem, and check the task with it.
    s.act(Command::SlayerBuy(0));
    check!(
        s.count(ItemId::TrackingGem) == 1 && s.g.pvm.slayer_points == left - BUY[0].cost,
        "the gem wasn't bought for {} points",
        BUY[0].cost
    );
    let gem = s.slot(ItemId::TrackingGem)?;
    s.act(Command::UseInventorySlot(gem));
    check!(
        s.log_has("Streak: 12"),
        "the gem's check didn't tell the streak"
    );

    // An unlock: tasks half as long again.
    s.act(Command::SlayerUnlock(Unlock::LongerHunts));
    let spent = left - BUY[0].cost - Unlock::LongerHunts.def().cost;
    check!(
        s.g.pvm.rewards.active(Unlock::LongerHunts) && s.g.pvm.slayer_points == spent,
        "Longer Hunts wasn't unlocked"
    );

    // All of it is kept with the character.
    let data = s.g.save_data();
    s.g.start_session("Tester".to_string(), Some(data));
    check!(
        s.g.pvm.slayer_points == spent
            && s.g.pvm.rewards.blocked == vec![blocked]
            && s.g.pvm.rewards.active(Unlock::LongerHunts),
        "the rewards were lost on load: {:?}",
        s.g.pvm.rewards
    );
    Ok(())
}

fn death_and_respawn() -> Outcome {
    let mut s = Sim::new();
    let (_, dragon) = s.npc(NpcKind::Vyrnax)?;
    s.tp_next_to(dragon)?;
    s.g.player_hp = 1;
    s.until(60, |g| {
        g.chat_log
            .iter()
            .any(|m| m.text.contains("the world goes dark"))
    });
    check!(s.log_has("the world goes dark"), "player didn't die");
    check!(s.until(10, respawned), "didn't respawn in Millbrook");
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
    s.g.bank.push(ItemStack {
        id: ItemId::Coins,
        amount: 5000,
        noted: false,
    });
    let coins_in_bank =
        s.g.bank
            .iter()
            .find(|b| b.id == ItemId::Coins)
            .map(|b| b.amount)
            .unwrap_or(0);
    check!(coins_in_bank > 0, "starting bank has no coins");
    let slot = s.slot(ItemId::Coins)?;
    s.act(Command::DepositInventorySlot(slot, u32::MAX));
    check!(s.count(ItemId::Coins) == 0, "deposit didn't remove coins");
    let idx =
        s.g.bank
            .iter()
            .position(|b| b.id == ItemId::Coins)
            .ok_or("coins missing from bank")?;
    let total = s.g.bank[idx].amount;
    s.act(Command::WithdrawBankIndex(idx, u32::MAX));
    check!(
        s.count(ItemId::Coins) == total,
        "stackable withdraw should take the whole stack"
    );
    s.act(Command::DepositAll);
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
    s.act(Command::ShopBuyIndex(idx, 1));
    check!(s.count(ItemId::Knife) == 1, "couldn't buy a knife");
    check!(s.count(ItemId::Coins) < coins, "knife was free");
    let coins = s.count(ItemId::Coins);
    let slot = s.slot(ItemId::Knife)?;
    s.act(Command::ShopSellSlot(slot, 1));
    check!(
        s.count(ItemId::Knife) == 0 && s.count(ItemId::Coins) > coins,
        "couldn't sell the knife back"
    );
    for needed in [
        ItemId::Needle,
        ItemId::VialOfWater,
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
    let price = guide(ItemId::Shrimps);
    s.act(Command::MarketPlaceBuy(ItemId::Shrimps, 10, price));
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
    s.act(Command::MarketCollectSlot(0));
    check!(
        s.count(ItemId::Shrimps) > before,
        "couldn't collect bought shrimps"
    );
    s.give(ItemId::Logs, 1);
    s.act(Command::MarketPlaceSell(ItemId::Logs));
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
    s.act(Command::TradeWithBot(bot));
    check!(s.g.active_trade.is_some(), "trade window didn't open");
    let slot = s.slot(ItemId::Coins)?;
    s.act(Command::TradeOfferInvSlot(slot, 100));
    s.act(Command::TradeDecline);
    check!(s.g.active_trade.is_none(), "decline didn't close the trade");
    check!(
        s.count(ItemId::Coins) == 25,
        "declining didn't return the offered coins"
    );
    // A fair offer is accepted.
    s.give(ItemId::Coins, 1_000_000);
    s.act(Command::TradeWithBot(bot));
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
        s.act(Command::TradeOfferInvSlot(slot, 100));
    }
    // Taking coins back makes the offer short again, and puts them in the pack.
    let before = s.count(ItemId::Coins);
    let line = (s.g.active_trade.as_ref().unwrap().player_offer.iter())
        .position(|o| o.id == ItemId::Coins)
        .ok_or("no coins offered")?;
    s.act(Command::TradeRemoveOffer(line, 100));
    check!(
        s.count(ItemId::Coins) == before + 100,
        "Remove didn't give the coins back"
    );
    let slot = s.slot(ItemId::Coins)?;
    s.act(Command::TradeOfferInvSlot(slot, 100));
    let (mine, theirs) = s.g.active_trade.as_ref().unwrap().values();
    check!(
        mine >= theirs,
        "the value line says {mine} gp against {theirs} gp"
    );
    // The first Accept opens the second screen; nothing changes hands yet.
    let coins = s.count(ItemId::Coins);
    s.act(Command::TradeAccept);
    check!(
        s.g.active_trade.as_ref().is_some_and(|t| t.confirming) && s.count(ItemId::Coins) == coins,
        "the first Accept should only open the confirm screen"
    );
    s.act(Command::TradeAccept);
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
    s.act(Command::DropInventorySlot(slot));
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
    s.act(Command::TalkNpc(id));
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
    s.act(Command::UseInventorySlot(slot));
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
    s.act(Command::UseInventorySlot(slot));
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
    s.act(Command::InteractObject(chest));
    s.tick(1);
    check!(
        s.log_has("must defeat"),
        "chest opened without killing a Crypt Lord"
    );
    s.kill(NpcKind::Morvane, 600)?;
    s.tp_next_to(cpos)?;
    let coins = s.count(ItemId::Coins);
    s.act(Command::InteractObject(chest));
    s.tick(1);
    check!(s.count(ItemId::Coins) > coins, "chest gave no loot");
    // The loot shows in a reward panel listing what was given.
    let shown = s.g.ui.reward.as_ref().map(|r| {
        (r.items.iter())
            .find(|i| i.id == ItemId::Coins)
            .map_or(0, |i| i.amount)
    });
    check!(
        shown == Some(s.count(ItemId::Coins) - coins),
        "the reward panel shows {shown:?} coins"
    );
    Ok(())
}

fn keep_door_and_warlord() -> Outcome {
    let mut s = Sim::new();
    let (door, dpos) = s.anchored("Keep door", ObjectKind::KeepDoor)?;
    s.tp_next_to(dpos)?;
    s.act(Command::InteractObject(door));
    s.tick(1);
    check!(
        s.g.player_pos != keep::throne_room(),
        "entered without killcount"
    );
    s.g.keep.keep_kc = 10;
    s.act(Command::InteractObject(door));
    s.tick(1);
    check!(
        s.g.player_pos == keep::throne_room(),
        "10 killcount didn't open the door"
    );
    check!(s.g.keep.keep_kc == 0, "killcount wasn't spent");
    check!(
        s.npc(NpcKind::WarlordGrukk)
            .is_ok_and(|(_, p)| p.chebyshev_distance(keep::throne_room()) < 8),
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
        // A crushing weapon, against Grukk's plate.
        s.equip(EquipSlot::Weapon, ItemId::UlrichsFlail, 1);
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
    s.tp(banner_clash::crimson_base());
    s.tick(1);
    check!(
        s.g.cw.player_has_enemy_flag,
        "couldn't pick up the enemy standard"
    );
    s.tp(banner_clash::azure_base());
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
    s.give(ItemId::ClueScroll, 1);
    s.give(ItemId::Spade, 1);
    let slot = s.slot(ItemId::ClueScroll)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.log_has("Clue Scroll:"), "reading the clue showed no hint");
    // Dig at every listed spot until the trail pays out.
    let spots = driftmoor_core::clues::CLUE_STEPS.map(|step| step.target());
    for _ in 0..10 {
        if s.count(ItemId::RewardCasket) > 0 {
            break;
        }
        for spot in spots {
            s.tp(spot);
            let spade = s.slot(ItemId::Spade)?;
            s.act(Command::UseInventorySlot(spade));
        }
    }
    check!(
        s.count(ItemId::RewardCasket) > 0,
        "no reward casket from digging"
    );
    let coins = s.count(ItemId::Coins);
    let slot = s.slot(ItemId::RewardCasket)?;
    s.act(Command::UseInventorySlot(slot));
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
    Ok(())
}

/// Rubbing a lamp asks which skill to put the XP into: 10 XP per level of that skill.
fn lamp_lets_you_pick_the_skill() -> Outcome {
    let mut s = Sim::new();
    s.set_level(Skill::Cooking, 20);
    s.give(ItemId::GenieLamp, 1);
    let before = s.xp(Skill::Cooking);
    let others: u32 = Skill::ALL.iter().map(|&k| s.xp(k)).sum::<u32>() - before;
    let slot = s.slot(ItemId::GenieLamp)?;
    s.act(Command::UseInventorySlot(slot));
    check!(s.g.ui.lamp_open, "rubbing the lamp didn't ask for a skill");
    check!(
        s.count(ItemId::GenieLamp) == 1,
        "the lamp went before a skill was picked"
    );
    s.act(Command::RubLamp(Skill::Cooking));
    check!(!s.g.ui.lamp_open, "the skill picker stayed open");
    check!(
        s.xp(Skill::Cooking) - before == 200,
        "gained {} Cooking XP at level 20 (want 200)",
        s.xp(Skill::Cooking) - before
    );
    let others_after: u32 = Skill::ALL.iter().map(|&k| s.xp(k)).sum::<u32>() - s.xp(Skill::Cooking);
    check!(others_after == others, "XP went to another skill too");
    check!(s.count(ItemId::GenieLamp) == 0, "the lamp wasn't used up");
    // Without a lamp, picking does nothing.
    s.act(Command::RubLamp(Skill::Cooking));
    check!(s.xp(Skill::Cooking) - before == 200, "XP without a lamp");
    Ok(())
}

/// No random event turns up while a window is open.
fn no_random_events_in_windows() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.g.ui.bank_open = true;
    s.g.window_anchor = Some(s.g.player_pos);
    s.g.random_events.ticks_until_next_roll = 1;
    let n = s.g.chat_log.len();
    s.tick(5);
    check!(
        !s.g.chat_log
            .iter()
            .skip(n)
            .any(|m| m.text.starts_with("Random Event")),
        "a random event came while the bank was open"
    );
    s.g.close_windows();
    check!(
        s.until(5, |g| g
            .chat_log
            .iter()
            .skip(n)
            .any(|m| m.text.starts_with("Random Event"))),
        "the held-back event never came"
    );
    Ok(())
}

// ------------------------------------------------------------------ the simulated MMO

/// Random events come 1-2 hours of play apart, never set a monster on the player, and
/// leave the Ember Pits alone (OSRS wiki: Random events).
fn random_events_are_rare() -> Outcome {
    use driftmoor_core::random_events::{EVENT_GAP_MAX, EVENT_GAP_MIN};
    let mut s = Sim::new();
    s.tank();
    for _ in 0..30 {
        let npcs = s.g.npcs.len();
        s.g.random_events.ticks_until_next_roll = 1;
        let n = s.g.chat_log.len();
        check!(
            s.until(5, |g| g
                .chat_log
                .iter()
                .skip(n)
                .any(|m| m.text.starts_with("Random Event"))),
            "no random event when one was due"
        );
        check!(
            s.g.npcs.len() == npcs + 1
                && s.g.npcs.iter().all(|n| !n.target_player)
                && s.g.npcs.last().is_some_and(|n| !n.kind.stats().attackable),
            "a random event spawned a monster"
        );
        s.g.remove_visitor();
        let gap = s.g.random_events.ticks_until_next_roll;
        check!(
            (EVENT_GAP_MIN..=EVENT_GAP_MAX).contains(&gap),
            "next event in {} ticks (want {}..={})",
            gap,
            EVENT_GAP_MIN,
            EVENT_GAP_MAX
        );
        check!(EVENT_GAP_MIN >= 6000, "events closer than an hour apart");
        s.g.inventory.slots.iter_mut().for_each(|x| *x = None);
    }
    let (ent, epos) = s.obj(ObjectKind::EmberPitEntrance)?;
    s.tp_next_to(epos)?;
    s.act(Command::InteractObject(ent));
    s.tick(1);
    check!(s.g.pvm.ember_pit_wave == 1, "pits didn't start");
    s.g.random_events.ticks_until_next_roll = 1;
    let n = s.g.chat_log.len();
    s.tick(5);
    check!(
        !s.g.chat_log
            .iter()
            .skip(n)
            .any(|m| m.text.starts_with("Random Event")),
        "a random event interrupted the Ember Pits"
    );
    Ok(())
}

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
    s.act(Command::AttackBot(bot));
    s.tick(1);
    check!(
        s.log_has("can only attack other players"),
        "PvP allowed in a safe area"
    );
    // In the Blightlands, PKer bots hunt a player in their combat range.
    let (pid, pker) =
        s.g.bots
            .iter()
            .find(|b| matches!(b.role, crate::bots::BotRole::BlightPker))
            .map(|b| (b.id, b.pos))
            .ok_or("no PKer bots")?;
    s.match_bot(pid);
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
    let rows = crate::trade::build_leaderboard(&s.g.profile, &s.g.skills, &s.g.bots);
    check!(
        rows.len() == s.g.bots.len() + 1,
        "leaderboard doesn't list everyone"
    );
    check!(
        rows.iter()
            .any(|r| r.is_player && r.name.starts_with(s.g.profile.as_str())),
        "the player isn't on the leaderboard by name (#270)"
    );
    check!(
        rows.windows(2)
            .all(|w| w[0].total_level >= w[1].total_level),
        "leaderboard isn't sorted"
    );
    s.act(Command::ToggleLeaderboard);
    check!(s.g.ui.leaderboard_open, "H didn't open the leaderboard");
    Ok(())
}

fn save_and_load() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_feature_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: tests that touch save paths run sequentially inside feature_report.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    let mut s = Sim::new();
    s.give(ItemId::IronOre, 3);
    s.g.skills.add_xp(Skill::Mining, 5000);
    let field = s.g.world.anchor("Millbrook farm strip");
    s.tp(field);
    s.g.quests.harvest_feast = QuestStatus::Completed;
    s.g.quests.goblin_truce = QuestStatus::InProgress;
    s.g.keep.keep_kc = 7;
    s.g.pvm.crypt_kills[2] = true;
    s.g.bank.push(ItemStack {
        id: ItemId::Wool,
        amount: 9,
        noted: false,
    });
    s.act(Command::SaveGame);
    check!(
        s.log_has("Game saved"),
        "save failed: {:?}",
        s.g.chat_log.last().map(|m| m.text.clone())
    );
    let mut t = Sim::new();
    t.load();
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
    check!(t.g.player_pos == field, "position not restored");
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

/// Points saves at a fresh temporary folder for one scenario.
fn temp_data_dir(tag: &str) -> Result<std::path::PathBuf, String> {
    let dir = std::env::temp_dir().join(format!("driftmoor_{}_{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: see save_and_load.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    Ok(dir)
}

fn profiles_are_separate() -> Outcome {
    let dir = temp_data_dir("profiles")?;
    let mut a = Sim::new();
    a.g.start_session("Alice".to_string(), None);
    a.give(ItemId::IronOre, 5);
    a.g.skills.add_xp(Skill::Mining, 2000);
    a.act(Command::Logout);
    check!(
        dir.join("profiles/Alice.json").exists(),
        "logging out didn't write profiles/Alice.json"
    );
    let mut b = Sim::new();
    b.g.start_session("Bob".to_string(), None);
    b.give(ItemId::Logs, 2);
    b.act(Command::SaveGame);
    let names: Vec<String> = crate::save::list_profiles()
        .into_iter()
        .map(|p| p.name)
        .collect();
    check!(
        names.len() == 2
            && names.contains(&"Alice".to_string())
            && names.contains(&"Bob".to_string()),
        "profile list is {:?}",
        names
    );
    // Loading Bob's save doesn't bring Alice's ore along.
    b.load();
    check!(
        b.count(ItemId::IronOre) == 0 && b.count(ItemId::Logs) == 2,
        "profiles share data"
    );
    let alice = crate::save::load_profile("Alice")?;
    let mut c = Sim::new();
    c.g.start_session("Alice".to_string(), Some(alice));
    check!(
        c.count(ItemId::IronOre) == 5,
        "Alice's inventory not restored"
    );
    check!(c.xp(Skill::Mining) == 2000, "Alice's skills not restored");
    check!(
        c.g.help.guide_page.is_some(),
        "an unfinished guide should reopen"
    );
    // Autosave writes the current profile without chat noise.
    c.give(ItemId::Coins, 100);
    let lines = c.g.chat_log.len();
    c.g.autosave();
    check!(c.g.chat_log.len() == lines, "autosave spammed the chat");
    check!(
        crate::save::load_profile("Alice")?
            .inventory
            .count(ItemId::Coins)
            == 125,
        "autosave didn't write the profile"
    );
    check!(
        crate::save::validate_new_name("alice", &names).is_err(),
        "duplicate names (ignoring case) must be refused"
    );
    crate::save::delete_profile("Bob")?;
    check!(
        crate::save::list_profiles().len() == 1,
        "deleting Bob left {} profiles",
        crate::save::list_profiles().len()
    );
    std::fs::remove_dir_all(&dir).ok();
    Ok(())
}

fn settings_follow_the_character() -> Outcome {
    let mut s = Sim::new();
    s.g.start_session("Alice".to_string(), None);
    s.act(Command::ToggleMuteMusic);
    s.act(Command::SetChatFilter(ChatFilter::Trade));
    check!(s.g.settings.music_muted, "the music button didn't mute");
    check!(
        s.g.settings.chat_filter == ChatFilter::Trade,
        "the filter button didn't stick"
    );
    let alice = s.g.save_data();
    // A new character starts with the default settings...
    s.g.start_session("Bob".to_string(), None);
    check!(
        s.g.settings == Settings::default(),
        "Bob got Alice's settings"
    );
    // ...and logging back in as Alice brings hers back.
    s.g.start_session("Alice".to_string(), Some(alice));
    check!(s.g.settings.music_muted, "music mute not restored");
    check!(
        s.g.settings.chat_filter == ChatFilter::Trade,
        "chat filter not restored"
    );
    Ok(())
}

fn legacy_save_migrates() -> Outcome {
    let dir = temp_data_dir("legacy")?;
    let mut s = Sim::new();
    s.give(ItemId::Coal, 7);
    let mut data = s.g.save_data();
    data.player_name = "Player".to_string();
    let json = serde_json::to_string(&data).map_err(|e| e.to_string())?;
    // The old format had no guide flag.
    let json = json.replace(",\"guide_seen\":false", "");
    std::fs::write(dir.join("driftmoor_save.json"), json).map_err(|e| e.to_string())?;
    let list = crate::save::list_profiles();
    check!(
        list.len() == 1 && list[0].name == "Player",
        "old save not migrated: {:?}",
        list
    );
    check!(
        !dir.join("driftmoor_save.json").exists(),
        "old save should be renamed so it migrates once"
    );
    let loaded = crate::save::load_profile("Player")?;
    check!(
        loaded.inventory.count(ItemId::Coal) == 7,
        "migrated save lost items"
    );
    check!(
        loaded.guide_seen,
        "veterans shouldn't get the new-player guide"
    );
    check!(crate::save::list_profiles().len() == 1, "migrated twice");
    std::fs::remove_dir_all(&dir).ok();
    Ok(())
}

fn new_character_starts_fresh() -> Outcome {
    let s = Sim::new();
    for skill in crate::types::Skill::ALL {
        let (lvl, xp) = (s.g.skills.get_level(skill), s.xp(skill));
        if skill == Skill::Hitpoints {
            check!(lvl == 10, "Hitpoints starts at {}", lvl);
        } else {
            check!(
                lvl == 1 && xp == 0,
                "{:?} starts at level {} ({} XP)",
                skill,
                lvl,
                xp
            );
        }
    }
    check!(
        s.g.player_hp == 10,
        "player starts with {} HP",
        s.g.player_hp
    );
    check!(s.g.bank.is_empty(), "the bank should start empty");
    check!(
        s.count(ItemId::Coins) == 25,
        "starting coins: {}",
        s.count(ItemId::Coins)
    );
    for tool in [
        ItemId::BronzeAxe,
        ItemId::BronzePickaxe,
        ItemId::SmallFishingNet,
        ItemId::Tinderbox,
        ItemId::Shortbow,
        ItemId::BronzeArrow,
    ] {
        check!(s.count(tool) > 0, "starter kit is missing {:?}", tool);
    }
    check!(
        s.g.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id) == Some(ItemId::BronzeSword),
        "no bronze sword wielded"
    );
    check!(s.g.quests.total_qp() == 0, "quests already done");
    check!(s.g.keep.keep_kc == 0, "keep killcount isn't zero");
    check!(
        s.g.pvm.crypt_kills.iter().all(|k| !k),
        "crypt bosses already killed"
    );
    Ok(())
}

fn no_trade_dupe_on_load() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_dupe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: see save_and_load.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    let mut s = Sim::new();
    s.act(Command::SaveGame);
    s.tp_next_to(s.g.bots[0].pos)?;
    s.act(Command::TradeWithBot(s.g.bots[0].id));
    let slot = s.slot(ItemId::Coins)?;
    s.act(Command::TradeOfferInvSlot(slot, 100));
    s.load();
    s.act(Command::TradeDecline);
    check!(
        s.count(ItemId::Coins) == 25,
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
    s.act(Command::TakeGroundItem(wool));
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
    s.act(Command::InteractObject(altar));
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
    s.act(Command::InteractObject(altar));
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
    s.act(Command::InteractObject(ent));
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
    let (id, pos) = s.npc(NpcKind::LesserDemon)?;
    // The special only poisons when it lands, so retry a missed one.
    let mut poisoned = 0;
    for _ in 0..10 {
        s.g.spec.spec_energy = 100;
        s.g.attack_cooldown = 0;
        if !s.g.spec.spec_armed {
            s.act(Command::ToggleSpecialAttack);
        }
        let pos = s.g.npcs.iter().find(|n| n.id == id).map_or(pos, |n| n.pos);
        if s.g.player_pos.chebyshev_distance(pos) > 1 {
            s.tp_next_to(pos)?;
        }
        s.act(Command::AttackNpc(id));
        s.tick(1);
        poisoned =
            s.g.npcs
                .iter()
                .find(|n| n.id == id)
                .map(|n| n.poison.severity)
                .unwrap_or(0);
        if poisoned > 0 {
            break;
        }
    }
    check!(poisoned > 0, "Venomfang special didn't poison the target");
    s.g.spec.poison.inflict(3);
    s.give(ItemId::Antipoison, 1);
    let slot = s.slot(ItemId::Antipoison)?;
    s.act(Command::UseInventorySlot(slot));
    check!(
        !s.g.spec.poison.is_active(),
        "antipoison didn't cure poison"
    );
    Ok(())
}

fn whip_special() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::VoidlashWhip, 1);
    s.act(Command::ToggleSpecialAttack);
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.act(Command::AttackNpc(id));
    s.tick(3);
    check!(s.log_has("Lash"), "whip special didn't fire");
    check!(s.g.spec.spec_energy == 50, "whip special should cost 50%");
    Ok(())
}

fn projectiles_fly() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.give(ItemId::FireRune, 3);
    s.set_level(Skill::Magic, 13);
    let (cow, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    s.cast(CombatSpell::FlameBolt, cow);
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
    s.g.run_energy = 2000;
    s.tick(20);
    check!(s.g.run_energy > 2000, "run energy didn't regenerate");
    Ok(())
}

fn trading_post_six_slots() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Coins, 1_000_000);
    for _ in 0..6 {
        s.act(Command::MarketPlaceBuy(ItemId::Logs, 1, 4));
    }
    check!(s.g.market.offers.len() == 6, "couldn't fill 6 slots");
    s.act(Command::MarketPlaceBuy(ItemId::Logs, 1, 4));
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

// ------------------------------------------------------------------ regressions

fn ember_pits_survive_save_load() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_vc_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    // SAFETY: see save_and_load.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    let mut s = Sim::new();
    for sk in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ] {
        s.set_level(sk, 99);
    }
    let (ent, epos) = s.obj(ObjectKind::EmberPitEntrance)?;
    s.tp_next_to(epos)?;
    s.act(Command::InteractObject(ent));
    s.tick(1);
    check!(s.g.pvm.ember_pit_wave == 1, "pits didn't start");
    s.act(Command::SaveGame);
    s.load();
    s.tick(1);
    let imps =
        s.g.npcs
            .iter()
            .filter(|n| n.kind == NpcKind::EmberImp)
            .count();
    std::fs::remove_dir_all(&dir).ok();
    check!(
        (s.g.pvm.ember_pit_wave == 1 && imps <= 2) || (s.g.pvm.ember_pit_wave == 0 && imps == 0),
        "after save/load: wave {} (was 1), {} Ember imps in the world",
        s.g.pvm.ember_pit_wave,
        imps
    );
    Ok(())
}

fn ember_pits_resume_after_load() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_econ_e2_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: see save_and_load.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    let mut s = Sim::new();
    s.tank();
    let (ent, epos) = s.obj(ObjectKind::EmberPitEntrance)?;
    s.tp_next_to(epos)?;
    s.act(Command::InteractObject(ent));
    s.tick(2);
    check!(
        s.g.pvm.ember_pit_wave == 1,
        "pits didn't start (wave {})",
        s.g.pvm.ember_pit_wave
    );
    let wave1 = s.g.pvm.ember_wave_npcs.clone();
    check!(wave1.len() == 2, "wave 1 should have 2 imps");
    s.act(Command::SaveGame);
    s.load();
    s.tick(1);
    let orphans = wave1
        .iter()
        .filter(|id| {
            s.g.npcs.iter().any(|n| n.id == **id && n.is_alive())
                && !s.g.pvm.ember_wave_npcs.contains(id)
        })
        .count();
    let imps =
        s.g.npcs
            .iter()
            .filter(|n| n.kind == NpcKind::EmberImp && n.is_alive())
            .count();
    std::fs::remove_dir_all(&dir).ok();
    check!(
        s.g.pvm.ember_pit_wave == 1 && orphans == 0,
        "after load: wave {}, {} untracked wave-1 imps, {} live imps total, wave2 logged: {}",
        s.g.pvm.ember_pit_wave,
        orphans,
        imps,
        s.log_has("Wave 2 of 5")
    );
    Ok(())
}

fn ember_pits_load_doesnt_skip_or_orphan() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_vc_ember_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    // SAFETY: see save_and_load.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    // A: load a pre-pits save while wave 1 is alive.
    let mut s = Sim::new();
    s.tank();
    s.act(Command::SaveGame);
    check!(s.log_has("Game saved"), "save failed");
    let (ent, epos) = s.obj(ObjectKind::EmberPitEntrance)?;
    s.tp_next_to(epos)?;
    s.act(Command::InteractObject(ent));
    s.tick(1);
    let ids = s.g.pvm.ember_wave_npcs.clone();
    check!(!ids.is_empty(), "wave 1 didn't spawn");
    s.load();
    s.tick(1);
    let orphans: Vec<usize> =
        s.g.npcs
            .iter()
            .filter(|n| ids.contains(&n.id))
            .map(|n| n.id)
            .collect();
    check!(
        orphans.is_empty(),
        "after LoadGame, wave-1 monsters {:?} still in the world",
        orphans
    );
    // B: a save taken at wave 5 must not load straight into 'conquered'.
    s.act(Command::InteractObject(ent));
    s.tick(1);
    s.g.pvm.ember_pit_wave = 5;
    s.act(Command::SaveGame);
    let mut t = Sim::new();
    t.load();
    t.tick(2);
    std::fs::remove_dir_all(&dir).ok();
    check!(
        !t.log_has("conquered the Ember Pits"),
        "loading a wave-5 save conquered the Ember Pits without killing Magmaw"
    );
    Ok(())
}

fn spells_respect_attack_cooldown() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.give(ItemId::DeathRune, 40);
    s.give(ItemId::BloodRune, 20);
    s.give(ItemId::WaterRune, 60);
    let (gid, pos) = s.npc(NpcKind::Guard)?;
    s.g.npcs
        .iter_mut()
        .find(|n| n.id == gid)
        .unwrap()
        .current_hp = 1000;
    s.tp_next_to(pos)?;
    s.set_level(Skill::Magic, 94);
    for _ in 0..10 {
        s.cast(CombatSpell::FrostStorm, gid);
    }
    let casts = (40 - s.count(ItemId::DeathRune)) / 4;
    check!(
        casts <= 1,
        "Frost Storm was cast {} times in a single tick",
        casts
    );
    Ok(())
}

fn npc_poison_cleared_on_death() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, _) = s.npc(NpcKind::Goblin)?;
    s.g.npcs
        .iter_mut()
        .find(|n| n.id == id)
        .unwrap()
        .poison
        .inflict(6);
    s.kill_id(id, 200)?;
    let kc = s.g.keep.keep_kc;
    s.tp(s.g.world.anchor("Millbrook home teleport"));
    let poison_after_death =
        s.g.npcs
            .iter()
            .find(|n| n.id == id)
            .unwrap()
            .poison
            .severity;
    s.tick(200);
    check!(
        poison_after_death == 0 && s.g.keep.keep_kc == kc,
        "dead goblin kept poison {} and the respawned goblin died again (keep kc {} -> {})",
        poison_after_death,
        kc,
        s.g.keep.keep_kc
    );
    Ok(())
}

fn vyrnax_needs_wyrmbane_started() -> Outcome {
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
        s.g.quests.wyrmbane == QuestStatus::NotStarted,
        "quest already started"
    );
    s.kill(NpcKind::Vyrnax, 600)?;
    check!(
        s.g.quests.wyrmbane != QuestStatus::Completed,
        "Wyrmbane completed by killing Vyrnax without starting the quest"
    );
    Ok(())
}

fn grukk_not_attackable_through_wall() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let outside = s.g.world.anchor("Keep exit");
    let throne = s.g.world.anchor("Keep throne room");
    check!(
        s.g.world.is_tile_walkable(outside),
        "outside tile not walkable"
    );
    s.equip(EquipSlot::Weapon, ItemId::Shortbow, 1);
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 500);
    let (gid, _) = s.npc(NpcKind::WarlordGrukk)?;
    let gmax = s.g.npcs.iter().find(|n| n.id == gid).unwrap().current_hp;
    s.tp(outside);
    for _ in 0..60 {
        if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == gid) {
            n.pos = TilePos::new(throne.x + 1, throne.y);
        }
        if s.g.pending_interaction.is_none() {
            s.act(Command::AttackNpc(gid));
        }
        s.tick(1);
    }
    let g = s.g.npcs.iter().find(|n| n.id == gid).unwrap();
    check!(
        g.current_hp == gmax,
        "Grukk took {} damage through the throne-room wall",
        gmax - g.current_hp
    );
    Ok(())
}

fn venomfang_spec_poison_once_and_only_on_hit() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.set_level(Skill::Attack, 1);
    s.set_level(Skill::Strength, 1);
    s.equip(EquipSlot::Weapon, ItemId::VenomfangDagger, 1);
    let (gid, pos) = s.npc(NpcKind::Guard)?;
    s.tp_next_to(pos)?;
    let mut miss_poisoned = false;
    let mut extra_dmg = None;
    for _ in 0..300 {
        {
            let n = s.g.npcs.iter_mut().find(|n| n.id == gid).unwrap();
            n.current_hp = 22;
            n.poison.cure();
        }
        s.g.attack_cooldown = 0;
        s.g.spec.spec_energy = 100;
        if !s.g.spec.spec_armed {
            s.act(Command::ToggleSpecialAttack);
        }
        let before = s.g.chat_log.len();
        let gpos = s.g.npcs.iter().find(|n| n.id == gid).unwrap().pos;
        if s.g.player_pos.chebyshev_distance(gpos) > 1 {
            s.tp_next_to(gpos)?;
        }
        s.act(Command::AttackNpc(gid));
        s.tick(1);
        let Some(msg) = s.g.chat_log[before..]
            .iter()
            .find(|m| m.text.contains("Special Attack"))
            .map(|m| m.text.clone())
        else {
            continue;
        };
        let nums: Vec<u32> = msg
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|t| t.parse().ok())
            .collect();
        let (h1, h2) = (nums[nums.len() - 3], nums[nums.len() - 2]);
        let n = s.g.npcs.iter().find(|n| n.id == gid).unwrap();
        let lost = 22 - n.current_hp;
        if h1 + h2 == 0 && n.poison.is_active() {
            miss_poisoned = true;
        }
        if h1 + h2 > 0 && h1 + h2 < 10 && lost > h1 + h2 {
            extra_dmg = Some((h1, h2, lost, n.poison.severity));
        }
        if miss_poisoned && extra_dmg.is_some() {
            break;
        }
    }
    check!(
        !miss_poisoned && extra_dmg.is_none(),
        "poisoned on a full miss: {}; extra damage (hit1, hit2, lost, poison): {:?}",
        miss_poisoned,
        extra_dmg
    );
    Ok(())
}

fn frost_storm_freezes_movement() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.set_level(Skill::Magic, 99);
    let (rid, rpos) = s.npc(NpcKind::Raider)?;
    let mut spot = None;
    for (dx, dy) in [
        (4, 0),
        (-4, 0),
        (0, 4),
        (0, -4),
        (4, 4),
        (-4, -4),
        (4, -4),
        (-4, 4),
    ] {
        let t = TilePos::new(rpos.x + dx, rpos.y + dy);
        if s.g.world.is_tile_walkable(t) && !s.g.world.find_path(rpos, t, true).is_empty() {
            spot = Some(t);
            break;
        }
    }
    let spot = spot.ok_or("no spot")?;
    for _ in 0..50 {
        s.give(ItemId::DeathRune, 4);
        s.give(ItemId::BloodRune, 2);
        s.give(ItemId::WaterRune, 6);
        let n = s.g.npcs.iter_mut().find(|n| n.id == rid).unwrap();
        n.current_hp = 1000;
        n.pos = rpos;
        n.attack_cooldown = 0;
        s.tp(spot);
        // Spells now have an attack delay; let it pass between attempts.
        s.g.attack_cooldown = 0;
        s.cast(CombatSpell::FrostStorm, rid);
        if s.g.npcs.iter().find(|n| n.id == rid).unwrap().frozen_ticks > 0 {
            break;
        }
    }
    check!(
        s.g.npcs.iter().find(|n| n.id == rid).unwrap().frozen_ticks > 0,
        "never frozen"
    );
    let before = s.g.npcs.iter().find(|n| n.id == rid).unwrap().pos;
    s.tick(2);
    let after = s.g.npcs.iter().find(|n| n.id == rid).unwrap().pos;
    check!(
        before == after,
        "frozen raider moved from {:?} to {:?}",
        before,
        after
    );
    Ok(())
}

fn death_cures_poison() -> Outcome {
    let mut s = Sim::new();
    s.g.spec.poison.inflict(3);
    let (gid, pos) = s.npc(NpcKind::Guard)?;
    s.tp_next_to(pos)?;
    let mut died = false;
    for _ in 0..300 {
        s.g.player_hp = 1;
        if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == gid) {
            n.target_player = true;
        }
        s.tick(1);
        if s.log_has("the world goes dark") {
            died = true;
            break;
        }
        s.g.spec.poison.inflict(3);
    }
    check!(died, "never died");
    check!(s.until(10, respawned), "didn't respawn");
    check!(
        !s.g.spec.poison.is_active(),
        "still poisoned ({}) after dying and respawning",
        s.g.spec.poison.severity
    );
    Ok(())
}

fn load_does_not_duplicate_dropped_items() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_econ_e1_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: see save_and_load.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    let mut s = Sim::new();
    let before = s.count(ItemId::Coins);
    s.give(ItemId::Coins, 10_000);
    let total = before + 10_000;
    s.act(Command::SaveGame);
    let slot = s.slot(ItemId::Coins)?;
    s.act(Command::DropInventorySlot(slot));
    let gid =
        s.g.world
            .ground_items
            .iter()
            .find(|g| g.stack.id == ItemId::Coins && g.pos == s.g.player_pos)
            .map(|g| g.id)
            .ok_or("no ground coins")?;
    s.load();
    check!(s.log_has("Game loaded"), "load failed");
    s.act(Command::TakeGroundItem(gid));
    s.tick(2);
    let after = s.count(ItemId::Coins);
    std::fs::remove_dir_all(&dir).ok();
    check!(
        after == total,
        "drop/save/load duplicated coins: had {}, now {}",
        total,
        after
    );
    Ok(())
}

fn bot_trade_market_arbitrage() -> Outcome {
    let mut s = Sim::new();
    let (bid, bpos) =
        s.g.bots
            .iter()
            .find(|b| b.role == crate::bots::BotRole::MillbrookCowSlayer)
            .map(|b| (b.id, b.pos))
            .ok_or("no cow slayer bot")?;
    s.g.inventory = crate::items::Inventory::default();
    s.give(ItemId::Coins, 100);
    s.tp_next_to(bpos)?;
    s.act(Command::TradeWithBot(bid));
    check!(s.g.active_trade.is_some(), "trade didn't open");
    let slot = s.slot(ItemId::Coins)?;
    s.act(Command::TradeOfferInvSlot(slot, 100));
    s.act(Command::TradeAccept);
    s.act(Command::TradeAccept);
    if s.g.active_trade.is_some() {
        // The bot refuses a lowball offer: nothing to flip.
        s.act(Command::TradeDecline);
        check!(s.count(ItemId::Coins) == 100, "decline lost coins");
        return Ok(());
    }
    let spent = 100 - s.count(ItemId::Coins);
    let hides = s.count(ItemId::Cowhide);
    s.act(Command::MarketPlaceSell(ItemId::Cowhide));
    check!(
        s.until(500, |g| g
            .market
            .offers
            .first()
            .is_some_and(|o| o.quantity_filled >= o.quantity_total)),
        "sell never filled"
    );
    s.act(Command::MarketCollectSlot(0));
    let coins = s.count(ItemId::Coins);
    check!(
        coins <= 100,
        "100 coins became {} ({} cowhides bought for {} coins in a bot trade, sold on the Trading Post)",
        coins,
        hides,
        spent
    );
    Ok(())
}

fn non_stackable_ground_items_stay_separate() -> Outcome {
    let mut s = Sim::new();
    s.g.inventory = crate::items::Inventory::default();
    s.give(ItemId::BronzeSword, 2);
    let a = s.slot(ItemId::BronzeSword)?;
    s.act(Command::DropInventorySlot(a));
    let b = s.slot(ItemId::BronzeSword)?;
    s.act(Command::DropInventorySlot(b));
    let here = s.g.player_pos;
    let piles: Vec<(usize, u32)> =
        s.g.world
            .ground_items
            .iter()
            .filter(|g| g.pos == here && g.stack.id == ItemId::BronzeSword)
            .map(|g| (g.id, g.stack.amount))
            .collect();
    while s.g.inventory.free_slots() > 1 {
        s.give(ItemId::Logs, 1);
    }
    let gid = piles[0].0;
    s.act(Command::TakeGroundItem(gid));
    s.tick(2);
    check!(
        s.count(ItemId::BronzeSword) == 1,
        "piles {:?}; picked up {} swords with 1 free slot (log has space msg: {})",
        piles,
        s.count(ItemId::BronzeSword),
        s.log_has("enough inventory space")
    );
    Ok(())
}

fn bank_closes_when_player_leaves() -> Outcome {
    let mut s = Sim::new();
    let (bid, bpos) = s.npc(NpcKind::Banker)?;
    s.tp_next_to(bpos)?;
    s.act(Command::TalkNpc(bid));
    check!(s.until(10, |g| g.ui.bank_open), "bank never opened");
    s.act(Command::CastHomeTeleport);
    s.tick(1);
    s.tp(driftmoor_core::pvm::ember_pit_entrance());
    s.tick(1);
    let far = s.g.player_pos.chebyshev_distance(bpos);
    let open = s.g.ui.bank_open;
    let coins = s.count(ItemId::Coins);
    s.act(Command::DepositAll);
    check!(
        !open,
        "bank still open {} tiles from the banker; DepositAll moved {} coins to bank (inv now {})",
        far,
        coins,
        s.count(ItemId::Coins)
    );
    Ok(())
}

fn market_sell_can_be_cancelled() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::EmberCape, 1);
    s.act(Command::MarketPlaceSell(ItemId::EmberCape));
    check!(s.count(ItemId::EmberCape) == 0, "sell didn't take the cape");
    // Collecting an offer with nothing ready leaves it be; aborting returns the item.
    s.act(Command::MarketCollectSlot(0));
    check!(
        s.count(ItemId::EmberCape) == 0 && s.g.market.offers.len() == 1,
        "a plain collect aborted the offer"
    );
    check!(
        s.log_has("nothing to collect yet"),
        "no message for an empty collect"
    );
    s.act(Command::MarketAbortSlot(0));
    check!(
        s.count(ItemId::EmberCape) == 1,
        "no way to get an unfilled sell offer's item back (offers: {:?})",
        s.g.market
            .offers
            .iter()
            .map(|o| (o.item, o.quantity_filled, o.quantity_total))
            .collect::<Vec<_>>()
    );
    Ok(())
}

fn equip_ammo_merges() -> Outcome {
    let mut s = Sim::new();
    s.g.inventory = crate::items::Inventory::default();
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 10);
    s.give(ItemId::BronzeArrow, 50);
    let slot = s.slot(ItemId::BronzeArrow)?;
    s.act(Command::UseInventorySlot(slot));
    let worn =
        s.g.equipment
            .worn
            .get(&EquipSlot::Ammo)
            .map(|x| x.amount)
            .unwrap_or(0);
    check!(
        worn == 60 && s.count(ItemId::BronzeArrow) == 0,
        "worn {} arrows, {} left in inventory",
        worn,
        s.count(ItemId::BronzeArrow)
    );
    // Unequip into a full inventory that already holds the same ammo.
    s.give(ItemId::BronzeArrow, 5);
    while s.g.inventory.free_slots() > 0 {
        s.give(ItemId::Logs, 1);
    }
    s.act(Command::UnequipSlot(EquipSlot::Ammo));
    check!(
        s.count(ItemId::BronzeArrow) == 65 && !s.g.equipment.worn.contains_key(&EquipSlot::Ammo),
        "unequip refused: inv {} arrows, worn {:?}",
        s.count(ItemId::BronzeArrow),
        s.g.equipment.worn.get(&EquipSlot::Ammo)
    );
    Ok(())
}

fn shop_stock_persists_and_unique() -> Outcome {
    let dir = std::env::temp_dir().join(format!("driftmoor_econ_e8_{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // SAFETY: see save_and_load.
    unsafe {
        std::env::set_var("DRIFTMOOR_DATA_DIR", &dir);
    }
    let mut s = Sim::new();
    let mut seen = std::collections::HashSet::new();
    let dups: Vec<ItemId> =
        s.g.shop
            .stock
            .iter()
            .filter(|st| !seen.insert(st.id))
            .map(|st| st.id)
            .collect();
    s.g.inventory = crate::items::Inventory::default();
    s.give(ItemId::StarmetalScimitar, 1);
    let slot = s.slot(ItemId::StarmetalScimitar)?;
    s.act(Command::ShopSellSlot(slot, 1));
    s.act(Command::SaveGame);
    let mut t = Sim::new();
    t.load();
    let has =
        t.g.shop
            .stock
            .iter()
            .any(|st| st.id == ItemId::StarmetalScimitar && st.amount > 0);
    std::fs::remove_dir_all(&dir).ok();
    check!(
        has && dups.is_empty(),
        "sold scimitar in shop after load: {}; duplicate stock rows: {:?}",
        has,
        dups
    );
    Ok(())
}

fn market_collect_full_inventory_reports_failure() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::Coins, 100_000);
    let price = guide(ItemId::Shrimps);
    s.act(Command::MarketPlaceBuy(ItemId::Shrimps, 10, price));
    check!(
        s.until(300, |g| g
            .market
            .offers
            .iter()
            .any(|o| o.coins_or_items_ready > 0)),
        "never filled"
    );
    while s.g.inventory.free_slots() > 0 {
        s.give(ItemId::Logs, 1);
    }
    s.act(Command::MarketCollectSlot(0));
    check!(
        !s.log_has("Collected 0x"),
        "collect with full inventory said: {:?}",
        s.g.chat_log.last().map(|m| m.text.clone())
    );
    Ok(())
}

fn box_trap_is_not_infinite() -> Outcome {
    let mut s = Sim::new();
    s.give(ItemId::BoxTrap, 1);
    for _ in 0..100 {
        if let Ok(i) = s.slot(ItemId::BoxTrap) {
            s.act(Command::UseInventorySlot(i));
        }
    }
    let caught = s.count(ItemId::Sparkhopper);
    let xp = s.xp(Skill::Hunter);
    check!(
        caught <= 5 && xp < 1000,
        "100 instant clicks on one box trap caught {} Sparkhoppers ({} Hunter XP); trap still held: {}",
        caught,
        xp,
        s.count(ItemId::BoxTrap)
    );
    Ok(())
}

fn night_stalker_killable_after_quest() -> Outcome {
    let mut s = Sim::new();
    for sk in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ] {
        s.set_level(sk, 90);
    }
    talk_to(&mut s, NpcKind::Corwin)?;
    s.give(ItemId::Hammer, 1);
    let (id, _) = s.npc(NpcKind::NightStalker)?;
    s.kill_id(id, 600)?;
    check!(
        s.g.quests.night_watch == QuestStatus::Completed,
        "quest not completed"
    );
    check!(
        s.until(200, |g| g.npcs.iter().any(|n| n.id == id && n.is_alive())),
        "never respawned"
    );
    talk_to(&mut s, NpcKind::Corwin)?;
    s.g.world.ground_items.clear();
    let _ = s.kill_id(id, 300);
    let dropped =
        s.g.world
            .ground_items
            .iter()
            .any(|gi| gi.stack.id == ItemId::Coins && gi.stack.amount == 300);
    check!(
        !s.log_has("rises again") && dropped,
        "after The Night Watch the Night Stalker rises again forever (stakes held: {}, dropped: {})",
        s.count(ItemId::Stake),
        dropped
    );
    Ok(())
}

fn night_stalker_loot_reachable() -> Outcome {
    let mut s = Sim::new();
    for sk in [
        Skill::Attack,
        Skill::Strength,
        Skill::Defence,
        Skill::Hitpoints,
    ] {
        s.set_level(sk, 90);
    }
    s.g.quests.night_watch = QuestStatus::InProgress;
    s.give(ItemId::Stake, 1);
    s.give(ItemId::Hammer, 1);
    let (id, spos) = s.npc(NpcKind::NightStalker)?;
    let died = s.kill_id(id, 600)?;
    let (gid, gpos) =
        s.g.world
            .ground_items
            .iter()
            .find(|gi| gi.stack.id == ItemId::Coins && gi.stack.amount == 300)
            .map(|gi| (gi.id, gi.pos))
            .ok_or("no 300 coin drop")?;
    let before = s.count(ItemId::Coins);
    s.act(Command::TakeGroundItem(gid));
    s.tick(20);
    check!(
        s.count(ItemId::Coins) >= before + 300,
        "loot at {:?} (spawn {:?}, died {:?}) couldn't be picked up; player at {:?}",
        gpos,
        spos,
        died,
        s.g.player_pos
    );
    // Every NPC must start on a tile it can stand on.
    for n in &s.g.npcs {
        check!(
            s.g.world.is_tile_walkable(n.spawn_pos),
            "{:?} spawns on an unwalkable tile {:?}",
            n.kind,
            n.spawn_pos
        );
    }
    Ok(())
}

fn banner_clash_afk_gets_nothing() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    talk_to(&mut s, NpcKind::Pell)?;
    check!(s.g.cw.active, "match didn't start");
    s.act(Command::CastHomeTeleport);
    s.until(30, |g| !banner_clash::in_arena(g.player_pos));
    check!(!banner_clash::in_arena(s.g.player_pos), "still in arena");
    let away = s.g.player_pos;
    s.tick(330);
    let tickets = s.count(ItemId::ClashTicket);
    check!(
        tickets == 0 && s.g.player_pos == away,
        "left Banner Clash yet got {} tickets and was moved to {:?} (was at {:?})",
        tickets,
        s.g.player_pos,
        away
    );
    Ok(())
}

fn grukk_not_killable_through_walls() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.set_level(Skill::Ranged, 99);
    s.equip(EquipSlot::Weapon, ItemId::Shortbow, 1);
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 5000);
    let (id, _) = s.npc(NpcKind::WarlordGrukk)?;
    s.tp(s.g.world.anchor("Keep exit"));
    for _ in 0..3000 {
        let Some(gp) =
            s.g.npcs
                .iter()
                .find(|n| n.id == id && n.is_alive())
                .map(|n| n.pos)
        else {
            return Err(format!(
                "Grukk killed from outside the walls at {:?} with keep_kc={}",
                s.g.player_pos, s.g.keep.keep_kc
            ));
        };
        if s.g.player_pos.chebyshev_distance(gp) > 7 {
            if s.g.player_path.is_empty() {
                // Walk to the nearest walkable tile outside the throne-room walls within bow range.
                let mut best: Option<(i32, TilePos)> = None;
                for x in gp.x - 6..=gp.x + 6 {
                    for y in gp.y - 6..=gp.y + 6 {
                        let t = TilePos::new(x, y);
                        let outside = !(113..=123).contains(&x) || !(11..=21).contains(&y);
                        if outside && s.g.world.is_tile_walkable(t) {
                            let d = t.chebyshev_distance(s.g.player_pos);
                            if best.is_none_or(|(bd, _)| d < bd) {
                                best = Some((d, t));
                            }
                        }
                    }
                }
                if let Some((_, t)) = best {
                    s.g.pending_interaction = None;
                    s.g.player_path = s.g.world.find_path(s.g.player_pos, t, false);
                }
            }
        } else if s.g.pending_interaction.is_none() {
            s.act(Command::AttackNpc(id));
        }
        s.tick(1);
    }
    Ok(())
}

fn keep_door_while_grukk_dead() -> Outcome {
    let mut s = Sim::new();
    s.g.keep.keep_kc = 20;
    let (gid, _) = s.npc(NpcKind::WarlordGrukk)?;
    if let Some(n) = s.g.npcs.iter_mut().find(|n| n.id == gid) {
        n.current_hp = 0;
        n.respawn_timer = 200;
    }
    let (door, dpos) = s.anchored("Keep door", ObjectKind::KeepDoor)?;
    s.tp_next_to(dpos)?;
    s.act(Command::InteractObject(door));
    s.tick(1);
    let kc = s.g.keep.keep_kc;
    s.act(Command::InteractObject(door));
    s.tick(30);
    let got_out = s.g.player_pos.chebyshev_distance(dpos) <= 1;
    check!(
        kc == 20 && got_out,
        "door charged KC while Grukk dead (kc 20 -> {}); could walk back to door: {} (now at {:?})",
        kc,
        got_out,
        s.g.player_pos
    );
    Ok(())
}

fn keep_throne_room_has_an_exit() -> Outcome {
    let mut s = Sim::new();
    s.g.keep.keep_kc = 10;
    let (door, dpos) = s.anchored("Keep door", ObjectKind::KeepDoor)?;
    s.tp_next_to(dpos)?;
    s.act(Command::InteractObject(door));
    s.tick(1);
    check!(
        keep::in_throne_room(s.g.player_pos),
        "didn't enter the throne room"
    );
    s.act(Command::InteractObject(door));
    s.tick(2);
    check!(
        s.g.player_pos.chebyshev_distance(dpos) <= 1 && s.g.keep.keep_kc == 0,
        "couldn't leave the throne room (at {:?}, kc {})",
        s.g.player_pos,
        s.g.keep.keep_kc
    );
    Ok(())
}

fn agility_log_bounded() -> Outcome {
    let mut s = Sim::new();
    let (id, pos) = s.obj(ObjectKind::AgilityLogBalance)?;
    s.tp_next_to(pos)?;
    let start = s.g.player_pos;
    for _ in 0..100 {
        s.act(Command::InteractObject(id));
        s.tick(1);
    }
    let xp = s.xp(Skill::Agility);
    check!(
        xp < 1000 || s.g.player_pos != start,
        "100 clicks gave {} Agility XP without moving (still at {:?})",
        xp,
        s.g.player_pos
    );
    Ok(())
}

fn far_walkable(s: &Sim, from: TilePos, min: i32, max: i32) -> Result<TilePos, String> {
    for d in min..=max {
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
        ] {
            let t = TilePos::new(from.x + dx * d, from.y + dy * d);
            if s.g.world.is_tile_walkable(t) && !s.g.world.find_path(from, t, false).is_empty() {
                return Ok(t);
            }
        }
    }
    Err(format!("no walkable tile {}..{} from {:?}", min, max, from))
}

fn interact_while_walking() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.give(ItemId::BronzeAxe, 1);
    let (id, pos) = s.obj(ObjectKind::Tree)?;
    s.tp_next_to(pos)?;
    let dest = far_walkable(&s, s.g.player_pos, 8, 12)?;
    s.act(Command::WalkHere(dest));
    s.act(Command::InteractObject(id));
    s.tick(40);
    check!(
        s.count(ItemId::Logs) > 0,
        "no logs: player at {:?} ({} from tree), pending {:?}",
        s.g.player_pos,
        s.g.player_pos.chebyshev_distance(pos),
        s.g.pending_interaction
    );
    // Ground item on the player's own tile while a walk is queued.
    let here = s.g.player_pos;
    let before = s.count(ItemId::Bones);
    s.g.world.spawn_ground_item(
        ItemStack {
            id: ItemId::Bones,
            amount: 1,
            noted: false,
        },
        here,
    );
    let gid =
        s.g.world
            .ground_items
            .iter()
            .find(|g| g.pos == here && g.stack.id == ItemId::Bones)
            .map(|g| g.id)
            .ok_or("no ground item")?;
    let dest = far_walkable(&s, here, 6, 10)?;
    s.act(Command::WalkHere(dest));
    s.act(Command::TakeGroundItem(gid));
    s.tick(30);
    check!(
        s.count(ItemId::Bones) > before,
        "bones not picked up: player at {:?}, pending {:?}",
        s.g.player_pos,
        s.g.pending_interaction
    );
    Ok(())
}

fn attack_adjacent_while_walking() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    let (id, pos) = s.npc(NpcKind::Cow)?;
    s.tp_next_to(pos)?;
    let dest = far_walkable(&s, s.g.player_pos, 10, 14)?;
    s.act(Command::WalkHere(dest));
    s.act(Command::AttackNpc(id));
    let max = NpcKind::Cow.stats().max_hp;
    let mut farthest = 0;
    let mut hit = false;
    for _ in 0..6 {
        s.tick(1);
        let n = s.g.npcs.iter().find(|n| n.id == id).ok_or("cow gone")?;
        farthest = farthest.max(s.g.player_pos.chebyshev_distance(n.pos));
        if n.current_hp < max || !n.hitsplats.is_empty() || !n.is_alive() {
            hit = true;
        }
    }
    check!(
        farthest <= 2 && hit,
        "player wandered {} tiles from the cow it was attacking; swung={}",
        farthest,
        hit
    );
    Ok(())
}

fn attack_bot_with_bow() -> Outcome {
    let mut s = Sim::new();
    s.tank();
    s.equip(EquipSlot::Weapon, ItemId::Shortbow, 1);
    s.g.equipment.worn.remove(&EquipSlot::Shield);
    s.equip(EquipSlot::Ammo, ItemId::BronzeArrow, 100);
    let (bid, bpos) =
        s.g.bots
            .iter()
            .find(|b| matches!(b.role, crate::bots::BotRole::BlightPker))
            .map(|b| (b.id, b.pos))
            .ok_or("no PKer")?;
    s.match_bot(bid);
    s.tp(bpos);
    let str0 = s.xp(Skill::Strength);
    s.act(Command::AttackBot(bid));
    s.tick(30);
    let left =
        s.g.equipment
            .worn
            .get(&EquipSlot::Ammo)
            .map(|a| a.amount)
            .unwrap_or(0);
    check!(
        left < 100 && s.xp(Skill::Ranged) > 0 && s.xp(Skill::Strength) == str0,
        "bow attack on bot: arrows left {}, ranged xp {}, str xp gained {}",
        left,
        s.xp(Skill::Ranged),
        s.xp(Skill::Strength) - str0
    );
    Ok(())
}

fn trade_far_bot() -> Outcome {
    let mut s = Sim::new();
    let (bid, bpos) =
        s.g.bots
            .iter()
            .find(|b| matches!(b.role, crate::bots::BotRole::BankStanderMerchant))
            .map(|b| (b.id, b.pos))
            .ok_or("no merchant")?;
    let start = far_walkable(&s, bpos, 8, 10)?;
    s.tp(start);
    s.act(Command::TradeWithBot(bid));
    let opened = s.until(30, |g| g.active_trade.is_some());
    let d =
        s.g.bots
            .iter()
            .find(|b| b.id == bid)
            .unwrap()
            .pos
            .chebyshev_distance(s.g.player_pos);
    check!(
        opened,
        "trade never opened; player ended {} tiles from the bot",
        d
    );
    Ok(())
}

fn bot_same_tile_freeze() -> Outcome {
    let mut s = Sim::new();
    let bidx =
        s.g.bots
            .iter()
            .position(|b| matches!(b.role, crate::bots::BotRole::RaiderBrawler))
            .ok_or("no brawler")?;
    let bot_id = s.g.bots[bidx].id;
    let ridx =
        s.g.npcs
            .iter()
            .position(|n| n.kind == NpcKind::Raider && n.is_alive())
            .ok_or("no raider")?;
    let rid = s.g.npcs[ridx].id;
    let rpos = s.g.npcs[ridx].pos;
    s.tp(s.g.world.anchor("Millbrook cow field"));
    for b in s.g.bots.iter_mut() {
        if matches!(b.role, crate::bots::BotRole::RaiderBrawler) && b.id != bot_id {
            b.pos = b.spawn_pos;
            b.path.clear();
            b.target_npc_id = None;
            b.role = crate::bots::BotRole::BankStanderMerchant;
        }
    }
    {
        let b = &mut s.g.bots[bidx];
        b.pos = rpos;
        b.prev_pos = rpos;
        b.path.clear();
        b.target_npc_id = Some(rid);
        b.action_cooldown = 0;
    }
    let mut idle = 0;
    for _ in 0..30 {
        let bp = s.g.bots[bidx].pos;
        s.g.npcs[ridx].pos = bp;
        s.g.npcs[ridx].hitsplats.clear();
        s.tick(1);
        let n = &s.g.npcs[ridx];
        let acted = !n.hitsplats.is_empty() || s.g.bots[bidx].pos != bp;
        if n.pos != bp {
            continue; // raider wandered this tick
        }
        if acted {
            return Ok(());
        }
        idle += 1;
    }
    Err(format!(
        "bot sharing a tile with its raider idled {} ticks without attacking or stepping off",
        idle
    ))
}

fn bots_pile_on() -> Outcome {
    let mut s = Sim::new();
    for t in 0..2000 {
        s.tick(1);
        let mut ids: Vec<usize> = s.g.bots.iter().filter_map(|b| b.target_npc_id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        check!(
            n == ids.len(),
            "tick {}: {} bots share an NPC target",
            t,
            n - ids.len()
        );
    }
    Ok(())
}

fn bot_hp_regen_and_scaling() -> Outcome {
    let mut s = Sim::new();
    let bidx =
        s.g.bots
            .iter()
            .position(|b| matches!(b.role, crate::bots::BotRole::BankStanderMerchant))
            .ok_or("no merchant")?;
    let max = s.g.bots[bidx].max_hp;
    s.g.bots[bidx].current_hp = max.saturating_sub(5).max(1);
    let fidx =
        s.g.bots
            .iter()
            .position(|b| matches!(b.role, crate::bots::BotRole::GoblinFighter))
            .ok_or("no fighter")?;
    let lvl0 = s.g.bots[fidx].skills.get_level(Skill::Hitpoints);
    let max0 = s.g.bots[fidx].max_hp;
    let target = SkillSet::xp_for_level(lvl0 + 5);
    let cur = s.g.bots[fidx].skills.get_xp(Skill::Hitpoints);
    s.g.bots[fidx].skills.add_xp(Skill::Hitpoints, target - cur);
    s.tick(2000);
    check!(
        s.g.bots[bidx].current_hp == s.g.bots[bidx].max_hp,
        "bot hp {} / {} after 2000 ticks",
        s.g.bots[bidx].current_hp,
        s.g.bots[bidx].max_hp
    );
    check!(
        s.g.bots[fidx].max_hp > max0,
        "bot HP level {} -> {} but max_hp stays {}",
        lvl0,
        s.g.bots[fidx].skills.get_level(Skill::Hitpoints),
        s.g.bots[fidx].max_hp
    );
    Ok(())
}

fn run_single_tile() -> Outcome {
    let mut s = Sim::new();
    s.g.running = true;
    s.g.run_energy = 5000;
    let here = s.g.player_pos;
    let dest = far_walkable(&s, here, 1, 1)?;
    s.act(Command::WalkHere(dest));
    s.tick(1);
    check!(s.g.player_pos == dest, "didn't move to {:?}", dest);
    check!(
        s.g.run_energy >= 5000,
        "1-tile move while running drained energy to {}",
        s.g.run_energy
    );
    Ok(())
}

// ------------------------------------------------------------------ report

type Scenario = (&'static str, &'static str, fn() -> Outcome);

const SCENARIOS: &[Scenario] = &[
    (
        "Banks",
        "every bank counter is unbroken with a banker behind each booth",
        bank_counters_are_unbroken,
    ),
    (
        "Core",
        "Walking (1 tile/tick) and running (2 tiles/tick, drains energy)",
        walking_and_running,
    ),
    (
        "Core",
        "Walking over a bridge climbs its raised deck",
        walking_over_a_raised_bridge,
    ),
    (
        "Core",
        "Long-distance pathfinding across the map",
        pathfinding_long_distance,
    ),
    ("Core", "Home Teleport", home_teleport),
    (
        "Core",
        "Region names cover bounded areas; the smallest wins",
        region_names_have_bounds,
    ),
    (
        "Core",
        "Bank placeholders keep an emptied item's slot",
        bank_placeholders_keep_slots,
    ),
    (
        "Core",
        "Bank tabs show only their own items and survive a save",
        bank_tabs_sort_the_bank,
    ),
    (
        "Core",
        "Chat effect prefixes colour and move overhead text",
        chat_effect_prefixes,
    ),
    (
        "Core",
        "Fairy rings take a dialled code and a wielded glimmer staff",
        fairy_rings_are_dialled,
    ),
    (
        "Core",
        "Loadouts filter the bank and never withdraw or equip by themselves",
        loadouts_show_but_never_withdraw,
    ),
    (
        "Core",
        "The bank's Note switch withdraws one stack of notes; a bank swaps them back",
        bank_notes_withdraw_as_one_stack,
    ),
    (
        "Core",
        "Withdraw-X and Deposit-X take a typed amount (k/m), remembered as the last X",
        bank_x_amounts,
    ),
    (
        "Core",
        "Left-click swaps reorder menus and survive a reload",
        left_click_swaps_persist,
    ),
    (
        "Interface",
        "Quest guidance points at the next step's target",
        quest_guidance_points_at_the_next_step,
    ),
    (
        "Interface",
        "Map icons mark services, transport and quest starts; the map search finds places",
        map_icons_mark_services_and_quests,
    ),
    (
        "Interface",
        "The world map's route guide plans a long walk and clears on arrival",
        route_guide_leads_to_the_goal,
    ),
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
        "Gathering rolls on the OSRS interval",
        gathering_roll_intervals,
    ),
    (
        "Skills",
        "Level and tool raise gathering success",
        gathering_level_and_tool_matter,
    ),
    (
        "Skills",
        "Burn chance falls with Cooking level",
        cooking_burn_chance,
    ),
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
    (
        "Skills",
        "Fletching in stages: shafts, headless arrows, arrows, bows",
        fletching,
    ),
    (
        "Skills",
        "Crafting: tan cowhide, sew leather with needle and thread by level",
        crafting,
    ),
    (
        "Skills",
        "Herblore (clean herb, mix and drink a potion)",
        herblore_and_potions,
    ),
    ("Skills", "Hunter (box trap)", hunter),
    (
        "Skills",
        "Construction: furniture on a building plot",
        construction,
    ),
    (
        "Skills",
        "Thieving: silk stall at level 20, guards catch thieves",
        thieving,
    ),
    ("Skills", "Agility (log balance)", agility),
    ("Skills", "Runebinding (air altar)", runebinding),
    (
        "Skills",
        "Farming: herb patches grow in 4 stages and are picked by harvest lives",
        farming,
    ),
    (
        "Skills",
        "Prayer: bury bones, prayers drain, altar recharges",
        prayer,
    ),
    ("Skills", "Slayer tasks from Master Orrin", slayer_tasks),
    (
        "Skills",
        "Slayer XP per kill is the monster's Hitpoints; finished tasks pay Slayer points by streak",
        slayer_xp_is_hitpoints_and_tasks_pay_points,
    ),
    (
        "Skills",
        "Slayer rewards at Orrin: cancel or block tasks, buy items and unlocks for points",
        slayer_rewards_shop,
    ),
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
        "The spellbook dims and filters spells you can't cast",
        spellbook_shows_what_you_can_cast,
    ),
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
    (
        "Combat",
        "Worn helm, gloves, boots and amulet show on the player; bots wear gear too",
        worn_gear_shows,
    ),
    (
        "World",
        "The tailor changes your look for free; it is saved",
        tailor_makeover_is_saved,
    ),
    ("Combat", "Eating heals", eating_heals),
    (
        "Combat",
        "Death plays out where you fell",
        death_plays_in_place,
    ),
    (
        "Combat",
        "Death keeps the 3 most valuable items",
        death_keeps_three_most_valuable,
    ),
    (
        "Combat",
        "A grave gives items back, for a fee over 100k",
        grave_reclaim,
    ),
    (
        "Combat",
        "An unvisited grave sends items to storage",
        grave_expires_to_storage,
    ),
    (
        "Combat",
        "A Blightlands death drops items on the floor",
        blightlands_death_drops_items,
    ),
    ("Combat", "Minigame deaths are safe", minigame_death_is_safe),
    (
        "Combat",
        "Respawning restores prayer, special and run",
        respawn_restores_stats,
    ),
    (
        "Combat",
        "Bots play their death before going home",
        bot_death_plays_in_place,
    ),
    (
        "Combat",
        "Poison hits every 30 ticks and fades",
        poison_hits_every_30_ticks_and_fades,
    ),
    ("Combat", "Poison can kill", poison_can_kill),
    ("Combat", "Poison splats are green", poison_splats_are_green),
    ("Combat", "Wizards cast from range", wizards_cast_from_range),
    (
        "Combat",
        "Ward against Magic blocks wizards",
        ward_against_magic_blocks_wizards,
    ),
    (
        "Combat",
        "Ward against Missiles blocks archers",
        ward_against_missiles_blocks_archers,
    ),
    (
        "Combat",
        "Loot drops after the death animation",
        loot_after_death_animation,
    ),
    (
        "Combat",
        "Frost Storm freezes for 32 ticks",
        frost_storm_freeze,
    ),
    (
        "Combat",
        "Each special-attack hit has its own hitsplat",
        spec_hits_splat_separately,
    ),
    (
        "Combat",
        "Weak monsters ignore strong players",
        strong_players_are_ignored,
    ),
    (
        "Combat",
        "Monsters grow tolerant after 10 minutes",
        monsters_grow_tolerant,
    ),
    (
        "Combat",
        "Combat styles pick stab, slash or crush",
        styles_pick_attack_types,
    ),
    (
        "Combat",
        "Longrange reaches 9 tiles and trains Defence",
        longrange_bow,
    ),
    ("Combat", "Rapid shoots a tick faster", rapid_bow),
    (
        "Combat",
        "Controlled XP is shared, and only on some weapons",
        controlled_xp,
    ),
    (
        "Skilling",
        "Trees fall by the woodcutting rules",
        trees_fall_by_the_rules,
    ),
    ("Skilling", "Rocks respawn by ore", rock_respawn_times),
    (
        "Skilling",
        "Essence cavern: Magus Hollis sends you in, outcrops never run dry, no shop sells essence",
        essence_cavern_mining,
    ),
    (
        "Skilling",
        "Tools need their skill level",
        tools_need_their_level,
    ),
    (
        "Minigames",
        "A lamp lets you pick the skill",
        lamp_lets_you_pick_the_skill,
    ),
    (
        "Minigames",
        "Random events are visitors you can talk to or dismiss",
        random_event_visitors,
    ),
    (
        "Combat",
        "Only one attacker at a time outside multicombat areas",
        single_way_combat,
    ),
    (
        "Combat",
        "Spells are aimed, level-gated and can splash",
        aimed_spells,
    ),
    (
        "Movement",
        "Run energy drains and recovers by Agility level",
        run_energy_formulas,
    ),
    (
        "Movement",
        "No run energy back while crossing an obstacle",
        no_run_energy_on_obstacles,
    ),
    (
        "Movement",
        "Run needs 1% energy; Ctrl+click runs or walks once",
        run_toggle_and_ctrl_click,
    ),
    (
        "Skills",
        "Fishing spots move every 250-530 ticks",
        fishing_spots_move,
    ),
    (
        "Economy",
        "Trades close when the traders move apart",
        trade_closes_when_apart,
    ),
    (
        "Quests",
        "Finishing a quest restores energy and cures poison",
        quest_completion_restores,
    ),
    (
        "Combat",
        "Leaving the Ember Pits forfeits the run",
        ember_pits_forfeit_on_leaving,
    ),
    (
        "Content",
        "Messages and hints use original wording",
        original_wording,
    ),
    (
        "Skilling",
        "The axe and pickaxe in hand are the ones in use",
        held_tool_matches_the_one_used,
    ),
    (
        "Combat",
        "Prayers in the same group turn each other off",
        prayer_groups_exclusive,
    ),
    (
        "Interface",
        "Shift-click drop can be turned off",
        shift_drop_setting,
    ),
    (
        "Economy",
        "Eat and equip with the bank open",
        eat_and_equip_at_the_bank,
    ),
    (
        "Movement",
        "Talk-to walks up beside the NPC (bankers over the counter)",
        talk_from_beside,
    ),
    ("Movement", "Follow a bot until another click", follow_a_bot),
    (
        "World",
        "Millbrook has a bank, and no two shops share a name",
        millbrook_has_a_bank,
    ),
    (
        "Skills",
        "A small net catches anchovies from level 15",
        net_fishing_anchovies,
    ),
    (
        "Skills",
        "Fishing spots sit on water beside a walkable shore",
        fishing_spots_sit_on_water,
    ),
    (
        "Combat",
        "Monsters aggro only near their spawn, and walk home after a chase",
        aggression_from_spawn_and_walk_home,
    ),
    (
        "Combat",
        "The Hitpoints orb turns green when poisoned and a click drinks a cure",
        hp_orb_cures_poison,
    ),
    (
        "Combat",
        "Each special attack plays its own move; plain weapons can't arm one",
        special_attack_has_its_own_move,
    ),
    (
        "Combat",
        "Max hits of 10 or more get a gold-trimmed hitsplat (can be turned off)",
        max_hits_get_a_trimmed_splat,
    ),
    (
        "Movement",
        "Obelisks send you to a random other obelisk; town levers only go to the keep and back",
        obelisks_are_random_and_levers_go_through_the_keep,
    ),
    (
        "Movement",
        "Charters charge by distance, gliders are free after a quest, balloons burn a log, canoes need an axe and level; Last-destination",
        transport_fares,
    ),
    (
        "Quests",
        "Starting a quest names it in chat and warns below its recommended combat level",
        quest_start_is_announced,
    ),
    (
        "Combat",
        "Bosses keep a kill count, and drops worth 1,000 gp or more get a chat line",
        boss_kill_counts_and_valuable_drops,
    ),
    (
        "Chat",
        "Skilling spam can be filtered, lines can show timestamps, and ! commands answer",
        chat_filter_timestamps_and_commands,
    ),
    (
        "Chat",
        "Public and Trade modes step from their tabs, friends get through, and they are kept",
        chat_public_and_trade_modes,
    ),
    (
        "Bots",
        "Hide bots hides every bot but one fighting you, menus included; names are off, friends or all",
        hide_bots_except_your_foe,
    ),
    (
        "Display",
        "Hovered and true tile outlines start off and the destination colour steps",
        tile_outlines_and_destination_colour,
    ),
    (
        "Combat",
        "An opponent box shows the target's name, level and Hitpoints; the Slayer task shows on screen",
        opponent_box_and_slayer_task,
    ),
    (
        "Combat",
        "The Prayer orb turns chosen quick-prayers on, or every prayer off",
        quick_prayers_from_the_orb,
    ),
    (
        "Combat",
        "Poison and potion boosts show as timer infoboxes",
        poison_and_boost_timers,
    ),
    (
        "Interface",
        "Loot and XP tracker tabs record drops by monster and XP rates, with resets",
        loot_and_xp_trackers,
    ),
    (
        "Interface",
        "Deposit worn items in the bank; Collect all on the Trading Post, to the inventory or bank",
        deposit_worn_and_collect_all,
    ),
    (
        "Economy",
        "Modify an open Trading Post offer's quantity and price",
        trading_post_modify_offer,
    ),
    (
        "Skills",
        "A level-up names what it unlocks and shows a box over the chat; the skill guide closes with other windows",
        level_ups_name_unlocks,
    ),
    (
        "Interface",
        "Drag an inventory item onto another slot to swap them",
        drag_swaps_inventory_slots,
    ),
    (
        "Skills",
        "A fire burns for one to two minutes and leaves wood ash",
        fires_burn_out_to_ashes,
    ),
    (
        "World",
        "A dungeon never shows or takes the name of the surface beside it",
        dungeons_hide_the_surface,
    ),
    (
        "Interface",
        "The Settings tab's view distance steps between 20 and 60 tiles",
        view_distance_setting,
    ),
    (
        "Interface",
        "Alerts chime once when the player goes idle, the inventory fills or Hitpoints run low",
        alerts_chime_once,
    ),
    (
        "Interface",
        "A carried clue's dig spot is marked on the minimap and world map",
        clue_target_is_marked,
    ),
    (
        "World",
        "Sandport's toll gate lets you through for 10 coins",
        toll_gate_charges_ten_coins,
    ),
    (
        "World",
        "Walls stand on tile edges: their tiles stay floor, nothing walks, sees or hits across",
        edge_walls_block_but_keep_their_tiles,
    ),
    (
        "World",
        "Doors: closed ones block until opened, close again, swing shut after 300s; bank doors stay open",
        doors_open_close_and_block,
    ),
    (
        "World",
        "Buildings are recorded with their doors: you walk in by the front door",
        walking_in_by_a_buildings_front_door,
    ),
    (
        "World",
        "Collision grid: kept up as doors, gates and trees change, never rebuilt every tick",
        collision_grid_follows_doors_gates_and_trees,
    ),
    (
        "World",
        "A town steward sets where you wake after dying, for a one-time fee",
        steward_sets_respawn,
    ),
    (
        "Interface",
        "A depleted rock shows a respawn pie that empties as it grows back",
        respawn_timer_counts_down,
    ),
    (
        "Interface",
        "Every Display switch flips its overlay, status bars included",
        status_bars_toggle,
    ),
    (
        "Interface",
        "The client layout switches between Fixed and Resizable and is saved",
        client_layout_switches_and_is_saved,
    ),
    (
        "Interface",
        "A dropped pile's timer runs out in two minutes; cheap piles can be hidden",
        dropped_loot_times_out_and_hides_when_cheap,
    ),
    (
        "Interface",
        "Two skills levelled in one tick play one jingle; music and effect volumes step 0-10",
        two_level_ups_play_one_jingle_and_volume_steps,
    ),
    (
        "Interface",
        "Camera options: far zoom, zoom speed and inverted drag",
        camera_options_change_zoom_and_drag,
    ),
    (
        "Interface",
        "Loot can be hidden or highlighted by item, and is tiered by value",
        loot_lists_hide_and_highlight_piles,
    ),
    (
        "Skilling",
        "Use: knife on logs, tinderbox on logs, raw beef on a range, ore on a furnace",
        use_item_on_items_and_objects,
    ),
    (
        "World",
        "Wells fill buckets; fountains fill buckets and vials, one a tick",
        wells_and_fountains_fill_containers,
    ),
    (
        "World",
        "Market stalls: mixed wares facing the square; Browse takes nothing",
        market_stalls_are_mixed_and_face_the_square,
    ),
    (
        "World",
        "Signposts at road junctions: an arm per road, Read names where each goes",
        signposts_stand_at_junctions_and_read_out_their_roads,
    ),
    (
        "World",
        "Ships moor alongside gangplanks with water: afloat, clear of each other and of fishing spots",
        ships_moor_at_the_gangplanks,
    ),
    (
        "World",
        "Music: an area's track unlocks on entry and the music follows; picked tracks, saved unlocks",
        music_tracks_unlock_as_you_explore,
    ),
    (
        "Combat",
        "Boss arenas are enclosed: walls with one way in, bosses and waves on the floor, props to search",
        boss_arenas_are_enclosed,
    ),
    (
        "Skilling",
        "Make-X: ten shrimps cooked 5 or All at a time, stopped by walking",
        make_x_cooks_a_batch,
    ),
    (
        "Combat",
        "Big monsters stand on several tiles and are fought from an edge",
        big_monsters_fill_several_tiles,
    ),
    (
        "Movement",
        "Player routes take the fewest tiles, trying W, E, S, N first",
        player_paths_take_fewest_ticks,
    ),
    (
        "Chat",
        "Direct chat: Enter sends a typed line without opening the chat first",
        direct_chat_sends_without_opening,
    ),
    (
        "Interface",
        "Shift-menu markers: tiles with colour and label, objects, monsters by pattern",
        markers_tag_tiles_objects_and_monsters,
    ),
    (
        "Interface",
        "Inventory tags: Shift + right-click outlines an item in a colour",
        inventory_items_take_colour_tags,
    ),
    (
        "Movement",
        "Minigame Teleport: a free channel to Banner Clash or the Ember Pits, 20-minute cooldown",
        minigame_teleport_has_its_own_cooldown,
    ),
    (
        "Interface",
        "Screenshots: level-ups, quests and boss kills ask for one (Settings > Media)",
        screenshots_are_asked_for_at_big_moments,
    ),
    (
        "Interface",
        "Keys: F-keys and tab keys rebind without sharing a key, and are saved",
        keys_rebind_and_follow_the_character,
    ),
    (
        "Combat",
        "PKer hits roll against Defence, armour and Ward against Melee",
        pker_hits_respect_defence,
    ),
    (
        "Movement",
        "Chasing re-paths when the target moves",
        chase_repaths_to_a_moving_target,
    ),
    (
        "Combat",
        "Prayer drains by drain effect and prayer bonus",
        prayer_drain_rates,
    ),
    (
        "World",
        "NPCs wander in their own range and never stack",
        npcs_wander_and_never_stack,
    ),
    (
        "World",
        "Roofs: hidden over the player inside, shown outside, all hidden with Hide roofs",
        roofs_hide_over_the_player,
    ),
    (
        "Movement",
        "Walking away drops the old facing target",
        walking_away_drops_the_target,
    ),
    (
        "Session",
        "No logout or load in combat; loading asks first",
        no_logout_in_combat,
    ),
    (
        "Economy",
        "Bank, shop and trade move 1/5/10/All",
        quantities,
    ),
    (
        "Session",
        "The chat log keeps its newest 500 lines",
        chat_log_is_capped,
    ),
    (
        "Combat",
        "Trees block line of sight, the same both ways",
        trees_block_line_of_sight,
    ),
    (
        "Movement",
        "Clicking an unreachable tile walks to the nearest reachable one",
        unreachable_click_walks_to_the_shore,
    ),
    (
        "Minigames",
        "No random events while a window is open",
        no_random_events_in_windows,
    ),
    (
        "Economy",
        "Shop prices follow stock",
        shop_prices_follow_stock,
    ),
    ("Economy", "Shops restock and destock", shops_restock),
    (
        "Economy",
        "No profit buying from shops for the Trading Post",
        no_shop_to_market_profit,
    ),
    (
        "Combat",
        "Arrows land after the bow hit delay",
        arrow_hit_delay,
    ),
    (
        "Combat",
        "Spells land after the magic hit delay",
        spell_hit_delay,
    ),
    (
        "Combat",
        "An empty quiver does nothing",
        empty_quiver_does_nothing,
    ),
    ("Combat", "Ranged rolls accuracy", ranged_accuracy),
    (
        "Combat",
        "No diagonal melee for the player",
        no_diagonal_melee_player,
    ),
    (
        "Combat",
        "No diagonal melee for NPCs",
        no_diagonal_melee_npc,
    ),
    (
        "Combat",
        "Blocked tiles make safespots",
        safespot_blocks_npc,
    ),
    (
        "Combat",
        "Auto Retaliate fights back when idle",
        auto_retaliate,
    ),
    (
        "Combat",
        "No retaliating while walking away",
        no_retaliate_while_busy,
    ),
    (
        "Combat",
        "Hitpoints regenerate 1 per 100 ticks",
        hp_regenerates,
    ),
    (
        "Combat",
        "The health bar fades after a fight",
        hp_bar_fades_after_combat,
    ),
    (
        "Combat",
        "A monster's health bar shows only in combat",
        npc_hp_bar_only_in_combat,
    ),
    ("Combat", "Food has a 3-tick eat delay", eat_delay),
    ("Combat", "Burying takes 2 ticks per bone", bury_delay),
    (
        "Skills",
        "XP is kept to one decimal and shown whole",
        xp_keeps_tenths,
    ),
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
        "Trading Post buys any item by search, at a set quantity and price",
        trading_post_buys_anything_by_search,
    ),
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
    (
        "Minigames",
        "Random events are rare and harmless",
        random_events_are_rare,
    ),
    (
        "Minigames",
        "No random events in boss lairs",
        no_random_events_in_boss_lairs,
    ),
    ("MMO", "Bots move, train, and chat", bots_live_their_lives),
    (
        "MMO",
        "Blightlands PvP (safe in town, PKers attack outside)",
        blightlands_pvp,
    ),
    (
        "MMO",
        "PKers only fight within the Blightlands level range",
        pkers_respect_combat_range,
    ),
    ("MMO", "Leaderboard", leaderboard),
    (
        "Saves",
        "Save and load (inventory, skills, quests, bank, killcounts)",
        save_and_load,
    ),
    (
        "Saves",
        "Profiles: one file per character, logout saves, delete",
        profiles_are_separate,
    ),
    (
        "Saves",
        "An old single-file save becomes a profile",
        legacy_save_migrates,
    ),
    (
        "Saves",
        "New characters start from scratch",
        new_character_starts_fresh,
    ),
    (
        "Saves",
        "Settings are kept with each character",
        settings_follow_the_character,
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
    (
        "Regression",
        "Ember Pits save/load doesn't skip waves or leave monsters",
        ember_pits_survive_save_load,
    ),
    (
        "Regression",
        "Loading mid Ember Pits resumes the saved wave",
        ember_pits_resume_after_load,
    ),
    (
        "Regression",
        "Loading around the Ember Pits removes old waves; wave 5 isn't free",
        ember_pits_load_doesnt_skip_or_orphan,
    ),
    (
        "Regression",
        "Spells respect the attack delay",
        spells_respect_attack_cooldown,
    ),
    (
        "Regression",
        "NPC poison is cleared on death",
        npc_poison_cleared_on_death,
    ),
    (
        "Regression",
        "Vyrnax only completes Wyrmbane once started",
        vyrnax_needs_wyrmbane_started,
    ),
    (
        "Regression",
        "Grukk can't be shot through the throne-room wall",
        grukk_not_attackable_through_wall,
    ),
    (
        "Regression",
        "Venomfang spec: no flat bonus, poisons only on a hit",
        venomfang_spec_poison_once_and_only_on_hit,
    ),
    (
        "Regression",
        "Frost Storm freeze stops NPC movement",
        frost_storm_freezes_movement,
    ),
    ("Regression", "Dying cures poison", death_cures_poison),
    (
        "Regression",
        "Loading doesn't duplicate dropped items",
        load_does_not_duplicate_dropped_items,
    ),
    (
        "Regression",
        "Bot trades can't be flipped on the Trading Post",
        bot_trade_market_arbitrage,
    ),
    (
        "Regression",
        "Non-stackable ground items stay separate",
        non_stackable_ground_items_stay_separate,
    ),
    (
        "Regression",
        "Bank closes when the player walks away",
        bank_closes_when_player_leaves,
    ),
    (
        "Regression",
        "Unfilled Trading Post offers can be aborted",
        market_sell_can_be_cancelled,
    ),
    (
        "Regression",
        "Equipping/unequipping ammo merges stacks",
        equip_ammo_merges,
    ),
    (
        "Regression",
        "Shop stock is saved and has no duplicate rows",
        shop_stock_persists_and_unique,
    ),
    (
        "Regression",
        "Collecting with a full inventory reports failure",
        market_collect_full_inventory_reports_failure,
    ),
    (
        "Regression",
        "Box trap is laid and can't be spammed",
        box_trap_is_not_infinite,
    ),
    (
        "Regression",
        "Night Stalker stays killable after The Night Watch",
        night_stalker_killable_after_quest,
    ),
    (
        "Regression",
        "Night Stalker loot is reachable; NPCs spawn on walkable tiles",
        night_stalker_loot_reachable,
    ),
    (
        "Regression",
        "Leaving Banner Clash forfeits the match",
        banner_clash_afk_gets_nothing,
    ),
    (
        "Regression",
        "Grukk can't be killed from outside the walls",
        grukk_not_killable_through_walls,
    ),
    (
        "Regression",
        "Keep Door: no KC spent while Grukk is dead",
        keep_door_while_grukk_dead,
    ),
    (
        "Regression",
        "Keep throne room has an exit",
        keep_throne_room_has_an_exit,
    ),
    (
        "Regression",
        "Agility log moves the player and is rate-limited",
        agility_log_bounded,
    ),
    (
        "Agility",
        "Shortcuts: level gate, crossing over the rock, and back",
        agility_shortcuts,
    ),
    (
        "Regression",
        "Clicking an object/ground item while walking",
        interact_while_walking,
    ),
    (
        "Regression",
        "Attacking an adjacent NPC while walking",
        attack_adjacent_while_walking,
    ),
    (
        "Regression",
        "Attacking a bot with a bow uses Ranged",
        attack_bot_with_bow,
    ),
    (
        "Regression",
        "Trading a far-away bot walks over and opens the trade",
        trade_far_bot,
    ),
    (
        "Regression",
        "Combat bots attack an NPC on their own tile",
        bot_same_tile_freeze,
    ),
    (
        "Regression",
        "Combat bots don't pile onto one NPC",
        bots_pile_on,
    ),
    (
        "Regression",
        "Bot HP regenerates and max HP follows the level",
        bot_hp_regen_and_scaling,
    ),
    (
        "Regression",
        "Running a single tile doesn't drain energy",
        run_single_tile,
    ),
    (
        "World",
        "Upper floors: stairs and ladders climb one plane, middle ones ask which way",
        upper_floors_climb_one_plane_at_a_time,
    ),
];

#[test]
fn feature_report() {
    let mut rows = Vec::new();
    let mut failures = 0;
    let only = std::env::var("FEATURE_ONLY").ok();
    for (area, name, f) in SCENARIOS {
        if only.as_deref().is_some_and(|o| !name.contains(o)) {
            continue;
        }
        let started = std::time::Instant::now();
        let result = std::panic::catch_unwind(f);
        if std::env::var_os("FEATURE_TIMING").is_some() {
            eprintln!("{:>8.2?}  {} / {}", started.elapsed(), area, name);
        }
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
