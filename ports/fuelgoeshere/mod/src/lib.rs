//! Horizon port of Fuel Goes Here (`fuelgoeshere`).
//!
//! Clean-room Rust rewrite matching ATM10 Aeronautics behavior:
//! cooking fuels listed in `#fuelgoeshere:forced_fuels` (default: `minecraft:coal`,
//! `minecraft:charcoal`) are shift-clicked into furnace fuel slots (slot 1) first,
//! even when the item also has a smelting recipe.
//!
//! Pure domain rules live in [`rules`] (zero Horizon types); Horizon host glue
//! lives in `game.rs`.

pub mod rules;
mod game;

use mod_api::*;

/// Fuel Goes Here mod entry point.
#[derive(Default)]
pub struct Fuelgoeshere;

#[mod_api::horizon_mod]
impl Hooks for Fuelgoeshere {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        event.commands.push(Command::new(rules::COMMAND_NAME));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        game::handle_command(host, event.command)
    }

    fn container_mouse_input_pre(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ContainerMouseInputPreEvent,
    ) -> Flow {
        game::handle_client_mouse_input_pre(host, event)
    }

    fn container_click(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ContainerClickEvent<'_>,
    ) -> Flow {
        game::handle_server_container_click(host, event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::ItemsHost;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "fuelgoeshere",
            Box::new(Fuelgoeshere::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mod_impl = Fuelgoeshere::default();
            let mut ev = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            mod_impl.register_commands(&mut host, &mut ev);
            assert_eq!(cmds.len(), 1);
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn command_reports_active_status_and_fallback_fuels() {
        let entries = vec![ModEntry::new(
            "fuelgoeshere",
            Box::new(Fuelgoeshere::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let flow =
                game::handle_command_literals(&mut host, &[rules::COMMAND_NAME.to_owned()]);
            assert_eq!(flow, Flow::Cancel);
            let feedback = host
                .commands
                .feedback
                .iter()
                .map(|t| format!("{t:?}"))
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                feedback.contains("Fuel Goes Here active"),
                "unexpected feedback: {feedback}"
            );
            assert!(
                feedback.contains("minecraft:coal") && feedback.contains("minecraft:charcoal"),
                "expected default forced fuels in feedback: {feedback}"
            );
        });
    }

    #[test]
    fn ignores_unrelated_commands() {
        let entries = vec![ModEntry::new(
            "fuelgoeshere",
            Box::new(Fuelgoeshere::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            assert_eq!(
                game::handle_command_literals(&mut host, &["other_mod".to_owned()]),
                Flow::Continue
            );
            assert!(host.commands.feedback.is_empty());
        });
    }

    #[test]
    fn server_container_click_ignores_inventory_and_non_quick_move() {
        let entries = vec![ModEntry::new(
            "fuelgoeshere",
            Box::new(Fuelgoeshere::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            // Player inventory window 0
            let mut ev_inv = ContainerClickEvent {
                player: 1,
                window: 0,
                slot: 10,
                button: 0,
                mode: rules::QUICK_MOVE_MODE,
                carried: None,
                clicked: None,
                cancelled: false,
            };
            assert_eq!(
                game::handle_server_container_click(&mut host, &mut ev_inv),
                Flow::Continue
            );

            // Normal pickup click in furnace window
            let mut ev_pickup = ContainerClickEvent {
                player: 1,
                window: 1,
                slot: 10,
                button: 0,
                mode: 0,
                carried: None,
                clicked: None,
                cancelled: false,
            };
            assert_eq!(
                game::handle_server_container_click(&mut host, &mut ev_pickup),
                Flow::Continue
            );

            // Quick move from furnace fuel slot itself (slot 1 < 3)
            let mut ev_furnace_slot = ContainerClickEvent {
                player: 1,
                window: 1,
                slot: 1,
                button: 0,
                mode: rules::QUICK_MOVE_MODE,
                carried: None,
                clicked: None,
                cancelled: false,
            };
            assert_eq!(
                game::handle_server_container_click(&mut host, &mut ev_furnace_slot),
                Flow::Continue
            );
        });
    }

    #[test]
    fn forced_fuel_helper_uses_fallback_when_tags_unavailable() {
        let entries = vec![ModEntry::new(
            "fuelgoeshere",
            Box::new(Fuelgoeshere::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let coal = Identifier::parse("minecraft:coal").unwrap();
            let iron = Identifier::parse("minecraft:iron_ore").unwrap();
            host.registries
                .resolve_items([coal.clone(), iron.clone()])
                .unwrap();
            let coal_key = host.item_key(&coal).unwrap();
            let iron_key = host.item_key(&iron).unwrap();
            assert!(game::is_forced_fuel(&host, coal_key, "minecraft:coal"));
            assert!(!game::is_forced_fuel(&host, iron_key, "minecraft:iron_ore"));
            let (bound, members) = game::forced_fuel_members(&host);
            assert!(!bound);
            assert_eq!(members, vec!["minecraft:coal", "minecraft:charcoal"]);
        });
    }
}
