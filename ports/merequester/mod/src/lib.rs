//! Horizon port of ME Requester (`merequester`).
//!
//! Pure domain rules live in [`rules`] (zero Horizon types, unit-tested in `tests/logic/`).
//! Horizon host glue lives in [`game`] and this crate root.

pub mod rules;
mod game;

use game::State;
use mod_api::*;
use rules::{
    EXPORTED_REQUESTS_COMPONENT, REQUESTER_BLOCK, REQUESTER_TERMINAL_ITEM,
    WIRELESS_REQUESTER_TERMINAL_ITEM,
};
use std::sync::Arc;

/// All command usages registered by ME Requester.
pub const COMMANDS: &[&str] = &[
    "merequester help",
    "merequester list [query:word]",
    "merequester status <pos:block_pos>",
    "merequester set <pos:block_pos> <slot:integer> <item:id> <amount:integer> <batch:integer>",
    "merequester toggle <pos:block_pos> <slot:integer> <enabled:boolean>",
    "merequester clear <pos:block_pos> <slot:integer>",
    "merequester rename <pos:block_pos> <name:text>",
    "merequester stock <item:id> <amount:integer>",
    "merequester pattern <item:id> <enabled:boolean>",
    "merequester tick",
];

/// Horizon mod entrypoint for ME Requester.
#[derive(Default)]
pub struct Merequester {
    state: Arc<State>,
}

impl Merequester {
    /// Creates a new instance backed by the provided shared state (useful in tests).
    pub fn with_state(state: Arc<State>) -> Self {
        Self { state }
    }

    /// Returns a handle to the shared runtime state.
    pub fn state(&self) -> Arc<State> {
        self.state.clone()
    }
}

#[mod_api::horizon_mod]
impl Hooks for Merequester {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn component_types(
        &self,
        _context: &RegistrationContext,
        event: &mut ComponentTypesEvent<'_>,
    ) {
        event.types.push(EXPORTED_REQUESTS_COMPONENT.to_string());
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        game::load_world(&self.state, host);
    }

    fn world_saved(&self, host: &mut dyn ServerHost, _event: &mut WorldSavedEvent) {
        game::save_world(&self.state, host);
    }

    fn world_lifecycle(&self, host: &mut dyn ServerHost, event: &mut WorldLifecycleEvent<'_>) {
        if matches!(event.phase, WorldPhase::WorldCloseFinal) {
            game::save_world(&self.state, host);
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            let _ = game::step_all(&self.state, host, false);
        }
    }

    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        let block = event.state.block().id(host);
        if block != REQUESTER_BLOCK {
            return Flow::Continue;
        }
        let dim = host.dimension().to_string();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let mut req = rules::Requester::new(&dim, pos, &self.state.config);
        let (facing, spin) = game::orientation_at(host, &dim, pos);
        req.set_orientation(facing, spin);
        game::lock(&self.state.registry).insert(req);
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let block = event.state.block().id(host);
        if block == REQUESTER_BLOCK {
            let dim = host.dimension();
            game::lock(&self.state.registry).remove(dim, event.pos);
            game::lock(&self.state.pending_jobs)
                .retain(|_, job| !(job.dimension == dim && job.pos == event.pos));
        }
        Flow::Continue
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let click = event.click;
        let dim = click.dimension.key().id();
        let is_req = match &host {
            HostSide::Server(h) => game::is_requester_block(&**h, dim, click.pos),
            HostSide::Client(h) => game::is_requester_block(&**h, dim, click.pos),
        };
        if !is_req {
            return Flow::Continue;
        }
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let sneaking = host
            .player(click.player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            == Some(true);
        if sneaking && click.stack.is_some() {
            return Flow::Continue;
        }
        *event.use_item = TriState::False;
        if click.hand == Hand::Main {
            let _ = game::ensure_requester(&self.state, &*host, dim, click.pos);
            let msg = game::lock(&self.state.registry)
                .get(dim, click.pos)
                .map(game::format_requester_detail)
                .unwrap_or_else(|| "ME Requester: not registered.".to_string());
            game::tell(host, click.player, msg);
        }
        *event.cancellation_result = InteractionResult::SuccessServer;
        Flow::Cancel
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let id = game::item_id(&*host, event.click.stack);
        if id != REQUESTER_TERMINAL_ITEM && id != WIRELESS_REQUESTER_TERMINAL_ITEM {
            return Flow::Continue;
        }
        if event.click.hand == Hand::Main {
            let listing = game::format_terminal_listing(&self.state, "");
            game::tell(host, event.click.player, listing);
        }
        *event.cancellation_result = InteractionResult::SuccessServer;
        Flow::Cancel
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
        match run_command(&self.state, host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

/// Dispatches `/merequester ...` commands. Returns `None` for unrelated commands.
pub fn run_command(
    state: &State,
    host: &mut dyn ServerHost,
    command: &CommandInvocation,
) -> Option<String> {
    let dim = command
        .dimension
        .id(host)
        .unwrap_or_else(|| host.dimension().to_string());
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    run_command_parts(state, host, &dim, &words, |name| command.argument(name))
}

/// Core command dispatcher testable without constructing `#[non_exhaustive]` `CommandInvocation`.
pub fn run_command_parts<'a>(
    state: &State,
    host: &mut dyn ServerHost,
    dim: &str,
    words: &[&str],
    arg: impl Fn(&str) -> Option<&'a CommandArgumentValue>,
) -> Option<String> {
    if words.first() != Some(&"merequester") {
        return None;
    }
    let dim = dim.to_string();

    let reply = match words {
        ["merequester", "help"] => [
            "ME Requester commands:",
            "  /merequester list [query]",
            "  /merequester status <x y z>",
            "  /merequester set <x y z> <slot> <item:id> <amount> <batch>",
            "  /merequester toggle <x y z> <slot> <true|false>",
            "  /merequester clear <x y z> <slot>",
            "  /merequester rename <x y z> <name>",
            "  /merequester stock <item:id> <amount>",
            "  /merequester pattern <item:id> <true|false>",
            "  /merequester tick",
        ]
        .join("\n"),

        ["merequester", "list"] => {
            let query = match arg("query") {
                Some(CommandArgumentValue::String(s)) => s.as_str(),
                _ => "",
            };
            game::format_terminal_listing(state, query)
        }

        ["merequester", "status"] => {
            let Some(CommandArgumentValue::BlockPos(pos)) = arg("pos") else {
                return Some("Usage: /merequester status <x y z>".to_string());
            };
            let pos = *pos;
            if !game::ensure_requester(state, &*host, &dim, pos) {
                return Some(format!(
                    "No ME Requester registered or placed at ({}, {}, {}) in {}.",
                    pos[0], pos[1], pos[2], dim
                ));
            }
            game::lock(&state.registry)
                .get(&dim, pos)
                .map(game::format_requester_detail)
                .unwrap_or_else(|| "ME Requester not found.".to_string())
        }

        ["merequester", "set"] => {
            let (
                Some(CommandArgumentValue::BlockPos(pos)),
                Some(CommandArgumentValue::Integer(slot)),
                Some(CommandArgumentValue::String(item)),
                Some(CommandArgumentValue::Integer(amount)),
                Some(CommandArgumentValue::Integer(batch)),
            ) = (
                arg("pos"),
                arg("slot"),
                arg("item"),
                arg("amount"),
                arg("batch"),
            )
            else {
                return Some(
                    "Usage: /merequester set <x y z> <slot> <item:id> <amount> <batch>"
                        .to_string(),
                );
            };
            let pos = *pos;
            let Ok(slot_idx) = usize::try_from(*slot) else {
                return Some(format!("Invalid slot index: {slot}"));
            };
            if !game::ensure_requester(state, &*host, &dim, pos) {
                return Some(format!(
                    "No ME Requester at ({}, {}, {}) in {}.",
                    pos[0], pos[1], pos[2], dim
                ));
            }
            let res = game::lock(&state.registry)
                .get_mut(&dim, pos)
                .map(|r| {
                    r.configure_slot(
                        slot_idx,
                        true,
                        Some(item.clone()),
                        i64::from(*amount),
                        i64::from(*batch),
                    )
                });
            match res {
                Some(Ok(())) => format!(
                    "Configured slot {} @ ({}, {}, {}) -> {} (target={}, batch={}).",
                    slot_idx, pos[0], pos[1], pos[2], item, amount, batch
                ),
                Some(Err(err)) => format!("Failed to configure slot {slot_idx}: {err:?}"),
                None => "ME Requester not found.".to_string(),
            }
        }

        ["merequester", "toggle"] => {
            let (
                Some(CommandArgumentValue::BlockPos(pos)),
                Some(CommandArgumentValue::Integer(slot)),
                Some(CommandArgumentValue::Boolean(enabled)),
            ) = (arg("pos"), arg("slot"), arg("enabled"))
            else {
                return Some("Usage: /merequester toggle <x y z> <slot> <enabled>".to_string());
            };
            let pos = *pos;
            let Ok(slot_idx) = usize::try_from(*slot) else {
                return Some(format!("Invalid slot index: {slot}"));
            };
            if !game::ensure_requester(state, &*host, &dim, pos) {
                return Some(format!(
                    "No ME Requester at ({}, {}, {}) in {}.",
                    pos[0], pos[1], pos[2], dim
                ));
            }
            match game::lock(&state.registry)
                .get_mut(&dim, pos)
                .map(|r| r.toggle_slot(slot_idx, *enabled))
            {
                Some(Ok(())) => format!(
                    "Slot {} @ ({}, {}, {}) set to {}.",
                    slot_idx,
                    pos[0],
                    pos[1],
                    pos[2],
                    if *enabled { "enabled" } else { "disabled" }
                ),
                Some(Err(err)) => format!("Failed to toggle slot {slot_idx}: {err:?}"),
                None => "ME Requester not found.".to_string(),
            }
        }

        ["merequester", "clear"] => {
            let (
                Some(CommandArgumentValue::BlockPos(pos)),
                Some(CommandArgumentValue::Integer(slot)),
            ) = (arg("pos"), arg("slot"))
            else {
                return Some("Usage: /merequester clear <x y z> <slot>".to_string());
            };
            let pos = *pos;
            let Ok(slot_idx) = usize::try_from(*slot) else {
                return Some(format!("Invalid slot index: {slot}"));
            };
            if !game::ensure_requester(state, &*host, &dim, pos) {
                return Some(format!(
                    "No ME Requester at ({}, {}, {}) in {}.",
                    pos[0], pos[1], pos[2], dim
                ));
            }
            match game::lock(&state.registry)
                .get_mut(&dim, pos)
                .map(|r| r.clear_slot(slot_idx))
            {
                Some(Ok(())) => format!(
                    "Cleared slot {} @ ({}, {}, {}).",
                    slot_idx, pos[0], pos[1], pos[2]
                ),
                Some(Err(err)) => format!("Failed to clear slot {slot_idx}: {err:?}"),
                None => "ME Requester not found.".to_string(),
            }
        }

        ["merequester", "rename"] => {
            let (
                Some(CommandArgumentValue::BlockPos(pos)),
                Some(CommandArgumentValue::String(name)),
            ) = (arg("pos"), arg("name"))
            else {
                return Some("Usage: /merequester rename <x y z> <name>".to_string());
            };
            let pos = *pos;
            if !game::ensure_requester(state, &*host, &dim, pos) {
                return Some(format!(
                    "No ME Requester at ({}, {}, {}) in {}.",
                    pos[0], pos[1], pos[2], dim
                ));
            }
            let trimmed = name.trim();
            if let Some(r) = game::lock(&state.registry).get_mut(&dim, pos) {
                r.custom_name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            format!(
                "Renamed ME Requester @ ({}, {}, {}) to '{}'.",
                pos[0],
                pos[1],
                pos[2],
                if trimmed.is_empty() {
                    "ME Requester"
                } else {
                    trimmed
                }
            )
        }

        ["merequester", "stock"] => {
            let (
                Some(CommandArgumentValue::String(item)),
                Some(CommandArgumentValue::Integer(amount)),
            ) = (arg("item"), arg("amount"))
            else {
                return Some("Usage: /merequester stock <item:id> <amount>".to_string());
            };
            if !rules::is_valid_id(item) {
                return Some(format!("Invalid item id: {item}"));
            }
            let val = i64::from((*amount).max(0));
            game::lock(&state.network).stock.insert(item.clone(), val);
            format!("Standalone ME stock: {item} = {val}.")
        }

        ["merequester", "pattern"] => {
            let (
                Some(CommandArgumentValue::String(item)),
                Some(CommandArgumentValue::Boolean(enabled)),
            ) = (arg("item"), arg("enabled"))
            else {
                return Some("Usage: /merequester pattern <item:id> <true|false>".to_string());
            };
            if !rules::is_valid_id(item) {
                return Some(format!("Invalid item id: {item}"));
            }
            game::lock(&state.network)
                .patterns
                .insert(item.clone(), *enabled);
            format!(
                "Standalone pattern for {item}: {}.",
                if *enabled { "enabled" } else { "disabled" }
            )
        }

        ["merequester", "tick"] => {
            let changed = game::step_all(state, host, true);
            let total = game::lock(&state.registry).len();
            format!("ME Requester tick complete: {total} requester(s), {changed} transitioned.")
        }

        _ => return None,
    };
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::NetworkAdapter;
    use mod_api::testing::{self, FakeHost};

    fn invoke(
        state: &State,
        host: &mut dyn ServerHost,
        literals: &[&str],
        args: &[(&str, CommandArgumentValue)],
    ) -> Option<String> {
        run_command_parts(state, host, "minecraft:overworld", literals, |name| {
            args.iter().find(|(n, _)| *n == name).map(|(_, v)| v)
        })
    }

    #[test]
    fn registers_cleanly_and_declares_component() {
        let entries = vec![ModEntry::new("merequester", Box::new(Merequester::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert!(COMMANDS.iter().any(|c| c.contains("<item:id>")));
            assert!(COMMANDS.iter().all(|c| !c.contains("<name>") && !c.contains(":int>")));
        });
    }

    #[test]
    fn command_workflow_configures_ticks_and_lists_requester() {
        let state = Arc::new(State::default());
        let mod_inst = Merequester::with_state(state.clone());
        let entries = vec![ModEntry::new("merequester", Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let pos = [10, 64, -5];
            let dim = "minecraft:overworld";
            game::lock(&state.registry).insert(rules::Requester::new(dim, pos, &state.config));

            let out = invoke(
                &state,
                &mut host,
                &["merequester", "set"],
                &[
                    ("pos", CommandArgumentValue::BlockPos(pos)),
                    ("slot", CommandArgumentValue::Integer(0)),
                    ("item", CommandArgumentValue::String("minecraft:glass".into())),
                    ("amount", CommandArgumentValue::Integer(64)),
                    ("batch", CommandArgumentValue::Integer(16)),
                ],
            )
            .unwrap();
            assert!(out.contains("minecraft:glass"));
            assert!(out.contains("target=64"));

            let out = invoke(
                &state,
                &mut host,
                &["merequester", "pattern"],
                &[
                    ("item", CommandArgumentValue::String("minecraft:glass".into())),
                    ("enabled", CommandArgumentValue::Boolean(true)),
                ],
            )
            .unwrap();
            assert!(out.contains("enabled"));

            // Step through Request -> Plan -> Link -> Export -> stock inserted!
            for _ in 0..5 {
                let _ = invoke(&state, &mut host, &["merequester", "tick"], &[]).unwrap();
            }
            assert_eq!(game::lock(&state.network).stored_amount("minecraft:glass"), 16);

            let out = invoke(
                &state,
                &mut host,
                &["merequester", "rename"],
                &[
                    ("pos", CommandArgumentValue::BlockPos(pos)),
                    ("name", CommandArgumentValue::String("Smelting Stock".into())),
                ],
            )
            .unwrap();
            assert!(out.contains("Smelting Stock"));

            let out = invoke(
                &state,
                &mut host,
                &["merequester", "list"],
                &[("query", CommandArgumentValue::String("smelt".into()))],
            )
            .unwrap();
            assert!(out.contains("Smelting Stock"));
            assert!(out.contains("1/5 configured"));
        });
    }

    #[test]
    fn command_ignores_foreign_root_and_rejects_bad_slot() {
        let state = Arc::new(State::default());
        let mut host = FakeHost::new();
        assert!(invoke(&state, &mut host, &["other", "status"], &[]).is_none());

        let pos = [0, 64, 0];
        let dim = "minecraft:overworld";
        game::lock(&state.registry).insert(rules::Requester::new(dim, pos, &state.config));
        let out = invoke(
            &state,
            &mut host,
            &["merequester", "clear"],
            &[
                ("pos", CommandArgumentValue::BlockPos(pos)),
                ("slot", CommandArgumentValue::Integer(99)),
            ],
        )
        .unwrap();
        assert!(out.contains("InvalidSlot"));
    }

    #[test]
    fn network_encode_decode_round_trip() {
        let mut net = rules::StandaloneNetwork::new();
        net.stock.insert("minecraft:iron_ingot".into(), 128);
        net.patterns.insert("minecraft:iron_ingot".into(), true);
        net.patterns.insert("minecraft:diamond_block".into(), false);
        let decoded = game::decode_network(&game::encode_network(&net));
        assert_eq!(decoded.stock, net.stock);
        assert_eq!(decoded.patterns, net.patterns);
    }

    #[test]
    fn persistence_round_trip_in_temp_dir() {
        let dir = std::env::temp_dir().join(format!(
            "merequester_persist_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let state = State::default();
        let mut r = rules::Requester::new("minecraft:overworld", [1, 64, 2], &state.config);
        r.custom_name = Some("Base".into());
        r.configure_slot(0, true, Some("minecraft:stone".into()), 64, 8)
            .unwrap();
        game::lock(&state.registry).insert(r);
        game::lock(&state.network)
            .stock
            .insert("minecraft:stone".into(), 32);

        let reg_txt = game::lock(&state.registry).encode();
        let net_txt = game::encode_network(&game::lock(&state.network));
        std::fs::write(dir.join("requesters.tsv"), reg_txt).unwrap();
        std::fs::write(dir.join("network.tsv"), net_txt).unwrap();

        let reloaded_reg = rules::RequesterRegistry::decode(
            &std::fs::read_to_string(dir.join("requesters.tsv")).unwrap(),
            &state.config,
        );
        let reloaded_net =
            game::decode_network(&std::fs::read_to_string(dir.join("network.tsv")).unwrap());
        let got = reloaded_reg.get("minecraft:overworld", [1, 64, 2]).unwrap();
        assert_eq!(got.terminal_name(), "Base");
        assert_eq!(got.request(0).unwrap().key(), Some("minecraft:stone"));
        assert_eq!(reloaded_net.stock.get("minecraft:stone"), Some(&32));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
