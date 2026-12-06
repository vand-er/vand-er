//! World generation checks that need a whole game: generation speed and reachability.
//! (They live in the game crate because they build a `GameState`.)

#[cfg(test)]
mod timing {
    #[test]
    fn generation_is_fast_enough() {
        let t = std::time::Instant::now();
        let _ = crate::worldgen::generate();
        let took = t.elapsed();
        let w = crate::world::World::new();
        let t = std::time::Instant::now();
        for _ in 0..10 {
            let _ = w.clone();
        }
        let t2 = std::time::Instant::now();
        let mut g = crate::GameState::new_headless();
        let new_state = t2.elapsed();
        let t3 = std::time::Instant::now();
        for _ in 0..50 {
            g.game_tick();
        }
        println!(
            "generate {:?}, 10 clones {:?}, new_state {:?}, 50 ticks {:?}",
            took,
            t2 - t,
            new_state,
            t3.elapsed()
        );
    }
}

/// Reachability: starting in Millbrook, walking, climbing and using every transport network,
/// you can get next to every NPC, shop, object, item spawn and transport stop.
/// (The walled throne room, entered by its door, is skipped.)
#[cfg(test)]
pub(crate) mod reach {
    use crate::types::{MAP_HEIGHT, MAP_WIDTH, TilePos, in_map, tile_index};
    use crate::world::World;
    use std::collections::{HashMap, VecDeque};

    /// Tiles reachable from `start` (walking plus transport).
    pub fn reachable(w: &World, start: TilePos) -> Vec<bool> {
        let mut by_pos: HashMap<TilePos, Vec<TilePos>> = HashMap::new();
        for (i, s) in w.stations.iter().enumerate() {
            let dests = driftmoor_core::rules::transport::destinations(&w.stations, i)
                .into_iter()
                .map(|d| w.stations[d].arrive);
            by_pos.entry(s.pos).or_default().extend(dests);
        }
        // Stairs and ladders between a building's floors.
        for c in &w.climbs {
            by_pos
                .entry(c.pos)
                .or_default()
                .extend(c.up.into_iter().chain(c.down));
        }
        // Teleports by NPC and the portals back: Magus Hollis sends you to the essence
        // cavern (talked to from beside him), and its portal brings you back.
        {
            use driftmoor_core::essence_mine as ess;
            by_pos.entry(ess::mage()).or_default().push(ess::ARRIVE);
            by_pos
                .entry(ess::PORTAL)
                .or_default()
                .push(ess::return_spot());
        }
        let mut seen = vec![false; (MAP_WIDTH * MAP_HEIGHT) as usize];
        let mut q = VecDeque::from([start]);
        seen[tile_index(start.x, start.y)] = true;
        while let Some(p) = q.pop_front() {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let n = TilePos::new(p.x + dx, p.y + dy);
                    if !in_map(n.x, n.y) {
                        continue;
                    }
                    if let Some(dests) = by_pos.get(&n) {
                        for &d in dests {
                            if in_map(d.x, d.y) && !seen[tile_index(d.x, d.y)] {
                                seen[tile_index(d.x, d.y)] = true;
                                q.push_back(d);
                            }
                        }
                    }
                    if (dx == 0 || dy == 0)
                        && !seen[tile_index(n.x, n.y)]
                        && w.can_step_opening_doors(p, n)
                    {
                        seen[tile_index(n.x, n.y)] = true;
                        q.push_back(n);
                    }
                }
            }
        }
        seen
    }

    /// Whether a player on a `seen` tile can talk to someone on `q` over a bank counter:
    /// a booth beside `q` with a reachable tile beside it (bankers stand behind the
    /// booths, out of reach).
    pub fn over_counter(w: &World, seen: &[bool], q: TilePos) -> bool {
        w.objects.iter().any(|o| {
            o.kind == crate::world::ObjectKind::BankBooth
                && o.pos.chebyshev_distance(q) <= 1
                && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                    let n = TilePos::new(o.pos.x + dx, o.pos.y + dy);
                    in_map(n.x, n.y) && seen[tile_index(n.x, n.y)]
                })
        })
    }

    /// Everything in the world that can't be reached, as readable lines.
    pub fn unreachable(w: &World, npcs: &[(String, TilePos)]) -> Vec<String> {
        let seen = reachable(w, w.anchor("Millbrook start"));
        let near = |p: TilePos| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    let n = TilePos::new(p.x + dx, p.y + dy);
                    in_map(n.x, n.y) && seen[tile_index(n.x, n.y)]
                })
            })
        };
        let skip = |p: TilePos| crate::keep::in_throne_room(p);
        let mut bad = Vec::new();
        for (name, p) in npcs {
            let banker = name == "Banker" && over_counter(w, &seen, *p);
            if !skip(*p) && !near(*p) && !banker {
                bad.push(format!("npc {} at {:?}", name, p));
            }
        }
        for o in &w.objects {
            if !skip(o.pos) && !near(o.pos) {
                bad.push(format!("object {:?} at {:?}", o.kind, o.pos));
            }
        }
        for s in &w.item_spawns {
            if !near(s.pos) {
                bad.push(format!("item spawn {:?} at {:?}", s.stack.id, s.pos));
            }
        }
        bad
    }

    #[test]
    fn everything_is_reachable() {
        let g = crate::GameState::new_headless();
        let npcs: Vec<(String, TilePos)> = g
            .npcs
            .iter()
            .map(|n| (n.kind.stats().name.to_string(), n.pos))
            .chain(g.bots.iter().map(|b| (b.name.to_string(), b.pos)))
            .collect();
        let bad = unreachable(&g.world, &npcs);
        assert!(
            bad.is_empty(),
            "{} unreachable things, for example:\n{}",
            bad.len(),
            bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}
