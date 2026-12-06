use crate::bot_loops::{LoopRun, Target};
use crate::combat::{Npc, NpcKind};
use crate::data::loop_sheets::{Role, TOWN_SHEETS};
use crate::items::EquipmentBonus;
use crate::rng::gen_range;
use crate::rules::attack_type::MeleeType;
use crate::rules::depletion;
use crate::types::Rgb;
use crate::types::{
    ChatMessage, CombatStyle, HitSplat, ItemId, Skill, SkillSet, SplatKind, TilePos,
};
use crate::world::{ObjectKind, World};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotRole {
    FenwickWoodcutter,
    MillbrookCowSlayer,
    GoblinFighter,
    SwampFisher,
    SwampMiner,
    BankStanderMerchant,
    MarketTrader,
    RaiderBrawler,
    BlightPker,
}

#[derive(Debug, Clone)]
pub struct SimBot {
    pub id: usize,
    pub name: &'static str,
    pub role: BotRole,
    pub skills: SkillSet,
    pub pos: TilePos,
    pub prev_pos: TilePos,
    pub spawn_pos: TilePos,
    pub path: VecDeque<TilePos>,
    pub current_hp: u32,
    pub max_hp: u32,
    /// Counts ticks towards the next point of Hitpoints regeneration.
    pub hp_regen_ticks: u8,
    /// Ticks left of a death playing out where the bot fell; then it goes home healed.
    pub dying_ticks: u8,
    pub inventory_count: u8,
    pub target_npc_id: Option<usize>,
    pub target_obj_id: Option<usize>,
    pub action_cooldown: u8,
    pub chat_cooldown: u32,
    pub overhead_text: Option<(String, u8)>,
    pub level_up_firework_ticks: u8,
    pub hitsplats: Vec<HitSplat>,
    /// Ticks the health bar stays up after the last hitsplat (see `HitSplat::age`).
    pub hp_bar_ticks: u8,
    /// Outfit colours, as (r, g, b), for what armour doesn't cover. The renderer
    /// turns them into draw colours.
    pub shirt_color: Rgb,
    pub legs_color: Rgb,
    /// What the bot wears and wields (see `bot_gear`).
    pub worn: crate::bot_gear::Worn,
    /// Build, skin, hair and beard under the gear, fixed by the bot's name
    /// (`Appearance::for_bot`). Its clothes colours are the two above.
    pub appearance: crate::appearance::Appearance,
    /// The town loop this bot trains on (`bot_loops`), found on its first tick from the
    /// loop sheet data; None for bots with no loop near home.
    pub loop_run: Option<LoopRun>,
    /// Where on the loop it is heading or working now.
    pub loop_target: Option<Target>,
    /// Whether it has looked for its town's loop yet.
    pub joined_loop: bool,
    /// Items processed at the current station visit.
    pub processed: u8,
}

impl BotRole {
    /// The gathering skill a skilling bot trains, what it gathers when it has no town loop,
    /// and its XP per catch.
    fn skill_work(self) -> Option<(Skill, ObjectKind, u32)> {
        match self {
            BotRole::FenwickWoodcutter => Some((Skill::Woodcutting, ObjectKind::WillowTree, 68)),
            BotRole::SwampFisher => Some((Skill::Fishing, ObjectKind::FishingSpotNet, 10)),
            BotRole::SwampMiner => Some((Skill::Mining, ObjectKind::CopperRock, 18)),
            _ => None,
        }
    }
}

impl SimBot {
    /// Whether the overhead health bar is up: only in combat, while hitsplats show and for
    /// a few ticks after (OSRS wiki: Hitpoints).
    pub fn shows_hp_bar(&self) -> bool {
        self.hp_bar_ticks > 0 || !self.hitsplats.is_empty()
    }

    pub fn spawn_mmo_population() -> Vec<Self> {
        // (name, role, named anchor of its spot, Attack, Strength, Defence, shirt, legs, shield)
        let configs: [(
            &'static str,
            BotRole,
            &'static str,
            u32,
            u32,
            u32,
            Rgb,
            Rgb,
            bool,
        ); 24] = [
            // Millbrook & Fenwick Bots
            (
                "Moorlord_Aldric",
                BotRole::MillbrookCowSlayer,
                "Cow field Moorlord_Aldric's spot",
                60,
                65,
                55,
                (70, 185, 205),
                (70, 185, 205),
                true,
            ),
            (
                "aldric_fan99",
                BotRole::FenwickWoodcutter,
                "Fenwick aldric_fan99's spot",
                15,
                18,
                12,
                (65, 115, 55),
                (95, 70, 45),
                false,
            ),
            (
                "xX_SlayerGod_Xx",
                BotRole::MillbrookCowSlayer,
                "Cow field xX_SlayerGod_Xx's spot",
                32,
                35,
                30,
                (185, 190, 200),
                (185, 190, 200),
                true,
            ),
            (
                "wc_lvl_78_plz",
                BotRole::FenwickWoodcutter,
                "Fenwick wc_lvl_78_plz's spot",
                5,
                5,
                5,
                (145, 95, 50),
                (65, 85, 130),
                false,
            ),
            (
                "CowhideKing",
                BotRole::MillbrookCowSlayer,
                "Cow field CowhideKing's spot",
                20,
                22,
                20,
                (85, 105, 175),
                (85, 105, 175),
                true,
            ),
            (
                "GoblinBane",
                BotRole::GoblinFighter,
                "Farm strip GoblinBane's spot",
                8,
                9,
                7,
                (165, 110, 65),
                (165, 110, 65),
                true,
            ),
            (
                "noob_pker_42",
                BotRole::GoblinFighter,
                "Farm strip noob_pker_42's spot",
                4,
                6,
                1,
                (160, 45, 45),
                (40, 40, 45),
                false,
            ),
            (
                "ShrimpCatcher",
                BotRole::SwampFisher,
                "Marsh ShrimpCatcher's spot",
                1,
                1,
                1,
                (210, 180, 95),
                (85, 95, 125),
                false,
            ),
            (
                "FishLvl64",
                BotRole::SwampFisher,
                "Marsh FishLvl64's spot",
                10,
                10,
                10,
                (65, 135, 165),
                (55, 65, 85),
                false,
            ),
            (
                "OreMinerX",
                BotRole::SwampMiner,
                "Fenwick OreMinerX's spot",
                15,
                15,
                15,
                (115, 95, 75),
                (75, 75, 85),
                false,
            ),
            (
                "buying_wyrmbones",
                BotRole::BankStanderMerchant,
                "Millbrook buying_wyrmbones's spot",
                12,
                14,
                10,
                (140, 140, 145),
                (140, 140, 145),
                true,
            ),
            (
                "MillbrookGuide",
                BotRole::BankStanderMerchant,
                "Millbrook MillbrookGuide's spot",
                30,
                30,
                30,
                (185, 145, 55),
                (95, 65, 40),
                true,
            ),
            // Ashford Square & Trading Post Traders
            (
                "Market_Mercher",
                BotRole::MarketTrader,
                "Trading Post Market_Mercher's spot",
                55,
                55,
                55,
                (215, 175, 45),
                (45, 45, 55),
                true,
            ),
            (
                "doubling_money",
                BotRole::MarketTrader,
                "Trading Post doubling_money's spot",
                3,
                3,
                3,
                (130, 50, 155),
                (65, 45, 95),
                false,
            ),
            (
                "AshfordKing99",
                BotRole::MarketTrader,
                "Ashford AshfordKing99's spot",
                70,
                72,
                70,
                (70, 185, 205),
                (70, 185, 205),
                true,
            ),
            (
                "TrimmingStars",
                BotRole::MarketTrader,
                "Ashford TrimmingStars's spot",
                40,
                40,
                40,
                (70, 130, 85),
                (70, 130, 85),
                true,
            ),
            // Raiders' Camp Brawlers
            (
                "RaiderSlayer",
                BotRole::RaiderBrawler,
                "Raiders RaiderSlayer's spot",
                25,
                28,
                22,
                (85, 105, 175),
                (85, 105, 175),
                true,
            ),
            (
                "Str_Pure_99",
                BotRole::RaiderBrawler,
                "Raiders Str_Pure_99's spot",
                20,
                42,
                1,
                (165, 45, 45),
                (35, 35, 40),
                false,
            ),
            // Blightlands PKer Bots (North of Blightlands Ditch y < 26)
            (
                "3x_pure_pk_x3",
                BotRole::BlightPker,
                "Pker fields 3x_pure_pk_x3's spot",
                40,
                58,
                1,
                (35, 35, 40),
                (35, 35, 40),
                false,
            ),
            (
                "Gravetide",
                BotRole::BlightPker,
                "Pker fields Gravetide's spot",
                50,
                55,
                45,
                (65, 125, 65),
                (65, 125, 65),
                true,
            ),
            (
                "L00t_4_Me",
                BotRole::BlightPker,
                "Pker fields L00t_4_Me's spot",
                40,
                48,
                40,
                (70, 185, 205),
                (70, 185, 205),
                true,
            ),
            (
                "MarshPker",
                BotRole::BlightPker,
                "Pker fields MarshPker's spot",
                30,
                45,
                1,
                (155, 35, 35),
                (40, 40, 45),
                false,
            ),
            (
                "MageBanker",
                BotRole::BlightPker,
                "Pker fields MageBanker's spot",
                45,
                50,
                40,
                (45, 65, 145),
                (45, 65, 145),
                true,
            ),
            (
                "StarmetalMiner",
                BotRole::BlightPker,
                "Pker fields StarmetalMiner's spot",
                40,
                40,
                40,
                (70, 185, 205),
                (70, 185, 205),
                true,
            ),
        ];

        configs
            .into_iter()
            .enumerate()
            .map(
                |(idx, (name, role, spot, att, str_l, def, shirt, legs, shield))| {
                    let pos = crate::anchors::anchor(spot);
                    let mut skills = SkillSet::default();
                    skills.set_xp(Skill::Attack, SkillSet::xp_for_level(att));
                    skills.set_xp(Skill::Strength, SkillSet::xp_for_level(str_l));
                    skills.set_xp(Skill::Defence, SkillSet::xp_for_level(def));
                    let hp_lvl = ((att + str_l + def) / 3).max(10);
                    skills.set_xp(Skill::Hitpoints, SkillSet::xp_for_level(hp_lvl));
                    skills.set_xp(Skill::Woodcutting, SkillSet::xp_for_level(45));
                    skills.set_xp(Skill::Fishing, SkillSet::xp_for_level(35));
                    skills.set_xp(Skill::Mining, SkillSet::xp_for_level(30));

                    let worn = crate::bot_gear::bot_gear(idx + 1, role, &skills, shield);
                    SimBot {
                        id: idx + 1,
                        name,
                        role,
                        skills,
                        pos,
                        prev_pos: pos,
                        spawn_pos: pos,
                        path: VecDeque::new(),
                        current_hp: hp_lvl,
                        max_hp: hp_lvl,
                        hp_regen_ticks: 0,
                        dying_ticks: 0,
                        inventory_count: gen_range(2, 14),
                        target_npc_id: None,
                        target_obj_id: None,
                        action_cooldown: gen_range(1, 5),
                        chat_cooldown: gen_range(15, 70),
                        overhead_text: None,
                        level_up_firework_ticks: 0,
                        hitsplats: Vec::new(),
                        hp_bar_ticks: 0,
                        shirt_color: shirt,
                        legs_color: legs,
                        worn,
                        appearance: crate::appearance::Appearance::for_bot(name),
                        loop_run: None,
                        loop_target: None,
                        joined_loop: false,
                        processed: 0,
                    }
                },
            )
            .collect()
    }

    pub fn say(&mut self, msg: &str, chat_log: &mut Vec<ChatMessage>, is_trade: bool) {
        // Effect prefixes (`red:wave:`) show overhead; the chat box gets the plain words.
        self.overhead_text = Some((msg.to_string(), 7));
        chat_log.push(ChatMessage {
            sender: Some(self.name.to_string()),
            text: crate::chat_effects::strip(msg).to_string(),
            is_trade,
            is_game: false,
            ..Default::default()
        });
    }

    pub fn tick(
        &mut self,
        world: &mut World,
        npcs: &mut [Npc],
        player_pos: TilePos,
        player_combat: u32,
        chat_log: &mut Vec<ChatMessage>,
    ) -> bool {
        self.prev_pos = self.pos;
        // True on a tick this bot swings at the player; the sim rolls the hit against the
        // player's Defence, armour and prayers (`pker_hit`).
        let mut swung_at_player = false;
        if self.dying_ticks > 0 {
            self.dying_ticks -= 1;
            if self.dying_ticks == 0 {
                self.current_hp = self.max_hp;
                self.pos = self.spawn_pos;
                self.prev_pos = self.spawn_pos;
            }
            return false;
        }

        if let Some((_, ticks)) = &mut self.overhead_text {
            if *ticks > 1 {
                *ticks -= 1;
            } else {
                self.overhead_text = None;
            }
        }
        if self.level_up_firework_ticks > 0 {
            self.level_up_firework_ticks -= 1;
        }
        HitSplat::age(&mut self.hitsplats, &mut self.hp_bar_ticks);
        if self.action_cooldown > 0 {
            self.action_cooldown -= 1;
        }
        // Bots heal 1 HP per minute and their max HP follows their Hitpoints level,
        // just like the player's.
        self.max_hp = self.skills.get_level(Skill::Hitpoints);
        if self.current_hp < self.max_hp {
            self.hp_regen_ticks += 1;
            if self.hp_regen_ticks >= 100 {
                self.hp_regen_ticks = 0;
                self.current_hp += 1;
            }
        } else {
            self.hp_regen_ticks = 0;
            self.current_hp = self.max_hp;
        }

        // Ambient MMO chat when near player
        if self.chat_cooldown > 0 {
            self.chat_cooldown -= 1;
        } else if self.pos.chebyshev_distance(player_pos) <= 18 {
            self.chat_cooldown = gen_range(40, 120);
            match self.role {
                BotRole::FenwickWoodcutter => {
                    let lines = [
                        "wc lvls?",
                        "78",
                        "nice",
                        "selling willow logs 35gp ea",
                        "lag",
                    ];
                    self.say(lines[gen_range(0, lines.len())], chat_log, false);
                }
                BotRole::MillbrookCowSlayer => {
                    let lines = [
                        "selling cowhides 100gp ea!",
                        "str lvls?",
                        "bank sale!",
                        "gl",
                    ];
                    self.say(lines[gen_range(0, lines.len())], chat_log, false);
                }
                BotRole::GoblinFighter | BotRole::RaiderBrawler => {
                    let lines = ["att lvls?", "anyone got food?", "almost next lvl!"];
                    self.say(lines[gen_range(0, lines.len())], chat_log, false);
                }
                BotRole::SwampFisher => {
                    let lines = ["fish lvls?", "64", "anyone got a tinderbox?"];
                    self.say(lines[gen_range(0, lines.len())], chat_log, false);
                }
                BotRole::SwampMiner => {
                    let lines = ["mining lvls?", "buying starmetal pick 32k", "full inv brb"];
                    self.say(lines[gen_range(0, lines.len())], chat_log, false);
                }
                BotRole::BankStanderMerchant | BotRole::MarketTrader => {
                    let lines = [
                        "flash1:wave:selling starmetal sabre 25.5k!!",
                        "buying cowhides 100gp ea - press 123",
                        "free armour trimming!!",
                        "buying wyrm bones 10k",
                        "glow1:scroll:selling full starmetal 180k!!",
                    ];
                    self.say(lines[gen_range(0, lines.len())], chat_log, true);
                }
                BotRole::BlightPker => {
                    let lines = ["safer!!", "gl", "eat up noob", "red:shake:spec!!", "sit"];
                    self.say(lines[gen_range(0, lines.len())], chat_log, false);
                }
            }
        }
        // Move one step along active path
        if let Some(next_step) = self.path.pop_front() {
            if world.can_step(self.pos, next_step) {
                self.pos = next_step;
                return false;
            } else {
                self.path.clear();
            }
        }
        // A skilling bot trains on its town's loop when the loop sheets give it one.
        if !self.joined_loop {
            self.joined_loop = true;
            self.loop_run = (self.role.skill_work()).and_then(|(skill, _, _)| {
                LoopRun::for_bot(TOWN_SHEETS, world, skill, self.spawn_pos)
            });
        }
        if self.loop_run.is_some() {
            self.behave_on_loop(world, chat_log);
            return false;
        }
        // Full inventory -> bank at the nearest bank booth (else in front of Fenwick's counter).
        if self.inventory_count >= 28 {
            let bank_tile = world
                .objects
                .iter()
                .filter(|o| o.kind == ObjectKind::BankBooth)
                .map(|o| o.pos)
                .min_by_key(|p| p.chebyshev_distance(self.pos))
                .unwrap_or_else(|| world.anchor("Fenwick bank front"));
            if self.pos.chebyshev_distance(bank_tile) <= 2 {
                self.inventory_count = 0;
                self.action_cooldown = 3;
            } else if self.path.is_empty() {
                self.path = world.find_path(self.pos, bank_tile, true);
            }
            return false;
        }
        match self.role {
            BotRole::FenwickWoodcutter | BotRole::SwampFisher | BotRole::SwampMiner => {
                if let Some((skill, kind, xp)) = self.role.skill_work() {
                    self.behave_skiller(world, kind, skill, xp, chat_log);
                }
            }
            BotRole::MillbrookCowSlayer => {
                self.behave_combat(world, npcs, NpcKind::Cow, chat_log);
            }
            BotRole::GoblinFighter => {
                self.behave_combat(world, npcs, NpcKind::Goblin, chat_log);
            }
            BotRole::RaiderBrawler => {
                self.behave_combat(world, npcs, NpcKind::Raider, chat_log);
            }
            BotRole::BankStanderMerchant | BotRole::MarketTrader => {
                if gen_range(0, 22) == 0 && self.path.is_empty() {
                    let rx = self.spawn_pos.x + gen_range(-3, 4);
                    let ry = self.spawn_pos.y + gen_range(-3, 4);
                    let dest = TilePos::new(rx, ry);
                    if world.is_tile_walkable(dest) {
                        self.path = world.find_path(self.pos, dest, false);
                    }
                }
            }
            BotRole::BlightPker => {
                // Hunt a player across the Blightlands Ditch, but only one within this
                // bot's combat range at the current Blightlands levels.
                if self.can_pk(world, player_pos, player_combat)
                    && self.pos.chebyshev_distance(player_pos) <= 10
                {
                    if self.pos.chebyshev_distance(player_pos) <= 1 {
                        if self.action_cooldown == 0 {
                            self.action_cooldown = 4;
                            swung_at_player = true;
                            if gen_range(0, 4) == 0 {
                                self.say("taste vengeance!!", chat_log, false);
                            }
                        }
                    } else if self.path.is_empty() {
                        self.path = world.find_path(self.pos, player_pos, true);
                    }
                } else if gen_range(0, 12) == 0 && self.path.is_empty() {
                    // Roam the fields north of the ditch, never crossing back south.
                    let rx = self.spawn_pos.x + gen_range(-5, 6);
                    let ry =
                        (self.spawn_pos.y + gen_range(-4, 5)).min(crate::world::BLIGHT_DITCH_Y - 2);
                    let dest = TilePos::new(rx, ry);
                    if world.is_tile_walkable(dest) {
                        self.path = world.find_path(self.pos, dest, false);
                    }
                }
            }
        }
        swung_at_player
    }

    /// Whether this bot may fight a player of combat level `player_combat` at `player_pos`:
    /// both in the Blightlands, with the level gap within both Blightlands levels.
    /// https://oldschool.runescape.wiki/w/Wilderness#Wilderness_levels
    pub fn can_pk(&self, world: &World, player_pos: TilePos, player_combat: u32) -> bool {
        crate::rules::pvp::in_combat_range(
            self.skills.combat_level(),
            world.blight_level(self.pos),
            player_combat,
            world.blight_level(player_pos),
        )
    }

    /// One Blightlands PKer swing at the player: a slash with a mid-tier scimitar's
    /// bonuses, rolled like any melee hit against the player's Defence (with their stance),
    /// their slash defence bonus, and Ward against Melee (which cuts the hit by 40%).
    /// https://oldschool.runescape.wiki/w/Protect_from_Melee
    pub fn pker_hit(
        &self,
        player_def_level: u32,
        player_def_bonus: i32,
        player_warded: bool,
    ) -> u32 {
        let gear = EquipmentBonus {
            attack_slash: 45,
            melee_strength: 44,
            ..Default::default()
        };
        crate::combat::calculate_melee_hit(
            &self.skills,
            &gear,
            CombatStyle::Aggressive,
            MeleeType::Slash,
            &Default::default(),
            player_def_level,
            player_def_bonus,
            player_warded,
        )
    }
    /// One tick on the town loop (`bot_loops`): gather at the nearest source until the pack
    /// is full, cook or smelt it all at the nearest station (4 ticks an item, as OSRS's
    /// cooking: https://oldschool.runescape.wiki/w/Cooking), bank at the nearest store, and
    /// head back. With no store on the loop the bot drops what it made, as players
    /// power-training do.
    fn behave_on_loop(&mut self, world: &mut World, chat_log: &mut Vec<ChatMessage>) {
        let Some(mut run) = self.loop_run.take() else {
            return;
        };
        self.loop_step(&mut run, world, chat_log);
        self.loop_run = Some(run);
    }

    fn loop_step(&mut self, run: &mut LoopRun, world: &mut World, chat_log: &mut Vec<ChatMessage>) {
        if run.phase == Role::Source && self.inventory_count >= 28 {
            if let Some(t) = (self.loop_target.take()).or_else(|| run.target(world, self.pos)) {
                run.done_with(&t);
            }
            self.target_obj_id = None;
            self.processed = 0;
            return;
        }
        let Some(t) = self.loop_target.or_else(|| run.target(world, self.pos)) else {
            return; // nothing usable right now (a depleted rock): wait
        };
        self.loop_target = Some(t);
        if run.phase == Role::Source {
            let Some((skill, _, xp)) = self.role.skill_work() else {
                return;
            };
            let kind = match t.point.holds {
                crate::data::loop_sheets::Holds::Object(k) => k,
                crate::data::loop_sheets::Holds::Npc(_) => return,
            };
            self.target_obj_id = self.target_obj_id.or(t.object);
            self.behave_skiller(world, kind, skill, xp, chat_log);
            if self.target_obj_id.is_none() {
                // Used up or moved: the next tick picks the nearest one again.
                self.loop_target = None;
            }
            return;
        }
        if self.pos.chebyshev_distance(t.pos) > 1 {
            if self.path.is_empty() {
                self.path = world.find_path(self.pos, t.pos, true);
                if self.path.is_empty() {
                    self.loop_target = None;
                }
            }
            return;
        }
        if self.action_cooldown > 0 {
            return;
        }
        let finished = match run.phase {
            Role::Station if self.processed < self.inventory_count => {
                self.processed += 1;
                self.action_cooldown = 4;
                false
            }
            Role::Station => true,
            _ => {
                self.inventory_count = 0;
                self.action_cooldown = 3;
                true
            }
        };
        if finished {
            let banks = run.banks();
            if run.done_with(&t) && !banks {
                self.inventory_count = 0;
            }
            self.loop_target = None;
            self.processed = 0;
        }
    }

    fn behave_skiller(
        &mut self,
        world: &mut World,
        target_kind: ObjectKind,
        skill: Skill,
        xp_gain: u32,
        chat_log: &mut Vec<ChatMessage>,
    ) {
        if let Some(obj_id) = self.target_obj_id {
            if let Some(obj) = world.objects.iter_mut().find(|o| o.id == obj_id) {
                if obj.depleted_ticks > 0 {
                    self.target_obj_id = None;
                    return;
                }
                if self.pos.is_adjacent(obj.pos) {
                    if depletion::tree_timer(obj.kind).is_some() {
                        obj.cut_ticks += 1;
                    }
                    if self.action_cooldown == 0 {
                        self.action_cooldown = 4;
                        if gen_range(0, 100) < 42 {
                            self.inventory_count += 1;
                            if let Some(new_lvl) = self.skills.add_xp(skill, xp_gain) {
                                self.level_up_firework_ticks = 6;
                                self.say(
                                    &format!("woot! {} {}!", skill.name(), new_lvl),
                                    chat_log,
                                    false,
                                );
                            }
                            // Trees fall by the woodcutting rules; a rock empties on
                            // every ore.
                            let empties = match obj.kind {
                                ObjectKind::FishingSpotNet => false,
                                k @ (ObjectKind::Tree
                                | ObjectKind::OakTree
                                | ObjectKind::WillowTree) => {
                                    depletion::log_fells_tree(k, obj.cut_ticks)
                                }
                                _ => true,
                            };
                            if empties {
                                obj.deplete(depletion::respawn_ticks(obj.kind));
                                obj.cut_ticks = 0;
                                self.target_obj_id = None;
                            }
                        }
                    }
                } else if self.path.is_empty() {
                    let target = obj.pos;
                    self.path = world.find_path(self.pos, target, true);
                }
                return;
            } else {
                self.target_obj_id = None;
            }
        }
        if let Some(obj) = world
            .objects
            .iter()
            .filter(|o| o.kind == target_kind && o.depleted_ticks == 0)
            .min_by_key(|o| self.pos.manhattan_distance(o.pos))
        {
            self.target_obj_id = Some(obj.id);
            self.path = world.find_path(self.pos, obj.pos, true);
        }
    }
    fn behave_combat(
        &mut self,
        world: &mut World,
        npcs: &mut [Npc],
        target_kind: NpcKind,
        chat_log: &mut Vec<ChatMessage>,
    ) {
        if let Some(npc_id) = self.target_npc_id {
            if let Some(npc) = npcs.iter_mut().find(|n| n.id == npc_id && n.is_alive()) {
                // Same tile counts as in reach, like the player's melee check.
                if self.pos.chebyshev_distance(npc.pos) <= 1 {
                    if self.action_cooldown == 0 {
                        self.action_cooldown = 4;
                        let max_hit = (self.skills.get_level(Skill::Strength) / 8 + 2).min(11);
                        let dmg = gen_range(0, max_hit + 1);
                        npc.current_hp = npc.current_hp.saturating_sub(dmg);
                        npc.hitsplats
                            .push(HitSplat::by_other(dmg, SplatKind::Damage));
                        npc.target_bot_id = Some(self.id);
                        if dmg > 0 {
                            if let Some(new_lvl) = self.skills.add_xp(Skill::Strength, dmg * 4) {
                                self.level_up_firework_ticks = 6;
                                self.say(&format!("gz me! {} str!", new_lvl), chat_log, false);
                            }
                            // 1.33 Hitpoints XP per damage, kept in tenths.
                            self.skills.add_xp_tenths(Skill::Hitpoints, dmg * 40 / 3);
                        }
                        if npc.current_hp == 0 {
                            npc.die();
                            let drops = npc.kind.roll_drops();
                            for d in drops {
                                if matches!(d.id, ItemId::Cowhide | ItemId::Feather | ItemId::Coins)
                                {
                                    self.inventory_count = (self.inventory_count + 1).min(28);
                                } else {
                                    world.spawn_ground_item(d, npc.pos);
                                }
                            }
                            self.target_npc_id = None;
                        }
                    }
                } else if self.path.is_empty() {
                    self.path = world.find_path(self.pos, npc.pos, true);
                }
                return;
            } else {
                self.target_npc_id = None;
            }
        }
        if let Some(npc) = npcs
            .iter_mut()
            .filter(|n| {
                n.kind == target_kind
                    && n.is_alive()
                    && n.target_bot_id.is_none()
                    && !n.target_player
            })
            .min_by_key(|n| self.pos.manhattan_distance(n.pos))
        {
            // Claim the NPC right away so other bots don't pile onto it.
            npc.target_bot_id = Some(self.id);
            self.target_npc_id = Some(npc.id);
            self.path = world.find_path(self.pos, npc.pos, true);
        }
    }
}
