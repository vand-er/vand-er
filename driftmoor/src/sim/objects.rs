//! What happens when the player reaches an object they clicked: gathering at trees, rocks
//! and fishing spots, processing at fires, furnaces and altars, and the one-off places
//! (bank booths, doors, gates, agility logs). Called each tick while the click is pending;
//! gathering keeps the click pending so it repeats until the resource runs out.

use crate::assets::anim::Act;
use crate::combat::NpcKind;
use crate::event::{Event, Sfx};
use crate::quests::QuestStatus;
use crate::rng::gen_range;
use crate::rules::gather_chance::SuccessCurve;
use crate::rules::smithing::{self, Job};
use crate::rules::{depletion, farming, firemaking};
use crate::types::{EquipSlot, ItemId, Skill, TilePos};
use crate::world::{ObjectKind, WorldObject};
use crate::{GameState, keep, pvm};

/// Trees roll for a log every 4 ticks whatever the axe; the axe changes the chance.
/// https://oldschool.runescape.wiki/w/Woodcutting
const CHOP_INTERVAL: u8 = 4;
/// Ticks between mining rolls: the pickaxe sets the pace (bronze 8, rune-tier 3), not the chance.
/// https://oldschool.runescape.wiki/w/Pickaxe
const MINE_INTERVAL_BRONZE: u8 = 8;
const MINE_INTERVAL_STARMETAL: u8 = 3;
/// Starmetal axes and pickaxes (the rune tier) need level 41 in their skill.
const STARMETAL_TOOL_LEVEL: u32 = 41;
/// Small-net shrimps and anchovies: one roll every 6 ticks.
/// https://oldschool.runescape.wiki/w/Game_tick/Action_lengths
const NET_INTERVAL: u8 = 6;
/// Shrimps at a small net. https://oldschool.runescape.wiki/w/Raw_shrimps
const SHRIMP_CATCH: SuccessCurve = SuccessCurve::new(48, 256);
/// Anchovies at the same net, from Fishing 15 (40 XP); tried before shrimps on each roll.
/// https://oldschool.runescape.wiki/w/Raw_anchovies
const ANCHOVY_CATCH: SuccessCurve = SuccessCurve::new(24, 128);
const ANCHOVY_LEVEL: u32 = 15;
/// Not burning shrimps on a fire or range; certain from level 34.
/// https://oldschool.runescape.wiki/w/Shrimps
const COOK_SHRIMPS: SuccessCurve = SuccessCurve::new(128, 512);
/// Not burning meat; certain from level 34. https://oldschool.runescape.wiki/w/Cooked_meat
const COOK_MEAT: SuccessCurve = SuccessCurve::new(128, 512);

/// Ticks between herbs picked from a grown patch.
const HARVEST_INTERVAL: u8 = 2;
/// Thieving level for the silk stall.
const SILK_LEVEL: u32 = 20;
/// Ticks for the silk stall to restock.
const SILK_RESTOCK: u32 = 9;
/// How far a guard sees a thief (with a clear line of sight).
const GUARD_SIGHT: i32 = 5;

/// Coins to pass a toll gate.
const TOLL: u32 = 10;

impl GameState {
    pub(super) fn handle_object_interaction(&mut self, obj_id: usize) {
        let Some(obj) = self.world.objects.iter().find(|o| o.id == obj_id).cloned() else {
            self.pending_interaction = None;
            return;
        };
        if obj.depleted_ticks > 0 {
            self.pending_interaction = None;
            if obj.kind == ObjectKind::BuildingPlot {
                self.build_choice = None;
                self.log_game("Your work still stands there, waiting for the buyer's cart.");
            }
            return;
        }
        if let Some(stack) = self.pending_use.take() {
            self.pending_interaction = None;
            match (stack.noted, obj.kind) {
                (false, _) => self.use_item_on_object(stack.id, &obj),
                // https://oldschool.runescape.wiki/w/Bank_note#Conversion
                (true, ObjectKind::BankBooth) => self.unnote_at_booth(stack.id),
                (true, _) => {
                    self.log_game("A bank note can't be used like that; a bank swaps it back.")
                }
            }
            return;
        }
        match obj.kind {
            // Gathering repeats while the click stays pending.
            ObjectKind::Tree | ObjectKind::OakTree | ObjectKind::WillowTree => self.chop_tree(&obj),
            ObjectKind::CopperRock
            | ObjectKind::TinRock
            | ObjectKind::IronRock
            | ObjectKind::CoalRock => self.mine_rock(&obj),
            ObjectKind::EssenceRock => self.mine_essence(&obj),
            ObjectKind::FishingSpotNet => self.net_fish(&obj),
            ObjectKind::FarmingHerbPatch => self.farm_herbs(obj.pos),
            ObjectKind::Well | ObjectKind::Fountain(_) => self.fill_at_water(&obj, None),
            // Everything else acts once.
            kind => {
                self.pending_interaction = None;
                self.use_object_once(kind, &obj);
            }
        }
    }

    fn use_object_once(&mut self, kind: ObjectKind, obj: &WorldObject) {
        match kind {
            ObjectKind::Transport(_) => self.use_station(obj.id),
            ObjectKind::CookingRange | ObjectKind::Fire => self.offer_cooking(obj.pos, None),
            ObjectKind::Grave => self.loot_grave(),
            ObjectKind::BoxTrap(_) => self.take_box_trap(obj),
            ObjectKind::BankBooth => {
                self.action.play(Act::Bank, Some(obj.pos), 3);
                self.ui.bank_open = true;
                self.window_anchor = Some(self.player_pos);
            }
            ObjectKind::MarketBooth => {
                self.action.play(Act::Bank, Some(obj.pos), 3);
                self.ui.market_open = true;
                self.window_anchor = Some(self.player_pos);
            }
            ObjectKind::CryptChest => {
                self.action.play(Act::Loot, Some(obj.pos), 3);
                match self.pvm.loot_crypt_chest(&mut self.inventory) {
                    Ok(loot) => {
                        self.emit(Event::Sound(Sfx::Reward));
                        self.log_game(loot.message());
                        self.ui.reward = Some(crate::ui::reward::Reward {
                            title: "Crypt Chest".to_string(),
                            subtitle: format!("{} of 6 brothers slain", loot.lords),
                            items: loot.items,
                            rares: loot.rares,
                            age: 0.0,
                        });
                    }
                    Err(msg) => self.log_game(msg),
                }
            }
            ObjectKind::EmberPitEntrance => self.enter_ember_pits(),
            ObjectKind::KeepDoor => self.use_keep_door(),
            ObjectKind::Altar => {
                let max_p = self.skills.get_level(Skill::Prayer) as f32;
                self.prayer_points = max_p;
                self.action.play(Act::PrayAltar, Some(obj.pos), 4);
                self.log_game("You recharge your Prayer points.");
            }
            ObjectKind::GateClosed | ObjectKind::GateOpen => self.swing_gate(obj),
            ObjectKind::Door(..) => self.use_door(obj),
            ObjectKind::TollGate => self.pay_toll(obj.pos),
            ObjectKind::Furnace | ObjectKind::Anvil => self.start_forging(kind, obj.pos),
            ObjectKind::BuildingPlot => self.build_on_plot(obj.id),
            ObjectKind::AirRunebindingAltar => self.bind_air_runes(obj.pos),
            ObjectKind::EssencePortal => self.leave_essence_cavern(),
            ObjectKind::SilkStall => self.steal_silk(obj),
            ObjectKind::MarketStall(wares) => {
                self.action.play(Act::Talk, Some(obj.pos), 2);
                self.log_game(wares.browse_line());
            }
            ObjectKind::Shortcut(_, i) => self.use_shortcut(i, obj.pos),
            ObjectKind::Signpost(i) => {
                self.action.play(Act::Talk, Some(obj.pos), 2);
                let reading = self.world.signposts.get(i as usize).map(|s| s.reading());
                self.log_game(reading.unwrap_or_else(|| "The arms are blank.".to_string()));
            }
            ObjectKind::AgilityLogBalance => self.cross_log_balance(obj.pos),
            ObjectKind::ArenaProp(prop) => {
                if !prop.action().is_empty() {
                    self.action.play(Act::Talk, Some(obj.pos), 2);
                    self.log_game(prop.search_line());
                }
            }
            ObjectKind::Tree
            | ObjectKind::OakTree
            | ObjectKind::WillowTree
            | ObjectKind::CopperRock
            | ObjectKind::TinRock
            | ObjectKind::IronRock
            | ObjectKind::CoalRock
            | ObjectKind::EssenceRock
            | ObjectKind::FishingSpotNet
            | ObjectKind::FarmingHerbPatch
            | ObjectKind::Well
            | ObjectKind::Fountain(_) => unreachable!("repeating work is handled by the caller"),
        }
    }

    /// Carried, or wielded as a weapon.
    pub(crate) fn has_item(&self, id: ItemId) -> bool {
        self.inventory.contains(id)
            || self.equipment.worn.get(&EquipSlot::Weapon).map(|w| w.id) == Some(id)
    }

    /// The firemaking phase: an attempt every few ticks while the player stays put. A lit
    /// fire takes the logs, and the player steps off it.
    pub(super) fn tick_firemaking(&mut self) {
        let Some((logs, left)) = self.firemaking else {
            return;
        };
        if !self.player_path.is_empty() || self.pending_interaction.is_some() {
            self.firemaking = None;
            return;
        }
        if left > 1 {
            self.firemaking = Some((logs, left - 1));
            return;
        }
        let here = self.player_pos;
        let Some(info) = firemaking::logs(logs) else {
            self.firemaking = None;
            return;
        };
        if !self.inventory.contains(logs) {
            self.firemaking = None;
            return;
        }
        if !firemaking::LIGHT.roll(self.skills.get_level(Skill::Firemaking)) {
            self.firemaking = Some((logs, firemaking::ATTEMPT_TICKS));
            self.action
                .play(Act::Firemake, Some(here), firemaking::ATTEMPT_TICKS + 1);
            return;
        }
        self.firemaking = None;
        if !self.world.light_fire(here) {
            self.log_game("You can't light a fire here.");
            return;
        }
        self.inventory.remove_amount(logs, 1);
        self.log_game("The fire catches and the logs begin to burn.");
        self.grant_xp(Skill::Firemaking, info.xp);
        // Step west, or east, south or north, and turn to the fire.
        let step = firemaking::STEP_AWAY
            .iter()
            .map(|&(dx, dy)| TilePos::new(here.x + dx, here.y + dy))
            .find(|&t| self.world.is_tile_walkable(t));
        if let Some(step) = step {
            self.player_path.push_back(step);
        }
        self.action.play(Act::None, Some(here), 1);
    }

    /// Counts down the gathering clock; true on the tick a roll is due. The first roll comes
    /// `interval` ticks after the click, then one every `interval` ticks.
    pub(super) fn gather_roll_due(&mut self, interval: u8) -> bool {
        let left = self.gather_clock.unwrap_or(interval);
        if left > 1 {
            self.gather_clock = Some(left - 1);
            false
        } else {
            self.gather_clock = Some(interval);
            true
        }
    }

    /// Stops gathering with `msg` (missing tool, full pack, level too low).
    pub(super) fn stop_gathering(&mut self, msg: impl Into<String>) {
        self.log_game(msg);
        self.pending_interaction = None;
    }

    /// The axe (Woodcutting) or pickaxe (Mining) the player swings: the best one they carry
    /// and can use, as the chop and mine rules pick it. https://oldschool.runescape.wiki/w/Axe
    pub(crate) fn tool_in_use(&self, skill: Skill) -> Option<ItemId> {
        let (bronze, starmetal) = match skill {
            Skill::Woodcutting => (ItemId::BronzeAxe, ItemId::StarmetalAxe),
            Skill::Mining => (ItemId::BronzePickaxe, ItemId::StarmetalPickaxe),
            _ => return None,
        };
        self.best_tool(skill, bronze, starmetal).ok()
    }

    /// The best tool of a pair the player carries and has the level for. Errs with why none
    /// will do. https://oldschool.runescape.wiki/w/Axe
    fn best_tool(&self, skill: Skill, bronze: ItemId, starmetal: ItemId) -> Result<ItemId, String> {
        let level = self.skills.get_level(skill);
        if self.has_item(starmetal) && level >= STARMETAL_TOOL_LEVEL {
            Ok(starmetal)
        } else if self.has_item(bronze) {
            Ok(bronze)
        } else if self.has_item(starmetal) {
            Err(format!(
                "You need a {} level of {} to use the {}.",
                skill.name(),
                STARMETAL_TOOL_LEVEL,
                starmetal.def().name.to_lowercase()
            ))
        } else {
            Err(String::new())
        }
    }

    fn chop_tree(&mut self, obj: &WorldObject) {
        let starmetal =
            match self.best_tool(Skill::Woodcutting, ItemId::BronzeAxe, ItemId::StarmetalAxe) {
                Ok(axe) => axe == ItemId::StarmetalAxe,
                Err(why) if !why.is_empty() => return self.stop_gathering(why),
                Err(_) => return self.stop_gathering("You need an axe to chop down this tree."),
            };
        if self.inventory.is_full() {
            return self.stop_gathering("Your inventory is too full to hold any more logs.");
        }
        // XP in tenths (an oak log is 37.5), and the cut chance with a bronze axe, then with
        // a starmetal (rune-tier) one; from each tree's wiki page.
        let (req_lvl, log_item, xp_tenths, bronze, star) = match obj.kind {
            ObjectKind::Tree => (1, ItemId::Logs, 250, (64, 200), (224, 700)),
            ObjectKind::OakTree => (15, ItemId::OakLogs, 375, (32, 100), (112, 350)),
            ObjectKind::WillowTree => (30, ItemId::WillowLogs, 675, (16, 50), (56, 175)),
            _ => unreachable!(),
        };
        let (low, high) = if starmetal { star } else { bronze };
        if self.skills.get_level(Skill::Woodcutting) < req_lvl {
            return self.stop_gathering(format!(
                "You need a Woodcutting level of {} to chop this tree.",
                req_lvl
            ));
        }
        self.emit(Event::Sound(Sfx::ChopMine));
        self.action.keep(Act::Chop, Some(obj.pos), 3);
        // An oak or willow's timer runs while it is being cut.
        if depletion::tree_timer(obj.kind).is_some()
            && let Some(wobj) = self.world.object_at_mut(obj.id)
        {
            wobj.cut_ticks += 1;
        }
        let level = self.skills.get_level(Skill::Woodcutting);
        if self.gather_roll_due(CHOP_INTERVAL) && SuccessCurve::new(low, high).roll(level) {
            self.inventory.add_or_overflow(log_item, 1);
            self.log_spam(format!(
                "You get some {}.",
                log_item.def().name.to_lowercase()
            ));
            self.grant_xp_tenths(Skill::Woodcutting, xp_tenths);
            let cut = self.world.object_at_mut(obj.id).map_or(0, |o| o.cut_ticks);
            if depletion::log_fells_tree(obj.kind, cut) {
                if let Some(wobj) = self.world.object_at_mut(obj.id) {
                    wobj.deplete(depletion::respawn_ticks(obj.kind));
                    wobj.cut_ticks = 0;
                }
                self.log_game("The tree falls.");
                self.pending_interaction = None;
            }
        }
    }

    /// Ticks between mining swings with the best pickaxe the player can use, or `None`
    /// (and mining stops, saying why) without one.
    pub(super) fn pickaxe_interval(&mut self) -> Option<u8> {
        match self.best_tool(
            Skill::Mining,
            ItemId::BronzePickaxe,
            ItemId::StarmetalPickaxe,
        ) {
            Ok(ItemId::StarmetalPickaxe) => Some(MINE_INTERVAL_STARMETAL),
            Ok(_) => Some(MINE_INTERVAL_BRONZE),
            Err(why) if !why.is_empty() => {
                self.stop_gathering(why);
                None
            }
            Err(_) => {
                self.stop_gathering("You need a pickaxe to mine this rock.");
                None
            }
        }
    }

    fn mine_rock(&mut self, obj: &WorldObject) {
        let Some(interval) = self.pickaxe_interval() else {
            return;
        };
        if self.inventory.is_full() {
            return self.stop_gathering("Your inventory is too full to hold any more ore.");
        }
        // XP in tenths (copper is 17.5) and mining chance from each rock's wiki page; the
        // pickaxe doesn't change it.
        let (req_lvl, ore_item, xp_tenths, chance) = match obj.kind {
            ObjectKind::CopperRock => (1, ItemId::CopperOre, 175, SuccessCurve::new(100, 350)),
            ObjectKind::TinRock => (1, ItemId::TinOre, 175, SuccessCurve::new(100, 350)),
            ObjectKind::IronRock => (15, ItemId::IronOre, 350, SuccessCurve::new(96, 350)),
            ObjectKind::CoalRock => (30, ItemId::Coal, 500, SuccessCurve::new(16, 100)),
            _ => unreachable!(),
        };
        if self.skills.get_level(Skill::Mining) < req_lvl {
            return self.stop_gathering(format!(
                "You need a Mining level of {} to mine this rock.",
                req_lvl
            ));
        }
        self.emit(Event::Sound(Sfx::ChopMine));
        self.action.keep(Act::Mine, Some(obj.pos), 3);
        let level = self.skills.get_level(Skill::Mining);
        if self.gather_roll_due(interval) && chance.roll(level) {
            self.inventory.add_or_overflow(ore_item, 1);
            self.log_spam(format!(
                "You manage to mine some {}.",
                ore_item.def().name.to_lowercase()
            ));
            self.grant_xp_tenths(Skill::Mining, xp_tenths);
            if let Some(wobj) = self.world.object_at_mut(obj.id) {
                wobj.deplete(depletion::respawn_ticks(obj.kind));
            }
            self.pending_interaction = None;
        }
    }

    fn net_fish(&mut self, obj: &WorldObject) {
        if !self.inventory.contains(ItemId::SmallFishingNet) {
            return self.stop_gathering("You need a small fishing net to catch these fish.");
        }
        if self.inventory.is_full() {
            return self.stop_gathering("Your inventory is too full to hold any more fish.");
        }
        self.action.keep(Act::Fish, Some(obj.pos), 5);
        let level = self.skills.get_level(Skill::Fishing);
        if !self.gather_roll_due(NET_INTERVAL) {
            return;
        }
        if level >= ANCHOVY_LEVEL && ANCHOVY_CATCH.roll(level) {
            self.inventory.add_or_overflow(ItemId::RawAnchovies, 1);
            self.log_spam("You catch some anchovies.");
            self.grant_xp(Skill::Fishing, 40);
        } else if SHRIMP_CATCH.roll(level) {
            self.inventory.add_or_overflow(ItemId::RawShrimps, 1);
            self.log_spam("You catch some raw shrimps.");
            self.grant_xp(Skill::Fishing, 10);
        }
    }

    /// Starts walking to an object to use an inventory item on it (see `use_item_on_object`).
    /// Ore picked for a furnace or bars for an anvil choose what is made there.
    pub(crate) fn use_item_on_object_queued(&mut self, slot: usize, obj_id: usize) {
        self.ui.selected_use = None;
        let Some(stack) = self.inventory.slots.get(slot).copied().flatten() else {
            return;
        };
        let item = stack.id;
        self.queue_object(obj_id);
        self.pending_use = Some(stack);
        if stack.noted {
            return;
        }
        let kind = self
            .world
            .objects
            .iter()
            .find(|o| o.id == obj_id)
            .map(|o| o.kind);
        let level = self.skills.get_level(Skill::Smithing);
        self.forge_choice = match kind {
            Some(ObjectKind::Furnace) => smithing::BARS
                .iter()
                .enumerate()
                .rev()
                .find(|(_, b)| {
                    b.ores.iter().any(|&(o, _)| o == item)
                        && level >= b.level
                        && b.has_ores(&self.inventory)
                })
                .map(|(i, _)| Job::Smelt(i)),
            Some(ObjectKind::Anvil) => smithing::SMITHS
                .iter()
                .enumerate()
                .rev()
                .find(|(_, s)| s.bar == item && level >= s.level && s.has_bars(&self.inventory))
                .map(|(i, _)| Job::Smith(i)),
            _ => None,
        };
    }

    /// Arriving at an object with an item picked by "Use": raw food on a fire or range
    /// cooks that food, ore on a furnace smelts it and bars on an anvil are smithed.
    fn use_item_on_object(&mut self, item: ItemId, obj: &WorldObject) {
        const RAW: [ItemId; 3] = [ItemId::RawShrimps, ItemId::RawAnchovies, ItemId::RawBeef];
        match obj.kind {
            ObjectKind::Fire | ObjectKind::CookingRange if RAW.contains(&item) => {
                self.offer_cooking(obj.pos, Some(item))
            }
            ObjectKind::Furnace
                if smithing::BARS
                    .iter()
                    .any(|b| b.ores.iter().any(|&(o, _)| o == item)) =>
            {
                self.start_forging(ObjectKind::Furnace, obj.pos)
            }
            ObjectKind::Anvil if smithing::bar(item).is_some() => {
                self.start_forging(ObjectKind::Anvil, obj.pos)
            }
            ObjectKind::Well | ObjectKind::Fountain(_) => self.fill_at_water(obj, Some(item)),
            _ => self.log_game("You can't see a way to use that there."),
        }
    }

    /// Cooks one raw food, the `prefer`red one first when carried.
    pub(crate) fn cook(&mut self, at: TilePos, prefer: Option<ItemId>) {
        if self.inventory.contains(ItemId::RawShrimps)
            || self.inventory.contains(ItemId::RawAnchovies)
            || self.inventory.contains(ItemId::RawBeef)
        {
            self.action.play(Act::Cook, Some(at), 4);
        }
        let level = self.skills.get_level(Skill::Cooking);
        // Taking the preferred food out of turn: the others aren't touched this time.
        let only = |id: ItemId| prefer.is_none_or(|p| p == id);
        if only(ItemId::RawShrimps) && self.inventory.remove_amount(ItemId::RawShrimps, 1) {
            if COOK_SHRIMPS.roll(level) {
                self.inventory.add_or_overflow(ItemId::Shrimps, 1);
                self.log_spam("You successfully cook some shrimps.");
                self.grant_xp(Skill::Cooking, 30);
            } else {
                self.inventory.add_or_overflow(ItemId::BurntShrimps, 1);
                self.log_spam("You accidentally burn the shrimps.");
            }
        } else if only(ItemId::RawAnchovies)
            && self.inventory.remove_amount(ItemId::RawAnchovies, 1)
        {
            // Anchovies burn like shrimps, certain from level 34.
            // https://oldschool.runescape.wiki/w/Anchovies
            if COOK_SHRIMPS.roll(level) {
                self.inventory.add_or_overflow(ItemId::Anchovies, 1);
                self.log_spam("You successfully cook some anchovies.");
                self.grant_xp(Skill::Cooking, 30);
            } else {
                self.inventory.add_or_overflow(ItemId::BurntAnchovies, 1);
                self.log_spam("You accidentally burn the anchovies.");
            }
        } else if only(ItemId::RawBeef) && self.inventory.remove_amount(ItemId::RawBeef, 1) {
            // Meat burns on the same curve as shrimps (OSRS wiki: Cooked meat).
            if COOK_MEAT.roll(level) {
                self.inventory.add_or_overflow(ItemId::CookedMeat, 1);
                self.log_spam("You successfully cook the meat.");
                self.grant_xp(Skill::Cooking, 30);
            } else {
                self.inventory.add_or_overflow(ItemId::BurntMeat, 1);
                self.log_spam("You accidentally burn the meat.");
            }
        } else {
            self.log_game("You don't have any raw food to cook.");
        }
    }

    /// Arriving at a furnace or anvil: the option picked from the menu, or else the best bar
    /// or item the player can make. It repeats in `tick_forging` until the materials run out.
    /// Builds the chosen piece (or the best one the level and materials allow) on a plot,
    /// which then shows it until the buyer's cart comes.
    fn build_on_plot(&mut self, obj_id: usize) {
        use crate::rules::construction;
        let level = self.skills.get_level(Skill::Construction);
        let choice = self.build_choice.take();
        let Some(i) = choice.or_else(|| construction::best(level, &self.inventory)) else {
            let first = &construction::PIECES[0];
            self.log_game(
                construction::missing(first, level, &self.inventory)
                    .unwrap_or_else(|| "You can't build anything here.".to_string()),
            );
            return;
        };
        match construction::build(i, level, &mut self.inventory) {
            Ok(xp) => {
                let name = construction::PIECES[i].name.to_lowercase();
                if let Some(obj) = self.world.objects.iter_mut().find(|o| o.id == obj_id) {
                    obj.deplete(construction::STANDS_FOR);
                    self.action.play(Act::Construct, Some(obj.pos), 4);
                }
                self.grant_xp(Skill::Construction, xp);
                self.log_game(format!(
                    "You build a {name}. A buyer from the yard will cart it away soon."
                ));
            }
            Err(why) => self.log_game(why),
        }
    }

    fn start_forging(&mut self, kind: ObjectKind, at: TilePos) {
        let level = self.skills.get_level(Skill::Smithing);
        let choice = self.forge_choice.take();
        let job = if kind == ObjectKind::Furnace {
            match choice {
                Some(job @ Job::Smelt(_)) => Some(job),
                _ => smithing::best_bar(&self.inventory, level).map(Job::Smelt),
            }
        } else {
            if !self.inventory.contains(ItemId::Hammer) {
                self.log_game("You need a hammer to work the metal with.");
                return;
            }
            match choice {
                Some(job @ Job::Smith(_)) => Some(job),
                _ => smithing::best_smith(&self.inventory, level).map(Job::Smith),
            }
        };
        let Some(job) = job else {
            self.log_game(if kind == ObjectKind::Furnace {
                "You don't have the ores to smelt a bar you have the level for."
            } else {
                "You don't have the bars to smith anything you have the level for."
            });
            return;
        };
        self.forging = Some((job, at, 0));
        self.forge_once();
    }

    /// Makes the next bar or item, every few ticks, until the player moves or runs out.
    pub(super) fn tick_forging(&mut self) {
        let Some((job, at, left)) = self.forging else {
            return;
        };
        if !self.player_path.is_empty() || self.pending_interaction.is_some() {
            self.forging = None;
            return;
        }
        if left > 1 {
            self.forging = Some((job, at, left - 1));
            return;
        }
        self.forge_once();
    }

    fn forge_once(&mut self) {
        let Some((job, at, _)) = self.forging else {
            return;
        };
        let level = self.skills.get_level(Skill::Smithing);
        let step = match job {
            Job::Smelt(i) => smithing::smelt(i, level, gen_range(0, 100), &mut self.inventory),
            Job::Smith(i) => smithing::smith(i, level, &mut self.inventory),
        };
        let act = if matches!(job, Job::Smelt(_)) {
            Act::Smelt
        } else {
            Act::Smith
        };
        match step {
            smithing::Step::Made { item, n, xp_tenths } => {
                self.action.play(act, Some(at), job.ticks() + 1);
                let name = item.def().name;
                self.log_spam(if n > 1 {
                    format!("You make {n} {name}.")
                } else if matches!(job, Job::Smelt(_)) {
                    format!("You retrieve a {}.", name.to_lowercase())
                } else {
                    format!("You hammer the metal into a {}.", name.to_lowercase())
                });
                self.grant_xp_tenths(Skill::Smithing, xp_tenths);
            }
            smithing::Step::Impure => {
                self.action.play(act, Some(at), job.ticks() + 1);
                self.log_game("The ore is too impure and you fail to refine it.");
            }
            smithing::Step::TooLow(l) => {
                self.log_game(format!("You need a Smithing level of {l} to make that."));
                self.forging = None;
                return;
            }
            smithing::Step::Missing => {
                self.log_game(match job {
                    Job::Smelt(_) => "You have run out of ore to smelt.",
                    Job::Smith(_) => "You don't have enough bars to make that.",
                });
                self.forging = None;
                return;
            }
        }
        self.forging = Some((job, at, job.ticks()));
    }

    fn bind_air_runes(&mut self, at: TilePos) {
        if self.quests.the_sealed_letter != QuestStatus::Completed {
            self.log_game(
                "The altar's power eludes you. (Complete The Sealed Letter for Lord Aldwin.)",
            );
            return;
        }
        let ess = self.inventory.count(ItemId::RawEssence);
        if ess == 0 {
            self.log_game("You need Raw essence in your inventory to craft Air runes.");
            return;
        }
        self.action.play(Act::Runebind, Some(at), 4);
        self.inventory.remove_amount(ItemId::RawEssence, ess);
        let mult = (self.skills.get_level(Skill::Runebinding) / 11) + 1;
        self.inventory.add_or_overflow(ItemId::AirRune, ess * mult);
        self.log_game(format!(
            "You bind the temple's power into {} Air runes!",
            ess * mult
        ));
        self.grant_xp(Skill::Runebinding, ess * 5);
    }

    /// An empty patch is planted (seed dibber, Farming 9); a growing one tells its stage; a
    /// grown one is picked with a spade, a herb a click until its harvest lives run out.
    fn farm_herbs(&mut self, at: TilePos) {
        let level = self.skills.get_level(Skill::Farming);
        let Some(i) = self.herb_patches.iter().position(|p| p.at == at) else {
            return self.plant_herbs(at, level);
        };
        let patch = self.herb_patches[i];
        if !patch.ready() {
            self.pending_interaction = None;
            return self.log_game(format!(
                "The sagewort is still growing (stage {} of {}).",
                patch.stage() + 1,
                farming::STAGES
            ));
        }
        if !self.inventory.contains(ItemId::Spade) {
            return self.stop_gathering("You need a spade to harvest the herbs.");
        }
        if self.inventory.is_full() {
            return self.stop_gathering("Your inventory is too full to hold any more herbs.");
        }
        self.action.keep(Act::Farm, Some(at), 3);
        if !self.gather_roll_due(HARVEST_INTERVAL) {
            return;
        }
        self.inventory.add_or_overflow(ItemId::GrimySagewort, 1);
        self.log_spam("You pick a grimy sagewort leaf.");
        self.grant_xp_tenths(Skill::Farming, farming::HARVEST_XP_TENTHS);
        if !farming::keeps_life(level) {
            self.herb_patches[i].lives -= 1;
            if self.herb_patches[i].lives == 0 {
                self.herb_patches.remove(i);
                self.stop_gathering("The herb patch is now empty.");
            }
        }
    }

    fn plant_herbs(&mut self, at: TilePos, level: u32) {
        self.pending_interaction = None;
        if level < farming::PLANT_LEVEL {
            return self.log_game(format!(
                "You need a Farming level of {} to plant sagewort.",
                farming::PLANT_LEVEL
            ));
        }
        if !self.inventory.contains(ItemId::SagewortSeed) {
            return self.log_game("You need a Sagewort seed to plant in this herb patch.");
        }
        if !self.inventory.contains(ItemId::SeedDibber) {
            return self.log_game("You need a seed dibber to plant seeds.");
        }
        self.inventory.remove_amount(ItemId::SagewortSeed, 1);
        self.action.play(Act::Farm, Some(at), 4);
        self.herb_patches.push(farming::HerbPatch::planted(at));
        self.log_game("You plant a sagewort seed in the herb patch.");
        self.grant_xp(Skill::Farming, farming::PLANT_XP);
    }

    /// Every planted patch grows a tick.
    pub(super) fn grow_herbs(&mut self) {
        for p in &mut self.herb_patches {
            p.grow();
        }
    }

    /// Steals a roll of silk: Thieving 20, 24 XP, and the stall restocks after 9 ticks. A
    /// guard close by who can see the player stops the theft and attacks.
    /// https://oldschool.runescape.wiki/w/Silk_stall
    fn steal_silk(&mut self, obj: &WorldObject) {
        if self.skills.get_level(Skill::Thieving) < SILK_LEVEL {
            self.pending_interaction = None;
            self.log_game(format!(
                "You need a Thieving level of {SILK_LEVEL} to steal from this stall."
            ));
            return;
        }
        let me = self.player_pos;
        let world = &self.world;
        let guard = self.npcs.iter_mut().find(|n| {
            n.kind == NpcKind::Guard
                && n.current_hp > 0
                && n.pos.chebyshev_distance(me) <= GUARD_SIGHT
                && world.has_line_of_sight(n.pos, me)
        });
        if let Some(guard) = guard {
            guard.target_player = true;
            self.pending_interaction = None;
            self.log_game("A guard shouts: Hey! Get your hands off there!");
            return;
        }
        if self.inventory.is_full() {
            self.pending_interaction = None;
            self.log_game("You don't have enough inventory space.");
            return;
        }
        self.action.play(Act::Thieve, Some(obj.pos), 3);
        self.inventory.add_or_overflow(ItemId::FineSilk, 1);
        self.log_game("You steal a roll of fine silk.");
        self.grant_xp(Skill::Thieving, 24);
        if let Some(wobj) = self.world.object_at_mut(obj.id) {
            wobj.deplete(SILK_RESTOCK);
        }
    }

    /// Opens or closes a door. Bank doors stand open for good.
    /// https://oldschool.runescape.wiki/w/Door
    fn use_door(&mut self, obj: &WorldObject) {
        match self.world.toggle_door(obj.id) {
            Some(_) => self.action.play(Act::Push, Some(obj.pos), 2),
            None => self.log_game("This door can't be closed."),
        }
    }

    /// Opens or closes a gate; it won't close on someone standing in it.
    fn swing_gate(&mut self, obj: &WorldObject) {
        let occupied = self.player_pos == obj.pos
            || self.npcs.iter().any(|n| n.pos == obj.pos)
            || self.bots.iter().any(|b| b.pos == obj.pos);
        if obj.kind == ObjectKind::GateOpen && occupied {
            self.log_game("Someone is in the way.");
            return;
        }
        self.action.play(Act::Push, Some(obj.pos), 2);
        let swung = match obj.kind {
            ObjectKind::GateClosed => ObjectKind::GateOpen,
            _ => ObjectKind::GateClosed,
        };
        self.world.set_object_kind(obj.id, swung);
    }

    /// Pays the gate guards and walks through to the far side.
    /// https://oldschool.runescape.wiki/w/Al_Kharid#Toll_gate
    fn pay_toll(&mut self, gate: TilePos) {
        let dest = TilePos::new(2 * gate.x - self.player_pos.x, gate.y);
        if self.player_pos.y != gate.y || !self.world.is_tile_walkable(dest) {
            self.log_game("Stand in front of the gate to go through.");
            return;
        }
        if !self.inventory.remove_amount(ItemId::Coins, TOLL) {
            self.log_game("You need 10 coins to pay the toll.");
            return;
        }
        let start = self.player_pos;
        self.teleport_player(dest);
        self.action.play(Act::Push, Some(gate), 2);
        self.action.from = Some(start);
        self.log_game("You pay the guards 10 coins and pass through the gate.");
    }

    /// Crosses to the tile on the far side of the log.
    fn cross_log_balance(&mut self, log: TilePos) {
        if self.agility_ticks > 0 {
            return;
        }
        let dest = TilePos::new(2 * log.x - self.player_pos.x, 2 * log.y - self.player_pos.y);
        if !self.world.is_tile_walkable(dest) {
            self.log_game("You can't cross the log from here.");
            return;
        }
        let start = self.player_pos;
        self.teleport_player(dest);
        self.action.play(Act::Agility, Some(dest), 5);
        self.action.from = Some(start);
        self.agility_ticks = 4;
        self.log_game("You deftly walk across the slippery log balance.");
        self.grant_xp(Skill::Agility, 32);
    }

    fn enter_ember_pits(&mut self) {
        if self.pvm.ember_pit_wave > 0 {
            self.log_game("You're already fighting in the Ember Pits.");
            return;
        }
        self.teleport_player(pvm::EMBER_PIT_ARENA);
        self.action.play(Act::Climb, None, 3);
        self.pvm.ember_pit_wave = 1;
        self.spawn_ember_wave();
        self.log_game("Wave 1 of 5: Survive the Ember Pits! Magmaw waits at the end.");
    }

    /// The stronghold door: out of the throne room, or in when Grukk is there and the
    /// player has earned entry.
    fn use_keep_door(&mut self) {
        self.action.play(Act::Push, None, 2);
        if keep::in_throne_room(self.player_pos) {
            self.teleport_player(keep::KEEP_EXIT);
            self.log_game("You leave Warlord Grukk's Stronghold.");
            return;
        }
        let grukk_alive = self
            .npcs
            .iter()
            .any(|n| n.kind == NpcKind::WarlordGrukk && n.is_alive());
        if !grukk_alive {
            self.log_game("The throne room is empty; Warlord Grukk will return soon.");
            return;
        }
        match self.keep.try_enter_grukk_room() {
            Ok((dest, msg)) => {
                self.player_pos = dest;
                self.player_prev_pos = dest;
                self.player_mid_pos = None;
                self.player_path.clear();
                self.log_game(msg);
            }
            Err(err) => self.log_game(err),
        }
    }
}
