//! Horizon port of Mystical Automation (`mysticalautomation`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Machine block entity, container, energy, menu, and screen glue live in `machines.rs`.

pub mod rules;
mod game;
mod machines;

use machines::{FARMER_RECIPE_TYPE, MachineMenuPart, MachinePart, Machines};
use mod_api::*;
use rules::MachineKind;
use std::sync::Arc;

const COMMANDS: [&str; 3] = [
    "mysticalautomation status",
    "mysticalautomation recipes",
    "mysticalautomation machines",
];

#[derive(Default)]
pub struct Mysticalautomation {
    machines: Arc<Machines>,
}

impl Mysticalautomation {
    fn handle_command(
        &self,
        host: &dyn ServerHost,
        cmd: &str,
    ) -> Option<String> {
        let trimmed = cmd.trim().trim_start_matches('/');
        let args = trimmed.strip_prefix("mysticalautomation")?.trim();
        match args {
            "" | "status" => {
                let (total, vanilla) = self.machines.farmer_recipe_summary(host);
                Some(format!(
                    "Mystical Automation: {} machines registered, {} farmer recipes loaded ({} vanilla-ready)",
                    MachineKind::ALL.len(),
                    total,
                    vanilla
                ))
            }
            "recipes" => {
                let (total, vanilla) = self.machines.farmer_recipe_summary(host);
                let mut seeds: Vec<String> = self
                    .machines
                    .farmer_recipes(host)
                    .iter()
                    .filter_map(|r| r.seeds.first().cloned())
                    .filter(|s| s.starts_with("minecraft:"))
                    .collect();
                seeds.sort();
                seeds.dedup();
                Some(format!(
                    "Farmer recipes: {total} total ({vanilla} vanilla): {}",
                    if seeds.is_empty() {
                        "none".to_string()
                    } else {
                        seeds.join(", ")
                    }
                ))
            }
            "machines" => {
                let list: Vec<String> = MachineKind::ALL
                    .iter()
                    .map(|k| format!("{} ({}t, {} FE/t)", k.path(), k.base_operation_time(), k.base_fuel_usage()))
                    .collect();
                Some(format!("Machines: {}", list.join(", ")))
            }
            _ => Some("Usage: /mysticalautomation <status|recipes|machines>".to_string()),
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mysticalautomation {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        r.register_recipe_type(FARMER_RECIPE_TYPE);
        r.register_raw_recipe_serializer(FARMER_RECIPE_TYPE, FARMER_RECIPE_TYPE);

        for kind in MachineKind::ALL {
            let block_id = kind.id();
            let be_key = r.block_entity_type(kind.path()).blocks(&[block_id]).build();
            let _ = r.block_entity_part(
                &be_key,
                MachinePart {
                    kind,
                    state: self.machines.clone(),
                },
            );

            let block_key = r.block_key(block_id);
            r.block_container(&block_key, machines::container(kind));
            r.block_energy(&block_key, machines::energy_buffer());
            r.menu_part(block_id, MachineMenuPart { kind });
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let cmd_line = event.command.literals.join(" ");
        let Some(msg) = self.handle_command(host, &cmd_line) else {
            return Flow::Continue;
        };
        let _ = host.commands().feedback(Text::literal(msg));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_seven_machines_on_fake_host() {
        let entries = vec![ModEntry::new(
            "mysticalautomation",
            Box::new(Mysticalautomation::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            let mod_ref = Mysticalautomation::default();
            // Verify command tree registration.
            let mut cmds = Vec::new();
            let mut ev = RegisterCommandsEvent { commands: &mut cmds };
            mod_ref.register_commands(&mut host, &mut ev);
            assert_eq!(cmds.len(), COMMANDS.len());

            let machines_msg = mod_ref.handle_command(&host, "mysticalautomation machines");
            for kind in MachineKind::ALL {
                assert!(
                    machines_msg.as_deref().is_some_and(|s| s.contains(kind.path())),
                    "missing machine {} in {machines_msg:?}",
                    kind.path()
                );
            }
            let usage_msg = mod_ref.handle_command(&host, "mysticalautomation unknown");
            assert!(
                usage_msg.as_deref().is_some_and(|s| s.contains("Usage:")),
                "unexpected usage output: {usage_msg:?}"
            );
            assert_eq!(mod_ref.handle_command(&host, "say hi"), None);
        });
    }

    #[test]
    fn containers_and_energy_buffers_match_machine_specs() {
        for kind in MachineKind::ALL {
            let c = machines::container(kind);
            assert_eq!(c.slots, kind.slot_count());
            assert_eq!(c.outputs, kind.output_slots());
            assert_eq!(c.menu.as_deref(), Some(kind.id()));
            // Down face exposes outputs; upgrade slot is never exposed to hoppers.
            assert_eq!(c.faces[0], kind.output_slots());
            for face in &c.faces {
                assert!(!face.contains(&kind.upgrade_slot()));
            }
            let screen = machines::machine_screen(kind);
            assert_eq!(screen.slots.len(), kind.slot_count());
            assert!(screen.slots.iter().all(Option::is_some));
        }

        let buf = machines::energy_buffer();
        assert_eq!(buf.capacity, rules::BASE_FUEL_CAPACITY);
        assert_eq!(buf.max_insert, rules::MAX_ENERGY_RECEIVE);
        assert_eq!(buf.max_extract, 0);
        assert!(buf.insert_faces.iter().all(|&b| b));
    }

    #[test]
    fn farmer_recipe_parser_handles_single_and_array_soil() {
        let host = FakeHost::new();
        let wheat = serde_json::json!({
            "type": "mysticalautomation:farmer",
            "seeds": {"item": "minecraft:wheat_seeds"},
            "soil": {"item": "minecraft:farmland"},
            "stages": 7,
            "results": [
                {"item": {"id": "minecraft:wheat", "count": 1}, "chance": 1.0}
            ]
        });
        let parsed = machines::parse_farmer_recipe(&host, &wheat).expect("wheat parses");
        assert_eq!(parsed.stages, 7);
        assert!(parsed.matches("minecraft:wheat_seeds", "minecraft:farmland", None));

        let cane = serde_json::json!({
            "type": "mysticalautomation:farmer",
            "seeds": {"item": "minecraft:sugar_cane"},
            "soil": [{"item": "minecraft:dirt"}, {"item": "minecraft:sand"}],
            "stages": 7,
            "results": [
                {"item": {"id": "minecraft:sugar_cane", "count": 1}, "chance": 1.0}
            ]
        });
        let parsed_cane = machines::parse_farmer_recipe(&host, &cane).expect("cane parses");
        assert!(parsed_cane.matches("minecraft:sugar_cane", "minecraft:dirt", None));
        assert!(parsed_cane.matches("minecraft:sugar_cane", "minecraft:sand", None));
        assert!(!parsed_cane.matches("minecraft:sugar_cane", "minecraft:gravel", None));
    }
}
