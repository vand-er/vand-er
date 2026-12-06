//! The two table-driven checks of the loop sheets (`driftmoor_core::data::loop_sheets`,
//! spec #284). They live in the game crate because they build a whole game.
//!
//! - `world` (Seam 1, no ticks): every loop point's named anchor exists and holds its station
//!   or source, every leg walks as far as the sheet says, every steward is placed and
//!   reachable, and every building door opens onto a walkable tile.
//! - `bots` (Seam 2, Commands and ticks): a bot runs each loop once, within its tick limit,
//!   and gains what the sheet expects.

#[cfg(test)]
mod world {
    use crate::GameState;
    use crate::combat::NpcKind;
    use crate::types::{TilePos, in_map, tile_index};
    use crate::world::World;
    use driftmoor_core::data::loop_sheets::{Holds, Leg, TOWN_SHEETS, TownSheet};
    use driftmoor_core::respawn::RESPAWN_POINTS;

    /// Tiles a player can stand on to use something at `p`: beside it, not diagonal, on the
    /// same side of any wall.
    pub(crate) fn stand_tiles(w: &World, p: TilePos) -> Vec<TilePos> {
        [(0, 1), (1, 0), (0, -1), (-1, 0)]
            .into_iter()
            .map(|(dx, dy)| TilePos::new(p.x + dx, p.y + dy))
            .filter(|&t| w.is_tile_walkable(t) && w.edges_open(t, p))
            .collect()
    }

    /// The walk of a leg in tiles: from the best tile beside its start to a tile beside its end,
    /// opening doors on the way. None when there is no walk.
    fn leg_walk(w: &World, from: TilePos, to: TilePos) -> Option<u32> {
        stand_tiles(w, from)
            .into_iter()
            .filter_map(|s| {
                let route = w.long_route(s, to);
                (!route.is_empty() || s.is_adjacent(to)).then_some(route.len() as u32)
            })
            .min()
    }

    /// Whether what a point declares stands at `at`.
    fn holds(g: &GameState, at: TilePos, what: Holds) -> bool {
        match what {
            Holds::Object(kind) => g
                .world
                .objects
                .iter()
                .any(|o| o.kind == kind && o.pos == at),
            Holds::Npc(kind) => g.npcs.iter().any(|n| n.kind == kind && n.pos == at),
        }
    }

    /// Where the nearest thing of that kind stands, to help fix a moved anchor.
    fn nearest(g: &GameState, at: TilePos, what: Holds) -> Option<TilePos> {
        let spots: Vec<TilePos> = match what {
            Holds::Object(kind) => (g.world.objects.iter())
                .filter(|o| o.kind == kind)
                .map(|o| o.pos)
                .collect(),
            Holds::Npc(kind) => (g.npcs.iter())
                .filter(|n| n.kind == kind)
                .map(|n| n.pos)
                .collect(),
        };
        spots.into_iter().min_by_key(|p| p.chebyshev_distance(at))
    }

    /// Everything in the generated world that disagrees with the sheets, as readable lines.
    pub(crate) fn sheet_problems(g: &GameState, sheets: &[TownSheet]) -> Vec<String> {
        let mut bad = Vec::new();
        for s in sheets {
            for l in s.loops {
                let at = format!("{} ({}) {}", s.town, s.counterpart, l.name);
                for p in l.points {
                    match g.world.find_anchor(p.anchor) {
                        None => bad.push(format!("{at}: no anchor named '{}'", p.anchor)),
                        Some(pos) if !holds(g, pos, p.holds) => bad.push(format!(
                            "{at}: anchor '{}' at {:?} should hold {:?} ({:?}), but doesn't; \
                             the nearest is at {:?}",
                            p.anchor,
                            pos,
                            p.holds,
                            p.role,
                            nearest(g, pos, p.holds)
                        )),
                        Some(_) => {}
                    }
                }
                for leg in l.legs {
                    if let Some(problem) = leg_problem(&g.world, leg) {
                        bad.push(format!("{at}: {problem}"));
                    }
                }
            }
        }
        bad
    }

    fn leg_problem(w: &World, leg: &Leg) -> Option<String> {
        let name = format!("leg '{}' -> '{}'", leg.from, leg.to);
        let (Some(a), Some(b)) = (w.find_anchor(leg.from), w.find_anchor(leg.to)) else {
            return Some(format!("{name}: an end has no anchor"));
        };
        let Some(walk) = leg_walk(w, a, b) else {
            return Some(format!("{name}: no walk between {a:?} and {b:?}"));
        };
        (walk.abs_diff(leg.tiles) > leg.tolerance).then(|| {
            format!(
                "{name}: walks {walk} tiles, the sheet says {} (within {})",
                leg.tiles, leg.tolerance
            )
        })
    }

    /// Every town steward placed, and reachable from Millbrook.
    fn steward_problems(g: &GameState) -> Vec<String> {
        let seen =
            crate::worldgen_tests::reach::reachable(&g.world, g.world.anchor("Millbrook start"));
        let reached = |p: TilePos| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    let n = TilePos::new(p.x + dx, p.y + dy);
                    in_map(n.x, n.y) && seen[tile_index(n.x, n.y)]
                })
            })
        };
        let mut bad = Vec::new();
        for (i, r) in RESPAWN_POINTS.iter().enumerate() {
            let steward = g.npcs.iter().find(|n| n.kind == NpcKind::Steward(i as u8));
            match steward {
                None => bad.push(format!("{}: no steward placed", r.town)),
                Some(n) if !reached(n.pos) => bad.push(format!(
                    "{}: steward at {:?} can't be reached from Millbrook",
                    r.town, n.pos
                )),
                Some(_) => {}
            }
        }
        bad
    }

    /// Every building's doors (#292): each is a door object on its building's rim, in an
    /// edge with no wall, opening onto a walkable tile reachable from Millbrook. A building
    /// with no door must have no way inside (a closed turret).
    fn door_problems(w: &World) -> Vec<String> {
        use crate::world::ObjectKind;
        let seen = crate::worldgen_tests::reach::reachable(w, w.anchor("Millbrook start"));
        let reached = |p: TilePos| in_map(p.x, p.y) && seen[tile_index(p.x, p.y)];
        let mut bad = Vec::new();
        if w.buildings.len() < 300 {
            bad.push(format!("only {} buildings recorded", w.buildings.len()));
        }
        for b in w.buildings.iter() {
            let open_inside = (b.min.y..=b.max.y)
                .flat_map(|y| (b.min.x..=b.max.x).map(move |x| TilePos::new(x, y)))
                .any(|p| b.covers(p) && !b.on_rim(p) && reached(p));
            if b.doors.is_empty() && open_inside {
                bad.push(format!(
                    "building {:?}..{:?} has a way in but no door",
                    b.min, b.max
                ));
            }
            for d in &b.doors {
                let out = d.outside();
                let object = w.object_at(d.pos).map(|o| o.kind);
                let ok = matches!(object, Some(ObjectKind::Door(s, _)) if s == d.side)
                    && b.on_rim(d.pos)
                    && !b.covers(out)
                    && w.get_terrain(d.pos).is_walkable()
                    && w.is_tile_walkable(out)
                    && w.can_step_opening_doors(d.pos, out)
                    && reached(out);
                if !ok {
                    bad.push(format!(
                        "building {:?}..{:?}: door at {:?} ({:?}, object {:?}) opens onto {:?} \
                         (walkable {}, steps {}, reached {})",
                        b.min,
                        b.max,
                        d.pos,
                        d.side,
                        object,
                        w.get_terrain(out),
                        w.is_tile_walkable(out),
                        w.can_step_opening_doors(d.pos, out),
                        reached(out)
                    ));
                }
            }
        }
        bad
    }

    #[test]
    fn the_generated_world_matches_every_loop_sheet() {
        let g = GameState::new_headless();
        let mut bad = sheet_problems(&g, TOWN_SHEETS);
        bad.extend(steward_problems(&g));
        bad.extend(door_problems(&g.world));
        assert!(
            bad.is_empty(),
            "the generated world disagrees with the loop sheets:\n{}",
            bad.join("\n")
        );
    }

    /// A sheet that says a leg is longer than the world's walk fails, naming the town, the
    /// loop, the leg and both distances.
    #[test]
    fn a_wrong_leg_distance_is_reported_readably() {
        use driftmoor_core::data::loop_sheets::{Loop, leg};
        const L: Loop = TOWN_SHEETS[0].loops[0];
        const WRONG: &[Loop] = &[Loop {
            legs: &[leg(L.legs[0].from, L.legs[0].to, L.legs[0].tiles + 20)],
            ..L
        }];
        let g = GameState::new_headless();
        let bad = sheet_problems(
            &g,
            &[TownSheet {
                loops: WRONG,
                ..TOWN_SHEETS[0]
            }],
        );
        let start = "Millbrook (Lumbridge) fishing to range: leg 'Millbrook marsh fishing spot' \
                     -> 'Millbrook castle range': walks ";
        let end = format!(" tiles, the sheet says {} (within 2)", L.legs[0].tiles + 20);
        assert!(
            bad.len() == 1 && bad[0].starts_with(start) && bad[0].ends_with(&end),
            "{bad:?}"
        );
    }
}

#[cfg(test)]
mod bots {
    use super::world::stand_tiles;
    use crate::GameState;
    use crate::items::Inventory;
    use crate::sim::command::Command;
    use crate::world::SPOT_ROAM;
    use driftmoor_core::data::loop_sheets::{Gain, Holds, Loop, LoopPoint, Role, TOWN_SHEETS};

    /// A bot running one loop: a fresh character carrying only the loop's kit, driven by the
    /// same Commands a player's clicks send. It counts the ticks it spends.
    struct LoopBot {
        g: GameState,
        ticks: u32,
        limit: u32,
    }

    impl LoopBot {
        fn new(l: &Loop) -> Self {
            crate::rng::seed(285);
            let mut g = GameState::new_headless();
            g.random_events.ticks_until_next_roll = u32::MAX / 2;
            g.inventory = Inventory::default();
            for &id in l.trip.kit {
                g.inventory.add_or_overflow(id, 1);
            }
            Self {
                g,
                ticks: 0,
                limit: l.trip.tick_limit,
            }
        }

        /// Ticks until `done` holds; an error once the trip's tick limit is used up.
        fn until(&mut self, what: &str, done: impl Fn(&GameState) -> bool) -> Result<(), String> {
            while !done(&self.g) {
                if self.ticks >= self.limit {
                    return Err(format!(
                        "still {what} when the {} tick limit ran out",
                        self.limit
                    ));
                }
                self.g.game_tick();
                self.ticks += 1;
            }
            Ok(())
        }

        fn idle(g: &GameState) -> bool {
            g.pending_interaction.is_none() && g.player_path.is_empty() && g.making.is_none()
        }

        /// The object a point's anchor holds. A fishing spot moves around its home every
        /// 250 to 530 ticks (https://oldschool.runescape.wiki/w/Fishing_spots), so the anchor
        /// is its home and the bot takes the nearest one of the kind within its roam.
        fn object_at(&self, p: &LoopPoint) -> Result<usize, String> {
            let at = (self.g.world.find_anchor(p.anchor))
                .ok_or_else(|| format!("no anchor named '{}'", p.anchor))?;
            let Holds::Object(kind) = p.holds else {
                return Err(format!(
                    "'{}': the loop bot can't use {:?} yet",
                    p.anchor, p.holds
                ));
            };
            (self.g.world.objects.iter())
                .filter(|o| o.kind == kind && o.pos.chebyshev_distance(at) <= SPOT_ROAM)
                .min_by_key(|o| o.pos.chebyshev_distance(at))
                .map(|o| o.id)
                .ok_or_else(|| format!("'{}': no {:?} at {:?}", p.anchor, kind, at))
        }

        /// Clicks a point and does its work there: gathers until the pack is full at a
        /// source (clicking the spot again where it moved to, as a player does), makes all
        /// at a station.
        fn work(&mut self, p: &LoopPoint) -> Result<(), String> {
            let id = self.object_at(p)?;
            self.g.apply_command(Command::InteractObject(id));
            match p.role {
                Role::Source => loop {
                    self.until(&format!("gathering at '{}'", p.anchor), |g| {
                        g.inventory.is_full() || Self::idle(g)
                    })?;
                    if self.g.inventory.is_full() {
                        return Ok(());
                    }
                    let id = self.object_at(p)?;
                    self.g.apply_command(Command::InteractObject(id));
                },
                Role::Station => {
                    let walking = format!("walking to '{}'", p.anchor);
                    self.until(&walking, |g| g.ui.make_menu.is_some() || Self::idle(g))?;
                    let first = self
                        .g
                        .ui
                        .make_menu
                        .as_ref()
                        .and_then(|m| m.first().copied());
                    if let Some(first) = first {
                        self.g.apply_command(Command::Make(first.job, 0));
                    }
                    self.until(&format!("working at '{}'", p.anchor), Self::idle)
                }
                Role::Store => Err(format!("'{}': the loop bot can't bank yet", p.anchor)),
            }
        }

        /// Walks back beside the first point, ending the round trip.
        fn walk_back(&mut self, p: &LoopPoint) -> Result<(), String> {
            let at = (self.g.world.find_anchor(p.anchor))
                .ok_or_else(|| format!("no anchor named '{}'", p.anchor))?;
            let stands = stand_tiles(&self.g.world, at);
            let home = *(stands.first()).ok_or(format!("nowhere to stand by '{}'", p.anchor))?;
            self.g.apply_command(Command::WalkHere(home));
            self.until(&format!("walking back to '{}'", p.anchor), |g| {
                stands.contains(&g.player_pos)
            })
        }

        fn gained(&self, gain: Gain) -> u32 {
            match gain {
                Gain::Xp(s) => self.g.skills.get_xp(s),
                Gain::Item(id) => self.g.inventory.count(id),
            }
        }
    }

    /// One round trip of a loop: start beside its first point, work every point in order, walk
    /// back. Returns the ticks it took.
    fn run(l: &Loop) -> Result<u32, String> {
        let mut bot = LoopBot::new(l);
        let first = l.points.first().ok_or("a loop without points")?;
        let start = (bot.g.world.find_anchor(first.anchor))
            .ok_or(format!("no anchor named '{}'", first.anchor))?;
        let stand = *(stand_tiles(&bot.g.world, start).first())
            .ok_or(format!("nowhere to stand by '{}'", first.anchor))?;
        bot.g.teleport_player(stand);
        let before: Vec<(Gain, u32)> = (l.trip.gains.iter())
            .map(|&gain| (gain, bot.gained(gain)))
            .collect();
        for p in l.points {
            bot.work(p)?;
        }
        bot.walk_back(first)?;
        for (gain, was) in before {
            if bot.gained(gain) <= was {
                return Err(format!("the round trip gained no {gain:?}"));
            }
        }
        Ok(bot.ticks)
    }

    #[test]
    fn a_bot_runs_every_loop_once_within_its_tick_limit() {
        let mut bad = Vec::new();
        for s in TOWN_SHEETS {
            for l in s.loops {
                match run(l) {
                    Ok(ticks) => println!("{} {}: round trip in {ticks} ticks", s.town, l.name),
                    Err(e) => bad.push(format!("{} ({}) {}: {e}", s.town, s.counterpart, l.name)),
                }
            }
        }
        assert!(
            bad.is_empty(),
            "loops a bot couldn't run:\n{}",
            bad.join("\n")
        );
    }
}
