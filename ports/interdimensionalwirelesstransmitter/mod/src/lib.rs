//! Horizon port of Interdimensional Wireless Transmitter (`interdimensionalwirelesstransmitter`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon `Hooks`, `BlockPart`, commands, and world persistence live here.

mod game;
pub mod rules;

use mod_api::*;
use rules::{DyeColor, RedstoneMode, TransmitterKey, TransmitterRegistry};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const STORE_REL_PATH: &str = "data/interdimensionalwirelesstransmitter.dat";

const COMMANDS: [&str; 6] = [
    "iwt status",
    "iwt list",
    "iwt range",
    "iwt energy",
    "iwt energy <usage:integer(0,2147483647)>",
    "iwt mode <x:integer> <y:integer> <z:integer> <mode:word>",
];

/// Persistent mod state shared between global hooks and attached block parts.
#[derive(Default)]
pub struct State {
    registry: Mutex<TransmitterRegistry>,
    loaded_dir: Mutex<Option<PathBuf>>,
    dirty: Mutex<bool>,
}

impl State {
    fn store_path(world_dir: &std::path::Path) -> PathBuf {
        world_dir.join(STORE_REL_PATH)
    }

    fn ensure_loaded(&self, world_dir: Option<&std::path::Path>) {
        let Some(dir) = world_dir else { return };
        let mut loaded = self.loaded_dir.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.as_deref() == Some(dir) {
            return;
        }
        let path = Self::store_path(dir);
        if let Ok(text) = fs::read_to_string(&path)
            && let Ok(reg) = TransmitterRegistry::deserialize(&text)
        {
            let mut guard = self.registry.lock().unwrap_or_else(|e| e.into_inner());
            *guard = reg;
        }
        *loaded = Some(dir.to_path_buf());
    }

    fn mark_dirty(&self) {
        let mut dirty = self.dirty.lock().unwrap_or_else(|e| e.into_inner());
        *dirty = true;
    }

    fn save_if_dirty(&self, world_dir: Option<&std::path::Path>) {
        let Some(dir) = world_dir else { return };
        let needs_save = {
            let mut dirty = self.dirty.lock().unwrap_or_else(|e| e.into_inner());
            let d = *dirty;
            *dirty = false;
            d
        };
        if !needs_save {
            return;
        }
        let encoded = {
            let reg = self.registry.lock().unwrap_or_else(|e| e.into_inner());
            reg.serialize()
        };
        let path = Self::store_path(dir);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp = path.with_extension("dat.tmp");
        if fs::write(&tmp, encoded.as_bytes()).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }

    fn with_registry<R>(&self, f: impl FnOnce(&mut TransmitterRegistry) -> R) -> R {
        let mut guard = self.registry.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut guard)
    }
}

/// Block behavior attached to all 16 colored Interdimensional Wireless Transmitter blocks.
#[derive(Clone)]
struct TransmitterPart {
    state: Arc<State>,
    color: DyeColor,
}

#[mod_api::horizon_part]
impl BlockPart for TransmitterPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        // Exact `DefaultDirectionType.FACE_CLICKED`: attach pointing into the clicked face.
        let clicked = game::direction_from_mod(event.context.face);
        let dir = rules::Direction::from_clicked_face(clicked);
        level
            .state_with_property(event.state, "direction", dir.as_str())
            .map(Some)
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = game::dimension_name(event.dimension);
        let dir = game::direction_of_state(level, event.state);
        let powered = level.has_neighbor_signal(pos);
        let key = TransmitterKey::new(dim, pos);
        let active = self.state.with_registry(|reg| {
            reg.place(key, self.color, dir, powered).is_active()
        });
        self.state.mark_dirty();
        let _ = game::set_active_on_level(level, pos, active);
        Flow::Continue
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = game::dimension_name(event.dimension);
        let dir = game::direction_of_state(level, event.state);
        let powered = level.has_neighbor_signal(pos);
        let key = TransmitterKey::new(dim, pos);
        let active = self.state.with_registry(|reg| {
            reg.place(key.clone(), self.color, dir, powered);
            reg.set_powered(&key, powered).unwrap_or(false)
        });
        self.state.mark_dirty();
        let current_active = level
            .state_property(event.state, "active")
            .map(|v| v == "true")
            .unwrap_or(false);
        if current_active != active {
            let _ = game::set_active_on_level(level, pos, active);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.state.ensure_loaded(host.world_dir().as_deref());
        let pos = event.click.pos;
        let player_uuid = event.click.player;
        let dim = host.dimension().to_string();
        let dir = game::direction_of_server_state(&*host, event.state);
        let sneaking = host
            .player(player_uuid)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            == Some(true);
        let key = TransmitterKey::new(dim, pos);
        let (active, status) = self.state.with_registry(|reg| {
            if reg.get(&key).is_none() {
                reg.place(key.clone(), self.color, dir, false);
            }
            if !sneaking {
                let _ = reg.toggle_redstone_mode(&key);
            }
            let node = reg.get(&key).expect("transmitter just ensured");
            (node.is_active(), game::format_node_status(node, reg.config.energy_usage))
        });
        if !sneaking {
            self.state.mark_dirty();
            let _ = game::set_active_on_server(host, pos, active);
        }
        game::tell(host, player_uuid, status);
        Some(InteractionResult::Success)
    }
}

#[derive(Default)]
pub struct Interdimensionalwirelesstransmitter {
    state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Interdimensionalwirelesstransmitter {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for color in DyeColor::ALL {
            let key = r.block_key(color.block_id());
            r.block_part(
                key,
                TransmitterPart {
                    state: self.state.clone(),
                    color,
                },
            );
        }
    }

    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        let old_is_ours = game::color_of_state(level, event.old).is_some();
        let new_is_ours = game::color_of_state(level, event.new).is_some();
        if old_is_ours && !new_is_ours {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            let key = TransmitterKey::new(game::dimension_name(event.dimension), pos);
            if self.state.with_registry(|reg| reg.remove(&key)).is_some() {
                self.state.mark_dirty();
            }
        }
    }

    fn world_saved(&self, host: &mut dyn ServerHost, _event: &mut WorldSavedEvent) {
        self.state.save_if_dirty(host.world_dir().as_deref());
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
        self.state.ensure_loaded(host.world_dir().as_deref());
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some((line, block_update)) => {
                if let Some((pos, active)) = block_update {
                    let _ = game::set_active_on_server(host, pos, active);
                }
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

fn run_command(
    state: &State,
    host: &dyn ServerHost,
    _source: &CommandSource,
    command: &CommandInvocation,
) -> Option<(String, Option<([i32; 3], bool)>)> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"iwt") {
        return None;
    }
    let caller_dim = game::dimension_key_name(host, command.dimension);
    let caller_pos = command.position;

    let mut block_update = None;
    let msg = match words.as_slice() {
        ["iwt", "status"] => state.with_registry(|reg| {
            let covered = reg.has_coverage(&caller_dim, caller_pos);
            format!(
                "IWT status: {}/{} active | Range: {} | Energy: {} FE/t ({} FE/t each)",
                reg.active_count(),
                reg.len(),
                rules::format_distance(covered),
                reg.total_energy_usage(),
                reg.config.energy_usage,
            )
        }),
        ["iwt", "range"] => state.with_registry(|reg| {
            let covered = reg.has_coverage(&caller_dim, caller_pos);
            if covered {
                format!(
                    "Wireless range in {caller_dim}: Infinite ({} active transmitter(s))",
                    reg.active_count()
                )
            } else {
                format!("Wireless range in {caller_dim}: Inactive (no active transmitters)")
            }
        }),
        ["iwt", "list"] => state.with_registry(|reg| {
            if reg.is_empty() {
                "No Interdimensional Wireless Transmitters registered.".to_string()
            } else {
                let mut lines = vec![format!("Transmitters ({}):", reg.len())];
                for (key, node) in reg.iter() {
                    let status = if node.is_active() { "active" } else { "inactive" };
                    lines.push(format!(
                        "- {} [{}, {}, {}] {} dir={} mode={} {}",
                        key.dimension,
                        key.pos[0],
                        key.pos[1],
                        key.pos[2],
                        node.color.as_str(),
                        node.direction.as_str(),
                        node.redstone_mode.as_str(),
                        status
                    ));
                }
                lines.join("\n")
            }
        }),
        ["iwt", "energy"] => {
            if let Some(CommandArgumentValue::Integer(usage)) = command.argument("usage") {
                state.with_registry(|reg| reg.set_energy_usage(*usage as u64));
                state.mark_dirty();
                format!("Set IWT energy usage to {usage} FE/t per active transmitter.")
            } else {
                state.with_registry(|reg| {
                    format!(
                        "IWT energy usage: {} FE/t per active transmitter ({} FE/t total).",
                        reg.config.energy_usage,
                        reg.total_energy_usage()
                    )
                })
            }
        }
        ["iwt", "mode"] => {
            let (
                Some(CommandArgumentValue::Integer(x)),
                Some(CommandArgumentValue::Integer(y)),
                Some(CommandArgumentValue::Integer(z)),
                Some(CommandArgumentValue::String(mode_str)),
            ) = (
                command.argument("x"),
                command.argument("y"),
                command.argument("z"),
                command.argument("mode"),
            )
            else {
                return Some((
                    "Usage: /iwt mode <x> <y> <z> <ignore|high|low>".to_string(),
                    None,
                ));
            };
            let Some(mode) = RedstoneMode::from_name(mode_str) else {
                return Some((
                    format!("Invalid redstone mode '{mode_str}'. Expected ignore, high, or low."),
                    None,
                ));
            };
            let pos = [*x, *y, *z];
            let key = TransmitterKey::new(caller_dim.clone(), pos);
            let result = state.with_registry(|reg| reg.set_redstone_mode(&key, mode));
            match result {
                Some(active) => {
                    state.mark_dirty();
                    block_update = Some((pos, active));
                    format!(
                        "Set transmitter at [{x}, {y}, {z}] in {caller_dim} to {} ({}).",
                        mode.display_name(),
                        rules::format_distance(active)
                    )
                }
                None => format!("No transmitter registered at [{x}, {y}, {z}] in {caller_dim}."),
            }
        }
        _ => return None,
    };
    Some((msg, block_update))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_16_blocks_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "interdimensionalwirelesstransmitter",
            Box::new(Interdimensionalwirelesstransmitter::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut commands = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            let m = Interdimensionalwirelesstransmitter::default();
            m.register_commands(&mut host, &mut event);
            assert_eq!(commands.len(), COMMANDS.len());
        });
    }

    #[test]
    fn command_handlers_track_status_energy_and_mode() {
        let m = Interdimensionalwirelesstransmitter::default();
        let entries = vec![ModEntry::new(
            "interdimensionalwirelesstransmitter",
            Box::new(Interdimensionalwirelesstransmitter {
                state: m.state.clone(),
            }),
        )];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            let dim_key = DimensionKey::OVERWORLD;
            let dim = "minecraft:overworld".to_string();
            let console = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            // Initially empty -> inactive.
            let (text, update) = run_command(
                &m.state,
                &host,
                &console,
                &CommandInvocation::new(
                    vec!["iwt".into(), "status".into()],
                    Vec::new(),
                    dim_key.clone(),
                    [0.0, 64.0, 0.0],
                ),
            )
            .expect("status handled");
            assert!(update.is_none());
            assert!(text.contains("0/0 active"));
            assert!(text.contains("Inactive"));
            assert!(text.contains("100 FE/t each"));

            // Register a transmitter in state and verify cross-dimensional range + energy.
            let key = TransmitterKey::new(dim.clone(), [4, 64, -2]);
            m.state.with_registry(|reg| {
                reg.place(key.clone(), DyeColor::Red, rules::Direction::Down, false);
            });

            let (range_out, _) = run_command(
                &m.state,
                &host,
                &console,
                &CommandInvocation::new(
                    vec!["iwt".into(), "range".into()],
                    Vec::new(),
                    dim_key.clone(),
                    [0.0, 64.0, 0.0],
                ),
            )
            .unwrap();
            assert!(range_out.contains("Infinite"));

            let (list_out, _) = run_command(
                &m.state,
                &host,
                &console,
                &CommandInvocation::new(
                    vec!["iwt".into(), "list".into()],
                    Vec::new(),
                    dim_key.clone(),
                    [0.0, 64.0, 0.0],
                ),
            )
            .unwrap();
            assert!(list_out.contains("[4, 64, -2]"));
            assert!(list_out.contains("red"));

            // Update energy via command.
            let (energy_out, _) = run_command(
                &m.state,
                &host,
                &console,
                &CommandInvocation::new(
                    vec!["iwt".into(), "energy".into()],
                    vec![CommandArgument::new(
                        "usage".into(),
                        CommandArgumentValue::Integer(250),
                    )],
                    dim_key.clone(),
                    [0.0, 64.0, 0.0],
                ),
            )
            .unwrap();
            assert!(energy_out.contains("250 FE/t"));
            assert_eq!(m.state.with_registry(|r| r.total_energy_usage()), 250);

            // Switch redstone mode to HIGH (unpowered -> inactive, requests active=false block write).
            let (mode_out, mode_update) = run_command(
                &m.state,
                &host,
                &console,
                &CommandInvocation::new(
                    vec!["iwt".into(), "mode".into()],
                    vec![
                        CommandArgument::new("x".into(), CommandArgumentValue::Integer(4)),
                        CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
                        CommandArgument::new("z".into(), CommandArgumentValue::Integer(-2)),
                        CommandArgument::new(
                            "mode".into(),
                            CommandArgumentValue::String("high".into()),
                        ),
                    ],
                    dim_key.clone(),
                    [0.0, 64.0, 0.0],
                ),
            )
            .unwrap();
            assert!(mode_out.contains("High"));
            assert!(mode_out.contains("Inactive"));
            assert_eq!(mode_update, Some(([4, 64, -2], false)));
            assert_eq!(m.state.with_registry(|r| r.active_count()), 0);

            // Unrelated command returns None.
            let other = run_command(
                &m.state,
                &host,
                &console,
                &CommandInvocation::new(
                    vec!["say".into()],
                    Vec::new(),
                    dim_key,
                    [0.0, 64.0, 0.0],
                ),
            );
            assert!(other.is_none());
        });
    }

    #[test]
    fn state_persists_and_reloads_from_world_dir() {
        let dir = std::env::temp_dir().join(format!(
            "iwt-persist-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let s1 = State::default();
        s1.with_registry(|reg| {
            reg.set_energy_usage(175);
            reg.place(
                TransmitterKey::new("minecraft:the_nether", [1, 70, 3]),
                DyeColor::Purple,
                rules::Direction::North,
                true,
            );
        });
        s1.mark_dirty();
        s1.save_if_dirty(Some(&dir));

        let s2 = State::default();
        s2.ensure_loaded(Some(&dir));
        let node = s2
            .with_registry(|reg| {
                assert_eq!(reg.config.energy_usage, 175);
                reg.get(&TransmitterKey::new("minecraft:the_nether", [1, 70, 3]))
                    .cloned()
            })
            .expect("reloaded transmitter");
        assert_eq!(node.color, DyeColor::Purple);
        assert_eq!(node.direction, rules::Direction::North);
        assert!(node.powered);
        assert!(node.is_active());

        let _ = fs::remove_dir_all(&dir);
    }
}
