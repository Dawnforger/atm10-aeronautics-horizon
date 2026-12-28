//! Horizon port of Blue Flame Burning (`blueflame`).
//!
//! Clean-room Rust rewrite of `blueflame-1.21.1-1.1.1` (All Rights Reserved).
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//!
//! ## Upstream-to-Horizon Mapping
//! - `MixinBaseFireBlock.entityInside` -> `SoulFirePart::entity_inside` attached to `minecraft:soul_fire`
//! - `MixinEntity.lavaHurt` -> `living_incoming_damage` (`minecraft:lava`) + `entity_tick_post` fluid scan
//!   checking `#blueflame:soul_flame_source` and built-in ATM10 soul lava defaults via `AABB.deflate(0.001)`
//! - `MixinEntity.setRemainingFireTicks` -> `entity_tick_post` clearing state when `fire_ticks <= 0`
//! - `MixinZombie.doHurtTarget` -> `living_damage_post` propagating blue flame from blue-burning zombies
//! - `MixinAbstractArrow.igniteTarget` -> `projectile_impact` propagating blue flame from blue-burning arrows
//! - `FirePacket` -> optional play-to-client payload `blueflame:fire_packet` (v1)
//! - `MixinScreenEffectRenderer` -> `extract_block_screen_effect` + `block_screen_effect_draw` using `block/soul_fire_1`
//! - `MixinEntityRenderDispatcher` -> **Horizon 0342a42 API gap**: no hook replaces the orange entity fire sprite;
//!   client emits rate-limited `minecraft:soul_fire_flame` particles as an honest visual cue instead.

pub mod rules;
mod game;

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Registered commands for diagnostics, admin control, and headless verification.
const COMMANDS: &[&str] = &[
    "blueflame",
    "blueflame status",
    "blueflame check",
    "blueflame set on",
    "blueflame set off",
];

/// Shared mod state across hooks, parts, and payload handlers.
#[derive(Default)]
pub struct State {
    /// Server-authoritative blue-flame state and outbound sync queue.
    server: Mutex<rules::BlueFlameState>,
    /// Last known entity kind per active entity id (server-side, for zombie checks from `LevelRandomHost`).
    entity_kinds: Mutex<HashMap<u32, String>>,
    /// Client-side mirror populated by `blueflame:fire_packet`.
    client: Mutex<rules::BlueFlameState>,
    /// Client-side tick counter for rate-limiting visual cue particles.
    client_tick: Mutex<u64>,
    /// Registered `minecraft:soul_fire_flame` particle key.
    soul_fire_particle: Mutex<Option<ParticleKey>>,
}

impl State {
    fn mark_server_on_fire(&self, entity_id: u32) -> bool {
        game::lock(&self.server).set_on_fire(entity_id)
    }

    fn clear_server_on_fire(&self, entity_id: u32) -> bool {
        game::lock(&self.server).unset_on_fire(entity_id)
    }

    fn is_server_on_fire(&self, entity_id: u32) -> bool {
        game::lock(&self.server).is_on_fire(entity_id)
    }

    fn is_client_on_fire(&self, entity_id: u32) -> bool {
        game::lock(&self.client).is_on_fire(entity_id)
    }

    fn reset_server(&self) {
        game::lock(&self.server).clear();
        game::lock(&self.entity_kinds).clear();
    }

    fn reset_client(&self) {
        game::lock(&self.client).clear();
        *game::lock(&self.client_tick) = 0;
    }
}

/// `BlockPart` attached to `minecraft:soul_fire` replacing `MixinBaseFireBlock.entityInside`.
struct SoulFirePart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for SoulFirePart {
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if level.is_client_side() {
            return;
        }
        let Ok(entity_id) = u32::try_from(event.entity) else {
            return;
        };
        if rules::is_soul_fire_block(level.state_block(event.state).unwrap_or_default()) {
            self.0.mark_server_on_fire(entity_id);
        }
    }
}

/// Client handler for `blueflame:fire_packet`.
struct FirePacketHandler(Arc<State>);

impl IPayloadHandler for FirePacketHandler {
    fn handle(
        &self,
        payload: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let Some(packet) = rules::FirePacket::decode(&payload.0) else {
            return Err(PayloadHandleError::Failed(
                "malformed blueflame:fire_packet (expected 5 bytes)".into(),
            ));
        };
        game::lock(&self.0.client).apply_sync(packet);
        Ok(())
    }
}

/// Main mod entry type registered with Horizon.
#[derive(Default)]
pub struct Blueflame {
    s: Arc<State>,
}

impl Blueflame {
    fn handle_command_action(
        &self,
        host: &mut dyn ServerHost,
        action: rules::CommandAction,
        caller_entity: Option<u32>,
    ) -> String {
        match action {
            rules::CommandAction::Status => {
                let server = game::lock(&self.s.server);
                let active = server.active_entities();
                format!(
                    "blueflame: active={} entities={:?} tag={} default_fluids={}",
                    active.len(),
                    active,
                    rules::SOUL_FLAME_SOURCE_TAG,
                    rules::DEFAULT_SOUL_FLAME_FLUIDS.join(",")
                )
            }
            rules::CommandAction::Check => {
                let Some(id) = caller_entity else {
                    return "blueflame: no target entity".into();
                };
                let burning = self.s.is_server_on_fire(id);
                format!(
                    "blueflame: entity={id} blue_fire={}",
                    if burning { "on" } else { "off" }
                )
            }
            rules::CommandAction::Set(on) => {
                let Some(id) = caller_entity else {
                    return "blueflame: set requires an entity source".into();
                };
                let changed = if on {
                    self.s.mark_server_on_fire(id)
                } else {
                    self.s.clear_server_on_fire(id)
                };
                let packets = game::lock(&self.s.server).drain_pending();
                game::sync_pending(host, packets);
                format!(
                    "blueflame: entity={id} blue_fire={} changed={changed}",
                    if on { "on" } else { "off" }
                )
            }
        }
    }

    fn run_command(
        &self,
        host: &mut dyn ServerHost,
        source: &CommandSource,
        command: &CommandInvocation,
    ) -> Option<String> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if words.first() != Some(&"blueflame") {
            return None;
        }
        let action = rules::parse_command(&words)?;
        let caller_entity = command
            .entity
            .map(EntityRef::id)
            .or_else(|| match source {
                CommandSource::Player { player, .. } => Some(player.entity().id()),
                _ => None,
            });
        Some(self.handle_command_action(host, action, caller_entity))
    }

    fn should_replace_fire_overlay(
        &self,
        effect: BlockScreenEffect,
        local_player: Option<PlayerRef>,
    ) -> bool {
        if effect != BlockScreenEffect::Fire {
            return false;
        }
        let Some(player) = local_player else {
            return false;
        };
        self.s.is_client_on_fire(player.entity().id())
    }
}

#[mod_api::horizon_mod]
impl Hooks for Blueflame {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let soul_fire = r.block_key(rules::SOUL_FIRE_BLOCK);
        r.block_part(soul_fire, SoulFirePart(self.s.clone()));

        let particle = r.particle_key(rules::SOUL_FIRE_PARTICLE);
        *game::lock(&self.s.soul_fire_particle) = Some(particle);

        r.payload_handlers()
            .registrar(rules::FIRE_PACKET_VERSION)
            .optional()
            .play_to_client(
                PayloadId(rules::FIRE_PACKET_CHANNEL.to_string()),
                Some(Arc::new(FirePacketHandler(self.s.clone()))),
            );
    }

    fn world_lifecycle(&self, _host: &mut dyn ServerHost, event: &mut WorldLifecycleEvent<'_>) {
        if matches!(
            event.phase,
            WorldPhase::WorldCloseFinal | WorldPhase::WorldCloseFailed
        ) {
            self.s.reset_server();
        }
    }

    fn server_stopping(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        self.s.reset_server();
    }

    fn entity_tick_listened(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut EntityTickListenedEvent,
    ) {
        event.listened = true;
    }

    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut EntityTickPostEvent<'_>) {
        let entity_id = event.entity;
        let Some(entity) = host.entity(entity_id) else {
            return;
        };
        let is_burning = self.s.is_server_on_fire(entity_id);
        let fire_ticks = entity.fire_ticks(&*host);
        let on_fire = entity.is_on_fire(&*host);

        if is_burning {
            if rules::should_extinguish(fire_ticks, on_fire) {
                self.s.clear_server_on_fire(entity_id);
                game::lock(&self.s.entity_kinds).remove(&entity_id);
            } else if rules::is_zombie_type(event.kind) {
                game::lock(&self.s.entity_kinds)
                    .entry(entity_id)
                    .or_insert_with(|| event.kind.to_string());
            }
            return;
        }

        // Fallback ignition scan covering soul-flame source fluids for all entity types
        // (including non-living arrows/items) and soul fire contact when ticks are active.
        if on_fire == Some(true) || fire_ticks.is_some_and(|t| t > 0) {
            if let Some(level) = host.level(event.dimension) {
                if game::entity_in_soul_flame_fluid(&*host, level, entity)
                    || game::entity_in_soul_fire(&*host, level, entity)
                {
                    self.s.mark_server_on_fire(entity_id);
                    if rules::is_zombie_type(event.kind) {
                        game::lock(&self.s.entity_kinds)
                            .insert(entity_id, event.kind.to_string());
                    }
                }
            }
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        if let Ok(victim_id) = u32::try_from(event.entity)
            && rules::is_lava_damage(event.source.damage_type)
        {
            game::lock(&self.s.server).queue_lava_check(victim_id);
        }
        Flow::Continue
    }

    fn living_damage_post(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        let Ok(victim_id) = u32::try_from(event.entity) else {
            return;
        };
        let Ok(direct_id) = u32::try_from(event.source.direct) else {
            return;
        };
        if direct_id == 0 {
            return;
        }
        let attacker_blue = self.s.is_server_on_fire(direct_id);
        if !attacker_blue {
            return;
        }
        let attacker_kind = game::lock(&self.s.entity_kinds)
            .get(&direct_id)
            .cloned()
            .unwrap_or_default();
        if rules::should_zombie_transfer(&attacker_kind, attacker_blue, true) {
            // Defer until server_tick so we can verify target.is_on_fire() via full ServerHost,
            // matching MixinZombie.doHurtTarget exactly.
            game::lock(&self.s.server).queue_zombie_check(victim_id);
        }
    }

    fn hears_projectile_impacts(
        &self,
        _host: &dyn Host,
        event: &mut HearsProjectileImpactsEvent,
    ) {
        event.hears = true;
    }

    fn projectile_impact(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        let Some(target_id) = event.entity else {
            return Flow::Continue;
        };
        let projectile_blue = self.s.is_server_on_fire(event.projectile);
        if rules::should_arrow_transfer(event.kind, projectile_blue, true) {
            self.s.mark_server_on_fire(target_id);
        }
        Flow::Continue
    }

    fn entity_leave_level(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut EntityLeaveLevelEvent<'_>,
    ) {
        game::lock(&self.s.entity_kinds).remove(&event.entity);
        game::lock(&self.s.server).remove(event.entity);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let (lava_checks, zombie_checks) = {
            let mut server = game::lock(&self.s.server);
            (server.drain_lava_checks(), server.drain_zombie_checks())
        };
        if !lava_checks.is_empty() {
            let dim = host.dimension();
            if let Some(level) = host.level(dim) {
                for id in lava_checks {
                    if let Some(entity) = host.entity(id)
                        && game::entity_in_soul_flame_fluid(&*host, level, entity)
                    {
                        self.s.mark_server_on_fire(id);
                    }
                }
            }
        }
        for id in zombie_checks {
            if let Some(entity) = host.entity(id)
                && (entity.is_on_fire(&*host) == Some(true)
                    || entity.fire_ticks(&*host).is_some_and(|t| t > 0))
            {
                self.s.mark_server_on_fire(id);
            }
        }
        let packets = game::lock(&self.s.server).drain_pending();
        game::sync_pending(host, packets);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if host.local_player().is_none() {
            self.s.reset_client();
            return;
        }
        let tick = {
            let mut t = game::lock(&self.s.client_tick);
            *t = t.wrapping_add(1);
            *t
        };
        let Some(particle_key) = *game::lock(&self.s.soul_fire_particle) else {
            return;
        };
        let active = game::lock(&self.s.client).active_entities();
        if active.is_empty() {
            return;
        }
        let mut emitted = 0usize;
        for id in active {
            if emitted >= rules::MAX_PARTICLES_PER_TICK {
                break;
            }
            let Some(entity) = host.entity(id) else {
                continue;
            };
            if entity.is_on_fire(&*host) == Some(false) {
                continue;
            }
            let (Some(pos), Some([bmin, bmax])) = (entity.position(&*host), entity.bounding_box(&*host)) else {
                continue;
            };
            if let Some(at) = rules::cue_particle_position(id, tick, pos, bmin, bmax) {
                let opts = ParticleOptions::simple(particle_key);
                let _ = host.add_particle(&opts, at, [0.0, 0.03, 0.0]);
                emitted += 1;
            }
        }
    }

    fn extract_block_screen_effect(
        &self,
        host: &dyn ClientHost,
        event: &mut ExtractBlockScreenEffectEvent,
    ) -> Flow {
        if self.should_replace_fire_overlay(event.effect, host.local_player()) {
            event.custom_draw = true;
        }
        Flow::Continue
    }

    fn block_screen_effect_draw(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockScreenEffectDrawEvent<'_>,
    ) {
        if !self.should_replace_fire_overlay(event.effect, host.local_player()) {
            return;
        }
        let mut drew = false;
        for (corners, uv) in rules::screen_fire_quads() {
            if event
                .draw
                .sprite(rules::SOUL_FIRE_SPRITE_1, corners, uv, 0xE6FFFFFF)
            {
                drew = true;
            }
        }
        if drew {
            event.replace_vanilla = true;
        }
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match self.run_command(host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("blueflame", Box::new(Blueflame::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn hears_projectile_impacts_opts_in() {
        let m = Blueflame::default();
        let host = FakeHost::new();
        let mut event = HearsProjectileImpactsEvent { hears: false };
        m.hears_projectile_impacts(&host, &mut event);
        assert!(event.hears);
    }

    #[test]
    fn entity_tick_listened_opts_in() {
        let m = Blueflame::default();
        let mut host = FakeHost::new();
        let mut event = EntityTickListenedEvent { listened: false };
        m.entity_tick_listened(&mut host, &mut event);
        assert!(event.listened);
    }

    #[test]
    fn arrow_impact_transfers_blue_flame_when_burning() {
        let m = Blueflame::default();
        let mut host = FakeHost::new();
        m.s.mark_server_on_fire(10);
        let mut event = ProjectileImpactEvent {
            dimension: "minecraft:overworld",
            projectile: 10,
            kind: "minecraft:arrow",
            owner: 1,
            entity: Some(25),
            entity_kind: "minecraft:zombie",
            block: [0, 64, 0],
            face: [0, 1, 0],
            at: [0.5, 64.5, 0.5],
            cancelled: false,
        };
        let flow = m.projectile_impact(&mut host, &mut event);
        assert!(matches!(flow, Flow::Continue));
        assert!(m.s.is_server_on_fire(25));
    }

    #[test]
    fn arrow_impact_ignores_non_blue_arrow_and_block_hits() {
        let m = Blueflame::default();
        let mut host = FakeHost::new();
        let mut block_hit = ProjectileImpactEvent {
            dimension: "minecraft:overworld",
            projectile: 10,
            kind: "minecraft:arrow",
            owner: 1,
            entity: None,
            entity_kind: "",
            block: [0, 64, 0],
            face: [0, 1, 0],
            at: [0.5, 64.5, 0.5],
            cancelled: false,
        };
        m.s.mark_server_on_fire(10);
        m.projectile_impact(&mut host, &mut block_hit);
        assert_eq!(game::lock(&m.s.server).count(), 1);

        let mut cold_arrow = ProjectileImpactEvent {
            dimension: "minecraft:overworld",
            projectile: 11,
            kind: "minecraft:arrow",
            owner: 1,
            entity: Some(30),
            entity_kind: "minecraft:pig",
            block: [0, 64, 0],
            face: [0, 1, 0],
            at: [0.5, 64.5, 0.5],
            cancelled: false,
        };
        m.projectile_impact(&mut host, &mut cold_arrow);
        assert!(!m.s.is_server_on_fire(30));
    }

    #[test]
    fn payload_handler_updates_client_mirror_and_rejects_bad_bytes() {
        let m = Blueflame::default();
        let handler = FirePacketHandler(m.s.clone());
        struct DummyCtx;
        impl IPayloadContext for DummyCtx {
            fn player(&self) -> Result<PlayerRef, PayloadContextError> {
                Err(PayloadContextError::NoPlayer)
            }
            fn flow(&self) -> PayloadDirection {
                PayloadDirection::ToClient
            }
            fn protocol(&self) -> PayloadProtocol {
                PayloadProtocol::Play
            }
            fn connection_type(&self) -> ConnectionType {
                ConnectionType::Horizon
            }
            fn server_host(&mut self) -> Result<&mut dyn ServerHost, PayloadContextError> {
                Err(PayloadContextError::WrongSide)
            }
            fn client_host(&mut self) -> Result<&mut dyn ClientHost, PayloadContextError> {
                Err(PayloadContextError::WrongSide)
            }
            fn reply(
                &mut self,
                _id: &PayloadId,
                _bytes: PayloadBytes,
            ) -> Result<PayloadAccepted, PayloadSendError> {
                Err(PayloadSendError::Disconnected)
            }
            fn check_payload_token(&self, _token: &PayloadToken) -> Result<(), PayloadSendError> {
                Err(PayloadSendError::Disconnected)
            }
            fn disconnect(&mut self, _reason: Text) {}
            fn enqueue_work(
                &mut self,
                _work: Arc<dyn PayloadWork>,
            ) -> Result<PayloadWorkStatus, PayloadContextError> {
                Err(PayloadContextError::WrongSide)
            }
        }
        let mut ctx = DummyCtx;
        let on_bytes = rules::FirePacket {
            entity_id: 7,
            is_on_fire: true,
        }
        .encode();
        assert!(handler.handle(PayloadBytes(on_bytes), &mut ctx).is_ok());
        assert!(m.s.is_client_on_fire(7));

        let off_bytes = rules::FirePacket {
            entity_id: 7,
            is_on_fire: false,
        }
        .encode();
        assert!(handler.handle(PayloadBytes(off_bytes), &mut ctx).is_ok());
        assert!(!m.s.is_client_on_fire(7));

        assert!(handler.handle(PayloadBytes(vec![1, 2, 3]), &mut ctx).is_err());
    }

    #[test]
    fn entity_leave_level_clears_server_tracking() {
        let m = Blueflame::default();
        let mut host = FakeHost::new();
        m.s.mark_server_on_fire(42);
        game::lock(&m.s.entity_kinds).insert(42, "minecraft:zombie".into());
        let mut ev = EntityLeaveLevelEvent {
            dimension: "minecraft:overworld",
            entity: 42,
            kind: "minecraft:zombie",
            reason: LeaveReason::Killed,
            stack: None,
        };
        m.entity_leave_level(&mut host, &mut ev);
        assert!(!m.s.is_server_on_fire(42));
        assert!(!game::lock(&m.s.entity_kinds).contains_key(&42));
    }

    #[test]
    fn registers_commands_on_fake_host() {
        let m = Blueflame::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut ev = RegisterCommandsEvent {
            commands: &mut cmds,
        };
        m.register_commands(&mut host, &mut ev);
        assert_eq!(cmds.len(), COMMANDS.len());
    }

    #[test]
    fn server_stopping_resets_state() {
        let m = Blueflame::default();
        let mut host = FakeHost::new();
        m.s.mark_server_on_fire(99);
        let mut ev = ServerStoppingEvent { dedicated: true };
        m.server_stopping(&mut host, &mut ev);
        assert_eq!(game::lock(&m.s.server).count(), 0);
    }

    struct DummyLevelHost;
    impl LevelHost for DummyLevelHost {
        fn state_block(&self, _state: BlockState) -> Option<&str> {
            Some(rules::SOUL_FIRE_BLOCK)
        }
    }
    impl LevelRandomHost for DummyLevelHost {
        fn is_client_side(&self) -> bool {
            false
        }
    }

    #[test]
    fn living_damage_hooks_queue_lava_and_transfer_zombie_blue_flame() {
        let m = Blueflame::default();
        let mut level = DummyLevelHost;

        let lava_source = HurtSource {
            damage_type: "minecraft:lava",
            causing: 0,
            direct: 0,
            position: None,
        };
        let victim = Victim {
            position: [0.0, 64.0, 0.0],
            view: [0.0, 0.0, 1.0],
        };
        let mut container = DamageContainer::new(4.0);
        let mut ev = LivingIncomingDamageEvent {
            entity: 55,
            kind: "minecraft:player",
            source: &lava_source,
            victim: &victim,
            weapon: None,
            container: &mut container,
            cancelled: false,
        };
        assert!(matches!(m.living_incoming_damage(&mut level, &mut ev), Flow::Continue));
        assert_eq!(game::lock(&m.s.server).drain_lava_checks(), vec![55]);

        // Non-lava damage does not queue a lava check.
        let fall_source = HurtSource {
            damage_type: "minecraft:fall",
            causing: 0,
            direct: 0,
            position: None,
        };
        let mut fall_ev = LivingIncomingDamageEvent {
            entity: 56,
            kind: "minecraft:player",
            source: &fall_source,
            victim: &victim,
            weapon: None,
            container: &mut container,
            cancelled: false,
        };
        m.living_incoming_damage(&mut level, &mut fall_ev);
        assert!(game::lock(&m.s.server).drain_lava_checks().is_empty());

        // Blue-burning zombie melee hit transfers blue flame.
        m.s.mark_server_on_fire(12);
        game::lock(&m.s.entity_kinds).insert(12, "minecraft:zombie".into());
        let zombie_source = HurtSource {
            damage_type: "minecraft:mob_attack",
            causing: 12,
            direct: 12,
            position: None,
        };
        let mut post_ev = LivingDamagePostEvent {
            entity: 77,
            kind: "minecraft:villager",
            source: &zombie_source,
            container: &container,
        };
        m.living_damage_post(&mut level, &mut post_ev);
        assert_eq!(game::lock(&m.s.server).drain_zombie_checks(), vec![77]);

        // Blue-burning skeleton melee hit does NOT transfer blue flame.
        m.s.mark_server_on_fire(13);
        game::lock(&m.s.entity_kinds).insert(13, "minecraft:skeleton".into());
        let skel_source = HurtSource {
            damage_type: "minecraft:mob_attack",
            causing: 13,
            direct: 13,
            position: None,
        };
        let mut skel_ev = LivingDamagePostEvent {
            entity: 78,
            kind: "minecraft:villager",
            source: &skel_source,
            container: &container,
        };
        m.living_damage_post(&mut level, &mut skel_ev);
        assert!(game::lock(&m.s.server).drain_zombie_checks().is_empty());
    }

    #[test]
    fn screen_effect_ignores_non_fire_and_disconnected_client() {
        let m = Blueflame::default();
        assert!(!m.should_replace_fire_overlay(BlockScreenEffect::Water, None));
        assert!(!m.should_replace_fire_overlay(BlockScreenEffect::Block, None));
        assert!(!m.should_replace_fire_overlay(BlockScreenEffect::Fire, None));

        let mut host = FakeHost::new();
        host.join(100, 42);
        let player = (&host as &dyn ServerHost).players().server_players()[0];
        assert!(!m.should_replace_fire_overlay(BlockScreenEffect::Fire, Some(player)));

        game::lock(&m.s.client).apply_sync(rules::FirePacket {
            entity_id: 42,
            is_on_fire: true,
        });
        assert!(m.should_replace_fire_overlay(BlockScreenEffect::Fire, Some(player)));
        assert!(!m.should_replace_fire_overlay(BlockScreenEffect::Water, Some(player)));
    }

    #[test]
    fn commands_report_and_toggle_blue_flame() {
        let m = Blueflame::default();
        let mut host = FakeHost::new();

        let status = m.handle_command_action(&mut host, rules::CommandAction::Status, None);
        assert!(status.contains("blueflame: active=0"));
        assert!(status.contains("allthemodium:soul_lava"));

        let no_target = m.handle_command_action(&mut host, rules::CommandAction::Set(true), None);
        assert!(no_target.contains("requires an entity source"));

        let on = m.handle_command_action(&mut host, rules::CommandAction::Set(true), Some(42));
        assert!(on.contains("blue_fire=on changed=true"));
        assert!(m.s.is_server_on_fire(42));

        let check = m.handle_command_action(&mut host, rules::CommandAction::Check, Some(42));
        assert!(check.contains("entity=42 blue_fire=on"));

        let off = m.handle_command_action(&mut host, rules::CommandAction::Set(false), Some(42));
        assert!(off.contains("blue_fire=off changed=true"));
        assert!(!m.s.is_server_on_fire(42));
    }
}
