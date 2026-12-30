//! Horizon port of Starbunclemania (`starbunclemania`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue (`Hooks`, `BlockEntityPart`, `ItemPart`, commands, ticks) lives here.

pub mod rules;
mod game;

use game::lock;
use mod_api::*;
use rules::{
    BLOCK_COOKING_POT_WIXIE, BLOCK_CRUCIBLE_WIXIE, BLOCK_CUTTING_WIXIE, BLOCK_FLUID_JAR,
    BLOCK_FLUID_SOURCELINK, BLOCK_MIXER_WIXIE, BLOCK_SMELTING_WIXIE, BLOCK_SOURCE_CONDENSER,
    BLOCK_STONECUTTING_WIXIE, COSMETIC_ITEMS, Direction, FluidFilterMode, FluidScrollFilter,
    JOB_ITEMS, Machine, MachineWorld, StarbyJob,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Custom recipe type declared by Starbunclemania data files.
pub const FLUID_SOURCELINK_RECIPE_TYPE: &str = "starbunclemania:fluid_sourcelink";

/// Commands registered in Horizon's server command tree.
/// Note: `<name:id>` for namespaced IDs, `<name:integer>` for integers.
pub const COMMANDS: &[&str] = &[
    "starbunclemania status",
    "starbunclemania rate <fluid:id>",
    "starbunclemania fill <x:integer> <y:integer> <z:integer> <fluid:id> <amount:integer>",
    "starbunclemania inspect <x:integer> <y:integer> <z:integer>",
    "starbunclemania toggle <x:integer> <y:integer> <z:integer>",
    "starbunclemania tick <x:integer> <y:integer> <z:integer> <steps:integer>",
    "starbunclemania direction <face:word>",
    "starbunclemania scroll_allow <fluid:id>",
    "starbunclemania scroll_deny <fluid:id>",
    "starbunclemania scroll_clear",
];

/// Shared mod state across hooks and attached Parts.
pub struct State {
    pub world: Mutex<MachineWorld>,
    pub player_directions: Mutex<BTreeMap<u128, Direction>>,
    pub player_scrolls: Mutex<BTreeMap<u128, FluidScrollFilter>>,
    pub tick_counter: AtomicU64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            world: Mutex::new(MachineWorld::new()),
            player_directions: Mutex::new(BTreeMap::new()),
            player_scrolls: Mutex::new(BTreeMap::new()),
            tick_counter: AtomicU64::new(0),
        }
    }
}

/// Native Horizon mod entry point for Starbunclemania.
#[derive(Default)]
pub struct Starbunclemania {
    state: Arc<State>,
}

/// Block entity part shared by Starbunclemania's fluid & Wixie station blocks.
struct MachinePart {
    block_id: &'static str,
    state: Arc<State>,
    ticks: bool,
}

impl BlockPart for MachinePart {
    fn block_subscribed(&self) -> &'static [Option<HookId>] {
        &[Some(HookId::UseWithoutItem)]
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let msg = {
            let mut world = lock(&self.state.world);
            world.ensure(pos, self.block_id);
            world
                .machines
                .get(&pos)
                .map(|m| format!("[Starbunclemania] {}", m.summary()))
        }?;
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::Success)
    }
}

impl BlockEntityPart for MachinePart {
    fn block_entity_subscribed(&self) -> &'static [Option<HookId>] {
        if self.ticks {
            &[
                Some(HookId::BlockEntity),
                Some(HookId::BlockEntityTicks),
                Some(HookId::BlockEntityTick),
                Some(HookId::BlockEntityUpdateTag),
            ]
        } else {
            &[Some(HookId::BlockEntity), Some(HookId::BlockEntityUpdateTag)]
        }
    }

    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Machine::for_block(self.block_id)
            .as_ref()
            .map(game::machine_to_nbt)
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if self.ticks && event.block == self.block_id {
            event.ticks = true;
        }
    }

    fn block_entity_tick(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut BlockEntityTickEvent<'_>,
    ) {
        if !self.ticks {
            return;
        }
        let now = self.state.tick_counter.load(Ordering::Relaxed);
        let mut world = lock(&self.state.world);
        world.ensure(event.pos, self.block_id);
        let _ = world.tick_machine(event.pos, now, false);
    }

    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let world = lock(&self.state.world);
        world.machines.get(&event.pos).map(game::machine_to_nbt)
    }
}

/// Item part for `starbunclemania:direction_scroll`.
struct DirectionScrollPart {
    state: Arc<State>,
}

impl ItemPart for DirectionScrollPart {
    fn item_subscribed(&self) -> &'static [Option<HookId>] {
        &[Some(HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return Some(InteractionResult::Pass);
        };
        let mut dirs = lock(&self.state.player_directions);
        let next = dirs
            .get(&event.player)
            .copied()
            .unwrap_or(Direction::Down)
            .next();
        dirs.insert(event.player, next);
        drop(dirs);
        game::tell(
            server,
            event.player,
            format!("Direction Scroll set to: {} (index {})", next.name(), next.index()),
        );
        Some(InteractionResult::Success)
    }
}

/// Item part for `starbunclemania:fluid_scroll_allow` and `fluid_scroll_deny`.
struct FluidScrollPart {
    mode: FluidFilterMode,
    state: Arc<State>,
}

impl ItemPart for FluidScrollPart {
    fn item_subscribed(&self) -> &'static [Option<HookId>] {
        &[Some(HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return Some(InteractionResult::Pass);
        };
        let scrolls = lock(&self.state.player_scrolls);
        let mode_label = match self.mode {
            FluidFilterMode::Allow => "Allow",
            FluidFilterMode::Deny => "Deny",
        };
        let msg = match scrolls.get(&event.player) {
            Some(f) if !f.fluids().is_empty() => format!(
                "Fluid Scroll ({mode_label}): {} (use /starbunclemania scroll_allow|scroll_deny|scroll_clear)",
                f.fluids().join(", ")
            ),
            _ => format!(
                "Fluid Scroll ({mode_label}): empty (use /starbunclemania scroll_allow|scroll_deny <fluid>)"
            ),
        };
        drop(scrolls);
        game::tell(server, event.player, msg);
        Some(InteractionResult::Success)
    }
}

/// Item part for Starbuncle job accessories (`star_bucket`, `star_battery`, etc.).
struct JobAccessoryPart {
    item_id: &'static str,
}

impl ItemPart for JobAccessoryPart {
    fn item_subscribed(&self) -> &'static [Option<HookId>] {
        &[Some(HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return Some(InteractionResult::Pass);
        };
        let job = StarbyJob::from_item_id(self.item_id)?;
        let rate = match job.transfer_config() {
            Some((r, th, unit)) => format!(" | rate {r} {unit}/trip, threshold {th} {unit}"),
            None => String::new(),
        };
        game::tell(
            server,
            event.player,
            format!(
                "[Starbunclemania] {} — job: {}{}. (Requires ars_nouveau Starbuncle entity to equip.)",
                self.item_id,
                job.label(),
                rate
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// Item part for cosmetic accessories & standalone glyphs (honest parent-mod gap notes).
struct InfoItemPart {
    message: &'static str,
}

impl ItemPart for InfoItemPart {
    fn item_subscribed(&self) -> &'static [Option<HookId>] {
        &[Some(HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            return Some(InteractionResult::Pass);
        };
        game::tell(server, event.player, self.message);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_mod]
impl Hooks for Starbunclemania {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = &self.state;

        // Custom recipe type for data/starbunclemania/recipe/fluid/*.json
        r.register_recipe_type(FLUID_SOURCELINK_RECIPE_TYPE);
        r.register_raw_recipe_serializer(
            FLUID_SOURCELINK_RECIPE_TYPE,
            FLUID_SOURCELINK_RECIPE_TYPE,
        );

        // Register all 9 block entity types & parts
        let be_specs: &[(&str, &str, bool)] = &[
            ("fluid_jar", BLOCK_FLUID_JAR, false),
            ("fluid_sourcelink", BLOCK_FLUID_SOURCELINK, true),
            ("source_condenser", BLOCK_SOURCE_CONDENSER, true),
            ("mixer_wixie_cauldron", BLOCK_MIXER_WIXIE, false),
            ("smelting_wixie_cauldron", BLOCK_SMELTING_WIXIE, false),
            ("stonecutting_wixie_cauldron", BLOCK_STONECUTTING_WIXIE, false),
            ("cooking_pot_wixie_cauldron", BLOCK_COOKING_POT_WIXIE, false),
            ("cutting_wixie_cauldron", BLOCK_CUTTING_WIXIE, false),
            ("crucible_wixie_cauldron", BLOCK_CRUCIBLE_WIXIE, false),
        ];
        for (name, block_id, ticks) in be_specs {
            let key = r.block_entity_type(name).blocks(&[*block_id]).build();
            let _ = r.block_entity_part(
                &key,
                MachinePart {
                    block_id,
                    state: s.clone(),
                    ticks: *ticks,
                },
            );
        }

        // Scrolls
        let dir_key = r.item_key("starbunclemania:direction_scroll");
        r.item_part(dir_key, DirectionScrollPart { state: s.clone() });

        let allow_key = r.item_key("starbunclemania:fluid_scroll_allow");
        r.item_part(
            allow_key,
            FluidScrollPart {
                mode: FluidFilterMode::Allow,
                state: s.clone(),
            },
        );
        let deny_key = r.item_key("starbunclemania:fluid_scroll_deny");
        r.item_part(
            deny_key,
            FluidScrollPart {
                mode: FluidFilterMode::Deny,
                state: s.clone(),
            },
        );

        // Starbuncle job accessories
        for item_id in JOB_ITEMS {
            let key = r.item_key(item_id);
            r.item_part(key, JobAccessoryPart { item_id });
        }

        // Player cosmetics (Curios head slot gap documented honestly)
        for item_id in COSMETIC_ITEMS {
            let key = r.item_key(item_id);
            r.item_part(
                key,
                InfoItemPart {
                    message: "[Starbunclemania] Cosmetic head accessory (requires curios/ars_nouveau slot support).",
                },
            );
        }

        // Spell glyphs (Ars Nouveau spellbook gap documented honestly)
        for glyph in ["starbunclemania:glyph_pickup_fluid", "starbunclemania:glyph_place_fluid"] {
            let key = r.item_key(glyph);
            r.item_part(
                key,
                InfoItemPart {
                    message: "[Starbunclemania] Fluid spell glyph (requires ars_nouveau spellbook runtime).",
                },
            );
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            self.state.tick_counter.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                if let Some(msg) = line {
                    let _ = host.commands().feedback(msg);
                }
                Flow::Cancel
            }
        }
    }
}

/// Execute one of [`COMMANDS`]. Returns `None` if the command does not belong to this mod.
pub fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<Option<Text>> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"starbunclemania") {
        return None;
    }
    let _ = host;
    let player_uuid = match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    };

    let text = match words.as_slice() {
        ["starbunclemania", "status"] => {
            let world = lock(&s.world);
            let (jars, sls, conds, mixers, total_source) = world.counts();
            format!(
                "Starbunclemania status: jars={jars} sourcelinks={sls} condensers={conds} mixers={mixers} total_source={total_source} rates={}",
                world.rates.all().len()
            )
        }
        ["starbunclemania", "rate"] => {
            let fluid = game::arg_str(cmd, "fluid")?;
            let world = lock(&s.world);
            match world.rates.ratio(&fluid) {
                Some(r) => format!("Fluid sourcelink rate for {}: {} source/mB", rules::normalize_id(&fluid), r),
                None => format!("No sourcelink conversion rate for {}", rules::normalize_id(&fluid)),
            }
        }
        ["starbunclemania", "fill"] => {
            let (Some(x), Some(y), Some(z), Some(fluid), Some(amount)) = (
                game::arg_int(cmd, "x"),
                game::arg_int(cmd, "y"),
                game::arg_int(cmd, "z"),
                game::arg_str(cmd, "fluid"),
                game::arg_int(cmd, "amount"),
            ) else {
                return Some(Some(Text::literal("Usage: /starbunclemania fill <x> <y> <z> <fluid:id> <amount>")));
            };
            if amount <= 0 {
                return Some(Some(Text::literal("Amount must be positive.")));
            }
            let pos = [x, y, z];
            let mut world = lock(&s.world);
            if !world.machines.contains_key(&pos) {
                return Some(Some(Text::literal(format!("No Starbunclemania machine tracked at ({x}, {y}, {z})."))));
            }
            let filled = world.fill_at(pos, &fluid, amount as u32);
            format!("Filled {filled} mB of {} at ({x}, {y}, {z}).", rules::normalize_id(&fluid))
        }
        ["starbunclemania", "inspect"] => {
            let (Some(x), Some(y), Some(z)) = (
                game::arg_int(cmd, "x"),
                game::arg_int(cmd, "y"),
                game::arg_int(cmd, "z"),
            ) else {
                return Some(Some(Text::literal("Usage: /starbunclemania inspect <x> <y> <z>")));
            };
            let world = lock(&s.world);
            match world.machines.get(&[x, y, z]) {
                Some(m) => format!("({x}, {y}, {z}) {}", m.summary()),
                None => format!("No Starbunclemania machine tracked at ({x}, {y}, {z})."),
            }
        }
        ["starbunclemania", "toggle"] => {
            let (Some(x), Some(y), Some(z)) = (
                game::arg_int(cmd, "x"),
                game::arg_int(cmd, "y"),
                game::arg_int(cmd, "z"),
            ) else {
                return Some(Some(Text::literal("Usage: /starbunclemania toggle <x> <y> <z>")));
            };
            let mut world = lock(&s.world);
            match world.machines.get_mut(&[x, y, z]) {
                Some(Machine::SourceCondenser(c)) => {
                    c.disabled = !c.disabled;
                    format!(
                        "Source Condenser at ({x}, {y}, {z}) is now {}.",
                        if c.disabled { "disabled" } else { "active" }
                    )
                }
                _ => format!("No Source Condenser tracked at ({x}, {y}, {z})."),
            }
        }
        ["starbunclemania", "tick"] => {
            let (Some(x), Some(y), Some(z), Some(steps)) = (
                game::arg_int(cmd, "x"),
                game::arg_int(cmd, "y"),
                game::arg_int(cmd, "z"),
                game::arg_int(cmd, "steps"),
            ) else {
                return Some(Some(Text::literal("Usage: /starbunclemania tick <x> <y> <z> <steps>")));
            };
            let steps = steps.clamp(1, 100);
            let mut world = lock(&s.world);
            if !world.machines.contains_key(&[x, y, z]) {
                return Some(Some(Text::literal(format!(
                    "No Starbunclemania machine tracked at ({x}, {y}, {z})."
                ))));
            }
            let mut events = Vec::new();
            for _ in 0..steps {
                if let Some(ev) = world.tick_machine([x, y, z], 0, true) {
                    events.push(ev);
                }
            }
            if events.is_empty() {
                format!("Ticked ({x}, {y}, {z}) x{steps}: no change.")
            } else {
                format!("Ticked ({x}, {y}, {z}) x{steps}: {}", events.join("; "))
            }
        }
        ["starbunclemania", "direction"] => {
            let face = game::arg_str(cmd, "face")?;
            match Direction::parse(&face) {
                Some(d) => {
                    if let Some(uuid) = player_uuid {
                        lock(&s.player_directions).insert(uuid, d);
                    }
                    format!("Direction Scroll set to: {} (index {})", d.name(), d.index())
                }
                None => format!("Unknown direction '{face}'. Use down/up/north/south/west/east."),
            }
        }
        ["starbunclemania", "scroll_allow"] => {
            let fluid = game::arg_str(cmd, "fluid")?;
            let uuid = player_uuid.unwrap_or(0);
            let mut scrolls = lock(&s.player_scrolls);
            let entry = scrolls
                .entry(uuid)
                .or_insert_with(|| FluidScrollFilter::new(FluidFilterMode::Allow));
            entry.mode = FluidFilterMode::Allow;
            let added = entry.add(&fluid);
            format!(
                "Fluid Scroll (Allow): {} {} | list=[{}]",
                if added { "added" } else { "unchanged" },
                rules::normalize_id(&fluid),
                entry.fluids().join(", ")
            )
        }
        ["starbunclemania", "scroll_deny"] => {
            let fluid = game::arg_str(cmd, "fluid")?;
            let uuid = player_uuid.unwrap_or(0);
            let mut scrolls = lock(&s.player_scrolls);
            let entry = scrolls
                .entry(uuid)
                .or_insert_with(|| FluidScrollFilter::new(FluidFilterMode::Deny));
            entry.mode = FluidFilterMode::Deny;
            let added = entry.add(&fluid);
            format!(
                "Fluid Scroll (Deny): {} {} | list=[{}]",
                if added { "added" } else { "unchanged" },
                rules::normalize_id(&fluid),
                entry.fluids().join(", ")
            )
        }
        ["starbunclemania", "scroll_clear"] => {
            let uuid = player_uuid.unwrap_or(0);
            if let Some(entry) = lock(&s.player_scrolls).get_mut(&uuid) {
                entry.clear();
            }
            "Fluid Scroll filter cleared.".to_string()
        }
        _ => return None,
    };

    Some(Some(Text::literal(text)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_cmd(literals: &[&str], args: Vec<(&str, CommandArgumentValue)>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args.into_iter()
                .map(|(k, v)| CommandArgument::new(k.to_string(), v))
                .collect(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    fn console_src() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::Owners,
        }
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "starbunclemania",
            Box::new(Starbunclemania::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            Starbunclemania::default().register_commands(&mut host, &mut event);
            assert_eq!(cmds.len(), COMMANDS.len());
        });
    }

    #[test]
    fn commands_status_rate_direction_and_scroll_work() {
        let s = State::default();
        let mut host = FakeHost::new();
        let src = console_src();

        // status
        let cmd = make_cmd(&["starbunclemania", "status"], vec![]);
        let reply = run_command(&s, &mut host, &src, &cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("jars=0 sourcelinks=0"));

        // rate minecraft:lava
        let cmd = make_cmd(
            &["starbunclemania", "rate"],
            vec![("fluid", CommandArgumentValue::String("minecraft:lava".into()))],
        );
        let reply = run_command(&s, &mut host, &src, &cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("1.6"));

        // direction north
        let cmd = make_cmd(
            &["starbunclemania", "direction"],
            vec![("face", CommandArgumentValue::String("north".into()))],
        );
        let reply = run_command(&s, &mut host, &src, &cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("NORTH"));

        // scroll_allow + scroll_clear
        let cmd = make_cmd(
            &["starbunclemania", "scroll_allow"],
            vec![("fluid", CommandArgumentValue::String("minecraft:water".into()))],
        );
        let reply = run_command(&s, &mut host, &src, &cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("minecraft:water"));

        let cmd = make_cmd(&["starbunclemania", "scroll_clear"], vec![]);
        let reply = run_command(&s, &mut host, &src, &cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("cleared"));
    }

    #[test]
    fn machine_commands_drive_lava_to_source_pipeline() {
        let s = State::default();
        {
            let mut w = lock(&s.world);
            w.ensure([0, 64, 0], BLOCK_FLUID_JAR);
            w.ensure([0, 65, 0], BLOCK_FLUID_SOURCELINK);
            w.ensure([1, 65, 0], BLOCK_SOURCE_CONDENSER);
        }
        let mut host = FakeHost::new();
        let src = console_src();

        let fill_cmd = make_cmd(
            &["starbunclemania", "fill"],
            vec![
                ("x", CommandArgumentValue::Integer(0)),
                ("y", CommandArgumentValue::Integer(64)),
                ("z", CommandArgumentValue::Integer(0)),
                ("fluid", CommandArgumentValue::String("minecraft:lava".into())),
                ("amount", CommandArgumentValue::Integer(2000)),
            ],
        );
        let reply = run_command(&s, &mut host, &src, &fill_cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("2000 mB"));

        let tick_sl = make_cmd(
            &["starbunclemania", "tick"],
            vec![
                ("x", CommandArgumentValue::Integer(0)),
                ("y", CommandArgumentValue::Integer(65)),
                ("z", CommandArgumentValue::Integer(0)),
                ("steps", CommandArgumentValue::Integer(1)),
            ],
        );
        let reply = run_command(&s, &mut host, &src, &tick_sl).flatten().unwrap();
        assert!(format!("{reply:?}").contains("3200 source"));

        let tick_cond = make_cmd(
            &["starbunclemania", "tick"],
            vec![
                ("x", CommandArgumentValue::Integer(1)),
                ("y", CommandArgumentValue::Integer(65)),
                ("z", CommandArgumentValue::Integer(0)),
                ("steps", CommandArgumentValue::Integer(1)),
            ],
        );
        let reply = run_command(&s, &mut host, &src, &tick_cond).flatten().unwrap();
        assert!(format!("{reply:?}").contains("condensed 1000 mB"));

        let toggle_cmd = make_cmd(
            &["starbunclemania", "toggle"],
            vec![
                ("x", CommandArgumentValue::Integer(1)),
                ("y", CommandArgumentValue::Integer(65)),
                ("z", CommandArgumentValue::Integer(0)),
            ],
        );
        let reply = run_command(&s, &mut host, &src, &toggle_cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("disabled"));

        let inspect_cmd = make_cmd(
            &["starbunclemania", "inspect"],
            vec![
                ("x", CommandArgumentValue::Integer(0)),
                ("y", CommandArgumentValue::Integer(65)),
                ("z", CommandArgumentValue::Integer(0)),
            ],
        );
        let reply = run_command(&s, &mut host, &src, &inspect_cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("2200/5000"));
    }

    #[test]
    fn non_matching_command_returns_continue() {
        let m = Starbunclemania::default();
        let mut host = FakeHost::new();
        let cmd = make_cmd(&["other", "status"], vec![]);
        let src = console_src();
        let mut event = RunModCommandEvent {
            source: &src,
            command: &cmd,
            cancelled: false,
        };
        assert_eq!(m.run_mod_command(&mut host, &mut event), Flow::Continue);
    }

    #[test]
    fn commands_handle_id_args_errors_and_deny_filter() {
        let s = State::default();
        {
            let mut w = lock(&s.world);
            w.ensure([0, 100, 0], BLOCK_FLUID_JAR);
        }
        let mut host = FakeHost::new();
        let src = console_src();

        // rate with CommandArgumentValue::Id for optional mod fluid
        let cmd = make_cmd(
            &["starbunclemania", "rate"],
            vec![(
                "fluid",
                CommandArgumentValue::Id(Identifier::from_parts("create", "chocolate").unwrap()),
            )],
        );
        let reply = run_command(&s, &mut host, &src, &cmd).flatten().unwrap();
        assert!(format!("{reply:?}").contains("0.5"));

        // fill invalid amount & untracked pos
        let bad_amt = make_cmd(
            &["starbunclemania", "fill"],
            vec![
                ("x", CommandArgumentValue::Integer(0)),
                ("y", CommandArgumentValue::Integer(100)),
                ("z", CommandArgumentValue::Integer(0)),
                ("fluid", CommandArgumentValue::String("minecraft:lava".into())),
                ("amount", CommandArgumentValue::Integer(0)),
            ],
        );
        assert!(format!("{:?}", run_command(&s, &mut host, &src, &bad_amt)).contains("positive"));

        let missing = make_cmd(
            &["starbunclemania", "tick"],
            vec![
                ("x", CommandArgumentValue::Integer(9)),
                ("y", CommandArgumentValue::Integer(100)),
                ("z", CommandArgumentValue::Integer(9)),
                ("steps", CommandArgumentValue::Integer(1)),
            ],
        );
        assert!(format!("{:?}", run_command(&s, &mut host, &src, &missing)).contains("No Starbunclemania machine"));

        // toggle on non-condenser
        let tog = make_cmd(
            &["starbunclemania", "toggle"],
            vec![
                ("x", CommandArgumentValue::Integer(0)),
                ("y", CommandArgumentValue::Integer(100)),
                ("z", CommandArgumentValue::Integer(0)),
            ],
        );
        assert!(format!("{:?}", run_command(&s, &mut host, &src, &tog)).contains("No Source Condenser"));

        // invalid direction
        let bad_dir = make_cmd(
            &["starbunclemania", "direction"],
            vec![("face", CommandArgumentValue::String("sideways".into()))],
        );
        assert!(format!("{:?}", run_command(&s, &mut host, &src, &bad_dir)).contains("Unknown direction"));

        // scroll_deny
        let deny = make_cmd(
            &["starbunclemania", "scroll_deny"],
            vec![("fluid", CommandArgumentValue::String("minecraft:lava".into()))],
        );
        let reply = run_command(&s, &mut host, &src, &deny).flatten().unwrap();
        assert!(format!("{reply:?}").contains("Deny"));
        assert!(format!("{reply:?}").contains("minecraft:lava"));
    }

    #[test]
    fn machine_part_nbt_and_tick_flag_cover_all_blocks() {
        let s = Arc::new(State::default());
        for &bid in rules::ALL_BLOCKS {
            let ticks = matches!(bid, BLOCK_FLUID_SOURCELINK | BLOCK_SOURCE_CONDENSER);
            let part = MachinePart {
                block_id: bid,
                state: s.clone(),
                ticks,
            };
            let nbt = game::machine_to_nbt(&Machine::for_block(bid).unwrap());
            assert!(nbt.contains_key(&"kind".into()));
            assert_eq!(part.block_entity_subscribed().len(), if ticks { 4 } else { 2 });
        }
    }
}
