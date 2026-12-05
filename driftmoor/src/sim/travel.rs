//! Getting around: transport stations, travel between stops, and teleporting.

use crate::assets::anim::Act;
use crate::ui::frame;
use crate::sim::command::Command;
use crate::sim::state::GameState;
use crate::types::{ItemId, Skill, TilePos};
use driftmoor_core::rules::transport::{self, Fare};
use crate::ui::{MenuOption, RightClickMenu};
use crate::world::{ObjectKind, TransportKind};
use macroquad::prelude::*;

impl GameState {
    /// Clicked a ladder, ship, spirit tree... Travel straight there if the network has
    /// one other stop, otherwise offer a menu of destinations.
    pub(crate) fn use_station(&mut self, object_id: usize) {
        let Some(si) = self
            .world
            .stations
            .iter()
            .position(|s| s.object_id == object_id)
        else {
            return;
        };
        let network = self.world.stations[si].network;
        let dests: Vec<usize> = (0..self.world.stations.len())
            .filter(|&i| i != si && self.world.stations[i].network == network)
            .collect();
        self.travel_from = Some(si);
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
                self.ui.context_menu = Some(RightClickMenu {
                    x: frame::VIEW_X + frame::VIEW_W / 2.0 - 125.0,
                    y: frame::VIEW_Y + 40.0,
                    options,
                });
                self.log_game(format!("{}: choose a destination.", network));
            }
        }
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
        if !self.pay_fare(from, dest) {
            return;
        }
        self.last_trip.insert(src.network, dest);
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

    pub(crate) fn teleport_player(&mut self, pos: TilePos) {
        self.player_pos = pos;
        self.player_prev_pos = pos;
        self.player_mid_pos = None;
        self.player_path.clear();
        self.pending_interaction = None;
        self.close_windows();
    }
}
