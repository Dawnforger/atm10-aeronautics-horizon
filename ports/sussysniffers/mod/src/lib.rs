//! Horizon port of Sussy Sniffers (`sussysniffers`).
//!
//! Clean-room Rust rewrite matching `sussysniffers-1.21.1-0.1.3.jar`:
//! - Adds `minecraft:suspicious_sand`, `minecraft:suspicious_gravel`, and optional
//!   Allthemodium suspicious blocks to `#minecraft:sniffer_diggable_block`.
//! - Defines `#sussysniffers:sniffer_tame` (`minecraft:pitcher_plant`, `minecraft:torchflower`).
//! - Implements all 9 `SnifferVariant` biome/block-driven variants and scale multipliers.
//! - Implements taming (1/3 chance, particles, persistent owner), saddling, shearing
//!   saddle removal, riding mount + AI pause + rotation sync, and saddle drop on death.
//! - Implements suspicious block excavation (loot unpacking + turns-into replacement).
//! - Zero upstream ARR textures are copied into `mod/assets/` or `.hmod`.

mod game;
pub mod rules;

use mod_api::*;
use rules::{
    InteractAction, InteractContext, SNIFFER_ENTITY_ID, SnifferData, SnifferVariant,
};
use std::collections::HashMap;
use std::sync::Mutex;

const COMMANDS: &[&str] = &[
    "sussysniffers info",
    "sussysniffers variant <variant:word>",
];

#[derive(Default)]
struct ModState {
    /// Cached per-entity state for fast command reporting and digging edge detection.
    sniffers: HashMap<u32, SnifferData>,
    /// Tracks entities whose digging pose/tick was already checked for a suspicious block.
    last_dug_tick: HashMap<u32, i32>,
    /// Monotonic counter mixed into deterministic rolls when level random is unavailable.
    roll_seq: u64,
    /// Particle keys requested during `register`.
    heart_particle: Option<ParticleKey>,
    smoke_particle: Option<ParticleKey>,
}

#[derive(Default)]
pub struct Sussysniffers {
    state: Mutex<ModState>,
}

impl Sussysniffers {
    fn next_seed(&self, salt: u64) -> u64 {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.roll_seq = st.roll_seq.wrapping_add(1);
        st.roll_seq.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt
    }

    fn record_sniffer(&self, id: u32, data: SnifferData) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.sniffers.insert(id, data);
    }

    fn summary_counts(&self) -> (usize, usize, usize) {
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let total = st.sniffers.len();
        let tamed = st.sniffers.values().filter(|d| d.owner.is_some()).count();
        let saddled = st.sniffers.values().filter(|d| d.saddled).count();
        (total, tamed, saddled)
    }

    fn select_variant_for_spawn(
        &self,
        host: &dyn Host,
        dimension: &str,
        pos: [f64; 3],
        seed: u64,
    ) -> SnifferVariant {
        let block_pos = [
            pos[0].floor() as i32,
            pos[1].floor() as i32,
            pos[2].floor() as i32,
        ];
        let below_pos = [block_pos[0], block_pos[1] - 1, block_pos[2]];
        let (below_block, biome, flags) = match host.level(dimension) {
            Some(level) => {
                let below = game::block_id_at(host, level, below_pos).unwrap_or_default();
                let (biome, flags) = game::biome_and_flags(host, level, block_pos);
                (below, biome, flags)
            }
            None => (String::new(), "minecraft:plains".to_string(), rules::BiomeFlags::default()),
        };
        let (lush_roll, purple_roll, dark_roll) = rules::variant_rolls_from_seed(seed);
        rules::select_variant(&below_block, &biome, flags, lush_roll, purple_roll, dark_roll)
    }

    fn handle_server_sniffer_interact(
        &self,
        host: &mut dyn ServerHost,
        event: &EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let entity_id = u32::try_from(event.entity).ok()?;
        let entity = host.entity(entity_id)?;
        let player = host.acting_player()?;
        let player_uuid = player.profile(host)?.uuid;
        let living = host.living(entity);
        let alive = entity.is_alive(host).unwrap_or(true);
        let is_baby = living.and_then(|l| l.baby(host)).unwrap_or(false);
        let is_creative = player.is_creative(host).unwrap_or(false);

        let (mut data, _) = game::read_sniffer_data(host, entity);
        let (is_tame_item, is_shears, is_saddle) = match event.stack {
            Some(stack) => {
                let id = stack.item().id(host);
                (
                    game::is_tame_item_stack(host, stack),
                    rules::is_shears(&id),
                    rules::is_saddle(&id),
                )
            }
            None => (false, false, false),
        };

        let action = rules::resolve_sniffer_interaction(InteractContext {
            data,
            player_uuid,
            alive,
            is_baby,
            is_creative,
            is_tame_item,
            is_shears,
            is_saddle,
        });

        let level = entity.level(host).or_else(|| host.level(event.dimension));
        let pos = entity.position(host).unwrap_or([0.0; 3]);

        match action {
            InteractAction::TameAttempt { consume } => {
                if consume {
                    game::consume_one_from_hand(host, player, event.hand);
                }
                let seed = self.next_seed(entity_id as u64 ^ (player_uuid as u64));
                let roll = rules::tame_roll_from_seed(seed);
                let success = rules::tame_roll_succeeds(roll);
                if success {
                    data.owner = Some(player_uuid);
                    game::write_sniffer_data(host, entity, data);
                    self.record_sniffer(entity_id, data);
                    let _ = entity.broadcast_event(host, rules::EVENT_TAME_SUCCESS);
                    if let (Some(lvl), Some(key)) = (
                        level,
                        self.state.lock().unwrap_or_else(|e| e.into_inner()).heart_particle,
                    ) {
                        game::emit_taming_particles(host, lvl, pos, key);
                    }
                    if let Ok(crit_id) = Identifier::parse("minecraft:tame_animal") {
                        struct TameMatch;
                        impl CriterionTest for TameMatch {
                            fn test(
                                &self,
                                _criterion: &dyn CriterionContext,
                            ) -> Result<bool, CriterionTestError> {
                                Ok(true)
                            }
                        }
                        let _ = player.trigger_criterion(
                            host,
                            &crit_id,
                            std::sync::Arc::new(TameMatch),
                        );
                    }
                } else {
                    let _ = entity.broadcast_event(host, rules::EVENT_TAME_FAIL);
                    if let (Some(lvl), Some(key)) = (
                        level,
                        self.state.lock().unwrap_or_else(|e| e.into_inner()).smoke_particle,
                    ) {
                        game::emit_taming_particles(host, lvl, pos, key);
                    }
                }
                Some(InteractionResult::Success)
            }
            InteractAction::EquipSaddle { consume } => {
                if consume {
                    game::consume_one_from_hand(host, player, event.hand);
                }
                data.saddled = true;
                game::write_sniffer_data(host, entity, data);
                self.record_sniffer(entity_id, data);
                if let Some(lvl) = level {
                    let _ = lvl.play_sound(
                        host,
                        rules::SOUND_EQUIP_SADDLE,
                        pos,
                        SoundSource::Neutral,
                        rules::SOUND_EQUIP_SADDLE_VOLUME,
                        rules::SOUND_EQUIP_SADDLE_PITCH,
                    );
                }
                Some(InteractionResult::Success)
            }
            InteractAction::Unsaddle {
                damage_shears,
                drop_saddle,
            } => {
                if damage_shears {
                    game::damage_shears_in_hand(host, player, event.hand);
                }
                data.saddled = false;
                game::write_sniffer_data(host, entity, data);
                self.record_sniffer(entity_id, data);
                if let Some(lvl) = level {
                    let _ = lvl.play_sound(
                        host,
                        rules::SOUND_UNEQUIP_SADDLE,
                        pos,
                        SoundSource::Neutral,
                        1.0,
                        1.0,
                    );
                    if drop_saddle {
                        game::drop_saddle_at(host, lvl, pos);
                    }
                }
                Some(InteractionResult::Success)
            }
            InteractAction::Mount => {
                let player_entity = player.entity();
                let _ = player_entity.start_riding(host, entity, false);
                Some(InteractionResult::Success)
            }
            InteractAction::Pass => None,
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Sussysniffers {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        r.entity_tick_each(SNIFFER_ENTITY_ID);
        let heart = r.particle_key("minecraft:heart");
        let smoke = r.particle_key("minecraft:smoke");
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.heart_particle = Some(heart);
        st.smoke_particle = Some(smoke);
    }

    fn entity_tick_listened(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut EntityTickListenedEvent,
    ) {
        event.listened = true;
    }

    fn finalize_spawn(&self, host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        if !game::is_sniffer_kind(event.kind) {
            return Flow::Continue;
        }
        let seed = self.next_seed(
            (event.pos[0].to_bits())
                .wrapping_add(event.pos[1].to_bits().rotate_left(17))
                .wrapping_add(event.pos[2].to_bits().rotate_left(33)),
        );
        let variant = self.select_variant_for_spawn(host, event.dimension, event.pos, seed);
        game::apply_variant_to_unspawned(event.mob, event.edits, variant);
        Flow::Continue
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        if !game::is_sniffer_kind(event.kind) {
            return Flow::Continue;
        }
        let Some(entity) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        let (mut data, has_variant) = game::read_sniffer_data(host, entity);
        // Egg-hatched sniffers bypass finalize_spawn in vanilla & Horizon, so assign
        // their variant here when joining fresh without a variant tag.
        if !event.loaded_from_disk && !has_variant {
            let seed = self.next_seed(
                (event.entity as u64)
                    ^ event.pos[0].to_bits()
                    ^ event.pos[1].to_bits().rotate_left(17)
                    ^ event.pos[2].to_bits().rotate_left(33),
            );
            let variant = self.select_variant_for_spawn(host, event.dimension, event.pos, seed);
            data.variant = variant;
            game::write_sniffer_data(host, entity, data);
        }
        if let Some(living) = host.living(entity) {
            game::apply_variant_scale_modifier(host, living, data.variant);
        }
        self.record_sniffer(event.entity, data);
        Flow::Continue
    }

    fn entity_leave_level(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut EntityLeaveLevelEvent<'_>,
    ) {
        if game::is_sniffer_kind(event.kind) {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.sniffers.remove(&event.entity);
            st.last_dug_tick.remove(&event.entity);
        }
    }

    fn entity_size(&self, host: &dyn Host, event: &mut EntitySizeEvent<'_>) {
        let Some(kind) = event.entity.kind(host) else {
            return;
        };
        if !game::is_sniffer_kind(&kind.id(host)) {
            return;
        }
        // Vanilla/Horizon already multiplies dimensions by `minecraft:scale`;
        // avoid double-scaling when our permanent scale modifier is already installed.
        if game::has_variant_scale_modifier(host, event.entity) {
            return;
        }
        let (data, has_variant) = game::read_sniffer_data(host, event.entity);
        if has_variant && (data.variant.size() - 1.0).abs() >= 1e-6 {
            let scaled = rules::scaled_dimensions(*event.size, data.variant);
            if scaled.iter().all(|v| v.is_finite() && (0.0..=32.0).contains(v)) {
                *event.size = scaled;
            }
        }
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if !game::is_sniffer_kind(event.kind) {
            return None;
        }
        match host {
            HostSide::Server(server) => self.handle_server_sniffer_interact(server, event),
            HostSide::Client(_) => None,
        }
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        if !game::is_sniffer_kind(event.kind) {
            return Flow::Continue;
        }
        let Some(entity) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        let (data, _) = game::read_sniffer_data(host, entity);

        // Riding behavior: pause sniffer AI and sync rotation with controlling player.
        let has_player_rider = if data.saddled {
            entity
                .passengers(host)
                .and_then(|p| p.into_iter().next())
                .filter(|rider| {
                    rider
                        .kind(host)
                        .is_some_and(|k| k.id(host) == "minecraft:player")
                })
        } else {
            None
        };

        if let Some(mob) = host.mob(entity) {
            if let Some(rider) = has_player_rider {
                let _ = mob.set_ai_paused(host, true);
                if let Some([p_yaw, p_pitch]) = rider.rotation(host) {
                    let (yaw, pitch) = rules::ridden_rotation(p_yaw, p_pitch);
                    let _ = entity.set_rotation(host, yaw, pitch);
                    let _ = entity.set_head_yaw(host, yaw);
                    let _ = entity.set_body_yaw(host, yaw);
                }
            } else {
                let _ = mob.set_ai_paused(host, false);
            }
        }

        // Suspicious block excavation check: when a sniffer is not ridden and its
        // head target is over a brushable suspicious block while in digging pose/state,
        // unpack the brushable loot table and replace the block with its base material.
        if has_player_rider.is_none()
            && let Some(pos) = entity.position(host)
            && let Some([yaw, pitch]) = entity.rotation(host)
            && let Some(level) = entity.level(host).or_else(|| host.level(event.dimension))
        {
            let is_digging = entity.pose(host).is_some_and(|p| p == "digging");
            if is_digging {
                let tick = entity.tick_count(host).unwrap_or(0);
                let should_check = {
                    let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                    let prev = st.last_dug_tick.get(&event.entity).copied();
                    if rules::should_check_dig_tick(prev, tick) {
                        st.last_dug_tick.insert(event.entity, tick);
                        true
                    } else {
                        false
                    }
                };
                if should_check {
                    let target = rules::dig_target_block(pos, yaw, pitch);
                    let _ = game::excavate_suspicious_block(host, level, target);
                }
            }
        }

        Flow::Continue
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        if !game::is_sniffer_kind(event.kind) {
            return Flow::Continue;
        }
        let Some(entity) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        let (data, _) = game::read_sniffer_data(host, entity);
        if data.saddled
            && let Ok(saddle_id) = Identifier::parse(rules::SADDLE_ITEM_ID)
            && let Some(saddle_key) = host.item_key(&saddle_id)
            && let Some(stack) = ItemStack::new(saddle_key, 1)
        {
            let pos = entity.position(host).unwrap_or([0.0; 3]);
            event.drops.push(ItemDrop::new(stack, pos, [0.0, 0.2, 0.0], 10));
        }
        {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.sniffers.remove(&event.entity);
            st.last_dug_tick.remove(&event.entity);
        }
        Flow::Continue
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let Some(root) = event.command.literals.first().map(String::as_str) else {
            return Flow::Continue;
        };
        if root != rules::MOD_ID {
            return Flow::Continue;
        }
        let sub = event
            .command
            .literals
            .get(1)
            .map(String::as_str)
            .unwrap_or("info");
        let reply = match sub {
            "info" => {
                let (total, tamed, saddled) = self.summary_counts();
                rules::format_mod_info(total, tamed, saddled)
            }
            "variant" => {
                let raw = event
                    .command
                    .arguments
                    .first()
                    .and_then(|arg| match &arg.value {
                        CommandArgumentValue::String(s) => Some(s.as_str()),
                        _ => None,
                    })
                    .unwrap_or("default");
                match SnifferVariant::parse(raw) {
                    Some(v) => rules::format_variant_info(v),
                    None => format!(
                        "sussysniffers: unknown variant '{raw}'. Valid: {}",
                        SnifferVariant::ALL
                            .iter()
                            .map(|v| v.short_name())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                }
            }
            _ => return Flow::Continue,
        };
        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn with_mod<R>(f: impl FnOnce() -> R) -> R {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Sussysniffers::default()),
        )];
        testing::with_mods(entries.into(), f)
    }

    #[test]
    fn registers_cleanly_on_fake_host_and_opts_into_entity_tick() {
        with_mod(|| {
            let mut host = FakeHost::new();
            let mut listened = false;
            dispatch_entity_tick_listened(&mut host, &mut listened);
            assert!(listened, "mod must opt into entity_tick_listened");
        });
    }

    #[test]
    fn registers_sussysniffers_commands_on_fake_host() {
        with_mod(|| {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            dispatch_register_commands(&mut host, &mut commands);
            let usages: Vec<&str> = commands.iter().map(|c| c.usage.as_str()).collect();
            assert!(usages.contains(&"sussysniffers info"));
            assert!(usages.contains(&"sussysniffers variant <variant:word>"));
        });
    }

    #[test]
    fn command_info_and_variant_work_cleanly() {
        let plugin = Sussysniffers::default();
        plugin.record_sniffer(
            42,
            SnifferData {
                variant: SnifferVariant::Sculk,
                owner: Some(123),
                saddled: true,
            },
        );
        let (total, tamed, saddled) = plugin.summary_counts();
        assert_eq!((total, tamed, saddled), (1, 1, 1));
        assert_eq!(
            rules::format_variant_info(SnifferVariant::Nether),
            "sussysniffers: variant=sussysniffers:nether scale=0.60 texture=sussysniffers:textures/entity/sniffer/nether.png"
        );
    }

    #[test]
    fn run_mod_command_answers_info_variant_and_errors_with_feedback() {
        with_mod(|| {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let mut ran = false;
            let info_cmd = CommandInvocation::new(
                vec!["sussysniffers".into(), "info".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            dispatch_run_mod_command(&mut host, &source, &info_cmd, &mut ran);
            assert!(ran, "sussysniffers info should be handled");
            let info_text = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(info_text.contains("9 variants"), "got: {info_text}");
            assert!(info_text.contains("tame_tag=#sussysniffers:sniffer_tame"), "got: {info_text}");
            assert!(info_text.contains("diggable_tag=#minecraft:sniffer_diggable_block"), "got: {info_text}");
            assert!(info_text.contains("tracked=0 (tamed=0, saddled=0)"), "got: {info_text}");

            for v in SnifferVariant::ALL {
                let mut ran_variant = false;
                let variant_cmd = CommandInvocation::new(
                    vec!["sussysniffers".into(), "variant".into()],
                    vec![CommandArgument::new(
                        "variant".into(),
                        CommandArgumentValue::String(v.short_name().into()),
                    )],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                );
                dispatch_run_mod_command(&mut host, &source, &variant_cmd, &mut ran_variant);
                assert!(ran_variant, "sussysniffers variant {} should be handled", v.short_name());
                let text = format!("{:?}", host.commands.feedback.last().unwrap());
                assert!(text.contains(&rules::format_variant_info(v)), "got: {text}");
            }

            let mut ran_unknown = false;
            let unknown_cmd = CommandInvocation::new(
                vec!["sussysniffers".into(), "variant".into()],
                vec![CommandArgument::new(
                    "variant".into(),
                    CommandArgumentValue::String("bogus".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            dispatch_run_mod_command(&mut host, &source, &unknown_cmd, &mut ran_unknown);
            assert!(ran_unknown, "unknown variant should still be handled with error feedback");
            let err_text = format!("{:?}", host.commands.feedback.last().unwrap());
            assert!(err_text.contains("unknown variant 'bogus'"), "got: {err_text}");
            assert!(err_text.contains("bedrock"), "got: {err_text}");

            let mut ran_other = false;
            let other_cmd = CommandInvocation::new(
                vec!["unrelated".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            dispatch_run_mod_command(&mut host, &source, &other_cmd, &mut ran_other);
            assert!(!ran_other, "unrelated command must pass through");

            let mut ran_sub = false;
            let bad_sub = CommandInvocation::new(
                vec!["sussysniffers".into(), "nope".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            dispatch_run_mod_command(&mut host, &source, &bad_sub, &mut ran_sub);
            assert!(!ran_sub, "unknown subcommand must pass through");
        });
    }

    #[test]
    fn entity_leave_level_cleans_only_sniffers() {
        let plugin = Sussysniffers::default();
        plugin.record_sniffer(
            10,
            SnifferData {
                variant: SnifferVariant::Bedrock,
                owner: Some(99),
                saddled: true,
            },
        );
        plugin.record_sniffer(
            20,
            SnifferData {
                variant: SnifferVariant::Cherry,
                owner: None,
                saddled: false,
            },
        );
        {
            let mut st = plugin.state.lock().unwrap();
            st.last_dug_tick.insert(10, 50);
            st.last_dug_tick.insert(20, 75);
        }

        let mut host = FakeHost::new();
        let mut non_sniffer = EntityLeaveLevelEvent {
            dimension: "minecraft:overworld",
            entity: 10,
            kind: "minecraft:pig",
            reason: LeaveReason::Discarded,
            stack: None,
        };
        plugin.entity_leave_level(&mut host, &mut non_sniffer);
        assert_eq!(plugin.summary_counts(), (2, 1, 1));

        let mut sniffer_leave = EntityLeaveLevelEvent {
            dimension: "minecraft:overworld",
            entity: 10,
            kind: "minecraft:sniffer",
            reason: LeaveReason::UnloadedToChunk,
            stack: None,
        };
        plugin.entity_leave_level(&mut host, &mut sniffer_leave);
        assert_eq!(plugin.summary_counts(), (1, 0, 0));
        let st = plugin.state.lock().unwrap();
        assert!(!st.last_dug_tick.contains_key(&10));
        assert!(st.last_dug_tick.contains_key(&20));
    }

    #[test]
    fn non_sniffer_events_are_ignored_safely() {
        use mod_api::prelude::EntitiesHost;
        with_mod(|| {
            let mut host = FakeHost::new();
            host.level.entity(7, "minecraft:cow");
            let cow = host.entity(7).unwrap();

            let mut size = [0.9_f32, 1.4, 1.3];
            dispatch_entity_size(&host, cow, Pose::Standing, size, &mut size);
            assert_eq!(size, [0.9_f32, 1.4, 1.3]);

            let mut interact_res = None;
            dispatch_entity_interact(
                HostSide::Server(&mut host),
                "minecraft:overworld",
                Hand::Main,
                7,
                "minecraft:cow",
                None,
                &mut interact_res,
            );
            assert_eq!(interact_res, None);

            let mut client_res = None;
            dispatch_entity_interact(
                HostSide::Client(&mut host),
                "minecraft:overworld",
                Hand::Main,
                99,
                "minecraft:sniffer",
                None,
                &mut client_res,
            );
            assert_eq!(client_res, None);

            let mut drops = Vec::new();
            let plugin = Sussysniffers::default();
            let mut tick_ev = EntityTickPreEvent {
                dimension: "minecraft:overworld",
                entity: 7,
                kind: "minecraft:cow",
                cancelled: false,
            };
            assert_eq!(plugin.entity_tick_pre(&mut host, &mut tick_ev), Flow::Continue);
            assert!(!tick_ev.cancelled);

            let source = HurtSource {
                damage_type: "minecraft:generic",
                causing: 0,
                direct: 0,
                position: None,
            };
            let mut drops_ev = LivingDropsEvent {
                entity: 7,
                kind: "minecraft:cow",
                player: None,
                source: &source,
                recently_hit: false,
                drops: &mut drops,
                cancelled: false,
            };
            assert_eq!(plugin.living_drops(&mut host, &mut drops_ev), Flow::Continue);
            assert!(drops.is_empty());
        });
    }

    #[test]
    fn entity_leave_level_is_subscribed_via_dispatch() {
        with_mod(|| {
            let mut host = FakeHost::new();
            dispatch_entity_leave_level(
                &mut host,
                "minecraft:overworld",
                123,
                "minecraft:sniffer",
                LeaveReason::Killed,
                None,
            );
        });
    }

    #[test]
    fn variant_selection_fallback_without_level_is_valid() {
        let none = rules::BiomeFlags::default();
        for i in 0..64 {
            let (lush, purple, dark) = rules::variant_rolls_from_seed(i);
            let v = rules::select_variant("minecraft:grass_block", "minecraft:plains", none, lush, purple, dark);
            assert!(matches!(
                v,
                SnifferVariant::Default | SnifferVariant::Dark | SnifferVariant::Purple
            ));
        }
        assert_eq!(
            rules::select_variant("minecraft:bedrock", "minecraft:plains", none, false, 0.5, false),
            SnifferVariant::Bedrock
        );
    }

    #[test]
    fn rules_constants_align_with_game_helpers() {
        assert!(game::is_sniffer_kind("minecraft:sniffer"));
        assert!(game::is_sniffer_kind("sniffer"));
        assert!(!game::is_sniffer_kind("minecraft:cow"));
        assert!(rules::is_valid_id(rules::MOD_ID));
    }
}
