//! Horizon port of ModularBees (`modularbees`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon `Hooks`, `BlockPart`, recipe type registration, commands, tooltips, and
//! `server_tick` simulation live here.

pub mod notice;
pub mod optional_data;
pub mod rules;
mod game;

use mod_api::*;
use rules::{
    BeeExtractorState, CentrifugeState, ElectrodeKind, GearboxState, HeaterState, HiveState,
    OverclockerState, StructureError, TreaterState, WorldMachines,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Shared runtime state held across hooks and block parts.
#[derive(Default)]
pub struct State {
    pub machines: Mutex<WorldMachines>,
    pub productivebees_loaded: AtomicBool,
    pub productivelib_loaded: AtomicBool,
}

impl State {
    fn with_machines<R>(&self, f: impl FnOnce(&mut WorldMachines) -> R) -> R {
        let mut guard = self.machines.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut guard)
    }
}

#[derive(Default)]
pub struct Modularbees {
    pub state: Arc<State>,
}

/// BlockPart for `modularbees:modular_beehive_core`.
struct BeehiveCorePart(Arc<State>);

impl BeehiveCorePart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let dim = click.dimension.key().id().to_string();
        let Some(level) = host.level(&dim) else {
            return None;
        };
        let pos = click.pos;
        let held = click.stack.map(|s| game::item_id(&*host, s));

        let result = rules::validate_hive_any_facing(pos, |p| game::block_id_at(&*host, level, p));
        match result {
            Err(err) => {
                self.0.with_machines(|m| {
                    m.hives.remove(&(dim.clone(), pos));
                });
                game::tell(
                    host,
                    click.player,
                    format!("Modular Beehive is unformed yet ({})", err.message()),
                );
            }
            Ok((facing, comps)) => {
                let mut filled_msg: Option<&'static str> = None;
                let summary = self.0.with_machines(|m| {
                    let key = (dim.clone(), pos);
                    let cfg = m.config;
                    let hive = m
                        .hives
                        .entry(key)
                        .or_insert_with(|| HiveState::new(facing, comps.clone(), &cfg));
                    hive.facing = facing;
                    hive.components = comps;

                    if let Some(ref item) = held {
                        if item == "minecraft:glass_bottle" && hive.fill_bottle() {
                            filled_msg = Some("Filled 1 honey bottle (250 mB)");
                        } else if item == "minecraft:bucket" && hive.fill_bucket() {
                            filled_msg = Some("Filled 1 honey bucket (1000 mB)");
                        }
                    }
                    hive.summary()
                });
                if let Some(msg) = filled_msg {
                    game::tell(host, click.player, msg);
                } else {
                    game::tell(host, click.player, summary);
                }
            }
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for BeehiveCorePart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }
}

/// BlockPart for `modularbees:modular_centrifuge_core`.
struct CentrifugeCorePart(Arc<State>);

impl CentrifugeCorePart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let dim = click.dimension.key().id().to_string();
        let Some(level) = host.level(&dim) else {
            return None;
        };
        let pos = click.pos;
        let result = rules::validate_centrifuge_any_facing(pos, |p| game::block_id_at(&*host, level, p));
        match result {
            Err(err) => {
                self.0.with_machines(|m| {
                    m.centrifuges.remove(&(dim.clone(), pos));
                });
                let prefix = match err {
                    StructureError::MultipleHeaters { .. } => err.message(),
                    StructureError::InvalidBlock { .. } => {
                        format!("Modular Centrifuge is unformed yet ({})", err.message())
                    }
                };
                game::tell(host, click.player, prefix);
            }
            Ok((facing, comps)) => {
                let held = click.stack.map(|s| game::item_id(&*host, s));
                let summary = self.0.with_machines(|m| {
                    let cfg = m.config;
                    let cent = m
                        .centrifuges
                        .entry((dim.clone(), pos))
                        .or_insert_with(|| CentrifugeState::new(facing, comps.clone(), &cfg));
                    cent.facing = facing;
                    cent.components = comps;
                    if let Some(ref item) = held {
                        if item == "minecraft:honeycomb" || item == "minecraft:honeycomb_block" {
                            cent.combs_queued += 1;
                        }
                    }
                    cent.summary()
                });
                game::tell(host, click.player, summary);
            }
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for CentrifugeCorePart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }
}

/// BlockPart for `modular_beehive_overclocker` and `modular_centrifuge_overclocker`.
struct OverclockerPart(Arc<State>);

impl OverclockerPart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let held = click.stack.map(|s| (game::item_id(&*host, s), s.damage()));
        let msg = self.0.with_machines(|m| {
            let oc = m
                .overclockers
                .entry((dim, pos))
                .or_insert_with(OverclockerState::default);
            if let Some((ref id, dmg)) = held {
                if let Some(kind) = ElectrodeKind::from_item_id(id) {
                    let remaining = kind.max_durability().saturating_sub(dmg.max(0) as u32);
                    let _ = oc.insert_electrode(kind, Some(remaining));
                    return format!(
                        "Installed {} (x{:.1} speed, {}/{} durability, {} FE)",
                        kind.display_name(),
                        kind.speed_multiplier(),
                        oc.durability,
                        kind.max_durability(),
                        oc.energy
                    );
                }
            }
            match oc.electrode {
                Some(kind) => format!(
                    "Overclocker: {} (x{:.1} speed, {}/{} durability, {} FE)",
                    kind.display_name(),
                    kind.speed_multiplier(),
                    oc.durability,
                    kind.max_durability(),
                    oc.energy
                ),
                None => format!("Overclocker: No Electrode ({} FE)", oc.energy),
            }
        });
        game::tell(host, click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for OverclockerPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }
}

/// BlockPart for `modularbees:modular_treater`.
struct TreaterPart(Arc<State>);

impl TreaterPart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let held = click.stack.map(|s| game::item_id(&*host, s));
        let msg = self.0.with_machines(|m| {
            let tr = m
                .treaters
                .entry((dim, pos))
                .or_insert_with(TreaterState::default);
            if let Some(ref item) = held {
                if let Some(food) = rules::lookup_treater_food(item) {
                    if tr.add_food(item, 1) {
                        return format!(
                            "Loaded {} into Treater (Productivity +{:.2})",
                            food.item_id,
                            food.boost - 1.0
                        );
                    }
                    return "Treater food slots are full (6/6)".to_string();
                }
            }
            let total_items: u32 = tr.slots.iter().map(|(_, c)| *c).sum();
            format!(
                "Treater: {} food items stored (next boost +{:.2})",
                total_items,
                tr.peek_boost()
            )
        });
        game::tell(host, click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for TreaterPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }
}

/// BlockPart for `modularbees:modular_centrifuge_gearbox`.
struct GearboxPart(Arc<State>);

impl GearboxPart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let held = click.stack.map(|s| game::item_id(&*host, s));
        let msg = self.0.with_machines(|m| {
            let gb = m
                .gearboxes
                .entry((dim, pos))
                .or_insert_with(GearboxState::default);
            if let Some(ref item) = held {
                let wax_amount = match item.as_str() {
                    "minecraft:honeycomb" | "productivebees:wax" => Some(1),
                    "minecraft:honeycomb_block" | "productivebees:wax_block" => Some(9),
                    _ => None,
                };
                if let Some(amount) = wax_amount {
                    let added = gb.add_wax(amount);
                    return format!(
                        "Added {} wax to Gearbox ({}/{})",
                        added, gb.wax, rules::GEARBOX_MAX_WAX
                    );
                }
            }
            format!("Wax: {}/{}", gb.wax, rules::GEARBOX_MAX_WAX)
        });
        game::tell(host, click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for GearboxPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }
}

/// BlockPart for `modularbees:modular_centrifuge_heater`.
struct HeaterPart(Arc<State>);

impl HeaterPart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let msg = self.0.with_machines(|m| {
            let h = m
                .heaters
                .entry((dim, pos))
                .or_insert_with(HeaterState::default);
            format!(
                "Centrifuge Heater FE: {}/{} (x{:.1} speed when active)",
                h.energy,
                rules::HEATER_ENERGY_CAPACITY,
                rules::HEATER_SPEED_MULTIPLIER
            )
        });
        game::tell(host, click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for HeaterPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }
}

/// BlockPart for `modularbees:bee_extractor`.
struct BeeExtractorPart(Arc<State>);

impl BeeExtractorPart {
    fn interact(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let msg = self.0.with_machines(|m| {
            let cfg = m.config;
            let ext = m
                .extractors
                .entry((dim, pos))
                .or_insert_with(BeeExtractorState::default);
            format!(
                "Bee Extractor: {}/{} ticks | Queued:{} | Extracted:{} | FE:{}/{}",
                ext.progress,
                cfg.bee_extractor_time,
                ext.queued,
                ext.extracted,
                ext.energy,
                rules::BEE_EXTRACTOR_ENERGY_CAPACITY
            )
        });
        game::tell(host, click.player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for BeeExtractorPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }

    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        self.interact(host, event.click)
    }
}

/// Commands registered by this mod.
pub const COMMANDS: [&str; 5] = [
    "modularbees status",
    "modularbees config",
    "modularbees electrodes",
    "modularbees treats",
    "modularbees check <pos:block_pos>",
];

fn check_structure_with<F>(s: &State, pos: [i32; 3], mut block_at: F) -> String
where
    F: FnMut([i32; 3]) -> String,
{
    let core_id = block_at(pos);
    if core_id == rules::BLOCK_BEEHIVE_CORE {
        match rules::validate_hive_any_facing(pos, block_at) {
            Ok((facing, comps)) => {
                let cfg = s.with_machines(|m| m.config);
                HiveState::new(facing, comps, &cfg).summary()
            }
            Err(e) => format!("Modular Beehive unformed at {:?}: {}", pos, e.message()),
        }
    } else if core_id == rules::BLOCK_CENTRIFUGE_CORE {
        match rules::validate_centrifuge_any_facing(pos, block_at) {
            Ok((facing, comps)) => {
                let cfg = s.with_machines(|m| m.config);
                CentrifugeState::new(facing, comps, &cfg).summary()
            }
            Err(e) => format!("Modular Centrifuge unformed at {:?}: {}", pos, e.message()),
        }
    } else {
        format!("Block at {:?} is {} (not a ModularBees core)", pos, core_id)
    }
}

fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Text> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"modularbees") {
        return None;
    }
    let line = match words.as_slice() {
        ["modularbees", "status"] => s.with_machines(|m| {
            format!(
                "ModularBees: {} hives, {} centrifuges, {} overclockers, {} treaters, {} gearboxes, {} extractors",
                m.hives.len(),
                m.centrifuges.len(),
                m.overclockers.len(),
                m.treaters.len(),
                m.gearboxes.len(),
                m.extractors.len()
            )
        }),
        ["modularbees", "config"] => s.with_machines(|m| {
            let c = m.config;
            format!(
                "ModularBees config: overclocker={} FE/t | stacker={}x | honey_base={} mB | dragon_breath_base={} mB | gearbox={} wax ({:.1}x) | extractor={} ticks ({} FE/t) | hive_wait={}/{} | centrifuge={} ticks ({} FE/t)",
                c.overclocker_power_usage,
                c.stacker_multiplier,
                c.honey_produce_base,
                c.dragon_breath_produce_base,
                c.gearbox_wax,
                c.gearbox_boost,
                c.bee_extractor_time,
                c.bee_extractor_power_usage,
                c.hive_waiting_ticks_full(),
                c.hive_waiting_ticks_half(),
                c.pb_centrifuge_time,
                c.pb_centrifuge_power_use
            )
        }),
        ["modularbees", "electrodes"] => {
            let list: Vec<String> = ElectrodeKind::ALL
                .iter()
                .map(|e| {
                    format!(
                        "{}: x{:.1} ({} dur)",
                        e.display_name(),
                        e.speed_multiplier(),
                        e.max_durability()
                    )
                })
                .collect();
            format!("Electrodes: {}", list.join(" | "))
        }
        ["modularbees", "treats"] => {
            let list: Vec<String> = rules::TREATER_FOODS
                .iter()
                .map(|f| format!("{} (+{:.2})", f.item_id, f.boost - 1.0))
                .collect();
            format!("Treater foods: {}", list.join(" | "))
        }
        ["modularbees", "check"] => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some(Text::literal("Usage: /modularbees check <x> <y> <z>"));
            };
            let _ = source;
            let dim = command
                .dimension
                .id(host)
                .unwrap_or_else(|| "minecraft:overworld".to_string());
            let Some(level) = host.level(&dim) else {
                return Some(Text::literal(format!("Dimension not loaded: {dim}")));
            };
            check_structure_with(s, *pos, |p| game::block_id_at(&*host, level, p))
        }
        _ => return None,
    };
    Some(Text::literal(line))
}

#[mod_api::horizon_mod]
impl Hooks for Modularbees {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        self.state
            .productivebees_loaded
            .store(ctx.mods().get("productivebees").is_some(), Ordering::Relaxed);
        self.state
            .productivelib_loaded
            .store(ctx.mods().get("productivelib").is_some(), Ordering::Relaxed);

        // Register custom recipe types so extracted modularbees recipe JSONs load cleanly.
        for kind in [rules::RECIPE_TYPE_ELECTRODE, rules::RECIPE_TYPE_TREATER] {
            r.register_recipe_type(kind);
            r.register_raw_recipe_serializer(kind, kind);
        }

        let s = &self.state;

        let hive_core = r.block_key(rules::BLOCK_BEEHIVE_CORE);
        r.block_part(hive_core, BeehiveCorePart(s.clone()));

        let cent_core = r.block_key(rules::BLOCK_CENTRIFUGE_CORE);
        r.block_part(cent_core, CentrifugeCorePart(s.clone()));

        for oc_id in [
            rules::BLOCK_BEEHIVE_OVERCLOCKER,
            rules::BLOCK_CENTRIFUGE_OVERCLOCKER,
        ] {
            let key = r.block_key(oc_id);
            r.block_part(key, OverclockerPart(s.clone()));
        }

        let treater = r.block_key(rules::BLOCK_BEEHIVE_TREATER);
        r.block_part(treater, TreaterPart(s.clone()));

        let gearbox = r.block_key(rules::BLOCK_CENTRIFUGE_GEARBOX);
        r.block_part(gearbox, GearboxPart(s.clone()));

        let heater = r.block_key(rules::BLOCK_CENTRIFUGE_HEATER);
        r.block_part(heater, HeaterPart(s.clone()));

        let extractor = r.block_key(rules::BLOCK_BEE_EXTRACTOR);
        r.block_part(extractor, BeeExtractorPart(s.clone()));
    }

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        let has_pb = self.state.productivebees_loaded.load(Ordering::Relaxed);
        let has_plib = self.state.productivelib_loaded.load(Ordering::Relaxed);
        event
            .files
            .extend(optional_data::active_files(has_pb, has_plib));
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            let _ = self.state.with_machines(|m| m.tick_all());
        }
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = game::item_id(host, &event.stack);
        if let Some(line) = rules::electrode_tooltip(&id) {
            event.lines.push((Text::literal(line), 0xFF55FFFF));
        } else if let Some(line) = rules::treat_tooltip(&id) {
            event.lines.push((Text::literal(line), 0xFFFFAA00));
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(line);
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("modularbees", Box::new(Modularbees::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(COMMANDS.len(), 5);
        });
    }

    #[test]
    fn commands_report_status_config_electrodes_and_treats() {
        let mod_inst = Modularbees::default();
        let entries = vec![ModEntry::new("modularbees", Box::new(Modularbees::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let inv = |lits: &[&str], args: Vec<CommandArgument>| {
                CommandInvocation::new(
                    lits.iter().map(|s| (*s).to_string()).collect(),
                    args,
                    DimensionKey::OVERWORLD,
                    [0.0, 64.0, 0.0],
                )
            };

            let status = run_command(&mod_inst.state, &mut host, &source, &inv(&["modularbees", "status"], vec![]))
                .unwrap()
                .plain();
            assert!(status.contains("0 hives"));

            let cfg = run_command(&mod_inst.state, &mut host, &source, &inv(&["modularbees", "config"], vec![]))
                .unwrap()
                .plain();
            assert!(cfg.contains("overclocker=100 FE/t"));
            assert!(cfg.contains("honey_base=300 mB"));

            let elec = run_command(&mod_inst.state, &mut host, &source, &inv(&["modularbees", "electrodes"], vec![]))
                .unwrap()
                .plain();
            assert!(elec.contains("Netherite Electrode: x5.0 (30000 dur)"));

            let treats = run_command(&mod_inst.state, &mut host, &source, &inv(&["modularbees", "treats"], vec![]))
                .unwrap()
                .plain();
            assert!(treats.contains("modularbees:soul_treat (+3.50)"));

            // Non-matching command returns None
            assert!(run_command(&mod_inst.state, &mut host, &source, &inv(&["other"], vec![])).is_none());
        });
    }

    #[test]
    fn hive_and_overclocker_advance_under_tick_all() {
        let mod_inst = Modularbees::default();
        let entries = vec![ModEntry::new("modularbees", Box::new(Modularbees::default()))];
        testing::with_mods(entries.into(), || {
            mod_inst.state.with_machines(|m| {
                let dim = "minecraft:overworld".to_string();
                let core = [0, 64, 0];
                let oc_pos = [0, 64, 1];
                m.hives.insert(
                    (dim.clone(), core),
                    HiveState::new(
                        rules::Facing::North,
                        rules::HiveComponents {
                            alvearies: 1,
                            overclockers: 1,
                            ..Default::default()
                        },
                        &m.config,
                    ),
                );
                let mut oc = OverclockerState::default();
                oc.insert_electrode(ElectrodeKind::Gold, None);
                oc.add_energy(10_000);
                m.overclockers.insert((dim.clone(), oc_pos), oc);
                m.tick_all();
                let hive = m.hives.get(&(dim.clone(), core)).unwrap();
                assert!((hive.process - 2.8).abs() < 1e-5);
            });
        });
    }

    #[test]
    fn check_structure_validates_hive_centrifuge_and_errors() {
        let mod_inst = Modularbees::default();
        let core = [0, 64, 0];
        let cube = rules::cube_positions(core, rules::Facing::North);

        let formed_hive = check_structure_with(&mod_inst.state, core, |p| {
            if p == core {
                rules::BLOCK_BEEHIVE_CORE.into()
            } else if p == [0, 64, 1] {
                rules::BLOCK_BEEHIVE_ALVEARY.into()
            } else if cube.contains(&p) {
                rules::BLOCK_BEEHIVE_PART.into()
            } else {
                "minecraft:air".into()
            }
        });
        assert!(formed_hive.contains("Hive [north] formed"), "got: {formed_hive}");
        assert!(formed_hive.contains("Alvearies:1"), "got: {formed_hive}");

        let broken_hive = check_structure_with(&mod_inst.state, core, |p| {
            if p == core {
                rules::BLOCK_BEEHIVE_CORE.into()
            } else if p == [0, 64, 2] {
                "minecraft:stone".into()
            } else if cube.contains(&p) {
                rules::BLOCK_BEEHIVE_PART.into()
            } else {
                "minecraft:air".into()
            }
        });
        assert!(broken_hive.contains("unformed"), "got: {broken_hive}");
        assert!(broken_hive.contains("X: 0, Y: 64, Z: 2"), "got: {broken_hive}");

        let bad_cent = check_structure_with(&mod_inst.state, core, |p| {
            if p == core {
                rules::BLOCK_CENTRIFUGE_CORE.into()
            } else if p == [0, 64, 1] || p == [0, 64, 2] {
                rules::BLOCK_CENTRIFUGE_HEATER.into()
            } else if cube.contains(&p) {
                rules::BLOCK_CENTRIFUGE_PART.into()
            } else {
                "minecraft:air".into()
            }
        });
        assert!(bad_cent.contains("multiple heaters"), "got: {bad_cent}");

        let non_core = check_structure_with(&mod_inst.state, core, |_| "minecraft:dirt".into());
        assert!(non_core.contains("not a ModularBees core"), "got: {non_core}");
    }

    #[test]
    fn check_command_missing_pos_returns_usage() {
        let mod_inst = Modularbees::default();
        let mut host = FakeHost::new();
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let cmd = CommandInvocation::new(
            vec!["modularbees".into(), "check".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let resp = run_command(&mod_inst.state, &mut host, &source, &cmd)
            .unwrap()
            .plain();
        assert!(resp.contains("Usage: /modularbees check"), "got: {resp}");
    }

    #[test]
    fn optional_data_gates_productivebees_and_productivelib_entries() {
        assert!(optional_data::OPTIONAL_DATA.len() >= 16);
        assert!(optional_data::active_files(false, false).is_empty());

        let pb_only = optional_data::active_files(true, false);
        assert!(!pb_only.iter().any(|(p, _)| p == "recipe/modularbees:bottle/dragon_breath"));
        assert!(!pb_only.iter().any(|(p, _)| p == "recipe/modularbees:centrifuge/honey_jelly"));
        assert!(pb_only.iter().any(|(p, _)| p == "recipe/modularbees:scented_plank"));
        let alveary = pb_only
            .iter()
            .find(|(p, _)| p == "recipe/modularbees:modular_alveary")
            .expect("modular_alveary recipe missing");
        let alveary_str = std::str::from_utf8(&alveary.1).unwrap();
        assert!(
            !alveary_str.contains("#productivebees:expansion_boxes"),
            "unresolved item tag leaked into modular_alveary: {alveary_str}"
        );
        assert!(!pb_only.iter().any(|(p, _)| p == "recipe/modularbees:modular_beehive_stacker"));
        assert!(!pb_only.iter().any(|(p, _)| p == "recipe/modularbees:modular_beehive_core"));

        let both = optional_data::active_files(true, true);
        assert_eq!(both.len(), optional_data::OPTIONAL_DATA.len());
        assert!(both.iter().any(|(p, _)| p == "recipe/modularbees:modular_beehive_core"));
        assert!(both.iter().any(|(p, _)| p == "recipe/modularbees:modular_beehive_stacker"));
        for (path, bytes) in both {
            assert!(!path.ends_with(".json"), "overlay key must omit .json: {path}");
            let body = std::str::from_utf8(&bytes).unwrap();
            assert!(body.trim_start().starts_with('{') && body.trim_end().ends_with('}'));
        }
    }

    #[test]
    fn commands_use_typed_placeholders() {
        for cmd in COMMANDS {
            let mut rest = cmd;
            while let Some(open) = rest.find('<') {
                let close = rest[open..].find('>').expect("unclosed placeholder");
                let inner = &rest[open + 1..open + close];
                let (name, kind) = inner.split_once(':').expect("placeholder must be <name:kind>");
                assert!(!name.is_empty() && !kind.is_empty(), "empty placeholder in {cmd}");
                rest = &rest[open + close + 1..];
            }
        }
    }

    #[test]
    fn check_structure_accepts_formed_centrifuge() {
        let mod_inst = Modularbees::default();
        let core = [0, 100, 0];
        let cube = rules::cube_positions(core, rules::Facing::North);
        let formed = check_structure_with(&mod_inst.state, core, |p| {
            if p == core {
                rules::BLOCK_CENTRIFUGE_CORE.into()
            } else if p == [0, 100, 1] {
                rules::BLOCK_CENTRIFUGE_HEATER.into()
            } else if p == [0, 100, 2] {
                rules::BLOCK_CENTRIFUGE_GEARBOX.into()
            } else if p == [1, 100, 1] {
                rules::BLOCK_CENTRIFUGE_OVERCLOCKER.into()
            } else if cube.contains(&p) {
                rules::BLOCK_CENTRIFUGE_PART.into()
            } else {
                "minecraft:air".into()
            }
        });
        assert!(formed.contains("Centrifuge [north] formed"), "got: {formed}");
        assert!(formed.contains("Heaters:1"), "got: {formed}");
        assert!(formed.contains("Gearboxes:1"), "got: {formed}");
        assert!(formed.contains("Overclockers:1"), "got: {formed}");
    }
}
