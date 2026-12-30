//! Horizon port of ATM: Compat (`atmcompat`).
//!
//! Pure domain rules live in [`rules`] (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue, parts, commands, tooltips, comparator signal, and FakeHost SDK tests live here.

mod game;
pub mod rules;

use crate::rules::{
    CAPACITORS, GRINDING_BALLS, SOURCE_JAR_BLOCK, SOURCE_JAR_CAPACITY, SOURCE_JAR_COMPONENT,
    SourceJarState,
};
use mod_api::*;

/// Root mod handle registered with Horizon.
#[derive(Default)]
pub struct Atmcompat;

/// Commands exposed under `/atmcompat`.
///
/// Uses `<amount:integer>` as required by Horizon 0342a42's typed command parser.
const COMMANDS: [&str; 5] = [
    "atmcompat status",
    "atmcompat specs",
    "atmcompat source <pos:block_pos>",
    "atmcompat setsource <pos:block_pos> <amount:integer>",
    "atmcompat addsource <pos:block_pos> <amount:integer>",
];

/// Block and block-entity part for `atmcompat:allthemodium_source_jar`.
#[derive(Default)]
struct SourceJarPart;

#[mod_api::horizon_part]
impl BlockEntityPart for SourceJarPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(game::source_be_compound(0))
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(game::source_be_compound(game::read_be_source(
            &event.entity.nbt,
        )))
    }

    fn block_entity_collect_components(
        &self,
        event: &mut BlockEntityCollectComponentsEvent<'_>,
    ) -> Option<Compound> {
        let amount = game::read_be_source(&event.entity.nbt);
        if amount <= 0 {
            return None;
        }
        let mut out = Compound::new();
        out.insert(SOURCE_JAR_COMPONENT.into(), Tag::Int(amount));
        Some(out)
    }
}

#[mod_api::horizon_part]
impl BlockPart for SourceJarPart {
    fn has_analog_output(&self, _level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let amount = level
            .block_entity_data_at([event.pos.x, event.pos.y, event.pos.z])
            .map(|data| game::read_be_source(&data))
            .unwrap_or(0);
        event.output = SourceJarState::from_amount(amount).comparator_signal();
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let level = host.level(event.click.dimension.key().id())?;
        let pos = event.click.pos;
        let amount = host
            .block_entity(level, pos)
            .and_then(|be| be.data(host))
            .map(|data| game::read_be_source(&data))
            .unwrap_or(0);
        let jar = SourceJarState::from_amount(amount);
        game::tell(
            host,
            event.click.player,
            format!(
                "Unobtainium Source Jar: {}/{} ({}% full, fill={})",
                jar.amount(),
                SOURCE_JAR_CAPACITY,
                jar.fullness_percent(),
                jar.fill_level()
            ),
        );
        Some(InteractionResult::SuccessServer)
    }
}

/// Item part for `atmcompat:allthemodium_source_jar` (tooltip + restoring Source on placement).
#[derive(Default)]
struct SourceJarItemPart;

#[mod_api::horizon_part]
impl ItemPart for SourceJarItemPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let amount = game::read_stack_source(event.stack);
        for line in rules::format_source_jar_tooltip(amount) {
            event.lines.push((Text::literal(line), 0xFFB06CFF));
        }
    }

    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let amount = game::read_stack_source(event.stack);
        if amount <= 0 {
            return;
        }
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let Some(be) = host.block_entity(level, event.pos) else {
            return;
        };
        let jar = SourceJarState::from_amount(amount);
        let _ = be.merge_data(host, game::source_be_compound(jar.amount()));
        let _ = game::sync_jar_fill_state(host, level, event.pos, jar);
        host.block_entity_sync(event.pos);
    }
}

/// Item part for EnderIO-compat capacitors.
#[derive(Default)]
struct CapacitorItemPart;

#[mod_api::horizon_part]
impl ItemPart for CapacitorItemPart {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let id = game::item_id(host, event.stack);
        if let Some(spec) = rules::capacitor_by_id(&id) {
            for line in rules::format_capacitor_tooltip(spec) {
                event.lines.push((Text::literal(line), 0xFFFFD166));
            }
        }
    }
}

/// Item part for EnderIO-compat grinding balls.
#[derive(Default)]
struct GrindingBallItemPart;

#[mod_api::horizon_part]
impl ItemPart for GrindingBallItemPart {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let id = game::item_id(host, event.stack);
        if let Some(spec) = rules::grinding_ball_by_id(&id) {
            for line in rules::format_grinding_ball_tooltip(spec) {
                event.lines.push((Text::literal(line), 0xFF72EFDD));
            }
        }
    }
}

fn read_pos_arg(command: &CommandInvocation, name: &str) -> Option<[i32; 3]> {
    match command.argument(name)? {
        CommandArgumentValue::BlockPos(p) => Some(*p),
        _ => None,
    }
}

fn read_int_arg(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name)? {
        CommandArgumentValue::Integer(v) => Some(*v),
        _ => None,
    }
}

fn is_source_jar_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    game::block_id(host, state) == SOURCE_JAR_BLOCK
}

fn run_command(
    host: &mut dyn ServerHost,
    _source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Vec<String>> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"atmcompat") {
        return None;
    }
    match words.as_slice() {
        ["atmcompat", "status"] => Some(vec![rules::format_status_summary()]),
        ["atmcompat", "specs"] => Some(rules::format_specs_report()),
        ["atmcompat", "source"] => {
            let pos = read_pos_arg(command, "pos")?;
            let dim_id = command.dimension.id(host)?;
            let level = host.level(&dim_id)?;
            if !is_source_jar_at(host, level, pos) {
                return Some(vec![format!(
                    "No {} at ({}, {}, {})",
                    SOURCE_JAR_BLOCK, pos[0], pos[1], pos[2]
                )]);
            }
            let amount = host
                .block_entity(level, pos)
                .and_then(|be| be.data(host))
                .map(|d| game::read_be_source(&d))
                .unwrap_or(0);
            let jar = SourceJarState::from_amount(amount);
            Some(vec![format!(
                "Source Jar ({}, {}, {}): {}/{} ({}% full, fill={}, cmp={})",
                pos[0],
                pos[1],
                pos[2],
                jar.amount(),
                SOURCE_JAR_CAPACITY,
                jar.fullness_percent(),
                jar.fill_level(),
                jar.comparator_signal()
            )])
        }
        ["atmcompat", verb @ ("setsource" | "addsource")] => {
            let pos = read_pos_arg(command, "pos")?;
            let value = read_int_arg(command, "amount")?;
            let dim_id = command.dimension.id(host)?;
            let level = host.level(&dim_id)?;
            if !is_source_jar_at(host, level, pos) {
                return Some(vec![format!(
                    "No {} at ({}, {}, {})",
                    SOURCE_JAR_BLOCK, pos[0], pos[1], pos[2]
                )]);
            }
            let Some(be) = host.block_entity(level, pos) else {
                return Some(vec![format!(
                    "Source Jar block entity missing at ({}, {}, {})",
                    pos[0], pos[1], pos[2]
                )]);
            };
            let current = be.data(host).map(|d| game::read_be_source(&d)).unwrap_or(0);
            let mut jar = SourceJarState::from_amount(current);
            if *verb == "setsource" {
                jar.set_amount(value);
            } else {
                jar.apply_delta(value);
            }
            let _ = be.merge_data(host, game::source_be_compound(jar.amount()));
            let _ = game::sync_jar_fill_state(host, level, pos, jar);
            host.block_entity_sync(pos);
            Some(vec![format!(
                "Source Jar ({}, {}, {}) -> {}/{} ({}% full, fill={})",
                pos[0],
                pos[1],
                pos[2],
                jar.amount(),
                SOURCE_JAR_CAPACITY,
                jar.fullness_percent(),
                jar.fill_level()
            )])
        }
        _ => None,
    }
}

#[mod_api::horizon_mod]
impl Hooks for Atmcompat {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let be_key = r
            .block_entity_type("allthemodium_source_jar")
            .blocks(&[SOURCE_JAR_BLOCK])
            .build();
        let _ = r.block_entity_part(&be_key, SourceJarPart);

        let jar_item = r.item_key(SOURCE_JAR_BLOCK);
        r.item_part(jar_item, SourceJarItemPart);

        for cap in &CAPACITORS {
            let key = r.item_key(cap.id);
            r.item_part(key, CapacitorItemPart);
        }
        for ball in &GRINDING_BALLS {
            let key = r.item_key(ball.id);
            r.item_part(key, GrindingBallItemPart);
        }
    }

    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(SOURCE_JAR_COMPONENT.to_string());
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        let Some((pos, state)) = event.context.block else {
            return;
        };
        if game::block_id(host, state) != SOURCE_JAR_BLOCK {
            return;
        }
        let Some(level) = host.level(event.context.dimension) else {
            return;
        };
        let amount = host
            .block_entity(level, pos)
            .and_then(|be| be.data(host))
            .map(|d| game::read_be_source(&d))
            .unwrap_or(0);
        if amount <= 0 {
            return;
        }
        for drop in event.drops.iter_mut() {
            if game::item_id(host, drop) == SOURCE_JAR_BLOCK {
                game::write_stack_source(drop, amount);
            }
        }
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
        let Some(lines) = run_command(host, event.source, event.command) else {
            return Flow::Continue;
        };
        for line in lines {
            let _ = host.commands().feedback(Text::literal(line));
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn console_source() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::Owners,
        }
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("atmcompat", Box::new(Atmcompat::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(rules::CAPACITORS.len(), 3);
            assert_eq!(rules::GRINDING_BALLS.len(), 3);
            assert_eq!(rules::CONDUITS.len(), 3);
            assert_eq!(rules::RECIPES.len(), 10);
            let _ = host;
        });
    }

    #[test]
    fn command_status_and_specs_output_expected_values() {
        let entries = vec![ModEntry::new("atmcompat", Box::new(Atmcompat::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = host.level.level().dimension();
            let src = console_source();

            let status_inv = CommandInvocation::new(
                vec!["atmcompat".into(), "status".into()],
                vec![],
                dim,
                [0.0; 3],
            );
            let status_lines = run_command(&mut host, &src, &status_inv).expect("handled");
            assert_eq!(status_lines.len(), 1);
            assert!(status_lines[0].contains("atmcompat"));
            assert!(status_lines[0].contains("100000"));

            let specs_inv = CommandInvocation::new(
                vec!["atmcompat".into(), "specs".into()],
                vec![],
                dim,
                [0.0; 3],
            );
            let specs_lines = run_command(&mut host, &src, &specs_inv).expect("handled");
            assert!(specs_lines.iter().any(|l| l.contains("allthemodium_capacitor")));
            assert!(specs_lines.iter().any(|l| l.contains("unobtainium_grinding_ball")));
            assert!(specs_lines.iter().any(|l| l.contains("1000000")));
        });
    }

    #[test]
    fn commands_use_valid_horizon_argument_types() {
        for usage in COMMANDS {
            assert!(
                !usage.contains(":int>"),
                "use <name:integer>, not <name:int>: {usage}"
            );
            assert!(
                !usage.contains(":word>") || !usage.contains("id"),
                "unexpected word arg for id: {usage}"
            );
        }
        assert!(COMMANDS[3].contains("<amount:integer>"));
        assert!(COMMANDS[4].contains("<amount:integer>"));
    }

    #[test]
    fn command_arg_readers_parse_block_pos_and_integer() {
        let host = FakeHost::new();
        let dim = host.level.level().dimension();
        let inv = CommandInvocation::new(
            vec!["atmcompat".into(), "setsource".into()],
            vec![
                CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([1, 65, -2])),
                CommandArgument::new("amount".into(), CommandArgumentValue::Integer(25_000)),
            ],
            dim,
            [0.0; 3],
        );
        assert_eq!(read_pos_arg(&inv, "pos"), Some([1, 65, -2]));
        assert_eq!(read_int_arg(&inv, "amount"), Some(25_000));
        assert_eq!(read_int_arg(&inv, "missing"), None);
    }

    #[test]
    fn source_jar_part_compound_and_comparator_logic() {
        let c = game::source_be_compound(60_000);
        assert_eq!(game::read_be_source(&c), 60_000);
        assert_eq!(SourceJarState::from_amount(60_000).comparator_signal(), 9);
        assert_eq!(SourceJarState::from_amount(60_000).fill_level(), 7);
        assert_eq!(SourceJarState::from_amount(0).comparator_signal(), 0);
        assert_eq!(
            SourceJarState::from_amount(SOURCE_JAR_CAPACITY).comparator_signal(),
            15
        );
    }

    #[test]
    fn source_jar_part_analog_output_hooks() {
        struct MockLevel {
            data: Option<Compound>,
        }
        impl LevelHost for MockLevel {
            fn block_entity_data_at(&self, _pos: [i32; 3]) -> Option<Compound> {
                self.data.clone()
            }
        }
        let level = MockLevel {
            data: Some(game::source_be_compound(50_000)),
        };
        let jar = SourceJarState::from_amount(
            level
                .block_entity_data_at([0, 65, 0])
                .map(|d| game::read_be_source(&d))
                .unwrap_or(0),
        );
        assert_eq!(jar.comparator_signal(), 7);
        assert_eq!(jar.fullness_percent(), 50);
        assert_eq!(jar.fill_level(), 6);
    }

    #[test]
    fn unrelated_command_is_ignored() {
        let mut host = FakeHost::new();
        let dim = host.level.level().dimension();
        let inv = CommandInvocation::new(
            vec!["other".into(), "status".into()],
            vec![],
            dim,
            [0.0; 3],
        );
        assert!(run_command(&mut host, &console_source(), &inv).is_none());
    }

    #[test]
    fn source_be_compound_round_trips_and_clamps() {
        let over = game::source_be_compound(250_000);
        assert_eq!(game::read_be_source(&over), SOURCE_JAR_CAPACITY);

        let under = game::source_be_compound(-500);
        assert_eq!(game::read_be_source(&under), 0);

        let mid = game::source_be_compound(42_500);
        assert_eq!(game::read_be_source(&mid), 42_500);
    }

    #[test]
    fn stack_source_component_round_trips() {
        use mod_api::prelude::ItemsHost;
        let entries = vec![ModEntry::new("atmcompat", Box::new(Atmcompat::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let id = Identifier::parse(SOURCE_JAR_BLOCK).expect("valid id");
            host.registries
                .resolve_items([id.clone()])
                .expect("resolve items");
            let item_key = ItemsHost::item_key(&host, &id).expect("item key");
            let mut stack = ItemStack::new(item_key, 1).expect("stack");
            assert_eq!(game::read_stack_source(&stack), 0);
            game::write_stack_source(&mut stack, 75_000);
            assert_eq!(game::read_stack_source(&stack), 75_000);
            game::write_stack_source(&mut stack, 999_999);
            assert_eq!(game::read_stack_source(&stack), SOURCE_JAR_CAPACITY);
        });
    }

    #[test]
    fn register_commands_exposes_all_five_usages() {
        let entries = vec![ModEntry::new("atmcompat", Box::new(Atmcompat::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_impl = Atmcompat::default();
            let mut cmds = Vec::new();
            let mut cmd_event = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            mod_impl.register_commands(&mut host, &mut cmd_event);
            assert_eq!(cmds.len(), COMMANDS.len());
            assert_eq!(SOURCE_JAR_COMPONENT, "atmcompat:source_contents");
        });
    }

    #[test]
    fn source_be_handles_long_and_missing_tags() {
        let mut long_nbt = Compound::new();
        long_nbt.insert(rules::SOURCE_JAR_NBT_KEY.into(), Tag::Long(64_000));
        assert_eq!(game::read_be_source(&long_nbt), 64_000);

        let mut overflow_long = Compound::new();
        overflow_long.insert(rules::SOURCE_JAR_NBT_KEY.into(), Tag::Long(i64::MAX));
        assert_eq!(game::read_be_source(&overflow_long), SOURCE_JAR_CAPACITY);

        let mut neg_long = Compound::new();
        neg_long.insert(rules::SOURCE_JAR_NBT_KEY.into(), Tag::Long(-123));
        assert_eq!(game::read_be_source(&neg_long), 0);

        let empty = Compound::new();
        assert_eq!(game::read_be_source(&empty), 0);
    }

    #[test]
    fn all_item_ids_resolve_through_rules_and_item_parts() {
        use mod_api::prelude::ItemsHost;
        let entries = vec![ModEntry::new("atmcompat", Box::new(Atmcompat::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut all_ids = vec![SOURCE_JAR_BLOCK];
            all_ids.extend(CAPACITORS.iter().map(|c| c.id));
            all_ids.extend(GRINDING_BALLS.iter().map(|g| g.id));
            let parsed: Vec<Identifier> = all_ids
                .iter()
                .map(|id| Identifier::parse(id).expect("valid id"))
                .collect();
            host.registries
                .resolve_items(parsed.clone())
                .expect("resolve items");
            for (raw, ident) in all_ids.iter().zip(parsed.iter()) {
                let key = ItemsHost::item_key(&host, ident).expect("item key");
                let stack = ItemStack::new(key, 1).expect("stack");
                assert_eq!(game::item_id(&host, &stack), *raw);
            }
        });
    }

    #[test]
    fn invalid_command_arg_types_return_none() {
        let mut host = FakeHost::new();
        let dim = host.level.level().dimension();
        let bad_pos = CommandInvocation::new(
            vec!["atmcompat".into(), "source".into()],
            vec![CommandArgument::new(
                "pos".into(),
                CommandArgumentValue::String("not-a-pos".into()),
            )],
            dim,
            [0.0; 3],
        );
        assert!(run_command(&mut host, &console_source(), &bad_pos).is_none());

        let bad_amount = CommandInvocation::new(
            vec!["atmcompat".into(), "setsource".into()],
            vec![
                CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([0, 100, 0])),
                CommandArgument::new("amount".into(), CommandArgumentValue::String("abc".into())),
            ],
            dim,
            [0.0; 3],
        );
        assert!(run_command(&mut host, &console_source(), &bad_amount).is_none());
    }
}
