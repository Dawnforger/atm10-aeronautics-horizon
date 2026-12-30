//! Horizon port of Create Aquatic Ambitions (`create_aquatic_ambitions`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Horizon host integration lives here and in `game.rs`:
//! - Registers `create_aquatic_ambitions:channeling` recipe type & raw serializer
//! - Registers `create_aquatic_ambitions:mechanical_conduit` block entity type & ticking part
//! - Direct bucket right-click feeding (water/lava/milk), sneak-right-click mode cycling,
//!   standing-right-click Goggle-style status readout
//! - Global `block_drops` hook implementing all 20 vanilla coral silkless loot modifiers
//! - `/caa` command (`status`, `effects`, `recipes`, `channel`, `feed`, `mode`)

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    ConduitAction, ConduitCageConfig, EntityKind, EntitySelectionMode, MechanicalConduitState,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Commands registered with Horizon.
const COMMANDS: &[&str] = &[
    "caa status",
    "caa status <pos:block_pos>",
    "caa effects",
    "caa recipes",
    "caa channel <item:id>",
    "caa feed <pos:block_pos> <fluid:id>",
    "caa feed <pos:block_pos> <fluid:id> <amount:integer>",
    "caa mode <pos:block_pos> <mode:word>",
];

#[derive(Debug, Clone)]
enum PendingOp {
    Feed {
        fluid: String,
        amount_mb: i32,
        potion_effects: Vec<(String, i32)>,
    },
    SetMode(EntitySelectionMode),
}

/// Shared runtime state across hooks and parts.
#[derive(Default)]
pub struct State {
    cfg: ConduitCageConfig,
    /// Pending operations queued by right-clicks or `/caa` commands, applied on next block-entity tick.
    pending: Mutex<HashMap<[i32; 3], Vec<PendingOp>>>,
    /// Latest state snapshot per conduit cage position, for instant status reads.
    snapshots: Mutex<HashMap<[i32; 3], MechanicalConduitState>>,
}

impl State {
    fn queue_op(&self, pos: [i32; 3], op: PendingOp) {
        game::lock(&self.pending).entry(pos).or_default().push(op);
    }

    fn take_ops(&self, pos: [i32; 3]) -> Vec<PendingOp> {
        game::lock(&self.pending).remove(&pos).unwrap_or_default()
    }

    fn set_snapshot(&self, pos: [i32; 3], state: MechanicalConduitState) {
        game::lock(&self.snapshots).insert(pos, state);
    }

    fn get_snapshot(&self, pos: [i32; 3]) -> Option<MechanicalConduitState> {
        game::lock(&self.snapshots).get(&pos).cloned()
    }
}

/// Block-entity part attached to `create_aquatic_ambitions:mechanical_conduit`.
#[derive(Clone)]
struct MechanicalConduitPart(Arc<State>);

impl MechanicalConduitPart {
    fn apply_actions(
        &self,
        host: &mut dyn ServerHost,
        pos: [i32; 3],
        state: &MechanicalConduitState,
        actions: &[ConduitAction],
    ) {
        if actions.is_empty() {
            return;
        }
        let cfg = self.0.cfg;
        let r = f64::from(cfg.range);
        let dim = host.dimension().to_string();
        let Some(level) = host.level(&dim) else {
            return;
        };
        let min = [
            f64::from(pos[0]) - r,
            f64::from(pos[1]) - r,
            f64::from(pos[2]) - r,
        ];
        let max = [
            f64::from(pos[0] + 1) + r,
            f64::from(pos[1] + 1) + r,
            f64::from(pos[2] + 1) + r,
        ];
        let Some(entities) = level.entities_in(host, min, max) else {
            return;
        };

        for entity in entities {
            let Some(living) = host.living(entity) else {
                continue;
            };
            let Some(epos) = entity.position(host) else {
                continue;
            };
            let block_pos = [
                epos[0].floor() as i32,
                epos[1].floor() as i32,
                epos[2].floor() as i32,
            ];
            if !rules::is_within_range(pos, block_pos, cfg.range) {
                continue;
            }
            let type_id = game::entity_type_id(host, entity.kind(host));
            let kind = EntityKind::classify_id(type_id);
            if !state.selection_mode.matches(kind) {
                continue;
            }

            for action in actions {
                match action {
                    ConduitAction::ClearEffects => {
                        let _ = living.remove_all_effects(host);
                    }
                    ConduitAction::SetOnFire => {
                        let _ = entity.set_remaining_fire_ticks(host, rules::BURNING_FIRE_TICKS);
                    }
                    ConduitAction::ApplyEffect {
                        mob_effect,
                        amplifier,
                    } => {
                        let Some(key) = host.effect_key(mob_effect) else {
                            continue;
                        };
                        let existing = living.effect(host, key).map(|e| e.duration);
                        if rules::should_refresh_effect(existing) {
                            let eff = ActiveEffect::new(
                                key,
                                rules::APPLIED_EFFECT_DURATION_TICKS,
                                *amplifier,
                                true,
                                true,
                                true,
                            );
                            let _ = living.add_effect(host, &eff);
                        }
                    }
                }
            }
        }
    }

    fn handle_interact_common(
        &self,
        host: &mut dyn ServerHost,
        pos: [i32; 3],
        player: u128,
        hand: Hand,
        held: Option<&ItemStack>,
    ) -> Option<InteractionResult> {
        // Bucket feeding (water, lava, milk)
        if let Some(stack) = held {
            let item = game::item_id(host, stack);
            if let Some((fluid, empty_bucket)) = rules::bucket_to_fluid(item) {
                self.0.queue_op(
                    pos,
                    PendingOp::Feed {
                        fluid: fluid.to_string(),
                        amount_mb: rules::BUCKET_MB,
                        potion_effects: Vec::new(),
                    },
                );
                let is_creative = host
                    .player(player)
                    .and_then(|p| p.is_creative(host))
                    .unwrap_or(false);
                if !is_creative
                    && let Some(living) = host.player(player).and_then(|p| host.living(p.entity()))
                    && let Some(empty) = game::make_stack(host, empty_bucket, 1)
                {
                    if stack.count() <= 1 {
                        let _ = living.set_hand_item(host, hand, Some(empty));
                    } else {
                        let _ = living.set_hand_item(host, hand, stack.clone().shrink(1));
                        let _ = game::give(host, player, empty);
                    }
                }
                let secs = if fluid == "minecraft:water" {
                    self.0.cfg.water_conversion_sec
                } else {
                    self.0.cfg.fluid_conversion_sec
                };
                game::tell(
                    host,
                    player,
                    format!("Conduit Cage fed 1000mB {fluid} (+{secs}s)."),
                );
                return Some(InteractionResult::Success);
            }

            // Vanilla potion bottle feeding (250mB = 1/4 bucket -> potion_conversion_sec / 4 = 75s)
            if item == "minecraft:potion" {
                let potion_effects = game::extract_potion_effects(stack);
                let refs: Vec<(&str, i32)> = potion_effects
                    .iter()
                    .map(|(s, a)| (s.as_str(), *a))
                    .collect();
                let mut preview = self.0.get_snapshot(pos).unwrap_or_default();
                let matched = preview.feed_fluid(
                    "minecraft:potion",
                    rules::POTION_BOTTLE_MB,
                    &refs,
                    self.0.cfg,
                );
                if matched == 0 {
                    game::tell(
                        host,
                        player,
                        "This potion has no compatible Conduit Cage effect.",
                    );
                    return Some(InteractionResult::Success);
                }
                self.0.queue_op(
                    pos,
                    PendingOp::Feed {
                        fluid: "minecraft:potion".to_string(),
                        amount_mb: rules::POTION_BOTTLE_MB,
                        potion_effects,
                    },
                );
                self.0.set_snapshot(pos, preview);
                let is_creative = host
                    .player(player)
                    .and_then(|p| p.is_creative(host))
                    .unwrap_or(false);
                if !is_creative
                    && let Some(living) = host.player(player).and_then(|p| host.living(p.entity()))
                    && let Some(bottle) = game::make_stack(host, "minecraft:glass_bottle", 1)
                {
                    if stack.count() <= 1 {
                        let _ = living.set_hand_item(host, hand, Some(bottle));
                    } else {
                        let _ = living.set_hand_item(host, hand, stack.clone().shrink(1));
                        let _ = game::give(host, player, bottle);
                    }
                }
                let secs = (self.0.cfg.potion_conversion_sec * rules::POTION_BOTTLE_MB)
                    / rules::BUCKET_MB;
                game::tell(
                    host,
                    player,
                    format!("Conduit Cage fed 250mB potion ({matched} effect(s), +{secs}s)."),
                );
                return Some(InteractionResult::Success);
            }
        }

        // Empty-hand sneak cycles EntitySelectionMode
        let sneaking = host
            .player(player)
            .and_then(|p| p.entity().is_shift_key_down(host))
            .unwrap_or(false);
        if sneaking && held.is_none() {
            let next = self
                .0
                .get_snapshot(pos)
                .map(|s| s.selection_mode.next())
                .unwrap_or(EntitySelectionMode::Players);
            self.0.queue_op(pos, PendingOp::SetMode(next));
            game::tell(
                host,
                player,
                format!("Conduit Cage target filter: {}", next.display_name()),
            );
            return Some(InteractionResult::Success);
        }

        // Empty-hand standing prints Goggle-style status readout
        if held.is_none() {
            let snap = self.0.get_snapshot(pos).unwrap_or_default();
            game::tell(host, player, game::format_conduit_status(pos, &snap, self.0.cfg));
            return Some(InteractionResult::Success);
        }

        None
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for MechanicalConduitPart {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut state = game::read_conduit_state(&event.entity.nbt);
        let prev_level = state.power_level();
        let prev_awakened = state.awakened_ticks;
        let prev_mode = state.selection_mode;

        // Apply queued interactions / commands
        for op in self.0.take_ops(pos) {
            match op {
                PendingOp::Feed {
                    fluid,
                    amount_mb,
                    potion_effects,
                } => {
                    let refs: Vec<(&str, i32)> = potion_effects
                        .iter()
                        .map(|(s, a)| (s.as_str(), *a))
                        .collect();
                    state.feed_fluid(&fluid, amount_mb, &refs, self.0.cfg);
                }
                PendingOp::SetMode(mode) => {
                    state.selection_mode = mode;
                }
            }
        }

        let actions = state.tick(self.0.cfg);
        self.apply_actions(host, pos, &state, &actions);

        let new_level = state.power_level();
        if new_level != prev_level {
            let _ = game::set_conduit_power_state(host, pos, new_level);
        }

        let changed = new_level != prev_level
            || state.awakened_ticks != prev_awakened
            || state.selection_mode != prev_mode;
        if changed {
            game::write_conduit_state(&mut event.entity.nbt, &state);
            *event.reply = BlockEntityTickReply::Changed;
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
        self.0.set_snapshot(pos, state);
    }
}

#[mod_api::horizon_part]
impl BlockPart for MechanicalConduitPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.handle_interact_common(host, event.click.pos, event.click.player, event.click.hand, None)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.handle_interact_common(
            host,
            event.click.pos,
            event.click.player,
            event.click.hand,
            event.click.stack,
        )
    }
}

/// Top-level mod entry struct.
#[derive(Default)]
pub struct CreateAquaticAmbitions {
    state: Arc<State>,
}

/// Execute a typed `CommandInvocation` for `/caa ...`. Returns `Some(message)` when handled.
fn run_command(
    state: &State,
    _host: &mut dyn ServerHost,
    cmd: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"caa") {
        return None;
    }
    let sub = words.get(1).copied().unwrap_or("status");
    match sub {
        "status" => {
            if let Some(CommandArgumentValue::BlockPos(pos)) = cmd.argument("pos") {
                let snap = state.get_snapshot(*pos).unwrap_or_default();
                return Some(game::format_conduit_status(*pos, &snap, state.cfg));
            }
            Some(format!(
                "Create Aquatic Ambitions v0.1.0-alpha.1: 3 blocks, 5 items, {} conduit effects, {} channeling recipes, {} silkless coral drops (default range={}, limit={}s).",
                rules::CONDUIT_EFFECTS.len(),
                rules::CHANNELING_RECIPES.len(),
                rules::SILKLESS_CORAL_DROPS.len(),
                state.cfg.range,
                state.cfg.awakened_time_limit_sec
            ))
        }
        "effects" => {
            let names: Vec<&str> = rules::CONDUIT_EFFECTS
                .iter()
                .map(|d| {
                    d.id.strip_prefix("create_aquatic_ambitions:")
                        .unwrap_or(d.id)
                })
                .collect();
            Some(format!(
                "Conduit Effects ({}): {}",
                names.len(),
                names.join(", ")
            ))
        }
        "recipes" => Some(format!(
            "Channeling Recipes ({}): coral revivals (15), copper oxidation (27), misc (5). Use /caa channel <item> to inspect.",
            rules::CHANNELING_RECIPES.len()
        )),
        "channel" => {
            let Some(CommandArgumentValue::String(item)) = cmd.argument("item") else {
                return Some("Usage: /caa channel <item_id>".to_string());
            };
            match rules::find_channeling_recipe(item) {
                Some(r) => {
                    let outs: Vec<String> = r
                        .outputs
                        .iter()
                        .map(|o| {
                            if o.chance >= 1.0 {
                                format!("{}x {}", o.count, o.item_id)
                            } else {
                                format!("{}x {} ({:.0}%)", o.count, o.item_id, o.chance * 100.0)
                            }
                        })
                        .collect();
                    Some(format!(
                        "Channeling [{}]: {} -> {}",
                        r.id,
                        r.input,
                        outs.join(" + ")
                    ))
                }
                None => Some(format!("No channeling recipe found for '{item}'.")),
            }
        }
        "feed" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = cmd.argument("pos") else {
                return Some("Usage: /caa feed <x> <y> <z> <fluid> [amount_mb]".to_string());
            };
            let Some(CommandArgumentValue::String(fluid)) = cmd.argument("fluid") else {
                return Some("Usage: /caa feed <x> <y> <z> <fluid> [amount_mb]".to_string());
            };
            let amount_mb = match cmd.argument("amount") {
                Some(CommandArgumentValue::Integer(n)) => *n,
                _ => rules::BUCKET_MB,
            }
            .clamp(1, state.cfg.fluid_capacity_mb.max(rules::BUCKET_MB));
            let mut preview = state.get_snapshot(*pos).unwrap_or_default();
            let matched = preview.feed_fluid(fluid, amount_mb, &[], state.cfg);
            if matched == 0 {
                return Some(format!(
                    "Fluid/effect '{fluid}' does not match any conduit effect."
                ));
            }
            state.queue_op(
                *pos,
                PendingOp::Feed {
                    fluid: fluid.to_string(),
                    amount_mb,
                    potion_effects: Vec::new(),
                },
            );
            state.set_snapshot(*pos, preview);
            Some(format!(
                "Fed {amount_mb}mB '{fluid}' to Conduit Cage at {},{},{} ({matched} effect(s) updated).",
                pos[0], pos[1], pos[2]
            ))
        }
        "mode" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = cmd.argument("pos") else {
                return Some(
                    "Usage: /caa mode <x> <y> <z> <everyone|players|friendly_mobs|players_friendly_mobs|monsters>"
                        .to_string(),
                );
            };
            let Some(CommandArgumentValue::String(mode_str)) = cmd.argument("mode") else {
                return Some(
                    "Usage: /caa mode <x> <y> <z> <everyone|players|friendly_mobs|players_friendly_mobs|monsters>"
                        .to_string(),
                );
            };
            let Some(mode) = EntitySelectionMode::parse(mode_str) else {
                return Some(format!("Unknown selection mode '{mode_str}'."));
            };
            let mut snap = state.get_snapshot(*pos).unwrap_or_default();
            snap.selection_mode = mode;
            state.queue_op(*pos, PendingOp::SetMode(mode));
            state.set_snapshot(*pos, snap);
            Some(format!(
                "Conduit Cage at {},{},{} target filter set to: {}",
                pos[0],
                pos[1],
                pos[2],
                mode.display_name()
            ))
        }
        _ => Some(
            "Unknown /caa subcommand. Try: status, effects, recipes, channel, feed, mode."
                .to_string(),
        ),
    }
}

#[mod_api::horizon_mod]
impl Hooks for CreateAquaticAmbitions {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Register custom channeling recipe type + raw JSON serializer so all 47 channeling recipe JSONs load.
        r.register_recipe_type(rules::RECIPE_TYPE_CHANNELING);
        r.register_raw_recipe_serializer(
            rules::RECIPE_TYPE_CHANNELING,
            rules::RECIPE_TYPE_CHANNELING,
        );

        // Register ticking block entity type for `mechanical_conduit` (Conduit Cage).
        let be_key = r
            .block_entity_type("mechanical_conduit")
            .blocks(&[rules::BLOCK_MECHANICAL_CONDUIT])
            .build();
        let part = MechanicalConduitPart(self.state.clone());
        let _ = r.block_entity_part(&be_key, part);
    }

    /// Global silkless coral loot modifier hook implementing all 20 vanilla coral drop modifiers.
    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        let Some((_, state)) = event.context.block else {
            return;
        };
        let block_id = game::block_id_of(host, Some(state.block()));
        if rules::silkless_coral_drop(block_id).is_some() && event.drops.is_empty() {
            if let Some(stack) = game::make_stack(host, block_id, 1) {
                event.drops.push(stack);
            }
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match run_command(&self.state, host, event.command) {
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

    fn make_cmd(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "create_aquatic_ambitions",
            Box::new(CreateAquaticAmbitions::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn commands_status_effects_recipes_and_channel() {
        let entries = vec![ModEntry::new(
            "create_aquatic_ambitions",
            Box::new(CreateAquaticAmbitions::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();

            let status = run_command(&state, &mut host, &make_cmd(&["caa", "status"], vec![])).unwrap();
            assert!(status.contains("24 conduit effects"));
            assert!(status.contains("47 channeling recipes"));
            assert!(status.contains("20 silkless coral drops"));

            let effects = run_command(&state, &mut host, &make_cmd(&["caa", "effects"], vec![])).unwrap();
            assert!(effects.contains("conduit_power"));
            assert!(effects.contains("burning"));
            assert!(effects.contains("clear"));

            let channel = run_command(
                &state,
                &mut host,
                &make_cmd(
                    &["caa", "channel"],
                    vec![CommandArgument::new(
                        "item".into(),
                        CommandArgumentValue::String("minecraft:ender_eye".into()),
                    )],
                ),
            )
            .unwrap();
            assert!(channel.contains("minecraft:heart_of_the_sea"));

            let unknown = run_command(&state, &mut host, &make_cmd(&["say"], vec![]));
            assert!(unknown.is_none());
        });
    }

    #[test]
    fn command_feed_and_mode_update_conduit_state() {
        let entries = vec![ModEntry::new(
            "create_aquatic_ambitions",
            Box::new(CreateAquaticAmbitions::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();

            let feed_msg = run_command(
                &state,
                &mut host,
                &make_cmd(
                    &["caa", "feed"],
                    vec![
                        CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([10, 64, -5])),
                        CommandArgument::new("fluid".into(), CommandArgumentValue::String("minecraft:water".into())),
                        CommandArgument::new("amount".into(), CommandArgumentValue::Integer(1000)),
                    ],
                ),
            )
            .unwrap();
            assert!(feed_msg.contains("Fed 1000mB 'minecraft:water'"));
            let snap = state.get_snapshot([10, 64, -5]).unwrap();
            assert_eq!(snap.power_level(), rules::ConduitPowerLevel::Awakened);
            assert_eq!(snap.awakened_ticks, 400);

            let mode_msg = run_command(
                &state,
                &mut host,
                &make_cmd(
                    &["caa", "mode"],
                    vec![
                        CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([10, 64, -5])),
                        CommandArgument::new("mode".into(), CommandArgumentValue::String("monsters".into())),
                    ],
                ),
            )
            .unwrap();
            assert!(mode_msg.contains("Monsters"));
            let snap = state.get_snapshot([10, 64, -5]).unwrap();
            assert_eq!(snap.selection_mode, EntitySelectionMode::Monsters);

            let status_pos = run_command(
                &state,
                &mut host,
                &make_cmd(
                    &["caa", "status"],
                    vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([10, 64, -5]))],
                ),
            )
            .unwrap();
            assert!(status_pos.contains("awakened"));
            assert!(status_pos.contains("Monsters"));
            assert!(status_pos.contains("conduit_power"));
        });
    }

    #[test]
    fn nbt_roundtrip_preserves_effects_amplifier_and_mode() {
        let cfg = ConduitCageConfig::default();
        let mut s = MechanicalConduitState::default();
        s.selection_mode = EntitySelectionMode::PlayersFriendlyMobs;
        s.feed_fluid("create:potion", 1000, &[("minecraft:strength", 1)], cfg);
        s.feed_fluid("minecraft:water", 1000, &[], cfg);

        let mut nbt = Compound::new();
        game::write_conduit_state(&mut nbt, &s);

        let loaded = game::read_conduit_state(&nbt);
        assert_eq!(loaded.selection_mode, EntitySelectionMode::PlayersFriendlyMobs);
        assert_eq!(loaded.awakened_ticks, 6000);
        let eff = loaded.effects.get("create_aquatic_ambitions:strength").unwrap();
        assert_eq!(eff.int_ticks(), 6000);
        assert_eq!(eff.amplifier, 1);
        let water = loaded
            .effects
            .get("create_aquatic_ambitions:conduit_power")
            .unwrap();
        assert_eq!(water.int_ticks(), 400);
    }

    #[test]
    fn bad_feed_or_mode_commands_return_clean_errors() {
        let entries = vec![ModEntry::new(
            "create_aquatic_ambitions",
            Box::new(CreateAquaticAmbitions::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();

            let err1 = run_command(
                &state,
                &mut host,
                &make_cmd(
                    &["caa", "feed"],
                    vec![
                        CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([0, 0, 0])),
                        CommandArgument::new("fluid".into(), CommandArgumentValue::String("unknown:sludge".into())),
                    ],
                ),
            )
            .unwrap();
            assert!(err1.contains("does not match"));
            let err2 = run_command(
                &state,
                &mut host,
                &make_cmd(
                    &["caa", "mode"],
                    vec![
                        CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([0, 0, 0])),
                        CommandArgument::new("mode".into(), CommandArgumentValue::String("bogus".into())),
                    ],
                ),
            )
            .unwrap();
            assert!(err2.contains("Unknown selection mode"));
            let err3 = run_command(
                &state,
                &mut host,
                &make_cmd(
                    &["caa", "channel"],
                    vec![CommandArgument::new(
                        "item".into(),
                        CommandArgumentValue::String("minecraft:dirt".into()),
                    )],
                ),
            )
            .unwrap();
            assert!(err3.contains("No channeling recipe"));
        });
    }

    #[test]
    fn command_recipes_and_effect_feed_and_awakened_nbt() {
        let entries = vec![ModEntry::new(
            "create_aquatic_ambitions",
            Box::new(CreateAquaticAmbitions::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let state = State::default();

            let recipes = run_command(&state, &mut host, &make_cmd(&["caa", "recipes"], vec![]))
                .unwrap();
            assert!(recipes.contains("Channeling Recipes (47)"));

            // Feed directly by effect short id + verify clamping to capacity
            let msg = run_command(
                &state,
                &mut host,
                &make_cmd(
                    &["caa", "feed"],
                    vec![
                        CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([1, 100, 1])),
                        CommandArgument::new("fluid".into(), CommandArgumentValue::String("night_vision".into())),
                        CommandArgument::new("amount".into(), CommandArgumentValue::Integer(500)),
                    ],
                ),
            )
            .unwrap();
            assert!(msg.contains("Fed 500mB 'night_vision'"));
            let snap = state.get_snapshot([1, 100, 1]).unwrap();
            assert_eq!(snap.awakened_ticks, 600);
            assert_eq!(snap.power_level(), rules::ConduitPowerLevel::Awakened);

            // Unknown subcommand reports clean help text
            let help = run_command(&state, &mut host, &make_cmd(&["caa", "bogus"], vec![])).unwrap();
            assert!(help.contains("Unknown /caa subcommand"));

            // NBT with only awakenedTimeRemaining preserves awakened timer on read
            let mut nbt = Compound::new();
            nbt.insert(rules::NBT_AWAKENED_TIME.into(), Tag::Int(320));
            nbt.insert(rules::NBT_SELECTION_MODE.into(), Tag::Int(2));
            let loaded = game::read_conduit_state(&nbt);
            assert_eq!(loaded.awakened_ticks, 320);
            assert_eq!(loaded.selection_mode, EntitySelectionMode::FriendlyMobs);
        });
    }

    #[test]
    fn extract_potion_effects_reads_named_and_custom_effects() {
        let mut contents = Compound::new();
        contents.insert("potion".into(), Tag::String("minecraft:strong_strength".into()));
        let mut custom = Compound::new();
        custom.insert("id".into(), Tag::String("minecraft:haste".into()));
        custom.insert("amplifier".into(), Tag::Int(2));
        contents.insert("custom_effects".into(), Tag::List(vec![Tag::Compound(custom)]));

        let effs = game::extract_potion_effects_from_nbt(&contents);
        assert_eq!(
            effs,
            vec![
                ("minecraft:strength".to_string(), 1),
                ("minecraft:haste".to_string(), 2),
            ]
        );
    }

    #[test]
    fn all_commands_use_typed_placeholders() {
        assert!(!COMMANDS.is_empty());
        for cmd in COMMANDS {
            assert!(!cmd.starts_with('/'), "leading slash in command: {cmd}");
            let mut rest = *cmd;
            while let Some(open) = rest.find('<') {
                let after = &rest[open + 1..];
                let close = after.find('>').expect("unclosed placeholder");
                let inner = &after[..close];
                assert!(
                    inner.contains(':'),
                    "untyped placeholder <{inner}> in command: {cmd}"
                );
                rest = &after[close + 1..];
            }
        }
    }
}
