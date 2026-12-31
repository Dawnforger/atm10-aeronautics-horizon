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
        if player.is_fake(host) == Some(true)
            || player.is_spectator(host) == Some(true)
            || player.entity().spectator(host) == Some(true)
        {
            return Flow::Continue;
        }
        let player_living = host.living(player.entity());
        if player_living.and_then(|l| l.alive(host)) == Some(false) {
            return Flow::Continue;
        }
        let Some(level) = player.level(host) else {
            return Flow::Continue;
        };
        let Some(aabb) = game::eligible_block_world_aabb(host, event.pos, event.state) else {
            return Flow::Continue;
        };

        let held = player_living.and_then(|living| living.hand_item(host, Hand::Main));
        let can_sweep = game::is_sword_stack(host, held.as_ref());
        let targets = game::collect_server_targets(host, level, player, aabb, can_sweep);
        if targets.is_empty() {
            return Flow::Continue;
        }

        let Some(dimension) = level
            .dimension()
            .id(host)
            .or_else(|| player.dimension(host).map(|id| id.to_string()))
        else {
            return Flow::Continue;
        };
        self.lock_pending()
            .enqueue(player.uuid(), dimension, event.pos, targets);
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
        if !host.on(rules::MOD_ID) {
            return Flow::Continue;
        }
        if host
            .local_player()
            .is_some_and(|p| p.is_spectator(host) == Some(true))
        {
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
            mod_inst.lock_pending().enqueue(
                0xDEAD_BEEF,
                "minecraft:overworld".into(),
                [0, 64, 0],
                vec![42],
            );
            assert_eq!(mod_inst.lock_pending().len(), 1);
            let ready = mod_inst
                .lock_pending()
                .take_for_dimension("minecraft:overworld");
            assert_eq!(ready.len(), 1);
            assert_eq!(ready[0].block_pos, [0, 64, 0]);
            game::flush_pending_attacks(&mut host, level, ready);
            assert!(mod_inst.lock_pending().is_empty());

            // Confirm server_stopping clears queued swings across dimensions.
            mod_inst.lock_pending().enqueue(
                0xCAFE,
                "minecraft:the_nether".into(),
                [10, 70, -4],
                vec![7],
            );
            assert_eq!(mod_inst.lock_pending().len(), 1);
            let mut stop_ev = ServerStoppingEvent { dedicated: false };
            mod_inst.server_stopping(&mut host, &mut stop_ev);
            assert!(mod_inst.lock_pending().is_empty());
        });
    }

    #[test]
    fn fake_host_player_dimension_matches_level_dimension() {
        let entries = vec![ModEntry::new("cleanswing", Box::new(Cleanswing::default()))];
        testing::with_mods(entries.into(), || {
            use mod_api::prelude::PlayersHost;
            let mut host = FakeHost::new();
            let player_uuid = 0x1234_5678_9ABC_DEF0;
            let _ = host.join(player_uuid, 100);
            let player = host.player(player_uuid).expect("joined player");
            let level = player.level(&host).expect("player level");
            assert_eq!(level.dimension(), DimensionKey::OVERWORLD);
            assert_eq!(
                player.dimension(&host).map(|id| id.to_string()).as_deref(),
                Some("minecraft:overworld")
            );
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
    fn fake_host_left_click_and_client_attack_guards_short_circuit() {
        let entries = vec![ModEntry::new("cleanswing", Box::new(Cleanswing::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_inst = Cleanswing::default();

            let mut existing = vec![EntityRef::new(WorldEpoch::new(1), 77)];
            let mut ev = ClientAttackTargetEvent {
                targets: &mut existing,
                cancelled: false,
            };
            let flow = mod_inst.client_attack_target(&mut host, &mut ev);
            assert!(matches!(flow, Flow::Continue));
            assert_eq!(ev.targets.len(), 1);
            assert_eq!(ev.targets[0].id(), 77);
        });
    }

    #[test]
    fn fake_host_pending_queue_multi_player_merge_and_stop_clear() {
        let entries = vec![ModEntry::new("cleanswing", Box::new(Cleanswing::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_inst = Cleanswing::default();
            mod_inst.lock_pending().enqueue(
                0x1111,
                "minecraft:overworld".into(),
                [1, 64, 2],
                vec![10, 11],
            );
            mod_inst.lock_pending().enqueue(
                0x1111,
                "minecraft:overworld".into(),
                [3, 64, 4],
                vec![11, 12],
            );
            mod_inst.lock_pending().enqueue(
                0x2222,
                "minecraft:the_nether".into(),
                [9, 70, 9],
                vec![20],
            );
            assert_eq!(mod_inst.lock_pending().len(), 2);
            let ow = mod_inst
                .lock_pending()
                .take_for_dimension("minecraft:overworld");
            assert_eq!(ow.len(), 1);
            assert_eq!(ow[0].block_pos, [3, 64, 4]);
            assert_eq!(ow[0].target_ids, vec![10, 11, 12]);
            let mut stop_ev = ServerStoppingEvent { dedicated: true };
            mod_inst.server_stopping(&mut host, &mut stop_ev);
            assert!(mod_inst.lock_pending().is_empty());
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
