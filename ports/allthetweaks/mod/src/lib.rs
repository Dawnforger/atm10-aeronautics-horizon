//! Horizon port of AllTheTweaks (`allthetweaks`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.

mod game;
mod optional_data;
pub mod rules;

use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

use mod_api::*;

/// Command usages registered with the server command dispatcher.
const COMMANDS: [&str; 4] = [
    "allthetweaks info",
    "allthetweaks items",
    "allthetweaks blocks",
    "allthetweaks packmode <mode:integer>",
];

/// Block part implementing `MiniPortalBlock.getStateForPlacement` horizontal facing.
struct MiniPortalPlacement;

#[mod_api::horizon_part]
impl BlockPart for MiniPortalPlacement {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::facing_opposite_yaw(event.context.yaw);
        level
            .state_with_property(event.state, "facing", facing.as_str())
            .map(Some)
    }
}

/// Native mod entry point for AllTheTweaks.
#[derive(Default)]
pub struct Allthetweaks {
    /// `mekanism` was loaded when this mod registered.
    mekanism: AtomicBool,
    /// `silentgear` was loaded when this mod registered.
    silentgear: AtomicBool,
    /// The pack's name from the config file.
    pack_name: Mutex<Option<String>>,
}

impl Allthetweaks {
    fn take_config(&self, config: &ConfigFile) {
        if config.mod_id == rules::MOD_ID && config.file == rules::CONFIG_FILE {
            *self.pack_name.lock().unwrap() = Some(rules::configured_pack_name(&config.text));
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Allthetweaks {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        self.mekanism.store(
            ctx.mods().get(optional_data::MEKANISM_MOD).is_some(),
            Ordering::Relaxed,
        );
        self.silentgear.store(
            ctx.mods().get(optional_data::SILENTGEAR_MOD).is_some(),
            Ordering::Relaxed,
        );
        // Ensure vanilla Wither effect key is resolved for Wither's Compass.
        let _ = r.effect_key(rules::WITHER_EFFECT_ID);
        // Attach horizontal facing placement behavior matching MiniPortalBlock.
        let mini_nether = r.block_key(rules::MINI_NETHER_ID);
        r.block_part(mini_nether, MiniPortalPlacement);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            rules::MOD_ID,
            ConfigKind::Common,
            rules::DEFAULT_CONFIG,
        ));
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        self.take_config(event.config);
    }

    /// `TitleWin`: the window is named after the pack.
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        let name = self.pack_name.lock().unwrap().take();
        let name = name.unwrap_or_else(|| rules::configured_pack_name(rules::DEFAULT_CONFIG));
        host.set_window_title(Some(&rules::format_pack_branding(&name, None)));
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let held = game::selected_item_id(host, event.player);
        if rules::should_apply_wither_compass(held.as_deref()) {
            let _ = game::apply_wither_compass_effect(host, event.player);
        }
    }

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        event.files.extend(optional_data::files_for(
            self.mekanism.load(Ordering::Relaxed),
            self.silentgear.load(Ordering::Relaxed),
        ));
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let mode_arg = match event.command.argument("mode") {
            Some(CommandArgumentValue::Integer(n)) => Some(*n),
            _ => None,
        };
        let Some(action) = rules::parse_command(&words, mode_arg) else {
            return Flow::Continue;
        };
        let line = rules::format_command_response(action);
        let _ = host.commands().feedback(Text::literal(line));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "allthetweaks",
            Box::new(Allthetweaks::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(rules::BLOCKS.len(), 8);
            assert_eq!(rules::ITEMS.len(), 13);
        });
    }

    #[test]
    fn register_commands_exposes_all_subcommands() {
        let mod_impl = Allthetweaks::default();
        let mut host = FakeHost::new();
        let mut commands = Vec::new();
        let mut event = RegisterCommandsEvent {
            commands: &mut commands,
        };
        mod_impl.register_commands(&mut host, &mut event);
        assert_eq!(commands.len(), COMMANDS.len());
    }

    #[test]
    fn run_mod_command_info_items_blocks_packmode_and_ignores_other() {
        let mod_impl = Allthetweaks::default();
        let mut host = FakeHost::new();
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let dim = DimensionKey::OVERWORLD;

        let dispatch = |host: &mut FakeHost, literals: &[&str], args: Vec<CommandArgument>| {
            let invocation = CommandInvocation::new(
                literals.iter().map(|s| (*s).to_owned()).collect(),
                args,
                dim.clone(),
                [0.0, 64.0, 0.0],
            );
            let mut event = RunModCommandEvent {
                source: &source,
                command: &invocation,
                cancelled: false,
            };
            mod_impl.run_mod_command(host, &mut event)
        };

        // Unrelated command continues
        assert!(matches!(
            dispatch(&mut host, &["other", "cmd"], Vec::new()),
            Flow::Continue
        ));

        // info, items, blocks, packmode 2 (SKY)
        assert!(matches!(
            dispatch(&mut host, &["allthetweaks", "info"], Vec::new()),
            Flow::Cancel
        ));
        assert!(matches!(
            dispatch(&mut host, &["allthetweaks", "items"], Vec::new()),
            Flow::Cancel
        ));
        assert!(matches!(
            dispatch(&mut host, &["allthetweaks", "blocks"], Vec::new()),
            Flow::Cancel
        ));
        assert!(matches!(
            dispatch(
                &mut host,
                &["allthetweaks", "packmode"],
                vec![CommandArgument::new(
                    "mode".into(),
                    CommandArgumentValue::Integer(2),
                )],
            ),
            Flow::Cancel
        ));
    }

    #[test]
    fn wither_compass_rule_gates_selected_slot_on_fake_host() {
        use mod_api::prelude::{EntitiesHost, PlayersHost};

        let mut host = FakeHost::new();
        let _level = EntitiesHost::level(&host, "minecraft:overworld");
        let uuid = 0xA11_7E45_u128;
        host.join(uuid, 100);
        let player = PlayersHost::player(&host, uuid).expect("joined player");
        assert_eq!(player.uuid(), uuid);
        assert!(host.players.get(uuid).unwrap().main_hand().is_none());
        assert!(!rules::should_apply_wither_compass(None));
        assert!(!rules::should_apply_wither_compass(Some(
            "allthetweaks:atm_star"
        )));
        assert!(rules::should_apply_wither_compass(Some(
            rules::WITHER_COMPASS_ID
        )));
    }

    #[test]
    fn data_pack_files_gated_on_mekanism_and_silentgear() {
        let mod_impl = Allthetweaks::default();
        let mut host = FakeHost::new();

        // Standalone: nothing is emitted.
        let mut files = Vec::new();
        mod_impl.data_pack_files(&mut host, &mut DataPackFilesEvent { files: &mut files });
        assert!(files.is_empty());

        mod_impl.mekanism.store(true, Ordering::Relaxed);
        mod_impl.data_pack_files(&mut host, &mut DataPackFilesEvent { files: &mut files });
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, "recipe/mekanism:atmstarshard/atm_star_shard");
        let text = std::str::from_utf8(&files[0].1).unwrap();
        assert!(text.contains("\"mekanism:crushing\""));
        assert!(text.contains("allthetweaks:atm_star_shard"));
        assert!(!text.contains("neoforge:"));

        mod_impl.silentgear.store(true, Ordering::Relaxed);
        files.clear();
        mod_impl.data_pack_files(&mut host, &mut DataPackFilesEvent { files: &mut files });
        assert_eq!(files.len(), 2);
        assert_eq!(files[1].0, "tags/silentgear:item/grader_catalysts/tier5");
        for (_, bytes) in &files {
            serde_json_valid(bytes);
        }
    }

    /// Cheap structural JSON sanity (no serde dependency): balanced braces, starts/ends as object.
    fn serde_json_valid(bytes: &[u8]) {
        let t = std::str::from_utf8(bytes).unwrap().trim();
        assert!(t.starts_with('{') && t.ends_with('}'));
        assert_eq!(t.matches('{').count(), t.matches('}').count());
        assert_eq!(t.matches('[').count(), t.matches(']').count());
    }

    #[test]
    fn command_usages_use_typed_placeholders() {
        for usage in COMMANDS {
            for tok in usage.split_whitespace().skip(1) {
                if tok.starts_with('<') {
                    assert!(tok.ends_with('>') && tok.contains(':'), "bad placeholder {tok}");
                    assert!(!tok.contains("greedy"));
                }
            }
        }
    }

    #[test]
    fn mini_portal_facing_matches_vanilla_opposite_direction() {
        assert_eq!(rules::facing_opposite_yaw(0.0).as_str(), "north");
        assert_eq!(rules::facing_opposite_yaw(90.0).as_str(), "east");
        assert_eq!(rules::facing_opposite_yaw(180.0).as_str(), "south");
        assert_eq!(rules::facing_opposite_yaw(270.0).as_str(), "west");
    }
}
