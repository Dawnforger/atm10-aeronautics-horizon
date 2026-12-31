//! Horizon 26.4.1 port of Shiny! (`shiny`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic/`).
//! Horizon host glue and event handlers live here and in `game.rs`.
//!
//! Asset policy: `CLEAN_ROOM_ORIGINAL` — 100% standalone clean-room assets (zero `[[jar]]`).
//! Shiny mobs are marked with the persistent `shiny:shiny` tag, display name `"Shiny <Mob>"`,
//! glowing outline, amethyst spawn chime, and a clean-room animated golden-iridescent client
//! tint via `render_living_tint`. The 5 shiny mob buckets use clean-room procedural icons.

pub mod rules;
mod game;

use mod_api::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// Runtime state shared across hooks.
pub struct Shiny {
    spawn_chance: Mutex<f64>,
    spawn_overrides: Mutex<HashMap<String, f64>>,
    rng: Mutex<rules::ShinyRng>,
    rng_seed: u64,
    shiny_seen: AtomicU64,
}

impl Default for Shiny {
    fn default() -> Self {
        Self::with_seed(0x5368_696e_7921_3031)
    }
}

impl Shiny {
    /// Creates a `Shiny` mod instance with an explicit deterministic RNG seed.
    pub fn with_seed(seed: u64) -> Self {
        let mut overrides = HashMap::new();
        overrides.insert(
            "minecraft:ender_dragon".to_owned(),
            rules::DEFAULT_ENDER_DRAGON_CHANCE,
        );
        Self {
            spawn_chance: Mutex::new(rules::DEFAULT_SHINY_CHANCE),
            spawn_overrides: Mutex::new(overrides),
            rng: Mutex::new(rules::ShinyRng::new(seed)),
            rng_seed: seed,
            shiny_seen: AtomicU64::new(0),
        }
    }

    fn effective_chance(&self, kind: &str) -> f64 {
        let canonical = rules::canonical_entity_id(kind);
        let override_chance = self
            .spawn_overrides
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&canonical)
            .copied();
        rules::effective_spawn_chance(&canonical, override_chance, self.current_chance())
    }

    fn current_chance(&self) -> f64 {
        *self
            .spawn_chance
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    fn set_chance(&self, chance: f64) {
        if let Some(clamped) = rules::validate_chance(chance) {
            *self
                .spawn_chance
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = clamped;
        }
    }

    fn next_roll(&self) -> f64 {
        self.rng
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .next_f64()
    }

    fn handle_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let lits: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        if lits.first().copied() != Some("shiny") {
            return Flow::Continue;
        }

        match lits.get(1).copied() {
            Some("status") => {
                let chance = self.current_chance();
                let seen = self.shiny_seen.load(Ordering::Relaxed);
                let dragon = self.effective_chance("minecraft:ender_dragon");
                game::reply(
                    host,
                    event.source,
                    format!(
                        "[Shiny!] chance={} ({:.4}), ender_dragon={}, eligible_mobs={}, buckets={}, conversions={}, shiny_seen={}",
                        rules::format_chance_percent(chance),
                        chance,
                        rules::format_chance_percent(dragon),
                        rules::SHINY_ENTITY_IDS.len(),
                        rules::SHINY_BUCKETS.len(),
                        rules::SHINY_CONVERSIONS.len(),
                        seen,
                    ),
                );
                Flow::Cancel
            }
            Some("list") => {
                let buckets: Vec<&str> = rules::SHINY_BUCKETS
                    .iter()
                    .map(|(_, b)| b.strip_prefix("shiny:").unwrap_or(b))
                    .collect();
                game::reply(
                    host,
                    event.source,
                    format!(
                        "[Shiny!] {} eligible mobs (incl. ender_dragon); {} buckets: {}",
                        rules::SHINY_ENTITY_IDS.len(),
                        rules::SHINY_BUCKETS.len(),
                        buckets.join(", "),
                    ),
                );
                Flow::Cancel
            }
            Some("chance") => {
                if let Some(CommandArgumentValue::Integer(bp)) = event.command.argument("basis_points")
                {
                    match rules::chance_from_basis_points(*bp) {
                        Some(new_chance) => {
                            self.set_chance(new_chance);
                            game::reply(
                                host,
                                event.source,
                                format!(
                                    "[Shiny!] Set spawn chance to {} ({:.4}, {} bp)",
                                    rules::format_chance_percent(new_chance),
                                    new_chance,
                                    bp
                                ),
                            );
                        }
                        None => {
                            game::reply(
                                host,
                                event.source,
                                "[Shiny!] basis_points must be between 0 and 10000.",
                            );
                        }
                    }
                } else {
                    let chance = self.current_chance();
                    game::reply(
                        host,
                        event.source,
                        format!(
                            "[Shiny!] Current spawn chance: {} ({:.4})",
                            rules::format_chance_percent(chance),
                            chance
                        ),
                    );
                }
                Flow::Cancel
            }
            Some("spawn") => {
                let Some(raw_id) = event
                    .command
                    .argument("kind")
                    .and_then(game::command_id_arg)
                else {
                    game::reply(host, event.source, "[Shiny!] Missing <kind:id>.");
                    return Flow::Cancel;
                };
                let canonical = rules::canonical_entity_id(&raw_id);
                if !rules::is_shiny_eligible(&canonical) {
                    game::reply(
                        host,
                        event.source,
                        format!("[Shiny!] Entity '{canonical}' is not shiny-eligible."),
                    );
                    return Flow::Cancel;
                }
                let Some(dim) = event.command.dimension.id(host) else {
                    game::reply(host, event.source, "[Shiny!] Target level is unavailable.");
                    return Flow::Cancel;
                };
                let Some(level) = host.level(&dim) else {
                    game::reply(host, event.source, "[Shiny!] Target level is unavailable.");
                    return Flow::Cancel;
                };
                let pos = event.command.position;
                if let Some(entity) = level.spawn_mob(host, &canonical, pos, SpawnReason::Command) {
                    game::mark_shiny(host, entity, &canonical, true);
                    self.shiny_seen.fetch_add(1, Ordering::Relaxed);
                    game::reply(
                        host,
                        event.source,
                        format!(
                            "[Shiny!] Spawned {} at ({:.1}, {:.1}, {:.1}).",
                            rules::display_name_for_kind(&canonical),
                            pos[0],
                            pos[1],
                            pos[2]
                        ),
                    );
                } else {
                    game::reply(
                        host,
                        event.source,
                        format!("[Shiny!] Failed to spawn '{canonical}'."),
                    );
                }
                Flow::Cancel
            }
            Some("mark") => {
                if let Some(CommandArgumentValue::Entity(entity)) = event.command.argument("target")
                {
                    let kind = game::entity_kind_id(host, *entity)
                        .unwrap_or_else(|| "minecraft:pig".to_owned());
                    if game::mark_shiny(host, *entity, &kind, true) {
                        self.shiny_seen.fetch_add(1, Ordering::Relaxed);
                    }
                    game::reply(
                        host,
                        event.source,
                        format!("[Shiny!] Marked {} as shiny.", rules::display_name_for_kind(&kind)),
                    );
                } else {
                    game::reply(host, event.source, "[Shiny!] Missing <target:entity>.");
                }
                Flow::Cancel
            }
            Some("clear") => {
                if let Some(CommandArgumentValue::Entity(entity)) = event.command.argument("target")
                {
                    let cleared = game::clear_shiny(host, *entity);
                    game::reply(
                        host,
                        event.source,
                        if cleared {
                            "[Shiny!] Cleared shiny status."
                        } else {
                            "[Shiny!] Entity was not shiny."
                        },
                    );
                } else {
                    game::reply(host, event.source, "[Shiny!] Missing <target:entity>.");
                }
                Flow::Cancel
            }
            Some("check") => {
                if let Some(CommandArgumentValue::Entity(entity)) = event.command.argument("target")
                {
                    let shiny = game::is_entity_shiny(host, *entity);
                    let kind = game::entity_kind_id(host, *entity)
                        .unwrap_or_else(|| "unknown".to_owned());
                    game::reply(
                        host,
                        event.source,
                        format!(
                            "[Shiny!] {kind}: {}",
                            if shiny { "SHINY" } else { "normal" }
                        ),
                    );
                } else {
                    game::reply(host, event.source, "[Shiny!] Missing <target:entity>.");
                }
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Shiny {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn data_map_types(&self, _host: &mut dyn ServerHost, event: &mut DataMapTypesEvent<'_>) {
        event.types.push(game::SpawnChanceMap.ty());
    }

    fn data_maps_updated(&self, host: HostSide<'_>, event: &mut DataMapsUpdatedEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        if event.registry != "minecraft:entity_type" {
            return;
        }
        let Ok(entries) = data_map_decoded_entries(host, &game::SpawnChanceMap) else {
            return;
        };
        let mut next = HashMap::new();
        for item in entries {
            if let Ok((entry_id, chance)) = item {
                next.insert(entry_id, chance);
            }
        }
        *self
            .spawn_overrides
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = next;
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        event.commands.push(Command::new("shiny status"));
        event.commands.push(Command::new("shiny list"));
        event.commands.push(Command::new("shiny chance"));
        event.commands.push(Command::op(
            "shiny chance <basis_points:integer>",
            PermissionLevel::Gamemasters.level(),
        ));
        event.commands.push(Command::op(
            "shiny spawn <kind:id>",
            PermissionLevel::Gamemasters.level(),
        ));
        event.commands.push(Command::op(
            "shiny mark <target:entity>",
            PermissionLevel::Gamemasters.level(),
        ));
        event.commands.push(Command::op(
            "shiny clear <target:entity>",
            PermissionLevel::Gamemasters.level(),
        ));
        event.commands.push(Command::new("shiny check <target:entity>"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        self.handle_command(host, event)
    }

    fn finalize_spawn(&self, _host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        let spawn_kind = game::map_spawn_reason(event.reason);
        if rules::should_skip_finalize_spawn(event.kind)
            || !spawn_kind.is_valid_for_shiny()
            || !rules::is_shiny_eligible(event.kind)
        {
            return Flow::Continue;
        }
        let chance = self.effective_chance(event.kind);
        let roll = rules::deterministic_spawn_roll(
            self.rng_seed,
            event.dimension,
            event.kind,
            event.pos,
        );
        if rules::roll_succeeds(roll, chance) {
            let _ = event.edits.add_tag(event.mob, rules::SHINY_TAG);
            let _ = event.edits.set_custom_name(
                event.mob,
                Some(Text::literal(rules::display_name_for_kind(event.kind))),
            );
        }
        Flow::Continue
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        if event.loaded_from_disk {
            return Flow::Continue;
        }
        let Some(entity) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        if game::is_entity_shiny(host, entity) {
            let _ = entity.set_glowing(host, true);
            let _ = entity.play_sound(host, "minecraft:block.amethyst_block.chime", 0.7, 1.35);
            self.shiny_seen.fetch_add(1, Ordering::Relaxed);
            return Flow::Continue;
        }
        // Special handling for Ender Dragon (matches EventHandler.onDragonSpawn) and
        // Armor Stand (not a Mob, so it bypasses Mob.getSpawnType() and finalize_spawn).
        if rules::should_roll_on_join(event.kind) {
            let chance = self.effective_chance(event.kind);
            let roll = self.next_roll();
            if rules::roll_succeeds(roll, chance) {
                game::mark_shiny(host, entity, event.kind, true);
                self.shiny_seen.fetch_add(1, Ordering::Relaxed);
            }
        }
        Flow::Continue
    }

    fn entity_breed(&self, host: &mut dyn ServerHost, event: &mut EntityBreedEvent) {
        let Some(child_id) = event.child else {
            return;
        };
        let parent_a_shiny = host
            .entity(event.parent)
            .is_some_and(|e| game::is_entity_shiny(host, e));
        let parent_b_shiny = host
            .entity(event.partner)
            .is_some_and(|e| game::is_entity_shiny(host, e));
        let Some(child) = host.entity(child_id) else {
            return;
        };
        let child_already_shiny = game::is_entity_shiny(host, child);
        let kind = game::entity_kind_id(host, child).unwrap_or_else(|| "minecraft:pig".into());
        if !rules::is_shiny_eligible(&kind) {
            return;
        }
        let base_chance = self.effective_chance(&kind);
        let chance = rules::effective_breeding_shiny_chance(
            parent_a_shiny,
            parent_b_shiny,
            child_already_shiny,
            base_chance,
        );
        if chance <= 0.0 {
            return;
        }
        let roll = self.next_roll();
        if rules::roll_succeeds(roll, chance) {
            game::mark_shiny(host, child, &kind, true);
            self.shiny_seen.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn living_conversion_post(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingConversionPostEvent<'_>,
    ) {
        let old_tags = host
            .entity(event.entity)
            .and_then(|e| e.tags(host))
            .unwrap_or_default();
        if !rules::should_preserve_shiny_on_conversion(&old_tags) {
            return;
        }
        if let Some(converted) = host.entity(event.converted) {
            game::mark_shiny(host, converted, event.converted_kind, true);
            self.shiny_seen.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn entity_interact(
        &self,
        host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let stack = event.stack?;
        let held_id = stack.item().id(host);
        if held_id != "minecraft:water_bucket" {
            return None;
        }
        let bucket_id = rules::bucket_for_mob(event.kind)?;
        let Ok(entity_id) = u32::try_from(event.entity) else {
            return None;
        };
        let entity = host.entity(entity_id)?;
        if !game::is_entity_shiny(host, entity) {
            return None;
        }
        let player = host.players().acting_player()?;
        if !game::replace_held_item(host, player, event.hand, bucket_id, false) {
            return None;
        }
        let _ = entity.play_sound(host, "minecraft:item.bucket.fill_fish", 1.0, 1.15);
        let _ = entity.discard(host);
        Some(InteractionResult::Success)
    }

    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let Some(stack) = event.click.stack else {
            return Flow::Continue;
        };
        let held_id = stack.item().id(host);
        let Some(mob_id) = rules::mob_for_bucket(&held_id) else {
            return Flow::Continue;
        };
        let dim = event.click.dimension.key().id();
        let Some(level) = host.level(dim) else {
            return Flow::Continue;
        };
        let spawn_pos = game::adjacent_spawn_pos(event.click.pos, event.click.hit.face);
        if let Some(mob) = level.spawn_mob(host, mob_id, spawn_pos, SpawnReason::SpawnItemUse) {
            game::mark_shiny(host, mob, mob_id, true);
            // Upstream ModItems uses BUCKET_EMPTY_AXOLOTL for all 5 shiny buckets.
            let _ = mob.play_sound(host, "minecraft:item.bucket.empty_axolotl", 1.0, 1.15);
            if let Some(player) = host.player(event.click.player) {
                game::replace_held_item(host, player, event.click.hand, "minecraft:bucket", true);
            }
            *event.use_block = TriState::False;
            *event.use_item = TriState::False;
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        // Matches upstream ClientEvents.buildContents: all 5 shiny buckets in Tools & Utilities.
        if event.tab != "minecraft:tools_and_utilities" {
            return;
        }
        for &(_mob, bucket_id) in rules::SHINY_BUCKETS {
            if let Some(key) = game::item_key(host, bucket_id)
                && let Some(stack) = ItemStack::new(key, 1)
            {
                event.items.push(stack);
            }
        }
    }

    fn render_living_tint(&self, _host: &dyn ClientHost, event: &mut RenderLivingTintEvent<'_>) {
        if let Some(name) = event.entity.custom_name
            && rules::is_shiny_name(name)
        {
            event.tint = rules::shiny_tint_argb(event.entity.age);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn console_source() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::Owners,
        }
    }

    fn run_console_cmd(
        shiny: &Shiny,
        host: &mut FakeHost,
        literals: &[&str],
        arguments: Vec<CommandArgument>,
    ) -> Flow {
        let dim = mod_api::__private::dimension_key("minecraft:overworld");
        let cmd = CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            arguments,
            dim,
            [0.0, 64.0, 0.0],
        );
        let source = console_source();
        let mut event = RunModCommandEvent {
            source: &source,
            command: &cmd,
            cancelled: false,
        };
        shiny.run_mod_command(host, &mut event)
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("shiny", Box::new(Shiny::with_seed(42)))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(rules::SHINY_ENTITY_IDS.len(), 82);
            assert_eq!(rules::SHINY_BUCKETS.len(), 5);
        });
    }

    #[test]
    fn spawn_chance_data_map_decodes_compound_and_scalar() {
        let Tag::Compound(compound) =
            Tag::compound([("spawnChance", Tag::Double(0.05_f64.to_bits()))])
        else {
            unreachable!();
        };
        assert_eq!(
            game::SpawnChanceMap.decode(&Tag::Compound(compound)),
            Some(0.05)
        );
        let Tag::Compound(float_compound) =
            Tag::compound([("spawnChance", Tag::Float(0.25_f32.to_bits()))])
        else {
            unreachable!();
        };
        assert_eq!(
            game::SpawnChanceMap.decode(&Tag::Compound(float_compound)),
            Some(0.25)
        );
        assert_eq!(
            game::SpawnChanceMap.decode(&Tag::Float(0.25_f32.to_bits())),
            Some(0.25)
        );
        assert_eq!(
            game::SpawnChanceMap.decode(&Tag::Double(2.0_f64.to_bits())),
            Some(1.0)
        );
        assert_eq!(game::SpawnChanceMap.decode(&Tag::Int(1)), Some(1.0));
        assert_eq!(
            game::SpawnChanceMap.decode(&Tag::String("bad".into())),
            None
        );
        assert_eq!(game::SpawnChanceMap.id(), rules::SPAWN_CHANCE_MAP_ID);
    }

    #[test]
    fn commands_register_expected_usages_and_types() {
        let shiny = Shiny::with_seed(42);
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut event = RegisterCommandsEvent {
            commands: &mut cmds,
        };
        shiny.register_commands(&mut host, &mut event);
        let lines: Vec<&str> = cmds.iter().map(|c| c.usage.as_str()).collect();
        assert!(lines.contains(&"shiny status"));
        assert!(lines.contains(&"shiny list"));
        assert!(lines.contains(&"shiny chance"));
        assert!(lines.contains(&"shiny chance <basis_points:integer>"));
        assert!(lines.contains(&"shiny spawn <kind:id>"));
        assert!(lines.contains(&"shiny mark <target:entity>"));
        assert!(lines.contains(&"shiny clear <target:entity>"));
        assert!(lines.contains(&"shiny check <target:entity>"));
    }

    #[test]
    fn data_map_types_registers_spawn_chance_map() {
        let shiny = Shiny::with_seed(42);
        let mut host = FakeHost::new();
        let mut types = Vec::new();
        let mut event = DataMapTypesEvent { types: &mut types };
        shiny.data_map_types(&mut host, &mut event);
        assert_eq!(types.len(), 1);
        assert_eq!(types[0].id, rules::SPAWN_CHANCE_MAP_ID);
    }

    #[test]
    fn console_commands_status_list_and_chance_update_state() {
        let entries = vec![ModEntry::new("shiny", Box::new(Shiny::with_seed(42)))];
        testing::with_mods(entries.into(), || {
            let _world = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let shiny = Shiny::with_seed(42);
            let mut host = FakeHost::new();
            host.level.entity(1, "minecraft:ender_dragon");
            let _ = host.resolve_entity_types();

            assert!(matches!(
                run_console_cmd(&shiny, &mut host, &["shiny", "status"], vec![]),
                Flow::Cancel
            ));
            assert!(
                host.commands
                    .feedback
                    .iter()
                    .any(|t| t.plain().contains("eligible_mobs=82")),
                "unexpected status feedback: {:?}",
                host.commands.feedback
            );

            host.commands.feedback.clear();
            assert!(matches!(
                run_console_cmd(&shiny, &mut host, &["shiny", "list"], vec![]),
                Flow::Cancel
            ));
            assert!(
                host.commands
                    .feedback
                    .iter()
                    .any(|t| t.plain().contains("shiny_axolotl_bucket")),
                "unexpected list feedback: {:?}",
                host.commands.feedback
            );

            host.commands.feedback.clear();
            assert!(matches!(
                run_console_cmd(
                    &shiny,
                    &mut host,
                    &["shiny", "chance"],
                    vec![CommandArgument::new(
                        "basis_points".into(),
                        CommandArgumentValue::Integer(10_000),
                    )],
                ),
                Flow::Cancel
            ));
            assert_eq!(shiny.current_chance(), 1.0);
            assert!(
                host.commands
                    .feedback
                    .iter()
                    .any(|t| t.plain().contains("100.00%")),
                "unexpected chance feedback: {:?}",
                host.commands.feedback
            );

            // Out-of-range basis points must be refused without mutating chance.
            host.commands.feedback.clear();
            assert!(matches!(
                run_console_cmd(
                    &shiny,
                    &mut host,
                    &["shiny", "chance"],
                    vec![CommandArgument::new(
                        "basis_points".into(),
                        CommandArgumentValue::Integer(99_999),
                    )],
                ),
                Flow::Cancel
            ));
            assert_eq!(shiny.current_chance(), 1.0);
            assert!(
                host.commands
                    .feedback
                    .iter()
                    .any(|t| t.plain().contains("between 0 and 10000")),
            );
        });
    }

    #[test]
    fn spawn_command_rejects_ineligible_entity() {
        let shiny = Shiny::with_seed(42);
        let mut host = FakeHost::new();
        assert!(matches!(
            run_console_cmd(
                &shiny,
                &mut host,
                &["shiny", "spawn"],
                vec![CommandArgument::new(
                    "kind".into(),
                    CommandArgumentValue::String("minecraft:armor_stand_fake".into()),
                )],
            ),
            Flow::Cancel
        ));
        assert!(
            host.commands
                .feedback
                .iter()
                .any(|t| t.plain().contains("not shiny-eligible")),
        );
    }

    #[test]
    fn entity_join_level_skips_loaded_from_disk() {
        let shiny = Shiny::with_seed(42);
        let mut host = FakeHost::new();
        host.level.entity(50, "minecraft:ender_dragon");
        let mut event = EntityJoinLevelEvent {
            dimension: "minecraft:overworld",
            entity: 50,
            kind: "minecraft:ender_dragon",
            pos: [0.0, 80.0, 0.0],
            loaded_from_disk: true,
            cancelled: false,
        };
        assert!(matches!(
            shiny.entity_join_level(&mut host, &mut event),
            Flow::Continue
        ));
        assert_eq!(shiny.shiny_seen.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn spawn_reason_mapping_matches_upstream_rules() {
        assert!(game::map_spawn_reason(SpawnReason::Natural).is_valid_for_shiny());
        assert!(game::map_spawn_reason(SpawnReason::ChunkGeneration).is_valid_for_shiny());
        assert!(game::map_spawn_reason(SpawnReason::SpawnItemUse).is_valid_for_shiny());
        assert!(game::map_spawn_reason(SpawnReason::Structure).is_valid_for_shiny());
        assert!(!game::map_spawn_reason(SpawnReason::Spawner).is_valid_for_shiny());
        assert!(!game::map_spawn_reason(SpawnReason::TrialSpawner).is_valid_for_shiny());
        assert!(!game::map_spawn_reason(SpawnReason::Command).is_valid_for_shiny());
        assert!(!game::map_spawn_reason(SpawnReason::Reinforcement).is_valid_for_shiny());
    }

    #[test]
    fn adjacent_spawn_pos_offsets_along_clicked_face() {
        assert_eq!(
            game::adjacent_spawn_pos([10, 64, -5], [0, 1, 0]),
            [10.5, 65.1, -4.5]
        );
        assert_eq!(
            game::adjacent_spawn_pos([10, 64, -5], [1, 0, 0]),
            [11.5, 64.1, -4.5]
        );
    }

    #[test]
    fn command_id_arg_accepts_both_id_and_string() {
        let id = Identifier::parse("minecraft:cow").expect("valid id");
        assert_eq!(
            game::command_id_arg(&CommandArgumentValue::Id(id)),
            Some("minecraft:cow".to_owned())
        );
        assert_eq!(
            game::command_id_arg(&CommandArgumentValue::String("pig".to_owned())),
            Some("pig".to_owned())
        );
        assert_eq!(game::command_id_arg(&CommandArgumentValue::Integer(5)), None);
    }

    #[test]
    fn spawn_command_accepts_identifier_argument() {
        let shiny = Shiny::with_seed(42);
        let mut host = FakeHost::new();
        let id = Identifier::parse("minecraft:boat").expect("valid id");
        assert!(matches!(
            run_console_cmd(
                &shiny,
                &mut host,
                &["shiny", "spawn"],
                vec![CommandArgument::new(
                    "kind".into(),
                    CommandArgumentValue::Id(id),
                )],
            ),
            Flow::Cancel
        ));
        assert!(
            host.commands
                .feedback
                .iter()
                .any(|t| t.plain().contains("not shiny-eligible")),
            "unexpected feedback: {:?}",
            host.commands.feedback
        );
    }

    #[test]
    fn chance_query_and_missing_target_replies_are_explicit() {
        let shiny = Shiny::with_seed(42);
        let mut host = FakeHost::new();

        assert!(matches!(
            run_console_cmd(&shiny, &mut host, &["shiny", "chance"], vec![]),
            Flow::Cancel
        ));
        assert!(
            host.commands
                .feedback
                .iter()
                .any(|t| t.plain().contains("0.20%")),
        );

        for sub in ["mark", "clear", "check"] {
            host.commands.feedback.clear();
            assert!(matches!(
                run_console_cmd(&shiny, &mut host, &["shiny", sub], vec![]),
                Flow::Cancel
            ));
            assert!(
                host.commands
                    .feedback
                    .iter()
                    .any(|t| t.plain().contains("Missing <target:entity>")),
                "subcommand {sub} missing feedback: {:?}",
                host.commands.feedback
            );
        }
    }

    #[test]
    fn conversion_post_leaves_missing_source_unchanged() {
        let shiny = Shiny::with_seed(42);
        let mut host = FakeHost::new();
        let mut event = LivingConversionPostEvent {
            entity: 999,
            kind: "minecraft:zombie",
            converted: 1000,
            converted_kind: "minecraft:drowned",
        };
        shiny.living_conversion_post(&mut host, &mut event);
        assert_eq!(shiny.shiny_seen.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn creative_tab_ignores_unrelated_tabs() {
        let entries = vec![ModEntry::new("shiny", Box::new(Shiny::with_seed(42)))];
        testing::with_mods(entries.into(), || {
            let _world = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let shiny = Shiny::with_seed(42);
            let mut host = FakeHost::new();
            let mut other_items = Vec::new();
            let mut other_event = BuildCreativeModeTabContentsEvent {
                tab: "minecraft:building_blocks",
                has_permissions: false,
                items: &mut other_items,
            };
            shiny.build_creative_mode_tab_contents(&mut host, &mut other_event);
            assert!(other_items.is_empty());
        });
    }

    #[test]
    fn entity_interact_ignores_empty_hand_and_non_bucketable_mob() {
        let shiny = Shiny::with_seed(42);
        let mut host = FakeHost::new();
        let mut event = EntityInteractEvent {
            dimension: "minecraft:overworld",
            hand: Hand::Main,
            entity: 1,
            kind: "minecraft:cow",
            stack: None,
        };
        assert!(shiny.entity_interact(HostSide::Server(&mut host), &mut event).is_none());
        assert!(shiny.entity_interact(HostSide::Client(&mut host), &mut event).is_none());
    }
}
