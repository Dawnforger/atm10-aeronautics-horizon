//! Horizon port of Mystical Customization (`mysticalcustomization`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here and in `game.rs`.
//! Clean-room Rust rewrite matching `MysticalCustomization-1.21.1-6.0.2` (MIT).

pub mod rules;
mod game;

use mod_api::*;
use rules::{ConfigBundle, CustomizationEngine, RegistryProbe};
use std::sync::{Arc, Mutex};

/// OP-level-4 commands registered by Mystical Customization.
///
/// `tiers` and `types` match upstream `ModCommands` verbatim.
/// `crops`, `mobsoultypes`, `errors`, `status`, and `reload` are Horizon inspection/reload extensions.
const COMMANDS: &[&str] = &[
    "mysticalcustomization tiers",
    "mysticalcustomization types",
    "mysticalcustomization crops",
    "mysticalcustomization mobsoultypes",
    "mysticalcustomization errors",
    "mysticalcustomization status",
    "mysticalcustomization reload",
];

/// Shared mod state between hooks.
#[derive(Default)]
pub struct State {
    engine: Mutex<CustomizationEngine>,
}

impl State {
    /// Load a [`ConfigBundle`] using `probe`, replacing the active engine snapshot.
    pub fn apply_bundle(&self, bundle: &ConfigBundle, probe: &dyn RegistryProbe) -> String {
        let mut engine = CustomizationEngine::with_ma_defaults();
        engine.load_from_bundle(bundle, probe);
        let summary = engine.format_status();
        *self.engine.lock().unwrap_or_else(|e| e.into_inner()) = engine;
        summary
    }

    /// Execute one `/mysticalcustomization <sub>` command, returning `Some(output)` if owned.
    pub fn handle_command(
        &self,
        literals: &[String],
        reload: impl FnOnce() -> String,
    ) -> Option<String> {
        if literals.first().map(String::as_str) != Some(rules::MOD_ID) {
            return None;
        }
        let sub = literals.get(1).map(String::as_str)?;
        if sub == "reload" {
            return Some(reload());
        }
        let engine = self.engine.lock().unwrap_or_else(|e| e.into_inner());
        match sub {
            "tiers" => Some(engine.format_tiers()),
            "types" => Some(engine.format_types()),
            "crops" => Some(engine.format_crops()),
            "mobsoultypes" => Some(engine.format_mob_soul_types()),
            "errors" => Some(engine.format_errors()),
            "status" => Some(engine.format_status()),
            _ => None,
        }
    }

    /// Return formatted login error messages (empty when no errors occurred).
    pub fn login_error_lines(&self) -> Vec<String> {
        self.engine
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .errors
            .format_login_messages()
    }
}

#[derive(Default)]
pub struct Mysticalcustomization {
    state: Arc<State>,
}

impl Mysticalcustomization {
    fn reload_from_host(&self, host: &dyn ServerHost) -> String {
        let bundle = game::read_config_bundle(host);
        let probe = game::HostProbe::new(host);
        self.state.apply_bundle(&bundle, &probe)
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mysticalcustomization {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Mystical Customization declares 0 blocks, 0 items, and 0 entities.
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        let _ = self.reload_from_host(host);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::op(usage, 4));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let out = self
            .state
            .handle_command(&event.command.literals, || self.reload_from_host(host));
        match out {
            Some(text) => {
                let _ = host.commands().feedback(Text::literal(text));
                Flow::Cancel
            }
            None => Flow::Continue,
        }
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        for line in self.state.login_error_lines() {
            game::tell(host, event.player, line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};
    use rules::ResourceId;
    use std::collections::BTreeSet;

    struct TestProbe {
        mods: BTreeSet<String>,
        blocks: BTreeSet<String>,
        items: BTreeSet<String>,
    }

    impl RegistryProbe for TestProbe {
        fn has_mod(&self, mod_id: &str) -> bool {
            self.mods.contains(mod_id)
        }
        fn block_exists(&self, id: &ResourceId) -> bool {
            self.blocks.contains(&id.as_string())
        }
        fn is_farmland(&self, id: &ResourceId) -> bool {
            self.block_exists(id) && id.path.ends_with("farmland")
        }
        fn item_exists(&self, id: &ResourceId) -> bool {
            self.items.contains(&id.as_string())
        }
    }

    fn make_invocation(literals: &[&str]) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            Vec::new(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_all_op4_commands_on_fake_host() {
        let mod_impl = Mysticalcustomization::default();
        let entries = vec![ModEntry::new("mysticalcustomization", Box::new(mod_impl))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            mod_api::dispatch_register_commands(&mut host, &mut commands);
            assert_eq!(commands.len(), COMMANDS.len());
            for (cmd, expected) in commands.iter().zip(COMMANDS.iter()) {
                assert_eq!(cmd.usage, *expected);
                assert_eq!(cmd.level, 4);
            }
        });
    }

    #[test]
    fn command_execution_and_feedback_on_fake_host() {
        let state = Arc::new(State::default());
        let probe = TestProbe {
            mods: BTreeSet::from(["mysticalagradditions".into()]),
            blocks: BTreeSet::from(["minecraft:farmland".into(), "minecraft:gold_block".into()]),
            items: BTreeSet::from(["minecraft:diamond_block".into()]),
        };
        let mut bundle = ConfigBundle::default();
        bundle.tier_files.push((
            "magical.json".into(),
            r#"{"name":"§bMagical","value":7,"farmland":"minecraft:farmland","essence":"minecraft:diamond_block"}"#.into(),
        ));
        bundle.crop_files.push((
            "test_crop.json".into(),
            r#"{"tier":"mysticalcustomization:magical","type":"mysticalagriculture:resource","crux":"minecraft:gold_block"}"#.into(),
        ));
        let summary = state.apply_bundle(&bundle, &probe);
        assert!(summary.contains("7 tiers"), "summary={summary}");
        assert!(summary.contains("2 types"), "summary={summary}");
        assert!(summary.contains("1 crops"), "summary={summary}");
        assert!(summary.contains("0 errors"), "summary={summary}");

        let mod_impl = Mysticalcustomization {
            state: Arc::clone(&state),
        };
        let entries = vec![ModEntry::new("mysticalcustomization", Box::new(mod_impl))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let mut ran = false;
            mod_api::dispatch_run_mod_command(
                &mut host,
                &src,
                &make_invocation(&["mysticalcustomization", "tiers"]),
                &mut ran,
            );
            assert!(ran);
            let feedback = host.commands.feedback.last().expect("feedback").plain();
            assert!(feedback.contains("mysticalcustomization:magical"), "got: {feedback}");
            assert!(feedback.contains("mysticalagriculture:1"), "got: {feedback}");

            ran = false;
            mod_api::dispatch_run_mod_command(
                &mut host,
                &src,
                &make_invocation(&["mysticalcustomization", "types"]),
                &mut ran,
            );
            assert!(ran);
            let feedback = host.commands.feedback.last().expect("feedback").plain();
            assert!(feedback.contains("mysticalagriculture:resource"), "got: {feedback}");
            assert!(feedback.contains("mysticalagriculture:mob"), "got: {feedback}");

            ran = false;
            mod_api::dispatch_run_mod_command(
                &mut host,
                &src,
                &make_invocation(&["mysticalcustomization", "crops"]),
                &mut ran,
            );
            assert!(ran);
            assert_eq!(
                host.commands.feedback.last().expect("feedback").plain(),
                "mysticalcustomization:test_crop"
            );

            // Non-owned command continues.
            ran = false;
            mod_api::dispatch_run_mod_command(
                &mut host,
                &src,
                &make_invocation(&["other_mod", "status"]),
                &mut ran,
            );
            assert!(!ran);
        });
    }

    #[test]
    fn login_formats_errors_and_handles_clean_login_on_fake_host() {
        let state = Arc::new(State::default());
        let probe = TestProbe {
            mods: BTreeSet::new(),
            blocks: BTreeSet::new(),
            items: BTreeSet::new(),
        };
        let mut bundle = ConfigBundle::default();
        bundle.configure_crops = Some(r#"{"mysticalagriculture:missing":{"enabled":true}}"#.into());
        state.apply_bundle(&bundle, &probe);
        let lines = state.login_error_lines();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "Mystical Customization errors have occurred:");
        assert_eq!(lines[1], " Crops:");
        assert!(lines[2].contains("Unknown crop id: mysticalagriculture:missing"));

        // Verify dispatch_player_logged_in runs cleanly with zero errors on FakeHost.
        let clean_state = Arc::new(State::default());
        let mod_impl = Mysticalcustomization {
            state: Arc::clone(&clean_state),
        };
        let entries = vec![ModEntry::new("mysticalcustomization", Box::new(mod_impl))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let level = host.level.level();
            let uuid = 0x1234_5678_9abc_def0_u128;
            host.players.join(uuid, 1, level);
            mod_api::dispatch_player_logged_in(&mut host, uuid, "Tester");
            assert!(clean_state.login_error_lines().is_empty());
        });
    }
}
