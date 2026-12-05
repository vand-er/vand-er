//! Getting around: transport stations, travel between stops, and teleporting.

use crate::assets::anim::Act;
use crate::ui::frame;
use crate::sim::command::Command;
use crate::sim::state::GameState;
use crate::types::{ItemId, TilePos};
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
        match dests.len() {
            0 => self.log_game("It doesn't lead anywhere right now."),
            1 => self.apply_command(Command::Travel(dests[0])),
            _ => {
                let cost = self.world.stations[si].cost;
                let options: Vec<MenuOption> = dests
                    .iter()
                    .map(|&d| MenuOption {
                        label: "Travel to ".to_string(),
                        target_name: if cost > 0 {
                            format!(
                                "{} ({} gp)",
                                self.world.stations[d].name,
                                driftmoor_core::text::commas(cost as u64)
                            )
                        } else {
                            self.world.stations[d].name.to_string()
                        },
                        target_color: Color::from_rgba(120, 220, 255, 255),
                        target_level: None,
                        action: Command::Travel(d),
                    })
                    .collect();
                self.ui.context_menu = Some(RightClickMenu {
                    x: frame::VIEW_X + frame::VIEW_W / 2.0 - crate::ui::menu_width(&options) / 2.0,
                    y: frame::VIEW_Y + 40.0,
                    options,
                });
                self.log_game(format!("{}: choose a destination.", network));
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
        if src.cost > 0 {
            if self.inventory.count(ItemId::Coins) < src.cost {
                self.log_game(format!(
                    "You need {} coins for that trip.",
                    driftmoor_core::text::commas(src.cost as u64)
                ));
                return;
            }
            self.inventory.remove_amount(ItemId::Coins, src.cost);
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

    pub(crate) fn teleport_player(&mut self, pos: TilePos) {
        self.player_pos = pos;
        self.player_prev_pos = pos;
        self.player_path.clear();
        self.pending_interaction = None;
        self.close_windows();
    }
}
