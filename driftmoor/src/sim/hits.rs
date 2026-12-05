//! Hits in flight. Distance attacks are rolled when they're made and land after their hit
//! delay; melee lands at once through the same functions. Damage, hitsplats and deaths happen
//! on landing. https://oldschool.runescape.wiki/w/Hit_delay

use crate::GameState;
use crate::PendingInteraction;
use crate::event::{Event, Sfx};
use crate::types::{HitSplat, ItemId, ItemStack, SplatKind};

/// Who a hit lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HitTarget {
    Npc(usize),
    /// A max hit on an NPC: lands like `Npc` with the trimmed hitsplat.
    NpcMax(usize),
    /// A spell that missed an NPC: a splash on landing, no hitsplat.
    Splash(usize),
    Bot(usize),
    Player,
}

/// A rolled hit waiting to land.
#[derive(Debug, Clone)]
pub(crate) struct PendingHit {
    pub(crate) target: HitTarget,
    pub(crate) damage: u32,
    /// The tick whose hit phase applies it.
    pub(crate) land_tick: u64,
}

impl GameState {
    /// Queues `damage` on `target`, landing `delay` ticks from now.
    pub(crate) fn queue_hit(&mut self, target: HitTarget, damage: u32, delay: u32) {
        self.pending_hits.push(PendingHit {
            target,
            damage,
            land_tick: self.tick_count + delay as u64,
        });
    }

    /// The hit phase: lands every hit due this tick. Returns the damage landing on the player,
    /// which joins the other hits on the player this tick.
    pub(super) fn land_pending_hits(&mut self) -> u32 {
        let now = self.tick_count;
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending_hits)
            .into_iter()
            .partition(|h| h.land_tick <= now);
        self.pending_hits = later;
        let mut on_player = 0;
        for hit in due {
            match hit.target {
                HitTarget::Npc(id) => self.land_hit_on_npc(id, hit.damage, false),
                HitTarget::NpcMax(id) => self.land_hit_on_npc(id, hit.damage, true),
                HitTarget::Splash(id) => self.land_splash_on_npc(id),
                HitTarget::Bot(id) => self.land_hit_on_bot(id, hit.damage),
                HitTarget::Player => {
                    on_player += hit.damage;
                    self.player_hitsplats.push(HitSplat {
                        damage: hit.damage,
                        ticks_remaining: 3,
                        kind: SplatKind::Damage,
                    });
                }
            }
        }
        on_player
    }

    /// The player's hit lands on an NPC: damage, hitsplat, and its death and drops. A hit on
    /// an NPC that died or respawned meanwhile is lost.
    pub(crate) fn land_hit_on_npc(&mut self, npc_id: usize, dmg: u32, max: bool) {
        let Some(idx) = self
            .npcs
            .iter()
            .position(|n| n.id == npc_id && n.is_alive())
        else {
            return;
        };
        self.emit(Event::Sound(Sfx::hit(dmg)));
        let npc = &mut self.npcs[idx];
        npc.current_hp = npc.current_hp.saturating_sub(dmg);
        npc.hitsplats.push(HitSplat {
            damage: dmg,
            ticks_remaining: 3,
            kind: if max {
                SplatKind::MaxHit
            } else {
                SplatKind::Damage
            },
        });
        npc.target_player = true;
        if npc.current_hp == 0 {
            let (kind, pos) = (npc.kind, npc.pos);
            npc.die();
            self.handle_npc_death(kind, pos);
            if matches!(self.pending_interaction, Some(PendingInteraction::AttackNpc(i)) if i == npc_id)
            {
                self.pending_interaction = None;
            }
        }
    }

    /// A missed spell lands: a puff on the NPC, which still turns to fight.
    pub(crate) fn land_splash_on_npc(&mut self, npc_id: usize) {
        if let Some(npc) = self
            .npcs
            .iter_mut()
            .find(|n| n.id == npc_id && n.is_alive())
        {
            npc.target_player = true;
            self.projectiles.push(crate::projectiles::Projectile::timed(
                crate::projectiles::ProjectileKind::Splash,
                npc.pos,
                npc.pos,
                1,
            ));
        }
    }

    /// The player's hit lands on a bot (PvP): damage, hitsplat, and its defeat.
    pub(crate) fn land_hit_on_bot(&mut self, bot_id: usize, dmg: u32) {
        let Some(bidx) = self.bots.iter().position(|b| b.id == bot_id) else {
            return;
        };
        if self.bots[bidx].dying_ticks > 0 {
            return;
        }
        self.emit(Event::Sound(Sfx::hit(dmg)));
        let bot = &mut self.bots[bidx];
        bot.current_hp = bot.current_hp.saturating_sub(dmg);
        bot.hitsplats.push(HitSplat {
            damage: dmg,
            ticks_remaining: 3,
            kind: SplatKind::Damage,
        });
        if bot.current_hp == 0 {
            self.defeat_bot(bidx);
            if matches!(self.pending_interaction, Some(PendingInteraction::AttackBot(i)) if i == bot_id)
            {
                self.pending_interaction = None;
            }
        }
    }

    /// A bot the player beat plays its death where it fell and leaves bones; it goes home
    /// healed when the death ends (see `SimBot::tick`).
    fn defeat_bot(&mut self, bidx: usize) {
        let drop_pos = self.bots[bidx].pos;
        let name = self.bots[bidx].name;
        let bot = &mut self.bots[bidx];
        bot.dying_ticks = crate::rules::death::DYING_TICKS;
        bot.path.clear();
        let old_target = bot.target_npc_id.take();
        bot.target_obj_id = None;
        // Release the NPC the bot was fighting.
        if let Some(n) = self.npcs.iter_mut().find(|n| Some(n.id) == old_target) {
            n.target_bot_id = None;
        }
        self.world.spawn_ground_item(
            ItemStack {
                id: ItemId::Bones,
                amount: 1,
                noted: false,
            },
            drop_pos,
        );
        self.log_game(format!("You have defeated {}!", name));
    }
}
