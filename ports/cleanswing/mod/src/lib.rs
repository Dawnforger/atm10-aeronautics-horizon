//! Horizon 26.4.1 port of Clean Swing (`cleanswing`).
//!
//! Clean-room Rust rewrite matching ATM10 Aeronautics' `cleanswing-1.10-1.21.jar`:
//! when a player left-clicks a non-colliding, non-ignored block (tag `cleanswing:ignore_block`,
//! default `minecraft:torch`) whose outline shape intersects eligible living entities,
//! the click redirects to attacking those entities (all with a sword, first otherwise)
//! instead of breaking the block, excluding the player, their tamed pets, and villagers.
//!
//! Pure domain rules live in [`rules`] (zero Horizon types); Horizon host glue lives in `game`.

pub mod rules;
mod game;

use std::sync::Mutex;

use mod_api::*;

/// Clean Swing native mod state.
#[derive(Default)]
pub struct Cleanswing {
    pending: Mutex<rules::PendingQueue>,
}

impl Cleanswing {
    fn lock_pending(&self) -> std::sync::MutexGuard<'_, rules::PendingQueue> {
        self.pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[mod_api::horizon_mod]
impl Hooks for Cleanswing {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
        let Some(player) = host.acting_player() else {
            return Flow::Continue;
        };
        if player.is_fake(host) == Some(true) {
            return Flow::Continue;
        }
        let Some(level) = player.level(host) else {
            return Flow::Continue;
        };
        let Some(aabb) = game::eligible_block_world_aabb(host, event.pos, event.state) else {
            return Flow::Continue;
        };

        let held = host
            .living(player.entity())
            .and_then(|living| living.hand_item(host, Hand::Main));
        let can_sweep = game::is_sword_stack(host, held.as_ref());
        let targets = game::collect_server_targets(host, level, player, aabb, can_sweep);
        if targets.is_empty() {
            return Flow::Continue;
        }

        let Some(dimension) = player
            .dimension(host)
            .map(|id| id.to_string())
            .or_else(|| level.dimension().id(host))
        else {
            return Flow::Continue;
        };
        self.lock_pending()
            .enqueue(player.uuid(), dimension, targets);
        Flow::Cancel
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(server) = host else {
            return;
        };
        if self.lock_pending().is_empty() {
            return;
        }
        let Some(dimension) = event.level.dimension().id(server) else {
            return;
        };
        let ready = self.lock_pending().take_for_dimension(&dimension);
        if !ready.is_empty() {
            game::flush_pending_attacks(server, event.level, ready);
        }
    }

    fn server_stopping(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        self.lock_pending().clear();
    }

    fn client_attack_target(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientAttackTargetEvent<'_>,
    ) -> Flow {
        if !event.targets.is_empty() {
            return Flow::Continue;
        }
        let Some(CrosshairTarget::Block { pos, state, .. }) = host.crosshair_target() else {
            return Flow::Continue;
        };
        let targets = game::collect_client_targets(host, [pos.x, pos.y, pos.z], state);
        if !targets.is_empty() {
            event.targets.extend(targets);
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("cleanswing", Box::new(Cleanswing::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert!(rules::is_valid_id(rules::IGNORE_BLOCK_TAG));
            assert!(rules::is_valid_id(rules::SWORDS_ITEM_TAG));
        });
    }

    #[test]
    fn pending_queue_flushes_and_clears_on_fake_host() {
        let entries = vec![ModEntry::new("cleanswing", Box::new(Cleanswing::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_inst = Cleanswing::default();

            let epoch = WorldEpoch::new(1);
            let level = LevelRef::new(epoch, DimensionKey::OVERWORLD);
            let mut tick_ev = LevelTickPostEvent { level };
            // Empty queue fast-path must return cleanly with zero world-phase host calls.
            mod_inst.level_tick_post(HostSide::Server(&mut host), &mut tick_ev);

            // Queue a swing for an absent player and confirm flush_pending_attacks drops it safely.
            mod_inst
                .lock_pending()
                .enqueue(0xDEAD_BEEF, "minecraft:overworld".into(), vec![42]);
            assert_eq!(mod_inst.lock_pending().len(), 1);
            let ready = mod_inst
                .lock_pending()
                .take_for_dimension("minecraft:overworld");
            assert_eq!(ready.len(), 1);
            game::flush_pending_attacks(&mut host, level, ready);
            assert!(mod_inst.lock_pending().is_empty());

            // Confirm server_stopping clears queued swings across dimensions.
            mod_inst
                .lock_pending()
                .enqueue(0xCAFE, "minecraft:the_nether".into(), vec![7]);
            assert_eq!(mod_inst.lock_pending().len(), 1);
            let mut stop_ev = ServerStoppingEvent { dedicated: false };
            mod_inst.server_stopping(&mut host, &mut stop_ev);
            assert!(mod_inst.lock_pending().is_empty());
        });
    }

    #[test]
    fn fake_host_sword_stack_detection_handles_none_safely() {
        let entries = vec![ModEntry::new("cleanswing", Box::new(Cleanswing::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            assert!(!game::is_sword_stack(&host, None));
        });
    }

    #[test]
    fn hooks_subscribe_to_expected_hook_ids() {
        let entries = vec![ModEntry::new("cleanswing", Box::new(Cleanswing::default()))];
        testing::with_mods(entries.into(), || {
            assert!(mod_api::__private::listened(HookId::LeftClickBlock));
            assert!(mod_api::__private::listened(HookId::LevelTickPost));
            assert!(mod_api::__private::listened(HookId::ServerStopping));
            assert!(mod_api::__private::listened(HookId::ClientAttackTarget));
        });
    }
}
