//! Getting around: transport stations, travel between stops, and teleporting.

use crate::assets::anim::Act;
use crate::sim::command::Command;
use crate::sim::state::GameState;
use crate::types::{ItemId, Skill, TilePos};
use crate::ui::frame;
use crate::ui::{MenuOption, RightClickMenu};
use crate::world::{ObjectKind, TransportKind};
use driftmoor_core::rules::fairy_rings;
use driftmoor_core::rules::transport::{self, Fare};
use macroquad::prelude::*;

impl GameState {
    /// Clicked a ladder, ship, spirit tree... Travel straight there if the network has
    /// one other stop, otherwise offer a menu of destinations.
    pub(crate) fn use_station(&mut self, object_id: usize) {
        let climbs = &self.world.climbs;
        if let Some(ci) = climbs.iter().position(|c| c.object_id == object_id) {
            self.use_climb(ci);
            return;
        }
        let Some(si) = self
            .world
            .stations
            .iter()
            .position(|s| s.object_id == object_id)
        else {
            return;
        };
        if !self.station_unlocked(si) {
            return;
        }
        let network = self.world.stations[si].network;
        let dests = transport::destinations(&self.world.stations, si);
        self.travel_from = Some(si);
        if transport::is_random(network) && !dests.is_empty() {
            // An obelisk picks the stop: any other obelisk, at random.
            // https://oldschool.runescape.wiki/w/Wilderness_Obelisk
            self.travel_last = false;
            let d = dests[crate::rng::gen_range(0, dests.len())];
            self.log_game("The obelisk hums, and old magic flings you across the Blightlands!");
            self.apply_command(Command::Travel(d));
            return;
        }
        let travel_last = self.travel_last;
        if network == "Fairy rings" && !travel_last {
            // A ring is dialled, not picked from a list: open the dials at the last code.
            let code = (self.last_trip.get(network))
                .and_then(|&d| fairy_rings::code_of(self.world.stations[d].name))
                .unwrap_or([0, 0, 0]);
            self.note_fairy_ring(self.world.stations[si].name);
            self.ui.fairy_dial = Some((si, code));
            self.window_anchor = Some(self.player_pos);
            return;
        }
        let last = std::mem::take(&mut self.travel_last)
            .then(|| self.last_trip.get(network).copied())
            .flatten()
            .filter(|d| dests.contains(d));
        if let Some(d) = last {
            self.apply_command(Command::Travel(d));
            return;
        }
        match dests.len() {
            0 => self.log_game("It doesn't lead anywhere right now."),
            1 => self.apply_command(Command::Travel(dests[0])),
            _ => {
                let color = Color::from_rgba(120, 220, 255, 255);
                let mut options: Vec<MenuOption> = dests
                    .iter()
                    .map(|&d| MenuOption {
                        label: "Travel to ".to_string(),
                        target_name: format!(
                            "{}{}",
                            self.world.stations[d].name,
                            self.fare_label(si, d)
                        ),
                        target_color: color,
                        target_level: None,
                        action: Command::Travel(d),
                    })
                    .collect();
                // The last stop taken here goes first.
                if let Some(&d) = self.last_trip.get(network).filter(|d| dests.contains(d)) {
                    options.insert(
                        0,
                        MenuOption {
                            label: "Last-destination ".to_string(),
                            target_name: self.world.stations[d].name.to_string(),
                            target_color: color,
                            target_level: None,
                            action: Command::Travel(d),
                        },
                    );
                }
                let free = frame::layout().free;
                self.ui.context_menu = Some(RightClickMenu {
                    x: free.x + free.w / 2.0 - 125.0,
                    y: free.y + 40.0,
                    options,
                });
                self.log_game(format!("{}: choose a destination.", network));
            }
        }
    }

    /// Clicked a staircase or ladder between floors: one plane up or down, landing beside
    /// it. A middle-floor one asks which way (as OSRS's "Climb" does), unless Climb-up or
    /// Climb-down was chosen.
    /// https://oldschool.runescape.wiki/w/Staircase
    fn use_climb(&mut self, ci: usize) {
        let c = self.world.climbs[ci];
        let to = match (self.climb_dir.take(), c.up, c.down) {
            (Some(true), Some(up), _) | (None, Some(up), None) => up,
            (Some(false), _, Some(down)) | (None, None, Some(down)) => down,
            (None, Some(_), Some(_)) => {
                let color = Color::from_rgba(120, 220, 255, 255);
                let name = self.world.objects.iter().find(|o| o.id == c.object_id);
                let name = name.map_or("Staircase", |o| o.kind.name());
                let options = [
                    ("Climb-up ", Command::ClimbUp(c.object_id)),
                    ("Climb-down ", Command::ClimbDown(c.object_id)),
                ]
                .into_iter()
                .map(|(label, action)| MenuOption {
                    label: label.to_string(),
                    target_name: name.to_string(),
                    target_color: color,
                    target_level: None,
                    action,
                })
                .collect();
                let free = frame::layout().free;
                self.ui.context_menu = Some(RightClickMenu {
                    x: free.x + free.w / 2.0 - 125.0,
                    y: free.y + 40.0,
                    options,
                });
                self.log_game("Climb up or down?");
                return;
            }
            _ => {
                self.log_game("It doesn't go that way.");
                return;
            }
        };
        let up = driftmoor_core::floors::plane(to) > driftmoor_core::floors::plane(c.pos);
        self.teleport_player(to);
        self.action.play(Act::Climb, None, 3);
        self.log_game(match up {
            true => "You climb up.",
            false => "You climb down.",
        });
    }

    /// Whether the player has unlocked station `si`'s network; says what's missing if not.
    fn station_unlocked(&mut self, si: usize) -> bool {
        let Some(quest) = self.world.stations.get(si).and_then(|s| s.requires) else {
            return true;
        };
        if self.quests.status(quest) == crate::quests::QuestStatus::Completed {
            return true;
        }
        let network = self.world.stations[si].network;
        self.log_game(format!(
            "You need to complete {} before the {} will take you.",
            quest.name(),
            network.to_lowercase()
        ));
        false
    }

    /// What a trip costs, for the destination menu: " (1,200 gp)", " (1 willow logs)"...
    fn fare_label(&self, from: usize, to: usize) -> String {
        match transport::fare(&self.world.stations, from, to) {
            Fare::Free => String::new(),
            Fare::Coins(c) => format!(" ({} gp)", driftmoor_core::text::commas(c as u64)),
            Fare::Log { log, .. } => format!(" (1 {})", log.def().name.to_lowercase()),
            Fare::Canoe { stops } => {
                format!(" (Woodcutting {})", transport::canoe_for(stops).level)
            }
        }
    }

    /// Takes the fare for a trip. Returns false, with a message, when the player can't pay.
    fn pay_fare(&mut self, from: usize, to: usize) -> bool {
        match transport::fare(&self.world.stations, from, to) {
            Fare::Free => true,
            Fare::Coins(cost) => {
                if self.inventory.count(ItemId::Coins) < cost {
                    self.log_game(format!(
                        "You need {} coins for that trip.",
                        driftmoor_core::text::commas(cost as u64)
                    ));
                    return false;
                }
                self.inventory.remove_amount(ItemId::Coins, cost);
                true
            }
            Fare::Log { log, firemaking } => {
                if self.skills.get_level(Skill::Firemaking) < firemaking {
                    self.log_game(format!(
                        "You need a Firemaking level of {firemaking} to fly the balloon there."
                    ));
                    return false;
                }
                if !self.inventory.remove_amount(log, 1) {
                    self.log_game(format!(
                        "The balloon needs 1 {} to fly there.",
                        log.def().name.to_lowercase()
                    ));
                    return false;
                }
                true
            }
            Fare::Canoe { stops } => {
                let canoe = transport::canoe_for(stops);
                if !self.has_item(ItemId::BronzeAxe) && !self.has_item(ItemId::StarmetalAxe) {
                    self.log_game("You need an axe to shape a canoe.");
                    return false;
                }
                if self.skills.get_level(Skill::Woodcutting) < canoe.level {
                    self.log_game(format!(
                        "You need a Woodcutting level of {} to shape a canoe that goes that far.",
                        canoe.level
                    ));
                    return false;
                }
                self.grant_xp(Skill::Woodcutting, canoe.xp);
                self.log_game(format!("You shape a {} and paddle off.", canoe.name));
                true
            }
        }
    }

    pub(crate) fn travel(&mut self, dest: usize) {
        let Some(from) = self.travel_from.take() else {
            return;
        };
        let (Some(src), Some(dst)) = (
            self.world.stations.get(from).cloned(),
            self.world.stations.get(dest).cloned(),
        ) else {
            return;
        };
        if src.network != dst.network || self.player_pos.chebyshev_distance(src.pos) > 3 {
            self.log_game("You need to be at the departure point to travel.");
            return;
        }
        if !transport::destinations(&self.world.stations, from).contains(&dest) {
            self.log_game("It doesn't lead there.");
            return;
        }
        if src.network == "Fairy rings" {
            let wielded = (self.equipment.worn.get(&crate::types::EquipSlot::Weapon))
                .is_some_and(|w| w.id == fairy_rings::STAFF);
            if !wielded {
                self.log_game("The ring won't stir without a glimmer staff in your hand.");
                return;
            }
            self.note_fairy_ring(src.name);
            self.note_fairy_ring(dst.name);
        }
        if !self.station_unlocked(from) || !self.pay_fare(from, dest) {
            return;
        }
        // A random network has no last stop to go back to.
        if !transport::is_random(src.network) {
            self.last_trip.insert(src.network, dest);
        }
        let kind = self
            .world
            .objects
            .iter()
            .find(|o| o.id == src.object_id)
            .map(|o| o.kind);
        self.teleport_player(dst.arrive);
        let act = match kind {
            Some(ObjectKind::Transport(
                TransportKind::LadderDown
                | TransportKind::LadderUp
                | TransportKind::Trapdoor
                | TransportKind::StairsDown
                | TransportKind::StairsUp
                | TransportKind::CaveEntrance
                | TransportKind::CaveExit,
            )) => Act::Climb,
            Some(ObjectKind::Transport(
                TransportKind::SpiritTree
                | TransportKind::FairyRing
                | TransportKind::Obelisk
                | TransportKind::Portal
                | TransportKind::Lever,
            )) => Act::Teleport,
            _ => Act::Board,
        };
        self.action.play(act, None, 3);
        self.log_game(format!("You arrive at {}.", dst.name));
    }

    /// Adds a ring to the travel log.
    fn note_fairy_ring(&mut self, name: &str) {
        if !self.fairy_log.iter().any(|n| n == name) {
            self.fairy_log.push(name.to_string());
        }
    }

    /// Travels from the ring the dial window was opened at to the ring with `code`.
    pub(crate) fn dial_fairy_ring(&mut self, code: fairy_rings::Code) {
        let Some((from, _)) = self.ui.fairy_dial.take() else {
            return;
        };
        self.window_anchor = None;
        let dest = fairy_rings::ring_of(code).and_then(|name| {
            (self.world.stations.iter()).position(|s| s.network == "Fairy rings" && s.name == name)
        });
        match dest {
            Some(d) if d != from => {
                self.travel_from = Some(from);
                self.travel(d);
            }
            Some(_) => self.log_game("That is the ring you are standing in."),
            None => self.log_game(format!(
                "You turn the dials to {}, but nothing answers.",
                fairy_rings::code_name(code)
            )),
        }
    }

    pub(crate) fn teleport_player(&mut self, pos: TilePos) {
        self.player_pos = pos;
        self.player_prev_pos = pos;
        self.player_mid_pos = None;
        self.player_path.clear();
        self.pending_interaction = None;
        self.close_windows();
    }
}

impl GameState {
    /// Plans the route guide's walk to `goal` (`None` clears it).
    pub(crate) fn set_route(&mut self, goal: Option<TilePos>) {
        let Some(goal) = goal else {
            if !self.route.is_empty() {
                self.log_game("Route cleared.".to_string());
            }
            self.route.clear();
            return;
        };
        // A click on water or a wall aims for the nearest walkable tile.
        let walkable = (0..=8).find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| TilePos::new(goal.x + dx, goal.y + dy)))
                .find(|&p| self.world.is_tile_walkable(p))
        });
        let Some(goal) = walkable else {
            self.log_game("You can't walk there.".to_string());
            return;
        };
        let path = self.world.long_route(self.player_pos, goal);
        if path.is_empty() {
            self.route.clear();
            self.log_game("There is no way to walk there from here.".to_string());
            return;
        }
        self.route = path.into_iter().collect();
        self.log_game(format!(
            "Route set: about {} tiles. Follow the dots.",
            self.route.len()
        ));
    }

    /// Drops the route behind the player, and the whole route on arrival.
    pub(crate) fn follow_route(&mut self) {
        let Some(&goal) = self.route.last() else {
            return;
        };
        let me = self.player_pos;
        let d = |p: &TilePos| (p.x - me.x).abs().max((p.y - me.y).abs());
        if d(&goal) <= 1 {
            self.route.clear();
            self.log_game("You have reached the end of your route.".to_string());
            return;
        }
        // The furthest tile along that the player is beside counts as reached.
        if let Some(i) = self.route.iter().rposition(|p| d(p) <= 1) {
            self.route.drain(..=i);
        }
    }
}
