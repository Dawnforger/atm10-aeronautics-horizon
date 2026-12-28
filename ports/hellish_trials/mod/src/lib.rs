//! Horizon port of Hellish Trials (`hellish_trials`).
//!
//! Asset policy: `ARR_USE_JAR`. No upstream assets or data bytes are bundled into the `.hmod`;
//! `horizon-mod.toml` declares a `[[jar]]` layer with `take = ["data/hellish_trials"]`.
//! Pure rules live in `rules.rs` (zero Horizon types); 1.21.1 -> 26.4.1 loot normalization lives
//! in `loot_compat.rs`; Horizon host glue lives here and in `game.rs`.

pub mod rules;
pub mod game;
pub mod loot_compat;

use mod_api::*;
use std::sync::Arc;

/// Native Horizon hook implementation for Hellish Trials.
#[derive(Default)]
pub struct HellishTrials {
    state: Arc<game::RuntimeState>,
}

impl HellishTrials {
    /// Read-only access to the runtime telemetry snapshot.
    pub fn snapshot(&self) -> game::StatusSnapshot {
        self.state.snapshot()
    }
}

#[mod_api::horizon_mod]
impl Hooks for HellishTrials {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in game::COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let Some(line) = game::handle_command(&self.state, event.command) else {
            return Flow::Continue;
        };
        let _ = host.commands().feedback(Text::literal(line));
        Flow::Cancel
    }

    fn loot_table_load(&self, _ctx: &dyn DataLoadContext, event: &mut LootTableLoadEvent<'_>) {
        if !rules::is_hellish_trials_loot_table(event.id) {
            return;
        }
        let stats = loot_compat::upgrade_loot_table(event.table);
        self.state.on_loot_table_load(stats.changed());
    }

    fn container_loot_filled(&self, _host: &dyn LevelHost, event: &mut ContainerLootFilledEvent<'_>) {
        if rules::is_hellish_trials_loot_table(&event.context.table) {
            self.state.on_container_fill();
        }
    }

    fn level_load(&self, _host: &mut dyn ServerHost, event: &mut LevelLoadEvent<'_>) {
        self.state.on_level_load(event.dimension);
    }

    fn level_unload(&self, _host: &mut dyn ServerHost, event: &mut LevelUnloadEvent<'_>) {
        self.state.on_level_unload(event.dimension);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::serde_json::json;

    #[test]
    fn command_info_and_subcommands_produce_expected_output() {
        let state = game::RuntimeState::default();
        state.on_level_load("minecraft:overworld");
        state.on_level_load("minecraft:the_nether");
        state.on_loot_table_load(true);
        state.on_container_fill();

        let dim = DimensionKey::OVERWORLD;
        let inv = |lits: &[&str]| {
            CommandInvocation::new(
                lits.iter().map(|s| (*s).to_owned()).collect(),
                Vec::new(),
                dim,
                [0.0, 64.0, 0.0],
            )
        };

        let info = game::handle_command(&state, &inv(&["hellish_trials", "info"])).unwrap();
        assert!(info.contains("hellish_trials:nether_trial"));
        assert!(info.contains("spacing=45"));
        assert!(info.contains("separation=25"));
        assert!(info.contains("salt=666888666"));
        assert!(info.contains("templates=47"));

        let status = game::handle_command(&state, &inv(&["hellish_trials", "status"])).unwrap();
        assert!(status.contains("nether_loaded=true"));
        assert!(status.contains("dims=2"));
        assert!(status.contains("loot_seen=1"));
        assert!(status.contains("loot_upgraded=1"));
        assert!(status.contains("fills=1"));

        let pools = game::handle_command(&state, &inv(&["hellish_trials", "pools"])).unwrap();
        assert!(pools.contains("[6]"));
        assert!(pools.contains("nether_trial_chambers(29e/80w)"));

        let spawners = game::handle_command(&state, &inv(&["hellish_trials", "spawners"])).unwrap();
        assert!(spawners.contains("[8]"));
        assert!(spawners.contains("wither_skeleton"));
        assert!(spawners.contains("breeze"));

        let vaults = game::handle_command(&state, &inv(&["hellish_trials", "vaults"])).unwrap();
        assert!(vaults.contains("Nether Trial Key"));
        assert!(vaults.contains("Nether Trial Ominous Key"));

        let loot = game::handle_command(&state, &inv(&["hellish_trials", "loot"])).unwrap();
        assert!(loot.contains("[9]"));
        assert!(loot.contains("nether_trial_vault_ominous"));

        let compat = game::handle_command(&state, &inv(&["hellish_trials", "compat"])).unwrap();
        assert!(compat.contains("dv=3955->26.4.1"));
        assert!(compat.contains("bridged=2/5"));

        // Non-owned command returns None.
        assert!(game::handle_command(&state, &inv(&["other_mod", "info"])).is_none());
    }

    #[test]
    fn command_region_handles_negative_chunks() {
        let state = game::RuntimeState::default();
        let dim = DimensionKey::NETHER;
        let cmd = CommandInvocation::new(
            vec!["hellish_trials".to_owned(), "region".to_owned()],
            vec![
                CommandArgument::new("chunk_x".to_owned(), CommandArgumentValue::Integer(-1)),
                CommandArgument::new("chunk_z".to_owned(), CommandArgumentValue::Integer(45)),
            ],
            dim,
            [0.0, 10.0, 0.0],
        );
        let reply = game::handle_command(&state, &cmd).unwrap();
        assert!(reply.contains("region=(-1,1)"));
        assert!(reply.contains("spacing=45 sep=25 salt=666888666"));
    }

    #[test]
    fn loot_compat_upgrades_1_21_1_spawner_key_table() {
        let mut table = json!({
            "type": "minecraft:chest",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [
                        {
                            "type": "item",
                            "weight": 1,
                            "name": "minecraft:trial_key",
                            "conditions": [
                                { "condition": "minecraft:random_chance", "chance": 0.5 }
                            ],
                            "functions": [
                                {
                                    "function": "minecraft:set_components",
                                    "components": { "minecraft:fire_resistant": {} }
                                },
                                {
                                    "function": "set_name",
                                    "name": [{ "color": "red", "bold": true, "italic": false, "text": "Nether Trial Key" }]
                                }
                            ]
                        },
                        {
                            "type": "minecraft:item",
                            "name": "minecraft:arrow",
                            "conditions": [],
                            "functions": []
                        }
                    ]
                }
            ]
        });

        let stats = loot_compat::upgrade_loot_table(&mut table);
        assert!(stats.changed());
        assert_eq!(stats.entry_types_qualified, 1);
        assert_eq!(stats.functions_converted, 2);
        assert_eq!(stats.components_upgraded, 1);
        assert_eq!(stats.empty_arrays_removed, 2);

        let entry0 = &table["pools"][0]["entries"][0];
        assert_eq!(entry0["type"], "minecraft:item");
        assert!(entry0.get("conditions").is_none());
        assert!(entry0.get("functions").is_none());
        assert_eq!(entry0["condition"]["type"], "minecraft:random_chance");
        assert_eq!(entry0["modifier"][0]["type"], "minecraft:set_components");
        assert_eq!(
            entry0["modifier"][0]["components"]["minecraft:damage_resistant"]["types"],
            "#minecraft:is_fire"
        );
        assert!(entry0["modifier"][0]["components"].get("minecraft:fire_resistant").is_none());
        assert_eq!(entry0["modifier"][1]["type"], "minecraft:set_name");

        let entry1 = &table["pools"][0]["entries"][1];
        assert!(entry1.get("conditions").is_none());
        assert!(entry1.get("functions").is_none());
    }

    #[test]
    fn loot_compat_wraps_multiple_conditions_and_renames_block_state_property() {
        let mut table = json!({
            "pools": [{
                "rolls": 1,
                "conditions": [
                    { "condition": "minecraft:random_chance", "chance": 0.25 },
                    { "condition": "minecraft:block_state_property", "block": "minecraft:oak_door", "properties": { "half": "lower" } }
                ],
                "entries": [{ "type": "empty" }]
            }]
        });
        let stats = loot_compat::upgrade_loot_table(&mut table);
        assert!(stats.changed());
        let cond = &table["pools"][0]["condition"];
        assert_eq!(cond["type"], "minecraft:all_of");
        assert_eq!(cond["terms"][0]["type"], "minecraft:random_chance");
        assert_eq!(cond["terms"][1]["type"], "minecraft:match_block");
        assert_eq!(cond["terms"][1]["blocks"], "minecraft:oak_door");
        assert_eq!(cond["terms"][1]["state"]["half"], "lower");
        assert_eq!(table["pools"][0]["entries"][0]["type"], "minecraft:empty");
    }

    #[test]
    fn runtime_state_tracks_level_load_and_unload() {
        let state = game::RuntimeState::default();
        assert!(!state.snapshot().nether_loaded);
        state.on_level_load("minecraft:the_nether");
        assert!(state.snapshot().nether_loaded);
        state.on_level_unload("minecraft:the_nether");
        assert!(!state.snapshot().nether_loaded);
    }
}
